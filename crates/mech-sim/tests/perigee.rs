//! The falling fortress, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Ace, Bot, Breath, Buttons, EventKind, FixtureKind, Fp, GreatShot, Input, Level, Loadout, MissionKind, Outcome, Pilot,
    PropKind, Slot, TroopKind, Tuning, Vec3Fp, World, fp_int,
    math::{angle_of, yaw_of},
    parts::BARE,
};

fn perigee() -> World {
    let mech = Loadout::default();
    World::for_mission(MissionKind::Perigee, Tuning::default(), mech, mech)
}

/// The tick that each goal was reached in, and how it all ended.
type Run = (Vec<u32>, World);

/// Every tick in which a goal was reached, and the world at the end.
fn play(seed: u32, stubborn: bool, mech: Loadout) -> Run {
    play_on(start(mech), seed, stubborn)
}

fn start(mech: Loadout) -> World {
    World::for_mission(MissionKind::Perigee, Tuning::default(), mech, Loadout::default())
}

fn play_on(mut world: World, seed: u32, stubborn: bool) -> Run {
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 11 - 44);
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    pilot.stubborn = stubborn;
    let mut goals = Vec::new();
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 6 {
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

/// The pilot is no great player, so it doesn't win every time. Whatever somebody has built has to be able to.
#[test]
fn it_can_be_won_and_lost_with_any_mech() {
    let lost: usize = std::thread::scope(|scope| {
        let all: Vec<_> = mechs()
            .into_iter()
            .map(|(name, mech)| {
                scope.spawn(move || {
                    let ends: Vec<_> = (1..=28).map(|seed| play(seed, false, mech).1).collect();
                    let count =
                        |wanted| ends.iter().filter(|world| world.mission.as_ref().unwrap().outcome == Some(wanted)).count();
                    let (won, lost) = (count(Outcome::Won), count(Outcome::Lost));
                    assert!(won >= 1 && won + lost == ends.len(), "{name}: won {won}, lost {lost}");
                    lost
                })
            })
            .collect();
        all.into_iter().map(|one| one.join().unwrap()).sum()
    });
    // The heaviest hardly ever loses.
    assert!(lost >= 5, "{lost} of 140");
}

/// What Normal takes off a hit is enough for each of the ready-made mechs, the slow ones too.
#[test]
fn every_ready_made_mech_can_win_it_on_normal() {
    std::thread::scope(|scope| {
        for name in ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"] {
            scope.spawn(move || {
                let parts = [
                    (Slot::Head, "head"),
                    (Slot::Torso, "torso"),
                    (Slot::Arms, "arms"),
                    (Slot::Legs, "legs"),
                    (Slot::Engines, "engines"),
                    (Slot::RightHand, "gun"),
                ];
                let mut mech = Loadout::default();
                parts.iter().for_each(|(slot, part)| mech.set(*slot, &format!("{name}_{part}")).unwrap());
                mech.set(Slot::Shoulders, BARE).unwrap();
                let won = |seed: &u32| {
                    let mut world = start(mech);
                    world.set_mission_level(Level::Normal);
                    world.set_level(1, Ace::Volans.in_a_mission(Level::Normal));
                    play_on(world, *seed, false).1.mission.unwrap().outcome == Some(Outcome::Won)
                };
                // A slow one wins two of three, so a handful can all go wrong.
                let won = (1..=18).filter(won).count();
                assert!(won >= 9, "{name}: {won} of 18");
            });
        }
    });
}

/// Flies through the ship while it breaks up. Says how many seconds that took, and what armor is left.
fn fly_through(seed: u32, stubborn: bool) -> (f32, Fp) {
    let mut world = after(&[0, 1]);
    let mut pilot = Pilot::new(seed);
    pilot.stubborn = stubborn;
    world.mechs[0].position = Vec3Fp::ints(seed as i32 * 15 - 60, LEVEL - 20, 6_050);
    let begins = world.tick;
    let mut armor = Fp::ZERO;
    while world.mission.as_ref().is_some_and(|mission| mission.goal == THROUGH && mission.outcome.is_none()) {
        // The goal gives some back.
        armor = world.mechs[0].armor;
        let input = pilot.think(&world);
        world.step(&[input, Input::default()]);
        assert!(world.tick - begins < 60 * 60, "it never got there: {:?}", world.mechs[0].position);
    }
    ((world.tick - begins) as f32 / 60.0, if world.mechs[0].alive() { armor } else { Fp::ZERO })
}

#[test]
fn whoever_flies_on_gets_out_of_the_ship_before_the_fire() {
    for seed in 1..=8 {
        let (seconds, armor) = fly_through(seed, false);
        assert!((14.0..30.0).contains(&seconds), "it took {seconds} s");
        assert!(armor > 800, "seed {seed}: {armor}");
    }
}

#[test]
fn the_fire_rolls_through_the_ship_and_throws_whoever_it_catches_ahead_of_it() {
    let mut world = after(&[0, 1]);
    assert_eq!(world.fire_front(), None, "it leaves time to turn round and see where to go");
    let armor = |world: &World| world.mechs[0].armor;
    // Somebody who stops in the hall.
    let stops = Vec3Fp::ints(0, LEVEL, 4_300);
    world.mechs[0].position = stops;
    let (mut caught, mut last) = (0, None);
    for _ in 0..60 * 14 {
        let (before, health) = (world.mechs[0].position.z, armor(&world));
        world.step(&[Input::default(); 2]);
        let front = world.fire_front();
        if world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::Engulfed)) {
            caught += 1;
            assert!(armor(&world) < health && world.mechs[0].velocity.z < -200, "it hurts, and throws them on");
            assert!(front.unwrap() > before + fp_int(300), "it leaves them a way on");
        } else if let (Some(front), Some(last)) = (front, last) {
            assert!(front < last, "it never stands still");
        }
        last = front;
    }
    assert!((1..=6).contains(&caught), "{caught}");
    assert!(world.mechs[0].alive(), "one time is not the end");
}

#[test]
fn it_goes_the_same_way_every_time_and_from_any_moment_on() {
    let mut world = perigee();
    let (mut pilot, mut rival) = (Pilot::new(4), Bot::new(54, 0x8000));
    for _ in 0..6 {
        let (mut copy, mut flown, mut copied) = (world.clone(), pilot.clone(), rival.clone());
        for _ in 0..900 {
            let inputs = [pilot.think(&world), rival.think(&world, 1)];
            world.step(&inputs);
            let inputs = [flown.think(&copy), copied.think(&copy, 1)];
            copy.step(&inputs);
            assert_eq!(world.checksum(), copy.checksum());
        }
    }
    assert!(world.mission.unwrap().goal > THROUGH, "it got far enough to see something of it");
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
fn it_only_ever_falls_and_in_the_end_it_strikes() {
    let mut world = perigee();
    let height = |world: &World| world.mission.as_ref().unwrap().fall.unwrap().height();
    let mut last = height(&world);
    assert_eq!(last, 420);
    for _ in 0..60 * 260 {
        wait(&mut world, 1, Input::default(), |_| {});
        assert!(height(&world) <= last);
        last = height(&world);
    }
    let mission = world.mission.as_ref().unwrap();
    assert!(world.mechs[0].alive() && mission.outcome == Some(Outcome::Lost), "{:?}", mission.outcome);
}

/// The height of the ship's axis, and where the face of its head is.
const LEVEL: i32 = 2_200;
const FACE: i32 = -7_800;

/// The goals by their place in the list.
const ENGINES: usize = 1;
const THROUGH: usize = 2;
const RIVAL: usize = 3;
const CANNON: usize = 4;

fn goal(world: &World) -> usize {
    world.mission.as_ref().unwrap().goal
}

/// The player in between the main engines, with these of them gone already.
fn after(drives: &[usize]) -> World {
    at_the_engines(perigee(), drives)
}

fn at_the_engines(mut world: World, drives: &[usize]) -> World {
    world.mechs[0].position = BETWEEN;
    wait(&mut world, 2, Input::default(), |_| {});
    assert_eq!(goal(&world), ENGINES);
    let first = drive(&world, 0);
    for index in drives {
        world.mission.as_mut().unwrap().fixtures[first + index].armor = Fp::ZERO;
        wait(&mut world, 2, Input::default(), |_| {});
    }
    world
}

const BETWEEN: Vec3Fp = Vec3Fp::ints(0, LEVEL, 6_100);

/// The player past the bow, where the rival waits.
fn out() -> World {
    past_the_bow(perigee())
}

fn past_the_bow(world: World) -> World {
    let mut world = at_the_engines(world, &[0, 1]);
    assert_eq!(goal(&world), THROUGH);
    world.mechs[0].position = Vec3Fp::ints(0, LEVEL + 20, -700);
    wait(&mut world, 60, Input::default(), |_| {});
    assert_eq!(goal(&world), RIVAL);
    world
}

/// The player with only the falling head left, and the great cannon ahead of it.
fn alone() -> World {
    let mut world = out();
    world.mechs[1].armor = world.tuning_of(1).armor_max / 3;
    wait(&mut world, 2, Input::default(), |_| {});
    assert_eq!(goal(&world), CANNON);
    wait(&mut world, 60 * 5, Input::default(), |_| {});
    world
}

fn drive(world: &World, index: usize) -> usize {
    world.fixtures().iter().position(|fixture| fixture.kind == FixtureKind::Drive).unwrap() + index
}

fn whole(world: &World, name: &str) -> usize {
    world.standing_sections().filter(|(_, section, whole)| section.name == name && *whole).count()
}

#[test]
fn it_breaks_up_piece_by_piece() {
    let count = |world: &World| {
        ["stern", "rampart", "gallery", "prow", "engine", "wing_in", "wing_out", "arch", "brow", "tusk"]
            .map(|name| whole(world, name))
    };
    assert_eq!(count(&perigee()), [1, 4, 2, 1, 6, 2, 2, 1, 2, 4]);
    // An engine takes nothing else with it, but its fire.
    let mut world = after(&[1]);
    assert_eq!(count(&world), [1, 4, 2, 1, 5, 2, 2, 1, 2, 4]);
    world = after(&[0, 1]);
    assert_eq!(count(&world), [1, 4, 2, 1, 4, 2, 2, 1, 2, 4]);
    // Its hulls tear open on one side after the other ahead of whoever has to get through.
    wait(&mut world, 60 * 3, Input::default(), |_| {});
    assert_eq!(count(&world), [0, 2, 1, 1, 4, 2, 2, 1, 2, 4]);
    // And all the rest of them goes with the fire, or a moment after they are out.
    let mut world = out();
    wait(&mut world, 60 * 2, Input::default(), |_| {});
    assert_eq!(count(&world), [0, 0, 0, 0, 4, 2, 2, 1, 2, 4]);
    let world = alone();
    assert_eq!(count(&world), [0, 0, 0, 0, 0, 0, 0, 0, 2, 4], "its head falls on");
    assert!(world.chunks().count() > 20 && world.plumes().count() == 0);
    // Nothing stands on what is not there any more, but on the head.
    let guns = world.fixtures().iter().filter(|fixture| fixture.standing() && fixture.kind.is_gun());
    assert!(guns.clone().count() > 5);
    for gun in guns {
        assert!(gun.position.z < -1_400 || gun.position.z > 5_450, "{:?} at {:?}", gun.kind, gun.position);
    }
}

#[test]
fn no_weapon_breaks_the_ship_and_its_fire_burns() {
    let mut world = perigee();
    let shoots = Input { buttons: Buttons::RIGHT_HAND.with(Buttons::SHOULDERS).with(Buttons::LEFT_HAND), ..Input::default() };
    world.mechs[0].position = Vec3Fp::ints(380, LEVEL, 5_200);
    let walls = |world: &World| {
        let props = world.arena.props().iter().zip(&world.props);
        props.filter(|(prop, state)| prop.kind == PropKind::Section && !state.broken).count()
    };
    let before = walls(&world);
    let mut bursts = 0;
    wait(&mut world, 60 * 10, shoots, |world| {
        bursts += world.events.iter().filter(|event| matches!(event.kind, EventKind::Burst { .. })).count();
    });
    assert!(bursts > 10 && walls(&world) == before);

    let mut world = perigee();
    let (from, ..) = world.plumes().next().unwrap();
    let armor = world.mechs[0].armor;
    world.mechs[0].position = from + Vec3Fp::ints(0, -10, 200);
    (0..13).for_each(|_| world.step(&[Input::default(); 2]));
    assert!(world.mechs[0].armor < armor);

    // Light mechs too, whichever side they are on.
    let mut world = after(&[]);
    wait(&mut world, 60 * 6, Input::default(), |_| {});
    let light = [3, 11];
    for _ in 0..60 * 8 {
        let Some((from, ..)) = world.plumes().next() else { break };
        let troops = &mut world.battle.as_mut().unwrap().troops;
        light.iter().for_each(|index| troops[*index].position = from + Vec3Fp::ints(0, -10, 200));
        world.step(&[Input::default(); 2]);
    }
    assert!(light.iter().all(|index| !world.battle.as_ref().unwrap().troops[*index].alive()));
}

/// Both burn, then one at a time stops for some seconds. What hits it then goes in, and what hits it before doesn't.
#[test]
fn an_engine_is_only_open_between_two_bursts_of_its_fire() {
    let mut world = after(&[]);
    let armor = |world: &World| [0, 1].map(|index| world.fixtures()[drive(world, index)].armor);
    let whole = armor(&world)[0];
    let (mut opened, mut both) = ([0; 2], 0);
    for _ in 0..60 * 14 {
        world.mechs[0].position = BETWEEN;
        wait(&mut world, 1, Input::default(), |_| {});
        let open = [0, 1].map(|index| world.breath(index) != Some(Breath::Burns));
        (0..2).for_each(|index| opened[index] += u32::from(open[index]));
        both += u32::from(open == [true; 2]);
        assert_eq!(world.plumes().count(), 6 - open.iter().filter(|open| **open).count(), "one that is open doesn't burn");
    }
    assert!(opened.iter().all(|ticks| (60 * 5..60 * 9).contains(ticks)), "{opened:?}");
    assert!(both < 30, "there is always one to keep away from: {both}");

    // The same cannon, held on one of them from right behind it.
    let mut world = after(&[]);
    let at = world.fixtures()[drive(&world, 1)].muzzle() + Vec3Fp::ints(-260, 0, 420);
    let (mut shut, mut hurt) = (Fp::ZERO, Fp::ZERO);
    let mut ticks = 0;
    while world.breath(1).is_some() {
        world.mechs[0].position = at;
        world.mechs[0].velocity = Vec3Fp::ZERO;
        let to = world.fixtures()[drive(&world, 1)].muzzle() - world.mechs[0].middle();
        let (yaw, pitch) = (yaw_of(to.flat()), angle_of(to.flat().length(), to.y) as i16);
        let shoots = Input { yaw, pitch, buttons: Buttons::RIGHT_HAND, ..Input::default() };
        let (before, burns) = (armor(&world)[1], world.breath(1) == Some(Breath::Burns));
        wait(&mut world, 1, shoots, |_| {});
        let lost = before - armor(&world)[1].max(Fp::ZERO);
        *if burns { &mut shut } else { &mut hurt } += lost;
        ticks += 1;
        assert!(ticks < 60 * 40, "it never broke");
    }
    assert!(shut < whole / 4 && hurt > whole / 2, "{shut} while it burned and {hurt} while it was open");
}

/// Somebody who is known doesn't die on the ship. They have seen enough, and go.
#[test]
fn the_rival_at_the_bow_leaves_at_half_of_their_armor() {
    let mut world = perigee();
    world.cast(1, Ace::Volans, &[Loadout::default()], 0);
    let mut world = past_the_bow(world);
    assert!(world.mechs[1].alive());
    let whole = world.tuning_of(1).armor_max;
    world.mechs[1].armor = whole * 6 / 10;
    wait(&mut world, 60, Input::default(), |_| {});
    assert_eq!(goal(&world), RIVAL, "not yet");
    world.mechs[1].armor = whole * 4 / 10;
    wait(&mut world, 2, Input::default(), |_| {});
    assert_eq!(goal(&world), CANNON);
    assert!(world.is_leaving(1) && world.rival(1).unwrap().beaten == 0, "they are seen to go, and nobody has beaten them");
    wait(&mut world, 60 * 20, Input::default(), |world| assert!(!world.mechs[1].alive(), "they don't come back"));
}

/// How many light mechs of a side are there.
fn light_ones(world: &World, side: u8) -> usize {
    world.battle.as_ref().unwrap().troops.iter().filter(|troop| troop.side == side && troop.alive()).count()
}

/// They are on their way before the player is there, and a few are quick and the others heavy.
#[test]
fn the_light_ones_come_to_the_engines_while_the_player_does() {
    let mut world = perigee();
    let mut pilot = Pilot::new(3);
    let (mut came, mut nearest) = (None, i32::MAX);
    while goal(&world) == 0 {
        let input = pilot.think(&world);
        world.step(&[input, Input::default()]);
        if came.is_none() && light_ones(&world, 1) > 0 {
            came = Some(world.tick);
            let foes = &world.battle.as_ref().unwrap().troops[8..];
            let gaps = foes.iter().filter(|troop| troop.alive()).map(|troop| troop.position - world.mechs[0].position);
            nearest = gaps.map(|gap| gap.length().to_num()).min().unwrap();
        }
    }
    assert!(came.is_some_and(|came| world.tick - came > 200) && nearest > 2_000, "{came:?} of {}, {nearest} m off", world.tick);
    assert_eq!((light_ones(&world, 0), light_ones(&world, 1)), (8, 8));
    let count = |kind| world.battle.as_ref().unwrap().troops[8..].iter().filter(|troop| troop.kind == kind).count();
    assert_eq!((count(TroopKind::Garfish), count(TroopKind::Grouper)), (5, 3));
}

/// Once, and only once the player is past the head. Whoever takes the cannon is rid of them.
#[test]
fn the_light_ones_come_for_the_cannon_once_and_it_is_the_end_of_them() {
    let mut world = alone();
    world.mission.as_mut().unwrap().fall.as_mut().unwrap().left = 60 * 90;
    assert_eq!((light_ones(&world, 0), light_ones(&world, 1)), (0, 0), "it is quiet on the way there");
    let cannon = world.great_cannon().unwrap();
    // On the way to it, and out of its reach.
    let near = cannon + Vec3Fp::ints(0, 0, 1_400);
    hang(&mut world, near, 300, Input::default());
    assert_eq!((light_ones(&world, 0), light_ones(&world, 1)), (0, 8));
    let first = world.mechs.len() + 8;
    world.battle.as_mut().unwrap().troops[8].armor = Fp::ZERO;
    world.battle.as_mut().unwrap().troops[8].down_ticks = 200;
    hang(&mut world, near, 60 * 12, Input::default());
    assert!(light_ones(&world, 1) == 7 && !world.unit(first).alive, "nobody comes a second time");
    hang(&mut world, cannon, 1, Input::default());
    assert!(world.has_great_shot() && light_ones(&world, 1) == 0);
    hang(&mut world, IN_FRONT, 60 * 12, Input::default());
    assert_eq!(light_ones(&world, 1), 0);
}

/// A gun that has to be wound up, and one that only does anything from close by, each with nothing beside it. Neither gets
/// the pilot stuck. Nobody shoots back, as that is not what this is about.
#[test]
fn slow_guns_and_short_ones_break_the_engines_too() {
    let harmless = Tuning { gar_damage: Fp::ZERO, group_damage: Fp::ZERO, ..Tuning::default() };
    for gun in ["volute", "thresher"] {
        for seed in 1..=6 {
            let mech = made_of(&[(Slot::RightHand, gun), (Slot::LeftHand, "floodgate"), (Slot::Shoulders, "falselight")]);
            let mut world = World::for_mission(MissionKind::Perigee, harmless, mech, Loadout::default());
            let mut pilot = Pilot::new(seed);
            while goal(&world) <= ENGINES {
                let input = pilot.think(&world);
                world.step(&[input, Input::default()]);
                assert!(world.tick < 60 * 60 && world.mechs[0].alive(), "{gun}, seed {seed}: still there");
            }
        }
    }
}

/// The player in front of the falling head, with the great cannon. It hangs where it is put.
fn armed(mech: Loadout) -> World {
    let mut world = alone();
    world.mechs[0].loadout = mech;
    world.mission.as_mut().unwrap().fall.as_mut().unwrap().left = 60 * 90;
    let cannon = world.great_cannon().expect("it waits for somebody");
    assert!(!world.has_great_shot());
    hang(&mut world, cannon, 1, Input::default());
    assert!(world.has_great_shot() && world.great_cannon().is_none());
    world
}

/// Steps with the player held in one place, so that only where that is counts.
fn hang(world: &mut World, at: Vec3Fp, ticks: u32, input: Input) {
    for _ in 0..ticks {
        world.mechs[0].position = at;
        world.mechs[0].velocity = Vec3Fp::ZERO;
        wait(world, 1, input, |_| {});
    }
}

/// Straight in front of the shaft, and looking down it.
const IN_FRONT: Vec3Fp = Vec3Fp::ints(0, LEVEL - 10, FACE - 2_600);
/// Dashing away from it with the trigger held.
const ASTERN: Input =
    Input { move_forward: -127, move_right: 0, yaw: 0x8000, pitch: 0, buttons: Buttons::RIGHT_HAND.with(Buttons::QUICK_BOOST) };
const LETS_GO: Input = Input { buttons: Buttons::QUICK_BOOST, ..ASTERN };

fn shot(world: &World) -> GreatShot {
    world.mission.as_ref().unwrap().shot
}

/// Gathers until it is full, and on until it points at the heart, or away from it.
fn fill(world: &mut World, on_it: bool) {
    let mut ticks = 0;
    while shot(world).charge < 1 || (shot(world).sure > 0) != on_it {
        hang(world, IN_FRONT, 1, ASTERN);
        ticks += 1;
        assert!(ticks < 60 * 30, "{:?}", shot(world));
    }
}

#[test]
fn only_the_great_shot_ends_it_and_it_is_the_same_for_every_mech() {
    for (name, mech) in mechs() {
        let mut world = armed(mech);
        // Let go too early nothing comes of it.
        hang(&mut world, IN_FRONT, 120, ASTERN);
        assert!(shot(&world).charge > 0, "{name}");
        hang(&mut world, IN_FRONT, 400, LETS_GO);
        assert!(shot(&world).charge == 0 && shot(&world).burning == 0, "{name}: {:?}", shot(&world));
        fill(&mut world, true);
        hang(&mut world, IN_FRONT, 1, LETS_GO);
        assert!(shot(&world).hits && shot(&world).burning > 0, "{name}");
        hang(&mut world, IN_FRONT, 90, LETS_GO);
        assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Won), "{name}");
        // And then all of the head goes.
        hang(&mut world, IN_FRONT, 60 * 4, LETS_GO);
        assert_eq!(["hilt", "shank", "brow", "tusk"].map(|name| whole(&world, name)), [0; 4]);
    }
}

#[test]
fn the_great_shot_is_only_good_from_straight_in_front() {
    let gathered = |at: Vec3Fp| {
        let mut world = armed(Loadout::default());
        hang(&mut world, at, 200, ASTERN);
        (world.lined_up(), world.mission.unwrap().shot.charge)
    };
    let (sees, full) = gathered(IN_FRONT);
    // How much there is after 200 ticks depends on how often the guns hit meanwhile.
    assert!(sees && full > fp_int(1) / 4, "{full}");
    // To the side, over it, and beside the head itself.
    for off in [Vec3Fp::ints(900, 0, 0), Vec3Fp::ints(0, 800, 0), Vec3Fp::ints(2_100, 0, 3_000)] {
        assert_eq!(gathered(IN_FRONT + off), (false, Fp::ZERO), "{off:?}");
    }
    // Whoever slips to the side with a full charge burns the armor and not the heart.
    let mut world = armed(Loadout::default());
    fill(&mut world, true);
    let aside = IN_FRONT + Vec3Fp::ints(900, 0, 0);
    hang(&mut world, aside, 20, ASTERN);
    hang(&mut world, aside, 60 * 2, LETS_GO);
    assert_eq!(world.mission.as_ref().unwrap().outcome, None);
}

#[test]
fn a_shot_that_misses_leaves_half_of_the_charge() {
    let mut world = armed(Loadout::default());
    fill(&mut world, false);
    hang(&mut world, IN_FRONT, 1, LETS_GO);
    assert!(shot(&world).burning > 0 && !shot(&world).hits && shot(&world).charge == Fp::ONE / 2);
    // With the trigger held again the next one is on its way.
    hang(&mut world, IN_FRONT, 90, ASTERN);
    assert_eq!(world.mission.as_ref().unwrap().outcome, None);
    assert!(shot(&world).charge > Fp::ONE / 3, "{:?}", shot(&world));
    fill(&mut world, true);
    hang(&mut world, IN_FRONT, 90, LETS_GO);
    assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Won));
}

/// It is meant to be forgiving: even whoever only looks at the heart and does nothing about the pull has it in
/// the sight often enough.
#[test]
fn the_cannon_pulls_but_not_too_hard() {
    let mut world = armed(Loadout::default());
    fill(&mut world, true);
    let (mut sure, mut longest, mut off) = (0, 0, 0);
    for _ in 0..60 * 20 {
        hang(&mut world, IN_FRONT, 1, ASTERN);
        off = if shot(&world).sure > 0 { 0 } else { off + 1 };
        sure += u32::from(off == 0);
        longest = longest.max(off);
    }
    assert!((60 * 9..60 * 18).contains(&sure), "{sure} of 1200 ticks");
    assert!(longest < 60 * 2, "{longest} ticks without a chance");
}

#[test]
fn only_a_dash_astern_stays_ahead_of_it() {
    let goes = |input: Input, ticks: u32| {
        let mut world = armed(Loadout::default());
        world.mechs[0].position = IN_FRONT;
        for _ in 0..ticks {
            wait(&mut world, 1, input, |_| {});
        }
        world
    };
    let start = 2_600;
    let astern = goes(ASTERN, 60 * 8);
    assert!(astern.lead() > start && astern.lead() < 4_000 && astern.lined_up(), "{}", astern.lead());
    assert_eq!(shot(&astern).charge, 1);
    // The afterburner's button does the same, whether or not the stick is pulled back with it.
    for move_forward in [0, -127] {
        let buttons = Buttons::RIGHT_HAND.with(Buttons::AFTERBURNER);
        let other = goes(Input { move_forward, buttons, ..ASTERN }, 60 * 8);
        assert_eq!((other.lead(), shot(&other).charge), (astern.lead(), Fp::ONE));
    }
    // Without the dash it comes nearer, and nothing gathers.
    let back = goes(Input { buttons: Buttons::RIGHT_HAND, ..ASTERN }, 60 * 8);
    assert!(back.lead() < start - 200 && shot(&back).charge == 0, "{}", back.lead());
    // In the end the air burns, but it runs nobody over.
    let mut idles = goes(Input { move_forward: 0, buttons: Buttons::RIGHT_HAND, ..ASTERN }, 60 * 20);
    assert!(idles.too_near() && idles.lead() > 200, "{}", idles.lead());
    let mut burns = false;
    wait(&mut idles, 12, Input::default(), |world| {
        burns |= world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::Burned { .. }));
    });
    assert!(burns);
}

#[test]
fn every_gun_stands_on_something() {
    let world = perigee();
    for fixture in world.fixtures().iter().filter(|fixture| fixture.kind.is_gun() && !fixture.shut) {
        let at = fixture.position;
        let inside = |at: Fp, min: Fp, max: Fp| at >= min && at <= max;
        let stands = world
            .solids()
            .any(|solid| solid.max.y == at.y && inside(at.x, solid.min.x, solid.max.x) && inside(at.z, solid.min.z, solid.max.z));
        assert!(stands, "{:?} at {at:?} stands on nothing", fixture.kind);
    }
}

/// How it goes over many runs with each of them. For balancing by hand.
#[test]
#[ignore = "prints, and takes a while"]
fn how_it_goes() {
    for (name, mech) in mechs() {
        let runs = std::thread::scope(|scope| {
            let part =
                |part: u32| scope.spawn(move || (1..=15).map(|run| play(part * 15 + run, false, mech)).collect::<Vec<_>>());
            let parts: Vec<_> = (0..4).map(part).collect();
            parts.into_iter().flat_map(|part| part.join().unwrap()).collect::<Vec<_>>()
        });
        let mission = |world: &World| world.mission.clone().unwrap();
        let won: Vec<_> = runs.iter().filter(|(_, world)| mission(world).outcome == Some(Outcome::Won)).collect();
        let mean = |of: &dyn Fn(&Run) -> f32| won.iter().map(|run| of(run)).sum::<f32>() / won.len().max(1) as f32;
        let lost_at: Vec<_> = (0..6).map(|goal| runs.iter().filter(|(goals, _)| goals.len() == goal).count()).collect();
        let times: Vec<_> = (0..6).map(|goal| (mean(&|(goals, _)| goals[goal] as f32 / 60.0) * 10.0).round() / 10.0).collect();
        println!(
            "{name}: won {} of {}, lost at each goal {lost_at:?} ({} of them by its fall). When won: goals at {times:?} s, armor left {:.0}, height left {:.0} km",
            won.len(),
            runs.len(),
            runs.iter().filter(|(_, world)| mission(world).fall.unwrap().left == 0).count(),
            mean(&|(_, world)| world.mechs[0].armor.to_num()),
            mean(&|(_, world)| mission(world).fall.unwrap().height().to_num()),
        );
    }
}

#[test]
fn a_blade_makes_way_for_the_great_shot() {
    let mut world = alone();
    let draws = Input { buttons: Buttons::BLADE, ..Input::default() };
    wait(&mut world, 1, draws, |_| {});
    let mut lit = false;
    while !world.has_great_shot() {
        // On the way to the cannon, and then there.
        world.mechs[0].position = if lit { world.great_cannon().unwrap() } else { Vec3Fp::ints(-1_900, LEVEL, FACE - 1_000) };
        world.mechs[0].blade.heat = Fp::ZERO;
        wait(&mut world, 1, Input::default(), |_| {});
        lit |= world.mechs[0].blade.lit();
    }
    assert!(lit, "it was out before");
    wait(&mut world, 60, Input::default(), |_| {});
    assert!(!world.mechs[0].blade.open());
    wait(&mut world, 60, draws, |_| {});
    assert!(!world.mechs[0].blade.open(), "and can't be drawn");
}

/// Lining up is the pilot's work, but nothing that is lost by it, and what is let go of drifts back.
#[test]
fn burning_astern_it_is_steered_to_all_sides_and_loses_nothing() {
    let mut world = armed(Loadout::default());
    let heart = world.fixtures().iter().find(|fixture| fixture.kind == FixtureKind::Heart).unwrap().muzzle();
    world.mechs[0].position = Vec3Fp { y: heart.y, ..IN_FRONT };
    let off = |world: &World| world.mechs[0].middle() - heart;
    let mut lit = 0;
    let mut straight = world.clone();
    wait(&mut straight, 180, ASTERN, |world| {
        lit += world.events.iter().filter(|event| matches!(event.kind, EventKind::BurnsAstern)).count();
    });
    assert!(lit == 1 && shot(&straight).astern == 1, "lit {lit} times");
    // It looks astern, so its right is toward -x.
    let steer = Input { move_right: 127, buttons: ASTERN.buttons.with(Buttons::JUMP), ..ASTERN };
    wait(&mut world, 180, steer, |_| {});
    let there = off(&world);
    assert!(there.x < -150 && there.y > 150, "{there:?}");
    assert!((world.lead() - straight.lead()).abs() < 12, "{} and {}", world.lead(), straight.lead());
    wait(&mut world, 60 * 15, ASTERN, |_| {});
    let back = off(&world);
    assert!(back.x.abs() < 40 && back.y.abs() < 40, "{back:?}");
}
