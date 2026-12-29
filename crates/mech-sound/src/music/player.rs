//! Plays a suite: its layers run in step all the time, and are only turned up and down. What comes in does so on
//! the first beat of a bar.

use super::score::{Score, Theme};
use super::tape::{Layer, Sting, Suite, Tape};
use crate::BANK_RATE;
use crate::dsp::{Soft, fade, share};
use std::sync::Arc;

/// What the music is meant to be like now.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct MusicLevel {
    pub theme: Theme,
    /// 0 is nobody near, 1 somebody who hasn't fired yet, 2 a fight, and 3 as hard as one gets.
    pub heat: f32,
    /// It is over, and whether it was won. If something still has to come down, that is when it is said.
    pub ended: Option<bool>,
    /// Seconds until something comes down, breaks or goes up that all of it leads to, as long as that is known.
    pub strikes: Option<f32>,
    /// How many goals have been reached. With each the theme starts over.
    pub turns: u32,
    /// How far behind a menu it is, from 0 to 1.
    pub behind: f32,
}

impl MusicLevel {
    /// Whether it is a song, and has opened.
    pub fn sings(&self) -> bool {
        Score::of(self.theme).song.is_some() && self.heat >= OPENS && self.ended.is_none()
    }

    /// Whether what all of it leads up to has come down since then.
    pub fn has_struck(&self, before: &Self) -> bool {
        match (before.strikes, self.strikes) {
            (Some(was), None) => was > 0.0 && was < JUST,
            // Or it is the next one that is waited for already.
            (Some(was), Some(now)) => was > 0.0 && (now <= 0.0 || was < JUST && now > was + JUST),
            (None, Some(now)) => (-JUST..=0.0).contains(&now),
            (None, None) => false,
        }
    }
}

/// How often it looks at what it is meant to be, in samples.
const EVERY: u32 = 32;
const LAYERS: usize = Layer::ALL.len();
/// From this heat on it is a fight.
const FIGHT: f32 = 1.5;
/// A fight that begins after so many seconds of none starts the theme from its first bar.
const FRESH: f32 = 14.0;
/// Seconds of quiet that the end of a mission is given, by whether it was won.
const RESTS: [f32; 2] = [5.0, 10.0];
/// If something was so close as this when it was last heard of, in seconds, it has come down since.
const JUST: f32 = 0.12;
/// Nothing starts over this short a time before that.
const SOON: f32 = 3.0;
/// Seconds within which a second blow is still part of the first.
pub const ONE_BLOW: f32 = 2.0;
/// About as long as what leads up to a blow takes, in seconds.
const RISES: f32 = 8.5;

pub(crate) struct Player {
    rate: f32,
    /// What it can play. Whoever hands these over keeps them too, so that none is freed in here.
    shelf: [Option<Arc<Suite>>; 3],
    now: Option<Arc<Suite>>,
    /// Where it is, in samples of the bank's rate.
    at: f64,
    /// The same for the layer of slow time, which has its own pace.
    still: f64,
    until: u32,
    /// How loud each layer is, where it is on its way to, and how fast.
    gains: [f32; LAYERS],
    goals: [f32; LAYERS],
    steps: [f32; LAYERS],
    /// What the layers were asked to be at the last bar.
    asked: [f32; LAYERS],
    beat: u64,
    /// Going to zero before it jumps to somewhere else.
    held: f32,
    jump: Option<Jump>,
    /// Seconds since there last was a fight.
    calm: f32,
    fights: bool,
    ended: Option<bool>,
    /// Seconds of nothing but the end that was just struck.
    rests: f32,
    /// What was struck last, and what that has put an end to.
    struck: [Option<Struck>; 2],
    rise: Rise,
    /// What it was last meant to be.
    was: MusicLevel,
    dull: [Soft; 2],
    open: f32,
    slow: f32,
    behind: f32,
    loud: f32,
}

#[derive(Copy, Clone, Debug, PartialEq)]
struct Jump {
    sting: Option<Sting>,
    /// The bar it goes to.
    to: u32,
    /// Whether the beat it waits for has come.
    due: bool,
}

/// Something that is heard once.
struct Struck {
    sting: Sting,
    suite: Arc<Suite>,
    at: f64,
    level: f32,
}

/// Where the tape is that leads up to a blow.
#[derive(Default)]
struct Rise {
    at: f64,
    gain: f32,
    goal: f32,
    /// How fast it goes, so that it is over in the right moment.
    pace: f32,
}

/// From this heat on a song opens.
pub(super) const OPENS: f32 = 2.4;

/// Which layers belong to a heat. A song winds itself up until it opens, and then all of that is over.
fn layers(heat: f32, song: bool) -> [f32; LAYERS] {
    if song {
        let on = |on: bool| f32::from(u8::from(on));
        let opened = on(heat >= OPENS);
        return [on(heat < 0.45), on((0.45..OPENS).contains(&heat)), opened, opened, opened, opened, 0.0];
    }
    let ramp = |from: f32, to: f32| ((heat - from) / (to - from)).clamp(0.0, 1.0);
    [
        1.0 - 0.5 * ramp(1.2, 2.0) - 0.15 * ramp(2.55, 2.85),
        ramp(0.45, 1.0),
        ramp(1.3, 1.8),
        ramp(1.35, 1.9),
        ramp(1.6, 2.0),
        ramp(2.55, 2.85),
        0.0,
    ]
}

impl Player {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            shelf: Default::default(),
            now: None,
            at: 0.0,
            still: 0.0,
            until: 0,
            gains: [0.0; LAYERS],
            goals: [0.0; LAYERS],
            steps: [0.0; LAYERS],
            asked: [0.0; LAYERS],
            beat: u64::MAX,
            held: 1.0,
            jump: None,
            calm: f32::INFINITY,
            fights: false,
            ended: None,
            rests: 0.0,
            struck: [None, None],
            rise: Rise::default(),
            was: MusicLevel::default(),
            dull: Default::default(),
            open: 1.0,
            slow: 0.0,
            behind: 0.0,
            loud: 0.0,
        }
    }

    /// One more to play. It takes the place of the one that was handed over first, but never of the player's own.
    pub fn shelve(&mut self, suite: Arc<Suite>) {
        if self.now.is_none() {
            self.now = Some(suite.clone());
        }
        let place =
            |fits: &dyn Fn(Option<Theme>) -> bool| self.shelf.iter().rposition(|kept| fits(kept.as_ref().map(|kept| kept.theme)));
        let place = (place(&|kept| kept == Some(suite.theme)))
            .or_else(|| place(&|kept| kept.is_none()))
            .or_else(|| place(&|kept| kept != Some(Theme::default())))
            .expect("only one of them is the player's own");
        self.shelf[..=place].rotate_right(1);
        self.shelf[0] = Some(suite);
    }

    /// The next sample for each ear. `slow` is how far time is slowed down, and `room` how much the rest of the
    /// mix leaves.
    pub fn next(&mut self, level: &MusicLevel, slow: f32, room: f32) -> [f32; 2] {
        if self.until == 0
            && let Some(suite) = self.now.clone()
        {
            self.until = EVERY;
            self.follow(level, slow, room, &suite);
        }
        let Some(suite) = &self.now else { return [0.0; 2] };
        self.until -= 1;
        let mut out = [0.0_f32; 2];
        for index in 0..LAYERS {
            self.gains[index] += self.steps[index];
            let gain = self.gains[index];
            if gain > 0.000_5 {
                let [left, right] =
                    read(&suite.layers[index], if index == Layer::Slow as usize { self.still } else { self.at }, true);
                out[0] += left * gain;
                out[1] += right * gain;
            }
        }
        let pace = f64::from(BANK_RATE / self.rate);
        let mut struck = [0.0; 2];
        for (index, slot) in self.struck.iter_mut().enumerate() {
            let Some(one) = slot else { continue };
            let tape = one.suite.sting(one.sting);
            let [left, right] = read(tape, one.at, false);
            struck = [struck[0] + left * one.level, struck[1] + right * one.level];
            one.at += pace;
            if index > 0 {
                one.level -= 6.0 / self.rate;
            }
            if one.at >= tape.samples.len() as f64 || one.level <= 0.0 {
                *slot = None;
            }
        }
        let rise = &mut self.rise;
        // It comes in gently wherever that is, and is gone in no time.
        rise.gain += (rise.goal - rise.gain).clamp(-25.0 / self.rate, 5.0 / self.rate);
        if rise.gain > 0.0 {
            let [left, right] = read(suite.sting(Sting::Rise), rise.at, false);
            struck = [struck[0] + left * rise.gain, struck[1] + right * rise.gain];
            rise.at += pace * f64::from(rise.pace);
        }
        self.still = if self.slow > 0.001 { self.still + f64::from(BANK_RATE / self.rate) } else { 0.0 };
        // The tape itself slows down with the world, by as much as an octave.
        self.at += f64::from(BANK_RATE / self.rate * (1.0 - 0.5 * self.slow));
        // Going away before a jump takes a fiftieth of a second, coming back next to nothing: the first beat has to hit.
        let step = 1.0 / self.rate;
        self.held =
            (self.held + if self.jump.is_some_and(|jump| jump.due) { -50.0 * step } else { 400.0 * step }).clamp(0.0, 1.0);
        out = [out[0] * self.held + struck[0], out[1] * self.held + struck[1]];
        if self.open < 0.999 {
            let cut = share(20_000.0 * self.open * self.open, self.rate);
            out = [0, 1].map(|ear| self.dull[ear].run(out[ear], cut));
        } else {
            self.dull = [Soft::default(); 2];
        }
        out.map(|sample| sample * self.loud)
    }

    fn follow(&mut self, level: &MusicLevel, slow: f32, room: f32, suite: &Suite) {
        let every = EVERY as f32 / self.rate;
        self.slow = slow;
        self.behind += (level.behind - self.behind) * fade(0.12, 1.0 / every);
        self.open = (1.0 - 0.86 * self.slow.sqrt()) * (1.0 - 0.72 * self.behind);
        // The last word of it is not talked over by what still burns, and neither is a song that has opened.
        let room = if self.rests > 0.0 || level.sings() { room.max(0.95) } else { room };
        let loud = room * (1.0 - 0.45 * self.behind);
        self.loud += (loud - self.loud) * if loud < self.loud { fade(0.02, 1.0 / every) } else { fade(0.35, 1.0 / every) };
        self.rests = (self.rests - every).max(0.0);

        let fights = level.heat >= FIGHT && level.ended.is_none();
        let comes = level.strikes.filter(|left| *left > 0.0);
        let was = std::mem::replace(&mut self.was, *level);
        self.lead_up(comes.filter(|_| level.behind == 0.0), suite);
        let ends = level.ended.map(|won| if won { Sting::Won } else { Sting::Lost });
        let turned = was.turns < level.turns;
        let far = |left: f32| left > SOON;
        let jump = |sting: Option<Sting>, to: u32| Some(Jump { sting, to, due: false });
        let news = level.ended != self.ended;
        // Whatever it was that turned the fight, the song opens with it.
        let opens = suite.is_song && was.theme == level.theme && was.heat < OPENS && level.heat >= OPENS;
        if (level.has_struck(&was) || opens) && (news || !self.has_just_struck(Sting::Strike, ONE_BLOW)) {
            // Right now, whatever the beat is.
            let ends = ends.filter(|_| news);
            self.ended = level.ended;
            self.calm = 0.0;
            self.jump = Some(Jump { sting: ends.or(Some(Sting::Strike)), to: 0, due: true });
        } else if opens {
            // The blow it opens with has only just been struck, and the band is to be there with it.
            self.asked = self.wanted(level);
        } else if news && comes.is_none() {
            self.ended = level.ended;
            if ends.is_some() {
                self.jump = jump(ends, 0);
            }
        } else if fights && !self.fights && self.calm > FRESH {
            self.jump = jump(Some(Sting::Contact), 0);
        } else if level.theme != suite.theme
            && self.jump.is_none()
            && self.has(level.theme)
            && !self.has_just_struck(Sting::Strike, SOON)
            && comes.is_none_or(far)
        {
            self.jump = jump((level.heat > 0.8).then_some(Sting::Contact), 0);
        } else if turned
            // A song isn't sent back to its start in the middle of a line.
            && !suite.is_song
            && self.jump.is_none()
            && level.ended.is_none()
            && !self.has_just_struck(Sting::Strike, SOON)
            && comes.is_none_or(far)
        {
            // Both halves of the theme begin at home.
            let half = suite.round / 2;
            let first = self.at < f64::from(half * suite.bar);
            self.jump = jump(Some(Sting::Turn), if first { half } else { 0 });
        }
        self.fights = fights;
        self.calm = if fights { 0.0 } else { self.calm + every };

        let beat = self.at as u64 * u64::from(suite.beats) / u64::from(suite.bar);
        if beat != self.beat {
            self.beat = beat;
            if let Some(jump) = &mut self.jump {
                jump.due = true;
            }
            if beat.is_multiple_of(u64::from(suite.beats)) {
                // What goes waits for the end of a phrase, or it would flicker. Nobody left is an end as well.
                let phrase = beat.is_multiple_of(4 * u64::from(suite.beats)) || level.heat < 1.0;
                let wanted = self.wanted(level);
                for (asked, wanted) in self.asked.iter_mut().zip(wanted) {
                    *asked = if phrase { wanted } else { asked.max(wanted) };
                }
            }
        }
        if self.at >= f64::from(suite.round * suite.bar) {
            self.at -= f64::from(suite.round * suite.bar);
        }
        if let Some(jump) = self.jump.filter(|jump| jump.due && self.held <= 0.0) {
            self.jump = None;
            self.at = f64::from(jump.to * suite.bar);
            self.beat = u64::from(jump.to * suite.beats);
            if matches!(jump.sting, Some(Sting::Won | Sting::Lost)) {
                self.rests = RESTS[usize::from(jump.sting == Some(Sting::Won))];
            }
            if let Some(other) = self.shelf.iter().flatten().find(|other| other.theme == level.theme) {
                self.now = Some(other.clone());
            }
            if let (Some(sting), Some(suite)) = (jump.sting, self.now.clone()) {
                // A goal that is reached in peace is no reason to shout.
                let level = if sting == Sting::Turn { (0.5 * level.heat).clamp(0.25, 1.0) } else { 1.0 };
                self.struck.swap(0, 1);
                self.struck[0] = Some(Struck { sting, suite, at: 0.0, level });
            }
            self.asked = self.wanted(level);
            self.gains = self.asked;
            if !matches!(self.now.as_ref(), Some(suite) if suite.is_song) {
                self.gains[Layer::Air as usize] = 0.0;
            }
        }
        // Whatever leads up to a blow gets more and more room, and right before it there is nothing.
        let room = if self.rise.goal > 0.0 {
            let left = comes.unwrap_or(0.0);
            if left < 0.35 { 0.0 } else { (0.3 + 0.7 * left / RISES).min(1.0) }
        } else {
            1.0
        };
        // What is asked for less of goes down slowly, and what comes in is there with the beat.
        for index in 0..LAYERS {
            let full =
                if index == Layer::Slow as usize { self.slow } else { self.asked[index] * (1.0 - 0.88 * self.slow) * room };
            let gap = full - self.gains[index];
            let seconds = if index == Layer::Slow as usize || self.slow > 0.01 || room < 1.0 {
                0.12
            } else if gap > 0.0 {
                if index == Layer::Air as usize { 0.7 } else { 0.03 }
            } else {
                1.1
            };
            self.goals[index] = self.gains[index] + gap * fade(seconds, 1.0 / every);
            self.steps[index] = (self.goals[index] - self.gains[index]) / EVERY as f32;
        }
    }

    /// Has what leads up to a blow end with it, however late that is known and however time goes meanwhile.
    fn lead_up(&mut self, comes: Option<f32>, suite: &Suite) {
        let rise = &mut self.rise;
        let long = suite.sting(Sting::Rise).samples.len() as f32 / BANK_RATE;
        let Some(left) = comes.filter(|left| *left < long) else {
            rise.goal = 0.0;
            return;
        };
        let to = long - left;
        let off = to - (rise.at / f64::from(BANK_RATE)) as f32;
        if rise.goal == 0.0 && rise.gain <= 0.0 {
            (rise.at, rise.pace) = (f64::from(to * BANK_RATE), 1.0);
        } else if off.abs() > 0.8 {
            // Too far off to catch up with. It goes away and comes back in the right place.
            rise.goal = 0.0;
            return;
        }
        rise.goal = 1.0;
        let pace = (1.0 + 1.5 * off).clamp(0.0, 2.0);
        rise.pace += (pace - rise.pace) * fade(0.1, self.rate / EVERY as f32);
    }

    fn wanted(&self, level: &MusicLevel) -> [f32; LAYERS] {
        if self.rests > 0.0 {
            return [0.0; LAYERS];
        }
        let is_song = self.now.as_ref().is_some_and(|suite| suite.is_song);
        layers(if level.ended.is_some() { 0.0 } else { level.heat }, is_song)
    }

    /// Whatever is struck gets a moment to itself.
    fn has_just_struck(&self, sting: Sting, seconds: f32) -> bool {
        self.struck[0].as_ref().is_some_and(|one| one.sting == sting && one.at < f64::from(seconds * BANK_RATE))
    }

    fn has(&self, theme: Theme) -> bool {
        self.shelf.iter().flatten().any(|suite| suite.theme == theme)
    }

    #[cfg(test)]
    fn struck(&self) -> Option<Sting> {
        self.struck[0].as_ref().map(|one| one.sting)
    }

    #[cfg(test)]
    pub fn gain(&self, layer: Layer) -> f32 {
        self.gains[layer as usize]
    }
}

/// A tape at any moment, in samples of the bank's rate from its start. One that goes round is there for ever.
fn read(tape: &Tape, at: f64, loops: bool) -> [f32; 2] {
    let at = if tape.every == 2 { at * 0.5 } else { at };
    let index = at as usize;
    let part = (at - index as f64) as f32;
    let length = tape.samples.len();
    let get = |index: usize| {
        let index = if index < length {
            index
        } else if loops {
            index % length
        } else {
            return [0.0; 2];
        };
        tape.samples[index].map(f32::from)
    };
    if tape.every == 1 {
        let now = get(index);
        if part == 0.0 {
            return now.map(|sample| sample * tape.level);
        }
        let next = get(index + 1);
        return [0, 1].map(|ear| (now[ear] + (next[ear] - now[ear]) * part) * tape.level);
    }
    // A curve through four of them, since a straight line would dull what is up high.
    let before = if index > 0 {
        get(index - 1)
    } else if loops {
        get(length - 1)
    } else {
        [0.0; 2]
    };
    let [now, next, after] = [get(index), get(index + 1), get(index + 2)];
    [0, 1].map(|ear| {
        let (a, b, c, d) = (before[ear], now[ear], next[ear], after[ear]);
        let bend = 0.5 * (c - a) + part * (a - 2.5 * b + 2.0 * c - 0.5 * d + part * (0.5 * (d - a) + 1.5 * (b - c)));
        (b + part * bend) * tape.level
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::LazyLock;

    const RATE: f32 = 48_000.0;
    static SUITE: LazyLock<Arc<Suite>> = LazyLock::new(|| Arc::new(Suite::new(Theme::default())));

    fn at(heat: f32) -> MusicLevel {
        MusicLevel { heat, ..MusicLevel::default() }
    }

    fn player() -> Player {
        let mut player = Player::new(RATE);
        player.shelve(SUITE.clone());
        player
    }

    fn run(player: &mut Player, level: &MusicLevel, slow: f32, seconds: f32) -> Vec<[f32; 2]> {
        (0..(seconds * RATE) as usize).map(|_| player.next(level, slow, 1.0)).collect()
    }

    fn loud(samples: &[[f32; 2]]) -> f32 {
        (samples.iter().flatten().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn it_grows_with_the_heat_and_goes_back_again() {
        let mut player = player();
        let bar = SUITE.bar as f32 / RATE;
        let mut heard = [0.0, 1.0, 2.0, 3.0].map(|heat| {
            run(&mut player, &at(heat), 0.0, 2.0 * bar);
            loud(&run(&mut player, &at(heat), 0.0, 8.0 * bar))
        });
        assert!(heard.is_sorted() && heard[2] > 2.0 * heard[1], "{heard:?}");
        run(&mut player, &at(0.0), 0.0, 4.0);
        heard[3] = loud(&run(&mut player, &at(0.0), 0.0, 8.0 * bar));
        assert!((heard[3] / heard[0] - 1.0).abs() < 0.4, "{heard:?}");
    }

    #[test]
    fn a_fight_starts_with_the_first_bar_within_a_beat() {
        let mut player = player();
        run(&mut player, &at(1.0), 0.0, 5.3);
        let beat = SUITE.bar as f32 / SUITE.beats as f32 / RATE;
        run(&mut player, &at(2.0), 0.0, beat + 0.03);
        assert!(player.at < f64::from((beat + 0.03) * RATE) && player.gain(Layer::Drums) > 0.9, "{}", player.at);
        assert_eq!(player.struck(), Some(Sting::Contact));
        // A lull is not the end of it, and what comes after one goes on where it was.
        run(&mut player, &at(0.9), 0.0, 5.0);
        let was = player.at;
        run(&mut player, &at(2.0), 0.0, 3.0);
        assert!(player.at > was);
    }

    #[test]
    fn what_comes_in_waits_for_a_bar_and_what_goes_for_a_phrase() {
        let mut player = player();
        run(&mut player, &at(2.0), 0.0, 2.5);
        let bar = SUITE.bar as f32 / RATE;
        let to_next = |player: &Player, bars: f64| {
            let long = f64::from(SUITE.bar) * bars;
            ((long - player.at % long) / f64::from(RATE)) as f32
        };
        let left = to_next(&player, 1.0);
        run(&mut player, &at(3.0), 0.0, left - 0.01);
        assert_eq!(player.gain(Layer::Peak), 0.0);
        run(&mut player, &at(3.0), 0.0, 0.2);
        assert!(player.gain(Layer::Peak) > 0.95);
        let left = to_next(&player, 4.0);
        assert!(left > bar);
        run(&mut player, &at(2.0), 0.0, left - 0.01);
        assert!(player.gain(Layer::Peak) > 0.95);
        run(&mut player, &at(2.0), 0.0, 5.0);
        assert!(player.gain(Layer::Peak) < 0.02);
    }

    #[test]
    fn slow_time_nearly_silences_it_and_slows_it_down() {
        let mut player = player();
        let before = loud(&run(&mut player, &at(3.0), 0.0, 4.0));
        run(&mut player, &at(3.0), 1.0, 0.5);
        let was = player.at;
        let during = loud(&run(&mut player, &at(3.0), 1.0, 2.0));
        assert!(during < 0.5 * before, "{during} of {before}");
        assert!(((player.at - was) / f64::from(RATE) - 1.0).abs() < 0.01);
        run(&mut player, &at(3.0), 0.0, 0.5);
        assert!(loud(&run(&mut player, &at(3.0), 0.0, 4.0)) > 0.7 * before);
    }

    #[test]
    fn the_end_is_struck_once_and_then_it_is_calm() {
        let mut player = player();
        run(&mut player, &at(3.0), 0.0, 3.0);
        let over = MusicLevel { ended: Some(false), ..at(3.0) };
        run(&mut player, &over, 0.0, 1.0);
        assert_eq!(player.struck(), Some(Sting::Lost));
        assert_eq!(player.gain(Layer::Drums), 0.0);
        run(&mut player, &over, 0.0, 18.0);
        assert!(player.struck().is_none() && player.gain(Layer::Air) > 0.9 && player.gain(Layer::Drums) == 0.0);
    }

    /// Goes on for so many seconds with something that comes down after `from` of them.
    fn count_down(player: &mut Player, level: MusicLevel, from: f32, seconds: f32) -> Vec<[f32; 2]> {
        let ticks = (seconds * 60.0).round() as i32;
        let left = |tick: i32| from - tick as f32 / 60.0;
        let level = |tick| MusicLevel { strikes: Some(left(tick)).filter(|left| *left > -0.5), ..level };
        (0..ticks).flat_map(|tick| run(player, &level(tick), 0.0, 1.0 / 60.0)).collect()
    }

    #[test]
    fn what_leads_up_to_a_blow_ends_with_it() {
        let mut player = player();
        run(&mut player, &at(2.0), 0.0, 12.0);
        let before = count_down(&mut player, at(2.0), 12.0, 11.98);
        assert_eq!(player.struck(), None);
        let part = |from: f32, to: f32| loud(&before[(from * RATE) as usize..(to * RATE) as usize]);
        // It grows, and right before it there is next to nothing.
        assert!(part(10.5, 11.5) > 1.5 * part(6.0, 7.0), "{} {}", part(10.5, 11.5), part(6.0, 7.0));
        assert!(part(11.9, 11.98) < 0.1 * part(10.5, 11.5), "{}", part(11.9, 11.98));
        assert!(player.at > f64::from(SUITE.bar));
        count_down(&mut player, at(2.0), 0.02, 0.1);
        assert_eq!(player.struck(), Some(Sting::Strike));
        assert!(player.at < f64::from(0.1 * RATE) && player.gain(Layer::Drums) > 0.9 && player.rise.gain == 0.0);
    }

    #[test]
    fn nothing_is_struck_if_it_never_comes() {
        let mut player = player();
        count_down(&mut player, at(1.0), 6.0, 3.0);
        assert!(player.rise.gain > 0.9);
        run(&mut player, &at(1.0), 0.0, 1.0);
        assert!(player.struck().is_none() && player.rise.gain == 0.0);
        // But what nobody saw coming is.
        run(&mut player, &MusicLevel { strikes: Some(0.0), ..at(1.0) }, 0.0, 0.1);
        assert_eq!(player.struck(), Some(Sting::Strike));
        // One more right after it is the same one, and later it isn't.
        let mut again = |after: f32| {
            run(&mut player, &at(1.0), 0.0, after);
            run(&mut player, &MusicLevel { strikes: Some(0.0), ..at(1.0) }, 0.0, 0.05);
            player.struck[0].as_ref().unwrap().at / f64::from(BANK_RATE)
        };
        assert!(again(1.0) > 1.0 && again(1.5) < 0.1);
    }

    #[test]
    fn it_keeps_step_with_a_blow_that_time_holds_up() {
        let mut player = player();
        let mut left = 6.0;
        while left > 0.5 {
            // Half as fast for a while.
            let slow = if (2.0..4.0).contains(&left) { 1.0 } else { 0.0 };
            left -= if slow > 0.0 { 1.0 / 120.0 } else { 1.0 / 60.0 };
            run(&mut player, &MusicLevel { strikes: Some(left), ..at(2.0) }, slow, 1.0 / 60.0);
        }
        let end = SUITE.sting(Sting::Rise).samples.len() as f64;
        let off = ((end - player.rise.at) / f64::from(BANK_RATE)) as f32 - left;
        assert!(off.abs() < 0.15 && player.rise.gain == 1.0, "{off}");
    }

    #[test]
    fn the_end_waits_for_what_still_comes_down() {
        let mut player = player();
        run(&mut player, &at(2.0), 0.0, 12.0);
        let won = MusicLevel { ended: Some(true), ..at(2.0) };
        count_down(&mut player, won, 2.0, 1.9);
        assert_eq!(player.struck(), None);
        count_down(&mut player, won, 0.1, 0.3);
        assert_eq!(player.struck(), Some(Sting::Won));
        // Only once.
        run(&mut player, &won, 0.0, 20.0);
        assert_eq!(player.struck(), None);
    }

    #[test]
    fn a_song_opens_with_the_blow_that_turns_the_fight() {
        let mut player = Player::new(RATE);
        player.shelve(Arc::new(Suite::new(Theme::Daybreak)));
        let song = |heat: f32| MusicLevel { theme: Theme::Daybreak, ..at(heat) };
        run(&mut player, &song(1.5), 0.0, 7.3);
        let winds = loud(&run(&mut player, &song(1.5), 0.0, 3.0));
        assert!(player.gain(Layer::Pulse) > 0.9 && player.gain(Layer::Brass) == 0.0);
        run(&mut player, &song(3.0), 0.0, 0.05);
        assert_eq!(player.struck(), Some(Sting::Strike));
        assert!(player.at < f64::from(0.05 * RATE) && player.gain(Layer::Brass) > 0.9 && player.gain(Layer::Pulse) == 0.0);
        run(&mut player, &song(3.0), 0.0, 3.0);
        let opened = loud(&run(&mut player, &song(3.0), 0.0, 6.0));
        assert!(opened > 1.15 * winds, "{winds} {opened}");
        // A goal in the middle of a line doesn't break it off.
        let was = player.at;
        run(&mut player, &MusicLevel { turns: 1, ..song(3.0) }, 0.0, 1.0);
        assert!((player.at - was - f64::from(RATE)).abs() < 100.0);
        // With a blow that is known ahead, the band is there a moment after it even if it was asked for a tick late.
        run(&mut player, &MusicLevel { strikes: Some(0.05), ..song(0.2) }, 0.0, 0.05);
        run(&mut player, &MusicLevel { strikes: Some(0.0), ..song(0.2) }, 0.0, 1.0 / 60.0);
        run(&mut player, &song(3.0), 0.0, 0.15);
        assert!(player.at < f64::from(0.2 * RATE) && player.gain(Layer::Brass) > 0.9, "{}", player.at);
    }

    #[test]
    fn each_goal_starts_the_theme_anew() {
        let mut player = player();
        run(&mut player, &at(2.0), 0.0, 6.0);
        let beat = SUITE.bar as f32 / SUITE.beats as f32 / RATE;
        let half = f64::from(SUITE.bar) * 16.0;
        run(&mut player, &MusicLevel { turns: 1, ..at(2.0) }, 0.0, beat + 0.03);
        assert_eq!(player.struck(), Some(Sting::Turn));
        assert!((half..half + f64::from(beat * RATE)).contains(&player.at), "{}", player.at / half);
        run(&mut player, &MusicLevel { turns: 1, ..at(2.0) }, 0.0, 6.0);
        run(&mut player, &MusicLevel { turns: 2, ..at(2.0) }, 0.0, beat + 0.03);
        assert!(player.at < f64::from(beat * RATE));
        // Starting over is no goal.
        player.struck = [None, None];
        run(&mut player, &at(2.0), 0.0, 2.0);
        assert_eq!(player.struck(), None);
    }

    #[test]
    fn it_goes_round_without_a_seam_at_any_rate() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let mut player = Player::new(rate);
            player.shelve(SUITE.clone());
            // Straight to just before the end.
            player.at = f64::from(SUITE.bar) * 32.0 - 24_000.0;
            player.gains[Layer::Air as usize] = 1.0;
            player.asked[Layer::Air as usize] = 1.0;
            let samples: Vec<_> = (0..rate as usize).map(|_| player.next(&at(0.0), 0.0, 1.0)).collect();
            let jump = samples.windows(2).skip(2_000).map(|pair| (pair[1][0] - pair[0][0]).abs()).fold(0.0, f32::max);
            assert!(player.at < f64::from(SUITE.bar) && jump < 0.02, "{jump} at {rate}");
        }
    }

    #[test]
    fn the_players_own_music_is_never_thrown_out() {
        let silent = |theme| {
            let tape = || Tape { samples: vec![[0; 2]; 64], every: 1, level: 1.0 };
            let (layers, stings) = ((0..LAYERS).map(|_| tape()).collect(), Sting::ALL.map(|_| tape()).into());
            Arc::new(Suite { theme, is_song: false, bar: 64, beats: 4, round: 32, layers, stings })
        };
        let mut player = Player::new(RATE);
        for &theme in Theme::ALL {
            player.shelve(silent(theme));
            player.shelve(silent(theme));
            assert!(player.has(theme) && player.has(Theme::default()), "{theme:?}");
        }
        assert!(player.has(Theme::Penitent) && !player.has(Theme::Marrow));
    }

    fn is_whole(suite: &Suite) {
        let theme = suite.theme;
        assert!(suite.bytes() < 50_000_000, "{theme:?}: {}", suite.bytes());
        for (tape, layer) in suite.layers.iter().zip(Layer::ALL) {
            let bars = tape.samples.len() as f64 * f64::from(tape.every) / f64::from(suite.bar);
            // All of them begin anew together.
            assert!(bars >= 4.0 && f64::from(suite.round) % bars == 0.0, "{theme:?} {layer:?}: {bars}");
            let most = tape.samples.iter().flatten().map(|sample| f32::from(*sample).abs()).fold(0.0, f32::max) * tape.level;
            assert!((0.02..0.6).contains(&most), "{theme:?} {layer:?}: {most}");
        }
    }

    #[test]
    fn the_theme_is_whole_and_even() {
        is_whole(&SUITE);
    }

    /// Takes about ten seconds of a core for each.
    #[test]
    #[ignore = "slow, and only a new score can change it"]
    fn all_themes_are_whole_and_even() {
        Theme::ALL.iter().for_each(|theme| is_whole(&Suite::new(*theme)));
    }
}
