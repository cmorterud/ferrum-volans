//! The coil: a beam that is wound up for as long as its mech likes, and let go all at once. It burns for
//! as long as it was wound, and nothing can call it back.

use crate::beam::{AT_ONCE, BITE, LET_GO};
use crate::combat::Weapon;
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, mul, per_tick, radians_per_tick, ticks};
use crate::mech::Mech;
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// Let go with less than this in it, there is no beam.
const LEAST: Fp = Fp::lit("0.2");
/// While it is wound, it swings this many times faster than while it burns.
const LOOSE: i32 = 6;

impl Mech {
    /// How much is in the coil, from 0 to 1: what has been wound, and then what is still to burn.
    pub(crate) fn wound(&self, rig: &Rig) -> Fp {
        let (mount, own) = (&self.weapons[Slot::RightHand.mount()], &rig.weapons[Slot::RightHand.mount()]);
        let share = if mount.left > 0 {
            Fp::from_num(mount.left) / i32::from(ticks(own.coil_burn).max(1))
        } else {
            Fp::ONE - Fp::from_num(mount.windup.saturating_sub(1)) / i32::from(ticks(own.coil_wind).max(1))
        };
        share.clamp(Fp::ZERO, Fp::ONE)
    }

    /// Whether it winds a coil and has not let go yet.
    pub(crate) fn winds(&self) -> bool {
        let coil = self.loadout.weapon(Slot::RightHand) == Weapon::Coil;
        coil && self.beam.is_some() && self.weapons[Slot::RightHand.mount()].left == 0
    }

    /// Whether its beam comes in a moment, whatever its pilot does.
    pub fn burns_soon(&self) -> bool {
        let mount = &self.weapons[Slot::RightHand.mount()];
        self.loadout.weapon(Slot::RightHand) == Weapon::Coil && self.beam.is_some() && mount.left > 0 && mount.windup > 0
    }

    /// Whether no more goes into the coil.
    pub(crate) fn is_wound_up(&self) -> bool {
        self.winds() && self.weapons[Slot::RightHand.mount()].windup == 1
    }
}

impl World {
    /// While it is wound, `windup` counts down to 1 and stays there. Let go, `left` is how long it will burn, and
    /// `windup` is the fuse.
    pub(crate) fn fire_coil(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning: Tuning = self.rigs[index].weapons[slot.mount()];
        let (winding, whole, vent) = (ticks(tuning.coil_wind).max(1), ticks(tuning.coil_burn).max(1), ticks(tuning.coil_vent));
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let wound = self.mechs[index].wound(&self.rigs[index]);
        let mech = &mut self.mechs[index];
        let other = slot.other_hand().map_or(0, |other| mech.weapons[other.mount()].windup);
        let mount = &mut mech.weapons[slot.mount()];
        // The afterburner takes all of it.
        if mech.charging || mech.burn_ticks > 0 {
            if mech.beam.take().is_some() {
                mount.wait = mount.wait.max(LET_GO);
            }
            (mount.windup, mount.left) = (0, 0);
            return;
        }
        if mech.beam.is_none() {
            if !pulled || mount.wait > 0 || other > 0 {
                return;
            }
            (mount.windup, mount.left, mount.next) = (winding + 1, 0, 0);
            self.tell(index, EventKind::BeamCharging);
        } else if mount.left == 0 && !pulled {
            if wound < LEAST {
                (mount.windup, mount.wait) = (0, LET_GO);
                mech.beam = None;
                return;
            }
            let share = |of: u16| mul(Fp::from_num(of), wound).to_num::<u16>().max(1);
            (mount.left, mount.windup) = (share(whole), ticks(tuning.coil_fuse).max(1));
            // Whatever ends it from here on, it cools for as long as it was wound.
            mount.wait = mount.windup + mount.left + share(vent);
            self.tell(index, EventKind::BeamCharging);
        }

        let want = self.aim(index, from, AT_ONCE);
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        let loose = mount.left == 0;
        let turn = radians_per_tick(tuning.coil_turn) * if loose { LOOSE } else { 1 };
        let way = mech.beam.map_or(want, |way| way.turned_toward(want, turn));
        mech.beam = Some(way);
        if loose {
            mount.windup = mount.windup.saturating_sub(1).max(1);
            return;
        }
        if mount.windup > 0 {
            mount.windup -= 1;
            if mount.windup == 0 {
                self.tell(index, EventKind::BeamFired);
            }
            return;
        }
        mount.left -= 1;
        let bites = mount.next == 0;
        if bites {
            mount.next = BITE;
        }
        if mount.left == 0 {
            mech.beam = None;
        }
        mech.velocity = mech.velocity.with_flat(mech.velocity.flat() - way.flat().scaled(per_tick(tuning.coil_recoil)));
        self.burn_along(index, slot, 0, from, way, bites);
    }
}
