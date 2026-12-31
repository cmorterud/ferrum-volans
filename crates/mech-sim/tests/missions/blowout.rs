//! The colony whose wall is blown out, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Ace, Bot, Buttons, EventKind, FixtureKind, Fp, GAPS, Input, LASHES, Lash, Level, Loadout, MissionKind, Outcome, Piece, Pilot,
    SHUTS, Slot, TOWER_FALLS, Tuning, Vec3Fp, WALL_BREAKS, World, WreckKind, fp_int,
};

fn blowout() -> World {
    let mech = Loadout::default();
    World::for_mission(MissionKind::Blowout, Tuning::default(), mech, mech)
}

/// As in designs/penitent.toml.
fn penitent() -> Loadout {
    made_of(&[
        (Slot::Head, "cowl"),
        (Slot::Torso, "sackcloth"),
        (Slot::Arms, "penance"),
        (Slot::Legs, "pilgrim"),
        (Slot::Engines, "censer"),
        (Slot::RightHand, "vow"),
        (Slot::Shoulders, "litany"),
        (Slot::Fitting1, "spare_tank"),
        (Slot::Fitting2, "gyros"),
    ])
}

/// The mission as it is in the game, with the rival it is about. `LEVEL=Hard` makes it harder.
fn facing(mut tuning: Tuning, mech: Loadout) -> World {
    (tuning.nerve_on, tuning.grab_on) = (Fp::ONE, Fp::ONE);
    let mut world = World::for_mission(MissionKind::Blowout, tuning, mech, Loadout::default());
    world.cast(1, Ace::Penitent, &[penitent()], 0);
    let named = |level: &Level| std::env::var("LEVEL").is_ok_and(|name| name == format!("{level:?}"));
    let level = Level::ALL.into_iter().find(named).unwrap_or(Level::Normal);
    world.set_mission_level(level);
    world.set_level(1, Ace::Penitent.in_a_mission(level));
    world.set_rewards(1, Level::Normal);
    world
}

/// The tick that each goal was reached in, and how it all ended.
type Run = (Vec<u32>, World);

/// `settings` are numbers of the tuning to try, by name.
fn play(seed: u32, stubborn: bool, mech: Loadout, settings: &[(&str, f32)]) -> Run {
    let mut tuning = Tuning::default();
    for (name, value) in settings {
        Tuning::param(name).unwrap().set(&mut tuning, Fp::from_num(*value));
    }
    let mut world = facing(tuning, mech);
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 9 - 36);
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    pilot.stubborn = stubborn;
    let mut goals = Vec::new();
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 8 {
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        goals.extend(world.events.iter().filter(|event| matches!(event.kind, EventKind::GoalReached { .. })).map(|_| world.tick));
    }
    (goals, world)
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

/// The pilot is no great player, so it doesn't win every time. Whatever somebody has built has to be able to. It hardly
/// ever loses since the tank fills in the air, so what is lost is counted over all of them.
#[test]
fn it_can_be_won_with_any_mech_and_lost() {
    let lost: usize = std::thread::scope(|scope| {
        let runs = mechs().map(|(name, mech)| {
            scope.spawn(move || {
                let ends: Vec<_> = (1..=20).map(|seed| play(seed, false, mech, &[]).1).collect();
                let count = |wanted| ends.iter().filter(|world| world.mission.as_ref().unwrap().outcome == Some(wanted)).count();
                let (won, lost) = (count(Outcome::Won), count(Outcome::Lost));
                assert!(won >= 1 && won + lost == ends.len(), "{name}: won {won}, lost {lost}");
                lost
            })
        });
        runs.map(|run| run.join().unwrap()).iter().sum()
    });
    assert!(lost >= 1, "lost {lost} of 100");
}

#[test]
fn it_goes_the_same_way_every_time_and_from_any_moment_on() {
    let mut world = blowout();
    let (mut pilot, mut rival) = (Pilot::new(4), Bot::new(54, 0x8000));
    for _ in 0..5 {
        let (mut copy, mut flown, mut copied) = (world.clone(), pilot.clone(), rival.clone());
        for _ in 0..600 {
            let inputs = [pilot.think(&world), rival.think(&world, 1)];
            world.step(&inputs);
            let inputs = [flown.think(&copy), copied.think(&copy, 1)];
            copy.step(&inputs);
            assert_eq!(world.checksum(), copy.checksum());
        }
    }
    assert!(world.gale().unwrap().wrecks.len() > 3, "it got far enough to see something of it");
}

/// Steps with somebody who does this and can't be destroyed.
fn wait(world: &mut World, ticks: u32, input: Input) {
    for _ in 0..ticks {
        world.mechs[0].armor = world.tuning_of(0).armor_max;
        world.step(&[input, Input::default()]);
    }
}

/// Whoever is told to report to the bulkhead may well stand at it when the machine comes through.
#[test]
fn the_machine_throws_back_whoever_stands_where_it_comes_in() {
    for (x, y) in [(0, 0), (0, 90), (30, 0), (-50, 20), (20, 210), (47, 239)] {
        let mut world = blowout();
        wait(&mut world, WALL_BREAKS - 2, Input::default());
        (world.mechs[0].position, world.mechs[0].velocity) = (Vec3Fp::ints(x, y, -796), Vec3Fp::ZERO);
        for _ in 0..60 {
            wait(&mut world, 1, Input::default());
            if world.tick < WALL_BREAKS {
                continue;
            }
            let me = &world.mechs[0];
            let props = world.arena.props().iter().zip(&world.props);
            let inside = props.filter(|(_, state)| !state.broken).find(|(prop, _)| {
                let near = prop.solid.closest(me.middle());
                near == me.middle()
            });
            assert!(inside.is_none(), "from {x}, {y} it is at {:?} in tick {}", me.position, world.tick);
        }
    }
}

/// The mission with the wall gone for a while, and nothing in it that shoots or flies.
fn blowing() -> World {
    let mut tuning = Tuning::default();
    Tuning::param("wreck_gap").unwrap().set(&mut tuning, fp_int(30));
    let mech = Loadout::default();
    let mut world = World::for_mission(MissionKind::Blowout, tuning, mech, mech);
    let battle = world.battle.as_mut().unwrap();
    battle.troops.iter_mut().for_each(|troop| (troop.armor, troop.down_ticks) = (Fp::ZERO, u16::MAX));
    wait(&mut world, WALL_BREAKS + 360, Input::default());
    world
}

/// How far somebody gets toward +z in two seconds who starts here, does this and keeps their energy.
fn drifts(from: Vec3Fp, input: Input) -> f32 {
    let mut world = blowing();
    (world.mechs[0].position, world.mechs[0].velocity) = (from, Vec3Fp::ZERO);
    for _ in 0..120 {
        world.mechs[0].energy = world.tuning_of(0).energy_max;
        wait(&mut world, 1, input);
    }
    (world.mechs[0].position.z - from.z).to_num()
}

#[test]
fn it_pulls_at_whoever_flies_and_hardly_at_whoever_stands_or_is_behind_a_building() {
    let up = |z: i32| Vec3Fp::ints(0, 90, z);
    let hover = Input { buttons: Buttons::JUMP, ..Input::default() };
    let (flies, stands) = (drifts(up(-100), hover), drifts(Vec3Fp::ints(0, 0, -100), Input::default()));
    assert!((-140.0..-60.0).contains(&flies), "{flies}");
    assert!((-45.0..-12.0).contains(&stands), "{stands}");
    // Up the wind of this place is a hall.
    let hides = drifts(Vec3Fp::ints(-105, 0, -160), Input::default());
    assert!(hides.abs() < stands.abs() * 0.45, "{hides} and {stands}");
}

#[test]
fn with_the_wind_is_fast_and_against_it_is_slow_but_nobody_is_stuck() {
    // With the boost on, as it is unless somebody turns it off.
    let go = |yaw: u16, buttons| Input { move_forward: i8::MAX, yaw, buttons, ..Input::default() };
    let slides = |from: Vec3Fp| [0, 0x8000].map(|yaw| drifts(from, go(yaw, Buttons::default())).abs());
    let flies = |from: Vec3Fp| [0, 0x8000].map(|yaw| drifts(from, go(yaw, Buttons::HOVER)).abs());
    let [with, against] = slides(Vec3Fp::ints(0, 0, 60));
    assert!(with > against * 1.3 && against > 80.0, "on the ground {with} m with it and {against} m against it");
    let [with, against] = flies(Vec3Fp::ints(0, 80, 60));
    assert!(with > against * 2.5 && against > 30.0, "in the air {with} m with it and {against} m against it");
    // Even at the mouth of it, on the ground.
    let [_, out] = slides(Vec3Fp::ints(0, 0, -640));
    assert!(out > 50.0, "{out} m at the mouth");
}

#[test]
fn whoever_is_blown_out_has_a_moment_to_come_back() {
    let mut world = blowing();
    let mut last = None;
    for _ in 0..60 * 9 {
        world.mechs[0].position = Vec3Fp::ints(150, 100, -900);
        world.mechs[0].armor = world.tuning_of(0).armor_max.min(world.mechs[0].armor);
        world.step(&[Input::default(); 2]);
        if !world.mechs[0].alive() {
            break;
        }
        let left = world.air_left().expect("it counts");
        assert!(last.is_none_or(|last| left <= last), "it only goes down");
        last = Some(left);
    }
    assert!(!world.mechs[0].alive() && last.is_some_and(|left| left < 1), "{last:?}");
    let mut world = blowing();
    world.mechs[0].position = Vec3Fp::ints(150, 100, -900);
    wait(&mut world, 60, Input::default());
    assert!(world.air_left().is_some());
    world.mechs[0].position = Vec3Fp::ints(0, 0, 100);
    wait(&mut world, 2, Input::default());
    assert!(world.mechs[0].alive() && world.air_left().is_none());
}

/// How far apart the doors are, as solid as they are drawn: the free part of a line across the hole.
fn free_way(world: &World) -> i32 {
    let blocked = |x: i32| {
        let doors = world.arena.props().iter().zip(&world.props).filter(|(_, state)| !state.broken);
        doors.map(|(prop, _)| prop.solid).chain(world.solids().copied()).any(|solid| {
            solid.min.x < fp_int(x) && solid.max.x > fp_int(x) && solid.max.y > 300 && solid.min.z < -790 && solid.max.z > -795
        })
    };
    // Every other metre, and never right where one ends.
    (-115..115).filter(|x| !blocked(x * 2 + 1)).count() as i32 * 2
}

/// The mission at this goal, with nobody else in it for now. Whatever the ones before it break is broken.
fn at_goal(goal: usize) -> World {
    let mut world = blowing();
    let mission = world.mission.as_mut().unwrap();
    mission.goal = goal;
    let cut = mission.fixtures.iter_mut().filter(|fixture| fixture.kind == FixtureKind::Anchor);
    cut.for_each(|anchor| anchor.armor = Fp::ZERO);
    world.mechs[1].down_ticks = u16::MAX;
    world
}

/// Steps until this has happened.
fn until(world: &mut World, happened: impl Fn(&EventKind) -> bool) {
    let from = world.tick;
    while !world.events.iter().any(|event| happened(&event.kind)) {
        // Up the wind and out of the way of it all.
        world.mechs[0].position = Vec3Fp::ints(0, 0, 500);
        wait(world, 1, Input::default());
        assert!(world.tick < from + 60 * 90, "it never happens");
    }
}

const RIDE: usize = 5;

#[test]
fn every_cable_that_is_cut_lets_the_doors_come_closer_and_the_tower_shuts_them() {
    let mut world = blowing();
    let feet: Vec<usize> =
        (0..world.fixtures().len()).filter(|index| world.fixtures()[*index].kind == FixtureKind::Anchor).collect();
    // At first they are in their slots, and it is as wide as the hole.
    assert!(free_way(&world) == 460 && GAPS[0] > 230);
    for (place, index) in feet.into_iter().enumerate() {
        world.mission.as_mut().unwrap().fixtures[index].armor = Fp::ZERO;
        wait(&mut world, 2, Input::default());
        assert_eq!(free_way(&world), GAPS[place + 1] * 2);
        assert!(world.events.len() < 30);
    }
    world.mission.as_mut().unwrap().goal = RIDE;
    let free = free_way(&world);
    until(&mut world, |event| matches!(event, EventKind::TowerStrikes { .. }));
    assert!(world.fixtures().iter().all(|fixture| fixture.kind != FixtureKind::Ram || !fixture.standing()));
    // They grind on behind it, and stay open for whoever is still in front of them.
    for _ in 0..240 {
        world.mechs[0].position = Vec3Fp::ints(150, 0, -700);
        wait(&mut world, 1, Input::default());
    }
    assert!(free_way(&world) < free && free_way(&world) > 0 && world.mission.as_ref().unwrap().outcome.is_none());
    world.mechs[0].position = Vec3Fp::ints(0, 0, -300);
    wait(&mut world, 2, Input::default());
    assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Won));
    wait(&mut world, SHUTS + 4, Input::default());
    assert_eq!(free_way(&world), 0);
    // Whoever came with the machine is gone with it, and nothing can spoil it any more.
    let armor = world.mechs[0].armor;
    wait(&mut world, 60 * 12, Input::default());
    assert!((1..world.first_fixture()).all(|unit| !world.unit(unit).alive) && world.mechs[0].armor == armor);
    // The air comes to rest, and what it carried comes down.
    let gale = world.gale().unwrap();
    assert!(gale.strength == 0 && gale.wrecks.iter().all(|wreck| wreck.rests || wreck.at.z < -800), "{:?}", gale.wrecks);
}

#[test]
fn a_cable_that_is_cut_strikes_whoever_is_in_its_way_once() {
    let mut world = blowing();
    let index = (0..world.fixtures().len()).find(|index| world.fixtures()[*index].kind == FixtureKind::Anchor).unwrap();
    // Where its end comes by a third of a second later.
    let foot = world.fixtures()[index].position;
    let there = Lash::ends(foot, 20)[1];
    world.mission.as_mut().unwrap().fixtures[index].armor = Fp::ZERO;
    let mut struck = 0;
    for _ in 0..LASHES + 10 {
        world.mechs[0].position = there - Vec3Fp::up(fp_int(8));
        world.mechs[0].velocity = Vec3Fp::ZERO;
        wait(&mut world, 1, Input::default());
        let lash = world.tuning.lash_damage;
        let own = world.events.iter().filter(|event| event.mech == 0);
        struck += own.filter(|event| matches!(event.kind, EventKind::Slammed { damage, .. } if damage == lash)).count();
    }
    assert_eq!(struck, 1);
    assert!(world.gale().unwrap().lashes.is_empty(), "and then it is gone");
}

#[test]
fn whoever_stands_on_the_tower_is_carried_all_the_way_and_thrown_back_from_the_hole() {
    let mut world = at_goal(RIDE);
    until(&mut world, |event| matches!(event, EventKind::TowerFalls));
    wait(&mut world, TOWER_FALLS + 2, Input::default());
    assert!(world.tower().unwrap().floats());
    world.mechs[0].position = world.tower().unwrap().top();
    world.mechs[0].velocity = Vec3Fp::ZERO;
    wait(&mut world, 30, Input::default());
    let (mut rode, mut ticks) = (0, 0);
    while !world.events.iter().any(|event| matches!(event.kind, EventKind::TowerStrikes { .. })) {
        rode += usize::from(world.tower().unwrap().carries(0));
        ticks += 1;
        wait(&mut world, 1, Input::default());
        assert!(ticks < 60 * 40, "it is on its way for too long");
    }
    assert!(rode + 5 > ticks, "they stood on it for {rode} of {ticks} ticks");
    assert!((60 * 8..60 * 25).contains(&ticks), "a ride of {ticks} ticks");
    // For as long as the camera looks on, nobody has to do anything.
    wait(&mut world, 170, Input::default());
    assert!(world.mechs[0].alive() && world.mechs[0].position.z > -800, "{:?}", world.mechs[0].position);
}

#[test]
fn nobody_beats_the_rival_before_the_tower_falls() {
    let mut world = facing(Tuning::default(), Loadout::default());
    wait(&mut world, WALL_BREAKS + 2, Input::default());
    let mission = world.mission.as_mut().unwrap();
    mission.goal = RIDE - 1;
    mission.fixtures.iter_mut().filter(|one| one.kind == FixtureKind::Anchor).for_each(|one| one.armor = Fp::ZERO);
    world.mechs[1].down_ticks = 1;
    wait(&mut world, 90, Input::default());
    assert!(world.mechs[1].alive());
    let most = world.tuning_of(1).armor_max;
    // Whatever hits them until then.
    world.mechs[1].armor = most / 100 * 41;
    until(&mut world, |event| matches!(event, EventKind::TowerFalls));
    assert!(world.mechs[1].alive());
}

#[test]
fn what_flies_strikes_whoever_is_in_its_way_and_can_be_shot() {
    // Somebody who stands in the avenue, looks up the wind and does nothing.
    let mut world = blowout();
    let looks = Input { yaw: 0x8000, ..Input::default() };
    let (mut struck, mut kinds) = (0, Vec::new());
    for _ in 0..WALL_BREAKS + 60 * 50 {
        world.mechs[0].position = Vec3Fp::ints(0, 0, 100);
        wait(&mut world, 1, looks);
        for event in &world.events {
            struck += usize::from(event.mech == 0 && matches!(event.kind, EventKind::Slammed { .. }));
        }
        kinds.extend(world.gale().unwrap().wrecks.iter().map(|wreck| wreck.kind));
    }
    assert!((4..=30).contains(&struck), "struck {struck} times in 50 s");
    for kind in [WreckKind::Crate, WreckKind::Truck, WreckKind::Slab, WreckKind::Tram, WreckKind::Top(0), WreckKind::Top(1)] {
        assert!(kinds.contains(&kind), "no {kind:?}");
    }
    // With the back to it there is less.
    let mut world = blowout();
    let mut from_behind = 0;
    for _ in 0..WALL_BREAKS + 60 * 50 {
        world.mechs[0].position = Vec3Fp::ints(0, 0, 100);
        wait(&mut world, 1, Input::default());
        from_behind +=
            world.events.iter().filter(|event| event.mech == 0 && matches!(event.kind, EventKind::Slammed { .. })).count();
    }
    assert!(from_behind * 2 < struck, "{from_behind} from behind and {struck} from ahead");
}

#[test]
fn the_tops_of_buildings_fly_away_and_are_gone() {
    let mut world = blowout();
    let standing = |world: &World| world.parts().filter(|(piece, stands)| matches!(piece, Piece::Top(_)) && *stands).count();
    assert_eq!(standing(&world), 8);
    assert!(world.parts().any(|(piece, stands)| piece == Piece::Plug && stands));
    wait(&mut world, WALL_BREAKS + 400, Input::default());
    assert_eq!(standing(&world), 6);
    assert!(world.parts().all(|(piece, stands)| piece != Piece::Plug || !stands));
}

#[test]
fn every_gun_and_hold_stands_on_something() {
    let mut world = blowout();
    wait(&mut world, WALL_BREAKS + 2, Input::default());
    let parts = world.parts().count();
    let there =
        world.arena.props()[..parts].iter().zip(&world.props).filter(|(_, state)| !state.broken).map(|(prop, _)| prop.solid);
    let solids: Vec<_> = world.solids().copied().chain(there).collect();
    for fixture in world.fixtures().iter().filter(|fixture| fixture.kind != FixtureKind::Ram) {
        let at = fixture.position;
        let inside = |at: Fp, min: Fp, max: Fp| at >= min && at <= max;
        let stands = solids
            .iter()
            .any(|solid| solid.max.y == at.y && inside(at.x, solid.min.x, solid.max.x) && inside(at.z, solid.min.z, solid.max.z));
        assert!(stands, "{:?} at {at:?} stands on nothing", fixture.kind);
    }
}

/// How it goes over many runs with each of them. For balancing by hand. `SET="air_speed=60 wreck_gap=1"` tries
/// other numbers, and `RUNS` says how many for each mech.
#[test]
#[ignore = "prints, and takes a while"]
fn how_it_goes() {
    let set = std::env::var("SET").unwrap_or_default();
    let settings: Vec<(&str, f32)> = set
        .split_whitespace()
        .map(|one| one.split_once('=').unwrap())
        .map(|(name, value)| (name, value.parse().unwrap()))
        .collect();
    let each: u32 = std::env::var("RUNS").map_or(60, |runs| runs.parse().unwrap());
    let stubborn = std::env::var("STUBBORN").is_ok();
    for (name, mech) in mechs() {
        let settings = &settings;
        let runs: Vec<Run> = std::thread::scope(|scope| {
            let part = |part: u32| {
                scope.spawn(move || {
                    (0..each / 4).map(|run| play(part + run * 4 + 1, stubborn, mech, settings)).collect::<Vec<_>>()
                })
            };
            let parts: Vec<_> = (0..4).map(part).collect();
            parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
        });
        let mission = |world: &World| world.mission.clone().unwrap();
        let won: Vec<_> = runs.iter().filter(|(_, world)| mission(world).outcome == Some(Outcome::Won)).collect();
        let mean = |of: &dyn Fn(&Run) -> f32| {
            (won.iter().map(|run| of(run)).sum::<f32>() / won.len().max(1) as f32 * 10.0).round() / 10.0
        };
        let lost =
            |goal: usize| runs.iter().filter(move |(goals, world)| goals.len() == goal && mission(world).outcome.is_some());
        let lost_at: Vec<_> = (0..7).map(|goal| lost(goal).count()).collect();
        let endless = runs.iter().filter(|(_, world)| mission(world).outcome.is_none()).count();
        let out = runs.iter().filter(|(_, world)| world.air_left() == Some(Fp::ZERO)).count();
        let times: Vec<_> = (0..7).map(|goal| mean(&|(goals, _)| goals[goal] as f32 / 60.0)).collect();
        println!(
            "{name}: won {} of {}, lost at each goal {lost_at:?}, {out} of them outside, {endless} never ended. When won: goals at {times:?} s, armor left {}",
            won.len(),
            runs.len(),
            mean(&|(_, world)| world.mechs[0].armor.to_num()),
        );
    }
}

/// How far somebody gets in two seconds, with the wind, against it and across. For tuning by hand.
#[test]
#[ignore = "prints"]
fn how_it_pulls() {
    let ways = [("with", 0, i8::MAX), ("against", 0x8000, i8::MAX), ("across", 0x4000, i8::MAX), ("still", 0, 0)];
    let does = [
        ("boosts", Buttons::default()),
        // It is on until somebody turns it off.
        ("walks", Buttons::BOOST),
        ("dashes", Buttons::QUICK_BOOST),
    ];
    for (place, from) in
        [("avenue", Vec3Fp::ints(0, 0, 60)), ("in the air", Vec3Fp::ints(0, 80, 60)), ("mouth", Vec3Fp::ints(0, 0, -640))]
    {
        for (does, buttons) in does {
            let far = ways.map(|(way, yaw, forward)| {
                let buttons = if from.y > 0 { buttons.with(Buttons::HOVER) } else { buttons };
                format!("{way} {:.0}", drifts(from, Input { move_forward: forward, yaw, buttons, ..Input::default() }))
            });
            println!("{place}, {does}: {}", far.join(", "));
        }
    }
}
/// Who takes how much of the player's armor in each goal, over some runs. For balancing by hand.
#[test]
#[ignore = "prints"]
fn what_hurts() {
    for (name, mech) in mechs() {
        let mut sums = [[0.0_f32; 5]; 7];
        for seed in 1..=12 {
            let mut world = facing(Tuning::default(), mech);
            world.mechs[0].position.x += fp_int(seed as i32 % 9 * 9 - 36);
            let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
            while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 8 {
                let goal = world.mission.as_ref().unwrap().goal;
                let inputs = [pilot.think(&world), rival.think(&world, 1)];
                world.step(&inputs);
                for event in world.events.iter().filter(|event| event.mech == 0) {
                    let (by, damage) = match event.kind {
                        EventKind::Hit { by, damage, .. }
                        | EventKind::Blasted { by, damage, .. }
                        | EventKind::Singed { by, damage, .. } => (
                            if by == 1 {
                                0
                            } else if by < world.first_fixture() {
                                1
                            } else {
                                2
                            },
                            damage,
                        ),
                        EventKind::Slammed { damage, .. } => (3, damage),
                        EventKind::Burned { damage, .. } | EventKind::Shocked { damage } => (4, damage),
                        _ => continue,
                    };
                    sums[goal][by] += damage.to_num::<f32>() / 12.0;
                }
            }
        }
        println!("{name}: for each goal by the rival, light mechs, guns, wrecks, other");
        sums.iter().for_each(|goal| println!("   {:?}", goal.map(|sum| sum.round())));
    }
}
