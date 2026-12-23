//! A storm on cables: for as long as it is held, lightning strikes from them at everybody who is near, all round, and
//! draws them in, and at the shells, missiles and plasma that are on their way. Nobody aims it. What it takes is to be there.

use crate::combat::Weapon;
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, Vec3Fp, fp_int, mul, ticks};
use crate::mech::Mech;
use crate::world::{EventKind, World};

/// How high above its feet the hoop is that the cables hang from.
const HOOP: Fp = fp_int(13);

impl Mech {
    /// How much of the storm is still in the cables, from 0 to 1, while it strikes or is about to.
    pub fn storm(&self, rig: &Rig) -> Option<Fp> {
        let (mount, own) = (&self.weapons[Slot::RightHand.mount()], &rig.weapons[Slot::RightHand.mount()]);
        if self.loadout.weapon(Slot::RightHand) != Weapon::Sting || mount.windup == 0 && mount.left == 0 {
            return None;
        }
        Some(if mount.left == 0 { Fp::ONE } else { Fp::from_num(mount.left) / i32::from(ticks(own.sting_time).max(1)) })
    }

    /// Whether it strikes at whatever is near.
    pub fn stings(&self) -> bool {
        let mount = &self.weapons[Slot::RightHand.mount()];
        self.loadout.weapon(Slot::RightHand) == Weapon::Sting && mount.left > 0 && mount.windup == 0
    }
}

impl World {
    /// `windup` is how long it still gathers, `left` how long it can go on, and `next` when it strikes again.
    pub(crate) fn sting(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let whole = ticks(tuning.sting_time).max(1);
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if mount.windup == 0 && mount.left == 0 {
            if pulled && mount.wait == 0 {
                (mount.windup, mount.next) = (ticks(tuning.sting_windup).max(1), 0);
                self.tell(index, EventKind::Primed { mount: slot.mount() as u8 });
            }
            return;
        }
        if mount.windup > 0 {
            mount.windup -= 1;
            if mount.windup == 0 {
                mount.left = whole;
            }
            return;
        }
        // What it didn't use, it doesn't have to gather again. A tap still costs something.
        mount.left -= 1;
        if !pulled || mount.left == 0 {
            let used = Fp::from_num(whole - mount.left) / i32::from(whole);
            mount.wait = mul(Fp::from_num(ticks(tuning.sting_reload)), used.max(Fp::lit("0.25"))).to_num::<u16>().max(1);
            mount.left = 0;
            return;
        }
        if mount.next == 0 {
            mount.next = ticks(tuning.sting_gap).max(1);
            self.strike_all_round(index, slot);
        }
        // `next` counts down with everything else that a mount waits for.
    }

    fn strike_all_round(&mut self, index: usize, slot: Slot) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let (hoop, side) = (self.mechs[index].place(Fp::ZERO, HOOP, Fp::ZERO), self.side(index));
        let reach = tuning.sting_reach;
        let near = |at: Vec3Fp| (at - hoop).length();
        let mut foes: Vec<(Fp, usize, Vec3Fp)> = self
            .units()
            .filter(|(_, unit)| unit.alive && unit.side != side)
            .map(|(foe, unit)| (near(unit.middle()) - unit.size.radius, foe, unit.middle()))
            .filter(|(gap, _, at)| *gap < reach && self.in_sight(hoop, *at))
            .collect();
        foes.sort_unstable_by_key(|(gap, foe, _)| (*gap, *foe));
        let mut cables = tuning.sting_cables.to_num::<usize>();
        for (_, foe, at) in foes.into_iter().take(cables) {
            cables -= 1;
            // From above, all of it goes to ground through them.
            let above = hoop.y - at.y > tuning.sting_height;
            let share = if above { tuning.sting_above / 100 } else { Fp::ONE };
            self.tell(index, EventKind::Stung { to: at, foe: true });
            // They don't let go of anybody.
            let pull = (hoop - at).flat().normalized().scaled(tuning.sting_pull);
            self.sear(foe, index, Weapon::Sting, at, mul(tuning.sting_damage, share), mul(tuning.sting_impact, share), pull);
            if let Some(mech) = self.mechs.get_mut(foe) {
                mech.energy = (mech.energy - tuning.sting_drain).max(Fp::ZERO);
            }
        }
        // The cables that are left go for what flies at it.
        let mut shots: Vec<(Fp, u32)> = self
            .projectiles
            .iter()
            .filter(|shot| {
                (shot.weapon.is_metal() || shot.weapon == Weapon::Plasma) && self.side(usize::from(shot.owner)) != side
            })
            .map(|shot| (near(shot.position), shot.id))
            .filter(|(gap, _)| *gap < reach)
            .collect();
        shots.sort_unstable();
        for (_, id) in shots.into_iter().take(cables) {
            let place = self.projectiles.iter().position(|shot| shot.id == id).expect("it is still there");
            let shot = self.projectiles.remove(place);
            self.tell(index, EventKind::Stung { to: shot.position, foe: false });
            self.tell(usize::from(shot.owner), EventKind::Burst { id: shot.id, weapon: shot.weapon, at: shot.position });
        }
    }
}
