//! Hush's. There is hardly anything there: a clock, ice, somebody who says "sh". Then all of it at once, in five, so
//! that nobody can count to it. And in the end the lamps go out one after another.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::solo::Solo;
use super::super::tape::{Layer, Page, put};
use super::Song;

/// C sharp, and not even its own fifth is where it belongs.
pub const HUSH: Score =
    Score { bpm: 138.0, steps: 20, tonic: 37, scale: [0, 1, 3, 5, 6, 8, 10], song: Some(&SONG), ..STAND_DOWN };

const SONG: Song = Song {
    bars: 24,
    winds: 12,
    beats: 5,
    // Four loud, two still, four loud, two still, eight loud, and four in which it goes away.
    chords: "0m 1 6m 0m 0o 0o 8 6m 1 0m 0o 0o 0m 1 6m 0m 8 6m 1 1 0m 0m 0o 0o",
    before: "0o 0o 0o 0o 0o 0o 1 1 0o 0o 6o 6o",
    loud: [-27.0, -23.5, -19.0, -18.5, -19.0, -25.0],
    plays: |page, layer| match layer {
        Layer::Air => page.hush_snow(),
        Layer::Pulse => page.hush_hides(),
        Layer::Drive => page.hush_guitars(),
        Layer::Drums => page.hush_drums(),
        Layer::Brass => page.hush_voice(),
        Layer::Peak => page.hush_ice(),
        Layer::Slow => page.slow(),
    },
    ends: Some((4, |page| page.hush_out())),
    lines: &[(0, FIRST), (6, SECOND), (12, THIRD)],
};

const FIRST: &str = "
    12:4A 15:6a 12:4O 7:6u | 13:4A 17:6a 13:10O | 18:4A 13:6a 9:10O | 12:14A _:6";
const SECOND: &str = "
    15:4A 20:6a 15:4O 12:6u | 18:4A 21:6a 18:10O | 17:4A 13:6a 8:10O | 7:14U _:6";
const THIRD: &str = "
    12:4A 15:6a 12:4O 7:6u | 13:4A 17:6a 20:10A | 21:4A 18:6a 13:10O | 19:14A _:6 |
    20:4A 15:6a 20:4A 24:6a | 21:4A 18:6a 21:10A | 20:4A 17:6a 13:4O 8:6u | 13:20A";
/// The same as it is left when nearly everything has gone.
const LAST: &str = "12:4U _:6 7:4U _:6 | 3:4U _:16 | 0:10U _:10 | _:20";

/// Somebody very small who doesn't sway.
const CHILD: Singer = Singer { small: 1.24, hard: 0.42, breath: 0.4, sways: 9.0, rough: 0.1, ..Singer::MAN };
const LOUD: [(u32, u32); 3] = [(0, 4), (6, 10), (12, 20)];
/// Two and three and two and three.
const LIMP: [f32; 4] = [0.0, 4.0, 10.0, 14.0];

impl Page<'_> {
    /// Leaves a hole right before each of the blows.
    fn hush_holes(&mut self) {
        for bar in [6, 12, 24] {
            self.dim(self.first(bar) - 5.0, self.first(bar) - 0.3, 0.0);
        }
    }

    fn hush_guitars(&mut self) {
        let all = ["0_0.0_____0_0.0_____", "0_0.0_____0.0.0.1.0.", "0_0.0_____0_0.0_____", "0_0.0.0.0.0_0.0_____"];
        for (from, to) in LOUD {
            self.riffs(from..to, &all, 1.0);
        }
        // Something is still on in there.
        for bar in [4, 5, 10, 11, 20, 21] {
            self.note(Voice::Drone, self.first(bar), self.score.tonic, 17.0, put(0.12, 0.0, 0.8, 0.2));
        }
        self.riff(20, 0, "0___________________", 1.0);
        self.hush_holes();
    }

    fn hush_drums(&mut self) {
        for (from, to) in LOUD {
            self.beats(Drum::Kick, from..to, &["X.x.X...x.X.x.X...xx", "X.x.X...x.X.x.X.xxxx"], put(0.85, 0.0, 0.2, 0.05));
            self.beats(Drum::Crack, from..to, &["....X.........X.....", "....X.........X...oo"], put(1.15, 0.0, 0.3, 0.45));
            self.beats(Drum::Great, from..to, &["X.........X........."], put(0.8, 0.0, 0.5, 0.4));
            self.beats(Drum::Plate, from..to, &["X...................", "...................."], put(0.6, -0.3, 0.8, 0.5));
            self.beats(Drum::OpenHat, from..to, &["X.X.X.X.X.X.X.X.X.X."], put(0.42, 0.3, 0.6, 0.08));
            self.hit(Drum::Crash, self.first(from), put(0.8, 0.3, 0.9, 0.4));
            self.hit(Drum::Quake, self.first(from), put(0.9, 0.0, 0.4, 0.3));
        }
        self.hit(Drum::Crash, self.first(16), put(0.7, -0.3, 0.9, 0.4));
        for bar in [4, 5, 10, 11] {
            self.hush_clock(bar, 0.5);
        }
        // The first lamp.
        for drum in [Drum::Quake, Drum::Great, Drum::Plate] {
            self.hit(drum, self.first(20), put(0.8, 0.0, 0.6, 0.6));
        }
        for bar in 20..24 {
            self.hush_clock(bar, 0.4);
        }
        self.hush_holes();
    }

    /// Five to a bar, and a heart that doesn't keep time with it.
    fn hush_clock(&mut self, bar: u32, level: f32) {
        for beat in 0..5 {
            let side = if beat % 2 == 0 { -0.6 } else { 0.6 };
            self.hit(Drum::Tick, self.first(bar) + beat as f32 * 4.0, put(level, side, 0.3, 0.35));
        }
        self.hit(Drum::Heart, self.first(bar), put(0.9 * level, 0.0, 0.2, 0.2));
        self.hit(Drum::Heart, self.first(bar) + 10.0, put(0.8 * level, 0.0, 0.2, 0.2));
    }

    fn hush_voice(&mut self) {
        for (bar, line) in [(0, FIRST), (6, SECOND), (12, THIRD)] {
            let sung = Singer { hard: 0.85, breath: 0.2, sways: 16.0, ..CHILD };
            self.vocal(bar, line, 12, (sung, bar), put(0.9, 0.0, 0.0, 0.5));
            self.vocal(bar, line, 12, (Singer { small: 1.16, ..sung }, bar + 1), put(0.45, -0.8, 0.0, 0.5));
            self.vocal(bar, line, 0, (Singer { small: 0.98, hard: 0.8, ..sung }, bar + 2), put(0.5, 0.8, 0.0, 0.5));
            // Somebody says all of it along under their breath.
            self.solo(Solo::Whisper, bar, line, (12, bar), put(0.42, -0.3, 0.0, 0.2));
            // Men who strike with it.
            for (index, at) in (0..words_bars(line)).flat_map(|bar| LIMP.map(|at| (bar, at))) {
                let chord = self.chord(bar + index);
                for tone in 0..3 {
                    let note = super::super::tape::near(chord.tone(tone), 14) + self.score.tonic;
                    self.note(Voice::Stab, self.first(bar + index) + at, note, 2.4, put(0.26, 0.0, 0.9, 0.4));
                }
            }
        }
        // "Sh."
        for bar in [4, 10] {
            self.solo(Solo::Whisper, bar, "0:8A _:12 | 0:3A 0:3E 0:6U _:8", (12, 40 + bar), put(0.5, -0.7, 0.0, 0.4));
            self.solo(Solo::Whisper, bar, "_:10 0:8A _:2 | _:14 0:1E _:5", (12, 41 + bar), put(0.5, 0.7, 0.0, 0.4));
            self.vocal(bar, "_:4 12:4U 7:4u 6:4u _:4 | 3:10U _:10", 12, (CHILD, 42 + bar), put(0.3, 0.0, 0.0, 0.8));
        }
        self.vocal(20, LAST, 12, (CHILD, 60), put(0.55, 0.0, 0.0, 0.8));
        self.solo(Solo::Whisper, 23, "0:12A _:8", (12, 61), put(0.6, 0.0, 0.0, 0.4));
        self.hush_holes();
    }

    fn hush_ice(&mut self) {
        for (from, to) in LOUD {
            self.hold(Voice::Tremolo, from..to, self.score.tonic + 38, put(0.6, 0.0, 1.0, 0.5));
            self.hold(Voice::Choir, from..to, self.score.tonic + 26, put(0.6, 0.0, 1.0, 0.6));
        }
        for bar in [4, 5, 10, 11, 20, 21, 22] {
            self.hush_glass(bar, 0.5);
        }
        self.hush_holes();
    }

    /// Four notes from a box, one of which is wrong.
    fn hush_glass(&mut self, bar: u32, level: f32) {
        let turn = bar as usize % 3;
        for (index, at) in LIMP.into_iter().enumerate() {
            let note = [[12, 15, 18, 13], [12, 6, 15, 18], [24, 18, 15, 13]][turn][index];
            self.note(
                Voice::Glass,
                self.first(bar) + at,
                self.score.tonic + 36 + note,
                6.0,
                put(level, 0.5 - 0.3 * index as f32, 0.6, 0.9),
            );
        }
    }

    /// You could think nobody is there.
    fn hush_hides(&mut self) {
        for bar in 0..12 {
            self.hush_clock(bar, if bar < 6 { 0.5 } else { 0.65 });
            if bar % 2 == 1 || bar >= 6 {
                self.hush_glass(bar, 0.34);
            }
            self.note(
                Voice::Drone,
                self.first(bar),
                self.score.tonic + if bar % 4 == 3 { 1 } else { 0 },
                18.0,
                put(0.35, 0.0, 0.8, 0.3),
            );
        }
        for bar in [2, 5, 8] {
            self.solo(Solo::Whisper, bar, "0:8A _:12", (12, 70 + bar), put(0.55, if bar == 5 { 0.8 } else { -0.8 }, 0.0, 0.4));
        }
        self.tune(Voice::Low, 0, HIDES, 12, put(0.75, 0.0, 0.8, 0.8));
        // Here it nearly gives itself away.
        for (bar, hard) in [(3, 0.6), (7, 0.9)] {
            let at = self.first(bar) + 14.0;
            self.note(Voice::Stab, at, self.score.tonic, 2.0, put(hard, 0.6, 0.6, 0.8));
            self.note(Voice::Stab, at, self.score.tonic + 13, 2.0, put(0.6 * hard, 0.6, 0.6, 0.8));
            self.hit(Drum::Great, at, put(hard, 0.5, 0.5, 0.8));
        }
        self.beats(Drum::Great, 8..12, &["X...x.....X...x.....", "X...x.....X.x.X.x.xx"], put(0.6, 0.0, 0.5, 0.4));
        self.picks(Voice::Spiccato, 8..12, &["00000000000000000000"], (0, 1.0), put(0.5, 0.0, 0.7, 0.3));
        for bar in 8..12 {
            let level = 0.15 + 0.12 * (bar - 8) as f32;
            for (note, side) in [(24, -0.5), (25, 0.5)] {
                self.note(
                    Voice::Tremolo,
                    self.first(bar),
                    self.score.tonic + note + bar as i32 - 8,
                    20.0,
                    put(level, side, 0.8, 0.5),
                );
            }
        }
    }

    fn hush_snow(&mut self) {
        for bar in (0..24).step_by(4) {
            self.note(Voice::Drone, self.first(bar), self.score.tonic - 12, 76.0, put(0.5, 0.0, 0.7, 0.3));
            self.hush_glass(bar, 0.4);
            self.hush_glass(bar + 2, 0.25);
        }
        for bar in [1, 13] {
            self.vocal(bar, FIRST, 12, (Singer { hard: 0.3, ..CHILD }, 80 + bar), put(0.6, 0.0, 0.0, 1.0));
        }
        self.hold(Voice::Tremolo, 8..24, self.score.tonic + 38, put(0.16, 0.0, 1.0, 0.8));
    }

    /// One blow, and then the last of the lamps.
    fn hush_out(&mut self) {
        self.vocal(
            0,
            "12:4A 15:6a 12:4A 18:6a | 19:12A",
            12,
            (Singer { hard: 0.8, breath: 0.2, ..CHILD }, 90),
            put(0.8, 0.0, 0.0, 0.6),
        );
        for (at, root) in [(0.0, 0), (4.0, 0), (10.0, 1), (14.0, 6), (20.0, 0)] {
            for drum in [Drum::Great, Drum::Crack, Drum::Plate, Drum::Kick] {
                self.hit(drum, at, put(if at == 20.0 { 0.9 } else { 0.55 }, 0.0, 0.6, 0.4));
            }
            let long = if at == 20.0 { 14.0 } else { 3.4 };
            self.note(Voice::Power, at, self.score.tonic + root, long, put(0.8, 0.0, 1.0, 0.15));
            self.note(Voice::Trombones, at, self.score.tonic + root, long, put(0.6, 0.0, 0.8, 0.4));
        }
        self.hit(Drum::Quake, 20.0, put(1.0, 0.0, 0.4, 0.4));
        self.solo(Solo::Whisper, 2, "0:10A _:10", (12, 91), put(0.6, 0.0, 0.0, 0.5));
        for (index, note) in [18, 15, 12, 6, 0].into_iter().enumerate() {
            let at = 44.0 + 6.0 * index as f32;
            self.note(Voice::Glass, at, self.score.tonic + 36 + note, 6.0, put(0.5 - 0.08 * index as f32, 0.0, 0.7, 0.9));
        }
    }
}

const HIDES: &str = "
    _:8 7:4 3:8 | 0:20 | _:8 6:4 3:8 | 1:20 | _:8 12:4 7:8 | 3:20 | _:8 13:4 8:8 | 5:12 8:8 | 6:20 | 3:20 | 9:20 | 12:12 _:8";

/// How many bars of five a line has.
fn words_bars(line: &str) -> u32 {
    super::words(line).map(|word| word.long).sum::<u32>() / 20
}
