//! The placeholder mech: plain blocks on joints, moved so that they read as many tons.
//!
//! The simulation decides where the mech is. This decides how its body takes it: it leans into
//! thrust and sways past, sinks into landings, braces to charge, and swings its two back engines
//! to push the way it is going. It can be swapped for a real model without touching anything else.

use crate::Draw;
use crate::sim::{Happened, Shown, Sim};
use crate::view_tuning::ViewTuning;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use mech_sim::EventKind;
use std::f32::consts::{PI, TAU};

/// Hip joint to knee, and knee to ankle.
const THIGH: f32 = 3.8;
const SHIN: f32 = 3.6;
const ANKLE: f32 = 0.9;
/// The hips' height standing.
const HIPS: f32 = 8.1;
/// Where the exhaust leaves an engine, along it.
const NOZZLE: f32 = 5.0;

#[derive(Component, Clone, Copy, PartialEq)]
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

/// What the back engines are doing, for the effects.
#[derive(Resource, Default)]
pub struct Engines {
    /// The way the exhaust goes, in the world.
    pub exhaust: Vec3,
    /// 0 is out, 1 is a quick boost, and an afterburner goes past that.
    pub level: f32,
    /// How much of the afterburner's flame shows.
    pub burn: f32,
    pub nozzles: [Vec3; 2],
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

/// How the body is held, carried from frame to frame.
#[derive(Resource, Default)]
struct Pose {
    lean_forward: Spring,
    lean_right: Spring,
    squat: Spring,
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
    app.init_resource::<Pose>()
        .init_resource::<Engines>()
        .add_systems(Startup, build)
        .add_systems(Update, animate.in_set(Draw::Mech));
}

fn build(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let cube = meshes.add(Cuboid::default());
    let metal = |grey: f32| StandardMaterial {
        base_color: Color::srgb(grey, grey * 1.02, grey * 1.06),
        perceptual_roughness: 0.55,
        metallic: 0.2,
        ..default()
    };
    let light = materials.add(metal(0.72));
    let dark = materials.add(metal(0.22));
    let visor = materials.add(StandardMaterial { base_color: LinearRgba::rgb(0.3, 3.0, 2.2).into(), unlit: true, ..default() });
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

    let mut joint = |parent: Option<Entity>, part: Part, at: Vec3, blocks: &[(Vec3, Vec3, &Handle<StandardMaterial>)]| {
        let mut entity = commands.spawn((part, Transform::from_translation(at), Visibility::default()));
        if let Some(parent) = parent {
            entity.insert(ChildOf(parent));
        }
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
    let root = joint(None, Part::Root, Vec3::ZERO, &[]);
    let hips = joint(
        Some(root),
        Part::Hips,
        v(0.0, HIPS, 0.0),
        &[(v(0.0, 0.2, 0.0), v(3.0, 1.6, 2.2), &dark), (v(0.0, -0.4, -1.0), v(1.3, 1.8, 0.7), &light)],
    );
    let chest = joint(
        Some(hips),
        Part::Chest,
        v(0.0, 1.1, 0.0),
        &[
            (v(0.0, 0.7, 0.0), v(2.6, 1.6, 2.0), &dark),
            (v(0.0, 2.9, -0.1), v(4.8, 3.2, 3.2), &light),
            (v(0.0, 3.2, -1.9), v(2.2, 1.6, 0.8), &dark),
        ],
    );
    joint(
        Some(chest),
        Part::Head,
        v(0.0, 4.6, -0.2),
        &[(v(0.0, 0.9, 0.0), v(1.5, 1.7, 1.8), &light), (v(0.0, 1.0, -0.95), v(1.2, 0.35, 0.15), &visor)],
    );
    let engines = [-1.0, 1.0].map(|side| {
        let arm = joint(
            Some(chest),
            Part::Arm(side),
            v(3.5 * side, 3.6, 0.0),
            &[(v(0.4 * side, 0.2, 0.0), v(2.2, 2.4, 2.8), &light), (v(0.1 * side, -1.9, 0.0), v(1.3, 2.6, 1.4), &dark)],
        );
        joint(
            Some(arm),
            Part::Forearm(side),
            v(0.1 * side, -3.3, 0.0),
            &[(v(0.0, -1.6, 0.0), v(1.7, 3.4, 1.9), &light), (v(0.0, -3.7, 0.0), v(1.1, 1.0, 1.2), &dark)],
        );
        let engine = joint(
            Some(chest),
            Part::Engine(side),
            v(2.0 * side, 3.7, 2.3),
            &[
                (v(0.0, 0.0, 1.5), v(2.6, 2.6, 4.6), &light),
                (v(0.0, 0.0, 4.2), v(2.1, 2.1, 1.4), &dark),
                (v(0.0, 1.5, 1.2), v(0.5, 1.2, 3.0), &dark),
            ],
        );
        let thigh = joint(
            Some(hips),
            Part::Thigh(side),
            v(1.6 * side, -0.1, 0.0),
            &[(v(0.1 * side, -1.8, 0.0), v(1.7, 3.6, 2.0), &light)],
        );
        let shin = joint(
            Some(thigh),
            Part::Shin(side),
            v(0.0, -THIGH, 0.0),
            &[(v(0.1 * side, -1.7, 0.1), v(1.9, 3.7, 2.2), &light), (v(0.1 * side, 0.0, -1.0), v(1.4, 1.3, 0.8), &dark)],
        );
        joint(Some(shin), Part::Foot(side), v(0.0, -SHIN, 0.0), &[(v(0.1 * side, -0.45, -0.6), v(2.0, 0.9, 4.0), &dark)]);
        engine
    });
    for engine in engines {
        for (part, material) in &flames {
            let at = Transform::from_xyz(0.0, 0.0, NOZZLE - 0.2);
            commands.spawn((*part, Mesh3d(cone.clone()), MeshMaterial3d(material.clone()), at, NotShadowCaster, ChildOf(engine)));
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

fn animate(
    time: Res<Time>,
    view: Res<ViewTuning>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    mut happened: MessageReader<Happened>,
    mut pose: ResMut<Pose>,
    mut engines: ResMut<Engines>,
    mut parts: Query<(&Part, &mut Transform)>,
) {
    let seconds = time.delta_secs();
    if seconds == 0.0 {
        return;
    }
    let pose = &mut *pose;
    let mech = sim.player();
    let tuning = &sim.world.tuning;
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
    let quick = mech_sim::Vec3Fp::ZERO.with_flat(mech.quick_direction);
    let quick = local(crate::sim::vec3(quick));
    let burning = mech.burn_ticks > 0;
    let charge: f32 = if mech.charging { mech.charge.to_num() } else { 0.0 };
    let thrust: f32 = mech.thrust.to_num();

    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::Landed { speed } => pose.squat.speed += speed.to_num::<f32>() * 0.4 * view.squat,
            EventKind::Jumped => pose.squat.speed -= 9.0 * view.squat,
            // The engines go before the body does: it whips back, then catches up.
            EventKind::Afterburner { .. } => pose.lean_forward.speed -= 5.0 * view.lean,
            EventKind::QuickBoost { .. } => {
                pose.lean_forward.speed += quick.z * 3.0 * view.lean;
                pose.lean_right.speed -= quick.x * 3.0 * view.lean;
            }
            EventKind::HitWall { .. } => pose.lean_forward.speed += 9.0 * view.lean,
            EventKind::Burnout | EventKind::Recovered => {}
        }
    }

    // Lean the way it pushes, and a little the way it is going.
    let mut forward = -push.z / 420.0 - going.z / boost_speed * 0.2;
    let mut right = push.x / 420.0 + going.x / boost_speed * 0.16;
    if burning {
        let level = velocity.xz().length() / velocity.length().max(1.0);
        forward = 0.95 * level;
        right *= 0.5;
    } else if mech.charging {
        forward = 0.18 + 0.24 * charge;
    } else if mech.quick_ticks > 0 {
        forward = -quick.z * 0.42;
        right = quick.x * 0.42;
    }
    pose.lean_forward.step(forward.clamp(-0.7, 1.0) * view.lean, view.lean_rate, view.lean_settle, seconds);
    pose.lean_right.step(right.clamp(-0.6, 0.6) * view.lean, view.lean_rate, view.lean_settle, seconds);

    let skating = mech.grounded && (thrust > 0.15 || speed > 30.0) && !mech.charging;
    let crouch = if mech.charging {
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
        } else if mech.charging || skating {
            Vec2::new(if left { 1.7 } else { -2.1 }, down)
        } else {
            Vec2::new(phase.sin() * 2.6 * walk, down - phase.cos().max(0.0) * 1.5 * walk)
        };
        // A stride has to keep up with the ground; everything else takes its time.
        let rate = if mech.grounded { 22.0 } else { 7.0 };
        *foot += (target - *foot) * ease(rate);
    }

    let swing = if burning { -1.15 } else { -0.35 * thrust - 0.25 * charge } + (push.z / 500.0).clamp(-0.5, 0.5);
    pose.arms.step(swing, 1.3, 0.4, seconds);

    // Each part of the body takes a share of the lean, from the feet up.
    let (lean_forward, lean_right) = (pose.lean_forward.at, pose.lean_right.at);
    let tremble = charge * charge * 0.012 * (time.elapsed_secs() * 71.0).sin();
    let root = facing * Quat::from_rotation_z(-lean_right * 0.55) * Quat::from_rotation_x(-lean_forward * 0.6);
    let hips = Quat::from_rotation_y(pose.hips_turn);
    let chest = Quat::from_rotation_y(-pose.hips_turn)
        * Quat::from_rotation_z(-lean_right * 0.45 + tremble)
        * Quat::from_rotation_x(-lean_forward * 0.4);
    let chest_world = root * hips * chest;

    let (exhaust, level) = exhaust(mech, velocity, pose.push, charge, facing);
    // The engines swing round to it. A quick boost can't wait for that, so it nearly snaps.
    let rate = if mech.quick_ticks > 0 || mech.quick_windup > 0 { 45.0 } else { 11.0 };
    engines.exhaust = engines.exhaust.lerp(exhaust, ease(rate)).normalize_or(exhaust);
    let rise = if level > engines.level { 28.0 } else { 7.0 };
    engines.level += (level - engines.level) * ease(rise);
    engines.burn += (f32::from(u8::from(burning)) - engines.burn) * ease(if burning { 30.0 } else { 5.0 });
    let engine = chest_world.inverse() * Quat::from_rotation_arc(Vec3::Z, engines.exhaust);

    pose.flicker += seconds;
    let wobble = 1.0 + 0.09 * (pose.flicker * 97.0).sin() + 0.06 * (pose.flicker * 151.0).sin();
    let length = engines.level * wobble;
    let width = 0.55 + 0.55 * engines.level.min(1.2);

    let legs = pose.feet.map(leg);
    for (part, mut transform) in &mut parts {
        let side = |side: f32| usize::from(side > 0.0);
        match *part {
            Part::Root => {
                transform.translation = shown.position;
                transform.rotation = root;
            }
            Part::Hips => {
                transform.translation.y = HIPS - pose.squat.at;
                transform.rotation = hips;
            }
            Part::Chest => transform.rotation = chest,
            // The head stays level and looks ahead.
            Part::Head => transform.rotation = Quat::from_rotation_x((lean_forward * 0.8).clamp(-0.5, 0.8)),
            Part::Arm(of) => transform.rotation = Quat::from_rotation_z(0.1 * of) * Quat::from_rotation_x(pose.arms.at),
            Part::Forearm(_) => transform.rotation = Quat::from_rotation_x(0.5),
            Part::Engine(_) => transform.rotation = engine,
            Part::Thigh(of) => transform.rotation = Quat::from_rotation_z(0.05 * of) * Quat::from_rotation_x(legs[side(of)].0),
            Part::Shin(of) => transform.rotation = Quat::from_rotation_x(legs[side(of)].1),
            Part::Foot(of) => {
                let (swing, bend) = legs[side(of)];
                // Flat on the ground, or pointed when there is none.
                let point = if burning {
                    -1.1
                } else if mech.grounded {
                    lean_forward * 0.6
                } else {
                    -0.45
                };
                transform.rotation = Quat::from_rotation_x(point - swing - bend);
            }
            Part::Flame => transform.scale = Vec3::new(width, width, (length * 15.0).max(0.01)),
            Part::Core => transform.scale = Vec3::new(width * 0.5, width * 0.5, (length * 7.0).max(0.01)),
            Part::Burn => transform.scale = Vec3::new(2.0, 2.0, 30.0 * wobble) * engines.burn.max(0.001),
        }
    }
    let shoulders = shown.position + root * (Vec3::Y * (HIPS - pose.squat.at) + hips * Vec3::Y * 1.1);
    engines.nozzles =
        [-1.0, 1.0].map(|side| shoulders + chest_world * Vec3::new(2.0 * side, 3.7, 2.3) + engines.exhaust * NOZZLE);
}

/// Which way the engines should blow, in the world, and how hard.
fn exhaust(mech: &mech_sim::Mech, velocity: Vec3, push: Vec3, charge: f32, facing: Quat) -> (Vec3, f32) {
    let back = facing * Vec3::Z;
    let rest = (back - Vec3::Y * 0.7).normalize();
    let quick = Vec3::new(mech.quick_direction.x.to_num(), 0.0, mech.quick_direction.z.to_num());
    let (way, level) = if mech.burn_ticks > 0 {
        (-velocity, 1.5)
    } else if mech.quick_ticks > 0 {
        (-quick, 1.0)
    } else if mech.quick_windup > 0 {
        (-quick, 0.3)
    } else if mech.charging {
        (back - Vec3::Y * 0.15, 0.15 + 0.5 * charge * charge)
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
    let mut way = facing.inverse() * way.normalize_or(rest);
    // Not through its own chest: a push backward blows down past the hips instead.
    if way.z < 0.0 {
        way.y -= -way.z * 1.4;
        way.z *= 0.35;
    }
    (facing * way.normalize_or(Vec3::Z), level)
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
