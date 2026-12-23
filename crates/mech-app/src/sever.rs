//! An experiment, only there with `--breaks`: whatever a blade finishes comes apart along the way the blade went, and
//! heavy weapons blast holes into the colony's buildings. Who is destroyed and where a hole is, the simulation says;
//! mech-art cuts the models, and this is what goes between the two.

use crate::art::{Drawn as DrawnMech, Root};
use crate::camera::ChaseCamera;
use crate::combat::Combat;
use crate::firebrand::Edges;
use crate::light;
use crate::look::art_shows;
use crate::rehearse::once;
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use crate::{Draw, Options};
use bevy::camera::primitives::Aabb;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use mech_art::fx::{Dice, Fx};
use mech_art::loose::Loose;
use mech_art::mech::Mech as Body;
use mech_art::severed::{self, Bench, Breakable, Chunk, Drawn, Inside, Insides, Made, Paint, Piece, Severing, Standing, lump};
use mech_art::slice::Plane;
use mech_sim::{EventKind, Place, PropKind, Weapon};

/// Seconds for which the blade's way is followed before the cut is made along it, and that whatever was cut holds
/// together after that: in a fight that goes on, when it is slow, and for a light mech.
const FOLLOWS: [f32; 3] = [0.16, 0.09, 0.0];
const HOLDS: [f32; 3] = [0.3, 0.12, 0.08];
/// How slow everything is when the player cuts somebody down or is, and for how long, in seconds of a clock on the wall.
const SLOW: f32 = 0.2;
const SLOW_FOR: f32 = 2.7;
/// Seconds after it fell apart that what is left of the core goes up.
const GOES_UP: f32 = 1.25;

/// Whom a blade has cut down.
#[derive(Resource, Default)]
pub struct Severed {
    /// In this frame, and by whom.
    fresh: Vec<(usize, usize)>,
    /// Seconds for which it is still slow.
    slow: f32,
    /// What the camera looks at in that time, and from where.
    view: Option<(Vec3, Vec3)>,
}

impl Severed {
    /// Whether the camera is on a cut.
    pub fn is_shown(&self) -> bool {
        self.view.is_some()
    }

    /// Whether it was in this frame. It has no explosion then, and keeps its scars.
    pub fn just_now(&self, unit: usize) -> bool {
        self.fresh.iter().any(|(who, _)| *who == unit)
    }
}

/// Ties what is being cut to who did it.
#[derive(Component)]
struct Cutting {
    by: usize,
    middle: Vec3,
    /// 0 in a fight that goes on, 1 when it is slow, and 2 for a light mech.
    kind: usize,
}

/// Goes up in a moment.
#[derive(Component)]
struct Fuse {
    left: f32,
    size: f32,
}

/// Which of the arena's blocks this is, by its place in the list that the arena began with.
#[derive(Component)]
struct Struck(usize);

pub fn plugin(app: &mut App) {
    app.init_resource::<Severed>();
    if !app.world().resource::<Options>().breaks {
        return;
    }
    app.add_systems(PreUpdate, allow)
        .add_systems(Update, rehearse.run_if(resource_exists_and_changed::<Root>))
        .add_systems(Update, (decide, slow_down).chain().before(Draw::Mech))
        .add_systems(
            Update,
            (
                (take_apart, blow_open, watch).chain().after(Draw::Camera).before(Draw::Effects),
                (aim, light_fuses, go_up).chain().in_set(Draw::Hud),
            )
                .run_if(resource_exists::<Root>)
                .run_if(art_shows),
        );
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

fn decide(mut severed: ResMut<Severed>, mut happened: MessageReader<Happened>, sim: Res<Sim>) {
    severed.fresh.clear();
    let mut cut = Vec::new();
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::Hit { weapon: Weapon::Blade | Weapon::Crescent, by, .. } => cut.push((event.mech, by)),
            EventKind::Destroyed { by } if event.mech < sim.world.first_fixture() && cut.contains(&(event.mech, by)) => {
                severed.fresh.push((event.mech, by));
                info!("a blade cut {} down at tick {}", event.mech, sim.world.tick);
                if sim.world.is_mech(event.mech) && (event.mech == PLAYER || by == PLAYER) {
                    severed.slow = SLOW_FOR;
                }
            }
            _ => {}
        }
    }
}

/// Time nearly stands still, and picks up again.
fn slow_down(mut severed: ResMut<Severed>, real: Res<Time<Real>>, mut time: ResMut<Time<Virtual>>) {
    if severed.slow <= 0.0 {
        return;
    }
    severed.slow -= real.delta_secs();
    // Slowest until the cut is made, a little faster while the halves slide apart, and then as always.
    let apart = ((SLOW_FOR - severed.slow - 1.0) / 0.5).clamp(0.0, 1.0);
    let back = (1.0 - severed.slow / 0.45).clamp(0.0, 1.0);
    let slow = SLOW + 0.25 * apart;
    time.set_relative_speed(slow + (1.0 - slow) * back * back);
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
            }
        };
        own.iter().map(piece).collect()
    }
}

/// Puts what is to be cut in the place of whoever was cut down.
fn take_apart(
    mut commands: Commands,
    mut severed: ResMut<Severed>,
    root: Res<Root>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    loose: Res<Loose>,
    mut bench: Bench,
    made: Made,
    bodies: Query<(&DrawnMech, &Body)>,
    troops: Troops,
) {
    let mechs = sim.world.mechs.len();
    for (unit, by) in severed.fresh.clone() {
        let light = !sim.world.is_mech(unit);
        let pieces = if light {
            troops.pieces(unit - mechs)
        } else {
            let Some((_, body)) = bodies.iter().find(|(drawn, _)| drawn.mech == unit) else { continue };
            made.pieces(body)
        };
        let ShownPlace { position, velocity } = ShownPlace::of(&shown, unit);
        let owner = severed::begin(&mut commands, &mut bench, root.0, pieces, velocity * 0.15);
        let middle = position + Vec3::Y * if light { 5.5 } else { 9.5 };
        let kind = if light { 2 } else { usize::from(severed.slow > 0.0) };
        commands.entity(owner).insert(Cutting { by, middle, kind });
        if kind == 1 {
            severed.view = Some((middle, place_to_look(middle, ShownPlace::of(&shown, by).position, &loose)));
        }
    }
}

/// From the side, a little behind whoever struck, and not from inside a building.
fn place_to_look(middle: Vec3, from: Vec3, loose: &Loose) -> Vec3 {
    let on = (middle - from).with_y(0.0).normalize_or(Vec3::X);
    let free = |eye: &Vec3| {
        (0..=12).all(|step| {
            let at = middle.lerp(*eye, step as f32 / 12.0);
            let inside = |(low, high): &(Vec3, Vec3)| at.cmpgt(*low - 1.5).all() && at.cmplt(*high + 1.5).all();
            at.y > loose.floor + 1.0 && !loose.solids().iter().any(inside)
        })
    };
    let turned = |turn: f32| middle + Quat::from_rotation_y(turn) * -on * 25.0 + Vec3::Y * 3.0;
    let mut turns = [1.1, -1.1, 0.7, -0.7, 1.6, -1.6, 0.3, 2.3, -2.3, 3.1].map(turned).into_iter();
    turns.find(free).unwrap_or(middle - on * 14.0 + Vec3::Y * 10.0)
}

/// While it is slow the camera shows the cut.
fn watch(mut severed: ResMut<Severed>, camera: Single<&mut Transform, With<ChaseCamera>>) {
    let Some((at, eye)) = severed.view else { return };
    if severed.slow <= 0.0 {
        severed.view = None;
        return;
    }
    let into = ((SLOW_FOR - severed.slow) / 0.3).clamp(0.0, 1.0);
    let back = (severed.slow / 0.45).clamp(0.0, 1.0);
    let smooth = |share: f32| share * share * (3.0 - 2.0 * share);
    let share = smooth(into) * smooth(back);
    // It drifts round a little, or it would look like a still.
    let round = Quat::from_rotation_y((SLOW_FOR - severed.slow) * 0.07);
    let eye = at + round * (eye - at);
    let mut camera = camera.into_inner();
    let there = Transform::from_translation(eye).looking_at(at - Vec3::Y * 1.5, Vec3::Y);
    camera.translation = camera.translation.lerp(there.translation, share);
    camera.rotation = camera.rotation.slerp(there.rotation, share);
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
        if severing.is_cut() || severing.age() < FOLLOWS[cutting.kind] {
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
        let reach = if cutting.kind == 2 { 1.2 } else { 2.6 };
        let off = out.dot(at - cutting.middle).clamp(-reach, reach);
        let plane = Plane::new(cutting.middle + out * off, out);
        severing.along(plane, swing, HOLDS[cutting.kind]);
        // Sparks all along it, the way the blade went.
        let along = out.cross(on).normalize_or(Vec3::X);
        for step in 0..if cutting.kind == 2 { 24 } else { 110 } {
            let place = plane.at + along * combat.dice() * 5.0 + on * combat.dice() * 3.0;
            let away = swing * (30.0 + 45.0 * combat.dice().abs()) + combat.scatter() * 16.0;
            let color = if step % 3 == 0 { Vec3::new(6.0, 5.0, 3.6) } else { Vec3::new(5.0, 1.9, 0.5) };
            let life = 0.5 + 0.35 * combat.dice();
            combat.add(crate::combat::Particle { drag: 1.6, fall: 40.0, ..crate::combat::spark(place, away, life, 0.3, color) });
        }
    }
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
        let light = cuts.get(of).is_ok_and(|cutting| cutting.kind == 2);
        commands.entity(entity).insert(Fuse { left: if light { 0.6 } else { GOES_UP }, size: if light { 0.4 } else { 1.0 } });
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
        fx.explosion(at, 17.0 * size, &mut dice);
        combat.explode(at, 3.2 * size, Vec3::new(3.0, 1.6, 0.8));
        combat.flash(at, Vec3::new(1.0, 0.65, 0.35), 5.0e8 * size, 0.6);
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
