//! The mission along the station, played headless.
#![allow(clippy::float_arithmetic)]

mod common;

use common::forms;
use mech_sim::{
    Ace, Bot, Buttons, EventKind, Fp, HALYARD_LEVEL, Input, LEGS, Level, Loadout, MissionKind, Outcome, PAIRS, Pilot, PropKind,
    STAYS, Tuning, Vec3Fp, Weapon, World, fp_int,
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
    /// How often they were hit with one, and how often that was caught.
    hits: [usize; 2],
    blocked: [usize; 2],
    gone: usize,
    /// The share of the time on the wreck in which each of them was close to it.
    aboard: [f32; 2],
}

fn play(mut world: World, seed: u32) -> (Run, World) {
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000).with_blade(100));
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 6 - 24);
    let (mut run, mut wreck) = (Run::default(), 0.0);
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
                EventKind::Hit { weapon: Weapon::Blade, .. } => run.hits[event.mech.min(1)] += 1,
                EventKind::Blocked { .. } => run.blocked[event.mech.min(1)] += 1,
                EventKind::BladeSwung { .. } => run.strikes[event.mech.min(1)] += 1,
                _ => {}
            }
        }
        run.seconds = now;
        if run.goals.len() == 2 {
            wreck += 1.0;
            for (aboard, mech) in run.aboard.iter_mut().zip(&world.mechs) {
                let near = world.standing_sections().filter(|(.., whole)| *whole).flat_map(|(_, section, _)| section.solids());
                let near = near.map(|solid| (solid.closest(mech.middle()) - mech.middle()).length());
                *aboard += f32::from(u8::from(near.min().is_some_and(|near| near < 110)));
            }
        }
        if world.mission.as_ref().unwrap().outcome.is_some() {
            run.armor.push(left);
        }
    }
    run.won = world.mission.as_ref().unwrap().outcome == Some(Outcome::Won);
    run.aboard = run.aboard.map(|ticks| ticks / f32::max(wreck, 1.0));
    run.gone = world.rend().unwrap().gone;
    (run, world)
}

#[test]
fn a_blade_that_flies_low_along_the_line_winds_round_the_arm_with_it() {
    let mut world = breakaway(Level::Hard);
    let mut pilot = Pilot::new(3);
    let (mut fastest, mut slowest, mut legs) = (Fp::ZERO, fp_int(1_000), Vec::new());
    while world.mission.as_ref().unwrap().goal == 0 {
        let input = pilot.think(&world);
        world.step(&[input, Input::default()]);
        if let Some(drag) = world.rend().unwrap().drags[0] {
            let mech = &world.mechs[0];
            let seam = &world.seams()[drag.seam];
            let off = mech.middle() - seam.at(drag.at);
            (fastest, slowest) = (fastest.max(mech.velocity.length()), slowest.min(mech.velocity.length()));
            assert!(off.length() < 95, "{off:?} from {drag:?}");
            if legs.last().is_none_or(|(leg, _)| *leg != drag.seam) {
                legs.push((drag.seam, world.tick as f32 / 60.0));
            }
        }
        assert!(world.tick < 60 * 120, "it never got through: {:?} {:?}", world.rend().unwrap().cut, world.mechs[0].position);
    }
    println!("{} s, {legs:.1?}, {slowest} to {fastest} m/s", world.tick / 60);
    assert!(slowest > 180 && fastest > 220, "{slowest} to {fastest}");
    assert!((0..LEGS).all(|leg| legs.iter().any(|(there, _)| *there == leg)), "{legs:?}");
    assert!(world.rend().unwrap().cut[..LEGS].iter().all(|cut| *cut == u64::MAX));
    // What fed the guns on its back is cut, and what stood beside it is gone.
    let down = world.fixtures().iter().filter(|fixture| !fixture.standing()).count();
    let tanks = world.arena.props().iter().zip(&world.props).filter(|(prop, state)| prop.kind == PropKind::Tank && state.broken);
    assert!(down >= 6 && tanks.count() >= 30, "{down} guns are out");
}

/// The lines that somebody gets to who dashes along the first one and then looks so many degrees to the right.
fn at_the_first_bend(right: i32) -> Vec<usize> {
    let mut world = breakaway(Level::Easy);
    let from = world.seams()[0].at(world.seams()[0].length() - fp_int(400));
    let way = world.seams()[0].heads(true);
    let mech = &mut world.mechs[0];
    mech.position = from + Vec3Fp::ints(0, 8, 0);
    mech.velocity = way.scaled(fp_int(230));
    let mut legs = Vec::new();
    for tick in 0..60 * 4 {
        let yaw = if tick < 60 { 0 } else { (-right * 65_536 / 360) as u16 };
        world.step(&[Input { yaw, move_forward: 127, buttons: Buttons::QUICK_BOOST, ..Input::default() }, Input::default()]);
        legs.extend(world.rend().unwrap().drags[0].map(|drag| drag.seam));
    }
    legs.dedup();
    legs
}

#[test]
fn a_bend_takes_whoever_looks_there_and_lets_the_others_go() {
    assert_eq!(at_the_first_bend(0), [0]);
    let turned = at_the_first_bend(45);
    assert!(turned.starts_with(&[0, 1, 2, 3]), "{turned:?}");
}

/// Plays until the arm is free.
fn adrift() -> World {
    let mut world = breakaway(Level::Easy);
    let mut pilot = Pilot::new(3);
    while world.rend().unwrap().parted.is_none() {
        let input = pilot.think(&world);
        world.step(&[input, Input::default()]);
        assert!(world.tick < 60 * 120, "it holds: {:?}", world.rend().unwrap().cut);
    }
    world
}

#[test]
fn the_arm_floats_off_and_goes_to_pieces_from_its_crown() {
    let mut world = adrift();
    let whole = |world: &World| -> Vec<bool> { world.standing_sections().map(|(.., whole)| whole).collect() };
    let left = whole(&world);
    // All but the four walls of the neck, which fly apart.
    const WHOLE: usize = STAYS - 4;
    assert!(left[..WHOLE].iter().all(|whole| *whole), "the arm is whole: {left:?}");
    assert!(left.len() > STAYS && left[WHOLE..].iter().all(|whole| !whole), "the rest is gone: {left:?}");
    assert!(world.fixtures().iter().all(|gun| !gun.standing() || !gun.kind.is_gun()), "nothing shoots any more");
    // Where nothing goes off.
    let from = world.tick;
    let mut went = Vec::new();
    while world.mission.as_ref().unwrap().outcome.is_none() {
        for (index, mech) in world.mechs.iter_mut().enumerate() {
            mech.position = Vec3Fp::ints(-300 + index as i32 * 600, HALYARD_LEVEL + 480, 0);
        }
        world.step(&[Input::default(); 2]);
        for event in &world.events {
            if let EventKind::BrokeAway { section } = event.kind {
                went.push((section, world.tick - from));
            }
        }
        assert!(world.tick - from < 60 * 600, "it never ends");
    }
    println!("{went:?}");
    assert_eq!(went.iter().map(|(section, _)| *section).collect::<Vec<_>>(), (0..(PAIRS - 1) * 2).collect::<Vec<_>>());
    assert!(went.chunks(2).all(|pair| pair[0].1 == pair[1].1), "both halves at once");
    // The last one takes everybody with it.
    assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Lost));
    assert_eq!(whole(&world)[..WHOLE].iter().filter(|whole| !**whole).count(), (PAIRS - 1) * 2);
    assert!(world.arm_goes().is_some());
}

#[test]
fn whoever_stays_on_a_piece_that_goes_is_hurt() {
    let mut world = adrift();
    let on_it = world.standing_sections().next().unwrap().1.at;
    let mut hurt = [false; 2];
    while world.rend().unwrap().gone == 0 {
        world.mechs[0].position = Vec3Fp::ints(0, HALYARD_LEVEL + 90, 0) + Vec3Fp::new(Fp::ZERO, Fp::ZERO, on_it.z);
        world.mechs[1].position = Vec3Fp::ints(0, HALYARD_LEVEL + 480, 0);
        world.step(&[Input::default(); 2]);
        for event in world.events.iter().filter(|event| matches!(event.kind, EventKind::Blasted { .. })) {
            hurt[event.mech] = true;
        }
    }
    assert_eq!(hurt, [true, false]);
}

#[test]
fn it_goes_the_same_way_every_time() {
    let (first, second) = std::thread::scope(|scope| {
        let runs = [0; 2].map(|_| scope.spawn(|| play(breakaway(Level::Hard), 2).1));
        let [first, second] = runs.map(|run| run.join().unwrap());
        (first, second)
    });
    assert!(first.rend().unwrap().parted.is_some(), "it gets as far as the wreck");
    assert_eq!((first.tick, first.checksum()), (second.tick, second.checksum()));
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
