//! The mission through the dead fleet to the cannon, played headless.
#![allow(clippy::float_arithmetic)]

mod common;

use common::forms;
use mech_sim::{Ace, Bot, EventKind, Level, Loadout, MissionKind, Outcome, Pilot, Tuning, World, fp_int};

fn umbra(level: Level) -> World {
    let rivals = forms(Ace::Odile);
    let hermit = &rivals[rivals.len() - 1..];
    let mut world = World::for_mission(MissionKind::Umbra, tuning(), Loadout::default(), hermit[0]);
    world.expect(1..2, Ace::Odile, hermit, 0, 0);
    world.set_level(1, level);
    world
}

/// The game's numbers, but for those named in `SET`, as in `SET="gnomon_rests=6 gnomon_hurts=25"`.
fn tuning() -> Tuning {
    let mut tuning = Tuning::default();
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
    all.iter().for_each(|(seed, run, at, armor)| println!("{seed}: {run:.1?} {at:.0?} {armor:?}"));
    let mut won: Vec<f32> = all.iter().filter(|(_, run, ..)| run.won).map(|(_, run, ..)| run.seconds).collect();
    won.sort_by(f32::total_cmp);
    println!("won {} of {runs}, the middle one in {:?} s", won.len(), won.get(won.len() / 2));
}
