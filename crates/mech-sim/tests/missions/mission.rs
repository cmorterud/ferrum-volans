//! The mission, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Bot, EventKind, Fixture, FixtureKind, Fp, Input, Loadout, MissionKind, Objective, Outcome, Pilot, Place, TroopKind,
    Tuning, Vec3Fp, World, fp_int,
};

fn landfall() -> World {
    let mech = Loadout::default();
    World::for_mission(MissionKind::Landfall, Tuning::default(), mech, mech)
}

/// Flies until the first goal is reached or it is all over. Says how many seconds that took, and how it is then.
fn cross(seed: u32, stubborn: bool) -> (f32, World) {
    let mut world = landfall();
    world.mechs[0].position.x += fp_int(seed as i32 * 17);
    let mut pilot = Pilot::new(seed);
    pilot.stubborn = stubborn;
    for tick in 0..60 * 120 {
        let input = pilot.think(&world);
        world.step(&[input, Input::default()]);
        let mission = world.mission.as_ref().unwrap();
        if mission.goal > 0 || mission.outcome.is_some() {
            return (tick as f32 / 60.0, world);
        }
    }
    panic!("it never got there: {:?}", world.mechs[0].position);
}

#[test]
fn who_dodges_gets_across_and_who_flies_straight_does_not() {
    for seed in 1..=4 {
        let (seconds, world) = cross(seed, false);
        assert_eq!(world.mission.as_ref().unwrap().outcome, None, "seed {seed}");
        assert!((28.0..45.0).contains(&seconds), "it took {seconds} s");
        assert!(world.events.iter().any(|event| event.kind == EventKind::TanksDropped) && world.mechs[0].tanks.is_none());
    }
    // Now and then somebody is lucky.
    let straight = (1..=12).map(|seed| cross(seed, true).1);
    let lost: Vec<_> = straight.filter(|world| world.mission.as_ref().unwrap().outcome == Some(Outcome::Lost)).collect();
    assert!(lost.len() >= 9, "only {} of 12 were shot down", lost.len());
    assert!(lost.iter().all(|world| world.mechs[0].position.z < 0), "they get a good part of the way");
}

fn play(seed: u32) -> World {
    let mut world = landfall();
    world.mechs[0].position.x += fp_int(seed as i32 * 23);
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 5 {
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
    }
    world
}

/// The pilot is no great player, so it doesn't win every time. Somebody at the keys has to be able to.
#[test]
fn it_can_be_won_and_lost() {
    let ends: Vec<_> = (1..=12).map(play).map(|world| (world.mission.unwrap().outcome, world.tick / 60)).collect();
    let count = |wanted| ends.iter().filter(|(outcome, _)| *outcome == Some(wanted)).count();
    assert!(count(Outcome::Won) >= 2 && count(Outcome::Won) + count(Outcome::Lost) == ends.len(), "{ends:?}");
    assert!(ends.iter().all(|(_, seconds)| *seconds > 45), "{ends:?}");
}

#[test]
fn it_goes_the_same_way_every_time_and_from_any_moment_on() {
    let mut world = landfall();
    let mut pilot = Pilot::new(3);
    for _ in 0..1_500 {
        let input = pilot.think(&world);
        world.step(&[input, Input::default()]);
    }
    let (mut copy, mut copied) = (world.clone(), pilot.clone());
    for _ in 0..900 {
        let input = pilot.think(&world);
        world.step(&[input, Input::default()]);
        let input = copied.think(&copy);
        copy.step(&[input, Input::default()]);
        assert_eq!(world.checksum(), copy.checksum());
    }
}

/// Steps with somebody who does nothing, and calls this with the world after each.
fn wait(world: &mut World, ticks: u32, mut look: impl FnMut(&World)) {
    for _ in 0..ticks {
        world.step(&[Input::default(), Input::default()]);
        look(world);
    }
}

#[test]
fn every_beam_is_seen_coming_and_stands_still_before_it_burns() {
    let mut world = landfall();
    let holds = Tuning::default().gun_holds.to_num::<f32>() * 60.0;
    let mut still: std::collections::BTreeMap<(usize, usize), (Vec3Fp, u32)> = Default::default();
    let mut fired = 0;
    wait(&mut world, 60 * 20, |world| {
        let mission = world.mission.as_ref().unwrap();
        let mut nth = (usize::MAX, 0);
        let mut now = std::collections::BTreeMap::new();
        for ray in &mission.rays {
            nth = if nth.0 == ray.gun { (ray.gun, nth.1 + 1) } else { (ray.gun, 0) };
            let before = still.get(&nth);
            if ray.warning.is_some() {
                let ticks = before.filter(|(to, _)| *to == ray.to).map_or(0, |(_, ticks)| ticks + 1);
                now.insert(nth, (ray.to, ticks));
            } else if ray.left == 1 {
                let (_, ticks) = before.expect("there was a warning");
                assert!(*ticks as f32 >= holds - 2.0, "it stood still for only {ticks} ticks");
                fired += 1;
            }
        }
        still = now;
    });
    assert!(fired > 20, "{fired}");
}

#[test]
fn nothing_of_the_base_can_be_hurt_before_its_time() {
    let world = landfall();
    let lamp = world.fixtures().iter().position(|fixture| fixture.kind == FixtureKind::Lamp).unwrap();
    assert!(!world.unit(world.first_fixture() + lamp).alive, "nobody can lock on to it");
    assert!(world.fixtures()[lamp].standing());
    // Nor is anybody of the other side about when the run over the water begins, but for the two who sleep far inside.
    assert!(!world.mechs[1].alive());
    let there: Vec<_> = world.battle.as_ref().unwrap().troops.iter().filter(|troop| troop.alive()).collect();
    assert!(there.len() == 2 && there.iter().all(|troop| troop.kind == TroopKind::Stoker && troop.sleeps()));
}

#[test]
fn everything_stands_on_something_and_the_way_in_is_clear() {
    let Arena { solids, .. } = Place::Cape.arena();
    let solids: Vec<_> = solids.iter().collect();
    let world = landfall();
    let under = |Fixture { position: at, .. }: &Fixture| {
        solids.iter().any(|solid| {
            let inside = |at: Fp, min: Fp, max: Fp| at >= min && at <= max;
            solid.max.y == at.y && inside(at.x, solid.min.x, solid.max.x) && inside(at.z, solid.min.z, solid.max.z)
        })
    };
    for fixture in world.fixtures() {
        assert!(under(fixture), "{:?} at {:?} stands on nothing", fixture.kind, fixture.position);
    }
    // Straight from the start through the gate there is water and nothing else, for whoever flies low.
    let in_the_way = solids
        .iter()
        .filter(|solid| solid.min.x < 40 && solid.max.x > -40 && solid.max.z > -5_600 && solid.min.z < 6_400 && solid.min.y < 60);
    assert_eq!(in_the_way.count(), 0);
}

#[test]
fn a_goal_reached_mends_and_calls_the_defenders() {
    let mut world = landfall();
    world.mechs[0].armor = fp_int(500);
    world.mechs[0].position = Vec3Fp::ints(0, 40, -5_200);
    let Objective::Reach(line) = MissionKind::Landfall.goals()[0].objective else { panic!("first it is a run") };
    assert!(world.mechs[0].position.z < line);
    wait(&mut world, 1, |_| {});
    assert_eq!(world.mission.as_ref().unwrap().goal, 1);
    assert_eq!(world.mechs[0].armor, fp_int(500) + Tuning::default().goal_repair);
    wait(&mut world, 60 * 4, |_| {});
    let around = world.units().take(world.first_fixture()).filter(|(_, unit)| unit.alive).count();
    assert!(around > 10, "only {around} came");
}
