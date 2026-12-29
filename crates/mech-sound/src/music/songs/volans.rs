//! Volans's. The enemy as they see themselves: trumpets, a court that dances to a harpsichord, somebody who sings
//! higher than anybody should. It opens as wide as it can, and then once more, from higher up. And then it shuts.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::solo::Solo;
use super::super::tape::{Layer, Page, put};
use super::Song;

/// D minor, which is the player's own key. The second time it is F minor, and the way back down is what the needles are for.
pub const VOLANS: Score = Score { bpm: 116.0, scale: [0, 2, 3, 5, 7, 8, 11], song: Some(&SONG), ..STAND_DOWN };

const SONG: Song = Song {
    bars: 24,
    winds: 16,
    beats: 4,
    chords: "0m 7 8 3 5m 0m 5m 7 3m 10 11 6 8m 3m 8m 10 3m 3m 8 8 1 1 7 7",
    before: "0m 5 8 10 0m 3 10 7 0m 5 8 10 8 5m 7 7",
    loud: [-25.0, -21.5, -22.0, -19.5, -18.0, -22.5],
    plays: |page, layer| match layer {
        Layer::Air => page.volans_court(),
        Layer::Pulse => page.volans_comes(),
        Layer::Drive => page.volans_gallop(),
        Layer::Drums => page.volans_parade(),
        Layer::Brass => page.volans_trumpets(),
        Layer::Peak => page.volans_choir(),
        Layer::Slow => page.slow(),
    },
    ends: Some((5, |page| page.volans_bows())),
    lines: &[(0, OPENS), (8, WIDER), (0, SECOND), (8, SECOND_WIDER), (16, NEEDLES), (16, HIGH), (8, OVER)],
};

/// It falls a fourth, like everything of theirs, and takes that back at once.
const OPENS: &str = "
    12:6A 7:2A 12:4A 15:4A | 14:6A 11:2A 7:8A | 8:4A 12:4A 15:6A 17:2A | 19:12A 15:4A |
    20:6A 19:2A 17:8A | 19:6A 17:2A 15:8A | 17:6A 15:2A 12:4A 8:4A | 14:8A 11:6A _:2";
const SECOND: &str = "
    7:6A 3:2A 7:4A 12:4A | 11:6A 7:2A 2:8A | 3:4A 8:4A 12:6A 14:2A | 15:12A 10:4A |
    12:6A 15:2A 12:8A | 15:6A 14:2A 12:8A | 12:6A 12:2A 8:4A 5:4A | 11:8A 7:6A _:2";
const WIDER: &str = "
    15:6A 10:2A 15:4A 18:4A | 17:6A 14:2A 10:8A | 11:4A 15:4A 18:6A 20:2A | 22:12A 18:4A |
    23:6A 22:2A 20:8A | 22:6A 20:2A 18:8A | 20:6A 18:2A 15:4A 11:4A | 17:8A 14:6A _:2";
const SECOND_WIDER: &str = "
    10:6A 6:2A 10:4A 15:4A | 14:6A 10:2A 5:8A | 6:4A 11:4A 15:6A 17:2A | 18:12A 13:4A |
    15:6A 18:2A 15:8A | 18:6A 17:2A 15:8A | 15:6A 15:2A 11:4A 8:4A | 14:8A 10:6A _:2";
/// Somebody over the trumpets, who has all the time there is.
const OVER: &str = "
    18:16A | 17:12A 14:4a | 15:12A 18:4a | 18:8A 22:8a | 20:12A 23:4a | 22:16A | 20:12A 18:4a | 17:12A _:4";
const NEEDLES: &str = "
    15:1 18:1 22:1 18:1 15:1 18:1 22:1 18:1 27:1 22:1 18:1 22:1 18:1 15:1 10:1 15:1 |
    18:1 15:1 10:1 15:1 18:1 22:1 27:1 22:1 30:1 27:1 22:1 27:1 22:1 18:1 15:1 10:1 |
    12:1 15:1 20:1 15:1 12:1 15:1 20:1 15:1 24:1 20:1 15:1 20:1 15:1 12:1 8:1 12:1 |
    15:1 12:1 8:1 12:1 15:1 20:1 24:1 20:1 27:1 24:1 20:1 24:1 20:1 15:1 12:1 8:1 |
    13:1 17:1 20:1 17:1 13:1 17:1 20:1 17:1 25:1 20:1 17:1 20:1 17:1 13:1 8:1 13:1 |
    17:1 13:1 8:1 13:1 17:1 20:1 25:1 20:1 29:1 25:1 20:1 25:1 20:1 17:1 13:1 8:1 |
    14:1 11:1 7:1 11:1 14:1 19:1 23:1 19:1 26:1 23:1 19:1 23:1 19:1 14:1 11:1 7:1 |
    7:1 11:1 14:1 17:1 19:1 17:1 14:1 17:1 19:1 23:1 26:1 23:1 26:1 29:1 31:1 35:1";
const HIGH: &str = "
    _:4 15:8A 18:2a 17:2a | 15:6A 13:2a 10:8A | _:4 12:8A 15:2a 14:2a | 12:6A 15:2a 20:8A |
    _:4 17:8A 20:2a 18:2a | 17:6A 13:2a 17:8A | 19:8A 17:2a 14:2a 11:4a | 14:6A 17:2a 19:6A _:2";
/// The same fall, before anybody has drawn anything.
const COMES: &str = "
    12:6A 7:10A | 5:4A 9:4A 12:8A | 15:6A 12:10A | 10:4A 14:4A 17:8A | 19:6A 12:10A | 15:4A 10:4A 7:8A | 14:6A 10:10A |
    11:8A 14:6A _:2 | 12:6A 7:10A | 5:4A 9:4A 12:8A | 15:6A 12:10A | 10:4A 14:4A 17:8A | 20:8A 15:8A | 17:8A 12:8A |
    14:8A 11:8A | 7:14A _:2";

const DIVA: Singer = Singer { small: 1.2, hard: 0.9, breath: 0.06, sways: 62.0, ..Singer::MAN };

impl Page<'_> {
    fn volans_trumpets(&mut self) {
        for (bar, first, second, take) in [(0, OPENS, SECOND, 0), (8, WIDER, SECOND_WIDER, 10)] {
            for (at, pan, level) in [(0, -0.3, 0.75), (1, 0.1, 0.45), (2, -0.6, 0.38)] {
                self.solo(Solo::Trumpet, bar, first, (24, take + at), put(level, pan, 0.0, 0.42));
            }
            for (at, pan) in [(3, 0.45), (4, 0.65)] {
                self.solo(Solo::Trumpet, bar, second, (24, take + at), put(0.36, pan, 0.0, 0.42));
            }
            self.tune(Voice::Horns, bar, first, 12, put(0.34, 0.2, 0.8, 0.6));
        }
        self.vocal(8, OVER, 24, (DIVA, 20), put(0.62, 0.0, 0.0, 0.6));
        // The court is shut, and only the needles are out.
        self.vocal(16, HIGH, 24, (DIVA, 21), put(0.8, 0.0, 0.0, 0.55));
        self.tune(Voice::Quill, 16, NEEDLES, 12, put(0.85, -0.25, 0.7, 0.2));
        self.tune(Voice::Quill, 16, NEEDLES, 24, put(0.4, 0.35, 0.7, 0.25));
    }

    fn volans_gallop(&mut self) {
        self.riffs(0..8, &["0_.00_.00_.00_.0", "0_.00_.00_.0_1_2"], 0.62);
        self.riffs(8..16, &["0.000.000.000.00", "0.000.000.0_1_2_"], 0.95);
        self.roots_at(Voice::Quill, 0..16, &["X...x...X...x.x."], (12, 2.0), put(0.4, 0.4, 0.8, 0.2));
        self.roots_at(Voice::Bass, 16..22, &["X..............."], (0, 13.0), put(0.55, 0.0, 1.0, 0.0));
        self.riffs(22..24, &["0.000.000.000.00", "0.0.0.0.00000000"], 0.9);
    }

    /// Soldiers who have never been anything else.
    fn volans_parade(&mut self) {
        self.beats(Drum::Snare, 0..16, &["X.xxX.xxX.xxxxxx", "X.xxX.xxX.xxX.XX"], put(0.62, 0.05, 0.6, 0.35));
        self.beats(Drum::Great, 0..16, &["X.......X...X...", "X.......X...X.X."], put(1.0, 0.0, 0.5, 0.4));
        self.beats(Drum::Kick, 8..16, &["X.xxX.xxX.xxX.xx"], put(0.6, 0.0, 0.2, 0.05));
        self.beats(Drum::Crack, 8..16, &["....X.......X..."], put(0.75, 0.0, 0.3, 0.35));
        for bar in (0..16).step_by(2) {
            self.hit(Drum::Crash, self.first(bar), put(if bar % 8 == 0 { 0.8 } else { 0.45 }, 0.35, 0.9, 0.4));
        }
        for bar in [0, 8] {
            self.hit(Drum::Plate, self.first(bar), put(0.5, -0.3, 0.9, 0.5));
        }
        // One blow, and nothing but a clock that is wound up again.
        self.hit(Drum::Great, self.first(16), put(1.0, 0.0, 0.5, 0.6));
        self.hit(Drum::Plate, self.first(16), put(0.6, 0.0, 0.9, 0.6));
        self.beats(Drum::Tick, 16..22, &["X...x...x...x..."], put(0.3, 0.4, 0.5, 0.2));
        self.beats(Drum::Great, 18..22, &["x...............", "x.......o......."], put(0.6, 0.0, 0.5, 0.5));
        for step in 0..32 {
            let share = (step + 1) as f32 / 32.0;
            self.hit(Drum::Snare, self.first(22) + step as f32, put(0.15 + 0.6 * share * share, 0.05, 0.6, 0.35));
        }
        self.beats(Drum::Great, 22..24, &["X.......X.......", "X...X...X.X.X.X."], put(0.8, 0.0, 0.5, 0.4));
        self.hit(Drum::Swell, self.first(23), put(0.5, 0.0, 1.0, 0.3));
    }

    fn volans_choir(&mut self) {
        let tonic = self.score.tonic;
        self.hold(Voice::Choir, 0..16, tonic + 29, put(0.7, 0.0, 1.0, 0.6));
        self.hold(Voice::Low, 0..16, tonic + 14, put(0.45, 0.0, 1.0, 0.5));
        self.hold(Voice::Strings, 0..22, tonic + 26, put(0.5, 0.0, 1.0, 0.5));
        self.roots_at(Voice::Trombones, 0..16, &["X.......x...x..."], (0, 5.0), put(0.55, 0.1, 0.8, 0.4));
        self.picks(Voice::Spiccato, 0..16, &["0123432101234321", "0123454321234543"], (24, 1.0), put(0.4, -0.3, 0.7, 0.4));
        for bar in 22..24 {
            let level = 0.5 + 0.25 * (bar - 22) as f32;
            self.note(Voice::Tremolo, self.first(bar), tonic + 38 + bar as i32 - 22, 16.0, put(level, 0.0, 1.0, 0.5));
            self.note(Voice::Trombones, self.first(bar), tonic - 5, 15.0, put(level, 0.0, 0.8, 0.4));
        }
    }

    /// Doors that are opened one after another, and somebody comes through all of them at a walk.
    fn volans_comes(&mut self) {
        self.solo(Solo::Trumpet, 0, COMES, (24, 30), put(0.6, 0.1, 0.0, 0.7));
        let second = "
            8:8A 12:8A | 8:8A 5:8A | 11:8A 7:8A | 11:14A _:2";
        self.solo(Solo::Trumpet, 12, second, (24, 31), put(0.45, 0.45, 0.0, 0.6));
        self.picks(Voice::Quill, 0..16, &["0234323402343234", "0345434303454343"], (12, 1.4), put(0.62, -0.3, 0.8, 0.2));
        self.beats(Drum::Snare, 0..8, &["o.ooo.ooo.oooooo", "o.ooo.ooo.ooo.oo"], put(0.62, 0.05, 0.6, 0.4));
        self.beats(Drum::Snare, 8..16, &["x.oox.oox.oooooo", "x.oox.oox.oox.xx"], put(0.72, 0.05, 0.6, 0.4));
        self.beats(Drum::Great, 0..8, &["X.......x......."], put(0.55, 0.0, 0.5, 0.5));
        self.beats(Drum::Great, 8..16, &["X.......X...x..."], put(0.75, 0.0, 0.5, 0.45));
        self.roots_at(Voice::Bass, 0..16, &["X.......x......."], (0, 6.0), put(0.6, 0.0, 1.0, 0.0));
        self.hold(Voice::Strings, 4..16, self.score.tonic + 26, put(0.4, 0.0, 1.0, 0.5));
        self.hold(Voice::Low, 8..16, self.score.tonic + 14, put(0.4, 0.0, 1.0, 0.6));
        self.tune(Voice::Horns, 8, COMES_LOW, 12, put(0.4, 0.3, 0.8, 0.6));
    }

    /// An empty hall, and a harpsichord that nobody has shut.
    fn volans_court(&mut self) {
        self.tune(Voice::Quill, 0, OPENS, 12, put(0.6, -0.1, 0.8, 0.5));
        self.picks(Voice::Quill, 0..8, &["0...2...3...2..."], (0, 4.0), put(0.4, 0.2, 0.8, 0.4));
        self.solo(Solo::Trumpet, 8, WIDER, (12, 40), put(0.4, 0.4, 0.0, 1.0));
        self.vocal(16, HIGH, 24, (Singer { hard: 0.5, breath: 0.15, ..DIVA }, 41), put(0.36, 0.0, 0.0, 0.9));
        self.hold(Voice::Strings, 0..24, self.score.tonic + 26, put(0.36, 0.0, 1.0, 0.6));
    }

    /// "I shall end it properly."
    fn volans_bows(&mut self) {
        self.chords_are("8 7 0m 0m 0m");
        let first = "20:6A 19:2A 15:4A 20:4A | 19:6A 14:2A 11:4A 14:4A | 12:14A _:2";
        let second = "12:6A 12:2A 12:4A 15:4A | 14:6A 11:2A 7:4A 11:4A | 7:14A _:2";
        for (line, take, pan, level) in [(first, 50, -0.35, 0.6), (first, 51, -0.6, 0.4), (second, 52, 0.45, 0.45)] {
            self.solo(Solo::Trumpet, 0, line, (24, take), put(level, pan, 0.0, 0.5));
        }
        self.vocal(0, "20:16A | 19:12A 14:4a | 12:14A _:2", 24, (DIVA, 53), put(0.5, 0.0, 0.0, 0.6));
        self.hold(Voice::Choir, 0..3, self.score.tonic + 29, put(0.6, 0.0, 1.0, 0.6));
        self.riffs(0..2, &["0.000.000.000.00"], 0.9);
        self.riff(2, 0, "0_______________", 1.0);
        self.roots_at(Voice::Trombones, 0..3, &["X..............."], (0, 15.0), put(0.6, 0.0, 0.8, 0.5));
        self.beats(Drum::Snare, 0..2, &["X.xxX.xxX.xxxxxx"], put(0.6, 0.05, 0.6, 0.35));
        self.beats(Drum::Great, 0..2, &["X.......X...X.X."], put(1.0, 0.0, 0.5, 0.4));
        for drum in [Drum::Great, Drum::Plate, Drum::Crash, Drum::Quake] {
            self.hit(drum, 32.0, put(0.9, 0.0, 0.7, 0.5));
        }
        // What is left is a harpsichord that says what they always say.
        self.tune(Voice::Quill, 3, "12:6 7:10 | 0:16", 12, put(0.6, 0.0, 0.8, 0.5));
    }
}

const COMES_LOW: &str = "
    3:16 | 0:16 | 8:8 3:8 | 5:16 | 0:8 8:8 | 8:8 5:8 | 7:8 2:8 | 2:14 _:2";
