//! Two rotary guns on one trigger, and forty-eight missiles on the other. The longer the guns fire, the hotter their barrels get
//! and the faster they turn. Let go in time and they cool. Hold on until they glow all through, and they stop until they have.
//!
//! The numbers of rounds and missiles are those of a rotary cannon and of a barrage, as the item that brings them changes
//! them: `rotary_rounds` is how many it takes to run too hot, `rotary_gap` the shortest time between two, and `rotary_reload` how
//! long they stand still after that.

use crate::combat::{Weapon, stray};
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, Vec3Fp, fp_int, mul, ticks};
use crate::mech::Mech;
use crate::world::World;

/// How two guns like that are doing, for whoever draws them or makes them heard.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Pouring {
    /// How fast the barrels turn and how hot they are, 0 to 1.
    pub spin: Fp,
    pub heat: Fp,
    /// They have run too hot, and stand still.
    pub vents: bool,
}

/// Missiles in one wave of a barrage, and ticks from the end of one to the next.
pub(crate) const WAVE: i32 = 16;
const BETWEEN: u16 = 20;
/// How much longer than the shortest time it takes from one round to the next with cold barrels.
const COLD: i32 = 3;

impl Mech {
    /// Nothing for a mech without such guns.
    pub fn pouring(&self, rig: &Rig) -> Option<Pouring> {
        if self.loadout.weapon(Slot::RightHand) != Weapon::Downpour {
            return None;
        }
        let (mount, own) = (&self.weapons[Slot::RightHand.mount()], &rig.weapons[Slot::RightHand.mount()]);
        let share = |some: u16, all: Fp| (Fp::from_num(some) / all.max(Fp::ONE)).min(Fp::ONE);
        let vents = mount.wait > 0;
        let heat =
            if vents { share(mount.wait, Fp::from_num(ticks(own.rotary_reload))) } else { share(mount.left, own.rotary_rounds) };
        Some(Pouring { spin: share(mount.windup, Fp::from_num(ticks(own.rotary_windup))), heat, vents })
    }
}

impl World {
    /// Lets the barrels run down and cool for as long as they don't fire, whatever else its mech does. It comes before [`World::pour`],
    /// which makes up for it.
    pub(crate) fn cool(&mut self, index: usize) {
        let at = Slot::RightHand.mount();
        let full = ticks(self.rigs[index].weapons[at].rotary_windup).max(1);
        let mech = &mut self.mechs[index];
        if mech.loadout.weapon(Slot::RightHand) != Weapon::Downpour {
            return;
        }
        let mount = &mut mech.weapons[at];
        if mount.windup < full {
            mount.left = mount.left.saturating_sub(1);
        }
        mount.windup = mount.windup.saturating_sub(1);
    }

    /// Both guns, for as long as it is held and they aren't too hot.
    pub(crate) fn pour(&mut self, index: usize, slot: Slot, held: bool) {
        /// How far off the two streams cross with nobody locked.
        const CROSS: Fp = fp_int(300);
        let hands = [Slot::RightHand, Slot::LeftHand];
        let tuning = self.rigs[index].weapons[slot.mount()];
        let (full, most) = (ticks(tuning.rotary_windup).max(1), tuning.rotary_rounds.to_num::<u16>().max(1));
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if held && mount.wait == 0 {
            mount.windup = (mount.windup + 2).min(full);
        }
        if !held || mount.wait > 0 || mount.windup < full {
            for hand in hands {
                self.mechs[index].sights[hand.mount()] = Vec3Fp::ZERO;
            }
            return;
        }
        // One stream from between the guns, which is slow to follow. They fire at the same place on it.
        let mech = &self.mechs[index];
        let muzzles = hands.map(|hand| mech.muzzle(hand));
        let middle = (muzzles[0] + muzzles[1]).scaled(Fp::lit("0.5"));
        let far = mech
            .lock_target
            .filter(|_| mech.locked)
            .map(|target| (self.seems(index, usize::from(target)).middle() - middle).length());
        let way = self.stream(index, slot.mount(), middle);
        let there = middle + way.scaled(far.unwrap_or(CROSS).max(fp_int(20)));
        self.mechs[index].sights[Slot::LeftHand.mount()] = way;

        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if mount.next > 0 {
            return;
        }
        // Slow while they are cold.
        let cold = Fp::ONE - (Fp::from_num(mount.left) / Fp::from_num(most) * 2).min(Fp::ONE);
        mount.next = ticks(tuning.rotary_gap + mul(tuning.rotary_gap * (COLD - 1), cold)).max(1);
        mount.left += 1;
        let hand = usize::from(mount.left % 2);
        if mount.left >= most {
            (mount.left, mount.windup) = (0, 0);
            mount.wait = ticks(tuning.rotary_reload).max(1);
        }
        let from = self.clear_of_walls(index, muzzles[hand]);
        let dice = self.next_id.wrapping_mul(2_654_435_769);
        let way = stray((there - from).normalized(), tuning.rotary_spread, dice);
        self.send_off(index, Weapon::Rotary, hands[hand].mount() as u8, from, way.scaled(tuning.rotary_speed));
        self.kick(index, way, tuning.rotary_recoil);
    }

    /// One of the missiles in its racks: forward out of a tube, the upper rows first. They leave in waves, which open like a wall and
    /// arrive one after another, so that it takes more than one dash to get away from all of them.
    pub(crate) fn launch_from_racks(&mut self, index: usize, slot: Slot) {
        /// Speed out of a tube.
        const EJECT: Fp = fp_int(95);
        let tuning = self.rigs[index].weapons[slot.mount()];
        let most: i32 = tuning.missile_count.to_num();
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        mount.left -= 1;
        let number = (most - 1 - i32::from(mount.left)).max(0);
        mount.next = if number % WAVE == WAVE - 1 { BETWEEN } else { ticks(tuning.missile_gap) };
        let side = if number % 2 == 0 { Fp::ONE } else { Fp::NEG_ONE };
        // Four beside each other in every row of a rack, from the outside in.
        let (column, row) = (number / 2 % 4, number / 8);
        let column = Fp::lit("1.5") - Fp::from_num(column);
        let out = Fp::lit("3.4") + mul(column, Fp::lit("0.66"));
        let up = Fp::lit("18.2") - Fp::lit("0.66") * row;
        let rack = mech.place(mul(side, out), up, Fp::lit("-1.5"));
        let wide = Fp::lit("0.42") + mul(column, Fp::lit("0.24"));
        let way =
            (mech.place(mul(side, wide), Fp::lit("0.62") - Fp::lit("0.09") * row, Fp::NEG_ONE) - mech.position).normalized();
        let carried = mech.velocity;
        let main = if mech.locked { mech.lock_target } else { None };
        let from = self.clear_of_walls(index, rack);
        let cone = self.rigs[index].body.lock_cone;
        let target = main.map(|main| self.share_out(index, main, number, most, cone));
        self.send_off(index, Weapon::Missile, slot.mount() as u8, from, way.scaled(EJECT) + carried);
        self.projectiles.last_mut().expect("just launched").target = target;
    }
}
