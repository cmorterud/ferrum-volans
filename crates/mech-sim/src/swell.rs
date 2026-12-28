//! Groundswell's cannon. It charges for as long as its trigger is held, and sooner if its mech is braced (brace.rs). Let go, it
//! flashes, and then a beam comes out of it that is far wider than a mech is tall. It takes everything along its way with it
//! (swath.rs), and swings after its target slowly: whoever keeps going gets out of it. How wide it is and how long it burns
//! goes with how much was in the cannon. Nothing calls it back.
//!
//! What was in the cannon is in `left` of its [`Mount`](crate::mech::Mount), in hundredths of a tick of charging, until the beam
//! is out. From when it is let go, `windup` counts down to the beam, and `next` is then how long that still burns.

use crate::beam::{AT_ONCE, BITE, LET_GO};
use crate::combat::Weapon;
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, Vec3Fp, mul, per_tick, radians_per_tick, ticks};
use crate::mech::Mech;
use crate::tell::tell_of;
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// The mount of a cannon like that.
const GUN: usize = 0;
/// Let go with less than this in it, nothing comes.
const LEAST: Fp = Fp::lit("0.25");
/// How wide a beam with next to nothing in it would be, and how long it would burn, next to a whole one.
const THIN: Fp = Fp::lit("0.35");
const HUNDRED: i32 = 100;

fn whole(own: &Tuning) -> u16 {
    ticks(own.swell_charge).clamp(1, 600) * HUNDRED as u16
}

impl Mech {
    /// How much is in its cannon, from 0 to 1, and nothing if it isn't charging one, or about to fire it.
    pub fn swelling(&self, rig: &Rig) -> Option<Fp> {
        let held = self.loadout.weapon(Slot::RightHand) == Weapon::Swell && self.weapons[GUN].left > 0 && self.beam.is_none();
        held.then(|| (Fp::from_num(self.weapons[GUN].left / 10) / i32::from(whole(&rig.weapons[GUN]) / 10)).min(Fp::ONE))
    }

    /// Whether it charges such a cannon and hasn't let go yet.
    pub(crate) fn swells(&self) -> bool {
        self.loadout.weapon(Slot::RightHand) == Weapon::Swell
            && self.weapons[GUN].left > 0
            && self.weapons[GUN].windup == 0
            && self.beam.is_none()
    }

    /// How wide the beam is that burns out of such a cannon, next to that of a full one, and nothing if none does.
    pub(crate) fn flooding(&self) -> Option<Fp> {
        let burns = self.loadout.weapon(Slot::RightHand) == Weapon::Swell && self.beam.is_some();
        burns.then(|| Fp::from_num(self.weapons[GUN].left) / HUNDRED)
    }

    /// How much of it is still to come, from 1 down to 0.
    pub(crate) fn still_burns(&self, rig: &Rig) -> Fp {
        (Fp::from_num(self.weapons[GUN].next) / i32::from(ticks(rig.weapons[GUN].swell_burn).max(1))).min(Fp::ONE)
    }
}

impl World {
    pub(crate) fn fire_swell(&mut self, index: usize, slot: Slot, pulled: bool) {
        let own = self.rigs[index].weapons[slot.mount()];
        let braced = self.mechs[index].steadied(&self.rigs[index]) == Fp::ONE;
        let held = self.mechs[index].swelling(&self.rigs[index]);
        let fumbles = self.fumbles(index);
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        if mech.beam.is_some() {
            self.keep_flooding(index, slot);
            return;
        }
        if mount.windup == 0 {
            // The afterburner takes all of it.
            if mech.charging || mech.burn_ticks > 0 {
                if held.is_some() {
                    (mount.left, mount.wait) = (0, LET_GO);
                }
                return;
            }
            if pulled {
                if mount.wait > 0 || fumbles {
                    return;
                }
                if held.is_none() {
                    self.tell(index, EventKind::BeamCharging);
                }
                let step = if braced { own.swell_hurry } else { Fp::from_num(HUNDRED) }.to_num::<u16>().max(1);
                let mount = &mut self.mechs[index].weapons[slot.mount()];
                let full = whole(&own);
                let was = mount.left;
                mount.left = (was + step).min(full);
                if was < full && mount.left == full {
                    self.tell(index, EventKind::Brimming);
                }
                return;
            }
            let Some(held) = held else { return };
            if held < LEAST {
                (mount.left, mount.wait) = (0, LET_GO);
                return;
            }
            let Some(tell) = tell_of(Weapon::Swell, &own) else { return };
            (mount.windup, mount.wait) = (ticks(tell.windup) + 1, LET_GO);
            mech.sights[slot.mount()] = Vec3Fp::ZERO;
            self.tell(index, EventKind::Primed { mount: slot.mount() as u8 });
        }
        let Some(tell) = tell_of(Weapon::Swell, &own) else { return };
        if !self.winds(index, slot, tell) {
            return;
        }
        let share = THIN + mul(Fp::ONE - THIN, held.unwrap_or(Fp::ONE));
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let way = self.sighted(index, slot, from, AT_ONCE);
        let burns = mul(Fp::from_num(ticks(own.swell_burn)), share).to_num::<u16>().max(1);
        let mech = &mut self.mechs[index];
        mech.beam = Some(way);
        let mount = &mut mech.weapons[slot.mount()];
        mount.left = (share * HUNDRED).to_num();
        // It is counted down before it burns.
        (mount.next, mount.wait) = (burns + 1, burns + ticks(own.swell_reload));
        self.tell(index, EventKind::BeamFired);
    }

    /// The beam burns on, and swings after the aim.
    fn keep_flooding(&mut self, index: usize, slot: Slot) {
        let own = self.rigs[index].weapons[slot.mount()];
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let want = self.aim(index, from, AT_ONCE);
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        // The afterburner puts it out.
        if mount.next == 0 || mech.charging || mech.burn_ticks > 0 {
            (mount.left, mount.next) = (0, 0);
            mech.beam = None;
            mech.sights[slot.mount()] = Vec3Fp::ZERO;
            return;
        }
        let bites = mount.next.is_multiple_of(BITE);
        let way = mech.beam.map_or(want, |way| way.turned_toward(want, radians_per_tick(own.swell_turn)));
        mech.beam = Some(way);
        mech.velocity = mech.velocity.with_flat(mech.velocity.flat() - way.flat().scaled(per_tick(own.swell_recoil)));
        self.burn_along(index, slot, 0, from, way, bites);
    }
}
