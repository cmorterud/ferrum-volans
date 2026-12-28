//! The mission through the dead fleet to the cannon, played headless.
#![allow(clippy::float_arithmetic)]

mod common;

use common::forms;
use mech_sim::{
    Ace, Bot, ESCORT, EventKind, Fp, GnomonPhase, Input, Level, Loadout, MissionKind, Outcome, Pilot, SEAT, Tuning, UMBRA_LEVEL,
    Vec3Fp, World, fp_int,
};

fn umbra(level: Level) -> World {
    let rivals = forms(Ace::Odile);
    let hermit = &rivals[rivals.len() - 1..];
    let mut world = World::for_mission(MissionKind::Umbra, tuning(), Loadout::default(), hermit[0]);
    world.expect(1..2, Ace::Odile, hermit, 0, 0);
    // As the game does it.
    world.set_rewards(1, Level::Normal);
    world.set_mission_level(level);
    world.set_level(1, Ace::Odile.in_a_mission(level));
    world
}

/// The game's numbers, with what is switched on in it, but for those named in `SET`, as in `SET="gnomon_rests=6 gnomon_hurts=25"`.
fn tuning() -> Tuning {
    let mut tuning = Tuning { nerve_on: Fp::ONE, grab_on: Fp::ONE, topple_on: Fp::ONE, joust_on: Fp::ONE, ..Tuning::default() };
    for pair in std::env::var("SET").unwrap_or_default().split_whitespace() {
        let (name, value) = pair.split_once('=').expect("name=value");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// What happened in one go.
#[derive(Debug, Default)]
struct Run {
    won: bool,
    seconds: f32,
    /// The second that each goal was reached in, and the share of armor that was left.
    goals: Vec<f32>,
    armor: Vec<f32>,
    /// Shots of the cannon, those that a wreck kept from the player and those that burned the player, by goal.
    shots: [usize; 6],
    shaded: [usize; 6],
    burned: [usize; 6],
    rival_burned: usize,
    /// Light mechs that the cannon burned, and that somebody shot.
    lights: [usize; 2],
    wrecks: usize,
    ships: usize,
    fired: usize,
}

fn play(mut world: World, seed: u32) -> (Run, World) {
    let mut pilot = Pilot::new(seed);
    let mut rival = Bot::new(seed + 50, 0x8000);
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 5 - 20);
    let mut run = Run::default();
    let mut lit = [false; 2];
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 7 {
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        let goal = world.mission.as_ref().unwrap().goal.min(5);
        world.step(&inputs);
        for event in &world.events {
            match event.kind {
                EventKind::GoalReached { .. } => {
                    run.goals.push(world.tick as f32 / 60.0);
                    run.armor.push((world.mechs[0].armor / world.rig(0).body.armor_max).to_num());
                }
                EventKind::GnomonFires => {
                    run.shots[goal] += 1;
                    lit = [false; 2];
                }
                EventKind::Shaded { .. } if event.mech == 0 => run.shaded[goal] += 1,
                EventKind::Burned { .. } if event.mech < 2 && !lit[event.mech] => {
                    lit[event.mech] = true;
                    if event.mech == 0 { run.burned[goal] += 1 } else { run.rival_burned += 1 }
                }
                EventKind::BurnedUp { .. } => run.lights[0] += 1,
                EventKind::Destroyed { .. } if event.mech >= 2 => run.lights[1] += 1,
                EventKind::WreckGone { .. } => run.wrecks += 1,
                EventKind::ShipCut { .. } => run.ships += 1,
                EventKind::SeatFires => run.fired += 1,
                _ => {}
            }
        }
    }
    run.seconds = world.tick as f32 / 60.0;
    run.won = world.mission.as_ref().unwrap().outcome == Some(Outcome::Won);
    (run, world)
}

/// Holds the player where they are until the cannon has fired so often, and says what each shot did.
fn hold(world: &mut World, at: Vec3Fp, shots: u16) -> Vec<EventKind> {
    let mut told = Vec::new();
    while world.gnomon().unwrap().shots < shots || world.gnomon().unwrap().phase == GnomonPhase::Burns {
        world.mechs[0].position = at - Vec3Fp::up(fp_int(10));
        world.mechs[0].velocity = Vec3Fp::ZERO;
        world.step(&[Input::default(); 2]);
        told.extend(world.events.iter().map(|event| event.kind));
        assert!(world.tick < 60 * 120, "it never fires");
    }
    told
}

/// Out of everything's way, and in plain sight of the cannon.
const OPEN: Vec3Fp = Vec3Fp::ints(1_600, UMBRA_LEVEL + 600, 2_900);

#[test]
fn the_first_shot_goes_by_and_the_next_burns_whoever_is_in_the_open() {
    let mut world = umbra(Level::Normal);
    let whole = world.mechs[0].armor;
    hold(&mut world, OPEN, 1);
    assert_eq!(world.mechs[0].armor, whole, "that one was for the ship that leads the way in");
    assert!(world.gnomon().unwrap().reaches(ESCORT));
    let told = hold(&mut world, OPEN, 2);
    assert!(told.iter().any(|kind| matches!(kind, EventKind::Burned { .. })));
    let lost: f32 = ((whole - world.mechs[0].armor) / whole).to_num();
    assert!((0.2..0.36).contains(&lost), "a shot hurts, and is not the end: {lost}");
}

#[test]
fn a_wreck_keeps_it_off_and_then_comes_apart() {
    let mut world = umbra(Level::Normal);
    let whole = world.mechs[0].armor;
    let (_, at) = world.gnomon().unwrap().shelters().next().unwrap();
    hold(&mut world, at, 1);
    let (mut shades, mut gone, mut shots) = (Vec::new(), None, 1);
    while gone.is_none() {
        assert_eq!(world.mechs[0].armor, whole, "it is dark there");
        shots += 1;
        let mut told = hold(&mut world, at, shots);
        for _ in 0..60 {
            world.step(&[Input::default(); 2]);
            told.extend(world.events.iter().map(|event| event.kind));
        }
        for kind in told {
            match kind {
                EventKind::Shaded { wreck } => shades.push(wreck),
                EventKind::WreckGone { wreck } => gone = Some(wreck),
                _ => {}
            }
        }
    }
    let wreck = gone.unwrap();
    // The first shot, which is for somebody else, may have struck it already.
    assert!(shots <= 3 && shades.iter().all(|shade| *shade == wreck), "the one nearest to the cannon takes it: {shades:?}");
    assert!(world.arena.hulks[wreck].blocks.is_empty() && world.gnomon().unwrap().shelters().all(|(other, _)| other != wreck));
}

/// As if everything up to there was done.
fn at_goal(goal: usize) -> World {
    let mut world = umbra(Level::Normal);
    let (mut pilot, mut rival) = (Pilot::new(1), Bot::new(51, 0x8000));
    while world.mission.as_ref().unwrap().goal < goal {
        // Nobody loses on the way there.
        world.mechs[0].armor = world.rig(0).body.armor_max;
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        assert!(world.tick < 60 * 400, "it never gets there");
    }
    world
}

#[test]
fn whoever_only_sits_there_is_shot_at_last() {
    let mut world = at_goal(5);
    let from = world.tick;
    while world.mission.as_ref().unwrap().outcome.is_none() {
        world.step(&[Input::default(); 2]);
        assert!((world.mechs[0].position - SEAT).length() < 40, "it stays in the seat");
    }
    assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Lost));
    let waited = (world.tick - from) / 60;
    assert!((40..50).contains(&waited), "{waited} s");
}

#[test]
fn the_beaten_rival_stays_away() {
    let mut world = at_goal(3);
    for _ in 0..60 * 20 {
        world.mechs[0].armor = Fp::from_num(2_000);
        world.step(&[Input::default(); 2]);
        assert!(!world.mechs[1].alive());
    }
}

#[test]
fn it_goes_the_same_way_every_time() {
    // The first flight that gets to the end of it, and the same once more.
    let fly = |seed| play(umbra(Level::Normal), seed);
    let (seed, first) = (1..=20).map(|seed| (seed, fly(seed))).find(|(_, (run, _))| run.won).expect("one of them wins");
    let second = fly(seed);
    assert!(first.0.ships >= 4, "{:?}", first.0);
    assert_eq!((first.1.tick, first.1.checksum()), (second.1.tick, second.1.checksum()));
}

#[test]
#[ignore = "a table for whoever changes the numbers: LEVEL=Easy, SET=\"gnomon_rests=6\", RUNS=10"]
fn how_it_goes() {
    let named = |level: &Level| std::env::var("LEVEL").is_ok_and(|name| name == format!("{level:?}"));
    let level = Level::ALL.into_iter().find(named).unwrap_or(Level::Normal);
    let runs: u32 = std::env::var("RUNS").ok().and_then(|runs| runs.parse().ok()).unwrap_or(60);
    let next = std::sync::atomic::AtomicU32::new(1);
    let all = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if seed > runs {
                        return;
                    }
                    let (run, world) = play(umbra(level), seed);
                    let armor = [0, 1].map(|mech| world.mechs[mech].armor.to_num::<i32>());
                    all.lock().unwrap().push((seed, run, world.mechs[0].position, armor));
                }
            });
        }
    });
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|(seed, ..)| *seed);
    for (seed, run, at, armor) in &all {
        let Run { won, seconds, goals, armor: left, shots, shaded, burned, rival_burned, lights, wrecks, ships, fired } = run;
        println!(
            "{seed}: {} {seconds:.0} s, goals {goals:.0?} with {left:.1?}, shots {shots:?} shaded {shaded:?} burned {burned:?} and rival \
             {rival_burned}, light {lights:?}, wrecks {wrecks}, ships {ships} in {fired}, ends {:?} at {armor:?}",
            if *won { "won" } else { "lost" },
            [at.x, at.y, at.z].map(|part| part.to_num::<i32>()),
        );
    }
    let mut won: Vec<f32> = all.iter().filter(|(_, run, ..)| run.won).map(|(_, run, ..)| run.seconds).collect();
    won.sort_by(f32::total_cmp);
    println!("won {} of {runs}, the middle one in {:?} s", won.len(), won.get(won.len() / 2));
}

#[test]
#[ignore = "where the pilot is, twice a second: SEED=3 FROM=70"]
fn one_run() {
    let number = |name: &str, or: u32| std::env::var(name).ok().and_then(|text| text.parse().ok()).unwrap_or(or);
    let (seed, from) = (number("SEED", 1), number("FROM", 0));
    let mut world = umbra(Level::Normal);
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 5 - 20);
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 400 {
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        if world.tick >= from * 60 && world.tick.is_multiple_of(30) {
            let (mech, gnomon) = (&world.mechs[0], world.gnomon().unwrap());
            println!(
                "{:.1} goal {} at {:.0?} v {:.0} {:?} {} burn {} tanks {:?} armor {:.0} energy {:.0} light {:?}",
                world.tick as f32 / 60.0,
                world.mission.as_ref().unwrap().goal,
                mech.middle(),
                mech.velocity.length(),
                gnomon.phase,
                gnomon.left,
                mech.burn_ticks,
                mech.tanks,
                mech.armor,
                mech.energy,
                world.in_its_light(mech.middle()),
            );
        }
        for event in &world.events {
            if matches!(event.kind, EventKind::Blasted { .. } | EventKind::Burned { .. } | EventKind::Destroyed { .. })
                && event.mech == 0
            {
                println!("    {:?}", event.kind);
            }
        }
    }
    println!("{:?}", world.mission.as_ref().unwrap().outcome);
}
