//! What fires many at once: slugs, rockets, shells that fall from high up, and a shell full of bomblets.

use crate::combat::{Projectile, Weapon, lead, stray};
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, ticks, wide_mul};
use crate::mech::forward;
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// A place where a mortar shell is about to fall.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Marked {
    /// Whose shell it is, by place in [`World::mechs`].
    pub owner: u8,
    /// From which of its weapons, by [`Slot::mount`].
    pub mount: u8,
    /// On whatever is highest there. In space it can be anywhere.
    pub at: Vec3Fp,
    /// Ticks until the shell is there.
    pub ticks: u16,
}

/// To the right of `way` and up from it, both square to it.
fn across(way: Vec3Fp) -> (Vec3Fp, Vec3Fp) {
    let flat = way.flat();
    // Straight up or down there is no right, so any will do.
    let flat = if flat.length_squared() < wide_mul(Fp::lit("0.01"), Fp::lit("0.01")) {
        Vec2Fp::new(Fp::ZERO, Fp::NEG_ONE)
    } else {
        flat.normalized()
    };
    let right = Vec3Fp::new(-flat.z, Fp::ZERO, flat.x);
    let up = Vec3Fp::new(
        mul(right.y, way.z) - mul(right.z, way.y),
        mul(right.z, way.x) - mul(right.x, way.z),
        mul(right.x, way.y) - mul(right.y, way.x),
    );
    (right, up)
}

/// For its last ticks a shell is in flight like any other, and hits whatever is in its way.
const LAST: u16 = 30;
/// How fast it falls then.
const FALLING: Fp = fp_int(460);
/// Seconds that bomblets take to come down, more or less.
const RAINS: Fp = Fp::lit("0.6");
/// As far up as a shell looks for a roof to fall on.
const SKY: Fp = fp_int(600);

impl World {
    /// What a shot of this unit looks and sounds like: a scatter cannon may fire bolts of light, like a laser cannon's.
    pub fn looks_like(&self, unit: usize, weapon: Weapon) -> Weapon {
        let light = weapon == Weapon::Scatter
            && self.rigs.get(unit).is_some_and(|rig| rig.weapons.iter().any(|own| own.scatter_light > 0));
        if light { Weapon::Cannon } else { weapon }
    }

    /// All of them together, each a little off the line.
    pub(crate) fn launch_slugs(&mut self, index: usize, slot: Slot) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let way = self.sighted(index, slot, from, tuning.scatter_speed);
        // Evenly over a disc, each a golden angle on from the last, and turned a little further with every shot.
        let slugs = tuning.scatter_slugs.to_num::<i32>();
        let (right, up) = across(way);
        let turned = self.next_id.wrapping_mul(7_919);
        for number in 0..slugs {
            let (cos, sin) = cos_sin((number as u32).wrapping_mul(25_031).wrapping_add(turned) as u16);
            let out = (Fp::from_num(number * 2 + 1) / (slugs * 2)).sqrt();
            let out = mul(mul(tuning.scatter_spread, Fp::lit("0.01745")), out);
            let way = (way + right.scaled(mul(cos, out)) + up.scaled(mul(sin, out))).normalized();
            self.launch(index, slot, from, way.scaled(tuning.scatter_speed));
        }
        self.kick(index, way, tuning.scatter_recoil);
    }

    /// One of the volley, from one side's rack and then the other's. Each goes for the same place, a little off.
    pub(crate) fn launch_rocket(&mut self, index: usize, slot: Slot) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        mount.left -= 1;
        mount.next = ticks(tuning.volley_gap).max(1);
        let side = if mount.left % 2 == 1 { Fp::ONE } else { Fp::NEG_ONE };
        let rack = mech.place(side * 3, fp_int(14), fp_int(-3));
        let from = self.clear_of_walls(index, rack);
        // Shaken up, so that two in a row have nothing to do with each other.
        let dice = (self.next_id ^ self.next_id >> 4).wrapping_mul(2_246_822_519);
        let way = stray(self.sighted(index, slot, from, tuning.volley_speed), tuning.volley_spread, dice ^ dice >> 15);
        self.launch(index, slot, from, way.scaled(tuning.volley_speed));
    }

    /// Throws a shell up and out of sight, and marks where it will come down. Every other one is meant for
    /// where the target is, and the others for where it will be. Without gravity there is nothing below to
    /// land on, so a shell comes from above all the same, and goes off at the place itself.
    pub(crate) fn mark_for_a_shell(&mut self, index: usize, slot: Slot) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        if tuning.mortar_ranks > 0 {
            self.mark_out_a_lane(index, slot, &tuning);
            return;
        }
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        mount.left -= 1;
        mount.next = ticks(tuning.mortar_gap).max(1);
        let left = mount.left;
        let fall = ticks(tuning.mortar_fall).max(LAST + 1);
        let aim = match self.mechs[index].lock_target.filter(|_| self.mechs[index].locked) {
            Some(target) => {
                let target = self.seems(index, usize::from(target));
                let ahead = if left.is_multiple_of(2) { tuning.mortar_fall } else { Fp::ZERO };
                target.middle() + target.velocity.scaled(ahead)
            }
            None => self.looked_at(index),
        };
        // The first is dead on. The rest go round it, further and further out.
        let number = tuning.mortar_count.to_num::<i32>() - 1 - i32::from(left);
        let (cos, sin) = cos_sin((number as u32).wrapping_mul(25_031) as u16);
        let out = tuning.mortar_scatter * number.max(0) / (tuning.mortar_count.to_num::<i32>() - 1).max(1);
        let at = if self.arena.space.is_some() {
            // Spread out as the shooter sees it, so that there is no way out of it that is always good.
            let (right, up) = across((aim - self.mechs[index].middle()).normalized());
            aim + right.scaled(mul(cos, out)) + up.scaled(mul(sin, out))
        } else {
            let sky = Vec3Fp::up(SKY).with_flat(aim.flat() + Vec2Fp::new(cos, sin).scaled(out));
            // Not into nothing, where there is no ground.
            let Some((share, _)) = self.first_touch(sky, Vec3Fp::up(-SKY - fp_int(80))) else {
                return;
            };
            sky - Vec3Fp::up(mul(SKY + fp_int(80), share))
        };
        self.marked.push(Marked { owner: index as u8, mount: slot.mount() as u8, at, ticks: fall });
        self.tell(index, EventKind::Lobbed { mount: slot.mount() as u8, at });
    }

    /// All of a salvo at once, in two files along both sides of the way to the target. They come down in pairs, one after
    /// another, the nearest to the shooter first. Between them is a lane where nothing falls.
    fn mark_out_a_lane(&mut self, index: usize, slot: Slot, tuning: &Tuning) {
        /// It isn't drawn any longer than this from the shooter, and it begins so far ahead of them.
        const FAR: Fp = fp_int(330);
        const AHEAD: Fp = fp_int(36);
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        let pairs = (i32::from(mount.left) + 1) / 2;
        (mount.left, mount.next) = (0, 0);
        let mech = &self.mechs[index];
        let (feet, middle) = (mech.position, mech.middle());
        let aim = match mech.lock_target.filter(|_| mech.locked) {
            Some(target) => {
                let target = self.seems(index, usize::from(target));
                target.middle() + target.velocity.scaled(tuning.mortar_fall / 3)
            }
            None => self.looked_at(index),
        };
        let to = (aim - feet).flat();
        let (along, across) = match to == Vec2Fp::ZERO {
            true => (forward(mech.aim_yaw), forward(mech.aim_yaw.wrapping_add(0x4000))),
            false => (to.normalized(), Vec2Fp::new(-to.normalized().z, to.normalized().x)),
        };
        // It goes on for a while behind whoever it is for.
        let far = (to.length() + tuning.mortar_scatter).min(FAR).max(AHEAD * 2);
        let fall = ticks(tuning.mortar_fall).max(LAST + 1);
        for number in 0..pairs * 2 {
            let (pair, side) = (number / 2, if number % 2 == 0 { Fp::ONE } else { Fp::NEG_ONE });
            let out = AHEAD + (far - AHEAD) * pair / (pairs - 1).max(1);
            let flat = along.scaled(out) + across.scaled(mul(side, tuning.mortar_ranks / 2));
            let at = if self.arena.space.is_some() {
                // The lane is drawn as the shooter sees it.
                let way = (aim - middle).normalized();
                middle + way.scaled(out) + Vec3Fp::ZERO.with_flat(across.scaled(mul(side, tuning.mortar_ranks / 2)))
            } else {
                let sky = Vec3Fp::up(SKY).with_flat(feet.flat() + flat);
                let Some((share, _)) = self.first_touch(sky, Vec3Fp::up(-SKY - fp_int(80))) else { continue };
                sky - Vec3Fp::up(mul(SKY + fp_int(80), share))
            };
            let later = ticks(tuning.mortar_gap * pair);
            self.marked.push(Marked { owner: index as u8, mount: slot.mount() as u8, at, ticks: fall + later });
            // The others are heard as they go up: see below.
            if later == 0 {
                self.tell(index, EventKind::Lobbed { mount: slot.mount() as u8, at });
            }
        }
    }

    /// How far the standards of this one are up, from 0 to 1: from when it gives an order until a while after that has been
    /// carried out.
    pub fn standards(&self, index: usize) -> Fp {
        /// Seconds that they stay up, and that the way up and down takes.
        const UP: Fp = fp_int(6);
        const TAKES: Fp = Fp::lit("0.5");
        let Some(mech) = self.mechs.get(index).filter(|mech| mech.alive()) else { return Fp::ZERO };
        // There are none before the first step.
        let Some(rig) = self.rigs.get(index) else { return Fp::ZERO };
        let own = &rig.weapons[Slot::Shoulders.mount()];
        if own.mortar_ranks == 0 || mech.loadout.weapon(Slot::Shoulders) != Weapon::Mortar {
            return Fp::ZERO;
        }
        let mount = &mech.weapons[Slot::Shoulders.mount()];
        if mount.windup > 0 {
            return Fp::ONE;
        }
        let since = own.mortar_reload - Fp::from_num(mount.wait) / 60;
        if mount.wait == 0 || since > UP { Fp::ZERO } else { ((UP - since) / TAKES).min(Fp::ONE) }
    }

    /// How much sooner a light one of this side loads that stands here.
    pub(crate) fn rallied(&self, side: u8, at: Vec3Fp) -> Fp {
        let near = |index: &usize| {
            let Some(rig) = self.rigs.get(*index) else { return false };
            let own = &rig.weapons[Slot::Shoulders.mount()];
            own.mortar_rally > 0
                && self.side(*index) == side
                && (self.mechs[*index].position - at).length() < own.mortar_rally_reach
                && self.standards(*index) > 0
        };
        let best = (0..self.mechs.len()).filter(near).map(|index| self.rigs[index].weapons[Slot::Shoulders.mount()].mortar_rally);
        Fp::ONE + best.max().unwrap_or(Fp::ZERO) / 100
    }

    /// Brings down what was thrown up.
    pub(crate) fn drop_shells(&mut self) {
        if self.marked.is_empty() {
            return;
        }
        let mut marked = std::mem::take(&mut self.marked);
        for mark in &mut marked {
            mark.ticks -= 1;
            let own = &self.rigs[usize::from(mark.owner)].weapons[usize::from(mark.mount)];
            if own.mortar_ranks > 0 && mark.ticks == ticks(own.mortar_fall).max(LAST + 1) {
                self.tell(usize::from(mark.owner), EventKind::Lobbed { mount: mark.mount, at: mark.at });
            }
            if mark.ticks == LAST {
                let above = Vec3Fp::up(per_tick(FALLING) * i32::from(LAST));
                self.send_off(usize::from(mark.owner), Weapon::Mortar, mark.mount, mark.at + above, Vec3Fp::up(-FALLING));
                if self.arena.space.is_some() {
                    self.projectiles.last_mut().expect("just sent off").fuse = LAST;
                }
            }
        }
        marked.retain(|mark| mark.ticks > 0);
        self.marked = marked;
    }

    /// Whether a shell is about to land close to this mech.
    pub(crate) fn about_to_fall_on(&self, me: usize) -> bool {
        const NEAR: Fp = fp_int(26);
        /// Ticks. Time enough to be gone.
        const SOON: u16 = 24;
        let mech = &self.mechs[me];
        self.marked.iter().filter(|mark| mark.ticks < SOON && self.side(usize::from(mark.owner)) != self.side(me)).any(|mark| {
            let gap = mark.at - mech.position;
            gap.flat().length_squared() < wide_mul(NEAR, NEAR) && gap.y.abs() < NEAR
        })
    }

    /// A shell that is meant to be over the target when its fuse runs out.
    pub(crate) fn launch_cluster(&mut self, index: usize, slot: Slot) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        self.mechs[index].weapons[slot.mount()].left -= 1;
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let speed = tuning.cluster_speed;
        let target = match self.mechs[index].lock_target.filter(|_| self.mechs[index].locked) {
            Some(target) => {
                let target = self.seems(index, usize::from(target));
                // The bomblets take a while to come down, too.
                let going = target.velocity.scaled(RAINS);
                let going = if self.arena.space.is_some() { going } else { Vec3Fp::ZERO.with_flat(going.flat()) };
                lead(from, &target, speed) + going
            }
            None => self.looked_at(index),
        };
        let gap = target + Vec3Fp::up(tuning.cluster_height) - from;
        let way = gap.normalized();
        self.launch(index, slot, from, way.scaled(speed));
        let time = gap.length() / speed.max(Fp::ONE);
        self.projectiles.last_mut().expect("just launched").fuse = ticks(time).max(1);
        self.kick(index, way, tuning.cluster_recoil);
    }

    /// Opens a shell: its bomblets fly apart in rings and fall. Without gravity it throws them down.
    pub(crate) fn rain(&mut self, shell: &Projectile, at: Vec3Fp) {
        let tuning = self.rigs[usize::from(shell.owner)].weapons[usize::from(shell.mount)];
        let count = tuning.cluster_count.to_num::<i32>();
        let thrown = if self.arena.space.is_some() { tuning.cluster_height / RAINS } else { Fp::ZERO };
        for number in 0..count {
            // Each a golden angle on from the last, and further out: an even rain with no gap in it.
            let (cos, sin) = cos_sin((number as u32).wrapping_mul(25_031) as u16);
            let out = mul(tuning.cluster_spread, Fp::from_num(number * 2 + 1) / (count * 2));
            // They keep a little of the way the shell was going.
            let flat = Vec2Fp::new(cos, sin).scaled(out) + shell.velocity.flat().scaled(Fp::lit("0.04"));
            let velocity = Vec3Fp::up(fp_int(6 - 5 * (number % 4)) - thrown).with_flat(flat);
            self.send_off(usize::from(shell.owner), Weapon::Bomblet, shell.mount, at, velocity);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Arena, Buttons, Input, Loadout};

    #[test]
    fn light_ones_load_sooner_near_standards_that_are_up_and_only_their_own() {
        let mut made = Loadout::default();
        made.set(Slot::Shoulders, "ensigns").unwrap();
        let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -200), 0x8000)];
        let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns);
        let mut world = World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()]);
        let (own, other) = (world.side(0), world.side(1));
        let look =
            |world: &World, side| (world.rallied(side, Vec3Fp::ints(40, 0, 0)), world.rallied(side, Vec3Fp::ints(900, 0, 0)));
        for tick in 0..70 {
            assert_eq!(look(&world, own), (Fp::ONE, Fp::ONE), "they are still down");
            let buttons = if tick >= 60 { Buttons::SHOULDERS } else { Buttons::default() };
            world.step(&[Input { buttons, ..Input::default() }, Input::default()]);
            if world.standards(0) > 0 {
                break;
            }
        }
        let (near, far) = look(&world, own);
        assert!(near > Fp::lit("1.3") && far == Fp::ONE, "{near} {far}");
        assert_eq!(look(&world, other), (Fp::ONE, Fp::ONE));
    }
}
