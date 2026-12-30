//! Vigil's. A lullaby, for whoever is asleep behind that wall. As long as the shield is shut all there is to hear is a
//! box with a comb in it and a woman who sings under her breath. When it opens, it is still the same lullaby.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::tape::{Layer, Page, put};
use super::Song;

/// E flat minor, in three.
pub const VIGIL: Score =
    Score { bpm: 96.0, steps: 12, tonic: 39, scale: [0, 2, 3, 5, 7, 8, 11], song: Some(&SONG), ..STAND_DOWN };

const SONG: Song = Song {
    bars: 32,
    winds: 16,
    beats: 3,
    // Open for eight, shut for four, and so on. It ends open.
    chords: "0m 10 8 3 5m 0m 8 7 8 10 5m 7 0m 10 8 3 5m 0m 7 0m 8 3 1 7 0m 10 8 3 5m 1 7 0m",
    before: "0m 10 8 3 5m 0m 8 7 0m 10 8 3 5m 1 7 7",
    loud: [-25.0, -23.0, -21.5, -20.0, -17.8, -21.5],
    plays: |page, layer| match layer {
        Layer::Air => page.vigil_sleeps(),
        Layer::Pulse => page.vigil_shut(),
        Layer::Drive => page.vigil_guitars(),
        Layer::Drums => page.vigil_drums(),
        Layer::Brass => page.vigil_sings(),
        Layer::Peak => page.vigil_gate(),
        Layer::Slow => page.slow(),
    },
    ends: Some((8, |page| page.vigil_watch_ends())),
    lines: &[(0, CRADLE), (8, HUMMED), (12, CRADLE_HOME), (20, HUMMED_LOW), (24, CRADLE_LAST), (24, OVER)],
};

/// Down, and down, and then up over the edge to see whether anybody is asleep yet.
const CRADLE: &str = "
    12:8A 7:4a | 10:8A 5:4a | 8:4A 12:4a 15:4a | 19:8A 15:4a | 17:8A 12:4a | 15:8A 12:4a | 12:4A 8:4a 15:4a | 14:9A _:3";
const CRADLE_HOME: &str = "
    12:8A 7:4a | 10:8A 5:4a | 8:4A 12:4a 15:4a | 19:8A 15:4a | 17:8A 12:4a | 15:8A 19:4a | 14:4A 11:4a 14:4a | 12:9A _:3";
const CRADLE_LAST: &str = "
    12:8A 7:4a | 10:8A 5:4a | 8:4A 12:4a 15:4a | 19:8A 15:4a | 20:8A 17:4a | 17:8A 13:4a | 14:4A 11:4a 14:4a | 12:9A _:3";
const OVER: &str = "
    19:12A | 17:12a | 20:8A 24:4a | 22:12A | 24:8A 20:4a | 25:12A | 23:8A 19:4a | 24:9A _:3";
const HUMMED: &str = "15:12A | 14:12a | 12:8A 8:4a | 11:9A _:3";
const HUMMED_LOW: &str = "12:12A | 10:12a | 8:8A 5:4a | 7:9A _:3";

const NURSE: Singer = Singer { small: 1.13, hard: 0.42, breath: 0.24, sways: 30.0, rough: 0.0 };
const GUARDS: Singer = Singer { small: 1.0, hard: 0.95, breath: 0.12, sways: 22.0, rough: 0.2 };
const ROW: [(f32, f32); 5] = [(1.0, 0.0), (0.93, -0.7), (1.06, 0.7), (1.14, -0.95), (1.18, 0.95)];
/// While the shield is shut.
const SHUT: [(u32, u32); 2] = [(8, 12), (20, 24)];
const OPEN: [(u32, u32); 3] = [(0, 8), (12, 20), (24, 32)];

impl Page<'_> {
    /// What is left of a band behind so much steel.
    fn vigil_wall(&mut self) {
        for (from, to) in SHUT {
            self.muffle(self.first(from), self.first(to), 210.0, 0.5);
        }
    }

    fn vigil_guitars(&mut self) {
        self.riffs(0..8, &["0___0.0.0.0.", "0___0.0.0_0_"], 0.85);
        self.riffs(8..12, &["0___0...0..."], 0.8);
        self.riffs(12..20, &["0_0_0.0.0.0.", "0___0.0.0000"], 0.95);
        self.riffs(20..24, &["0___0...0...", "0___0...0.0."], 0.8);
        self.riffs(24..32, &["0_00000_0000", "0_0000000000"], 1.0);
        self.roots_at(Voice::Power, 24..32, &["X..........."], (0, 11.0), put(0.5, 0.0, 1.0, 0.1));
        self.vigil_wall();
    }

    fn vigil_drums(&mut self) {
        // One step of something very heavy to each bar, and two more that get out of its way.
        self.beats(Drum::Great, 0..32, &["X...........", "X.........x."], put(1.0, 0.0, 0.5, 0.45));
        self.beats(Drum::Kick, 0..32, &["X.....x.....", "X.......x.x."], put(0.85, 0.0, 0.2, 0.05));
        for (from, to) in OPEN {
            self.beats(Drum::Crack, from..to, &["....x...X...", "....x...X..x"], put(1.0, 0.0, 0.3, 0.5));
            self.beats(Drum::OpenHat, from..to, &["X...X...X..."], put(0.4, 0.3, 0.6, 0.1));
        }
        self.beats(Drum::Tall, 12..20, &["..........xx"], put(0.6, 0.4, 0.7, 0.4));
        self.beats(Drum::Kick, 24..32, &["..x.x.x.x.x."], put(0.7, 0.0, 0.2, 0.05));
        self.beats(Drum::Tall, 24..32, &["..x..x....xx", "..x..x..xxXX"], put(0.65, 0.4, 0.7, 0.4));
        self.beats(Drum::Stomp, 8..12, &["....x...x..."], put(0.7, 0.0, 0.5, 0.2));
        self.beats(Drum::Stomp, 20..24, &["....x...x..."], put(0.7, 0.0, 0.5, 0.2));
        for bar in [2, 4, 6, 14, 16, 18, 26, 28, 30] {
            self.hit(Drum::Crash, self.first(bar), put(0.45, 0.35, 0.9, 0.35));
        }
        self.vigil_wall();
        for (from, to) in OPEN {
            // The gate flies open, and falls shut.
            for (drum, level) in [(Drum::Quake, 1.0), (Drum::Plate, 0.8), (Drum::Crash, 0.8), (Drum::Anvil, 0.45)] {
                self.hit(drum, self.first(from), put(level, 0.0, 0.8, 0.5));
            }
            if to < 32 {
                self.hit(Drum::Anvil, self.first(to), put(0.55, 0.0, 0.8, 0.7));
                self.hit(Drum::Great, self.first(to), put(0.9, 0.0, 0.5, 0.7));
                // Air that is drawn in behind it.
                self.hit(Drum::Swell, self.first(to + 3) - 6.0, put(0.55, 0.0, 1.0, 0.3));
            }
        }
    }

    fn vigil_sings(&mut self) {
        for (bar, line, take) in [(0, CRADLE, 0), (12, CRADLE_HOME, 10), (24, CRADLE_LAST, 20)] {
            let more = if bar == 0 { 0.95 } else { 1.0 };
            self.tune(Voice::Horns, bar, line, 12, put(0.95 * more, -0.15, 0.7, 0.4));
            self.tune(Voice::Trombones, bar, line, 0, put(0.7 * more, 0.15, 0.7, 0.4));
            self.tune(Voice::Lead, bar, line, 12, put(0.55 * more, 0.25, 0.6, 0.3));
            self.tune(Voice::Tines, bar, line, 36, put(0.3, 0.0, 0.5, 0.4));
            let many = if bar == 0 { 3 } else { 5 };
            self.crowd(bar, line, 12, (GUARDS, take), &ROW[..many], put(0.5, 0.0, 0.0, 0.45));
        }
        for ((from, _), line) in SHUT.into_iter().zip([HUMMED, HUMMED_LOW]) {
            self.vigil_box(from..from + 4, 0.42);
            self.vocal(from, line, 12, (NURSE, 30 + from), put(0.55, 0.0, 0.0, 0.5));
            self.vocal(from, line, 12, (Singer { small: 1.17, ..NURSE }, 31 + from), put(0.22, 0.5, 0.0, 0.6));
        }
    }

    /// The comb plays the chord round and round, one tooth for every eighth.
    fn vigil_box(&mut self, bars: std::ops::Range<u32>, level: f32) {
        self.picks(Voice::Tines, bars, &["0.2.1.3.1.2.", "0.2.1.3.4.3."], (36, 3.0), put(level, -0.1, 0.5, 0.5));
    }

    fn vigil_gate(&mut self) {
        let tonic = self.score.tonic;
        for (from, to) in OPEN {
            self.hold(Voice::Choir, from..to, tonic + 29, put(0.6, 0.0, 1.0, 0.6));
            self.hold(Voice::Strings, from..to, tonic + 26, put(0.55, 0.0, 1.0, 0.5));
            self.chords_at(Voice::Stab, from..to, &["....X...X..."], (18, 2.2), put(0.42, 0.1, 0.8, 0.4));
        }
        self.over(12..20);
        self.tune(Voice::Strings, 24, OVER, 24, put(0.7, -0.2, 1.0, 0.5));
        self.tune(Voice::Tremolo, 24, OVER, 24, put(0.45, 0.2, 1.0, 0.5));
        for (from, _) in SHUT {
            self.vigil_horn(from, 0.6);
        }
    }

    /// A horn on a rock, for ships that can't see it.
    fn vigil_horn(&mut self, bar: u32, level: f32) {
        self.note(Voice::Trombones, self.first(bar), self.score.tonic, 20.0, put(level, 0.4, 0.8, 1.2));
        self.note(Voice::Trombones, self.first(bar) + 0.6, self.score.tonic - 12, 20.0, put(0.8 * level, 0.4, 0.8, 1.2));
    }

    /// It has not opened yet, and it isn't in a hurry. It walks.
    fn vigil_shut(&mut self) {
        self.riffs(8..16, &["0___0...0...", "0___0...0.0."], 0.9);
        self.beats(Drum::Great, 4..8, &["X..........."], put(0.7, 0.0, 0.5, 0.4));
        self.beats(Drum::Great, 8..16, &["X...........", "X.........x."], put(1.0, 0.0, 0.5, 0.4));
        self.beats(Drum::Stomp, 8..16, &["....x...x..."], put(0.7, 0.0, 0.5, 0.2));
        self.hold(Voice::Low, 8..16, self.score.tonic + 12, put(0.5, 0.0, 1.0, 0.5));
        self.muffle(0.0, self.first(16), 260.0, 1.0);
        self.tune(Voice::Tines, 0, CRADLE, 24, put(0.8, 0.0, 0.5, 0.5));
        self.tune(Voice::Tines, 8, CRADLE, 24, put(0.7, 0.0, 0.5, 0.5));
        self.vigil_box(4..16, 0.4);
        self.vocal(8, HUMS, 12, (NURSE, 40), put(0.95, 0.0, 0.0, 0.5));
        for bar in [0, 6, 12] {
            self.vigil_horn(bar, 0.55);
        }
        // The locks, one by one.
        for (bar, level) in [(12, 0.2), (13, 0.25), (14, 0.3), (15, 0.4)] {
            self.hit(Drum::Anvil, self.first(bar), put(level, 0.4 - 0.25 * (bar - 12) as f32, 0.5, 0.7));
        }
        self.hit(Drum::Swell, self.first(15), put(0.6, 0.0, 1.0, 0.3));
    }

    fn vigil_sleeps(&mut self) {
        self.tune(Voice::Tines, 0, CRADLE, 24, put(0.7, 0.0, 0.5, 0.7));
        self.vigil_box(4..20, 0.36);
        self.vocal(8, HUMMED, 12, (NURSE, 50), put(0.7, 0.0, 0.0, 0.9));
        self.tune(Voice::Tines, 12, CRADLE_HOME, 24, put(0.7, 0.0, 0.5, 0.7));
        self.vocal(24, CRADLE_LAST_HUMMED, 12, (NURSE, 51), put(0.7, 0.0, 0.0, 0.9));
        for bar in [0, 8, 20, 28] {
            self.vigil_horn(bar, 0.4);
        }
        self.hold(Voice::Low, 12..32, self.score.tonic + 12, put(0.2, 0.0, 1.0, 0.8));
    }

    /// "Somebody else has the next watch." One more time, wide open, and then the box runs down.
    fn vigil_watch_ends(&mut self) {
        self.chords_are("5m 1 7 0m 0m 0m 0m 0m");
        let line = "20:8A 17:4a | 17:8A 13:4a | 14:4A 11:4a 14:4a | 12:12A";
        self.tune(Voice::Horns, 0, line, 12, put(1.0, -0.15, 0.7, 0.5));
        self.tune(Voice::Trombones, 0, line, 0, put(0.7, 0.15, 0.7, 0.5));
        self.crowd(0, line, 12, (GUARDS, 60), &ROW, put(0.42, 0.0, 0.0, 0.5));
        self.riffs(0..3, &["0_0_0.0.0.0."], 0.9);
        self.riff(3, 0, "0___________", 1.0);
        self.beats(Drum::Great, 0..3, &["X.........x."], put(1.0, 0.0, 0.5, 0.5));
        self.beats(Drum::Crack, 0..3, &["....x...X..."], put(1.0, 0.0, 0.3, 0.5));
        for at in [0.0, 36.0] {
            for drum in [Drum::Quake, Drum::Plate, Drum::Crash, Drum::Great] {
                self.hit(drum, at, put(0.8, 0.0, 0.8, 0.5));
            }
        }
        self.hit(Drum::Anvil, 47.0, put(0.5, 0.0, 0.8, 0.8));
        // Each tooth comes a little later than it should.
        let mut at = 52.0;
        for (index, note) in [12, 7, 10, 5, 8, 7, 0].into_iter().enumerate() {
            self.note(Voice::Tines, at, self.score.tonic + 24 + note, 6.0, put(0.7 - 0.05 * index as f32, 0.0, 0.5, 0.7));
            at += 3.6 + 0.75 * index as f32;
        }
        self.vocal(5, "3:12A | 0:14A _:10", 12, (NURSE, 65), put(0.6, 0.0, 0.0, 0.8));
    }
}

/// Under the comb, in the time between its notes.
const HUMS: &str = "
    3:12A | 2:12a | 3:8A 0:4a | 7:9A _:3 | 8:12A | 5:8A 8:4a | 2:8A -1:4a | 2:9A _:3";
const CRADLE_LAST_HUMMED: &str = "
    12:8A 7:4a | 10:8A 5:4a | 8:4A 12:4a 15:4a | 10:9A _:3 | 8:8A 5:4a | 5:8A 1:4a | 2:4A -1:4a 2:4a | 0:9A _:3";
