//! What breaks: containers, fuel tanks, masts and low walls, and the pieces they come apart into.
//!
//! The simulation only says that a prop broke and what went through it. The pieces are for the
//! eye alone, so nothing in the fight can depend on where one lands.

use crate::Draw;
use crate::art::Root;
use crate::combat::Combat;
use crate::hewn::{Hewn, hew};
use crate::replay::Leapt;
use crate::sim::{Happened, Sim, vec3};
use bevy::prelude::*;
use mech_sim::{Place, PropKind};

/// Pieces that can lie about at once. After that the oldest are picked up and used again.
const MOST_PIECES: usize = 700;
/// How many kinds of props there are.
const KINDS: usize = 11;
/// How hard pieces fall, in m/s².
const FALL: f32 = 46.0;

/// A prop that still stands, by its place in the simulation's list.
#[derive(Component)]
pub struct Standing(pub usize);

/// One piece of something broken.
#[derive(Component, Default)]
pub struct Piece {
    /// What it broke off, by its place in the simulation's list, and what that was. The list is another one once
    /// the fight has gone to another place, so the kind can't be looked up there.
    pub of: usize,
    pub kind: Option<PropKind>,
    /// Goes up each time this one is used again.
    pub uses: u32,
    velocity: Vec3,
    /// Which way it turns and how fast, in radians a second.
    spin: Vec3,
    /// Half its size.
    pub half: Vec3,
    moving: bool,
}

#[derive(Resource)]
struct Rubble {
    pieces: Vec<Entity>,
    /// The next one to use, which is the oldest.
    next: usize,
    /// By kind: whole, and scorched.
    paints: [[Handle<StandardMaterial>; 2]; KINDS],
    /// Of what is inside, by kind.
    insides: [Handle<StandardMaterial>; KINDS],
    dice: u32,
    last_tick: u32,
    /// Where what stands was put up.
    place: Option<Place>,
    cube: Handle<Mesh>,
    drum: Handle<Mesh>,
}

impl Rubble {
    /// -1 to 1.
    fn dice(&mut self) -> f32 {
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.dice >> 8) as f32 / 8_388_608.0 - 1.0
    }

    fn scatter(&mut self) -> Vec3 {
        Vec3::new(self.dice(), self.dice(), self.dice())
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build).add_systems(
        Update,
        (put_up, stand_again, hew.run_if(resource_exists::<Root>), react, tumble, rock.run_if(|sim: Res<Sim>| sim.in_space()))
            .chain()
            .in_set(Draw::Effects),
    );
}

fn build(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut matte = |color: Srgba, shade: f32| {
        let base_color = Color::linear_rgb(color.red * shade, color.green * shade, color.blue * shade);
        materials.add(StandardMaterial { base_color, perceptual_roughness: 0.85, ..default() })
    };
    // In the order of the simulation's kinds. Colour says at a glance what will give way.
    let colors = [
        Srgba::rgb(0.32, 0.2, 0.1),
        Srgba::rgb(0.5, 0.07, 0.04),
        Srgba::rgb(0.45, 0.46, 0.5),
        Srgba::rgb(0.42, 0.34, 0.08),
        Srgba::rgb(0.08, 0.3, 0.38),
        Srgba::rgb(0.4, 0.2, 0.08),
        // A ship's sections, which are shown by `descent.rs` in the detailed look.
        Srgba::rgb(0.15, 0.15, 0.17),
        // And what falls out of its roof, which `candlemas.rs` shows.
        Srgba::rgb(0.42, 0.38, 0.33),
        // The houses that a fortress walks over, and the towers beside them.
        Srgba::rgb(0.36, 0.28, 0.23),
        Srgba::rgb(0.33, 0.33, 0.34),
        // What only a blade goes through looks like the place that it is a part of.
        Srgba::rgb(0.2, 0.2, 0.22),
    ];
    let paints = colors.map(|color| [matte(color, 1.0), matte(color, 0.35)]);
    let insides = colors.map(|color| matte(color.mix(&Srgba::rgb(0.2, 0.2, 0.2), 0.7), 0.4));
    let (cube, drum) = (meshes.add(Cuboid::default()), meshes.add(Cylinder::new(0.5, 1.0)));
    let pieces = (0..MOST_PIECES).map(|_| {
        let piece = (Piece::default(), Mesh3d(cube.clone()), MeshMaterial3d(insides[0].clone()));
        commands.spawn((piece, Transform::default(), Visibility::Hidden)).id()
    });
    let pieces = pieces.collect();
    commands.insert_resource(Rubble { pieces, next: 0, paints, insides, dice: 1, last_tick: 0, place: None, cube, drum });
}

/// Puts up what stands in the arena, in place of whatever stood in the last one.
fn put_up(mut commands: Commands, sim: Res<Sim>, mut rubble: ResMut<Rubble>, standing: Query<Entity, With<Standing>>) {
    if rubble.place == Some(sim.place()) {
        return;
    }
    rubble.place = Some(sim.place());
    standing.iter().for_each(|old| commands.entity(old).despawn());
    for (index, prop) in sim.world.arena.props().iter().enumerate() {
        let (min, max) = (vec3(prop.solid.min), vec3(prop.solid.max));
        let mesh = if prop.kind == PropKind::Tank { &rubble.drum } else { &rubble.cube };
        // A hair smaller than it is, so that stacked containers show where one ends.
        let size = max - min - if prop.kind == PropKind::Cargo { 0.25 } else { 0.0 };
        commands.spawn((
            Standing(index),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(rubble.paints[prop.kind as usize][0].clone()),
            Transform::from_translation((min + max) / 2.0).with_scale(size),
        ));
    }
}

/// Puts everything back when the game starts again.
fn stand_again(
    sim: Res<Sim>,
    mut leapt: MessageReader<Leapt>,
    mut rubble: ResMut<Rubble>,
    mut standing: Query<(&Standing, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), Without<Piece>>,
    mut pieces: Query<(&mut Piece, &mut Visibility)>,
) {
    // Whatever lies on the ground falls behind with it when a rocket lifts off.
    let lifts = sim.world.rocket().and_then(|launch| launch.lifted).is_some_and(|tick| rubble.last_tick <= tick);
    if lifts {
        pieces.iter_mut().for_each(|(mut piece, _)| piece.moving = true);
    }
    let again = sim.world.tick < rubble.last_tick || leapt.read().last().is_some();
    rubble.last_tick = sim.world.tick;
    if again || lifts {
        for (Standing(index), mut visibility, _) in &mut standing {
            let broken = sim.world.props.get(*index).is_some_and(|prop| prop.broken);
            visibility.set_if_neq(if broken { Visibility::Hidden } else { Visibility::Inherited });
        }
    }
    if !again {
        return;
    }
    for (Standing(index), _, mut material) in &mut standing {
        material.0 = rubble.paints[sim.world.arena.props()[*index].kind as usize][0].clone();
    }
    for (mut piece, mut visibility) in &mut pieces {
        piece.moving = false;
        *visibility = Visibility::Hidden;
    }
}

fn react(
    mut happened: MessageReader<Happened>,
    sim: Res<Sim>,
    hewn: Res<Hewn>,
    mut rubble: ResMut<Rubble>,
    mut combat: ResMut<Combat>,
    mut standing: Query<(&Standing, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), Without<Piece>>,
    mut pieces: Query<(&mut Piece, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let world = &sim.world;
    for Happened(event) in happened.read() {
        let (prop, way) = match event.kind {
            mech_sim::EventKind::PropHit { prop, .. } => (prop, None),
            // That one falls apart along the cut.
            mech_sim::EventKind::PropBroken { prop, .. } if hewn.has(prop) => {
                let own = standing.iter_mut().find(|(standing, ..)| standing.0 == prop);
                own.into_iter().for_each(|(_, mut visibility, _)| *visibility = Visibility::Hidden);
                continue;
            }
            mech_sim::EventKind::PropBroken { prop, way, .. } => (prop, Some(vec3(way))),
            _ => continue,
        };
        let mech_sim::Prop { kind, solid } = world.arena.props()[prop];
        // They are spawned in order, but nothing promises that a query keeps it.
        let Some((_, mut visibility, mut material)) = standing.iter_mut().find(|(standing, ..)| standing.0 == prop) else {
            continue;
        };
        let Some(way) = way else {
            if world.props[prop].damage * 2 > kind.armor(&world.tuning) {
                material.0 = rubble.paints[kind as usize][1].clone();
            }
            continue;
        };
        *visibility = Visibility::Hidden;
        let (min, max) = (vec3(solid.min), vec3(solid.max));
        let (middle, size) = ((min + max) / 2.0, max - min);
        combat.crumble(middle, size / 2.0, way, kind);
        // A shell or a bolt is fast, but there is little of it.
        let carried = way.clamp_length_max(130.0) * 0.6;
        let count = cuts(kind, size);
        for spot in 0..count.x * count.y * count.z {
            let cell = UVec3::new(spot % count.x, spot / count.x % count.y, spot / count.x / count.y);
            let share = (cell.as_vec3() + 0.5) / count.as_vec3() - 0.5;
            let mut half = size / count.as_vec3() / 2.0 * (0.8 + 0.2 * rubble.scatter());
            // Containers and tanks are hollow: what flies is the walls, torn into plates.
            if matches!(kind, PropKind::Cargo | PropKind::Tank) {
                let wall = share.abs() * Vec3::new(1.0, 0.98, 1.02);
                let side = [wall.x, wall.y, wall.z].iter().position(|out| *out == wall.max_element()).unwrap_or(0);
                half[side] *= 0.25 + 0.1 * rubble.dice();
                half[(side + 1) % 3] *= 1.15;
            }
            // Walls and floors: flat, and no two alike, or a whole house would fly off as a neat stack.
            let mut at = share * size;
            if matches!(kind, PropKind::House | PropKind::Tower) {
                half *= Vec3::new(0.7 + 0.8 * rubble.dice(), 0.25 + 0.7 * rubble.dice(), 0.7 + 0.8 * rubble.dice());
                at += rubble.scatter() * size / count.as_vec3() * 0.6;
            }
            // What went through it takes the near pieces along, and a mast goes over from the top.
            let along = if kind == PropKind::Mast { 0.15 + (share.y + 0.5) * 0.9 } else { 0.7 + 0.3 * rubble.dice() };
            let burst = match kind {
                PropKind::Tank => 46.0,
                // It drops into what is under it.
                PropKind::Crust => 3.0,
                _ => 15.0,
            };
            let out = (share * Vec3::new(1.0, 0.7, 1.0)).normalize_or_zero() + rubble.scatter() * 0.5;
            let velocity = carried * along + out * burst + Vec3::Y * (9.0 + 8.0 * rubble.dice()) * (burst / 15.0).sqrt();
            let spin = rubble.scatter() * (2.0 + velocity.length() * 0.07);
            let entity = rubble.pieces[rubble.next];
            rubble.next = (rubble.next + 1) % rubble.pieces.len();
            let Ok((mut piece, mut transform, mut visibility, mut material)) = pieces.get_mut(entity) else {
                continue;
            };
            *piece = Piece { of: prop, kind: Some(kind), uses: piece.uses + 1, velocity, spin, half, moving: true };
            *transform = Transform::from_translation(middle + at).with_scale(half * 2.0);
            *visibility = Visibility::Inherited;
            material.0 = if spot % 3 == 0 {
                rubble.insides[kind as usize].clone()
            } else {
                rubble.paints[kind as usize][usize::from(kind == PropKind::Tank)].clone()
            };
        }
    }
}

/// How many pieces a prop comes apart into along each side.
fn cuts(kind: PropKind, size: Vec3) -> UVec3 {
    let every = match kind {
        PropKind::Cargo | PropKind::Barrier => 4.0,
        PropKind::Tank => 4.7,
        PropKind::Mast => 6.0,
        PropKind::Crust => 9.0,
        PropKind::Gate => 13.0,
        PropKind::Girder => 8.0,
        PropKind::House => 11.0,
        // Never more than a few dozen, however large it is.
        PropKind::Tower => (size.max_element() / 7.0).max(14.0),
        // It is never broken by what is carried, and drifts off whole.
        PropKind::Section => 200.0,
        PropKind::Spar => 13.0,
    };
    (size / every).round().as_uvec3().max(UVec3::ONE)
}

/// Lets the pieces fly, land, bounce and come to rest on the ground or on a roof.
fn tumble(time: Res<Time>, sim: Res<Sim>, mut pieces: Query<(&mut Piece, &mut Transform)>) {
    let seconds = time.delta_secs().min(0.05);
    if seconds == 0.0 {
        return;
    }
    let solids = &sim.world.arena.solids;
    if sim.in_space() {
        pieces
            .iter_mut()
            .filter(|(piece, _)| piece.moving)
            .for_each(|(mut piece, mut place)| float(&mut piece, &mut place, seconds));
        return;
    }
    for (mut piece, mut transform) in &mut pieces {
        if !piece.moving {
            continue;
        }
        let was = transform.translation;
        piece.velocity.y -= FALL * seconds;
        let mut at = was + piece.velocity * seconds;
        // Lying flat, it is as high as its thinnest side.
        let low = piece.half.min_element();
        let mut floor = sim.world.arena.floor.to_num::<f32>();
        for solid in solids {
            let (min, max) = (vec3(solid.min), vec3(solid.max));
            let over = at.x > min.x && at.x < max.x && at.z > min.z && at.z < max.z;
            if !over || at.y < min.y {
                continue;
            }
            if was.y >= max.y {
                floor = floor.max(max.y);
            } else if at.y < max.y {
                // Into a wall: back off it, slower.
                at = was;
                piece.velocity *= Vec3::new(-0.3, 1.0, -0.3);
            }
        }
        if at.y < floor + low {
            at.y = floor + low;
            let speed = piece.velocity.length();
            piece.velocity *= Vec3::new(0.62, -0.32, 0.62);
            piece.spin *= 0.6;
            if speed < 7.0 {
                piece.moving = false;
                // It ends up on one of its faces and not on an edge.
                let (turn, _) = transform.rotation.to_axis_angle();
                transform.rotation = Quat::from_rotation_y(turn.x * 9.0) * lying(piece.half);
            }
        }
        transform.translation = at;
        if piece.moving {
            transform.rotation = Quat::from_scaled_axis(piece.spin * seconds) * transform.rotation;
        }
    }
}

/// In open space pieces fly apart and then hang there as a slow cloud, turning over.
fn float(piece: &mut Piece, place: &mut Transform, seconds: f32) {
    /// How fast a cloud still drifts once its burst is spent, in metres a second.
    const SLOW: f32 = 5.0;
    let speed = piece.velocity.length();
    if speed > SLOW {
        piece.velocity *= (-0.9 * seconds).exp().max(SLOW / speed);
    }
    piece.spin *= (-0.12 * seconds).exp();
    place.translation += piece.velocity * seconds;
    place.rotation = Quat::from_scaled_axis(piece.spin * seconds) * place.rotation;
}

/// What floats never hangs quite still. It keeps so near to the box that the simulation has for it that
/// nobody can tell.
fn rock(time: Res<Time>, sim: Res<Sim>, mut standing: Query<(&Standing, &mut Transform, &Visibility), Without<Piece>>) {
    let clock = time.elapsed_secs();
    for (Standing(index), mut place, visibility) in &mut standing {
        let Some(prop) = sim.world.arena.props().get(*index).filter(|_| *visibility != Visibility::Hidden) else { continue };
        let wave = |rate: f32, shift: f32| (clock * rate + *index as f32 * shift).sin();
        place.translation = vec3(prop.solid.middle()) + Vec3::Y * wave(0.31, 1.7) * 0.4;
        place.rotation = Quat::from_euler(EulerRot::YXZ, wave(0.17, 2.3) * 0.09, wave(0.23, 1.1) * 0.07, wave(0.19, 3.1) * 0.07);
    }
}

/// The turn that puts a box with these half sizes on its broadest face.
pub fn lying(half: Vec3) -> Quat {
    let low = half.min_element();
    if low == half.y {
        Quat::IDENTITY
    } else if low == half.x {
        Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)
    } else {
        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn pieces_come_to_rest_on_what_is_under_them() {
        let mut app = App::new();
        app.insert_resource(Sim::new(default(), default(), default(), &[default(); 2]))
            .init_resource::<Time>()
            .add_systems(Update, tumble);
        let half = Vec3::new(2.0, 1.0, 0.5);
        let mut drop = |at: Vec3, velocity: Vec3| {
            let piece = Piece { velocity, spin: Vec3::ONE, half, moving: true, ..default() };
            app.world_mut().spawn((piece, Transform::from_translation(at))).id()
        };
        // Onto open ground, onto a roof 95 m up, and against that building's side.
        let landed = [
            (drop(Vec3::new(30.0, 40.0, 440.0), Vec3::X * 40.0), 0.5),
            (drop(Vec3::new(240.0, 120.0, 190.0), Vec3::X * 4.0), 95.5),
            (drop(Vec3::new(200.0, 20.0, 190.0), Vec3::X * 60.0), 0.5),
        ];
        for _ in 0..600 {
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(16));
            app.update();
        }
        for (entity, height) in landed {
            let entity = app.world().entity(entity);
            assert!(!entity.get::<Piece>().unwrap().moving);
            let at = entity.get::<Transform>().unwrap();
            assert_eq!(at.translation.y, height);
            // The thinnest side is up.
            assert!((at.rotation * Vec3::Z).y.abs() > 0.99);
        }
    }
}
