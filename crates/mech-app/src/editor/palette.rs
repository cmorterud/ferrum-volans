//! The paints there are to pick from. A design file can have any color at all.

use crate::design::Coat;
use bevy::prelude::*;
use mech_art::coats::{Finish, Pattern, Weather};
use mech_art::extras::{Antennas, Cables, Cloak, Crest, Fins, Plates, Skirts};
use mech_art::marks::{Emblem, Spot};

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

pub const EMBLEMS: Kinds<Emblem> = &[
    ("As it comes", "", None),
    ("Lionfish", "", Some(Emblem::Lionfish)),
    ("Anvil", "", Some(Emblem::Anvil)),
    ("Comet", "", Some(Emblem::Comet)),
    ("Eclipse", "", Some(Emblem::Eclipse)),
    ("Hare", "", Some(Emblem::Hare)),
    ("Spade", "", Some(Emblem::Spade)),
    ("Bolt", "", Some(Emblem::Bolt)),
    ("Wrenches", "", Some(Emblem::Wrenches)),
    ("Lighthouse", "", Some(Emblem::Lighthouse)),
    ("Breaker", "", Some(Emblem::Breaker)),
    ("Beetle", "", Some(Emblem::Beetle)),
    ("Hourglass", "", Some(Emblem::Hourglass)),
    ("Owl", "", Some(Emblem::Owl)),
    ("Compass", "", Some(Emblem::Compass)),
    ("Serpent", "", Some(Emblem::Serpent)),
    ("Summit", "", Some(Emblem::Summit)),
    ("Lantern", "", Some(Emblem::Lantern)),
    ("Fluke", "", Some(Emblem::Fluke)),
    ("Antlers", "", Some(Emblem::Antlers)),
    ("Moth", "", Some(Emblem::Moth)),
    ("None", "", Some(Emblem::Blank)),
];

/// What can be left off altogether, which is the first of each.
type Worn<T> = &'static [(&'static str, &'static str, T)];

pub const CRESTS: Worn<Crest> = &[
    ("None", "", Crest::Bare),
    ("Keel", "one tall blade, raked back", Crest::Keel),
    ("Quills", "banded spines, like the fish on the shoulder", Crest::Quills),
    ("Hood", "three rows of plates round the back of the head", Crest::Hood),
];

pub const FINS: Worn<Fins> = &[
    ("None", "", Fins::Bare),
    ("Blades", "a long one on the side of each engine", Fins::Blades),
    ("Strakes", "three short ones there", Fins::Strakes),
    ("Heels", "low on the outside of the legs", Fins::Heels),
];

pub const ANTENNAS: Worn<Antennas> = &[
    ("None", "", Antennas::Bare),
    ("Whips", "two long rods that bend as it goes", Antennas::Whips),
    ("Mast", "a stout one with a dish", Antennas::Mast),
    ("Both", "the mast, and one rod beside it", Antennas::Both),
];

pub const PLATES: Worn<Plates> = &[
    ("None", "", Plates::Bare),
    ("Slabs", "a second skin over each shoulder", Plates::Slabs),
    ("Door", "a shield over the left arm, off some hangar", Plates::Door),
    ("Barbs", "hooked blades", Plates::Barbs),
];

pub const SKIRTS: Worn<Skirts> = &[
    ("None", "", Skirts::Bare),
    ("Tassets", "plates in front and at the hips, one hung from the other", Skirts::Tassets),
    ("Tails", "a long one behind each leg", Skirts::Tails),
    ("Both", "", Skirts::Both),
];

pub const CABLES: Worn<Cables> = &[
    ("None", "", Cables::Bare),
    ("Loops", "bundles from the chest to the back", Cables::Loops),
    ("Torn", "thick hoses that swing loose, with the plug still on", Cables::Torn),
];

pub const CLOAKS: Worn<Cloak> = &[
    ("None", "", Cloak::Bare),
    ("Half", "over the left arm", Cloak::Half),
    ("Full", "over both arms", Cloak::Full),
    ("Tails", "two long ones from the backs of the shoulders", Cloak::Tails),
];

pub const SPOTS: &[(&str, &str, Spot)] = &[
    ("Shoulders", "the number stays on the chest", Spot::Shoulders),
    ("Chest", "in place of the number there", Spot::Chest),
    ("Both", "", Spot::Both),
];

/// Names to pick for those who don't want to type one.
pub const NAMES: &[&str] = &[
    "Old Thunder",
    "Second Wind",
    "Night Ferry",
    "Paper Tiger",
    "Iron Lullaby",
    "Slow Burn",
    "Last Word",
    "Mother Hen",
    "Cold Supper",
    "Loose Change",
    "Plan B",
    "Overtime",
    "Tin Choir",
    "Copper Kettle",
    "Big Weather",
    "Good Neighbor",
    "Small Mercy",
    "Undertow",
    "Bad Penny",
    "Storm Cellar",
];

/// The colors the marks can have, which are those of any other paint.
pub fn inks() -> impl Iterator<Item = (&'static str, [u8; 3])> {
    PAINTS.iter().map(|(name, hex)| (*name, Srgba::hex(hex).expect("a test reads them all").to_u8_array_no_alpha()))
}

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
    fn every_name_fits_and_there_is_a_stencil_for_all_of_it() {
        for name in NAMES {
            assert_eq!(mech_art::marks::Marks::stenciled(name), name.to_uppercase());
        }
    }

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
        all(EMBLEMS, Emblem::ALL);
        fn worn<T: Copy + PartialEq + std::fmt::Debug>(kinds: Worn<T>, known: &[T]) {
            assert_eq!(kinds.iter().map(|(.., kind)| *kind).collect::<Vec<_>>(), known);
        }
        worn(CRESTS, Crest::ALL);
        worn(FINS, Fins::ALL);
        worn(ANTENNAS, Antennas::ALL);
        worn(PLATES, Plates::ALL);
        worn(SKIRTS, Skirts::ALL);
        worn(CABLES, Cables::ALL);
        worn(CLOAKS, Cloak::ALL);
        assert_eq!(SPOTS.iter().map(|(.., spot)| *spot).collect::<Vec<_>>(), Spot::ALL);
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
