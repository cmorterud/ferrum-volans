//! A mech somebody put together: what it is made of, and how it is painted. Kept as a small text file.
//!
//! The parts go to the simulation as a [`Loadout`]. The paint stays here: the simulation has no place
//! for it, so how a mech looks can't change how it plays.

use bevy::prelude::*;
use mech_art::surfaces::Livery;
use mech_sim::loadout::Misfit;
use mech_sim::{Loadout, Slot};

/// The designs that come with the game, by the name that picks them.
const BUILT_IN: &[(&str, &str)] = &[
    ("standard", include_str!("../../../designs/standard.toml")),
    ("juggernaut", include_str!("../../../designs/juggernaut.toml")),
    ("kestrel", include_str!("../../../designs/kestrel.toml")),
    ("gunsmith", include_str!("../../../designs/gunsmith.toml")),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Design {
    pub name: String,
    pub loadout: Loadout,
    pub paint: Paint,
}

/// What is left out stays as that mech is painted otherwise.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paint {
    pub armor: Option<LinearRgba>,
    pub accent: Option<LinearRgba>,
    pub bone: Option<LinearRgba>,
    /// The color of what glows on its head.
    pub sensor: Option<LinearRgba>,
    /// 0 is fresh from the factory, and 1 has seen everything.
    pub wear: Option<f32>,
}

impl Paint {
    /// These paints over the ones it would have had.
    pub fn over(&self, base: &Livery) -> Livery {
        /// How much brighter than white paint a sensor shines.
        const SHINE: f32 = 6.5;
        let paint = |color: Option<LinearRgba>, base: Vec3| color.map_or(base, |color| color.to_vec3());
        Livery {
            armor: paint(self.armor, base.armor),
            accent: paint(self.accent, base.accent),
            bone: paint(self.bone, base.bone),
            sensor: self.sensor.map_or(base.sensor, |color| color.to_vec3() * SHINE),
            wear: self.wear.unwrap_or(base.wear),
        }
    }

    fn set(&mut self, place: &str, value: &toml::Value) -> Result<(), String> {
        let color = match place {
            "armor" => &mut self.armor,
            "accent" => &mut self.accent,
            "bone" => &mut self.bone,
            "sensor" => &mut self.sensor,
            "wear" => {
                let number = value.as_float().or(value.as_integer().map(|whole| whole as f64));
                let number = number.filter(|number| (0.0..=1.0).contains(number));
                self.wear = Some(number.ok_or("wear has to be a number from 0 to 1")? as f32);
                return Ok(());
            }
            _ => return Err(format!("nothing called {place} can be painted. These can: armor, accent, bone, sensor, wear")),
        };
        let read = value.as_str().and_then(|text| Srgba::hex(text).ok());
        *color = Some(read.ok_or_else(|| format!("{place} has to be a color such as \"#c25a1e\""))?.into());
        Ok(())
    }
}

impl Design {
    /// The design that comes with the game under this name, or else the file at this path.
    pub fn find(name: &str) -> Result<Self, String> {
        if let Some((_, text)) = BUILT_IN.iter().find(|(known, _)| *known == name) {
            return Self::read(text);
        }
        let known = BUILT_IN.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");
        let text = std::fs::read_to_string(name).map_err(|why| format!("no design {name} ({why}). There are: {known}"))?;
        Self::read(&text).map_err(|why| format!("{name}: {why}"))
    }

    pub fn read(text: &str) -> Result<Self, String> {
        let table: toml::Table = text.parse().map_err(|why| format!("{why}"))?;
        let mut design = Self::default();
        for (key, value) in &table {
            match (key.as_str(), value) {
                ("name", toml::Value::String(name)) => design.name.clone_from(name),
                ("parts", toml::Value::Table(parts)) => {
                    for (slot, item) in parts {
                        design.fit(slot, item)?;
                    }
                }
                ("paint", toml::Value::Table(paints)) => {
                    for (place, value) in paints {
                        design.paint.set(place, value)?;
                    }
                }
                _ => return Err(format!("{key} is not something a design has, or not in the right form")),
            }
        }
        Ok(design)
    }

    fn fit(&mut self, slot: &str, item: &toml::Value) -> Result<(), String> {
        let slots = || Slot::ALL.map(Slot::id).join(", ");
        let place = Slot::ALL.into_iter().find(|place| place.id() == slot);
        let place = place.ok_or_else(|| format!("a mech has no {slot}. It has: {}", slots()))?;
        let choices = || place.choices().map(|item| item.id).collect::<Vec<_>>().join(", ");
        let item = item.as_str().ok_or_else(|| format!("{slot} has to be a name in quotes, one of: {}", choices()))?;
        self.loadout.set(place, item).map_err(|why| match why {
            Misfit::NoSuchItem => format!("there is no {item}. For {slot} there are: {}", choices()),
            Misfit::WrongSlot => format!("{item} doesn't go on {slot}. These do: {}", choices()),
        })
    }

    /// The text that [`Self::read`] turns back into this.
    #[cfg_attr(not(test), allow(dead_code, reason = "the editor will save with it"))]
    pub fn write(&self) -> String {
        let mut parts = toml::Table::new();
        for slot in Slot::ALL {
            parts.insert(slot.id().into(), self.loadout.get(slot).id.into());
        }
        let Paint { armor, accent, bone, sensor, wear } = &self.paint;
        let mut paint = toml::Table::new();
        for (place, color) in [("armor", armor), ("accent", accent), ("bone", bone), ("sensor", sensor)] {
            if let Some(color) = color {
                paint.insert(place.into(), Srgba::from(*color).to_hex().into());
            }
        }
        if let Some(wear) = wear {
            // Through text, or 0.6 would be saved as 0.6000000238418579.
            paint.insert("wear".into(), wear.to_string().parse::<f64>().expect("a number").into());
        }
        let mut design = toml::Table::new();
        design.insert("name".into(), self.name.clone().into());
        design.insert("parts".into(), parts.into());
        design.insert("paint".into(), paint.into());
        design.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_art::surfaces::RIVAL;

    #[test]
    fn every_design_that_comes_with_the_game_reads_and_is_its_own() {
        let designs: Vec<Design> = BUILT_IN.iter().map(|(name, _)| Design::find(name).unwrap()).collect();
        assert_eq!((designs[0].loadout, &designs[0].paint), (Loadout::default(), &Paint::default()));
        for (index, design) in designs.iter().enumerate() {
            assert_eq!(design.name.to_lowercase(), BUILT_IN[index].0);
            assert!(designs[..index].iter().all(|other| other.loadout != design.loadout));
        }
    }

    #[test]
    fn what_is_written_reads_back_the_same() {
        for (name, _) in BUILT_IN {
            let design = Design::find(name).unwrap();
            let back = Design::read(&design.write()).unwrap();
            assert_eq!((&back.name, back.loadout, back.paint.wear), (&design.name, design.loadout, design.paint.wear));
            // Colors go through 8 bits each way, so they are compared as written.
            assert_eq!(back.write(), design.write());
        }
    }

    #[test]
    fn only_what_is_painted_changes() {
        let design = Design::read("[paint]\naccent = \"#ffffff\"\nwear = 0").unwrap();
        let livery = design.paint.over(&RIVAL);
        assert_eq!((livery.accent, livery.wear), (Vec3::ONE, 0.0));
        assert_eq!((livery.armor, livery.bone, livery.sensor), (RIVAL.armor, RIVAL.bone, RIVAL.sensor));
        assert_eq!(design.loadout, Loadout::default());
    }

    #[test]
    fn a_mistake_is_explained() {
        for (text, says) in [
            ("[parts]\nwings = \"heron\"", "a mech has no wings"),
            ("[parts]\nhead = \"heron\"", "doesn't go on head. These do: watchman"),
            ("[parts]\nhead = \"hat\"", "there is no hat"),
            ("[parts]\nhead = 3", "in quotes"),
            ("[paint]\nhair = \"#ffffff\"", "nothing called hair"),
            ("[paint]\narmor = \"reddish\"", "a color such as"),
            ("[paint]\nwear = 7", "from 0 to 1"),
            ("speed = 9", "speed is not something"),
            ("[parts", "TOML"),
        ] {
            let why = Design::read(text).unwrap_err();
            assert!(why.contains(says), "{text:?} says {why:?}");
        }
        assert!(Design::find("no such file").unwrap_err().contains("There are: standard, "));
    }
}
