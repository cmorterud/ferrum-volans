//! Odile's. She keeps a light on a coast where nobody lands any more, and sings while it goes round. In six, like
//! something that is rowed.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::solo::Solo;
use super::super::tape::{Layer, Page, put};
use super::Song;

/// B minor with a raised sixth, which is what makes it salt and not only sad.
pub const ODILE: Score = Score {
    bpm: 108.0,
    steps: 12,
    tonic: 47,
    scale: [0, 2, 3, 5, 7, 9, 10],
    drive: (Voice::Power, Voice::Power),
    song: Some(&SONG),
    ..STAND_DOWN
};

const SONG: Song = Song {
    bars: 32,
    winds: 16,
    beats: 2,
    // The song, eight bars of the fiddle's, and the end of the song again with everybody on it.
    chords: "0m 0m 5 5 3 10 5 5 0m 3 10 5 8 10 0m 0m 8 8 10 10 3 3 5 10 0m 3 10 5 8 10 0m 0m",
    before: "0m 0m 5 5 0m 0m 10 7m 0m 0m 5 5 3 3 7m 7m",
    loud: [-24.0, -21.5, -22.0, -20.5, -18.5, -23.5],
    plays: |page, layer| match layer {
        Layer::Air => page.odile_alone(),
        Layer::Pulse => page.odile_circles(),
        Layer::Drive => page.odile_harp(),
        Layer::Drums => page.odile_oars(),
        Layer::Brass => page.odile_sings(),
        Layer::Peak => page.odile_sea(),
        Layer::Slow => page.slow(),
    },
    ends: Some((5, |page| page.odile_out())),
    lines: &[(0, SONG_LINE), (16, FIDDLE), (24, REPRISE), (0, UNDER), (24, OVER)],
};

const SONG_LINE: &str = "
    0:4A 2:2a 3:4A 7:2a | 7:10A 5:2e | 5:4O 9:2a 12:6A | 12:9A _:3 |
    10:6A 7:6O | 10:4A 9:2a 5:6O | 5:4O 7:2e 9:6A | 5:9O _:3 |
    0:4A 3:2a 7:6A | 10:6A 7:4a 10:2A | 14:8A 12:2a 10:2a | 9:9O _:3 |
    12:6A 8:4a 7:2o | 10:6A 5:4o 2:2o | 3:4A 2:2a 0:6O | 0:9O _:3";
const UNDER: &str = "
    _:96 | -5:4A 0:2a 3:6A | 7:6A 3:4a 7:2A | 10:8A 9:2a 5:2a | 5:9O _:3 |
    8:6A 3:4a 3:2o | 5:6A 2:4o -2:2o | 0:4A -2:2a -5:6O | -5:9O _:3";
/// The gulls, or whoever remembers the ships.
const FIDDLE: &str = "
    15:4A 14:1a 15:1a 12:6A | 8:2A 12:2a 15:2a 20:6A | 17:4A 15:1a 17:1a 14:6A | 10:2A 14:2a 17:2a 22:6A |
    22:4A 19:2a 15:6A | 19:2A 17:2a 15:2a 10:6A | 12:2A 14:2a 15:2a 17:6A | 17:2A 14:2a 10:2a 14:6A";
const REPRISE: &str = "
    0:4A 3:2a 7:6A | 10:6A 7:4a 10:2A | 14:8A 12:2a 10:2a | 9:9O _:3 |
    12:6A 15:4a 12:2o | 14:6A 10:4o 5:2o | 7:4A 5:2a 3:6O | 0:9O _:3";
const OVER: &str = "
    12:12A | 15:6A 19:6a | 17:8A 14:4a | 12:4A 14:2a 17:6A | 20:6A 15:6a | 17:6A 14:6a | 15:4A 14:2a 12:6a | 12:9A _:3";
/// What was there before she had words for it.
const TURNS: &str = "
    7:12A | 7:6A 10:6a | 9:12A | 9:6A 5:6a | 3:12A | 3:6A 7:6a | 14:9A 12:3a | 10:12A |
    7:4A 10:2a 15:6A | 14:4A 12:2a 10:6A | 12:4A 9:2a 5:6A | 9:4A 12:2a 17:6A | 15:4A 14:2a 10:6A | 7:4A 10:2a 15:6A |
    14:6A 10:6a | 14:9A _:3";

const HER: Singer = Singer { small: 1.13, hard: 0.72, breath: 0.17, sways: 40.0, rough: 0.05, ..Singer::MAN };

impl Page<'_> {
    fn odile_sings(&mut self) {
        self.vocal(0, SONG_LINE, 12, (HER, 0), put(1.0, 0.0, 0.0, 0.38));
        self.vocal(0, SONG_LINE, 12, (Singer { small: 1.18, hard: 0.5, breath: 0.28, ..HER }, 1), put(0.24, -0.5, 0.0, 0.5));
        self.vocal(0, UNDER, 12, (Singer { small: 1.09, hard: 0.6, ..HER }, 2), put(0.4, 0.5, 0.0, 0.5));
        self.solo(Solo::Fiddle, 16, FIDDLE, (24, 3), put(1.25, 0.15, 0.0, 0.5));
        self.vocal(24, REPRISE, 12, (Singer { hard: 0.95, breath: 0.1, ..HER }, 4), put(1.0, 0.0, 0.0, 0.38));
        for (take, small, pan) in [(5, 1.2, -0.7), (6, 1.08, 0.7)] {
            self.vocal(24, REPRISE, 12, (Singer { small, ..HER }, take), put(0.35, pan, 0.0, 0.5));
        }
        self.solo(Solo::Fiddle, 24, OVER, (24, 7), put(0.42, 0.35, 0.0, 0.55));
        // It answers wherever she breathes.
        for (bar, line) in [(3, "_:6 17:2A 14:2a 12:2a"), (7, "_:6 9:2A 12:2a 14:2a"), (11, "_:6 14:2A 12:2a 9:2a")] {
            self.solo(Solo::Fiddle, bar, line, (24, 8 + bar), put(0.35, 0.3, 0.0, 0.6));
        }
    }

    /// A harp that never stops turning, and long chords from a guitar far behind it, like something with an engine.
    fn odile_harp(&mut self) {
        let turning = ["024354024354", "034543034543"];
        self.picks(Voice::Harp, 0..16, &turning, (0, 4.0), put(0.62, -0.25, 0.4, 0.3));
        self.picks(Voice::Harp, 0..16, &["0...2...3...", "0...3...4..."], (12, 5.0), put(0.4, 0.45, 0.4, 0.4));
        self.picks(Voice::Harp, 16..32, &turning, (12, 4.0), put(0.55, -0.35, 0.4, 0.3));
        self.roots_at(Voice::Bass, 0..16, &["X.....x...x.", "X.....x....."], (-12, 5.0), put(0.8, 0.0, 1.0, 0.0));
        self.roots_at(Voice::Bass, 16..32, &["X...x.X...x."], (-12, 3.6), put(0.9, 0.0, 1.0, 0.0));
        self.roots_at(Voice::Power, 8..16, &["X..........."], (-5, 11.0), put(0.3, 0.0, 1.0, 0.3));
        self.roots_at(Voice::Power, 16..32, &["X.....x....."], (-5, 5.8), put(0.52, 0.0, 1.0, 0.2));
    }

    /// Everybody on the same oar.
    fn odile_oars(&mut self) {
        self.beats(Drum::Great, 0..32, &["X.....o.....", "X.....o..o.."], put(0.85, 0.0, 0.5, 0.4));
        self.beats(Drum::Stomp, 0..16, &["......X....."], put(0.62, 0.1, 0.7, 0.4));
        self.beats(Drum::Tall, 0..16, &["x..o.xx..o.o", "x..o.xx.oxox"], put(0.34, 0.3, 0.6, 0.3));
        self.beats(Drum::Stomp, 16..32, &["......X.....", "......X...x."], put(0.95, 0.1, 0.8, 0.4));
        self.beats(Drum::Tall, 16..32, &["X.oxoxX.oxox", "X.oxoxXoxXxX"], put(0.48, 0.35, 0.6, 0.3));
        self.beats(Drum::Shaker, 8..32, &["x.ox.ox.ox.o"], put(0.3, 0.5, 0.6, 0.15));
        self.beats(Drum::Kick, 16..32, &["X.....x....."], put(0.6, 0.0, 0.2, 0.05));
        // A wave, every fourth bar: it draws back and then breaks.
        for bar in (4..32).step_by(4) {
            self.hit(Drum::Swell, self.first(bar - 1), put(0.3, 0.3, 1.0, 0.5));
            self.hit(Drum::Crash, self.first(bar), put(if bar >= 16 { 0.62 } else { 0.4 }, -0.3, 0.9, 0.5));
        }
        self.hit(Drum::Swell, self.first(31), put(0.4, 0.0, 1.0, 0.5));
        self.hit(Drum::Crash, 0.0, put(0.55, 0.2, 0.9, 0.5));
        for bar in [15, 23] {
            for step in 0..6 {
                self.hit(Drum::Great, self.first(bar) + 6.0 + step as f32, put(0.2 + 0.1 * step as f32, 0.0, 0.5, 0.4));
            }
        }
    }

    /// Strings that rise and fall, and a horn that ships would know.
    fn odile_sea(&mut self) {
        let tonic = self.score.tonic;
        self.hold(Voice::Strings, 0..32, tonic + 14, put(0.55, 0.0, 1.0, 0.5));
        self.hold(Voice::Low, 8..16, tonic + 5, put(0.4, 0.0, 1.0, 0.6));
        self.hold(Voice::Choir, 24..32, tonic + 17, put(0.55, 0.0, 1.0, 0.6));
        self.over(16..32);
        for bar in [3, 11, 19, 27] {
            self.fog(bar, 0.6);
        }
    }

    /// Two notes, the second lower.
    fn fog(&mut self, bar: u32, level: f32) {
        let (at, note) = (self.first(bar), super::super::tape::near(self.chord(bar).root, -12) + self.score.tonic);
        for (late, down, long) in [(0.0, 0, 5.4), (6.0, 0, 9.0)] {
            self.note(Voice::Trombones, at + late, note + down, long, put(level, -0.35, 0.5, 0.9));
            self.note(Voice::Horns, at + late, note + 12, long, put(0.5 * level, -0.35, 0.5, 1.0));
        }
    }

    /// The light goes round, and nobody is in it yet.
    fn odile_circles(&mut self) {
        self.picks(Voice::Harp, 0..16, &["0..2..4..3..", "0..3..5..4.."], (0, 6.0), put(0.6, 0.0, 0.5, 0.4));
        self.picks(Voice::Spiccato, 8..16, &["024543024543", "035453035453"], (12, 1.0), put(0.34, -0.3, 0.7, 0.4));
        self.roots_at(Voice::Bass, 0..16, &["X.....x....."], (-12, 5.0), put(0.7, 0.0, 1.0, 0.0));
        self.solo(Solo::Fiddle, 0, TURNS, (12, 20), put(0.75, 0.1, 0.0, 0.55));
        self.beats(Drum::Great, 0..8, &["X...........", "x.....o....."], put(0.6, 0.0, 0.5, 0.5));
        self.beats(Drum::Great, 8..16, &["X.....x.....", "X.....x..o.x"], put(0.75, 0.0, 0.5, 0.4));
        self.beats(Drum::Tall, 8..16, &["x..o.xx..o.o", "x..o.xx.oxox"], put(0.4, 0.3, 0.6, 0.35));
        self.hold(Voice::Strings, 4..16, self.score.tonic + 14, put(0.4, 0.0, 1.0, 0.6));
        // Once round in two bars, from one side to the other and out over the water.
        for step in 0..32 {
            let round = std::f32::consts::TAU * step as f32 / 8.0;
            let near = 0.5 + 0.5 * round.cos();
            let how = put(0.05 + 0.2 * near * near, round.sin(), 0.2, 1.0 - 0.5 * near);
            self.note(Voice::Glass, step as f32 * 6.0, self.score.tonic + 36 + self.chord(step / 2).tone(4) % 12, 5.0, how);
        }
        for bar in [6, 14] {
            self.fog(bar, 0.4);
        }
        self.climb_in(12..16);
    }

    /// Strings that go up a step of the scale with every bar.
    fn climb_in(&mut self, bars: std::ops::Range<u32>) {
        let count = bars.len() as f32;
        for (index, bar) in bars.enumerate() {
            let note = self.score.tonic + 24 + self.score.climb(0, index);
            let level = 0.5 * (index + 1) as f32 / count;
            self.note(Voice::Tremolo, self.first(bar), note, self.score.steps as f32, put(level, 0.0, 1.0, 0.5));
        }
    }

    fn odile_alone(&mut self) {
        self.picks(Voice::Harp, 0..32, &["0..2..4..3..", "0..3..2....."], (0, 7.0), put(0.5, -0.1, 0.5, 0.6));
        self.vocal(0, SONG_LINE, 12, (Singer { hard: 0.4, breath: 0.3, sways: 28.0, ..HER }, 30), put(0.7, 0.0, 0.0, 0.7));
        self.solo(Solo::Fiddle, 16, FIDDLE, (12, 31), put(0.42, 0.2, 0.0, 0.9));
        self.hold(Voice::Strings, 16..32, self.score.tonic + 14, put(0.3, 0.0, 1.0, 0.7));
        self.fog(31, 0.25);
    }

    /// The last ship is in, and somebody puts out the light.
    fn odile_out(&mut self) {
        self.chords_are("8 10 0m 0m 0m");
        self.vocal(
            0,
            "12:6A 15:4a 12:2o | 14:6A 12:4a 10:2o | 12:14A",
            12,
            (Singer { hard: 0.9, ..HER }, 40),
            put(1.0, 0.0, 0.0, 0.5),
        );
        self.vocal(0, "8:6A 12:4a 8:2o | 10:6A 9:4a 5:2o | 7:14A", 12, (HER, 41), put(0.5, 0.4, 0.0, 0.5));
        self.picks(Voice::Harp, 0..3, &["024354024354"], (0, 5.0), put(0.5, -0.2, 0.4, 0.4));
        self.picks(Voice::Harp, 3..4, &["5..4..3..2.."], (12, 6.0), put(0.4, -0.2, 0.4, 0.6));
        self.hold(Voice::Strings, 0..4, self.score.tonic + 14, put(0.4, 0.0, 1.0, 0.5));
        self.beats(Drum::Great, 0..3, &["X.....x..x.x", "X.....x.xxxx", "X..........."], put(0.9, 0.0, 0.5, 0.5));
        self.hit(Drum::Crash, 24.0, put(0.6, 0.0, 0.9, 0.6));
        self.roots_at(Voice::Bass, 0..3, &["X.....x....."], (-12, 5.0), put(0.7, 0.0, 1.0, 0.0));
        self.solo(Solo::Fiddle, 3, "_:4 7:2A 10:2a 12:4A | 14:3a 12:9A", (24, 42), put(0.4, 0.2, 0.0, 0.8));
        self.fog(3, 0.45);
    }
}
