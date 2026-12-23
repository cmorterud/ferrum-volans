//! The paints there are to pick from. A design file can have any color at all.

use crate::design::Coat;
use bevy::prelude::*;
use mech_art::coats::{Finish, Pattern, Weather};

/// What can be painted a color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paintable {
    Armor,
    Accent,
    Bone,
    Sensor,
    /// The second color of the pattern.
    Second,
    /// What the engines burn in.
    Flame,
    /// The beams and the plasma it fires.
    Shots,
}

const PAINTS: &[(&str, &str)] = &[
    ("Chalk", "#d8dde2"),
    ("Bone", "#cfc3aa"),
    ("Ash", "#8d949c"),
    ("Slate", "#5a636d"),
    ("Gunmetal", "#363c44"),
    ("Soot", "#1b1d20"),
    ("Sand", "#b39a6b"),
    ("Olive", "#5c6238"),
    ("Moss", "#33472f"),
    ("Bottle green", "#123a30"),
    ("Teal", "#1d6a6e"),
    ("Sky", "#6c9cc4"),
    ("Cobalt", "#1f4fa8"),
    ("Midnight", "#17223f"),
    ("Plum", "#4b2350"),
    ("Crimson", "#8e1420"),
    ("Rust", "#8a3a18"),
    ("Hazard orange", "#d2601a"),
    ("Amber", "#e0a02c"),
    ("Straw", "#e2d27a"),
];

const GLOWS: &[(&str, &str)] = &[
    ("Ice", "#9fe4ff"),
    ("Cyan", "#22d3ff"),
    ("Blue", "#3a6bff"),
    ("Violet", "#a04bff"),
    ("Rose", "#ff4f9a"),
    ("Red", "#ff2a1a"),
    ("Orange", "#ff7a1a"),
    ("Gold", "#ffc53a"),
    ("Lime", "#b4ff3a"),
    ("Green", "#3aff8a"),
    ("White", "#ffffff"),
];

/// How used it looks. Nothing leaves it as that mech comes.
pub const WEAR: Kinds<f32> = &[
    ("As it comes", "", None),
    ("Fresh", "out of the factory this morning", Some(0.0)),
    ("Clean", "scuffed at the edges", Some(0.2)),
    ("Used", "a season of work", Some(0.45)),
    ("Worn", "bare metal wherever something rubs", Some(0.7)),
    ("Ancient", "it has seen everything", Some(1.0)),
];

type Kinds<T> = &'static [(&'static str, &'static str, Option<T>)];

pub const PATTERNS: Kinds<Pattern> = &[
    ("As it comes", "", None),
    ("Plain", "one color", Some(Pattern::Plain)),
    ("Splinter", "sharp shards that break up its outline", Some(Pattern::Splinter)),
    ("Mottled", "soft blotches", Some(Pattern::Mottled)),
    ("Broad bands", "all the way round", Some(Pattern::Bands)),
    ("Half and half", "one color to each side", Some(Pattern::Halves)),
    ("Hazard stripes", "belts of them, to be seen from afar", Some(Pattern::Hazard)),
    ("Sun-faded", "bleached from above", Some(Pattern::Faded)),
];

pub const FINISHES: Kinds<Finish> = &[
    ("As it comes", "", None),
    ("Satin", "a dull shine", Some(Finish::Satin)),
    ("Matte", "none at all", Some(Finish::Matte)),
    ("Gloss", "fresh lacquer", Some(Finish::Gloss)),
    ("Bare metal", "hardly any paint on it", Some(Finish::Metal)),
    ("Pearl", "another color from the side", Some(Finish::Pearl)),
];

/// How much of it there is, the wear says.
pub const WEATHERS: Kinds<Weather> = &[
    ("As it comes", "", None),
    ("Dry", "only rubbed and scratched", Some(Weather::Dry)),
    ("Rust", "it eats in from the edges and runs down", Some(Weather::Rust)),
    ("Soot", "too long behind somebody else's engines", Some(Weather::Soot)),
    ("Frost", "white on whatever faces up", Some(Weather::Frost)),
    ("Dust", "kicked up from the ground", Some(Weather::Dust)),
];

impl Paintable {
    pub fn name(self) -> &'static str {
        match self {
            Self::Armor => "Armor",
            Self::Accent => "Accent",
            Self::Bone => "Trim",
            Self::Sensor => "Sensors",
            Self::Second => "Pattern color",
            Self::Flame => "Flames",
            Self::Shots => "Shots",
        }
    }

    pub fn place(self, paint: &mut Coat) -> &mut Option<LinearRgba> {
        match self {
            Self::Armor => &mut paint.armor,
            Self::Accent => &mut paint.accent,
            Self::Bone => &mut paint.bone,
            Self::Sensor => &mut paint.sensor,
            Self::Second => &mut paint.second,
            Self::Flame => &mut paint.flame,
            Self::Shots => &mut paint.shots,
        }
    }

    pub fn of(self, paint: &Coat) -> Option<LinearRgba> {
        *self.place(&mut paint.clone())
    }

    pub fn colors(self) -> impl Iterator<Item = (&'static str, LinearRgba)> {
        let colors = if matches!(self, Self::Sensor | Self::Flame | Self::Shots) { GLOWS } else { PAINTS };
        colors.iter().map(|(name, hex)| (*name, Srgba::hex(hex).expect("a test reads them all").into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_can_be_picked() {
        fn all<T: Copy + PartialEq + std::fmt::Debug>(kinds: Kinds<T>, known: &[T]) {
            let picks: Vec<T> = kinds.iter().filter_map(|(.., kind)| *kind).collect();
            assert!(known.iter().all(|kind| picks.contains(kind)) && picks.len() == known.len(), "{picks:?}");
            assert_eq!(kinds[0].2, None);
        }
        all(PATTERNS, Pattern::ALL);
        all(FINISHES, Finish::ALL);
        all(WEATHERS, Weather::ALL);
    }

    #[test]
    fn every_color_reads_and_has_a_name_of_its_own() {
        for place in [Paintable::Armor, Paintable::Sensor] {
            let all: Vec<_> = place.colors().collect();
            for (index, (name, color)) in all.iter().enumerate() {
                assert!(all[..index].iter().all(|(other, same)| other != name && same != color), "{name}");
            }
        }
    }
}
