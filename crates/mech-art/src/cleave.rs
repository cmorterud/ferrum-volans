//! Something as large as a house that a blade goes through: both halves of it, for whoever moves them to say where they go.
//!
//! It is cut beside the game, and stands there as it was until both halves are on the graphics card. What it was drawn as is
//! only hidden, for when it is whole again.
//!
//! A mech can go right through it as well, then or later. That leaves a tunnel in both halves, wherever they are by then.

use crate::{
    fx::Dice,
    severed::{Bench, Breakable, Drawn, Hot, Inside, Paint, Post, Standing, put_up, stopwatch},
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

/// The way that something large left through a building: from where to where it went, how far to each side it reaches and how high
/// up from there.
#[derive(Clone, Copy, Debug)]
pub struct Tunnel {
    pub from: Vec3,
    pub to: Vec3,
    pub half: f32,
    pub high: f32,
}

impl Tunnel {
    /// Its sides, uneven as whatever is torn open is.
    fn sides(&self) -> Vec<Plane> {
        /// How far it goes on in front of the wall and behind.
        const BEYOND: f32 = 14.0;
        let Self { from, to, half, high } = *self;
        let mut dice = Dice((from.x * 31.0 + from.z * 17.0 + to.x * 7.0).to_bits() | 1);
        let way = (to - from).normalize_or(Vec3::X);
        let right = way.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(way);
        let middle = from.midpoint(to) + up * high / 2.0;
        let round = (0..8).map(|side| {
            let (sin, cos) = (side as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            let slanted = side % 2 == 1;
            let far = if slanted { (half + high / 2.0) * 0.6 } else { half * cos.abs() + high / 2.0 * sin.abs() };
            let out = (right * cos + up * sin + dice.ball() * 0.09).normalize();
            Plane::new(middle + out * far * dice.range(0.96, 1.12), out)
        });
        round.chain([Plane::new(from - way * BEYOND, -way), Plane::new(to + way * BEYOND, way)]).collect()
    }
}

/// What a model of one side was made from.
#[derive(Clone, Copy, PartialEq)]
enum Source {
    /// The model of this number, as it was.
    Model(usize),
    /// Where the blade went through it.
    Face,
    Skin,
    /// The walls of a tunnel.
    Hole,
}

/// What is on one side of the cut of one block.
struct Side<M> {
    drawn: Vec<(Source, M)>,
    shadow: Option<M>,
}

impl<M> Side<M> {
    fn map<N>(self, mut to: impl FnMut(M) -> N) -> Side<N> {
        Side {
            drawn: self.drawn.into_iter().map(|(source, mesh)| (source, to(mesh))).collect(),
            shadow: self.shadow.map(&mut to),
        }
    }
}

/// A block that is cut, or all of it on one side: 0 is the outer one.
enum Done<M> {
    Cut(Box<[Side<M>; 2]>),
    Whole(usize, Side<M>),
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
    /// What each half is made of.
    own: [Vec<Own>; 2],
    boring: Vec<Boring>,
}

/// A block of a half, or its part of one.
struct Own {
    place: Transform,
    drawn: Vec<Drawn>,
    shown: Entity,
}

/// A tunnel on its way through one of those.
struct Boring {
    half: usize,
    block: usize,
    task: Option<Task<Option<Side<Mesh>>>>,
    done: Option<Side<Handle<Mesh>>>,
    post: Post,
}

impl Cleaving {
    /// `feet` are the places that its models stand at, one for each of its blocks. The tunnel goes through both halves.
    pub fn begin(standing: &Standing, meshes: &Assets<Mesh>, feet: &[Vec3], plane: Plane, tunnel: Option<Tunnel>) -> Self {
        let blocks: Vec<Breakable> = feet.iter().filter_map(|foot| standing.at(*foot)).collect();
        let copy = |drawn: &Drawn| (meshes.get(&drawn.mesh).cloned(), drawn.solid);
        let copied: Vec<(Transform, Vec<_>)> =
            blocks.iter().map(|block| (block.place, block.drawn.iter().map(copy).collect())).collect();
        let task = AsyncComputeTaskPool::get().spawn(async move {
            let from = stopwatch();
            let count: usize =
                copied.iter().flat_map(|(_, all)| all).filter_map(|(mesh, _)| mesh.as_ref()).map(slice::triangles).sum();
            let sides = tunnel.map(|tunnel| tunnel.sides());
            let within = |place: &Transform| sides.as_ref().map(|sides| sides.iter().map(|side| side.within(place)).collect());
            let done = copied.into_iter().map(|(place, all)| cut(all, &plane.within(&place), within(&place))).collect();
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
                Done::Whole(half, side) => Done::Whole(half, side.map(&mut add)),
                Done::Cut(sides) => Done::Cut(Box::new(sides.map(|side| side.map(&mut add)))),
            });
            self.done = posted.collect();
        }
        if !self.post.send(&mut bench.meshes, &mut 0) {
            return None;
        }
        let halves = [0, 1].map(|_| commands.spawn((Transform::default(), Visibility::default(), ChildOf(root))).id());
        let mut own = [Vec::new(), Vec::new()];
        for (block, done) in self.blocks.iter().zip(self.done.drain(..)) {
            for old in &block.whole {
                commands.entity(*old).try_insert(Visibility::Hidden);
            }
            let sides = match done {
                Done::Whole(half, side) => vec![(half, side)],
                Done::Cut(sides) => sides.into_iter().enumerate().collect(),
            };
            for (half, side) in sides {
                let shown = commands.spawn((block.place, Visibility::default(), ChildOf(halves[half]))).id();
                let (mut models, mut walls) = (Vec::new(), Vec::new());
                for (source, mesh) in side.drawn {
                    let (inside, lasts) = match source {
                        Source::Model(index) => {
                            models.push(Drawn { mesh, ..block.drawn[index].clone() });
                            continue;
                        }
                        Source::Face => (inside, LASTS),
                        Source::Skin => (Inside::Skin, LASTS * 0.7),
                        Source::Hole => (Inside::Rooms, LASTS * 0.4),
                    };
                    let inside = if inside == Inside::Ice || block.is_ice() { Inside::Ice } else { inside };
                    let inside = if source == Source::Skin { Inside::Skin } else { inside };
                    let paint = bench.insides.of(inside);
                    let hot = (Hot { born: now, lasts }, MeshTag::new(255), NotShadowCaster);
                    commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(paint.clone()), hot, ChildOf(shown)));
                    if source != Source::Skin {
                        walls.push(Drawn { mesh, paint: Paint::Open(paint, now), solid: source == Source::Hole, tag: 0 });
                    }
                }
                put_up(commands, bench, shown, &models, side.shadow.as_ref());
                models.extend(walls);
                own[half].push(Own { place: block.place, drawn: models, shown });
            }
        }
        let whole = self.blocks.iter().flat_map(|block| block.whole.iter().copied()).collect();
        Some(Cleft { halves, whole, own, boring: Vec::new() })
    }
}

impl Cleft {
    /// Something goes through this half, which has moved so far from where it was built.
    pub fn bore(&mut self, half: usize, moved: &Transform, tunnel: Tunnel, meshes: &Assets<Mesh>) {
        let sides = tunnel.sides();
        for (block, own) in self.own[half].iter().enumerate() {
            let place = *moved * own.place;
            let sides: Vec<Plane> = sides.iter().map(|side| side.within(&place)).collect();
            let copy = |drawn: &Drawn| Some((meshes.get(&drawn.mesh)?.clone(), drawn.solid));
            let Some(models) = own.drawn.iter().map(copy).collect::<Option<Vec<_>>>() else { continue };
            let task = AsyncComputeTaskPool::get().spawn(async move {
                let drawn = models.into_iter().enumerate().map(|(index, (mesh, solid))| (Source::Model(index), mesh, solid));
                bored(drawn.collect(), &sides).ok()
            });
            self.boring.push(Boring { half, block, task: Some(task), done: None, post: Post::default() });
        }
    }

    /// Shows those tunnels that are ready.
    pub fn open(&mut self, commands: &mut Commands, bench: &mut Bench, now: f32) {
        let own = &mut self.own;
        // One after another where they go through the same block.
        self.boring.retain_mut(|boring| {
            if let Some(task) = &mut boring.task {
                let Some(done) = block_on(poll_once(task)) else { return true };
                boring.task = None;
                let Some(side) = done else { return false };
                boring.done = Some(side.map(|mesh| boring.post.add(&bench.meshes, mesh)));
            }
            if !boring.post.send(&mut bench.meshes, &mut 0) {
                return true;
            }
            let Some(side) = boring.done.take() else { return false };
            let own = &mut own[boring.half][boring.block];
            let icy = own.drawn.iter().any(|drawn| matches!(drawn.paint, Paint::Frost(_)));
            let walls = bench.insides.of(if icy { Inside::Ice } else { Inside::Rooms });
            let drawn = side.drawn.into_iter().map(|(source, mesh)| match source {
                Source::Model(index) => Drawn { mesh, ..own.drawn[index].clone() },
                _ => Drawn { mesh, paint: Paint::Open(walls.clone(), now), solid: true, tag: 255 },
            });
            let drawn: Vec<_> = drawn.collect();
            commands.entity(own.shown).despawn_children();
            put_up(commands, bench, own.shown, &drawn, side.shadow.as_ref());
            own.drawn = drawn;
            false
        });
    }

    /// Whether a tunnel is still on its way.
    pub fn is_busy(&self) -> bool {
        !self.boring.is_empty()
    }

    /// It is whole again.
    pub fn undo(self, commands: &mut Commands) {
        self.halves.into_iter().for_each(|half| commands.entity(half).try_despawn());
        for old in self.whole {
            commands.entity(old).try_insert(Visibility::Inherited);
        }
    }
}

type Models = Vec<(Source, Mesh, bool)>;

/// What is left of these models round a tunnel, or all of them if it misses them.
fn bored(models: Models, sides: &[Plane]) -> Result<Side<Mesh>, Models> {
    let list: Vec<_> = models.iter().map(|(_, mesh, solid)| (mesh, *solid)).collect();
    let Some(blown) = slice::blow(&list, sides) else { return Err(models) };
    let left = blown.models.into_iter().map(|(index, mesh)| (models[index].0, mesh, models[index].2));
    Ok(side_of(left.chain(blown.hole.map(|hole| (Source::Hole, hole, true))).collect()))
}

fn side_of(models: Models) -> Side<Mesh> {
    let solid = models.iter().filter(|(source, _, solid)| *solid || *source == Source::Face).map(|(_, mesh, _)| mesh);
    let shadow = shadows::simple(solid);
    Side { drawn: models.into_iter().map(|(source, mesh, _)| (source, mesh)).collect(), shadow }
}

fn cut(models: Vec<(Option<Mesh>, bool)>, plane: &Plane, tunnel: Option<Vec<Plane>>) -> Done<Mesh> {
    let all = models.len();
    let kept: Models =
        models.into_iter().enumerate().filter_map(|(index, (mesh, solid))| Some((Source::Model(index), mesh?, solid))).collect();
    if kept.len() < all {
        warn!("{} models of a building can't be cut, because nobody kept them", all - kept.len());
    }
    let bore = |models: Models| match &tunnel {
        Some(sides) => bored(models, sides).unwrap_or_else(side_of),
        None => side_of(models),
    };
    let list: Vec<_> = kept.iter().map(|(_, mesh, solid)| (mesh, *solid)).collect();
    let Some(halves) = slice::halve(&list, plane, WIDE) else {
        let ends = list.iter().filter_map(|(mesh, _)| slice::ends(mesh)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
        let middle = ends.map_or(Vec3::ZERO, |(low, high)| (low + high) / 2.0);
        return Done::Whole(usize::from(plane.off(middle) < 0.0), bore(kept));
    };
    Done::Cut(Box::new(halves.map(|half| {
        let own = half.models.into_iter().map(|(index, mesh)| (kept[index].0, mesh, kept[index].2));
        let face = half.face.map(|mesh| (Source::Face, mesh, false));
        let skin = half.skin.map(|mesh| (Source::Skin, mesh, false));
        bore(own.chain(face).chain(skin).collect())
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_over_the_cut_stays_whole_and_one_in_its_way_does_not() {
        let block = |high: f32| vec![(Some(Mesh::from(Cuboid::from_length(20.0)).translated_by(Vec3::Y * high)), true)];
        let plane = Plane::new(Vec3::Y * 12.0, Vec3::new(0.2, 1.0, 0.0));
        assert!(matches!(cut(block(40.0), &plane, None), Done::Whole(0, Side { shadow: Some(_), .. })));
        assert!(matches!(cut(block(-10.0), &plane, None), Done::Whole(1, Side { shadow: Some(_), .. })));
        let Done::Cut(sides) = cut(block(10.0), &plane, None) else { panic!("it goes through") };
        for side in *sides {
            assert!(side.drawn.len() == 3 && side.shadow.is_some());
        }
    }

    #[test]
    fn a_tunnel_goes_through_both_halves_and_is_closed() {
        let block = vec![(Some(Mesh::from(Cuboid::from_size(Vec3::new(60.0, 100.0, 40.0)))), true)];
        let plane = Plane::new(Vec3::ZERO, Vec3::new(0.2, 1.0, 0.0));
        let tunnel = Tunnel { from: Vec3::new(3.0, -11.0, 26.0), to: Vec3::new(-6.0, -11.0, -26.0), half: 10.0, high: 22.0 };
        let Done::Cut(sides) = cut(block, &plane, Some(tunnel.sides())) else { panic!("it goes through") };
        for side in *sides {
            assert!(side.drawn.iter().any(|(source, _)| *source == Source::Hole));
            // Nothing is left where the mech was.
            for (_, mesh) in &side.drawn {
                let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|at| at.as_float3()).unwrap();
                let way = (tunnel.to - tunnel.from).normalize();
                assert!(at.iter().all(|at| {
                    let off = Vec3::from(*at) - tunnel.from - Vec3::Y * 11.0;
                    (off - way * off.dot(way)).length() > 9.0
                }));
            }
        }
        let past = Tunnel { from: tunnel.from + Vec3::Y * 90.0, to: tunnel.to + Vec3::Y * 90.0, ..tunnel };
        let block = vec![(Source::Model(0), Mesh::from(Cuboid::from_length(20.0)), true)];
        assert!(bored(block, &past.sides()).is_err_and(|models| models.len() == 1));
    }
}
