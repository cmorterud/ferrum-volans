//! What fires many at once: slugs, rockets, shells that fall from high up, and a shell full of bomblets.

use crate::combat::{Projectile, Weapon, lead, stray};
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, ticks, wide_mul};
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

    /// Brings down what was thrown up.
    pub(crate) fn drop_shells(&mut self) {
        if self.marked.is_empty() {
            return;
        }
        let mut marked = std::mem::take(&mut self.marked);
        for mark in &mut marked {
            mark.ticks -= 1;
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
