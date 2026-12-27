//! The surge: every so often a cable to orbit earths what it has gathered on its way down. A ring of
//! current runs out over the water from its foot, and whatever touches the water as the ring goes by is
//! struck and staggered. A jump clears it, and so does anything to stand on.

use crate::math::{Fp, Vec3Fp, fp_int};
use crate::world::{EventKind, World};

/// Ticks from one surge to the next in a fight that has nothing else to say about it.
pub(crate) const EVERY: u32 = 1_560;
/// For this many ticks before, it gathers at the foot of the cable. Long enough to get off the water.
const WARNING: u32 = 180;
/// How far the ring runs in a tick, in metres: 300 m/s, a little slower than an afterburner.
const STRIDE: i32 = 5;
/// For this many ticks it runs, which takes it past the corners of the arena.
const LASTS: u32 = 290;
/// What it does to armor.
const DAMAGE: Fp = fp_int(240);

/// It runs out from the middle of the arena.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Surge {
    /// The tick of the first.
    pub first: u32,
    /// Ticks from one to the next.
    pub every: u32,
}

/// What it is doing.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Current {
    Quiet,
    /// It gathers, and how far along that is, from 0 to 1.
    Gathers(Fp),
    /// It runs, and the ring has got this far from the middle.
    Runs(Fp),
}

impl Surge {
    /// How far the ring runs in a tick, in metres.
    pub const PACE: i32 = STRIDE;
    /// Feet this high over the water are clear of it.
    pub const CLEAR: Fp = fp_int(5);

    pub fn current(&self, tick: u32) -> Current {
        // Counted from when it begins to gather, which is never before the game starts.
        let Some(since) = (tick + WARNING).checked_sub(self.first) else { return Current::Quiet };
        match since % self.every {
            now if now < WARNING => Current::Gathers(Fp::from_num(now) / WARNING as i32),
            now if now < WARNING + LASTS => Current::Runs(fp_int((now - WARNING) as i32 * STRIDE)),
            _ => Current::Quiet,
        }
    }

    /// Ticks until the ring reaches somebody at `at` who goes on as they are going. Nothing if it is not
    /// on its way there.
    pub fn arrives(&self, tick: u32, at: Vec3Fp, velocity: Vec3Fp) -> Option<i32> {
        let front = match self.current(tick) {
            Current::Quiet => return None,
            Current::Gathers(_) => fp_int(-(((WARNING - (tick + WARNING - self.first) % self.every) as i32) * STRIDE)),
            Current::Runs(front) => front,
        };
        let from_middle = at.flat();
        let far = from_middle.length();
        let away = from_middle.normalized().dot(velocity.flat()) / crate::TICKS_PER_SECOND;
        let closing = fp_int(STRIDE) - away;
        (far >= front && closing > 1).then(|| ((far - front) / closing).to_num())
    }

    /// Light mechs jump over it, every time: one surge would end most of them, and nobody earned that.
    pub(crate) fn hop(&self, tick: u32, at: Vec3Fp, velocity: &mut Vec3Fp, grounded: &mut bool) {
        /// Metres a second.
        const HOP: Fp = fp_int(32);
        let near = |ticks| (0..12).contains(&ticks);
        if *grounded && at.y < Self::CLEAR && self.arrives(tick, at, *velocity).is_some_and(near) {
            (velocity.y, *grounded) = (HOP, false);
        }
    }

    /// The tick in which the next ring sets out.
    pub fn next(&self, tick: u32) -> u32 {
        self.first + tick.saturating_sub(self.first).div_ceil(self.every) * self.every
    }

    /// Which one this is, counted from the start.
    pub(crate) fn number(&self, tick: u32) -> u32 {
        (tick + WARNING).saturating_sub(self.first) / self.every
    }
}

impl World {
    /// Strikes every full mech that touches the water where the ring went by in this step. Light ones hop over it.
    /// `before` is where they were.
    pub(crate) fn earth(&mut self, before: &[Vec3Fp]) {
        let Some(surge) = self.arena.surge else { return };
        let Current::Runs(front) = surge.current(self.tick) else { return };
        self.drown(front, before);
        let limit = self.tuning.stagger_limit;
        for (victim, before) in before.iter().enumerate().take(self.mechs.len()) {
            let mech = &self.mechs[victim];
            if !mech.alive() || mech.position.y >= Surge::CLEAR {
                continue;
            }
            // Either can have passed the other: an afterburner is faster than the ring.
            let outside = before.flat().length() >= front - fp_int(STRIDE);
            if outside == (mech.position.flat().length() >= front) {
                continue;
            }
            self.tell(victim, EventKind::Shocked { damage: DAMAGE });
            // It is nobody's doing, as when a mech blows itself up.
            self.hurt(victim, victim, DAMAGE, limit, Default::default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SURGE: Surge = Surge { first: 600, every: EVERY };

    #[test]
    fn it_gathers_runs_out_and_rests() {
        assert_eq!(SURGE.current(0), Current::Quiet);
        assert_eq!(SURGE.current(600 - WARNING), Current::Gathers(Fp::ZERO));
        assert_eq!(SURGE.current(600), Current::Runs(Fp::ZERO));
        assert_eq!(SURGE.current(660), Current::Runs(fp_int(300)));
        assert_eq!(SURGE.current(600 + LASTS), Current::Quiet);
        assert_eq!(SURGE.current(600 + EVERY), Current::Runs(Fp::ZERO));
        assert_eq!((SURGE.number(600), SURGE.number(600 + EVERY)), (0, 1));
    }

    #[test]
    fn it_can_be_seen_coming() {
        let at = Vec3Fp::ints(0, 0, 400);
        let still = SURGE.arrives(600 - 60, at, Vec3Fp::ZERO).unwrap();
        assert_eq!(still, 60 + 400 / STRIDE);
        assert!(SURGE.arrives(600 - 60, at, Vec3Fp::ints(0, 0, -90)).unwrap() < still, "going to meet it");
        assert_eq!(SURGE.arrives(600, at, Vec3Fp::ints(0, 0, 340)), None, "faster than it");
        assert_eq!(SURGE.arrives(700, at, Vec3Fp::ZERO), None, "it has gone by");
        assert_eq!(SURGE.arrives(0, at, Vec3Fp::ZERO), None);
    }
}
