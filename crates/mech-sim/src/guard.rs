//! A shield that is held up in front for as long as its trigger is down. It takes most of every hit on itself and lets
//! the rest through, and once it has taken as much as it can, it is gone for a while. While it is down it mends.
//! Raised only a moment before something strikes, it takes all of that for nothing. That is what to aim for: holding it
//! up all the time wears it out, and most mechs can't fire from behind it.
//!
//! How much is missing from it is in [`Mech::wards`]. Its [`Mount`](crate::mech::Mount) counts how long it is gone in
//! `wait`, what is left of the moment in `windup`, whether it is up in `left`, and how long until there is a moment again
//! in `next`.
//!
//! Some have a seam in the middle that a gun behind them fires through: see `guard_gap`. It parts while that gun glows, and until
//! a moment after the shot. `left` is [`APART`] then, and nothing is stopped.

use crate::combat::Weapon;
use crate::loadout::Slot;
use crate::math::{Fp, Vec3Fp, mul, ticks};
use crate::mech::{Mech, forward};
use crate::tell::tell_of;
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// The cosine of how far round to each side it reaches.
const REACHES: Fp = Fp::lit("0.1");
/// What `left` says while its seam is open.
const APART: u16 = 2;
const HANDS: [Slot; 2] = [Slot::RightHand, Slot::LeftHand];

impl Mech {
    /// The hand that has such a shield, up or not.
    pub fn guard(&self) -> Option<Slot> {
        HANDS.into_iter().find(|hand| self.loadout.weapon(*hand) == Weapon::Guard)
    }

    /// The same if it is up.
    pub fn guarding(&self) -> Option<Slot> {
        self.guard().filter(|hand| self.weapons[hand.mount()].left == 1)
    }

    /// Whether it is held up, but open for the gun behind it.
    pub fn is_apart(&self) -> bool {
        self.guard().is_some_and(|hand| self.weapons[hand.mount()].left == APART)
    }

    /// The hand whose shield is between it and a place on or outside its body.
    fn guards_from(&self, at: Vec3Fp) -> Option<Slot> {
        let out = (at - self.position).flat().normalized();
        self.guarding().filter(|_| out.dot(forward(self.aim_yaw)) > REACHES)
    }

    /// How much of it is left, from 0 to 1, and 0 for as long as it is gone. `own` is what its rig says of that weapon.
    pub fn guard_left(&self, own: &Tuning) -> Fp {
        let Some(slot) = self.guard().filter(|slot| self.weapons[slot.mount()].wait == 0) else { return Fp::ZERO };
        Fp::ONE - self.wards[hand(slot)] / own.guard_most.max(Fp::ONE)
    }
}

fn hand(slot: Slot) -> usize {
    usize::from(slot == Slot::LeftHand)
}

impl World {
    /// Whether the gun behind a shield with a seam is about to come out through that, or still there.
    fn fires_through(&self, index: usize, slot: Slot) -> bool {
        let gap = ticks(self.rigs[index].weapons[slot.mount()].guard_gap);
        let (mech, Some(gun)) = (&self.mechs[index], slot.other_hand()) else { return false };
        let tell = tell_of(mech.loadout.weapon(gun), &self.rigs[index].weapons[gun.mount()]);
        let Some(tell) = tell.filter(|_| gap > 0) else { return false };
        let mount = &mech.weapons[gun.mount()];
        mount.windup > 0 || mount.wait > 0 && mount.wait + ticks(tell.windup) + gap > ticks(tell.reload)
    }

    /// Up for as long as the trigger is held, if it isn't broken.
    pub(crate) fn hold_guard(&mut self, index: usize, slot: Slot, pulled: bool) {
        let own = self.rigs[index].weapons[slot.mount()];
        let opens = self.fires_through(index, slot);
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if !pulled || mount.wait > 0 {
            (mount.left, mount.windup) = (0, 0);
            return;
        }
        if opens {
            (mount.left, mount.windup, mount.next) = (APART, 0, ticks(own.guard_again));
            return;
        }
        mount.windup = mount.windup.saturating_sub(1);
        if mount.left != 1 {
            // Whoever only taps it again and again gets one moment out of that, and not a wall.
            if mount.next == 0 {
                mount.windup = ticks(own.guard_moment);
            }
            mount.left = 1;
            self.tell(index, EventKind::Primed { mount: slot.mount() as u8 });
        }
        self.mechs[index].weapons[slot.mount()].next = ticks(own.guard_again);
    }

    /// While it is down, or gone, what it took mends. Also in the blade, and while its mech reels.
    pub(crate) fn mend_guards(&mut self, index: usize) {
        let Some(slot) = self.mechs[index].guard() else { return };
        let own = self.rigs[index].weapons[slot.mount()];
        let mech = &mut self.mechs[index];
        if mech.stagger_ticks > 0 || mech.blade.open() {
            let mount = &mut mech.weapons[slot.mount()];
            (mount.left, mount.windup) = (0, 0);
        }
        let mount = mech.weapons[slot.mount()];
        let store = &mut mech.wards[hand(slot)];
        if mount.wait > 0 {
            // It comes back whole.
            *store = Fp::ZERO;
        } else if mount.left == 0 {
            *store = (*store - own.guard_most / (ticks(own.guard_mends).max(1) as i32)).max(Fp::ZERO);
        }
    }

    /// Whether this weapon has to wait because its mech stands behind its shield.
    pub(crate) fn behind_a_guard(&self, index: usize, slot: Slot) -> bool {
        self.mechs[index].guarding().is_some_and(|hand| hand != slot && self.rigs[index].weapons[hand.mount()].guard_fires == 0)
    }

    /// Whether a shield is up between this mech and a place on or outside its body.
    pub fn has_a_shield_up(&self, victim: usize, at: Vec3Fp) -> bool {
        self.mechs.get(victim).is_some_and(|mech| mech.warded(at).is_some() || mech.guards_from(at).is_some())
    }

    /// What of a hit, its damage and its impact, gets past the shields of whoever it strikes, if any of it does.
    pub(crate) fn past_the_shields(
        &mut self,
        victim: usize,
        id: u32,
        at: Vec3Fp,
        (damage, impact): (Fp, Fp),
    ) -> Option<(Fp, Fp)> {
        if self.swallowed(victim, id, at, damage) { None } else { self.past_the_guard(victim, id, at, (damage, impact)) }
    }

    /// The same for one bite of a beam that comes this way. A wide one meets a shield all over. It counts where it comes from
    /// then, and not where its middle passes, unless that is `at` this place on the shield, and some shields wear down slower under it: see `guard_bite`.
    pub(crate) fn past_a_wide_beam(
        &mut self,
        victim: usize,
        way: Vec3Fp,
        at: Option<Vec3Fp>,
        (damage, impact): (Fp, Fp),
    ) -> Option<(Fp, Fp)> {
        let unit = self.unit(victim);
        let at = at.unwrap_or(unit.middle() - way.scaled(unit.size.radius));
        if self.swallowed(victim, 0, at, damage) { None } else { self.worn(victim, 0, at, (damage, impact), true) }
    }

    /// The same for what a [`Weapon::Ward`] has never stopped.
    pub(crate) fn past_the_guard(&mut self, victim: usize, id: u32, at: Vec3Fp, hit: (Fp, Fp)) -> Option<(Fp, Fp)> {
        self.worn(victim, id, at, hit, false)
    }

    fn worn(&mut self, victim: usize, id: u32, at: Vec3Fp, (damage, impact): (Fp, Fp), wide: bool) -> Option<(Fp, Fp)> {
        let Some(slot) = self.mechs.get(victim).and_then(|mech| mech.guards_from(at)) else { return Some((damage, impact)) };
        let own = self.rigs[victim].weapons[slot.mount()];
        let mech = &mut self.mechs[victim];
        if mech.weapons[slot.mount()].windup > 0 {
            self.tell(victim, EventKind::Stopped { id, at });
            return None;
        }
        let through = mul(damage, own.guard_through / 100);
        let store = &mut mech.wards[hand(slot)];
        let most = if wide { mul(own.guard_most, own.guard_bite / 100) } else { Fp::MAX };
        *store += (damage - through).min(most);
        let broken = *store >= own.guard_most;
        if broken {
            *store = Fp::ZERO;
            mech.weapons[slot.mount()] = Default::default();
            mech.weapons[slot.mount()].wait = ticks(own.guard_gone).max(1);
        }
        self.tell(victim, EventKind::Swallowed { id, at });
        if broken {
            self.tell(victim, EventKind::ShieldBroken { mount: slot.mount() as u8 });
        }
        // It never throws its mech off balance: that is what a shield is for.
        (through > 0).then_some((through, Fp::ZERO))
    }
}
