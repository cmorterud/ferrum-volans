//! Lightning: it leaps to what is locked, and on from there to whoever of the same side is near. It can't be
//! outrun, but a quick boost in the moment it leaps breaks it, and so does anything solid in between.

use crate::combat::{Blow, Weapon};
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, ticks, wide_mul};
use crate::world::{EventKind, World};

impl World {
    /// Crackles, and then goes off once.
    pub(crate) fn fire_arc(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if pulled && mount.wait == 0 {
            mount.wait = ticks(tuning.arc_reload).max(1);
            // One more, since this tick counts it down too.
            mount.windup = ticks(tuning.arc_windup) + 1;
            self.tell(index, EventKind::Primed { mount: slot.mount() as u8 });
        }
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        let winding = mount.windup > 0;
        mount.windup = mount.windup.saturating_sub(1);
        if winding && mount.windup == 0 {
            self.leap(index, slot);
        }
    }

    fn leap(&mut self, index: usize, slot: Slot) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let Blow { mut damage, mut impact, .. } = Weapon::Arc.blow(&tuning);
        let mut from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let mech = &self.mechs[index];
        let mut next = mech.lock_target.filter(|_| mech.locked).map(usize::from);
        next = next.filter(|&target| self.reaches(from, target, tuning.arc_reach));
        next = next.filter(|&target| self.too_steep(index, self.unit(target).middle() - self.mechs[index].middle()).is_none());
        // It leaps at a lamp and finds nothing there.
        let fooled = self.fooled(index);
        next = next.filter(|_| fooled.is_none());
        // One that quick boosts just then isn't there any more.
        if next.is_none_or(|target| self.mechs.get(target).is_some_and(|mech| mech.quick_ticks > 0)) {
            let near = next.map_or_else(|| fooled.unwrap_or_else(|| self.looked_at(index)), |target| self.unit(target).position);
            let gap = near - from;
            let most = gap.length().min(tuning.arc_reach / 2);
            let to = from + self.bent(index, gap.normalized()).scaled(most);
            self.tell(index, EventKind::Arced { from, to, lands: false });
            if let Some(target) = next.filter(|target| self.is_mech(*target)) {
                self.near_miss(target, damage, Fp::ZERO, to, gap.normalized());
            }
            return;
        }
        damage = self.sped_up(index, damage);
        let mut struck: Vec<usize> = Vec::new();
        while let Some(target) = next {
            let middle = self.unit(target).middle();
            let shield = self.shield_on(self.side(index), from, middle - from);
            // Whoever holds that has it all, and it leaps no farther.
            let to = shield.map_or(middle, |(share, _)| from + (middle - from).scaled(share));
            let target = shield.map_or(target, |(_, whose)| whose);
            self.tell(index, EventKind::Arced { from, to, lands: true });
            self.sear(target, index, Weapon::Arc, to, damage, impact, Vec2Fp::ZERO);
            if let Some(mech) = self.mechs.get_mut(target) {
                mech.energy = (mech.energy - tuning.arc_drain).max(Fp::ZERO);
            }
            if shield.is_some() {
                self.fended(target, 0, Weapon::Arc, index, to, middle - from);
                break;
            }
            struck.push(target);
            from = to;
            let keeps = tuning.arc_keeps / 100;
            (damage, impact) = (mul(damage, keeps), mul(impact, keeps));
            next = None;
            if struck.len() <= tuning.arc_jumps.to_num::<usize>() {
                let others =
                    self.units().filter(|(other, unit)| unit.alive && unit.side != self.side(index) && !struck.contains(other));
                let others = others.filter(|(other, _)| self.reaches(from, *other, tuning.arc_jump));
                next = others.min_by_key(|(other, unit)| ((unit.middle() - from).length(), *other)).map(|(other, _)| other);
            }
        }
    }

    fn reaches(&self, from: Vec3Fp, target: usize, reach: Fp) -> bool {
        let to = self.unit(target).middle();
        (to - from).length_squared() < wide_mul(reach, reach) && self.in_sight(from, to)
    }

    /// Whether lightning is about to leap at this mech.
    pub(crate) fn about_to_leap_at(&self, me: usize) -> bool {
        /// Ticks. A dodge takes a moment to start.
        const SOON: u16 = 9;
        self.mechs.iter().enumerate().filter(|(index, _)| self.side(*index) != self.side(me)).any(|(_, mech)| {
            mech.lock_target == Some(me as u8)
                && [Slot::RightHand, Slot::LeftHand].into_iter().any(|hand| {
                    mech.loadout.weapon(hand) == Weapon::Arc && (1..SOON).contains(&mech.weapons[hand.mount()].windup)
                })
                && (mech.position - self.mechs[me].position).length() < fp_int(400)
        })
    }
}
