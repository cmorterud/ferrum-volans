//! What a mixer is told and what it plays, as plain words of 32 bits, for one that runs where it shares no memory with the
//! game. That is how it is in a browser: there the mixer has a thread of its own, and so has whoever works out the sounds.

use crate::music::{MusicLevel, Suite, Tape, Theme};
use crate::{Bank, EngineLevel, Levels, Play, RayLevel, ShipLevel, Sound};

/// Something small that is told often.
pub trait Words: Sized {
    fn put(&self, words: &mut Vec<f32>);
    fn take(words: &mut impl Iterator<Item = f32>) -> Option<Self>;

    fn words(&self) -> Vec<f32> {
        let mut words = Vec::new();
        self.put(&mut words);
        words
    }

    fn read(words: &[f32]) -> Option<Self> {
        Self::take(&mut words.iter().copied())
    }
}

impl Words for f32 {
    fn put(&self, words: &mut Vec<f32>) {
        words.push(*self);
    }
    fn take(words: &mut impl Iterator<Item = f32>) -> Option<Self> {
        words.next()
    }
}

impl Words for bool {
    fn put(&self, words: &mut Vec<f32>) {
        words.push(f32::from(u8::from(*self)));
    }
    fn take(words: &mut impl Iterator<Item = f32>) -> Option<Self> {
        Some(words.next()? != 0.0)
    }
}

/// Only for small ones.
impl Words for u32 {
    fn put(&self, words: &mut Vec<f32>) {
        words.push(*self as f32);
    }
    fn take(words: &mut impl Iterator<Item = f32>) -> Option<Self> {
        Some(words.next()? as u32)
    }
}

impl Words for Sound {
    fn put(&self, words: &mut Vec<f32>) {
        (*self as u32).put(words);
    }
    fn take(words: &mut impl Iterator<Item = f32>) -> Option<Self> {
        Self::ALL.get(u32::take(words)? as usize).copied()
    }
}

impl Words for Theme {
    fn put(&self, words: &mut Vec<f32>) {
        (*self as u32).put(words);
    }
    fn take(words: &mut impl Iterator<Item = f32>) -> Option<Self> {
        Self::numbered(u32::take(words)?)
    }
}

impl<T: Words> Words for Option<T> {
    fn put(&self, words: &mut Vec<f32>) {
        self.is_some().put(words);
        self.iter().for_each(|one| one.put(words));
    }
    fn take(words: &mut impl Iterator<Item = f32>) -> Option<Self> {
        if bool::take(words)? { T::take(words).map(Some) } else { Some(None) }
    }
}

impl<A: Words, B: Words> Words for (A, B) {
    fn put(&self, words: &mut Vec<f32>) {
        self.0.put(words);
        self.1.put(words);
    }
    fn take(words: &mut impl Iterator<Item = f32>) -> Option<Self> {
        Some((A::take(words)?, B::take(words)?))
    }
}

impl<T: Words, const N: usize> Words for [T; N] {
    fn put(&self, words: &mut Vec<f32>) {
        self.iter().for_each(|one| one.put(words));
    }
    fn take(words: &mut impl Iterator<Item = f32>) -> Option<Self> {
        let all: Option<Vec<T>> = (0..N).map(|_| T::take(words)).collect();
        all?.try_into().ok()
    }
}

/// All fields one after the other. A new one that isn't named here doesn't compile.
macro_rules! words {
    ($($name:ident { $($field:ident)* })*) => { $(
        impl Words for $name {
            fn put(&self, words: &mut Vec<f32>) {
                let Self { $($field),* } = self;
                $($field.put(words);)*
            }
            fn take(words: &mut impl Iterator<Item = f32>) -> Option<Self> {
                Some(Self { $($field: Words::take(words)?),* })
            }
        }
    )* };
}

words! {
    Play { sound at level pitch }
    EngineLevel { idle burn lift charge after air }
    ShipLevel { drive track }
    RayLevel { charge burn }
    MusicLevel { theme heat ended strikes turns behind }
    Levels {
        volume engine_volume cue_volume running engines swarm ship rays ray_at roar slow airless music music_volume
    }
}

/// A bank or a suite on its way: what it is made of, and then nothing but samples.
pub struct Parcel {
    pub head: Vec<u32>,
    pub body: Vec<u32>,
}

const BANK: u32 = 0;
const SUITE: u32 = 1;

impl Parcel {
    pub fn bank(bank: &Bank) -> Self {
        let mut head = vec![BANK];
        let mut body = Vec::new();
        for &sound in Sound::ALL {
            let clips = bank.versions(sound);
            head.push(clips.len() as u32);
            head.extend(clips.iter().map(|clip| clip.len() as u32));
            body.extend(clips.iter().flatten().map(|sample| sample.to_bits()));
        }
        Self { head, body }
    }

    pub fn suite(suite: &Suite) -> Self {
        let Suite { theme, is_song, bar, beats, round, layers, stings } = suite;
        let mut head = vec![SUITE, *theme as u32, u32::from(*is_song), *bar, *beats, *round, layers.len() as u32];
        let mut body = Vec::with_capacity(suite.bytes() / 4);
        for Tape { samples, every, level } in layers.iter().chain(stings) {
            head.extend([samples.len() as u32, *every, level.to_bits()]);
            body.extend(samples.iter().map(|[left, right]| u32::from(*left as u16) | u32::from(*right as u16) << 16));
        }
        Self { head, body }
    }
}

/// What comes out of a parcel.
pub enum Goods {
    Bank(Bank),
    Suite(Suite),
}

/// Unpacks one bit by bit, for a thread that has no time for all of it at once.
pub struct Unpacking {
    head: Vec<u32>,
    /// How long each piece is.
    long: Vec<usize>,
    clips: Vec<Vec<f32>>,
    tapes: Vec<Vec<[i16; 2]>>,
}

impl Unpacking {
    /// Nothing if this isn't the head of a parcel.
    pub fn new(head: &[u32]) -> Option<Self> {
        let long = match *head.first()? {
            BANK => {
                let (mut long, mut rest) = (Vec::new(), &head[1..]);
                for _ in Sound::ALL {
                    let (count, more) = rest.split_first()?;
                    let (these, more) = more.split_at_checked(*count as usize)?;
                    long.extend(these.iter().map(|long| *long as usize));
                    rest = more;
                }
                long
            }
            SUITE => head.get(7..)?.chunks_exact(3).map(|tape| tape[0] as usize).collect(),
            _ => return None,
        };
        Some(Self { head: head.to_vec(), long, clips: Vec::new(), tapes: Vec::new() })
    }

    /// How many words are still to come.
    pub fn left(&self) -> usize {
        let have: usize = self.clips.iter().map(Vec::len).chain(self.tapes.iter().map(Vec::len)).sum();
        self.long.iter().sum::<usize>() - have
    }

    /// The next words of the body.
    pub fn add(&mut self, words: &[u32]) {
        if self.head[0] == BANK {
            lay(&mut self.clips, &self.long, words, f32::from_bits);
        } else {
            lay(&mut self.tapes, &self.long, words, |word| [word as u16 as i16, (word >> 16) as u16 as i16]);
        }
    }

    /// All of it, once nothing is left to come.
    pub fn open(self) -> Option<Goods> {
        if self.left() > 0 {
            return None;
        }
        if self.head[0] == BANK {
            let mut clips = self.clips.into_iter();
            let mut head = self.head[1..].iter();
            let all = Sound::ALL.iter().map(|_| {
                let count = *head.next()? as usize;
                head.by_ref().take(count).for_each(drop);
                Some(clips.by_ref().take(count).collect())
            });
            return Some(Goods::Bank(Bank::of(all.collect::<Option<_>>()?)));
        }
        let [_, theme, is_song, bar, beats, round, layers, tapes @ ..] = self.head.as_slice() else { return None };
        let tapes = tapes.chunks_exact(3).zip(self.tapes);
        let mut layers_then_stings: Vec<Tape> =
            tapes.map(|(tape, samples)| Tape { samples, every: tape[1], level: f32::from_bits(tape[2]) }).collect();
        let stings = layers_then_stings.split_off((*layers as usize).min(layers_then_stings.len()));
        Some(Goods::Suite(Suite {
            theme: Theme::numbered(*theme)?,
            is_song: *is_song != 0,
            bar: *bar,
            beats: *beats,
            round: *round,
            layers: layers_then_stings,
            stings,
        }))
    }
}

/// Goes on where the last piece ends. Each gets all its room at once, so that nothing is moved later.
fn lay<T>(pieces: &mut Vec<Vec<T>>, long: &[usize], mut words: &[u32], read: impl Fn(u32) -> T) {
    loop {
        let full = pieces.last().is_none_or(|piece| piece.len() == long[pieces.len() - 1]);
        if full {
            let Some(next) = long.get(pieces.len()) else { return };
            pieces.push(Vec::with_capacity(*next));
            continue;
        }
        if words.is_empty() {
            return;
        }
        let room = long[pieces.len() - 1];
        let piece = pieces.last_mut().expect("one was just made if there was none");
        let (these, more) = words.split_at((room - piece.len()).min(words.len()));
        piece.extend(these.iter().map(|word| read(*word)));
        words = more;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_told_arrives() {
        let play = Play::at(Sound::Launch, [1.0, -2.5, 300.0]).level(0.5).pitch(1.25);
        assert_eq!(Play::read(&play.words()), Some(play));
        assert_eq!(Play::read(&play.words()[..4]), None);
        let theme = *Theme::ALL.last().unwrap();
        let levels = Levels {
            engines: [(EngineLevel { burn: 0.25, ..EngineLevel::default() }, Some([4.0, 5.0, 6.0])); 4],
            music: MusicLevel { theme, ended: Some(false), strikes: Some(3.5), turns: 7, ..MusicLevel::default() },
            running: false,
            airless: 0.75,
            ..Levels::default()
        };
        assert_eq!(Levels::read(&levels.words()), Some(levels));
    }

    /// In pieces that fit nothing.
    fn sent(parcel: &Parcel) -> Goods {
        let mut unpacking = Unpacking::new(&parcel.head).unwrap();
        for words in parcel.body.chunks(12_345) {
            assert!(unpacking.left() > 0);
            unpacking.add(words);
        }
        unpacking.open().unwrap()
    }

    #[test]
    fn a_bank_arrives() {
        let bank = Bank::of(
            Sound::ALL
                .iter()
                .enumerate()
                .map(|(at, _)| (0..at % 3).map(|more| vec![at as f32 + 0.5; at * 100 + more]).collect())
                .collect(),
        );
        let Goods::Bank(there) = sent(&Parcel::bank(&bank)) else { panic!("it isn't a bank") };
        assert!(Sound::ALL.iter().all(|&sound| there.versions(sound) == bank.versions(sound)));
    }

    #[test]
    fn a_suite_arrives() {
        let tape = |long: usize| Tape {
            samples: (0..long).map(|at| [at as i16, !at as i16]).collect(),
            every: 1 + long as u32 % 2,
            level: 0.1 * long as f32,
        };
        let theme = Theme::ALL[2];
        let suite = Suite {
            theme,
            is_song: true,
            bar: 90_000,
            beats: 4,
            round: 32,
            layers: (0..7).map(|at| tape(20_000 * at)).collect(),
            stings: (0..6).map(|at| tape(777 + at)).collect(),
        };
        let Goods::Suite(there) = sent(&Parcel::suite(&suite)) else { panic!("it isn't music") };
        assert_eq!((there.theme, there.is_song, there.bar, there.beats, there.round), (theme, true, 90_000, 4, 32));
        for (there, here) in there.layers.iter().chain(&there.stings).zip(suite.layers.iter().chain(&suite.stings)) {
            assert_eq!((there.every, there.level), (here.every, here.level));
            assert!(there.samples == here.samples);
        }
    }
}
