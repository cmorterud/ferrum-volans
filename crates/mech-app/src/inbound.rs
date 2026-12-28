//! Whoever is on the way into a mission, as they are seen from the fight: a light far off that turns into a flame with a
//! mech in front of it, and a trail of smoke that shows where they came from and hangs there for a while.

use crate::Draw;
use crate::look::{Look, Style};
use crate::menu;
use crate::sim::{PLAYER, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::fx::{Burns, Fx};
use mech_sim::{Ace, Arrival, TICKS_PER_SECOND};

/// Ticks of its way that the smoke behind somebody goes back, and from one of its points to the next.
const TAIL: u32 = 66;
const STEP: u32 = 6;
/// Seconds that it stays after they are there.
const HANGS: f32 = 1.6;
/// So many of them at most leave smoke that stays, which is one ribbon each.
const MOST: usize = 32;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, come_in.in_set(Draw::Effects).run_if(not(menu::on_stage)));
}

#[allow(clippy::too_many_arguments)]
fn come_in(
    time: Res<Time>,
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    shown: Res<Shown>,
    look: Res<Look>,
    mut fx: ResMut<Fx>,
    mut flying: Local<Vec<Arrival>>,
    // The ways that are over, and the tick that each ended in.
    mut over: Local<Vec<(Arrival, u32)>>,
) {
    let world = &sim.world;
    let now = world.tick as f32 + fixed.overstep_fraction() - 1.0;
    over.extend(flying.iter().filter(|was| !was.upright && !world.arrives(was.unit)).cloned().map(|was| (was, world.tick)));
    over.retain(|(way, ended)| *ended <= world.tick && way.began < world.tick && seconds(now - *ended as f32) < HANGS);
    let spare = over.len().saturating_sub(MOST);
    over.drain(..spare);
    flying.clear();
    flying.extend_from_slice(world.arrivals());
    if look.shown != Style::Art {
        return;
    }
    let mechs = world.mechs.len();
    for way in world.arrivals() {
        let Some(unit) = shown.0.get(way.unit) else { continue };
        let seconds_in = seconds(now - way.began as f32);
        let left = 1.0 - (seconds_in / seconds(way.takes as f32)).clamp(0.0, 1.0);
        let (large, middle) = if way.unit < mechs { (1.7, 9.0) } else { (1.0, 6.0) };
        // Some don't brake on their way down, and some hardly fall. Neither comes on a flame.
        if way.upright {
            let at = unit.position + Vec3::Y * 9.0;
            let far = (shown.0[PLAYER].position.distance(at) / 420.0).clamp(0.6, 2.6);
            let storm = world.rival(way.unit).is_some_and(|rival| rival.ace == Ace::Merrin);
            let color = if storm { Vec3::new(0.5, 0.8, 1.5) } else { Vec3::new(1.3, 0.75, 0.4) };
            fx.glow(at, 20.0 * far, color * (0.1 + left) * 0.6);
            continue;
        }
        let back = -unit.velocity.normalize_or(Vec3::NEG_Y);
        let at = unit.position + Vec3::Y * middle + back * 3.0 * large;
        let flicker = 0.92 + 0.08 * (time.elapsed_secs() * 43.0 + way.unit as f32 * 2.1).sin();
        // As bright as a flare from far off, so that everybody looks up.
        let far = (shown.0[PLAYER].position.distance(at) / 420.0).clamp(0.6, 2.6);
        fx.glow(at, 9.0 * large * far * flicker, Vec3::new(5.4, 3.4, 1.9) * (0.35 + left));
        fx.glow(at, 34.0 * large * far * flicker, Vec3::new(1.5, 0.52, 0.13) * (0.25 + left) * 0.7);
        let reach = back * (16.0 + 62.0 * left) * large;
        fx.jet(at, reach, 4.2 * large, 1.0, way.unit as f32 * 0.37, time.elapsed_secs(), Burns::default());
        smoke(&mut fx, way, now, 0.0, large);
    }
    for (way, ended) in over.iter() {
        let gone = seconds(now - *ended as f32) / HANGS;
        smoke(&mut fx, way, *ended as f32, gone.clamp(0.0, 1.0), if way.unit < mechs { 1.7 } else { 1.0 });
    }
}

fn seconds(ticks: f32) -> f32 {
    ticks / TICKS_PER_SECOND as f32
}

/// The smoke along the last of the way as it is in this tick, `gone` from 0 to 1.
fn smoke(fx: &mut Fx, way: &Arrival, now: f32, gone: f32, large: f32) {
    let since = (now - way.began as f32).max(0.0);
    let points: Vec<Vec3> = (0..=TAIL / STEP)
        .map(|step| since - (step * STEP) as f32)
        .take_while(|tick| *tick >= 0.0)
        .map(|tick| {
            let (a, b) = (vec3(way.place(tick as u32)), vec3(way.place(tick as u32 + 1)));
            a.lerp(b, tick.fract()) + Vec3::Y * 6.0 * large
        })
        .collect();
    if points.len() > 1 {
        let fades = (1.0 - gone) * (1.0 - gone);
        let width = Vec2::new(2.2, 9.0) * large * (1.0 + gone);
        fx.trail(points, width, Vec3::new(0.34, 0.29, 0.27) * fades, 0.42 * fades, way.unit as f32 * 0.71);
    }
}
