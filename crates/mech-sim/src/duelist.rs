//! How a bot uses its blade, and what it does about somebody else's.

use crate::blade::{Stance, Strike};
use crate::bot::{Bot, threatened};
use crate::level::{Habits, Level};
use crate::math::{Fp, fp_int, mul, ticks};
use crate::mech::{Buttons, Input};
use crate::world::World;

/// What a bot has on its mind about blades, besides [`Bot::blade`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Duelist {
    /// Ticks until it thinks about drawing again.
    rest: u16,
    /// Ticks it lets a chance to strike go by, as a person would.
    patience: u16,
    /// Ticks for which it still tries to get round a guard, before it strikes at it all the same.
    round: u16,
    /// Ticks for which it holds on to a heavy strike.
    holds: u16,
    /// Ticks until it strikes at the opening that it sees, if it has thought about that one, and whether it will.
    opening: Option<(u16, bool)>,
    /// Ticks until it parries the lunge that it sees coming, if it has thought about that one, and whether it will.
    parry: Option<(u16, bool)>,
    /// How much the other one has been striking of late.
    busy: u16,
    /// How fast strikes and parries of the other one follow each other: a hundred for each, and one less every tick. And
    /// whether one of them was under way in the last tick.
    clicks: u16,
    struck: bool,
}

/// Clicks, as [`Duelist::clicks`] counts them, of somebody who doesn't wait for anything.
const KEEPS_CLICKING: u16 = 170;
/// From so many on it sees something in them.
const READS_FROM: u16 = 140;

/// Whether anybody near by has drawn on this mech.
fn faced(world: &World, target: usize) -> bool {
    world.mechs.get(target).is_some_and(|mech| mech.blade.open())
}

impl Bot {
    /// Draws, strikes and puts away, or gets out of reach of a blade. Comes after everything else it decided on.
    pub(crate) fn duel(&mut self, world: &World, me: usize, target: usize, sight: bool, habits: &Habits, input: &mut Input) {
        /// It doesn't draw from further off than this, or it would be shot to pieces on the way.
        const DRAWS: Fp = fp_int(230);
        let mech = &world.mechs[me];
        let own = world.tuning_of(me);
        let other = world.unit(target);
        // With many on each side, blades from everywhere would be more than one can answer.
        let habits = if world.battle.is_some() { &Level::Normal.habits(&world.tuning) } else { habits };
        let far = (other.middle() - mech.middle()).length();
        self.duelist.rest = self.duelist.rest.saturating_sub(1);
        match mech.blade.stance {
            Stance::Guns => {
                if faced(world, target) {
                    self.back_off(world, me, target, far, input);
                }
                // An ace has a way of their own to win, and keeps to it. Only on the station do they answer
                // a blade with their own.
                let ace = world.rival(me).is_some() && world.rend().is_none() && !world.draws_in_the_fall();
                if world.tuning.parries() && !ace {
                    self.watch_the_clicks(world, target);
                    if self.answers_the_clicks(world, me, target, far, habits) {
                        input.buttons = press(input.buttons, mech.held, Buttons::BLADE);
                        return;
                    }
                }
                if ace
                    || self.blade == 0
                    || self.lull > 0
                    || self.duelist.rest > 0
                    || !mech.blade_ready(&own)
                    || !sight
                    || far > DRAWS
                {
                    return;
                }
                self.duelist.rest = 50 + self.roll(50);
                // Light mechs are better shot, unless there are many of them round it.
                let near = |unit: &crate::Unit| (unit.middle() - mech.middle()).length() < 60;
                let side = world.side(me);
                let crowd = world.units().filter(|(_, unit)| unit.alive && unit.side != side && near(unit)).count();
                let worth = world.is_mech(target) || crowd >= 3;
                let fit = mech.armor > mul(own.armor_max, Fp::lit("0.3")) && mech.energy > own.energy_max / 3;
                // One that reels, or has just spent its fire, can't do much about it.
                let open = world.mechs.get(target).is_some_and(|other| {
                    other.stagger_ticks > 20 || other.burnout || other.weapons.iter().all(|mount| mount.wait > 40)
                });
                let eager = u16::from(self.blade) * if open { 3 } else { 1 } * habits.blade / 100;
                if worth && fit && !threatened(world, me) && self.roll(100) < eager {
                    input.buttons = press(input.buttons, mech.held, Buttons::BLADE);
                }
            }
            Stance::Drawing => {}
            Stance::Stowing => self.duelist.rest = ticks(own.blade_rest),
            Stance::Drawn => {
                // The clicks mean something else now, and there is no braking to charge.
                let clear = Buttons::RIGHT_HAND.with(Buttons::SHOULDERS).with(Buttons::LEFT_HAND).with(Buttons::AFTERBURNER);
                input.buttons = input.buttons.without(clear);
                let endless = world.blades_last();
                let hot = mech.blade.heat > Fp::lit("0.86") && !endless;
                // With no guns to go back to, there is nothing for it but to fight on.
                let beaten = mech.armor < own.armor_max / 5 && far > 90 && !endless;
                if (hot || beaten) && mech.blade.strike.is_none() {
                    input.buttons = press(input.buttons, mech.held, Buttons::BLADE);
                    return;
                }
                // One more would break its guard: it keeps away until the blade is cooler, unless the other's is no better.
                let heat = |index: usize| world.mechs.get(index).map_or(Fp::ZERO, |mech| mech.blade.heat);
                if endless && mech.blade.strike.is_none() && heat(me) > Fp::lit("0.66") && heat(me) > heat(target) && far < 90 {
                    input.move_forward = -127;
                    return;
                }
                self.close_in(world, me, target, far, sight, habits, input);
            }
        }
    }

    /// With the blade out there is only one way to go. It weaves on the way in, and dashes the last of it.
    #[expect(clippy::too_many_arguments)]
    fn close_in(&mut self, world: &World, me: usize, target: usize, far: Fp, sight: bool, habits: &Habits, input: &mut Input) {
        const FENCES: u16 = 40;
        let mech = &world.mechs[me];
        let own = world.tuning_of(me);
        let dodging = input.buttons.has(Buttons::QUICK_BOOST);
        if !dodging {
            input.move_forward = 127;
            input.move_right /= if far > 60 { 2 } else { 4 };
        }
        self.watch_the_clicks(world, target);
        if self.parries_in_time(world, me, habits) {
            input.buttons = input.buttons.with(Buttons::SHOULDERS);
            return;
        }
        if mech.blade.strike.is_some() && self.duelist.holds > 0 {
            self.duelist.holds -= 1;
            input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
        }
        let takes = self.takes_an_opening(world, target, habits);
        let strikes = world.mechs.get(target).is_some_and(|other| other.blade.strike.is_some() && !other.blade.gathers());
        self.duelist.busy = if strikes { (self.duelist.busy + 5).min(400) } else { self.duelist.busy.saturating_sub(1) };
        if mech.blade.strike.is_some() || mech.blade.wait > 0 {
            // Against another blade it waits a little longer now and then, or they would only ever strike together.
            let fences = world.mechs.get(target).is_some_and(|other| other.blade.lit());
            let most = habits.hesitate * 2 + if fences { FENCES } else { 0 };
            (self.duelist.patience, self.duelist.round) = (self.roll(most.max(1)), 0);
            return;
        }
        self.duelist.holds = 0;
        // It keeps enough energy to get away with afterwards.
        let reaches = sight && far < mul(own.lunge_reach, Fp::lit("0.9")) && world.can_spare_a_lunge(me, target);
        if takes && reaches {
            input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
            return;
        }
        // What it hasn't seen in time it doesn't strike at by luck.
        if world.mechs.get(target).is_some_and(|other| other.blade.gathers()) {
            return;
        }
        let dash = mech.energy > own.energy_max / 4 && mech.quick_cooldown == 0 && mech.quick_ticks == 0;
        // Out of a dash a strike does more, so it starts one just out of reach of a lunge.
        if sight && !dodging && dash && far > mul(own.lunge_reach, Fp::lit("0.75")) && !mech.held.has(Buttons::QUICK_BOOST) {
            self.dash_off(world, (0, 127), input);
        }
        // While it holds its fire it doesn't strike either.
        if self.duelist.patience > 0 || self.lull > 0 {
            self.duelist.patience = self.duelist.patience.saturating_sub(1);
            // A guard that broke is too good a chance to think about for long.
            if !own.opens_strikers() && world.mechs.get(target).is_some_and(|other| other.blade.broken()) {
                self.duelist.patience = 0;
            }
            return;
        }
        if sight && far < 70 && self.goes_round(world, me, target, habits, dash && !dodging, input) {
            return;
        }
        let guarded = own.weighs_strikes() && world.guards(target, me);
        if guarded && self.duelist.busy > 100 && self.roll(100) < habits.sees {
            // Somebody who only keeps striking runs into its guard by themselves.
            self.duelist.patience = 20 + self.roll(40);
            return;
        }
        if guarded && reaches && self.roll(100) < habits.heaves {
            self.duelist.holds = world.hold_for_heavy(me) + self.roll(20);
            input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
            return;
        }
        if own.parries() && self.duelist.clicks > READS_FROM && self.roll(100) < habits.reads {
            // They will be open by themselves soon, after one that met nothing or one that is parried.
            self.duelist.patience = 20 + self.roll(40);
            return;
        }
        let side = world.side(me);
        let near = |unit: &crate::Unit| (unit.middle() - mech.middle()).length() < own.sweep_reach;
        let round = world.units().filter(|(_, unit)| unit.alive && unit.side != side && near(unit)).count();
        let guesses = own.parries() && round == 0 && far < 90 && self.roll(100) < own.parry_guess.to_num::<u16>();
        if guesses || !own.parries() && (round >= 2 || (round == 1 && self.roll(100) < 45)) {
            input.buttons = input.buttons.with(Buttons::SHOULDERS);
        } else if reaches {
            input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
        }
    }

    /// Whether it strikes now because the other one has no guard, or gathers a heavy strike. It takes a person's time to see that.
    fn takes_an_opening(&mut self, world: &World, target: usize, habits: &Habits) -> bool {
        let blade = world.mechs.get(target).map(|other| &other.blade).filter(|_| world.tuning.opens_strikers());
        let Some(blade) = blade.filter(|blade| blade.is_bare() || blade.gathers()) else {
            self.duelist.opening = None;
            return false;
        };
        let often = if blade.gathers() { habits.stops } else { habits.sees };
        let (left, takes) = match self.duelist.opening {
            Some(opening) => opening,
            None => (12 + self.roll(14), self.roll(100) < often),
        };
        self.duelist.opening = Some((left.saturating_sub(1), takes));
        takes && left == 0
    }

    /// Notices whether the other one strikes when there is something to strike at, or only keeps clicking.
    pub(crate) fn watch_the_clicks(&mut self, world: &World, target: usize) {
        let strikes = world.mechs.get(target).is_some_and(|other| other.blade.strike.is_some() || other.blade.parries());
        let begins = strikes && !std::mem::replace(&mut self.duelist.struck, strikes);
        self.duelist.struck = strikes;
        self.duelist.clicks = (self.duelist.clicks.saturating_sub(1) + if begins { 100 } else { 0 }).min(300);
    }

    /// Whether it draws a blade of its own because somebody only keeps lunging at its guns: there is an answer to that.
    fn answers_the_clicks(&mut self, world: &World, me: usize, target: usize, far: Fp, habits: &Habits) -> bool {
        let mech = &world.mechs[me];
        let own = world.tuning_of(me);
        let clicks = self.duelist.clicks > KEEPS_CLICKING && faced(world, target) && far < own.lunge_reach;
        clicks && self.blade > 0 && self.lull == 0 && mech.blade_ready(&own) && self.roll(100) < habits.reads / 5
    }

    /// Percent of the lunges that it sees coming that it parries. Whoever only keeps clicking is easy to read.
    pub(crate) fn parries_how_often(&self, habits: &Habits) -> u16 {
        let reads = self.duelist.clicks.saturating_sub(READS_FROM) / 2;
        habits.parries + (reads * 5 / 4).min(100) * (100 - habits.parries) / 100 * habits.reads / 100
    }

    /// Whether it turns aside now what comes at it. It takes a person's time to see that, too.
    fn parries_in_time(&mut self, world: &World, me: usize, habits: &Habits) -> bool {
        let Some(by) = world.blade_after(me).filter(|_| world.tuning.parries()) else {
            self.duelist.parry = None;
            return false;
        };
        let (left, parries) = match self.duelist.parry {
            Some(parry) => parry,
            // Out of the corner of an eye it is harder.
            None => (9 + self.roll(9), self.roll(100) < self.parries_how_often(habits) && world.faces_unit(me, by)),
        };
        self.duelist.parry = Some((left.saturating_sub(1), parries));
        // A press takes a button that was up, or it would go on with it.
        parries && left == 0 && world.lunge_is_close(me, by) && world.mechs[me].blade.weight.parries == 0
    }

    /// Whether it is on its way round a guard, and waits with its strike for that.
    fn goes_round(&mut self, world: &World, me: usize, target: usize, habits: &Habits, dash: bool, input: &mut Input) -> bool {
        let worn = |mech: &crate::Mech| if world.tuning.parries() { mech.blade.weight.worn } else { mech.blade.heat };
        let other = |index: usize| world.mechs.get(index).map_or(Fp::ZERO, worn);
        let breaks = other(target) + world.strain(me, Strike::Lunge) >= Fp::ONE;
        if !world.guards(target, me) || breaks {
            self.duelist.round = 0;
            return false;
        }
        if self.duelist.round == 0 {
            if self.roll(100) >= habits.flank {
                return false;
            }
            self.duelist.round = 30 + self.roll(30);
            if dash && !world.mechs[me].held.has(Buttons::QUICK_BOOST) {
                self.dash_off(world, (self.sideways(), 40), input);
            }
        }
        self.duelist.round -= 1;
        if !input.buttons.has(Buttons::QUICK_BOOST) {
            (input.move_right, input.move_forward) = (self.sideways(), 30);
        }
        self.duelist.round > 0
    }

    /// A gun is better than a blade for as long as there is room between them.
    fn back_off(&mut self, world: &World, me: usize, target: usize, far: Fp, input: &mut Input) {
        const ROOM: Fp = fp_int(210);
        let mech = &world.mechs[me];
        if far > ROOM || mech.burn_ticks > 0 || input.buttons.has(Buttons::QUICK_BOOST) {
            return;
        }
        input.move_forward = -127;
        // A lunge that missed leaves it standing there: that is when to stay and shoot.
        let spent = world.mechs[target].blade.wait > 20 && world.mechs[target].blade.strike != Some(Strike::Lunge);
        let ready = mech.quick_cooldown == 0 && mech.energy > world.tuning_of(me).energy_max / 3;
        if far < 110 && ready && !spent && !mech.held.has(Buttons::QUICK_BOOST) && self.roll(100) < 5 {
            self.dash_off(world, (input.move_right / 2, -127), input);
        }
    }

    /// Dashes this way, and holds it for a while where that does anything.
    fn dash_off(&mut self, world: &World, way: (i8, i8), input: &mut Input) {
        input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
        if world.tuning.dash_holds > 0 {
            let ticks = 18 + self.roll(24);
            self.dash(way, ticks);
        }
    }
}

/// A press takes a button that was up.
fn press(buttons: Buttons, held: Buttons, button: Buttons) -> Buttons {
    if held.has(button) { buttons.without(button) } else { buttons.with(button) }
}
