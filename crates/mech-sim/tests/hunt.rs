//! What is special about looking up a rival at a place of their own.
#![allow(clippy::float_arithmetic)]

mod common;

use common::{design, forms};
use mech_sim::{Ace, Bot, EventKind, Fp, Input, Level, Loadout, Place, RISES, Tuning, Vec3Fp, World};

const HUNTS: [(Ace, Place); 7] = [
    (Ace::Hush, Place::Glacier),
    (Ace::Patience, Place::FrozenSea),
    (Ace::Merrin, Place::Refinery),
    (Ace::Penitent, Place::Forge),
    (Ace::Verdict, Place::Shipfall),
    (Ace::Vigil, Place::Headlong),
    (Ace::Cinder, Place::Tether),
];

fn hunt(ace: Ace, place: Place) -> World {
    hunt_in(Loadout::default(), ace, place)
}

fn hunt_in(own: Loadout, ace: Ace, place: Place) -> World {
    let tuning = Tuning { acts_on: Fp::ONE, ..Tuning::default() };
    let mut world = World::with_loadouts(place.arena(), tuning, &[own, Loadout::default()]);
    let forms = forms(ace);
    world.cast(1, ace, &forms, forms.len() as u32 - 1);
    world.hunt(1);
    world
}

/// One tick with nobody at the controls of the player's mech. Says what became of the rival.
fn step(world: &mut World, bot: &mut Bot) -> Vec<EventKind> {
    let input = bot.think(world, 1);
    world.step(&[Input::default(), input]);
    world.events.iter().filter(|event| event.mech == 1).map(|event| event.kind).collect()
}

/// Goes on until that has happened, and says after how many ticks.
fn until(world: &mut World, bot: &mut Bot, limit: u32, what: impl Fn(&EventKind) -> bool) -> u32 {
    let from = world.tick;
    while !step(world, bot).iter().any(&what) {
        assert!(world.tick < from + limit, "it never happened");
    }
    world.tick - from
}

fn shoots(kind: &EventKind) -> bool {
    matches!(kind, EventKind::Launched { .. })
}

#[test]
fn hush_strikes_whoever_walks_up_to_the_lamp() {
    let (mut world, mut bot) = (hunt(Ace::Hush, Place::Glacier), Bot::new(3, 0x8000));
    for lamp in 0..3 {
        if lamp > 0 {
            until(&mut world, &mut bot, 1_100, |kind| matches!(kind, EventKind::LampLit { .. }));
        }
        for _ in 0..600 {
            assert!(!step(&mut world, &mut bot).iter().any(shoots), "Hush waits");
        }
        let (at, _) = world.lamp().expect("it burns");
        assert!(world.lies_low(1), "{lamp}");
        println!(
            "lamp {lamp}: Hush waits at {:.0?}, {:.0} m off",
            world.mechs[1].position,
            (world.mechs[1].position - at).length()
        );
        world.mechs[0] = mech_sim::Mech::with_loadout(Vec3Fp::ZERO.with_flat(at.flat()), 0, &world.tuning, Loadout::default());
        until(&mut world, &mut bot, 5, |kind| matches!(kind, EventKind::LampOut { found: false, .. }));
        assert!(!world.lies_low(1), "{lamp}");
        let waits = until(&mut world, &mut bot, 420, shoots);
        println!("lamp {lamp}: Hush strikes after {waits} ticks");
    }
    (0..1_200).for_each(|_| {
        assert!(!step(&mut world, &mut bot).iter().any(|kind| matches!(kind, EventKind::LampLit { .. })), "there are three")
    });
}

#[test]
fn whoever_finds_hush_first_has_a_moment() {
    let (mut world, mut bot) = (hunt(Ace::Hush, Place::Glacier), Bot::new(3, 0x8000));
    (0..200).for_each(|_| drop(step(&mut world, &mut bot)));
    let (at, _) = world.lamp().unwrap();
    let hides = world.mechs[1].middle();
    println!("Hush is {:.0} m from the lamp", (hides - at).length());
    assert!((60..260).contains(&(hides - at).length().to_num::<i32>()), "neither at the lamp nor far from it");
    world.mechs[1].armor -= Fp::ONE;
    until(&mut world, &mut bot, 5, |kind| matches!(kind, EventKind::LampOut { found: true, .. }));
    assert!(world.mechs[1].stagger_ticks > 60);
}

#[test]
fn everybody_else_gets_up_once() {
    for (ace, place) in HUNTS.into_iter().filter(|(ace, _)| *ace != Ace::Hush) {
        let (mut world, mut bot) = (hunt(ace, place), Bot::new(3, 0x8000));
        while world.comes_in(1).is_some() {
            step(&mut world, &mut bot);
        }
        let from = world.events.len();
        world.beat_rival(1);
        let told: Vec<_> = world.events[from..].iter().map(|event| event.kind).collect();
        assert!(
            told.contains(&EventKind::Rises) && !told.iter().any(|kind| matches!(kind, EventKind::Withdrew { .. })),
            "{ace:?}"
        );
        let has = world.mechs[1].armor;
        assert!(has > world.tuning_of(1).armor_max / 3 && world.rises(1) == Some(0), "{ace:?}");
        for _ in 0..RISES - 1 {
            world.beat_rival(1);
            step(&mut world, &mut bot);
            assert_eq!(world.mechs[1].armor, has, "nothing hurts {ace:?} meanwhile");
        }
        step(&mut world, &mut bot);
        let from = world.events.len();
        world.beat_rival(1);
        assert!(world.events[from..].iter().any(|event| matches!(event.kind, EventKind::Withdrew { .. })), "{ace:?}");
    }
}

/// COUNT=8 for fewer runs, SET=nerve_on=1 to change the tuning, PLAIN=1 for the same rivals in a common duel, and
/// MECHS=seawall,marlin for those designs on normal instead of the usual mech on each level. ONLY=verdict,vigil for those.
#[test]
#[ignore = "prints how long each hunt takes a bot, and how often it goes down, to tune by"]
fn hunts_table() {
    let count = std::env::var("COUNT").map_or(16, |count| count.parse().unwrap());
    let set = std::env::var("SET").unwrap_or_default();
    let mechs = std::env::var("MECHS").unwrap_or_default();
    let named: Vec<_> = mechs.split(',').filter(|name| !name.is_empty()).collect();
    let rows: Vec<_> = if named.is_empty() {
        Level::ALL.map(|level| ("standard", level)).to_vec()
    } else {
        named.into_iter().map(|name| (name, Level::Normal)).collect()
    };
    let only = std::env::var("ONLY").unwrap_or_default();
    for (ace, place) in HUNTS.into_iter().filter(|(ace, _)| only.is_empty() || only.split(',').any(|name| name == ace.id())) {
        for &(own, level) in &rows {
            let made = if own == "standard" { Loadout::default() } else { design(own).expect("a design") };
            let run = |seed: u32| {
                let mut world = hunt_in(made, ace, place);
                for (name, value) in set.split(',').filter_map(|pair| pair.split_once('=')) {
                    let param = Tuning::PARAMS.iter().find(|param| param.name == name).expect("a setting");
                    param.set(&mut world.tuning, value.parse().unwrap());
                }
                if std::env::var("PLAIN").is_ok() {
                    world = World::new(place.arena(), world.tuning, 2);
                    world.cast(1, ace, &forms(ace), forms(ace).len() as u32 - 1);
                }
                world.set_level(1, level);
                let mut bots = [Bot::new(seed * 2 + 1, 0), Bot::new(seed * 2 + 2, 0x8000)];
                let (mut downs, mut lamps, mut waits) = (0, [0; 3], None);
                while world.tick < 5 * 3_600 {
                    let inputs = [bots[0].think(&world, 0), bots[1].think(&world, 1)];
                    world.step(&inputs);
                    for event in &world.events {
                        match event.kind {
                            EventKind::Withdrew { .. } => return (world.tick / 60, downs, lamps),
                            EventKind::Destroyed { .. } if event.mech == 0 => downs += 1,
                            EventKind::LampOut { found, .. } => {
                                lamps[usize::from(found)] += 1;
                                waits = (!found).then_some(world.tick);
                            }
                            // Within the time until the next lamp.
                            EventKind::Launched { .. } if event.mech == 1 => {
                                lamps[2] += i32::from(waits.take().is_some_and(|since| world.tick < since + 420));
                            }
                            _ => {}
                        }
                    }
                }
                (999, downs, lamps)
            };
            let mut runs: Vec<_> = std::thread::scope(|all| {
                let threads: Vec<_> =
                    (0..4).map(|part| all.spawn(move || (part..count).step_by(4).map(run).collect::<Vec<_>>())).collect();
                threads.into_iter().flat_map(|thread| thread.join().unwrap()).collect()
            });
            runs.sort();
            let downs = runs.iter().map(|run| run.1).sum::<i32>() as f32 / count as f32;
            let unbeaten = runs.iter().filter(|run| run.1 == 0).count();
            let lamps: [i32; 3] = [0, 1, 2].map(|which| runs.iter().map(|run| run.2[which]).sum());
            println!(
                "{:9} {own:11} {:7} seconds {:4} {:4} {:4}   goes down {downs:.1} times, never in {unbeaten} of {count}   lamps walked up to, seen through, and followed by a strike {lamps:?}",
                ace.id(),
                level.name(),
                runs[0].0,
                runs[runs.len() / 2].0,
                runs[runs.len() - 1].0
            );
        }
    }
}

#[test]
fn a_common_duel_has_none_of_it() {
    let mut world = World::new(Place::Glacier.arena(), Tuning { acts_on: Fp::ONE, ..Tuning::default() }, 2);
    world.cast(1, Ace::Hush, &forms(Ace::Hush), 2);
    let mut bot = Bot::new(3, 0x8000);
    for _ in 0..900 {
        assert!(!step(&mut world, &mut bot).iter().any(|kind| matches!(kind, EventKind::LampLit { .. })));
    }
    assert!(world.lamp().is_none() && !world.lies_low(1));
    let from = world.events.len();
    world.beat_rival(1);
    assert!(world.events[from..].iter().any(|event| matches!(event.kind, EventKind::Withdrew { .. })));
}
