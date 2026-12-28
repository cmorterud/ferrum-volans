//! A rifle that fires one slug for each pull of the trigger, as fast as somebody can pull it, up to a point. Its magazine holds a
//! handful. Leave it alone for a while, or fire the last one, and there is a full one in it.
//!
//! The numbers are those of a shell cannon, as the item that brings the rifle changes them: `shell_count` is what the magazine
//! holds, `shell_gap` the shortest time from one slug to the next, and `shell_reload` how long a new magazine takes.
//!
//! What a [`Mount`](crate::mech::Mount) counts for it: `left` is how many slugs are gone from the magazine, `wait` how long the new
//! one takes that it has to have now, and `next` how long until there is a full one if it doesn't fire before that. The lowest
//! bit of `windup` is the trigger, down or up, and the rest how much longer a pull that came too soon is remembered.

use crate::combat::Weapon;
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, Vec3Fp, ticks};
use crate::mech::Mech;
use crate::world::World;

/// A pull that comes at most so many ticks before the rifle is ready counts.
const REMEMBERS: u16 = 9;

/// What is in such a rifle, for whoever draws it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Magazine {
    pub rounds: u16,
    pub most: u16,
    /// How far the new one is in, 0 to 1, while it has to have one. Nothing if it doesn't.
    pub changes: Option<Fp>,
}

impl Mech {
    /// Nothing for a mech without such a rifle.
    pub fn magazine(&self, rig: &Rig) -> Option<Magazine> {
        if self.loadout.weapon(Slot::RightHand) != Weapon::Slug {
            return None;
        }
        let (mount, own) = (&self.weapons[Slot::RightHand.mount()], &rig.weapons[Slot::RightHand.mount()]);
        let most = own.shell_count.to_num::<u16>().max(1);
        let whole = Fp::from_num(ticks(own.shell_reload).max(1));
        let changes = (mount.wait > 0).then(|| (Fp::ONE - Fp::from_num(mount.wait) / whole).max(Fp::ZERO));
        Some(Magazine { rounds: most.saturating_sub(mount.left), most, changes })
    }
}

impl World {
    pub(crate) fn fire_slugs(&mut self, index: usize, slot: Slot, down: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let (most, fresh) = (tuning.shell_count.to_num::<u16>().max(1), ticks(tuning.shell_reload).max(1));
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if mount.next == 0 || mount.wait == 0 && mount.left >= most {
            (mount.left, mount.next) = (0, 0);
        }
        let was_down = mount.windup & 1 == 1;
        let asked = if down && !was_down { REMEMBERS } else { (mount.windup >> 1).saturating_sub(1) };
        let fires = asked > 0 && mount.wait == 0 && mount.next <= fresh;
        mount.windup = if fires { 0 } else { asked << 1 } | u16::from(down);
        if !fires {
            return;
        }
        mount.left += 1;
        mount.next = fresh + ticks(tuning.shell_gap).max(1);
        if mount.left >= most {
            (mount.wait, mount.next) = (fresh, fresh);
        }
        self.mechs[index].sights[slot.mount()] = Vec3Fp::ZERO;
        self.fire_sighted(index, slot, tuning.shell_speed, tuning.shell_recoil);
        self.mechs[index].sights[slot.mount()] = Vec3Fp::ZERO;
    }
}
