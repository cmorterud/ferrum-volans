//! Marlin's rifle. A pull winds it up, it flashes, and then a thin beam is there at once, through everybody on its line and up
//! to the first wall. Held steady (brace.rs), it shoots more than twice as far and hits far harder, and whoever it points at
//! sees the line that it is going to shoot along.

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

    /// The line that this mech's steady rifle will shoot along, while it winds up: from where, and which way.
    pub fn rifle_line(&self, index: usize) -> Option<(Vec3Fp, Vec3Fp)> {
        let (mech, at) = (&self.mechs[index], Slot::RightHand.mount());
        if mech.loadout.weapon(Slot::RightHand) != Weapon::Rifle
            || mech.weapons[at].windup == 0
            || mech.steadied(&self.rig(index)) < 1
        {
            return None;
        }
        let from = mech.muzzle(Slot::RightHand);
        Some((from, self.sighted(index, Slot::RightHand, from, AT_ONCE)))
    }

    fn run_through_all(&mut self, index: usize, slot: Slot, from: Vec3Fp, way: Vec3Fp, sharp: bool) {
        let weapon = Weapon::Rifle;
        let own = self.rigs[index].weapons[slot.mount()];
        let Blow { damage, impact, push, .. } = weapon.blow(&own);
        let (reach, more) = if sharp { (own.rifle_far, own.rifle_sharp / 100) } else { (own.rifle_reach, Fp::ONE) };
        let (damage, impact) = (mul(damage, more), mul(impact, more));
        let line = way.scaled(reach);
        // What gives way doesn't stop it.
        let wall = loop {
            let wall = self.first_touch(from, line);
            let Some((share, Some(prop))) = wall else { break wall };
            if !self.hit_prop(prop, damage * CUTS, from + line.scaled(share), line, index) {
                break wall;
            }
        };
        let share = wall.map_or(Fp::ONE, |(share, _)| share);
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
        let damage = self.sped_up(index, damage);
        self.pass_line(index, from, line.scaled(share), weapon.radius(), damage);
        self.hurt_drones_along(self.side(index), from, line.scaled(share), Fp::ZERO, damage);
        for victim in 0..self.crowd() {
            let unit = self.unit(victim);
            if unit.side == self.side(index) || !unit.alive {
                continue;
            }
            let there = touch(from - unit.position, line, unit.size, weapon.radius());
            let Some(there) = there.filter(|there| *there <= share) else { continue };
            self.sear(victim, index, weapon, from + line.scaled(there), damage, impact, way.flat().normalized().scaled(push));
        }
    }
}
