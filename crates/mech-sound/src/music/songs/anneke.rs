//! Anneke Twice's. Whatever is sung comes back from the other side half a second later, by somebody else, and it fits.
//! At this pace half a second is one beat.

use super::super::band::{Drum, Voice};
use super::super::score::{STAND_DOWN, Score};
use super::super::singer::Singer;
use super::super::solo::Solo;
use super::super::tape::{Layer, Page, Put, put};
use super::Song;

/// G minor with a raised sixth. The only one of them that one could dance to.
pub const ANNEKE: Score = Score { bpm: 120.0, tonic: 43, scale: [0, 2, 3, 5, 7, 9, 10], song: Some(&SONG), ..STAND_DOWN };

const SONG: Song = Song {
    bars: 24,
    winds: 12,
    beats: 4,
    // The song, and then eight bars of a mirror: what went up goes down.
    chords: "0m 0m 5 5 3 3 10 10 3 3 5 5 10 10 0m 0m 8 8 10 10 0m 0m 5 5",
    before: "0m 0m 0m 0m 5 5 0m 0m 3 3 10 10",
    loud: [-25.0, -21.5, -20.0, -18.5, -19.0, -24.0],
    plays: |page, layer| match layer {
        Layer::Air => page.anneke_alone(),
        Layer::Pulse => page.anneke_looks(),
        Layer::Drive => page.anneke_machines(),
        Layer::Drums => page.anneke_steps(),
        Layer::Brass => page.anneke_sings(),
        Layer::Peak => page.anneke_glass(),
        Layer::Slow => page.slow(),
    },
    ends: Some((5, |page| page.anneke_stops())),
    lines: &[(0, CALL), (8, RISE), (16, MIRROR), (0, HOOK)],
};

/// Short words with room between them, because somebody else needs that room.
const CALL: &str = "
    7:2A 10:2a _:4 12:2A 10:2a _:4 | 7:2A 10:2a _:2 15:6A 14:2a 12:2a |
    12:2A 9:2a _:4 12:2A 14:2a _:4 | 17:8A 14:4e 12:4a |
    10:2A 15:2a _:4 19:2A 15:2a _:4 | 15:2A 19:2a _:2 19:6A 17:2a 15:2a |
    14:2A 10:2a _:4 14:2A 17:2a _:4 | 17:6A 14:2a 10:8O";
/// And here one step after the other, so that the two of them are always a third or a fourth apart.
const RISE: &str = "
    15:4A 10:4a 15:4A 19:4a | 19:12A 15:4e | 17:4A 12:4a 17:4A 21:4a | 21:12A 17:4e |
    22:4A 17:4a 14:4A 17:4a | 22:8A 21:4e 17:4a | 19:6A 15:2a 12:8O | 12:8O _:8";
/// The same steps, but down.
const MIRROR: &str = "
    27:2 24:2 _:4 20:2 24:2 _:4 | 27:2 24:2 _:2 20:6 24:2 27:2 | 26:2 29:2 _:4 26:2 22:2 _:4 | 22:8 26:4 29:4 |
    31:2 27:2 _:4 24:2 27:2 _:4 | 31:2 27:2 _:2 24:6 27:2 31:2 | 29:2 33:2 _:4 29:2 24:2 _:4 | 21:8 24:4 29:4";
const HOOK: &str = "
    0:2 3:2 7:2 12:2 0:2 3:2 7:2 12:2 | 0:2 3:2 7:2 15:2 14:2 12:2 7:2 3:2 | 5:2 9:2 12:2 17:2 5:2 9:2 12:2 17:2 |
    5:2 9:2 12:2 17:2 14:2 12:2 9:2 5:2 | 3:2 7:2 10:2 15:2 3:2 7:2 10:2 15:2 | 3:2 7:2 10:2 19:2 15:2 10:2 7:2 3:2 |
    10:2 14:2 17:2 22:2 10:2 14:2 17:2 22:2 | 10:2 14:2 17:2 22:2 17:2 14:2 10:2 5:2";

/// The one who goes first, and the one who does as she does.
const ONE: Singer = Singer { small: 1.17, hard: 0.85, breath: 0.12, sways: 22.0, rough: 0.15, ..Singer::MAN };
const TWO: Singer = Singer { small: 1.24, hard: 0.6, breath: 0.24, sways: 22.0, rough: 0.15, ..Singer::MAN };
/// Half a second, in sixteenths.
const LATE: f32 = 4.0;

impl Page<'_> {
    /// Sung from `at` sixteenths into a bar on.
    fn vocal_late(&mut self, bar: u32, late: f32, line: &str, (singer, take): (Singer, u32), how: Put) {
        let shifted = format!("_:{late} {line} _:{}", self.score.steps as f32 - late);
        self.vocal(bar, &shifted, 12, (singer, take), how);
    }

    fn anneke_sings(&mut self) {
        let (left, right) = (put(0.85, -0.55, 0.0, 0.28), put(0.7, 0.62, 0.0, 0.4));
        for (bar, line) in [(0, CALL), (8, RISE)] {
            self.vocal(bar, line, 12, (ONE, bar), left);
            self.vocal_late(bar, LATE, line, (TWO, bar + 1), right);
            // An octave down in the middle, where both of them are.
            self.vocal(bar, line, 0, (Singer { small: 1.05, hard: 0.6, ..ONE }, bar + 2), put(0.3, 0.0, 0.0, 0.3));
        }
        self.solo(Solo::Machine, 16, MIRROR, (12, 0), put(1.15, -0.5, 0.0, 0.3));
        let late = format!("_:4 {MIRROR} _:12");
        self.solo(Solo::Machine, 16, &late, (12, 1), put(0.9, 0.55, 0.0, 0.45));
        // Who was first?
        self.vocal(
            20,
            "7:2A 10:2a _:4 12:2A 10:2a _:4 | 7:2A 10:2a _:12 | 9:8A 12:8a | 17:14A _:2",
            12,
            (TWO, 20),
            Put { pan: 0.55, ..left },
        );
        self.vocal_late(
            20,
            LATE,
            "7:2A 10:2a _:4 12:2A 10:2a _:4 | 7:2A 10:2a _:12 | 5:8A 9:8a | 12:10A _:6",
            (ONE, 21),
            Put { pan: -0.6, ..right },
        );
    }

    fn anneke_machines(&mut self) {
        // A bass that runs in octaves, and saws that breathe with the foot.
        self.roots_at(Voice::Bass, 0..24, &["X.X.X.X.X.X.X.X."], (-8, 1.5), put(0.8, 0.0, 1.0, 0.0));
        self.roots_at(Voice::Chug, 0..16, &["..x...x...x...x.", "..x...x...x.x.x."], (-3, 1.4), put(0.6, 0.0, 1.0, 0.05));
        self.roots_at(Voice::Power, 16..24, &["X...............", "X.......X......."], (-3, 7.5), put(0.45, 0.0, 1.0, 0.1));
        self.chords_at(Voice::Swarm, 0..24, &["X..............."], (17, 15.5), put(0.6, 0.0, 1.0, 0.25));
        self.pump(0.0, 24.0 * 16.0, 4.0, 0.3);
    }

    fn anneke_steps(&mut self) {
        self.beats(Drum::Thump, 0..16, &["X...X...X...X..."], put(1.0, 0.0, 0.1, 0.03));
        self.beats(Drum::Thump, 16..24, &["X.....X...X.....", "X.....X...X...x."], put(1.0, 0.0, 0.1, 0.05));
        self.beats(Drum::Kick, 0..24, &["X...X...X...X..."], put(0.35, 0.0, 0.1, 0.03));
        // Hands on the left, and hands on the right.
        for bar in (0..16).chain(20..24) {
            for (at, side, level) in [(4.0, -0.5, 0.9), (8.0, 0.65, 0.36), (12.0, -0.5, 0.9), (16.0, 0.65, 0.36)] {
                let at = (self.first(bar) + at) % self.first(24);
                self.hit(Drum::Clap, at, put(level, side, 0.3, 0.3));
            }
            self.hit(Drum::Crack, self.first(bar) + 4.0, put(0.6, 0.0, 0.3, 0.25));
            self.hit(Drum::Crack, self.first(bar) + 12.0, put(0.6, 0.0, 0.3, 0.25));
        }
        self.beats(Drum::OpenHat, 0..16, &["..X...X...X...X."], put(0.6, 0.2, 0.6, 0.08));
        for bars in [0..16, 20..24] {
            self.beats(Drum::Hat, bars, &["xoxoxoxoxoxoxoxo", "xoxoxoxoxoxoxxxx"], put(0.45, 0.45, 0.5, 0.06));
        }
        for bar in [0, 8, 16] {
            self.hit(Drum::Crash, self.first(bar), put(0.65, 0.3, 0.8, 0.4));
            self.hit(Drum::Swell, self.first((bar + 23) % 24), put(0.4, 0.0, 1.0, 0.3));
        }
        // Drums that are answered as well.
        for bar in [7, 15, 23] {
            for (at, hard) in [(8.0, 0.6), (9.0, 0.6), (10.0, 0.9)] {
                self.hit(Drum::Tall, self.first(bar) + at, put(hard, -0.8, 0.4, 0.3));
                self.hit(Drum::Tall, self.first(bar) + at + LATE, put(0.8 * hard, 0.8, 0.4, 0.5));
            }
        }
    }

    fn anneke_glass(&mut self) {
        for bar in [0, 8, 16] {
            self.anneke_twice(Voice::Pluck, bar, HOOK, 12, 1.5, put(0.5, -0.6, 0.3, 0.3));
        }
        self.hold(Voice::Strings, 0..24, self.score.tonic + 26, put(0.4, 0.0, 1.0, 0.5));
        self.over(8..16);
        self.pump(0.0, 24.0 * 16.0, 4.0, 0.55);
    }

    /// Notes that come back from the other side.
    fn anneke_twice(&mut self, voice: Voice, bar: u32, line: &str, up: i32, long: f32, how: Put) {
        // The hook only knows the way of the first eight bars, so it takes its steps from the chords after that.
        let mut at = self.first(bar);
        for word in super::words(line) {
            let chord = self.chord((at as u32 / self.score.steps).min(23));
            if let Some(note) = word.note {
                let tones = (0..3).map(|tone| super::super::tape::near(chord.tone(tone), note));
                let note = tones.min_by_key(|tone| (tone - note).abs()).expect("three of them") + self.score.tonic + up;
                self.note(voice, at, note, long, how);
                let back = (at + LATE) % self.first(self.bars);
                self.note(voice, back, note, long, Put { level: how.level * 0.6, pan: -how.pan, ..how });
            }
            at += word.long as f32;
        }
    }

    /// Somebody on the other side of a pane, and it could be you.
    fn anneke_looks(&mut self) {
        let hook = "
            0:2 3:2 7:4 3:2 7:2 12:4 | 10:2 7:2 3:4 7:2 3:2 0:4 | 0:2 3:2 7:4 3:2 7:2 12:4 | 15:2 12:2 7:4 10:8 |
            5:2 9:2 12:4 9:2 12:2 17:4 | 15:2 12:2 9:4 12:2 9:2 5:4 | 0:2 3:2 7:4 3:2 7:2 12:4 | 10:2 7:2 3:4 7:8 |
            3:2 7:2 10:4 7:2 10:2 15:4 | 14:2 10:2 7:4 10:8 | 10:2 14:2 17:4 14:2 17:2 22:4 | 21:2 17:2 14:4 17:8";
        self.anneke_twice(Voice::Pluck, 0, hook, 12, 2.0, put(0.95, -0.7, 0.2, 0.25));
        self.roots_at(Voice::Bass, 0..4, &["X..............."], (-8, 14.0), put(0.6, 0.0, 1.0, 0.0));
        self.roots_at(Voice::Bass, 4..12, &["X.X.X.X.X.X.X.X."], (-8, 1.5), put(0.7, 0.0, 1.0, 0.0));
        self.beats(Drum::Thump, 0..4, &["X.......X......."], put(0.8, 0.0, 0.1, 0.05));
        self.beats(Drum::Thump, 4..11, &["X...X...X...X..."], put(0.9, 0.0, 0.1, 0.05));
        self.beats(Drum::Hat, 2..12, &["..x...x...x...x."], put(0.4, 0.4, 0.5, 0.1));
        for bar in 4..11 {
            self.hit(Drum::Clap, self.first(bar) + 4.0, put(0.5, -0.6, 0.3, 0.3));
            self.hit(Drum::Clap, self.first(bar) + 8.0, put(0.3, 0.7, 0.3, 0.45));
        }
        // Steps, and the same steps.
        for (bar, side) in [(1, -0.8), (3, -0.8)] {
            for step in [8.0, 10.0] {
                self.hit(Drum::Stomp, self.first(bar) + step, put(0.4, side, 0.3, 0.3));
                self.hit(Drum::Stomp, self.first(bar) + step + LATE, put(0.32, -side, 0.3, 0.5));
            }
        }
        let hums = "_:32 | 7:2A 10:2a _:4 12:2A 10:2a _:4 | _:16";
        self.vocal(4, hums, 12, (Singer { hard: 0.4, ..ONE }, 30), put(0.4, -0.5, 0.0, 0.5));
        self.vocal_late(4, LATE, hums, (Singer { hard: 0.3, ..TWO }, 31), put(0.35, 0.6, 0.0, 0.6));
        self.chords_at(Voice::Swarm, 8..12, &["X..............."], (17, 15.5), put(0.4, 0.0, 1.0, 0.3));
        self.pump(self.first(4), self.first(11), 4.0, 0.5);
        // Everything stops, and only the other one goes on for a beat.
        for step in 0..8 {
            self.hit(Drum::Crack, self.first(11) + step as f32, put(0.2 + 0.07 * step as f32, 0.0, 0.3, 0.3));
        }
        for (step, side) in [(8.0, -0.7), (12.0, 0.7)] {
            self.hit(Drum::Clap, self.first(11) + step, put(0.8, side, 0.3, 0.4));
        }
    }

    fn anneke_alone(&mut self) {
        for (bar, line) in [(0, CALL), (8, RISE)] {
            self.vocal(bar, line, 12, (Singer { hard: 0.35, breath: 0.3, ..ONE }, 40 + bar), put(0.6, -0.4, 0.0, 0.6));
            self.vocal_late(bar, LATE, line, (Singer { hard: 0.25, breath: 0.4, ..TWO }, 41 + bar), put(0.4, 0.5, 0.0, 0.9));
        }
        self.chords_at(Voice::Piano, 0..24, &["X..............."], (12, 15.0), put(0.5, 0.0, 1.0, 0.6));
        self.anneke_twice(Voice::Piano, 16, HOOK, 12, 3.0, put(0.3, -0.4, 0.4, 0.6));
        self.hold(Voice::Strings, 8..24, self.score.tonic + 14, put(0.25, 0.0, 1.0, 0.6));
    }

    /// She stops, and half a second later so does the other.
    fn anneke_stops(&mut self) {
        self.chords_are("10 5 0m 0m 0m");
        let last = "22:4A 17:4a 14:4A 17:4a | 21:8A 17:4e 21:4a | 24:3A _:13";
        self.vocal(0, last, 12, (ONE, 50), put(0.8, -0.5, 0.0, 0.3));
        self.vocal_late(0, LATE, last, (TWO, 51), put(0.75, 0.6, 0.0, 0.4));
        self.roots_at(Voice::Bass, 0..2, &["X.X.X.X.X.X.X.X."], (-8, 1.5), put(0.8, 0.0, 1.0, 0.0));
        self.chords_at(Voice::Swarm, 0..2, &["X..............."], (17, 15.5), put(0.6, 0.0, 1.0, 0.25));
        self.pump(0.0, 32.0, 4.0, 0.35);
        self.beats(Drum::Thump, 0..2, &["X...X...X...X..."], put(1.0, 0.0, 0.1, 0.03));
        self.beats(Drum::Clap, 0..2, &["....X.......X..."], put(0.8, 0.2, 0.3, 0.3));
        for (at, side, level) in [(32.0, -0.6, 1.0), (36.0, 0.7, 0.8)] {
            for drum in [Drum::Thump, Drum::Clap, Drum::Crash, Drum::Great] {
                self.hit(drum, at, put(0.7 * level, side, 0.4, 0.4));
            }
            for note in [0, 7, 12, 15] {
                self.note(Voice::Stab, at, self.score.tonic + note, 2.0, put(0.55 * level, side, 0.4, 0.4));
            }
        }
        // And once more, very small, when nobody expects it.
        self.vocal(3, "7:2A 10:2a _:12", 12, (Singer { hard: 0.3, breath: 0.3, ..ONE }, 52), put(0.4, -0.6, 0.0, 0.7));
        self.vocal_late(3, LATE, "7:2A 10:2a _:12", (Singer { hard: 0.25, breath: 0.4, ..TWO }, 53), put(0.35, 0.7, 0.0, 1.0));
    }
}
