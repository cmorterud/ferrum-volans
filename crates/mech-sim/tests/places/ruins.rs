//! Fights among buildings that break.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Bot, EventKind, Loadout, Slot, Tuning, World};

fn armed(id: Option<&str>) -> Loadout {
    let mut mech = Loadout::default();
    if let Some(id) = id {
        mech.set(if id == "carillon" { Slot::Shoulders } else { Slot::RightHand }, id).unwrap();
    }
    mech
}

fn colony(mechs: [Loadout; 2], breaks: bool) -> World {
    let mut world = World::with_loadouts(Arena::colony(), Tuning::default(), &mechs);
    world.ruins.breaks = breaks;
    world
}

#[test]
fn two_worlds_with_the_same_ruins_agree() {
    let mechs = [armed(Some("solstice")), armed(Some("epitaph"))];
    let run = || {
        let mut world = colony(mechs, true);
        let mut bots = [Bot::new(3, 0), Bot::new(4, 0)];
        for _ in 0..6000 {
            let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
            world.step(&inputs);
        }
        (world.checksum(), world.ruins)
    };
    let (sum, ruins) = run();
    assert!(!ruins.holes.is_empty());
    assert_eq!((sum, ruins), run());
}

/// `cargo test --release -p mech-sim --test places ruins::what_becomes_of_the_colony -- --ignored --nocapture`
#[test]
#[ignore = "it measures"]
fn what_becomes_of_the_colony() {
    const MINUTES: u32 = 5;
    println!(
        "a minute:        {:>5} {:>6} {:>6} {:>7} {:>8} {:>7}",
        "destroyed", "holes", "falls", "crushed", "stuck", "us/tick"
    );
    for id in [None, Some("bellringer"), Some("solstice"), Some("epitaph"), Some("volute"), Some("carillon")] {
        for breaks in [false, true] {
            let row = std::thread::scope(|all| {
                let one = |seed: u32| {
                    move || {
                        let mut world = colony([armed(id); 2], breaks);
                        let mut bots = [Bot::new(seed * 2 + 1, 0), Bot::new(seed * 2 + 2, 0)];
                        let mut found = [0.0; 7];
                        #[allow(clippy::disallowed_types, clippy::disallowed_methods)]
                        let from = std::time::Instant::now();
                        let mut was = [world.mechs[0].position, world.mechs[1].position];
                        for tick in 0..MINUTES * 3600 {
                            let inputs: Vec<_> =
                                bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
                            world.step(&inputs);
                            for event in &world.events {
                                match event.kind {
                                    EventKind::Destroyed { .. } => found[0] += 1.0,
                                    EventKind::WallBroken { .. } => found[1] += 1.0,
                                    EventKind::WallFalls { .. } => found[2] += 1.0,
                                    EventKind::Blasted { damage, .. } if damage == world.tuning.crush_damage => found[3] += 1.0,
                                    _ => {}
                                }
                            }
                            if tick % 30 == 0 {
                                for (index, was) in was.iter_mut().enumerate() {
                                    let gone = (world.mechs[index].position - *was).length().to_num::<f64>();
                                    found[5] += f64::from(
                                        gone < 0.5 && world.mechs[index].alive() && world.mechs[index].stagger_ticks == 0,
                                    );
                                    *was = world.mechs[index].position;
                                }
                            }
                        }
                        found[6] = from.elapsed().as_secs_f64() * 1e6 / 60.0;
                        found
                    }
                };
                let all: Vec<_> = (0..4).map(|seed| all.spawn(one(seed))).collect();
                let all: Vec<_> = all.into_iter().map(|one| one.join().unwrap()).collect();
                std::array::from_fn::<f64, 7, _>(|i| all.iter().map(|one| one[i]).sum::<f64>() / f64::from(MINUTES * 4))
            });
            let name = id.unwrap_or("standard");
            println!(
                "{name:10} {:5} {:4.2} {:6.2} {:6.2} {:7.2} {:8.2} {:7.1}",
                breaks,
                row[0],
                row[1],
                row[2],
                row[3],
                row[5],
                row[6] / 60.0
            );
        }
    }
}
