//! The start of a duel against an ace: a look at them coming down, from close by, before the fight begins. The
//! player's own mech stands still meanwhile, and any button cuts it short.

use crate::Draw;
use crate::camera::{ChaseCamera, clear_view};
use crate::menu;
use crate::scene::Sky;
use crate::sim::{Shown, Sim, vec3};
use bevy::prelude::*;

/// How far from where they land the camera stands, how high, and how much it takes in.
const BACK: f32 = 33.0;
const HIGH: f32 = 3.2;
const FOV: f32 = 46.0;
/// How far round it stands from the way they look, in degrees. The first with nothing in between it is.
const ROUND: [f32; 7] = [28.0, -28.0, 48.0, -48.0, 8.0, 75.0, -75.0];
/// The middle of a mech over its feet.
const CHEST: f32 = 9.5;
/// How much nearer it goes until the cut.
const CREEPS: f32 = 6.0;
/// How long the ground shakes under it, in seconds, and how far that turns it.
const SHAKES: f32 = 0.5;
const SHAKE: f32 = 0.02;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, look.in_set(Draw::Camera).run_if(not(menu::on_stage).and_then(watching)));
}

/// A run condition.
pub fn watching(sim: Res<Sim>) -> bool {
    sim.watching().is_some()
}

/// Where the camera is for somebody who comes down at `start`, so far round.
fn stands(start: Vec3, ahead: Vec3, round: f32, part: f32) -> Vec3 {
    let way = Quat::from_rotation_y(round.to_radians()) * ahead;
    start + way * (BACK - CREEPS * part) + Vec3::Y * HIGH
}

fn clear_round(sim: &Sim, start: Vec3, ahead: Vec3, part: f32) -> Option<f32> {
    let clear = |round: &f32| clear_view(sim, start + Vec3::Y * CHEST, start, stands(start, ahead, *round, part));
    ROUND.into_iter().find(clear)
}

fn look(
    sim: Res<Sim>,
    shown: Res<Shown>,
    time: Res<Time>,
    mut landed: Local<Option<f32>>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let Some((mech, part)) = sim.watching() else { return };
    let feet = shown.0[mech].position;
    let (start, _) = sim.world.arena.spawns[mech];
    let ahead = Quat::from_rotation_y(shown.0[mech].body_yaw) * Vec3::NEG_Z;
    let at = |round: f32| stands(vec3(start), ahead, round, part);
    let at = at(clear_round(&sim, vec3(start), ahead, part).unwrap_or(ROUND[0]));

    // The ground shakes as they touch it.
    let now = time.elapsed_secs();
    let down = sim.world.mechs[mech].grounded;
    let since = if down { now - *landed.get_or_insert(now) } else { SHAKES };
    if !down {
        *landed = None;
    }
    let force = if part > 0.0 { SHAKE * (1.0 - since / SHAKES).clamp(0.0, 1.0).powi(2) } else { 0.0 };
    let shake = Quat::from_euler(EulerRot::YXZ, (now * 61.0).sin() * force, (now * 73.0).sin() * force, 0.0);

    let (mut transform, mut projection) = camera.into_inner();
    *transform = Transform::from_translation(at).looking_at(feet + Vec3::Y * CHEST, Vec3::Y);
    transform.rotation *= shake;
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = FOV.to_radians();
    }
    sky.translation = at;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::{Ace, Place};

    #[test]
    fn there_is_a_clear_look_at_whoever_arrives_everywhere() {
        for place in Place::ALL {
            let sim = Sim::new(place, Fight::Duel, default(), &[default(); 2]).against(Some(Ace::Marrow), 0);
            let (start, yaw) = sim.world.arena.spawns[1];
            let ahead = Quat::from_rotation_y(f32::from(yaw) / 65_536.0 * std::f32::consts::TAU) * Vec3::NEG_Z;
            let round = clear_round(&sim, vec3(start), ahead, 0.0);
            assert!(round.is_some(), "{}", place.name());
            assert_eq!(round, clear_round(&sim, vec3(start), ahead, 1.0), "it would jump at {}", place.name());
        }
    }
}
