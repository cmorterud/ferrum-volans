//! The mission along the station, played headless.
#![allow(clippy::float_arithmetic)]

mod common;

use common::forms;
use mech_sim::{
    Ace, Bot, EventKind, Fp, Input, Level, Loadout, MissionKind, Outcome, PAIRS, Pilot, PropKind, STAYS, Tuning, World, fp_int,
};

/// With a rival who is this good.
fn breakaway(level: Level) -> World {
    let rivals = forms(Ace::Anneke);
    let mut world = World::for_mission(MissionKind::Breakaway, tuning(), Loadout::default(), rivals[0]);
    world.cast(1, Ace::Anneke, &rivals[..1], 0);
    world.set_level(1, level);
    world
}

/// The game's numbers, but for those named in `SET`, as in `SET="station_rival=60 wreck_time=90"`.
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
    /// The second that each goal was reached in, and each line was through.
    goals: Vec<f32>,
    lines: Vec<f32>,
    /// How much armor was left at each of these goals, and at the end, for both.
    armor: Vec<[f32; 2]>,
    /// Pieces of the wreck that hurt the player.
    caught: usize,
    /// How often each struck with the blade.
    strikes: [usize; 2],
    gone: usize,
}

fn play(mut world: World, seed: u32) -> (Run, World) {
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000).with_blade(100));
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 11 - 44);
    let mut run = Run::default();
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 6 {
        let left = [0, 1].map(|mech| (world.mechs[mech].armor / world.rig(mech).body.armor_max).to_num());
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        let now = world.tick as f32 / 60.0;
        for event in &world.events {
            match event.kind {
                EventKind::GoalReached { .. } => {
                    run.goals.push(now);
                    run.armor.push(left);
                }
                EventKind::CutThrough { .. } => run.lines.push(now),
                EventKind::Blasted { .. } if event.mech == 0 && run.goals.len() == 2 => run.caught += 1,
                EventKind::BladeSwung { .. } => run.strikes[usize::from(event.mech).min(1)] += 1,
                _ => {}
            }
        }
        run.seconds = now;
        if world.mission.as_ref().unwrap().outcome.is_some() {
            run.armor.push(left);
        }
    }
    run.won = world.mission.as_ref().unwrap().outcome == Some(Outcome::Won);
    run.gone = world.rend().unwrap().gone;
    (run, world)
}

#[test]
fn a_blade_that_flies_low_along_the_line_goes_into_it() {
    let mut world = breakaway(Level::Hard);
    let mut pilot = Pilot::new(3);
    let (mut bites, mut fastest) = (0, Fp::ZERO);
    while world.mission.as_ref().unwrap().goal == 0 {
        let input = pilot.think(&world);
        world.step(&[input, Input::default()]);
        bites += world.events.iter().filter(|event| matches!(event.kind, EventKind::BladeBites { seam: 0 })).count();
        if let Some(drag) = world.rend().unwrap().drags[0] {
            let mech = &world.mechs[0];
            let off = mech.middle() - world.seams()[0].at(drag.at);
            fastest = fastest.max(mech.velocity.length());
            assert!(off.y < 70 && off.x.abs() < 60, "{off:?}");
        }
        assert!(world.tick < 60 * 60, "it never got through: {:?} {:?}", world.rend().unwrap().cut, world.mechs[0].position);
    }
    println!("{} s, {bites} bites, at most {fastest} m/s", world.tick / 60);
    assert!(bites >= 1 && fastest > 220, "{bites} bites, at most {fastest}");
    assert_eq!(world.rend().unwrap().cut[0], u64::MAX);
    // What fed the guns on its back is cut, and what stood beside it is gone.
    let down = world.fixtures().iter().filter(|fixture| !fixture.standing()).count();
    let tanks = world.arena.props().iter().zip(&world.props).filter(|(prop, state)| prop.kind == PropKind::Tank && state.broken);
    assert!(down >= 6 && tanks.count() >= 30, "{down} guns are out");
}

#[test]
#[ignore = "a table for whoever changes the numbers: LEVEL=Easy, SET=\"station_rival=60\", RUNS=10"]
fn how_it_goes() {
    let named = |level: &Level| std::env::var("LEVEL").is_ok_and(|name| name == format!("{level:?}"));
    let level = Level::ALL.into_iter().find(named).unwrap_or(Level::Hard);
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
                    let run = play(breakaway(level), seed).0;
                    all.lock().unwrap().push((seed, run));
                }
            });
        }
    });
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|(seed, _)| *seed);
    all.iter().for_each(|(seed, run)| println!("{seed}: {run:.1?}"));
    println!("won {} of {runs}", all.iter().filter(|(_, run)| run.won).count());
}
