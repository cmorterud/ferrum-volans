//! How far a battle for two can be played over a line with a given delay: how far everybody is shown from where they turn out to
//! have been, how many of the enemy's shots were never there, and how long it takes to put right.
//!
//! `cargo run --release -p mech-net --example battle_lines [3x15] [place]`
#![allow(clippy::disallowed_types, clippy::float_arithmetic)]

use mech_net::{Bad, Bout, Line, Link, Local, Pilot, Rules, Side, Stage, Together, Worse, nobody};
use mech_sim::{Bot, EventKind, Input, Level, Loadout, Place, World};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

const SECONDS: u32 = 90;
const DELAY: u32 = 2;

/// What is remembered of each tick that was shown.
struct Shown {
    places: Vec<Option<[f32; 3]>>,
    /// The enemy's shots.
    shots: BTreeSet<u32>,
}

fn meters(at: mech_sim::Vec3Fp) -> [f32; 3] {
    [at.x, at.y, at.z].map(|part| part.to_num())
}

fn apart(one: [f32; 3], other: [f32; 3]) -> f32 {
    one.iter().zip(other).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt()
}

fn shown(world: &World) -> Shown {
    let shots = world.projectiles.iter().filter(|shot| world.side(shot.owner.into()) == 1 && shot.age > 0);
    Shown {
        places: world.units().map(|(_, unit)| unit.alive.then(|| meters(unit.position))).collect(),
        shots: shots.map(|shot| shot.id).collect(),
    }
}

struct Copy<L> {
    link: Link<L>,
    bot: Bot,
    due: f32,
    said: Vec<Input>,
    waited: u32,
    shown: Vec<Shown>,
    again: u32,
    took: Vec<f32>,
    /// By kind of unit: the friend, the other full mechs, the light ones.
    jumps: [Vec<f32>; 3],
    hurt: u32,
}

impl<L: Line> Copy<L> {
    fn new(link: Link<L>, seed: u32) -> Self {
        let bot = Bot::new(seed, 0).with_blade(40);
        Self {
            link,
            bot,
            due: 0.0,
            said: vec![],
            waited: 0,
            shown: vec![],
            again: 0,
            took: vec![],
            jumps: Default::default(),
            hurt: 0,
        }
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
        let since = Instant::now();
        match self.link.advance(now, input) {
            Some(one) => {
                self.took.push(since.elapsed().as_secs_f32() * 1e3);
                self.said.push(input);
                self.again += one.again;
                let full = one.world.mechs.len();
                for (unit, jumped) in one.jumped.iter().enumerate().skip(1) {
                    let kind = if unit == 1 {
                        0
                    } else if unit < full {
                        1
                    } else {
                        2
                    };
                    self.jumps[kind].push(apart(meters(*jumped), [0.0; 3]));
                }
                self.hurt +=
                    one.world.events.iter().filter(|e| e.mech == 0 && matches!(e.kind, EventKind::Hit { .. })).count() as u32;
                self.shown.push(shown(&one.world));
            }
            None => self.waited += 1,
        }
    }
}

#[derive(Default)]
struct Seen {
    off: [Vec<f32>; 3],
    jumps: [Vec<f32>; 3],
    /// Shots that were shown and never were, those that were there and weren't shown, and all.
    shots: [u32; 3],
    hurt: [u32; 2],
    waited: u32,
    again: u32,
    ticks: usize,
    took: Vec<f32>,
}

fn play(bad: Bad, rules: Rules, seed: u32) -> Seen {
    let [host, guest] = Local::pair();
    let at = host.own;
    let pilot = || Pilot { name: String::new(), mech: Loadout::default(), design: String::new() };
    let host = Link::new(Worse::new(host, Bad::default(), 1), Side::Host, pilot(), rules, 1, DELAY);
    let guest = Link::new(Worse::new(guest, bad, seed.into()), Side::Guest(at), pilot(), rules, 1, DELAY);
    let (mut one, mut other) = (Copy::new(host, seed), Copy::new(guest, seed + 50));
    for now in 0..SECONDS * 1_000 {
        let now = Duration::from_millis(now.into());
        one.runs(now);
        other.runs(now);
        assert!(!matches!(one.link.stage(), Stage::Over(_)));
    }
    let mut truth = Bout::new(rules, [Loadout::default(); 2], &nobody());
    let rest = [0, 1].map(|seat| truth.at_rest(seat));
    let copies = [one, other];
    let ticks = copies[0].said.len().min(copies[1].said.len());
    let mut seen = Seen::default();
    for tick in 0..ticks {
        let did = |seat: usize| tick.checked_sub(DELAY as usize).map_or(rest[seat], |at| copies[seat].said[at]);
        truth.step([did(0), did(1)]);
        let full = truth.world.mechs.len();
        for (seat, copy) in copies.iter().enumerate() {
            let mut was = shown(&truth.world);
            was.places[..2].rotate_left(seat);
            let is = &copy.shown[tick];
            for (unit, (is, was)) in is.places.iter().zip(&was.places).enumerate().skip(1) {
                let kind = if unit == 1 {
                    0
                } else if unit < full {
                    1
                } else {
                    2
                };
                if let (Some(is), Some(was)) = (is, was) {
                    seen.off[kind].push(apart(*is, *was));
                }
            }
            seen.shots[0] += is.shots.difference(&was.shots).count() as u32;
            seen.shots[1] += was.shots.difference(&is.shots).count() as u32;
            seen.shots[2] += was.shots.len() as u32;
            let hurt = truth.world.events.iter().filter(|e| e.mech == seat && matches!(e.kind, EventKind::Hit { .. }));
            seen.hurt[1] += hurt.count() as u32;
        }
    }
    for copy in copies {
        seen.hurt[0] += copy.hurt;
        seen.waited += copy.waited;
        seen.again += copy.again;
        seen.ticks += copy.said.len();
        seen.took.extend(copy.took);
        for (all, own) in seen.jumps.iter_mut().zip(copy.jumps) {
            all.extend(own);
        }
    }
    seen
}

fn main() {
    let mut rules = Rules { battle: Some(Together { level: Level::Normal, ..Together::default() }), ..Rules::default() };
    for asked in std::env::args().skip(1) {
        if let Some((full, light)) = asked.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))) {
            rules.battle = Some(Together { full, light, ..Together::default() });
        } else {
            rules.place = Place::named(&asked).expect("a place");
        }
    }
    println!(
        "{rules:?}\nping  waited  again  ms a tick p50 p99 max | off in m p95 p99, and jumps over 1 m a minute each: friend | full | light | shots that never were, not shown, of all | hits told/true"
    );
    let pings = [0u32, 30, 60, 100, 150, 200, 250, 300];
    for some in pings.chunks(4) {
        std::thread::scope(|scope| {
            let runs: Vec<_> = some
                .iter()
                .map(|&ping| {
                    let ms = |of: u32| Duration::from_micros(u64::from(of) * 500);
                    let bad = Bad { delay: ms(ping), jitter: ms(ping / 5), loss: 2 };
                    (ping, scope.spawn(move || play(bad, rules, ping + 3)))
                })
                .collect();
            for (ping, run) in runs {
                let mut seen = run.join().unwrap();
                let at = |of: &mut Vec<f32>, share: f32| {
                    of.sort_by(f32::total_cmp);
                    of.get(((of.len().max(1) - 1) as f32 * share) as usize).copied().unwrap_or(0.0)
                };
                let minutes = seen.ticks as f32 / 3_600.0;
                let battle = rules.battle.unwrap();
                let many = [1.0, f32::from(battle.full) * 2.0 - 2.0, f32::from(battle.light) * 2.0];
                let each: Vec<String> = (0..3)
                    .map(|kind| {
                        let jumps = seen.jumps[kind].iter().filter(|jump| **jump > 1.0).count() as f32 / minutes / many[kind];
                        format!("{:5.2} {:5.2} {jumps:5.1}", at(&mut seen.off[kind], 0.95), at(&mut seen.off[kind], 0.99))
                    })
                    .collect();
                let share = |part: u32| part as f32 / seen.shots[2].max(1) as f32 * 100.0;
                println!(
                    "{ping:4}  {:5.2}%  {:5.2}  {:5.2} {:5.2} {:5.2} | {} | {:4.1}% {:4.1}% | {} / {}",
                    seen.waited as f32 / seen.ticks as f32 * 100.0,
                    seen.again as f32 / seen.ticks as f32,
                    at(&mut seen.took.clone(), 0.5),
                    at(&mut seen.took.clone(), 0.99),
                    at(&mut seen.took.clone(), 1.0),
                    each.join(" | "),
                    share(seen.shots[0]),
                    share(seen.shots[1]),
                    seen.hurt[0],
                    seen.hurt[1],
                );
            }
        });
    }
}
