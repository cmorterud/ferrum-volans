//! Whatever a blade finishes comes apart along the way the blade went. With `--breaks`, which is an experiment, heavy weapons
//! also blast holes into the colony's buildings. Who is destroyed and where a hole is, the simulation says; mech-art cuts the
//! models, and this is what goes between the two. A cut that the player makes or takes is shown slowly: see finish.rs.

use crate::art::{Drawn as DrawnMech, Root};
use crate::combat::Combat;
use crate::finish::{self, Finish};
use crate::firebrand::Edges;
use crate::foresee::{Foresees, cut_down};
use crate::light;
use crate::look::art_shows;
use crate::rehearse::once;
use crate::sim::{Happened, Shown, Sim, vec3};
use crate::{Draw, Options};
use bevy::camera::primitives::Aabb;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use mech_art::fx::{Dice, Fx};
use mech_art::mech::Mech as Body;
use mech_art::severed::{self, Bench, Breakable, Chunk, Drawn, Inside, Insides, Made, Paint, Piece, Severing, Standing, lump};
use mech_art::slice::Plane;
use mech_sim::{EventKind, Place, PropKind};

/// Seconds for which the blade's way is followed before the cut is made along it, and that whatever was cut holds
/// together after that: for a full mech, and for a light one.
const FOLLOWS: [f32; 2] = [0.09, 0.0];
const HOLDS: [f32; 2] = [0.12, 0.08];
/// Seconds after it fell apart that what is left of the core goes up.
const GOES_UP: f32 = 1.25;

/// Whom a blade has cut down in this frame, and by whom.
#[derive(Resource, Default)]
pub struct Severed(Vec<(usize, usize)>);

impl Severed {
    /// It has no explosion then, and keeps its scars.
    pub fn just_now(&self, unit: usize) -> bool {
        self.0.iter().any(|(who, _)| *who == unit)
    }
}

/// Ties what is being cut to who did it.
#[derive(Component)]
struct Cutting {
    by: usize,
    middle: Vec3,
    light: bool,
    /// Whether it is shown slowly.
    watched: bool,
}

/// Goes up in a moment.
#[derive(Component)]
struct Fuse {
    left: f32,
    /// The camera is close by.
    watched: bool,
    size: f32,
}

/// Which of the arena's blocks this is, by its place in the list that the arena began with.
#[derive(Component)]
struct Struck(usize);

pub fn plugin(app: &mut App) {
    app.init_resource::<Severed>()
        .add_plugins(finish::plugin)
        .add_systems(Update, rehearse.run_if(resource_exists_and_changed::<Root>))
        .add_systems(
            Update,
            (finish::look_out, decide, finish::run, finish::clear.run_if(finish::shown)).chain().before(Draw::Mech),
        )
        .add_systems(
            Update,
            (
                take_apart.before(finish::watch).after(Draw::Camera).before(Draw::Effects),
                (aim, spray, light_fuses, go_up).chain().in_set(Draw::Hud),
            )
                .run_if(resource_exists::<Root>)
                .run_if(art_shows),
        )
        .add_systems(Update, finish::watch.after(Draw::Camera).before(Draw::Effects).run_if(finish::shown));
    if app.world().resource::<Options>().breaks {
        app.add_systems(PreUpdate, allow).add_systems(
            Update,
            blow_open.after(Draw::Camera).before(Draw::Effects).run_if(resource_exists::<Root>).run_if(art_shows),
        );
    }
}

/// Only the colony's blocks can be drawn with holes in them so far.
fn allow(mut sim: ResMut<Sim>) {
    let so = sim.place() == Place::Colony;
    if sim.world.walls_break != so {
        sim.world.walls_break = so;
    }
}

/// Has every kind of cut made ready to be drawn while the arena loads.
fn rehearse(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, insides: Res<Insides>) {
    let mesh = Mesh::from(Cuboid::from_length(1.0));
    let colors = vec![[1.0f32; 4]; mesh.count_vertices()];
    let mesh = meshes.add(mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors));
    for inside in [Inside::Machine, Inside::Skin, Inside::Rooms, Inside::Rubble] {
        once(&mut commands, mesh.clone(), insides.of(inside));
    }
}

fn decide(
    mut severed: ResMut<Severed>,
    mut happened: MessageReader<Happened>,
    mut finish: ResMut<Finish>,
    foresees: Res<Foresees>,
    sim: Res<Sim>,
    shown: Res<Shown>,
) {
    let events: Vec<_> = happened.read().map(|Happened(event)| *event).collect();
    severed.0 = cut_down(&events).filter(|(victim, _)| *victim < sim.world.first_fixture()).collect();
    for &(victim, by) in &severed.0 {
        info!("a blade cut {victim} down at tick {}", sim.world.tick);
        finish::surprised(&mut finish, &foresees, &sim, &shown, victim, by);
    }
}

/// What a light mech is made of.
#[derive(SystemParam)]
struct Troops<'w, 's> {
    pieces: Query<'w, 's, TroopPiece>,
}

type TroopPiece = (
    &'static light::Piece,
    &'static Transform,
    Option<&'static Aabb>,
    &'static Mesh3d,
    &'static MeshMaterial3d<StandardMaterial>,
);

impl Troops<'_, '_> {
    fn pieces(&self, troop: usize) -> Vec<Piece> {
        let own: Vec<_> = self.pieces.iter().filter(|(piece, ..)| piece.of() == troop).collect();
        let place_of = |wanted: light::Part| own.iter().position(|(piece, ..)| piece.part() == wanted);
        let piece = |(piece, place, bounds, mesh, paint): &(
            &light::Piece,
            &Transform,
            Option<&Aabb>,
            &Mesh3d,
            &MeshMaterial3d<StandardMaterial>,
        )| {
            let part = piece.part();
            let solid = part != light::Part::Lamps;
            Piece {
                place: **place,
                parent: match part {
                    light::Part::Hull => None,
                    light::Part::Lamps | light::Part::Thigh(_) => place_of(light::Part::Hull),
                    light::Part::Shin(side) => place_of(light::Part::Thigh(side)),
                },
                joint: place.translation,
                drawn: vec![Drawn { mesh: mesh.0.clone(), paint: Paint::Plain(paint.0.clone()), solid, tag: 0 }],
                shadow: solid.then(|| mesh.0.clone()),
                bounds: bounds.map_or((Vec3::NEG_ONE, Vec3::ONE), |bounds| (bounds.min().into(), bounds.max().into())),
                soft: false,
            }
        };
        own.iter().map(piece).collect()
    }
}

/// Puts what is to be cut in the place of whoever was cut down.
fn take_apart(
    mut commands: Commands,
    severed: Res<Severed>,
    mut finish: ResMut<Finish>,
    time: Res<Time>,
    root: Res<Root>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    mut bench: Bench,
    made: Made,
    bodies: Query<(&DrawnMech, &Body)>,
    troops: Troops,
) {
    let mechs = sim.world.mechs.len();
    for (unit, by) in severed.0.iter().copied() {
        let light = !sim.world.is_mech(unit);
        let pieces = if light {
            troops.pieces(unit - mechs)
        } else {
            let Some((_, body)) = bodies.iter().find(|(drawn, _)| drawn.mech == unit) else { continue };
            made.pieces(body, &mut bench.meshes)
        };
        let ShownPlace { position, velocity } = ShownPlace::of(&shown, unit);
        let middle = position + Vec3::Y * if light { 5.5 } else { 9.5 };
        let lands = finish.lands(unit, by, time.elapsed_secs());
        let drifts = if lands.is_some() { Vec3::ZERO } else { velocity * 0.15 };
        let (owner, mut severing) = severed::begin(&mut commands, &mut bench, root.0, pieces, drifts);
        let watched = lands.is_some();
        if let Some((plane, swing, slowly)) = lands {
            severing.slowly_along(plane, swing, slowly);
        }
        commands.entity(owner).insert((severing, Cutting { by, middle, light, watched }));
    }
}

struct ShownPlace {
    position: Vec3,
    velocity: Vec3,
}

impl ShownPlace {
    fn of(shown: &Shown, unit: usize) -> Self {
        let shown = shown.0.get(unit).copied().unwrap_or_default();
        Self { position: shown.position, velocity: shown.velocity }
    }
}

/// Follows the blade for a moment, and cuts along the way it went.
fn aim(mut severing: Query<(&mut Severing, &Cutting)>, edges: Res<Edges>, shown: Res<Shown>, mut combat: ResMut<Combat>) {
    for (mut severing, cutting) in &mut severing {
        let kind = usize::from(cutting.light);
        if severing.is_cut() || severing.age() < FOLLOWS[kind] {
            continue;
        }
        let from = ShownPlace::of(&shown, cutting.by).position;
        let on = (cutting.middle - from).with_y(0.0).normalize_or(Vec3::X);
        // Without a blade that can be followed it goes slantwise through the middle.
        let (at, out, swing) = edges.swept(cutting.by, severing.age() + 0.12).unwrap_or_else(|| {
            let along = on.cross(Vec3::Y);
            (cutting.middle, (Vec3::Y + along * 0.6).normalize(), along)
        });
        let out = if out.y < 0.0 { -out } else { out };
        // Not just an antenna: it always goes through the body.
        let reach = if cutting.light { 1.2 } else { 2.6 };
        let off = out.dot(at - cutting.middle).clamp(-reach, reach);
        let plane = Plane::new(cutting.middle + out * off, out);
        severing.along(plane, swing, HOLDS[kind]);
        // Sparks all along it, the way the blade went.
        let along = out.cross(on).normalize_or(Vec3::X);
        for step in 0..if cutting.light { 24 } else { 110 } {
            let place = plane.at + along * combat.dice() * 5.0 + on * combat.dice() * 3.0;
            let away = swing * (30.0 + 45.0 * combat.dice().abs()) + combat.scatter() * 16.0;
            let color = if step % 3 == 0 { Vec3::new(6.0, 5.0, 3.6) } else { Vec3::new(5.0, 1.9, 0.5) };
            let life = 0.5 + 0.35 * combat.dice();
            combat.add(crate::combat::Particle { drag: 1.6, fall: 40.0, ..crate::combat::spark(place, away, life, 0.3, color) });
        }
    }
}

/// Metal sprays off the blade from where it goes through, for as long as it does.
fn spray(finish: Res<Finish>, mut combat: ResMut<Combat>) {
    let Some((at, way)) = finish.front() else { return };
    for step in 0..9 {
        let away = way * (90.0 + 130.0 * combat.dice().abs()) + combat.scatter() * 60.0;
        let color = if step % 3 == 0 { Vec3::new(8.0, 6.6, 4.4) } else { Vec3::new(6.0, 2.2, 0.5) };
        let (life, thick) = (0.32 + 0.2 * combat.dice(), 0.2 + 0.08 * combat.dice());
        let at = at + combat.scatter() * 2.4;
        combat.add(crate::combat::Particle { drag: 2.4, fall: 40.0, ..crate::combat::spark(at, away, life, thick, color) });
    }
    combat.flash(at, Vec3::new(1.0, 0.7, 0.4), 4.0e7, 0.02);
}

/// Whatever has fallen apart goes up a little later, its largest part first.
fn light_fuses(mut commands: Commands, new: Query<(Entity, &Chunk), Added<Chunk>>, cuts: Query<&Cutting>) {
    let mut largest: Vec<(Entity, f32, Entity)> = Vec::new();
    for (entity, chunk) in &new {
        if cuts.get(chunk.of).is_err() {
            continue;
        }
        match largest.iter_mut().find(|(of, ..)| *of == chunk.of) {
            Some(known) if known.1 < chunk.mass() => *known = (chunk.of, chunk.mass(), entity),
            Some(_) => {}
            None => largest.push((chunk.of, chunk.mass(), entity)),
        }
    }
    for (of, _, entity) in largest {
        let Ok(cutting) = cuts.get(of) else { continue };
        let left = match (cutting.light, cutting.watched) {
            (true, _) => 0.6,
            (_, true) => Finish::bursts_after(),
            _ => GOES_UP,
        };
        commands.entity(entity).insert(Fuse { left, watched: cutting.watched, size: if cutting.light { 0.4 } else { 1.0 } });
    }
}

fn go_up(
    mut commands: Commands,
    time: Res<Time>,
    mut fuses: Query<(Entity, &mut Fuse, &Transform, &Chunk)>,
    mut chunks: Query<(&Transform, &mut Chunk), Without<Fuse>>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
) {
    for (entity, mut fuse, place, own) in &mut fuses {
        fuse.left -= time.delta_secs();
        if fuse.left > 0.0 {
            continue;
        }
        commands.entity(entity).remove::<Fuse>();
        let (at, size) = (place.translation, fuse.size);
        let mut dice = Dice((time.elapsed_secs() * 991.0) as u32 | 1);
        let near = if fuse.watched { 0.6 } else { 1.0 };
        fx.explosion(at, 17.0 * size * (0.5 + near * 0.5), &mut dice);
        combat.explode(at, 3.2 * size * near * near, Vec3::new(3.0, 1.6, 0.8) * near);
        combat.flash(at, Vec3::new(1.0, 0.65, 0.35), if fuse.watched { 1.0e8 } else { 5.0e8 } * size, 0.6);
        for (other, mut chunk) in &mut chunks {
            let away = other.translation - at;
            if chunk.of == own.of && away.length() < 24.0 {
                chunk.throw((away.normalize_or(Vec3::Y) + Vec3::Y * 0.7) * 15.0 * size, dice.ball() * 1.6);
            }
        }
    }
}

/// Tears what the simulation took out of a building out of its model too.
fn blow_open(
    mut commands: Commands,
    mut happened: MessageReader<Happened>,
    root: Res<Root>,
    sim: Res<Sim>,
    mut struck: Query<(Entity, &Struck, &mut Breakable)>,
    standing: Standing,
    mut combat: ResMut<Combat>,
    mut fx: ResMut<Fx>,
) {
    // Everything is whole again when a fight starts over.
    if sim.world.holes.is_empty() {
        for (owner, _, breakable) in &struck {
            for old in &breakable.whole {
                commands.entity(*old).try_insert(Visibility::Inherited);
            }
            commands.entity(owner).despawn();
        }
    }
    let mut new: Vec<(Struck, Breakable)> = Vec::new();
    for Happened(event) in happened.read() {
        let EventKind::WallBroken { hole, way } = event.kind else { continue };
        let (min, max, way) = (vec3(hole.min), vec3(hole.max), vec3(way).normalize_or(Vec3::X));
        let middle = (min + max) / 2.0;
        info!("a hole at {middle:.0}, {:.0} in size, at tick {}", max - min, sim.world.tick);
        let mut dice = Dice(sim.world.tick.wrapping_mul(7919) | 1);
        fx.explosion(middle - way * 5.0, 13.0, &mut dice);
        combat.crumble(middle - way * 7.0, (max - min) / 2.0, way * -70.0, PropKind::Barrier);
        for (index, block) in sim.place().arena().solids.iter().enumerate() {
            let (low, high) = (vec3(block.min), vec3(block.max));
            if high.y <= 5.0 || !(min.cmplt(high).all() && max.cmpgt(low).all()) {
                continue;
            }
            // Where the hole goes all the way to a side, the lump goes past it, or a skin would be left there.
            let past = |inside: Vec3, side: Vec3, more: f32| {
                Vec3::select((inside - side).abs().cmplt(Vec3::splat(0.6)), Vec3::splat(more), Vec3::ZERO)
            };
            let (min, max) = (min + past(min, low, -6.0), max + past(max, high, 6.0));
            let one = (lump((min + max) / 2.0, (max - min) / 2.0, &mut dice), way);
            if let Some((.., mut breakable)) = struck.iter_mut().find(|(_, struck, _)| struck.0 == index) {
                breakable.waiting.push(one);
                continue;
            }
            if let Some((_, breakable)) = new.iter_mut().find(|(struck, _)| struck.0 == index) {
                breakable.waiting.push(one);
                continue;
            }
            // Its models all stand at the middle of its foot.
            let foot = ((low + high) / 2.0).with_y(low.y);
            if let Some(mut breakable) = standing.at(foot) {
                breakable.waiting.push(one);
                new.push((Struck(index), breakable));
            }
        }
    }
    for (struck, breakable) in new {
        commands.spawn((struck, breakable, Transform::default(), Visibility::default(), ChildOf(root.0)));
    }
}
