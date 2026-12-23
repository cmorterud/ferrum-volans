//! How each ace fights. A style is the same bot with other manners, and then something of its own on top. It fills
//! in the same input, so an ace can't do anything a player can't, and how well they aim and dodge is still up to
//! the level: see [`crate::Level`].
//!
//! Every style has a tell and an opening, so that it can be learned.

use crate::aces::Ace;
use crate::bot::Bot;
use crate::level::Habits;
use crate::math::{Fp, fp_int, mul};
use crate::mech::{Buttons, Input};
use crate::tuning::Tuning;
use crate::units::Unit;
use crate::world::World;

/// How a bot moves about when nothing special goes on.
pub(crate) struct Manner {
    /// How far off it likes to be, and how much further off than that it takes the afterburner to get there.
    pub range: Fp,
    pub comes_in: Fp,
    /// Whether it breaks out of that to one side once it is there.
    pub breaks_off: bool,
    /// Ticks that it circles one way before it thinks again: at least, and up to so many more.
    pub keeps_on: (u16, u16),
    /// Percent of those times that it turns round, and that it takes to the air.
    pub turns: u16,
    pub climbs: u16,
    /// And that it changes sides in a dash.
    pub slides: u16,
    /// Percent of what its level would dodge.
    pub dodges: i32,
    /// Times as long as its level waits with a weapon ready, and at least so many ticks from one to the next.
    pub waits: u16,
    pub gap: u16,
    /// Ticks at least that it waits with the guns in its torso ready.
    pub gates: u16,
    /// It doesn't shoot at whoever is further off than this.
    pub reach: Fp,
}

impl Manner {
    pub fn of(ace: Option<Ace>, tuning: &Tuning) -> Self {
        let plain = Self {
            range: tuning.bot_range,
            comes_in: fp_int(330),
            breaks_off: true,
            keeps_on: (45, 100),
            turns: 65,
            climbs: 30,
            slides: 25,
            dodges: 100,
            waits: 1,
            gap: 0,
            gates: 20,
            reach: Fp::MAX,
        };
        match ace {
            None => plain,
            Some(Ace::Marrow) => Self {
                range: fp_int(45),
                comes_in: fp_int(95),
                breaks_off: false,
                keeps_on: (25, 40),
                climbs: 8,
                slides: 0,
                dodges: 40,
                waits: 4,
                gap: 70,
                gates: 420,
                reach: fp_int(130),
                ..plain
            },
            Some(Ace::Odile) => {
                Self { range: fp_int(400), comes_in: fp_int(350), keeps_on: (300, 240), turns: 30, climbs: 15, ..plain }
            }
        }
    }

    pub fn temper(&self, habits: Habits) -> Habits {
        Habits {
            dodge: if self.dodges == 100 { habits.dodge } else { habits.dodge * self.dodges / 100 },
            wait: habits.wait.saturating_mul(self.waits),
            gap: habits.gap.max(self.gap),
            ..habits
        }
    }
}

/// What an ace remembers from tick to tick, besides what any bot does.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Mind {
    /// Was on the afterburner in the last tick.
    burning: bool,
    /// Ticks until they are over what they did last, and until they do it again.
    spent: u16,
    rest: u16,
}

impl Bot {
    /// What only this ace does, over what any bot would.
    pub(crate) fn play(&mut self, ace: Ace, world: &World, me: usize, target: &Unit, far: Fp, input: &mut Input) {
        self.mind.spent = self.mind.spent.saturating_sub(1);
        self.mind.rest = self.mind.rest.saturating_sub(1);
        match ace {
            Ace::Marrow => self.charge(world, me, far, input),
            Ace::Odile => self.keep_away(world, me, target, far, input),
        }
        self.mind.burning = world.mechs[me].burn_ticks > 0;
    }

    /// An ace lets everybody see who has come before it starts, and one whose charge has gone past is busy stopping.
    pub(crate) fn holds_fire(&self, world: &World, me: usize) -> bool {
        self.mind.spent > 0 || world.rival(me).is_some_and(|rival| rival.arrives > 0)
    }

    /// Marrow. The tell is the brace before the afterburner, and the way out is to the side. After that there is a
    /// moment with nothing to fear.
    fn charge(&mut self, world: &World, me: usize, far: Fp, input: &mut Input) {
        /// Ticks to get over a charge.
        const STOPS: u16 = 105;
        let mech = &world.mechs[me];
        let whole = world.tuning_of(me).energy_max;
        if self.mind.burning && mech.burn_ticks == 0 {
            self.mind.spent = STOPS;
        }
        if self.mind.spent > 0 {
            (input.move_right, input.move_forward) = (0, 0);
            input.buttons = input.buttons.without(Buttons::AFTERBURNER).without(Buttons::QUICK_BOOST);
            self.let_go();
            return;
        }
        if mech.burn_ticks > 0 || mech.charging {
            return;
        }
        // Never back, and only a little to the side.
        input.move_forward = 127;
        input.move_right /= 2;
        // Whoever backs off is caught up with.
        let near_enough = far > 55 && far < 150;
        if near_enough && self.mind.rest == 0 && mech.quick_cooldown == 0 && mech.energy > mul(whole, Fp::lit("0.45")) {
            self.burst(&world.tuning, (0, 127), 28, input);
            self.mind.rest = 80 + self.roll(50);
        }
    }

    /// Odile. The circle hardly ever changes its way, so it can be led, and cut short. Up close there is little left
    /// but to get away, and that takes energy.
    fn keep_away(&mut self, world: &World, me: usize, target: &Unit, far: Fp, input: &mut Input) {
        const TOO_CLOSE: Fp = fp_int(230);
        let mech = &world.mechs[me];
        let whole = world.tuning_of(me).energy_max;
        if mech.burn_ticks > 0 || mech.charging || far > TOO_CLOSE {
            return;
        }
        input.move_forward = -127;
        // Against the edge of the arena there is no way back, only round.
        let edge = world.arena.half - fp_int(120);
        let cornered = mech.position.x.abs().max(mech.position.z.abs()) > edge;
        if cornered {
            input.move_forward = 0;
        }
        let closing = (target.velocity - mech.velocity).dot((mech.position - target.position).normalized()) > 0;
        if closing && self.mind.rest == 0 && mech.quick_cooldown == 0 && mech.energy > mul(whole, Fp::lit("0.3")) {
            let back = if cornered { 0 } else { -127 };
            self.burst(&world.tuning, (self.strafe * 90, back), 30, input);
            self.mind.rest = 55 + self.roll(40);
        }
    }
}
