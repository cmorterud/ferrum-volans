//! A practice range: a duel in which the other mech never attacks, and nothing that is spent stays spent for long.
//!
//! It is a part of the world, and not of whoever draws it, so that a copy which is stepped on to look ahead has the
//! same range in it.

use crate::arena::Arena;
use crate::level::Level;
use crate::loadout::Loadout;
use crate::math::{Fp, approach, ticks};
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// What the other mech does all the while.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Target {
    /// Flies about and dodges, like a bot on the normal level.
    #[default]
    Moves,
    /// Stays where it is.
    Stands,
}

/// Whose range it is.
const PUPIL: usize = 0;

impl Target {
    pub const ALL: [Self; 2] = [Self::Moves, Self::Stands];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Moves => "moves",
            Self::Stands => "stands",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|target| target.name() == name)
    }
}

impl World {
    /// The first mech is the one that practices, and the second what it practices on.
    pub fn for_practice(arena: Arena, tuning: Tuning, loadouts: &[Loadout], target: Target) -> Self {
        let mut world = Self::with_loadouts(arena, tuning, loadouts);
        world.practice = Some(target);
        for mech in 1..world.mechs.len() {
            world.set_level(mech, Level::Normal);
        }
        world
    }

    /// Whether near misses and speed are rewarded here. On a range they are, whatever the tuning says.
    pub fn rewards_nerve(&self) -> bool {
        self.practice.is_some() || self.tuning.rewards_nerve()
    }

    /// Whether a mech can decide on a move here (`commit`). On a range it can, whatever the tuning says.
    pub fn commits(&self) -> bool {
        self.practice.is_some() || self.tuning.commits()
    }

    /// Whether this mech is only there to be shot at. It does no harm, not with its engines or by running into
    /// somebody either.
    pub(crate) fn is_harmless(&self, mech: usize) -> bool {
        self.practice.is_some() && mech != PUPIL
    }

    /// Whether it doesn't even move.
    pub(crate) fn stands_there(&self, mech: usize) -> bool {
        self.practice == Some(Target::Stands) && mech != PUPIL
    }

    /// Gives back what whoever practices has spent or lost.
    pub(crate) fn restock(&mut self) {
        if self.practice.is_none() || !self.mechs[PUPIL].alive() {
            return;
        }
        let fills = |charge: Fp, seconds: Fp| approach(charge, Fp::ONE, Fp::ONE / i32::from(ticks(seconds).max(1)));
        let (nerve, core) = (self.tuning.practice_nerve, self.tuning.practice_core);
        let full = self.tuning_of(PUPIL).armor_max;
        let mech = &mut self.mechs[PUPIL];
        // Its own blasts and the place itself could still hurt it.
        (mech.armor, mech.impact, mech.part_damage) = (full, Fp::ZERO, Default::default());
        let mut news = Vec::new();
        if mech.nerve.charge < Fp::ONE && !mech.striking() && !mech.commit.under_way() {
            mech.nerve.charge = fills(mech.nerve.charge, nerve);
            if mech.nerve.charge == Fp::ONE {
                news.push(EventKind::NerveFull);
            }
        }
        if mech.loadout.core().is_some() && mech.core.left == 0 && mech.core.charge < Fp::ONE {
            mech.core.charge = fills(mech.core.charge, core);
            if mech.core.charge == Fp::ONE {
                // The armor that it threw off is back on, to be thrown off again.
                mech.core.molted = false;
                news.push(EventKind::CoreReady);
            }
        }
        news.into_iter().for_each(|kind| self.tell(PUPIL, kind));
    }
}
