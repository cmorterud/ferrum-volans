//! The snowed-in city and its bunker, played headless.
#![allow(clippy::float_arithmetic)]

use crate::common::{design, forms};
use mech_sim::{
    Blizzard, Bot, EventKind, Fp, Level, Loadout, MissionKind, Outcome, Pilot, Tuning, World, fp_int,
};

const KIND: MissionKind = MissionKind::Whiteout;
const READY_MADE: [&str; 7] = ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"];

/// As the game has it, with Cinder on guard.
fn begin(mech: Loadout, level: Level) -> World {
    let on = Fp::ONE;
    let tuning = Tuning { nerve_on: on, grab_on: on, acts_on: on, commit_on: on, ..Tuning::default() };
    let mut world = World::for_mission(KIND, tuning, mech, Loadout::default());
    world.set_mission_level(level);
    world.expect(1..2, KIND.ace(), &forms(KIND.ace()), 0, 0);
    world.set_level(1, KIND.ace().in_a_mission(level));
    world
}

fn outcome(world: &World) -> Option<Outcome> {
    world.mission.as_ref().unwrap().outcome
}

fn told(world: &World, what: impl Fn(Blizzard) -> bool) -> bool {
    world.events.iter().any(|event| matches!(event.kind, EventKind::InTheStorm(it) if what(it)))
}

/// Plays it to its end, and says in which second each goal was reached and with how much of its armor left, and how often the
/// bunker was fed.
fn play(seed: u32, mech: Loadout, level: Level) -> (World, Vec<(f64, i32)>, usize) {
    let mut world = begin(mech, level);
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 5 - 20);
    let (mut pilot, mut bot) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    let (mut goals, mut fed) = (Vec::new(), 0);
    while outcome(&world).is_none() && world.tick < 60 * 60 * 5 {
        let inputs = [pilot.think(&world), bot.think(&world, 1)];
        world.step(&inputs);
        fed += usize::from(told(&world, |it| matches!(it, Blizzard::Feeds { .. })));
        if world.events.iter().any(|event| matches!(event.kind, EventKind::GoalReached { .. })) {
            goals.push((f64::from(world.tick) / 60.0, world.mechs[0].armor.to_num()));
        }
        if std::env::var("TRACE").is_ok() && world.tick.is_multiple_of(60) {
            let (me, it) = (&world.mechs[0], &world.mechs[1]);
            println!("{:>4} me {:?} {:.0} it {:?} {:.0}", world.tick / 60, me.position, me.armor, it.position, it.armor);
        }
    }
    (world, goals, fed)
}

#[test]
#[ignore = "prints how it goes with every one of the ready-made mechs"]
fn flights() {
    let only = std::env::var("MECH").unwrap_or_default();
    std::thread::scope(|scope| {
        for name in READY_MADE.into_iter().filter(|name| name.contains(&only)) {
            scope.spawn(move || {
                for seed in 0..4 {
                    let (world, goals, fed) = play(seed, design(name).unwrap(), Level::Normal);
                    let part = world.whiteout().unwrap().part;
                    println!("{name:>12} {seed}: {:?} in {:?}, fed {fed}: {goals:.0?}", outcome(&world), part);
                }
            });
        }
    });
}
