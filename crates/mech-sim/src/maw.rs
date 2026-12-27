//! The main gun of the fortress that walks. It hangs under the beak, and is all that the fortress has against somebody who breaks
//! its legs: it stops, opens the gun, and burns a trench through its own way after them, houses and all.
//!
//! The beam lands on the ground to one side of whoever it is after and then runs at them, a little faster than they can.
//! But it is heavy: it can't turn on the spot, so a dash across its way leaves it behind. It ends on the first thing that it meets,
//! so whoever is behind a tower is safe for as long as that stands, which isn't long. And it can't point back under its own hull.

use crate::combat::{self, Weapon, part_at, touch};
use crate::giant::{Gait, Giant};
use crate::math::{Fp, Vec2Fp, Vec3Fp, approach, fp_int, mul, per_tick, ticks};
use crate::props::PropKind;
use crate::world::{Checksum, EventKind, World};

/// Where it hangs, seen from the middle of the main deck.
pub(crate) const PORT: Vec3Fp = Vec3Fp::ints(0, -66, 362);
/// Ticks from the moment that the fortress stops until it has turned to somebody, that the line warns for after that, and
/// that it takes to shut again once it has burned.
pub const OPENS: u16 = 110;
pub const WARNS: u16 = 120;
pub const COOLS: u16 = 70;
/// Ticks from a broken leg until it opens, so that the leg is seen going over first, and what it waits for if none
/// breaks at all.
const ANSWERS: u16 = 430;
const IMPATIENT: u16 = 2_100;
/// How far to the side of somebody its beam lands.
const BESIDE: Fp = fp_int(190);
/// How far behind the gun it can still point.
const BACK: Fp = fp_int(50);
/// The most that it changes its speed over the ground by, in m/s2.
const HEAVY: Fp = fp_int(120);
/// Half the width of the beam, and how near to its end nothing stays whole.
pub const RADIUS: Fp = fp_int(9);
const RAZES: Fp = fp_int(20);
/// Ticks that a tower holds it up, and those in which it burns nobody twice.
const HOLDS: u16 = 170;
const SPARES: u16 = 50;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    /// With so many ticks left of each.
    Rests(u16),
    /// One of its legs has just gone, and it stops.
    Halts(u16),
    Opens(u16),
    Warns(u16),
    Burns(u16),
    Cools(u16),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Maw {
    pub phase: Phase,
    /// What it points at, and how fast that goes over the ground.
    pub spot: Vec3Fp,
    runs: Vec2Fp,
    /// Where its line ends, on whatever is in the way.
    pub ends: Vec3Fp,
    /// How often it has opened, which decides how fast it is.
    pub times: u8,
    /// Ticks until it can burn the player again.
    spares: u16,
    /// The tower that holds it up, and for how long it has.
    held_by: Option<(usize, u16)>,
}

impl Default for Maw {
    fn default() -> Self {
        Self {
            phase: Phase::Rests(IMPATIENT),
            spot: Vec3Fp::ZERO,
            runs: Vec2Fp::ZERO,
            ends: Vec3Fp::ZERO,
            times: 0,
            spares: 0,
            held_by: None,
        }
    }
}

impl Maw {
    /// Whether the fortress stands still for it.
    pub fn is_out(&self) -> bool {
        !matches!(self.phase, Phase::Rests(_))
    }

    pub fn burns(&self) -> bool {
        matches!(self.phase, Phase::Burns(_))
    }

    /// Somebody has just broken one of its legs.
    pub(crate) fn provoke(&mut self) {
        if !self.is_out() {
            self.phase = Phase::Halts(ANSWERS);
        }
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { phase, spot, runs, ends, times, spares, held_by } = self;
        let (phase, left) = match phase {
            Phase::Rests(left) => (0, left),
            Phase::Halts(left) => (5, left),
            Phase::Opens(left) => (1, left),
            Phase::Warns(left) => (2, left),
            Phase::Burns(left) => (3, left),
            Phase::Cools(left) => (4, left),
        };
        sum.add(phase << 32 | i64::from(*left) << 16 | i64::from(*times) << 8);
        sum.vec3(*spot);
        sum.vec3(*ends);
        [runs.x, runs.z].into_iter().for_each(|speed| sum.fp(speed));
        sum.add(i64::from(*spares));
        sum.add(held_by.map_or(-1, |(prop, ticks)| (prop as i64) << 16 | i64::from(ticks)));
    }
}

impl Giant {
    /// Where the beam of its main gun leaves it.
    pub fn port(&self) -> Vec3Fp {
        self.frame.place(PORT)
    }
}

impl World {
    /// A tick of the main gun, after the fortress itself has moved.
    pub(crate) fn mind_the_maw(&mut self, giant: &mut Giant) {
        let me = self.unit(0);
        let over = self.mission.as_ref().is_none_or(|mission| mission.outcome.is_some());
        let mut maw = std::mem::take(&mut giant.maw);
        maw.spares = maw.spares.saturating_sub(1);
        if giant.gait != Gait::Walks || over {
            // It is torn off as the hull comes down.
            maw.phase = Phase::Rests(IMPATIENT);
            giant.maw = maw;
            return;
        }
        let port = giant.port();
        let next = |left: u16, of: fn(u16) -> Phase, then: Phase| if left > 0 { of(left - 1) } else { then };
        maw.phase = match maw.phase {
            Phase::Rests(0) | Phase::Halts(0) if me.alive => {
                maw.times += 1;
                maw.spot = me.position;
                self.tell(Self::ITS, EventKind::MawOpens);
                Phase::Opens(OPENS)
            }
            Phase::Rests(left) => Phase::Rests(left.saturating_sub(1)),
            Phase::Halts(left) => Phase::Halts(left.saturating_sub(1)),
            Phase::Opens(left) => {
                maw.spot = me.position;
                next(left, Phase::Opens, Phase::Warns(WARNS))
            }
            Phase::Warns(left) => {
                // To the side that is nearer to the middle of the town, where there is more to see of it.
                let line = (me.position - port).flat().normalized();
                let side = if me.position.x > 0 { Fp::ONE } else { Fp::NEG_ONE };
                let across = Vec2Fp::new(line.z, -line.x).scaled(BESIDE);
                let across = if across.x * side > 0 { -across } else { across };
                maw.spot = Vec3Fp::ZERO.with_flat(me.position.flat() + across);
                maw.runs = Vec2Fp::ZERO;
                if left == 0 {
                    self.tell(Self::ITS, EventKind::MawFires);
                }
                next(left, Phase::Warns, Phase::Burns(ticks(self.tuning.maw_burns)))
            }
            Phase::Burns(left) => {
                let fastest = self.tuning.maw_speed + fp_int(12) * i32::from(maw.times.min(3) - 1);
                let way = (me.position - maw.spot).flat();
                let wants = if way.length() > 1 { way.normalized().scaled(fastest) } else { Vec2Fp::ZERO };
                let step = per_tick(HEAVY);
                maw.runs = Vec2Fp::new(approach(maw.runs.x, wants.x, step), approach(maw.runs.z, wants.z, step));
                maw.spot = maw.spot.with_flat(maw.spot.flat() + Vec2Fp::new(per_tick(maw.runs.x), per_tick(maw.runs.z)));
                // Up after whoever takes to the air.
                maw.spot.y = approach(maw.spot.y, me.position.y, per_tick(fp_int(70)));
                next(left, Phase::Burns, Phase::Cools(COOLS))
            }
            Phase::Cools(left) => next(left, Phase::Cools, Phase::Rests(IMPATIENT)),
        };
        maw.spot.z = maw.spot.z.max(port.z - BACK);
        maw.spot.y = maw.spot.y.min(port.y - fp_int(60));
        if matches!(maw.phase, Phase::Warns(_) | Phase::Burns(_)) {
            self.dig_along(&mut maw, port);
        }
        giant.maw = maw;
    }

    /// Where its line ends, and what becomes of all that is on it.
    fn dig_along(&mut self, maw: &mut Maw, port: Vec3Fp) {
        /// Nothing in the outskirts is further off.
        const FAR: Fp = fp_int(4_000);
        let line = (maw.spot - port).normalized().scaled(FAR);
        let met = self.arena.first_touch(&self.props, port, line);
        let way = met.map_or(line, |(share, _)| line.scaled(share));
        maw.ends = port + way;
        if !maw.burns() {
            return;
        }
        // Houses are gone at once, and a tower holds it up for a while.
        let tower = met.and_then(|(_, prop)| prop).filter(|prop| self.arena.props()[*prop].kind == PropKind::Tower);
        maw.held_by = tower.map(|prop| (prop, maw.held_by.map_or(1, |(held, ticks)| if held == prop { ticks + 1 } else { 1 })));
        let from = maw.ends - Vec3Fp::ZERO.with_flat(way.flat().normalized().scaled(fp_int(30)));
        if let Some((prop, _)) = maw.held_by.filter(|(_, ticks)| *ticks >= HOLDS) {
            let away = Vec3Fp::up(fp_int(20)).with_flat(way.flat().normalized().scaled(fp_int(70)));
            self.break_prop(prop, away, Self::ITS);
            maw.held_by = None;
        }
        let ends = maw.ends;
        self.crush(
            |solid| {
                let wide = (solid.max.x - solid.min.x).max(solid.max.z - solid.min.z) / 2;
                solid.max.y < 60 && (solid.middle() - ends).flat().length() < RAZES + wide
            },
            from,
            60,
        );
        if self.tick.is_multiple_of(3) {
            self.tell(Self::ITS, EventKind::MawCarves { at: maw.ends, held: maw.held_by.is_some() });
        }
        let me = self.unit(0);
        if maw.spares > 0 || !me.alive {
            return;
        }
        let Some(share) = touch(port - me.position, way, me.size, RADIUS) else { return };
        maw.spares = SPARES;
        let (at, damage) = (port + way.scaled(share), self.tuning.maw_damage);
        let part = part_at(&self.mechs[0], at);
        self.mechs[0].part_damage[part as usize] += damage;
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.tell(0, EventKind::Hit { id, weapon: Weapon::Beam, at, part, damage, by: Self::ITS });
        let push = if maw.runs == Vec2Fp::ZERO { way.flat() } else { maw.runs };
        let combat::Blow { push: strong, .. } = Weapon::Beam.blow(&self.tuning);
        let push = push.normalized().scaled(mul(strong, fp_int(6)));
        self.hurt(0, Self::ITS, damage, self.tuning.gun_impact * 2, push);
    }
}
