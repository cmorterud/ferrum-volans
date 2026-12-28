//! Quick strikes, heavy ones and guards: which beats which, and whether anybody gets by with only clicking.
#![allow(clippy::float_arithmetic)]

use mech_sim::math::yaw_of;
use mech_sim::{Arena, Bot, Buttons, Event, EventKind, Fp, Input, Level, Mech, Strikes, Tuning, Vec3Fp, Weapon, World};
use std::collections::VecDeque;

/// The game's numbers with heavy strikes on, but for those named in `SET`, as in `SET="heavy_bare=0.5 heavy_windup=0.9"`.
fn tuning() -> Tuning {
    let mut tuning = Tuning { heavy_on: Fp::ONE, ..Tuning::default() };
    for pair in std::env::var("SET").unwrap_or_default().split_whitespace() {
        let (name, value) = pair.split_once('=').expect("name=value");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// Two mechs `apart` metres from each other, face to face, with blades that burn and never go out.
fn fence(apart: i32) -> World {
    let tuning = Tuning { blade_endless: Fp::ONE, ..tuning() };
    let mut world = World::new(Arena::flat(4_000), tuning, 2);
    world.mechs[0] = Mech::new(Vec3Fp::ints(0, 0, apart / 2), 0, &world.tuning);
    world.mechs[1] = Mech::new(Vec3Fp::ints(0, 0, -apart / 2), 0x8000, &world.tuning);
    run(&mut world, 50, |tick| [Buttons::BLADE; 2].map(|button| if tick == 0 { button } else { Buttons::default() }));
    assert!(world.mechs.iter().all(|mech| mech.blade.lit()));
    world
}

/// Both stand and look at each other, and press these.
fn run(world: &mut World, ticks: u32, presses: impl Fn(u32) -> [Buttons; 2]) -> Vec<Event> {
    let mut all = Vec::new();
    for tick in 0..ticks {
        let [mine, theirs] = presses(tick);
        world.step(&[
            Input { buttons: mine, move_right: if mine.has(Buttons::QUICK_BOOST) { 127 } else { 0 }, ..Input::default() },
            Input { buttons: theirs, yaw: 0x8000, ..Input::default() },
        ]);
        all.extend(world.events.iter().copied());
    }
    all
}

const QUICK: Buttons = Buttons::RIGHT_HAND;
const NOTHING: Buttons = Buttons(0);

/// Held for so many ticks.
fn held(button: Buttons, ticks: std::ops::Range<u32>) -> impl Fn(u32) -> Buttons {
    move |tick| if ticks.contains(&tick) { button } else { NOTHING }
}

/// How often each was cut, and how many guards caught something and broke.
fn count(events: &[Event]) -> ([usize; 2], usize, usize) {
    let cuts = |mech: usize| {
        events
            .iter()
            .filter(|event| event.mech == mech && matches!(event.kind, EventKind::Hit { weapon: Weapon::Blade, .. }))
            .count()
    };
    let of = |is: fn(&EventKind) -> bool| events.iter().filter(|event| is(&event.kind)).count();
    let caught = of(|kind| matches!(kind, EventKind::Blocked { .. }));
    ([cuts(0), cuts(1)], caught, of(|kind| matches!(kind, EventKind::GuardBroken { .. })))
}

#[test]
fn a_quick_strike_that_is_caught_opens_whoever_struck() {
    for (strike, apart) in [(QUICK, 90), (Buttons::SHOULDERS, 24)] {
        let mut world = fence(apart);
        let heat = world.mechs[1].blade.heat;
        let press = held(strike, 0..3);
        let events = run(&mut world, 30, |tick| [press(tick), NOTHING]);
        assert_eq!(count(&events), ([0, 0], 1, 0), "{strike:?}");
        assert!(world.mechs[0].blade.is_bare() && !world.guards(0, 1) && world.guards(1, 0));
        assert_eq!(world.mechs[1].blade.heat, heat, "it wears nothing down");
        // The other one has time to see that, and strikes back.
        let press = held(QUICK, 4..7);
        let events = run(&mut world, 60, |tick| [NOTHING, press(tick)]);
        assert_eq!(count(&events).0, [1, 0], "{strike:?}");
        assert!(world.guards(0, 1), "one strike is all it is good for");
    }
    // It passes by itself too, and a dash works all the while.
    let mut world = fence(90);
    let press = held(QUICK, 0..3);
    run(&mut world, 30, |tick| [press(tick), NOTHING]);
    let dash = held(Buttons::QUICK_BOOST, 0..3);
    run(&mut world, 12, |tick| [dash(tick), NOTHING]);
    assert!(world.mechs[0].velocity.length() > 150);
    run(&mut world, 60, |_| [NOTHING; 2]);
    assert!(world.guards(0, 1));
}

#[test]
fn a_heavy_strike_breaks_a_guard_and_the_blade_comes_back() {
    let mut world = fence(90);
    let mut events = Vec::new();
    while breaks(&events) == 0 {
        assert!(world.tick < 200, "it never breaks");
        let press = if world.tick < 50 + 50 { QUICK } else { NOTHING };
        events.extend(run(&mut world, 1, |_| [press, NOTHING]));
    }
    assert_eq!(count(&events), ([0, 1], 1, 1));
    let first = world.tuning.armor_max - world.mechs[1].armor;
    assert!(first > 0 && world.mechs[1].blade.is_bare() && world.mechs[1].blade.lit());
    // There is time for a quick one after it.
    let press = held(QUICK, 14..17);
    let events = run(&mut world, 60, |tick| [press(tick), NOTHING]);
    assert_eq!(count(&events), ([0, 1], 0, 0));
    run(&mut world, 60, |_| [NOTHING; 2]);
    assert!(world.guards(1, 0));
}

#[test]
fn a_quick_strike_ends_one_that_is_gathered() {
    let mut world = fence(90);
    let (heavy, quick) = (held(QUICK, 0..100), held(QUICK, 24..27));
    let mut gathered = false;
    let events = run(&mut world, 60, |tick| [heavy(tick), quick(tick)]);
    gathered |= events.iter().any(|event| event.mech == 0 && event.kind == EventKind::Gathers);
    let struck = events.iter().filter(|event| event.mech == 0 && matches!(event.kind, EventKind::BladeSwung { .. })).count();
    assert!(gathered && struck == 0);
    assert_eq!(count(&events), ([1, 0], 0, 0));
}

#[test]
fn a_heavy_strike_on_its_way_goes_through_a_quick_one() {
    let mut world = fence(110);
    // Too late: it is in the air by then.
    let (heavy, quick) = (held(QUICK, 0..46), held(QUICK, 42..45));
    let events = run(&mut world, 80, |tick| [heavy(tick), quick(tick)]);
    assert_eq!((count(&events).0, count(&events).2), ([0, 1], 1));
}

#[test]
fn it_goes_when_it_is_let_go_but_no_sooner_than_it_is_ready_and_a_dash_calls_it_off() {
    let goes = |until: u32| {
        let mut world = fence(90);
        let press = held(QUICK, 0..until);
        let mut at = None;
        for tick in 0..240 {
            let events = run(&mut world, 1, |_| [press(tick), NOTHING]);
            let swings = events.iter().any(|event| matches!(event.kind, EventKind::BladeSwung { .. }));
            at = at.or(swings.then_some(tick));
        }
        at.unwrap()
    };
    assert_eq!(goes(4), 11, "a click is as quick as it ever was");
    let least = goes(20);
    assert!((45..62).contains(&least), "{least} ticks");
    assert_eq!(goes(35), least);
    assert!(goes(80) > 80 && goes(80) < 95, "it waits for whoever holds it");
    assert!(goes(240) < 130, "but not for ever: {}", goes(240));

    let mut world = fence(90);
    let (press, dash) = (held(QUICK, 0..30), held(Buttons::QUICK_BOOST, 30..32));
    let events = run(&mut world, 90, |tick| [press(tick).with(dash(tick)), NOTHING]);
    assert!(!events.iter().any(|event| matches!(event.kind, EventKind::BladeSwung { .. })));
    assert!(world.guards(0, 1));
}

#[test]
fn a_blade_that_is_put_away_does_not_finish_gathering() {
    let mut world = fence(90);
    world.tuning.blade_endless = Fp::ZERO;
    let press = held(QUICK, 0..80);
    let events = run(&mut world, 80, |tick| [press(tick).with(held(Buttons::BLADE, 25..27)(tick)), NOTHING]);
    assert!(events.iter().any(|event| event.kind == EventKind::Gathers));
    assert!(!events.iter().any(|event| matches!(event.kind, EventKind::BladeSwung { .. })));
    assert!(!world.mechs[0].blade.open());
}

#[test]
fn a_click_a_little_too_early_still_counts() {
    let strikes = |early: u32| {
        let mut world = fence(300);
        world.mechs[0].blade.wait = 30;
        let press = held(QUICK, 30 - early..33 - early);
        let events = run(&mut world, 60, |tick| [press(tick), NOTHING]);
        events.iter().any(|event| matches!(event.kind, EventKind::BladeSwung { .. }))
    };
    assert!(strikes(9) && !strikes(25));
}

#[test]
fn switched_off_nothing_is_heavy() {
    let mut world = fence(90);
    world.set_strikes(Strikes::Quick);
    let events = run(&mut world, 60, |_| [QUICK, NOTHING]);
    assert!(!events.iter().any(|event| event.kind == EventKind::Gathers));
    assert!(world.mechs[1].blade.heat > 0 && world.mechs[0].blade.weight == Default::default());
}

fn breaks(events: &[Event]) -> usize {
    count(events).2
}

/// What somebody at the controls does. None of them reacts to anything sooner than a person could.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Style {
    /// Runs in and clicks as fast as it can.
    Mashes,
    /// Strikes at openings and at whoever gathers a heavy strike, and otherwise picks one or the other.
    Mixes,
    /// The same, but never begins.
    Waits,
    /// Nothing but heavy strikes.
    Heaves,
}

/// What can be seen of the other one.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    bare: bool,
    gathers: bool,
    /// Has a quick strike under way.
    strikes: bool,
}

struct Hand {
    style: Style,
    dice: u32,
    yaw: u16,
    seen: VecDeque<Seen>,
    /// Ticks until it does something of its own accord, and for which it holds the button.
    rest: u32,
    holds: u32,
    strafe: i8,
    /// What it made of the heavy strike that it sees.
    answers: Option<u32>,
    /// How busy the other one has been with quick strikes of late.
    busy: u32,
    /// It has struck at the opening that it sees.
    used: bool,
}

/// Ticks from something happening to a person doing something about it.
const REACTS: usize = 17;

impl Hand {
    fn new(style: Style, seed: u32, yaw: u16) -> Self {
        let seen = VecDeque::from([Seen::default(); REACTS]);
        Self {
            style,
            dice: seed.wrapping_mul(2_654_435_761),
            yaw,
            seen,
            rest: 40,
            holds: 0,
            strafe: 1,
            answers: None,
            busy: 0,
            used: false,
        }
    }

    fn roll(&mut self, most: u32) -> u32 {
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.dice >> 16) % most
    }

    fn think(&mut self, world: &World, me: usize) -> Input {
        let (mech, other) = (&world.mechs[me], &world.mechs[1 - me]);
        let gap = (other.position - mech.position).flat();
        let far = gap.length();
        // A mouse follows at up to 240 degrees a second.
        let off = yaw_of(gap).wrapping_sub(self.yaw) as i16;
        self.yaw = self.yaw.wrapping_add(off.clamp(-728, 728) as u16);
        self.seen.push_back(Seen {
            bare: other.blade.is_bare(),
            gathers: other.blade.gathers(),
            strikes: other.blade.strike.is_some() && !other.blade.gathers(),
        });
        let seen = self.seen.pop_front().unwrap();
        if world.tick.is_multiple_of(50) {
            self.strafe = if self.roll(2) == 0 { 1 } else { -1 };
        }
        let mut input = Input { yaw: self.yaw, move_right: self.strafe * 80, ..Input::default() };
        let click = if world.tick % 8 < 4 { QUICK } else { NOTHING };
        if self.style == Style::Mashes {
            (input.move_forward, input.buttons) = (127, click);
            return input;
        }
        input.move_forward = if far > 105 {
            127
        } else if far < 70 {
            -127
        } else {
            0
        };
        let reaches = far < 115;
        if self.holds > 0 {
            self.holds -= 1;
            input.buttons = QUICK;
            return input;
        }
        let opening = seen.bare || self.answers == Some(0);
        self.used &= seen.bare || seen.gathers;
        if mech.blade.strike.is_some() {
            self.used |= opening;
            return input;
        }
        self.answers = if seen.gathers { self.answers } else { None };
        if seen.gathers {
            // Not everybody is as quick as that every time, or sees it at all.
            let when = self.answers.unwrap_or_else(|| if self.roll(100) < 80 { 1 + self.roll(14) } else { 9_999 });
            self.answers = Some(when.saturating_sub(1));
        }
        self.busy = if seen.strikes { (self.busy + 5).min(400) } else { self.busy.saturating_sub(1) };
        if (seen.bare || self.answers == Some(0)) && !self.used && reaches && self.style != Style::Heaves {
            input.buttons = click;
            return input;
        }
        self.rest = self.rest.saturating_sub(1);
        if self.rest > 0 || !reaches {
            return input;
        }
        self.rest = 25 + self.roll(60);
        let heavy = match self.style {
            Style::Heaves => true,
            Style::Waits => return input,
            // Whoever keeps clicking runs into its guard by themselves.
            Style::Mixes if self.busy > 100 => return input,
            _ => self.roll(100) < if self.busy == 0 { 90 } else { 50 },
        };
        self.holds = if heavy { 16 + self.roll(50) } else { 4 };
        input
    }
}

/// How two styles do against each other: who wins, how long it takes in seconds, and how many never end.
fn bout(styles: [Style; 2], fights: u32) -> ([u32; 2], u32, u32) {
    let one = |seed: u32| {
        let mut world = fence(140);
        let mut hands = [0, 1].map(|me| Hand::new(styles[me], seed * 2 + me as u32 + 1, world.mechs[me].aim_yaw));
        while world.tick < 60 * 240 {
            let inputs = [0, 1].map(|me| hands[me].think(&world, me));
            world.step(&inputs);
            if let Some(winner) = world.mechs.iter().position(|mech| mech.kills > 0) {
                return (Some(winner), world.tick / 60);
            }
        }
        (None, 240)
    };
    let all: Vec<_> = (0..fights).map(one).collect();
    let mut times: Vec<u32> = all.iter().map(|(_, time)| *time).collect();
    times.sort();
    let wins = [0, 1].map(|me| all.iter().filter(|(winner, _)| *winner == Some(me)).count() as u32);
    (wins, times[times.len() / 2], fights - wins[0] - wins[1])
}

#[test]
#[ignore = "prints who beats whom, to tune by"]
fn styles_table() {
    use Style::*;
    let pairs = [
        [Mixes, Mashes],
        [Waits, Mashes],
        [Mashes, Heaves],
        [Mixes, Heaves],
        [Mixes, Waits],
        [Waits, Heaves],
        [Mixes, Mixes],
        [Waits, Waits],
        [Mashes, Mashes],
    ];
    std::thread::scope(|scope| {
        let runs = pairs.map(|pair| scope.spawn(move || (pair, bout(pair, 100))));
        for run in runs {
            let (pair, (wins, seconds, endless)) = run.join().unwrap();
            println!("{:?} {} : {} {:?}   in {seconds} s, {endless} without an end", pair[0], wins[0], wins[1], pair[1]);
        }
    });
}

/// How often somebody with this style beats a bot of this level, blades only, and how long it takes.
fn against_a_bot(style: Style, level: Level, fights: u32) -> (u32, u32) {
    let one = |seed: u32| {
        let mut world = fence(140);
        world.set_level(1, level);
        let mut hand = Hand::new(style, seed + 1, 0);
        let mut bot = Bot::new(seed + 900, 0x8000).with_blade(100);
        while world.tick < 60 * 240 {
            let inputs = [hand.think(&world, 0), bot.think(&world, 1)];
            world.step(&inputs);
            if let Some(winner) = world.mechs.iter().position(|mech| mech.kills > 0) {
                return (winner == 0, world.tick / 60);
            }
        }
        (false, 240)
    };
    let all: Vec<_> = (0..fights).map(one).collect();
    let mut times: Vec<u32> = all.iter().map(|(_, time)| *time).collect();
    times.sort();
    (all.iter().filter(|(won, _)| *won).count() as u32, times[times.len() / 2])
}

#[test]
#[ignore = "prints how each style does against each bot, to tune by"]
fn bots_table() {
    std::thread::scope(|scope| {
        let runs: Vec<_> = Level::ALL
            .into_iter()
            .flat_map(|level| [Style::Mashes, Style::Mixes, Style::Waits, Style::Heaves].map(|style| (level, style)))
            .map(|(level, style)| scope.spawn(move || (level, style, against_a_bot(style, level, 100))))
            .collect();
        for run in runs {
            let (level, style, (won, seconds)) = run.join().unwrap();
            println!("{style:?} against {level:?}: won {won} of 100, in {seconds} s");
        }
    });
}

/// What all of this is for. Whoever only clicks loses to whoever looks, and whoever only waits doesn't get by either.
#[test]
fn looking_beats_clicking_and_waiting() {
    use Style::*;
    let won = |mine, other| bout([mine, other], 24).0[0];
    let [mashes, waits, heaves, waited_out] = std::thread::scope(|scope| {
        [(Mixes, Mashes), (Mixes, Waits), (Mixes, Heaves), (Waits, Heaves)]
            .map(|(mine, other)| scope.spawn(move || won(mine, other)))
            .map(|run| run.join().unwrap())
    });
    assert!(mashes >= 20 && waits >= 13 && heaves >= 13, "of 24: {mashes}, {waits}, {heaves}");
    assert!(waited_out <= 11, "waiting beats heavy strikes {waited_out} times of 24");
}

/// Clicking is enough for an easy bot and not for a hard one, where looking does better.
#[test]
fn bots_forgive_clicking_by_level() {
    let runs = [(Style::Mashes, Level::Easy), (Style::Mashes, Level::Hard), (Style::Mixes, Level::Hard)];
    let [easy, hard, mixed] = std::thread::scope(|scope| {
        runs.map(|(style, level)| scope.spawn(move || against_a_bot(style, level, 60).0)).map(|run| run.join().unwrap())
    });
    assert!(easy >= 45 && hard <= 24 && mixed > hard, "of 60: {easy} on easy, {hard} on hard, and {mixed} by looking");
}

#[test]
fn a_duel_with_heavy_strikes_is_the_same_every_time() {
    let mut world = fence(140);
    let mut bots = [Bot::new(1, 0).with_blade(100), Bot::new(2, 0x8000).with_blade(100)];
    let play = |world: &mut World, bots: &mut [Bot; 2]| {
        let mut gathered = false;
        for _ in 0..900 {
            let inputs = [0, 1].map(|index| bots[index].think(world, index));
            world.step(&inputs);
            gathered |= world.events.iter().any(|event| event.kind == EventKind::Gathers);
        }
        gathered
    };
    play(&mut world, &mut bots);
    let (mut copy, mut theirs) = (world.clone(), bots.clone());
    assert!(play(&mut world, &mut bots) && play(&mut copy, &mut theirs));
    assert_eq!(world.checksum(), copy.checksum());
}
