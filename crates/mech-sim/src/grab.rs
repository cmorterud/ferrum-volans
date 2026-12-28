//! Whoever hits an enemy squarely on the afterburner gets hold of them, and takes them along.
//!
//! There is no button for it: the hit is all it takes. While it lasts the two fly as one, on the afterburner of the one
//! who holds, and where that one looks. What is in the way breaks on the back of the other: containers, low walls, fuel tanks, and
//! buildings where buildings break. What doesn't break ends it with a crash. Any trigger throws them where the view
//! goes, and so does whatever ends the burn, straight on.
//!
//! A dash gets out of it, twice. The burst of one slips the hands that are about to close. Once they have closed,
//! a ring shuts on the one who is held every half a second, and a dash right as it does breaks free and leaves the other
//! reeling. One at any other time wastes the next ring, so hammering on the button never gets anybody out.
//!
//! All of it is behind `grab_on` in the [`Tuning`].

use crate::arena::Solid;
use crate::blade::Stance;
use crate::body;
use crate::joust::Shove;
use crate::math::{
    Fp, Vec2Fp, Vec3Fp, angle_of, approach, cos_sin, fp_int, mul, per_tick, sqrt_wide, ticks, turn_per_tick, turn_toward,
    wide_mul, yaw_of,
};
use crate::mech::{Buttons, HEIGHT, Input, Mech, PRESS_REMEMBERED, RADIUS, look};
use crate::props::{Ground, PropKind};
use crate::threat::Threat;
use crate::tuning::Tuning;
use crate::units::{Size, Unit};
use crate::world::{Checksum, Event, EventKind, World};

/// What a mech has to do with another one that it can't let go of, or that doesn't let go of it. Who that is, is by
/// their place in [`World::mechs`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Hold {
    #[default]
    Free,
    Holds(u8),
    Held(u8),
    /// It flies through the air, or skids along the ground, since this one threw it.
    Thrown(u8),
    /// They met head on, and neither gives way: see [`crate::joust`].
    Locks(u8),
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Grab {
    pub hold: Hold,
    /// Ticks since that began, without those in `still`.
    pub age: u16,
    /// Ticks for which both hang where they are, because they just met or something just broke on them.
    pub still: u16,
    /// The ring that a dash at the wrong time has wasted, counted from 1. 0 is none.
    pub(crate) wasted: u16,
    /// It asked for a dash in this tick.
    pub(crate) strains: bool,
    /// It asked for a throw while both still hung there.
    pub(crate) throws: bool,
    /// Ticks until the next building that it goes through hurts.
    pub(crate) sore: u16,
    /// Ticks for which nobody gets hold of it again.
    pub rest: u16,
    /// Somebody has slipped its hands since it launched.
    pub(crate) slipped: bool,
    /// Its back scrapes along something.
    pub scrapes: bool,
    /// What it does about being locked with somebody.
    pub shove: Shove,
}

/// The ring that shuts on a mech which is held.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Grip {
    /// Ticks until it is shut. Less than 0 is after that.
    pub left: i32,
    /// Ticks from where it opens until it is shut.
    pub whole: u16,
    /// A dash now would break free.
    pub now: bool,
    /// That was tried at the wrong time, and this one is lost.
    pub wasted: bool,
}

/// How far in front of itself a mech holds the other.
pub const REACH: Fp = Fp::lit("8.5");
/// Ticks after a ring for which a dash that comes too late does no harm.
const MERCY: i32 = 7;
/// The cosine of how far off the middle a hit can be: 50 degrees.
const SQUARE: Fp = Fp::lit("0.64");
/// How far past somebody a mech would fly that still gets hold of them, because it bends to them at the end.
const ARMS_OPEN: Fp = fp_int(9);
/// How soon somebody has to be there for a dash to have slipped them, in seconds.
const SOON: Fp = Fp::lit("0.45");
/// Triggers.
const THROWS: Buttons = Buttons::RIGHT_HAND.with(Buttons::LEFT_HAND).with(Buttons::SHOULDERS);
/// Whoever is thrown gets up once they are slower than this.
const SLOW: Fp = fp_int(55);
/// Who comes down harder than this, crashes.
const HARD: Fp = fp_int(105);

/// What became of one tick of being pushed along.
enum Met {
    Nothing,
    /// Something that breaks, and it did.
    Broke,
    /// Something that doesn't, this way.
    Stopped(Vec3Fp),
}

/// What is right in front of a mech.
enum Wall {
    Block(usize),
    Prop(usize),
}

impl Grab {
    /// Holding somebody, or held or thrown by somebody. None of them does anything else meanwhile.
    pub fn busy(&self) -> bool {
        self.hold != Hold::Free
    }

    /// Whom it holds.
    pub fn holds(&self) -> Option<usize> {
        if let Hold::Holds(other) = self.hold { Some(other.into()) } else { None }
    }

    /// Who holds it.
    pub fn held_by(&self) -> Option<usize> {
        if let Hold::Held(other) = self.hold { Some(other.into()) } else { None }
    }

    pub fn thrown(&self) -> bool {
        matches!(self.hold, Hold::Thrown(_))
    }

    /// Whether it doesn't move by itself in this tick.
    pub(crate) fn hangs(&self) -> bool {
        self.still > 0 || matches!(self.hold, Hold::Held(_) | Hold::Thrown(_) | Hold::Locks(_))
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { hold, age, still, wasted, strains, throws, sore, rest, slipped, scrapes, shove } = *self;
        let (kind, other) = match hold {
            Hold::Free => (0, 0),
            Hold::Holds(other) => (1, other),
            Hold::Held(other) => (2, other),
            Hold::Thrown(other) => (3, other),
            Hold::Locks(other) => (4, other),
        };
        sum.add(kind << 8 | i64::from(other));
        for value in [age, still, wasted, sore, rest] {
            sum.add(i64::from(value));
        }
        for flag in [strains, throws, slipped, scrapes] {
            sum.add(i64::from(flag));
        }
        if shove != Shove::default() {
            sum.fp(shove.wind);
            sum.add(shove.at.map_or(-1, i64::from));
        }
    }
}

impl Mech {
    /// One tick in somebody's hands, or in the air after that: only its aim and its buttons still do something.
    pub(crate) fn hang_on(&mut self, input: Input, tuning: &Tuning) {
        let pressed = self.read_buttons(input, tuning);
        (self.quick_pressed, self.jump_pressed) = (0, 0);
        (self.aim_yaw, self.aim_pitch) = (input.yaw, input.pitch);
        self.grab.strains = pressed.has(Buttons::QUICK_BOOST);
        // Not while both stand still: the burn waits for them.
        self.burn_ticks += u16::from(self.burn_ticks > 0);
    }

    /// Everything it was doing is over.
    pub(crate) fn drop_everything(&mut self, tuning: &Tuning) {
        self.stagger(tuning);
        self.stagger_ticks = 0;
        (self.quick_ticks, self.quick_windup, self.quick_pressed, self.jump_pressed) = (0, 0, 0, 0);
        (self.vault_ticks, self.hovering, self.climbing, self.landing_ticks) = (0, false, false, 0);
        self.chest.windup = 0;
        self.chest.left = 0;
        self.sights = Default::default();
        self.blade.end_strike();
        self.blade.still = 0;
    }
}

/// How fast and how readily a mech with another in its hands flies.
pub(crate) fn burdened(own: &Tuning, game: &Tuning) -> Tuning {
    Tuning { burn_speed: game.grab_speed, burn_turn: game.grab_turn, heat_push: Fp::ZERO, ..*own }
}

/// Numbers with which a body that is pushed along goes through whatever breaks.
fn ruthless(game: &Tuning) -> Tuning {
    Tuning { smash_speed: fp_int(25), smash_wall_speed: fp_int(60), crust_smash: fp_int(40), smash_slows: Fp::ZERO, ..*game }
}

impl World {
    /// Whether mechs grab each other here. Not in a mission that is all about blades, nor where the ground itself takes off. With a
    /// blade in its hand none does, but two of those can still meet head on.
    pub fn grabs(&self) -> bool {
        self.tuning.grab_on > 0 && !self.is_down_to_blades() && self.rocket().is_none() && self.rend().is_none()
    }

    /// Whether this mech gets hold of whoever it hits now.
    fn reaches_out(&self, by: usize) -> bool {
        let mech = &self.mechs[by];
        self.grabs()
            && mech.alive()
            && mech.burn_ticks > 0
            && !mech.fed()
            && !mech.grab.busy()
            && mech.stagger_ticks == 0
            && mech.blade.stance == Stance::Guns
            && !self.is_harmless(by)
            && !self.needs_its_hand(by)
            && mech.velocity.length_squared() >= wide_mul(self.tuning.grab_least, self.tuning.grab_least)
    }

    /// Whether this mech could be got hold of, if it doesn't dash.
    fn can_be_held(&self, victim: usize) -> bool {
        let mech = &self.mechs[victim];
        mech.alive()
            && !mech.grab.busy()
            && mech.grab.rest == 0
            && mech.tanks.is_none()
            && !mech.commit.runs()
            && !mech.blade.cutting()
            && !self.needs_its_hand(victim)
            && self.rival(victim).is_none_or(|rival| rival.arrives == 0)
    }

    /// Seconds until this mech has hold of that one, if neither changes course and it is about to.
    pub fn rushes(&self, by: usize, victim: usize) -> Option<Fp> {
        const AHEAD: Fp = Fp::ONE;
        if !self.reaches_out(by) || self.side(by) == self.side(victim) || !self.can_be_held(victim) {
            return None;
        }
        let (mech, other) = (&self.mechs[by], &self.mechs[victim]);
        let from = mech.middle() - other.position;
        // Their squares would not fit.
        if from.x.abs().max(from.y.abs()).max(from.z.abs()) > 700 {
            return None;
        }
        let share = crate::combat::touch(from, (mech.velocity - other.velocity).scaled(AHEAD), Size::MECH, RADIUS + ARMS_OPEN)?;
        self.in_sight(mech.middle(), other.middle()).then(|| mul(share, AHEAD))
    }

    /// Who is about to get hold of this mech, and in how many seconds.
    pub fn grab_comes(&self, me: usize) -> Option<(usize, Fp)> {
        if !self.grabs() {
            return None;
        }
        (0..self.mechs.len())
            .filter(|by| *by != me)
            .filter_map(|by| Some((by, self.rushes(by, me)?)))
            .min_by_key(|(_, left)| *left)
    }

    /// The same as something to warn of. It has committed once a dash gets out of it whichever way that goes: before that
    /// only one to the side does.
    pub fn grab_threat(&self, me: usize) -> Option<Threat> {
        /// Seconds, with those that it takes to press a key.
        const NOW: Fp = Fp::lit("0.5");
        let (by, seconds) = self.grab_comes(me)?;
        // Whoever charges back has made up their mind.
        if self.head_on(me, by) {
            return None;
        }
        Some(Threat { way: self.mechs[by].middle() - self.mechs[me].middle(), seconds, committed: seconds < NOW })
    }

    /// The ring on this mech, if somebody holds it.
    pub fn grip(&self, me: usize) -> Option<Grip> {
        let grab = &self.mechs[me].grab;
        grab.held_by()?;
        let (first, beat) = (ticks(self.tuning.grab_ring).max(1), ticks(self.tuning.grab_beat).max(1));
        let half = i32::from(ticks(self.tuning.grab_window)) / 2;
        // The first ring that isn't over yet.
        let age = i32::from(grab.age);
        let shuts = |number: i32| i32::from(first) + (number - 1) * i32::from(beat);
        let number = (1..).find(|number| age <= shuts(*number) + half + MERCY)?;
        let left = shuts(number) - age;
        let wasted = i32::from(grab.wasted) == number;
        Some(Grip { left, whole: if number == 1 { first } else { beat }, now: left.abs() <= half && !wasted, wasted })
    }

    /// A burst is so fast that it can be past the middle of somebody within one tick, and out of their reach in the next. It
    /// stops at them. `before` is where everybody was.
    pub(crate) fn stop_at_them(&mut self, before: &[Vec3Fp]) {
        if !self.grabs() {
            return;
        }
        let largest = |way: Vec3Fp| way.x.abs().max(way.y.abs()).max(way.z.abs());
        for by in 0..self.mechs.len() {
            if !self.reaches_out(by) {
                continue;
            }
            for victim in 0..self.mechs.len() {
                if self.side(by) == self.side(victim) || !self.can_be_held(victim) || self.mechs[victim].burn_ticks > 0 {
                    continue;
                }
                let from = before[by] - before[victim];
                let (own, theirs) = (self.mechs[by].position - before[by], self.mechs[victim].position - before[victim]);
                let way = own - theirs;
                // Whoever has just been put down somewhere else has come a very long way.
                if largest(from) > 100 || largest(way) > 80 {
                    continue;
                }
                let past = (from + way).flat().dot(way.flat()) > 0 && from.flat().dot(way.flat()) < 0;
                if !past {
                    continue;
                }
                if let Some(share) = crate::combat::touch(from + Vec3Fp::up(Size::MECH.middle), way, Size::MECH, RADIUS) {
                    // A meter further, so that they do touch.
                    let share = (share + Fp::ONE / way.length().max(Fp::ONE)).min(Fp::ONE);
                    self.mechs[by].position = before[by] + theirs + way.scaled(share);
                }
            }
        }
    }

    /// Two mechs met at this speed, and `apart` leads from the first to the second. Says whether that was a grab, or would
    /// have been one, so that it isn't a ram as well.
    pub(crate) fn grab(&mut self, first: usize, second: usize, closing: Fp, apart: Vec2Fp) -> bool {
        if !self.grabs() || self.side(first) == self.side(second) {
            return false;
        }
        for (by, victim, way) in [(first, second, apart), (second, first, -apart)] {
            let mech = &self.mechs[by];
            let ahead = look(mech.burn_yaw, mech.burn_pitch).flat().normalized();
            // Out of its velocity some is gone already, into whom it met.
            let fast = closing >= self.tuning.grab_least / 2 && ahead.dot(way) >= SQUARE;
            let met = &self.mechs[victim];
            // Two that fly at each other like that only crash.
            if !fast || !self.comes_through(by) || met.burn_ticks > 0 || !self.can_be_held(victim) {
                continue;
            }
            if met.quick_ticks > 0 || met.quick_windup > 0 {
                self.slip(victim, by);
            } else {
                self.take_hold(by, victim);
            }
            return true;
        }
        false
    }

    /// The same as [`World::reaches_out`] for one who has just lost some speed to whom they met.
    fn comes_through(&self, by: usize) -> bool {
        let mech = &self.mechs[by];
        let free = !mech.grab.busy() && mech.stagger_ticks == 0 && mech.blade.stance == Stance::Guns;
        mech.alive() && mech.burn_ticks > 0 && !mech.fed() && free && !self.is_harmless(by) && !self.needs_its_hand(by)
    }

    fn take_hold(&mut self, by: usize, victim: usize) {
        let game = self.tuning;
        let still = ticks(game.grab_still);
        let own = self.rigs[victim].body;
        self.mechs[victim].drop_everything(&own);
        self.mechs[victim].grab = Grab { hold: Hold::Held(by as u8), still, ..Grab::default() };
        let mech = &mut self.mechs[by];
        for mount in &mut mech.weapons {
            (mount.windup, mount.left) = (0, 0);
        }
        (mech.chest.windup, mech.chest.left, mech.beam, mech.line) = (0, 0, None, None);
        mech.sights = Default::default();
        mech.grab = Grab { hold: Hold::Holds(victim as u8), still, ..Grab::default() };
        (mech.burn_ticks, mech.burst_ticks, mech.charge) = (ticks(game.grab_time).max(2), 0, Fp::ONE);
        mech.velocity = look(mech.burn_yaw, mech.burn_pitch).scaled(game.grab_speed);
        let at = (self.mechs[by].middle() + self.mechs[victim].middle()).scaled(Fp::ONE / 2);
        self.tell(by, EventKind::Grabbed { other: victim, at });
        self.batter(victim, by, game.grab_damage);
    }

    /// Damage that does nothing else to whoever is held.
    pub(crate) fn batter(&mut self, victim: usize, by: usize, damage: Fp) {
        if damage > 0 && self.mechs[victim].alive() {
            self.tell(victim, EventKind::Blasted { damage, by });
            self.hurt(victim, by, damage, Fp::ZERO, Vec2Fp::ZERO);
        }
    }

    /// A dash got this mech out of the way at the last moment, which is as near as a miss gets.
    fn slip(&mut self, victim: usize, by: usize) {
        if std::mem::replace(&mut self.mechs[by].grab.slipped, true) {
            return;
        }
        let (at, way) = (self.mechs[by].middle(), self.mechs[by].velocity.normalized());
        self.tell(victim, EventKind::Slipped { by });
        if self.rewards_nerve() {
            self.near_miss(victim, fp_int(200), Fp::ZERO, at, way);
        }
    }

    /// Who pressed a trigger in this tick, which is what throws. Also who is about to be grabbed, for [`World::carry`].
    pub(crate) fn before_grabs(&mut self, inputs: &[Input]) -> Option<(Vec<bool>, Vec<Option<usize>>)> {
        if !self.grabs() {
            return None;
        }
        let anew = |(mech, input): (&Mech, &Input)| input.buttons.0 & !mech.held.0 & THROWS.0 != 0;
        let throws = self.mechs.iter().zip(inputs).map(anew).collect();
        let soon = |me: usize| self.grab_comes(me).filter(|(_, left)| *left < SOON);
        let coming: Vec<_> = (0..self.mechs.len()).map(soon).collect();
        for (victim, comes) in coming.iter().enumerate() {
            if let Some((by, left)) = comes {
                self.bend_to(*by, victim, *left);
            }
        }
        if self.jousts() {
            self.draw_together();
        }
        Some((throws, coming.into_iter().map(|comes| Some(comes?.0)).collect()))
    }

    /// The last stretch: a launch that would only just miss bends to whom it is about to hit. Not to one that dashes, or it
    /// couldn't be dodged.
    pub(crate) fn bend_to(&mut self, by: usize, victim: usize, left: Fp) {
        let other = &self.mechs[victim];
        let mech = &self.mechs[by];
        if mech.grab.slipped || other.quick_ticks > 0 || other.quick_windup > 0 {
            return;
        }
        let to = other.position + other.velocity.scaled(left) - mech.position;
        let most = turn_per_tick(self.tuning.grab_bend);
        let mech = &mut self.mechs[by];
        let was = mech.burn_yaw;
        mech.burn_yaw = turn_toward(was, yaw_of(to.flat()), most);
        let (cos, sin) = cos_sin(mech.burn_yaw.wrapping_sub(was));
        let going = mech.velocity.flat();
        mech.velocity =
            mech.velocity.with_flat(Vec2Fp::new(mul(going.x, cos) + mul(going.z, sin), mul(going.z, cos) - mul(going.x, sin)));
        if !mech.grounded {
            let wanted = i32::from(angle_of(to.flat().length(), to.y) as i16);
            let pitch = i32::from(mech.burn_pitch);
            mech.burn_pitch = (pitch + (wanted - pitch).clamp(-most, most)) as i16;
        }
    }

    /// Moves everybody who doesn't move by themselves.
    pub(crate) fn carry(&mut self, inputs: &[Input], (throws, coming): (Vec<bool>, Vec<Option<usize>>)) {
        for (index, by) in coming.into_iter().enumerate() {
            let dashes = |event: &Event| event.mech == index && matches!(event.kind, EventKind::QuickBoost { .. });
            if let Some(by) = by.filter(|_| self.events.iter().any(dashes)) {
                self.slip(index, by);
            }
        }
        for index in 0..self.mechs.len() {
            let mech = &mut self.mechs[index];
            mech.grab.rest = mech.grab.rest.saturating_sub(1);
            mech.grab.sore = mech.grab.sore.saturating_sub(1);
            mech.grab.slipped &= mech.burn_ticks > 0;
            mech.grab.scrapes = false;
        }
        for index in 0..self.mechs.len() {
            match self.mechs[index].grab.hold {
                Hold::Holds(victim) => self.drag(index, victim.into(), inputs[index], throws[index]),
                Hold::Held(by) if self.mechs[usize::from(by)].grab.holds() != Some(index) => {
                    self.mechs[index].grab = Grab::default()
                }
                Hold::Locks(with) if index < usize::from(with) => self.strive(index, with.into()),
                Hold::Locks(with) if self.mechs[usize::from(with)].grab.locked_with() != Some(index) => {
                    self.mechs[index].grab = Grab::default()
                }
                _ => {}
            }
        }
        for index in 0..self.mechs.len() {
            if let Hold::Thrown(by) = self.mechs[index].grab.hold {
                self.tumble(index, by.into());
            }
        }
    }

    /// One tick of holding somebody.
    fn drag(&mut self, by: usize, victim: usize, input: Input, throws: bool) {
        let game = self.tuning;
        let gap = self.mechs[victim].position - self.mechs[by].position;
        let far = gap.x.abs().max(gap.y.abs()).max(gap.z.abs()) > 60;
        let both = self.mechs[by].alive() && self.mechs[victim].alive() && self.mechs[victim].grab.held_by() == Some(by);
        if !both || far || self.mechs[by].stagger_ticks > 0 {
            self.let_go(by, victim);
            return;
        }
        let throws = throws || self.mechs[by].grab.throws;
        if self.mechs[by].grab.still > 0 {
            self.mechs[by].grab.throws = throws;
            for index in [by, victim] {
                let grab = &mut self.mechs[index].grab;
                grab.still = grab.still.saturating_sub(1);
            }
            return;
        }
        for index in [by, victim] {
            let mech = &mut self.mechs[index];
            mech.grab.age += 1;
        }
        self.mechs[victim].stagger_ticks = 2;
        if self.mechs[victim].grab.strains
            && let Some(grip) = self.grip(victim)
        {
            if grip.now {
                self.break_free(by, victim);
                return;
            }
            // Within a moment after a ring nothing is lost that wasn't already.
            if grip.left > 0 && !grip.wasted {
                let (first, beat) = (ticks(game.grab_ring).max(1), ticks(game.grab_beat).max(1));
                let shuts = self.mechs[victim].grab.age + grip.left as u16;
                self.mechs[victim].grab.wasted = 1 + (shuts - first) / beat;
                self.tell(victim, EventKind::Strained);
            }
        }
        let mech = &self.mechs[by];
        if throws || mech.burn_ticks == 0 {
            let way = if throws { look(input.yaw, input.pitch) } else { look(mech.burn_yaw, mech.burn_pitch) };
            self.throw(by, victim, way);
            return;
        }
        let way = look(mech.burn_yaw, mech.burn_pitch);
        let (want, was) = (mech.position + way.scaled(REACH), self.mechs[victim].position);
        let met = self.push_along(victim, by, (want - was).scaled(fp_int(60)), true);
        if !self.mechs[victim].alive() || !self.mechs[by].alive() {
            self.let_go(by, victim);
            return;
        }
        // It holds on: as far as the other one was stopped, it is as well.
        let is = self.mechs[victim].position;
        let lacks = want - is;
        if lacks.length() > Fp::lit("0.2") {
            let lift = if lacks.y.abs() > 6 { -lacks.y } else { Fp::ZERO };
            self.shift(by, Vec3Fp::up(lift).with_flat(-lacks.flat()));
        }
        let holder = &self.mechs[by];
        let (going, toward) = (holder.velocity, yaw_of((holder.position - is).flat()));
        let scrapes = holder.grounded && way.y <= Fp::lit("0.1");
        let mech = &mut self.mechs[victim];
        mech.velocity = going;
        mech.body_yaw = turn_toward(mech.body_yaw, toward, turn_per_tick(fp_int(900)));
        mech.grab.scrapes |= scrapes;
        self.grind(victim, by);
        match met {
            Met::Nothing => {}
            Met::Broke => {
                let still = ticks(game.grab_still) / 2;
                [by, victim].into_iter().for_each(|index| self.mechs[index].grab.still = still);
                let mech = &mut self.mechs[by];
                mech.burn_ticks = mech.burn_ticks.saturating_sub(ticks(game.grab_costs)).max(1);
            }
            Met::Stopped(way) => self.crash(victim, by, way),
        }
        if !self.mechs[victim].alive() {
            self.let_go(by, victim);
        }
    }

    /// The ground or a wall takes armor off whoever is dragged along it, or skids over it after a throw.
    fn grind(&mut self, victim: usize, by: usize) {
        if self.mechs[victim].grab.scrapes && self.tick.is_multiple_of(6) {
            self.batter(victim, by, self.tuning.grab_grind / 10);
        }
    }

    /// Moves a mech over by this much, but not into anything.
    pub(crate) fn shift(&mut self, index: usize, by: Vec3Fp) {
        let step = self.rigs[index].body.step_height;
        let mut ground = Ground::new(&self.arena, &mut self.props, &self.tuning, Size::MECH);
        let mech = &mut self.mechs[index];
        mech.position = mech.position + by;
        // Its own speed is up to its burn.
        let mut going = Vec3Fp::ZERO;
        body::settle(&mut ground, &mut mech.position, &mut going, step);
    }

    /// Moves one that is pushed along for one tick, through what breaks. If it `drives`, then through buildings as well, one
    /// after another. Otherwise it is stopped by them, however much of them breaks.
    fn push_along(&mut self, victim: usize, by: usize, velocity: Vec3Fp, drives: bool) -> Met {
        let game = self.tuning;
        let eager = ruthless(&game);
        let step = self.rigs[victim].body.step_height;
        let was = self.mechs[victim].position;
        let mut ground = Ground::new(&self.arena, &mut self.props, &eager, Size::MECH);
        ground.deck = self.giant.as_ref().and_then(|giant| giant.footing(was));
        ground.deck = ground.deck.or_else(|| self.stand.as_ref().and_then(|stand| stand.footing(was)));
        let mech = &mut self.mechs[victim];
        let mut going = velocity;
        let contact = body::advance(&mut ground, &mut mech.position, &mut going, false, step);
        ground.arena.keep_clear(ground.size, &mut mech.position, &mut going);
        let smashed = std::mem::take(&mut ground.smashed);
        mech.grounded = contact.grounded;
        mech.velocity = going;
        mech.grab.scrapes |= contact.grounded;
        let mut met = Met::Nothing;
        for (prop, way) in smashed {
            let kind = self.arena.props()[prop].kind;
            self.run_through(prop, way, by);
            let damage = match kind {
                // Its blast does that.
                PropKind::Tank | PropKind::Crust | PropKind::Section | PropKind::Spar => Fp::ZERO,
                PropKind::Mast => game.grab_smash / 2,
                PropKind::Cargo => game.grab_smash,
                PropKind::Barrier | PropKind::Gate | PropKind::House | PropKind::Tower | PropKind::Girder => game.grab_smash * 2,
            };
            self.batter(victim, by, damage);
            self.tell(by, EventKind::Smashed { other: victim, at: self.mechs[victim].middle(), way, heavy: false });
        }
        if contact.landed.is_some_and(|speed| speed > HARD) {
            return Met::Stopped(Vec3Fp::up(Fp::NEG_ONE));
        }
        let (all, done) = (velocity.per_tick().flat(), (self.mechs[victim].position - was).flat());
        let lacks = all - done;
        // It may have gone most of its way before it met the wall, so what became of its speed counts as well.
        let lost = (velocity - going).per_tick().flat();
        let hard = lacks.length().max(lost.length()) > (all.length() * 2 / 5).max(Fp::lit("0.8"));
        if !hard {
            self.mechs[victim].grab.scrapes |= lacks.length() > Fp::lit("0.3");
            return met;
        }
        let way = all.normalized();
        let level = Vec3Fp::ZERO.with_flat(way);
        match self.wall_ahead(victim, way) {
            // The edge of the world: it slides along that.
            None => {}
            Some(Wall::Prop(prop)) => {
                if drives && self.arena.props()[prop].kind == PropKind::Tower {
                    self.break_prop(prop, velocity, by);
                    self.batter(victim, by, game.grab_wall);
                    met = Met::Broke;
                } else {
                    met = Met::Stopped(level);
                }
            }
            Some(Wall::Block(block)) => {
                let at = self.mechs[victim].middle() + level.scaled(RADIUS);
                let opened = self.drive_through(by, block, at, level, drives);
                if drives && opened {
                    if self.mechs[victim].grab.sore == 0 {
                        self.batter(victim, by, game.grab_wall);
                        self.mechs[victim].grab.sore = 15;
                    }
                    self.tell(by, EventKind::Smashed { other: victim, at, way: velocity, heavy: true });
                    met = Met::Broke;
                } else {
                    met = Met::Stopped(level);
                }
            }
        }
        met
    }

    /// What stands right in front of a mech, this way.
    fn wall_ahead(&self, index: usize, way: Vec2Fp) -> Option<Wall> {
        let at = self.mechs[index].position;
        let next = at.flat() + way.scaled(Fp::lit("1.5"));
        let step = self.rigs[index].body.step_height;
        let blocks = |solid: &Solid| solid.max.y > at.y + step && solid.min.y < at.y + HEIGHT && solid.under(next, RADIUS);
        // Not one that it slides along.
        let depth = |solid: &Solid| (solid.nearest(next) - next).length();
        let solids = self.arena.solids.iter().enumerate().filter(|(_, solid)| blocks(solid));
        let block = solids.map(|(index, solid)| (depth(solid), Wall::Block(index)));
        let props = self.arena.props().iter().enumerate();
        let props = props.filter(|(index, prop)| !self.props[*index].broken && blocks(&prop.solid));
        let prop = props.map(|(index, prop)| (depth(&prop.solid), Wall::Prop(index)));
        block.chain(prop).min_by_key(|(depth, _)| *depth).map(|(_, wall)| wall)
    }

    /// Against something that holds, with all of that speed. If it holds the other one still, that one bounces off.
    fn crash(&mut self, victim: usize, by: usize, way: Vec3Fp) {
        let game = self.tuning;
        let at = self.mechs[victim].middle() + way.scaled(if way.y < 0 { fp_int(9) } else { RADIUS });
        self.tell(by, EventKind::Crashed { other: victim, at, way });
        if self.mechs[by].grab.holds() == Some(victim) {
            let mech = &mut self.mechs[by];
            mech.grab = Grab::default();
            (mech.burn_ticks, mech.coasting) = (0, false);
            mech.velocity = Vec3Fp::up(fp_int(12)).with_flat(way.flat().scaled(fp_int(-55)));
            mech.grounded = false;
        }
        let own = self.rigs[victim].body;
        self.batter(victim, by, game.grab_crash);
        let mech = &mut self.mechs[victim];
        mech.grab = Grab { rest: ticks(game.grab_rest), ..Grab::default() };
        if mech.alive() {
            mech.stagger(&own);
            mech.velocity = way.scaled(fp_int(-14));
            self.tell(victim, EventKind::Staggered);
        }
    }

    /// Neither has anything to do with the other any more.
    fn let_go(&mut self, by: usize, victim: usize) {
        let rest = ticks(self.tuning.grab_rest);
        self.mechs[by].grab = Grab::default();
        let mech = &mut self.mechs[victim];
        if mech.grab.held_by() == Some(by) {
            mech.grab = Grab { rest, ..Grab::default() };
            mech.velocity = mech.velocity.scaled(Fp::ONE / 2);
        }
    }

    fn break_free(&mut self, by: usize, victim: usize) {
        let game = self.tuning;
        self.let_go(by, victim);
        let mech = &mut self.mechs[victim];
        mech.stagger_ticks = 0;
        // That dash is on its way, whatever it has left.
        (mech.quick_pressed, mech.quick_cooldown, mech.burnout) = (PRESS_REMEMBERED, 0, false);
        mech.energy = mech.energy.max(game.quick_cost * 2);
        let own = self.rigs[by].body;
        let mech = &mut self.mechs[by];
        let slower = mech.velocity.scaled(Fp::lit("0.6"));
        mech.stagger(&own);
        (mech.stagger_ticks, mech.velocity) = (ticks(game.grab_reels).max(1), slower);
        self.tell(victim, EventKind::BrokeFree { from: by });
        self.tell(by, EventKind::Staggered);
    }

    fn throw(&mut self, by: usize, victim: usize, way: Vec3Fp) {
        let game = self.tuning;
        // Along the ground they would only skid.
        let level = way.y > Fp::lit("-0.12") && self.arena.space.is_none();
        let way = if level { Vec3Fp { y: way.y.max(Fp::lit("0.07")), ..way }.normalized() } else { way };
        let lightness = self.rigs[victim].lightness;
        let speed = mul(game.grab_throw, Fp::ONE + (lightness - Fp::ONE) / 3);
        let mech = &mut self.mechs[by];
        mech.grab = Grab::default();
        mech.burn_ticks = 0;
        mech.coasting = true;
        // It throws its own weight after them.
        mech.velocity = mech.velocity.scaled(Fp::lit("0.45"));
        let mech = &mut self.mechs[victim];
        mech.grab = Grab { hold: Hold::Thrown(by as u8), ..Grab::default() };
        mech.velocity = way.scaled(speed);
        mech.grounded = false;
        self.tell(by, EventKind::Threw { other: victim, way });
    }

    /// One tick of flying through the air after that.
    fn tumble(&mut self, victim: usize, by: usize) {
        let game = self.tuning;
        let in_space = self.arena.space.is_some();
        let own = self.rigs[victim].body;
        let mech = &mut self.mechs[victim];
        if !mech.alive() {
            mech.grab = Grab::default();
            return;
        }
        mech.grab.age += 1;
        mech.stagger_ticks = 2;
        let rest = ticks(game.grab_rest);
        if mech.grab.strains && mech.grab.age >= ticks(game.grab_tumble) {
            // It has righted itself, and dashes off.
            mech.grab = Grab { rest, ..Grab::default() };
            (mech.stagger_ticks, mech.quick_pressed) = (0, PRESS_REMEMBERED);
            self.tell(victim, EventKind::Righted);
            return;
        }
        let brake = if mech.grounded { own.ground_brake * 3 / 2 } else { fp_int(40) };
        let flat = mech.velocity.flat();
        let slower = approach(flat.length(), Fp::ZERO, per_tick(brake));
        let mut going = mech.velocity.with_flat(flat.normalized().scaled(slower));
        if !in_space {
            going.y -= per_tick(own.gravity);
        }
        let met = self.push_along(victim, by, going, false);
        self.grind(victim, by);
        self.bowl_over(victim, by);
        let mech = &mut self.mechs[victim];
        if !mech.alive() {
            mech.grab = Grab::default();
            return;
        }
        if let Met::Stopped(way) = met {
            self.crash(victim, by, way);
            return;
        }
        if mech.velocity.length() < SLOW || mech.grab.age > ticks(game.grab_flies) {
            mech.grab = Grab { rest, ..Grab::default() };
            mech.stagger_ticks = ticks(own.stagger_time) / 3;
        }
    }

    /// Whoever is thrown takes down whom they are thrown at.
    fn bowl_over(&mut self, thrown: usize, by: usize) {
        let game = self.tuning;
        let me = self.unit(thrown);
        for other in 0..self.first_fixture() {
            let unit = self.unit(other);
            let foe = unit.alive && other != thrown && unit.side != self.side(by);
            if !foe || !touches(&me, &unit) || self.mechs.get(other).is_some_and(|mech| mech.grab.busy()) {
                continue;
            }
            let way = me.velocity.flat().normalized();
            self.tell(by, EventKind::Crashed { other, at: unit.middle(), way: Vec3Fp::ZERO.with_flat(way) });
            self.tell(other, EventKind::Blasted { damage: game.grab_crash, by });
            let limit = if self.is_mech(other) { self.rigs[other].body.stagger_limit } else { Fp::ZERO };
            self.hurt(other, by, game.grab_crash, limit, way.scaled(fp_int(80)));
            if self.is_mech(other) {
                self.batter(thrown, by, game.grab_crash / 2);
                let mech = &mut self.mechs[thrown];
                mech.velocity = mech.velocity.scaled(Fp::ONE / 4);
                return;
            }
        }
    }
}

fn touches(a: &Unit, b: &Unit) -> bool {
    let (gap, reach) = (b.position - a.position, a.size.radius + b.size.radius + Fp::ONE);
    let near = gap.x.abs() < reach && gap.z.abs() < reach && gap.y < a.size.height && -gap.y < b.size.height;
    near && sqrt_wide(gap.flat().length_squared()) < reach
}
