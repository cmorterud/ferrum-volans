//! The paints there are to pick from. A design file can have any color at all.

use crate::design::Paint;
use bevy::prelude::*;

/// What can be painted a color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paintable {
    Armor,
    Accent,
    Bone,
    Sensor,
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
pub const WEAR: &[(&str, &str, Option<f32>)] = &[
    ("As it comes", "", None),
    ("Fresh", "out of the factory this morning", Some(0.0)),
    ("Clean", "scuffed at the edges", Some(0.2)),
    ("Used", "a season of work", Some(0.45)),
    ("Worn", "bare metal wherever something rubs", Some(0.7)),
    ("Ancient", "it has seen everything", Some(1.0)),
];

impl Paintable {
    pub fn name(self) -> &'static str {
        match self {
            Self::Armor => "Armor",
            Self::Accent => "Accent",
            Self::Bone => "Trim",
            Self::Sensor => "Sensors",
        }
    }

    pub fn place(self, paint: &mut Paint) -> &mut Option<LinearRgba> {
        match self {
            Self::Armor => &mut paint.armor,
            Self::Accent => &mut paint.accent,
            Self::Bone => &mut paint.bone,
            Self::Sensor => &mut paint.sensor,
        }
    }

    pub fn of(self, paint: &Paint) -> Option<LinearRgba> {
        *self.place(&mut paint.clone())
    }

    pub fn colors(self) -> impl Iterator<Item = (&'static str, LinearRgba)> {
        let colors = if self == Self::Sensor { GLOWS } else { PAINTS };
        colors.iter().map(|(name, hex)| (*name, Srgba::hex(hex).expect("a test reads them all").into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
