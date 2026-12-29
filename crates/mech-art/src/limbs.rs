//! An arm that is torn off a mech which fights on: whatever hung from the shoulder flies off in one piece at once, while the
//! upper arm is cut beside the game. A few frames later both ends of it are open and glow, and the mech has a stump.

use crate::{
    mech::Mech,
    severed::{Bench, Chunk, Copied, Cut, Done, Drawn, Hot, Inside, Made, Piece, Post, put_up},
    shadows::Caster,
    slice::Plane,
    surfaces::BattleMaterial,
};
use bevy::{
    ecs::system::SystemParam,
    light::NotShadowCaster,
    mesh::MeshTag,
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};

/// How far down the upper arm it is torn off, as a part of the way to the elbow.
const TORN: f32 = 0.52;
/// Seconds until the end that stays on the mech is down to a third of its glow. The arm itself cools like any other cut.
const GLOWS: f32 = 5.0;

/// What is left of an arm, on the entity that has the [`Mech`]. Only one arm of a mech is ever gone.
#[derive(Component)]
pub struct Stump {
    pub left: bool,
    /// When it was torn off, in [`Time::elapsed_secs`], or long before that if it was gone from the start.
    pub born: f32,
    /// What the upper arm looked like, to put it back.
    whole: Vec<(Entity, Handle<Mesh>)>,
    opened: Option<Entity>,
    /// Where it ends, and the way out of there, in the space of the upper arm's model.
    end: (Vec3, Vec3),
    work: Option<Work>,
}

impl Stump {
    /// Where in the world it ends, and the way out of there.
    pub fn end(&self, mech: &Mech) -> (Vec3, Vec3) {
        let (place, _) = mech.upper_arm(self.left).unwrap_or_default();
        let (at, out) = self.end;
        (place.transform_point3(at), place.transform_vector3(out).normalize_or(Vec3::NEG_Y))
    }
}

/// The cut through the upper arm, for as long as it is on its way.
struct Work {
    task: Option<Task<Option<Done>>>,
    drawn: Vec<Drawn>,
    cut: Option<Cut>,
    post: Post,
    /// The whole upper arm on what flies off, and what that is.
    thrown: Option<(Entity, Entity)>,
}

/// Goes with whatever flies off, for whoever wants to trail smoke behind it.
#[derive(Component)]
pub struct Torn {
    /// Where its open end is, seen from its middle.
    pub end: Vec3,
}

/// Everything it takes to tear an arm off, and to put one back.
#[derive(SystemParam)]
pub struct Surgery<'w, 's> {
    commands: Commands<'w, 's>,
    bench: Bench<'w>,
    made: Made<'w, 's>,
    time: Res<'w, Time>,
    children: Query<'w, 's, &'static Children>,
    models: Query<'w, 's, &'static Mesh3d, Or<(With<MeshMaterial3d<BattleMaterial>>, With<Caster>)>>,
}

/// How an arm leaves its mech: how fast that goes, which way it was struck, and three numbers from -1 to 1 for how it turns.
#[derive(Clone, Copy)]
pub struct Blow {
    pub going: Vec3,
    pub way: Vec3,
    pub dice: Vec3,
}

impl Surgery<'_, '_> {
    /// Takes an arm off the mech on this entity, as it stands now. Without a blow it has been gone for a long time, and only the
    /// stump is left. What flies off ends up under `root`.
    pub fn tear_off(&mut self, body: Entity, mech: &mut Mech, left: bool, root: Entity, blow: Option<Blow>) {
        let Some((place, long)) = mech.upper_arm(left) else { return };
        let Some(part) = mech.upper_part(left) else { return };
        let [pieces, gun] = mech.arm_of(left).map(|parts| self.made.of(parts));
        // Never quite straight across.
        let lean = blow.map_or(Vec3::new(0.3, 0.0, -0.2), |blow| blow.dice * 0.4);
        let end = (Vec3::NEG_Y * long * TORN, (Vec3::NEG_Y + lean.with_y(0.0)).normalize());
        let along = place.transform_vector3(end.1).normalize_or(Vec3::NEG_Y);
        let plane = Plane::new(place.transform_point3(end.0), along);
        let copy = Copied::of(&pieces[0], &plane, &self.bench.meshes);
        let task = Some(AsyncComputeTaskPool::get().spawn(async move { copy.cut() }));
        let drawn = pieces[0].drawn.clone();
        let side = mech.turn * if left { Vec3::NEG_X } else { Vec3::X };
        let thrown = blow.map(|blow| {
            if !gun.is_empty() {
                // It drops by itself, off the hips or out of a hand that has let go.
                let hips = gun[0].place.translation;
                self.throw(body, &gun, root, hips, side, Blow { way: blow.way * 0.4, dice: -blow.dice, ..blow });
            }
            self.throw(body, &pieces, root, plane.at, side, blow)
        });
        // What stayed on from before is cold.
        let born = self.time.elapsed_secs() - if blow.is_some() { 0.0 } else { 60.0 };
        let own = self.children.get(part).into_iter().flatten();
        let whole = own.filter_map(|child| Some((*child, self.models.get(*child).ok()?.0.clone()))).collect();
        let work = Some(Work { task, drawn, cut: None, post: Post::default(), thrown });
        self.commands.entity(body).insert(Stump { left, born, whole, opened: None, end, work });
        mech.lose(left, true);
    }

    fn throw(&mut self, body: Entity, pieces: &[Piece], root: Entity, end: Vec3, side: Vec3, blow: Blow) -> (Entity, Entity) {
        let (mut chunk, middle) = Chunk::whole(body, pieces);
        let thing = self.commands.spawn((Transform::from_translation(middle), Visibility::default(), ChildOf(root))).id();
        let mut upper = Entity::PLACEHOLDER;
        for (index, piece) in pieces.iter().enumerate() {
            let place = piece.place.with_translation(piece.place.translation - middle);
            let entity = self.commands.spawn((place, Visibility::default(), ChildOf(thing))).id();
            put_up(&mut self.commands, &mut self.bench, entity, &piece.drawn, piece.shadow.as_ref());
            if index == 0 {
                upper = entity;
            }
        }
        let away = side * 17.0 + blow.way * 15.0 + Vec3::Y * (17.0 + 5.0 * blow.dice.y);
        // Its open end goes first, or it would turn into the mech.
        let over = (end - middle).cross(away).normalize_or(Vec3::X);
        chunk.throw(blow.going * 0.75 + away, over * (3.4 + blow.dice.x) + blow.dice * 1.6);
        self.commands.entity(thing).insert((chunk, Torn { end: end - middle }));
        (upper, thing)
    }

    /// The mech is whole again.
    pub fn put_back(&mut self, body: Entity, mech: &mut Mech, stump: &Stump) {
        for (entity, mesh) in &stump.whole {
            if let Ok(mut entity) = self.commands.get_entity(*entity) {
                entity.insert((Mesh3d(mesh.clone()), Visibility::Inherited));
            }
        }
        if let Some(opened) = stump.opened {
            self.commands.entity(opened).try_despawn();
        }
        self.commands.entity(body).remove::<Stump>();
        mech.lose(stump.left, false);
    }
}

/// Opens both ends once the upper arm has been cut and all of that is on the graphics card.
fn open(
    mut commands: Commands,
    mut bench: Bench,
    mut stumps: Query<(&Mech, &mut Stump)>,
    children: Query<&Children>,
    casters: Query<(), With<Caster>>,
    places: Query<&Transform>,
) {
    let mut sent = 0;
    for (mech, mut stump) in &mut stumps {
        let stump = stump.bypass_change_detection();
        let Some(work) = &mut stump.work else { continue };
        if let Some(task) = &mut work.task {
            let Some(done) = block_on(poll_once(task)) else { continue };
            work.task = None;
            let Some(done) = done else {
                // Nothing to cut there. It stays whole, and is only dark below.
                stump.work = None;
                continue;
            };
            debug!("cut an upper arm in {:.1} ms beside the game", done.took);
            work.cut = Some(Cut::of(done, &work.drawn, &mut work.post, &bench.meshes));
        }
        if !work.post.send(&mut bench.meshes, &mut sent) {
            continue;
        }
        let Some(Work { drawn, cut: Some(cut), thrown, .. }) = stump.work.take() else { continue };
        if let Some((at, _)) = cut.cut {
            stump.end.0 = at;
        }
        // Whose half this is, by what it was before.
        let is_shadow = |entity: Entity| casters.contains(entity);
        for (entity, before) in &stump.whole {
            let Ok(mut entity) = commands.get_entity(*entity) else { continue };
            let half = if is_shadow(entity.id()) {
                cut.shadow[1].clone()
            } else {
                let index = drawn.iter().position(|drawn| drawn.mesh == *before);
                index.and_then(|index| cut.half_of(1, index))
            };
            match half {
                Some(mesh) => entity.insert(Mesh3d(mesh)),
                None => entity.insert(Visibility::Hidden),
            };
        }
        let part = mech.upper_part(stump.left);
        // One further down, since whatever is right on the part is told how damaged that is.
        if let Some(mut part) = part.and_then(|part| commands.get_entity(part).ok()) {
            let mut holder = Entity::PLACEHOLDER;
            part.with_children(|part| holder = part.spawn((Transform::default(), Visibility::default())).id());
            glow(&mut commands, &bench, holder, &cut, 1, (stump.born, GLOWS / 1.4));
            stump.opened = Some(holder);
        }
        let Some((upper, thing)) = thrown else { continue };
        let Ok(place) = places.get(upper) else { continue };
        if commands.get_entity(thing).is_err() || !children.contains(thing) {
            continue;
        }
        commands.entity(upper).despawn();
        let half = commands.spawn((*place, Visibility::default(), ChildOf(thing))).id();
        put_up(&mut commands, &mut bench, half, &cut.drawn[0], cut.shadow[0].as_ref());
        glow(&mut commands, &bench, half, &cut, 0, (stump.born, 1.6));
    }
}

/// Puts what shows inside of one half onto it. It began to glow when it was `born`, and cools so much slower than usual.
fn glow(commands: &mut Commands, bench: &Bench, on: Entity, cut: &Cut, side: usize, (born, slower): (f32, f32)) {
    for (mesh, inside, lasts) in cut.open(side, Inside::Machine) {
        let hot = (Hot { born, lasts: lasts * slower }, MeshTag::new(255), NotShadowCaster);
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(bench.insides.of(inside)), hot, ChildOf(on)));
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, open);
}
