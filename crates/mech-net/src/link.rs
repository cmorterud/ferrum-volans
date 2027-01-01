//! Two copies that find each other, agree on what to fight, and stay together until one of them has had enough.

use crate::bout::{Bout, Hired, Rules, nobody};
use crate::line::Line;
use crate::session::{Session, Shown};
use crate::wire::{MOST_INPUTS, Made, Message, Pilot, Play, Reason};
use mech_sim::{Input, TICKS_PER_SECOND};
use std::collections::VecDeque;
use std::hash::{BuildHasher, RandomState};
use std::net::SocketAddr;
use std::time::Duration;

/// How long to go without a word from the other one.
const SILENCE: Duration = Duration::from_secs(8);
/// And how long to wait for somebody who talks but doesn't play on.
const STUCK: Duration = Duration::from_secs(15);
/// From one knock to the next, and between two words while somebody loads.
const KNOCKS: Duration = Duration::from_millis(250);
/// Between two messages while it waits for the other one in the middle of a fight.
const REPEATS: Duration = Duration::from_millis(15);
/// The most that is looked at in one go, so that nobody can hold the game up by sending a lot.
const AT_ONCE: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Host,
    /// Of whoever is there.
    Guest(SocketAddr),
}

/// Why it is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The host has another version of the game.
    OtherGame,
    /// The host has somebody else.
    Taken,
    /// The other one left.
    Left,
    /// Nothing was heard of them for too long.
    Lost,
    /// The two copies no longer had the same fight. That is a bug.
    Apart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Nobody there yet.
    Alone,
    /// Both know what they are going to fight, and at least one is still getting it ready.
    Loading,
    Playing,
    Over(Why),
}

/// See the top of this file.
pub struct Link<L> {
    line: L,
    side: Side,
    me: Pilot,
    rules: Rules,
    hired: Hired,
    /// See [`crate::fingerprint`].
    print: u64,
    /// Which build this is, and which one the other one has, once they have said so.
    made: Made,
    theirs: Option<Made>,
    /// When a host last had to turn somebody away who had another game, and which build that was.
    turned_away: Option<(Duration, Made)>,
    /// How many ticks later than it is pressed something of ours counts.
    delay: u32,
    /// Of a guest, and of nobody else: see [`Message::Knock`].
    token: u64,
    pass: u64,
    /// What a host makes the passes from.
    secret: RandomState,
    /// On everything that is sent once they have met.
    session: u64,
    other: Option<(SocketAddr, Pilot)>,
    stage: Stage,
    /// Who has everything loaded.
    ready: [bool; 2],
    fight: Option<Session>,
    /// When something was heard, when it was something new to play on with, and when something was sent.
    heard: Duration,
    news: Duration,
    sent: Option<Duration>,
    /// Milliseconds there and back.
    ping: Option<f32>,
    /// The last clock of theirs that we got, and when.
    echo: Option<(u32, Duration)>,
    /// How many ticks we are ahead of them, and how many they think that they are.
    ahead: [f32; 2],
    /// Their checksums of what isn't certain here yet.
    sums: VecDeque<(u32, u64)>,
}

/// A number that nobody can guess.
fn random() -> u64 {
    RandomState::new().hash_one(0x5EED_u32)
}

impl<L: Line> Link<L> {
    /// A guest's `rules` don't matter: the host's count.
    pub fn new(line: L, side: Side, me: Pilot, rules: Rules, print: u64, delay: u32) -> Self {
        Self {
            line,
            side,
            me,
            rules,
            hired: nobody(),
            print,
            made: Made::default(),
            theirs: None,
            turned_away: None,
            delay: delay.min(10),
            token: random(),
            pass: 0,
            secret: RandomState::new(),
            session: random(),
            other: None,
            stage: Stage::Alone,
            ready: [false; 2],
            fight: None,
            heard: Duration::ZERO,
            news: Duration::ZERO,
            sent: None,
            ping: None,
            echo: None,
            ahead: [0.0; 2],
            sums: VecDeque::new(),
        }
    }

    /// Tells the other one which build this is.
    pub fn built(self, made: Made) -> Self {
        Self { made, ..self }
    }

    /// What the bots of a battle fly.
    pub fn with_hired(self, hired: Hired) -> Self {
        Self { hired, ..self }
    }

    /// The build of the other one, or of the host who didn't let this one in.
    pub fn theirs(&self) -> Option<Made> {
        self.theirs
    }

    pub fn turned_away(&self) -> Option<(Duration, Made)> {
        self.turned_away
    }

    /// What it sends and hears by.
    pub fn line(&self) -> &L {
        &self.line
    }

    pub fn line_mut(&mut self) -> &mut L {
        &mut self.line
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    pub fn is_host(&self) -> bool {
        self.side == Side::Host
    }

    pub fn rules(&self) -> Rules {
        self.rules
    }

    /// Another mech or other rules, for as long as nobody has been told of them.
    pub fn offer(&mut self, me: Pilot, rules: Rules) {
        if self.stage == Stage::Alone {
            (self.me, self.rules) = (me, rules);
        }
    }

    pub fn me(&self) -> &Pilot {
        &self.me
    }

    pub fn other(&self) -> Option<&Pilot> {
        self.other.as_ref().map(|(_, who)| who)
    }

    pub fn fight(&self) -> Option<&Session> {
        self.fight.as_ref()
    }

    /// Milliseconds there and back, once that is known.
    pub fn ping(&self) -> Option<f32> {
        self.ping
    }

    /// For how long nothing has been heard of the other one.
    pub fn silence(&self, now: Duration) -> Duration {
        now.saturating_sub(self.heard)
    }

    /// How fast the game should run to stay level with the other one: a little slower than usual for whoever is ahead.
    /// Otherwise one of them would do all the guessing.
    pub fn pace(&self) -> f32 {
        if self.stage != Stage::Playing {
            return 1.0;
        }
        // Both are off by the same if the way there is longer than the way back.
        let ahead = (self.ahead[0] - self.ahead[1]) / 2.0;
        (1.0 - ahead * 0.015).clamp(0.9, 1.05)
    }

    /// This copy has everything that the fight needs.
    pub fn set_ready(&mut self, now: Duration) {
        if self.stage == Stage::Loading && !self.ready[0] {
            self.ready[0] = true;
            self.sent = None;
            self.begin(now);
        }
    }

    fn begin(&mut self, now: Duration) {
        if self.stage != Stage::Loading || self.ready != [true; 2] {
            return;
        }
        let Some((_, other)) = &self.other else { return };
        let (mechs, seat) = if self.is_host() { ([self.me.mech, other.mech], 0) } else { ([other.mech, self.me.mech], 1) };
        self.fight = Some(Session::new(Bout::new(self.rules, mechs, &self.hired), seat, self.delay));
        self.stage = Stage::Playing;
        (self.heard, self.news) = (now, now);
    }

    /// Says goodbye, if there is anybody.
    pub fn leave(&mut self, now: Duration) {
        if !matches!(self.stage, Stage::Over(_)) {
            self.part(now, Reason::Left, Why::Left);
        }
    }

    fn part(&mut self, now: Duration, reason: Reason, why: Why) {
        for _ in 0..3 {
            // It isn't said again later, so one of them should get there.
            self.say(now, &Message::Bye { session: self.session, why: reason });
        }
        self.stage = Stage::Over(why);
    }

    fn say(&mut self, now: Duration, message: &Message) {
        let to = match (&self.other, self.side) {
            (Some((other, _)), _) => *other,
            (None, Side::Guest(host)) => host,
            (None, Side::Host) => return,
        };
        self.line.send(now, to, &message.write());
        self.sent = Some(now);
    }

    /// Once a frame: reads what has come in, and says what has to be said again.
    pub fn poll(&mut self, now: Duration) {
        for _ in 0..AT_ONCE {
            let Some((from, bytes)) = self.line.receive(now) else { break };
            if let Some(message) = Message::read(&bytes) {
                self.take(now, from, message);
            }
        }
        let since = self.sent.map_or(Duration::MAX, |sent| now.saturating_sub(sent));
        match self.stage {
            Stage::Alone => {
                if since >= KNOCKS && !self.is_host() {
                    self.knock(now);
                }
            }
            Stage::Loading if since >= KNOCKS / 2 => {
                let session = self.session;
                self.say(now, &if self.ready[0] { Message::Ready { session } } else { Message::Loading { session } });
            }
            Stage::Playing if since >= REPEATS => self.say_play(now),
            _ => {}
        }
        let lost = self.silence(now) > SILENCE || self.stage == Stage::Playing && now.saturating_sub(self.news) > STUCK;
        if matches!(self.stage, Stage::Loading | Stage::Playing) && lost {
            self.part(now, Reason::Left, Why::Lost);
        }
    }

    fn knock(&mut self, now: Duration) {
        let (print, token, pass, made) = (self.print, self.token, self.pass, self.made);
        self.say(now, &Message::Knock { print, token, pass, made, who: self.me.clone() });
    }

    fn take(&mut self, now: Duration, from: SocketAddr, message: Message) {
        match message {
            Message::Knock { print, token, pass, made, who } => {
                if self.is_host() {
                    let answer = self.answer(now, from, (print, made), token, pass, who);
                    self.line.send(now, from, &answer.write());
                }
            }
            Message::Pass { token, pass } if self.waits_for(from, token) => {
                self.pass = pass;
                self.knock(now);
            }
            Message::Refused { token, why, made } if self.waits_for(from, token) => {
                self.theirs = Some(made);
                self.stage = Stage::Over(if why == Reason::Taken { Why::Taken } else { Why::OtherGame });
            }
            Message::Welcome { token, session, made, rules, who } if self.waits_for(from, token) => {
                self.theirs = Some(made);
                (self.session, self.rules, self.other) = (session, rules, Some((from, who)));
                (self.stage, self.heard) = (Stage::Loading, now);
            }
            Message::Loading { session } if self.is_theirs(from, session) => self.heard = now,
            Message::Ready { session } if self.is_theirs(from, session) => {
                self.heard = now;
                self.ready[1] = true;
                self.begin(now);
            }
            Message::Play { session, play } if self.is_theirs(from, session) => {
                self.heard = now;
                self.ready[1] = true;
                self.begin(now);
                self.play_on(now, play);
            }
            Message::Bye { session, why } if self.is_theirs(from, session) => {
                self.stage = Stage::Over(if why == Reason::Apart { Why::Apart } else { Why::Left });
            }
            _ => {}
        }
    }

    /// Whether this is what a guest is waiting for: an answer from the very place that they knocked at, to them.
    fn waits_for(&self, from: SocketAddr, token: u64) -> bool {
        self.side == Side::Guest(from) && self.stage == Stage::Alone && token == self.token
    }

    fn is_theirs(&self, from: SocketAddr, session: u64) -> bool {
        let met = matches!(self.stage, Stage::Loading | Stage::Playing);
        met && session == self.session && self.other.as_ref().is_some_and(|(other, _)| *other == from)
    }

    fn answer(
        &mut self,
        now: Duration,
        from: SocketAddr,
        (print, theirs): (u64, Made),
        token: u64,
        pass: u64,
        who: Pilot,
    ) -> Message {
        let made = self.made;
        if print != self.print {
            self.turned_away = Some((now, theirs));
            return Message::Refused { token, why: Reason::OtherGame, made };
        }
        let known = self.other.as_ref().is_some_and(|(other, _)| *other == from);
        if self.stage != Stage::Alone && !(known && self.stage == Stage::Loading) {
            return Message::Refused { token, why: Reason::Taken, made };
        }
        // Nothing is kept of somebody who may not even be there.
        let good = self.secret.hash_one((from, token)) | 1;
        if pass != good {
            return Message::Pass { token, pass: good };
        }
        if !known {
            (self.other, self.theirs) = (Some((from, who)), Some(theirs));
            (self.stage, self.heard) = (Stage::Loading, now);
        }
        Message::Welcome { token, session: self.session, made, rules: self.rules, who: self.me.clone() }
    }

    fn play_on(&mut self, now: Duration, play: Play) {
        let millis = now.as_millis() as u32;
        // One that was overtaken says nothing new about the time.
        let newer = self.echo.is_none_or(|(last, _)| play.sent.wrapping_sub(last) < u32::MAX / 2);
        if play.echo != 0 {
            let took = millis.wrapping_sub(play.echo).wrapping_sub(play.since.into());
            if took < 10_000 {
                let ping = self.ping.get_or_insert(took as f32);
                *ping += (took as f32 - *ping) * 0.1;
            }
        }
        let Some(fight) = &mut self.fight else { return };
        if newer {
            self.echo = Some((play.sent, now));
            let way = self.ping.unwrap_or(0.0) / 2.0 / 1_000.0 * TICKS_PER_SECOND as f32;
            let there = play.tick as f32 + way;
            let ahead = (fight.bout().tick as f32 - there).clamp(-300.0, 300.0);
            self.ahead[0] += (ahead - self.ahead[0]) * 0.1;
            self.ahead[1] += (f32::from(play.ahead) / 10.0 - self.ahead[1]) * 0.1;
        }
        let known = fight.known();
        fight.has_heard(play.heard);
        fight.receive(play.first, &play.inputs);
        if fight.known() > known {
            self.news = now;
        }
        if play.sum.0 != 0 && self.sums.back().is_none_or(|(last, _)| *last < play.sum.0) {
            self.sums.push_back(play.sum);
            if self.sums.len() > 8 {
                self.sums.pop_front();
            }
        }
        self.compare(now);
    }

    fn compare(&mut self, now: Duration) {
        let Some(fight) = &self.fight else { return };
        let certain = fight.certain().tick;
        let mut apart = false;
        self.sums.retain(|(tick, sum)| {
            let agrees = fight.agrees(*tick, *sum);
            apart |= agrees == Some(false);
            // The last one stays, so that it isn't taken for a new one again.
            agrees.is_none() && *tick > certain
        });
        if apart {
            self.part(now, Reason::Apart, Why::Apart);
        }
    }

    fn say_play(&mut self, now: Duration) {
        let Some(fight) = &self.fight else { return };
        let (first, inputs) = fight.to_send(MOST_INPUTS);
        let (echo, since) = self.echo.map_or((0, 0), |(echo, at)| (echo, now.saturating_sub(at).as_millis().min(60_000) as u16));
        let play = Play {
            tick: fight.bout().tick,
            ahead: (self.ahead[0] * 10.0) as i16,
            // 0 is none.
            sent: (now.as_millis() as u32).max(1),
            echo,
            since,
            heard: fight.known(),
            sum: fight.latest_sum().unwrap_or_default(),
            first,
            inputs,
        };
        self.say(now, &Message::Play { session: self.session, play });
    }

    /// The next tick of the fight, with what is pressed here. Nothing while there is none, or it has to wait for the other
    /// one.
    pub fn advance(&mut self, now: Duration, input: Input) -> Option<Shown> {
        if self.stage != Stage::Playing {
            return None;
        }
        let shown = self.fight.as_mut()?.advance(input)?;
        self.compare(now);
        if self.stage == Stage::Playing {
            self.say_play(now);
        }
        Some(shown)
    }
}
