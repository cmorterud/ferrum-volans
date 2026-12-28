//! Two mechs that launch at each other meet head on, and neither gives way.
//!
//! They lock, with both afterburners burning, and one ring shuts on the two of them. Each has one press for it, the same dash that
//! gets out of a grab, and whoever is nearer to the moment when it shuts smashes through and sends the other one flying. Only
//! the first press counts, so hammering on the button is the same as not pressing at all. A launch that was wound up further
//! forgives its pilot a little more, and decides it if neither presses. If both are as good, both are blown apart.
//!
//! It is a game of chicken before that: a dash at the last moment lets the other one fly by, as with a grab.
//!
//! All of it is behind `joust_on` in the [`Tuning`](crate::Tuning), and happens only where mechs grab each other.

use crate::combat::touch;
use crate::grab::{Grab, Hold};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, ticks, turn_per_tick, turn_toward, wide_mul, yaw_of};
use crate::mech::{Mech, RADIUS, forward};
use crate::units::Size;
use crate::world::{EventKind, World};

/// What a mech has put into the lock that it is in.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Shove {
    /// How far its launch was wound up, from 0 for a tap to 1.
    pub wind: Fp,
    /// The tick of the lock in which it pressed, if it has.
    pub at: Option<u16>,
}

/// The ring that shuts on two who are locked.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Bind {
    pub with: usize,
    /// Ticks until it is shut. Less than 0 is after that.
    pub left: i32,
    /// Ticks from where it opens until it is shut.
    pub whole: u16,
    /// By how many ticks this mech's own press came too late, or too early if that is less than 0.
    pub pressed: Option<i32>,
}

/// A press this many ticks off is as good as none.
const MISSED: u16 = 20;
/// Presses this soon after they met were meant to dodge, and don't count.
const MERCY: u16 = 15;
/// The cosine of how far from straight at each other they can fly: 120 degrees lie between their ways, at least.
const HEAD_ON: Fp = Fp::lit("-0.5");
/// How soon they have to meet to bend to each other, in seconds.
const SOON: Fp = Fp::lit("0.45");
/// How far from each other two who are locked stand, in meters: the light is between them.
const APART: Fp = Fp::lit("13");
/// How much of the armor that somebody has left being blown apart can take. Nobody is destroyed by a draw.
const SPARES: Fp = Fp::lit("0.25");

impl Grab {
    /// Whom it is locked with, head on.
    pub fn locked_with(&self) -> Option<usize> {
        if let Hold::Locks(other) = self.hold { Some(other.into()) } else { None }
    }
}

impl Mech {
    fn meets(&mut self, other: usize, wind: Fp, still: u16) {
        self.grab = Grab { hold: Hold::Locks(other as u8), still, shove: Shove { wind, at: None }, ..Grab::default() };
        self.velocity = Vec3Fp::ZERO;
    }
}

impl World {
    /// Whether two that launch at each other lock here.
    pub fn jousts(&self) -> bool {
        self.tuning.joust_on > 0 && self.grabs()
    }

    /// Whether this mech is on its afterburner and would stand its ground.
    fn charges(&self, index: usize) -> bool {
        let mech = &self.mechs[index];
        mech.alive()
            && mech.burn_ticks > 0
            && mech.tanks.is_none()
            && !mech.grab.busy()
            && mech.stagger_ticks == 0
            && (mech.quick_ticks, mech.quick_windup) == (0, 0)
            // A click at the last moment gets nobody out of it.
            && (!mech.blade.lunging() && mech.blade.still == 0)
            && !mech.commit.runs()
            && !self.is_harmless(index)
            && !self.needs_its_hand(index)
            && self.reaping(index).is_none()
            && self.rival(index).is_none_or(|rival| rival.arrives == 0)
    }

    /// Whether these two are about to lock if neither dashes: both charge, and not from the side or from behind.
    pub fn head_on(&self, first: usize, second: usize) -> bool {
        let (Some(a), Some(b)) = (self.mechs.get(first), self.mechs.get(second)) else { return false };
        if !self.jousts() || self.side(first) == self.side(second) || !self.charges(first) || !self.charges(second) {
            return false;
        }
        let least = self.tuning.joust_least;
        (a.velocity - b.velocity).length() >= least && a.velocity.normalized().dot(b.velocity.normalized()) <= HEAD_ON
    }

    /// Two mechs that would only just miss each other bend to each other. Those without a blade in their hand do that anyway:
    /// see [`World::grab_comes`].
    pub(crate) fn draw_together(&mut self) {
        for second in 1..self.mechs.len() {
            for first in 0..second {
                let guns = |index: usize| !self.mechs[index].blade.open();
                if guns(first) && guns(second) || !self.head_on(first, second) {
                    continue;
                }
                let [a, b] = [first, second].map(|index| &self.mechs[index]);
                let from = a.middle() - b.position;
                if from.x.abs().max(from.y.abs()).max(from.z.abs()) > 700 {
                    continue;
                }
                let way = (a.velocity - b.velocity).scaled(SOON);
                if let Some(share) = touch(from, way, Size::MECH, RADIUS * 3) {
                    let left = mul(share, SOON);
                    self.bend_to(first, second, left);
                    self.bend_to(second, first, left);
                }
            }
        }
    }

    /// Finds those who met in this tick. They are too fast to look only at where they are now. `before` is where everybody was.
    pub(crate) fn meet_head_on(&mut self, before: &[Vec3Fp]) {
        if !self.jousts() {
            return;
        }
        for second in 1..self.mechs.len() {
            for first in 0..second {
                if !self.head_on(first, second) {
                    continue;
                }
                let own = [first, second].map(|index| self.mechs[index].position - before[index]);
                let from = before[first] - before[second];
                if from.x.abs().max(from.y.abs()).max(from.z.abs()) > 200 {
                    continue;
                }
                let middle = Vec3Fp::up(Size::MECH.middle);
                let slack = RADIUS + self.tuning.joust_slack;
                let Some(share) = touch(from + middle, own[0] - own[1], Size::MECH, slack) else { continue };
                if self.in_sight(before[first] + middle, before[second] + middle) {
                    let [a, b] = [(before[first], own[0]), (before[second], own[1])].map(|(was, went)| was + went.scaled(share));
                    self.lock(first, second, (a + b).scaled(Fp::ONE / 2));
                }
            }
        }
    }

    /// Stands both of them up against each other, their feet this high.
    fn lock(&mut self, first: usize, second: usize, feet: Vec3Fp) {
        let game = self.tuning;
        let closing = self.mechs[first].velocity - self.mechs[second].velocity;
        let level = closing.flat();
        // Straight down on somebody, they still have to stand somewhere.
        let way = if level.length_squared() > wide_mul(fp_int(20), fp_int(20)) {
            level.normalized()
        } else {
            forward(self.mechs[first].body_yaw)
        };
        for (index, other, way) in [(first, second, way), (second, first, -way)] {
            let own = self.rigs[index].body;
            let mech = &mut self.mechs[index];
            let wind = mech.full_wind(&own);
            let charge = mech.charge;
            mech.drop_everything(&own);
            mech.meets(other, wind, ticks(game.joust_still));
            // The engines go on at full power: it is what holds the other one off.
            (mech.charge, mech.burn_ticks, mech.burn_yaw, mech.burn_pitch) = (charge, 2, yaw_of(way), 0);
            mech.body_yaw = yaw_of(way);
            let to = feet - Vec3Fp::ZERO.with_flat(way.scaled(APART / 2));
            let by = to - mech.position;
            self.shift(index, by);
        }
        let at = self.between(first, second);
        self.tell(first, EventKind::HeadOn { with: second, at });
    }

    fn between(&self, first: usize, second: usize) -> Vec3Fp {
        (self.mechs[first].middle() + self.mechs[second].middle()).scaled(Fp::ONE / 2)
    }

    /// The ring on this mech, if it is locked.
    pub fn bind(&self, me: usize) -> Option<Bind> {
        let grab = &self.mechs[me].grab;
        let whole = ticks(self.tuning.joust_ring).max(1);
        let pressed = grab.shove.at.map(|at| i32::from(at) - i32::from(whole));
        Some(Bind { with: grab.locked_with()?, left: i32::from(whole) - i32::from(grab.age), whole, pressed })
    }

    /// One tick of a lock.
    pub(crate) fn strive(&mut self, first: usize, second: usize) {
        let game = self.tuning;
        let both = [first, second];
        if self.mechs[second].grab.locked_with() != Some(first) || both.iter().any(|index| !self.mechs[*index].alive()) {
            both.iter().for_each(|index| self.mechs[*index].grab = Grab::default());
            return;
        }
        for (index, other) in [(first, second), (second, first)] {
            let to = yaw_of((self.mechs[other].position - self.mechs[index].position).flat());
            let mech = &mut self.mechs[index];
            mech.body_yaw = turn_toward(mech.body_yaw, to, turn_per_tick(fp_int(900)));
            if mech.grab.still > 0 {
                mech.grab.still -= 1;
                continue;
            }
            mech.grab.age += 1;
            if mech.grab.strains && mech.grab.age > MERCY && mech.grab.shove.at.is_none() {
                mech.grab.shove.at = Some(mech.grab.age);
                self.tell(index, EventKind::Shoved);
            }
        }
        let grab = self.mechs[first].grab;
        let (ring, late) = (ticks(game.joust_ring).max(1), ticks(game.joust_late));
        let all = both.iter().all(|index| self.mechs[*index].grab.shove.at.is_some());
        if grab.still > 0 || grab.age < ring || grab.age < ring + late && !all {
            return;
        }
        // How far off each of them was, with what a better launch forgives.
        let [a, b] = both.map(|index| {
            let Shove { wind, at } = self.mechs[index].grab.shove;
            let off = at.map_or(MISSED, |at| at.abs_diff(ring).min(MISSED));
            fp_int(off.into()) - mul(wind, game.joust_wind * 60)
        });
        if (a - b).abs() <= game.joust_even * 60 {
            self.blow_apart(first, second);
        } else if a < b {
            self.smash_through(first, second);
        } else {
            self.smash_through(second, first);
        }
    }

    /// What the two of them do to everything around them. They themselves still hold each other, so it does nothing to them.
    fn shock(&mut self, by: usize, at: Vec3Fp) {
        let game = self.tuning;
        let side = self.side(by);
        self.blast_units(at, game.joust_blast, game.joust_wave, Fp::ZERO, fp_int(60), by, Some(side));
        self.blast_props(at, game.joust_blast, game.joust_wave, by, None);
    }

    fn smash_through(&mut self, by: usize, victim: usize) {
        /// How steeply the other one goes up, at the least.
        const LIFTS: Fp = Fp::lit("0.2");
        let game = self.tuning;
        let at = self.between(by, victim);
        let way = (self.mechs[victim].position - self.mechs[by].position).flat().normalized();
        self.tell(by, EventKind::SmashedThrough { other: victim, at, way: Vec3Fp::ZERO.with_flat(way) });
        self.shock(by, at);
        self.mechs[victim].grab = Grab::default();
        self.batter(victim, by, game.joust_damage);
        let up = if self.arena.space.is_some() { Fp::ZERO } else { LIFTS };
        self.send_flying(victim, by, Vec3Fp::up(up).with_flat(way).normalized(), game.joust_throw);
        let mech = &mut self.mechs[by];
        mech.grab = Grab { rest: ticks(game.grab_rest), ..Grab::default() };
        (mech.burn_ticks, mech.coasting, mech.charge) = (0, true, Fp::ZERO);
        mech.velocity = Vec3Fp::ZERO.with_flat(way.scaled(game.joust_goes_on));
    }

    fn blow_apart(&mut self, first: usize, second: usize) {
        const LIFTS: Fp = Fp::lit("0.35");
        let game = self.tuning;
        let at = self.between(first, second);
        let way = (self.mechs[second].position - self.mechs[first].position).flat().normalized();
        self.tell(first, EventKind::BlownApart { from: second, at });
        self.shock(first, at);
        self.shock(second, at);
        for index in [first, second] {
            self.mechs[index].grab = Grab::default();
        }
        for (index, by, way) in [(first, second, -way), (second, first, way)] {
            let most = mul(self.mechs[index].armor, SPARES);
            self.batter(index, by, game.joust_draw.min(most));
            let up = if self.arena.space.is_some() { Fp::ZERO } else { LIFTS };
            self.send_flying(index, by, Vec3Fp::up(up).with_flat(way).normalized(), mul(game.joust_throw, Fp::lit("0.75")));
        }
    }

    /// Whoever is thrown is thrown the same way after a grab and after this.
    fn send_flying(&mut self, victim: usize, by: usize, way: Vec3Fp, speed: Fp) {
        let lightness = self.rigs[victim].lightness;
        let speed = mul(speed, Fp::ONE + (lightness - Fp::ONE) / 3);
        let mech = &mut self.mechs[victim];
        if !mech.alive() {
            return;
        }
        mech.grab = Grab { hold: Hold::Thrown(by as u8), ..Grab::default() };
        (mech.burn_ticks, mech.charge) = (0, Fp::ZERO);
        mech.velocity = way.scaled(speed);
        mech.grounded = false;
    }

    /// Whether somebody winds up a launch that would go right at this mech, or is on it already.
    pub(crate) fn dared_by(&self, me: usize, by: usize) -> bool {
        /// From this much of a charge on it is plain what it is up to.
        const SEEN: Fp = Fp::lit("0.15");
        let (mech, other) = (&self.mechs[me], &self.mechs[by]);
        let to: Vec2Fp = (mech.position - other.position).flat();
        let yaw = if other.burn_ticks > 0 { other.burn_yaw } else { other.aim_yaw };
        let winds = other.charging && other.charge >= SEEN || self.charges(by);
        other.alive() && winds && other.tanks.is_none() && forward(yaw).dot(to.normalized()) > Fp::lit("0.94")
    }
}
