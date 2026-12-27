//! Plays a suite: its layers run in step all the time, and are only turned up and down. What comes in does so on
//! the first beat of a bar.

use super::score::Theme;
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
    /// It is over, and whether it was won.
    pub ended: Option<bool>,
    /// How far behind a menu it is, from 0 to 1.
    pub behind: f32,
}

/// How often it looks at what it is meant to be, in samples.
const EVERY: u32 = 32;
const LAYERS: usize = Layer::ALL.len();
/// As many bars as the longest layer has.
const ROUND: u64 = 32;
/// From this heat on it is a fight.
const FIGHT: f32 = 1.5;
/// A fight that begins after so many seconds of none starts the theme from its first bar.
const FRESH: f32 = 14.0;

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
    sting: Option<(Sting, f64)>,
    dull: [Soft; 2],
    open: f32,
    slow: f32,
    behind: f32,
    loud: f32,
}

#[derive(Copy, Clone, Debug, PartialEq)]
struct Jump {
    sting: Option<Sting>,
    /// Whether the beat it waits for has come.
    due: bool,
}

/// Which layers belong to a heat.
fn layers(heat: f32) -> [f32; LAYERS] {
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
            sting: None,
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
        let mut struck = [0.0; 2];
        if let Some((sting, at)) = &mut self.sting {
            let tape = suite.sting(*sting);
            struck = read(tape, *at, false);
            *at += f64::from(BANK_RATE / self.rate);
            if *at >= tape.samples.len() as f64 {
                self.sting = None;
            }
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
        let loud = room * (1.0 - 0.45 * self.behind);
        self.loud += (loud - self.loud) * if loud < self.loud { fade(0.02, 1.0 / every) } else { fade(0.35, 1.0 / every) };
        self.rests = (self.rests - every).max(0.0);

        let fights = level.heat >= FIGHT && level.ended.is_none();
        if level.ended != self.ended {
            self.ended = level.ended;
            if let Some(won) = level.ended {
                self.jump = Some(Jump { sting: Some(if won { Sting::Won } else { Sting::Lost }), due: false });
            }
        } else if fights && !self.fights && self.calm > FRESH {
            self.jump = Some(Jump { sting: Some(Sting::Contact), due: false });
        } else if level.theme != suite.theme && self.jump.is_none() && self.has(level.theme) {
            self.jump = Some(Jump { sting: (level.heat > 0.8).then_some(Sting::Contact), due: false });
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
        if self.at >= (ROUND * u64::from(suite.bar)) as f64 {
            self.at -= (ROUND * u64::from(suite.bar)) as f64;
        }
        if let Some(jump) = self.jump.filter(|jump| jump.due && self.held <= 0.0) {
            self.jump = None;
            self.at = 0.0;
            self.beat = 0;
            self.sting = jump.sting.map(|sting| (sting, 0.0));
            if level.ended.is_some() {
                self.rests = 5.0;
            }
            if let Some(other) = self.shelf.iter().flatten().find(|other| other.theme == level.theme) {
                self.now = Some(other.clone());
            }
            self.asked = self.wanted(level);
            self.gains = self.asked;
            self.gains[Layer::Air as usize] = 0.0;
        }
        // What is asked for less of goes down slowly, and what comes in is there with the beat.
        for index in 0..LAYERS {
            let full = if index == Layer::Slow as usize { self.slow } else { self.asked[index] * (1.0 - 0.88 * self.slow) };
            let gap = full - self.gains[index];
            let seconds = if index == Layer::Slow as usize || self.slow > 0.01 {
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

    fn wanted(&self, level: &MusicLevel) -> [f32; LAYERS] {
        if self.rests > 0.0 { [0.0; LAYERS] } else { layers(if level.ended.is_some() { 0.0 } else { level.heat }) }
    }

    fn has(&self, theme: Theme) -> bool {
        self.shelf.iter().flatten().any(|suite| suite.theme == theme)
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
        assert_eq!(player.sting.map(|(sting, _)| sting), Some(Sting::Contact));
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
        assert_eq!(player.sting.map(|(sting, _)| sting), Some(Sting::Lost));
        assert_eq!(player.gain(Layer::Drums), 0.0);
        run(&mut player, &over, 0.0, 14.0);
        assert!(player.sting.is_none() && player.gain(Layer::Air) > 0.9 && player.gain(Layer::Drums) == 0.0);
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
            Arc::new(Suite { theme, bar: 64, beats: 4, layers, stings })
        };
        let mut player = Player::new(RATE);
        for &theme in Theme::ALL {
            player.shelve(silent(theme));
            player.shelve(silent(theme));
            assert!(player.has(theme) && player.has(Theme::default()), "{theme:?}");
        }
        assert!(player.has(Theme::Volans) && !player.has(Theme::Marrow));
    }

    fn is_whole(suite: &Suite) {
        let theme = suite.theme;
        assert!(suite.bytes() < 45_000_000, "{theme:?}: {}", suite.bytes());
        for (tape, layer) in suite.layers.iter().zip(Layer::ALL) {
            let bars = tape.samples.len() as f64 * f64::from(tape.every) / f64::from(suite.bar);
            assert!([8.0, 16.0, 32.0].contains(&bars), "{theme:?} {layer:?}: {bars}");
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
