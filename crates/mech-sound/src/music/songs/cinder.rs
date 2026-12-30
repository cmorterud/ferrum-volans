//! Cinder's. A forge, two knives, and women who sing as if they had to be heard on the next mountain. Seven to a bar,
//! three blows and a breath. Each time it comes back there is more of it on fire.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::solo::Solo;
use super::super::tape::{Layer, Page, put};
use super::Song;

/// F sharp, major at heart, with a half tone over it that is much too close.
pub const CINDER: Score =
    Score { bpm: 168.0, steps: 14, tonic: 42, scale: [0, 1, 4, 5, 7, 8, 10], song: Some(&SONG), ..STAND_DOWN };

const SONG: Song = Song {
    bars: 48,
    winds: 24,
    beats: 7,
    // Four times three blows of four bars. The last two bars of each are for the steam.
    chords: "0 0 1 0 0 0 10m 1 5m 1 0 0
             0 0 1 0 0 0 10m 1 5m 1 0 0
             5m 5m 10m 1 0 0 1 0 10m 1 0 0
             0 0 1 0 0 0 10m 1 5m 1 0 0",
    before: "0 0 0 0 0 0 0 0 0 0 1 1 0 0 0 0 10m 10m 1 1 0 0 0 0",
    loud: [-25.0, -21.5, -21.5, -19.0, -18.5, -22.0],
    plays: |page, layer| match layer {
        Layer::Air => page.cinder_ash(),
        Layer::Pulse => page.cinder_kindles(),
        Layer::Drive => page.cinder_guitars(),
        Layer::Drums => page.cinder_forge(),
        Layer::Brass => page.cinder_sings(),
        Layer::Peak => page.cinder_burns(),
        Layer::Slow => page.slow(),
    },
    ends: Some((10, |page| page.cinder_spark())),
    lines: &[
        (0, CALL),
        (12, CALL),
        (24, HIGHER),
        (36, CALL),
        (0, NEXT_TO_IT),
        (24, NEXT_HIGHER),
        (24, FIDDLES),
        (36, LAST_FIDDLES),
    ],
};

const CALL: &str = "
    7:4A 8:4a 7:6E | 4:4A 5:4a 4:6E | 5:4A 8:4a 5:6E | 4:10A _:4 |
    12:4A 8:4a 7:6E | 4:4A 7:4a 12:6E | 10:4A 13:4a 10:6E | 8:10A _:4 |
    12:4A 17:4a 12:6E | 13:4A 8:4a 5:6E | 4:10A _:4 | _:14";
/// A second voice, as near to the first as it can stand.
const NEXT_TO_IT: &str = "
    4:4A 7:4a 4:6E | 0:4A 4:4a 0:6E | 1:4A 5:4a 1:6E | 0:10A _:4 |
    7:4A 7:4a 4:6E | 0:4A 4:4a 7:6E | 5:4A 10:4a 5:6E | 5:10A _:4 |
    8:4A 12:4a 8:6E | 8:4A 5:4a 1:6E | 0:10A _:4 | _:14";
const HIGHER: &str = "
    17:4A 20:4a 17:6E | 12:4A 17:4a 12:6E | 13:4A 17:4a 13:6E | 13:4A 12:4a 8:6A |
    12:4A 13:4a 12:6E | 7:4A 8:4a 7:6E | 13:4A 12:4a 8:6E | 7:10A _:4 |
    17:4A 13:4a 10:6E | 13:4A 8:4a 5:6E | 4:10A _:4 | _:14";
const NEXT_HIGHER: &str = "
    12:4A 17:4a 12:6E | 8:4A 12:4a 8:6E | 10:4A 13:4a 10:6E | 8:4A 8:4a 5:6A |
    7:4A 12:4a 7:6E | 4:4A 7:4a 4:6E | 8:4A 8:4a 5:6E | 4:10A _:4 |
    13:4A 10:4a 5:6E | 8:4A 5:4a 1:6E | 0:10A _:4 | _:14";
const FIDDLES: &str = "
    17:2A 20:1a 17:1a 12:2A 17:1a 12:1a 8:2A 12:1a 13:1a 12:2A | 20:2A 17:1a 20:1a 24:2A 20:1a 17:1a 12:2A 13:1a 12:1a 8:2A |
    13:2A 17:1a 13:1a 10:2A 13:1a 17:1a 22:2A 20:1a 17:1a 13:2A | 20:2A 17:1a 13:1a 17:2A 13:1a 12:1a 8:2A 13:1a 17:1a 20:2A |
    19:2A 20:1a 19:1a 16:2A 19:1a 16:1a 12:2A 13:1a 16:1a 19:2A | 24:2A 20:1a 19:1a 16:2A 13:1a 12:1a 16:2A 19:1a 16:1a 12:2A |
    13:2A 17:1a 20:1a 17:2A 13:1a 17:1a 20:2A 17:1a 13:1a 8:2A | 7:2A 12:1a 16:1a 19:2A 16:1a 12:1a 16:4A _:2 |
    22:2A 20:1a 17:1a 13:2A 17:1a 13:1a 10:2A 13:1a 17:1a 22:2A | 20:2A 17:1a 13:1a 17:2A 20:1a 17:1a 13:2A 12:1a 13:1a 8:2A |
    12:10A _:4 | _:14";
const LAST_FIDDLES: &str = "
    24:2A 20:1a 19:1a 16:2A 19:1a 20:1a 19:2A 16:1a 13:1a 12:2A | 16:2A 13:1a 12:1a 16:2A 19:1a 16:1a 24:2A 20:1a 19:1a 16:2A |
    25:2A 20:1a 17:1a 20:2A 17:1a 13:1a 17:2A 20:1a 25:1a 20:2A | 24:2A 19:1a 16:1a 19:2A 16:1a 12:1a 16:4A _:2 |
    24:2A 25:1a 24:1a 19:2A 24:1a 19:1a 16:2A 19:1a 20:1a 19:2A | 16:2A 19:1a 16:1a 12:2A 16:1a 19:1a 24:2A 19:1a 16:1a 12:2A |
    22:2A 17:1a 13:1a 17:2A 22:1a 25:1a 29:2A 25:1a 22:1a 17:2A | 20:2A 25:1a 20:1a 17:2A 20:1a 17:1a 13:4A _:2 |
    17:2A 20:1a 24:1a 20:2A 17:1a 20:1a 24:2A 20:1a 17:1a 12:2A | 25:2A 20:1a 17:1a 20:2A 17:1a 13:1a 17:2A 20:1a 25:1a 29:2A |
    28:10A _:4 | _:14";

/// Straight from the chest, and none of it sways.
const RAW: Singer = Singer { small: 1.14, hard: 1.0, breath: 0.05, sways: 9.0, rough: 0.12 };
const WOMEN: [(f32, f32); 5] = [(1.14, -0.1), (1.19, -0.65), (1.1, 0.65), (1.22, -0.95), (1.16, 0.95)];
/// Two, two and three.
const LIMPS: &str = "X...X...X.x...";

impl Page<'_> {
    /// It stands and cools for two bars, and the band waits with it.
    fn cinder_cools(&mut self) {
        for block in 0..4 {
            self.dim(self.first(12 * block + 11), self.first(12 * block + 12) - 0.2, 0.1);
        }
    }

    fn cinder_sings(&mut self) {
        for (block, first, second) in
            [(0, CALL, NEXT_TO_IT), (1, CALL, NEXT_TO_IT), (2, HIGHER, NEXT_HIGHER), (3, CALL, NEXT_TO_IT)]
        {
            let bar = 12 * block;
            let many = [2, 3, 4, 5][block as usize];
            let level = 0.62 - 0.05 * block as f32;
            self.crowd(bar, first, 12, (RAW, 20 * block), &WOMEN[..many], put(level, 0.0, 0.0, 0.4));
            self.crowd(bar, second, 12, (RAW, 20 * block + 10), &WOMEN[1..many], put(0.85 * level, 0.0, 0.0, 0.4));
        }
        // The last time some of them are up there too.
        self.crowd(36, CALL, 24, (Singer { small: 1.24, ..RAW }, 90), &WOMEN[3..5], put(0.3, 0.0, 0.0, 0.5));
        // Whoever has the most breath left lets it out into the steam.
        for (block, line) in [
            (0, "_:4 4:1A 5:1a 4:8a | 1:4a 0:8a _:2"),
            (1, "_:4 7:1A 8:1a 7:4a 5:4a | 4:10a _:4"),
            (2, "_:4 12:1A 13:1a 12:8a | 10:1a 8:1a 7:10a _:2"),
        ] {
            self.vocal(12 * block + 10, line, 12, (RAW, 95 + block), put(0.7, 0.2, 0.0, 0.8));
        }
        self.solo(Solo::Fiddle, 24, FIDDLES, (24, 0), put(0.7, -0.4, 0.0, 0.35));
        self.solo(Solo::Fiddle, 24, FIDDLES, (12, 1), put(0.5, 0.5, 0.0, 0.35));
        self.solo(Solo::Fiddle, 36, LAST_FIDDLES, (24, 2), put(0.7, -0.4, 0.0, 0.35));
        self.solo(Solo::Fiddle, 36, LAST_FIDDLES, (12, 3), put(0.55, 0.5, 0.0, 0.35));
    }

    fn cinder_guitars(&mut self) {
        self.roots_at(Voice::Bass, 0..10, &[LIMPS], (0, 3.0), put(0.8, 0.0, 1.0, 0.0));
        self.riffs(12..22, &["0..00..00.0.0.", "0..00..00.0.1."], 0.8);
        self.riffs(24..34, &["0.000.000.0.00", "0.000.000_1_0_"], 0.9);
        self.riffs(36..46, &["00000000000000", "000000000_1_0_"], 1.0);
        self.roots_at(Voice::Power, 36..46, &["X...X...X....."], (0, 3.6), put(0.45, 0.0, 1.0, 0.1));
        for block in 0..4 {
            self.riff(12 * block + 10, 0, "0_____________", 0.7 + 0.1 * block as f32);
        }
        self.cinder_cools();
    }

    fn cinder_forge(&mut self) {
        for block in 0..4 {
            let (from, to) = (12 * block, 12 * block + 10);
            let hot = block as f32 / 3.0;
            // Iron on iron, left and right.
            self.beats(Drum::Anvil, from..to, &["X.......X.....", "....X.....x..."], put(0.4, -0.65, 0.6, 0.35));
            self.beats(Drum::Great, from..to, &["X...x...X.x...", "X...x...X.x.x."], put(0.95, 0.0, 0.5, 0.35));
            self.beats(Drum::Tall, from..to, &["..xx..xx.x.xxx", "..xx..xx.x.xXX"], put(0.42 + 0.15 * hot, 0.45, 0.7, 0.3));
            self.beats(Drum::Clap, from..to, &["....x.......x."], put(0.4, 0.2, 0.8, 0.35));
            if block > 0 {
                self.beats(Drum::Kick, from..to, &["X..xX..xX.x.x.", "X..xX..xX.x.xx"], put(0.8, 0.0, 0.2, 0.05));
                self.beats(Drum::Crack, from..to, &["....X.......X."], put(0.75 + 0.2 * hot, 0.0, 0.3, 0.35));
            }
            if block > 1 {
                self.beats(Drum::OpenHat, from..to, &["X...X...X...X."], put(0.38, 0.3, 0.6, 0.1));
            }
            if block > 2 {
                self.beats(Drum::Kick, from..to, &[".x.x.x.x.x.x.x"], put(0.6, 0.0, 0.2, 0.05));
            }
            for blow in 0..3 {
                let at = self.first(from + 4 * blow);
                self.cinder_cuts(at, 0.8 + 0.2 * hot);
                self.hit(Drum::Crash, at, put(0.35 + 0.4 * hot, 0.35, 0.9, 0.35));
            }
            // And into the water with it.
            let at = self.first(from + 10);
            for (drum, level) in [(Drum::Great, 1.0), (Drum::Plate, 0.6), (Drum::Anvil, 0.6), (Drum::Quake, 0.7)] {
                self.hit(drum, at, put(level * (0.75 + 0.25 * hot), 0.0, 0.7, 0.5));
            }
            self.hit(Drum::Steam, at + 1.0, put(0.8, 0.0, 0.9, 0.4));
            if block < 3 {
                self.bar_of(Drum::Tall, from + 11, "..........xxXX", put(0.7, 0.4, 0.7, 0.4));
            }
        }
    }

    /// One knife along the other.
    fn cinder_cuts(&mut self, at: f32, level: f32) {
        self.hit(Drum::Blade, at, put(0.5 * level, -0.75, 0.4, 0.4));
        self.hit(Drum::Blade, at + 4.0, put(0.42 * level, 0.75, 0.4, 0.4));
    }

    fn cinder_burns(&mut self) {
        let tonic = self.score.tonic;
        for (from, to, level) in [(12, 22, 0.35), (24, 34, 0.5), (36, 46, 0.6)] {
            self.hold(Voice::Choir, from..to, tonic + 26, put(level, 0.0, 1.0, 0.5));
            self.roots_at(Voice::Trombones, from..to, &["X.......X....."], (0, 5.0), put(1.1 * level, 0.1, 0.8, 0.35));
        }
        self.chords_at(Voice::Stab, 36..46, &["X...X...X.x..."], (18, 1.8), put(0.5, 0.0, 0.8, 0.4));
        // Two notes that rub, all the way through, like heat.
        for block in 0..4 {
            for bar in [0, 4, 8] {
                let at = self.first(12 * block + bar);
                let long = if bar == 8 { 28.0 } else { 54.0 };
                let level = 0.14 + 0.1 * block as f32;
                self.note(Voice::Tremolo, at, tonic + 36, long, put(level, -0.4, 0.8, 0.5));
                self.note(Voice::Tremolo, at, tonic + 37, long, put(0.7 * level, 0.4, 0.8, 0.5));
            }
            self.note(Voice::Drone, self.first(12 * block), tonic, 150.0, put(0.5, 0.0, 0.8, 0.2));
        }
        self.cinder_cools();
    }

    /// There is hardly any glow in it. Somebody blows on that.
    fn cinder_kindles(&mut self) {
        let tonic = self.score.tonic;
        for bar in (0..24).step_by(8) {
            self.note(Voice::Drone, self.first(bar), tonic, 108.0, put(0.55, 0.0, 0.8, 0.3));
            self.note(Voice::Drone, self.first(bar), tonic + 7, 108.0, put(0.3, 0.0, 0.8, 0.3));
        }
        self.hit(Drum::Steam, 0.0, put(0.7, 0.0, 0.9, 0.5));
        self.vocal(2, KINDLES, 12, (Singer { hard: 0.8, breath: 0.1, ..RAW }, 60), put(0.85, 0.0, 0.0, 0.8));
        self.crowd(16, KINDLED, 12, (RAW, 61), &WOMEN[..3], put(0.5, 0.0, 0.0, 0.5));
        self.crowd(16, KINDLED_NEXT, 12, (RAW, 65), &WOMEN[1..3], put(0.42, 0.0, 0.0, 0.5));
        self.beats(
            Drum::Anvil,
            0..12,
            &["X.............", "..............", "........x.....", ".............."],
            put(0.32, -0.6, 0.6, 0.7),
        );
        self.beats(Drum::Anvil, 12..23, &["X.......x.....", "....x........."], put(0.36, -0.6, 0.6, 0.5));
        self.beats(Drum::Tall, 6..12, &["o...o...o.o..."], put(0.8, 0.3, 0.6, 0.4));
        self.beats(Drum::Tall, 12..18, &["x.oox.oox.o.oo"], put(0.7, 0.3, 0.6, 0.4));
        self.beats(Drum::Tall, 18..23, &["x.xxx.xxx.x.xx", "x.xxx.xxx.xxxX"], put(0.7, 0.3, 0.6, 0.4));
        self.beats(Drum::Great, 8..23, &["X.......x....."], put(0.75, 0.0, 0.5, 0.4));
        self.beats(Drum::Clap, 16..23, &["....x.......x."], put(0.4, 0.2, 0.8, 0.35));
        self.picks(Voice::Spiccato, 12..23, &["00200020002020"], (12, 1.0), put(0.4, -0.2, 0.7, 0.3));
        for bar in [8, 12, 16, 20] {
            self.cinder_cuts(self.first(bar), 0.5 + 0.02 * bar as f32);
        }
        self.riffs(20..23, &["0..00..00.0.1."], 0.6);
        self.hit(Drum::Swell, self.first(22), put(0.6, 0.0, 1.0, 0.3));
        self.bar_of(Drum::Great, 23, "X.......x.xxXX", put(0.9, 0.0, 0.5, 0.4));
        self.bar_of(Drum::Tall, 23, "..........xxXX", put(0.8, 0.4, 0.7, 0.4));
    }

    fn cinder_ash(&mut self) {
        let tonic = self.score.tonic;
        for bar in (0..48).step_by(8) {
            self.note(Voice::Drone, self.first(bar), tonic, 108.0, put(0.5, 0.0, 0.8, 0.4));
            self.hit(Drum::Anvil, self.first(bar), put(0.1, -0.6, 0.6, 1.2));
        }
        self.vocal(4, KINDLES, 12, (Singer { hard: 0.45, breath: 0.25, ..RAW }, 70), put(0.7, 0.0, 0.0, 1.0));
        self.vocal(28, KINDLES, 12, (Singer { hard: 0.45, breath: 0.25, ..RAW }, 71), put(0.6, 0.3, 0.0, 1.0));
        self.hold(Voice::Tremolo, 12..46, tonic + 38, put(0.14, 0.0, 1.0, 0.8));
        for bar in [10, 22, 34, 46] {
            self.hit(Drum::Steam, self.first(bar), put(0.3, 0.0, 0.9, 0.7));
        }
    }

    /// "Still not. Nobody told me how." It goes dark. And then it doesn't.
    fn cinder_spark(&mut self) {
        self.chords_are("0 0 1 0 0 0 0 0 0 0");
        let (first, second) = (
            "12:4A 8:4a 7:6E | 4:4A 7:4a 12:6E | 13:4A 8:4a 5:6E | 4:14A",
            "7:4A 7:4a 4:6E | 0:4A 4:4a 7:6E | 8:4A 5:4a 1:6E | 0:14A",
        );
        self.crowd(0, first, 12, (RAW, 80), &WOMEN, put(0.5, 0.0, 0.0, 0.5));
        self.crowd(0, second, 12, (RAW, 90), &WOMEN[1..], put(0.42, 0.0, 0.0, 0.5));
        self.riffs(0..3, &["0.000.000.0.00"], 0.95);
        self.riff(3, 0, "0_____________", 1.0);
        self.beats(Drum::Great, 0..3, &["X...x...X.x..."], put(1.0, 0.0, 0.5, 0.4));
        self.beats(Drum::Crack, 0..3, &["....X.......X."], put(0.9, 0.0, 0.3, 0.4));
        for bar in [0, 1, 2] {
            self.cinder_cuts(self.first(bar), 1.0);
        }
        for (drum, level) in [(Drum::Great, 1.0), (Drum::Plate, 0.8), (Drum::Anvil, 0.7), (Drum::Quake, 1.0), (Drum::Crash, 0.6)]
        {
            self.hit(drum, self.first(3), put(level, 0.0, 0.8, 0.5));
        }
        self.hit(Drum::Steam, self.first(3) + 6.0, put(0.8, 0.0, 0.9, 0.5));
        self.note(Voice::Drone, self.first(4), self.score.tonic, 34.0, put(0.35, 0.0, 0.8, 0.4));
        // The spark.
        self.hit(Drum::Tick, self.first(7), put(0.7, 0.3, 0.3, 0.6));
        self.hit(Drum::Tick, self.first(7) + 4.0, put(0.8, 0.3, 0.3, 0.6));
        self.hit(Drum::Anvil, self.first(7) + 8.0, put(0.3, 0.3, 0.6, 1.0));
        self.vocal(8, "4:1A 5:1a 4:12a | _:14", 12, (Singer { hard: 0.5, breath: 0.2, ..RAW }, 99), put(0.5, 0.3, 0.0, 1.0));
    }
}

const KINDLES: &str = "
    7:14A | 7:4a 8:1a 7:1a 5:4a 4:4a | 5:1a 4:1a 1:4a 0:8a | _:14 | 7:4A 10:10a | 12:8a 10:1a 8:1a 7:4a | 8:4a 5:4a 4:6a | 0:10a _:4";
const KINDLED: &str = "
    10:4A 13:4a 10:6E | 5:4A 8:4a 10:6E | 8:4A 13:4a 8:6E | 5:4A 8:4a 5:6E | 4:4A 7:4a 4:6E | 7:4A 8:4a 7:6E | 12:14A | 12:10a _:4";
const KINDLED_NEXT: &str = "
    5:4A 10:4a 5:6E | 1:4A 5:4a 5:6E | 5:4A 8:4a 5:6E | 1:4A 5:4a 1:6E | 0:4A 4:4a 0:6E | 4:4A 5:4a 4:6E | 7:14A | 7:10a _:4";
