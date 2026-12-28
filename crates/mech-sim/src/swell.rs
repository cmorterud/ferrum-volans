//! Groundswell's cannon. It charges for as long as its trigger is held, and sooner if its mech is braced (brace.rs). Let go, it
//! flashes, and then a blast rolls out of it that is wider than a mech is tall. It ploughs through whatever gives way and bursts
//! on whatever doesn't. How wide it is and what it does goes with how much was in it.
//!
//! What is in the cannon is in `left` of its [`Mount`](crate::mech::Mount), in hundredths of a tick of charging. From when it is
//! let go, `windup` counts down to the shot. In flight, how full it was is in `off` of the [`Projectile`].

use crate::beam::LET_GO;
use crate::combat::{Projectile, Weapon};
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, Vec3Fp, mul, ticks};
use crate::mech::Mech;
use crate::tell::tell_of;
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// The mount of a cannon like that.
const GUN: usize = 0;
/// Let go with less than this in it, nothing comes.
const LEAST: Fp = Fp::lit("0.25");
/// How wide a blast with next to nothing in it would be, next to a whole one.
const THIN: Fp = Fp::lit("0.35");
const HUNDRED: i32 = 100;

fn whole(own: &Tuning) -> u16 {
    ticks(own.swell_charge).clamp(1, 600) * HUNDRED as u16
}

impl Mech {
    /// How much is in its cannon, from 0 to 1, and nothing if it isn't charging one, or about to fire it.
    pub fn swelling(&self, rig: &Rig) -> Option<Fp> {
        let held = self.loadout.weapon(Slot::RightHand) == Weapon::Swell && self.weapons[GUN].left > 0;
        held.then(|| (Fp::from_num(self.weapons[GUN].left / 10) / i32::from(whole(&rig.weapons[GUN]) / 10)).min(Fp::ONE))
    }

    /// Whether it charges such a cannon and hasn't let go yet.
    pub(crate) fn swells(&self) -> bool {
        self.loadout.weapon(Slot::RightHand) == Weapon::Swell && self.weapons[GUN].left > 0 && self.weapons[GUN].windup == 0
    }
}

impl Projectile {
    /// How wide such a blast is, and how strong, next to a whole one.
    pub fn swelled(&self) -> Fp {
        THIN + mul(Fp::ONE - THIN, self.off.x)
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
            (mount.windup, mount.wait) = (ticks(tell.windup) + 1, ticks(tell.windup) + ticks(tell.reload));
            mech.sights[slot.mount()] = Vec3Fp::ZERO;
            self.tell(index, EventKind::Primed { mount: slot.mount() as u8 });
        }
        let Some(tell) = tell_of(Weapon::Swell, &own) else { return };
        if !self.winds(index, slot, tell) {
            return;
        }
        let held = held.unwrap_or(Fp::ONE);
        self.mechs[index].weapons[slot.mount()].left = 0;
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let way = self.sighted(index, slot, from, own.swell_speed);
        self.launch(index, slot, from, way.scaled(own.swell_speed));
        if let Some(shot) = self.projectiles.last_mut() {
            shot.off = Vec3Fp { x: held, ..Vec3Fp::ZERO };
        }
        self.kick(index, way, mul(own.swell_recoil, held));
    }
}
