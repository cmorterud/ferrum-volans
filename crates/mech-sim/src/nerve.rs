//! What this game rewards: flying straight into the fire, and speed.
//!
//! A shot that only just misses a mech which is moving fills its nerve. A press spends all of that at once: a
//! reprisal, which is a storm of spears that go for everybody ahead. And the faster a mech goes, the harder its shots
//! hit. A quick boost dodges, and so it fills the nerve, but it breaks the momentum. That makes the
//! rhythm of a fight: dodge to fill up, straighten out, and strike.
//!
//! All of it is behind one switch, `nerve_on` in the [`Tuning`]. With that at 0 nothing in here does anything.

use crate::combat::{Projectile, Weapon};
use crate::level::Level;
use crate::loadout::CHEST;
use crate::math::{Fp, FpWide, Vec3Fp, approach, fp_int, mul, per_tick, radians_per_tick, sqrt_wide, ticks, wide_mul};
use crate::mech::Mech;
use crate::survival::Upgrade;
use crate::tuning::Tuning;
use crate::units::Unit;
use crate::world::{EventKind, World};

/// How a mech's nerve is doing.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Nerve {
    /// What near misses have filled of it. 1 is full.
    pub charge: Fp,
    /// How much its speed adds to its shots, from 0 to 1. It follows the speed, a moment behind.
    pub momentum: Fp,
    /// It got its speed from a dash and still coasts on it, which counts for no more than boosting does.
    pub dashed: bool,
    /// Ticks until the first spear of a reprisal leaves, and how many are still to leave.
    pub windup: u16,
    pub left: u16,
}

/// A single shot counts for no more damage than this.
const WORTH: Fp = fp_int(200);
/// What a shot that comes no nearer than it has to is worth, next to one that grazes the armor.
const LEAST: Fp = Fp::lit("0.3");
/// How much of the momentum there is to have comes with boosting. The rest takes an afterburner.
const BOOSTING: Fp = Fp::lit("0.34");
/// Spears that leave in one tick.
const AT_ONCE: u16 = 2;
/// Degrees off the middle of the view that a reprisal finds somebody in.
const FINDS: Fp = fp_int(50);
/// Speed a spear leaves with.
const LEAVES: Fp = fp_int(150);

impl Tuning {
    /// Whether near misses and speed are rewarded.
    pub fn rewards_nerve(&self) -> bool {
        self.nerve_on > 0
    }
}

impl Mech {
    /// Whether a press would let a reprisal go. With the guns stowed for the blade it has to wait.
    pub fn nerve_ready(&self) -> bool {
        self.nerve.charge == Fp::ONE && !self.striking() && !self.blade.open() && !self.grab.busy()
    }

    /// Whether a reprisal is on its way out.
    pub fn striking(&self) -> bool {
        self.nerve.windup > 0 || self.nerve.left > 0
    }
}

/// How far a place is from the outside of a body, seen from its feet.
fn gap(body: &Unit, from: Vec3Fp) -> Fp {
    let flat = (from.flat().length() - body.size.radius).max(Fp::ZERO);
    let over = (from.y - body.size.height).max(-from.y).max(Fp::ZERO);
    if over == 0 { flat } else { sqrt_wide(wide_mul(flat, flat) + wide_mul(over, over)) }
}

/// Where on the way from `from` along `way` the origin is nearest, as a share of it that may be outside 0 to 1.
fn nearest(from: Vec3Fp, way: Vec3Fp) -> FpWide {
    let long = way.length_squared();
    if long == FpWide::ZERO { FpWide::ZERO } else { -from.wide_dot(way) / long }
}

impl World {
    /// Follows every mech's speed, and lets go what is to be let go. `pressed` is by mech.
    pub(crate) fn run_nerve(&mut self, pressed: &[bool]) {
        if !self.rewards_nerve() {
            return;
        }
        for (index, pressed) in pressed.iter().enumerate() {
            let tuning = self.tuning;
            let in_space = self.arena.space.is_some();
            let mech = &mut self.mechs[index];
            if !mech.alive() {
                continue;
            }
            let speed = if in_space { mech.velocity.length() } else { mech.velocity.flat().length() };
            let steady = !mech.dashing() && mech.stagger_ticks == 0;
            mech.nerve.dashed = mech.dashing() || mech.nerve.dashed && mech.burn_ticks == 0 && speed > tuning.boost_speed;
            let counts = if mech.nerve.dashed { speed.min(tuning.boost_speed) } else { speed };
            let want = if steady { momentum_at(counts, &tuning) } else { Fp::ZERO };
            let seconds = if want > mech.nerve.momentum { tuning.momentum_builds } else { tuning.momentum_fades };
            mech.nerve.momentum = approach(mech.nerve.momentum, want, Fp::ONE / i32::from(ticks(seconds).max(1)));

            // A stagger doesn't take it away again: it was earned.
            let held = if *pressed { std::mem::take(&mut mech.commit.held) } else { 0 };
            if *pressed && mech.nerve_ready() {
                mech.nerve.charge = Fp::ZERO;
                mech.nerve.windup = ticks(tuning.reprisal_windup).saturating_sub(held).max(1);
                mech.nerve.left = tuning.reprisal_spears.to_num();
                self.tell(index, EventKind::Reprisal);
            } else if mech.nerve.windup > 0 {
                mech.nerve.windup -= 1;
            } else {
                for _ in 0..AT_ONCE.min(mech.nerve.left) {
                    self.launch_spear(index);
                }
            }
        }
    }

    /// One spear, out of the back and away to the side. They open like wings, and come in from all round.
    fn launch_spear(&mut self, index: usize) {
        let tuning = self.tuning;
        let most: i32 = tuning.reprisal_spears.to_num();
        let mech = &mut self.mechs[index];
        mech.nerve.left -= 1;
        let number = most - 1 - i32::from(mech.nerve.left);
        let side = if number % 2 == 0 { Fp::NEG_ONE } else { Fp::ONE };
        // 0 for the first pair, 1 for the last.
        let wide = Fp::from_num(number / 2) / (most / 2 - 1).max(1);
        let out = mul(side, Fp::lit("0.35") + mul(wide, Fp::lit("0.9")));
        let up = Fp::lit("1.1") - mul(wide, Fp::lit("0.95"));
        let way = (mech.place(out, up, Fp::lit("0.35")) - mech.position).normalized();
        let (carried, at) = (mech.velocity, mech.place(side * 4, fp_int(13), fp_int(3)));
        let main = self.whom_to_strike(index);
        let from = self.clear_of_walls(index, at);
        self.send_off(index, Weapon::Spear, CHEST as u8, from, way.scaled(LEAVES) + carried);
        let target = main.map(|main| self.share_out(index, main, number, most, FINDS));
        // There are as many of a lesser bot, and each does less.
        let less = mul(tuning.reprisal_damage, Fp::ONE - self.rewarded(index));
        let spear = self.projectiles.last_mut().expect("just sent off");
        spear.target = target;
        spear.power -= less;
    }

    /// The middle of a reprisal: what is locked, or else whoever is nearest the middle of the view.
    fn whom_to_strike(&self, index: usize) -> Option<u8> {
        let locked = self.mechs[index].lock_target.filter(|target| self.unit(usize::from(*target)).alive);
        locked.or_else(|| {
            self.seen_in(index, FINDS).max_by_key(|&(on, target)| (on, std::cmp::Reverse(target))).map(|(_, target)| target as u8)
        })
    }

    /// Turns a spear to its target. With none it goes where the view does.
    pub(crate) fn guide_spear(&self, spear: &mut Projectile) {
        let tuning = &self.tuning;
        let speed = approach(spear.velocity.length(), tuning.reprisal_speed, per_tick(tuning.reprisal_speed * 3));
        let mut way = spear.velocity.normalized();
        if spear.age > ticks(tuning.reprisal_fan) {
            let to = match spear.target {
                Some(target) => {
                    let target = self.unit(usize::from(target));
                    let gap = target.middle() - spear.position;
                    // What has gone past is past, as with a missile.
                    if !target.alive || gap.dot(way) < 0 && gap.length_squared() < wide_mul(fp_int(50), fp_int(50)) {
                        spear.target = None;
                    }
                    spear.target.map(|_| crate::combat::lead(spear.position, &target, speed))
                }
                None if spear.age < ticks(tuning.reprisal_fan) + 30 => Some(self.looked_at(usize::from(spear.owner))),
                None => None,
            };
            if let Some(to) = to {
                way = way.turned_toward((to - spear.position).normalized(), radians_per_tick(tuning.reprisal_turn));
            }
        }
        spear.velocity = way.scaled(speed);
    }

    /// `damage` with what the speed of whoever deals it adds.
    pub(crate) fn sped_up(&self, by: usize, damage: Fp) -> Fp {
        damage + self.speed_adds(by, damage)
    }

    /// What the speed of whoever deals this damage adds to it.
    pub(crate) fn speed_adds(&self, by: usize, damage: Fp) -> Fp {
        // It is there to reward a player, so the lesser bots go without.
        if !self.rewards_nerve() || self.pay(by) != Level::Hard {
            return Fp::ZERO;
        }
        let most = self.tuning.momentum_most / 100;
        let adds = self.mechs.get(by).map_or(Fp::ZERO, |mech| mul(damage, mul(mech.nerve.momentum, most)));
        adds + self.slip_adds(by, damage)
    }

    /// How much faster than from a mech that stands this shot hits, as a share of its damage.
    pub fn boost_of(&self, shot: &Projectile) -> Fp {
        if !self.rewards_nerve() || shot.weapon == Weapon::Ward {
            return Fp::ZERO;
        }
        let whole = self.blow_of(shot).damage;
        (shot.power / (whole - shot.power).max(Fp::ONE)).max(Fp::ZERO)
    }

    /// Whether somebody's reprisal is about to come for this unit, or is on its way to it.
    pub fn reprisal_at(&self, unit: usize) -> bool {
        let target = Some(unit as u8);
        self.rewards_nerve()
            && (self.projectiles.iter().any(|shot| shot.weapon == Weapon::Spear && shot.target == target)
                || self.mechs.iter().any(|mech| mech.alive() && mech.striking() && mech.lock_target == target))
    }

    /// Whether this mech is quick enough, and in a state, to be thrilled by a miss.
    fn dares(&self, index: usize) -> bool {
        let mech = &self.mechs[index];
        let fast = self.tuning.near_speed;
        // A full one has no use for more, but a blade that burns has.
        let useful = mech.nerve.charge < Fp::ONE || mech.blade.lit();
        mech.alive() && !mech.striking() && useful && mech.velocity.length_squared() >= wide_mul(fast, fast)
    }

    /// Looks whom a shot goes by in this tick, on its `way` from where it is. `ends` is where it ended, if it did.
    /// `before` is where everybody was. It counts once for each mech.
    pub(crate) fn pass_by(&mut self, shot: &mut Projectile, way: Vec3Fp, before: &[Vec3Fp], ends: Option<Fp>) {
        if !self.rewards_nerve() || matches!(shot.weapon, Weapon::Spear) {
            return;
        }
        let reach = self.tuning.near_reach;
        // It has burst, and whoever is nearer than this was hurt by it.
        let burst = if ends.is_some() { self.blow_of(shot).blast } else { Fp::ZERO };
        let far = reach + burst + crate::mech::HEIGHT;
        let side = self.side(usize::from(shot.owner));
        for (index, &was) in before.iter().enumerate().take(self.mechs.len().min(32)) {
            let from = shot.position - was;
            // Nearly all of them are far from nearly all shots.
            let near = |from: Fp, way: Fp| from.min(from + way) <= far && from.max(from + way) >= -far;
            if !near(from.x, way.x) || !near(from.z, way.z) || self.side(index) == side || shot.passed >> index & 1 == 1 {
                continue;
            }
            // As the mech sees it.
            let body = self.unit(index);
            let going = way - (body.position - was);
            let middle = from - Vec3Fp::up(body.size.middle);
            let when = nearest(middle, going);
            let last = ends.map_or(FpWide::ONE, FpWide::from);
            // Not there yet, unless this is as far as it goes. Or it was going away already.
            if when <= FpWide::ZERO || when > last && ends.is_none() || !self.dares(index) {
                continue;
            }
            let at = from + going.scaled(Fp::from_num(when.min(last)));
            let missed = gap(&body, at) - self.half_width(shot) - burst;
            if missed < 0 || missed >= reach || !self.in_sight(body.middle(), body.position + at) {
                continue;
            }
            shot.passed |= 1 << index;
            self.near_miss(index, self.blow_of(shot).damage, missed, body.position + at, shot.velocity.normalized());
        }
    }

    /// The same for what burns along a line, or was there and gone in one tick.
    pub(crate) fn pass_line(&mut self, by: usize, from: Vec3Fp, line: Vec3Fp, wide: Fp, damage: Fp) {
        if !self.rewards_nerve() {
            return;
        }
        for index in 0..self.mechs.len() {
            if self.side(index) == self.side(by) || !self.dares(index) {
                continue;
            }
            if let Some((missed, at)) = self.missed_by(index, from, line, wide) {
                self.near_miss(index, damage, missed, at, line.normalized());
            }
        }
    }

    /// By how much a line misses a mech and where it is nearest, if it does miss it, and not by far.
    pub(crate) fn missed_by(&self, index: usize, from: Vec3Fp, line: Vec3Fp, wide: Fp) -> Option<(Fp, Vec3Fp)> {
        let body = self.unit(index);
        let long = line.length();
        // In metres, because a share of a line this long is too coarse.
        let way = line.normalized();
        let along = Fp::from_num((body.middle() - from).wide_dot(way)).clamp(Fp::ZERO, long);
        let at = from + way.scaled(along);
        let missed = gap(&body, at - body.position) - wide;
        (missed >= 0 && missed < self.tuning.near_reach && self.in_sight(body.middle(), at)).then_some((missed, at))
    }

    /// Fills the nerve of a mech that something of this damage missed by so much. `at` is where that went by.
    pub(crate) fn near_miss(&mut self, index: usize, damage: Fp, missed: Fp, at: Vec3Fp, way: Vec3Fp) {
        if !self.dares(index) {
            return;
        }
        let close = (Fp::ONE - missed / self.tuning.near_reach.max(Fp::ONE)).clamp(Fp::ZERO, Fp::ONE);
        let worth = mul(damage.min(WORTH), LEAST + mul(Fp::ONE - LEAST, close));
        let nerve = &mut self.mechs[index].nerve;
        let was_full = nerve.charge == Fp::ONE;
        // The move that a whole nerve was spent on doesn't fill the next.
        let worth = if self.mechs[index].commit.under_way() { Fp::ZERO } else { worth };
        let nerve = &mut self.mechs[index].nerve;
        nerve.charge = (nerve.charge + worth / self.tuning.nerve_need.max(Fp::ONE)).min(Fp::ONE);
        let full = nerve.charge == Fp::ONE && !was_full;
        self.cool_blade(index, mul(self.tuning.near_cools / 100, close));
        self.chills(index);
        self.tell(index, EventKind::NearMiss { at, way, close });
        if full {
            self.tell(index, EventKind::NerveFull);
        }
    }

    /// Two mechs met at this speed, `first` going into `second`. If one of them came in fast enough, and it wasn't
    /// a dodge, both are thrown off balance. `apart` leads from the first to the second.
    pub(crate) fn ram(&mut self, first: usize, second: usize, closing: Fp, apart: crate::math::Vec2Fp) {
        if !self.rewards_nerve() || closing < self.tuning.ram_speed || self.side(first) == self.side(second) {
            return;
        }
        let ahead = |index: usize| self.mechs[index].nerve.momentum;
        let (by, victim, way) = if ahead(first) >= ahead(second) { (first, second, apart) } else { (second, first, -apart) };
        // A blade that goes into somebody is a hit of its own.
        let cuts = [first, second].into_iter().any(|index| self.mechs[index].blade.strike.is_some());
        if ahead(by) < BOOSTING || self.mechs[by].nerve.dashed || cuts || self.is_harmless(by) {
            return;
        }
        let share = (closing / mul(self.tuning.burn_speed, Fp::lit("0.91")).max(Fp::ONE)).min(Fp::ONE);
        let damage = self.rams_harder(by, mul(self.tuning.ram_damage, share));
        let at = (self.mechs[by].middle() + self.mechs[victim].middle()).scaled(Fp::lit("0.5"));
        self.tell(by, EventKind::Rammed { other: victim, at, speed: closing });
        let limit = |index: usize| self.rigs[index].body.stagger_limit;
        let (theirs, own) = (limit(victim), limit(by));
        self.tell(victim, EventKind::Blasted { damage, by });
        self.hurt(victim, by, damage, theirs, way.scaled(self.tuning.ram_push));
        if self.has(by, Upgrade::Hammerhead) {
            return;
        }
        let back = mul(damage, self.tuning.ram_costs / 100);
        self.tell(by, EventKind::Blasted { damage: back, by: victim });
        self.hurt(by, victim, back, own, (-way).scaled(self.tuning.ram_push / 3));
    }
}

/// The momentum that a mech which keeps this speed has.
fn momentum_at(speed: Fp, game: &Tuning) -> Fp {
    let (walk, boost, burn) = (game.walk_speed, game.boost_speed, mul(game.burn_speed, Fp::lit("0.81")));
    if speed <= boost {
        mul(BOOSTING, ((speed - walk) / (boost - walk).max(Fp::ONE)).clamp(Fp::ZERO, Fp::ONE))
    } else {
        BOOSTING + mul(Fp::ONE - BOOSTING, ((speed - boost) / (burn - boost).max(Fp::ONE)).clamp(Fp::ZERO, Fp::ONE))
    }
}
