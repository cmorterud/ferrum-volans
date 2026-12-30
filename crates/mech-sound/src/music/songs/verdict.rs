//! Verdict's. Somebody whistles, a long way off, and has nowhere to be. Everything else is waiting: a guitar that
//! trembles, a bell, a choir that won't say what it knows. And every eight bars all of it stops, for one shot.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::solo::Solo;
use super::super::tape::{Layer, Page, put};
use super::Song;

/// A minor. The slowest of all of them that still has a horse in it.
pub const VERDICT: Score = Score { bpm: 96.0, tonic: 45, scale: [0, 2, 3, 5, 7, 8, 11], song: Some(&SONG), ..STAND_DOWN };

const SONG: Song = Song {
    bars: 24,
    winds: 12,
    beats: 4,
    chords: "0m 0m 8 8 5m 1 7 7 0m 10 8 3 5m 1 7 7 0m 10 3 8 5m 0m 1 7",
    before: "0m 0m 0m 0m 8 8 5m 5m 1 1 7 7",
    loud: [-25.0, -23.0, -21.5, -20.0, -18.5, -22.0],
    plays: |page, layer| match layer {
        Layer::Air => page.verdict_after(),
        Layer::Pulse => page.verdict_waits(),
        Layer::Drive => page.verdict_guitars(),
        Layer::Drums => page.verdict_rides(),
        Layer::Brass => page.verdict_whistles(),
        Layer::Peak => page.verdict_choir(),
        Layer::Slow => page.slow(),
    },
    ends: Some((5, |page| page.verdict_leaves())),
    lines: &[(0, WHISTLED), (8, ANSWERED), (16, JUDGED), (16, ABOVE)],
};

/// It leans on the third, lets go of it, and looks up again.
const WHISTLED: &str = "
    15:12A 14:2a 15:2a | 12:12A _:4 | 20:10A 19:2a 17:4a | 15:12A _:4 |
    17:6A 20:6a 24:4A | 20:4A 17:4a 13:8A | 14:12A 11:4a | _:16";
const ANSWERED: &str = "
    15:8A 14:2a 15:2a 19:4A | 17:10A 14:2a 10:4a | 12:6A 15:6a 20:4A | 19:12A _:4 |
    20:6A 17:6a 12:4A | 13:6A 17:6a 20:4A | 19:8A 23:8a | _:16";
/// The choir's, when it says it after all.
const JUDGED: &str = "
    12:6O 15:6o 19:4O | 17:8O 14:8o | 15:6O 19:6o 22:4O | 20:12O 15:4o |
    17:6O 20:6o 24:4O | 19:12O 15:4o | 17:4O 20:4o 25:8O | _:16";
const ABOVE: &str = "
    19:14A _:2 | 22:10A 21:2a 22:4a | 19:14A _:2 | 24:10A 22:2a 20:4a |
    20:14A _:2 | 24:10A 22:2a 19:4a | 20:4A 17:4a 13:8A | _:16";

const JURY: [(f32, f32); 6] = [(1.0, -0.2), (0.94, -0.7), (1.05, 0.7), (0.9, 0.35), (1.02, -0.95), (0.97, 0.95)];
const STERN: Singer = Singer { small: 1.0, hard: 0.85, breath: 0.12, sways: 18.0, rough: 0.15 };
/// The bars in which it fires.
const SHOTS: [u32; 3] = [7, 15, 23];

impl Page<'_> {
    /// Nobody plays while it aims, or for a while after.
    fn verdict_hush(&mut self) {
        for bar in SHOTS {
            self.dim(self.first(bar) - 2.5, self.first(bar + 1) - 0.1, 0.04);
        }
    }

    fn verdict_whistles(&mut self) {
        self.solo(Solo::Lips, 0, WHISTLED, (24, 0), put(0.72, 0.0, 0.0, 0.6));
        self.solo(Solo::Lips, 8, ANSWERED, (24, 1), put(0.72, 0.0, 0.0, 0.6));
        self.tune(Voice::Twang, 8, ANSWERED, 0, put(0.7, -0.3, 0.2, 0.4));
        self.crowd(16, JUDGED, 0, (STERN, 10), &JURY, put(0.56, 0.0, 0.0, 0.45));
        self.tune(Voice::Twang, 16, JUDGED, 12, put(0.5, 0.3, 0.2, 0.4));
        self.solo(Solo::Lips, 16, ABOVE, (24, 2), put(0.62, 0.0, 0.0, 0.7));
        self.verdict_hush();
    }

    /// A hand that has all day, and later on a second guitar that hasn't.
    fn verdict_guitars(&mut self) {
        self.picks(Voice::Twang, 0..7, &["0..01...2..01.2.", "0..01...2..3..2."], (0, 2.6), put(1.5, -0.25, 0.3, 0.35));
        self.roots_at(Voice::Bass, 0..7, &["X.......x......."], (0, 7.0), put(0.8, 0.0, 1.0, 0.0));
        self.picks(Voice::Twang, 8..15, &["0..00.0.0..00.0.", "0..00.0.0..01.2."], (0, 1.6), put(1.2, 0.35, 0.3, 0.3));
        self.riffs(8..14, &["0_______________", "0_______0_____0_"], 0.7);
        self.riff(14, 7, "0_____0_0_0_0...", 0.8);
        self.riffs(16..22, &["0.000.000.000.00", "0.000.000.0_0_0_"], 0.95);
        self.riff(22, 1, "0_____0_0_0_0...", 1.0);
        self.roots_at(Voice::Power, 16..22, &["X..............."], (0, 15.0), put(0.4, 0.0, 1.0, 0.1));
        self.verdict_hush();
    }

    fn verdict_rides(&mut self) {
        // Hooves, a long way off, then less far.
        self.beats(Drum::Field, 0..7, &["x.oxo.ox..oxo.ox", "x.oxo.oxx.oxo.xx"], put(0.4, 0.15, 0.5, 0.4));
        self.beats(Drum::Stomp, 0..7, &["X.......x......."], put(0.6, 0.0, 0.6, 0.45));
        self.beats(Drum::Great, 0..7, &["X.............x.", "X.........x....."], put(0.8, 0.0, 0.5, 0.5));
        self.beats(Drum::Field, 8..15, &["X.oxx.oxX.oxx.ox", "X.oxx.oxX.oxx.xx"], put(0.45, 0.15, 0.5, 0.35));
        self.beats(Drum::Kick, 8..15, &["X.....x.X.......", "X.....x.X..x..x."], put(0.8, 0.0, 0.2, 0.06));
        self.beats(Drum::Crack, 8..15, &["....X.......X..."], put(0.8, 0.0, 0.3, 0.5));
        self.beats(Drum::Great, 8..15, &["X.......x......."], put(0.8, 0.0, 0.5, 0.5));
        self.beats(Drum::Kick, 16..23, &["X.xxX.xxX.xxX.xx"], put(0.75, 0.0, 0.2, 0.05));
        self.beats(Drum::Crack, 16..23, &["....X.......X...", "....X.......X..x"], put(1.0, 0.0, 0.3, 0.5));
        self.beats(Drum::Great, 16..23, &["X.......X.....x."], put(1.0, 0.0, 0.5, 0.5));
        self.beats(Drum::Tall, 16..23, &["..x...x...x...xx", "..x...x...x.xxXX"], put(0.55, 0.4, 0.7, 0.4));
        self.beats(Drum::OpenHat, 16..23, &["X...X...X...X..."], put(0.35, 0.3, 0.6, 0.1));
        for bar in [8, 12, 16, 18, 20] {
            self.hit(Drum::Crash, self.first(bar), put(if bar == 16 { 0.9 } else { 0.5 }, 0.35, 0.9, 0.4));
        }
        for bar in SHOTS {
            // Somebody stops breathing. Only that.
            self.dim(self.first(bar) - 2.5, self.first(bar) - 0.05, 0.03);
            self.verdict_fires(self.first(bar), 1.0);
        }
        // At the end it is two.
        self.verdict_fires(self.first(23) + 6.0, 0.9);
    }

    fn verdict_fires(&mut self, at: f32, level: f32) {
        self.hit(Drum::Shot, at, put(1.5 * level, 0.0, 0.5, 0.5));
        self.hit(Drum::Quake, at, put(0.7 * level, 0.0, 0.4, 0.3));
        self.hit(Drum::Great, at, put(0.7 * level, 0.0, 0.5, 0.7));
    }

    fn verdict_choir(&mut self) {
        let tonic = self.score.tonic;
        for bar in [0, 4, 8, 12, 16, 20] {
            self.note(Voice::Bell, self.first(bar), tonic + 12, 16.0, put(0.75, 0.3, 0.8, 0.7));
        }
        self.hold(Voice::Low, 2..7, tonic + 12, put(0.4, 0.0, 1.0, 0.6));
        self.hold(Voice::Low, 8..15, tonic + 12, put(0.55, 0.0, 1.0, 0.5));
        self.hold(Voice::Strings, 8..15, tonic + 26, put(0.4, 0.0, 1.0, 0.5));
        self.hold(Voice::Low, 16..23, tonic + 14, put(0.6, 0.0, 1.0, 0.5));
        self.hold(Voice::Choir, 16..23, tonic + 26, put(0.55, 0.0, 1.0, 0.6));
        self.roots_at(Voice::Trombones, 16..23, &["X.......x......."], (0, 7.0), put(0.6, 0.0, 0.8, 0.4));
        self.over(16..23);
        // Somebody draws a very long bow over one string, up to where it stops.
        for bar in [6, 14, 22] {
            for step in 0..6 {
                let level = 0.1 + 0.07 * step as f32;
                self.note(Voice::Tremolo, self.first(bar) + 2.0 * step as f32, tonic + 38 + step, 2.2, put(level, 0.0, 1.0, 0.6));
            }
        }
        self.verdict_hush();
    }

    /// It has seen you long since. It walks to where it wants to stand.
    fn verdict_waits(&mut self) {
        let tonic = self.score.tonic;
        for (bar, long) in [(0, 60.0), (4, 30.0), (6, 30.0), (8, 30.0), (10, 28.0)] {
            let note = tonic + super::super::tape::near(self.chord(bar).root, -8);
            self.note(Voice::Drone, self.first(bar), note, long, put(0.45, 0.0, 0.8, 0.4));
        }
        for bar in [0, 4, 8] {
            self.note(Voice::Bell, self.first(bar), tonic + 12, 16.0, put(0.7, 0.3, 0.8, 0.8));
        }
        self.tune(Voice::Twang, 0, WAITS, 0, put(0.95, -0.2, 0.3, 0.6));
        self.solo(Solo::Lips, 2, "15:10A 14:2a 15:4a | 12:12A _:4", (24, 30), put(0.6, 0.4, 0.0, 1.0));
        self.solo(Solo::Lips, 6, "20:10A 19:2a 17:4a | 12:12A _:4", (24, 31), put(0.7, 0.2, 0.0, 0.9));
        self.solo(Solo::Lips, 10, "14:8A 11:4a 14:4a | 19:10A _:6", (24, 32), put(0.8, 0.0, 0.0, 0.8));
        // Boots, one for each half bar.
        self.beats(Drum::Stomp, 0..11, &["x.......x......."], put(0.55, 0.12, 0.5, 0.5));
        self.beats(Drum::Great, 4..8, &["x..............."], put(0.7, 0.0, 0.5, 0.6));
        self.beats(Drum::Great, 8..11, &["X.......x.....x."], put(0.7, 0.0, 0.5, 0.5));
        self.beats(Drum::Field, 6..11, &["o..oo..oo..oo.oo"], put(0.42, 0.15, 0.5, 0.5));
        self.hold(Voice::Tremolo, 8..11, tonic + 38, put(0.2, 0.0, 1.0, 0.6));
        // One round, and the bolt behind it.
        for (step, drum, level) in
            [(8.0, Drum::Tick, 1.0), (9.0, Drum::Field, 0.5), (11.0, Drum::Tick, 1.0), (11.4, Drum::Anvil, 0.16)]
        {
            self.hit(drum, self.first(11) + step, put(level, 0.2, 0.3, 0.3));
        }
        self.dim(self.first(11) + 13.0, self.first(12), 0.05);
    }

    fn verdict_after(&mut self) {
        self.solo(Solo::Lips, 0, WHISTLED, (24, 40), put(0.7, 0.0, 0.0, 1.0));
        self.picks(Voice::Twang, 0..24, &["0.......2...1...", "0.......3......."], (0, 6.0), put(0.8, -0.25, 0.3, 0.6));
        self.solo(Solo::Lips, 16, ABOVE, (12, 41), put(0.45, 0.3, 0.0, 1.0));
        for bar in [0, 8, 16] {
            self.note(Voice::Bell, self.first(bar), self.score.tonic + 12, 16.0, put(0.4, 0.3, 0.8, 1.0));
        }
        self.hold(Voice::Low, 8..24, self.score.tonic + 12, put(0.2, 0.0, 1.0, 0.8));
    }

    /// "Nothing further." It turns its back, and whistles on the way out.
    fn verdict_leaves(&mut self) {
        self.chords_are("0m 8 7 0m 0m");
        self.verdict_fires(0.0, 1.0);
        for (voice, level) in [(Voice::Power, 0.6), (Voice::Trombones, 0.6), (Voice::Low, 0.4)] {
            self.note(voice, 0.0, self.score.tonic, 13.0, put(level, 0.0, 0.9, 0.4));
        }
        self.note(Voice::Bell, 0.0, self.score.tonic + 12, 16.0, put(0.8, 0.3, 0.8, 0.8));
        for (bar, line, level) in [(1, "15:8A 14:2a 15:2a 12:4a", 0.8), (2, "14:10A 11:6a", 0.6), (3, "12:14A _:2", 0.42)] {
            self.solo(Solo::Lips, bar, line, (24, 50 + bar), put(level, 0.25 * bar as f32, 0.0, 1.0));
        }
        self.picks(Voice::Twang, 1..3, &["0...1...2...1..."], (0, 5.0), put(0.8, -0.2, 0.3, 0.5));
        self.chords_at(Voice::Twang, 3..4, &["X..............."], (6, 16.0), put(0.8, -0.2, 0.3, 0.7));
        for step in 0..7 {
            let level = 0.5 - 0.06 * step as f32;
            self.hit(Drum::Stomp, 16.0 + 8.0 * step as f32, put(level, 0.1 * step as f32, 0.4, 0.8));
        }
    }
}

const WAITS: &str = "
    0:6 7:2 8:8 | 7:16 | 0:6 7:2 8:8 | 12:16 | 8:6 15:2 14:8 | 12:16 | 5:6 12:2 8:8 | 5:16 | 1:6 8:2 5:8 | 13:16 |
    7:6 14:2 11:8 | 7:12 _:4";
