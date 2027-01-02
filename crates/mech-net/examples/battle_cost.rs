//! What it costs to play the last moments of a battle again, bots and all.
//!
//! `cargo run --release -p mech-net --example battle_cost [place]`
#![allow(clippy::disallowed_types, clippy::float_arithmetic)]
use mech_sim::{Army, Bot, Input, Level, Loadout, Place, Tuning, World, fp_int};
use std::collections::VecDeque;
use std::hint::black_box;
use std::time::{Duration, Instant};

fn main() {
    let places: Vec<String> = std::env::args().skip(1).collect();
    println!(
        "{:<12}{:<8} think p50 p99 max | step p50 p99 max | clone p50 p99 | sum p50 | back 8 p50 p99 max | back 15 p50 p99 max  (microseconds)",
        "place", "size"
    );
    let on = fp_int(1);
    let tuning =
        Tuning { nerve_on: on, commit_on: on, grab_on: on, joust_on: on, topple_on: on, limb_on: on, ..Tuning::default() };
    let tuning = tuning.with_strikes(mech_sim::Strikes::Parry);
    for place in Place::ALL.into_iter().filter(|place| place.holds_battles()) {
        if !places.is_empty() && !places.iter().any(|name| name == place.name()) {
            continue;
        }
        for (full, light) in [(3, 15), (4, 30), (4, 60)] {
            let own = vec![Loadout::default(); full];
            let mut world = World::for_battle(place.arena(), tuning, [&own, &own], light);
            world.field(Army::Mixed);
            world.stake_out();
            world.steady_ids();
            world.cover(0, Level::Normal);
            world.cover(1, Level::Normal);
            let mut bots: Vec<Bot> = (0..full * 2).map(|i| Bot::new(i as u32, world.mechs[i].aim_yaw).with_blade(30)).collect();
            let mut times = [const { Vec::<Duration>::new() }; 6];
            let mut kept: VecDeque<(World, Vec<Bot>)> = VecDeque::new();
            for tick in 0..60 * 200 {
                let since = Instant::now();
                kept.push_back((world.clone(), bots.clone()));
                times[2].push(since.elapsed());
                if kept.len() > 16 {
                    kept.pop_front();
                }
                let since = Instant::now();
                let inputs: Vec<Input> = bots.iter_mut().enumerate().map(|(i, bot)| bot.think(&world, i)).collect();
                times[0].push(since.elapsed());
                let since = Instant::now();
                world.step(&inputs);
                times[1].push(since.elapsed());
                let since = Instant::now();
                black_box(world.checksum());
                times[3].push(since.elapsed());
                if tick % 20 == 19 {
                    for (at, back) in [(4, 8), (5, 15)] {
                        if kept.len() < back {
                            continue;
                        }
                        let since = Instant::now();
                        let (mut again, mut minds) = kept[kept.len() - back].clone();
                        let mut copies = Vec::new();
                        for _ in 0..back {
                            copies.push((again.clone(), minds.clone()));
                            let inputs: Vec<Input> = minds.iter_mut().enumerate().map(|(i, bot)| bot.think(&again, i)).collect();
                            again.step(&inputs);
                        }
                        times[at].push(since.elapsed());
                        black_box(copies);
                        assert_eq!(again.checksum(), world.checksum());
                    }
                }
            }
            let mut at = |which: usize, share: f64| {
                times[which].sort();
                times[which][((times[which].len() - 1) as f64 * share) as usize].as_secs_f64() * 1e6
            };
            let three = |at: &mut dyn FnMut(usize, f64) -> f64, which| {
                format!("{:5.0} {:5.0} {:5.0}", at(which, 0.5), at(which, 0.99), at(which, 1.0))
            };
            println!(
                "{:<12}{:<8} {} | {} | {:4.0} {:4.0} | {:4.0} | {} | {}   {:?}",
                place.name(),
                format!("{full}x{light}"),
                three(&mut at, 0),
                three(&mut at, 1),
                at(2, 0.5),
                at(2, 0.99),
                at(3, 0.5),
                three(&mut at, 4),
                three(&mut at, 5),
                world.battle.as_ref().map(|battle| battle.strength),
            );
        }
    }
}
