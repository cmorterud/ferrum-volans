//! Merrin Gale's. A jig for somebody who thinks a fight is what one does with a fine day. Its first beat is hardly ever
//! there: whoever has no weight doesn't land.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::solo::Solo;
use super::super::tape::{Layer, Page, put};
use super::Song;

/// D major, which nobody else has. It winds itself up in minor, so that one hears the sun come out.
pub const MERRIN: Score = Score {
    bpm: 186.0,
    steps: 12,
    tonic: 38,
    scale: [0, 2, 4, 5, 7, 9, 10],
    drive: (Voice::Power, Voice::Power),
    song: Some(&SONG),
    ..STAND_DOWN
};

const SONG: Song = Song {
    bars: 48,
    winds: 24,
    beats: 2,
    // Twice eight that are danced, sixteen that are sung, and both at once.
    chords: "0 5 0 7 0 5 10 0 0 5 0 7 0 5 10 0 9m 5 0 7 9m 5 7 7 5 7 0 9m 5 7 0 0 0 5 0 7 0 5 10 0 5 7 0 9m 5 7 0 0",
    before: "0m 0m 10 10 0m 0m 5 5 3 3 10 10 0m 5 7m 7m 3 3 10 10 5 5 7 7",
    loud: [-24.0, -21.5, -22.0, -20.0, -18.5, -23.5],
    plays: |page, layer| match layer {
        Layer::Air => page.merrin_rests(),
        Layer::Pulse => page.merrin_teases(),
        Layer::Drive => page.merrin_strums(),
        Layer::Drums => page.merrin_claps(),
        Layer::Brass => page.merrin_whistles(),
        Layer::Peak => page.merrin_company(),
        Layer::Slow => page.slow(),
    },
    ends: Some((10, |page| page.merrin_bows())),
    lines: &[(0, JIG), (16, SUNG), (32, JIG), (40, TAG), (8, THIRDS)],
};

const JIG: &str = "
    7:2A 4:2a 7:2a 12:4A 7:2a | 9:2A 5:2a 9:2a 12:4A 9:2a | 7:2A 4:2a 0:2a 4:2A 5:2a 7:2a | 2:4A 4:2a 2:4A 5:2a |
    7:2A 4:2a 7:2a 12:4A 14:2a | 17:2A 16:2a 14:2a 12:4A 9:2a | 10:2A 14:2a 10:2a 5:2A 7:2a 9:2a | 7:2A 4:2a 2:2a 0:4A 4:2a";
/// A fiddle a third over it.
const THIRDS: &str = "
    12:2A 7:2a 12:2a 16:4A 12:2a | 12:2A 9:2a 12:2a 17:4A 12:2a | 12:2A 7:2a 4:2a 7:2A 9:2a 12:2a | 7:4A 7:2a 7:4A 9:2a |
    12:2A 7:2a 12:2a 16:4A 17:2a | 21:2A 19:2a 17:2a 17:4A 12:2a | 14:2A 17:2a 14:2a 10:2A 10:2a 14:2a |
    12:2A 7:2a 5:2a 4:4A 7:2a";
const SUNG: &str = "
    16:4A 14:2a 12:4A 9:2a | 12:4A 14:2a 12:6A | 16:4A 14:2a 12:4A 7:2a | 14:10A _:2 |
    16:4A 14:2a 12:4A 16:2a | 17:4A 16:2a 12:6A | 14:4A 16:2a 14:4A 11:2a | 14:10A _:2 |
    17:4A 16:2a 17:4A 21:2a | 19:4A 14:2a 11:6A | 16:4A 14:2a 16:4A 19:2a | 16:4A 12:2a 9:6A |
    9:4A 12:2a 17:4A 16:2a | 14:4A 12:2a 11:4A 7:2a | 12:12A | 12:8A _:4";
const TAG: &str = "
    17:4A 16:2a 17:4A 21:2a | 19:4A 14:2a 11:6A | 16:4A 14:2a 16:4A 19:2a | 16:4A 12:2a 9:6A |
    9:4A 12:2a 17:4A 16:2a | 14:4A 16:2a 14:4A 11:2a | 12:12A | 12:6A _:6";
/// Tiptoe, and round the corner.
const TEASES: &str = "
    0:2 _:2 3:2 7:4 5:2 | 3:2 _:2 2:2 0:6 | 2:2 _:2 5:2 10:4 9:2 | 5:12 | 0:2 _:2 3:2 7:4 10:2 | 12:4 10:2 7:6 |
    9:4 7:2 5:4 9:2 | 12:12 | 15:2 _:2 10:2 7:4 10:2 | 15:4 14:2 10:6 | 14:2 _:2 10:2 5:4 10:2 | 14:12 |
    12:4 10:2 7:4 3:2 | 5:4 7:2 9:6 | 10:2 9:2 7:2 5:2 3:2 2:2 | -2:12";

/// Whoever is there, on a "la".
const COMPANY: [(f32, f32); 6] = [(1.17, 0.0), (1.02, -0.6), (1.22, 0.55), (0.96, 0.8), (1.12, -0.85), (1.06, 0.3)];
const MERRY: Singer = Singer { small: 1.1, hard: 0.75, breath: 0.16, sways: 20.0, rough: 0.18, ..Singer::MAN };

impl Page<'_> {
    fn merrin_whistles(&mut self) {
        let whistle = put(0.62, -0.1, 0.0, 0.3);
        self.solo(Solo::Whistle, 0, JIG, (36, 0), whistle);
        self.solo(Solo::Whistle, 8, JIG, (36, 1), whistle);
        self.solo(Solo::Fiddle, 8, THIRDS, (24, 2), put(0.6, 0.45, 0.0, 0.3));
        self.crowd(16, SUNG, 12, (MERRY, 3), &COMPANY, put(0.44, 0.0, 0.0, 0.28));
        // Up there it goes its own way, and lands when the others breathe.
        for (bar, line) in [
            (19, "_:4 14:2A 16:2a 17:2a 19:2a | 21:4A 19:2a 16:6A"),
            (23, "_:2 14:2A 11:2a 14:2A 17:2a 19:2a | 21:4A 17:2a 12:6A"),
            (30, "_:6 12:2A 14:2a 16:2a | 19:2A 16:2a 12:2a 7:4A _:2"),
        ] {
            self.solo(Solo::Whistle, bar, line, (36, 10 + bar), put(0.42, -0.4, 0.0, 0.45));
        }
        // Both at once: they were made for it.
        self.solo(Solo::Whistle, 32, JIG, (36, 50), whistle);
        self.solo(Solo::Fiddle, 32, THIRDS, (24, 51), put(0.6, 0.45, 0.0, 0.3));
        self.crowd(40, TAG, 12, (MERRY, 52), &COMPANY, put(0.44, 0.0, 0.0, 0.28));
        self.solo(Solo::Fiddle, 40, TAG, (24, 60), put(0.4, 0.45, 0.0, 0.3));
        self.solo(Solo::Whistle, 46, "_:6 12:2A 16:2a 19:2a | 24:4A _:8", (36, 61), whistle);
    }

    fn merrin_strums(&mut self) {
        // Strings under a thumb on the first and the fourth, and a box that breathes between them.
        self.roots_at(Voice::Pizz, 0..16, &["x.....X.....", "x.....X...x."], (2, 3.0), put(1.0, -0.1, 1.0, 0.1));
        self.roots_at(Voice::Bass, 16..48, &["X.....X.....", "X.....X...x."], (-4, 3.4), put(0.8, 0.0, 1.0, 0.0));
        self.chords_at(Voice::Reeds, 8..48, &["..X.x...X.x.", "..X.x...X.xx"], (19, 1.5), put(0.62, 0.35, 0.8, 0.2));
        self.chords_at(Voice::Harp, 0..48, &["X.x.x.X.x.x."], (22, 1.8), put(0.42, -0.45, 0.4, 0.2));
        self.roots_at(Voice::Power, 16..48, &["X.....x.....", "X.....X...x."], (0, 4.6), put(0.42, 0.0, 1.0, 0.1));
    }

    fn merrin_claps(&mut self) {
        // No foot on the first beat while it is danced: it is in the air there.
        self.beats(Drum::Clap, 0..16, &["......X.....", "......X.x..."], put(0.95, 0.15, 0.8, 0.3));
        self.beats(Drum::Tall, 0..16, &["..o.x.X.o.x.", "..o.x.X.oxxx"], put(0.5, 0.2, 0.5, 0.25));
        self.beats(Drum::Stomp, 8..16, &["......X.....", "......X...x."], put(0.6, 0.0, 0.7, 0.3));
        self.beats(Drum::Shaker, 0..48, &["X.o.x.X.o.x."], put(0.36, 0.5, 0.6, 0.1));
        // And then everybody comes down together.
        self.beats(Drum::Stomp, 16..48, &["X...........", "X.........x."], put(1.0, 0.0, 0.7, 0.3));
        self.beats(Drum::Kick, 16..48, &["X.....x.....", "X.....x...x."], put(0.7, 0.0, 0.2, 0.05));
        self.beats(Drum::Clap, 16..48, &["......X....."], put(1.0, 0.15, 0.8, 0.3));
        self.beats(Drum::Crack, 32..48, &["......X.....", "......X...o."], put(0.6, 0.0, 0.4, 0.25));
        self.beats(Drum::Tall, 16..48, &["X.o.x.X.o.x.", "X.o.x.X.oxxx"], put(0.46, 0.3, 0.5, 0.25));
        for bar in [0, 16, 24, 32, 40] {
            self.hit(Drum::Crash, self.first(bar), put(0.5, 0.35, 0.8, 0.35));
        }
        for bar in [15, 31, 47] {
            for step in 0..6 {
                self.hit(Drum::Stomp, self.first(bar) + 6.0 + step as f32, put(0.3 + 0.08 * step as f32, 0.2, 0.7, 0.3));
            }
        }
    }

    fn merrin_company(&mut self) {
        let tonic = self.score.tonic;
        self.hold(Voice::Strings, 16..48, tonic + 26, put(0.5, 0.0, 1.0, 0.4));
        self.hold(Voice::Horns, 24..48, tonic + 17, put(0.4, 0.1, 0.9, 0.4));
        self.chords_at(Voice::Pizz, 0..16, &["......X...x."], (24, 1.5), put(0.6, 0.3, 0.6, 0.3));
        // "Hey!"
        for bar in [7, 15, 23, 31, 39] {
            let who = Singer { hard: 1.0, breath: 0.3, sways: 0.0, rough: 0.4, ..MERRY };
            self.crowd(bar, "_:6 16:4A _:2", 12, (who, 70 + bar), &COMPANY[1..], put(0.36, 0.0, 0.0, 0.35));
        }
        self.over(40..48);
    }

    fn merrin_teases(&mut self) {
        // A string plucked behind your left ear, and then behind the right one.
        self.tune(Voice::Pizz, 0, TEASES, 24, put(1.0, -0.4, 0.4, 0.3));
        self.roots_at(Voice::Pizz, 0..24, &["X.....x.....", "x.....X...x."], (2, 3.0), put(0.9, 0.3, 0.8, 0.15));
        self.beats(Drum::Tick, 0..24, &["x.o.x.X.o.x."], put(0.3, 0.5, 0.5, 0.2));
        self.beats(Drum::Tall, 8..24, &["......x.....", "......x.o.x."], put(0.45, 0.2, 0.5, 0.3));
        self.beats(Drum::Clap, 12..24, &["......X....."], put(0.45, -0.2, 0.7, 0.4));
        self.chords_at(Voice::Reeds, 16..24, &["..x.x...x.x."], (19, 1.4), put(0.6, 0.3, 0.8, 0.25));
        self.beats(Drum::Stomp, 16..23, &["......X.....", "......X...x."], put(0.6, 0.0, 0.7, 0.3));
        let up = "
            10:2A 7:2a 10:2a 15:4A 10:2a | 15:2A 14:2a 12:2a 10:4A 7:2a | 14:2A 10:2a 14:2a 17:4A 14:2a | 10:2A 12:2a 14:2a 17:6A |
            9:2A 5:2a 9:2a 12:4A 14:2a | 17:2A 16:2a 14:2a 12:4A 9:2a | 11:2A 14:2a 17:2a 19:4A 14:2a | 19:10A _:2";
        self.solo(Solo::Whistle, 16, up, (36, 80), put(0.55, -0.2, 0.0, 0.35));
        for (bar, line) in [(3, "_:6 17:2A 14:2a 10:2a"), (7, "_:6 12:2A 9:2a 5:2a"), (11, "_:6 14:2A 17:2a 22:2a")] {
            self.solo(Solo::Whistle, bar, line, (36, 81 + bar), put(0.36, 0.6, 0.0, 0.6));
        }
    }

    fn merrin_rests(&mut self) {
        self.picks(Voice::Harp, 0..48, &["0.2.3.4.3.2.", "0.2.3.5.4.3."], (0, 5.0), put(0.5, -0.2, 0.5, 0.5));
        self.crowd(16, SUNG, 12, (Singer { hard: 0.35, breath: 0.3, ..MERRY }, 90), &COMPANY[..3], put(0.4, 0.0, 0.0, 0.6));
        self.solo(Solo::Whistle, 32, JIG, (24, 95), put(0.4, 0.2, 0.0, 0.8));
        self.hold(Voice::Strings, 16..48, self.score.tonic + 26, put(0.25, 0.0, 1.0, 0.6));
    }

    /// A bow, a knock on wood, and gone.
    fn merrin_bows(&mut self) {
        self.chords_are("5 7 0 9m 5 7 0 0 0 0");
        let last = "17:4A 16:2a 17:4A 21:2a | 19:4A 14:2a 11:6A | 16:4A 14:2a 16:4A 19:2a | 16:4A 12:2a 9:6A | 9:4A 12:2a 17:4A 16:2a | 14:4A 16:2a 14:4A 11:2a | 12:12A | 12:4A _:8";
        self.crowd(0, last, 12, (MERRY, 100), &COMPANY, put(0.44, 0.0, 0.0, 0.3));
        self.solo(Solo::Fiddle, 0, last, (24, 101), put(0.4, 0.45, 0.0, 0.3));
        self.solo(Solo::Whistle, 6, "12:2A 14:2a 16:2a 17:2A 19:2a 23:2a | 24:4A _:8", (36, 102), put(0.55, -0.2, 0.0, 0.35));
        self.chords_at(Voice::Reeds, 0..7, &["X.x.x.X.x.x."], (19, 1.6), put(0.5, 0.3, 0.8, 0.2));
        self.roots_at(Voice::Bass, 0..7, &["X.....X....."], (-4, 3.4), put(0.7, 0.0, 1.0, 0.0));
        self.beats(Drum::Stomp, 0..7, &["X.....x....."], put(0.9, 0.0, 0.7, 0.3));
        self.beats(Drum::Clap, 0..7, &["......X....."], put(0.9, 0.1, 0.8, 0.3));
        self.beats(Drum::Tall, 0..7, &["X.o.x.X.oxxx"], put(0.45, 0.3, 0.5, 0.25));
        for (at, level) in [(84.0, 1.0), (92.0, 0.6), (94.0, 0.6)] {
            self.hit(Drum::Stomp, at, put(level, 0.0, 0.7, 0.4));
            self.hit(Drum::Clap, at, put(0.8 * level, 0.0, 0.7, 0.4));
        }
        for note in [0, 4, 7, 12, 16] {
            self.note(Voice::Harp, 84.0 + 0.3 * note as f32, self.score.tonic + 24 + note, 12.0, put(0.5, 0.0, 0.5, 0.5));
        }
        self.solo(Solo::Whistle, 8, "_:6 19:2A 16:2a 19:2a | 24:2A _:10", (36, 103), put(0.35, 0.5, 0.0, 0.8));
    }
}
