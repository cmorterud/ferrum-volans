//! Whole duels, and battles for two, between two copies that only have a bad line between them.
#![allow(clippy::float_arithmetic)]

use mech_net::{Bad, Bout, Line, Link, Local, Made, Pilot, Rules, Side, Stage, Together, Why, Worse, nobody};
use mech_sim::{Bot, EventKind, Input, Level, Loadout, Place};
use std::net::SocketAddr;
use std::time::Duration;

const MS: Duration = Duration::from_millis(1);

fn pilot(name: &str) -> Pilot {
    Pilot { name: name.into(), mech: Loadout::default(), design: String::new() }
}

/// One copy of the game: a link, a bot that plays, and a clock of its own.
struct Copy<L> {
    link: Link<L>,
    bot: Bot,
    /// Ticks that are due.
    due: f32,
    /// How much faster than the other one's its clock runs.
    clock: f32,
    /// What it was told to do, by tick.
    said: Vec<Input>,
    waited: u32,
    again: Vec<u32>,
    destroyed: usize,
}

impl<L: Line> Copy<L> {
    fn new(link: Link<L>, seed: u32, clock: f32) -> Self {
        let bot = Bot::new(seed, 0x8000 * u16::from(seed == 2)).with_blade(40);
        Self { link, bot, due: 0.0, clock, said: Vec::new(), waited: 0, again: Vec::new(), destroyed: 0 }
    }

    /// One millisecond.
    fn runs(&mut self, now: Duration, loads_until: Duration) {
        self.link.poll(now);
        if now >= loads_until {
            self.link.set_ready(now);
        }
        if self.link.stage() != Stage::Playing {
            return;
        }
        self.due += self.clock * self.link.pace() * 0.06;
        if self.due < 1.0 {
            return;
        }
        self.due -= 1.0;
        let fight = self.link.fight().unwrap();
        let input = self.bot.think(&fight.bout().world, fight.seat());
        match self.link.advance(now, input) {
            Some(shown) => {
                self.said.push(input);
                self.again.push(shown.again);
                let gone = |event: &&mech_sim::Event| matches!(event.kind, EventKind::Destroyed { .. });
                self.destroyed += shown.world.events.iter().filter(gone).count();
            }
            None => self.waited += 1,
        }
    }
}

type Rough = Worse<Local>;

fn meet(bad: Bad, delay: u32, rules: Rules, prints: [u64; 2]) -> [Copy<Rough>; 2] {
    let [host, guest] = Local::pair();
    let at = host.own;
    let guest = Worse::new(guest, bad, 7);
    let host = Worse::new(host, Bad::default(), 8);
    [
        Copy::new(Link::new(host, Side::Host, pilot("Host"), rules, prints[0], delay), 1, 1.0),
        Copy::new(Link::new(guest, Side::Guest(at), pilot("Guest"), Rules::default(), prints[1], delay), 2, 1.004),
    ]
}

/// The two copies have to have had exactly the fight that comes of what was pressed.
fn check(copies: &[Copy<Rough>; 2], delay: usize, rules: Rules) {
    let mut plain = Bout::new(rules, [Loadout::default(); 2], &nobody());
    let fights = copies.each_ref().map(|copy| copy.link.fight().unwrap());
    let rest = [0, 1].map(|seat| plain.at_rest(seat));
    let ticks = fights.map(|fight| fight.certain().tick);
    for tick in 0..=ticks[0].max(ticks[1]) as usize {
        for (fight, _) in fights.iter().zip(ticks).filter(|(_, at)| *at as usize == tick) {
            assert_eq!(fight.certain().checksum(), plain.checksum(), "at {tick}");
        }
        plain.step(
            [0, 1].map(|seat| {
                tick.checked_sub(delay).map_or(rest[seat], |at| copies[seat].said.get(at).copied().unwrap_or_default())
            }),
        );
    }
}

fn play(bad: Bad, delay: u32, seconds: u64, rules: Rules) -> [Copy<Rough>; 2] {
    let mut copies = meet(bad, delay, rules, [1; 2]);
    for now in 0..seconds * 1_000 {
        let now = MS * now as u32;
        copies[0].runs(now, MS * 300);
        // It takes the guest far longer to load.
        copies[1].runs(now, MS * 2_300);
        assert!(!matches!(copies[0].link.stage(), Stage::Over(_)), "{:?} at {now:?}", copies[0].link.stage());
    }
    for copy in &copies {
        assert_eq!((copy.link.stage(), copy.link.rules()), (Stage::Playing, rules));
    }
    check(&copies, delay as usize, rules);
    copies
}

fn mean(of: &[u32]) -> f32 {
    of.iter().sum::<u32>() as f32 / of.len() as f32
}

#[test]
fn a_duel_is_the_same_for_both_over_any_line() {
    let line = |delay: u32, jitter: u32, loss: u32| Bad { delay: MS * delay, jitter: MS * jitter, loss };
    // Ping, twice what is here, and then what share of the ticks may have to wait for the other one.
    let lines = [
        (line(0, 0, 0), 0.001),
        (line(20, 5, 1), 0.002),
        (line(50, 10, 3), 0.004),
        (line(75, 20, 5), 0.01),
        (line(110, 30, 10), 0.06),
        (line(20, 60, 30), 0.05),
    ];
    std::thread::scope(|scope| {
        for (bad, most) in lines {
            scope.spawn(move || {
                let copies = play(bad, 2, 60, Rules { wins: 1, ..Rules::default() });
                for copy in &copies {
                    let waited = copy.waited as f32 / copy.said.len() as f32;
                    println!(
                        "{bad:?}: ping {:.0} ms, {} ticks, waited {:.2}%, played {:.1} again on average, {} destroyed",
                        copy.link.ping().unwrap(),
                        copy.said.len(),
                        waited * 100.0,
                        mean(&copy.again),
                        copy.destroyed,
                    );
                    assert!(waited < most, "{bad:?} waited {waited}");
                }
                let [one, other] = copies.each_ref().map(|copy| mean(&copy.again));
                assert!((one - other).abs() < 2.0, "{bad:?}: one does the guessing for both: {one} and {other}");
            });
        }
    });
}

/// The rules come from the host alone, and so does what the bots do.
#[test]
fn a_battle_is_the_same_for_both_over_a_bad_line() {
    let battle = Some(Together { level: Level::Hard, ..Together::default() });
    for (ping, place) in [(100, Place::Colony), (200, Place::Drift)] {
        let bad = Bad { delay: MS * ping / 2, jitter: MS * ping / 10, loss: 3 };
        for copy in play(bad, 2, 30, Rules { battle, place, ..Rules::default() }) {
            let waited = copy.waited as f32 / copy.said.len() as f32;
            assert!(waited < 0.02, "{ping} ms waited {waited}");
        }
    }
}

#[test]
fn somebody_with_another_game_is_told_so() {
    let mut copies = meet(Bad::default(), 2, Rules::default(), [1, 2]);
    let builds = [Made { at: 200, commit: 2 }, Made { at: 100, commit: 1 }];
    copies = {
        let [host, guest] = copies;
        [Copy { link: host.link.built(builds[0]), ..host }, Copy { link: guest.link.built(builds[1]), ..guest }]
    };
    for now in 0..500 {
        copies.iter_mut().for_each(|copy| copy.runs(MS * now, MS));
    }
    assert_eq!(copies[1].link.stage(), Stage::Over(Why::OtherGame));
    assert_eq!(copies[0].link.stage(), Stage::Alone, "the host goes on waiting for somebody who fits");
    // Both can say who has to get another build.
    assert_eq!(copies[1].link.theirs(), Some(builds[0]));
    assert_eq!(copies[0].link.turned_away().map(|(_, made)| made), Some(builds[1]));
}

#[test]
fn whoever_leaves_says_so_and_whoever_vanishes_is_given_up() {
    let ends = |leaves: bool| {
        let mut copies = meet(Bad { delay: MS * 20, ..Bad::default() }, 2, Rules::default(), [1; 2]);
        for now in 0..30_000 {
            let now = MS * now;
            copies[0].runs(now, MS);
            if now < MS * 5_000 {
                copies[1].runs(now, MS);
            } else if leaves {
                copies[1].link.leave(now);
                copies[1].link.poll(now);
            }
            if copies[0].link.stage() == Stage::Playing {
                assert!(now < MS * 14_000);
            }
        }
        copies[0].link.stage()
    };
    assert_eq!(ends(true), Stage::Over(Why::Left));
    assert_eq!(ends(false), Stage::Over(Why::Lost));
}

/// Hands on what comes in, and lets a test send as anybody.
struct Tapped(Local, Vec<(SocketAddr, Vec<u8>)>);

impl Line for Tapped {
    fn send(&mut self, now: Duration, to: SocketAddr, bytes: &[u8]) {
        self.0.send(now, to, bytes);
    }

    fn receive(&mut self, now: Duration) -> Option<(SocketAddr, Vec<u8>)> {
        self.1.pop().or_else(|| self.0.receive(now))
    }
}

/// Somebody who sees nothing of what the two say sends the host whatever they like, also from the guest's own address.
#[test]
fn nobody_can_break_in() {
    let [host, guest] = Local::pair();
    let (at, theirs) = (host.own, guest.own);
    let mut host = Copy::new(Link::new(Tapped(host, Vec::new()), Side::Host, pilot("Host"), Rules::default(), 1, 2), 1, 1.0);
    let mut guest = Copy::new(Link::new(guest, Side::Guest(at), pilot("Guest"), Rules::default(), 1, 2), 2, 1.0);
    // A real one, for something to change.
    let [stray, mut catch] = Local::pair();
    let mut other = Link::new(stray, Side::Guest(at), pilot("Other"), Rules::default(), 1, 2);
    other.poll(Duration::ZERO);
    let knock = catch.receive(Duration::ZERO).unwrap().1;
    let mut dice = 99_u64;
    for now in 0..20_000_u32 {
        for _ in 0..3 {
            dice = dice.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
            let mut bytes = knock.clone();
            // Any kind of message, with any number for the session.
            bytes[8] = (dice >> 60) as u8 % 8;
            let end = 9 + ((dice >> 33) as usize % 91);
            bytes[9..17].copy_from_slice(&dice.to_le_bytes());
            bytes.truncate(end.max(17));
            let from = if dice >> 40 & 1 == 0 { theirs } else { SocketAddr::from(([9, 9, 9, 9], 9)) };
            host.link_line().1.push((from, bytes));
        }
        host.runs(MS * now, MS);
        guest.runs(MS * now, MS);
    }
    assert_eq!((host.link.stage(), guest.link.stage()), (Stage::Playing, Stage::Playing));
    assert_eq!(host.link.other().unwrap().name, "Guest");
    assert!(host.said.len() > 1_100);
}

impl Copy<Tapped> {
    fn link_line(&mut self) -> &mut Tapped {
        self.link.line_mut()
    }
}
