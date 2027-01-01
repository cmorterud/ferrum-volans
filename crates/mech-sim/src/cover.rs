//! What keeps a large battle from being a wall of fire for a person in it.
//!
//! The field stays full of shots, but only a few of the enemy's aim at that person at a time, and the rest at their
//! friends or wide of them. How many depends on how deep they are in it: by themselves among the enemy it is
//! everybody. Bots have to look after themselves.

use crate::combat::Projectile;
use crate::level::Level;
use crate::math::{Fp, Vec3Fp, approach, fp_int, mul, ticks};
use crate::troops::roll;
use crate::tuning::Tuning;
use crate::units::Unit;
use crate::world::{Checksum, World};

/// A full mech with a person in it, and who may go for them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Cover {
    pub mech: usize,
    /// How hard the battle is on them.
    pub level: Level,
    /// How deep among the enemy they are, from 0 with friends round them to 1. It follows a moment behind.
    pub deep: Fp,
    /// The full mechs that may go for them now, a bit for each.
    turns: u64,
    /// Ticks until a light mech may aim at them and not wide of them.
    wait: u16,
}

/// Ticks from one look at who may go for somebody to the next.
const LOOK: u32 = 15;
/// What a full mech counts for among those who are near, next to a light one.
const FULL: i32 = 3;
/// How deep somebody has to be for a second full mech to go for them, for a third, and for all there are.
const MORE: [Fp; 3] = [Fp::lit("0.45"), Fp::lit("0.8"), Fp::ONE];

impl Cover {
    /// How deep that is for whoever is spared less or more.
    fn felt(&self, tuning: &Tuning) -> Fp {
        let shift = match self.level {
            Level::Easy => -tuning.cover_easy,
            Level::Normal => Fp::ZERO,
            Level::Hard => tuning.cover_hard,
        };
        (self.deep + shift / 100).clamp(Fp::ZERO, Fp::ONE)
    }

    pub fn add_to(&self, sum: &mut Checksum) {
        let Self { mech, level, deep, turns, wait } = self;
        sum.add((*mech as i64) << 32 | (*level as i64) << 16 | i64::from(*wait));
        sum.fp(*deep);
        sum.add(*turns as i64);
    }
}

fn between(from: Fp, to: Fp, share: Fp) -> Fp {
    from + mul(to - from, share)
}

impl World {
    /// Has the enemy spare this full mech some of its fire, because a person is in it. How much is up to the level.
    /// Can be changed at any time, and does nothing in a duel.
    pub fn cover(&mut self, mech: usize, level: Level) {
        match self.covers.iter_mut().find(|cover| cover.mech == mech) {
            Some(cover) => cover.level = level,
            None => self.covers.push(Cover { mech, level, deep: Fp::ZERO, turns: 0, wait: 0 }),
        }
    }

    /// The same for the first two mechs, with a person in each. Every one of the two is spared as much as one alone would be, and
    /// so the others on their side take more than those of one do. Their side can lose more for that. For the start of a battle.
    pub fn cover_two(&mut self, level: Level) {
        [0, 1].into_iter().for_each(|mech| self.cover(mech, level));
        let Some(battle) = &mut self.battle else { return };
        let more = u32::from(battle.full_strength[0]) * self.tuning.cover_two.to_num::<u32>() / 100;
        battle.full_strength[0] += more as u16;
        battle.strength[0] = battle.full_strength[0];
    }

    /// How deep among the enemy a mech that is covered is, from 0 to 1.
    pub fn depth(&self, mech: usize) -> Option<Fp> {
        self.covers.iter().find(|cover| cover.mech == mech).map(|cover| cover.deep)
    }

    /// Whether this full mech may go for that unit now.
    pub(crate) fn may_go_for(&self, by: usize, unit: usize) -> bool {
        self.covers.iter().all(|cover| cover.mech != unit || cover.turns >> by & 1 == 1)
    }

    /// Looks how deep everybody with cover is, and gives out the turns at them.
    pub(crate) fn spread_the_fire(&mut self) {
        let mut covers = std::mem::take(&mut self.covers);
        for cover in &mut covers {
            cover.wait = cover.wait.saturating_sub(1);
            if self.tick.is_multiple_of(LOOK) {
                let deep = self.how_deep(cover.mech);
                // A second or so from one end to the other.
                cover.deep = approach(cover.deep, deep, Fp::lit("0.2"));
                cover.turns = self.turns_at(cover);
            }
        }
        self.covers = covers;
    }

    fn how_deep(&self, mech: usize) -> Fp {
        let me = self.unit(mech);
        let near = self.tuning.cover_near;
        let around = self.units().take(self.first_fixture()).filter(|(index, unit)| *index != mech && unit.alive);
        let sum: i32 = around
            .filter(|(_, unit)| (unit.position - me.position).length() < near)
            .map(|(index, unit)| if self.is_mech(index) { FULL } else { 1 } * if unit.side == me.side { -1 } else { 1 })
            .sum();
        (fp_int(sum) / self.tuning.cover_foes.max(Fp::ONE)).clamp(Fp::ZERO, Fp::ONE)
    }

    /// Whom somebody has locked fights back. Then come aces, then whoever had a turn already, and then the nearest.
    fn turns_at(&self, cover: &Cover) -> u64 {
        let felt = cover.felt(&self.tuning);
        let most = if felt >= MORE[2] { usize::MAX } else { 1 + MORE.iter().filter(|more| felt >= **more).count() };
        let (me, locked) = (self.unit(cover.mech), self.mechs[cover.mech].lock_target.map(usize::from));
        let mut foes: Vec<usize> = (0..self.mechs.len().min(64)).collect();
        foes.retain(|foe| self.side(*foe) != me.side && self.mechs[*foe].alive());
        foes.sort_by_key(|foe| {
            let far = (self.mechs[*foe].position - me.position).length();
            let far = if cover.turns >> *foe & 1 == 1 { far - fp_int(120) } else { far };
            (locked != Some(*foe), self.rival(*foe).is_none(), far, *foe)
        });
        foes.into_iter().take(most).fold(0, |turns, foe| turns | 1 << foe)
    }

    /// Ticks until the next light mech may open fire on this full one after another has.
    pub(crate) fn turn_of_light_ones(&self, target: usize) -> u16 {
        let gap = self.tuning.troop_gap;
        // Most of what they fire then is meant to miss, so there can be more of it.
        ticks(if self.covers.iter().any(|cover| cover.mech == target) { gap * 3 / 5 } else { gap })
    }

    /// Whether a light mech that is about to fire at this unit may aim at it. If not, it is to miss.
    pub(crate) fn may_aim(&self, target: usize) -> bool {
        self.covers.iter().all(|cover| cover.mech != target || cover.wait == 0)
    }

    /// It does, and the next one has to wait.
    pub(crate) fn take_aim(&mut self, target: usize) {
        let tuning = self.tuning;
        if let Some(cover) = self.covers.iter_mut().find(|cover| cover.mech == target) {
            cover.wait = ticks(between(tuning.cover_gap, tuning.cover_deep_gap, cover.felt(&tuning)));
        }
    }

    /// How far a light mech can fall behind who moves like this, from 0 to 1.
    fn too_fast(&self, unit: &Unit) -> Fp {
        let fast = unit.velocity.length() / self.tuning.boost_speed.max(Fp::ONE);
        mul(self.tuning.troop_lag / 100, fast.min(fp_int(8))).min(Fp::ONE)
    }

    /// How well this missile can still turn once it has committed, from 0 to 1. A light mech's hardly gets round after
    /// a full one that is fast.
    pub(crate) fn keeps_up(&self, missile: &Projectile, target: &Unit) -> Fp {
        let light = !self.covers.is_empty() && self.is_troop(usize::from(missile.owner));
        let after_full = missile.target.is_some_and(|target| self.is_mech(usize::from(target)));
        if light && after_full { Fp::ONE - self.too_fast(target) } else { Fp::ONE }
    }

    /// Where a light mech aims to hit this full one, if `point` is where that will be by then. They don't keep up with
    /// who is fast, and so their shots pass behind.
    pub(crate) fn lags_behind(&self, target: usize, unit: &Unit, point: Vec3Fp, dice: &mut u32) -> Vec3Fp {
        if self.covers.is_empty() || !self.is_mech(target) {
            return point;
        }
        let lag = mul(self.too_fast(unit), Fp::from_bits(i32::from(roll(dice))));
        unit.middle() + (point - unit.middle()).scaled(Fp::ONE - lag)
    }
}

/// A friend of this unit's that is near it, for rockets that are not to go for it.
pub(crate) fn somebody_near(units: &[Unit], unit: usize) -> Option<usize> {
    const NEAR: Fp = fp_int(300);
    let me = &units[unit];
    let others = units.iter().enumerate().filter(|(index, other)| *index != unit && other.alive && other.side == me.side);
    let near = others.map(|(index, other)| ((other.position - me.position).length(), index));
    near.filter(|(far, _)| *far < NEAR).min().map(|(_, index)| index)
}

/// Where a light mech aims to miss a unit: behind it if it moves, or else to one side.
pub(crate) fn wide_of(unit: &Unit, point: Vec3Fp, from: Vec3Fp, dice: &mut u32) -> Vec3Fp {
    /// Metres that it misses by, at least and at most.
    const LEAST: Fp = fp_int(15);
    const MOST: Fp = fp_int(34);
    let off = between(LEAST, MOST, Fp::from_bits(i32::from(roll(dice))));
    let line = (point - from).flat().normalized();
    let across = crate::math::Vec2Fp::new(-line.z, line.x);
    let drift = unit.velocity.flat().dot(across);
    let left = if drift.abs() > 5 { drift > 0 } else { roll(dice).is_multiple_of(2) };
    let side = across.scaled(if left { -off } else { off });
    point + Vec3Fp::up(mul(off, Fp::lit("0.2"))).with_flat(side)
}
