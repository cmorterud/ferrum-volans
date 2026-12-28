//! Twin beams: a gun in each hand with a tank of its own. Each burns for a moment, from where its aim stood still since it
//! flashed, and fills again by itself. Pulled together they join into one great stream, and that takes all there is in both of them.
//! Somebody who has lost an arm has one gun left, and nothing for it to join.

use crate::beam::{AT_ONCE, BITE, LET_GO};
use crate::combat::{Blow, Weapon};
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, Vec3Fp, fp_int, per_tick, radians_per_tick, ticks};
use crate::mech::Mech;
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// The [`crate::Beam::strand`] of the stream that both guns join into.
pub const JOINED: u8 = 1;
/// While they gather for it, they swing this many times faster than while it burns.
const LOOSE: i32 = 4;
const HANDS: [Slot; 2] = [Slot::RightHand, Slot::LeftHand];

/// What the joined stream does each time it bites.
pub(crate) fn joined_blow(own: &Tuning) -> Blow {
    Blow { damage: own.twin_join_damage, impact: own.twin_join_impact, push: own.twin_join_push, blast: Fp::ZERO }
}

impl Mech {
    pub fn has_twins(&self) -> bool {
        self.loadout.weapon(Slot::RightHand) == Weapon::Twin
    }

    /// The hand that speaks for both: the right one, for as long as it is there.
    pub(crate) fn first_twin(&self) -> Slot {
        HANDS[usize::from(self.has_lost(Slot::RightHand))]
    }

    /// Whether both guns are at it together: they gather, or their stream burns.
    pub fn joins(&self) -> bool {
        self.has_twins() && self.beam.is_some()
    }

    /// Whether both have nothing left after that.
    pub fn is_emptied(&self) -> bool {
        let hand = self.first_twin();
        self.has_twins() && self.beam.is_none() && self.weapons[hand.mount()].next > 0 && !self.streams(hand)
    }

    /// Whether the gun in this hand burns by itself.
    fn streams(&self, hand: Slot) -> bool {
        self.weapons[hand.mount()].left > 0
    }

    /// How full the tanks for the right gun and the left one are, from 0 to 1.
    pub fn cells(&self, rig: &Rig) -> Option<[Fp; 2]> {
        if !self.has_twins() {
            return None;
        }
        let own = &rig.weapons[Slot::RightHand.mount()];
        // A gun that is gone never comes back, and that is a longer wait than fits in a number.
        let share = |of: u16, whole: Fp| {
            let whole = ticks(whole).max(1);
            Fp::from_num(of.min(whole)) / i32::from(whole)
        };
        let right = &self.weapons[Slot::RightHand.mount()];
        Some(HANDS.map(|hand| {
            let gun = &self.weapons[hand.mount()];
            let full = match () {
                _ if self.beam.is_some() && right.windup > 0 => Fp::ONE,
                _ if self.beam.is_some() => share(right.left, own.twin_join_burn),
                _ if gun.windup > 0 => Fp::ONE,
                _ if gun.left > 0 => share(gun.left, own.twin_burn),
                _ if self.is_emptied() => Fp::ONE - share(gun.wait, own.twin_empty),
                _ => Fp::ONE - share(gun.wait, own.twin_reload - own.twin_windup - own.twin_burn),
            };
            full.clamp(Fp::ZERO, Fp::ONE)
        }))
    }
}

impl World {
    /// Both guns at once, since each has to know what the other one does. `pulled` is the right trigger and the left one.
    pub(crate) fn fire_twins(&mut self, index: usize, pulled: [bool; 2]) {
        let own = self.rigs[index].weapons[Slot::RightHand.mount()];
        let mech = &self.mechs[index];
        if mech.beam.is_some() {
            return self.run_joined(index);
        }
        // One that already glows still joins the other. One that has flashed goes off by itself.
        let waits = |hand: Slot| {
            let gun = &mech.weapons[hand.mount()];
            !mech.has_lost(hand) && gun.left == 0 && (gun.wait == 0 || gun.windup > ticks(own.twin_flash))
        };
        if pulled == [true; 2] && HANDS.into_iter().all(waits) && !mech.charging && mech.burn_ticks == 0 {
            let from = self.clear_of_walls(index, self.between_twins(index));
            let way = self.aim(index, from, AT_ONCE);
            let mech = &mut self.mechs[index];
            mech.beam = Some(way);
            for hand in HANDS {
                let gun = &mut mech.weapons[hand.mount()];
                (gun.windup, gun.left, gun.next, gun.wait) = (0, 0, 0, LET_GO);
                mech.sights[hand.mount()] = Vec3Fp::ZERO;
            }
            mech.weapons[Slot::RightHand.mount()].windup = ticks(own.twin_join_charge).max(1);
            self.tell(index, EventKind::BeamCharging);
            return;
        }
        for (hand, pulled) in HANDS.into_iter().zip(pulled) {
            if !self.mechs[index].has_lost(hand) {
                self.fire_twin(index, hand, pulled);
            }
        }
    }

    /// Where the two streams become one.
    pub(crate) fn between_twins(&self, index: usize) -> Vec3Fp {
        self.mechs[index].place(Fp::ZERO, fp_int(10), fp_int(-12))
    }

    fn fire_twin(&mut self, index: usize, hand: Slot, pulled: bool) {
        let (at, own) = (hand.mount(), self.rigs[index].weapons[hand.mount()]);
        if self.wound_up(index, hand, pulled, EventKind::Primed { mount: at as u8 }) {
            let gun = &mut self.mechs[index].weapons[at];
            (gun.left, gun.next) = (ticks(own.twin_burn).max(1), 0);
            self.tell(index, EventKind::TwinFired { mount: at as u8 });
        }
        if self.mechs[index].weapons[at].left == 0 {
            return;
        }
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(hand));
        // It drags after its target, but not as fast as somebody can dash.
        let (now, want) = (self.sighted(index, hand, from, AT_ONCE), self.aim(index, from, AT_ONCE));
        let way = now.turned_toward(want, radians_per_tick(own.twin_turn)).normalized();
        let mech = &mut self.mechs[index];
        let far = (mech.sights[at] - from).length();
        mech.sights[at] = from + way.scaled(far);
        let gun = &mut mech.weapons[at];
        let bites = gun.next == 0;
        gun.left -= 1;
        gun.next = match () {
            _ if gun.left == 0 => 0,
            _ if bites => BITE,
            _ => gun.next,
        };
        mech.velocity = mech.velocity.with_flat(mech.velocity.flat() - way.flat().scaled(per_tick(own.twin_recoil)));
        self.burn_along(index, hand, 0, from, way, bites);
    }

    /// They gather, whether anybody still holds the triggers or not, and then burn as one.
    fn run_joined(&mut self, index: usize) {
        let own = self.rigs[index].weapons[Slot::RightHand.mount()];
        let from = self.clear_of_walls(index, self.between_twins(index));
        let want = self.aim(index, from, AT_ONCE);
        let mech = &mut self.mechs[index];
        let gun = &mut mech.weapons[Slot::RightHand.mount()];
        let gathers = gun.windup > 0;
        // The afterburner needs all of it. What has begun to burn is lost then.
        if mech.charging || mech.burn_ticks > 0 {
            (gun.windup, gun.left, mech.beam) = (0, 0, None);
            if !gathers {
                self.empty(index);
            }
            return;
        }
        let loose = gun.windup > ticks(own.twin_flash);
        let turn = radians_per_tick(own.twin_join_turn) * if loose { LOOSE } else { 1 };
        let way = mech.beam.map_or(want, |way| way.turned_toward(want, turn));
        mech.beam = Some(way);
        if gathers {
            gun.windup -= 1;
            if gun.windup == 0 {
                (gun.left, gun.next) = (ticks(own.twin_join_burn).max(1), 0);
                self.tell(index, EventKind::BeamFired);
            }
            return;
        }
        gun.left = gun.left.saturating_sub(1);
        let (bites, over) = (gun.next == 0, gun.left == 0);
        if bites {
            gun.next = BITE;
        }
        mech.velocity = mech.velocity.with_flat(mech.velocity.flat() - way.flat().scaled(per_tick(own.twin_join_recoil)));
        self.burn_along(index, Slot::RightHand, JOINED, from, way, bites);
        if over {
            self.mechs[index].beam = None;
            self.empty(index);
        }
    }

    /// Nothing is left in either. `next` says so until they are full again.
    fn empty(&mut self, index: usize) {
        let own = self.rigs[index].weapons[Slot::RightHand.mount()];
        for hand in HANDS {
            let gun = &mut self.mechs[index].weapons[hand.mount()];
            (gun.wait, gun.next) = (ticks(own.twin_empty).max(1), ticks(own.twin_empty).max(1));
        }
    }
}
