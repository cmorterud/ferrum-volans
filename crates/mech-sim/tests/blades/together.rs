//! What a mech with its blade out can do, all of it at once: strikes and parries, launches that meet head on, walls to burst
//! through, towers to cut, arms to lose. None of it may get in the way of the rest, and hammering on one button may not pay.
#![allow(clippy::float_arithmetic)]

use mech_sim::math::{angle_of, yaw_of};
use mech_sim::mech::forward;
use mech_sim::parts::BARE;
use mech_sim::{
    Arena, Bot, Buttons, Event, EventKind, Fp, Input, Level, Loadout, Place, Slot, Stance, Strikes, Tuning, Vec3Fp, Weapon,
    World, fp_int,
};
use std::collections::VecDeque;

const LUNGE: Buttons = Buttons::RIGHT_HAND;
const PARRY: Buttons = Buttons::SHOULDERS;
const NOTHING: Buttons = Buttons(0);

/// The numbers of somebody who plays with parries, but for those named in `SET`, as in `SET="parry_on=0"`.
fn all_on() -> Tuning {
    let on = Fp::ONE;
    let game = Tuning { nerve_on: on, grab_on: on, joust_on: on, topple_on: on, limb_on: on, acts_on: on, ..Tuning::default() };
    let mut tuning = game.with_strikes(Strikes::Parry);
    for pair in std::env::var("SET").unwrap_or_default().split_whitespace() {
        let (name, value) = pair.split_once('=').expect("name=value");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

fn arena(arena: Arena) -> World {
    let mut world = World::new(arena, all_on(), 2);
    world.set_level(1, Level::Normal);
    world.mechs.iter_mut().for_each(|mech| mech.blade.stance = Stance::Drawn);
    world
}

/// Two on open ground so far from each other, with their blades out.
fn facing(far: i32) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    arena(Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns))
}

/// Everything that happens in so many ticks in which these are held.
fn run(world: &mut World, yaws: [u16; 2], ticks: u32, held: impl Fn(u32) -> [Buttons; 2]) -> Vec<(u32, Event)> {
    let mut all = Vec::new();
    for tick in 0..ticks {
        let held = held(tick);
        world.step(&[0, 1].map(|me| Input { yaw: yaws[me], buttons: held[me], ..Input::default() }));
        all.extend(world.events.iter().map(|event| (tick, *event)));
    }
    all
}

/// The first tick in which this happened to somebody, or by them.
fn first(all: &[(u32, Event)], mech: usize, what: impl Fn(&EventKind) -> bool) -> Option<u32> {
    all.iter().find(|(_, event)| event.mech == mech && what(&event.kind)).map(|(tick, _)| *tick)
}

const EYE_TO_EYE: [u16; 2] = [0, 0x8000];

#[test]
fn a_click_at_the_last_moment_gets_nobody_out_of_a_head_on_clash() {
    let launch = |tick: u32| if tick < 56 { Buttons::AFTERBURNER } else { NOTHING };
    let locks = |click: Option<(u32, Buttons)>| {
        let all = run(&mut facing(420), EYE_TO_EYE, 130, |tick| {
            [click.filter(|(at, _)| *at == tick).map_or(launch(tick), |(_, button)| button), launch(tick)]
        });
        first(&all, 0, |kind| matches!(kind, EventKind::HeadOn { .. }))
    };
    let plain = locks(None).expect("they lock");
    for before in [2, 5, 9] {
        for button in [PARRY, LUNGE] {
            assert!(locks(Some((plain - before, button))).is_some(), "{button:?} {before} ticks before");
        }
    }
}

#[test]
fn a_click_during_a_launch_runs_nobody_into_a_wall() {
    let size = |solid: &mech_sim::Solid| solid.max - solid.min;
    let house = |solid: &&mech_sim::Solid| solid.min.y == 0 && size(solid).x.min(size(solid).z) > 50 && size(solid).y > 40;
    let place = Place::Drum.arena();
    let block = *place.solids.iter().find(house).expect("there is one");
    for at in [0, 3, 5] {
        let mut world = arena(place.clone());
        world.mechs[1].position = Vec3Fp::ints(-960, 0, 960);
        let far = size(&block).z / 2 + fp_int(75);
        let mech = &mut world.mechs[0];
        mech.position = Vec3Fp::ZERO.with_flat(block.middle().flat() - forward(0).scaled(far));
        mech.velocity = Vec3Fp::ZERO.with_flat(forward(0).scaled(fp_int(400)));
        (mech.burn_ticks, mech.charge, mech.boosting) = (70, Fp::ONE, true);
        let all = run(&mut world, [0, 0], 20, |tick| [if tick == at { PARRY } else { NOTHING }, NOTHING]);
        assert!(first(&all, 0, |kind| matches!(kind, EventKind::BurstOut { .. })).is_some(), "{at}");
        assert_eq!(first(&all, 0, |kind| matches!(kind, EventKind::HitWall { .. })), None, "{at}");
    }
}

#[test]
fn a_parry_is_one_next_to_a_tower_too() {
    // The tower is right in front of it, and an enemy 80 metres off lunges past that.
    let beside = |far: i32| {
        let mut world = arena(Arena::colony());
        let block = world.arena.landmarks[0].blocks[0];
        let at = Vec3Fp { x: block.max.x + fp_int(25), y: Fp::ZERO, z: block.max.z + fp_int(8) };
        (world.mechs[0].position, world.mechs[1].position) = (at, at - Vec3Fp::ints(far, 0, 0));
        world
    };
    let yaws = [0x4000, 0xC000];
    let all = run(&mut beside(80), yaws, 60, |tick| {
        [if tick == 27 { PARRY } else { NOTHING }, if tick == 0 { LUNGE } else { NOTHING }]
    });
    assert!(first(&all, 0, |kind| matches!(kind, EventKind::Parried { .. })).is_some());
    // With nothing to parry only a lunge goes for the tower.
    let rips = |button: Buttons| {
        let mut world = beside(400);
        run(&mut world, yaws, 3, |tick| [if tick == 0 { button } else { NOTHING }, NOTHING]);
        world.rips(0).is_some()
    };
    assert!(!rips(PARRY) && rips(LUNGE));
}

#[test]
fn a_trigger_that_was_held_for_a_gun_is_no_strike() {
    let raised = |held: fn(u32) -> Buttons| {
        let mut world = facing(300);
        world.mechs[0].blade.stance = Stance::Guns;
        let tab = |tick: u32| if tick == 5 { Buttons::BLADE } else { NOTHING };
        let all = run(&mut world, EYE_TO_EYE, 90, |tick| [held(tick).with(tab(tick)), NOTHING]);
        let lit = first(&all, 0, |kind| matches!(kind, EventKind::BladeLit)).expect("it is out");
        first(&all, 0, |kind| matches!(kind, EventKind::BladeRaised { .. } | EventKind::ParryRaised)).map(|tick| tick - lit)
    };
    // On a mouse the same button is the left hand's until the guns are away.
    assert_eq!(raised(|tick| if tick < 6 { Buttons::LEFT_HAND } else { PARRY }), None);
    assert_eq!(raised(|_| LUNGE), None);
    // Pressed anew it counts, a little too early as well.
    assert_eq!(raised(|tick| if !(20..=30).contains(&tick) { PARRY } else { NOTHING }), Some(1));
    assert!(raised(|tick| if tick == 50 { LUNGE } else { NOTHING }).is_some());
}

#[test]
fn the_brackets_count_the_longer_wind_up() {
    // Asked for in the middle of fights: how often a lunge got there that it promised.
    let gets_there = |world: &World, mut inputs: [Input; 2]| {
        let mut world = world.clone();
        inputs[0].buttons = LUNGE;
        for tick in 0..90 {
            world.step(&inputs);
            inputs[0].buttons = NOTHING;
            let met = |event: &Event| match event.kind {
                EventKind::Hit { weapon: Weapon::Blade, .. } => event.mech == 1,
                EventKind::Parried { .. } | EventKind::Clash { .. } | EventKind::HeadOn { .. } => true,
                _ => false,
            };
            if world.events.iter().any(met) {
                return true;
            }
            if tick > 3 && world.mechs[0].blade.strike.is_none() {
                return false;
            }
        }
        false
    };
    // About one in twenty misses. In 16 fights that can look like one in twelve.
    let mut said = [0; 2];
    for seed in 0..64 {
        let mut world = arena(Arena::colony());
        let mut bots = [1, 2].map(|bot| Bot::new(seed * 2 + bot, 0).with_blade(100));
        for tick in 0..60 * 60 {
            let inputs = [0, 1].map(|me| bots[me].think(&world, me));
            let (mech, blade) = (&world.mechs[0], &world.mechs[0].blade);
            let free = blade.lit() && blade.strike.is_none() && blade.wait == 0 && mech.stagger_ticks == 0 && !mech.grab.busy();
            if tick % 11 == 0 && free && world.lunge_connects(0).is_some() {
                let on = Buttons(inputs[1].buttons.0 & (Buttons::JUMP.0 | Buttons::BOOST.0));
                said[usize::from(gets_there(&world, [inputs[0], Input { buttons: on, ..inputs[1] }]))] += 1;
            }
            world.step(&inputs);
        }
    }
    println!("of those that it promised {} did not get there, and {} did", said[0], said[1]);
    assert!(said[1] > 320 && said[0] * 12 < said[1], "{said:?}");
}

/// Somebody who does the same thing over and over, or who looks at what the other one does.
#[derive(Clone, Copy, Debug)]
struct Habit {
    name: &'static str,
    /// Launches at the enemy again and again.
    launches: bool,
    left: bool,
    right: bool,
    /// Parries what they see coming, and strikes at guns and at openings.
    looks: bool,
}

const fn habit(name: &'static str, launches: bool, left: bool, right: bool, looks: bool) -> Habit {
    Habit { name, launches, left, right, looks }
}

const HABITS: [Habit; 7] = [
    habit("looks", false, false, false, true),
    habit("launches and looks", true, false, false, true),
    habit("only left", false, true, false, false),
    habit("only right", false, false, true, false),
    habit("both", false, true, true, false),
    habit("launches, only left", true, true, false, false),
    habit("launches, both", true, true, true, false),
];

/// How often each was destroyed in three minutes against a bot that has its guns as well as its blade.
fn whole_fight(habit: Habit, level: Level, seed: u32) -> [u32; 2] {
    /// Ticks from something happening to a person seeing it.
    const REACTS: usize = 20;
    let mut world = World::new(Arena::colony(), all_on(), 2);
    world.set_level(1, level);
    let mut yaw = world.mechs[0].aim_yaw;
    let mut bot = Bot::new(seed + 900, 0x8000).with_blade(30);
    let (mut seen, mut warned) = (VecDeque::from(vec![(false, false); REACTS]), false);
    while world.tick < 60 * 180 {
        let (mech, other, tick) = (&world.mechs[0], &world.mechs[1], world.tick);
        let gap = other.position - mech.position;
        yaw = yaw.wrapping_add((yaw_of(gap.flat()).wrapping_sub(yaw) as i16).clamp(-728, 728) as u16);
        let pitch = angle_of(gap.flat().length(), gap.y) as i16;
        let sideways = if tick % 100 < 50 { 70 } else { -70 };
        let mut input = Input { yaw, pitch, move_forward: 127, move_right: sideways, ..Input::default() };
        let mut press = |button: Buttons, when: bool| {
            if when {
                input.buttons = input.buttons.with(button);
            }
        };
        press(Buttons::BLADE, mech.blade.stance == Stance::Guns && tick.is_multiple_of(20));
        press(Buttons::AFTERBURNER, habit.launches && tick % 150 < 50);
        let (down, first) = (tick % 8 < 4, tick % 16 < 8);
        press(LUNGE, habit.left && down && (first || !habit.right));
        press(PARRY, habit.right && down && !(first && habit.left));
        seen.push_back((world.blade_after(0).is_some(), other.blade.is_bare() || !other.blade.lit()));
        let (lunges, open) = seen.pop_front().unwrap();
        if habit.looks {
            press(PARRY, lunges && !warned);
            press(LUNGE, open && !lunges && tick % 30 < 4);
            warned = lunges;
            if !open {
                input.move_forward = if gap.length() < 80 { -90 } else { 60 };
            }
        }
        let theirs = bot.think(&world, 1);
        world.step(&[input, theirs]);
    }
    [world.mechs[1].kills.into(), world.mechs[0].kills.into()]
}

fn whole_fights(habit: Habit, level: Level, fights: u32) -> [u32; 2] {
    (0..fights).map(|seed| whole_fight(habit, level, seed)).fold([0; 2], |sum, one| [sum[0] + one[0], sum[1] + one[1]])
}

#[test]
#[ignore = "prints whether doing one thing over and over pays in whole fights with everything on: SET=\"parry_on=0\""]
fn table() {
    std::thread::scope(|scope| {
        let each = Level::ALL.into_iter().flat_map(|level| HABITS.map(|habit| (level, habit)));
        let runs: Vec<_> =
            each.map(|(level, habit)| (level, habit, scope.spawn(move || whole_fights(habit, level, 24)))).collect();
        for (level, habit, run) in runs {
            let [lost, won] = run.join().unwrap();
            println!("{level:?}, {}: destroys {won}, is destroyed {lost}, {:.2}", habit.name, won as f32 / lost as f32);
        }
    });
}

#[test]
fn a_bot_answers_somebody_who_only_lunges_at_its_guns_with_its_own_blade() {
    // Counts how often it draws within ten seconds.
    let draws = |habit_left: bool| {
        let mut drawn = 0;
        for seed in 0..12 {
            let mut world = facing(70);
            world.mechs[1].blade.stance = Stance::Guns;
            world.mechs.iter_mut().for_each(|mech| mech.armor = fp_int(2_400));
            let mut bot = Bot::new(seed, 0x8000).with_blade(30);
            for tick in 0..600 {
                let gap = (world.mechs[1].position - world.mechs[0].position).flat();
                let buttons = if habit_left && tick % 8 < 4 { LUNGE } else { NOTHING };
                let theirs = bot.think(&world, 1);
                world.step(&[Input { yaw: yaw_of(gap), move_forward: 127, buttons, ..Input::default() }, theirs]);
                if world.events.iter().any(|event| event.mech == 1 && event.kind == EventKind::BladeDrawn) {
                    drawn += 1;
                    break;
                }
            }
        }
        drawn
    };
    let (clicks, waits) = (draws(true), draws(false));
    assert!(clicks >= 9 && waits <= 5, "{clicks} and {waits} of 12");
}

/// Seawall, which has a shield where its blade parries, 80 m in front of a mech with its blade out.
fn shielded(stance: Stance) -> World {
    let mut made = Loadout::default();
    let slots = [Slot::Head, Slot::Torso, Slot::Arms, Slot::Legs, Slot::Engines, Slot::RightHand];
    for (slot, part) in slots.into_iter().zip(["head", "torso", "arms", "legs", "engines", "gun"]) {
        made.set(slot, &format!("seawall_{part}")).unwrap();
    }
    made.set(Slot::Shoulders, BARE).unwrap();
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -80), 0x8000)];
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns);
    let mut world = World::with_loadouts(arena, all_on(), &[made, Loadout::default()]);
    world.set_level(1, Level::Normal);
    world.mechs[0].blade.stance = stance;
    world.mechs[1].blade.stance = Stance::Drawn;
    world
}

#[test]
fn a_parry_is_seen_through_before_the_blade_goes_away() {
    let mut world = facing(80);
    // The lunge gets there just before the window shuts. The key for the blade goes down right after the click.
    let all = run(&mut world, EYE_TO_EYE, 80, |tick| match tick {
        0 => [NOTHING, LUNGE],
        18 => [PARRY, NOTHING],
        20 => [Buttons::BLADE, NOTHING],
        _ => [NOTHING, NOTHING],
    });
    assert!(first(&all, 0, |kind| matches!(kind, EventKind::Parried { .. })).is_some());
    assert_eq!(world.mechs[0].armor, world.tuning_of(0).armor_max);
    assert_eq!(world.mechs[0].blade.stance, Stance::Guns, "and then it goes away all the same");
}

#[test]
fn a_shield_takes_a_lunge_with_the_guns_out_and_the_blade_parries_it() {
    // Either way the button goes down just before it lands.
    for (stance, click, button) in [(Stance::Guns, 32, Buttons::LEFT_HAND), (Stance::Drawn, 45, PARRY)] {
        let mut world = shielded(stance);
        let all = run(&mut world, EYE_TO_EYE, 70, |tick| {
            [if tick >= click { button } else { NOTHING }, if tick == 20 { LUNGE } else { NOTHING }]
        });
        assert_eq!(world.mechs[0].armor, world.tuning_of(0).armor_max, "{stance:?}");
        let parried = first(&all, 0, |kind| matches!(kind, EventKind::Parried { .. })).is_some();
        let stopped = first(&all, 0, |kind| matches!(kind, EventKind::Stopped { .. })).is_some();
        assert_eq!((stopped, parried), (stance == Stance::Guns, stance == Stance::Drawn));
    }
}

#[test]
fn the_blade_mends_a_worn_shield_no_faster_than_time_does() {
    let worn = |blade: Buttons| {
        let mut world = shielded(Stance::Guns);
        world.mechs[0].wards[1] = fp_int(800);
        run(&mut world, EYE_TO_EYE, 60, |tick| [if tick == 0 { blade } else { NOTHING }, NOTHING]);
        assert_eq!(world.mechs[0].blade.stance == Stance::Drawn, blade == Buttons::BLADE);
        world.mechs[0].wards[1]
    };
    let (with, without) = (worn(Buttons::BLADE), worn(NOTHING));
    assert!(with == without && with < 800 && with > 500, "{with} and {without}");
}
