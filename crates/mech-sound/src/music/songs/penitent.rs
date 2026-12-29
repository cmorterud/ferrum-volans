//! Penitent's. A hymn that is sung as it should be, on folded hands and with an organ. And then the seal breaks, and it
//! is the same hymn, note for note, with the sword drawn.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::tape::{Layer, Page, near, put, strikes};
use super::Song;

/// C sharp minor. Half as fast as it is written, until it isn't.
pub const PENITENT: Score = Score { bpm: 144.0, tonic: 37, song: Some(&SONG), ..STAND_DOWN };

const SONG: Song = Song {
    bars: 32,
    winds: 16,
    beats: 4,
    chords: "0m 8 5m 7 0m 3 8 7 5m 0m 1 7 0m 8 1 7 0m 8 5m 7 0m 3 8 7 5m 0m 1 7 0m 8 1 7",
    before: "0m 8 5m 7 0m 3 8 7 5m 0m 1 7 0m 8 1 7",
    loud: [-25.0, -22.0, -20.5, -19.0, -19.0, -21.5],
    plays: |page, layer| {
        match layer {
            Layer::Air => page.penitent_after(),
            Layer::Pulse => page.penitent_kneels(),
            Layer::Drive => page.penitent_guitars(),
            Layer::Drums => page.penitent_drums(),
            Layer::Brass => page.penitent_sings(),
            Layer::Peak => page.penitent_organ(),
            Layer::Slow => page.slow(),
        }
        // While the hands are still folded.
        if [Layer::Drive, Layer::Drums, Layer::Brass, Layer::Peak].contains(&layer) {
            page.dim(0.0, page.first(15) + 14.0, 0.66);
        }
    },
    ends: Some((6, |page| page.penitent_ends())),
    lines: &[(0, HYMN), (0, ALTO), (0, TENOR), (16, ACROSS), (16, HYMN)],
};

const HYMN: &str = "
    7:8A 12:8A | 12:4A 10:4a 8:8O | 8:4A 12:4a 17:8A | 14:14A _:2 | 15:8A 12:8A | 10:4A 12:4a 15:8A | 15:4A 14:4a 12:8O |
    11:14O _:2 | 17:8A 15:4a 12:4a | 15:8A 12:8A | 13:8A 17:8A | 19:8A 14:6A _:2 | 19:8A 15:8A | 20:4A 19:4a 15:8A |
    17:4A 13:4a 8:8O | 11:8O 14:6A _:2";
const ALTO: &str = "
    3:8A 7:8A | 8:4A 7:4a 3:8O | 5:4A 8:4a 12:8A | 11:14A _:2 | 12:8A 7:8A | 7:4A 7:4a 10:8A | 12:4A 8:4a 8:8O |
    7:14O _:2 | 12:8A 12:4a 8:4a | 12:8A 7:8A | 8:8A 13:8A | 14:8A 11:6A _:2 | 15:8A 12:8A | 15:4A 15:4a 12:8A |
    13:4A 8:4a 5:8O | 7:8O 11:6A _:2";
const TENOR: &str = "
    0:8A 3:8A | 3:4A 3:4a 0:8O | 0:4A 5:4a 8:8A | 7:14A _:2 | 7:8A 3:8A | 3:4A 3:4a 7:8A | 8:4A 3:4a 3:8O |
    2:14O _:2 | 8:8A 8:4a 5:4a | 7:8A 3:8A | 5:8A 8:8A | 11:8A 7:6A _:2 | 12:8A 7:8A | 12:4A 12:4a 8:8A |
    8:4A 5:4a 1:8O | 2:8O 7:6A _:2";
/// One who can't keep to it any longer.
const ACROSS: &str = "
    _:4 19:4A 24:8A | 20:6A 19:2a 15:8A | _:4 20:4A 24:8a | 23:14A _:2 | _:4 24:4A 19:8A | 22:6A 19:2a 22:8A | 20:4A 19:4a 15:8A |
    19:14A _:2 | _:4 20:4A 24:8A | 24:6A 22:2a 19:8A | 20:4A 17:4a 25:8A | 23:14A _:2 | 24:4A 22:4a 19:8A |
    20:4A 24:4a 20:8A | 20:6A 17:2a 13:8A | 19:8A 23:6A _:2";

/// Monks, more or less.
const CHOIR: [(f32, f32); 6] = [(1.0, 0.0), (0.95, -0.6), (1.06, 0.6), (0.9, 0.9), (1.03, -0.9), (0.98, 0.25)];
const PIOUS: Singer = Singer { small: 1.0, hard: 0.55, breath: 0.14, sways: 16.0, rough: 0.22, ..Singer::MAN };
const DESPERATE: Singer = Singer { small: 1.04, hard: 1.0, breath: 0.16, sways: 55.0, rough: 0.25, ..Singer::MAN };

impl Page<'_> {
    fn penitent_sings(&mut self) {
        let row = put(0.42, 0.0, 0.0, 0.55);
        self.crowd(0, HYMN, 12, (PIOUS, 0), &CHOIR[..4], row);
        self.crowd(0, ALTO, 12, (PIOUS, 10), &CHOIR[1..4], put(0.3, 0.0, 0.0, 0.55));
        self.crowd(0, TENOR, 12, (PIOUS, 20), &CHOIR[2..5], put(0.3, 0.0, 0.0, 0.55));
        // The same, with all the breath there is.
        let hard = Singer { hard: 0.95, breath: 0.18, sways: 24.0, ..PIOUS };
        self.crowd(16, HYMN, 12, (hard, 30), &CHOIR, put(0.42, 0.0, 0.0, 0.4));
        self.crowd(16, TENOR, 12, (hard, 40), &CHOIR[1..3], put(0.3, 0.0, 0.0, 0.4));
        self.vocal(16, ACROSS, 0, (DESPERATE, 51), put(0.62, 0.15, 0.0, 0.45));
        self.tune(Voice::Lead, 16, HYMN, 24, put(0.36, -0.2, 0.6, 0.35));
        self.tune(Voice::Lead, 16, ALTO, 24, put(0.26, 0.35, 0.6, 0.35));
    }

    fn penitent_guitars(&mut self) {
        // A step for every half bar, and none of them hurried.
        self.riffs(0..14, &["0_______________", "0_______0_______"], 0.62);
        self.riffs(14..15, &["0_____0_0_____0_"], 0.8);
        // Nothing holds it any more.
        self.riff(15, 7, "0_______........", 0.9);
        self.riffs(16..31, &["0000000000000000"], 0.9);
        self.roots_at(Voice::Power, 16..32, &["X.......X......."], (0, 7.5), put(0.42, 0.0, 1.0, 0.1));
        self.riff(31, 7, "0000000000000000", 0.95);
    }

    fn penitent_drums(&mut self) {
        self.beats(Drum::Great, 0..15, &["X..............o", "X.........x....."], put(0.95, 0.0, 0.5, 0.5));
        self.beats(Drum::Kick, 0..15, &["X...............", "X.........x....."], put(0.7, 0.0, 0.2, 0.06));
        self.beats(Drum::Crack, 0..15, &["........X.......", "........X.....o."], put(1.0, 0.0, 0.4, 0.6));
        self.beats(Drum::Plate, 0..15, &["X...............", "................"], put(0.4, 0.3, 0.8, 0.6));
        self.beats(Drum::Hat, 0..14, &["x...x...x...x..."], put(0.4, 0.35, 0.5, 0.1));
        // One bar for the sword to come out of its sheath.
        self.hit(Drum::Great, self.first(15), put(1.0, 0.0, 0.5, 0.6));
        self.hit(Drum::Swell, self.first(15), put(0.8, 0.0, 1.0, 0.5));
        for bar in 16..32 {
            let turns = bar % 8 == 7;
            for (step, hard) in strikes(if turns { "X.x.X.x.X.x.XxXx" } else { "X.x.X.x.X.x.X.x." }) {
                self.hit(Drum::Kick, self.first(bar) + step as f32, put(0.75 * hard, 0.0, 0.2, 0.05));
            }
            for (step, hard) in strikes(if turns { ".X.X.X.XXXXXXXXX" } else { "..X...X...X...X." }) {
                self.hit(Drum::Crack, self.first(bar) + step as f32, put(0.8 * hard, 0.0, 0.3, 0.2));
            }
            for step in (0..16).step_by(4) {
                self.hit(Drum::OpenHat, self.first(bar) + step as f32, put(0.55, 0.35, 0.6, 0.08));
            }
            if bar % 2 == 0 {
                self.hit(Drum::Crash, self.first(bar), put(if bar % 8 == 0 { 0.85 } else { 0.5 }, -0.3, 0.8, 0.3));
            }
            self.hit(Drum::Great, self.first(bar), put(0.7, 0.0, 0.5, 0.3));
        }
        self.hit(Drum::Quake, self.first(16), put(1.0, 0.0, 0.4, 0.3));
        self.hit(Drum::Plate, self.first(16), put(0.8, 0.0, 0.8, 0.5));
    }

    /// The organ under it, and a bell for every second bar.
    fn penitent_organ(&mut self) {
        let tonic = self.score.tonic;
        for (line, up, level) in [(HYMN, 12, 0.5), (ALTO, 12, 0.36), (TENOR, 12, 0.36)] {
            self.tune(Voice::Organ, 0, line, up, put(level, 0.0, 1.0, 0.5));
            self.tune(Voice::Organ, 16, line, up, put(0.8 * level, 0.0, 1.0, 0.4));
        }
        self.roots_at(Voice::Organ, 0..32, &["X..............."], (0, 15.0), put(0.55, 0.0, 1.0, 0.4));
        for bar in (0..32).step_by(4) {
            self.note(Voice::Bell, self.first(bar), tonic + 24, 16.0, put(0.62, 0.35, 0.8, 0.7));
        }
        self.roots_at(Voice::Trombones, 16..32, &["X.......x......."], (0, 7.0), put(0.55, 0.0, 0.8, 0.4));
        self.over(24..32);
        // Steel, drawn slowly.
        for step in 0..8 {
            let level = 0.12 + 0.05 * step as f32;
            self.note(Voice::Tremolo, self.first(15) + 2.0 * step as f32, tonic + 36 + 2 * step, 2.0, put(level, 0.0, 1.0, 0.7));
        }
    }

    /// Hands folded, and nobody has said a word yet.
    fn penitent_kneels(&mut self) {
        let tonic = self.score.tonic;
        self.tune(Voice::Organ, 0, KNEELS, 12, put(0.7, 0.0, 1.0, 0.6));
        for bar in 0..16 {
            let chord = self.chord(bar);
            for tone in 0..3 {
                self.note(Voice::Organ, self.first(bar), near(chord.tone(tone), 7) + tonic, 15.4, put(0.26, 0.0, 1.0, 0.5));
            }
        }
        self.roots_at(Voice::Organ, 4..16, &["X..............."], (0, 15.0), put(0.5, 0.0, 1.0, 0.4));
        for bar in [0, 4, 8, 12] {
            self.note(Voice::Bell, self.first(bar), tonic + 24, 16.0, put(0.7, -0.3, 0.8, 0.7));
        }
        self.beats(Drum::Great, 0..8, &["X..............."], put(0.7, 0.0, 0.5, 0.6));
        self.beats(Drum::Great, 8..16, &["X.......x.......", "X.......x.x.x.x."], put(0.85, 0.0, 0.5, 0.5));
        self.beats(Drum::Stomp, 8..16, &["........X......."], put(0.6, 0.0, 0.7, 0.5));
        let hum = Singer { hard: 0.35, breath: 0.24, ..PIOUS };
        self.crowd(8, KNEELS_LOW, 12, (hum, 60), &CHOIR[..4], put(0.4, 0.0, 0.0, 0.7));
        self.riffs(12..16, &["0_______________"], 0.4);
        self.beats(Drum::Tick, 0..8, &["........x......."], put(0.2, 0.6, 0.4, 0.6));
    }

    fn penitent_after(&mut self) {
        for (line, up, level) in [(HYMN, 24, 0.5), (TENOR, 24, 0.26)] {
            self.tune(Voice::Piano, 0, line, up, put(level, 0.0, 1.0, 0.7));
        }
        self.crowd(16, HYMN, 12, (Singer { hard: 0.3, breath: 0.3, ..PIOUS }, 70), &CHOIR[..3], put(0.4, 0.0, 0.0, 0.9));
        self.hold(Voice::Strings, 16..32, self.score.tonic + 26, put(0.26, 0.0, 1.0, 0.7));
        for bar in [0, 8, 16, 24] {
            self.note(Voice::Bell, self.first(bar), self.score.tonic + 24, 16.0, put(0.35, -0.3, 0.8, 1.0));
        }
    }

    /// Amen, on a chord that forgives them after all.
    fn penitent_ends(&mut self) {
        self.chords_are("1 7 8 5m 0 0");
        let lines = [
            ("17:8A 13:8a | 14:8A 11:8a | 12:8A 15:8a | 17:8A 12:8a | 16:14A _:2", 0.45),
            ("13:8A 8:8a | 11:8A 7:8a | 8:8A 12:8a | 12:8A 8:8a | 12:14A _:2", 0.32),
            ("8:8A 5:8a | 7:8A 2:8a | 3:8A 8:8a | 8:8A 5:8a | 7:14A _:2", 0.32),
        ];
        for (index, (line, level)) in lines.into_iter().enumerate() {
            let singer = Singer { hard: 0.8, sways: 24.0, ..PIOUS };
            self.crowd(0, line, 12, (singer, 80 + 10 * index as u32), &CHOIR[index..index + 4], put(level, 0.0, 0.0, 0.6));
            self.tune(Voice::Organ, 0, line, 12, put(level, 0.0, 1.0, 0.5));
        }
        self.roots_at(Voice::Organ, 0..5, &["X..............."], (0, 15.0), put(0.55, 0.0, 1.0, 0.5));
        self.roots_at(Voice::Power, 0..5, &["X..............."], (0, 15.0), put(0.5, 0.0, 1.0, 0.1));
        self.beats(Drum::Great, 0..4, &["X.......x.......", "X.......x...x.x."], put(1.0, 0.0, 0.5, 0.5));
        self.beats(Drum::Crack, 0..4, &["........X......."], put(0.9, 0.0, 0.4, 0.6));
        for drum in [Drum::Great, Drum::Plate, Drum::Crash, Drum::Quake] {
            self.hit(drum, 0.0, put(0.6, 0.0, 0.7, 0.4));
            self.hit(drum, 64.0, put(0.9, 0.0, 0.7, 0.6));
        }
        for bar in [0, 2, 4, 5] {
            self.note(Voice::Bell, self.first(bar), self.score.tonic + 24, 16.0, put(0.7, 0.3, 0.8, 0.8));
        }
    }
}

const KNEELS: &str = "
    12:16 | 12:8 15:8 | 12:8 8:8 | 11:16 | 7:8 12:8 | 15:8 10:8 | 12:8 8:8 | 7:8 11:8 | 12:16 | 12:8 7:8 | 13:8 8:8 | 11:16 |
    15:8 12:8 | 15:8 20:8 | 17:8 13:8 | 14:8 11:8";
const KNEELS_LOW: &str = "8:8U 5:8u | 7:14U _:2 | 5:8U 8:8u | 7:14U _:2 | 7:8O 3:8o | 8:14O _:2 | 5:8O 8:8o | 7:14O _:2";
