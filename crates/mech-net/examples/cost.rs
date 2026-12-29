//! What it costs to keep a copy of a duel, to go back to it, and to play the ticks since again.
#![allow(clippy::disallowed_types, clippy::float_arithmetic)]
use mech_sim::{Bot, Loadout, Place, Tuning, World};
use std::hint::black_box;
use std::time::Instant;

fn loadout(name: &str) -> Loadout {
    let text = std::fs::read_to_string(format!("designs/{name}.toml")).unwrap_or_else(|_| panic!("{name}"));
    let mut made = Loadout::default();
    for line in
        text.split_once("[parts]").unwrap().1.lines().skip(1).take_while(|l| !l.starts_with('[')).filter(|l| !l.is_empty())
    {
        let (slot, item) = line.split_once(" = ").unwrap();
        let slot = mech_sim::Slot::ALL.into_iter().find(|s| s.id() == slot).unwrap();
        made.set(slot, item.trim_matches('"')).unwrap();
    }
    made
}

fn main() {
    let names: Vec<String> = std::env::args().skip(1).collect();
    println!(
        "{:<14}{:<14} step p50 p99 max | clone p50 p99 | sum p50 | back 8 p50 p99 max | back 15 p50 p99 max   (microseconds)",
        "place", "mech"
    );
    for place in Place::ALL {
        for name in &names {
            let one = mech_sim::fp_int(1);
            let tuning = Tuning {
                nerve_on: one,
                commit_on: one,
                grab_on: one,
                joust_on: one,
                topple_on: one,
                limb_on: one,
                ..Tuning::default()
            };
            let own = loadout(name);
            let mut world = World::with_loadouts(place.arena(), tuning, &[own, own]);
            let mut bots = [Bot::new(1, 0).with_blade(30), Bot::new(2, 0x8000).with_blade(30)];
            let mut times = [const { Vec::new() }; 5];
            let mut log = Vec::new();
            let mut kept = std::collections::VecDeque::new();
            for tick in 0..60 * 120 {
                let inputs = [0, 1].map(|i| bots[i].think(&world, i));
                log.push(inputs);
                let since = Instant::now();
                kept.push_back(world.clone());
                times[1].push(since.elapsed());
                if kept.len() > 16 {
                    kept.pop_front();
                }
                let since = Instant::now();
                world.step(&inputs);
                times[0].push(since.elapsed());
                let since = Instant::now();
                black_box(world.checksum());
                times[2].push(since.elapsed());
                if tick % 10 == 9 {
                    for (at, back) in [(3, 8), (4, 15)] {
                        if kept.len() < back {
                            continue;
                        }
                        let since = Instant::now();
                        let mut again = kept[kept.len() - back].clone();
                        let mut copies = Vec::new();
                        for inputs in &log[log.len() - back..] {
                            copies.push(again.clone());
                            again.step(inputs);
                        }
                        black_box(copies);
                        times[at].push(since.elapsed());
                        assert_eq!(again.checksum(), world.checksum());
                    }
                }
            }
            let at = |t: &mut Vec<std::time::Duration>, share: f64| {
                t.sort();
                t[((t.len() - 1) as f64 * share) as usize].as_secs_f64() * 1e6
            };
            let [a, b, c, d, e] = &mut times;
            println!(
                "{:<14}{:<14} {:4.0} {:4.0} {:5.0} | {:4.0} {:4.0} | {:4.0} | {:5.0} {:5.0} {:5.0} | {:5.0} {:5.0} {:5.0}",
                place.name(),
                name,
                at(a, 0.5),
                at(a, 0.99),
                at(a, 1.0),
                at(b, 0.5),
                at(b, 0.99),
                at(c, 0.5),
                at(d, 0.5),
                at(d, 0.99),
                at(d, 1.0),
                at(e, 0.5),
                at(e, 0.99),
                at(e, 1.0)
            );
        }
    }
}
