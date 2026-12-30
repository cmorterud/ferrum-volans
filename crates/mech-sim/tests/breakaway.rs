//! The mission along the station, played headless.
#![allow(clippy::float_arithmetic)]

mod common;

use common::forms;
use mech_sim::{
    Ace, Bot, Buttons, EventKind, Fp, HALYARD_LEVEL, Input, LEGS, Level, Loadout, MissionKind, Outcome, PAIRS, Pilot, PropKind,
    STAYS, Strikes, Tuning, Vec3Fp, Weapon, World, fp_int,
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

/// Flies a mech that begins at this place with this input, against a rival who stays away, and gives the tick that its
/// blade bites in and the lines it goes along from then on.
fn beginning_at(
    at: Vec3Fp,
    going: Vec3Fp,
    seconds: u32,
    input: impl Fn(&World) -> Input,
) -> (Option<u32>, Vec<(usize, u32)>, World) {
    let mut world = breakaway(Level::Easy);
    let mech = &mut world.mechs[0];
    (mech.position, mech.velocity, mech.burn_ticks) = (at, going, 0);
    world.mechs[1].armor = Fp::ZERO;
    let (mut bites, mut legs) = (None, Vec::<(usize, u32)>::new());
    for _ in 0..seconds * 60 {
        let input = input(&world);
        world.step(&[input, Input::default()]);
        if let Some(drag) = world.rend().unwrap().drags[0] {
            bites = bites.or(Some(world.tick));
            if legs.last().is_none_or(|(leg, _)| *leg != drag.seam) {
                legs.push((drag.seam, world.tick));
            }
        }
    }
    (bites, legs, world)
}

#[test]
fn the_metal_takes_a_blade_that_is_only_near_the_line() {
    let line = breakaway(Level::Easy).seams()[0];
    // Beside it, over it, in front of it, or going the wrong way: without a dash, an afterburner or any other key.
    let places = [
        (Vec3Fp::ints(90, 60, 60), Vec3Fp::ZERO),
        (Vec3Fp::ints(-60, 130, 200), Vec3Fp::ints(0, 0, -100)),
        (Vec3Fp::ints(0, 40, -110), Vec3Fp::ints(0, 0, -200)),
        (Vec3Fp::ints(-120, 60, 40), Vec3Fp::ints(-60, 0, 60)),
    ];
    for (off, going) in places {
        // Whatever it looks at.
        for yaw in [0, 0x4000, 0x8000] {
            let at = line.from + Vec3Fp { z: -off.z, ..off };
            let (bites, legs, world) = beginning_at(at, going, 3, |_| Input { yaw, ..Input::default() });
            assert!(bites.is_some_and(|tick| tick < 90), "from {off:?}: {bites:?}, {:?}", world.mechs[0].position);
            assert_eq!(legs[0].0, 0);
            assert!(world.rend().unwrap().whole_from(0) > Fp::lit("0.2"), "it cuts from the beginning");
        }
    }
}

#[test]
fn a_blade_winds_round_the_arm_and_nobody_loses_it_at_a_bend() {
    let from = breakaway(Level::Easy).seams()[0].from + Vec3Fp::ints(0, 40, 100);
    // Somebody who doesn't touch anything.
    let (_, legs, world) = beginning_at(from, Vec3Fp::ZERO, 25, |_| Input::default());
    assert!((0..LEGS).all(|leg| legs.iter().any(|(there, _)| *there == leg)), "{legs:?}");
    let through = world.rend().unwrap();
    assert!(through.cut[..LEGS].iter().all(|cut| *cut == u64::MAX));
    // What fed the guns on its back is cut, and what stood beside it is gone.
    let down = world.fixtures().iter().filter(|fixture| !fixture.standing()).count();
    let tanks = world.arena.props().iter().zip(&world.props).filter(|(prop, state)| prop.kind == PropKind::Tank && state.broken);
    let tanks = tanks.count();
    assert!(down >= 3 && tanks >= 12, "{down} guns are out, {tanks} tanks");
}

#[test]
fn nobody_is_left_inside_of_the_hull_at_an_edge() {
    // Over an edge the blade takes its mech straight through what stands out there. Whatever ends that has to wait until it is over.
    for (button, late) in
        [Buttons::RIGHT_HAND, Buttons::JUMP].into_iter().flat_map(|button| (0..8).map(move |late| (button, late)))
    {
        let mut world = breakaway(Level::Easy);
        world.mechs[1].armor = Fp::ZERO;
        let (mut edges, mut on_its_way) = (0, 0);
        for tick in 0..30 * 60 {
            let hops = world.rend().unwrap().drags[0].is_some_and(|drag| drag.hops.is_some());
            on_its_way = if hops { on_its_way + 1 } else { 0 };
            edges += usize::from(on_its_way == 1);
            let buttons = if on_its_way == late + 1 { button } else { Buttons::default() };
            world.step(&[Input { buttons, ..Input::default() }, Input::default()]);
            let (at, by) = (world.mechs[0].middle(), fp_int(2));
            let within = |at: Fp, min: Fp, max: Fp| at > min + by && at < max - by;
            let around = |block: &&mech_sim::Solid| {
                let (min, max) = (block.min, block.max);
                within(at.x, min.x, max.x) && within(at.y, min.y, max.y) && within(at.z, min.z, max.z)
            };
            let block = world.solids().find(around).filter(|_| world.rend().unwrap().drags[0].is_none());
            assert!(block.is_none(), "{button:?} after {late} ticks leaves it at {at:?} in {block:?}, at tick {tick}");
        }
        assert!(edges > 0, "it never got to an edge");
    }
}

#[test]
fn whoever_steers_into_the_bends_gets_through_sooner() {
    let through = |steers: bool| {
        let mut world = breakaway(Level::Easy);
        world.mechs[1].armor = Fp::ZERO;
        let mut pilot = Pilot::new(3);
        while world.mission.as_ref().unwrap().goal == 0 {
            let held = world.rend().unwrap().drags[0].is_some();
            // Once it is in there, the other one looks straight up.
            let away = Input { pitch: if held { 0x3C00 } else { 0 }, ..Input::default() };
            let input = if steers { pilot.think(&world) } else { away };
            world.step(&[input, Input::default()]);
            assert!(world.tick < 60 * 40, "it never got through: {:?}", world.rend().unwrap().drags);
        }
        world.tick as f32 / 60.0
    };
    let (steered, dragged) = (through(true), through(false));
    println!("{steered:.1} s, and {dragged:.1} s without");
    assert!((11.0..17.0).contains(&steered) && dragged > steered + 1.0 && dragged < 24.0, "{steered} and {dragged} s");
}

#[test]
fn the_button_that_climbs_gets_a_blade_out() {
    let mut world = breakaway(Level::Easy);
    world.mechs[1].armor = Fp::ZERO;
    let held = |world: &World| world.rend().unwrap().drags[0].is_some();
    while !held(&world) {
        world.step(&[Input::default(); 2]);
    }
    (0..60).for_each(|_| world.step(&[Input::default(); 2]));
    assert!(held(&world));
    world.step(&[Input { buttons: Buttons::JUMP, ..Input::default() }, Input::default()]);
    let from = world.tick;
    while !held(&world) {
        world.step(&[Input::default(); 2]);
        assert!(world.tick < from + 60 * 6, "it is drawn back to it");
    }
    assert!(world.tick > from + 60, "after {} ticks", world.tick - from);
}

#[test]
fn the_rival_keeps_ahead_of_the_blade_and_strikes_at_whoever_holds_it() {
    for level in Level::ALL {
        let mut world = breakaway(level);
        world.set_strikes(Strikes::Parry);
        let (mut rival, mut strikes, mut near, mut cutting, mut hits) = (Bot::new(9, 0x8000).with_blade(100), 0, 0, 0, 0);
        while world.mission.as_ref().unwrap().goal == 0 {
            let input = rival.think(&world, 1);
            world.step(&[Input::default(), input]);
            let far = (world.mechs[1].position - world.mechs[0].position).length();
            cutting += u32::from(world.rend().unwrap().drags[0].is_some());
            near += u32::from(far < 150);
            strikes +=
                world.events.iter().filter(|event| event.mech == 1 && matches!(event.kind, EventKind::BladeSwung { .. })).count();
            hits += world
                .events
                .iter()
                .filter(|event| event.mech == 0 && matches!(event.kind, EventKind::Hit { weapon: Weapon::Blade, .. }))
                .count();
            assert!(world.tick < 60 * 60, "{level:?}: it never got through");
        }
        println!(
            "{level:?}: {strikes} strikes, {hits} hits, near for {near} of {cutting} ticks, {:.1} s",
            world.tick as f32 / 60.0
        );
        assert!(strikes >= 2 && near * 2 > cutting, "{level:?}: {strikes} strikes, near for {near} of {cutting}");
    }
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
    assert!(went[2].1 <= 60 * 16, "two pieces go within a quarter of a minute: {went:?}");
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
