//! Cuts that leave the sword. For as long as it is held a mech cuts the air, and each cut flies on as an edge of
//! light as wide as a street: the first lies flat, the next stands upright, and the last is both at once. The way
//! out of a flat one is up, and out of an upright one to the side. They cut missiles, shells and plasma out of
//! the air, and fade not far away.

use crate::combat::{Projectile, Weapon, touch};
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, ticks};
use crate::mech::Mech;
use crate::world::{EventKind, World};

/// Ticks until one is as wide as it gets.
const OPENS: i32 = 8;
/// How many places along its edge are tried on a mech. Between two of them there is less room than a mech needs.
const PLACES: i32 = 9;
/// How near one has to come to a shot to cut it.
const SHOTS: Fp = fp_int(4);

/// How far a mech is with its cuts.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Carving {
    /// How many it has made. While this is 0 it draws the sword back for the first.
    pub made: u16,
    /// How many are still to come.
    pub left: u16,
    /// How far it is from the last one to the next, or from the press to the first, from 0 to 1.
    pub on: Fp,
}

impl Mech {
    /// What its sword is doing, if it is that kind and doing anything.
    pub fn carving(&self, rig: &Rig) -> Option<Carving> {
        let (mount, own) = (&self.weapons[Slot::RightHand.mount()], &rig.weapons[Slot::RightHand.mount()]);
        if self.loadout.weapon(Slot::RightHand) != Weapon::Crescent || self.blade.open() {
            return None;
        }
        let on = |left: u16, whole: Fp| (Fp::ONE - Fp::from_num(left) / i32::from(ticks(whole).max(1))).max(Fp::ZERO);
        let whole = own.crescent_cuts.to_num::<u16>();
        if mount.windup > 0 {
            return Some(Carving { made: 0, left: whole, on: on(mount.windup, own.crescent_windup) });
        }
        // After the last one it still counts down, for as long as the arm needs to come to rest.
        let busy = mount.left > 0 || mount.next > 0;
        busy.then(|| Carving {
            made: whole.saturating_sub(mount.left).max(1),
            left: mount.left,
            on: on(mount.next, own.crescent_gap),
        })
    }
}

impl World {
    /// `windup` is how long the sword is still drawn back, `left` how many cuts are to come, and `next` when.
    pub(crate) fn carve(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let whole = tuning.crescent_cuts.to_num::<u16>().max(1);
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if mount.windup == 0 && mount.left == 0 {
            if pulled && mount.wait == 0 {
                (mount.windup, mount.next) = (ticks(tuning.crescent_windup).max(1), 0);
                self.tell(index, EventKind::Primed { mount: slot.mount() as u8 });
            }
            return;
        }
        if mount.windup > 0 {
            mount.windup -= 1;
            if mount.windup > 0 {
                return;
            }
            mount.left = whole;
        } else if !pulled {
            // Whoever stops early is ready again sooner.
            let used = Fp::from_num(whole - mount.left) / i32::from(whole);
            mount.wait = mul(Fp::from_num(ticks(tuning.crescent_reload)), used).to_num::<u16>().max(1);
            mount.left = 0;
            return;
        }
        if mount.next > 0 {
            return;
        }
        mount.left -= 1;
        mount.next = ticks(tuning.crescent_gap).max(1);
        let (last, number) = (mount.left == 0, whole - mount.left);
        if last {
            mount.wait = ticks(tuning.crescent_reload).max(1);
        }
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let way = self.aim(index, from, tuning.crescent_speed);
        let fades = ticks(tuning.crescent_reach / tuning.crescent_speed).max(1);
        for upright in [false, true] {
            if last || upright == number.is_multiple_of(2) {
                self.launch(index, slot, from, way.scaled(tuning.crescent_speed));
                let shot = self.projectiles.last_mut().expect("just launched");
                (shot.upright, shot.fuse) = (upright, fades);
            }
        }
        // It steps into each of them.
        self.kick(index, -way, tuning.crescent_step);
    }

    /// Half of how wide one is by now, along its edge.
    pub fn half_edge(&self, crescent: &Projectile) -> Fp {
        let open = Fp::from_num(i32::from(crescent.age).min(OPENS)) / OPENS;
        mul(self.maker(crescent).crescent_width / 2, Fp::lit("0.25") + open * 3 / 4)
    }

    /// The first enemy that one runs into in this tick, and how far along that is.
    pub(crate) fn carved(&self, crescent: &Projectile, way: Vec3Fp, before: &[Vec3Fp]) -> Option<(Fp, usize)> {
        let (along, half) = (crescent.edge(), self.half_edge(crescent));
        let side = self.side(usize::from(crescent.owner));
        let mut first: Option<(Fp, usize)> = None;
        for (index, unit) in self.units().filter(|(_, unit)| unit.alive && unit.side != side) {
            let (from, moved) = (crescent.position - before[index], unit.position - before[index]);
            // Nearly everybody is far from nearly all of them.
            if from.length() > half + way.length() + unit.size.height + unit.size.radius {
                continue;
            }
            let places = (0..PLACES).map(|place| along.scaled(mul(half, Fp::from_num(place * 2 - PLACES + 1) / (PLACES - 1))));
            let share = places.filter_map(|off| touch(from + off, way - moved, unit.size, crescent.weapon.radius())).min();
            if let Some(share) = share
                && first.is_none_or(|(best, _)| share < best)
                // What is behind a wall is safe from the part that would have to go through it.
                && self.in_sight(crescent.position, unit.middle())
            {
                first = Some((share, index));
            }
        }
        first
    }

    /// Where on its edge it went into this one, when its middle was at `at`.
    pub(crate) fn carved_at(&self, crescent: &Projectile, at: Vec3Fp, victim: usize) -> Vec3Fp {
        let (along, half) = (crescent.edge(), self.half_edge(crescent));
        let to = self.unit(victim).middle() - at;
        at + along.scaled(to.dot(along).clamp(-half, half))
    }

    /// Whatever else flies and meets one of them is cut in two.
    pub(crate) fn cut_out_of_the_air(&mut self) {
        let edges: Vec<_> = self
            .projectiles
            .iter()
            .filter(|shot| shot.weapon == Weapon::Crescent)
            .map(|shot| (shot.position, shot.velocity, shot.edge(), self.half_edge(shot), self.side(usize::from(shot.owner))))
            .collect();
        if edges.is_empty() {
            return;
        }
        let mut cut = Vec::new();
        for (place, shot) in self.projectiles.iter().enumerate() {
            if !shot.weapon.is_metal() && shot.weapon != Weapon::Plasma {
                continue;
            }
            let side = self.side(usize::from(shot.owner));
            let met = edges.iter().any(|(at, velocity, along, half, own)| {
                let (ahead, to) = (velocity.normalized(), shot.position - *at);
                // The way one has gone past the other in this tick.
                let passed = (*velocity - shot.velocity).per_tick().length();
                let (on, off) = (to.dot(ahead), to.dot(*along));
                let over = (to - ahead.scaled(on) - along.scaled(off)).length();
                *own != side && on <= SHOTS && on >= -SHOTS - passed && off.abs() <= *half + SHOTS && over <= SHOTS
            });
            if met {
                cut.push(place);
            }
        }
        for place in cut.into_iter().rev() {
            let shot = self.projectiles.remove(place);
            self.tell(usize::from(shot.owner), EventKind::Burst { id: shot.id, weapon: shot.weapon, at: shot.position });
        }
    }
}

impl Projectile {
    /// Which way the edge of a crescent runs: level across its way, or upright.
    pub fn edge(&self) -> Vec3Fp {
        let ahead = self.velocity.normalized();
        let flat = ahead.flat();
        let across = if flat == Vec2Fp::ZERO { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { flat.normalized() };
        let across = Vec3Fp::ZERO.with_flat(Vec2Fp::new(-across.z, across.x));
        if !self.upright {
            return across;
        }
        // At right angles to both.
        Vec3Fp {
            x: mul(across.y, ahead.z) - mul(across.z, ahead.y),
            y: mul(across.z, ahead.x) - mul(across.x, ahead.z),
            z: mul(across.x, ahead.y) - mul(across.y, ahead.x),
        }
        .normalized()
    }
}
