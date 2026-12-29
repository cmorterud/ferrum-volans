//! Marrow's. It charges, and all of them shout, and then there is nothing for two seconds. That is when to be afraid.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::solo::Solo;
use super::super::tape::{Layer, Page, Put, put};
use super::Song;

/// E, with the second note pushed down so far that it leans on the first.
pub const MARROW: Score = Score { bpm: 172.0, tonic: 40, scale: [0, 1, 3, 5, 7, 8, 10], song: Some(&SONG), ..STAND_DOWN };

const SONG: Song = Song {
    bars: 32,
    winds: 16,
    beats: 4,
    // Twice the charge, the same at half the pace, and a guitar that has had no sleep.
    chords: "0m 0m 1 3 5m 1 0m 0m 0m 0m 1 3 8 10 0m 0m 0m 0m 1 1 0m 0m 8 1 0m 3 1 0m 5m 8 1 1",
    before: "0m 0m 1 1 0m 0m 0m 0m 0m 0m 1 1 3 3 1 1",
    loud: [-25.0, -19.5, -19.0, -18.0, -19.5, -27.0],
    plays: |page, layer| match layer {
        Layer::Air => page.marrow_after(),
        Layer::Pulse => page.marrow_waits(),
        Layer::Drive => page.marrow_guitars(),
        Layer::Drums => page.marrow_drums(),
        Layer::Brass => page.marrow_shouts(),
        Layer::Peak => page.marrow_behind(),
        Layer::Slow => page.slow(),
    },
    ends: Some((6, |page| page.marrow_falls())),
    lines: &[(0, SHOUTS), (8, AGAIN), (16, HALF), (24, SLEEPLESS), (0, OVER), (8, OVER_AGAIN)],
};

const SHOUTS: &str = "
    12:2A 12:2A 12:2A 15:2A 19:8A | 20:2A 19:2e 15:2a 13:2e 12:8A | 13:2A 13:2A 13:2A 17:2A 20:8A |
    22:4A 20:4e 19:8A | 17:2A 17:2A 17:2A 20:2A 24:8A | 25:4A 24:4e 20:8A | 19:4A _:12 | _:16";
const AGAIN: &str = "
    12:2A 12:2A 12:2A 15:2A 19:8A | 22:4A 20:4e 19:8A | 20:2A 20:2A 20:2A 24:2A 25:8A |
    24:2A 22:6A 19:8A | 24:12A 20:4e | 26:8A 22:8A | 24:4A _:12 | _:16";
/// All of them at half the pace, arm in arm.
const HALF: &str = "
    12:10O 13:2e 12:4o | 15:16O | 13:10O 12:2e 10:4o | 8:14O _:2 | 12:10O 15:2e 17:4o | 19:16O | 20:8A 17:4e 15:4a |
    17:8A 13:6O _:2";
/// A guitar over the first two, where nobody can shout as high.
const OVER: &str = "
    24:4 19:4 15:4 19:4 | 24:4 27:4 24:8 | 25:4 20:4 17:4 20:4 | 27:4 26:4 22:8 | 29:4 24:4 20:4 24:4 | 32:4 29:4 25:8 |
    24:3 _:13 | _:16";
const OVER_AGAIN: &str = "
    24:4 19:4 15:4 19:4 | 27:4 24:4 31:8 | 29:4 25:4 20:4 25:4 | 26:4 31:4 27:8 | 32:4 27:4 24:4 27:4 | 34:4 29:4 26:8 |
    31:3 _:13 | _:16";
const SLEEPLESS: &str = "
    24:2 22:2 19:2 22:2 24:2 27:2 24:4 | 26:2 27:2 31:4 27:4 22:4 | 25:2 24:2 20:2 24:2 25:2 29:2 32:4 |
    31:3 31:3 31:2 27:2 24:2 22:2 19:2 | 29:2 27:2 24:2 20:2 24:2 29:2 32:4 | 36:6 32:2 31:2 27:2 24:4 |
    29:2 25:2 20:2 25:2 29:2 32:2 37:4 | 37:8 _:8";
/// What it always hums. Afterwards there is time for it.
const HUMS: &str = "
    0:4 0:4 3:4 7:20 | 8:4 7:4 3:4 1:4 0:16 | 1:4 1:4 5:4 8:20 | 7:32 | 12:4 12:4 10:4 7:20 | 8:4 12:4 15:8 12:16 |
    13:8 8:8 5:16 | 0:32";

/// Seven who have breath left for it, all of them hoarse.
const GANG: [(f32, f32); 7] = [(1.0, 0.0), (0.94, -0.75), (1.05, 0.75), (0.9, -0.4), (1.08, 0.4), (0.97, -1.0), (1.02, 1.0)];
const HOARSE: Singer = Singer { hard: 1.0, breath: 0.34, sways: 12.0, rough: 0.45, ..Singer::MAN };

/// Where nothing is: from the second beat of the seventh bar, two seconds.
const NOTHING: [(f32, f32); 2] = [(6.0, 8.0), (14.0, 16.0)];

impl Page<'_> {
    fn marrow_nothing(&mut self) {
        let steps = self.score.steps as f32;
        for (from, to) in NOTHING {
            self.dim(from * steps + 4.5, to * steps - 1.0, 0.0);
        }
    }

    fn marrow_guitars(&mut self) {
        let charge = ["0.000.000.000.00", "0.000.0_0.0_1_2_", "0.000.000.000.00", "0.000.0_0_0_0_0_"];
        self.riffs(0..6, &charge, 1.0);
        self.riffs(8..14, &charge, 1.0);
        for bar in [6, 14] {
            self.riff(bar, 0, "0__.............", 1.0);
        }
        // As one lifts something heavy.
        self.riffs(16..24, &["0_____0.0___....", "0_____0.0_0_1___"], 1.0);
        self.riffs(24..31, &["0.00.00.00.00.00", "0.00.00.0_0_1_2_"], 0.9);
        self.riff(31, 1, "0_______........", 1.0);
        self.marrow_nothing();
    }

    fn marrow_drums(&mut self) {
        let (kick, crack) = (put(0.85, 0.0, 0.2, 0.05), put(1.1, 0.0, 0.3, 0.3));
        // Running, and then running faster.
        self.beats(Drum::Kick, 0..6, &["X.....X.X.....X.", "X.....X.X...X.X."], kick);
        self.beats(Drum::Crack, 0..6, &["....X.......X...", "....X.......X...", "....X.......X...", "....X...X...X.X."], crack);
        self.beats(Drum::Kick, 8..14, &["XxxxXxxxXxxxXxxx"], put(0.72, 0.0, 0.2, 0.05));
        self.beats(Drum::Crack, 8..14, &["....X.......X...", "....X.......X...", "....X.......X...", "....X...X.X.XXXX"], crack);
        self.beats(Drum::Kick, 16..24, &["X.....X.X.......", "X.....X.X.X.x.x."], kick);
        self.beats(Drum::Crack, 16..24, &["............X...", "............X..."], put(1.25, 0.0, 0.4, 0.45));
        self.beats(Drum::Stomp, 16..24, &["X...X...X...X..."], put(0.9, 0.2, 0.8, 0.35));
        self.beats(Drum::Kick, 24..31, &["X.xxX.xxX.xxX.xx"], put(0.78, 0.0, 0.2, 0.05));
        self.beats(Drum::Crack, 24..31, &["....X.......X...", "....X.......X.oo"], crack);
        for bar in (0..6).chain(8..14).chain(24..31) {
            for step in (0..16).step_by(4) {
                self.hit(Drum::OpenHat, self.first(bar) + step as f32, put(0.55, 0.35, 0.6, 0.08));
            }
        }
        for bar in [0, 2, 4, 8, 10, 12, 16, 18, 20, 22, 24, 28] {
            self.hit(Drum::Crash, self.first(bar), put(0.7, if bar % 4 == 0 { 0.4 } else { -0.4 }, 0.8, 0.3));
        }
        for bar in [6, 14, 31] {
            for drum in [Drum::Kick, Drum::Crack, Drum::Plate, Drum::Great] {
                self.hit(drum, self.first(bar), put(0.9, 0.0, 0.5, 0.35));
            }
        }
        self.marrow_nothing();
        // Four on two sticks, and it comes.
        for (index, bar) in [7, 15].into_iter().enumerate() {
            let hard = 0.45 + 0.2 * index as f32;
            self.hit(Drum::Tick, self.first(bar) + 8.0, put(hard, 0.0, 0.5, 0.2));
            self.hit(Drum::Tick, self.first(bar) + 12.0, put(hard, 0.0, 0.5, 0.2));
        }
        for step in 0..8 {
            self.hit(Drum::Crack, self.first(31) + 8.0 + step as f32, put(0.3 + 0.08 * step as f32, 0.0, 0.4, 0.3));
        }
    }

    fn marrow_shouts(&mut self) {
        let how = put(0.5, 0.0, 0.0, 0.22);
        self.crowd(0, SHOUTS, 0, (HOARSE, 0), &GANG, how);
        self.crowd(8, AGAIN, 0, (HOARSE, 10), &GANG, how);
        self.crowd(16, HALF, 0, (Singer { breath: 0.2, sways: 25.0, ..HOARSE }, 20), &GANG, Put { level: 0.8, ..how });
        self.tune(Voice::Lead, 0, OVER, 12, put(0.4, 0.3, 0.6, 0.25));
        self.tune(Voice::Lead, 8, OVER_AGAIN, 12, put(0.4, -0.3, 0.6, 0.25));
        self.tune(Voice::Lead, 24, SLEEPLESS, 12, put(1.0, 0.0, 0.5, 0.35));
        // "Hey", on the other side of the beat.
        for bar in 24..31 {
            self.crowd(bar, "_:4 19:4A _:4 19:3A _:1", 0, (HOARSE, 30 + bar), &GANG[1..5], put(0.28, 0.0, 0.0, 0.3));
        }
        self.marrow_nothing();
    }

    /// Low brass on the roots, as there always is where somebody this size walks.
    fn marrow_behind(&mut self) {
        let brass = put(0.6, 0.0, 0.8, 0.4);
        for bars in [0..6, 8..14] {
            self.roots_at(Voice::Trombones, bars, &["X..............."], (2, 14.0), brass);
        }
        self.roots_at(Voice::Trombones, 16..24, &["X.....X.X......."], (2, 5.0), brass);
        self.hold(Voice::Low, 16..24, self.score.tonic + 14, put(0.4, 0.0, 1.0, 0.6));
        self.over(24..31);
        self.marrow_nothing();
        // Not quite nothing: something breathes in.
        for bar in [7, 15] {
            self.note(Voice::Tremolo, self.first(bar), self.score.tonic + 37, 16.0, put(0.2, 0.0, 1.0, 0.6));
        }
    }

    /// It stands there and waits for you to come nearer.
    fn marrow_waits(&mut self) {
        self.riffs(0..7, &["0.......0.......", "0.......0...0.0."], 0.75);
        self.riffs(8..15, &["0.000.000.000.00", "0.000.000.0_1_2_"], 0.8);
        self.beats(Drum::Great, 0..7, &["X.......x.......", "X.......x...x.x."], put(0.8, 0.0, 0.5, 0.4));
        self.beats(Drum::Kick, 8..15, &["X...X...X...X..."], put(0.75, 0.0, 0.2, 0.05));
        self.beats(Drum::Tall, 8..15, &["..x...x...x...x.", "..x...x...x.x.xx"], put(0.6, 0.4, 0.6, 0.3));
        self.beats(Drum::Tick, 0..7, &["X...X...X...X..."], put(0.24, 0.5, 0.6, 0.3));
        self.tune(Voice::Trombones, 0, WAITS, 0, put(0.75, 0.0, 0.8, 0.45));
        self.tune(Voice::Trombones, 8, WAITS, 0, put(0.7, 0.0, 0.8, 0.4));
        self.tune(Voice::Horns, 8, WAITS, 12, put(0.5, 0.2, 0.8, 0.5));
        for bar in [9, 11, 13] {
            self.crowd(bar, "_:8 12:3A _:1 12:3A _:1", 0, (HOARSE, 50 + bar), &GANG[..5], put(0.26, 0.0, 0.0, 0.4));
        }
        for bar in [7, 15] {
            self.dim(self.first(bar), self.first(bar + 1) - 1.0, 0.0);
        }
    }

    /// A box that plays by itself, in a room where nobody has slept.
    fn marrow_after(&mut self) {
        for bar in (0..32).step_by(8) {
            self.note(Voice::Drone, self.first(bar), self.score.tonic - 12, 120.0, put(0.5, 0.0, 0.7, 0.2));
        }
        self.tune(Voice::Glass, 0, HUMS, 36, put(0.4, 0.2, 0.7, 0.7));
        self.tune(Voice::Piano, 16, HUMS, 24, put(0.5, -0.2, 1.0, 0.7));
        self.beats(Drum::Tick, 0..32, &["X.......x......."], put(0.12, -0.4, 0.6, 0.5));
        self.hold(Voice::Low, 16..32, self.score.tonic + 14, put(0.3, 0.0, 1.0, 0.7));
    }

    /// One last charge, and this time what comes after it doesn't end.
    fn marrow_falls(&mut self) {
        let last = "12:2A 12:2A 12:2A 15:2A 19:8A | 20:2A 20:2A 20:2A 24:2A 25:8A | 24:14A";
        self.crowd(0, last, 0, (HOARSE, 70), &GANG, put(0.42, 0.0, 0.0, 0.3));
        self.tune(Voice::Lead, 0, last, 12, put(0.5, 0.2, 0.6, 0.3));
        for (bar, root, pattern) in [(0, 0, "0.000.000.000.00"), (1, 1, "0.000.0_0_0_0_0_"), (2, 0, "0_______________")] {
            self.riff(bar, root, pattern, 1.0);
        }
        self.beats(Drum::Kick, 0..2, &["XxxxXxxxXxxxXxxx"], put(0.7, 0.0, 0.2, 0.05));
        self.beats(Drum::Crack, 0..2, &["....X.......X...", "....X...X.X.XXXX"], put(1.0, 0.0, 0.3, 0.3));
        for drum in [Drum::Great, Drum::Plate, Drum::Crash, Drum::Quake] {
            self.hit(drum, 0.0, put(0.6, 0.0, 0.7, 0.3));
            self.hit(drum, 32.0, put(0.9, 0.0, 0.7, 0.5));
        }
        for (at, note) in [(56.0, 7), (64.0, 3), (72.0, 1), (80.0, 0)] {
            self.note(Voice::Glass, at, self.score.tonic + 36 + note, 8.0, put(0.35, 0.0, 0.8, 0.9));
        }
        self.solo(Solo::Whisper, 5, "12:12A", (0, 1), put(0.2, 0.0, 0.0, 0.6));
    }
}

/// Eight bars, and the last of them is empty.
const WAITS: &str = "
    0:2 0:2 0:2 3:2 7:8 | 8:2 7:2 3:2 1:2 0:8 | 1:2 1:2 1:2 5:2 8:8 | _:16 | 12:2 12:2 10:2 7:2 12:8 | 10:4 7:4 3:8 |
    8:2 7:2 3:2 1:2 0:8 | _:16";
