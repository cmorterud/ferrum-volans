//! How a mech can be painted besides its colors. coats.wesl draws it, and has the same numbers.

use bevy::prelude::*;

/// A few kinds of something that a design can name.
macro_rules! kinds {
    ($(#[$about:meta])* $kind:ident { $($(#[$one:meta])* $name:ident = $id:literal),* $(,)? }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub enum $kind {
            #[default]
            $($(#[$one])* $name),*
        }

        impl $kind {
            pub const ALL: &[Self] = &[$(Self::$name),*];

            /// Its name in a saved design.
            pub const fn id(self) -> &'static str {
                match self { $(Self::$name => $id),* }
            }

            pub fn named(id: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|kind| kind.id() == id)
            }
        }
    };
}
pub(crate) use kinds;

kinds! {
    /// What is painted over the armor and the trim in a second color.
    Pattern {
        Plain = "plain",
        /// Shards of three paints.
        Splinter = "splinter",
        /// Belts of slanted stripes.
        Hazard = "hazard",
        /// One color to the right and the other to the left.
        Halves = "halves",
        /// Bleached from above.
        Faded = "faded",
        /// Broad ones, all round it.
        Bands = "bands",
        /// Soft blotches.
        Mottled = "mottled",
    }
}

kinds! {
    /// How the paint shines.
    Finish {
        Satin = "satin",
        Matte = "matte",
        Gloss = "gloss",
        /// Hardly any paint on it.
        Metal = "metal",
        /// Another color from the side.
        Pearl = "pearl",
    }
}

kinds! {
    /// What the weather leaves, besides paint that is rubbed through. The wear says how much of it.
    Weather {
        Dry = "dry",
        Rust = "rust",
        Soot = "soot",
        Frost = "frost",
        Dust = "dust",
    }
}

impl Pattern {
    /// Its second color, if nobody picked one, on a mech with this armor and accent.
    pub fn usual(self, armor: Vec3, accent: Vec3) -> Vec3 {
        // Dark on armor that is bright, and the other way round.
        let against = |dark, light| if armor.element_sum() > 0.45 { dark } else { light };
        match self {
            Self::Plain => Vec3::ZERO,
            Self::Splinter => against(Vec3::new(0.025, 0.06, 0.14), Vec3::new(0.3, 0.34, 0.38)),
            Self::Mottled => against(Vec3::new(0.055, 0.052, 0.018), Vec3::new(0.36, 0.3, 0.18)),
            Self::Hazard => Vec3::new(0.78, 0.4, 0.03),
            Self::Halves | Self::Bands => accent,
            Self::Faded => armor.lerp(Vec3::new(0.72, 0.68, 0.6), 0.75),
        }
    }
}

impl Finish {
    /// What it makes of a paint's color, roughness and metal.
    pub(crate) fn over(self, color: Vec3, rough: f32, metal: f32) -> (Vec3, f32, f32) {
        match self {
            Self::Satin => (color, rough, metal),
            Self::Matte => (color * 0.92, 1.8, 0.0),
            Self::Gloss => (color * 1.05, 0.12, 0.05),
            // Metal only shows what it mirrors, so it has to be brighter than paint.
            Self::Metal => (color.lerp(Vec3::splat(0.5 + color.max_element() * 0.4), 0.45), 0.5, 1.8),
            Self::Pearl => (color, 0.32, 0.12),
        }
    }
}
