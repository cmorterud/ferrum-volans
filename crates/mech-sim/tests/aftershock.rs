//! The fortress that walks, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{EventKind, Input, Loadout, MissionKind, Outcome, Pilot, Slot, Tuning, World, fp_int};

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

/// The tick that each goal was reached in, how much armor each cost, and how it all ended.
struct Run {
    goals: Vec<u32>,
    cost: [f32; 5],
    world: World,
}

fn play(seed: u32, stubborn: bool, mech: Loadout, tuning: Tuning) -> Run {
    let mut world = World::for_mission(MissionKind::Aftershock, tuning, mech, Loadout::default());
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 7 - 28);
    let mut pilot = Pilot::new(seed);
    pilot.stubborn = stubborn;
    let (mut goals, mut cost) = (Vec::new(), [0.0; 5]);
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 6 {
        // The simulation is the same every time, so each run looks about a little differently.
        let mut input = pilot.think(&world);
        input.yaw = input.yaw.wrapping_add((seed.wrapping_mul(world.tick / 20 + 7).wrapping_mul(2_654_435_761) >> 25) as u16 * 4);
        let (before, goal) = (world.mechs[0].armor, world.mission.as_ref().unwrap().goal);
        world.step(&[input, Input::default()]);
        cost[goal] += (before - world.mechs[0].armor).to_num::<f32>().max(0.0);
        goals.extend(world.events.iter().filter(|event| matches!(event.kind, EventKind::GoalReached { .. })).map(|_| world.tick));
    }
    Run { goals, cost, world }
}

/// How it goes over many runs with each of them. For balancing by hand, with SET="ankle_armor=3000 heave_damage=200".
#[test]
#[ignore = "prints, and takes a while"]
fn how_it_goes() {
    let mut tuning = Tuning::default();
    for pair in std::env::var("SET").unwrap_or_default().split_whitespace() {
        let (name, value) = pair.split_once('=').expect("name=value");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    // One that dodges nothing, and then all of them with a pilot who does.
    let stubborn = [("default, stubborn", Loadout::default(), true)];
    for (name, mech, stubborn) in stubborn.into_iter().chain(mechs().map(|(name, mech)| (name, mech, false))) {
        let runs = std::thread::scope(|scope| {
            let part =
                |part: u32| scope.spawn(move || (1..=15).map(|run| play(part * 15 + run, stubborn, mech, tuning)).collect::<Vec<_>>());
            let parts: Vec<_> = (0..4).map(part).collect();
            parts.into_iter().flat_map(|part| part.join().unwrap()).collect::<Vec<_>>()
        });
        let mission = |run: &Run| run.world.mission.clone().unwrap();
        let won: Vec<_> = runs.iter().filter(|run| mission(run).outcome == Some(Outcome::Won)).collect();
        let mean = |of: &dyn Fn(&Run) -> f32| won.iter().map(|run| of(run)).sum::<f32>() / won.len().max(1) as f32;
        let lost_at: Vec<_> = (0..5).map(|goal| runs.iter().filter(|run| run.goals.len() == goal).count()).collect();
        let times: Vec<_> = (0..5).map(|goal| (mean(&|run| run.goals[goal] as f32 / 60.0)).round()).collect();
        let cost: Vec<_> = (0..5).map(|goal| mean(&|run| run.cost[goal]).round()).collect();
        println!(
            "{name}: won {} of {}, lost at each goal {lost_at:?} ({} of them in the city or too late out). When won: goals at {times:?} s, armor lost {cost:?}, {:.0} m to the city",
            won.len(),
            runs.len(),
            runs.iter().filter(|run| mission(run).outcome == Some(Outcome::Lost) && run.world.mechs[0].armor > 0).count(),
            mean(&|run| run.world.giant.as_ref().unwrap().left_to_go().to_num()),
        );
    }
}

#[test]
#[ignore = "prints"]
fn trace() {
    let seed = std::env::var("SEED").map_or(1, |seed| seed.parse().expect("a number"));
    let name = std::env::var("MECH").unwrap_or("default".into());
    let mech = mechs().into_iter().find(|mech| mech.0 == name).expect("one of them").1;
    let mut world = World::for_mission(MissionKind::Aftershock, Tuning::default(), mech, Loadout::default());
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 7 - 28);
    let mut pilot = Pilot::new(seed);
    let start = std::time::Instant::now();
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 400 {
        let mut input = pilot.think(&world);
        input.yaw = input.yaw.wrapping_add((seed.wrapping_mul(world.tick / 20 + 7).wrapping_mul(2_654_435_761) >> 25) as u16 * 4);
        world.step(&[input, Input::default()]);
        let giant = world.giant.as_ref().unwrap();
        for event in &world.events {
            if !matches!(
                event.kind,
                EventKind::Launched { .. }
                    | EventKind::Burst { .. }
                    | EventKind::BeamCharging
                    | EventKind::BeamFired
                    | EventKind::Footfall { .. }
                    | EventKind::SparLifts { .. }
                    | EventKind::Landed { .. }
                    | EventKind::Jumped
                    | EventKind::NearMiss { .. }
                    | EventKind::PropBroken { .. }
                    | EventKind::PropHit { .. }
            ) && (event.mech == 0 || !matches!(event.kind, EventKind::Hit { .. } | EventKind::Blasted { .. }))
            {
                println!("{:7.2} {} {:?}", world.tick as f32 / 60.0, event.mech, event.kind);
            }
        }
        if world.tick % 120 == 0 {
            let mech = &world.mechs[0];
            let own = giant.frame.own(mech.position);
            println!(
                "{:7.2} goal {} armor {} energy {} at {:.0} {:.0} {:.0} own {:.0} {:.0} {:.0} rides {} | {:?} z {:.0} y {:.1} v {:.1} left {:?}",
                world.tick as f32 / 60.0,
                world.mission.as_ref().unwrap().goal,
                mech.armor.to_num::<i32>(),
                mech.energy.to_num::<i32>(),
                mech.position.x,
                mech.position.y,
                mech.position.z,
                own.x,
                own.y,
                own.z,
                giant.carries(0),
                giant.gait,
                giant.frame.at.z,
                giant.frame.at.y,
                giant.speed,
                world.mission.as_ref().unwrap().left()
            );
        }
    }
    println!("{:?} after {} in {:?}", world.mission.as_ref().unwrap().outcome, world.tick / 60, start.elapsed());
}

#[test]
#[ignore = "prints"]
fn lost() {
    let name = std::env::var("MECH").unwrap_or("default".into());
    let mech = mechs().into_iter().find(|mech| mech.0 == name).expect("one of them").1;
    for seed in 1..=60 {
        let run = play(seed, false, mech, Tuning::default());
        if run.goals.len() < 5 {
            let (giant, mech) = (run.world.giant.as_ref().unwrap(), &run.world.mechs[0]);
            let armor = mech.armor;
            println!("{seed}: armor {armor} {:?} own {:?} at {:?} {:?} {:?}", run.goals, giant.frame.own(mech.position), mech.position, giant.gait, giant.frame.at);
        }
    }
}
