//! Which make of part a mech has in each place, as far as its looks go, by the ids the simulation
//! gives its parts and weapons.
//!
//! mech.glb has the default mech. parts.glb has the pieces of the others, called `millstone/gun_L`:
//! the item, and the name the piece has on a mech. Such a piece takes the place of the default one
//! of that name, or is added if there is none. great.glb has the weapons that take both hands in the same way, and
//! trestle.glb the four legs. blade.glb has what comes out of every mech with its blade. The pieces of a signature mech
//! are in a file of their own, and so are those of the parts that move, in moving.glb: such a file is only loaded when somebody
//! wears something in it. What has no pieces of its own yet is
//! shown as the default part, and what its item says nothing of, such as the skirts over heavy legs, is made to fit.

use crate::blade::CALF;
use crate::lance::LANCE;
use crate::moving::{HUB, SPINE};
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

/// The parts of a mech that can be painted by themselves, in the order of the fields of a [`Kit`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Head,
    Torso,
    Arms,
    Legs,
    Engines,
    RightHand,
    Shoulders,
    LeftHand,
}

pub const ZONES: usize = 8;

/// Files of pieces that only a few mechs have. Each is loaded once somebody wears any of its items.
pub(crate) const APART: &[(&str, &[&str])] = &[
    ("ammonite", &["anchorite", "whorl", "stevedore", "pedestal", "bellows", "volute"]),
    ("hermit", &["masthead", "barbette", "bosun", "outrigger", "stokehold", "epitaph"]),
    ("thumbsplitter", &["gimlet", "hogback", "pugilist", "hobnail", "catapult", "haymaker"]),
    ("man_o_war", &["ocelli", "canopy", "palps", "pendant", "siphon", "medusa", "brood"]),
    ("fiddler", &["lorgnette", "doublet", "braggart", "fleche", "coattails", "quiver", "estoc"]),
    ("wrecklight", &["souwester", "keelson", "longshore", "wader", "snuffer", "falselight", "gaffer"]),
    ("volans", &["diadem", "corselet", "openhand", "procession", "regalia", "entourage", "vestment"]),
    ("penitent", &["cowl", "sackcloth", "penance", "pilgrim", "censer", "vow", "litany"]),
    ("verdict", &["blackcap", "tribunal", "bailiff", "gown", "adjournment", "foregone", "mantle"]),
    ("vigil", &["sallet", "gatehouse", "wardens", "footings", "curfew", "lychgate", "vespers"]),
    ("cinder", &["cresset", "athanor", "brands", "ashwalk", "flue", "misericords", "brazier"]),
    ("marshal", &["armet", "tabard", "epaulets", "parade", "cortege", "precedence", "ensigns"]),
    ("seawall", &["seawall_head", "seawall_torso", "seawall_arms", "seawall_legs", "seawall_engines", "seawall_gun"]),
    (
        "crosscurrent",
        &[
            "crosscurrent_head",
            "crosscurrent_torso",
            "crosscurrent_arms",
            "crosscurrent_legs",
            "crosscurrent_engines",
            "crosscurrent_gun",
        ],
    ),
    ("carapace", &["carapace_head", "carapace_torso", "carapace_arms", "carapace_legs", "carapace_engines", "carapace_gun"]),
    (
        "cloudburst",
        &["cloudburst_head", "cloudburst_torso", "cloudburst_arms", "cloudburst_legs", "cloudburst_engines", "cloudburst_gun"],
    ),
    ("skipjack", &["skipjack_head", "skipjack_torso", "skipjack_arms", "skipjack_legs", "skipjack_engines", "skipjack_gun"]),
    ("moving", &["lookout", "crucible", "stonemason", "buttress", "thunderhead"]),
    ("marlin", &["marlin_head", "marlin_torso", "marlin_arms", "marlin_legs", "marlin_engines", "marlin_gun"]),
    (
        "groundswell",
        &[
            "groundswell_head",
            "groundswell_torso",
            "groundswell_arms",
            "groundswell_legs",
            "groundswell_engines",
            "groundswell_gun",
        ],
    ),
];

/// How a stand-in differs from the default part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Build {
    /// How much thicker the piece itself is. The joints stay where they are.
    pub bulk: Vec3,
}

const AS_IT_IS: Build = Build { bulk: Vec3::ONE };

/// One piece of a mech, and the model it takes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Wanted {
    /// Its model is in parts.glb.
    pub own: bool,
    pub model: String,
    /// What it is called on the mech.
    pub name: String,
    pub build: Build,
    pub zone: Zone,
}

/// What the hands of the default mech hold. A weapon without a model of its own looks like the
/// second one, which has barrels, in either hand.
const HELD: [&str; 3] = ["lance", "rotary", "barrels"];
/// The main piece of a weapon that takes both hands.
pub(crate) const GREAT: &str = "great";
/// The same of one that no hand holds: a hoop round the shoulders that cables hang from.
pub(crate) const HOOP: &str = "hoop";
/// And of one that is a fan of spines on the back, and leaves both hands empty.
pub(crate) const YOKE: &str = "yoke";
/// What is on the shoulders of a mech that has nothing there: no racks either.
const BARE: &str = "bare";
/// What the blade that every mech has goes by in blade.glb.
const BLADE: &str = "blade";
/// What only a mech on four legs has. It has none of the default legs then, nor the skirts over them.
const FOURTH: &str = "thigh_rear_L";
const TWO_LEGS: [&str; 7] = ["thigh", "shin", "foot", "toe", "skirt_front", "skirt_side", "skirt_rear"];

impl Kit {
    fn hand(&self, left: bool) -> &'static str {
        if left { self.left_hand } else { self.right_hand }
    }

    /// Which of [`APART`] it takes.
    pub(crate) fn apart(&self) -> impl Iterator<Item = usize> {
        let worn = [self.head, self.torso, self.arms, self.legs, self.engines, self.right_hand, self.shoulders, self.left_hand];
        let any = move |(_, items): &(&str, &[&str])| worn.iter().any(|item| items.contains(item));
        APART.iter().enumerate().filter(move |(_, file)| any(file)).map(|(index, _)| index)
    }

    /// The names of all files that it is made from, the default mech's first.
    pub(crate) fn files(&self) -> impl Iterator<Item = &'static str> {
        ["mech", "parts", "great", "trestle", "blade"].into_iter().chain(self.apart().map(|index| APART[index].0))
    }

    /// Whether it holds one of the big guns of the ready-made mechs, which all are called that way.
    pub(crate) fn grips(&self) -> bool {
        self.right_hand.ends_with("_gun")
    }

    /// Whether every part of it has been modelled. The others show the default part where theirs is missing.
    pub fn is_modelled(&self) -> bool {
        let own = |item: &str| APART.iter().any(|(_, items)| items.contains(&item));
        [self.head, self.torso, self.arms, self.legs, self.engines, self.right_hand].into_iter().all(own)
    }

    /// What a piece of the default mech is a part of.
    fn zone(name: &str) -> Zone {
        let (base, left) = split(name);
        match base {
            "head" => Zone::Head,
            "torso" => Zone::Torso,
            "shoulder" | "upper_arm" | "forearm" | "hand" => Zone::Arms,
            "rack" => Zone::Shoulders,
            _ if HELD.contains(&base) => {
                if left {
                    Zone::LeftHand
                } else {
                    Zone::RightHand
                }
            }
            _ if ["engine", "fan", "petal", "vane"].iter().any(|part| base.starts_with(part)) => Zone::Engines,
            _ => Zone::Legs,
        }
    }

    /// And a piece that belongs to an item.
    fn zone_of(&self, item: &str, name: &str) -> Zone {
        let body = [
            (self.head, Zone::Head),
            (self.torso, Zone::Torso),
            (self.arms, Zone::Arms),
            (self.legs, Zone::Legs),
            (self.engines, Zone::Engines),
            (self.shoulders, Zone::Shoulders),
        ];
        let hand = if split(name).1 { Zone::LeftHand } else { Zone::RightHand };
        body.into_iter().find(|(its, _)| *its == item).map_or(hand, |(_, zone)| zone)
    }

    fn item_in(&self, zone: Zone) -> &'static str {
        match zone {
            Zone::Head => self.head,
            Zone::Torso => self.torso,
            Zone::Arms => self.arms,
            Zone::Legs => self.legs,
            Zone::Engines => self.engines,
            Zone::RightHand => self.right_hand,
            Zone::Shoulders => self.shoulders,
            Zone::LeftHand => self.left_hand,
        }
    }

    /// The item that a piece of the default mech belongs to.
    fn item(&self, name: &str) -> &'static str {
        self.item_in(Self::zone(name))
    }

    /// Every piece of a mech made of this, from the names of the default mech's and of the others'.
    pub(crate) fn pieces<'a>(
        &self,
        default: impl Iterator<Item = &'a str>,
        own: impl Iterator<Item = &'a str> + Clone,
    ) -> Vec<Wanted> {
        let body = [self.head, self.torso, self.arms, self.legs, self.engines, self.shoulders];
        let fitted = own.filter_map(|model| model.split_once('/').map(|(item, name)| (model, item, name)));
        let blade = fitted.clone().filter(|(_, item, _)| *item == BLADE);
        let fitted = fitted.filter(|(_, item, name)| body.contains(item) || *item == self.hand(split(name).1));
        // A lance is held by one hand, and the other one stays empty.
        let both = fitted.clone().any(|(_, _, name)| [GREAT, HOOP, YOKE].contains(&name) || split(name).0 == LANCE);
        // There is room for one fan of spines. One that is a weapon takes the place of what an engine has.
        let spines = |name: &str| [HUB, SPINE].iter().any(|part| name.starts_with(part));
        let armed = fitted.clone().any(|(_, item, name)| item != self.engines && spines(name));
        let fitted = fitted.filter(|(_, item, name)| !(armed && *item == self.engines && spines(name)));
        let mut all: Vec<Wanted> = fitted
            .clone()
            .map(|(model, item, name)| {
                // A weapon that takes both hands counts as the right one's.
                let zone = match self.zone_of(item, name) {
                    Zone::LeftHand if both => Zone::RightHand,
                    zone => zone,
                };
                Wanted { own: true, model: model.into(), name: name.into(), build: AS_IT_IS, zone }
            })
            .collect();
        let four = fitted.clone().any(|(_, _, name)| name == FOURTH);
        // An engine brings all that is on it.
        let engines = fitted.clone().any(|(_, item, name)| item == self.engines && name == "engine_R");
        // Every mech has one. What hangs from two legs has nowhere to go on four.
        all.extend(blade.filter(|(_, _, name)| !(four && name.starts_with(CALF))).map(|(model, _, name)| {
            let zone = match split(name).0 {
                CALF => Zone::Legs,
                "emitter" => Zone::RightHand,
                _ => Zone::Arms,
            };
            Wanted { own: true, model: model.into(), name: name.into(), build: AS_IT_IS, zone }
        }));
        for name in default {
            let ((base, left), item) = (split(name), self.item(name));
            let (held, zone) = (HELD.contains(&base), Self::zone(name));
            if held && both || four && TWO_LEGS.contains(&base) || engines && zone == Zone::Engines {
                continue;
            }
            if zone == Zone::Shoulders && self.shoulders == BARE {
                continue;
            }
            // A weapon has pieces of its own number and kind, and a body part only takes the place of others.
            if fitted.clone().any(|(_, its, new)| its == item && (new == name || held && split(new).1 == left)) {
                continue;
            }
            // Each is in the file for one hand only.
            if !held {
                all.push(Wanted { own: false, model: name.into(), name: name.into(), build: self.build(name), zone });
            } else if base != "barrels" {
                let side = if left { "L" } else { "R" };
                for part in ["rotary", "barrels"] {
                    let name = format!("{part}_{side}");
                    all.push(Wanted { own: false, model: format!("{part}_L"), build: self.build(&name), name, zone });
                }
            }
        }
        all
    }

    fn build(&self, name: &str) -> Build {
        let (base, _) = split(name);
        let bulk = |x, y, z| Build { bulk: Vec3::new(x, y, z) };
        match (base, self.item(name)) {
            ("hand", "stonemason") => bulk(1.25, 1.0, 1.25),
            ("skirt_front" | "skirt_side" | "skirt_rear", "buttress") => bulk(1.2, 1.15, 1.2),
            ("skirt_front" | "skirt_side" | "skirt_rear", "heron") => bulk(0.85, 0.75, 0.85),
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
    const PARTS: [&str; 14] = [
        "trestle/thigh_front_R",
        "trestle/thigh_rear_L",
        "trestle/skirt_side_R",
        "solstice/great",
        "solstice/jaw0",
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
        assert_eq!(rotary.model, "rotary_L");
    }

    #[test]
    fn a_weapon_for_both_hands_is_there_once_and_leaves_no_other() {
        let all = made(&Kit { right_hand: "solstice", left_hand: "solstice", ..default() });
        assert_eq!(names(&all), ["engine_L", "great", "hand_L", "hand_R", "jaw0", "rack_R", "thigh_R", "torso"]);
    }

    #[test]
    fn bare_shoulders_have_no_racks() {
        let all = made(&Kit { shoulders: BARE, ..default() });
        assert!(!names(&all).contains(&"rack_R") && names(&all).contains(&"torso"));
    }

    #[test]
    fn an_engine_leaves_nothing_of_the_default_one() {
        let parts = ["bellows/engine_R", "bellows/petal0_R", "pedestal/pelvis"];
        let names = |engines| -> Vec<String> {
            let plain = ["engine_R", "petal0_R", "petal1_R", "vane0_R"];
            let all = Kit { engines, ..default() }.pieces(plain.into_iter(), parts.into_iter());
            all.into_iter().map(|piece| piece.model).collect()
        };
        assert_eq!(names("bellows"), ["bellows/engine_R", "bellows/petal0_R"]);
        assert_eq!(names("tradewind").len(), 4);
    }

    #[test]
    fn a_fan_of_spines_that_is_a_weapon_leaves_no_other() {
        let parts = [
            "thunderhead/engine_R",
            "thunderhead/hub_R",
            "thunderhead/spine0_R",
            "entourage/yoke",
            "entourage/hub_R",
            "entourage/spine0_R",
        ];
        let models = |hand| -> Vec<String> {
            let kit = Kit { engines: "thunderhead", right_hand: hand, left_hand: hand, ..default() };
            kit.pieces(["hand_R"].into_iter(), parts.into_iter()).into_iter().map(|piece| piece.model).collect()
        };
        assert_eq!(
            models("entourage"),
            ["thunderhead/engine_R", "entourage/yoke", "entourage/hub_R", "entourage/spine0_R", "hand_R"]
        );
        assert_eq!(models("sunspear"), ["thunderhead/engine_R", "thunderhead/hub_R", "thunderhead/spine0_R", "hand_R"]);
    }

    #[test]
    fn a_file_is_only_wanted_for_what_is_in_it() {
        assert_eq!(Kit::default().apart().count(), 0);
        assert_eq!(Kit { legs: "pedestal", head: "anchorite", ..default() }.apart().collect::<Vec<_>>(), [0]);
    }

    #[test]
    fn every_piece_is_painted_with_its_part() {
        let all = made(&Kit { shoulders: "monsoon", legs: "buttress", left_hand: "millstone", ..default() });
        let zone = |name: &str| all.iter().find(|piece| piece.name == name).unwrap().zone;
        for (name, of) in [
            ("torso", Zone::Torso),
            ("hand_L", Zone::Arms),
            ("spur_R", Zone::Legs),
            ("engine_L", Zone::Engines),
            ("rack_R", Zone::Shoulders),
            ("gun_R", Zone::RightHand),
            ("barrels_L", Zone::LeftHand),
        ] {
            assert_eq!(zone(name), of, "{name}");
        }
    }

    #[test]
    fn four_legs_leave_nothing_of_the_two() {
        let mut all =
            Kit { legs: "trestle", ..default() }.pieces(MECH.into_iter().chain(["skirt_side_R", "toe_R"]), PARTS.into_iter());
        all.retain(|piece| split(&piece.name).1 || piece.name.contains("thigh") || piece.name.contains("skirt"));
        all.retain(|piece| TWO_LEGS.iter().any(|part| piece.name.starts_with(part)));
        let mut names: Vec<_> = all.iter().map(|piece| (piece.name.as_str(), piece.own)).collect();
        names.sort_unstable();
        assert_eq!(names, [("skirt_side_R", true), ("thigh_front_R", true), ("thigh_rear_L", true)]);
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
