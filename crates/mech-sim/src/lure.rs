//! The false light: a lamp that leaves its boom and hangs in the air to one side of its mech. Whoever has that mech
//! locked while the lamp burns, and can see it, aims at the lamp instead, and so do the missiles that were after the
//! mech. It bursts when it has burnt down or is shot, and that breaks the locks it had fooled.
//!
//! It is one of [`World::drones`], so that all that brings those down does the same to it.

use crate::combat::Weapon;
use crate::drones::Drone;
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, ticks};
use crate::mech::{Mech, forward};
use crate::units::Unit;
use crate::world::{EventKind, World};

/// What is left of its speed after each tick on the way to its place.
const SLOWS: Fp = Fp::lit("0.93");
/// Ticks until anybody takes it for its mech.
const CATCHES: u16 = 8;

impl Mech {
    pub fn has_lamp(&self) -> bool {
        self.loadout.weapon(Slot::Shoulders) == Weapon::Lure
    }

    /// Where it hangs from the boom.
    pub fn lamp_hook(&self) -> Vec3Fp {
        self.place(Fp::lit("-4.7"), fp_int(17), Fp::lit("-4.3"))
    }
}

impl World {
    /// The lamp of this mech, while it is out.
    pub fn lamp_of(&self, index: usize) -> Option<&Drone> {
        self.drones.iter().find(|drone| usize::from(drone.owner) == index).filter(|_| self.mechs[index].has_lamp())
    }

    /// Off to the side that the mech isn't going to, seen from where it looks, and up.
    pub(crate) fn send_lamp(&mut self, index: usize, slot: Slot) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let mech = &mut self.mechs[index];
        mech.weapons[slot.mount()].left = 0;
        let ahead = forward(mech.aim_yaw);
        let right = Vec2Fp::new(-ahead.z, ahead.x);
        let side = if mech.velocity.flat().dot(right) > 0 { Fp::NEG_ONE } else { Fp::ONE };
        // Standing still it goes to the left, over the side it hangs on.
        let side = if mech.velocity.flat().length() < 5 { Fp::NEG_ONE } else { side };
        let from = mech.lamp_hook();
        let flat = right.scaled(mul(side, tuning.lure_throw)) + ahead.scaled(tuning.lure_throw / 3);
        let gap = Vec3Fp::up(tuning.lure_throw / 5).with_flat(flat);
        let position = self.clear_of_walls(index, from);
        let share = self.first_touch(position, gap).map_or(Fp::ONE, |(share, _)| mul(share, Fp::lit("0.9")));
        // So much that it comes to rest there.
        let velocity = gap.scaled(mul(share, (Fp::ONE - SLOWS) * 60));
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        let armor = tuning.lure_armor;
        let owner = index as u8;
        self.drones.push(Drone { id, owner, seat: 0, target: None, position, velocity, armor, age: 0, clock: 0, sights: None });
        self.tell(index, EventKind::LampSent { at: position });
    }

    /// One tick of a lamp that is out. `false` once it is gone.
    pub(crate) fn hang_lamp(&mut self, lamp: &mut Drone) -> bool {
        let owner = usize::from(lamp.owner);
        let tuning = self.rigs[owner].weapons[Slot::Shoulders.mount()];
        lamp.age += 1;
        let alive = self.mechs[owner].alive();
        if alive && lamp.age < ticks(tuning.lure_burn) && lamp.armor > 0 {
            lamp.position = lamp.position + lamp.velocity.per_tick();
            lamp.velocity = lamp.velocity.scaled(SLOWS);
            self.draw_missiles(lamp);
            return true;
        }
        let at = lamp.position;
        self.tell(owner, EventKind::LampBurst { at });
        if alive {
            // It dazzles whoever looked into it.
            for index in 0..self.mechs.len() {
                if self.fooled_by(index, lamp) {
                    let mech = &mut self.mechs[index];
                    (mech.lock, mech.locked) = (Fp::ZERO, false);
                }
            }
            let (reach, damage) = (tuning.lure_blast, tuning.lure_damage);
            let side = Some(self.side(owner));
            self.blast_units(at, reach, damage, tuning.lure_impact, tuning.lure_push, owner, side);
            self.blast_props(at, reach, damage, owner, None);
        }
        false
    }

    /// Every missile after its mech that can still turn goes for the lamp.
    fn draw_missiles(&mut self, lamp: &Drone) {
        if lamp.age < CATCHES {
            return;
        }
        for shot in &mut self.projectiles {
            if shot.weapon == Weapon::Missile && shot.target == Some(lamp.owner) && !shot.committed {
                (shot.target, shot.decoy) = (None, Some(lamp.id));
            }
        }
    }

    /// Whether this mech takes that lamp for the mech that it is after.
    fn fooled_by(&self, index: usize, lamp: &Drone) -> bool {
        let reach = self.rigs.get(usize::from(lamp.owner)).map(|rig| rig.weapons[Slot::Shoulders.mount()].lure_reach);
        let gap = lamp.position - self.mechs[index].middle();
        lamp.age >= CATCHES
            && self.mechs[index].lock_target == Some(lamp.owner)
            && reach.is_some_and(|reach| gap.length() < reach)
            && self.in_sight(self.mechs[index].middle(), lamp.position)
    }

    /// The lamp that this mech takes for the one it has locked.
    pub fn fooled(&self, index: usize) -> Option<Vec3Fp> {
        let target = usize::from(self.mechs[index].lock_target?);
        if !self.is_mech(target) {
            return None;
        }
        self.lamp_of(target).filter(|lamp| lamp.armor > 0 && self.fooled_by(index, lamp)).map(|lamp| lamp.position)
    }

    /// A unit as this mech sees it: where it is, or where its lamp hangs.
    pub fn seems(&self, index: usize, target: usize) -> Unit {
        let unit = self.unit(target);
        match self.fooled(index).filter(|_| self.mechs[index].lock_target.map(usize::from) == Some(target)) {
            Some(at) => Unit { position: at - Vec3Fp::up(unit.size.middle), velocity: Vec3Fp::ZERO, ..unit },
            None => unit,
        }
    }
}
