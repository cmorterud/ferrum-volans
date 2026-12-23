//! Flares: burning decoys that a mech with the fitting throws out of its back, by itself, when homing
//! missiles are fired at it. Most of the missiles go after them. The rest still have to be dodged, and
//! the next handful is a long time coming.

use crate::combat::{Projectile, Weapon};
use crate::loadout::{Loadout, Slot};
use crate::math::{Fp, Vec3Fp, fp_int, mul, per_tick, ticks};
use crate::world::{EventKind, World};

/// The fitting that throws them.
pub(crate) const FLARES: &str = "flares";

/// Light mechs send a few rockets at a time. It takes this many at once to be worth a salvo.
const WORTH_IT: usize = 6;
/// A missile this near one goes off.
const CAUGHT: Fp = fp_int(9);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Flare {
    /// Never used twice in one game, nor by a projectile.
    pub id: u32,
    /// Whose it is, by its place in [`World::mechs`].
    pub owner: u8,
    pub position: Vec3Fp,
    pub velocity: Vec3Fp,
    /// Ticks it has burnt.
    pub age: u16,
}

impl Loadout {
    pub fn has_flares(&self) -> bool {
        Slot::FITTINGS.iter().any(|slot| self.get(*slot).id == FLARES)
    }
}

impl World {
    /// Throws, moves and burns down every flare, and turns missiles after them.
    pub(crate) fn flare_up(&mut self) {
        for index in 0..self.mechs.len() {
            if self.mechs[index].loadout.has_flares() && self.mechs[index].alive() {
                self.throw_flares(index);
            }
        }
        if self.flares.is_empty() {
            return;
        }
        let burns = ticks(self.tuning.flare_burn);
        let gravity = if self.arena.space.is_some() { Fp::ZERO } else { per_tick(fp_int(24)) };
        let drag = Fp::lit("0.978");
        let (arena, props) = (&self.arena, &self.props);
        self.flares.retain_mut(|flare| {
            flare.age += 1;
            flare.velocity = flare.velocity.scaled(drag) - Vec3Fp::up(gravity);
            let way = flare.velocity.per_tick();
            match arena.first_touch_nearby(props, flare.position, way) {
                // It lies there and burns out.
                Some((share, _)) => {
                    // A little short of it, so that it doesn't sink in.
                    flare.position = flare.position + way.scaled((share - Fp::lit("0.05")).max(Fp::ZERO));
                    flare.velocity = Vec3Fp::ZERO;
                }
                None => flare.position = flare.position + way,
            }
            flare.age < burns
        });
        self.lead_astray();
    }

    fn throw_flares(&mut self, index: usize) {
        let tuning = self.tuning;
        let mount = &mut self.mechs[index].flares;
        mount.wait = mount.wait.saturating_sub(1);
        mount.next = mount.next.saturating_sub(1);
        if mount.wait == 0 && self.fired_upon(index) {
            let mount = &mut self.mechs[index].flares;
            mount.wait = ticks(tuning.flare_reload).max(1);
            mount.left = tuning.flare_count.to_num();
            mount.next = 0;
            self.tell(index, EventKind::Flares);
        }
        while self.mechs[index].flares.left > 0 && self.mechs[index].flares.next == 0 {
            let mech = &mut self.mechs[index];
            mech.flares.left -= 1;
            let left = i32::from(mech.flares.left);
            // Two at a time, one from each side.
            if left % 2 == 0 {
                mech.flares.next = ticks(tuning.flare_gap);
            }
            let side = if left % 2 == 0 { Fp::ONE } else { Fp::NEG_ONE };
            // They open like a pair of wings: the first go flat and wide, the last up and straight back.
            let step = Fp::from_num(left / 2) / (tuning.flare_count / 2).max(Fp::ONE);
            let out = mul(side, Fp::lit("0.18") + mul(step, Fp::lit("0.75")));
            let up = Fp::lit("0.55") - mul(step, Fp::lit("0.4"));
            let from = mech.place(side * 2, fp_int(12), fp_int(3));
            let way = (mech.place(out, up, Fp::ONE) - mech.position).normalized();
            let velocity = way.scaled(tuning.flare_speed) + mech.velocity;
            let position = self.clear_of_walls(index, from);
            let id = self.next_id;
            self.next_id = self.next_id.wrapping_add(1);
            self.flares.push(Flare { id, owner: index as u8, position, velocity, age: 0 });
        }
    }

    /// Whether something that homes has been fired at this mech, and it is worth a salvo.
    fn fired_upon(&self, index: usize) -> bool {
        let after = |shot: &&Projectile| shot.weapon == Weapon::Missile && shot.target == Some(index as u8);
        let mut coming = self.projectiles.iter().filter(after);
        coming.clone().any(|shot| self.is_mech(usize::from(shot.owner))) || coming.nth(WORTH_IT - 1).is_some()
    }

    /// Missiles that are after a mech with flares burning go after those instead: not all of them, and none
    /// that is already on its last stretch.
    fn lead_astray(&mut self) {
        let share: u32 = self.tuning.flare_fools.to_num();
        for shot in &mut self.projectiles {
            let Some(target) = shot.target.filter(|_| shot.weapon == Weapon::Missile && !shot.committed) else {
                continue;
            };
            // Always the same for one missile, so that it only gets one chance.
            let dice = shot.id.wrapping_mul(2_654_435_769) >> 16;
            if dice % 100 >= share {
                continue;
            }
            let mut burning = self.flares.iter().filter(|flare| flare.owner == target);
            let count = burning.clone().count();
            if count > 0 {
                let chosen = burning.nth((dice / 100) as usize % count).expect("one of them");
                (shot.target, shot.decoy) = (None, Some(chosen.id));
            }
        }
    }

    /// Where the flare is that a missile is after, or the lamp, if it still burns.
    pub(crate) fn decoy(&self, missile: &Projectile) -> Option<Vec3Fp> {
        let id = missile.decoy?;
        let lamp = || self.drones.iter().find(|lamp| lamp.id == id).map(|lamp| lamp.position);
        self.flares.iter().find(|flare| flare.id == id).map(|flare| flare.position).or_else(lamp)
    }

    /// Whether a missile has got to the flare it is after.
    pub(crate) fn caught(&self, missile: &Projectile) -> bool {
        self.decoy(missile).is_some_and(|at| (at - missile.position).length() < CAUGHT)
    }
}
