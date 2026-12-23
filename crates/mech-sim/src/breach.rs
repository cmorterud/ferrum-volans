//! A hole in the hull of a turning colony. Shutters close it, and when they give way the air goes
//! out through it: that drags along whatever is in the air nearby, and bends the way of missiles.

use crate::arena::{Arena, Solid};
use crate::body;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, per_tick};
use crate::mech::Mech;
use crate::props::Ground;
use crate::vents::{Beat, Blow};

const BEAT: Beat = Beat { every: 1_320, warning: 150, lasts: 420 };
/// From the shutters giving way to the full pull, and from there back to nothing.
const RISE: u32 = 50;
/// How fast the air carries a mech that flies, close by.
const DRIFT: Fp = fp_int(48);
/// And one with its feet on the ground, which can still walk away from it.
const SKID: Fp = fp_int(13);
/// How hard it pulls down a mech in the air. The thrusters win, but climbing takes longer.
const DOWN: Fp = fp_int(62);
/// How hard it pulls at missiles.
const BEND: Fp = fp_int(150);
/// No mech is dragged further in than this, or it would tremble over the middle.
const CALM: Fp = fp_int(25);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Breach {
    /// Its middle. It lies in the ground, and the hull's bare frame still carries a mech over it.
    pub at: Vec2Fp,
    /// How wide the hole is, from the middle.
    pub radius: Fp,
    /// How far off the pull is still felt.
    pub reach: Fp,
    /// How high above the ground.
    pub height: Fp,
    /// The tick the shutters first give way.
    pub first: u32,
}

impl Breach {
    pub fn blow(&self, tick: u32) -> Blow {
        BEAT.at(tick, self.first)
    }

    /// How hard the air rushes out, from 0 to 1.
    pub fn force(&self, tick: u32) -> Fp {
        let Blow::Erupts(part) = self.blow(tick) else { return Fp::ZERO };
        let rise = Fp::from_num(RISE) / BEAT.lasts as i32;
        (part.min(Fp::ONE - part) / rise).clamp(Fp::ZERO, Fp::ONE)
    }

    /// Whether a place on the ground is over the hole.
    pub fn under(&self, at: Vec2Fp) -> bool {
        let away = at - self.at;
        away.x.abs() < self.radius && away.z.abs() < self.radius && away.length() < self.radius
    }

    /// The pull on something at a place: which way along the ground, and how strong, from 0 to 1.
    fn pull(&self, tick: u32, at: Vec3Fp) -> Option<(Vec2Fp, Fp)> {
        let force = self.force(tick);
        let away = self.at - at.flat();
        if force == 0 || at.y >= self.height || away.x.abs() >= self.reach || away.z.abs() >= self.reach {
            return None;
        }
        let far = away.length();
        if far >= self.reach {
            return None;
        }
        // At its full strength for the nearest third.
        let near = ((Fp::ONE - far / self.reach) * 3 / 2).min(Fp::ONE);
        let low = ((Fp::ONE - at.y / self.height) * 2).min(Fp::ONE);
        Some((away.normalized(), mul(force, mul(near, low))))
    }

    /// Carries a mech toward the hole. It is the air that moves, so the mech's own speed stays
    /// what it was, and it stops at whatever is in the way.
    pub(crate) fn drag(&self, tick: u32, mech: &mut Mech, ground: &mut Ground, step_height: Fp) {
        let Some((way, strong)) = self.pull(tick, mech.position) else { return };
        let calm = ((mech.position.flat() - self.at).length() / CALM).min(Fp::ONE);
        let speed = mul(if mech.grounded { SKID } else { DRIFT }, mul(strong, calm));
        let step = way.scaled(per_tick(speed));
        mech.position = mech.position.with_flat(mech.position.flat() + step);
        let mut still = Vec3Fp::ZERO;
        body::settle(ground, &mut mech.position, &mut still, step_height);
        if !mech.grounded {
            mech.velocity.y -= per_tick(mul(DOWN, strong));
        }
    }

    /// What the pull does to the velocity of a missile in one tick.
    pub(crate) fn bend(&self, tick: u32, at: Vec3Fp) -> Vec3Fp {
        let Some((_, strong)) = self.pull(tick, at) else { return Vec3Fp::ZERO };
        let way = (Vec3Fp::ZERO.with_flat(self.at) - at).normalized();
        way.scaled(per_tick(mul(BEND, strong)))
    }
}

impl Arena {
    /// The same arena with a hole in its hull.
    pub(crate) fn breached(mut self, breach: Breach) -> Self {
        debug_assert!(!self.solids.iter().any(|solid: &Solid| solid.min.y == 0 && solid.under(breach.at, breach.radius)));
        self.breach = Some(breach);
        self
    }
}
