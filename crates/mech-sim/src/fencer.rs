//! How a bot fights where there is nothing but blades: it circles just out of reach, comes in, strikes, and then has
//! to get over it. It answers a blade that comes at it with its own or with a step to the side, if it is quick enough.
//!
//! A blade that is up catches what comes from the front, so a good one goes round it, or keeps at it until the guard
//! breaks.
//!
//! Where there is a parry in place of the sweep it answers with that, by its level.
//!
//! With heavy strikes switched on it breaks a guard with one of those instead, and strikes at whoever gathers one.
//!
//! What can be learned about it: it strikes out of a dash straight in, and after its last strike it stands there for a
//! moment and doesn't turn, so whoever steps round it then finds no guard. The further the ship has burned, the
//! shorter that is.

use crate::blade::Strike;
use crate::blaze::is_open;
use crate::bot::Bot;
use crate::level::Level;
use crate::math::{Fp, Vec2Fp, fp_int, mul, turn_per_tick};
use crate::mech::{Buttons, Input};
use crate::places::candlemas::LINTEL;
use crate::style::go;
use crate::world::World;

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
enum Phase {
    /// Out of reach, round the other one.
    #[default]
    Circles,
    /// On the way in.
    Closes,
    /// The blade is up or coming down.
    Strikes,
    /// Over it, for a moment.
    Rests,
}

/// What a bot has on its mind in a duel of blades.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Fencer {
    phase: Phase,
    /// Ticks until it does something else.
    left: u16,
    /// Strikes that it still has in it before it rests.
    more: u16,
    /// What it means to do about the blade that comes at it. Nothing yet, or it hasn't seen it.
    answer: Option<Answer>,
    /// It has thought about the opening that the other one gives it.
    noticed: bool,
    /// It has thought about the way round the guard before it.
    thought: bool,
    /// Ticks that it holds a step to the side for, and which way.
    steps: u16,
    way: Vec2Fp,
    /// Ticks for which it holds on to a heavy strike, and whether it has decided how to strike at the guard before it.
    holds: u16,
    weighed: Option<bool>,
    /// Ticks for which it has seen a heavy strike being gathered.
    watched: u16,
    /// Ticks until it strikes at somebody whose own strike was caught, if it has thought about that, and whether it will.
    opening: Option<(u16, bool)>,
    /// Ticks it has pushed without getting anywhere.
    stuck: u16,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Answer {
    Steps,
    Strikes,
    Nothing,
}

/// How good it is.
struct Skill {
    /// Ticks that it circles for before it comes in, and that it stands there for after its last strike: at least, and
    /// up to so many more.
    circles: (u16, u16),
    rests: (u16, u16),
    /// The most strikes before that.
    strikes: u16,
    /// Percent of blades that it answers with a step to the side, and with its own.
    steps: u16,
    parries: u16,
    /// Percent of openings that it sees.
    sees: u16,
    /// Percent of guards that it goes round before it strikes.
    rounds: u16,
    /// Percent of its strikes at a guard that are heavy ones.
    heaves: u16,
    /// Percent of the strikes that its blade catches after which it strikes back at once.
    uses: u16,
}

impl Skill {
    fn of(world: &World, me: usize) -> Self {
        let skill = Self::plain(world, me);
        if !world.tuning.parries() {
            return skill;
        }
        // Where its own blade can turn one aside, it hardly steps out of the way.
        Self { steps: skill.steps / 2, parries: 60, ..skill }
    }

    /// The further on, the harder.
    fn plain(world: &World, me: usize) -> Self {
        let hall = world.blaze().map_or(world.fury(), |blaze| blaze.hall) as u16;
        if me == 0 {
            // Somebody who plays: patient, and not very quick.
            return Self {
                circles: (35, 70),
                rests: (30, 40),
                strikes: 2,
                steps: 34,
                parries: 12,
                sees: 65,
                rounds: 60,
                heaves: 60,
                uses: 70,
            };
        }
        // How well they are played.
        let (slower, less) = match world.level(me) {
            Level::Easy => (40, 12),
            Level::Normal => (15, 5),
            Level::Hard => (0, 0),
        };
        Self {
            circles: (46 - hall * 8 + slower, 56 - hall * 8),
            rests: (88 - hall * 9 + slower, 30),
            strikes: 2 + hall.div_ceil(2),
            steps: 16 + hall * 5 - less,
            parries: 14 + hall * 6 - less,
            sees: 30 + hall * 12 - less,
            rounds: 14 + hall * 12 - less,
            heaves: 35 + hall * 10 - less * 2,
            uses: (60 + hall * 8).saturating_sub(less * 5),
        }
    }
}

/// How far off it circles.
const APART: Fp = fp_int(82);
/// A lunge from further off than this can be walked away from.
const LUNGES: Fp = fp_int(104);
/// From here it can be round the other one in a single dash.
const GOES_ROUND: Fp = fp_int(64);
/// So near that a sweep is quicker.
const SWEEPS: Fp = fp_int(23);

impl Bot {
    /// What it does this tick against this mech, with a blade in its hand that never goes out.
    pub(crate) fn fence(&mut self, world: &World, me: usize, target: usize) -> Input {
        let (mech, foe) = (&world.mechs[me], &world.unit(target));
        let own = world.tuning_of(me);
        // A parry cuts nobody.
        let sweeps = if own.parries() { Fp::ZERO } else { SWEEPS };
        let mut skill = Skill::of(world, me);
        if own.parries() && me != 0 {
            self.watch_the_clicks(world, target);
            // Nothing is ever worn down here, so it comes sooner. Every strike is a lunge that hurts, so there are fewer of
            // them in a row.
            skill.parries = self.parries_how_often(&world.level(me).habits(&own));
            skill.strikes = skill.strikes.min(2);
            (skill.circles, skill.rests) = ((skill.circles.0 / 2, skill.circles.1 / 2), (skill.rests.0 / 2, skill.rests.1));
        }
        // Over its last strike it doesn't turn after anybody, and that is the way past its guard. Not where a strike
        // that is caught is one already.
        if self.fencer.phase != Phase::Rests || own.opens_strikers() {
            self.look_at(foe, mech, turn_per_tick(fp_int(260)));
        }
        let mut input = self.at_ease();
        if !mech.alive() || !foe.alive || world.is_cutting_in() || world.rival(me).is_some_and(|rival| rival.arrives > 0) {
            return input;
        }
        let gap = (foe.middle() - mech.middle()).flat();
        let (far, ahead) = (gap.length(), gap.normalized());
        let sight = world.in_sight(mech.middle(), foe.middle());
        let foe_heat = world.mechs.get(target).map_or(Fp::ZERO, |other| other.blade.heat);
        let can_dash = mech.quick_cooldown == 0 && mech.energy > own.energy_max / 5 && !mech.burnout;
        self.fencer.left = self.fencer.left.saturating_sub(1);

        // Out of the hall while it goes, whatever else there is.
        if let Some(to) = world.way_to_the_next_hall(me) {
            self.fencer.phase = Phase::Circles;
            let way = (to - mech.position.flat()).normalized();
            self.run(world, me, way, can_dash || mech.dash_ticks > 0, &mut input);
            if mech.position.y > LINTEL - 24 {
                // Any higher and it comes out over the door, against the wall.
                input.buttons = input.buttons.without(Buttons::JUMP);
            }
            return input;
        }
        // What it is on the way out of comes first, and then a blade.
        if let Some(way) = world.out_of_the_fire(me).filter(|_| mech.blade.strike.is_none()) {
            self.run(world, me, way, can_dash || mech.dash_ticks > 0, &mut input);
            if mech.position.y < 0 {
                input.buttons = input.buttons.with(Buttons::JUMP);
            }
            return input;
        }
        if self.uses_the_opening(world, me, target, &skill, far, sight) {
            go(&mut input, ahead);
            input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
            (self.fencer.phase, self.fencer.holds) = (Phase::Strikes, 0);
            return input;
        }
        if self.answer_a_blade(world, me, target, &skill, ahead, &mut input) {
            return input;
        }
        // Nobody can be got at from here: the other one is still on the way, or this one is far ahead.
        let struck = mech.blade.strike.is_some();
        let side = Vec2Fp::new(-ahead.z, ahead.x).scaled(fp_int(i32::from(self.strafe)));
        let open = world.mechs.get(target).is_some_and(|other| is_open(other) || other.blade.is_bare());
        self.fencer.noticed &= open;
        match self.fencer.phase {
            Phase::Circles => {
                // In and out a little, never still.
                let off = (far - APART) / 40;
                let way = side + ahead.scaled(off.clamp(Fp::NEG_ONE, Fp::ONE)) + world.off_the_walls(me);
                go(&mut input, if way.length() > 1 { way.normalized() } else { way });
                if self.strafe_ticks == 0 {
                    self.strafe_ticks = 40 + self.roll(70);
                    // Mostly to where there is more room.
                    let inward = world.off_the_walls(me).dot(side) >= 0;
                    let turns = if inward { 25 } else { 85 };
                    self.strafe = if self.roll(100) < turns { -self.strafe } else { self.strafe };
                    if can_dash && self.roll(100) < 35 {
                        (self.fencer.steps, self.fencer.way) = (14, side);
                    }
                }
                // One more would break its guard, so it lets the blade cool first.
                if mech.blade.heat > Fp::lit("0.6") && mech.blade.heat > foe_heat && !open {
                    self.fencer.left = self.fencer.left.max(20);
                }
                let sees = open && !self.fencer.noticed && {
                    self.fencer.noticed = true;
                    self.roll(100) < skill.sees
                };
                if sees || self.fencer.left == 0 {
                    self.fencer.phase = Phase::Closes;
                    (self.fencer.thought, self.fencer.weighed) = (false, None);
                    self.fencer.more = self.roll(skill.strikes);
                    self.fencer.left = 170;
                }
            }
            Phase::Closes => {
                go(&mut input, (ahead.scaled(fp_int(3)) + side.scaled(Fp::lit("0.6"))).normalized());
                let ready = mech.blade.wait == 0 && !struck;
                // It keeps enough energy to get away with afterwards.
                let spares = world.can_spare_a_lunge(me, target);
                let breaks = foe_heat + world.strain(me, Strike::Lunge) >= 1;
                let guarded = world.guards(target, me) && !breaks;
                if !guarded || far > LUNGES {
                    self.fencer.thought = false;
                } else if can_dash && far < GOES_ROUND && !self.fencer.thought {
                    self.fencer.thought = true;
                    if self.roll(100) < skill.rounds {
                        (self.fencer.steps, self.fencer.way) = (18, (side.scaled(fp_int(3)) + ahead).normalized());
                    }
                }
                let heavy = own.weighs_strikes() && guarded && ready && spares && far < LUNGES && {
                    let weighed = self.fencer.weighed.unwrap_or_else(|| self.roll(100) < skill.heaves);
                    self.fencer.weighed = Some(weighed);
                    weighed
                };
                if self.fencer.steps > 0 && guarded {
                    // Not before it is round it.
                } else if heavy && sight {
                    self.fencer.holds = world.hold_for_heavy(me) + self.roll(24);
                    input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
                    self.fencer.phase = Phase::Strikes;
                } else if ready && far < sweeps {
                    input.buttons = input.buttons.with(Buttons::SHOULDERS);
                    self.fencer.phase = Phase::Strikes;
                } else if ready && spares && sight && far < LUNGES {
                    input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
                    self.fencer.phase = Phase::Strikes;
                } else if can_dash && far > LUNGES && sight {
                    (self.fencer.steps, self.fencer.way) = (16, ahead);
                }
                if self.fencer.left == 0 {
                    self.circle(&skill);
                }
            }
            Phase::Strikes => {
                go(&mut input, ahead);
                if struck && self.fencer.holds > 0 {
                    self.fencer.holds -= 1;
                    input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
                } else if struck || mech.blade.still > 0 {
                    // Until it is over.
                } else if self.fencer.more > 0
                    && far < APART
                    && !is_open(mech)
                    && !mech.blade.is_bare()
                    && world.can_spare_a_lunge(me, target)
                {
                    if mech.blade.wait == 0 {
                        self.fencer.more -= 1;
                        let button = if far < sweeps { Buttons::SHOULDERS } else { Buttons::RIGHT_HAND };
                        input.buttons = input.buttons.with(button);
                    }
                } else {
                    self.fencer.phase = Phase::Rests;
                    self.fencer.left = skill.rests.0 + self.roll(skill.rests.1);
                }
            }
            Phase::Rests => {
                // Hardly moves, with its engines catching their breath.
                go(&mut input, ahead.scaled(Fp::lit("-0.25")) + world.off_the_walls(me).scaled(Fp::lit("0.3")));
                if self.fencer.left == 0 {
                    self.circle(&skill);
                }
            }
        }
        self.strafe_ticks = self.strafe_ticks.saturating_sub(1);
        if self.fencer.steps > 0 && !struck {
            self.fencer.steps -= 1;
            go(&mut input, self.fencer.way);
            input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
        }
        self.get_over_it(world, me, &mut input);
        input
    }

    /// Whether it strikes at once, because its blade just caught another or broke a guard.
    fn uses_the_opening(&mut self, world: &World, me: usize, target: usize, skill: &Skill, far: Fp, sight: bool) -> bool {
        let bare = world.mechs.get(target).is_some_and(|other| other.blade.is_bare());
        if !world.tuning.opens_strikers() || !bare {
            self.fencer.opening = None;
            return false;
        }
        let (left, uses) = match self.fencer.opening {
            Some(opening) => opening,
            None => (8 + self.roll(10), self.roll(100) < skill.uses),
        };
        self.fencer.opening = Some((left.saturating_sub(1), uses));
        let blade = &world.mechs[me].blade;
        uses && left == 0 && sight && far < LUNGES && blade.strike.is_none() && blade.wait == 0
    }

    fn circle(&mut self, skill: &Skill) {
        self.fencer.phase = Phase::Circles;
        self.fencer.left = skill.circles.0 + self.roll(skill.circles.1);
    }

    /// Does something about whoever is about to strike at it, or doesn't, and says whether that is all it does now.
    fn answer_a_blade(
        &mut self,
        world: &World,
        me: usize,
        target: usize,
        skill: &Skill,
        ahead: Vec2Fp,
        input: &mut Input,
    ) -> bool {
        /// A step before the wind-up is nearly over doesn't help: the lunge starts out after it.
        const SOON: u16 = 4;
        let mech = &world.mechs[me];
        let Some(blade) = world.mechs.get(target).map(|other| &other.blade) else { return false };
        let far = (world.mechs[target].position - mech.position).length();
        if blade.gathers() && far < LUNGES && self.fencer.phase != Phase::Rests {
            // A quick strike of its own ends that, if it sees it in time.
            if self.fencer.watched == 0 {
                self.fencer.watched = if self.roll(100) < skill.sees { 14 + self.roll(14) } else { u16::MAX };
            }
            self.fencer.watched -= u16::from(self.fencer.watched > 1);
            if self.fencer.watched == 1 && mech.blade.strike.is_none() && mech.blade.wait == 0 {
                input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
                (self.fencer.phase, self.fencer.holds) = (Phase::Strikes, 0);
                go(input, ahead);
                return true;
            }
        } else {
            self.fencer.watched = 0;
        }
        let near = far < 34;
        let comes =
            blade.strike == Some(Strike::Lunge) && blade.target == Some(me as u8) || blade.strike == Some(Strike::Sweep) && near;
        if !comes {
            self.fencer.answer = None;
            return false;
        }
        let resting = self.fencer.phase == Phase::Rests;
        let answer = match self.fencer.answer {
            Some(answer) => answer,
            None => {
                let roll = self.roll(100) * if resting { 3 } else { 1 };
                let answer = if roll < skill.steps {
                    Answer::Steps
                } else if roll < skill.steps + skill.parries {
                    Answer::Strikes
                } else {
                    Answer::Nothing
                };
                self.fencer.answer = Some(answer);
                answer
            }
        };
        let parries = world.tuning.parries() && answer == Answer::Strikes && blade.strike == Some(Strike::Lunge);
        let soon = if parries { world.lunge_is_close(me, target) } else { blade.windup <= SOON };
        // A lunge that isn't on its way yet can still be thought better of.
        if !soon || mech.blade.strike.is_some_and(|strike| !(parries && strike == Strike::Lunge && mech.blade.windup > 0)) {
            return false;
        }
        match answer {
            Answer::Nothing => false,
            Answer::Steps => {
                let side = Vec2Fp::new(-ahead.z, ahead.x).scaled(fp_int(i32::from(self.strafe)));
                go(input, side);
                input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
                true
            }
            Answer::Strikes => {
                if mech.blade.wait == 0 || world.can_parry(me) {
                    input.buttons = input.buttons.with(Buttons::SHOULDERS);
                }
                go(input, ahead);
                true
            }
        }
    }

    /// Gets away from here, on a dash if there is anything left for one.
    fn run(&mut self, world: &World, me: usize, way: Vec2Fp, dashes: bool, input: &mut Input) {
        go(input, way);
        if dashes {
            input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
        }
        self.get_over_it(world, me, input);
    }

    /// Up and over what it runs into.
    fn get_over_it(&mut self, world: &World, me: usize, input: &mut Input) {
        let mech = &world.mechs[me];
        let pushes = input.move_forward != 0 || input.move_right != 0;
        let still = mech.velocity.flat().length() < 14 && mech.blade.strike.is_none() && mech.stagger_ticks == 0;
        self.fencer.stuck = match self.fencer.stuck {
            // On the way up.
            stuck if stuck > 100 => stuck - 1,
            _ if !(pushes && still) => 0,
            20 => {
                self.strafe = -self.strafe;
                150
            }
            stuck => stuck + 1,
        };
        if self.fencer.stuck > 100 && mech.energy > mul(world.tuning_of(me).energy_max, Fp::lit("0.15")) {
            // From the ground it takes a new press.
            if !(mech.grounded && world.tick.is_multiple_of(4)) {
                input.buttons = input.buttons.with(Buttons::JUMP);
            }
        }
    }

    /// Looks where it did, and does nothing.
    fn at_ease(&self) -> Input {
        let (yaw, pitch) = self.aim();
        Input { yaw, pitch, ..Input::default() }
    }
}
