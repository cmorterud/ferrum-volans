//! How each ace fights. A style is the same bot with other manners, and then something of its own on top. It fills
//! in the same input, so an ace can't do anything a player can't, and how well they aim and dodge is still up to
//! the level: see [`crate::Level`].
//!
//! Every style has a tell and an opening, so that it can be learned.

use crate::aces::Ace;
use crate::acts::Turn;
use crate::arena::Solid;
use crate::beam::LET_GO;
use crate::bot::{Bot, threatened};
use crate::combat::Weapon;
use crate::greatsword::{Stage, Vow};
use crate::level::{Habits, Level};
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul};
use crate::mech::{Buttons, Input, Mech, forward};
use crate::quills::Quill;
use crate::tuning::Tuning;
use crate::units::Unit;
use crate::world::World;
use std::collections::VecDeque;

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
    /// It turns no further than this in a tick, in units of 65,536 to the circle.
    pub steers: i32,
}

impl Manner {
    /// `turned` says that half of their armor is gone, and they fight in another way: see `acts.rs`.
    pub fn of(ace: Option<Ace>, turned: bool, tuning: &Tuning) -> Self {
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
            steers: i32::MAX,
        };
        match ace {
            None => plain,
            // From now on they are the one who comes close.
            Some(Ace::Odile) if turned => {
                Self { range: fp_int(200), comes_in: fp_int(260), turns: 45, climbs: 15, gap: 110, ..plain }
            }
            Some(Ace::Merrin) if turned => Self { range: fp_int(95), comes_in: fp_int(300), climbs: 0, ..plain },
            Some(Ace::Patience) if turned => {
                Self { range: fp_int(60), comes_in: Fp::MAX / 2, climbs: 0, slides: 0, dodges: 0, waits: 2, gap: 65, ..plain }
            }
            Some(Ace::Volans) if turned => {
                Self { range: STEPS_DOWN, comes_in: fp_int(230), breaks_off: false, climbs: 0, slides: 0, gap: 25, ..plain }
            }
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
            Some(Ace::Hush) => Self { range: fp_int(90), comes_in: fp_int(130), climbs: 10, slides: 0, waits: 0, ..plain },
            Some(Ace::Anneke) => Self { dodges: 40, ..plain },
            Some(Ace::Merrin) => Self { range: fp_int(170), comes_in: fp_int(420), climbs: 0, ..plain },
            Some(Ace::Patience) => {
                Self { range: fp_int(60), comes_in: Fp::MAX / 2, climbs: 0, slides: 0, dodges: 0, waits: 4, gap: 60, ..plain }
            }
            Some(Ace::Volans) => {
                Self { range: COURT, comes_in: fp_int(230), breaks_off: false, climbs: 0, slides: 0, gap: 40, ..plain }
            }
            Some(Ace::Verdict) => Self {
                range: BENCH,
                comes_in: Fp::MAX / 2,
                breaks_off: false,
                climbs: 0,
                slides: 0,
                dodges: 35,
                waits: 0,
                ..plain
            },
            Some(Ace::Vigil) => Self {
                range: fp_int(60),
                comes_in: Fp::MAX / 2,
                breaks_off: false,
                climbs: 0,
                slides: 0,
                dodges: 0,
                waits: 0,
                steers: if turned { 190 } else { 130 },
                ..plain
            },
            Some(Ace::Marshal) => Self {
                range: fp_int(120),
                comes_in: fp_int(340),
                breaks_off: false,
                climbs: 0,
                slides: 0,
                dodges: 30,
                waits: 0,
                ..plain
            },
            Some(Ace::Cinder) => Self {
                range: fp_int(22),
                comes_in: fp_int(300),
                breaks_off: false,
                climbs: 0,
                slides: 0,
                dodges: 30,
                waits: 0,
                ..plain
            },
            Some(Ace::Penitent) => Self {
                range: fp_int(30),
                comes_in: fp_int(260),
                breaks_off: false,
                climbs: 0,
                slides: 0,
                dodges: 0,
                waits: 0,
                ..plain
            },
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
    /// Ticks left of an attack that began, for those who only fight now and then.
    strikes: u16,
    /// Ticks until the next quick boost on the way out of sight.
    dashes: u16,
    /// Where to hide.
    cover: Option<Vec2Fp>,
    /// What the other one did lately, the newest last.
    seen: VecDeque<Done>,
    /// Has to come down until the tank is full again.
    dry: bool,
    /// How much was left of its armor.
    armor: Fp,
    /// Was about to strike somebody in the last tick, and how many times it has since it last stood still.
    raised: bool,
    blows: u16,
    /// Its guns are its own business, and no bot's.
    holds: bool,
}

/// What somebody did in one tick, as far as it can be seen from outside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Done {
    buttons: Buttons,
    right: i8,
    forward: i8,
}

impl Bot {
    /// What only this ace does, over what any bot would.
    pub(crate) fn play(&mut self, ace: Ace, world: &World, me: usize, foe: usize, far: Fp, input: &mut Input) {
        let target = &world.unit(foe);
        self.mind.spent = self.mind.spent.saturating_sub(1);
        self.mind.rest = self.mind.rest.saturating_sub(1);
        self.mind.dashes = self.mind.dashes.saturating_sub(1);
        self.mind.holds = false;
        if matches!(world.turn(me), Turn::Turns(_)) {
            // They stand there while they change, and whoever is quick gets a few shots in.
            self.mind.spent = 2;
            (input.move_right, input.move_forward) = (0, 0);
            input.buttons = Buttons::default();
            self.stand_firm();
            return;
        }
        if world.comes_in(me).is_some() {
            self.make_an_entrance(ace, world, me, input);
            return;
        }
        let turned = world.turn(me) == Turn::Turned;
        match ace {
            Ace::Marrow => self.charge(world, me, far, turned, input),
            Ace::Odile => self.keep_away(world, me, target, far, turned, input),
            Ace::Hush => self.lie_in_wait(world, me, target, turned, input),
            Ace::Anneke => self.do_the_same(world, me, foe, far, turned, input),
            Ace::Merrin => self.stay_up(world, me, target, turned, input),
            Ace::Patience => self.wait_and_see(world, me, far, turned, input),
            Ace::Volans => self.hold_court(world, me, target, if turned { STEPS_DOWN } else { COURT }, input),
            Ace::Penitent => self.keep_faith(world, me, far, input),
            Ace::Verdict => self.pass_sentence(world, me, turned, input),
            Ace::Vigil => self.stand_watch(world, me, target, turned, input),
            Ace::Cinder => self.burn_down(world, me, far, turned, input),
            Ace::Marshal => self.give_orders(world, me, far, turned, input),
        }
        self.mind.burning = world.mechs[me].burn_ticks > 0;
    }

    /// Whether they are getting over something, or at something that nothing else goes with.
    pub(crate) fn is_busy(&self) -> bool {
        self.mind.spent > 0
    }

    /// An ace lets everybody see who has come before it starts, and one whose charge has gone past is busy stopping.
    pub(crate) fn holds_fire(&self, world: &World, me: usize) -> bool {
        self.is_busy() || self.mind.holds || world.rival(me).is_some_and(|rival| rival.arrives > 0)
    }

    /// What there is to do for somebody who is still on the way in, or being looked at.
    fn make_an_entrance(&mut self, ace: Ace, world: &World, me: usize, input: &mut Input) {
        self.mind.spent = 2;
        let mech = &world.mechs[me];
        (input.move_right, input.move_forward) = (0, 0);
        input.buttons = Buttons::default();
        self.stand_firm();
        let there = world.comes_in(me).is_some_and(|left| left <= 0);
        match ace {
            // On foot, and straight there.
            Ace::Patience if mech.grounded && !there && world.still_to_walk(me) > 3 => input.move_forward = 58,
            // Not on the ground if it can be helped.
            Ace::Merrin if !world.arrives(me) && mech.velocity.y < 0 && world.tick % 24 > 2 => {
                input.buttons = input.buttons.with(Buttons::JUMP);
            }
            // Its first order is that everybody look.
            Ace::Marshal => {}
            // Up goes the collar, for everybody to see.
            Ace::Verdict if mech.grounded && world.comes_in(me).is_some_and(|left| left < -10 && left > -100) => {
                input.buttons = input.buttons.with(Slot::LeftHand.button());
            }
            // It is shut until somebody comes, and then it opens.
            Ace::Vigil if world.comes_in(me).is_some_and(|left| left > -28) => {
                input.buttons = input.buttons.with(Slot::LeftHand.button());
            }
            _ => {}
        }
    }

    /// Marrow. The tell is the brace before the afterburner, and the way out is to the side. After that there is a
    /// moment with nothing to fear. From half of the armor on the charges come in twos, and that moment is longer.
    fn charge(&mut self, world: &World, me: usize, far: Fp, turned: bool, input: &mut Input) {
        /// Ticks to get over a charge, over the first of two, and over both.
        const STOPS: u16 = 105;
        const TURNS_ROUND: u16 = 16;
        const STOPS_LONG: u16 = 140;
        let mech = &world.mechs[me];
        let whole = world.tuning_of(me).energy_max;
        if self.mind.burning && mech.burn_ticks == 0 {
            self.mind.blows += 1;
            self.mind.spent = match turned {
                false => STOPS,
                true if self.mind.blows.is_multiple_of(2) => STOPS_LONG,
                true => TURNS_ROUND,
            };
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
    fn keep_away(&mut self, world: &World, me: usize, target: &Unit, far: Fp, turned: bool, input: &mut Input) {
        const TOO_CLOSE: Fp = fp_int(230);
        if turned {
            // They have had enough of that.
            return;
        }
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

    /// Hush. They come from where nobody looks, and all of it at once. After that there is nothing in their guns, and
    /// their back is turned.
    fn lie_in_wait(&mut self, world: &World, me: usize, target: &Unit, turned: bool, input: &mut Input) {
        /// Ticks that an attack goes on at most, and that they stay away after it at least.
        const STRIKES: u16 = 170;
        const AWAY: u16 = 240;
        /// The first of these in a hunt, where whoever came to a lamp may be past it already and has to be found.
        const SEEKS: u16 = 340;
        /// The same once they have no more time to lose.
        const AWAY_LESS: u16 = 130;
        /// Ticks from one look round for a better place to the next.
        const LOOKS: u32 = 12;
        let mech = &world.mechs[me];
        let whole = world.tuning_of(me).energy_max;
        if world.lies_low(me) {
            // In a hunt they wait for somebody to walk up to the light.
            (self.mind.strikes, self.mind.rest) = (0, self.mind.rest.max(2));
            // Somewhere near this one, and not the last.
            if self.mind.cover.is_none() || world.lamp().is_some_and(|(_, since)| since < 2) {
                self.mind.cover = Some(mech.position.flat());
            }
        }
        // A lamp goes out with them if it is ready, but they don't wait for it.
        let mut guns = Slot::MOUNTS
            .into_iter()
            .filter(|slot| mech.loadout.weapon(*slot) != Weapon::Lure && !mech.has_lost(*slot))
            .map(|slot| mech.weapons[slot.mount()]);
        if self.mind.strikes > 0 {
            self.mind.strikes -= 1;
            // Once most of it is on its way there is no reason to stay, unless somebody is on the hook.
            let spent = guns.filter(|mount| mount.wait > 0 && mount.windup == 0 && mount.left == 0).count();
            if self.mind.strikes == 0 || (spent > 1 && mech.beam.is_none() && mech.line.is_none()) {
                (self.mind.strikes, self.mind.rest) = (0, if turned { AWAY_LESS + self.roll(60) } else { AWAY + self.roll(120) });
                self.mind.cover = None;
                self.burst(&world.tuning, (0, -127), 30, input);
            } else if world.hides_from_everybody(me) {
                self.step_out(world, me, target, input);
            }
            return;
        }
        let loaded = guns.all(|mount| mount.wait == 0);
        let arrived = world.rival(me).is_none_or(|rival| rival.arrives == 0);
        if arrived && self.mind.rest == 0 && loaded && mech.energy > whole / 2 {
            self.mind.strikes = STRIKES;
            if world.hides_from_everybody(me) {
                self.mind.strikes = SEEKS;
                self.step_out(world, me, target, input);
            }
            return;
        }
        self.mind.spent = 2;
        let seen = |at: Vec2Fp| world.in_sight(target.middle(), Vec3Fp::up(fp_int(10)).with_flat(at));
        if world.tick.is_multiple_of(LOOKS) && self.mind.cover.is_none_or(seen) {
            self.mind.cover = self.find_cover(world, mech, target);
        }
        input.buttons = input.buttons.without(Buttons::AFTERBURNER);
        let way = self.mind.cover.map_or(Vec2Fp::ZERO, |cover| cover - mech.position.flat());
        let there = way.length() < 8;
        go(input, if there { Vec2Fp::ZERO } else { way.normalized() });
        if there || !arrived {
            self.settle();
        } else if self.has_sight() && mech.quick_cooldown == 0 && self.mind.dashes == 0 && mech.energy > whole / 3 {
            self.burst(&world.tuning, (input.move_right, input.move_forward), 40, input);
            self.mind.dashes = 80;
        }
        if !self.climbs_over(&world.tuning) {
            input.buttons = input.buttons.without(Buttons::JUMP);
        }
    }

    /// Out from behind whatever they waited behind, on foot and by the shortest way, and not over the top of it. There they
    /// stand and shoot.
    fn step_out(&mut self, world: &World, me: usize, target: &Unit, input: &mut Input) {
        const ASIDE: Fp = fp_int(7);
        let at = world.mechs[me].position.flat();
        let seen = |to: Vec2Fp| {
            let way = (target.position.flat() - to).normalized();
            let side = Vec2Fp::new(-way.z, way.x).scaled(ASIDE);
            [to, to + side, to - side].into_iter().all(|to| world.in_sight(target.middle(), Vec3Fp::up(fp_int(10)).with_flat(to)))
        };
        if self.mind.cover.is_none_or(|to| !seen(to)) {
            let turns = |far: i32| (0..16_u16).map(move |turn| at + forward(turn * 0x1000).scaled(fp_int(far)));
            let free = |to: &Vec2Fp| {
                let stands = |solid: &Solid| solid.max.y > 4 && solid.min.y < 18 && solid.under(*to, fp_int(6));
                world.arena.ground_at(*to) == 0 && !world.solids().any(stands) && seen(*to)
            };
            self.mind.cover = [0, 20, 30, 42, 56, 72, 90].into_iter().flat_map(turns).find(free);
        }
        let Some(to) = self.mind.cover else { return };
        let way = to - at;
        go(input, if way.length() < 6 { Vec2Fp::ZERO } else { way.normalized() });
        self.stand_firm();
        for button in [Buttons::JUMP, Buttons::AFTERBURNER, Buttons::QUICK_BOOST] {
            input.buttons = input.buttons.without(button);
        }
    }

    /// The best of a few places about the target: behind something, or at least behind its back, and not far to go.
    fn find_cover(&mut self, world: &World, mech: &Mech, target: &Unit) -> Option<Vec2Fp> {
        let looks = world.mechs.iter().find(|other| other.position == target.position).map(|other| forward(other.aim_yaw));
        let edge = world.arena.half - fp_int(60);
        // Or about the lamp that they hung up.
        let lamp = world.lamp().map(|(at, _)| at.flat());
        let about = lamp.unwrap_or(target.position.flat());
        let mut best = None;
        for look in 0..24 {
            // About as many close to where it is as anywhere.
            let near = look % 2 == 0;
            let away = match lamp {
                Some(_) => 80 + self.roll(90),
                None if near => 15 + self.roll(110),
                None => 110 + self.roll(230),
            };
            let from = if near && lamp.is_none() { mech.position.flat() } else { about };
            let at = from + forward(self.roll(u16::MAX)).scaled(fp_int(i32::from(away)));
            let out = at - target.position.flat();
            if out.length() < 90 {
                continue;
            }
            let inside = at.x.abs() < edge && at.z.abs() < edge && !world.solids().any(|solid| solid.under(at, fp_int(6)));
            if !inside {
                continue;
            }
            let seen = world.in_sight(target.middle(), Vec3Fp::up(fp_int(10)).with_flat(at));
            let in_view = looks.is_some_and(|looks| looks.dot(out) > 0);
            let mut cost = (at - mech.position.flat()).length() * 2;
            cost += if seen { fp_int(500) } else { Fp::ZERO } + if in_view { fp_int(150) } else { Fp::ZERO };
            if best.is_none_or(|(least, _)| cost < least) {
                best = Some((cost, at));
            }
        }
        best.map(|(_, at)| at)
    }

    /// Anneke. Whatever comes is known, since it is what one did oneself, and so is when. Whoever does nothing gets
    /// the first shot after all.
    ///
    /// From half of the armor on every shot of yours comes back twice, once sooner and once as late as ever.
    fn do_the_same(&mut self, world: &World, me: usize, foe: usize, far: Fp, turned: bool, input: &mut Input) {
        /// Ticks of nothing before they lose patience.
        const BORED: u16 = 300;
        const SHOOTS: [Buttons; 5] = [Buttons::RIGHT_HAND, Buttons::SHOULDERS, Buttons::LEFT_HAND, Buttons::GATES, Buttons::CORE];
        const MOVES: [Buttons; 3] = [Buttons::JUMP, Buttons::QUICK_BOOST, Buttons::AFTERBURNER];
        let Some(other) = world.mechs.get(foe) else { return };
        let ahead = forward(other.aim_yaw);
        let top = world.tuning_of(foe).boost_speed.max(Fp::ONE);
        let part = |way: Fp| mul((way / top).clamp(-Fp::ONE, Fp::ONE), fp_int(127)).to_num::<i8>();
        let flat = other.velocity.flat();
        self.mind.seen.push_back(Done {
            buttons: other.held,
            right: part(flat.dot(Vec2Fp::new(-ahead.z, ahead.x))),
            forward: part(flat.dot(ahead)),
        });
        let shoots = |done: &Done| SHOOTS.iter().any(|button| done.buttons.has(*button));
        let arrived = world.rival(me).is_none_or(|rival| rival.arrives == 0);
        if !arrived || self.mind.seen.back().is_some_and(shoots) {
            self.mind.rest = BORED;
        }
        let late = match world.level(me) {
            Level::Easy => 50,
            Level::Normal => 36,
            Level::Hard => 26,
        };
        while self.mind.seen.len() > late {
            self.mind.seen.pop_front();
        }
        // On their own from here on, or until there is something to go by.
        if self.mind.rest == 0 || self.mind.seen.len() < late {
            return;
        }
        // Not a shot or a step of their own meanwhile.
        self.mind.spent = 2;
        self.let_go();
        let done = self.mind.seen[0];
        let mech = &world.mechs[me];
        // A sword that doesn't reach is no answer.
        let sword = mech.loadout.weapon(Slot::RightHand) == Weapon::Crescent;
        if far < if sword { 220 } else { 520 } {
            (input.move_right, input.move_forward) = (done.right, done.forward);
            for button in MOVES {
                input.buttons = input.buttons.without(button);
                if done.buttons.has(button) {
                    input.buttons = input.buttons.with(button);
                }
            }
        }
        if arrived && mech.locked && world.in_sight(mech.middle(), other.middle()) {
            let sooner = self.mind.seen[late / 2];
            let again = |button: &Buttons| done.buttons.has(*button) || turned && sooner.buttons.has(*button);
            for button in SHOOTS.into_iter().filter(again) {
                input.buttons = input.buttons.with(button);
            }
            // One shot of yours, and every cut they have.
            if sword && mech.carving(&world.rig(me)).is_some() {
                input.buttons = input.buttons.with(Slot::RightHand.button());
            }
        }
    }

    /// Merrin. Out of reach and raining fire, for as long as the tank lasts. Then they have to come down, and stand
    /// there until it is full.
    fn stay_up(&mut self, world: &World, me: usize, target: &Unit, turned: bool, input: &mut Input) {
        const LOW: Fp = fp_int(75);
        /// How low they stoop from half of the armor on, within reach of anybody, for so many ticks out of so many.
        const STOOPS: Fp = fp_int(26);
        const STAYS_LOW: u32 = 210;
        const TIMES: u32 = 420;
        let mech = &world.mechs[me];
        let whole = world.tuning_of(me).energy_max;
        if mech.energy < whole / 8 {
            self.mind.dry = true;
        } else if mech.energy > mul(whole, Fp::lit("0.8")) {
            self.mind.dry = false;
        }
        input.buttons = input.buttons.without(Buttons::JUMP);
        if self.mind.dry {
            // What little there is goes into getting out of the way.
            self.mind.spent = 2;
            self.let_go();
            (input.move_right, input.move_forward) = (input.move_right / 3, 0);
            input.buttons = input.buttons.without(Buttons::AFTERBURNER);
            return;
        }
        // They touch the ground once, so that everybody has seen them.
        if world.rival(me).is_some_and(|rival| rival.arrives > 0) {
            return;
        }
        let up = mech.position.y - target.position.y.max(Fp::ZERO);
        let low = if turned && world.tick % TIMES < STAYS_LOW { STOOPS } else { LOW };
        // A jump takes a new press.
        if up < low && !(mech.grounded && world.tick.is_multiple_of(12)) {
            input.buttons = input.buttons.with(Buttons::JUMP);
        }
    }

    /// Old Patience. Nothing happens until somebody shoots at them, and then it comes back. Not from behind, and not
    /// while the shield is loading. From half of the armor on they have waited long enough, and shoot first.
    fn wait_and_see(&mut self, world: &World, me: usize, far: Fp, turned: bool, input: &mut Input) {
        /// Ticks that an answer goes on for.
        const ANSWERS: u16 = 150;
        /// Nobody is let this close.
        const TOO_CLOSE: Fp = fp_int(70);
        let mech = &world.mechs[me];
        self.mind.strikes = self.mind.strikes.saturating_sub(1);
        if turned || threatened(world, me) || mech.armor < self.mind.armor || far < TOO_CLOSE {
            self.mind.strikes = ANSWERS;
        }
        self.mind.armor = mech.armor;
        if self.mind.strikes == 0 {
            self.mind.spent = 2;
        }
        // A coil is wound before anybody asks for it, for all to see, and then waits for the first shot like its pilot.
        let ready = mech.loadout.weapon(Slot::RightHand) == Weapon::Coil && mech.weapons[Slot::RightHand.mount()].wait == 0;
        if ready && (self.mind.strikes == 0 || !mech.winds()) && world.rival(me).is_none_or(|rival| rival.arrives == 0) {
            input.buttons = input.buttons.with(Slot::RightHand.button());
        }
        // At a walk, and straight there.
        if self.climbs_over(&world.tuning) || self.has_lost_sight() {
            input.move_right /= 2;
        } else {
            input.move_right = 0;
            input.buttons = input.buttons.without(Buttons::JUMP);
        }
        input.move_forward = match far > TOO_CLOSE {
            true if turned => 105,
            true => 75,
            false => 0,
        };
        input.buttons = input.buttons.without(Buttons::AFTERBURNER);
    }

    /// Volans. It walks to a place between the other one and the middle of the arena, and so whoever backs away ends
    /// up with their back to the edge. The tell is the spines opening. From then until the needles have struck it
    /// stands there like a statue and gets out of nothing's way, and that is the time to hurt it.
    ///
    /// `near` is how far off it likes to have whoever it is.
    fn hold_court(&mut self, world: &World, me: usize, target: &Unit, near: Fp, input: &mut Input) {
        /// It counts as there when it is this near.
        const THERE: Fp = fp_int(14);
        let mech = &world.mechs[me];
        let opens = mech.bristling(&world.rig(me)).is_some_and(|bristling| bristling.all);
        let out = || {
            let mut own = world.projectiles.iter().filter(|shot| usize::from(shot.owner) == me);
            own.any(|shot| {
                shot.mount == Slot::RightHand.mount() as u8
                    && matches!(world.quill(shot), Some(Quill::Opens(_) | Quill::Hangs(_)))
            })
        };
        if opens || out() {
            (input.move_right, input.move_forward) = (0, 0);
            input.buttons = input.buttons.without(Buttons::AFTERBURNER).without(Buttons::JUMP);
            self.stand_firm();
            return;
        }
        // Up and over what is in the way, like anybody, and after whoever has got far away.
        if self.climbs_over(&world.tuning) || self.has_lost_sight() || mech.charging || mech.burn_ticks > 0 {
            return;
        }
        let from = target.position.flat();
        let inward = Vec2Fp::ZERO - from;
        // In the middle of everything any side is as good as another, so it stays on its own.
        let inward = if inward.length() > 60 { inward } else { mech.position.flat() - from };
        let way = from + inward.normalized().scaled(near) - mech.position.flat();
        go(input, if way.length() < THERE { Vec2Fp::ZERO } else { way.normalized() });
        input.buttons = input.buttons.without(Buttons::JUMP);
    }

    /// Verdict. It walks up and down a long way off, in the open, and thinks. Then it stops: the collar goes up, a line is drawn,
    /// and one shot goes down it, through whatever is in between. After that it stands there with an empty chamber for a
    /// moment. Every hit it takes makes up its mind sooner. From half of its armor on both rounds are for the same stance.
    fn pass_sentence(&mut self, world: &World, me: usize, turned: bool, input: &mut Input) {
        /// Ticks that it stands there after a shot, and after the last in the chamber.
        const STANDS: u16 = 40;
        const LOADS: u16 = 85;
        /// Armor that a hit has to take to spare it a tick of that.
        const A_TICK: i32 = 6;
        /// Ticks that a stance goes on at most.
        const GIVES_UP: u16 = 240;
        const BRACES: Buttons = Buttons::LEFT_HAND;
        const FIRES: Buttons = Buttons::RIGHT_HAND;
        // Ticks that it walks for between two shots.
        let thinks = match world.level(me) {
            Level::Easy => 180,
            Level::Normal => 125,
            Level::Hard => 105,
        };
        let mech = &world.mechs[me];
        let gun = &mech.weapons[Slot::RightHand.mount()];
        let lost = (self.mind.armor - mech.armor).max(Fp::ZERO) / A_TICK;
        self.mind.armor = mech.armor;
        self.mind.rest = self.mind.rest.saturating_sub(lost.to_num::<u16>());
        // With anything else in its hands it only walks like itself.
        let own = mech.loadout.weapon(Slot::RightHand) == Weapon::Rail && mech.loadout.weapon(Slot::LeftHand) == Weapon::Brace;
        let charged = mech.beam.is_some();
        let fired = self.mind.raised && !charged && gun.wait > LET_GO;
        self.mind.raised = charged;
        if fired {
            let empty = gun.left == 0;
            if empty || !turned {
                self.mind.strikes = 0;
                (self.mind.spent, self.mind.rest) = (if empty { LOADS } else { STANDS }, thinks);
            }
        }
        if self.mind.spent > 0 {
            (input.move_right, input.move_forward) = (0, 0);
            input.buttons = Buttons::default();
            self.stand_firm();
            return;
        }
        // None of its shots are anybody's but its own.
        let aims = self.mind.strikes > 0;
        if own && (aims || self.mind.rest == 0 && gun.wait < 20 && mech.locked && mech.grounded && mech.stagger_ticks == 0) {
            self.mind.strikes = if aims { self.mind.strikes - 1 } else { GIVES_UP };
            if mech.stagger_ticks > 0 {
                // That is one way to have it reconsider.
                (self.mind.strikes, self.mind.rest) = (0, thinks / 2);
            }
            (input.move_right, input.move_forward) = (0, 0);
            input.buttons = Buttons::default().with(BRACES);
            if mech.steadied(&world.rig(me)) == 1 && gun.wait == 0 && self.mind.strikes > 0 {
                input.buttons = input.buttons.with(FIRES);
            }
            self.stand_firm();
            self.mind.holds = true;
            return;
        }
        self.mind.holds = own;
        input.buttons = input.buttons.without(Buttons::AFTERBURNER);
        if self.climbs_over(&world.tuning) || self.has_lost_sight() {
            return;
        }
        // At a walk.
        (input.move_right, input.move_forward) = (input.move_right / 5 * 3, input.move_forward / 5 * 3);
        input.buttons = input.buttons.without(Buttons::JUMP);
    }

    /// Vigil. It walks at whoever it is behind its shield, and turns no faster than a gate does. Whoever gets round it is safe
    /// from the gun and has its flank before them. From the front the only time to hurt it is when the seam opens: that takes as
    /// long as the gun glows, and a moment more. Once half of its armor is gone it opens more often, and comes on faster.
    fn stand_watch(&mut self, world: &World, me: usize, target: &Unit, turned: bool, input: &mut Input) {
        /// The least cosine of how far beside its gun somebody is that it fires at, and the most at which it uses its mortars.
        const AHEAD: Fp = Fp::lit("0.97");
        const BESIDE: Fp = Fp::lit("0.85");
        /// It doesn't have to be nearer than this.
        const NEAR: Fp = fp_int(34);
        const SHIELD: Buttons = Buttons::LEFT_HAND;
        const GUN: Buttons = Buttons::RIGHT_HAND;
        let mech = &world.mechs[me];
        let own = mech.loadout.weapon(Slot::RightHand) == Weapon::Shell && mech.loadout.weapon(Slot::LeftHand) == Weapon::Guard;
        let gun = &mech.weapons[Slot::RightHand.mount()];
        // Ticks from one shot to the next, once it could.
        let thinks = match world.level(me) {
            Level::Easy => 150,
            Level::Normal => 60,
            Level::Hard => 35,
        };
        let raised = gun.windup > 0;
        if self.mind.raised && !raised {
            self.mind.rest = if turned { thinks / 3 } else { thinks };
        }
        self.mind.raised = raised;
        let gap = (target.position - mech.position).flat();
        let far = gap.length();
        let straight = forward(self.aim().0).dot(gap.normalized());
        self.mind.holds = own;
        input.buttons = input.buttons.without(Buttons::AFTERBURNER);
        if own {
            input.buttons = input.buttons.with(SHIELD);
            let arrived = world.rival(me).is_none_or(|rival| rival.arrives == 0);
            let ready = arrived && mech.locked && mech.stagger_ticks == 0 && self.has_sight();
            if ready && straight > AHEAD && gun.wait == 0 && self.mind.rest == 0 {
                input.buttons = input.buttons.with(GUN);
            }
            // The bells are for whoever goes round it, or keeps away.
            if ready && !raised && (straight < BESIDE || far > 190) {
                input.buttons = input.buttons.with(Slot::Shoulders.button());
            }
        }
        if self.climbs_over(&world.tuning) || self.has_lost_sight() {
            return;
        }
        // Never back, and never aside.
        input.move_right = 0;
        input.move_forward = match far > NEAR {
            true if raised => 40,
            true if turned => 127,
            true => 95,
            false => 0,
        };
        input.buttons = input.buttons.without(Buttons::JUMP);
        self.stand_firm();
    }

    /// Marshal. Up go the standards, and two files of shells come down on both sides of whoever it is, from its own feet on.
    /// It comes down the lane between them behind the first of those. Then everything in it is at rest for a moment, and
    /// that is the time to hurt it. Whoever comes to it meets the lance as well.
    fn give_orders(&mut self, world: &World, me: usize, far: Fp, turned: bool, input: &mut Input) {
        /// As far as it goes in to strike, and as near as it stays otherwise.
        const NEAR: Fp = fp_int(78);
        const STAYS: Fp = fp_int(96);
        let mech = &world.mechs[me];
        let own =
            mech.loadout.weapon(Slot::RightHand) == Weapon::Greatsword && mech.loadout.weapon(Slot::Shoulders) == Weapon::Mortar;
        if !own {
            return;
        }
        // Blows until it stands at rest, and how long.
        let rests = match world.level(me) {
            Level::Easy => 125,
            Level::Normal => 80,
            Level::Hard => 45,
        };
        let (blows, rests) = if turned { (4, rests * 4 / 5) } else { (3, rests) };
        self.mind.holds = true;
        let raised = world.reaping(me).is_some_and(|reaping| !matches!(reaping.stage, Stage::Rests(_)));
        if self.mind.raised && !raised {
            self.mind.blows += 1;
        }
        self.mind.raised = raised;
        if self.mind.blows >= blows {
            (self.mind.spent, self.mind.blows) = (rests, 0);
        }
        let arrived = world.rival(me).is_none_or(|rival| rival.arrives == 0);
        if self.mind.spent > 0 || !arrived {
            (input.move_right, input.move_forward) = (0, 0);
            input.buttons = Buttons::default();
            self.stand_firm();
            return;
        }
        if self.has_lost_sight() || mech.charging || mech.burn_ticks > 0 || mech.stagger_ticks > 0 {
            return;
        }
        let lance = mech.weapons[Slot::RightHand.mount()].wait == 0 && !raised;
        let standards = &mech.weapons[Slot::Shoulders.mount()];
        let ordered = world.marked.iter().filter(|mark| usize::from(mark.owner) == me).map(|mark| mark.ticks).min();
        // Between orders it thinks about the next one, the easier it is the longer.
        let thinks = match world.level(me) {
            Level::Easy => 100,
            Level::Normal => 25,
            Level::Hard => 0,
        };
        if let Some(soonest) = ordered {
            // It stands there with its arm up until they are on the way down.
            (input.move_right, input.move_forward) = (0, 0);
            input.buttons = input.buttons.without(Buttons::JUMP).without(Buttons::AFTERBURNER);
            // It raises the lance this long before the first of them lands. On hard there is less room to get out of its way then.
            let levels = if world.level(me) == Level::Hard { 84 } else { 58 };
            if lance && self.mind.rest == 0 && soonest < levels && far < 290 {
                input.buttons = input.buttons.with(Buttons::LEFT_HAND);
                self.mind.rest = thinks + self.roll(20);
            }
            self.stand_firm();
            return;
        }
        if self.climbs_over(&world.tuning) {
            return;
        }
        input.buttons = input.buttons.without(Buttons::JUMP);
        if lance && self.mind.rest == 0 && far < NEAR {
            input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
            self.mind.rest = thinks;
        } else if standards.wait == 0
            && standards.windup == 0
            && self.mind.rest == 0
            && !raised
            && mech.locked
            && mech.grounded
            && far < 280
        {
            input.buttons = input.buttons.with(Slot::Shoulders.button());
        }
        // It keeps its distance, and nobody sees it hurry.
        input.move_forward = if far > STAYS {
            127
        } else if far < NEAR {
            60
        } else {
            0
        };
        input.move_right = if far > STAYS { 0 } else { input.move_right.signum() * 70 };
    }

    /// Cinder. It runs at whoever it is and strikes, and strikes again. After a few of those it has to stand and let the heat
    /// out, and that is the time to hurt it. Only that what hurts it also makes it faster.
    fn burn_down(&mut self, world: &World, me: usize, far: Fp, turned: bool, input: &mut Input) {
        let mech = &world.mechs[me];
        // Blows in a row, and ticks that it stands there after them.
        let (blows, cools) = if turned { (4, 105) } else { (3, 120) };
        let raised = world.reaping(me).is_some_and(|reaping| !matches!(reaping.stage, Stage::Rests(_)));
        if self.mind.raised && !raised {
            self.mind.blows += 1;
        }
        self.mind.raised = raised;
        if self.mind.blows >= blows {
            (self.mind.spent, self.mind.blows) = (cools, 0);
        }
        if self.mind.spent > 0 {
            (input.move_right, input.move_forward) = (0, 0);
            input.buttons = Buttons::default();
            self.stand_firm();
            return;
        }
        if self.climbs_over(&world.tuning) || self.has_lost_sight() || mech.charging || mech.burn_ticks > 0 {
            return;
        }
        // In a slight curve, now this way and now that.
        input.move_forward = if far < 14 { 0 } else { 127 };
        input.move_right = if far < 90 { 0 } else { input.move_right / 3 };
        input.buttons = input.buttons.without(Buttons::JUMP);
        let whole = world.tuning_of(me).energy_max;
        let rested = self.mind.rest == 0 && mech.quick_cooldown == 0 && mech.energy > mul(whole, Fp::lit("0.35"));
        if !raised && rested && far > 120 && far < 340 {
            self.burst(&world.tuning, (0, 127), 40, input);
            self.mind.rest = if turned { 45 } else { 80 } + self.roll(40);
        }
    }

    /// Penitent. It never gets out of anything's way. Sealed, it walks straight at whoever it is. Once it has drawn it
    /// comes at them three times, one blow after another, and then it stands there with the point of the sword on the
    /// ground, and that is the time to hurt it.
    fn keep_faith(&mut self, world: &World, me: usize, far: Fp, input: &mut Input) {
        /// Blows in a row, and ticks that it takes to get over them.
        const BLOWS: u16 = 3;
        const STANDS: u16 = 135;
        let mech = &world.mechs[me];
        let vow = world.vow(me);
        let raised = world.reaping(me).is_some_and(|reaping| !matches!(reaping.stage, Stage::Rests(_)));
        if self.mind.raised && !raised {
            self.mind.blows += 1;
        }
        self.mind.raised = raised;
        if matches!(vow, Some(Vow::Breaks(_))) {
            (self.mind.spent, self.mind.blows) = (2, 0);
        } else if vow == Some(Vow::Broken) && self.mind.blows >= BLOWS {
            (self.mind.spent, self.mind.blows) = (STANDS, 0);
        }
        if self.mind.spent > 0 {
            (input.move_right, input.move_forward) = (0, 0);
            input.buttons = Buttons::default();
            self.stand_firm();
            return;
        }
        // It comes straight down with its arms folded, and walks from there.
        if world.rival(me).is_some_and(|rival| rival.arrives > 0) {
            (input.move_right, input.move_forward) = (0, 95);
            input.buttons = Buttons::default();
            self.stand_firm();
            return;
        }
        if self.climbs_over(&world.tuning) || self.has_lost_sight() || mech.charging || mech.burn_ticks > 0 {
            return;
        }
        // At a walk with its arms folded, and as fast as it can with the sword in its hands.
        let drawn = vow == Some(Vow::Broken);
        input.move_right = 0;
        input.move_forward = if far < 16 {
            0
        } else if drawn {
            127
        } else {
            95
        };
        input.buttons = input.buttons.without(Buttons::JUMP);
        // Whoever keeps away has it upon them in one dash, more often once it has drawn.
        let whole = world.tuning_of(me).energy_max;
        let rested = self.mind.rest == 0 && mech.quick_cooldown == 0 && mech.energy > mul(whole, Fp::lit("0.35"));
        if !raised && rested && far > 105 && far < 330 {
            self.burst(&world.tuning, (0, 127), 45, input);
            self.mind.rest = if drawn { 50 } else { 110 } + self.roll(40);
        }
    }
}

/// How far off Volans likes to have whoever it is.
const COURT: Fp = fp_int(130);
/// And once half of its armor is gone and it comes down to them.
const STEPS_DOWN: Fp = fp_int(85);

/// How far off Verdict stands.
const BENCH: Fp = fp_int(230);

/// Moves that way, wherever it looks.
pub(crate) fn go(input: &mut Input, way: Vec2Fp) {
    let ahead = forward(input.yaw);
    let part = |way: Fp| mul(way, fp_int(127)).to_num::<i8>();
    input.move_forward = part(way.dot(ahead));
    input.move_right = part(way.dot(Vec2Fp::new(-ahead.z, ahead.x)));
}
