//! What is played: one score for each theme, written down as numbers and patterns.
//!
//! All the melodies are this game's own.

use super::band::{Drum, Voice};
use super::songs::{ANNEKE, DAYBREAK, HUSH, MARROW, MERRIN, ODILE, Song};
use mech_sim::Ace;

/// Whose music it is.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Theme {
    /// The player's own, for every fight that has no other.
    #[default]
    StandDown,
    Marrow,
    Odile,
    Hush,
    Anneke,
    Merrin,
    Patience,
    Volans,
    Penitent,
    /// Nobody's: what a duel is decided to. The music of a mission that asks for it.
    Daybreak,
}

impl Theme {
    pub const ALL: &'static [Self] = &[
        Self::StandDown,
        Self::Marrow,
        Self::Odile,
        Self::Hush,
        Self::Anneke,
        Self::Merrin,
        Self::Patience,
        Self::Volans,
        Self::Penitent,
        Self::Daybreak,
    ];

    /// Whoever turns up brings theirs along.
    pub fn of(ace: Ace) -> Self {
        match ace {
            Ace::Marrow => Self::Marrow,
            Ace::Odile => Self::Odile,
            Ace::Hush => Self::Hush,
            Ace::Anneke => Self::Anneke,
            Ace::Merrin => Self::Merrin,
            Ace::Patience => Self::Patience,
            Ace::Volans => Self::Volans,
            Ace::Penitent => Self::Penitent,
        }
    }
}

/// Three notes over a root, which is so many half tones over the key's own note.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Chord {
    pub root: i32,
    pub third: i32,
    pub fifth: i32,
}

pub const fn minor(root: i32) -> Chord {
    Chord { root, third: 3, fifth: 7 }
}

pub const fn major(root: i32) -> Chord {
    Chord { root, third: 4, fifth: 7 }
}

impl Chord {
    /// Its notes from the lowest up, and on into the next octaves.
    pub fn tone(&self, index: usize) -> i32 {
        self.root + [0, self.third, self.fifth][index % 3] + 12 * (index / 3) as i32
    }
}

/// A note of a melody: half tones over the key's own note, and how many sixteenths long.
pub type Note = (i32, u32);
/// Nothing for as long.
pub const REST: i32 = i32::MIN;

pub struct Score {
    pub bpm: f32,
    /// Sixteenths in a bar.
    pub steps: u32,
    /// The key's own note, down where the guitars are.
    pub tonic: i32,
    pub scale: [i32; 7],
    /// One for each bar. Everything goes round in sixteen.
    pub chords: [Chord; 16],
    /// Guitars and bass, a bar each: how many notes of the scale over the root, `.` for none and `_` for one that
    /// is held on.
    pub riff: [&'static str; 4],
    /// The short bows: which note of the chord.
    pub bows: [&'static str; 2],
    /// Drums: `X` hard, `x` less, `o` hardly.
    pub great: [&'static str; 4],
    pub tall: [&'static str; 4],
    pub snare: [&'static str; 4],
    pub iron: [&'static str; 4],
    /// Brass that strikes together.
    pub stabs: [&'static str; 2],
    /// Eight bars each. The first is the theme, the second goes over the other half of the chords.
    pub first: &'static [Note],
    pub second: &'static [Note],
    /// Who plays the theme, and who answers.
    pub tune: Voice,
    pub answer: Voice,
    /// Who holds the chords when it is at its hardest.
    pub body: Voice,
    /// Who drives it: one that is short, and one that is held on.
    pub drive: (Voice, Voice),
    /// Somebody who plays the theme too, so many sixteenths late.
    pub echo: Option<(u32, Voice)>,
    /// What is struck along with the drums.
    pub metal: Drum,
    /// If it is one, most of the above is only for what is struck and heard once.
    pub song: Option<&'static Song>,
}

impl Score {
    pub fn of(theme: Theme) -> &'static Self {
        match theme {
            Theme::StandDown => &STAND_DOWN,
            Theme::Marrow => &MARROW,
            Theme::Odile => &ODILE,
            Theme::Hush => &HUSH,
            Theme::Anneke => &ANNEKE,
            Theme::Merrin => &MERRIN,
            Theme::Patience => &PATIENCE,
            Theme::Volans => &VOLANS,
            Theme::Penitent => &PENITENT,
            Theme::Daybreak => &DAYBREAK,
        }
    }

    /// The note so many steps of the scale over this one.
    pub fn climb(&self, from: i32, steps: usize) -> i32 {
        if steps == 0 {
            return from;
        }
        let octave = from.div_euclid(12);
        let within = from.rem_euclid(12);
        let at = self.scale.iter().rposition(|note| *note <= within).unwrap_or(0) + steps;
        12 * (octave + (at / 7) as i32) + self.scale[at % 7]
    }
}

const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
/// The same with its second note pushed down, which leans on the first.
const DARK: [i32; 7] = [0, 1, 3, 5, 7, 8, 10];
/// And with its sixth raised, which lets the air in.
const LIGHT: [i32; 7] = [0, 2, 3, 5, 7, 9, 10];

/// D minor, with the chord a half tone over it that never lets it rest. Slow giants on fast feet: the great drums
/// go at half the pace of everything else.
pub const STAND_DOWN: Score = Score {
    bpm: 144.0,
    steps: 16,
    tonic: 38,
    scale: MINOR,
    chords: [
        minor(0),
        minor(0),
        major(8),
        major(8),
        minor(5),
        minor(5),
        major(1),
        major(7),
        minor(0),
        minor(0),
        major(3),
        major(10),
        major(8),
        minor(5),
        major(1),
        major(7),
    ],
    riff: ["0..0..0.0.000.0.", "0..0..0.0.0_2_1_", "0..0..0.0.000.0.", "0.000.00_.4_2_1_"],
    bows: ["0232023202320343", "0232023203430234"],
    great: ["X.....x...X.....", "X.....x...X..x.x", "X.....x...X.....", "X..x..x.X.x.X.xx"],
    tall: ["...x..o.x....x.o", "...x..o.x..x.x..", "...x..o.x....x.o", "x..x..x...xxxXXX"],
    snare: ["........X.......", "........X.....oo", "........X.......", "........X..oxxxX"],
    iron: ["....x.......x...", "....x.......x.o.", "....x.......x...", "....x...x...x.x."],
    stabs: ["X..X..X.........", "X..X..X.....X.X."],
    first: &[
        // It climbs a fifth and falls back, then does it again from higher up.
        (0, 6),
        (7, 10),
        (8, 4),
        (7, 4),
        (3, 8),
        (10, 6),
        (8, 10),
        (5, 4),
        (3, 4),
        (2, 8),
        (5, 6),
        (12, 10),
        (12, 4),
        (10, 4),
        (8, 8),
        (8, 6),
        (13, 10),
        (11, 8),
        (7, 8),
    ],
    second: &[
        (12, 3),
        (12, 3),
        (10, 2),
        (12, 8),
        (7, 3),
        (7, 3),
        (5, 2),
        (7, 8),
        (10, 3),
        (10, 3),
        (7, 2),
        (15, 8),
        (14, 6),
        (12, 2),
        (10, 8),
        (12, 3),
        (12, 3),
        (10, 2),
        (8, 8),
        (10, 6),
        (8, 2),
        (5, 8),
        (8, 3),
        (8, 3),
        (5, 2),
        (13, 8),
        (14, 8),
        (11, 8),
    ],
    tune: Voice::Horns,
    answer: Voice::Lead,
    body: Voice::Choir,
    drive: (Voice::Chug, Voice::Power),
    echo: None,
    metal: Drum::Anvil,
    song: None,
};

/// The same four chords walking down, over and over, and in no hurry.
const PATIENCE: Score = Score {
    bpm: 128.0,
    tonic: 36,
    chords: [
        minor(0),
        major(10),
        major(8),
        major(7),
        minor(0),
        major(10),
        major(8),
        major(7),
        major(3),
        major(10),
        minor(5),
        minor(0),
        major(8),
        minor(5),
        major(7),
        major(7),
    ],
    riff: ["0_______0___0___", "0_______0___2___", "0_______0___0___", "0_______0_1_2_3_"],
    bows: ["0...2...3...2...", "0...2...4...3..."],
    great: ["X.......x.......", "X.......x.....x.", "X.......x.......", "X.......X...X.X."],
    tall: ["............x...", "............x.x.", "............x...", "........x.x.xxxx"],
    snare: ["........X.......", "........X.......", "........X.......", "........X...X..."],
    iron: ["X...............", "................", "x...............", "................"],
    stabs: ["X.......X.......", "X.......X...X..."],
    first: &[(7, 16), (5, 8), (10, 8), (8, 16), (7, 8), (11, 8), (12, 16), (14, 8), (10, 8), (12, 8), (8, 8), (11, 16)],
    second: &[
        (15, 12),
        (14, 4),
        (14, 8),
        (10, 8),
        (12, 12),
        (8, 4),
        (7, 16),
        (12, 8),
        (15, 8),
        (17, 8),
        (12, 8),
        (14, 12),
        (11, 4),
        (7, 16),
    ],
    tune: Voice::Trombones,
    answer: Voice::Horns,
    body: Voice::Low,
    drive: (Voice::Stab, Voice::Trombones),
    metal: Drum::Plate,
    ..STAND_DOWN
};

/// The player's key, and the player's theme turned over: it falls where that one climbs.
const VOLANS: Score = Score {
    bpm: 132.0,
    chords: [
        minor(0),
        major(5),
        major(8),
        major(10),
        minor(0),
        major(3),
        major(10),
        major(7),
        major(8),
        major(10),
        minor(0),
        minor(0),
        major(8),
        major(10),
        major(5),
        major(7),
    ],
    riff: ["0..0..0...0.0...", "0..0..0...0.0...", "0..0..0...0.0...", "0..0..0.0_1_2_4_"],
    bows: ["0233023302330233", "0344034402330233"],
    great: ["X.......X.......", "X.......X...x...", "X.......X.......", "X.......X...X.xx"],
    tall: ["....x.......x...", "....x.......x.x.", "....x.......x...", "....x...x...x.x."],
    snare: ["x.oox.oox.oox.oo", "x.oox.oox.ooxxxx", "x.oox.oox.oox.oo", "x.oox.ooX.xxXXXX"],
    iron: ["................", "................", "................", "............x..."],
    stabs: ["X.....X.X.......", "X.....X.X...X.X."],
    first: &[
        (12, 6),
        (7, 10),
        (5, 4),
        (9, 4),
        (12, 8),
        (15, 6),
        (12, 10),
        (10, 4),
        (14, 4),
        (17, 8),
        (19, 6),
        (12, 10),
        (15, 4),
        (10, 4),
        (7, 8),
        (14, 6),
        (10, 10),
        (11, 8),
        (14, 8),
    ],
    second: &[
        (15, 12),
        (12, 4),
        (17, 12),
        (14, 4),
        (19, 8),
        (15, 8),
        (12, 16),
        (20, 12),
        (15, 4),
        (17, 8),
        (14, 8),
        (12, 8),
        (9, 8),
        (11, 16),
    ],
    answer: Voice::Strings,
    ..STAND_DOWN
};

/// A chorale, on an organ, at a walk. Something like a bell on every other bar.
const PENITENT: Score = Score {
    tonic: 37,
    chords: [
        minor(0),
        major(8),
        minor(5),
        major(7),
        minor(0),
        major(3),
        major(8),
        major(7),
        minor(5),
        minor(0),
        major(1),
        major(7),
        minor(0),
        major(8),
        major(1),
        major(7),
    ],
    riff: ["0_______________", "0_______0_______", "0_______________", "0_______0___1___"],
    bows: ["0.2.3.2.4.3.2.3.", "0.2.3.2.5.4.3.2."],
    great: ["X...............", "x.......x.......", "X...............", "x.......x...x.x."],
    tall: ["................", "............o.o.", "................", "........x.x.xxXX"],
    snare: ["........x.......", "........x.......", "........x.......", "........x......."],
    iron: ["X...............", "................", "x...............", "................"],
    stabs: ["X...............", "X.......X......."],
    first: &[
        (12, 16),
        (12, 8),
        (15, 8),
        (12, 8),
        (8, 8),
        (11, 16),
        (7, 8),
        (12, 8),
        (15, 8),
        (10, 8),
        (12, 8),
        (8, 8),
        (7, 8),
        (11, 8),
    ],
    second: &[
        (8, 8),
        (5, 8),
        (7, 8),
        (3, 8),
        (5, 8),
        (8, 8),
        (11, 16),
        (15, 8),
        (12, 8),
        (15, 8),
        (20, 8),
        (17, 8),
        (13, 8),
        (14, 8),
        (11, 8),
    ],
    tune: Voice::Organ,
    answer: Voice::Trombones,
    drive: (Voice::Chug, Voice::Power),
    metal: Drum::Plate,
    ..STAND_DOWN
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_score_adds_up() {
        for &theme in Theme::ALL {
            let score = Score::of(theme);
            let patterns = [score.riff, score.great, score.tall, score.snare, score.iron].into_iter().flatten();
            for pattern in patterns.chain(score.bows).chain(score.stabs) {
                assert_eq!(pattern.len(), score.steps as usize, "{theme:?}: {pattern}");
            }
            for (name, melody) in [("first", score.first), ("second", score.second)] {
                let long: u32 = melody.iter().map(|(_, long)| long).sum();
                assert_eq!(long, 8 * score.steps, "{theme:?}: {name}");
            }
            assert!(score.steps.is_multiple_of(4) && (60.0..=200.0).contains(&score.bpm), "{theme:?}");
        }
    }

    /// A melody may lean on a note that isn't in the chord, but not for long.
    #[test]
    fn melodies_rest_on_their_chords() {
        for &theme in Theme::ALL {
            let score = Score::of(theme);
            for (name, melody, from) in [("first", score.first, 0), ("second", score.second, 8)] {
                let (mut at, mut fits, mut all) = (0, 0, 0);
                for (note, long) in melody.iter().filter(|(note, long)| *note != REST || *long > 0) {
                    let chord = score.chords[from + (at / score.steps) as usize];
                    if *note != REST {
                        all += long;
                        fits += if (0..3).any(|index| (chord.tone(index) - note) % 12 == 0) { *long } else { 0 };
                    }
                    at += long;
                }
                assert!(fits * 10 >= all * 6, "{theme:?}: {name} fits for {fits} of {all}");
            }
        }
    }
}
