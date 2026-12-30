//! Mechs that come apart: an enemy who is down to less than half of its armor loses an arm, and the gun in it.
//!
//! It is the arm that has been hit the most, so where the shots go matters. What is left of the mech fights on, a little
//! lighter: with the gun in its other hand and what is on its shoulders, or with a weapon for both hands in the right one, which
//! takes it longer. It never happens to the side of the person who plays, and a mech that comes back has both arms again.
//!
//! The rule is behind `limb_on` in the [`crate::Tuning`]. [`World::take_arm`], for whoever tells a story, isn't.

use crate::combat::Weapon;
use crate::loadout::Slot;
use crate::math::{Vec2Fp, Vec3Fp, mul, ticks};
use crate::mech::{Mech, Mount, Part, forward};
use crate::world::{EventKind, World};

/// The arms that a mech has lost.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Lost {
    pub right: bool,
    pub left: bool,
}

impl Lost {
    pub fn any(self) -> bool {
        self.right || self.left
    }
}

impl Mech {
    /// Whether the weapon in this slot is gone together with the arm that held it. One for both hands is held in the other.
    pub fn has_lost(&self, slot: Slot) -> bool {
        !self.loadout.held_in_both()
            && match slot {
                Slot::RightHand => self.lost.right,
                Slot::LeftHand => self.lost.left,
                _ => false,
            }
    }

    /// Tons that went with its arms.
    pub(crate) fn weighs_less(&self) -> i32 {
        let arm = self.loadout.get(Slot::Arms).weight / 2;
        [(self.lost.right, Slot::RightHand), (self.lost.left, Slot::LeftHand)]
            .into_iter()
            .filter(|(gone, _)| *gone)
            .map(|(_, hand)| arm + if self.has_lost(hand) { self.loadout.get(hand).weight } else { 0 })
            .sum()
    }

    /// Never ready again.
    pub(crate) fn forget_lost_guns(&mut self) {
        for hand in [Slot::RightHand, Slot::LeftHand] {
            if self.has_lost(hand) {
                self.weapons[hand.mount()] = Mount { wait: u16::MAX, ..Mount::default() };
            }
        }
    }
}

impl World {
    /// Whether mechs come apart here.
    pub(crate) fn comes_apart(&self) -> bool {
        // In a duel of nothing but blades there is a time for that, and the duel says when.
        self.tuning.limb_on > 0 && !self.blades_only()
    }

    /// Whether what this mech does takes its right arm: the blade, and whatever is held in both hands.
    fn needs_its_right(&self, index: usize) -> bool {
        let mech = &self.mechs[index];
        // A gun in the chest stays where it is, and half of the shield before it goes sooner.
        let chested = mech.guard().is_some() && mech.loadout.weapon(Slot::RightHand) == Weapon::Shell;
        chested || mech.loadout.held_in_both() || mech.blade.open() || self.blades_only() || self.rend().is_some()
    }

    /// Whether a mech that takes longer over its weapon since it lost an arm gets no nearer to the next shot in this tick.
    pub(crate) fn fumbles(&self, index: usize) -> bool {
        let mech = &self.mechs[index];
        let whole = 100 + self.tuning.limb_slow.to_num::<u32>();
        let done = |tick: u32| u64::from(tick) * 100 / u64::from(whole);
        mech.lost.any() && mech.loadout.held_in_both() && done(self.tick + 1) == done(self.tick)
    }

    /// This mech was struck, and that way. If it was one blow too many for one of its arms, that is gone.
    pub(crate) fn lose_an_arm(&mut self, index: usize, push: Vec2Fp) {
        let mech = &self.mechs[index];
        let least = mul(self.rigs[index].body.armor_max, self.tuning.limb_at / 100);
        // Never the player, nor whoever fights beside them.
        if self.side(index) == self.side(0) || !self.comes_apart() || mech.lost.any() || mech.armor > least {
            return;
        }
        let [left, right] = [Part::LeftArm, Part::RightArm].map(|arm| mech.part_damage[arm as usize]);
        let ahead = forward(mech.body_yaw);
        // The one that has had the most, or the one on the side that this came from.
        let is_right = if left == right { push.dot(Vec2Fp::new(-ahead.z, ahead.x)) < 0 } else { right > left };
        self.take_arm(index, if is_right { Slot::RightHand } else { Slot::LeftHand }, Vec3Fp::ZERO.with_flat(push));
    }

    /// Tears an arm off this mech, whatever holds in this place otherwise, and its gun with it. `way` is the way that it was
    /// struck. A mech that needs its right arm loses the left one instead. Nothing happens if that is gone already.
    /// An ace who is on the way out of the fight can still lose one.
    ///
    /// Whoever only appears with an arm missing has it set in [`Mech::lost`].
    pub fn take_arm(&mut self, index: usize, hand: Slot, way: Vec3Fp) {
        let left = hand == Slot::LeftHand || self.needs_its_right(index);
        let there = self.is_there(index);
        let mech = &mut self.mechs[index];
        let arm = if left { &mut mech.lost.left } else { &mut mech.lost.right };
        if !there || std::mem::replace(arm, true) {
            return;
        }
        mech.wards[usize::from(left)] = Default::default();
        mech.forget_lost_guns();
        // It reels from that, but not for as long as somebody who is worn down.
        let reels = ticks(self.tuning.limb_reels);
        if mech.alive() && mech.stagger_ticks < reels {
            let tuning = self.rigs.get(index).map_or(self.tuning, |rig| rig.body);
            mech.stagger(&tuning);
            mech.stagger_ticks = reels;
        }
        self.tell(index, EventKind::LostArm { left, way });
    }
}
