//! The light of two beam cannons that join: a stream from each gun, wound round each other until they meet some way ahead, and
//! the heat that comes out of the guns once they are empty.

use crate::Draw;
use crate::art::Drawn;
use crate::combat::{self, Combat, Look, Particle, Quads};
use crate::look::{self, Style};
use crate::sim::{Shown, Sim};
use bevy::prelude::*;
use mech_art::mech::Mech as Body;
use mech_sim::Slot;
use std::f32::consts::TAU;

/// Metres ahead of the guns where the two streams become one.
const MEETS: f32 = 30.0;
/// How far they turn round each other on the way there.
const TURNS: f32 = 0.6;
const STEPS: usize = 14;
/// How wide each gun's own beam is next to a common one, and how wide the one is that they join into.
pub(crate) const THIN: f32 = 0.62;
pub(crate) const WIDE: f32 = 1.75;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, vent.in_set(Draw::Effects).before(combat::draw).after(crate::art::flames));
}

/// How far two streams from these guns go side by side, `way` along their barrels, until they are one.
pub(crate) fn joins(guns: [Vec3; 2], way: Vec3, to: Vec3) -> f32 {
    ((to - guns[0].midpoint(guns[1])).dot(way) * 0.6).clamp(1.0, MEETS)
}

/// The two streams from `guns` toward `to`, `strong` from 0 to 1. They leave the guns along `way`. Where they meet, from which
/// one beam goes on.
pub(crate) fn feed(
    guns: [Vec3; 2],
    (way, to): (Vec3, Vec3),
    hot: Vec3,
    strong: f32,
    now: f32,
    view: &Transform,
    glow: &mut Quads,
) -> Vec3 {
    let middle = guns[0].midpoint(guns[1]);
    let far = joins(guns, way, to);
    let white = Vec3::splat(6.0);
    for gun in guns {
        let off = gun - middle;
        let line = |half: f32, color: Vec3| {
            let point = |step: usize| {
                let done = step as f32 / STEPS as f32;
                // Straight out of the gun at first, and into the other one at a slant.
                let turned = Quat::from_axis_angle(way, TURNS * TAU * done * done) * off * (1.0 - done * done);
                let wave = 1.0 + 0.16 * (done * 19.0 - now * 60.0).sin();
                (
                    middle + way * far * done + turned,
                    half * strong * wave * (0.7 + 0.5 * done),
                    (color * wave).extend(1.0) * strong,
                )
            };
            (0..=STEPS).map(point).collect::<Vec<_>>()
        };
        glow.band(&line(9.0, hot * 0.2), 0.3, view);
        glow.band(&line(3.6, hot), 1.0, view);
        glow.band(&line(1.5, white), 1.0, view);
        glow.spot(gun, 6.5 * strong, view, hot.extend(1.0) * strong);
        glow.spot(gun, 3.0 * strong, view, white.extend(1.0) * strong);
    }
    middle + way * far
}

/// Hot air pours out of the open doors for as long as there is nothing left in the guns, less and less.
fn vent(
    sim: Res<Sim>,
    shown: Res<Shown>,
    look: Res<look::Look>,
    time: Res<Time>,
    bodies: Query<(&Drawn, &Body)>,
    mut combat: ResMut<Combat>,
    mut owed: Local<f32>,
) {
    /// Puffs a second out of each gun, at first.
    const PUFFS: f32 = 34.0;
    if look.shown != Style::Art {
        return;
    }
    *owed = (*owed + PUFFS * time.delta_secs()).min(4.0);
    while *owed >= 1.0 {
        *owed -= 1.0;
        for (drawn, body) in &bodies {
            let Some(mech) = sim.world.mechs.get(drawn.mech).filter(|mech| mech.alive() && mech.is_emptied()) else { continue };
            let own = &sim.world.rig(drawn.mech).weapons[Slot::RightHand.mount()];
            let left = (f32::from(mech.weapons[Slot::RightHand.mount()].wait) / 60.0 / own.twin_empty.to_num::<f32>()).min(1.0);
            for hand in [false, true] {
                if combat.dice() > left {
                    continue;
                }
                let (_, (port, out)) = body.gun(hand);
                let at = port + combat.scatter() * 0.7;
                let velocity = shown.0[drawn.mech].velocity * 0.7 + out * (7.0 + 5.0 * combat.dice()) + Vec3::Y * 6.0;
                let color = Vec3::splat(0.42 + 0.2 * combat.dice());
                let life = 0.5 + 0.35 * combat.dice();
                combat.add(Particle {
                    at,
                    velocity,
                    drag: 2.2,
                    fall: -3.0,
                    age: 0.0,
                    life,
                    from: 0.35,
                    to: 1.9,
                    color,
                    solid: 0.3 * left,
                    kind: Look::Smoke,
                });
            }
        }
    }
}
