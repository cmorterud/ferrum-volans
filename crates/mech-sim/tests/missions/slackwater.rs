//! The harbour on the floor of a sea and the submarine over it, played headless.
#![allow(clippy::float_arithmetic)]

use crate::common::{design, forms};
use mech_sim::{
    Bot, Buttons, DeepPart, EventKind, Fp, HunterCourse, Input, Level, Loadout, MissionKind, Outcome, Pilot, Tuning, Undersea,
    Vec3Fp, World, fp_int, keelrest,
};

const KIND: MissionKind = MissionKind::Slackwater;
const READY_MADE: [&str; 7] = ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"];

/// As the game has it, with Vigil on guard.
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

fn told(world: &World, what: impl Fn(Undersea) -> bool) -> bool {
    world.events.iter().any(|event| matches!(event.kind, EventKind::InTheDeep(it) if what(it)))
}

/// Plays it to its end, and says in which second each goal was reached and with how much of its armor left.
fn play(seed: u32, mech: Loadout, level: Level) -> (World, Vec<(f64, i32)>) {
    let mut world = begin(mech, level);
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 5 - 20);
    let (mut pilot, mut bot) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    let mut goals = Vec::new();
    let trace = std::env::var("TRACE").is_ok();
    while outcome(&world).is_none() && world.tick < 60 * 60 * 6 {
        let inputs = [pilot.think(&world), bot.think(&world, 1)];
        world.step(&inputs);
        if world.events.iter().any(|event| matches!(event.kind, EventKind::GoalReached { .. })) {
            goals.push((f64::from(world.tick) / 60.0, world.mechs[0].armor.to_num()));
        }
        if trace {
            for event in world.events.iter().filter(|event| event.mech == 0) {
                match event.kind {
                    EventKind::Hit { damage, by, .. } => {
                        println!("     {:>6.1} hit {damage:.0} by {by}", f64::from(world.tick) / 60.0)
                    }
                    EventKind::Blasted { damage, .. } => {
                        println!("     {:>6.1} blasted {damage:.0}", f64::from(world.tick) / 60.0)
                    }
                    _ => {}
                }
            }
            for event in &world.events {
                if let EventKind::InTheDeep(it) = event.kind
                    && it != Undersea::Wakes
                    && !matches!(it, Undersea::Drops { .. })
                {
                    println!("     {:>6.1} {it:?}", f64::from(world.tick) / 60.0);
                }
            }
            if world.tick.is_multiple_of(240) {
                let (me, it, hunter) = (&world.mechs[0], &world.mechs[1], &world.deep().unwrap().hunter);
                println!(
                    "{:>4} me {:?} {:.0} vigil {:?} {:.0} sub {:?} {:?}",
                    world.tick / 60,
                    me.position,
                    me.armor,
                    it.position,
                    it.armor,
                    hunter.at,
                    hunter.course
                );
            }
        }
    }
    (world, goals)
}

#[test]
#[ignore = "prints how it goes with every one of the ready-made mechs"]
fn flights() {
    let only = std::env::var("MECH").unwrap_or_default();
    std::thread::scope(|scope| {
        for name in READY_MADE.into_iter().filter(|name| name.contains(&only)) {
            scope.spawn(move || {
                let level = std::env::var("LEVEL").map_or(Level::Normal, |level| Level::named(&level).unwrap());
                for seed in 0..std::env::var("SEEDS").map_or(3, |count| count.parse().unwrap()) {
                    let (world, goals) = play(seed, design(name).unwrap(), level);
                    println!("{name:>12} {seed}: {:?} in {:?}: {goals:.0?}", outcome(&world), world.deep().unwrap().part);
                }
            });
        }
    });
}
