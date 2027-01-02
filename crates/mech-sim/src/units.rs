//! Whatever can be shot at. Full mechs, light ones and what stands fixed in a mission are numbered together
//! in that order, so that a lock, a missile and an event can name either. In a duel there are only full ones, and a unit's
//! number is its place in [`World::mechs`].

use crate::math::{Fp, Vec3Fp, fp_int};
use crate::mech;
use crate::world::World;

/// An upright cylinder that stands for a body.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Size {
    /// Half its width.
    pub radius: Fp,
    pub height: Fp,
    /// How high over its feet it gets aimed at.
    pub middle: Fp,
}

impl Size {
    pub const MECH: Self = Self { radius: mech::RADIUS, height: mech::HEIGHT, middle: fp_int(10) };
    pub const TROOP: Self = Self { radius: fp_int(3), height: fp_int(11), middle: fp_int(6) };
}

/// What there is to know about a unit to fight it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    /// The middle of its feet.
    pub position: Vec3Fp,
    pub velocity: Vec3Fp,
    pub side: u8,
    pub size: Size,
    pub alive: bool,
}

impl Unit {
    /// What gets aimed at.
    pub fn middle(&self) -> Vec3Fp {
        self.position + Vec3Fp::up(self.size.middle)
    }
}

impl World {
    /// How many units there are, destroyed ones included.
    pub fn crowd(&self) -> usize {
        self.first_fixture() + self.fixtures().len()
    }

    /// Whether this unit is a full mech.
    pub fn is_mech(&self, unit: usize) -> bool {
        unit < self.mechs.len()
    }

    /// Whether this unit is a light mech.
    pub fn is_troop(&self, unit: usize) -> bool {
        !self.is_mech(unit) && unit < self.first_fixture()
    }

    /// # Panics
    /// If there is no such unit.
    pub fn unit(&self, unit: usize) -> Unit {
        if let Some(mech) = self.mechs.get(unit) {
            let (position, velocity) = (mech.position, mech.velocity + self.wind(unit));
            return Unit { position, velocity, side: self.side(unit), size: Size::MECH, alive: mech.alive() };
        }
        if let Some(fixture) = unit.checked_sub(self.first_fixture()).and_then(|index| self.fixtures().get(index)) {
            return fixture.unit();
        }
        let battle = self.battle.as_ref().expect("a duel has only full mechs");
        let troop = battle.troops[unit - self.mechs.len()].unit();
        Unit { velocity: troop.velocity + self.wind(unit), ..troop }
    }

    /// How a storm carries it along, on top of its own speed.
    pub fn wind(&self, unit: usize) -> Vec3Fp {
        self.gale().map_or(Vec3Fp::ZERO, |gale| gale.carries(unit))
    }

    /// Whether a unit stands on something.
    pub(crate) fn grounded(&self, unit: usize) -> bool {
        match (self.mechs.get(unit), &self.battle) {
            (Some(mech), _) => mech.grounded,
            (None, Some(battle)) => battle.troops.get(unit - self.mechs.len()).is_some_and(|troop| troop.grounded),
            (None, None) => false,
        }
    }

    /// Everybody, by number.
    pub fn units(&self) -> impl Iterator<Item = (usize, Unit)> {
        (0..self.crowd()).map(|unit| (unit, self.unit(unit)))
    }

    /// Whom a unit fights for. In a duel each has a side to itself.
    pub fn side(&self, unit: usize) -> u8 {
        match (&self.battle, unit.checked_sub(self.mechs.len())) {
            (None, _) => unit as u8,
            (Some(battle), None) => u8::from(unit >= battle.first_side),
            (Some(battle), Some(troop)) => match battle.troops.get(troop) {
                Some(troop) => troop.side,
                None => self.fixtures().get(troop - battle.troops.len()).map_or(1, |fixture| fixture.kind.side()),
            },
        }
    }
}
