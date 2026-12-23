//! The colony whose wall is blown out, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Bot, Buttons, EventKind, FixtureKind, Fp, GAPS, Input, Loadout, MissionKind, Outcome, Piece, Pilot, Slot, Tuning, Vec3Fp,
    WALL_BREAKS, World, WreckKind, fp_int,
};

fn blowout() -> World {
    let mech = Loadout::default();
    World::for_mission(MissionKind::Blowout, Tuning::default(), mech, mech)
}

/// The tick that each goal was reached in, and how it all ended.
type Run = (Vec<u32>, World);

/// `settings` are numbers of the tuning to try, by name.
fn play(seed: u32, stubborn: bool, mech: Loadout, settings: &[(&str, f32)]) -> Run {
    let mut tuning = Tuning::default();
    for (name, value) in settings {
        Tuning::param(name).unwrap().set(&mut tuning, Fp::from_num(*value));
    }
    let mut world = World::for_mission(MissionKind::Blowout, tuning, mech, Loadout::default());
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

/// How it goes over many runs with each of them. For balancing by hand. `SET="air_speed=60 wreck_gap=1"` tries
/// other numbers, and `RUNS` says how many for each mech.
#[test]
#[ignore = "prints, and takes a while"]
fn how_it_goes() {
    let set = std::env::var("SET").unwrap_or_default();
    let settings: Vec<(&str, f32)> =
        set.split_whitespace().map(|one| one.split_once('=').unwrap()).map(|(name, value)| (name, value.parse().unwrap())).collect();
    let each: u32 = std::env::var("RUNS").map_or(60, |runs| runs.parse().unwrap());
    let stubborn = std::env::var("STUBBORN").is_ok();
    for (name, mech) in mechs() {
        let settings = &settings;
        let runs: Vec<Run> = std::thread::scope(|scope| {
            let part = |part: u32| {
                scope.spawn(move || (0..each / 4).map(|run| play(part + run * 4 + 1, stubborn, mech, settings)).collect::<Vec<_>>())
            };
            let parts: Vec<_> = (0..4).map(part).collect();
            parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
        });
        let mission = |world: &World| world.mission.clone().unwrap();
        let won: Vec<_> = runs.iter().filter(|(_, world)| mission(world).outcome == Some(Outcome::Won)).collect();
        let mean = |of: &dyn Fn(&Run) -> f32| (won.iter().map(|run| of(run)).sum::<f32>() / won.len().max(1) as f32 * 10.0).round() / 10.0;
        let lost = |goal: usize| runs.iter().filter(move |(goals, world)| goals.len() == goal && mission(world).outcome.is_some());
        let lost_at: Vec<_> = (0..4).map(|goal| lost(goal).count()).collect();
        let endless = runs.iter().filter(|(_, world)| mission(world).outcome.is_none()).count();
        let out = runs.iter().filter(|(_, world)| world.air_left() == Some(Fp::ZERO)).count();
        let times: Vec<_> = (0..4).map(|goal| mean(&|(goals, _)| goals[goal] as f32 / 60.0)).collect();
        println!(
            "{name}: won {} of {}, lost at each goal {lost_at:?}, {out} of them outside, {endless} never ended. When won: goals at {times:?} s, armor left {}",
            won.len(),
            runs.len(),
            mean(&|(_, world)| world.mechs[0].armor.to_num()),
        );
    }
}
