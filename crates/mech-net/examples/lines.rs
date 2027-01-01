//! How far a duel can be played over a line with a given delay: how far the other mech is shown from where it turns out to
//! have been, and how many of the hits that are told of never happened.
//!
//! `cargo run --release -p mech-net --example lines`
#![allow(clippy::float_arithmetic)]

use mech_net::{Bad, Bout, Line, Link, Local, Pilot, Rules, Side, Stage, Worse, nobody};
use mech_sim::{Bot, EventKind, Input, Loadout};
use std::time::Duration;

const SECONDS: u32 = 120;
const DELAY: u32 = 2;

struct Copy<L> {
    link: Link<L>,
    bot: Bot,
    due: f32,
    said: Vec<Input>,
    waited: u32,
    /// Where the other one is shown after each tick, in meters, without the smoothing of the game.
    shown: Vec<[f32; 3]>,
    hits: usize,
    again: u32,
    jumps: Vec<f32>,
}

fn meters(at: mech_sim::Vec3Fp) -> [f32; 3] {
    [at.x, at.y, at.z].map(|part| part.to_num())
}

fn apart(one: [f32; 3], other: [f32; 3]) -> f32 {
    one.iter().zip(other).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt()
}

impl<L: Line> Copy<L> {
    fn new(link: Link<L>, seed: u32, yaw: u16) -> Self {
        let bot = Bot::new(seed, yaw).with_blade(40);
        Self { link, bot, due: 0.0, said: vec![], waited: 0, shown: vec![], hits: 0, again: 0, jumps: vec![] }
    }

    fn runs(&mut self, now: Duration) {
        self.link.poll(now);
        self.link.set_ready(now);
        self.due += self.link.pace() * 0.06;
        if self.due < 1.0 {
            return;
        }
        self.due -= 1.0;
        let Some(fight) = self.link.fight() else { return };
        let input = self.bot.think(&fight.bout().world, fight.seat());
        match self.link.advance(now, input) {
            Some(shown) => {
                self.said.push(input);
                self.again += shown.again;
                self.shown.push(meters(shown.world.mechs[1].position));
                self.jumps.push(apart(shown.jumped.get(1).map_or([0.0; 3], |jumped| meters(*jumped)), [0.0; 3]));
                self.hits += hits(&shown.world.events, 1);
            }
            None => self.waited += 1,
        }
    }
}

/// What this mech is hit by.
fn hits(events: &[mech_sim::Event], mech: usize) -> usize {
    events.iter().filter(|event| event.mech == mech && matches!(event.kind, EventKind::Hit { .. })).count()
}

/// Of a copy: how far off the other mech was in each tick, and what it was told of against what was.
#[derive(Default)]
struct Seen {
    off: Vec<f32>,
    jumps: Vec<f32>,
    told: usize,
    true_ones: usize,
    waited: u32,
    again: u32,
    ticks: usize,
}

fn play(bad: Bad, mechs: [Loadout; 2], seed: u32) -> Seen {
    let rules = Rules::default();
    let [host, guest] = Local::pair();
    let at = host.own;
    let pilot = |mech| Pilot { name: String::new(), mech, design: String::new() };
    let host = Link::new(Worse::new(host, Bad::default(), 1), Side::Host, pilot(mechs[0]), rules, 1, DELAY);
    let guest = Link::new(Worse::new(guest, bad, seed.into()), Side::Guest(at), pilot(mechs[1]), rules, 1, DELAY);
    let (mut one, mut other) = (Copy::new(host, seed, 0), Copy::new(guest, seed + 50, 0x8000));
    for now in 0..SECONDS * 1_000 {
        let now = Duration::from_millis(now.into());
        one.runs(now);
        other.runs(now);
        assert!(!matches!(one.link.stage(), Stage::Over(_)));
    }
    let mut truth = Bout::new(rules, mechs, &nobody());
    let rest = [0, 1].map(|seat| truth.at_rest(seat));
    let copies = [one, other];
    let ticks = copies[0].said.len().min(copies[1].said.len());
    let mut seen = Seen::default();
    for tick in 0..ticks {
        let did = |seat: usize| tick.checked_sub(DELAY as usize).map_or(rest[seat], |at| copies[seat].said[at]);
        truth.step([did(0), did(1)]);
        for (seat, copy) in copies.iter().enumerate() {
            seen.off.push(apart(copy.shown[tick], meters(truth.world.mechs[1 - seat].position)));
            seen.true_ones += hits(&truth.world.events, 1 - seat);
        }
    }
    for copy in copies {
        seen.told += copy.hits;
        seen.waited += copy.waited;
        seen.again += copy.again;
        seen.ticks += copy.said.len();
        seen.jumps.extend(copy.jumps);
    }
    seen
}

fn main() {
    println!("ping  waited  again   off by p50   p95   p99  share>4m   jumps>1m/min   hits told/true");
    let pings = [0u32, 30, 60, 100, 150, 200, 250, 300, 400];
    let mut rows: Vec<(u32, Seen)> = std::thread::scope(|scope| {
        let runs: Vec<_> = pings
            .into_iter()
            .map(|ping| {
                scope.spawn(move || {
                    let ms = |of: u32| Duration::from_micros(u64::from(of) * 500);
                    let bad = Bad { delay: ms(ping), jitter: ms(ping / 5), loss: 2 };
                    let mut all = Seen::default();
                    for seed in 1..=3 {
                        let one = play(bad, [Loadout::default(); 2], seed);
                        all.off.extend(one.off);
                        all.jumps.extend(one.jumps);
                        all.told += one.told;
                        all.true_ones += one.true_ones;
                        all.waited += one.waited;
                        all.again += one.again;
                        all.ticks += one.ticks;
                    }
                    (ping, all)
                })
            })
            .collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    for (ping, seen) in &mut rows {
        seen.off.sort_by(f32::total_cmp);
        let at = |share: f32| seen.off[((seen.off.len() - 1) as f32 * share) as usize];
        let far = seen.off.iter().filter(|off| **off > 4.0).count() as f32 / seen.off.len() as f32;
        let jumps = seen.jumps.iter().filter(|jump| **jump > 1.0).count() as f32 / (seen.ticks as f32 / 3_600.0);
        println!(
            "{ping:4}  {:5.2}%  {:5.2}   {:9.2}  {:5.2} {:5.2}   {:5.1}%   {jumps:8.0}   {} / {}",
            seen.waited as f32 / seen.ticks as f32 * 100.0,
            seen.again as f32 / seen.ticks as f32,
            at(0.5),
            at(0.95),
            at(0.99),
            far * 100.0,
            seen.told,
            seen.true_ones,
        );
    }
}
