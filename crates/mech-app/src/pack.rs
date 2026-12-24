//! What a pack of drones shows before it fires: a sight on whoever it is after while it falls into a row, and then a
//! flash, when the sights stand still. That is the moment to dash.

use crate::combat::Quads;
use crate::sim::vec3;
use bevy::prelude::*;
use mech_sim::{Drone, Slot, TICKS_PER_SECOND, Volley, World};

/// Thinner than this share of how far off it is, a line would break up into dots.
const THIN: f32 = 0.0007;

/// One drone at `at`, as it is drawn. `behind` is how many seconds the picture is behind the simulation.
pub fn draw_sight(world: &World, drone: &Drone, at: Vec3, behind: f32, hot: Vec3, view: &Transform, glow: &mut Quads) {
    let (Some(volley), Some(target)) = (world.volley(drone), drone.target) else { return };
    let own = &world.rig(drone.owner.into()).weapons[Slot::Shoulders.mount()];
    let left = f32::from(drone.clock) / TICKS_PER_SECOND as f32 + behind;
    let line = |glow: &mut Quads, to: Vec3, half: f32, color: Vec3, ends: (f32, f32)| {
        let point = |step: i32| {
            let share = step as f32 / 8.0;
            let place = at.lerp(to, share);
            (place, half.max(view.translation.distance(place) * THIN), color.extend(1.0) * ends.0.lerp(ends.1, share))
        };
        glow.band(&(0..=8).map(point).collect::<Vec<_>>(), 0.3, view);
    };
    match volley {
        Volley::Row => {
            // The nearer the volley, the brighter. It follows its target, so there is no use in dodging yet.
            let full = 1.0 - (left / own.drone_row.to_num::<f32>().max(0.02)).clamp(0.0, 1.0);
            let to = vec3(world.unit(target.into()).middle()) - vec3(world.unit(target.into()).velocity) * behind;
            line(glow, to, 0.09, hot * (0.1 + 0.4 * full), (1.0, 0.25));
            glow.spot(at, 1.5 + 2.0 * full, view, hot.extend(1.0) * (0.4 + 0.6 * full));
        }
        Volley::Flash => {
            let Some(sights) = drone.sights.map(vec3) else { return };
            let whole = own.drone_flash.to_num::<f32>().max(0.02);
            let gone = 1.0 - (left / whole).clamp(0.0, 1.0);
            // All of it at once, and then it only burns.
            let flash = (-gone * 7.0).exp();
            // On past them, so that it is plain which way is out of it.
            let to = sights + (sights - at).normalize_or(Vec3::NEG_Y) * 25.0;
            line(glow, to, 0.22 + 0.3 * flash, hot * (0.9 + flash) + 1.2 + 2.0 * flash, (1.0, 0.7));
            glow.spot(at, 5.0 + 13.0 * flash, view, hot.extend(1.0) * (0.8 + 0.7 * flash));
            glow.spot(at, 2.2 + 3.5 * flash, view, Vec4::splat(5.0));
        }
    }
}
