//! The moment before a heavy shot. The gun glows and follows its target, and then it flashes and its aim stands still,
//! until the shot goes there. A dash on the glow comes to nothing, and one in the flash gets clear of it.

use crate::beam::AT_ONCE;
use crate::combat::{Weapon, lead, stray};
use crate::loadout::{CHEST, Slot};
use crate::math::{Fp, Vec3Fp, fp_int, radians_per_tick, ticks};
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// A shot that passes this near is one to get away from.
const CLOSE: Fp = fp_int(11);

/// How a gun announces a shot.
#[derive(Copy, Clone)]
pub(crate) struct Tell {
    /// Seconds from the pull to the shot, the last of which its aim stands still.
    pub windup: Fp,
    pub flash: Fp,
    pub reload: Fp,
    /// How fast what comes out flies, to aim ahead by.
    pub speed: Fp,
}

/// The tell of this weapon, with the numbers of whoever carries it.
pub(crate) fn tell_of(weapon: Weapon, own: &Tuning) -> Option<Tell> {
    let (windup, flash, reload, speed) = match weapon {
        Weapon::Cannon => (own.cannon_windup, own.cannon_flash, own.cannon_reload, own.cannon_speed),
        Weapon::Plasma => (own.plasma_windup, own.plasma_flash, own.plasma_reload, own.plasma_speed),
        Weapon::Shell => (own.shell_windup, own.shell_flash, own.shell_reload, own.shell_speed),
        Weapon::Scatter => (own.scatter_windup, own.scatter_flash, own.scatter_reload, own.scatter_speed),
        Weapon::Rocket => (own.volley_windup, own.volley_flash, own.volley_reload, own.volley_speed),
        Weapon::Twin => (own.twin_windup, own.twin_flash, own.twin_reload, AT_ONCE),
        Weapon::Rifle => (own.rifle_windup, own.rifle_flash, own.rifle_reload, AT_ONCE),
        // From when it is let go.
        Weapon::Swell => (own.swell_fuse, own.swell_flash, own.swell_reload, AT_ONCE),
        _ => return None,
    };
    Some(Tell { windup, flash, reload, speed })
}

impl World {
    /// One pull winds the weapon at `slot` up, and tells of it with `begins`. Whether this is the tick that it goes off in.
    pub(crate) fn wound_up(&mut self, index: usize, slot: Slot, pulled: bool, begins: EventKind) -> bool {
        let at = slot.mount();
        let Some(tell) = tell_of(self.mechs[index].loadout.weapon(slot), &self.rigs[index].weapons[at]) else { return false };
        let mount = &mut self.mechs[index].weapons[at];
        if pulled && mount.wait == 0 {
            mount.wait = ticks(tell.reload).max(1);
            // One more, since this tick counts it down too.
            mount.windup = ticks(tell.windup) + 1;
            self.mechs[index].sights[at] = Vec3Fp::ZERO;
            self.tell(index, begins);
        }
        self.winds(index, slot, tell)
    }

    /// Counts it down, and takes aim once it flashes.
    pub(crate) fn winds(&mut self, index: usize, slot: Slot, tell: Tell) -> bool {
        let at = slot.mount();
        let mount = &mut self.mechs[index].weapons[at];
        if mount.windup == 0 {
            return false;
        }
        mount.windup -= 1;
        let left = mount.windup;
        if left <= ticks(tell.flash) && self.mechs[index].sights[at] == Vec3Fp::ZERO {
            let from = self.mechs[index].muzzle(slot);
            self.mechs[index].sights[at] = self.sight(index, from, tell.speed, Fp::from_num(left) / 60);
        }
        left == 0
    }

    /// Where to shoot at, if the shot leaves so many seconds from now and both go on as they do.
    fn sight(&self, index: usize, from: Vec3Fp, speed: Fp, later: Fp) -> Vec3Fp {
        let mech = &self.mechs[index];
        let from = from + mech.velocity.scaled(later);
        let Some(target) = mech.lock_target.filter(|_| mech.locked) else {
            let to = self.looked_at(index);
            return from + self.bent(index, self.swayed(index, (to - from).normalized())).scaled((to - from).length());
        };
        let mut target = self.seems(index, usize::from(target));
        target.position = target.position + target.velocity.scaled(later);
        let gap = lead(from, &target, speed) - from;
        let miss = self.misses_by(index, target.velocity);
        let way = gap.normalized();
        // By the number of the next shot, so that every one goes its own way.
        let way = if miss == 0 { way } else { stray(way, miss, self.next_id.wrapping_mul(2_654_435_769)) };
        from + self.bent(index, self.swayed(index, way)).scaled(gap.length())
    }

    /// The way to shoot from `from`: at what the weapon there took aim at, or else where the aim is now.
    pub(crate) fn sighted(&self, index: usize, slot: Slot, from: Vec3Fp, speed: Fp) -> Vec3Fp {
        let to = self.mechs[index].sights[slot.mount()];
        if to == Vec3Fp::ZERO { self.aim(index, from, speed) } else { (to - from).normalized() }
    }

    /// The way a stream of rounds goes. It is as slow to follow the aim as the gun is heavy, so whoever dashes across it
    /// leaves it behind.
    pub(crate) fn stream(&mut self, index: usize, mount: usize, from: Vec3Fp) -> Vec3Fp {
        let own = &self.rigs[index].weapons[mount];
        let (want, most) = (self.aim(index, from, own.rotary_speed), radians_per_tick(own.rotary_turn));
        let now = &mut self.mechs[index].sights[mount];
        *now = if *now == Vec3Fp::ZERO { want } else { now.turned_toward(want, most).normalized() };
        *now
    }

    /// The first gun that has flashed and is about to shoot somebody where they stand.
    pub(crate) fn about_to_be_shot(&self, me: usize) -> Option<Weapon> {
        let here = self.unit(me);
        let foes = self.mechs.iter().enumerate().filter(|(index, mech)| mech.alive() && self.side(*index) != here.side);
        foes.flat_map(|(index, mech)| Slot::MOUNTS.map(|slot| (index, mech, slot))).find_map(|(index, mech, slot)| {
            let (at, weapon) = (slot.mount(), mech.loadout.weapon(slot));
            let own = &self.rigs.get(index)?.weapons[at];
            let tell = tell_of(weapon, own)?;
            let to = mech.sights[at];
            if to == Vec3Fp::ZERO || mech.weapons[at].windup == 0 {
                return None;
            }
            let from = mech.muzzle(slot);
            // Where they will be when it is there, if they don't do anything about it.
            let far = (here.middle() - from).length();
            let when = far / tell.speed.max(Fp::ONE) + Fp::from_num(mech.weapons[at].windup) / 60;
            let there = here.middle() + here.velocity.scaled(when.min(fp_int(3))) - from;
            let way = (to - from).normalized();
            let miss = there - way.scaled(there.dot(way));
            let close = if weapon == Weapon::Swell { own.swell_size + fp_int(5) } else { CLOSE };
            (there.dot(way) > 0 && miss.length() < close && far / 2 < weapon.range()).then_some(weapon)
        })
    }

    /// A gun that glows for this mech and still follows it, of those that `counts` lets through.
    pub(crate) fn glows_for(&self, me: usize, counts: fn(Weapon) -> bool) -> Option<Weapon> {
        let (side, target) = (self.side(me), Some(me as u8));
        let foes = self.mechs.iter().enumerate().filter(|(index, mech)| mech.alive() && self.side(*index) != side);
        let foes = foes.filter(|(_, mech)| mech.lock_target == target);
        foes.flat_map(|(index, mech)| Slot::MOUNTS.map(|slot| (index, mech, slot))).find_map(|(index, mech, slot)| {
            let weapon = mech.loadout.weapon(slot);
            (counts(weapon) && mech.weapons[slot.mount()].windup > 0 && !self.flashes(index, slot)).then_some(weapon)
        })
    }

    /// Whether the gun at `slot` has flashed: its aim stands still.
    pub fn flashes(&self, index: usize, slot: Slot) -> bool {
        let (mech, at) = (&self.mechs[index], slot.mount());
        tell_of(mech.loadout.weapon(slot), &self.tuning).is_some()
            && mech.weapons[at].windup > 0
            && mech.sights[at] != Vec3Fp::ZERO
    }

    /// Four volleys, each after a flash of its own and each at one place.
    pub(crate) fn fire_rockets(&mut self, index: usize, slot: Slot, pulled: bool) {
        let own = self.rigs[index].weapons[slot.mount()];
        let at = slot.mount();
        if pulled && self.mechs[index].weapons[at].wait == 0 {
            let mount = &mut self.mechs[index].weapons[at];
            (mount.left, mount.next) = (own.volley_count.to_num(), 0);
        }
        if self.wound_up(index, slot, pulled, EventKind::Primed { mount: at as u8 }) {
            self.mechs[index].weapons[at].next = 0;
        }
        let each = (own.volley_count / own.volley_rolls.max(Fp::ONE)).to_num::<u16>().max(1);
        while self.mechs[index].weapons[at].windup == 0
            && self.mechs[index].weapons[at].left > 0
            && self.mechs[index].weapons[at].next == 0
        {
            self.launch_rocket(index, slot);
            let mech = &mut self.mechs[index];
            if mech.weapons[at].left > 0 && mech.weapons[at].left.is_multiple_of(each) {
                mech.weapons[at].windup = ticks(own.volley_rest).max(ticks(own.volley_flash)) + 1;
                mech.sights[at] = Vec3Fp::ZERO;
            }
        }
    }

    /// Forgets what the guns that have nothing left to fire aimed at.
    pub(crate) fn lower_sights(&mut self, index: usize) {
        let mech = &mut self.mechs[index];
        for at in 0..=CHEST {
            let mount = if at == CHEST { &mech.chest } else { &mech.weapons[at] };
            if mount.windup == 0 && mount.left == 0 {
                mech.sights[at] = Vec3Fp::ZERO;
            }
        }
    }
}
