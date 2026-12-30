//! The drop from orbit, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::parts::BARE;
use mech_sim::{
    Ace, Bot, Buttons, EventKind, FixtureKind, Input, Level, Loadout, MissionKind, Moment, Outcome, Pilot, Ride, Slot, Tuning,
    Vec3Fp, World, fp_int,
};

const READY_MADE: [&str; 7] = ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"];

/// The game's numbers, but for those to try in the table: `SET="wake_gap=9 flak_damage=300"`.
fn numbers() -> Tuning {
    let mut tuning = Tuning::default();
    for pair in std::env::var("SET").unwrap_or_default().split([',', ' ']).filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').expect("NAME=NUMBER");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// With somebody at Marrow's controls who plays at this level.
fn freefall(mech: Loadout, level: Level) -> World {
    let mut world = World::for_mission(MissionKind::Freefall, numbers(), mech, Loadout::default());
    world.expect(1..2, Ace::Marrow, &[Loadout::default()], 0, 0);
    world.set_level(1, level);
    world.set_mission_level(level);
    world
}

/// Every tick in which a goal was reached, what armor was left then, and the world at the end.
fn play(seed: u32, stubborn: bool, mech: Loadout, level: Level) -> (Vec<(u32, i32)>, World) {
    let mut world = freefall(mech, level);
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 11 - 44);
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    pilot.stubborn = stubborn;
    let mut goals = Vec::new();
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 8 {
        let armor = world.mechs[0].armor.to_num();
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        let reached = world.events.iter().any(|event| matches!(event.kind, EventKind::GoalReached { .. }));
        goals.extend(reached.then_some((world.tick, armor)));
    }
    (goals, world)
}

fn made_of(items: &[(Slot, &str)]) -> Loadout {
    let mut loadout = Loadout::default();
    items.iter().for_each(|(slot, id)| loadout.set(*slot, id).unwrap());
    loadout
}

fn ready_made(name: &str) -> Loadout {
    let parts = [
        (Slot::Head, "head"),
        (Slot::Torso, "torso"),
        (Slot::Arms, "arms"),
        (Slot::Legs, "legs"),
        (Slot::Engines, "engines"),
        (Slot::RightHand, "gun"),
    ];
    let mut made = made_of(&[(Slot::Shoulders, BARE)]);
    parts.iter().for_each(|(slot, part)| made.set(*slot, &format!("{name}_{part}")).unwrap());
    made
}

/// The default mech, the heaviest, the lightest, one with guns that shoot straight, one with a cannon for
/// both hands, and all that come ready-made.
fn mechs() -> Vec<(&'static str, Loadout)> {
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
    let built = [
        ("default", Loadout::default()),
        ("heavy", made_of(&heavy)),
        ("light", made_of(&light)),
        ("guns", made_of(&[(Slot::RightHand, "bellringer"), (Slot::LeftHand, "millstone")])),
        ("both hands", made_of(&[(Slot::RightHand, "daybreaker")])),
    ];
    built.into_iter().chain(READY_MADE.map(|name| (name, ready_made(name)))).collect()
}

fn outcome(world: &World) -> Option<Outcome> {
    world.mission.as_ref().unwrap().outcome
}

/// Run with `--ignored --nocapture` to see the balance: how many of 60 are won, and how long each goal takes.
#[test]
#[ignore = "takes a minute and says how it goes"]
fn how_it_goes() {
    let only = std::env::var("ONLY").ok();
    for (name, mech) in mechs().into_iter().filter(|(name, _)| only.as_ref().is_none_or(|only| only == name)) {
        for level in Level::ALL {
            let asked = std::env::var("LEVEL").map(|asked| asked == level.name());
            if !asked.unwrap_or(name == "default" || level == Level::Normal) {
                continue;
            }
            let runs: Vec<_> = std::thread::scope(|scope| {
                let all: Vec<_> = (0..4)
                    .map(|part| {
                        scope.spawn(move || (0..15).map(|n| play(1 + part * 15 + n, false, mech, level)).collect::<Vec<_>>())
                    })
                    .collect();
                all.into_iter().flat_map(|part| part.join().unwrap()).collect()
            });
            let won = runs.iter().filter(|(_, world)| outcome(world) == Some(Outcome::Won)).count();
            let mut ends: Vec<_> =
                runs.iter().filter(|(_, world)| outcome(world) == Some(Outcome::Won)).map(|run| run.1.tick / 60).collect();
            ends.sort();
            println!("{name} {}: {won} of 60 won, middle {:?} s", level.name(), ends.get(ends.len() / 2));
            for goal in 0..MissionKind::Freefall.goals().len() {
                let took: Vec<u32> = runs
                    .iter()
                    .filter_map(|(goals, _)| Some(goals.get(goal)?.0 - if goal > 0 { goals[goal - 1].0 } else { 0 }))
                    .collect();
                let armor: Vec<i32> = runs.iter().filter_map(|(goals, _)| Some(goals.get(goal)?.1)).collect();
                let lost =
                    runs.iter().filter(|(goals, world)| goals.len() == goal && outcome(world) != Some(Outcome::Won)).count();
                let middle = |mut all: Vec<i64>| {
                    all.sort();
                    all.get(all.len() / 2).copied()
                };
                println!(
                    "  goal {goal}: {:?} s, armor {:?}, lost in it {lost}",
                    middle(took.iter().map(|ticks| i64::from(*ticks) / 60).collect()),
                    middle(armor.iter().map(|armor| i64::from(*armor)).collect())
                );
            }
        }
    }
}

#[test]
fn it_goes_the_same_way_every_time_and_from_any_moment_on() {
    let mut world = freefall(Loadout::default(), Level::Normal);
    let (mut pilot, mut rival) = (Pilot::new(4), Bot::new(54, 0x8000));
    for _ in 0..7 {
        let (mut copy, mut flown, mut copied) = (world.clone(), pilot.clone(), rival.clone());
        for _ in 0..900 {
            let inputs = [pilot.think(&world), rival.think(&world, 1)];
            world.step(&inputs);
            let inputs = [flown.think(&copy), copied.think(&copy, 1)];
            copy.step(&inputs);
            assert_eq!(world.checksum(), copy.checksum());
        }
    }
    assert!(world.mission.unwrap().goal >= 3, "it got far enough to see something of it");
}

#[test]
fn whoever_steers_gets_through_the_flak_and_whoever_does_not_still_lands() {
    let mech = Loadout::default();
    let down = |seed, stubborn| {
        let mut world = freefall(mech, Level::Normal);
        let mut pilot = Pilot::new(seed);
        pilot.stubborn = stubborn;
        while world.in_the_shell() && !world.can_break_out() {
            let input = pilot.think(&world);
            world.step(&[input, Input::default()]);
            assert!(world.tick < 60 * 60);
        }
        (world.mechs[0].armor / world.tuning_of(0).armor_max).to_num::<f32>()
    };
    let average = |stubborn| (1..=12).map(|seed| down(seed, stubborn)).sum::<f32>() / 12.0;
    let (steered, straight) = (average(false), average(true));
    println!("left: {steered} steered, {straight} not");
    assert!(steered > 0.7, "{steered}");
    assert!(straight > 0.2 && straight < steered - 0.25, "{straight} and {steered}");
}

/// Steps with somebody who does this and can't be destroyed.
fn wait(world: &mut World, ticks: u32, input: Input, mut look: impl FnMut(&World)) {
    for _ in 0..ticks {
        world.mechs[0].armor = world.tuning_of(0).armor_max;
        world.step(&[input, Input::default()]);
        look(world);
    }
}

#[test]
fn nothing_but_steering_works_in_the_shell_and_it_opens_by_itself() {
    let mut world = freefall(Loadout::default(), Level::Normal);
    let everything = Buttons::RIGHT_HAND.with(Buttons::SHOULDERS).with(Buttons::LEFT_HAND);
    let everything = Input { move_right: 127, buttons: everything, ..Input::default() };
    let mut out = None;
    let mut struck = None;
    wait(&mut world, 60 * 46, everything, |world| {
        for event in &world.events {
            match event.kind {
                EventKind::Launched { .. } | EventKind::Afterburner { .. } => assert!(out.is_some(), "it did something in there"),
                EventKind::OnTheDrop(Moment::BrokeOut { well }) => out = Some((world.tick, world.mechs[0].position, well)),
                EventKind::OnTheDrop(Moment::ShellStruck { .. }) => struck = Some(world.tick),
                _ => {}
            }
        }
    });
    let (tick, at, well) = out.expect("nobody is left in there");
    assert!(at.y < 100 && !well, "at {at:?}");
    assert!((60 * 34..60 * 44).contains(&tick), "after {} s", tick / 60);
    assert!(struck.is_some_and(|struck| struck > tick && struck < tick + 60));
    assert_eq!(world.drop().unwrap().ride, Ride::Down);
}

#[test]
fn it_goes_on_from_a_roof_and_for_whoever_stays_in_the_air() {
    let roof = Vec3Fp::ints(-374, 58, -113);
    for (at, most) in [(roof, 30), (Vec3Fp::ints(0, 200, 250), 240)] {
        let mut world = freefall(Loadout::default(), Level::Normal);
        while world.drop().unwrap().struck.is_none() {
            wait(&mut world, 1, Input::default(), |_| {});
            assert!(world.tick < 60 * 60);
        }
        let struck = world.tick;
        while world.drop().unwrap().ride != Ride::Down {
            let mech = &mut world.mechs[0];
            (mech.position, mech.velocity) = (at, Vec3Fp::ZERO);
            wait(&mut world, 1, Input::default(), |_| {});
            assert!(world.tick <= struck + most, "still not there at {at:?}");
        }
        wait(&mut world, 2, Input::default(), |_| {});
        assert_eq!(world.mission.as_ref().unwrap().goal, 2, "at {at:?}");
    }
}

#[test]
fn they_sleep_until_the_alarm_and_those_who_are_wrecked_stay_so() {
    let mut world = freefall(Loadout::default(), Level::Normal);
    let still = Input::default();
    let parked: Vec<_> = world.battle.as_ref().unwrap().troops.iter().filter(|troop| troop.side == 1).cloned().collect();
    assert!(parked.iter().all(|troop| troop.sleeps() && troop.alive()));
    while world.mission.as_ref().unwrap().goal < 2 {
        wait(&mut world, 1, still, |_| {});
        assert!(world.tick < 60 * 60);
    }
    // The shell alone wrecks some.
    let gone =
        |world: &World| world.battle.as_ref().unwrap().troops.iter().filter(|troop| troop.side == 1 && !troop.alive()).count();
    let at_once = gone(&world);
    assert!((3..=8).contains(&at_once), "{at_once} at once");
    let mut most = at_once;
    wait(&mut world, 60 * 70, still, |world| {
        assert!(gone(world) >= most, "one came back");
        most = gone(world);
    });
    let up = |world: &World| {
        world.battle.as_ref().unwrap().troops.iter().filter(|troop| troop.side == 1 && troop.rises_in() == 0).count()
    };
    assert!(up(&world) > 8, "only {} are up", up(&world));
}

#[test]
fn a_row_gets_up_together() {
    let mut world = freefall(Loadout::default(), Level::Normal);
    let mut rows = Vec::new();
    while rows.is_empty() {
        wait(&mut world, 1, Input::default(), |world| {
            rows.extend(world.events.iter().filter(|event| event.kind == EventKind::OnTheDrop(Moment::Wakes)).map(|e| e.mech));
        });
        assert!(world.tick < 60 * 90);
    }
    let first = world.mechs.len() + world.battle.as_ref().unwrap().troops.iter().filter(|troop| troop.side == 0).count();
    assert!(rows.len() >= 3 && rows.iter().all(|mech| (mech - first) / 5 == (rows[0] - first) / 5), "{rows:?}");
}

#[test]
fn whoever_takes_all_of_marrows_armor_at_once_has_won_too() {
    let mut world = freefall(Loadout::default(), Level::Normal);
    let mut pilot = Pilot::new(3);
    let last = world.mission.as_ref().unwrap().kind.goals().len() - 1;
    while world.mission.as_ref().unwrap().goal < last || !world.mechs[1].alive() {
        let input = pilot.think(&world);
        world.mechs[0].armor = world.tuning_of(0).armor_max;
        world.step(&[input, Input::default()]);
        assert!(world.tick < 60 * 300);
    }
    world.beat_rival(1);
    wait(&mut world, 2, Input::default(), |_| {});
    assert_eq!(outcome(&world), Some(Outcome::Won));
    assert_eq!(world.rival(1).unwrap().beaten, 1);
}

#[test]
fn the_carrier_has_a_crew_who_jump_off_it_once() {
    for (level, many) in [(Level::Easy, 5), (Level::Normal, 8), (Level::Hard, 10)] {
        let mut world = freefall(Loadout::default(), level);
        while world.mission.as_ref().unwrap().goal < 2 {
            wait(&mut world, 1, Input::default(), |_| {});
        }
        world.battle.as_mut().unwrap().troops.iter_mut().filter(|troop| troop.side == 1).for_each(|troop| troop.down_ticks = 600);
        let first = world.mechs.len();
        let mut came = Vec::new();
        wait(&mut world, 60 * 40, Input::default(), |world| {
            let new = world.events.iter().filter(|event| event.kind == EventKind::Respawned && event.mech >= first);
            came.extend(
                new.map(|event| event.mech - first).filter(|troop| world.battle.as_ref().unwrap().troops[*troop].side == 1),
            );
        });
        assert_eq!(came.len(), many, "on {}", level.name());
        let troops = &world.battle.as_ref().unwrap().troops;
        let down = |troop: &usize| !troops[*troop].alive() || troops[*troop].position.y < 14;
        assert!(came.iter().all(down), "somebody is still up there on {}", level.name());
    }
}

#[test]
fn the_carrier_goes_whatever_happens_and_comes_down_behind_the_wall() {
    let mut world = freefall(Loadout::default(), Level::Normal);
    let still = Input::default();
    while world.mission.as_ref().unwrap().goal < 2 {
        wait(&mut world, 1, still, |_| {});
    }
    let first = world.first_fixture();
    // Everybody who is parked goes at once.
    world.battle.as_mut().unwrap().troops.iter_mut().filter(|troop| troop.side == 1).for_each(|troop| troop.down_ticks = 600);
    let (mut lifts, mut down, mut came) = (None, None, false);
    wait(&mut world, 60 * 90, still, |world| {
        for event in &world.events {
            match event.kind {
                EventKind::OnTheDrop(Moment::CarrierLifts) => lifts = Some(world.tick),
                EventKind::Respawned if event.mech == 1 => came = true,
                EventKind::OnTheDrop(Moment::CarrierDown { .. }) => down = Some(world.tick),
                _ => {}
            }
        }
    });
    assert!(lifts.is_some() && down > lifts, "{lifts:?} {down:?}");
    assert!((first..first + 4).all(|engine| !world.unit(engine).alive), "nothing of it is left to shoot at");
    assert!(world.fixtures().iter().filter(|fixture| fixture.kind == FixtureKind::Lifter).count() == 4);
    assert!(came, "Marrow came");
}
