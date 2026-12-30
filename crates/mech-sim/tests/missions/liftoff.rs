//! The rocket launch, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Bot, Buttons, EventKind, FixtureKind, Fp, Input, Level, Loadout, MissionKind, Outcome, Pilot, Slot, Step, TroopKind, Tuning,
    Vec3Fp, Weapon, World, fp_int,
};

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
    play_at(Level::Hard, seed, mech)
}

fn play_at(level: Level, seed: u32, mech: Loadout) -> Run {
    let mut world = World::for_mission(MissionKind::Liftoff, Tuning::default(), mech, Loadout::default());
    world.set_mission_level(level);
    world.set_level(1, level);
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

/// The seven that nobody builds. Most have one gun.
fn ready_made() -> [(&'static str, Loadout); 7] {
    ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"].map(|name| {
        let mut loadout = Loadout::default();
        let parts = [
            (Slot::Head, "head"),
            (Slot::Torso, "torso"),
            (Slot::Arms, "arms"),
            (Slot::Legs, "legs"),
            (Slot::Engines, "engines"),
            (Slot::RightHand, "gun"),
        ];
        parts.iter().for_each(|(slot, part)| loadout.set(*slot, &format!("{name}_{part}")).unwrap());
        loadout.set(Slot::Shoulders, "bare").unwrap();
        (name, loadout)
    })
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
                let mut lost_in = [0; 8];
                let mut rockets = 0;
                for run in runs.iter().filter(|run| mission(run).outcome != Some(Outcome::Won)) {
                    lost_in[mission(run).goal] += 1;
                    rockets += usize::from(run.world.rocket().unwrap().hull == 0);
                }
                let mut lines = vec![format!("{name}: won {won}, lost in {lost_in:?}, {rockets} of those with the rocket")];
                for goal in 0..8 {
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

/// The rocket has left and the player still stands in front of its pad.
fn left_behind() -> World {
    let mut world = liftoff();
    while goal(&world) < 3 {
        idle(&mut world, 1, |_| {});
        assert!(world.tick < 60 * 120, "it never lifts off");
    }
    world
}

/// On the rocket on its way up, with the goals before that behind it.
fn on_the_way_up() -> World {
    let mut world = left_behind();
    world.mechs[0].position = Vec3Fp::ints(0, 190, 160);
    world.mechs[0].velocity = Vec3Fp::ZERO;
    idle(&mut world, 120, |_| {});
    assert_eq!(goal(&world), 4);
    world
}

#[test]
fn it_leaves_early_once_nobody_is_left_to_stop_it() {
    let mut world = liftoff();
    while goal(&world) < 2 {
        idle(&mut world, 1, |_| {});
    }
    let begun = world.tick;
    idle(&mut world, 200, |_| {});
    let spotter = world.fixtures().iter().position(|fixture| fixture.kind == FixtureKind::Spotter).unwrap();
    world.mission.as_mut().unwrap().fixtures[spotter].armor = Fp::ZERO;
    let shot = world.tick;
    while goal(&world) == 2 {
        idle(&mut world, 1, |_| {});
    }
    let took = (world.tick - shot) / 60;
    println!("{took} s after that");
    assert!((6..8).contains(&took) && world.rocket().unwrap().ignited.is_some_and(|tick| tick > shot));
    assert!(world.tick - begun < 60 * 11);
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
fn every_ready_made_mech_can_win_on_normal() {
    std::thread::scope(|scope| {
        for (name, mech) in ready_made() {
            scope.spawn(move || {
                let runs = (1..=8).map(|seed| play_at(Level::Normal, seed, mech));
                let won = runs.filter(|run| outcome(&run.world) == Some(Outcome::Won)).count();
                assert!(won >= 5, "{name} wins {won} of 8");
            });
        }
    });
}

#[test]
fn a_rocket_that_nobody_defends_is_lost() {
    let mut world = liftoff();
    // Three attacks that nobody stops cost it most of its hull, and the next few hits the rest.
    let mut before = world.rocket().unwrap().hull;
    let whole = before;
    for attack in 0..3 {
        while goal(&world) == attack && outcome(&world).is_none() {
            idle(&mut world, 1, |_| {});
        }
        let left = world.rocket().unwrap().hull;
        assert!(left < before + world.tuning.rocket_repair, "attack {attack} does it no harm");
        before = left;
    }
    assert!(before < whole / 2, "{before} left");
}

#[test]
fn the_rocket_leaves_without_the_player_and_waits_for_them_once() {
    let mut world = left_behind();
    let from = world.mechs[0].position;
    let mut held_back = Vec::new();
    let mut before = world.mechs[0].position.y;
    while outcome(&world).is_none() {
        idle(&mut world, 1, |_| {});
        let (me, launch) = (&world.mechs[0], world.rocket().unwrap());
        // They stand on the ground that it leaves, and see it go.
        assert!((me.position.flat() - from.flat()).length() < 160, "tick {}", world.tick);
        assert!(me.position.y <= before + fp_int(1));
        before = me.position.y;
        if world.events.iter().any(|event| event.kind == EventKind::HeldBack) {
            held_back.push((world.tick, launch.speed));
        }
        assert!(world.tick < 60 * 180, "nothing ever comes of it");
    }
    assert_eq!(held_back.len(), 1);
    let (tick, speed) = held_back[0];
    assert!(speed >= 250 && tick > world.rocket().unwrap().lifted.unwrap() + 60 * 10);
    assert_eq!(outcome(&world), Some(Outcome::Lost));
    assert!(world.rocket().unwrap().hull > 0, "it is gone, not broken");
}

/// Somebody who stands about for so long before they go after it.
fn chase_after(seconds: u32) -> World {
    let mut world = left_behind();
    idle(&mut world, seconds * 60, |_| {});
    let mut pilot = Pilot::new(1);
    while goal(&world) == 3 && outcome(&world).is_none() {
        let inputs = [pilot.think(&world), Input::default()];
        world.step(&inputs);
        assert!(world.tick < 60 * 180);
    }
    world
}

#[test]
fn whoever_goes_after_it_at_once_catches_it_and_whoever_dawdles_has_a_second_try() {
    for (seconds, missed) in [(4, false), (7, false), (12, true)] {
        let mut world = chase_after(seconds);
        assert_eq!((goal(&world), outcome(&world)), (4, None), "after {seconds} s");
        assert_eq!(world.rocket().unwrap().missed.is_some(), missed, "after {seconds} s");
        // They land on it, and stay there.
        idle(&mut world, 60 * 3, |_| {});
        let me = &world.mechs[0];
        assert!(me.grounded && world.rocket().unwrap().aboard(me.position, 150), "{:?} after {seconds} s", me.position);
    }
}

/// Not everybody flies ahead of it: this one always looks at the deck that they want to be on.
#[test]
fn whoever_flies_straight_at_it_catches_it_too() {
    for seconds in [4, 6, 11] {
        let mut world = left_behind();
        idle(&mut world, seconds * 60, |_| {});
        let begun = world.tick;
        while goal(&world) == 3 && outcome(&world).is_none() {
            let me = &world.mechs[0];
            let at = [me.position.x, me.position.y, me.position.z].map(|part| part.to_num::<f64>());
            let out = at[0].hypot(at[2]).max(1.0);
            let way = [at[0] / out * 140.0 - at[0], 175.0 - at[1], at[2] / out * 140.0 - at[2]];
            let turns = |angle: f64| (angle / std::f64::consts::TAU * 65_536.0) as i32;
            let (yaw, pitch) = (turns((-way[0]).atan2(-way[2])) as u16, turns(way[1].atan2(way[0].hypot(way[2]))) as i16);
            let holds = me.burn_ticks == 0 && me.charge < 1;
            let buttons = if holds { Buttons::AFTERBURNER } else { Buttons::default() };
            world.step(&[Input { yaw, pitch, buttons, move_forward: 127, ..Input::default() }, Input::default()]);
        }
        let took = (world.tick - begun) / 60;
        assert_eq!((goal(&world), outcome(&world)), (4, None), "after {seconds} s");
        println!("after {seconds} s: {took} s, {}", world.rocket().unwrap().missed.is_some());
        assert!(took < 18, "after {seconds} s it takes {took} s");
    }
}

#[test]
fn nobody_hangs_under_a_corner_of_its_deck() {
    for (x, z) in [(-140, -101), (140, 101), (125, -125), (-101, 140)] {
        let mut world = left_behind();
        idle(&mut world, 4 * 60, |_| {});
        world.mechs[0].position = Vec3Fp::ints(x, 60, z);
        let (begun, mut pilot) = (world.tick, Pilot::new(1));
        while goal(&world) == 3 {
            assert!(world.tick - begun < 60 * 20, "from {x}, {z} it is still at {:?}", world.mechs[0].position);
            let inputs = [pilot.think(&world), Input::default()];
            world.step(&inputs);
        }
        assert_eq!(goal(&world), 4);
    }
}

#[test]
fn the_beam_from_space_goes_astray_without_whoever_shows_it_the_way() {
    let burnt = |shown: bool| {
        let mut world = liftoff();
        while goal(&world) < 2 {
            idle(&mut world, 1, |_| {});
        }
        let hull = world.rocket().unwrap().hull;
        let spotter = world.fixtures().iter().position(|fixture| fixture.kind == FixtureKind::Spotter).unwrap();
        let mut nearest = Fp::MAX;
        while goal(&world) == 2 {
            let fixtures = &mut world.mission.as_mut().unwrap().fixtures;
            fixtures[..spotter].iter_mut().for_each(|fixture| fixture.armor = Fp::ZERO);
            if world.rocket().unwrap().torched.is_some_and(|since| world.tick > since + 240) && !shown {
                world.mission.as_mut().unwrap().fixtures[spotter].armor = Fp::ZERO;
            }
            idle(&mut world, 1, |world| {
                let torch = world.rocket().unwrap().torch;
                nearest = nearest.min(torch.map_or(Fp::MAX, |at| at.flat().length()));
            });
        }
        (hull - world.rocket().unwrap().hull, nearest)
    };
    let (with, without) = (burnt(true), burnt(false));
    assert!(with.0 >= 3_000 && with.1 < 160, "{with:?}");
    assert!(without.0 < 100 && without.1 > 400, "{without:?}");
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
    assert!(launch.lifted.is_some() && launch.speed > 0);
    let goals = MissionKind::Liftoff.goals();
    assert_eq!(
        goals.iter().filter_map(|goal| goal.step).collect::<Vec<_>>(),
        [Step::Raids, Step::Torches, Step::LiftsOff, Step::Caught, Step::DropsBoosters, Step::Floats]
    );
    // Nobody who was down there comes along.
    let mut world = left_behind();
    idle(&mut world, 5, |_| {});
    let first = world.first_fixture();
    assert!((1..first).all(|unit| !world.unit(unit).alive));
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
    assert!(goal(&world) >= 6, "the run is too short to say much");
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

/// Every light enemy that is there, by kind.
fn foes(world: &World) -> Vec<TroopKind> {
    let troops = &world.battle.as_ref().unwrap().troops;
    troops.iter().filter(|troop| troop.side == 1 && troop.alive()).map(|troop| troop.kind).collect()
}

#[test]
fn others_come_on_the_ground_than_in_space_and_all_from_far_off() {
    use TroopKind::{Drummer, Garfish, Grouper, Lancer, Skate};
    let mut world = liftoff();
    assert!(!foes(&world).contains(&Skate), "they come later");
    let (mut pilot, mut rival) = (Pilot::new(2), Bot::new(52, 0x8000));
    let mut seen = [const { Vec::new() }; 8];
    while outcome(&world).is_none() {
        world.mechs[0].armor = fp_int(2_000);
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        let goal = goal(&world);
        for kind in foes(&world) {
            if !seen[goal].contains(&kind) {
                seen[goal].push(kind);
            }
        }
        // In space they come out of the ship, and that is where the player goes.
        for event in world.events.iter().filter(|event| event.kind == EventKind::Respawned && goal < 7) {
            if world.side(event.mech) == 1 && !world.is_mech(event.mech) {
                let far = (world.unit(event.mech).position - world.mechs[0].position).length();
                assert!(far > 600, "{far} m off, tick {}", world.tick);
            }
        }
    }
    assert_eq!(outcome(&world), Some(Outcome::Won));
    for (goal, kinds) in seen.iter().enumerate() {
        let wanted: &[_] = match goal {
            3 => &[Skate],
            7 => &[Garfish, Grouper],
            _ => &[Lancer, Drummer, Skate],
        };
        assert!(kinds.len() == wanted.len() && wanted.iter().all(|kind| kinds.contains(kind)), "{kinds:?} in goal {goal}");
    }
}

#[test]
fn a_slow_mech_catches_it_too() {
    let mut world = liftoff();
    world.tuning.burn_speed = fp_int(300);
    let mut pilot = Pilot::new(1);
    while goal(&world) < 4 {
        let inputs = [if goal(&world) == 3 { pilot.think(&world) } else { Input::default() }, Input::default()];
        world.mechs[0].armor = fp_int(2_000);
        world.step(&inputs);
        assert!(outcome(&world).is_none() && world.tick < 60 * 120);
    }
}

/// The one that falls does so for as long as the others are there.
#[test]
fn a_fight_with_the_gunships_can_take_long() {
    let mut world = on_the_way_up();
    world.tuning.gunship_bite = Fp::ZERO;
    world.battle.as_mut().unwrap().troops.iter_mut().for_each(|troop| troop.down_ticks = 60_000);
    while goal(&world) < 6 {
        world.mechs[0].position = Vec3Fp::ints(0, 510, 100);
        idle(&mut world, 1, |_| {});
        assert!(outcome(&world).is_none());
    }
    let ship = world.fixtures().iter().position(|fixture| fixture.kind == FixtureKind::Gunship).unwrap();
    world.mission.as_mut().unwrap().fixtures[ship].armor = Fp::ZERO;
    let mut nearest = Fp::MAX;
    idle(&mut world, 60 * 100, |world| {
        for other in world.fixtures().iter().filter(|other| other.kind == FixtureKind::Gunship && other.standing()) {
            nearest = nearest.min((other.position - world.mechs[0].position).length());
        }
    });
    assert_eq!((goal(&world), outcome(&world)), (6, None));
    assert!(world.fixtures()[ship].position.y < -5_000);
    assert!(nearest < 120, "no nearer than {nearest}: a short gun never reaches them");
}

/// Skipjack has one slug for each click, and nothing else to shoot with.
#[test]
fn one_magazine_of_slugs_breaks_a_cell_of_the_blockade() {
    let rifle = made_of(&[(Slot::RightHand, "skipjack_gun")]);
    let mut world = World::for_mission(MissionKind::Liftoff, Tuning::default(), rifle, Loadout::default());
    let cell = world.fixtures().iter().position(|fixture| fixture.kind == FixtureKind::Generator).unwrap();
    let mission = world.mission.as_mut().unwrap();
    mission.goal = 7;
    let here = mission.fixtures[cell].position;
    mission.fixtures[cell].shut = false;
    let (index, mut hits) = (world.first_fixture() + cell, 0);
    let mut bot = Bot::new(1, 0);
    while world.fixtures()[cell].standing() {
        world.mechs[0].position = here + Vec3Fp::ints(0, 0, 120);
        world.mechs[0].velocity = Vec3Fp::ZERO;
        let input = bot.fight(&world, 0, index);
        world.step(&[input, Input::default()]);
        let hit =
            |event: &&mech_sim::Event| event.mech == index && matches!(event.kind, EventKind::Hit { weapon: Weapon::Slug, .. });
        hits += world.events.iter().filter(hit).count();
        assert!(world.tick < 60 * 60, "{hits} hits, {} left", world.fixtures()[cell].armor);
    }
    assert_eq!(hits, 6);
}
