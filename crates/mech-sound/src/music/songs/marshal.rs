//! Marshal's. Pipes, and as many drums as it takes. Somebody gives an order, and an army says yes. Two files of shells
//! come down on either side, in step. Then it charges between them.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::solo::Solo;
use super::super::tape::{Layer, Page, put};
use super::Song;

/// B flat, in major but for the seventh, which is as high as pipes have ever known it. Four beats to a bar and three to
/// a beat: 112 steps a minute.
pub const MARSHAL: Score =
    Score { bpm: 84.0, steps: 12, tonic: 46, scale: [0, 2, 4, 5, 7, 9, 10], song: Some(&SONG), ..STAND_DOWN };

const SONG: Song = Song {
    bars: 28,
    winds: 12,
    beats: 4,
    // The pipes, the order and the answer, the shells, and the charge.
    chords: "0 10 5 0 0 10 9m 10 0 0 10 10 5 5 9m 10 0 0 10 10 0 10 5 0 0 10 9m 0",
    before: "0 0 0 0 0 10 5 0 0 10 9m 10",
    loud: [-25.0, -21.5, -22.0, -20.0, -17.6, -22.0],
    plays: |page, layer| match layer {
        Layer::Air => page.marshal_alone(),
        Layer::Pulse => page.marshal_falls_in(),
        Layer::Drive => page.marshal_guitars(),
        Layer::Drums => page.marshal_drums(),
        Layer::Brass => page.marshal_pipes(),
        Layer::Peak => page.marshal_army(),
        Layer::Slow => page.slow(),
    },
    ends: Some((7, |page| page.marshal_salutes())),
    lines: &[(0, PIPES), (0, SECONDS), (8, ORDER), (8, ANSWER), (20, CHARGE), (20, RANKS)],
};

/// From the top of the chord down, and a run at it.
const PIPES: &str = "
    7:3A 4:2A 7:1A 12:6A | 10:3A 5:2A 2:1A 5:6A | 9:2A 7:1A 5:3A 0:3A 5:3A | 4:3A 7:3A 4:6A |
    7:3A 4:2A 7:1A 12:6A | 10:3A 5:2A 2:1A 10:6A | 9:2A 7:1A 4:3A 9:2A 12:1A 9:3A | 10:3A 5:3A 2:6A";
const SECONDS: &str = "
    4:3A 0:2A 4:1A 7:6A | 5:3A 2:2A -2:1A 2:6A | 5:2A 4:1A 0:3A 0:3A 0:3A | 0:3A 4:3A 0:6A |
    4:3A 0:2A 4:1A 7:6A | 5:3A 2:2A -2:1A 5:6A | 4:2A 4:1A 0:3A 4:2A 9:1A 4:3A | 5:3A 2:3A -2:6A";
const CHARGE: &str = "
    7:3A 4:2A 7:1A 12:6A | 10:3A 5:2A 2:1A 5:6A | 9:2A 7:1A 5:3A 0:3A 5:3A | 4:3A 7:3A 4:6A |
    7:3A 4:2A 7:1A 12:6A | 10:3A 5:2A 2:1A 10:6A | 9:2A 7:1A 4:3A 9:2A 12:1A 9:3A | 7:2A 9:1A 7:3A 12:6A";
/// One man.
const ORDER: &str = "
    7:2A 7:1A 12:7A _:2 | _:12 | 5:2A 5:1A 10:7A _:2 | _:12 | 9:2A 9:1A 12:7A _:2 | _:12 | 4:3A 9:3A 12:6A | 10:3A 14:3A 17:6A";
/// All the others.
const ANSWER: &str = "
    _:12 | 7:3E 4:3E 0:5A _:1 | _:12 | 5:3E 2:3E -2:5A _:1 | _:12 | 9:3E 5:3E 0:5A _:1 | 4:3E 9:3E 12:6A | 10:3E 14:3E 10:6A";
/// What they sing while they run.
const RANKS: &str = "
    12:9A 7:3a | 10:9A 5:3a | 9:6A 12:6A | 7:9A _:3 | 12:9A 16:3a | 17:9A 14:3a | 16:6A 12:6A | 16:9A _:3";

const COMMANDER: Singer = Singer { small: 0.97, hard: 0.85, breath: 0.1, sways: 34.0, rough: 0.12 };
const SOLDIER: Singer = Singer { small: 1.0, hard: 0.88, breath: 0.16, sways: 14.0, rough: 0.18 };
const ARMY: [(f32, f32); 8] =
    [(1.0, -0.3), (0.93, 0.3), (1.06, -0.65), (0.97, 0.65), (1.03, -0.9), (0.9, 0.9), (1.09, 0.1), (0.95, -0.1)];

impl Page<'_> {
    /// Two pipers and a third who has the lower part, and what their pipes do by themselves.
    fn marshal_band(&mut self, bar: u32, line: &str, take: u32, level: f32) {
        for (at, pan, share) in [(0, -0.25, 1.0), (1, 0.3, 0.7), (2, -0.7, 0.45)] {
            self.solo(Solo::Chanter, bar, line, (24, take + at), put(level * share, pan, 0.0, 0.35));
        }
    }

    fn marshal_drones(&mut self, bars: std::ops::Range<u32>, level: f32) {
        let mut bar = bars.start;
        while bar < bars.end {
            let long = (bars.end - bar).min(4);
            let steps = (long * self.score.steps) as f32;
            self.note(Voice::Drones, self.first(bar), self.score.tonic, steps, put(level, 0.0, 0.8, 0.3));
            bar += long;
        }
    }

    fn marshal_pipes(&mut self) {
        self.marshal_band(0, PIPES, 0, 1.25);
        self.solo(Solo::Chanter, 0, SECONDS, (24, 5), put(0.5, 0.7, 0.0, 0.35));
        self.marshal_drones(0..8, 0.62);
        self.vocal(8, ORDER, 12, (COMMANDER, 10), put(0.95, 0.0, 0.0, 0.5));
        self.crowd(8, ANSWER, 12, (SOLDIER, 11), &ARMY, put(0.55, 0.0, 0.0, 0.45));
        self.crowd(8, ANSWER, 0, (SOLDIER, 20), &ARMY[..4], put(0.42, 0.0, 0.0, 0.45));
        // Up with the standards.
        self.tune(Voice::Horns, 16, STANDARDS, 12, put(0.9, 0.0, 0.8, 0.6));
        self.tune(Voice::Trombones, 16, STANDARDS, 0, put(0.6, 0.0, 0.8, 0.6));
        self.marshal_drones(16..20, 0.3);
        self.marshal_band(20, CHARGE, 30, 1.5);
        self.marshal_drones(20..28, 0.7);
        self.crowd(20, RANKS, 0, (SOLDIER, 40), &ARMY[..6], put(0.5, 0.0, 0.0, 0.45));
        self.tune(Voice::Horns, 20, RANKS, 0, put(0.4, 0.2, 0.8, 0.5));
    }

    fn marshal_guitars(&mut self) {
        self.riffs(0..8, &["0_____0__0_0", "0_____0__000"], 0.75);
        self.riffs(8..16, &["0__0__0__0__", "0.00.00.00.0"], 0.85);
        self.roots_at(Voice::Bass, 16..20, &["X.....X....."], (0, 5.0), put(0.8, 0.0, 1.0, 0.0));
        self.riffs(20..27, &["000000000000", "0000000000_0"], 1.0);
        self.riff(27, 0, "0__0_00_____", 1.0);
        self.roots_at(Voice::Power, 20..27, &["X.....X....."], (0, 5.6), put(0.45, 0.0, 1.0, 0.1));
    }

    fn marshal_drums(&mut self) {
        // Rows of them, who have done this since they could walk.
        let row = ["X.xXxxX.xXxx", "X.xXoxXxxXxX", "X.xXxxX.xXxx", "XxxXoxXxxxxx"];
        self.beats(Drum::Field, 0..16, &row, put(0.62, 0.12, 0.7, 0.3));
        self.beats(Drum::Snare, 0..16, &["...X.....X.."], put(0.5, 0.0, 0.6, 0.3));
        self.beats(Drum::Great, 0..16, &["X.....X.....", "X.....X..x.."], put(1.0, 0.0, 0.5, 0.4));
        self.beats(Drum::Kick, 0..16, &["X.....X..x.."], put(0.75, 0.0, 0.2, 0.05));
        self.beats(Drum::Stomp, 8..16, &["x..x..x..x.."], put(0.6, 0.1, 0.8, 0.35));
        self.beats(Drum::Crack, 8..16, &["...X.....X.."], put(0.7, 0.0, 0.3, 0.3));
        // Left, right, left, right, all the way down to you.
        for blow in 0..12 {
            let (at, share) = (self.first(16) + 3.0 * blow as f32, blow as f32 / 11.0);
            let side = if blow % 2 == 0 { -0.8 } else { 0.8 };
            let level = 0.45 + 0.5 * share;
            self.hit(Drum::Quake, at, put(level, 0.6 * side, 0.3, 0.9 - 0.5 * share));
            self.hit(Drum::Great, at, put(level, side, 0.3, 0.9 - 0.5 * share));
            self.hit(Drum::Shot, at, put(0.3 * level, side, 0.3, 0.6));
        }
        self.beats(Drum::Field, 16..19, &["x.ox.ox.ox.o"], put(0.5, 0.12, 0.7, 0.4));
        self.bar_of(Drum::Field, 19, "xxxxxxxXXXXX", put(0.6, 0.12, 0.7, 0.35));
        self.bar_of(Drum::Great, 19, "X..X..X.XXXX", put(0.8, 0.0, 0.5, 0.4));
        self.hit(Drum::Swell, self.first(19), put(0.5, 0.0, 1.0, 0.3));
        self.beats(Drum::Field, 20..28, &row, put(0.6, 0.12, 0.7, 0.3));
        self.beats(Drum::Kick, 20..27, &["XxxXxxXxxXxx"], put(0.7, 0.0, 0.2, 0.05));
        self.beats(Drum::Crack, 20..27, &["...X.....X..", "...X.....X.x"], put(1.0, 0.0, 0.3, 0.4));
        self.beats(Drum::Great, 20..28, &["X.....X....."], put(1.0, 0.0, 0.5, 0.4));
        self.beats(Drum::OpenHat, 20..27, &["X..X..X..X.."], put(0.35, 0.3, 0.6, 0.1));
        for bar in [0, 4, 8, 12, 20, 22, 24, 26] {
            let level = if bar == 20 || bar == 0 { 0.85 } else { 0.45 };
            self.hit(Drum::Crash, self.first(bar), put(level, 0.35, 0.9, 0.4));
        }
        for bar in [0, 20] {
            self.hit(Drum::Quake, self.first(bar), put(0.9, 0.0, 0.4, 0.3));
            self.hit(Drum::Plate, self.first(bar), put(0.6, -0.3, 0.8, 0.5));
        }
    }

    fn marshal_army(&mut self) {
        let tonic = self.score.tonic;
        self.hold(Voice::Horns, 0..8, tonic + 12, put(0.5, 0.0, 0.8, 0.5));
        self.hold(Voice::Low, 4..16, tonic + 8, put(0.5, 0.0, 1.0, 0.5));
        self.roots_at(Voice::Trombones, 8..16, &["X.....x..x.."], (0, 2.6), put(0.6, 0.1, 0.8, 0.4));
        self.hold(Voice::Strings, 8..20, tonic + 24, put(0.45, 0.0, 1.0, 0.5));
        self.hold(Voice::Choir, 20..28, tonic + 24, put(0.6, 0.0, 1.0, 0.6));
        self.hold(Voice::Strings, 20..28, tonic + 26, put(0.5, 0.0, 1.0, 0.5));
        self.roots_at(Voice::Trombones, 20..28, &["X.....X....."], (0, 5.0), put(0.6, 0.1, 0.8, 0.4));
        self.picks(Voice::Spiccato, 20..27, &["012345432101", "012345654321"], (12, 1.0), put(0.5, -0.3, 0.7, 0.35));
        for step in 0..8 {
            let level = 0.12 + 0.05 * step as f32;
            self.note(Voice::Tremolo, self.first(18) + 3.0 * step as f32, tonic + 29 + step, 3.1, put(level, 0.0, 1.0, 0.5));
        }
    }

    /// The pipes fill, the ranks close, and nobody has said yet what it is for.
    fn marshal_falls_in(&mut self) {
        self.marshal_drones(0..4, 0.4);
        self.marshal_drones(4..12, 0.5);
        self.solo(Solo::Chanter, 4, PIPES, (24, 50), put(0.62, -0.1, 0.0, 0.6));
        self.solo(
            Solo::Chanter,
            8,
            "7:3A 4:2A 7:1A 12:6A | 10:3A 5:2A 2:1A 10:6A | 9:2A 7:1A 4:3A 9:2A 12:1A 9:3A | 10:3A 5:3A 2:6A",
            (24, 51),
            put(0.4, 0.5, 0.0, 0.5),
        );
        self.beats(Drum::Stomp, 0..4, &["x..x..x..x.."], put(0.45, 0.12, 0.8, 0.7));
        self.beats(Drum::Stomp, 4..12, &["X..x..X..x.."], put(0.65, 0.12, 0.8, 0.45));
        self.beats(Drum::Field, 2..4, &["o.....o..ooo"], put(0.6, 0.12, 0.6, 0.6));
        self.beats(Drum::Field, 4..8, &["x.oxooo.oxoo", "x.oxooxooxox"], put(0.6, 0.12, 0.6, 0.45));
        self.beats(Drum::Field, 8..11, &["X.xXoxx.xXox"], put(0.6, 0.12, 0.7, 0.35));
        self.beats(Drum::Great, 4..12, &["X.....x....."], put(0.8, 0.0, 0.5, 0.45));
        self.beats(Drum::Snare, 8..11, &["...x.....x.."], put(0.45, 0.0, 0.6, 0.35));
        for (bar, line) in [(1, "7:2A 7:1A 12:6A _:3"), (3, "7:2A 7:1A 12:6A _:3")] {
            self.vocal(bar, line, 12, (COMMANDER, 60 + bar), put(0.7, 0.3, 0.0, 1.0));
        }
        self.crowd(11, "_:6 5:3E 2:3A", 12, (SOLDIER, 65), &ARMY[..6], put(0.45, 0.0, 0.0, 0.5));
        self.hold(Voice::Horns, 8..12, self.score.tonic + 12, put(0.4, 0.0, 0.8, 0.6));
        self.bar_of(Drum::Field, 11, "xxxxxxXXXXXX", put(0.6, 0.12, 0.7, 0.35));
        self.hit(Drum::Swell, self.first(11), put(0.5, 0.0, 1.0, 0.3));
    }

    /// One piper, on a hill, when it is over.
    fn marshal_alone(&mut self) {
        self.marshal_drones(0..28, 0.24);
        self.solo(Solo::Chanter, 2, LAMENT, (24, 70), put(0.5, 0.0, 0.0, 1.0));
        self.solo(Solo::Chanter, 16, LAMENT, (24, 71), put(0.4, 0.3, 0.0, 1.0));
        self.hold(Voice::Low, 8..28, self.score.tonic + 8, put(0.24, 0.0, 1.0, 0.8));
        self.beats(Drum::Great, 0..28, &["x...........", "............"], put(0.4, 0.0, 0.5, 0.8));
    }

    /// "In good order, then."
    fn marshal_salutes(&mut self) {
        self.chords_are("0 10 5 0 0 0 0");
        self.marshal_band(0, "12:3A 7:2A 4:1A 7:6A | 10:3A 5:2A 2:1A 5:6A | 9:2A 7:1A 5:3A 9:3A 12:3A | 12:12A", 80, 0.8);
        self.crowd(0, "12:9A 7:3a | 10:9A 14:3a | 12:6A 9:6A | 7:12A", 0, (SOLDIER, 90), &ARMY[..6], put(0.45, 0.0, 0.0, 0.5));
        self.marshal_drones(0..6, 0.36);
        self.riffs(0..3, &["0_____0__000"], 0.9);
        self.riff(3, 0, "0___________", 1.0);
        self.hold(Voice::Choir, 0..4, self.score.tonic + 24, put(0.5, 0.0, 1.0, 0.6));
        self.beats(Drum::Field, 0..3, &["X.xXxxX.xXxx"], put(0.6, 0.12, 0.7, 0.3));
        self.beats(Drum::Great, 0..3, &["X.....X....."], put(1.0, 0.0, 0.5, 0.5));
        self.beats(Drum::Crack, 0..3, &["...X.....X.."], put(0.8, 0.0, 0.3, 0.4));
        for at in [0.0, 36.0] {
            for drum in [Drum::Great, Drum::Quake, Drum::Plate, Drum::Crash] {
                self.hit(drum, at, put(0.8, 0.0, 0.7, 0.5));
            }
        }
        // Heels together, a hand to the brow, and down again.
        self.hit(Drum::Stomp, self.first(5), put(1.0, 0.0, 0.8, 0.6));
        self.hit(Drum::Field, self.first(5), put(0.7, 0.0, 0.6, 0.6));
        self.solo(Solo::Chanter, 5, "7:3A 12:9A", (24, 95), put(0.42, 0.0, 0.0, 0.9));
        self.hit(Drum::Stomp, self.first(6) + 3.0, put(0.8, 0.0, 0.8, 0.7));
    }
}

const STANDARDS: &str = "0:9 4:3 | 7:12 | 5:9 10:3 | 14:12";
const LAMENT: &str = "
    7:9A 4:3a | 12:9A 7:3a | 5:9A 9:3a | 7:12A | 4:9A 7:3a | 5:9A 2:3a | 0:6A 2:3a 4:3a | 0:12A";
