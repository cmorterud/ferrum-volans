//! Something as large as a house that a blade goes through: both halves of it, for whoever moves them to say where they go.
//!
//! It is cut beside the game, and stands there as it was until both halves are on the graphics card. What it was drawn as is
//! only hidden, for when it is whole again.

use crate::{
    severed::{Bench, Breakable, Drawn, Hot, Inside, Post, Standing, put_up, stopwatch},
    shadows,
    slice::{self, Plane},
};
use bevy::{
    light::NotShadowCaster,
    mesh::MeshTag,
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};

/// How much wider than on a mech the edge glows, and the seconds until it is down to a third.
const WIDE: f32 = 3.2;
const LASTS: f32 = 3.4;

/// What is on one side of the cut of one block.
struct Side<M> {
    drawn: Vec<(usize, M)>,
    shadow: Option<M>,
    face: Option<M>,
    skin: Option<M>,
}

impl<M> Side<M> {
    fn map<N>(self, mut to: impl FnMut(M) -> N) -> Side<N> {
        Side {
            drawn: self.drawn.into_iter().map(|(index, mesh)| (index, to(mesh))).collect(),
            shadow: self.shadow.map(&mut to),
            face: self.face.map(&mut to),
            skin: self.skin.map(&mut to),
        }
    }
}

/// A block that is cut, or all of it on one side: 0 is the outer one.
enum Done<M> {
    Cut(Box<[Side<M>; 2]>),
    Whole(usize, Option<M>),
}

/// On its way to being cut.
pub struct Cleaving {
    blocks: Vec<Breakable>,
    task: Option<Task<Vec<Done<Mesh>>>>,
    done: Vec<Done<Handle<Mesh>>>,
    post: Post,
}

/// Something that was cut in two.
pub struct Cleft {
    /// What the outer half hangs from, and the rest. Both stand at the origin as long as nobody moves them.
    pub halves: [Entity; 2],
    whole: Vec<Entity>,
}

impl Cleaving {
    /// `feet` are the places that its models stand at, one for each of its blocks.
    pub fn begin(standing: &Standing, meshes: &Assets<Mesh>, feet: &[Vec3], plane: Plane) -> Self {
        let blocks: Vec<Breakable> = feet.iter().filter_map(|foot| standing.at(*foot)).collect();
        let copy = |drawn: &Drawn| (meshes.get(&drawn.mesh).cloned(), drawn.solid);
        let copied: Vec<(Transform, Vec<_>)> =
            blocks.iter().map(|block| (block.place, block.drawn.iter().map(copy).collect())).collect();
        let task = AsyncComputeTaskPool::get().spawn(async move {
            let from = stopwatch();
            let count: usize =
                copied.iter().flat_map(|(_, all)| all).filter_map(|(mesh, _)| mesh.as_ref()).map(slice::triangles).sum();
            let done = copied.into_iter().map(|(place, all)| cut(all, &plane.within(&place))).collect();
            info!("cut a building of {count} triangles: {:.1} ms on another thread", from.elapsed().as_secs_f32() * 1000.0);
            done
        });
        Self { blocks, task: Some(task), done: Vec::new(), post: Post::default() }
    }

    /// Puts both halves up once they are there, under `root`. `inside` is what shows where it was cut.
    pub fn finish(
        &mut self,
        commands: &mut Commands,
        bench: &mut Bench,
        root: Entity,
        inside: Inside,
        now: f32,
    ) -> Option<Cleft> {
        if let Some(task) = &mut self.task {
            let done = block_on(poll_once(task))?;
            self.task = None;
            let mut add = |mesh| self.post.add(&bench.meshes, mesh);
            let posted = done.into_iter().map(|done| match done {
                Done::Whole(side, shadow) => Done::Whole(side, shadow.map(&mut add)),
                Done::Cut(sides) => Done::Cut(Box::new(sides.map(|side| side.map(&mut add)))),
            });
            self.done = posted.collect();
        }
        if !self.post.send(&mut bench.meshes, &mut 0) {
            return None;
        }
        let halves = [0, 1].map(|_| commands.spawn((Transform::default(), Visibility::default(), ChildOf(root))).id());
        for (block, done) in self.blocks.iter().zip(self.done.drain(..)) {
            for old in &block.whole {
                commands.entity(*old).try_insert(Visibility::Hidden);
            }
            let mut stand = |half: usize| commands.spawn((block.place, Visibility::default(), ChildOf(halves[half]))).id();
            match done {
                Done::Whole(half, shadow) => {
                    let own = stand(half);
                    put_up(commands, bench, own, &block.drawn, shadow.as_ref());
                }
                Done::Cut(sides) => {
                    for (half, side) in sides.into_iter().enumerate() {
                        let own = commands.spawn((block.place, Visibility::default(), ChildOf(halves[half]))).id();
                        let drawn = side.drawn.into_iter().map(|(index, mesh)| Drawn { mesh, ..block.drawn[index].clone() });
                        put_up(commands, bench, own, &drawn.collect::<Vec<_>>(), side.shadow.as_ref());
                        for (mesh, inside, lasts) in [(side.face, inside, LASTS), (side.skin, Inside::Skin, LASTS * 0.7)] {
                            let Some(mesh) = mesh else { continue };
                            let paint = MeshMaterial3d(bench.insides.of(inside));
                            let hot = (Hot { born: now, lasts }, MeshTag::new(255), NotShadowCaster);
                            commands.spawn((Mesh3d(mesh), paint, hot, ChildOf(own)));
                        }
                    }
                }
            }
        }
        Some(Cleft { halves, whole: self.blocks.iter().flat_map(|block| block.whole.iter().copied()).collect() })
    }
}

impl Cleft {
    /// It is whole again.
    pub fn undo(self, commands: &mut Commands) {
        self.halves.into_iter().for_each(|half| commands.entity(half).try_despawn());
        for old in self.whole {
            commands.entity(old).try_insert(Visibility::Inherited);
        }
    }
}

fn cut(models: Vec<(Option<Mesh>, bool)>, plane: &Plane) -> Done<Mesh> {
    let kept: Vec<_> =
        models.iter().enumerate().filter_map(|(index, (mesh, solid))| Some((index, mesh.as_ref()?, *solid))).collect();
    if kept.len() < models.len() {
        warn!("{} models of a building can't be cut, because nobody kept them", models.len() - kept.len());
    }
    let list: Vec<_> = kept.iter().map(|(_, mesh, solid)| (*mesh, *solid)).collect();
    let Some(halves) = slice::halve(&list, plane, WIDE) else {
        let ends = list.iter().filter_map(|(mesh, _)| slice::ends(mesh)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
        let middle = ends.map_or(Vec3::ZERO, |(low, high)| (low + high) / 2.0);
        let solid = list.iter().filter(|(_, solid)| *solid).map(|(mesh, _)| *mesh);
        return Done::Whole(usize::from(plane.off(middle) < 0.0), shadows::simple(solid));
    };
    Done::Cut(Box::new(halves.map(|half| {
        let solid = half.models.iter().filter(|(index, _)| list[*index].1).map(|(_, mesh)| mesh);
        let shadow = shadows::simple(solid.chain(&half.face));
        let drawn = half.models.into_iter().map(|(index, mesh)| (kept[index].0, mesh)).collect();
        Side { drawn, shadow, face: half.face, skin: half.skin }
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_over_the_cut_stays_whole_and_one_in_its_way_does_not() {
        let block = |high: f32| vec![(Some(Mesh::from(Cuboid::from_length(20.0)).translated_by(Vec3::Y * high)), true)];
        let plane = Plane::new(Vec3::Y * 12.0, Vec3::new(0.2, 1.0, 0.0));
        assert!(matches!(cut(block(40.0), &plane), Done::Whole(0, Some(_))));
        assert!(matches!(cut(block(-10.0), &plane), Done::Whole(1, Some(_))));
        let Done::Cut(sides) = cut(block(10.0), &plane) else { panic!("it goes through") };
        for side in *sides {
            assert!(side.drawn.len() == 1 && side.shadow.is_some() && side.face.is_some() && side.skin.is_some());
        }
    }
}
