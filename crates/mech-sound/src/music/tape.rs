//! Plays a score through and keeps it, one tape for each layer. All of them fit on top of each other, and each
//! goes round without a seam.

use super::band::{Drum, Voice};
use super::parts::{Hall, RATE, Sieve, Wide, halve, pitch};
use super::score::{Chord, Note, REST, Score, Theme};
use super::songs::chords;
use crate::dsp::Noise;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

/// What comes in and goes out with the fight.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    /// Nobody is near: a low note, a few soft ones.
    Air,
    /// Somebody is: short bows that don't stop.
    Pulse,
    /// Guitars and bass.
    Drive,
    Drums,
    /// The theme.
    Brass,
    /// Everything at once: choir, cymbals, the theme again from the top.
    Peak,
    /// While time stands still.
    Slow,
}

impl Layer {
    pub const ALL: [Self; 7] = [Self::Air, Self::Pulse, Self::Drive, Self::Drums, Self::Brass, Self::Peak, Self::Slow];

    /// How many bars until it starts over.
    fn bars(self, score: &Score) -> u32 {
        match self {
            Self::Slow => 8,
            Self::Pulse if let Some(song) = score.song => song.winds,
            _ if let Some(song) = score.song => song.bars,
            Self::Air | Self::Brass | Self::Peak => 32,
            Self::Pulse | Self::Drive | Self::Drums => 16,
        }
    }

    /// Has next to nothing over 12 kHz, so half as many samples do.
    fn is_dull(self, score: &Score) -> bool {
        match self {
            Self::Drums => false,
            Self::Pulse => score.song.is_none(),
            // A song has its cymbals with the drums.
            Self::Peak => score.song.is_some(),
            _ => true,
        }
    }

    /// How loud it is meant to be by itself, as ears weigh it, in dB.
    fn loud(self, score: &Score) -> f32 {
        if let Some(level) = score.song.and_then(|song| song.loud.get(self as usize)) {
            return *level;
        }
        match self {
            Self::Air => -27.0,
            Self::Pulse => -27.0,
            Self::Drive => -24.0,
            Self::Drums => -22.0,
            Self::Brass => -23.5,
            Self::Peak => -24.0,
            Self::Slow => -29.0,
        }
    }
}

/// What is heard once, on the beat.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sting {
    /// The first shot, or a rival's name.
    Contact,
    /// A goal is reached, and it goes on.
    Turn,
    /// Something as large as a hill comes down.
    Strike,
    /// Leads up to that. It ends where the blow is.
    Rise,
    /// The end of it, played out.
    Won,
    Lost,
}

impl Sting {
    pub const ALL: [Self; 6] = [Self::Contact, Self::Turn, Self::Strike, Self::Rise, Self::Won, Self::Lost];

    /// How many bars it is played for, and for how many more it rings.
    fn bars(self, bar: f32) -> (u32, u32) {
        match self {
            Self::Rise => ((8.5 / bar).round() as u32, 0),
            Self::Won => (6, 2),
            Self::Turn => (1, (2.0 / bar).ceil() as u32),
            Self::Contact | Self::Strike | Self::Lost => (1, (6.0 / bar).ceil() as u32),
        }
    }

    /// How loud, as [`Layer::loud`].
    fn loud(self) -> f32 {
        match self {
            Self::Contact | Self::Lost => -21.0,
            Self::Turn => -23.0,
            Self::Strike => -18.5,
            Self::Rise => -15.0,
            Self::Won => -15.5,
        }
    }
}

/// 16 bits a sample, left and right.
pub struct Tape {
    pub samples: Vec<[i16; 2]>,
    /// 1, or 2 for half the rate.
    pub every: u32,
    /// What its samples are turned up by.
    pub level: f32,
}

/// All of one theme.
pub struct Suite {
    pub theme: Theme,
    /// Whether it winds itself up and then opens, once for all of it.
    pub is_song: bool,
    /// Samples in a bar, and beats in one.
    pub bar: u32,
    pub beats: u32,
    /// How many bars until all of its layers start over together.
    pub round: u32,
    pub layers: Vec<Tape>,
    pub stings: Vec<Tape>,
}

impl Suite {
    /// Works all of it out. That takes a second or two, so not where anybody waits.
    pub fn new(theme: Theme) -> Self {
        let score = Score::of(theme);
        let bar = (score.steps as f32 * 15.0 / score.bpm * RATE / 2.0).round() as u32 * 2;
        let layer = |layer: Layer| {
            let mut page = Page::new(score, bar, layer.bars(score), None, layer as u32 + 1);
            let is_song = score.song.is_some();
            if let Some(song) = score.song {
                if layer == Layer::Pulse && !song.before.is_empty() {
                    page.chords_are(song.before);
                }
                (song.plays)(&mut page, layer);
            }
            match layer {
                _ if is_song => {}
                Layer::Air => page.air(),
                Layer::Pulse => page.pulse(),
                Layer::Drive => page.drive(),
                Layer::Drums => page.drums(),
                Layer::Brass => page.brass(),
                Layer::Peak => page.peak(),
                Layer::Slow => page.slow(),
            }
            let (hall, push, floor) = match layer {
                Layer::Air => ((4.2, 2_600.0), 0.0, 48.0),
                Layer::Pulse if is_song => ((1.8, 4_200.0), 0.5, 46.0),
                Layer::Brass if is_song => ((2.2, 4_600.0), 0.2, 90.0),
                Layer::Slow => ((4.2, 2_600.0), 0.0, 38.0),
                Layer::Pulse => ((1.7, 3_800.0), 0.0, 62.0),
                Layer::Drive => ((1.2, 3_000.0), 0.3, 48.0),
                Layer::Drums => ((2.0, 4_600.0), 0.9, 46.0),
                Layer::Brass => ((2.6, 3_400.0), 0.4, 50.0),
                Layer::Peak => ((2.6, 5_000.0), 0.4, 90.0),
            };
            page.finish(hall, (push, floor), layer.loud(score), layer.is_dull(score))
        };
        let sting = |sting: Sting| {
            let (mut bars, rings) = sting.bars(bar as f32 / RATE);
            let ends = score.song.and_then(|song| song.ends).filter(|_| sting == Sting::Won);
            bars = ends.map_or(bars, |(bars, _)| bars);
            let mut page = Page::new(score, bar, bars, Some(rings), 40 + sting as u32);
            match ends {
                Some((_, plays)) => plays(&mut page),
                None => page.sting(sting),
            }
            page.finish((3.4, 4_000.0), (0.5, 38.0), sting.loud(), false)
        };
        // Nobody waits for it, so half of the machine is left alone. The longest go first.
        let mut all: Vec<_> = Layer::ALL.map(Ok).into_iter().chain(Sting::ALL.map(Err)).collect();
        all.sort_by_key(|part| std::cmp::Reverse(part.map_or(8, |layer: Layer| layer.bars(score))));
        let threads = std::thread::available_parallelism().map_or(1, |count| count.get() / 2).clamp(1, 4);
        let next = AtomicUsize::new(0);
        let work = || {
            let take = || all.get(next.fetch_add(1, Ordering::Relaxed)).copied();
            std::iter::from_fn(take).map(|part| (part, part.map_or_else(sting, layer))).collect::<Vec<_>>()
        };
        let mut made: Vec<_> = std::thread::scope(|scope| {
            let others: Vec<_> = (1..threads).map(|_| scope.spawn(work)).collect();
            let own = work();
            others.into_iter().flat_map(|other| other.join().expect("it never fails")).chain(own).collect()
        });
        made.sort_by_key(|(part, _)| part.map_or_else(|sting| Layer::ALL.len() + sting as usize, |layer| layer as usize));
        let mut layers: Vec<_> = made.into_iter().map(|(_, tape)| tape).collect();
        let stings = layers.split_off(Layer::ALL.len());
        let beats = score.song.map_or(score.steps / 4, |song| song.beats);
        let round = score.song.map_or(32, |song| {
            (song.bars..)
                .step_by(song.bars as usize)
                .find(|bars| bars.is_multiple_of(song.winds))
                .expect("both go into their product")
        });
        Self { theme, is_song: score.song.is_some(), bar, beats, round, layers, stings }
    }

    pub fn layer(&self, layer: Layer) -> &Tape {
        &self.layers[layer as usize]
    }

    pub fn sting(&self, sting: Sting) -> &Tape {
        &self.stings[sting as usize]
    }

    /// How many bars it winds itself up for, and how many it has once it has opened.
    pub fn winds(&self) -> u32 {
        self.long(Layer::Pulse)
    }

    pub fn bars(&self) -> u32 {
        self.long(Layer::Brass)
    }

    fn long(&self, layer: Layer) -> u32 {
        let tape = self.layer(layer);
        (tape.samples.len() as u32 * tape.every).div_ceil(self.bar)
    }

    /// How much memory it takes.
    pub fn bytes(&self) -> usize {
        self.layers.iter().chain(&self.stings).map(|tape| tape.samples.len() * 4).sum()
    }
}

/// How a note is placed: how loud, how far to one side from -1 to 1, how wide, and how much of it goes to the
/// hall.
#[derive(Copy, Clone)]
pub struct Put {
    pub level: f32,
    pub pan: f32,
    pub wide: f32,
    pub far: f32,
}

pub const fn put(level: f32, pan: f32, wide: f32, far: f32) -> Put {
    Put { level, pan, wide, far }
}

impl Put {
    fn times(self, level: f32) -> Self {
        Self { level: self.level * level, ..self }
    }
}

/// One layer as it is being played.
pub struct Page<'a> {
    pub score: &'a Score,
    chords: Vec<Chord>,
    pub bars: u32,
    /// Samples a sixteenth.
    pub step: f32,
    /// Where it starts over. What still sounds past that goes back to the start, or on if it is heard once.
    loops: bool,
    /// Whether what was struck may ring on after the last bar.
    rings: bool,
    end: usize,
    near: Wide,
    far: Wide,
    noise: Noise,
    notes: BTreeMap<(Voice, i32, u32, u32), Wide>,
    hits: BTreeMap<(Drum, u32), Wide>,
    turn: u32,
    /// Who plays which note from when on and for how long, for whoever wants to read it back.
    #[cfg(test)]
    pub written: Vec<(String, f32, i32, f32, f32)>,
}

/// How long it goes on past the end for what still sounds, in seconds.
const TAIL: f32 = 6.0;

impl<'a> Page<'a> {
    /// `rings` is how many bars it goes on for after that, if it is heard once.
    pub fn new(score: &'a Score, bar: u32, bars: u32, rings: Option<u32>, seed: u32) -> Self {
        let end = ((bars + rings.unwrap_or(0)) * bar) as usize;
        let whole = end + if rings.is_none() { (TAIL * RATE) as usize } else { 0 };
        Self {
            score,
            chords: score.song.map_or_else(|| score.chords.to_vec(), |song| chords(song.chords)),
            bars,
            step: bar as f32 / score.steps as f32,
            loops: rings.is_none(),
            rings: rings != Some(0),
            end,
            near: Wide::new(whole),
            far: Wide::new(whole),
            noise: Noise::new(seed * 97),
            notes: BTreeMap::new(),
            hits: BTreeMap::new(),
            turn: seed,
            #[cfg(test)]
            written: Vec::new(),
        }
    }

    pub fn chord(&self, bar: u32) -> Chord {
        self.chords[bar as usize % self.chords.len()]
    }

    /// For what is played over other chords than the rest.
    pub fn chords_are(&mut self, line: &str) {
        self.chords = chords(line);
    }

    fn lay(near: &mut Wide, far: &mut Wide, clip: &Wide, at: usize, put: Put) {
        let (left, right) = ((1.0 - put.pan).min(1.0), (1.0 + put.pan).min(1.0));
        let (own, other) = (0.5 + 0.5 * put.wide, 0.5 - 0.5 * put.wide);
        // The middle of a wide sound is quieter than a narrow one's.
        let even = put.level / own.hypot(other);
        near.lay(clip, at, own * left * even, own * right * even);
        if other > 0.01 {
            let crossed = Wide { left: clip.right.clone(), right: clip.left.clone() };
            near.lay(&crossed, at, other * left * even, other * right * even);
        }
        if put.far > 0.0 {
            far.lay(clip, at, put.far * left * put.level, put.far * right * put.level);
        }
    }

    /// `at` and `long` are in sixteenths, from the start.
    pub fn note(&mut self, voice: Voice, at: f32, note: i32, long: f32, put: Put) {
        self.turn = self.turn.wrapping_add(1);
        #[cfg(test)]
        self.written.push((format!("{voice:?}"), at, note, long, put.level));
        let take = self.turn % if long > 6.0 { 1 } else { 3 };
        let key = (voice, note, (long * 8.0) as u32, take);
        let seconds = long * self.step / RATE;
        let clip = self.notes.entry(key).or_insert_with(|| {
            let seed = (note as u32).wrapping_mul(31) + take * 7 + voice as u32 * 1_009;
            let left = voice.play(note as f32, seconds, seed);
            let right = if voice.is_wide() { voice.play(note as f32, seconds, seed + 500) } else { left.clone() };
            Wide { left, right }
        });
        // Nobody is a machine.
        let late = self.noise.between(0.0, 0.006) * RATE;
        let put = put.times(self.noise.between(0.9, 1.05));
        Self::lay(&mut self.near, &mut self.far, clip, (at * self.step + late) as usize, put);
    }

    pub fn hit(&mut self, drum: Drum, at: f32, put: Put) {
        self.turn = self.turn.wrapping_add(1);
        let take = self.turn % 4;
        let clip = self.hits.entry((drum, take)).or_insert_with(|| {
            let left = drum.play(take * 3);
            // The same hit in both ears, and the other players' next to it.
            let right = drum.play(take * 3 + 1);
            Wide { left, right }
        });
        let late = self.noise.between(0.0, 0.0025) * RATE;
        let put = put.times(self.noise.between(0.92, 1.04));
        Self::lay(&mut self.near, &mut self.far, clip, (at * self.step + late) as usize, put);
    }

    /// Something that was made for this one place.
    pub fn lay_one(&mut self, clip: Vec<f32>, at: usize, put: Put) {
        let clip = Wide { left: clip.clone(), right: clip };
        Self::lay(&mut self.near, &mut self.far, &clip, at, Put { wide: 1.0, ..put });
    }

    /// A drum all the way through, from four bars of pattern.
    fn beat(&mut self, drum: Drum, bars: &[&str], put: Put) {
        for bar in 0..self.bars {
            self.bar_of(drum, bar, bars[bar as usize % bars.len()], put);
        }
    }

    pub fn bar_of(&mut self, drum: Drum, bar: u32, pattern: &str, put: Put) {
        for (step, hard) in strikes(pattern) {
            // A little to each side in turn, as people stand in a row.
            let side = if step % 2 == 0 { put.pan } else { -put.pan };
            self.hit(drum, (bar * self.score.steps) as f32 + step as f32, Put { pan: side, ..put }.times(hard));
        }
    }

    /// A melody from a bar on.
    pub fn sing(&mut self, voice: Voice, bar: u32, notes: &[Note], how: (i32, u32), put: Put) {
        self.sing_late(voice, bar, 0, notes, how, put);
    }

    fn sing_late(&mut self, voice: Voice, bar: u32, late: u32, notes: &[Note], (up, stretch): (i32, u32), put: Put) {
        let mut at = bar * self.score.steps + late;
        // In a high key it is sung an octave down.
        let up = if self.score.tonic > 41 { up - 12 } else { up };
        for (note, long) in notes {
            let long = long * stretch;
            if *note != REST && at < self.bars * self.score.steps {
                self.note(voice, at as f32, self.score.tonic + up + note, long as f32 * 0.94, put);
            }
            at += long;
        }
    }

    /// The chords as they come, those that stay held on, with the notes of each as close to the middle as they go.
    pub fn hold(&mut self, voice: Voice, bars: std::ops::Range<u32>, around: i32, put: Put) {
        let mut bar = bars.start;
        while bar < bars.end {
            let chord = self.chord(bar);
            let mut long = 1;
            while bar + long < bars.end && self.chord(bar + long) == chord {
                long += 1;
            }
            for index in 0..3 {
                let note = near(self.score.tonic + chord.tone(index), around);
                let at = (bar * self.score.steps) as f32;
                self.note(voice, at, note, (long * self.score.steps) as f32 * 0.97, put.times(0.6));
            }
            bar += long;
        }
    }

    fn air(&mut self) {
        let (steps, tonic) = (self.score.steps, self.score.tonic);
        for bar in (0..self.bars).step_by(8) {
            let at = (bar * steps) as f32;
            self.note(Voice::Drone, at, tonic - 12, (8 * steps) as f32 * 0.93, put(0.75, 0.0, 0.7, 0.2));
        }
        self.hold(Voice::Strings, 0..self.bars, tonic + 26, put(0.3, 0.0, 1.0, 0.5));
        self.hold(Voice::Low, 16..self.bars, tonic + 14, put(0.2, 0.0, 0.9, 0.7));
        // The theme, at half its pace and from far away.
        self.sing(Voice::Piano, 0, self.score.first, (24, 2), put(0.42, -0.15, 1.0, 0.8));
        self.sing(Voice::Horns, 16, self.score.first, (12, 2), put(0.26, 0.2, 0.6, 1.1));
        for bar in 0..self.bars {
            let chord = self.chord(bar);
            for (index, step) in [(4, 6), (5, 12)] {
                if (bar + index as u32).is_multiple_of(3) {
                    let at = (bar * steps + step) as f32;
                    self.note(Voice::Glass, at, tonic + 24 + chord.tone(index), 4.0, put(0.12, 0.45, 0.8, 0.9));
                }
            }
            if bar % 4 == 0 {
                self.hit(Drum::Quake, (bar * steps) as f32, put(0.35, 0.0, 0.3, 0.6));
            }
        }
    }

    fn pulse(&mut self) {
        let (steps, tonic) = (self.score.steps, self.score.tonic);
        for bar in 0..self.bars {
            let chord = self.chord(bar);
            let pattern = self.score.bows[bar as usize % 2];
            for (step, letter) in pattern.chars().enumerate() {
                let Some(index) = letter.to_digit(10) else { continue };
                let at = (bar * steps) as f32 + step as f32;
                let strong = if steps == 12 { step % 6 == 0 } else { [0, 3, 6].contains(&(step % 8)) };
                let accent = if strong { 1.0 } else { 0.55 };
                let note = tonic + 12 + chord.tone(index as usize);
                self.note(Voice::Spiccato, at, note, 1.0, put(0.8 * accent, -0.2, 0.7, 0.3));
                if step % 2 == 0 {
                    self.note(Voice::Spiccato, at, note - 12, 1.6, put(0.7 * accent, 0.25, 0.6, 0.25));
                }
                // A machine underneath that echoes to the other side.
                let quiet = put(0.17 * accent, 0.5, 0.4, 0.2);
                self.note(Voice::Pluck, at, note + 12, 1.0, quiet);
                self.note(Voice::Pluck, at + 3.0, note + 12, 1.0, Put { pan: -0.6, ..quiet.times(0.55) });
            }
            let first = (bar * steps) as f32;
            self.hit(Drum::Great, first, put(0.4, 0.0, 0.4, 0.5));
            self.hit(Drum::Great, first + (steps * 5 / 8) as f32, put(0.24, 0.0, 0.4, 0.5));
        }
    }

    fn drive(&mut self) {
        for bar in 0..self.bars {
            self.riff(bar, self.chord(bar).root, self.score.riff[bar as usize % 4], 1.0);
        }
    }

    /// One bar of the guitars and the bass over a root.
    pub fn riff(&mut self, bar: u32, root: i32, pattern: &str, level: f32) {
        let (steps, tonic) = (self.score.steps, self.score.tonic);
        // Kept low: a guitar has no room to go down under its lowest string.
        let root = if root > 7 { root - 12 } else { root };
        let pattern: Vec<_> = pattern.chars().collect();
        for (step, letter) in pattern.iter().enumerate() {
            let Some(up) = letter.to_digit(10) else { continue };
            let held = pattern[step + 1..].iter().take_while(|next| **next == '_').count();
            let rest = pattern[step + 1..].iter().take_while(|next| **next == '.').count();
            let at = (bar * steps) as f32 + step as f32;
            let note = tonic + self.score.climb(root, up as usize);
            let accent = level * if step % 8 == 0 { 1.0 } else { 0.86 };
            let (voice, long) = match held {
                0 => (self.score.drive.0, 1.0 + 0.5 * rest.min(1) as f32),
                held => (self.score.drive.1, 1.0 + held as f32),
            };
            self.note(voice, at, note, long, put(0.8 * accent, 0.0, 1.0, 0.07));
            self.note(Voice::Bass, at, note - if note > tonic - 2 { 12 } else { 0 }, long, put(0.9 * accent, 0.0, 1.0, 0.0));
        }
    }

    fn drums(&mut self) {
        let score = self.score;
        self.beat(Drum::Great, &score.great, put(0.8, 0.06, 0.5, 0.3));
        self.beat(Drum::Tall, &score.tall, put(0.62, 0.45, 0.6, 0.35));
        self.beat(Drum::Snare, &score.snare, put(1.15, 0.05, 0.6, 0.45));
        self.beat(score.metal, &score.iron, put(0.42, 0.4, 0.5, 0.5));
        let steady: String = (0..score.steps).map(|step| if step % 4 == 2 { 'X' } else { 'o' }).collect();
        self.beat(Drum::Shaker, &[&steady], put(0.4, 0.3, 0.8, 0.1));
        for bar in (0..self.bars).step_by(4) {
            let at = (bar * score.steps) as f32;
            self.hit(Drum::Quake, at, put(if bar % 8 == 0 { 0.6 } else { 0.3 }, 0.0, 0.4, 0.2));
            if bar % 8 == 0 {
                self.hit(Drum::Crash, at, put(0.7, 0.2, 0.9, 0.3));
                self.hit(Drum::Plate, at, put(0.55, -0.3, 0.8, 0.5));
            }
        }
    }

    fn brass(&mut self) {
        let (score, tonic) = (self.score, self.score.tonic);
        let tune = put(0.8, -0.12, 0.6, 0.45);
        // The theme over low brass, struck together, the theme with all behind it, and the answer.
        self.sing(score.tune, 0, score.first, (24, 1), tune);
        self.roots(0..8, put(0.42, 0.15, 0.7, 0.4));
        self.stabs(8..16, put(0.6, 0.0, 0.8, 0.5));
        self.hold(Voice::Low, 8..16, tonic + 14, put(0.34, 0.0, 0.9, 0.6));
        self.sing(score.tune, 16, score.first, (24, 1), tune);
        if let Some((late, voice)) = score.echo {
            let other = Put { pan: 0.45, ..tune.times(0.85) };
            for (bar, melody) in [(0, score.first), (16, score.first), (24, score.second)] {
                self.sing_late(voice, bar, late, melody, (24, 1), other);
            }
        }
        self.sing(Voice::Trombones, 16, score.first, (12, 1), put(0.5, 0.15, 0.7, 0.4));
        self.hold(Voice::Horns, 16..24, tonic + 19, put(0.26, 0.0, 0.9, 0.5));
        self.roots(16..24, put(0.4, 0.15, 0.7, 0.4));
        self.sing(score.tune, 24, score.second, (24, 1), tune);
        self.stabs(24..32, put(0.42, 0.1, 0.8, 0.5));
    }

    /// Low brass on the root of each chord.
    fn roots(&mut self, bars: std::ops::Range<u32>, put: Put) {
        let steps = self.score.steps as f32;
        for bar in bars {
            let note = near(self.score.tonic + self.chord(bar).root, self.score.tonic + 2);
            self.note(Voice::Trombones, bar as f32 * steps, note, steps * 0.9, put);
        }
    }

    fn stabs(&mut self, bars: std::ops::Range<u32>, put: Put) {
        for bar in bars {
            let chord = self.chord(bar);
            for (step, hard) in strikes(self.score.stabs[bar as usize % 2]) {
                let at = (bar * self.score.steps) as f32 + step as f32;
                for index in 0..3 {
                    let note = near(self.score.tonic + chord.tone(index), self.score.tonic + 19);
                    self.note(Voice::Stab, at, note, 1.6, put.times(0.7 * hard));
                }
                let low = near(self.score.tonic + chord.root, self.score.tonic + 2);
                self.note(Voice::Stab, at, low, 1.8, put.times(hard));
            }
        }
    }

    fn peak(&mut self) {
        let (score, tonic) = (self.score, self.score.tonic);
        let steps = score.steps;
        self.hold(score.body, 0..32, tonic + 31, put(0.62, 0.0, 1.0, 0.5));
        let answer = put(0.42, 0.12, 0.5, 0.35);
        self.sing(score.answer, 8, score.second, (24, 1), answer);
        self.sing(score.answer, 16, score.first, (36, 1), answer);
        self.sing(score.answer, 24, score.second, (36, 1), answer.times(0.9));
        self.descant(0..8);
        self.descant(16..24);
        for bar in 0..self.bars {
            let first = (bar * steps) as f32;
            let chord = self.chord(bar);
            // Runs up through the chord, faster than anything else.
            if bar % 8 >= 6 || bar % 4 == 3 {
                for step in 0..steps {
                    let note = tonic + 24 + chord.tone([0, 1, 2, 3, 4, 5, 6, 5][step as usize % 8]);
                    self.note(Voice::Spiccato, first + step as f32, note, 1.0, put(0.34, -0.3, 0.7, 0.4));
                }
            }
            for step in (0..steps).step_by(2) {
                let (drum, level) = if step % 4 == 2 { (Drum::OpenHat, 0.34) } else { (Drum::Hat, 0.5) };
                self.hit(drum, first + step as f32, put(level, 0.25, 0.6, 0.06));
            }
            // Feet under it all, twice as fast as the great drums.
            for step in 0..steps {
                if step % 4 != 1 && !(step % 8 == 4) {
                    self.hit(Drum::Great, first + step as f32, put(if step % 4 == 0 { 0.3 } else { 0.17 }, 0.0, 0.3, 0.04));
                }
            }
            if bar % 2 == 0 {
                self.hit(
                    Drum::Crash,
                    first,
                    put(if bar % 4 == 0 { 0.7 } else { 0.42 }, 0.35 - 0.7 * (bar % 4 / 2) as f32, 0.8, 0.3),
                );
            }
            if bar % 8 == 7 {
                self.hit(Drum::Swell, first, put(0.3, 0.0, 1.0, 0.3));
            }
        }
    }

    /// Takes everything down to so much of itself between two moments, in sixteenths. What the hall still has rings on.
    pub fn dim(&mut self, from: f32, to: f32, left: f32) {
        self.shape(from, to, |age, rest| {
            let edge = (age.min(rest) / 0.006).clamp(0.0, 1.0);
            1.0 + (left - 1.0) * edge
        });
    }

    /// As it is heard through a wall between two moments, in sixteenths: nothing over so many Hz gets through.
    pub fn muffle(&mut self, from: f32, to: f32, hz: f32, left: f32) {
        let (from, to) = ((from * self.step) as usize, ((to * self.step) as usize).min(self.near.len()));
        let at = pitch(hz, RATE);
        for side in [&mut self.near.left, &mut self.near.right, &mut self.far.left, &mut self.far.right] {
            let [mut wall, mut door] = [Sieve::default(); 2];
            for (index, sample) in side.iter_mut().enumerate().take(to).skip(from.saturating_sub(4_800)) {
                let through = left * door.run(wall.run(*sample, at, 1.4).low, at, 1.4).low;
                if index >= from {
                    let edge = ((index - from).min(to - index) as f32 / RATE / 0.02).min(1.0);
                    *sample += (through - *sample) * edge;
                }
            }
        }
    }

    /// Gives way to a foot on every so many sixteenths, and swells back up behind it.
    pub fn pump(&mut self, from: f32, to: f32, every: f32, left: f32) {
        let mut at = from;
        while at < to {
            let long = every * self.step / RATE;
            self.shape(at, at + every, |age, _| {
                let back = (age / long * 1.25).clamp(0.0, 1.0);
                left + (1.0 - left) * back * back * (3.0 - 2.0 * back)
            });
            at += every;
        }
    }

    /// `by` is given the seconds since the start and until the end.
    fn shape(&mut self, from: f32, to: f32, by: impl Fn(f32, f32) -> f32) {
        let (from, to) = ((from * self.step) as usize, (to * self.step) as usize);
        for index in from..to.min(self.near.len()) {
            let level = by((index - from) as f32 / RATE, (to - index) as f32 / RATE);
            for side in [&mut self.near.left, &mut self.near.right, &mut self.far.left, &mut self.far.right] {
                side[index] *= level;
            }
        }
    }

    /// High strings over the theme: whichever note of the chord is nearest to where they are.
    pub fn descant(&mut self, bars: std::ops::Range<u32>) {
        let steps = self.score.steps as f32;
        let mut at = self.score.tonic + 43;
        for bar in bars {
            let chord = self.chord(bar);
            let tones = (0..3).map(|index| near(self.score.tonic + chord.tone(index), at + 1));
            at = tones.min_by_key(|note| (note - at - 1).abs()).expect("three of them").min(self.score.tonic + 50);
            self.note(Voice::Tremolo, bar as f32 * steps, at, steps * 0.95, put(0.42, 0.0, 1.0, 0.4));
        }
    }

    pub fn slow(&mut self) {
        let (steps, tonic) = (self.score.steps, self.score.tonic);
        self.note(Voice::Drone, 0.0, tonic, (8 * steps) as f32 * 0.93, put(0.4, 0.0, 0.8, 0.3));
        for bar in 0..self.bars {
            let at = (bar * steps) as f32;
            self.hit(Drum::Heart, at, put(1.0, 0.0, 0.2, 0.15));
            self.hit(Drum::Heart, at + steps as f32 / 2.0, put(0.8, 0.0, 0.2, 0.15));
            let note = tonic + 48 + self.score.climb(0, [4, 1, 0, 2, 4, 5, 1, 0][bar as usize]);
            self.note(Voice::Glass, at + 2.0, note, 8.0, put(0.3, 0.3 - 0.6 * (bar % 2) as f32, 0.9, 0.9));
        }
        self.note(Voice::Tremolo, 0.0, tonic + 36, (8 * steps) as f32 * 0.95, put(0.1, 0.0, 1.0, 0.8));
    }

    fn sting(&mut self, sting: Sting) {
        let (tonic, steps) = (self.score.tonic, self.score.steps as f32);
        let chord = if self.score.song.is_some() { self.score.chords[0] } else { self.chord(0) };
        // Everybody together, for as long as that.
        let all = |page: &mut Self, at: f32, notes: [i32; 3], long: f32, level: f32| {
            for note in notes {
                page.note(Voice::Trombones, at, tonic + 12 + note, long, put(0.5 * level, 0.1, 0.8, 0.6));
                page.note(Voice::Horns, at, tonic + 24 + note, long, put(0.42 * level, -0.1, 0.8, 0.6));
                page.note(Voice::Choir, at, tonic + 24 + note, long * 1.1, put(0.3 * level, 0.0, 1.0, 0.7));
            }
            let root = near(tonic + notes[0], tonic + 1);
            page.note(Voice::Trombones, at, root, long, put(0.8 * level, 0.0, 0.8, 0.5));
            page.note(Voice::Power, at, root, long * 1.3, put(0.5 * level, 0.0, 1.0, 0.2));
        };
        if !matches!(sting, Sting::Rise) {
            self.hit(Drum::Great, 0.0, put(1.0, 0.0, 0.5, 0.5));
        }
        if !matches!(sting, Sting::Rise | Sting::Turn) {
            self.hit(Drum::Quake, 0.0, put(1.0, 0.0, 0.3, 0.3));
        }
        match sting {
            Sting::Contact => {
                // The root and the half tone over it, in each other's way.
                self.note(Voice::Trombones, 0.0, tonic, steps * 1.1, put(1.0, 0.0, 0.8, 0.6));
                self.note(Voice::Trombones, 0.0, tonic + 12, steps * 1.1, put(0.7, 0.15, 0.8, 0.6));
                self.note(Voice::Trombones, 0.0, tonic + 13, steps * 0.9, put(0.35, -0.2, 0.8, 0.7));
                self.hit(Drum::Plate, 0.0, put(0.7, 0.0, 0.9, 0.7));
                self.hit(Drum::Crash, 0.0, put(0.4, 0.0, 0.9, 0.4));
            }
            Sting::Turn => {
                // Short, because the theme begins with it.
                self.hit(Drum::Crash, 0.0, put(0.6, 0.2, 0.9, 0.4));
                self.hit(Drum::Anvil, 0.0, put(0.4, -0.3, 0.8, 0.7));
                for (index, note) in [0, 7, 12].into_iter().enumerate() {
                    self.note(Voice::Stab, 0.0, tonic + note, 3.0, put(0.8 - 0.2 * index as f32, 0.0, 0.9, 0.7));
                }
                for (step, hard) in [(2.0, 0.5), (3.0, 0.7), (4.0, 1.0)] {
                    self.hit(Drum::Tall, step, put(0.6 * hard, 0.4, 0.7, 0.5));
                }
            }
            Sting::Strike => self.strike(),
            Sting::Rise => self.rise(),
            Sting::Won => self.finale(all),
            Sting::Lost => {
                all(self, 0.0, [0, chord.third, chord.fifth], steps * 1.2, 0.8);
                for (index, step) in [8.0, 16.0, 24.0].into_iter().enumerate() {
                    self.note(Voice::Piano, step, tonic + 12 + [12, 7, 1][index], steps, put(0.5, 0.0, 1.0, 0.9));
                }
                self.note(Voice::Low, 24.0, tonic + 12, steps * 1.4, put(0.4, 0.0, 0.9, 0.9));
            }
        }
    }

    /// Nothing but the key's own note and its fifth, in every octave there is, and all that can be struck.
    fn strike(&mut self) {
        // A song opens on another chord than its own.
        let root = self.chord(0).root;
        let tonic = self.score.tonic + if root > 5 { root - 12 } else { root };
        let long = self.score.steps as f32 * 1.7;
        for (note, level) in [(-12, 1.0), (0, 1.0), (7, 0.6), (12, 0.6)] {
            self.note(Voice::Trombones, 0.0, tonic + note, long, put(level, 0.0, 0.9, 0.7));
        }
        for (note, level) in [(12, 0.5), (19, 0.4), (24, 0.35)] {
            self.note(Voice::Low, 0.0, tonic + note, long * 1.3, put(level, 0.0, 1.0, 0.9));
        }
        self.note(Voice::Power, 0.0, tonic, long, put(0.6, 0.0, 1.0, 0.2));
        for (drum, level, pan) in
            [(Drum::Plate, 0.8, -0.2), (Drum::Crash, 0.6, 0.3), (Drum::Anvil, 0.4, 0.0), (Drum::Tall, 0.8, 0.4)]
        {
            self.hit(drum, 0.0, put(level, pan, 0.9, 0.7));
        }
        // And once more from the other side of the valley.
        self.hit(Drum::Great, 6.0, put(0.35, 0.4, 0.8, 1.2));
        self.hit(Drum::Great, 11.0, put(0.18, -0.4, 0.8, 1.2));
    }

    /// Higher, louder and faster, with nothing at the end of it.
    fn rise(&mut self) {
        let (tonic, steps) = (self.score.tonic, (self.bars * self.score.steps) as f32);
        // The fifth lies under it all and wants to go home.
        let half = self.score.steps as f32 / 2.0;
        let parts = self.bars * 2;
        for part in 0..parts {
            let at = part as f32 * half;
            let share = (part + 1) as f32 / parts as f32;
            let loud = share.powf(1.6);
            let up = (12.0 * share).round() as i32;
            // Two half tones apart, which nobody can stand for long.
            for (note, side) in [(up, -0.5), (up + 1, 0.5)] {
                self.note(Voice::Tremolo, at, tonic + 31 + note, half * 1.02, put(0.4 * loud, side, 0.8, 0.5));
            }
            self.note(Voice::Trombones, at, tonic - 5, half * 1.04, put(0.7 * loud, 0.0, 0.8, 0.4));
            if share > 0.45 {
                self.note(Voice::Choir, at, tonic + 19 + up / 2, half * 1.04, put(0.5 * loud, 0.0, 1.0, 0.7));
                self.note(Voice::Horns, at, tonic + 7 + up / 2, half * 1.04, put(0.5 * loud, 0.1, 0.8, 0.6));
            }
        }
        // Each beat a little sooner than the last.
        let (mut at, mut gap) = (0.0, 8.0_f32);
        while at < steps - 0.5 {
            let share = at / steps;
            self.hit(Drum::Great, at, put(0.15 + 0.75 * share * share, 0.0, 0.5, 0.4));
            if share > 0.5 {
                self.hit(Drum::Tall, at + gap / 2.0, put(0.7 * share * share, 0.4, 0.7, 0.4));
            }
            gap = (8.0 * (1.0 - share).powf(0.8)).max(1.0);
            at += gap;
        }
        let whole = self.score.steps as f32;
        self.hit(Drum::Swell, steps - 2.0 * whole, put(0.25, 0.0, 1.0, 0.3));
        self.hit(Drum::Swell, steps - whole, put(0.7, 0.0, 1.0, 0.3));
    }

    /// Two steps up to the same key in major, which it never was before, and the start of the theme over that.
    fn finale(&mut self, all: impl Fn(&mut Self, f32, [i32; 3], f32, f32)) {
        let (tonic, bar) = (self.score.tonic, self.score.steps as f32);
        let up = if tonic > 41 { 12 } else { 24 };
        all(self, 0.0, [8, 12, 15], bar * 0.97, 0.9);
        all(self, bar, [10, 14, 17], bar * 0.97, 0.95);
        all(self, 2.0 * bar, [0, 4, 7], bar * 1.9, 1.0);
        all(self, 4.0 * bar, [0, 4, 7], bar * 2.4, 1.05);
        let eighth = bar / 8.0;
        let melody =
            [(0.0, 12, 3.0), (3.0, 15, 5.0), (8.0, 14, 3.0), (11.0, 17, 5.0), (16.0, 19, 6.0), (22.0, 16, 2.0), (24.0, 19, 4.0)];
        for (at, note, long) in melody.into_iter().chain([(28.0, 21, 2.0), (30.0, 23, 2.0), (32.0, 24, 12.0)]) {
            let (at, long) = (at * eighth, long * eighth * 0.96);
            self.note(Voice::Horns, at, tonic + up - 12 + note, long, put(0.9, -0.15, 0.7, 0.6));
            self.note(Voice::Strings, at, tonic + up + note, long, put(0.5, 0.2, 1.0, 0.7));
        }
        for at in 0..3 {
            let at = at as f32 * bar;
            self.hit(Drum::Great, at, put(0.9, 0.0, 0.5, 0.5));
            self.hit(Drum::Crash, at, put(0.45, 0.2, 0.9, 0.4));
            for (step, hard) in [(0.75, 0.5), (0.875, 0.8)] {
                self.hit(Drum::Tall, at + step * bar, put(0.6 * hard, 0.4, 0.7, 0.5));
            }
        }
        // A roll into the last of it.
        for step in 0..16 {
            let share = step as f32 / 16.0;
            self.hit(Drum::Great, (3.0 + share) * bar, put(0.1 + 0.5 * share * share, 0.0, 0.5, 0.4));
        }
        self.hit(Drum::Swell, 3.0 * bar, put(0.5, 0.0, 1.0, 0.3));
        self.hit(Drum::Quake, 4.0 * bar, put(1.0, 0.0, 0.3, 0.3));
        self.hit(Drum::Great, 4.0 * bar, put(1.0, 0.0, 0.5, 0.6));
        self.hit(Drum::Plate, 4.0 * bar, put(0.6, 0.0, 0.9, 0.7));
        self.hit(Drum::Crash, 4.0 * bar, put(0.7, 0.0, 0.9, 0.5));
    }

    /// Puts it in its hall, evens it out and keeps it.
    fn finish(mut self, (seconds, bright): (f32, f32), (push, floor): (f32, f32), loud: f32, dull: bool) -> Tape {
        let mut hall = Hall::new(seconds, bright);
        for index in 0..self.near.len() {
            let back = hall.run([self.far.left[index], self.far.right[index]]);
            self.near.left[index] += back[0];
            self.near.right[index] += back[1];
        }
        let mut sides = [self.near.left, self.near.right];
        for side in &mut sides {
            if self.loops {
                let (once, past) = side.split_at_mut(self.end);
                once.iter_mut().zip(past).for_each(|(sample, past)| *sample += *past);
            } else {
                // What leads up to something breaks off right before it, and everybody holds their breath.
                let end = if self.rings { side.len() } else { side.len() - (0.16 * RATE) as usize };
                super::parts::close(&mut side[..end], if self.rings { 1.0 } else { 0.1 });
                side[end..].fill(0.0);
            }
            side.truncate(self.end);
            // The guns need the floor to themselves. Twice round, so that the filter has no start to be heard.
            let (mut low, at) = (Sieve::default(), pitch(floor, RATE));
            for sample in side.iter().skip(self.end.saturating_sub(9_600)) {
                low.run(*sample * f32::from(u8::from(self.loops)), at, 1.2);
            }
            side.iter_mut().for_each(|sample| *sample = low.run(*sample, at, 1.2).high);
            // Gives way a little where everything comes together.
            if push > 0.0 {
                let size = (side.iter().map(|sample| sample * sample).sum::<f32>() / side.len() as f32).sqrt().max(1e-6);
                let by = push / (size * 4.0);
                side.iter_mut().for_each(|sample| *sample = (*sample * by).tanh() / by);
            }
        }
        let level = 10_f32.powf((loud - weigh(&sides)) / 20.0);
        let sides = if dull { sides.map(|side| halve(&side, self.loops)) } else { sides };
        let most = sides.iter().flatten().fold(1e-6_f32, |most, sample| most.max(sample.abs()));
        let whole = 32_000.0 / most;
        let samples = sides[0].iter().zip(&sides[1]).map(|(left, right)| [(left * whole) as i16, (right * whole) as i16]);
        Tape { samples: samples.collect(), every: if dull { 2 } else { 1 }, level: level / whole }
    }
}

/// Where a pattern has something, and how hard.
pub fn strikes(pattern: &str) -> impl Iterator<Item = (usize, f32)> {
    pattern.chars().enumerate().filter_map(|(step, letter)| match letter {
        'X' => Some((step, 1.0)),
        'x' => Some((step, 0.62)),
        'o' => Some((step, 0.3)),
        _ => None,
    })
}

/// The same note in the octave that is closest to `around`.
pub fn near(note: i32, around: i32) -> i32 {
    around - 6 + (note - around + 6).rem_euclid(12)
}

/// How loud it is to an ear, in dB: hardly anything down low, a little more up high. Quiet parts don't count, and great blows do.
fn weigh(sides: &[Vec<f32>; 2]) -> f32 {
    let mut parts = Vec::new();
    for side in sides {
        let (mut low, mut high) = (Sieve::default(), Sieve::default());
        let (low_at, high_at) = (pitch(70.0, RATE), pitch(1_700.0, RATE));
        let weighed: Vec<_> = side
            .iter()
            .map(|sample| {
                let kept = low.run(*sample, low_at, 1.4).high;
                let kept_high = high.run(kept, high_at, 1.4).high;
                kept + 0.58 * kept_high
            })
            .collect();
        let long = (0.4 * RATE) as usize;
        parts.push(
            weighed
                .chunks(long)
                .map(|part| part.iter().map(|sample| sample * sample).sum::<f32>() / long as f32)
                .collect::<Vec<_>>(),
        );
    }
    let both: Vec<_> = parts[0].iter().zip(&parts[1]).map(|(left, right)| left + right).collect();
    let mean = both.iter().sum::<f32>() / both.len() as f32;
    let loud: Vec<_> = both.iter().filter(|part| **part > mean * 0.1).collect();
    let usual = loud.iter().copied().sum::<f32>() / loud.len() as f32;
    // One great blow in a long silence would be turned up until it hurts.
    let most = both.iter().fold(0.0_f32, |most, part| most.max(*part));
    10.0 * usual.max(most * 0.3).max(1e-12).log10() - 0.7
}
