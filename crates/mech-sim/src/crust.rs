//! Thin ice: plates over a crevasse, level with the ground, that give way under a mech.
//!
//! A plate remembers all that was ever done to it. Weight wears it out a little in every tick, so it
//! bears one that boosts across and not one that stops on it, and the next one across has less time. A
//! landing, shots and blasts wear it too. One that breaks weakens those beside it, so that a few that went
//! take the rest along. Nobody is held under the ice either: a mech that rises goes up through it.
//!
//! A mech that has a foot on firm ground weighs on nothing.

use crate::arena::{Arena, Solid};
use crate::math::{Fp, Vec2Fp, Vec3Fp, mul, ticks};
use crate::mech;
use crate::props::{Ground, Prop, PropKind, PropState};
use crate::world::{EventKind, World};

/// Ticks from one plate breaking to the ones beside it that it took along.
const FOLLOWS: u16 = 11;

/// The plates that a body this wide, standing on the ground at `at`, rests on, and none if something firm holds it.
fn under(arena: &Arena, states: &[PropState], at: Vec2Fp, radius: Fp) -> Vec<usize> {
    let bears = |solid: &Solid| solid.max.y == 0 && solid.under(at, radius);
    let props = arena.props().iter().zip(states).enumerate();
    let plates = props.filter(|(_, (prop, state))| prop.kind == PropKind::Crust && !state.broken && bears(&prop.solid));
    let plates: Vec<usize> = plates.map(|(index, _)| index).collect();
    if plates.is_empty() || arena.solids.iter().any(bears) { Vec::new() } else { plates }
}

/// Whether two plates have a side in common, or part of one.
fn beside(a: &Solid, b: &Solid) -> bool {
    let shared = |a: (Fp, Fp), b: (Fp, Fp)| a.1.min(b.1) - a.0.max(b.0);
    let (x, z) = (shared((a.min.x, a.max.x), (b.min.x, b.max.x)), shared((a.min.z, a.max.z), (b.min.z, b.max.z)));
    x.min(z) == 0 && x.max(z) > 0
}

impl Ground<'_> {
    /// Takes a body that rises from under thin ice up through it. Its head goes from `from` to `to`.
    pub fn break_out(&mut self, at: Vec2Fp, from: Fp, to: Fp, velocity: Vec3Fp) {
        for (index, Prop { kind, solid }) in self.arena.props().iter().enumerate() {
            if *kind == PropKind::Crust
                && !self.props[index].broken
                && (from..to).contains(&solid.min.y)
                && solid.under(at, self.size.radius)
            {
                self.go_through(index, velocity);
            }
        }
    }
}

impl World {
    /// How worn the thin ice under a mech is, from 0 to 1, and nothing if it stands on something firm or not at all.
    pub fn thin_ice_under(&self, mech: usize) -> Option<Fp> {
        let mech = &self.mechs[mech];
        if self.arena.floor == 0 || !mech.alive() || !mech.grounded || mech.position.y != 0 {
            return None;
        }
        let armor = PropKind::Crust.armor(&self.tuning);
        let worn = |plate: usize| if self.props[plate].fuse > 0 { Fp::ONE } else { self.props[plate].damage / armor };
        under(&self.arena, &self.props, mech.position.flat(), mech::RADIUS).into_iter().map(worn).max()
    }

    /// Lets everybody who stands on thin ice wear it out, a light mech half as fast. `landed` is which full mechs
    /// came down in this tick, and how fast.
    pub(crate) fn weigh_on_ice(&mut self, landed: &[(usize, Fp)]) {
        let arena = self.arena.clone();
        // Down in a crevasse or anywhere else, nothing is over it.
        if arena.floor == 0 {
            return;
        }
        let armor = PropKind::Crust.armor(&self.tuning);
        let wear = armor / i32::from(ticks(self.tuning.crust_holds).max(1));
        for index in 0..self.crowd() {
            let unit = self.unit(index);
            if !unit.alive || !self.grounded(index) || unit.position.y != 0 {
                continue;
            }
            let (at, way) = (unit.position, unit.velocity);
            let wear = if self.is_mech(index) { wear } else { wear / 2 };
            let fell = landed.iter().find(|(who, _)| *who == index).map_or(Fp::ZERO, |(_, speed)| *speed);
            let hard = (fell / self.tuning.crust_smash).min(Fp::ONE);
            let blow = mul(mul(armor, self.tuning.crust_landing / 100), hard);
            for plate in under(&arena, &self.props, at.flat(), unit.size.radius) {
                self.wear_ice(plate, wear + blow, at, way, index);
            }
        }
    }

    /// The same as damage, but it only says so at every quarter: that is when there is a new crack to hear.
    fn wear_ice(&mut self, plate: usize, damage: Fp, at: Vec3Fp, way: Vec3Fp, by: usize) {
        let armor = PropKind::Crust.armor(&self.tuning);
        let state = &mut self.props[plate];
        if state.broken {
            return;
        }
        let quarter = |damage: Fp| (damage / (armor / 4)).to_num::<i32>();
        let before = quarter(state.damage);
        state.damage += damage;
        if state.damage >= armor {
            state.damage = armor;
            self.break_prop(plate, way, by);
        } else if quarter(state.damage) > before || before == 0 && state.damage == damage {
            self.tell(by, EventKind::PropHit { prop: plate, at });
        }
    }

    /// What a plate that broke does to the ones beside it.
    pub(crate) fn break_away(&mut self, plate: usize, by: usize) {
        let arena = self.arena.clone();
        let armor = PropKind::Crust.armor(&self.tuning);
        let damage = mul(armor, self.tuning.crust_spreads / 100);
        for (index, prop) in arena.props().iter().enumerate() {
            let state = &mut self.props[index];
            if prop.kind != PropKind::Crust || state.broken || !beside(&prop.solid, &arena.props()[plate].solid) {
                continue;
            }
            state.damage = (state.damage + damage).min(armor);
            if state.damage >= armor && state.fuse == 0 {
                (state.fuse, state.lit_by) = (FOLLOWS, by as u8);
            }
        }
    }
}
