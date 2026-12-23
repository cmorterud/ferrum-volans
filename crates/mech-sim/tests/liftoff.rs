//! The rocket launch, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Bot, EventKind, Fp, Input, Loadout, MissionKind, Outcome, Pilot, Slot, Step, Tuning, Vec3Fp, World, fp_int};

fn liftoff() -> World {
    World::for_mission(MissionKind::Liftoff, Tuning::default(), Loadout::default(), Loadout::default())
}

/// How one run went: the tick that each goal was reached in and what the rocket had left by then, how often the
/// player fell, and the world at the end.
struct Run {
    goals: Vec<(u32, i32)>,
    falls: usize,
    world: World,
}

fn play(seed: u32, mech: Loadout) -> Run {
    let mut world = World::for_mission(MissionKind::Liftoff, Tuning::default(), mech, Loadout::default());
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 11 - 44);
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    let (mut goals, mut falls) = (Vec::new(), 0);
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 6 {
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        for event in &world.events {
            match event.kind {
                EventKind::GoalReached { .. } => goals.push((world.tick, world.rocket().unwrap().hull.to_num())),
                EventKind::Backwash { .. } if event.mech == 0 => falls += 1,
                _ => {}
            }
        }
    }
    Run { goals, falls, world }
}

fn made_of(items: &[(Slot, &str)]) -> Loadout {
    let mut loadout = Loadout::default();
    items.iter().for_each(|(slot, id)| loadout.set(*slot, id).unwrap());
    loadout
}

/// The default mech, the heaviest, the lightest, one with guns that shoot straight and one with a cannon for
/// both hands.
fn mechs() -> [(&'static str, Loadout); 5] {
    let heavy = [
        (Slot::Torso, "rampart"),
        (Slot::Arms, "stonemason"),
        (Slot::Legs, "buttress"),
        (Slot::Engines, "thunderhead"),
        (Slot::RightHand, "daybreaker"),
        (Slot::Shoulders, "monsoon"),
        (Slot::LeftHand, "landslide"),
    ];
    let light = [(Slot::Torso, "crucible"), (Slot::Legs, "heron"), (Slot::Engines, "dragonfly")];
    [
        ("default", Loadout::default()),
        ("heavy", made_of(&heavy)),
        ("light", made_of(&light)),
        ("guns", made_of(&[(Slot::RightHand, "bellringer"), (Slot::LeftHand, "millstone")])),
        ("both hands", made_of(&[(Slot::RightHand, "daybreaker")])),
    ]
}

#[test]
#[ignore = "prints how sixty runs with each mech go, to balance by"]
fn how_it_goes() {
    std::thread::scope(|scope| {
        for (name, mech) in mechs() {
            scope.spawn(move || {
                let runs: Vec<Run> = (1..=60).map(|seed| play(seed, mech)).collect();
                let mission = |run: &Run| run.world.mission.clone().unwrap();
                let won = runs.iter().filter(|run| mission(run).outcome == Some(Outcome::Won)).count();
                let mut lost_in = [0; 6];
                let mut rockets = 0;
                for run in runs.iter().filter(|run| mission(run).outcome != Some(Outcome::Won)) {
                    lost_in[mission(run).goal] += 1;
                    rockets += usize::from(run.world.rocket().unwrap().hull == 0);
                }
                let mut lines = vec![format!("{name}: won {won}, lost in {lost_in:?}, {rockets} of those with the rocket")];
                for goal in 0..6 {
                    let mut took: Vec<u32> = runs
                        .iter()
                        .filter_map(|run| {
                            let before = if goal == 0 { 0 } else { run.goals.get(goal - 1)?.0 };
                            Some((run.goals.get(goal)?.0 - before) / 60)
                        })
                        .collect();
                    let mut hull: Vec<i32> = runs.iter().filter_map(|run| Some(run.goals.get(goal)?.1)).collect();
                    took.sort_unstable();
                    hull.sort_unstable();
                    if let (Some(first), Some(last)) = (took.first(), took.last()) {
                        let (half, low) = (took[took.len() / 2], hull[hull.len() / 10]);
                        lines.push(format!(
                            "  goal {goal}: {} runs, {first} to {half} to {last} s, hull {low} to {} to {}",
                            took.len(),
                            hull[hull.len() / 2],
                            hull[hull.len() - 1]
                        ));
                    }
                }
                let falls: usize = runs.iter().map(|run| run.falls).sum();
                lines.push(format!("  fell {falls} times"));
                println!("{}", lines.join("\n"));
            });
        }
    });
}

fn goal(world: &World) -> usize {
    world.mission.as_ref().unwrap().goal
}

fn outcome(world: &World) -> Option<Outcome> {
    world.mission.as_ref().unwrap().outcome
}

/// Leaves the player where it is, and unhurt, for this many ticks.
fn idle(world: &mut World, count: u32, mut each: impl FnMut(&World)) {
    for _ in 0..count {
        world.mechs[0].armor = fp_int(2_000);
        world.step(&[Input::default(); 2]);
        each(world);
    }
}

/// On the rocket on its way up, with the goals before that behind it.
fn on_the_way_up() -> World {
    let mut world = liftoff();
    let hold = world.tuning.hold_time.to_num::<u32>() * 60 + 5;
    idle(&mut world, hold, |_| {});
    world.mechs[0].position = Vec3Fp::ints(0, 152, 118);
    world.mechs[0].velocity = Vec3Fp::ZERO;
    while goal(&world) < 2 {
        idle(&mut world, 1, |_| {});
        assert!(world.tick < 60 * 120, "it never lifts off");
    }
    world
}

#[test]
fn every_kind_of_mech_can_win() {
    std::thread::scope(|scope| {
        for (name, mech) in mechs() {
            scope.spawn(move || {
                let won = (1..=8).map(|seed| play(seed, mech)).find(|run| outcome(&run.world) == Some(Outcome::Won));
                let run = won.unwrap_or_else(|| panic!("{name} never wins"));
                assert_eq!(run.goals.len(), MissionKind::Liftoff.goals().len(), "{name}");
                assert!(run.world.rocket().unwrap().hull > 0, "{name}");
            });
        }
    });
}

#[test]
fn a_rocket_that_nobody_defends_is_lost_and_doesnt_leave_without_the_player() {
    let mut world = liftoff();
    let far = world.mechs[0].position + Vec3Fp::ints(0, 0, 500);
    while outcome(&world).is_none() {
        world.mechs[0].position = far;
        idle(&mut world, 1, |_| {});
        assert!(goal(&world) < 2, "it left without the player");
        assert!(world.tick < 60 * 60 * 5, "nothing ever comes of it");
    }
    assert_eq!(outcome(&world), Some(Outcome::Lost));
    assert_eq!(world.rocket().unwrap().hull, 0);
}

#[test]
fn whoever_falls_off_is_thrown_back_up() {
    let mut world = on_the_way_up();
    world.mechs[0].position = Vec3Fp::ints(0, 120, 240);
    let mut thrown = false;
    let mut back = false;
    idle(&mut world, 60 * 12, |world| {
        thrown |= world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::Backwash { .. }));
        back |= thrown && world.mechs[0].grounded && world.mechs[0].position.y >= 148;
    });
    assert!(thrown, "it fell for good");
    assert!(back, "it never got back on a deck");
}

#[test]
fn the_ground_is_gone_once_it_lifts_off() {
    let mut world = on_the_way_up();
    idle(&mut world, 5, |_| {});
    let launch = world.rocket().unwrap();
    assert!(launch.lifted.is_some() && launch.height(world.tick + 600) > launch.height(world.tick + 60));
    let goals = MissionKind::Liftoff.goals();
    assert_eq!(
        goals.iter().filter_map(|goal| goal.step).collect::<Vec<_>>(),
        [Step::Ignites, Step::LiftsOff, Step::DropsBoosters, Step::Floats]
    );
    // Nobody who was down there comes along.
    let first = world.first_fixture();
    assert!((2..first).all(|unit| !world.unit(unit).alive || world.unit(unit).position.y > Fp::ZERO));
}

#[test]
fn it_goes_the_same_way_again_from_any_moment() {
    let mut world = liftoff();
    let (mut pilot, mut rival) = (Pilot::new(3), Bot::new(53, 0x8000));
    let mut saved = Vec::new();
    let mut sums = Vec::new();
    while outcome(&world).is_none() && world.tick < 60 * 240 {
        if world.tick.is_multiple_of(1_500) {
            saved.push((world.clone(), pilot.clone(), rival.clone()));
        }
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        sums.push(world.checksum());
    }
    assert!(goal(&world) >= 4, "the run is too short to say much");
    std::thread::scope(|scope| {
        for (mut world, mut pilot, mut rival) in saved {
            let sums = &sums;
            scope.spawn(move || {
                for _ in 0..1_700.min(sums.len() - world.tick as usize) {
                    let inputs = [pilot.think(&world), rival.think(&world, 1)];
                    world.step(&inputs);
                    assert_eq!(world.checksum(), sums[world.tick as usize - 1], "tick {}", world.tick);
                }
            });
        }
    });
}
