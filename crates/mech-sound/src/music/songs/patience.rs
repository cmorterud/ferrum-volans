//! Old Patience's. A work song for somebody who has held a door for thirty years: three knocks, one man's voice, and
//! whoever joins in. It never goes any faster. There only is more of it every time.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::tape::{Layer, Page, put};
use super::Song;

/// C minor, walking down.
pub const PATIENCE: Score = Score { bpm: 76.0, tonic: 36, drive: (Voice::Power, Voice::Power), song: Some(&SONG), ..STAND_DOWN };

const SONG: Song = Song {
    bars: 16,
    winds: 8,
    beats: 4,
    chords: "0m 10 8 7 0m 10 8 7 5m 0m 8 7 0m 10 8 7",
    before: "0m 0m 8 7 0m 10 8 7",
    loud: [-26.0, -21.5, -21.0, -18.5, -18.5, -22.5],
    plays: |page, layer| match layer {
        Layer::Air => page.patience_sits(),
        Layer::Pulse => page.patience_waits(),
        Layer::Drive => page.patience_pulls(),
        Layer::Drums => page.patience_knocks(),
        Layer::Brass => page.patience_sings(),
        Layer::Peak => page.patience_door(),
        Layer::Slow => page.slow(),
    },
    ends: Some((3, |page| page.patience_shuts())),
    lines: &[(0, VERSE), (4, SECOND), (8, THIRD), (12, LAST), (4, UNDER), (8, UNDER_THIRD), (12, UNDER_LAST)],
};

const VERSE: &str = "0:6A 3:2a 7:8A | 5:6A 3:2o 2:8O | 3:6A 5:2a 3:4A 0:4o | 2:12O _:4";
const SECOND: &str = "7:6A 8:2a 12:8A | 10:6A 8:2o 5:8O | 8:6A 7:2a 3:4A 0:4o | 2:4O -1:8O _:4";
const THIRD: &str = "12:6A 12:2a 8:8A | 7:6A 8:2a 7:4A 3:4o | 12:4A 8:4a 3:8O | 11:6A 12:2a 14:8A";
const LAST: &str = "15:6A 14:2a 12:8A | 14:6A 12:2a 10:8A | 12:6A 10:2a 8:4A 3:4o | 7:4O 5:2o 3:2o 2:6O _:2";
/// The others, who know it as well as he does.
const UNDER: &str = "3:6A 5:2a 7:8A | 5:6A 5:2o 2:8O | 3:6A 3:2a 0:4A -4:4o | -1:4O -5:8O _:4";
const UNDER_THIRD: &str = "8:6A 8:2a 5:8A | 3:6A 5:2a 3:4A 0:4o | 8:4A 3:4a 0:8O | 7:6A 7:2a 11:8A";
const UNDER_LAST: &str = "12:6A 8:2a 7:8A | 10:6A 8:2a 5:8A | 8:6A 7:2a 3:4A 0:4o | 2:4O 2:2o -1:2o -1:6O _:2";

const OLD: Singer = Singer { small: 0.92, hard: 0.72, breath: 0.2, sways: 34.0 };
const OTHERS: [(f32, f32); 8] =
    [(0.95, -0.7), (0.9, 0.7), (1.0, -0.35), (0.93, 0.35), (1.04, -1.0), (0.88, 1.0), (0.98, 0.1), (0.91, -0.15)];

impl Page<'_> {
    fn patience_sings(&mut self) {
        let front = put(1.0, 0.0, 0.0, 0.32);
        // Alone. Then they answer him, then they sing with him, then nobody stands behind anybody any more.
        self.vocal(0, VERSE, 12, (OLD, 0), front);
        self.vocal(4, SECOND, 12, (Singer { hard: 0.85, ..OLD }, 1), front);
        self.vocal(8, THIRD, 12, (Singer { hard: 0.95, ..OLD }, 2), front);
        self.vocal(12, LAST, 12, (Singer { hard: 1.0, ..OLD }, 3), front);
        for bar in [1, 3] {
            let answer = if bar == 1 { "_:8 2:4O -2:4o" } else { "_:8 -1:4O -5:4o" };
            self.crowd(bar, answer, 12, (Singer { hard: 0.5, ..OLD }, 10 + bar), &OTHERS[..5], put(0.24, 0.0, 0.0, 0.5));
        }
        self.crowd(4, UNDER, 12, (Singer { hard: 0.6, ..OLD }, 20), &OTHERS[..5], put(0.3, 0.0, 0.0, 0.45));
        self.crowd(8, UNDER_THIRD, 12, (Singer { hard: 0.8, ..OLD }, 30), &OTHERS[..6], put(0.33, 0.0, 0.0, 0.45));
        self.crowd(12, UNDER_LAST, 12, (Singer { hard: 0.9, ..OLD }, 40), &OTHERS[..4], put(0.34, 0.0, 0.0, 0.45));
        self.crowd(12, LAST, 12, (Singer { hard: 0.95, ..OLD }, 50), &OTHERS[4..], put(0.38, 0.0, 0.0, 0.45));
        self.tune(Voice::Horns, 8, THIRD, 12, put(0.34, 0.25, 0.8, 0.6));
        self.tune(Voice::Horns, 12, LAST, 24, put(0.4, 0.25, 0.8, 0.6));
        self.tune(Voice::Lead, 12, LAST, 24, put(0.26, -0.3, 0.6, 0.4));
    }

    /// Boots on the first and the third, and a fist on the door before the bar is out.
    fn patience_knocks(&mut self) {
        self.beats(Drum::Stomp, 0..16, &["X.......X......."], put(1.0, 0.0, 0.8, 0.35));
        self.beats(Drum::Great, 0..4, &["X..............."], put(0.6, 0.0, 0.5, 0.4));
        self.beats(Drum::Great, 4..16, &["X.......X......."], put(0.85, 0.0, 0.5, 0.4));
        self.beats(Drum::Knock, 0..16, &["............x.xX", "................"], put(0.8, -0.2, 0.3, 0.45));
        self.beats(Drum::Clap, 4..8, &["....X.......X..."], put(0.45, 0.2, 0.8, 0.35));
        self.beats(Drum::Anvil, 4..16, &["....X.......X..."], put(0.5, 0.35, 0.5, 0.5));
        self.beats(Drum::Crack, 8..16, &["....X.......X...", "....X.......X..x"], put(0.85, 0.0, 0.4, 0.45));
        self.beats(Drum::Kick, 8..12, &["X.....x.X.......", "X.....x.X.....x."], put(0.7, 0.0, 0.2, 0.05));
        self.beats(Drum::Kick, 12..16, &["X..x..x.X..x..x.", "X..x..x.X..x..xx"], put(0.8, 0.0, 0.2, 0.05));
        self.beats(Drum::Hat, 8..16, &["x.x.x.x.x.x.x.x."], put(0.35, 0.4, 0.5, 0.08));
        for bar in [8, 12, 14] {
            self.hit(Drum::Crash, self.first(bar), put(0.6, 0.3, 0.9, 0.4));
            self.hit(Drum::Plate, self.first(bar), put(0.4, -0.3, 0.8, 0.5));
        }
        for bar in [0, 12] {
            self.hit(Drum::Quake, self.first(bar), put(0.7, 0.0, 0.4, 0.3));
        }
        for bar in [7, 11] {
            for step in 0..6 {
                self.hit(Drum::Great, self.first(bar) + 10.0 + step as f32, put(0.2 + 0.12 * step as f32, 0.1, 0.5, 0.4));
            }
        }
    }

    /// Low brass that leans into it, and guitars from the ninth bar on.
    fn patience_pulls(&mut self) {
        self.roots_at(Voice::Bass, 0..4, &["X.......x......."], (0, 6.0), put(0.55, 0.0, 1.0, 0.0));
        self.roots_at(Voice::Bass, 4..16, &["X.....x.X.....x."], (0, 3.0), put(0.85, 0.0, 1.0, 0.0));
        self.roots_at(Voice::Trombones, 2..8, &["X.......x......."], (0, 6.5), put(0.4, 0.15, 0.8, 0.4));
        self.riffs(8..12, &["0_______0_______"], 0.7);
        self.riffs(12..16, &["0_____0_0_____0_", "0_____0_0___1_2_"], 1.0);
    }

    fn patience_door(&mut self) {
        let tonic = self.score.tonic;
        self.hold(Voice::Low, 0..8, tonic + 10, put(0.4, 0.0, 1.0, 0.6));
        self.hold(Voice::Strings, 4..16, tonic + 26, put(0.4, 0.0, 1.0, 0.5));
        self.hold(Voice::Organ, 8..16, tonic + 17, put(0.55, 0.0, 1.0, 0.4));
        self.hold(Voice::Choir, 12..16, tonic + 29, put(0.55, 0.0, 1.0, 0.6));
        self.roots_at(Voice::Trombones, 8..16, &["X.......x......."], (0, 7.0), put(0.8, 0.0, 0.9, 0.5));
        self.descant(12..16);
        for bar in (0..16).step_by(4) {
            self.note(Voice::Bell, self.first(bar), tonic + 24, 16.0, put(0.35, 0.3, 0.8, 0.8));
        }
    }

    /// He sits, and hums, and hears you coming.
    fn patience_waits(&mut self) {
        let hums = "
            0:12U _:4 | 3:4U 2:4u 0:8U | 0:8U -4:4u _:4 | -1:12U _:4 | 0:6O 3:2o 7:8O | 5:6O 3:2o 2:8O | 3:6O 5:2o 3:4O 0:4o |
            2:12O _:4";
        self.vocal(0, hums, 12, (Singer { hard: 0.35, breath: 0.3, ..OLD }, 60), put(0.7, 0.0, 0.0, 0.5));
        self.crowd(
            4,
            "0:16U | -2:16U | 0:8U -4:8u | -1:12U _:4",
            12,
            (Singer { hard: 0.3, ..OLD }, 61),
            &OTHERS[..5],
            put(0.26, 0.0, 0.0, 0.6),
        );
        self.beats(Drum::Knock, 0..8, &["............x.xX", "................"], put(0.75, -0.3, 0.3, 0.5));
        self.beats(Drum::Stomp, 0..4, &["X..............."], put(0.7, 0.0, 0.7, 0.4));
        self.beats(Drum::Stomp, 4..8, &["X.......X......."], put(0.9, 0.0, 0.7, 0.4));
        self.beats(Drum::Great, 0..8, &["X.......o......."], put(0.6, 0.0, 0.5, 0.5));
        self.beats(Drum::Anvil, 6..8, &["....x.......x..."], put(0.35, 0.4, 0.5, 0.6));
        self.roots_at(Voice::Bass, 0..8, &["X.......x......."], (0, 6.0), put(0.55, 0.0, 1.0, 0.0));
        self.roots_at(Voice::Trombones, 4..8, &["X..............."], (0, 14.0), put(0.4, 0.0, 0.8, 0.5));
        self.hold(Voice::Strings, 4..8, self.score.tonic + 14, put(0.3, 0.0, 1.0, 0.6));
        self.note(Voice::Drone, 0.0, self.score.tonic - 12, 120.0, put(0.35, 0.0, 0.7, 0.2));
    }

    fn patience_sits(&mut self) {
        self.vocal(0, VERSE, 12, (Singer { hard: 0.3, breath: 0.32, ..OLD }, 70), put(0.7, 0.0, 0.0, 0.7));
        self.vocal(8, SECOND, 12, (Singer { hard: 0.3, breath: 0.32, ..OLD }, 71), put(0.7, 0.0, 0.0, 0.7));
        self.chords_at(Voice::Piano, 0..16, &["X..............."], (12, 15.0), put(0.45, 0.0, 1.0, 0.5));
        self.beats(
            Drum::Knock,
            4..16,
            &["............o.ox", "................", "................", "................"],
            put(0.4, -0.3, 0.3, 0.7),
        );
        self.hold(Voice::Low, 8..16, self.score.tonic + 10, put(0.3, 0.0, 1.0, 0.7));
    }

    /// Three knocks, and nobody opens.
    fn patience_shuts(&mut self) {
        self.chords_are("8 7 0m");
        let last = "12:6A 14:2a 15:8A | 14:6A 12:2a 11:8A | 12:14A _:2";
        self.vocal(0, last, 12, (Singer { hard: 1.0, ..OLD }, 80), put(0.9, 0.0, 0.0, 0.4));
        self.crowd(0, "8:6A 10:2a 12:8A | 11:6A 7:2a 7:8A | 7:14A _:2", 12, (OLD, 81), &OTHERS, put(0.3, 0.0, 0.0, 0.5));
        self.tune(Voice::Horns, 0, last, 24, put(0.4, 0.2, 0.8, 0.6));
        self.riffs(0..2, &["0_____0_0_____0_"], 0.9);
        self.riff(2, 0, "0_______________", 1.0);
        self.roots_at(Voice::Trombones, 0..3, &["X..............."], (0, 15.0), put(0.7, 0.0, 0.9, 0.5));
        self.beats(Drum::Stomp, 0..2, &["X.......X......."], put(1.0, 0.0, 0.8, 0.4));
        self.beats(Drum::Crack, 0..2, &["....X.......X..."], put(0.8, 0.0, 0.4, 0.4));
        for drum in [Drum::Great, Drum::Plate, Drum::Crash, Drum::Quake, Drum::Stomp] {
            self.hit(drum, 0.0, put(0.7, 0.0, 0.7, 0.4));
            self.hit(drum, 32.0, put(0.9, 0.0, 0.7, 0.5));
        }
        for (at, hard) in [(48.0, 0.8), (52.0, 0.8), (56.0, 1.0)] {
            self.hit(Drum::Knock, at, put(hard, 0.0, 0.4, 0.7));
        }
    }
}
