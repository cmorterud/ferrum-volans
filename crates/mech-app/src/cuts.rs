//! The cuts that fly on from a sword: edges of light, bright in front with a veil behind, and what they throw up
//! where they go through the ground.

use crate::Draw;
use crate::art;
use crate::combat::{self, Sides};
use crate::combat::{Combat, Paint, Particle, Quads, spark};
use crate::sim::{Sim, vec3};
use bevy::prelude::*;
use mech_sim::{Carving, TICKS_PER_SECOND, Weapon};

/// Pieces that half an edge is drawn in.
const STEPS: i32 = 12;
/// Seconds that one takes to fade at the end of its way.
const FADES: f32 = 0.12;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, plough.in_set(Draw::Effects).before(combat::draw).after(art::flames));
}

/// One of them, as it is drawn.
pub(crate) struct Cut {
    pub at: Vec3,
    pub way: Vec3,
    /// Which way its edge runs, and half of how far.
    pub edge: Vec3,
    pub half: f32,
    /// Seconds since it left, and until it fades.
    pub age: f32,
    pub left: f32,
}

impl Cut {
    /// A place on it, at `share` of the way out to an end. The ends hang back, and a little to one side, or whoever
    /// is right behind it would only see a line.
    fn point(&self, share: f32) -> Vec3 {
        let aside = self.edge.cross(self.way);
        self.at + self.edge * self.half * share + (aside * 0.16 - self.way * 0.55) * self.half * share * share
    }
}

pub(crate) fn draw(cut: &Cut, hot: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    let strong = (cut.left / FADES).clamp(0.0, 1.0) * (0.6 + 0.4 * (cut.age / 0.05).min(1.0));
    // Thin at the ends, like a moon that is nearly new.
    let thin = |share: f32| (1.0 - share * share).max(0.0).sqrt();
    let shares = || (-STEPS..=STEPS).map(|step| step as f32 / STEPS as f32);
    let shiver = |share: f32| 1.0 + 0.12 * (now * 61.0 + share * 11.0).sin();
    let line = |back: f32, half: f32, color: Paint| {
        let point = |share: f32| {
            (cut.point(share) - cut.way * back * thin(share), half * thin(share) * shiver(share), color * strong * thin(share))
        };
        shares().map(point).collect::<Vec<_>>()
    };
    // The veil: a sheet from the edge to well behind it, which ends in nothing.
    let long = (cut.age * 200.0).min(15.0);
    let (front, rear) = ((hot * 0.55).extend(1.0) * strong, Vec4::ZERO);
    let mut last = None;
    for share in shares() {
        let lead = cut.point(share);
        let trail = lead - cut.way * long * (0.25 + 0.75 * thin(share));
        if let Some((was_lead, was_trail)) = last {
            glow.quad([was_trail, trail, lead, was_lead], (0.5, 0.5), (rear, front));
        }
        last = Some((lead, trail));
    }
    // What it leaves behind, fainter and fainter. From behind these are most of what there is to see.
    for echo in 1..=3 {
        let back = echo as f32 * 5.0;
        if back < cut.age * 330.0 {
            glow.band(&line(back, 2.6, (hot * 0.5 / echo as f32).extend(1.0)), 0.2, view);
        }
    }
    glow.band(&line(0.9, 5.0, (hot * 0.6).extend(1.0)), 0.3, view);
    glow.band(&line(0.2, 1.9, (hot + 0.8).extend(1.0)), 0.5, view);
    glow.band(&line(0.0, 0.85, Vec3::splat(7.0).extend(1.0)), 0.6, view);
}

/// Sparks where an edge goes through the ground, and its light on what it passes.
fn plough(time: Res<Time>, sim: Res<Sim>, sides: Sides, mut combat: ResMut<Combat>, mut owed: Local<f32>) {
    const EVERY: f32 = 1.0 / 60.0;
    *owed = (*owed + time.delta_secs()).min(0.05);
    while *owed >= EVERY {
        *owed -= EVERY;
        for shot in sim.world.projectiles.iter().filter(|shot| shot.weapon == Weapon::Crescent) {
            let (at, velocity, edge) = (vec3(shot.position), vec3(shot.velocity), vec3(shot.edge()));
            let hot = sides.of(shot.owner.into(), shot.mount.into()).hot;
            combat.flash(at, hot * 0.2 + 0.1, 1.2e8, 0.06);
            let half = sim.world.half_edge(shot).to_num::<f32>();
            let floor = art::floor_under(&sim, at);
            if !shot.upright || at.y - half > floor || sim.in_space() {
                continue;
            }
            let way = velocity.normalize_or(Vec3::NEG_Z);
            let cuts = Vec3::new(at.x, floor + 0.3, at.z) + edge.with_y(0.0) * (floor - at.y);
            for _ in 0..5 {
                let up = Vec3::Y * (30.0 + 26.0 * combat.dice()) + combat.scatter() * 16.0 - way * 14.0;
                let from = cuts + way * 5.0 * combat.dice();
                let (life, thick) = (0.5 + 0.25 * combat.dice(), 0.4 + 0.15 * combat.dice());
                combat.add(Particle { drag: 0.8, fall: 60.0, ..spark(from, up, life, thick, hot * 0.6 + 1.4) });
            }
        }
    }
}

/// How the sword arm goes through its cuts: across, from overhead, and from one shoulder to the other hip.
pub fn swing_of(carving: Carving) -> mech_art::blade::Swing {
    use mech_art::blade::{Slash, Swing};
    /// How far from one to the next it begins to move, and how much of the stroke is done as the cut flies off.
    const BEGINS: f32 = 0.84;
    const DONE: f32 = 0.45;
    /// How far on the way to the next the stroke is over, and until when it hangs there.
    const OVER: f32 = 0.3;
    const HANGS: f32 = 0.48;
    let on = carving.on.to_num::<f32>();
    let stroke = |number: u16, last: bool, done: f32| match number {
        _ if last => Swing::Through(Slash::Down, done),
        number if number % 2 == 1 => Swing::Sweep(done),
        _ => Swing::Cleave(done),
    };
    let raised = |number: u16, last: bool| match stroke(number, last, 0.0) {
        Swing::Sweep(_) => Swing::Raised,
        Swing::Through(slash, _) => Swing::Draws(slash),
        other => other,
    };
    let (next, next_is_last) = (carving.made + 1, carving.left == 1);
    if carving.left > 0 && on >= BEGINS {
        return stroke(next, next_is_last, DONE * (on - BEGINS) / (1.0 - BEGINS));
    }
    if carving.made > 0 && on < HANGS {
        return stroke(carving.made, carving.left == 0, (DONE + (1.0 - DONE) * on / OVER).min(1.0));
    }
    if carving.left > 0 { raised(next, next_is_last) } else { Swing::Low }
}

/// How long until one fades, in seconds.
pub(crate) fn left(shot: &mech_sim::Projectile, behind: f32) -> f32 {
    f32::from(shot.fuse.saturating_sub(shot.age)) / TICKS_PER_SECOND as f32 + behind
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_art::blade::{Slash, Swing};
    use mech_sim::Fp;

    #[test]
    fn each_cut_has_a_stroke_of_its_own() {
        let at = |made, left, on: f32| swing_of(Carving { made, left, on: Fp::from_num(on) });
        assert_eq!(at(0, 3, 0.2), Swing::Raised);
        assert!(matches!(at(1, 2, 0.1), Swing::Sweep(done) if done > 0.5));
        assert_eq!(at(1, 2, 0.6), Swing::Cleave(0.0));
        assert!(matches!(at(2, 1, 0.1), Swing::Cleave(done) if done > 0.5));
        assert_eq!(at(2, 1, 0.6), Swing::Draws(Slash::Down));
        assert!(matches!(at(3, 0, 0.1), Swing::Through(Slash::Down, done) if done > 0.5));
        assert_eq!(at(3, 0, 0.9), Swing::Low);
    }

    #[test]
    fn a_stroke_goes_on_where_it_began() {
        let before = swing_of(Carving { made: 0, left: 3, on: Fp::lit("0.9999") });
        let after = swing_of(Carving { made: 1, left: 2, on: Fp::ZERO });
        let (Swing::Sweep(before), Swing::Sweep(after)) = (before, after) else { panic!("{before:?}, {after:?}") };
        assert!((before - after).abs() < 0.01, "{before} and then {after}");
    }
}
