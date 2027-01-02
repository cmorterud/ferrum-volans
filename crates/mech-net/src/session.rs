//! One copy of a duel that goes on without waiting for the other one, and puts right what it got wrong.
//!
//! What we press counts a few ticks later on both sides, which hides most of a short way. For what the other one presses
//! we take it that they go on as they did, until it is here. If they did something else, the fight goes back to the tick
//! where that begins and is played again from there, all within one frame.
//!
//! What is seen of that is the present, but nothing in it that couldn't be taken back: a mech is only seen to go down, an
//! arm to come off or a building to fall once nothing can change that any more.

use crate::bout::Bout;
use mech_sim::{Event, EventKind, Fp, Input, Vec3Fp, World};
use std::collections::VecDeque;

/// Ticks that it goes on for without knowing what the other one did in them. After that it waits.
pub const BACK: u32 = 15;
/// Ticks of ours that can be on their way and not have come back as received. A little under two seconds.
const UNHEARD: usize = 110;
/// How far ahead of us what the other one sends is kept. They repeat what we don't.
const AHEAD: u32 = 60;
/// Ticks from one comparison of both copies to the next.
const COMPARES: u32 = 32;
/// Something told of once isn't told again if it turns out to have happened this many ticks sooner or later.
const SAME: u32 = 8;

/// What there is to show after a tick, with whoever sits here in the first mech.
#[derive(Clone, Debug)]
pub struct Shown {
    /// Its events are those that have to be told now, which can be some of earlier ticks.
    pub world: World,
    /// How far each unit is from where it was thought to be in the tick before this one, or nothing if all are where they were
    /// thought to be. Those who weren't there both times haven't gone anywhere.
    pub jumped: Vec<Vec3Fp>,
    /// How many ticks were played again for that.
    pub again: u32,
}

/// Something that was told of, and the tick that the latest version of the fight has it in, if it does.
#[derive(Clone, Copy, Debug)]
struct Told {
    first: u32,
    event: Event,
    now: Option<u32>,
}

/// See the top of this file.
#[derive(Clone, Debug)]
pub struct Session {
    /// Which of the two mechs is ours.
    seat: usize,
    /// The fight before each tick from the last one that is certain to the present.
    kept: VecDeque<Bout>,
    /// What they were taken to do in each of those ticks.
    guessed: VecDeque<Input>,
    /// Both sides' inputs, each from a tick on.
    own: (u32, VecDeque<Input>),
    theirs: (u32, VecDeque<Input>),
    /// The last that is known of them.
    last: Input,
    /// The first tick in which they did something else.
    wrong: Option<u32>,
    /// They have ours up to here.
    heard: u32,
    told: Vec<Told>,
    /// What is told once it is certain.
    held: Vec<(u32, Event)>,
    /// The latest checksums of what is certain.
    sums: VecDeque<(u32, u64)>,
}

impl Session {
    /// `delay` is how many ticks later than it is pressed something counts. The two can have different ones.
    pub fn new(bout: Bout, seat: usize, delay: u32) -> Self {
        let rest = [0, 1].map(|seat| bout.at_rest(seat));
        Self {
            seat,
            own: (bout.tick, vec![rest[seat]; delay as usize].into()),
            theirs: (bout.tick, VecDeque::new()),
            last: rest[1 - seat],
            wrong: None,
            heard: bout.tick,
            kept: VecDeque::from([bout]),
            guessed: VecDeque::new(),
            told: Vec::new(),
            held: Vec::new(),
            sums: VecDeque::new(),
        }
    }

    pub fn seat(&self) -> usize {
        self.seat
    }

    /// The present as far as we know.
    pub fn bout(&self) -> &Bout {
        self.kept.back().expect("there is always one")
    }

    /// The last moment that nothing can change any more.
    pub fn certain(&self) -> &Bout {
        self.kept.front().expect("there is always one")
    }

    /// The tick up to which their inputs are here.
    pub fn known(&self) -> u32 {
        self.theirs.0 + self.theirs.1.len() as u32
    }

    /// The tick up to which we have said what we do.
    pub fn said(&self) -> u32 {
        self.own.0 + self.own.1.len() as u32
    }

    /// The last that is known of what the other one does.
    pub fn theirs(&self) -> Input {
        self.last
    }

    /// How many ticks later than it is pressed something of ours counts.
    pub fn delay(&self) -> u32 {
        self.said() - self.bout().tick
    }

    /// Whether it has to wait for the other one.
    pub fn waits(&self) -> bool {
        self.bout().tick >= self.known() + BACK || (self.said() - self.heard) as usize >= UNHEARD
    }

    /// What of ours the other side hasn't got yet: the first tick of it, and no more than `most` of them.
    pub fn to_send(&self, most: usize) -> (u32, Vec<Input>) {
        let skip = (self.heard - self.own.0) as usize;
        (self.heard, self.own.1.iter().skip(skip).take(most).copied().collect())
    }

    /// They say that they have ours up to this tick.
    pub fn has_heard(&mut self, until: u32) {
        if until <= self.said() {
            self.heard = self.heard.max(until);
        }
    }

    /// Takes in what they did from tick `first` on. Whatever it is, it never reaches back to what is already known.
    pub fn receive(&mut self, first: u32, inputs: &[Input]) {
        let present = self.bout().tick;
        for (tick, input) in (first..=u32::MAX).zip(inputs) {
            if tick < self.known() {
                continue;
            }
            // After a gap, or far too early.
            if tick > self.known() || tick >= present + AHEAD {
                return;
            }
            if tick < present && self.guessed[(tick - self.certain().tick) as usize] != *input {
                self.wrong = Some(self.wrong.map_or(tick, |wrong| wrong.min(tick)));
            }
            self.theirs.1.push_back(*input);
            self.last = *input;
        }
    }

    /// The latest checksum of a moment that is certain, and the tick of it.
    pub fn latest_sum(&self) -> Option<(u32, u64)> {
        self.sums.back().copied()
    }

    /// Whether the other copy had the same fight at that tick, if we still know or already know.
    pub fn agrees(&self, tick: u32, sum: u64) -> Option<bool> {
        self.sums.iter().find(|(at, _)| *at == tick).map(|(_, own)| *own == sum)
    }

    /// One tick on, with what is pressed here now. Nothing if it has to wait, and then it isn't taken either.
    pub fn advance(&mut self, input: Input) -> Option<Shown> {
        if self.waits() {
            return None;
        }
        self.own.1.push_back(input);
        let present = self.bout().tick;
        let thought = self.wrong.map(|_| places(&self.bout().world));
        let mut news = Vec::new();
        let mut again = 0;
        if let Some(wrong) = self.wrong.take() {
            again = present - wrong;
            self.go_back(wrong);
            for _ in wrong..present {
                self.play(&mut news);
            }
        }
        let jumped = thought.map_or_else(Vec::new, |thought| {
            let is = places(&self.bout().world).into_iter().zip(thought);
            let mut jumped: Vec<_> = is.map(|(is, was)| is.zip(was).map_or(Vec3Fp::ZERO, |(is, was)| is - was)).collect();
            jumped[..2].rotate_left(self.seat);
            jumped
        });
        self.play(&mut news);
        self.settle(&mut news);
        Some(Shown { world: self.view(news), jumped, again })
    }

    /// As if nothing after this tick had been played.
    fn go_back(&mut self, tick: u32) {
        let keeps = (tick - self.certain().tick) as usize;
        self.kept.truncate(keeps + 1);
        self.guessed.truncate(keeps);
        self.held.retain(|(at, _)| *at < tick);
        self.told.iter_mut().filter(|told| told.now.is_some_and(|now| now >= tick)).for_each(|told| told.now = None);
    }

    /// Plays the next tick, with what is known of it or with a guess, and puts what there is to tell into `news`.
    fn play(&mut self, news: &mut Vec<Event>) {
        let mut bout = self.bout().clone();
        let tick = bout.tick;
        let own = self.own.1[(tick - self.own.0) as usize];
        let theirs = self.theirs.1.get((tick - self.theirs.0) as usize).copied().unwrap_or(self.last);
        self.guessed.push_back(theirs);
        bout.step(if self.seat == 0 { [own, theirs] } else { [theirs, own] });
        for event in &bout.world.events {
            if is_final(event.kind) {
                self.held.push((tick, *event));
                continue;
            }
            let alike = |told: &Told| {
                let kinds = std::mem::discriminant(&told.event.kind) == std::mem::discriminant(&event.kind);
                told.now.is_none() && kinds && told.event.mech == event.mech && told.first.abs_diff(tick) <= SAME
            };
            match self.told.iter_mut().filter(|told| alike(told)).min_by_key(|told| told.first.abs_diff(tick)) {
                Some(told) => told.now = Some(tick),
                None => {
                    self.told.push(Told { first: tick, event: *event, now: Some(tick) });
                    news.push(*event);
                }
            }
        }
        self.kept.push_back(bout);
    }

    /// Lets go of what nobody has to go back to any more.
    fn settle(&mut self, news: &mut Vec<Event>) {
        let certain = self.known().min(self.bout().tick);
        while self.certain().tick < certain {
            self.kept.pop_front();
            self.guessed.pop_front();
            let now = self.certain();
            if now.tick.is_multiple_of(COMPARES) {
                let sum = (now.tick, now.checksum());
                self.sums.push_back(sum);
            }
        }
        // As many as can be asked for by somebody who is far behind.
        while self.sums.len() > 16 {
            self.sums.pop_front();
        }
        while self.theirs.0 < certain {
            self.theirs.0 += 1;
            self.theirs.1.pop_front();
        }
        while self.own.0 < certain.min(self.heard) {
            self.own.0 += 1;
            self.own.1.pop_front();
        }
        self.told.retain(|told| told.first + SAME >= certain);
        self.held.retain(|(tick, event)| {
            if *tick < certain {
                news.push(*event);
            }
            *tick >= certain
        });
    }

    /// What there is to see: the present, without anything in it that couldn't be taken back.
    fn view(&self, news: Vec<Event>) -> World {
        let (now, certain) = (&self.bout().world, &self.certain().world);
        let mut world = now.clone();
        world.events = news;
        // Unless that was the end of the match before.
        if now.tick >= certain.tick {
            world.arena.clone_from(&certain.arena);
            world.props.clone_from(&certain.props);
            let own = std::mem::replace(&mut world.ruins, certain.ruins.clone());
            // But who has a blade in them right now is moving.
            (world.ruins.rips, world.ruins.bursts) = (own.rips, own.bursts);
            for (mech, sure) in world.mechs.iter_mut().zip(&certain.mechs) {
                (mech.kills, mech.lost) = (sure.kills, sure.lost);
                if sure.alive() && !mech.alive() {
                    (mech.down_ticks, mech.armor) = (0, Fp::DELTA);
                }
            }
            if let (Some(battle), Some(sure)) = (&mut world.battle, &certain.battle) {
                (battle.strength, battle.winner) = (sure.strength, sure.winner);
                for (troop, sure) in battle.troops.iter_mut().zip(&sure.troops) {
                    if sure.alive() && !troop.alive() {
                        (troop.down_ticks, troop.armor) = (0, Fp::DELTA);
                    }
                }
            }
            // Who holds what, and what a siege gun is up to.
            world.contest.clone_from(&certain.contest);
        }
        if self.seat == 0 { world } else { world.mirrored() }
    }
}

/// Where everybody is who is there.
fn places(world: &World) -> Vec<Option<Vec3Fp>> {
    world.units().map(|(_, unit)| unit.alive.then_some(unit.position)).collect()
}

/// Whether this can't be shown and then taken back. It is told of a moment late, together with what [`Session::view`] shows
/// of it.
fn is_final(kind: EventKind) -> bool {
    use EventKind as Kind;
    matches!(
        kind,
        Kind::Destroyed { .. }
            | Kind::Withdrew { .. }
            | Kind::LostArm { .. }
            | Kind::Respawned
            | Kind::PropBroken { .. }
            | Kind::WallBroken { .. }
            | Kind::WallFalls { .. }
            | Kind::WallFell { .. }
            | Kind::LandmarkCracks { .. }
            | Kind::LandmarkFalls { .. }
            | Kind::LandmarkFell { .. }
            | Kind::ShieldBroken { .. }
            | Kind::GuardBroken { .. }
            | Kind::Goals(..)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bout::{COUNTDOWN, Rules, Together, nobody};
    use mech_sim::{Bot, Buttons, Loadout, Slot};

    fn bout() -> Bout {
        Bout::new(Rules::default(), [Loadout::default(); 2], &nobody())
    }

    /// The two side by side, with few enough others for a lot to happen around them.
    fn battle() -> Bout {
        let battle = Some(Together { full: 3, light: 8, ..Together::default() });
        Bout::new(Rules { battle, ..Rules::default() }, [Loadout::default(); 2], &nobody())
    }

    /// Two copies, each with a bot, whose inputs take `late` ticks to get to the other side.
    fn over_a_line(bout: fn() -> Bout, late: usize, ticks: u32) -> ([Session; 2], [Vec<Input>; 2], Vec<Shown>) {
        let mut sides = [0, 1].map(|seat| Session::new(bout(), seat, 2));
        let mut bots = [Bot::new(1, 0).with_blade(40), Bot::new(2, 0x8000).with_blade(40)];
        let mut way = [VecDeque::new(), VecDeque::new()];
        let mut said = [0, 1].map(|seat| vec![bout().at_rest(seat); 2]);
        let mut shown = Vec::new();
        for _ in 0..ticks {
            for seat in [0, 1] {
                way[1 - seat].push_back(sides[seat].to_send(64));
                if way[seat].len() > late {
                    let (first, inputs) = way[seat].pop_front().unwrap();
                    sides[seat].receive(first, &inputs);
                    let known = sides[seat].known();
                    sides[1 - seat].has_heard(known);
                }
                let input = bots[seat].think(&sides[seat].bout().world, seat);
                said[seat].push(input);
                let one = sides[seat].advance(input).expect("it is never that late");
                if seat == 1 {
                    shown.push(one);
                }
            }
        }
        (sides, said, shown)
    }

    #[test]
    fn both_play_the_same_fight_however_late_everything_is() {
        for (bout, late) in [0, 1, 3, 9, 14].map(|late| (bout as fn() -> Bout, late)).into_iter().chain([(battle as _, 9)]) {
            let (sides, said, _) = over_a_line(bout, late, 3_000);
            let mut plain = bout();
            let most = sides[0].certain().tick.max(sides[1].certain().tick) as usize;
            for (tick, (one, other)) in said[0].iter().zip(&said[1]).enumerate().take(most) {
                for side in &sides {
                    if side.certain().tick == tick as u32 {
                        assert_eq!(side.certain().checksum(), plain.checksum(), "{late} ticks late, at {tick}");
                    }
                }
                plain.step([*one, *other]);
            }
            let (tick, sum) = sides[0].latest_sum().unwrap();
            assert!(tick > 2_900 && sides[1].agrees(tick, sum) == Some(true));
            assert_eq!(sides[1].agrees(tick, sum ^ 1), Some(false));
        }
    }

    #[test]
    fn what_happened_is_told_once_and_nobody_is_seen_to_die_and_live() {
        told_once(bout, 14_000, 2);
    }

    #[test]
    fn it_is_the_same_for_everybody_in_a_battle() {
        told_once(battle, 7_000, 12);
    }

    /// `falls` is how many have to go down at least, for this to have shown something.
    fn told_once(bout: fn() -> Bout, ticks: u32, falls: usize) {
        let (_, said, shown) = over_a_line(bout, 6, ticks);
        let mut plain = bout();
        let (mut really, mut seen) = (Vec::new(), Vec::new());
        for (tick, one) in shown.iter().enumerate() {
            plain.step([said[0][tick], said[1][tick]]);
            let last = tick + 20 < shown.len();
            let counts = |event: &&Event| is_final(event.kind) && last;
            really.extend(plain.world.mirrored().events.iter().filter(counts).copied());
            seen.extend(one.world.events.iter().filter(counts).copied());
            let gone = |mech: usize| {
                let falls = |kind| matches!(kind, EventKind::Destroyed { .. } | EventKind::Withdrew { .. });
                one.world.events.iter().any(|event| event.mech == mech && falls(event.kind))
            };
            if tick > 0 {
                let before = shown[tick - 1].world.units();
                for ((mech, was), (_, is)) in before.zip(one.world.units()) {
                    let (was, is) = (was.alive, is.alive);
                    // A cell is out of reach again once its gun has fired, and that is told of the gun.
                    let shut =
                        mech.checked_sub(one.world.first_fixture()).is_some_and(|cell| one.world.fixtures()[cell].standing());
                    assert!(is || !was || shut || gone(mech), "{mech} went down untold at {tick}");
                    assert!(!gone(mech) || !is, "{mech} was told to go down and stands at {tick}");
                }
            }
        }
        assert!(really.iter().filter(|event| matches!(event.kind, EventKind::Destroyed { .. })).count() > falls);
        // The last few may still be on their way.
        let count = really.len().min(seen.len());
        assert!(really.len().abs_diff(seen.len()) < 3);
        assert_eq!(really[..count], seen[..count]);
    }

    #[test]
    fn the_same_is_not_told_twice() {
        let count = |late: usize| {
            let (_, said, shown) = over_a_line(bout, late, 6_000);
            let mut plain = bout();
            let mut really = 0;
            for (one, other) in said[0].iter().zip(&said[1]).take(shown.len()) {
                plain.step([*one, *other]);
                really += plain.world.events.len();
            }
            let told: usize = shown.iter().map(|one| one.world.events.len()).sum();
            (told as f64 / really as f64, really)
        };
        let (near, far) = (count(2), count(8));
        println!("told of {near:?} and {far:?} times what there was");
        assert!((0.97..1.1).contains(&near.0) && (0.95..1.3).contains(&far.0), "{near:?} {far:?}");
    }

    #[test]
    fn it_waits_for_somebody_who_says_nothing() {
        let mut one = Session::new(bout(), 0, 2);
        let mut played = 0;
        while one.advance(Input::default()).is_some() {
            played += 1;
        }
        assert_eq!(played, BACK);
        one.receive(0, &[Input::default(); 3]);
        assert!(one.advance(Input::default()).is_some() && !one.waits());
    }

    #[test]
    fn nothing_that_comes_in_can_rewrite_the_past_or_run_far_ahead() {
        let mut one = Session::new(bout(), 0, 2);
        for _ in 0..10 {
            one.advance(Input::default());
        }
        one.receive(4, &[Input::default(); 8]);
        assert_eq!(one.known(), 0, "there is a gap before it");
        one.receive(u32::MAX - 2, &[Input::default(); 8]);
        assert_eq!(one.known(), 0);
        one.receive(0, &[Input::default(); 8]);
        one.advance(Input::default());
        assert_eq!((one.known(), one.certain().tick), (8, 8));
        let other = Input { move_right: 9, buttons: Slot::RightHand.button().with(Buttons::JUMP), ..Input::default() };
        one.receive(0, &[other; 8]);
        assert!(one.wrong.is_none(), "it is known already");
        one.receive(8, &vec![other; 500]);
        assert!(one.known() < one.bout().tick + AHEAD + 1);
        one.has_heard(u32::MAX);
        assert_eq!(one.to_send(64).0, 0, "they can't have heard what was never said");
        one.has_heard(5);
        one.has_heard(3);
        assert_eq!(one.to_send(64).0, 5);
    }

    #[test]
    fn whoever_sits_here_is_always_the_first() {
        first(bout);
        first(battle);
    }

    fn first(bout: fn() -> Bout) {
        let mut sides = [0, 1].map(|seat| Session::new(bout(), seat, 0));
        for tick in 0..COUNTDOWN + 60 {
            let own = [Input { move_forward: 100, ..bout().at_rest(0) }, Input { move_right: 100, ..bout().at_rest(1) }];
            let shown = [0, 1].map(|seat| {
                sides[seat].receive(tick, &[own[1 - seat]]);
                sides[seat].has_heard(tick);
                sides[seat].advance(own[seat]).unwrap().world
            });
            assert_eq!(shown[0].checksum(), shown[1].mirrored().checksum());
        }
        assert_eq!(sides[0].bout().checksum(), sides[1].bout().checksum());
    }
}
