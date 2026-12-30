//! Songs: whole pieces, each with a band and a shape of its own, for the fights that have earned one.
//!
//! A song winds itself up for as long as that takes, and then opens. Its lines are written as words, one for each note:
//! half tones over the key's own note, how many sixteenths, and for a singer what the mouth does. `_` is a breath, and
//! `|` stands between bars and does nothing but help whoever reads it.

mod anneke;
mod cinder;
mod daybreak;
mod hush;
mod marrow;
mod marshal;
mod merrin;
mod odile;
mod patience;
mod penitent;
mod verdict;
mod vigil;
mod volans;

pub use anneke::ANNEKE;
pub use cinder::CINDER;
pub use daybreak::DAYBREAK;
pub use hush::HUSH;
pub use marrow::MARROW;
pub use marshal::MARSHAL;
pub use merrin::MERRIN;
pub use odile::ODILE;
pub use patience::PATIENCE;
pub use penitent::PENITENT;
pub use verdict::VERDICT;
pub use vigil::VIGIL;
pub use volans::VOLANS;

use super::band::{Drum, Voice};
use super::parts::RATE;
use super::score::{Chord, major, minor};
use super::singer::{Singer, Syllable, Vowel, sing};
use super::solo::Solo;
use super::tape::{Layer, Page, Put};
use std::ops::Range;

/// How many bars, and what is played in them.
pub type Ends = (u32, fn(&mut Page));

/// What a song is made of, next to its key and its pace.
pub struct Song {
    /// How long it goes on once it has opened, and how long it winds itself up, in bars.
    pub bars: u32,
    pub winds: u32,
    /// Beats in a bar.
    pub beats: u32,
    /// One for each bar: how many half tones over the key's own note, with `m` for minor, `o` for one that is too narrow
    /// and `s` for one that has yet to make up its mind.
    pub chords: &'static str,
    /// The same for as long as it winds itself up. Those of the song, if there are none.
    pub before: &'static str,
    /// How loud each layer is by itself, in dB, from [`Layer::Air`] to [`Layer::Peak`].
    pub loud: [f32; 6],
    pub plays: fn(&mut Page, Layer),
    /// Its own last words: how many bars, and what is played.
    pub ends: Option<Ends>,
    /// Every line that has to fit the chords, and the bar it starts in. Only looked at by a test.
    #[cfg_attr(not(test), expect(dead_code, reason = "only a test looks at them"))]
    pub lines: &'static [(u32, &'static str)],
}

pub fn chords(line: &str) -> Vec<Chord> {
    let chord = |word: &str| {
        let root = |word: &str| word.parse().unwrap_or_else(|_| panic!("no chord: {word}"));
        match word.split_at(word.len() - 1) {
            (word, "m") => minor(root(word)),
            (word, "o") => Chord { fifth: 6, ..minor(root(word)) },
            (word, "s") => Chord { third: 5, ..major(root(word)) },
            _ => major(root(word)),
        }
    };
    line.split_whitespace().map(chord).collect()
}

/// One word of a line. Without a note it is a breath.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Word {
    pub note: Option<i32>,
    pub long: u32,
    pub mouth: Option<char>,
}

pub fn words(line: &str) -> impl Iterator<Item = Word> {
    line.split_whitespace().filter(|word| *word != "|").map(|word| {
        let read = || {
            let (note, rest) = word.split_once(':')?;
            let mouth = rest.chars().last().filter(|letter| letter.is_alphabetic());
            let long = rest.trim_end_matches(char::is_alphabetic).parse().ok()?;
            Some(Word { note: if note == "_" { None } else { Some(note.parse().ok()?) }, long, mouth })
        };
        read().unwrap_or_else(|| panic!("no note: {word}"))
    })
}

impl Page<'_> {
    /// Where a bar starts, in sixteenths.
    pub fn first(&self, bar: u32) -> f32 {
        (bar * self.score.steps) as f32
    }

    /// A line on an instrument, one note after the other, from a bar on.
    pub fn tune(&mut self, voice: Voice, bar: u32, line: &str, up: i32, how: Put) {
        let mut at = bar * self.score.steps;
        for word in words(line) {
            if let Some(note) = word.note {
                self.note(voice, at as f32, self.score.tonic + up + note, word.long as f32 * 0.94, how);
            }
            at += word.long;
        }
    }

    /// A line as it is sung, from the start of its first bar.
    pub fn syllables(&self, line: &str, up: i32) -> Vec<Syllable> {
        let step = self.step / RATE;
        let mut at = 0;
        let mut syllables = Vec::new();
        for word in words(line) {
            if let Some(note) = word.note {
                let mouth = word.mouth.unwrap_or('A');
                let key = (self.score.tonic + up + note) as f32;
                let (starts, long) = (at as f32 * step, word.long as f32 * step);
                syllables.push(Syllable { key, at: starts, long, vowel: Vowel::of(mouth), tongue: mouth.is_uppercase() });
            }
            at += word.long;
        }
        syllables
    }

    /// A line of a singer's from a bar on. Each `take` is sung anew.
    pub fn vocal(&mut self, bar: u32, line: &str, up: i32, (singer, take): (Singer, u32), how: Put) {
        #[cfg(test)]
        self.write_down("Singer", bar, line, up, how.level);
        let clip = sing(&self.syllables(line, up), &singer, 77 + take * 13);
        // A little behind the beat, as people sing.
        let late = (0.004 * take as f32 * RATE) as usize;
        self.lay_one(clip, (self.first(bar) * self.step) as usize + late, how);
    }

    /// The same on an instrument that plays the whole line on one breath. A capital letter, or none, starts a note anew.
    pub fn solo(&mut self, solo: Solo, bar: u32, line: &str, (up, take): (i32, u32), how: Put) {
        #[cfg(test)]
        self.write_down(&format!("Solo{solo:?}"), bar, line, up, how.level);
        let clip = solo.play(&self.syllables(line, up), 41 + take * 17);
        let late = (0.006 * take as f32 * RATE) as usize;
        self.lay_one(clip, (self.first(bar) * self.step) as usize + late, how);
    }

    /// Several who sing the same: how large each one's head is, and which side they stand on.
    pub fn crowd(&mut self, bar: u32, line: &str, up: i32, (singer, take): (Singer, u32), people: &[(f32, f32)], how: Put) {
        for (index, (small, pan)) in people.iter().enumerate() {
            let singer = Singer { small: *small, breath: singer.breath + 0.03 * (index % 3) as f32, ..singer };
            self.vocal(bar, line, up, (singer, take + index as u32), Put { pan: *pan, ..how });
        }
    }

    #[cfg(test)]
    fn write_down(&mut self, who: &str, bar: u32, line: &str, up: i32, level: f32) {
        let mut at = self.first(bar);
        for word in words(line) {
            if let Some(note) = word.note {
                self.written.push((who.to_owned(), at, self.score.tonic + up + note, word.long as f32, level));
            }
            at += word.long as f32;
        }
    }

    /// A drum from a bar on, going round in as many bars as there are patterns.
    pub fn beats(&mut self, drum: Drum, bars: Range<u32>, patterns: &[&str], how: Put) {
        for (index, bar) in bars.enumerate() {
            self.bar_of(drum, bar, patterns[index % patterns.len()], how);
        }
    }

    /// The same for guitars and bass, over the chords.
    pub fn riffs(&mut self, bars: Range<u32>, patterns: &[&str], level: f32) {
        for (index, bar) in bars.enumerate() {
            self.riff(bar, self.chord(bar).root, patterns[index % patterns.len()], level);
        }
    }

    /// Notes of the chords one by one: a digit for which of them, from `from` over the key's own note up. The first on
    /// each beat is a little stronger.
    pub fn picks(&mut self, voice: Voice, bars: Range<u32>, patterns: &[&str], (from, long): (i32, f32), how: Put) {
        let beat = self.score.steps / self.score.song.map_or(4, |song| song.beats);
        for (index, bar) in bars.enumerate() {
            let chord = self.chord(bar);
            // Started from whichever of its notes is lowest there, so that the hand stays where it is.
            let low = (0..3).min_by_key(|index| (chord.tone(*index) - from).rem_euclid(12)).expect("three of them");
            let base = from + (chord.tone(low) - from).rem_euclid(12) - chord.tone(low);
            for (step, letter) in patterns[index % patterns.len()].chars().enumerate() {
                let Some(up) = letter.to_digit(10) else { continue };
                let note = self.score.tonic + base + chord.tone(low + up as usize);
                let level = if (step as u32).is_multiple_of(beat) { 1.0 } else { 0.72 };
                self.note(voice, self.first(bar) + step as f32, note, long, Put { level: how.level * level, ..how });
            }
        }
    }

    /// High strings that go up from chord to chord by as little as they can, and turn round where it gets too thin.
    pub fn over(&mut self, bars: Range<u32>) {
        let (tonic, most) = (self.score.tonic, 90);
        let mut at = tonic + 40;
        for bar in bars {
            let chord = self.chord(bar);
            let tones = (0..3).map(|tone| super::tape::near(tonic + chord.tone(tone), at + 1)).filter(|note| *note <= most);
            at = tones.min_by_key(|note| (note - at - 1).abs()).expect("one of them is below");
            self.note(Voice::Tremolo, self.first(bar), at, self.score.steps as f32 * 0.95, super::tape::put(0.42, 0.0, 1.0, 0.4));
        }
    }

    /// The root of each chord, where a pattern strikes, in the octave nearest to `around`.
    pub fn roots_at(&mut self, voice: Voice, bars: Range<u32>, patterns: &[&str], (around, long): (i32, f32), how: Put) {
        for (index, bar) in bars.enumerate() {
            let note = super::tape::near(self.chord(bar).root, around) + self.score.tonic;
            for (step, hard) in super::tape::strikes(patterns[index % patterns.len()]) {
                let how = Put { level: how.level * hard, ..how };
                self.note(voice, self.first(bar) + step as f32, note, long, how);
            }
        }
    }

    /// Whole chords where a pattern strikes, around a note over the key's own.
    pub fn chords_at(&mut self, voice: Voice, bars: Range<u32>, patterns: &[&str], (around, long): (i32, f32), how: Put) {
        for (index, bar) in bars.enumerate() {
            let chord = self.chord(bar);
            for (step, hard) in super::tape::strikes(patterns[index % patterns.len()]) {
                for tone in 0..3 {
                    let note = super::tape::near(chord.tone(tone), around) + self.score.tonic;
                    let how = Put { level: 0.6 * how.level * hard, ..how };
                    self.note(voice, self.first(bar) + step as f32, note, long, how);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::score::{Score, Theme};
    use super::*;

    /// Writes one line by somebody alone, 48 kHz: `OUT=line.f32 WHO=woman LINE='12:8A 15:8o' TONIC=47 cargo test --release
    /// -p mech-sound somebody_alone -- --ignored`.
    #[test]
    #[ignore = "a tool"]
    fn somebody_alone() {
        let get = |name: &str| std::env::var(name).ok();
        let number = |name: &str, or: f32| get(name).map_or(or, |value| value.parse().expect("a number"));
        let line = get("LINE").expect("what to sing");
        let sixteenth = 15.0 / number("BPM", 120.0);
        let mut at = 0.0;
        let mut syllables = Vec::new();
        for word in words(&line) {
            let mouth = word.mouth.unwrap_or('A');
            let long = word.long as f32 * sixteenth;
            if let Some(note) = word.note {
                let key = number("TONIC", 40.0) + note as f32;
                syllables.push(Syllable { key, at, long, vowel: Vowel::of(mouth), tongue: mouth.is_uppercase() });
            }
            at += long;
        }
        let who = get("WHO").unwrap_or_default();
        let (small, hard, breath, sways) = if who == "woman" { (1.17, 0.8, 0.14, 42.0) } else { (1.0, 1.0, 0.1, 48.0) };
        let singer = Singer {
            small: number("SMALL", small),
            hard: number("HARD", hard),
            breath: number("BREATH", breath),
            sways: number("SWAYS", sways),
            rough: number("ROUGH", 0.0),
        };
        let solo = |solo: Solo| solo.play(&syllables, 5);
        let mut all = match who.as_str() {
            "fiddle" => solo(Solo::Fiddle),
            "whistle" => solo(Solo::Whistle),
            "trumpet" => solo(Solo::Trumpet),
            "machine" => solo(Solo::Machine),
            "whisper" => solo(Solo::Whisper),
            "lips" => solo(Solo::Lips),
            "chanter" => solo(Solo::Chanter),
            _ => sing(&syllables, &singer, 77),
        };
        for index in 1..number("CROWD", 1.0) as u32 {
            let small = singer.small + [-0.06, 0.05, -0.1, 0.08, -0.03, 0.02][index as usize % 6];
            let clip = sing(&syllables, &Singer { small, ..singer }, 77 + index * 13);
            let late = index as usize * 190;
            all.iter_mut().skip(late).zip(clip).for_each(|(sum, sample)| *sum += sample);
        }
        super::super::parts::even(&mut all, 0.8);
        let bytes: Vec<_> = all.iter().flat_map(|sample| sample.to_le_bytes()).collect();
        std::fs::write(get("OUT").expect("where to"), bytes).expect("written");
    }

    /// Writes every instrument by itself, a short line on each: `OUT=folder cargo test --release -p mech-sound
    /// every_instrument -- --ignored`, 48 kHz.
    #[test]
    #[ignore = "a tool"]
    fn every_instrument() {
        use super::super::band::Voice::*;
        let folder = std::env::var("OUT").expect("where to");
        let write = |name: String, sounds: &[(f32, Vec<f32>)]| {
            let long = sounds.iter().map(|(at, clip)| (at * RATE) as usize + clip.len()).max().expect("some");
            let mut all = vec![0.0_f32; long];
            for (at, clip) in sounds {
                all[(at * RATE) as usize..].iter_mut().zip(clip).for_each(|(sum, sample)| *sum += sample);
            }
            super::super::parts::even(&mut all, 0.8);
            let bytes: Vec<_> = all.iter().flat_map(|sample| sample.to_le_bytes()).collect();
            std::fs::write(format!("{folder}/{name}.f32").to_lowercase(), bytes).expect("written");
        };
        for (voice, low) in [
            (Bell, 61),
            (Harp, 59),
            (Pizz, 50),
            (Quill, 62),
            (Reeds, 57),
            (Swarm, 55),
            (Organ, 49),
            (Strings, 60),
            (Twang, 42),
            (Tines, 84),
            (Drones, 45),
        ] {
            let line = [0, 3, 7, 12, 10, 7, 5, 3, 7, 12, 15, 12];
            let sounds: Vec<_> = line
                .iter()
                .enumerate()
                .map(|(index, note)| {
                    let apart = if voice == Bell { 1.6 } else { 0.4 };
                    (index as f32 * apart, voice.play((low + note) as f32, 0.38, index as u32))
                })
                .collect();
            write(format!("{voice:?}"), &sounds);
        }
        for drum in
            [Drum::Clap, Drum::Stomp, Drum::Knock, Drum::Thump, Drum::Tick, Drum::Shot, Drum::Field, Drum::Blade, Drum::Steam]
        {
            let sounds: Vec<_> = (0..12).map(|index| (index as f32 * 0.45, drum.play(index % 4 * 3))).collect();
            write(format!("{drum:?}"), &sounds);
        }
    }

    /// Writes down every note of every song: `OUT=folder cargo test --release -p mech-sound every_note -- --ignored`.
    #[test]
    #[ignore = "a tool"]
    fn every_note() {
        let folder = std::env::var("OUT").expect("where to");
        for &theme in Theme::ALL {
            let score = Score::of(theme);
            let Some(song) = score.song else { continue };
            let mut text = format!("# {} {} {} {}\n", score.bpm, score.steps, score.tonic, song.beats);
            for layer in Layer::ALL.into_iter().filter(|layer| *layer != Layer::Slow) {
                let bars = if layer == Layer::Pulse { song.winds } else { song.bars };
                // Nobody listens, so a step may be as short as it likes.
                let mut page = Page::new(score, score.steps * 480, bars, None, 1);
                if layer == Layer::Pulse && !song.before.is_empty() {
                    page.chords_are(song.before);
                }
                (song.plays)(&mut page, layer);
                for (who, at, note, long, level) in &page.written {
                    text += &format!("{layer:?},{who},{at},{note},{long},{level}\n");
                }
            }
            std::fs::write(format!("{folder}/{theme:?}.csv").to_lowercase(), text).expect("written");
        }
    }

    #[test]
    fn songs_add_up_and_rest_on_their_chords() {
        for &theme in Theme::ALL {
            let score = Score::of(theme);
            let Some(song) = score.song else { continue };
            let all = chords(song.chords);
            assert_eq!(all.len(), song.bars as usize, "{theme:?}");
            assert!([0, song.winds as usize].contains(&chords(song.before).len()), "{theme:?}");
            assert!(score.steps.is_multiple_of(song.beats), "{theme:?}");
            for &(bar, line) in song.lines {
                let (mut at, mut fits, mut sung) = (bar * score.steps, 0, 0);
                let mut strays = Vec::new();
                for word in words(line) {
                    let chord = all[(at / score.steps) as usize % all.len()];
                    if let Some(note) = word.note {
                        sung += word.long;
                        if (0..3).any(|index| (chord.tone(index) - note) % 12 == 0) {
                            fits += word.long;
                        } else if word.long >= score.steps / song.beats * 2 {
                            strays.push((at / score.steps, note));
                        }
                    }
                    at += word.long;
                }
                assert!(at.is_multiple_of(score.steps), "{theme:?}: bar {bar}: {at}");
                assert!(fits * 10 >= sung * 6, "{theme:?}: bar {bar}: fits for {fits} of {sung}, {strays:?}");
            }
            // Bars stand where the reader is told they do.
            for (bar, line) in song.lines {
                let mut at = 0;
                for word in line.split_whitespace() {
                    if word == "|" {
                        assert_eq!(at % score.steps, 0, "{theme:?}: line from {bar} on, in its bar {}", at / score.steps);
                    } else {
                        at += words(word).map(|word| word.long).sum::<u32>();
                    }
                }
            }
        }
    }
}
