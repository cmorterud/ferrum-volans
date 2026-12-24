//! Needles out of the spines on a mech's back. They don't fly at anybody. They fly out to a half circle that stands
//! round their target like an open fan, and go along with it for a moment. Then they stop dead and flash, points
//! inward, round the place where the target will be if it goes on as it does, and all of them close in on that at
//! once.
//!
//! The flash is the moment to dodge, and the way out is through the open side of the fan: toward whoever sent them,
//! or away. Whoever goes sideways goes with the fan, and meets the ones that come from there.

use crate::combat::{Projectile, Weapon, degrees, stray};
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, ticks};
use crate::mech::Mech;
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// Spines on each side.
const SPINES: i32 = 7;
/// Where they stand when they are open: the hub of the fan on the right, how far off straight up the first one is and
/// how far each is from the last, in degrees, and how long they are.
const HUB: (Fp, Fp, Fp) = (Fp::lit("1.2"), Fp::lit("13.2"), Fp::lit("2.6"));
const FIRST: i32 = 18;
const STEP: i32 = 22;
const LONG: [Fp; SPINES as usize] =
    [Fp::lit("10.5"), Fp::lit("12.6"), Fp::lit("13.5"), Fp::lit("13.2"), Fp::lit("11.9"), Fp::lit("10.3"), Fp::lit("8.7")];
/// Needles that leave in one tick.
const AT_ONCE: u16 = 2;
/// The few of the other trigger come from below: from how far round, in degrees from level, and out of which spine on.
const FEW_WIDE: i32 = 48;
const FEW_FROM: i32 = 3;
/// They reckon with no more speed than this. Whoever is faster is gone before they close.
const LEADS: Fp = fp_int(130);
/// While they hang there they creep the way they will go.
const CREEPS: Fp = fp_int(4);
/// How much further than to the middle of the fan they fly, as a share of that.
const PAST: Fp = Fp::lit("2.2");

/// How far a mech is with letting its needles go.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Bristling {
    /// From 0 as the spines begin to open to 1 as the first needles leave, and still 1 until the last one has.
    pub on: Fp,
    /// All of them, or only the few of the other trigger.
    pub all: bool,
}

/// What a needle is doing.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Quill {
    /// On its way to its place in the fan, and how far that is done, from 0 to 1.
    Opens(Fp),
    /// It hangs there and flashes, and how much of that is over. This is the time to dodge.
    Hangs(Fp),
    /// On its way in, or out again on the other side.
    Strikes,
}

/// Ticks to its place in the fan, and that it hangs there.
fn times(tuning: &Tuning, few: bool) -> (u16, u16) {
    let share = if few { tuning.quill_hurry / 100 } else { Fp::ONE };
    [tuning.quill_out, tuning.quill_hang].map(|time| ticks(mul(time, share)).max(2)).into()
}

fn is_few(slot: usize) -> bool {
    slot == Slot::LeftHand.mount()
}

impl Mech {
    /// What its spines are doing, if they are that kind and do anything.
    pub fn bristling(&self, rig: &Rig) -> Option<Bristling> {
        [Slot::RightHand, Slot::LeftHand].into_iter().find_map(|slot| {
            let (mount, own) = (&self.weapons[slot.mount()], &rig.weapons[slot.mount()]);
            if self.loadout.weapon(slot) != Weapon::Quill || mount.windup == 0 && mount.left == 0 {
                return None;
            }
            let few = is_few(slot.mount());
            let on = Fp::ONE - Fp::from_num(mount.windup) / i32::from(windup(own, few));
            Some(Bristling { on: on.max(Fp::ZERO), all: !few })
        })
    }

    /// The end of one of its spines when they are open. The first is the uppermost.
    fn tip(&self, spine: i32, left: bool) -> Vec3Fp {
        let spine = spine.clamp(0, SPINES - 1);
        let (cos, sin) = cos_sin(degrees(fp_int(FIRST + STEP * spine)) as u16);
        let long = LONG[spine as usize];
        let right = HUB.0 + mul(long, sin);
        self.place(if left { -right } else { right }, HUB.1 + mul(long, cos), HUB.2)
    }
}

fn windup(tuning: &Tuning, few: bool) -> u16 {
    let share = if few { tuning.quill_hurry / 100 } else { Fp::ONE };
    ticks(mul(tuning.quill_windup, share)).max(1)
}

impl World {
    /// `windup` is how long the spines still open, and `left` how many needles are still in them.
    pub(crate) fn bristle(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let few = is_few(slot.mount());
        let count = if few { tuning.quill_few } else { tuning.quill_count };
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if mount.windup == 0 && mount.left == 0 {
            if pulled && mount.wait == 0 {
                mount.windup = windup(&tuning, few);
                mount.wait = ticks(if few { tuning.quill_few_reload } else { tuning.quill_reload }).max(1);
                self.tell(index, EventKind::Primed { mount: slot.mount() as u8 });
            }
            return;
        }
        if mount.windup > 0 {
            mount.windup -= 1;
            if mount.windup > 0 {
                return;
            }
            mount.left = count.to_num();
        }
        for _ in 0..AT_ONCE.min(self.mechs[index].weapons[slot.mount()].left) {
            self.launch_quill(index, slot);
        }
    }

    fn launch_quill(&mut self, index: usize, slot: Slot) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let few = is_few(slot.mount());
        let most: i32 = if few { tuning.quill_few } else { tuning.quill_count }.to_num();
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        mount.left -= 1;
        // From the top down, one to each side by turns.
        let number = most - 1 - i32::from(mount.left);
        let (left, rank, half) = (number % 2 == 1, number / 2, (most / 2).max(1));
        let spine = if few { FEW_FROM + rank } else { rank * SPINES / half };
        let main = if mech.locked { mech.lock_target } else { None };
        let from = self.clear_of_walls(index, self.mechs[index].tip(spine, left));
        let cone = self.rigs[index].body.lock_cone;
        let target = main.map(|main| self.share_out(index, main, number, most, cone));

        // Its place, seen from the middle of the fan, which stands across the way from here to there.
        let middle = target.map_or_else(|| self.looked_at(index), |target| self.quill_middle(index, target, &tuning, few));
        let flat = (middle - self.mechs[index].middle()).flat();
        let ahead = if flat == Vec2Fp::ZERO { crate::mech::forward(self.mechs[index].aim_yaw) } else { flat.normalized() };
        let right = Vec3Fp::ZERO.with_flat(Vec2Fp::new(-ahead.z, ahead.x));
        let wide = if few { FEW_WIDE } else { 90 };
        let up = Fp::from_num((half - rank.min(half - 1)) * 2 - 1) * wide / (half * 2);
        let (cos, sin) = cos_sin(degrees(up) as u16);
        let side = if left { -cos } else { cos };
        let off = right.scaled(mul(side, tuning.quill_ring)) + Vec3Fp::up(mul(sin, tuning.quill_ring));

        // Those that leave later have as much less time, and all of them are there at once.
        let late = (number as u16) / AT_ONCE;
        let (out, hang) = times(&tuning, few);
        let late = late.min(out / 2);
        // Without a target nobody corrects it on the way, and its first step is one tick from now.
        let left = (out - late).saturating_sub(if target.is_some() { 1 } else { 2 });
        self.launch(index, slot, from, slowing(middle + off - from, left));
        let quill = self.projectiles.last_mut().expect("just launched");
        (quill.target, quill.off, quill.age) = (target, off, late);
        quill.fuse = out + hang + ticks(mul(tuning.quill_ring, PAST) / tuning.quill_speed).max(1);
    }

    /// Where the middle of a fan round this unit belongs: where it will be once the needles are there.
    fn quill_middle(&self, index: usize, target: u8, tuning: &Tuning, few: bool) -> Vec3Fp {
        let target = self.seems(index, usize::from(target));
        let (_, hang) = times(tuning, few);
        let until = Fp::from_num(hang) / crate::TICKS_PER_SECOND + tuning.quill_ring / tuning.quill_speed;
        let speed = target.velocity.length();
        let velocity = if speed > LEADS { target.velocity.scaled(LEADS / speed) } else { target.velocity };
        let mut middle = target.middle() + velocity.scaled(until);
        // Nobody falls through the ground.
        if self.arena.space.is_none() {
            middle.y = middle.y.max(target.middle().y.min(target.size.middle));
        }
        middle
    }

    pub(crate) fn guide_quill(&self, quill: &mut Projectile) {
        let tuning = *self.maker(quill);
        let few = is_few(usize::from(quill.mount));
        let (out, hang) = times(&tuning, few);
        let owner = usize::from(quill.owner);
        if quill.target.is_some_and(|target| !self.unit(usize::from(target)).alive) {
            quill.target = None;
        }
        if quill.age < out {
            let left = out - quill.age;
            quill.velocity = match quill.target {
                Some(target) => slowing(self.quill_middle(owner, target, &tuning, few) + quill.off - quill.position, left),
                None => quill.velocity.scaled(Fp::from_num(left) / i32::from(left + 1)),
            };
        } else if quill.age == out {
            // From here on it goes for that place, whoever is there by then.
            let middle = quill.target.map(|target| self.quill_middle(owner, target, &tuning, few));
            let middle = middle.map_or(quill.position - quill.off, |middle| self.strays_to(owner, quill, middle));
            quill.velocity = (middle - quill.position).normalized().scaled(CREEPS);
            quill.committed = true;
        } else if quill.age == out + hang {
            quill.velocity = quill.velocity.normalized().scaled(tuning.quill_speed);
        }
    }

    /// The same place as somebody finds it who doesn't aim that well, or is thrown about by a dash. All the
    /// needles of one fan are off by the same.
    fn strays_to(&self, owner: usize, quill: &Projectile, middle: Vec3Fp) -> Vec3Fp {
        let Some(target) = quill.target else { return middle };
        let from = self.mechs[owner].middle();
        let to = middle - from;
        let miss = self.misses_by(owner, self.seems(owner, usize::from(target)).velocity);
        let way = to.normalized();
        let way = if miss == 0 { way } else { stray(way, miss, self.tick.wrapping_mul(2_654_435_769)) };
        from + self.swayed(owner, way).scaled(to.length())
    }

    /// What this needle is doing, if it is one.
    pub fn quill(&self, shot: &Projectile) -> Option<Quill> {
        if shot.weapon != Weapon::Quill {
            return None;
        }
        let (out, hang) = times(self.maker(shot), is_few(usize::from(shot.mount)));
        Some(if shot.age < out {
            Quill::Opens(Fp::from_num(shot.age) / i32::from(out))
        } else if shot.age < out + hang {
            Quill::Hangs(Fp::from_num(shot.age - out) / i32::from(hang))
        } else {
            Quill::Strikes
        })
    }

    /// Whether needles are on their way to their places round this unit, and whether they hang there already, which is
    /// the moment to dodge them.
    pub(crate) fn needles_at(&self, unit: usize) -> Option<bool> {
        let side = self.side(unit);
        let coming = |shot: &&Projectile| shot.target == Some(unit as u8) && self.side(usize::from(shot.owner)) != side;
        self.projectiles.iter().filter(coming).filter_map(|shot| self.quill(shot)).fold(None, |told, quill| match quill {
            Quill::Opens(_) => told.or(Some(false)),
            Quill::Hangs(_) => Some(true),
            Quill::Strikes => told,
        })
    }

    /// Whether needles hang round this unit, and are about to close in on it.
    pub fn is_ringed(&self, unit: usize) -> bool {
        self.needles_at(unit) == Some(true)
    }
}

/// As fast as something has to be that comes to rest `gap` further on after so many ticks, slowing down all the way.
fn slowing(gap: Vec3Fp, left: u16) -> Vec3Fp {
    // Twice as fast as on the average, at first.
    gap.scaled(Fp::from_num(2 * crate::TICKS_PER_SECOND) / i32::from(left.max(1) + 1))
}
