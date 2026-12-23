//! A shield that swallows whatever strikes it from the front for as long as its trigger is held, and throws all
//! of it back as one wave when that is let go, or when its time is up.
//! Whoever holds their fire gets nothing back, and it is open behind.

use crate::combat::Weapon;
use crate::loadout::Slot;
use crate::math::{Fp, Vec3Fp, ticks};
use crate::mech::{Mech, forward};
use crate::world::{EventKind, World};

/// The cosine of how far round to each side it reaches.
const REACHES: Fp = Fp::lit("0.1");
/// Ticks it stays up at least.
const LEAST: u16 = 15;

impl Mech {
    /// The hand that holds up a shield, if one does.
    pub fn ward(&self) -> Option<Slot> {
        let up = |hand: &Slot| self.loadout.weapon(*hand) == Weapon::Ward && self.weapons[hand.mount()].left > 0;
        [Slot::RightHand, Slot::LeftHand].into_iter().find(up)
    }

    /// Whether a shield is between it and a place on or outside its body.
    pub(crate) fn warded(&self, at: Vec3Fp) -> Option<Slot> {
        let out = (at - self.position).flat().normalized();
        self.ward().filter(|_| out.dot(forward(self.aim_yaw)) > REACHES)
    }
}

impl World {
    /// Up for as long as the trigger is held, and no longer than it lasts.
    pub(crate) fn hold_ward(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let hand = usize::from(slot == Slot::LeftHand);
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        if pulled && mount.wait == 0 {
            mount.wait = ticks(tuning.ward_reload).max(1);
            mount.left = ticks(tuning.ward_time).max(1);
            mech.wards[hand] = Fp::ZERO;
            self.tell(index, EventKind::Primed { mount: slot.mount() as u8 });
            return;
        }
        if mount.left == 0 {
            // A stagger lets all of it go.
            mech.wards[hand] = Fp::ZERO;
            return;
        }
        mount.left -= 1;
        let up = ticks(tuning.ward_time).max(1).saturating_sub(mount.left);
        if mount.left > 0 && (pulled || up < LEAST) {
            return;
        }
        mount.left = 0;
        let power = std::mem::take(&mut mech.wards[hand]);
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let way = self.aim(index, from, tuning.ward_speed);
        self.launch(index, slot, from, way.scaled(tuning.ward_speed));
        self.projectiles.last_mut().expect("it has just been fired").power = power;
        self.kick(index, way, tuning.ward_recoil);
    }

    /// Whether a shield took this instead of its mech. If so, it is kept.
    pub(crate) fn swallowed(&mut self, victim: usize, id: u32, at: Vec3Fp, damage: Fp) -> bool {
        let Some(slot) = self.mechs.get(victim).and_then(|mech| mech.warded(at)) else { return false };
        let most = self.rigs[victim].weapons[slot.mount()].ward_most;
        let store = &mut self.mechs[victim].wards[usize::from(slot == Slot::LeftHand)];
        *store = (*store + damage).min(most);
        self.tell(victim, EventKind::Swallowed { id, at });
        true
    }
}
