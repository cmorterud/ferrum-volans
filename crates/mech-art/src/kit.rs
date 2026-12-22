//! Which make of part a mech has in each place, as far as its looks go, by the ids the simulation
//! gives its parts and weapons.
//!
//! mech.glb has the default mech. parts.glb has the pieces of the others, called `millstone/gun_L`:
//! the item, and the name the piece has on a mech. Such a piece takes the place of the default one
//! of that name, or is added if there is none. What has no pieces of its own yet is shown as the
//! default part made larger or smaller, so that a heavy mech at least looks heavy.

use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kit {
    pub head: &'static str,
    pub torso: &'static str,
    pub arms: &'static str,
    pub legs: &'static str,
    pub engines: &'static str,
    pub right_hand: &'static str,
    pub shoulders: &'static str,
    pub left_hand: &'static str,
}

/// What the models in mech.glb were made as.
impl Default for Kit {
    fn default() -> Self {
        Self {
            head: "watchman",
            torso: "cuirass",
            arms: "journeyman",
            legs: "strider",
            engines: "tradewind",
            right_hand: "sunspear",
            shoulders: "hailstorm",
            left_hand: "breakwater",
        }
    }
}

/// How a stand-in differs from the default part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Build {
    /// Everything that hangs from it grows with it.
    pub size: f32,
    /// Only the piece itself does, so that the joints stay where they are.
    pub bulk: Vec3,
}

const AS_IT_IS: Build = Build { size: 1.0, bulk: Vec3::ONE };

/// One piece of a mech, and the model it takes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Wanted {
    /// Its model is in parts.glb.
    pub own: bool,
    pub model: String,
    /// What it is called on the mech.
    pub name: String,
    pub build: Build,
}

/// What the hands of the default mech hold. A weapon without a model of its own looks like the
/// second one, which has barrels, in either hand.
const HELD: [&str; 3] = ["lance", "rotary", "barrels"];

impl Kit {
    fn hand(&self, left: bool) -> &'static str {
        if left { self.left_hand } else { self.right_hand }
    }

    /// The item that a piece of the default mech belongs to.
    fn item(&self, name: &str) -> &'static str {
        let (base, left) = split(name);
        match base {
            "head" => self.head,
            "torso" => self.torso,
            "shoulder" | "upper_arm" | "forearm" | "hand" => self.arms,
            "rack" => self.shoulders,
            _ if HELD.contains(&base) => self.hand(left),
            _ if ["engine", "fan", "petal", "vane"].iter().any(|part| base.starts_with(part)) => self.engines,
            _ => self.legs,
        }
    }

    /// Every piece of a mech made of this, from the names of the default mech's and of the others'.
    pub(crate) fn pieces<'a>(
        &self,
        default: impl Iterator<Item = &'a str>,
        own: impl Iterator<Item = &'a str> + Clone,
    ) -> Vec<Wanted> {
        let body = [self.head, self.torso, self.arms, self.legs, self.engines, self.shoulders];
        let fitted = own.filter_map(|model| model.split_once('/').map(|(item, name)| (model, item, name)));
        let fitted = fitted.filter(|(_, item, name)| body.contains(item) || *item == self.hand(split(name).1));
        let mut all: Vec<Wanted> = fitted
            .clone()
            .map(|(model, _, name)| Wanted { own: true, model: model.into(), name: name.into(), build: AS_IT_IS })
            .collect();
        for name in default {
            let ((base, left), item) = (split(name), self.item(name));
            let held = HELD.contains(&base);
            // A weapon has pieces of its own number and kind, and a body part only takes the place of others.
            if fitted.clone().any(|(_, its, new)| its == item && (new == name || held && split(new).1 == left)) {
                continue;
            }
            // Each is in the file for one hand only.
            if !held {
                all.push(Wanted { own: false, model: name.into(), name: name.into(), build: self.build(name) });
            } else if base != "barrels" {
                let side = if left { "L" } else { "R" };
                for part in ["rotary", "barrels"] {
                    let name = format!("{part}_{side}");
                    all.push(Wanted { own: false, model: format!("{part}_L"), build: self.build(&name), name });
                }
            }
        }
        all
    }

    fn build(&self, name: &str) -> Build {
        let (base, _) = split(name);
        let size = |size| Build { size, ..AS_IT_IS };
        let bulk = |x, y, z| Build { bulk: Vec3::new(x, y, z), ..AS_IT_IS };
        match (base, self.item(name)) {
            ("head", "lookout") => size(1.22),
            ("torso", "crucible") => bulk(0.94, 1.0, 1.12),
            ("shoulder", "stonemason") => bulk(1.12, 1.12, 1.15),
            (_, "stonemason") => bulk(1.35, 1.0, 1.35),
            ("skirt_front" | "skirt_side" | "skirt_rear", "buttress") => bulk(1.2, 1.15, 1.2),
            ("skirt_front" | "skirt_side" | "skirt_rear", "heron") => bulk(0.85, 0.75, 0.85),
            ("rotary", "landslide") => size(1.35),
            _ => AS_IT_IS,
        }
    }
}

/// `thigh_R` as `thigh` and whether it is on the left.
fn split(name: &str) -> (&str, bool) {
    match name.strip_suffix("_L") {
        Some(base) => (base, true),
        None => (name.strip_suffix("_R").unwrap_or(name), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MECH: [&str; 9] = ["torso", "thigh_R", "engine_L", "hand_R", "lance_R", "hand_L", "rotary_L", "barrels_L", "rack_R"];
    const PARTS: [&str; 9] = [
        "hand_R",
        "millstone/gun_R",
        "millstone/barrels_R",
        "millstone/gun_L",
        "millstone/barrels_L",
        "sunspear/gun_R",
        "sunspear/gun_L",
        "monsoon/rack_R",
        "buttress/spur_R",
    ];

    fn made(kit: &Kit) -> Vec<Wanted> {
        let mut all = kit.pieces(MECH.into_iter(), PARTS.into_iter());
        all.sort_by(|a, b| a.name.cmp(&b.name));
        all
    }

    fn names(all: &[Wanted]) -> Vec<&str> {
        all.iter().map(|piece| piece.name.as_str()).collect()
    }

    #[test]
    fn the_default_mech_is_the_one_in_the_file() {
        let all = made(&Kit::default());
        assert_eq!(names(&all), ["barrels_L", "engine_L", "gun_R", "hand_L", "hand_R", "rack_R", "rotary_L", "thigh_R", "torso"]);
        assert!(all.iter().all(|piece| piece.build == AS_IT_IS && piece.own == (piece.name == "gun_R")));
    }

    #[test]
    fn either_hand_can_hold_any_weapon() {
        let all = made(&Kit { right_hand: "landslide", left_hand: "millstone", ..default() });
        assert_eq!(
            names(&all),
            ["barrels_L", "barrels_R", "engine_L", "gun_L", "hand_L", "hand_R", "rack_R", "rotary_R", "thigh_R", "torso"]
        );
        let own: Vec<_> = all.iter().filter(|piece| piece.own).map(|piece| &piece.model).collect();
        assert_eq!(own, ["millstone/barrels_L", "millstone/gun_L"]);
        let rotary = all.iter().find(|piece| piece.name == "rotary_R").unwrap();
        assert_eq!((rotary.model.as_str(), rotary.build.size), ("rotary_L", 1.35));
    }

    #[test]
    fn a_part_takes_the_place_of_the_default_one_or_is_added() {
        let all = made(&Kit { shoulders: "monsoon", legs: "buttress", ..default() });
        let find = |name: &str| all.iter().filter(|piece| piece.name == name).collect::<Vec<_>>();
        assert_eq!((find("rack_R").len(), find("rack_R")[0].own), (1, true));
        assert_eq!((find("spur_R").len(), find("spur_R")[0].own), (1, true));
        // The parts in this test have no model of the leg itself.
        assert_eq!((find("thigh_R").len(), find("thigh_R")[0].own), (1, false));
    }
}
