//! The placeholder mech: plain blocks on joints, moved so that they read as many tons.
//!
//! The simulation decides where the mech is. This decides how its body takes it: it leans into
//! thrust and sways past, sinks into landings, braces to charge, and swings its two back engines
//! to push the way it is going. It can be swapped for a real model without touching anything else.

use crate::Draw;
use crate::grab;
use crate::look::Plain;
use crate::sim::{CREW, Fight, Happened, Shown, ShownMech, Sim};
use crate::view_tuning::ViewTuning;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use mech_sim::{EventKind, Slot, Weapon};
use std::f32::consts::{PI, TAU};

/// Hip joint to knee, and knee to ankle.
const THIGH: f32 = 3.8;
const SHIN: f32 = 3.6;
const ANKLE: f32 = 0.9;
/// The hips' height standing.
const HIPS: f32 = 8.1;
/// Where the exhaust leaves an engine, along it.
const NOZZLE: f32 = 5.0;

/// A joint or flame, and which mech it belongs to.
#[derive(Component)]
struct PartOf(usize, Part);

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Root,
    Hips,
    Chest,
    Head,
    /// These come in pairs: -1 is left, 1 is right.
    Arm(f32),
    Forearm(f32),
    Engine(f32),
    Thigh(f32),
    Shin(f32),
    Foot(f32),
    /// The blue flame, its white core, and the afterburner's.
    Flame,
    Core,
    Burn,
}

/// What each mech's back engines are doing, for the effects, in the simulation's order.
#[derive(Resource, Default)]
pub struct Engines(pub Vec<MechEngines>);

#[derive(Clone, Default)]
pub struct MechEngines {
    /// The way the exhaust goes, in the world.
    pub exhaust: Vec3,
    /// The way that it would go if the engines could swing round to anything.
    pub push: Vec3,
    /// 0 is out, 1 is the burst that a dash begins with, and an afterburner goes past that.
    pub level: f32,
    /// How much of the afterburner's flame shows.
    pub burn: f32,
    /// How much of that is blown ahead, to fly backward.
    pub astern: f32,
    pub nozzles: [Vec3; 2],
    /// How far the body leans forward and to its right, in radians.
    pub lean: Vec2,
    /// How far it lies back so that they can blow ahead under it, 0 to 1.
    pub recline: f32,
}

/// A value that is pulled to its target and carries on past it, as something heavy does.
#[derive(Default)]
struct Spring {
    at: f32,
    speed: f32,
}

impl Spring {
    fn step(&mut self, target: f32, hertz: f32, damping: f32, seconds: f32) {
        // Short steps, so that a slow frame doesn't make it blow up.
        let steps = (seconds / 0.004).ceil().max(1.0);
        let step = seconds / steps;
        let stiffness = hertz * TAU;
        for _ in 0..steps as u32 {
            let pull = (target - self.at) * stiffness * stiffness - 2.0 * damping * stiffness * self.speed;
            self.speed += pull * step;
            self.at += self.speed * step;
        }
    }
}

/// How each mech's body is held.
#[derive(Resource, Default)]
struct Poses(Vec<Pose>);

/// How one body is held, carried from frame to frame.
#[derive(Default)]
struct Pose {
    lean_forward: Spring,
    lean_right: Spring,
    squat: Spring,
    /// How far the chest is bent back, or forward for less than 0, toward whom it fights.
    bow: f32,
    arms: Spring,
    hips_turn: f32,
    /// Each foot, forward of and below its hip joint.
    feet: [Vec2; 2],
    stride: f32,
    last_velocity: Vec3,
    push: Vec3,
    flicker: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Poses>()
        .init_resource::<Engines>()
        .add_systems(Startup, build)
        .add_systems(Update, (recruit, animate).chain().in_set(Draw::Mech));
}

/// Only how two bodies move, for a test without a window: what comes of it is in [`Engines`].
#[cfg(test)]
pub(crate) fn rehearse(app: &mut App) {
    let two = || [Pose::default(), Pose::default()].into();
    app.insert_resource(Poses(two())).add_systems(Update, animate.after(crate::sim::show).in_set(Draw::Mech));
}

/// What the blocks of a body are made of, for each side, and its flames.
#[derive(Resource)]
struct Blocks {
    paints: [Paint; 2],
    cube: Handle<Mesh>,
    cone: Handle<Mesh>,
    flames: [(Part, Handle<StandardMaterial>); 3],
}

struct Paint {
    light: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    visor: Handle<StandardMaterial>,
}

fn build(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let cube = meshes.add(Cuboid::default());
    let metal = |color| StandardMaterial { base_color: color, perceptual_roughness: 0.55, metallic: 0.2, ..default() };
    let lamp = |color: LinearRgba| StandardMaterial { base_color: color.into(), unlit: true, ..default() };
    // Pale is the player's side, rust red is the other.
    let ours = Paint {
        light: materials.add(metal(Color::srgb(0.72, 0.734, 0.763))),
        dark: materials.add(metal(Color::srgb(0.22, 0.224, 0.233))),
        visor: materials.add(lamp(LinearRgba::rgb(0.3, 3.0, 2.2))),
    };
    let theirs = Paint {
        light: materials.add(metal(Color::srgb(0.56, 0.2, 0.15))),
        dark: materials.add(metal(Color::srgb(0.17, 0.14, 0.14))),
        visor: materials.add(lamp(LinearRgba::rgb(3.6, 1.1, 0.2))),
    };
    let mut flame = |color: LinearRgba| {
        materials.add(StandardMaterial {
            base_color: color.into(),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            ..default()
        })
    };
    let flames = [
        (Part::Flame, flame(LinearRgba::rgb(0.25, 0.9, 3.2))),
        (Part::Core, flame(LinearRgba::rgb(3.0, 3.6, 4.5))),
        (Part::Burn, flame(LinearRgba::rgb(5.0, 1.7, 0.45))),
    ];
    // A cone 1 m long with its base at the nozzle, pointing the way the exhaust goes.
    let cone = Cone { radius: 1.0, height: 1.0 }.mesh().resolution(20).build();
    let cone = meshes.add(cone.rotated_by(Quat::from_rotation_x(PI / 2.0)).translated_by(Vec3::Z * 0.5));

    commands.insert_resource(Blocks { paints: [ours, theirs], cube, cone, flames });
}

/// Puts bodies together for everybody who hasn't one, and all of them again if the sides are not the same
/// as before.
fn recruit(
    mut commands: Commands,
    sim: Res<Sim>,
    blocks: Res<Blocks>,
    mut poses: ResMut<Poses>,
    mut engines: ResMut<Engines>,
    old: Query<(Entity, &PartOf)>,
    mut fought: Local<Option<Fight>>,
) {
    let fight = sim.fight();
    if *fought == Some(fight) {
        return;
    }
    *fought = Some(fight);
    let count = fight.crew().max(CREW);
    poses.0.resize_with(count, default);
    engines.0.resize_with(count, default);
    old.iter().filter(|(_, part)| part.1 == Part::Root).for_each(|(root, _)| commands.entity(root).despawn());
    for mech in 0..count {
        build_one(&mut commands, mech, &blocks.paints[fight.role(mech).side], &blocks);
    }
}

fn build_one(commands: &mut Commands, mech: usize, paint: &Paint, blocks: &Blocks) {
    let Blocks { cube, cone, flames, .. } = blocks;
    let mut joint = |parent: Option<Entity>, part: Part, at: Vec3, blocks: &[(Vec3, Vec3, &Handle<StandardMaterial>)]| {
        let mut entity = commands.spawn((PartOf(mech, part), Transform::from_translation(at), Visibility::default()));
        match parent {
            Some(parent) => entity.insert(ChildOf(parent)),
            None => entity.insert(Plain),
        };
        entity.with_children(|joint| {
            for &(middle, size, material) in blocks {
                joint.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(middle).with_scale(size),
                ));
            }
        });
        entity.id()
    };
    let v = Vec3::new;
    let Paint { light, dark, visor } = paint;
    let root = joint(None, Part::Root, Vec3::ZERO, &[]);
    let hips = joint(
        Some(root),
        Part::Hips,
        v(0.0, HIPS, 0.0),
        &[(v(0.0, 0.2, 0.0), v(3.0, 1.6, 2.2), dark), (v(0.0, -0.4, -1.0), v(1.3, 1.8, 0.7), light)],
    );
    let chest = joint(
        Some(hips),
        Part::Chest,
        v(0.0, 1.1, 0.0),
        &[
            (v(0.0, 0.7, 0.0), v(2.6, 1.6, 2.0), dark),
            (v(0.0, 2.9, -0.1), v(4.8, 3.2, 3.2), light),
            (v(0.0, 3.2, -1.9), v(2.2, 1.6, 0.8), dark),
        ],
    );
    joint(
        Some(chest),
        Part::Head,
        v(0.0, 4.6, -0.2),
        &[(v(0.0, 0.9, 0.0), v(1.5, 1.7, 1.8), light), (v(0.0, 1.0, -0.95), v(1.2, 0.35, 0.15), visor)],
    );
    let engines = [-1.0, 1.0].map(|side| {
        let arm = joint(
            Some(chest),
            Part::Arm(side),
            v(3.5 * side, 3.6, 0.0),
            &[(v(0.4 * side, 0.2, 0.0), v(2.2, 2.4, 2.8), light), (v(0.1 * side, -1.9, 0.0), v(1.3, 2.6, 1.4), dark)],
        );
        joint(
            Some(arm),
            Part::Forearm(side),
            v(0.1 * side, -3.3, 0.0),
            &[(v(0.0, -1.6, 0.0), v(1.7, 3.4, 1.9), light), (v(0.0, -3.7, 0.0), v(1.1, 1.0, 1.2), dark)],
        );
        let engine = joint(
            Some(chest),
            Part::Engine(side),
            v(2.0 * side, 3.7, 2.3),
            &[
                (v(0.0, 0.0, 1.5), v(2.6, 2.6, 4.6), light),
                (v(0.0, 0.0, 4.2), v(2.1, 2.1, 1.4), dark),
                (v(0.0, 1.5, 1.2), v(0.5, 1.2, 3.0), dark),
            ],
        );
        let thigh = joint(
            Some(hips),
            Part::Thigh(side),
            v(1.6 * side, -0.1, 0.0),
            &[(v(0.1 * side, -1.8, 0.0), v(1.7, 3.6, 2.0), light)],
        );
        let shin = joint(
            Some(thigh),
            Part::Shin(side),
            v(0.0, -THIGH, 0.0),
            &[(v(0.1 * side, -1.7, 0.1), v(1.9, 3.7, 2.2), light), (v(0.1 * side, 0.0, -1.0), v(1.4, 1.3, 0.8), dark)],
        );
        joint(Some(shin), Part::Foot(side), v(0.0, -SHIN, 0.0), &[(v(0.1 * side, -0.45, -0.6), v(2.0, 0.9, 4.0), dark)]);
        engine
    });
    for engine in engines {
        for (part, material) in flames {
            let at = Transform::from_xyz(0.0, 0.0, NOZZLE - 0.2);
            commands.spawn((
                PartOf(mech, *part),
                Mesh3d(cone.clone()),
                MeshMaterial3d(material.clone()),
                at,
                NotShadowCaster,
                ChildOf(engine),
            ));
        }
    }
}

/// Two bones reaching from the hip to `foot`, forward and down of it: the thigh's swing forward
/// and the knee's bend back.
fn leg(foot: Vec2) -> (f32, f32) {
    let length = foot.length().clamp(1.5, THIGH + SHIN - 0.02);
    let inside =
        |near: f32, far: f32| ((near * near + length * length - far * far) / (2.0 * near * length)).clamp(-1.0, 1.0).acos();
    let (hip, ankle) = (inside(THIGH, SHIN), inside(SHIN, THIGH));
    (foot.x.atan2(foot.y) + hip, -(hip + ankle))
}

/// Where every joint of one body goes this frame.
struct Joints {
    at: Vec3,
    /// 1, or nearly nothing while it is destroyed.
    size: f32,
    root: Quat,
    hips: Quat,
    chest: Quat,
    head: Quat,
    arms: f32,
    engine: Quat,
    /// Each leg's swing at the hip and bend at the knee.
    legs: [(f32, f32); 2],
    /// How far each foot points down from level.
    point: f32,
    squat: f32,
    flame: Vec3,
    core: Vec3,
    burn: Vec3,
}

fn animate(
    time: Res<Time>,
    view: Res<ViewTuning>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    mut happened: MessageReader<Happened>,
    mut poses: ResMut<Poses>,
    mut engines: ResMut<Engines>,
    mut parts: Query<(&PartOf, &mut Transform)>,
) {
    if time.delta_secs() == 0.0 {
        return;
    }
    let happened: Vec<mech_sim::Event> = happened.read().map(|Happened(event)| *event).collect();
    let bodies = poses.0.iter_mut().zip(&mut engines.0).zip(&shown.0[..sim.world.mechs.len()]).enumerate();
    let bodies: Vec<Joints> = bodies
        .map(|(mech, ((pose, engines), shown))| {
            let events = happened.iter().filter(|event| event.mech == mech).map(|event| event.kind);
            hold(mech, &time, &view, &sim, shown, events, pose, engines)
        })
        .collect();
    for (PartOf(mech, part), mut transform) in &mut parts {
        match bodies.get(*mech) {
            Some(joints) => joints.place(*part, &mut transform),
            // Nobody drives it at the moment.
            None if *part == Part::Root => transform.scale = Vec3::ZERO,
            None => {}
        }
    }
}

impl Joints {
    fn place(&self, part: Part, transform: &mut Transform) {
        let side = |side: f32| usize::from(side > 0.0);
        let x = Quat::from_rotation_x;
        match part {
            Part::Root => *transform = Transform { translation: self.at, rotation: self.root, scale: Vec3::splat(self.size) },
            Part::Hips => {
                transform.translation.y = HIPS - self.squat;
                transform.rotation = self.hips;
            }
            Part::Chest => transform.rotation = self.chest,
            Part::Head => transform.rotation = self.head,
            Part::Arm(of) => transform.rotation = Quat::from_rotation_z(0.1 * of) * x(self.arms),
            Part::Forearm(_) => transform.rotation = x(0.5),
            Part::Engine(_) => transform.rotation = self.engine,
            Part::Thigh(of) => transform.rotation = Quat::from_rotation_z(0.05 * of) * x(self.legs[side(of)].0),
            Part::Shin(of) => transform.rotation = x(self.legs[side(of)].1),
            Part::Foot(of) => {
                let (swing, bend) = self.legs[side(of)];
                transform.rotation = x(self.point - swing - bend);
            }
            Part::Flame => transform.scale = self.flame,
            Part::Core => transform.scale = self.core,
            Part::Burn => transform.scale = self.burn,
        }
    }
}

/// Moves one body's pose on to this frame, and works out its joints.
fn hold(
    index: usize,
    time: &Time,
    view: &ViewTuning,
    sim: &Sim,
    shown: &ShownMech,
    events: impl Iterator<Item = EventKind>,
    pose: &mut Pose,
    engines: &mut MechEngines,
) -> Joints {
    let seconds = time.delta_secs();
    let mech = &sim.world.mechs[index];
    let tuning = sim.world.tuning_of(index);
    let boost_speed = tuning.boost_speed.to_num::<f32>().max(1.0);
    let ease = |rate: f32| 1.0 - (-rate * seconds).exp();
    let facing = Quat::from_rotation_y(shown.body_yaw);
    // In the body's own terms: x right, z back.
    let local = |world: Vec3| facing.inverse() * world;

    let velocity = shown.velocity;
    pose.push = pose.push.lerp((velocity - pose.last_velocity) / seconds, ease(14.0));
    pose.last_velocity = velocity;
    let push = local(pose.push).clamp_length_max(700.0);
    let going = local(velocity);
    let speed = velocity.xz().length();
    let quick = local(crate::sim::vec3(mech.dash_way())).with_y(0.0);
    let burning = mech.burn_ticks > 0;
    let charge: f32 = if mech.charging { mech.charge.to_num() } else { 0.0 };
    let thrust: f32 = mech.thrust.to_num();

    for event in events {
        match event {
            EventKind::Landed { speed } => pose.squat.speed += speed.to_num::<f32>() * 0.4 * view.squat,
            EventKind::Jumped => pose.squat.speed -= 9.0 * view.squat,
            EventKind::Vaulted => pose.squat.speed -= 6.0 * view.squat,
            // The engines go before the body does: it whips back, then catches up.
            // The harder they go, the further.
            EventKind::Afterburner { charge } => {
                let hard = charge.to_num::<f32>().powi(2);
                pose.lean_forward.speed -= (4.4 + 3.6 * hard) * view.lean;
                pose.squat.speed -= 6.0 * hard * view.squat;
            }
            EventKind::WellTimed => pose.lean_forward.speed -= 5.0 * view.lean,
            EventKind::QuickBoost { .. } => {
                pose.lean_forward.speed += quick.z * 3.0 * view.lean;
                pose.lean_right.speed -= quick.x * 3.0 * view.lean;
            }
            // Thrown round, it whips over to the other side.
            EventKind::Reversed { .. } => {
                pose.lean_forward.speed -= quick.z * 4.5 * view.lean;
                pose.lean_right.speed += quick.x * 4.5 * view.lean;
                pose.squat.speed += 6.0 * view.squat;
            }
            EventKind::HitWall { .. } => pose.lean_forward.speed += 9.0 * view.lean,
            // The cannon kicks its shoulder back.
            EventKind::Launched { weapon: Weapon::Cannon, .. } => pose.lean_forward.speed -= 3.2 * view.lean,
            EventKind::Launched { weapon: Weapon::Rotary, .. } => pose.lean_forward.speed -= 0.4 * view.lean,
            EventKind::Launched { weapon: Weapon::Slug, .. } => pose.lean_forward.speed -= 1.9 * view.lean,
            EventKind::Launched { weapon: Weapon::Shell, .. } => pose.lean_forward.speed -= 5.5 * view.lean,
            // Of each of its slugs.
            EventKind::Launched { weapon: Weapon::Scatter, .. } => pose.lean_forward.speed -= 0.45 * view.lean,
            EventKind::Launched { weapon: Weapon::Cluster, .. } => pose.lean_forward.speed -= 4.2 * view.lean,
            EventKind::Launched { weapon: Weapon::Rocket, .. } => pose.lean_forward.speed -= 0.35 * view.lean,
            EventKind::Leapt { .. } => pose.lean_forward.speed += 6.0 * view.lean,
            EventKind::Hammered { .. } => {
                pose.lean_forward.speed -= 7.0 * view.lean;
                pose.squat.speed += 8.0 * view.squat;
            }
            EventKind::Lobbed { .. } => pose.squat.speed += 5.0 * view.squat,
            EventKind::Launched { weapon: Weapon::Missile, .. } => pose.squat.speed += 1.2 * view.squat,
            EventKind::BeamFired if mech.loadout.weapon(Slot::RightHand) == Weapon::Swell => {
                pose.lean_forward.speed -= 9.0 * view.lean;
                pose.squat.speed += 7.0 * view.squat;
            }
            EventKind::BeamFired => pose.lean_forward.speed -= 5.0 * view.lean,
            EventKind::TwinFired { .. } => pose.lean_forward.speed -= 2.2 * view.lean,
            EventKind::Launched { weapon: Weapon::Ward, .. } => pose.lean_forward.speed -= 6.0 * view.lean,
            EventKind::Swallowed { .. } => pose.lean_forward.speed -= 0.6 * view.lean,
            EventKind::Stopped { .. } => pose.lean_forward.speed += 1.5 * view.lean,
            EventKind::ShieldBroken { .. } => pose.lean_forward.speed -= 6.0 * view.lean,
            EventKind::Released { .. } => pose.squat.speed += 1.6 * view.squat,
            EventKind::Core { .. } => pose.squat.speed += 9.0 * view.squat,
            EventKind::Pierced { .. } => pose.lean_forward.speed -= 8.0 * view.lean,
            EventKind::Needled { sharp, .. } => pose.lean_forward.speed -= if sharp { 4.0 } else { 2.2 } * view.lean,
            EventKind::Braced => pose.squat.speed += 4.0 * view.squat,
            EventKind::Hit { weapon: Weapon::Beam | Weapon::Coil | Weapon::Twin | Weapon::Fan | Weapon::Swell, .. } => {
                pose.lean_forward.speed -= 0.3 * view.lean
            }
            EventKind::Hit { damage, .. } => {
                pose.lean_forward.speed -= (damage.to_num::<f32>() * 0.02).min(3.0) * view.lean;
                pose.squat.speed += (damage.to_num::<f32>() * 0.05).min(6.0) * view.squat;
            }
            EventKind::Reprisal => pose.squat.speed += 9.0 * view.squat,
            EventKind::Launched { weapon: Weapon::Spear, .. } => pose.lean_forward.speed -= 0.3 * view.lean,
            EventKind::Rammed { .. } => pose.lean_forward.speed += 7.0 * view.lean,
            EventKind::Staggered => {
                pose.lean_forward.speed -= 6.0 * view.lean;
                pose.squat.speed += 16.0 * view.squat;
            }
            _ => {}
        }
    }

    // Lean the way it pushes, and a little the way it is going.
    let mut forward = -push.z / 420.0 - going.z / boost_speed * 0.2;
    let mut right = push.x / 420.0 + going.x / boost_speed * 0.16;
    if burning {
        let level = if mech.grab.locked_with().is_some() { 0.8 } else { velocity.xz().length() / velocity.length().max(1.0) };
        forward = 0.95 * level;
        right *= 0.5;
    } else if mech.braced() {
        forward = 0.18 + 0.24 * charge;
    } else if mech.quick_ticks > 0 || mech.commit.runs() {
        forward = -quick.z * 0.42;
        right = quick.x * 0.42;
    } else if mech.gliding {
        // Nothing pushes: it hangs loose, whichever way it faces.
        forward = -going.z / boost_speed * 0.06;
        right = going.x / boost_speed * 0.06;
    } else if mech.dash_ticks > 0 {
        // Lying into it for as long as it burns, and further into a curve or a reversal.
        forward = -quick.z * 0.5 - push.z / 1_100.0;
        right = quick.x * 0.4 + push.x / 1_100.0;
    }
    pose.lean_forward.step(forward.clamp(-0.7, 1.0) * view.lean, view.lean_rate, view.lean_settle, seconds);
    pose.lean_right.step(right.clamp(-0.6, 0.6) * view.lean, view.lean_rate, view.lean_settle, seconds);

    let skating = mech.grounded && (thrust > 0.15 || speed > 30.0) && !mech.braced();
    let crouch = if mech.braced() {
        1.2 + 1.5 * charge
    } else if skating {
        0.9
    } else {
        0.15
    };
    pose.squat.step(crouch, 1.9, 0.5, seconds);
    pose.squat.at = pose.squat.at.clamp(-0.2, 4.6);

    // The hips turn part of the way toward where it is going, and the chest turns back.
    let heading = if speed > 4.0 {
        // Going backward it faces away from where it is going.
        let sign = if going.z > 1.0 { -1.0 } else { 1.0 };
        (-going.x * sign).atan2(-going.z * sign).clamp(-0.8, 0.8)
    } else {
        0.0
    };
    pose.hips_turn += (heading - pose.hips_turn) * ease(7.0);

    // Feet, as forward of and below the hip joint.
    let down = HIPS - 0.1 - ANKLE - pose.squat.at;
    pose.stride = (pose.stride + speed * seconds / 7.5 * PI).rem_euclid(TAU);
    let walk = (speed / 20.0).min(1.0);
    for (index, foot) in pose.feet.iter_mut().enumerate() {
        let left = index == 0;
        let phase = pose.stride + if left { 0.0 } else { PI };
        let target = if burning {
            Vec2::new(if left { -3.4 } else { -4.3 }, 5.6)
        } else if !mech.grounded {
            let trail = (going.z / boost_speed).clamp(-1.0, 1.0) * 1.6;
            Vec2::new(trail + if left { 0.9 } else { -1.3 }, if left { 6.1 } else { 6.9 })
        } else if mech.braced() || skating {
            Vec2::new(if left { 1.7 } else { -2.1 }, down)
        } else {
            Vec2::new(phase.sin() * 2.6 * walk, down - phase.cos().max(0.0) * 1.5 * walk)
        };
        // A stride has to keep up with the ground; everything else takes its time.
        let rate = if mech.grounded { 22.0 } else { 7.0 };
        *foot += (target - *foot) * ease(rate);
    }

    // Arms ahead for whom it is about to hit, or holds, and up in the air for whoever is held.
    let grabs = if mech.grab.holds().or(mech.grab.locked_with()).is_some() { 1.0 } else { grab::reaches(&sim.world, index) };
    let held = mech.grab.held_by().is_some() || mech.grab.thrown();
    let swing = if grabs > 0.0 || held {
        1.5
    } else if burning {
        -1.15
    } else {
        -0.35 * thrust - 0.25 * charge
    } + (push.z / 500.0).clamp(-0.5, 0.5);
    pose.arms.step(swing, 1.3, 0.4, seconds);

    // Each part of the body takes a share of the lean, from the feet up.
    let (lean_forward, lean_right) = (pose.lean_forward.at, pose.lean_right.at);
    let tremble = charge * charge * 0.012 * (time.elapsed_secs() * 71.0).sin();
    let root = facing * Quat::from_rotation_z(-lean_right * 0.55) * Quat::from_rotation_x(-lean_forward * 0.6);
    let hips = Quat::from_rotation_y(pose.hips_turn);
    let chest = Quat::from_rotation_y(-pose.hips_turn)
        * Quat::from_rotation_z(-lean_right * 0.45 + tremble)
        * Quat::from_rotation_x(-lean_forward * 0.4);
    // It bends to whom it has locked, and most of all to somebody below.
    let mark = mech.lock_target.filter(|_| mech.locked && !burning).map(|target| sim.world.unit(target.into()).middle());
    let rise = mark.map_or(0.0, |mark| {
        let way = crate::sim::vec3(mark) - crate::sim::vec3(mech.middle());
        way.y.atan2(way.xz().length().max(1.0))
    });
    pose.bow += ((rise * 0.6).clamp(-0.85, 0.45) - pose.bow) * ease(7.0);
    let chest = chest * Quat::from_rotation_x(pose.bow);
    let chest_world = root * hips * chest;

    engines.astern = sim.world.burns_astern(index).to_num();
    let astern = engines.astern > 0.0;
    let Blow { push, exhaust, level, recline } = if astern {
        let ahead = (facing * Vec3::new(0.0, -0.3, -1.0)).normalize();
        Blow { push: ahead, exhaust: ahead, level: 0.4 + 1.1 * engines.astern, recline: 0.0 }
    } else {
        exhaust(mech, sim.in_space(), velocity, pose.push, charge, facing)
    };
    // The engines swing round to it. A dash can't wait for that, so they nearly snap.
    let rate = if mech.quick_ticks > 0 || mech.quick_windup > 0 || mech.commit.runs() {
        45.0
    } else if mech.dash_ticks > 0 {
        26.0
    } else {
        11.0
    };
    engines.exhaust = engines.exhaust.lerp(exhaust, ease(rate)).normalize_or(exhaust);
    engines.push = engines.push.lerp(push, ease(rate)).normalize_or(push);
    engines.recline = recline;
    // Nobody who is held or thrown has any say in it.
    let level = if held { level.min(0.05) } else { level };
    let rise = if level > engines.level { 28.0 } else { 7.0 };
    engines.level += (level - engines.level) * ease(rise);
    let burns = burning || astern;
    engines.burn += (f32::from(u8::from(burns)) - engines.burn) * ease(if burns { 30.0 } else { 5.0 });
    engines.lean = Vec2::new(lean_forward, lean_right);
    let engine = chest_world.inverse() * Quat::from_rotation_arc(Vec3::Z, engines.exhaust);

    pose.flicker += seconds;
    let wobble = 1.0 + 0.09 * (pose.flicker * 97.0).sin() + 0.06 * (pose.flicker * 151.0).sin();
    let length = engines.level * wobble;
    let width = 0.55 + 0.55 * engines.level.min(1.2);

    let shoulders = shown.position + root * (Vec3::Y * (HIPS - pose.squat.at) + hips * Vec3::Y * 1.1);
    engines.nozzles =
        [-1.0, 1.0].map(|side| shoulders + chest_world * Vec3::new(2.0 * side, 3.7, 2.3) + engines.exhaust * NOZZLE);

    Joints {
        at: shown.position,
        size: if sim.world.is_there(index) { 1.0 } else { 0.0001 },
        root,
        hips,
        chest,
        // The head stays level and looks ahead.
        head: Quat::from_rotation_x((lean_forward * 0.8).clamp(-0.5, 0.8)),
        arms: pose.arms.at,
        engine,
        legs: pose.feet.map(leg),
        // Flat on the ground, or pointed when there is none.
        point: if burning {
            -1.1
        } else if mech.grounded {
            lean_forward * 0.6
        } else {
            -0.45
        },
        squat: pose.squat.at,
        flame: Vec3::new(width, width, (length * 15.0).max(0.01)),
        core: Vec3::new(width * 0.5, width * 0.5, (length * 7.0).max(0.01)),
        burn: Vec3::new(2.0, 2.0, 30.0 * wobble) * engines.burn.max(0.001),
    }
}

/// What a mech's thrusters are to do.
struct Blow {
    /// The way that all it has should blow, in the world, and the way that the engines on its back should for that.
    push: Vec3,
    exhaust: Vec3,
    level: f32,
    /// How far it lies back for it, 0 to 1.
    recline: f32,
}

/// How far a mech has to lie back so that the engines on its back can blow this way, as its body sees it: 0 to 1. Not at all for
/// a way that they reach as it stands.
fn reclines(way: Vec3) -> f32 {
    /// From straight down, in degrees: where it begins to lie back, and where it goes no further.
    const FROM: f32 = 12.0;
    const MOST: f32 = 65.0;
    if way.z >= 0.0 {
        return 0.0;
    }
    let ahead = (-way.z).atan2((-way.y).max(0.0)).to_degrees();
    // Mostly to the side, the engine on that side does it alone.
    ((ahead - FROM) / (MOST - FROM)).clamp(0.0, 1.0) * ((way.yz().length() - 0.25) / 0.55).clamp(0.0, 1.0)
}

fn exhaust(mech: &mech_sim::Mech, in_space: bool, velocity: Vec3, push: Vec3, charge: f32, facing: Quat) -> Blow {
    let back = facing * Vec3::Z;
    let rest = (back - Vec3::Y * 0.7).normalize();
    let quick = crate::sim::vec3(mech.dash_way());
    let (way, level) = if mech.burn_ticks > 0 {
        // Two who hold each other off burn as hard, and get nowhere.
        (if mech.grab.locked_with().is_some() { back - Vec3::Y * 0.12 } else { -velocity }, 1.5)
    } else if mech.commit.runs() {
        (-quick, 1.5)
    } else if mech.quick_ticks > 0 {
        (-quick, 1.0)
    } else if mech.dash_ticks > 0 {
        // A steady flame, well under that of the first burst. It swells whenever the dash changes its way.
        let turns = (push.length() / 900.0).min(1.0);
        (-quick - push / 900.0, 0.7 + 0.35 * turns + 0.25 * charge * charge)
    } else if mech.quick_windup > 0 {
        (-quick, 0.3)
    } else if mech.gliding {
        // Dark, but for what a charge draws in.
        (back - Vec3::Y * 0.3, 0.4 * charge * charge)
    } else if mech.braced() {
        (back - Vec3::Y * 0.15, 0.15 + 0.5 * charge * charge)
    } else if in_space && !mech.grounded && !mech.climbing {
        // It blows against the push, down as well, and hardly at all while the mech drifts.
        let thrust: f32 = mech.thrust.to_num();
        let along = -(velocity * 0.4 + push * 0.5).normalize_or_zero() * thrust;
        (along + (back - Vec3::Y * 0.5) * 0.25, 0.07 + thrust * 0.62)
    } else {
        let thrust: f32 = mech.thrust.to_num();
        // Along the ground it blows against the push, or behind it once it is up to speed.
        let flat = (velocity + push * 0.25) * Vec3::new(1.0, 0.0, 1.0);
        let along = -flat.normalize_or_zero() * thrust;
        let up = if mech.climbing {
            1.3
        } else if mech.hovering {
            0.6
        } else {
            0.25
        };
        let level = if mech.climbing {
            0.62
        } else if mech.hovering {
            0.3
        } else {
            0.05
        };
        (along - Vec3::Y * up + back * 0.2, level + thrust * 0.4)
    };
    let whole = way.normalize_or(rest);
    let mut way = facing.inverse() * whole;
    // It throws itself back for a dash. Otherwise it only leans.
    let recline = if mech.burn_ticks > 0 || mech.gliding || mech.braced() {
        0.0
    } else if mech.dashing() || mech.quick_windup > 0 || mech.commit.runs() {
        reclines(way)
    } else {
        0.3 * mech.thrust.to_num::<f32>() * reclines(way)
    };
    // Not through its own chest: a push backward blows down past the hips instead, or ahead under it as far as it lies back.
    if way.z < 0.0 {
        way.y -= -way.z * 1.4_f32.lerp(0.5, recline);
        way.z *= 0.35_f32.lerp(0.9, recline);
    }
    Blow { push: whole, exhaust: facing * way.normalize_or(Vec3::Z), level, recline }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leg_reaches_the_foot_it_is_asked_for() {
        for foot in [Vec2::new(0.0, 7.0), Vec2::new(2.0, 5.5), Vec2::new(-3.0, 5.0)] {
            let (swing, bend) = leg(foot);
            let along = |angle: f32| Vec2::new(angle.sin(), angle.cos());
            let reached = along(swing) * THIGH + along(swing + bend) * SHIN;
            assert!((reached - foot).length() < 0.01, "asked for {foot}, reached {reached}");
        }
    }

    #[test]
    fn it_lies_back_only_to_blow_ahead() {
        let lies = |x: f32, y: f32, z: f32| reclines(Vec3::new(x, y, z).normalize());
        assert_eq!([lies(0.0, 0.0, 1.0), lies(1.0, 0.0, 0.0), lies(0.0, -1.0, 0.0), lies(0.3, -0.5, 0.8)], [0.0; 4]);
        assert_eq!(lies(0.0, 0.0, -1.0), 1.0);
        // Up and back at once it takes less, and sideways and back too.
        assert!((0.3..0.8).contains(&lies(0.0, -1.0, -1.0)));
        assert!((0.3..0.95).contains(&lies(1.0, 0.0, -1.0)));
    }

    #[test]
    fn a_spring_settles_on_its_target_at_any_frame_rate() {
        for frame in [0.002, 0.016, 0.1] {
            let mut spring = Spring::default();
            let mut most = 0.0_f32;
            for _ in 0..(5.0 / frame) as u32 {
                spring.step(1.0, 1.5, 0.55, frame);
                most = most.max(spring.at);
            }
            assert!((spring.at - 1.0).abs() < 0.001);
            assert!((1.0..1.3).contains(&most), "peaked at {most} with {frame} s frames");
        }
    }
}
