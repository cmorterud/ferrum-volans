//! The rocket launch, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Bot, Buttons, EventKind, FixtureKind, Fp, Input, Loadout, MissionKind, Objective, Outcome, Pilot, Slot, Tuning, Vec3Fp, World,
    fp_int,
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
                        lines.push(format!("  goal {goal}: {} runs, {first} to {half} to {last} s, hull {low} to {} to {}", took.len(), hull[hull.len() / 2], hull[hull.len() - 1]));
                    }
                }
                let falls: usize = runs.iter().map(|run| run.falls).sum();
                lines.push(format!("  fell {falls} times"));
                println!("{}", lines.join("\n"));
            });
        }
    });
}

#[test]
#[ignore = "debug"]
fn debug_orbit() {
    for seed in 1..=4 {
        let mut world = liftoff();
        world.mechs[0].position.x += fp_int(seed as i32 % 9 * 11 - 44);
        let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
        let mut hits = std::collections::BTreeMap::new();
        while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 6 {
            let inputs = [pilot.think(&world), rival.think(&world, 1)];
            let (hull, goal) = (world.rocket().unwrap().hull, world.mission.as_ref().unwrap().goal);
            world.step(&inputs);
            for event in world.events.iter().filter(|event| event.mech == 0) {
                if let EventKind::Hit { by, damage, .. } = event.kind {
                    let who = if by == 1 { "rival".into() } else if by < world.first_fixture() { "light".into() } else { format!("{:?}", world.fixtures()[by - world.first_fixture()].kind) };
                    *hits.entry((goal, who)).or_insert(0) += damage.to_num::<i32>();
                }
            }
            let lost = (hull - world.rocket().unwrap().hull).to_num::<i32>();
            if lost > 0 { *hits.entry((goal, "rocket".into())).or_insert(0) += lost; }
            if goal == 5 && world.tick % 300 == 0 {
                let gens: Vec<i32> = world.fixtures().iter().filter(|f| f.kind == FixtureKind::Generator).map(|f| f.armor.to_num()).collect();
                let p = world.mechs[0].position;
                println!("{seed} t{} at {:.0} {:.0} {:.0} armor {} gens {gens:?} hull {} rival {}", world.tick / 60, p.x.to_num::<f32>(), p.y.to_num::<f32>(), p.z.to_num::<f32>(), world.mechs[0].armor, world.rocket().unwrap().hull, world.mechs[1].armor);
            }
        }
        println!("{seed} {:?} {hits:?}", world.mission.as_ref().unwrap().outcome);
    }
}
