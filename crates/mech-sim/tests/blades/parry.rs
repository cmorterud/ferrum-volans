//! Parries: what turns a strike aside, what that is worth, and whether anybody gets by with only clicking.
#![allow(clippy::float_arithmetic)]

use mech_sim::math::yaw_of;
use mech_sim::{
    Arena, Bot, Buttons, Event, EventKind, Fp, Input, Level, Loadout, Mech, Slot, Strikes, Tuning, Vec3Fp, Weapon, World,
};
use std::collections::VecDeque;

/// The game's numbers with parries on, but for those named in `SET`, as in `SET="parry_time=0.3 parry_pays=200"`.
fn tuning() -> Tuning {
    let mut tuning = Tuning::default().with_strikes(Strikes::Parry);
    for pair in std::env::var("SET").unwrap_or_default().split_whitespace() {
        let (name, value) = pair.split_once('=').expect("name=value");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// Two mechs `apart` metres from each other, face to face, with blades that burn and never go out. With `SABERS` set it is a duel
/// of nothing but blades, as it is picked in the menu.
fn fence(apart: i32) -> World {
    let tuning = Tuning { blade_endless: Fp::ONE, ..tuning() };
    let mut world = World::new(Arena::flat(4_000), tuning, 2);
    world.only_sabers(std::env::var("SABERS").is_ok());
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

const LUNGE: Buttons = Buttons::RIGHT_HAND;
const PARRY: Buttons = Buttons::SHOULDERS;
const NOTHING: Buttons = Buttons(0);

/// What somebody at the controls does. None of them reacts to anything sooner than a person could.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Style {
    /// Runs in and lunges as fast as it can.
    Lunges,
    /// The same with parries.
    Parries,
    /// The same with both, one after the other.
    Both,
    /// Tries to parry what it sees coming, strikes at openings, and now and then of its own accord.
    Looks,
    /// The same, but never begins.
    Waits,
    /// Blocks all the time, and does nothing else.
    Blocks,
    /// Blocks, and strikes from behind that now and then.
    Pokes,
    /// Blocks, and as soon as it can takes the button off for an instant for another parry.
    Fishes,
    /// Blocks when it sees a lunge coming, strikes at openings, and now and then of its own accord.
    Careful,
}

/// What can be seen of the other one.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    open: bool,
    lunges: bool,
}

struct Hand {
    style: Style,
    dice: u32,
    yaw: u16,
    seen: VecDeque<Seen>,
    rest: u32,
    strafe: i8,
    /// Ticks until it parries the lunge that it sees, if it does.
    answer: Option<u32>,
}

/// Ticks from something happening to a person doing something about it: one who is wide awake, and one who is slow.
const REACTS: usize = 17;
const SLOW: usize = 25;

impl Hand {
    fn new(style: Style, seed: u32, yaw: u16, reacts: usize) -> Self {
        let seen = VecDeque::from(vec![Seen::default(); reacts]);
        Self { style, dice: seed.wrapping_mul(2_654_435_761), yaw, seen, rest: 40, strafe: 1, answer: None }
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
        self.seen.push_back(Seen { open: other.blade.is_bare(), lunges: world.blade_after(me).is_some() });
        let seen = self.seen.pop_front().unwrap();
        if world.tick.is_multiple_of(50) {
            self.strafe = if self.roll(2) == 0 { 1 } else { -1 };
        }
        let mut input = Input { yaw: self.yaw, move_right: self.strafe * 80, move_forward: 127, ..Input::default() };
        let down = world.tick % 8 < 4;
        let click = |button| if down { button } else { NOTHING };
        input.buttons = match self.style {
            Style::Lunges => click(LUNGE),
            Style::Parries => click(PARRY),
            Style::Both => click(if world.tick % 16 < 8 { LUNGE } else { PARRY }),
            Style::Blocks => PARRY,
            Style::Pokes => {
                if world.tick % 90 < 6 {
                    LUNGE
                } else {
                    PARRY
                }
            }
            Style::Fishes => match world.tick % 115 {
                0..3 => NOTHING,
                50..54 => LUNGE,
                54..57 => NOTHING,
                _ => PARRY,
            },
            Style::Looks | Style::Waits | Style::Careful => NOTHING,
        };
        if !matches!(self.style, Style::Looks | Style::Waits | Style::Careful) {
            return input;
        }
        input.move_forward = if far > 105 {
            127
        } else if far < 60 {
            -127
        } else {
            0
        };
        self.answer = if !seen.lunges {
            None
        } else if let Some(left) = self.answer {
            Some(left.saturating_sub(1))
        } else {
            // Not everybody gets it right every time.
            Some(if self.roll(100) < 85 { self.roll(6) } else { 9_999 })
        };
        if self.style == Style::Careful && seen.lunges {
            input.buttons = PARRY;
            return input;
        }
        if self.answer == Some(0) {
            self.answer = Some(9_999);
            input.buttons = PARRY;
            return input;
        }
        let reaches = far < 115;
        if seen.open && reaches && mech.blade.strike.is_none() {
            input.buttons = click(LUNGE);
            return input;
        }
        self.rest = self.rest.saturating_sub(1);
        if self.rest == 0 && reaches && matches!(self.style, Style::Looks | Style::Careful) && !seen.lunges {
            self.rest = 60 + self.roll(90);
            input.buttons = LUNGE;
        }
        input
    }
}

/// Until one is destroyed: who that leaves, and after how many seconds.
fn duel(world: &mut World, mut think: impl FnMut(&World) -> [Input; 2]) -> (Option<usize>, u32) {
    while world.tick < 60 * 240 {
        let inputs = think(world);
        world.step(&inputs);
        if let Some(winner) = world.mechs.iter().position(|mech| mech.kills > 0) {
            return (Some(winner), world.tick / 60);
        }
    }
    (None, 240)
}

/// How often each wins, the usual length, and how many never end.
fn sums(all: &[(Option<usize>, u32)]) -> ([usize; 2], u32, usize) {
    let mut times: Vec<u32> = all.iter().map(|(_, time)| *time).collect();
    times.sort();
    let wins = [0, 1].map(|me| all.iter().filter(|(winner, _)| *winner == Some(me)).count());
    (wins, times[times.len() / 2], all.len() - wins[0] - wins[1])
}

fn bout(styles: [Style; 2], fights: u32) -> ([usize; 2], u32, usize) {
    let one = |seed: u32| {
        let mut world = fence(140);
        let mut hands = [0, 1].map(|me| Hand::new(styles[me], seed * 2 + me as u32 + 1, world.mechs[me].aim_yaw, REACTS));
        duel(&mut world, |world| [0, 1].map(|me| hands[me].think(world, me)))
    };
    sums(&(0..fights).map(one).collect::<Vec<_>>())
}

fn against_a_bot(style: Style, reacts: usize, level: Level, fights: u32) -> ([usize; 2], u32, usize) {
    let one = |seed: u32| {
        let mut world = fence(140);
        world.set_level(1, level);
        let mut hand = Hand::new(style, seed + 1, 0, reacts);
        let mut bot = Bot::new(seed + 900, 0x8000).with_blade(100);
        duel(&mut world, |world| [hand.think(world, 0), bot.think(world, 1)])
    };
    sums(&(0..fights).map(one).collect::<Vec<_>>())
}

const STYLES: [(Style, usize); 11] = [
    (Style::Lunges, REACTS),
    (Style::Parries, REACTS),
    (Style::Both, REACTS),
    (Style::Waits, REACTS),
    (Style::Waits, SLOW),
    (Style::Looks, REACTS),
    (Style::Looks, SLOW),
    (Style::Blocks, REACTS),
    (Style::Pokes, REACTS),
    (Style::Fishes, REACTS),
    (Style::Careful, REACTS),
];

#[test]
#[ignore = "prints how each style does against each bot and each other, to tune by"]
fn tables() {
    std::thread::scope(|scope| {
        let runs: Vec<_> = Level::ALL
            .into_iter()
            .flat_map(|level| STYLES.map(|style| (level, style)))
            .map(|(level, (style, reacts))| scope.spawn(move || (level, style, reacts, against_a_bot(style, reacts, level, 100))))
            .collect();
        for run in runs {
            let (level, style, reacts, (wins, seconds, endless)) = run.join().unwrap();
            println!("{level:?}: {style:?} ({reacts} ticks) wins {} : {}, in {seconds} s, {endless} never end", wins[0], wins[1]);
        }
        use Style::*;
        let pairs = [
            [Looks, Lunges],
            [Looks, Parries],
            [Looks, Both],
            [Looks, Waits],
            [Waits, Lunges],
            [Lunges, Parries],
            [Lunges, Both],
            [Looks, Looks],
        ];
        let runs = pairs.map(|pair| scope.spawn(move || (pair, bout(pair, 100))));
        for run in runs {
            let (pair, (wins, seconds, endless)) = run.join().unwrap();
            println!("{:?} {} : {} {:?}, in {seconds} s, {endless} never end", pair[0], wins[0], wins[1], pair[1]);
        }
    });
}

fn parries(events: &[Event], mech: usize) -> usize {
    events.iter().filter(|event| event.mech == mech && matches!(event.kind, EventKind::Parried { .. })).count()
}

/// What this one lost to a blade.
fn cut(events: &[Event], mech: usize) -> f64 {
    let hit = |event: &Event| match event.kind {
        EventKind::Hit { weapon: Weapon::Blade, damage, .. } if event.mech == mech => Some(damage.to_num::<f64>()),
        _ => None,
    };
    events.iter().filter_map(hit).sum()
}

/// The other one lunges, and the first clicks so many ticks before that is there. Two who stand 80 metres apart.
fn answered(level: Level, before: Option<u32>) -> (World, Vec<Event>) {
    let mut world = fence(80);
    world.set_level(1, level);
    let once = |tick: u32| if tick == 0 { LUNGE } else { NOTHING };
    let mut there = world.clone();
    let lands = (0..90).find(|tick| cut(&run(&mut there, 1, |_| [NOTHING, once(*tick)]), 0) > 0.0).expect("it lands");
    let clicks = before.map(|before| lands - before);
    let events = run(&mut world, lands + 12, |tick| [if Some(tick) == clicks { PARRY } else { NOTHING }, once(tick)]);
    (world, events)
}

#[test]
fn a_parry_throws_a_lunge_aside_and_the_next_one_tells() {
    let (mut world, events) = answered(Level::Normal, Some(12));
    assert_eq!((parries(&events, 0), cut(&events, 0)), (1, 0.0));
    assert!(world.mechs[1].blade.thrown());
    // It can't dash out of that, or parry.
    let gets_out = PARRY.with(Buttons::QUICK_BOOST);
    let paid = cut(&run(&mut world, 50, |tick| [if tick == 0 { LUNGE } else { NOTHING }, gets_out]), 1);
    let (_, plain) = answered(Level::Normal, None);
    assert!(paid > cut(&plain, 0) * 2.5, "{paid}, and a lunge at somebody who only stands there {}", cut(&plain, 0));
}

/// Ticks from a parry to the lunge after it being raised, flying and there, for somebody who clicks `later` ticks after it.
fn follows(apart: i32, later: u32, holds: bool) -> [Option<u32>; 3] {
    let mut world = fence(apart);
    let once = |tick: u32| if tick == 0 { LUNGE } else { NOTHING };
    let mut parried = None;
    let mut found = [None; 3];
    for tick in 0..200 {
        let since = parried.map(|at| tick - at);
        let near = world.blade_after(0).is_some() && world.mechs[1].blade.cutting();
        let mine = match since {
            Some(since) if (later..later + 2).contains(&since) => LUNGE,
            Some(_) if !holds => NOTHING,
            None if !near => NOTHING,
            _ => PARRY,
        };
        for event in run(&mut world, 1, |_| [mine, once(tick)]) {
            let since = || parried.map(|at| tick - at);
            match event.kind {
                EventKind::Parried { .. } => parried = Some(tick),
                EventKind::BladeRaised { .. } if event.mech == 0 => found[0] = since(),
                EventKind::BladeSwung { .. } if event.mech == 0 => found[1] = since(),
                EventKind::Hit { weapon: Weapon::Blade, .. } if event.mech == 1 => found[2] = since(),
                _ => {}
            }
        }
    }
    found
}

/// `cargo test --release -p mech-sim --test blades parry::after_a_parry -- --ignored --nocapture`
#[test]
#[ignore = "prints a table"]
fn after_a_parry() {
    for apart in [40, 80, 120] {
        for holds in [false, true] {
            let all = [1, 6, 12, 18, 30].map(|later| follows(apart, later, holds));
            println!("{apart} m, {}: raised, flying, there {all:?}", if holds { "held" } else { "let go" });
        }
    }
}

#[test]
fn the_lunge_after_a_parry_comes_at_once() {
    for apart in [40, 120] {
        for (later, holds) in [(1, false), (12, false), (12, true), (18, true)] {
            let [_, _, there] = follows(apart, later, holds);
            assert!(there.is_some_and(|there| there <= later + 9), "{later} ticks after it: {there:?}");
        }
    }
}

/// How often this happened to the first one.
fn count(events: &[Event], what: fn(&EventKind) -> bool) -> usize {
    events.iter().filter(|event| event.mech == 0 && what(&event.kind)).count()
}

#[test]
fn a_parry_that_is_held_goes_on_as_a_block_until_that_is_worn_down() {
    let blocked = |kind: &EventKind| matches!(kind, EventKind::Blocked { .. });
    let mut world = fence(80);
    run(&mut world, 60, |_| [PARRY, NOTHING]);
    assert!(world.mechs[0].blade.blocks() && !world.mechs[0].blade.is_bare());
    let held = world.clone();
    // It stops a strike and opens nobody.
    let events = run(&mut world, 60, |tick| [PARRY, if tick < 2 { LUNGE } else { NOTHING }]);
    assert_eq!((count(&events, blocked), parries(&events, 0), cut(&events, 0)), (1, 0, 0.0));
    assert!(!world.mechs[1].blade.is_bare() && world.mechs[0].blade.blocks());
    // Somebody who keeps at it gets through.
    let mut world = held.clone();
    let events = run(&mut world, 600, |tick| [PARRY, if tick % 8 < 4 { LUNGE } else { NOTHING }]);
    let breaks = events.iter().position(|event| matches!(event.kind, EventKind::GuardBroken { .. })).expect("it breaks");
    assert_eq!((count(&events[..=breaks], blocked), cut(&events[..=breaks], 0)), (3, 0.0));
    assert!(cut(&events, 0) > 0.0);
    // Holding it wears it as well, and it comes back while it is down.
    let mut world = held;
    run(&mut world, 300, |_| [PARRY, NOTHING]);
    let worn = world.mechs[0].blade.parry.worn;
    assert!(worn > 0.6, "{worn}");
    run(&mut world, 360, |_| [NOTHING; 2]);
    assert_eq!(world.mechs[0].blade.parry.worn, 0);
}

#[test]
fn a_hurried_parry_only_blocks() {
    let mut world = fence(80);
    world.set_level(1, Level::Easy);
    // One that met nothing, and another one within a second and a half, just in time.
    let mut there = world.clone();
    let strikes = |tick: u32| if tick == 80 { LUNGE } else { NOTHING };
    let lands = (0..200).find(|tick| cut(&run(&mut there, 1, |_| [NOTHING, strikes(*tick)]), 0) > 0.0).expect("it lands");
    let early = lands - 125;
    let events = run(&mut world, 200, |tick| [if tick == early || tick + 6 == lands { PARRY } else { NOTHING }, strikes(tick)]);
    let blocks = count(&events, |kind| matches!(kind, EventKind::Blocked { .. }));
    assert_eq!((blocks, parries(&events, 0), cut(&events, 0)), (1, 0, 0.0), "it lands at {lands}");
}

#[test]
fn nobody_lunges_and_blocks_with_one_long_press() {
    let mut world = fence(80);
    run(&mut world, 60, |_| [PARRY, NOTHING]);
    run(&mut world, 90, |tick| [if tick < 3 { LUNGE.with(PARRY) } else { PARRY }, NOTHING]);
    assert!(!world.mechs[0].blade.blocks());
    run(&mut world, 60, |tick| [if tick < 3 { NOTHING } else { PARRY }, NOTHING]);
    assert!(world.mechs[0].blade.blocks());
}

#[test]
fn a_parry_is_no_strike() {
    // Right next to somebody who only stands there: nothing is cut, and it doesn't step toward them.
    for far in [16, 30] {
        let mut world = fence(far);
        let (at, armor) = (world.mechs[0].position, world.mechs[1].armor);
        let mut up = 0;
        for tick in 0..60 {
            for event in run(&mut world, 1, |_| [if tick == 0 { PARRY } else { NOTHING }, NOTHING]) {
                let strikes = matches!(event.kind, EventKind::BladeRaised { .. } | EventKind::BladeSwung { .. });
                assert!(!strikes, "{:?}", event.kind);
                assert!(event.kind != EventKind::ParryRaised || tick == 0);
            }
            up += u32::from(world.mechs[0].blade.parries());
            assert!(world.mechs[0].blade.strike.is_none());
        }
        assert_eq!((world.mechs[0].position, world.mechs[1].armor), (at, armor));
        assert_eq!(up, u32::from(mech_sim::math::ticks(world.tuning.parry_time)), "it is up for as long as it counts");
    }
    // In scripted runs it is the sweep that it always was.
    let mut world = fence(16);
    world.set_strikes(Strikes::Quick);
    let all = run(&mut world, 60, |tick| [if tick == 0 { PARRY } else { NOTHING }, NOTHING]);
    assert!(all.iter().any(|event| matches!(event.kind, EventKind::BladeSwung { .. })));
}

#[test]
fn a_click_a_little_too_early_still_counts() {
    let strikes = |early: u32| {
        let mut world = fence(300);
        world.mechs[0].blade.wait = 30;
        let presses = |tick| if (30 - early..33 - early).contains(&tick) { LUNGE } else { NOTHING };
        let events = run(&mut world, 60, |tick| [presses(tick), NOTHING]);
        events.iter().any(|event| matches!(event.kind, EventKind::BladeSwung { .. }))
    };
    assert!(strikes(9) && !strikes(25));
}

#[test]
fn a_blade_that_is_only_out_stops_nothing() {
    let (_, events) = answered(Level::Normal, None);
    assert!(parries(&events, 0) == 0 && cut(&events, 0) > 0.0);
    // Nor does a parry stop what comes from behind.
    let mut world = fence(80);
    let mut all = Vec::new();
    for tick in 0..160 {
        let away = Input { yaw: 0x8000, buttons: if tick == 120 { PARRY } else { NOTHING }, ..Input::default() };
        world.step(&[away, Input { yaw: 0x8000, buttons: if tick == 100 { LUNGE } else { NOTHING }, ..Input::default() }]);
        all.extend(world.events.iter().copied());
    }
    assert!(parries(&all, 0) == 0 && cut(&all, 0) > 0.0);
}

#[test]
fn too_early_is_only_a_graze_but_against_a_hard_one() {
    let whole = cut(&answered(Level::Normal, None).1, 0);
    for (level, early) in [(Level::Easy, 45), (Level::Normal, 28), (Level::Hard, 22)] {
        let (world, events) = answered(level, Some(early));
        let lost = cut(&events, 0);
        assert_eq!(parries(&events, 0), 0, "{level:?}");
        assert_eq!(lost > 0.0 && lost < whole * 0.7, level != Level::Hard, "{level:?}: {lost} of {whole}");
        // One that was right doesn't have to be exact.
        assert_eq!(parries(&answered(level, Some(if level == Level::Hard { 15 } else { 20 })).1, 0), 1, "{level:?}");
        assert!(world.mechs[0].alive());
    }
}

#[test]
fn hammering_the_button_makes_it_short() {
    // The third click in a row is in time, and would have done but for the two before it.
    let mut world = fence(80);
    world.set_level(1, Level::Normal);
    let windows = |world: &mut World, clicks: &[u32]| {
        let mut lasts = 0;
        for tick in 0..200 {
            run(world, 1, |_| [if clicks.contains(&tick) { PARRY } else { NOTHING }, NOTHING]);
            lasts = if tick > 150 { lasts + u32::from(world.guards(0, 1)) } else { 0 };
        }
        lasts
    };
    let calm = windows(&mut world.clone(), &[155]);
    let hurried = windows(&mut world, &[30, 90, 155]);
    assert!(calm > 20 && hurried * 2 < calm, "{hurried} ticks, and {calm} without the others");
}

#[test]
fn a_parry_gives_the_blade_more_time() {
    let (heat, parried) = [None, Some(12)]
        .map(|before| {
            let mut world = fence(80);
            world.tuning.blade_endless = Fp::ZERO;
            world.mechs[0].blade.heat = Fp::from_num(0.5);
            run(&mut world, 60, |tick| {
                [if before.is_some() && tick == 24 { PARRY } else { NOTHING }, if tick == 0 { LUNGE } else { NOTHING }]
            });
            world.mechs[0].blade.heat.to_num::<f64>()
        })
        .into();
    assert!(parried < heat - 0.15, "{parried} and {heat}");
}

/// Two mechs 150 metres apart, the first with its blade out, and the other with this gun on its right hand's trigger.
fn under_fire(gun: &str) -> World {
    let spawns = [(Vec3Fp::ints(0, 0, 75), 0), (Vec3Fp::ints(0, 0, -75), 0x8000)];
    let arena = Arena::new(mech_sim::fp_int(3_000), mech_sim::fp_int(1_000), Vec::new(), spawns);
    let mut made = Loadout::default();
    made.set(Slot::RightHand, gun).unwrap();
    let mut world = World::with_loadouts(arena, tuning(), &[Loadout::default(), made]);
    world.set_level(1, Level::Normal);
    run(&mut world, 120, |tick| [if tick == 0 { Buttons::BLADE } else { NOTHING }, NOTHING]);
    assert!(world.mechs[0].blade.lit() && world.mechs[1].locked);
    world
}

/// Shots that struck, and shots that a blade was in the way of.
fn struck(events: &[Event]) -> [usize; 2] {
    let count = |what: fn(&EventKind) -> bool| events.iter().filter(|event| event.mech == 0 && what(&event.kind)).count();
    [count(|kind| matches!(kind, EventKind::Hit { .. })), count(|kind| matches!(kind, EventKind::ShotParried { .. }))]
}

#[test]
fn a_shot_from_the_front_is_gone() {
    let shoots = |tick: u32| if tick < 2 { Buttons::LEFT_HAND } else { NOTHING };
    let world = under_fire("sunspear");
    let mut there = world.clone();
    let lands = (0..200).find(|tick| struck(&run(&mut there, 1, |_| [NOTHING, shoots(*tick)]))[0] > 0).expect("it hits");
    for (before, stopped) in [(3, true), (18, true), (40, false)] {
        let events =
            run(&mut world.clone(), lands + 5, |tick| [if tick + before == lands { PARRY } else { NOTHING }, shoots(tick)]);
        assert_eq!(struck(&events), [usize::from(!stopped), usize::from(stopped)], "{before} ticks before");
    }
}

#[test]
fn a_beam_goes_through() {
    let hits = |mine: Buttons| struck(&run(&mut under_fire("solstice"), 150, |_| [mine, LUNGE]));
    let plain = hits(NOTHING);
    assert!(plain[0] > 5);
    assert_eq!(hits(PARRY)[1], 0);
}

#[test]
fn a_button_that_is_held_is_no_shield() {
    // Six seconds of a gun that never stops for long.
    for each in [0, 6] {
        let mine = |tick: u32| if each == 0 || tick % each < each / 2 { PARRY } else { NOTHING };
        let [hits, stopped] = struck(&run(&mut under_fire("millstone"), 300, |tick| [mine(tick), LUNGE]));
        println!("{hits} hit, {stopped} were stopped");
        assert!((stopped > 0 || each == 0) && stopped <= hits * 3 / 2, "{hits} hit, {stopped} were stopped");
    }
}

#[test]
fn whoever_waits_for_it_beats_whoever_clicks() {
    // Against a normal bot, which is what most will play against. Slow ones too.
    std::thread::scope(|scope| {
        let run = |style, reacts| scope.spawn(move || against_a_bot(style, reacts, Level::Normal, 40).0[0]);
        let (looks, waits) = (run(Style::Looks, SLOW), run(Style::Waits, SLOW));
        let mashes = [Style::Lunges, Style::Parries, Style::Both].map(|style| (style, run(style, REACTS)));
        let (looks, waits) = (looks.join().unwrap(), waits.join().unwrap());
        assert!(waits >= 30 && looks >= 22, "waits and parries: {waits} of 40, strikes too: {looks}");
        for (style, wins) in mashes {
            let wins = wins.join().unwrap();
            assert!(wins < 20, "{style:?} wins {wins} of 40");
        }
    });
}

/// Against guns: what somebody with a blade out loses a minute, and how often that blade goes out.
#[test]
#[ignore = "prints what a parry is worth against guns"]
fn guns() {
    #[derive(Clone, Copy, Debug)]
    enum Way {
        Lunges,
        Hammers,
        Holds,
        Times,
    }
    let play = |way: Way, level: Level| {
        let (mut lost, mut stopped, mut cut, mut out, mut ticks) = (0.0, 0, 0.0, 0, 0_u32);
        for seed in 0..20 {
            let mut world = World::new(Arena::colony(), tuning(), 2);
            world.set_level(1, level);
            let mut bot = Bot::new(seed + 900, 0x8000);
            let mut hand = Hand::new(Style::Lunges, seed + 1, 0, REACTS);
            let mut dangers = VecDeque::from(vec![false; REACTS]);
            let mut was = false;
            for tick in 0..60 * 60 {
                let mut mine = hand.think(&world, 0);
                let missile = world.threats(0).iter().any(|threat| threat.seconds < Fp::from_num(0.6));
                dangers.push_back(missile || !world.heavy_at(0).is_empty());
                let danger = dangers.pop_front().unwrap();
                let click = tick % 8 < 4;
                was &= danger;
                let parry = match way {
                    Way::Lunges => false,
                    Way::Hammers => click,
                    Way::Holds => true,
                    Way::Times => danger && !std::mem::replace(&mut was, danger),
                };
                if parry {
                    mine.buttons = PARRY;
                }
                if !world.mechs[0].blade.open() {
                    mine.buttons = if click { Buttons::BLADE } else { NOTHING };
                }
                let theirs = bot.think(&world, 1);
                world.step(&[mine, theirs]);
                ticks += 1;
                for event in &world.events {
                    match event.kind {
                        EventKind::Hit { damage, .. } if event.mech == 0 => lost += damage.to_num::<f64>(),
                        EventKind::Hit { damage, .. } => cut += damage.to_num::<f64>(),
                        EventKind::ShotParried { .. } => stopped += 1,
                        EventKind::BladeOut { overheated: true } if event.mech == 0 => out += 1,
                        _ => {}
                    }
                }
            }
        }
        let minutes = f64::from(ticks) / 3_600.0;
        println!(
            "{level:?} {way:?}: loses {:.0}, does {:.0}, stops {:.0} shots, runs hot {:.1} times a minute",
            lost / minutes,
            cut / minutes,
            f64::from(stopped) / minutes,
            f64::from(out) / minutes
        );
    };
    std::thread::scope(|scope| {
        for level in [Level::Normal, Level::Hard] {
            for way in [Way::Lunges, Way::Hammers, Way::Holds, Way::Times] {
                scope.spawn(move || play(way, level));
            }
        }
    });
}
