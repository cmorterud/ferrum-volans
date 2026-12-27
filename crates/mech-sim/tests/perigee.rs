//! The falling fortress, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Bot, Buttons, EventKind, FixtureKind, Fp, GreatShot, Input, Loadout, MissionKind, Outcome, Pilot, PropKind, Slot, Tuning,
    Vec3Fp, World, fp_int,
};

fn perigee() -> World {
    let mech = Loadout::default();
    World::for_mission(MissionKind::Perigee, Tuning::default(), mech, mech)
}

/// The tick that each goal was reached in, and how it all ended.
type Run = (Vec<u32>, World);

/// Every tick in which a goal was reached, and the world at the end.
fn play(seed: u32, stubborn: bool, mech: Loadout) -> Run {
    let mut world = World::for_mission(MissionKind::Perigee, Tuning::default(), mech, Loadout::default());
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
    std::thread::scope(|scope| {
        for (name, mech) in mechs() {
            scope.spawn(move || {
                // It wins about six of seven, so a few runs may all end the same way.
                let ends: Vec<_> = (1..=28).map(|seed| play(seed, false, mech).1).collect();
                let count = |wanted| ends.iter().filter(|world| world.mission.as_ref().unwrap().outcome == Some(wanted)).count();
                let (won, lost) = (count(Outcome::Won), count(Outcome::Lost));
                assert!(won >= 1 && lost >= 1 && won + lost == ends.len(), "{name}: won {won}, lost {lost}");
            });
        }
    });
}

/// Flies until the first goal is reached or it is all over. Says how many seconds that took, and what armor is left.
fn fly_through(seed: u32, stubborn: bool) -> (f32, Fp) {
    let mut world = perigee();
    let mut pilot = Pilot::new(seed);
    pilot.stubborn = stubborn;
    world.mechs[0].position.x += fp_int(seed as i32 * 15 - 40);
    let mut armor = Fp::ZERO;
    while world.mission.as_ref().is_some_and(|mission| mission.goal == 0 && mission.outcome.is_none()) {
        // The goal gives some back.
        armor = world.mechs[0].armor;
        let input = pilot.think(&world);
        world.step(&[input, Input::default()]);
        assert!(world.tick < 60 * 60, "it never got there: {:?}", world.mechs[0].position);
    }
    (world.tick as f32 / 60.0, if world.mechs[0].alive() { armor } else { Fp::ZERO })
}

#[test]
fn the_ship_can_be_flown_through_and_dodging_is_worth_it() {
    let (mut dodging, mut straight) = (Fp::ZERO, Fp::ZERO);
    for seed in 1..=8 {
        let (seconds, armor) = fly_through(seed, false);
        assert!((18.0..32.0).contains(&seconds), "it took {seconds} s");
        assert!(armor > 800, "seed {seed}: {armor}");
        dodging += armor;
        straight += fly_through(seed, true).1;
    }
    // Whoever doesn't dodge takes at least a quarter more on the way.
    let whole = perigee().mechs[0].armor * 8;
    let lost = |left: Fp| (whole - left).to_num::<i64>();
    assert!(lost(straight) * 4 > lost(dodging) * 5, "{dodging} and {straight} left of {whole}");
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
    assert!(world.mission.unwrap().goal >= 2, "it got far enough to see something of it");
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
    for _ in 0..60 * 200 {
        wait(&mut world, 1, Input::default(), |_| {});
        assert!(height(&world) <= last);
        last = height(&world);
    }
    let mission = world.mission.as_ref().unwrap();
    assert!(world.mechs[0].alive() && mission.outcome == Some(Outcome::Lost), "{:?}", mission.outcome);
}

/// The player past the first goals, with these drives gone already.
fn after(drives: &[usize]) -> World {
    let mut world = perigee();
    world.mechs[0].position = Vec3Fp::ints(0, 1_120, -1_200);
    wait(&mut world, 2, Input::default(), |_| {});
    let first = drive(&world, 0);
    for index in drives {
        world.mission.as_mut().unwrap().fixtures[first + index].armor = Fp::ZERO;
        wait(&mut world, 60 * 5, Input::default(), |_| {});
    }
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
    assert_eq!(count(&perigee()), [1, 4, 2, 1, 4, 2, 2, 1, 2, 4]);
    // Two outer ones, or both of one side. Either way the stern and what was in front of it are gone too.
    assert_eq!(count(&after(&[0, 3])), [0, 2, 2, 1, 2, 2, 0, 1, 2, 4]);
    assert_eq!(count(&after(&[0, 1])), [0, 2, 2, 1, 2, 1, 1, 1, 2, 4]);
    let world = after(&[0, 1, 2, 3]);
    assert_eq!(count(&world), [0, 0, 0, 0, 0, 0, 0, 0, 2, 4], "its head falls on");
    assert!(world.chunks().count() > 20 && world.plumes().count() == 0);
    // Nothing stands on what is not there any more, but on the head.
    let guns = world.fixtures().iter().filter(|fixture| fixture.standing() && fixture.kind.is_gun());
    assert!(guns.clone().count() > 5);
    for gun in guns {
        assert!(gun.position.z < -1_400 || gun.position.z > 5_100, "{:?} at {:?}", gun.kind, gun.position);
    }
}

#[test]
fn no_weapon_breaks_the_ship_and_its_fire_burns() {
    let mut world = perigee();
    let shoots = Input { buttons: Buttons::RIGHT_HAND.with(Buttons::SHOULDERS).with(Buttons::LEFT_HAND), ..Input::default() };
    world.mechs[0].position = Vec3Fp::ints(380, 1_100, 5_200);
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

    let mut world = after(&[]);
    let (from, ..) = world.plumes().next().unwrap();
    let armor = world.mechs[0].armor;
    world.mechs[0].position = from + Vec3Fp::ints(0, -10, 200);
    world.step(&[Input::default(); 2]);
    (0..12).for_each(|_| world.step(&[Input::default(); 2]));
    assert!(world.mechs[0].armor < armor);
}

/// The player in front of the falling head, with the great cannon. It hangs where it is put.
fn armed(mech: Loadout) -> World {
    let mut world = after(&[0, 1, 2, 3]);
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
const IN_FRONT: Vec3Fp = Vec3Fp::ints(0, 1_090, -5_300);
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
    for off in [Vec3Fp::ints(700, 0, 0), Vec3Fp::ints(0, 600, 0), Vec3Fp::ints(1_200, 0, 2_600)] {
        assert_eq!(gathered(IN_FRONT + off), (false, Fp::ZERO), "{off:?}");
    }
    // Whoever slips to the side with a full charge burns the armor and not the heart.
    let mut world = armed(Loadout::default());
    fill(&mut world, true);
    let aside = IN_FRONT + Vec3Fp::ints(700, 0, 0);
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
    let start = 1_500;
    let astern = goes(ASTERN, 60 * 8);
    assert!(astern.lead() > start && astern.lead() < 2_600 && astern.lined_up(), "{}", astern.lead());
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
    let mut world = after(&[0, 1, 2, 3]);
    let draws = Input { buttons: Buttons::BLADE, ..Input::default() };
    wait(&mut world, 1, draws, |_| {});
    let mut lit = false;
    while !world.has_great_shot() {
        // On the way to the cannon, and then there.
        world.mechs[0].position = if lit { IN_FRONT } else { Vec3Fp::ints(1_400, 1_090, -4_800) };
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

#[test]
#[ignore = "TMPTRACE"]
fn trace() {
    let mut world = perigee();
    let (mut pilot, mut rival) = (Pilot::new(3), Bot::new(53, 0x8000));
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 4 {
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        let m = &world.mechs[0];
        for event in world.events.iter().filter(|event| event.mech == 0) {
            if let EventKind::Hit { .. } | EventKind::Burned { .. } | EventKind::Blasted { .. } | EventKind::GoalReached { .. } | EventKind::Engulfed = event.kind {
                println!("  {} {:?}", world.tick, event.kind);
            }
        }
        if world.tick % 30 == 0 {
            let drives: Vec<_> = (0..2).map(|d| (world.breath(d), world.fixtures().iter().filter(|f| f.kind == FixtureKind::Drive).nth(d).unwrap().armor.to_num::<i32>())).collect();
            println!("{} goal {} at {:?} v {:.0} armor {:.0} {:?} lock {:?} foes {} rival {:?} front {:?}", world.tick, world.mission.as_ref().unwrap().goal, m.position, m.velocity.length(), m.armor, drives, m.lock, world.units().filter(|(_, u)| u.alive && u.side == 1).count(), world.duel_with(), world.fire_front());
        }
    }
}
