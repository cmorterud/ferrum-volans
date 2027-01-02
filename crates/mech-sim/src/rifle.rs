//! Marlin's rifle. A pull winds it up, it flashes, and then a thin beam is there at once, through everybody on its line and up
//! to the first wall. Whoever it points at sees the line that it is going to shoot along, before every shot. Held steady
//! (brace.rs), it shoots more than twice as far and hits far harder.

use crate::beam::AT_ONCE;
use crate::combat::{Blow, Weapon, touch};
use crate::loadout::Slot;
use crate::math::{Fp, Vec3Fp, mul};
use crate::world::{EventKind, World};

/// Of what it does to a mech, how much a crate or a tank takes.
const CUTS: i32 = 3;

impl World {
    /// The right trigger's: one shot for a pull.
    pub(crate) fn fire_rifle(&mut self, index: usize, slot: Slot, pulled: bool) {
        if !self.wound_up(index, slot, pulled, EventKind::Primed { mount: slot.mount() as u8 }) {
            return;
        }
        let own = self.rigs[index].weapons[slot.mount()];
        let sharp = self.mechs[index].steadied(&self.rigs[index]) == Fp::ONE;
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let way = self.sighted(index, slot, from, AT_ONCE);
        self.run_through_all(index, slot, from, way, sharp);
        self.kick(index, way, if sharp { own.rifle_recoil * 2 } else { own.rifle_recoil });
    }

    /// The line that this mech's rifle will shoot along, while it winds up: from where, and how far it could go. It follows the target
    /// until the flash ([`World::flashes`]), and then it stands still.
    pub fn rifle_line(&self, index: usize) -> Option<(Vec3Fp, Vec3Fp)> {
        let (mech, at) = (&self.mechs[index], Slot::RightHand.mount());
        if mech.loadout.weapon(Slot::RightHand) != Weapon::Rifle || mech.weapons[at].windup == 0 {
            return None;
        }
        let rig = self.rig(index);
        let own = &rig.weapons[at];
        let reach = if mech.steadied(&rig) == Fp::ONE { own.rifle_far } else { own.rifle_reach };
        let from = mech.muzzle(Slot::RightHand);
        Some((from, from + self.sighted(index, Slot::RightHand, from, AT_ONCE).scaled(reach)))
    }

    fn run_through_all(&mut self, index: usize, slot: Slot, from: Vec3Fp, way: Vec3Fp, sharp: bool) {
        let weapon = Weapon::Rifle;
        let own = self.rigs[index].weapons[slot.mount()];
        let Blow { damage, impact, push, .. } = weapon.blow(&own);
        let (reach, more) = if sharp { (own.rifle_far, own.rifle_sharp / 100) } else { (own.rifle_reach, Fp::ONE) };
        let (damage, impact) = (mul(damage, more), mul(impact, more));
        let line = way.scaled(reach);
        let shield = self.shield_on(self.side(index), from, line);
        // What gives way doesn't stop it.
        let wall = loop {
            let wall = self.or_the_field(self.first_touch(from, line), self.side(index), from, line);
            let wall = wall.filter(|(share, _)| shield.is_none_or(|(stands, _)| *share < stands));
            let Some((share, Some(prop))) = wall else { break wall };
            if !self.hit_prop(prop, damage * CUTS, from + line.scaled(share), line, index) {
                break wall;
            }
        };
        let shield = shield.filter(|_| wall.is_none());
        let share = wall.map(|(share, _)| share).or(shield.map(|(share, _)| share)).unwrap_or(Fp::ONE);
        let to = from + line.scaled(share);
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.tell(index, EventKind::Needled { id, from, to, sharp });
        if let Some((_, prop)) = wall {
            if prop.is_none() {
                self.break_wall(index, weapon, damage, to, way);
            }
            self.tell(index, EventKind::Burst { id, weapon, at: to });
        }
        if let Some((_, whose)) = shield {
            self.fended(whose, id, weapon, index, to, way);
        }
        let damage = self.sped_up(index, damage);
        self.pass_line(index, from, line.scaled(share), weapon.radius(), damage);
        self.hurt_drones_along(self.side(index), from, line.scaled(share), Fp::ZERO, damage);
        for victim in 0..self.crowd() {
            let unit = self.unit(victim);
            if unit.side == self.side(index) || !unit.alive {
                continue;
            }
            let fends = shield.is_some_and(|(_, whose)| whose == victim);
            let there = if fends { Some(share) } else { touch(from - unit.position, line, unit.size, weapon.radius()) };
            let Some(there) = there.filter(|there| *there <= share) else { continue };
            self.sear(victim, index, weapon, from + line.scaled(there), damage, impact, way.flat().normalized().scaled(push));
        }
    }
}
