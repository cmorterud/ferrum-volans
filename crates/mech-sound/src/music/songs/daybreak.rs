//! What the last duel is decided to: it winds itself up over one low note for as long as that takes, and then a whole
//! chorus opens, sung by somebody who has no words for it.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::tape::{Layer, Page, near, put};
use super::Song;
use std::ops::Range;

/// E minor. The first eight bars climb by fifths, each brighter than the last. The next eight fall by fifths all the way
/// to the chord that doesn't belong, and that is where the line is at its highest.
pub const DAYBREAK: Score = Score { bpm: 148.0, tonic: 40, song: Some(&SONG), ..STAND_DOWN };

const SONG: Song = Song {
    bars: 32,
    winds: 16,
    beats: 4,
    // Sixteen bars of chorus, eight of the guitar's, and eight back to the low note.
    chords: "8 8 3 10 5 5 8 10 5m 10 3 8 1 5m 7 7 0m 0m 5 5 3 10 8 7 0m 0m 1 1 5m 5m 7 7",
    before: "",
    loud: [-24.0, -19.5, -19.5, -18.5, -19.5, -26.0],
    plays: |page, layer| match layer {
        Layer::Air => page.song_air(),
        Layer::Pulse => page.song_winds(),
        Layer::Drive => page.song_drive(),
        Layer::Drums => page.song_drums(),
        Layer::Brass => page.song_lead(),
        Layer::Peak => page.song_peak(),
        Layer::Slow => page.slow(),
    },
    ends: None,
    lines: &[(0, CHORUS), (0, UNDER), (0, GUITAR), (16, SOLO), (24, BEFORE)],
};

/// Sixteen bars that open as the fight turns.
const CHORUS: &str = "
    15:12A 14:4e | 12:10A 10:2O 12:4e | 10:4O 12:2e 15:10A | 14:6O 17:10A | 17:12O 16:4a | 12:8A _:2
    9:2O 12:4e | 15:14A _:2 | 10:4O 14:4e 17:8A | 12:4O 17:12A | 17:6E 15:2a 14:6a _:2 | 15:4O 19:12A |
    19:6O 17:2e 15:6A _:2 | 17:4O 20:12A | 17:6O 15:2e 12:8A | 14:16O | 11:6O _:2 12:4O 14:4e";
/// Under it, a third or so away, where it is at its largest.
const UNDER: &str = "
    _:128 | 8:4O 12:12A | 14:6E 12:2a 10:6a _:2 | 10:4O 15:12A | 15:6O 14:2e 12:6A _:2 | 13:4O 17:12A |
    12:6O 12:2e 8:8A | 11:16O | 7:6O _:2 7:4O 11:4e";
/// The same as a guitar has it.
const GUITAR: &str = "
    15:12 14:4 | 12:16 | 15:16 | 14:6 17:10 | 17:12 16:4 | 12:16 | 15:16 | 14:8 17:8 | 12:6 17:10 | 17:8
    14:8 | 15:4 19:12 | 19:8 15:8 | 17:4 20:12 | 17:8 12:8 | 14:16 | 11:8 14:8";
/// And its first half, for whoever comes in from far away.
const HORNS: &str = "
    15:12 14:4 12:16 15:16 14:6 17:10 17:12 16:4 12:16 15:16 14:8 17:8";
/// What the guitar has to say to that, for eight bars.
const SOLO: &str = "
    19:10 15:2 14:2 12:2 | 14:4 15:4 19:8 | 21:12 17:4 | 16:4 17:4 21:8 | 22:10 19:6 | 22:4 26:12 | 24:6
    22:2 19:8 | 18:4 19:2 18:2 14:8";
/// Eight more, low and close, until it opens again.
const BEFORE: &str = "
    0:4O 2:2o 3:6O _:4 | 3:2O 2:2e 0:10O _:2 | 1:4O 3:2o 5:6A _:4 | 5:2O 3:2e 1:10O _:2 | 5:4O 7:2e 8:6A
    _:4 | 8:2O 7:2e 5:10A _:2 | 7:6O 8:2e 11:8A | 14:12A _:4";

/// What the band plays in eight bars.
struct Part {
    riff: [&'static str; 4],
    kick: [&'static str; 4],
    snare: [&'static str; 4],
    great: [&'static str; 4],
    /// What the cymbals do: `X` opens, `x` is short.
    hats: &'static str,
}

const PARTS: [Part; 4] = [
    // Wide open: chords that ring, and feet that run under them.
    Part {
        riff: ["0_____0___0_0___", "0_____0___0_000_", "0_____0___0_0___", "0_____0_0___0_0_"],
        kick: ["X.....x.X.x...x.", "X.....x.X.x.x.x.", "X.....x.X.x...x.", "X.x...x.X...x.xx"],
        snare: ["....X.......X...", "....X.......X..o", "....X.......X...", "....X.......X.xX"],
        great: ["X...............", "x...............", "x...............", "x.........x.x.xx"],
        hats: "X.X.X.X.X.X.X.X.",
    },
    Part {
        riff: ["0_____0___0_0___", "0_____0___0_0_0_", "0_____0___0_0___", "0_______0_0_0_0_"],
        kick: ["X.xx..xxX.xx..xx", "X.xx..xxX.xx.xxx", "X.xx..xxX.xx..xx", "X.xxx.xxX.xxxxxx"],
        snare: ["....X.......X...", "....X.......X..o", "....X.......X...", "....X...X...XxXX"],
        great: ["X...............", "x.......x.......", "X...............", "X.......x.x.X.XX"],
        hats: "X.X.X.X.X.X.X.X.",
    },
    // Half as fast, with the feet still running.
    Part {
        riff: ["0..0..0.0..0..0.", "0..0..0.0_2_3_2_", "0..0..0.0..0..0.", "0..0..0.0_4_3_2_"],
        kick: ["X..X..X.X..X..X.", "X..X..X.X..X..xx", "X..X..X.X..X..X.", "X..X..X.X..X.xxx"],
        snare: ["........X.......", "........X.......", "........X.......", "........X...xxXX"],
        great: ["X.......x.......", "X.......x.......", "X.......x.......", "X.......x...x.xx"],
        hats: "x.x.x.x.x.x.x.x.",
    },
    // Held down, and then everybody holds their breath.
    Part {
        riff: ["0.00.00.00.00.00", "0.00.00.00.00.00", "0.00.00.00.00.00", "0.00.00.00.00.00"],
        kick: ["X.......X.......", "X.......X.......", "X.......X.......", "X.......X......."],
        snare: ["................", "............o.oo", "................", "............x.xx"],
        great: ["X..x..x.X..x..x.", "X..x..x.X..x..xx", "X..x..x.X..x..x.", "X..x..x.X.x.X.xx"],
        hats: "................",
    },
];

/// Somebody who gives it all there is, and the same one low and close.
const LEADS: Singer = Singer { small: 1.0, hard: 1.0, breath: 0.1, sways: 48.0, ..Singer::MAN };
const CLOSE: Singer = Singer { small: 0.98, hard: 0.45, breath: 0.25, sways: 22.0, ..Singer::MAN };

impl Page<'_> {
    /// The band's own part of a layer: which eight bars it is in tells what it plays.
    fn part_beat(&mut self, drum: Drum, pick: fn(&Part) -> [&'static str; 4], how: super::super::tape::Put) {
        for bar in 0..self.bars {
            let pattern = pick(&PARTS[bar as usize / 8 % 4])[bar as usize % 4];
            self.bar_of(drum, bar, pattern, how);
        }
    }

    fn song_drive(&mut self) {
        for bar in 0..self.bars {
            let part = bar as usize / 8 % 4;
            let pattern = PARTS[part].riff[bar as usize % 4];
            // Before it opens again nothing under it moves.
            let root = if part == 3 { 0 } else { self.chord(bar).root };
            let how = if part == 3 { 0.72 } else { 1.0 };
            let pattern = if bar % 32 == 31 { "0_______7_______" } else { pattern };
            self.riff(bar, root, pattern, how);
            // A second guitar over the open chords: their fifths and thirds, picked.
            if part < 2 {
                let chord = self.chord(bar);
                for (step, index) in [(0, 2), (3, 3), (6, 4), (8, 5), (11, 4), (14, 3)] {
                    let note = near(self.score.tonic + chord.tone(index), self.score.tonic + 26);
                    let at = (bar * self.score.steps + step) as f32;
                    self.note(Voice::Pluck, at, note, 3.0, put(0.2, 0.6, 0.8, 0.5));
                }
            }
        }
    }

    fn song_drums(&mut self) {
        self.part_beat(Drum::Kick, |part| part.kick, put(0.8, 0.0, 0.2, 0.06));
        self.part_beat(Drum::Crack, |part| part.snare, put(1.1, 0.0, 0.3, 0.35));
        self.part_beat(Drum::Great, |part| part.great, put(0.5, 0.06, 0.6, 0.35));
        let steps = self.score.steps;
        for bar in 0..self.bars {
            let (first, part) = ((bar * steps) as f32, bar as usize / 8 % 4);
            let pattern = PARTS[part].hats;
            for (step, letter) in pattern.chars().enumerate() {
                let drum = match letter {
                    'X' => Drum::OpenHat,
                    'x' => Drum::Hat,
                    _ => continue,
                };
                let hard = if step % 4 == 0 { 0.62 } else { 0.42 };
                self.hit(drum, first + step as f32, put(hard, 0.3, 0.6, 0.1));
            }
            if part < 2 && bar % 2 == 0 || bar % 8 == 0 && part == 2 {
                let side = 0.4 - 0.8 * (bar % 4 / 2) as f32;
                self.hit(Drum::Crash, first, put(if bar % 8 == 0 { 0.8 } else { 0.5 }, side, 0.8, 0.3));
            }
            if bar % 8 == 0 {
                self.hit(Drum::Quake, first, put(0.5, 0.0, 0.4, 0.2));
            }
        }
        // Around the drums and into the chorus, with nothing on the last beat.
        for step in 0..12 {
            let share = step as f32 / 12.0;
            let at = (31 * steps + step) as f32;
            self.hit(Drum::Crack, at, put(0.25 + 0.5 * share, 0.0, 0.4, 0.3));
            self.hit(Drum::Tall, at, put(0.2 + 0.5 * share, 0.5 - share, 0.6, 0.3));
        }
        self.hit(Drum::Swell, (31 * steps) as f32, put(0.5, 0.0, 1.0, 0.3));
    }

    /// The voice, and the guitar that sings along with it an octave up.
    fn song_lead(&mut self) {
        self.vocal(0, CHORUS, 12, (LEADS, 0), put(1.0, 0.0, 0.0, 0.3));
        // Twice more, on either side: one person, but as large as a crowd.
        self.vocal(0, CHORUS, 12, (Singer { small: 1.03, breath: 0.16, ..LEADS }, 1), put(0.34, -0.7, 0.0, 0.4));
        self.vocal(0, CHORUS, 12, (Singer { small: 0.97, breath: 0.16, ..LEADS }, 2), put(0.34, 0.7, 0.0, 0.4));
        self.vocal(0, UNDER, 12, (Singer { hard: 0.8, ..LEADS }, 3), put(0.4, -0.45, 0.0, 0.4));
        self.vocal(0, UNDER, 12, (Singer { hard: 0.8, small: 1.04, ..LEADS }, 4), put(0.4, 0.45, 0.0, 0.4));
        self.vocal(24, BEFORE, 12, (CLOSE, 5), put(0.8, 0.0, 0.0, 0.35));
        let guitar = put(0.3, 0.15, 0.6, 0.35);
        self.tune(Voice::Lead, 0, GUITAR, 24, guitar);
        self.tune(Voice::Lead, 16, SOLO, 24, put(0.72, -0.1, 0.5, 0.4));
        // Men on an "oh" behind the guitar.
        self.hold(Voice::Low, 16..24, self.score.tonic + 19, put(0.36, 0.0, 1.0, 0.6));
    }

    /// Everybody else: a choir, high strings that go their own way, horns.
    fn song_peak(&mut self) {
        let (tonic, steps) = (self.score.tonic, self.score.steps);
        self.hold(Voice::Choir, 0..16, tonic + 28, put(0.4, 0.0, 1.0, 0.6));
        self.hold(Voice::Strings, 0..24, tonic + 31, put(0.5, 0.0, 1.0, 0.5));
        self.descant(0..16);
        // Between the lines, when the singer breathes.
        for (bar, notes) in [
            (1, [(8.0, 15), (12.0, 19)]),
            (3, [(8.0, 14), (12.0, 17)]),
            (5, [(8.0, 16), (12.0, 21)]),
            (7, [(8.0, 17), (12.0, 22)]),
            (9, [(8.0, 14), (12.0, 17)]),
            (11, [(8.0, 19), (12.0, 20)]),
            (13, [(8.0, 17), (12.0, 20)]),
            (15, [(0.0, 18), (8.0, 23)]),
        ] {
            for (at, note) in notes {
                self.note(Voice::Horns, (bar * steps) as f32 + at, tonic + 12 + note, 4.5, put(0.5, -0.3, 0.8, 0.6));
            }
        }
        for bar in 0..16 {
            let chord = self.chord(bar);
            let first = (bar * steps) as f32;
            self.note(Voice::Trombones, first, near(tonic + chord.root, tonic + 2), steps as f32 * 0.9, put(0.4, 0.1, 0.8, 0.4));
            for step in 0..steps {
                let note = tonic + 24 + chord.tone([0, 1, 2, 3, 4, 3, 2, 1][step as usize % 8]);
                self.note(Voice::Spiccato, first + step as f32, note, 1.0, put(0.3, -0.35, 0.7, 0.4));
            }
        }
        self.climb(24..32, 0.5);
    }

    /// Strings that go up a step of the scale with every bar, over a note that doesn't move.
    fn climb(&mut self, bars: Range<u32>, level: f32) {
        let steps = self.score.steps as f32;
        let count = bars.len() as f32;
        for (index, bar) in bars.enumerate() {
            let note = self.score.tonic + 24 + self.score.climb(0, index);
            let share = (index as f32 + 1.0) / count;
            self.note(Voice::Tremolo, bar as f32 * steps, note, steps, put(level * (0.4 + 0.6 * share), 0.0, 1.0, 0.5));
            self.note(Voice::Tremolo, bar as f32 * steps, note + 12, steps, put(level * 0.6 * share, 0.0, 1.0, 0.5));
        }
    }

    /// Sixteen bars on one note while blows are traded: tighter with every one, and then again. Nobody knows how long
    /// that takes, so it can break off anywhere.
    fn song_winds(&mut self) {
        let (steps, tonic) = (self.score.steps, self.score.tonic);
        for bar in 0..self.bars {
            let (first, half) = ((bar * steps) as f32, bar % 8);
            let share = (half + 1) as f32 / 8.0;
            // Three and three and three, which never comes out even with four.
            for (step, hard) in super::super::tape::strikes(["X..X..X..X..X.X.", "X..X..X..X..XxXx"][usize::from(half == 7)]) {
                let at = first + step as f32;
                let up = if half % 4 == 3 && step >= 12 { 1 } else { 0 };
                self.note(Voice::Chug, at, tonic + up, 1.5, put(0.6 * hard, 0.0, 1.0, 0.07));
                self.note(Voice::Bass, at, tonic - 12 + up + 12, 1.5, put(0.6 * hard, 0.0, 1.0, 0.0));
                self.hit(Drum::Great, at, put((0.35 + 0.45 * share) * hard, 0.1, 0.5, 0.35));
            }
            // Feet on every beat, and hands on every step in the end.
            for beat in 0..4 {
                self.hit(Drum::Kick, first + beat as f32 * 4.0, put(0.7, 0.0, 0.2, 0.05));
            }
            for step in 0..steps {
                let strong = [0, 3, 6, 9, 12, 14].contains(&step);
                let level = if strong { 0.5 } else { 0.24 };
                let index = [0, 2, 1, 2][step as usize % 4];
                let note = tonic + 12 + [0, 3, 7][index];
                self.note(Voice::Spiccato, first + step as f32, note, 1.0, put(level, -0.25, 0.7, 0.3));
                if half >= 4 {
                    let loud = 0.1 + 0.3 * (half - 4) as f32 / 4.0;
                    self.hit(Drum::Snare, first + step as f32, put(loud * if strong { 1.0 } else { 0.5 }, 0.05, 0.6, 0.4));
                }
            }
            self.note(Voice::Trombones, first, tonic, steps as f32 * 0.8, put(0.2 + 0.2 * share, 0.0, 0.8, 0.4));
        }
        self.climb(0..8, 0.55);
        self.climb(8..16, 0.75);
        // Somebody down there has begun already.
        self.vocal(8, BEFORE, 12, (CLOSE, 6), put(0.55, 0.0, 0.0, 0.5));
        self.hold(Voice::Low, 0..16, tonic + 14, put(0.3, 0.0, 1.0, 0.6));
    }

    /// The same chorus with nobody else there: a voice and a piano, for when it is over.
    fn song_air(&mut self) {
        let (steps, tonic) = (self.score.steps, self.score.tonic);
        for bar in 0..self.bars {
            let chord = self.chord(bar);
            let first = (bar * steps) as f32;
            for (step, index) in [(0, 0), (4, 2), (8, 3), (12, 2)] {
                let note = near(tonic + chord.root, tonic + 5) + chord.tone(index) - chord.root;
                self.note(Voice::Piano, first + step as f32, note + 12, 6.0, put(0.34, -0.1, 1.0, 0.6));
            }
            self.note(Voice::Drone, first, near(tonic + chord.root, tonic - 6), steps as f32, put(0.2, 0.0, 0.7, 0.2));
        }
        self.hold(Voice::Strings, 0..self.bars, tonic + 24, put(0.3, 0.0, 1.0, 0.6));
        self.vocal(0, CHORUS, 12, (Singer { hard: 0.55, breath: 0.22, ..LEADS }, 7), put(0.5, 0.0, 0.0, 0.8));
        self.tune(Voice::Horns, 16, HORNS, 12, put(0.24, 0.2, 0.6, 1.0));
    }
}
