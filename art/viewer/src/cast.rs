//! The signature mechs, one at a time and from several sides: `shot ammonite`, `shot hermit` or `shot thumbsplitter`, and then with
//! `-behind`, `-left`, `-above`, `-carried` (at rest) or `-half` (half wound, from behind) after the name. The last one has
//! `-drawn`, `-leap` and `-struck`, for its hammers.
//! `shot man_o_war` has `-storm`, `-storm-behind`, `-throw` and `-flying`.
//! `shot wrecklight` has `-bare`, without its cloak.
//! `shot volans` has its spines shut; `-open` has them open and lit, `-flying` as it goes, and `-behind` or `-left` may follow.
//! `shot penitent` has its sword drawn, `-sealed` on its back, and `-draws30` so many percent on the way. `-sweep`, `-cleave`,
//! `-hook` and `-slam` are its blows, with how far they are in percent up to 400, such as `-sweep320`.
//! `shot moving` has the five parts that move, all awake, `-rest` with all of them shut, `-launch` and `-dash` with what its spines
//! do then, and `-behind` or `-left` after any of those.
//! `shot verdict` aims with its collar down, `-carried` has its rifle beside it and `-steady` its collar up. `-walks` and `-flying` too.
//! `shot vigil` has its gate open, `-shut` closed, and `-fires` with the gun out through the seam.
//! `shot marshal` stands at rest, `-orders` has its standards up, and `-draws`, `-thrust`, `-couched` and `-charge` are its blows.
//! `shot cinder` has its tiles shut, `-lit` lifted, and `-draws`, `-stab`, `-spreads` and `-shear` are its blows.
//! `-blade`, `-lunge` and `-cut` show it with its firebrand, and `-burns40` so many percent on the way there, as what it holds
//! burns away. `-left` or `-behind` may follow.

use bevy::prelude::*;
use mech_art::{
    blade::{Slash, Swing},
    extras::{Cloak, Extras},
    greatsword::Bout,
    kit::{Kit, ZONES, Zone},
    marks::Marks,
    mech::{Drive, Mech},
    surfaces::{LIONFISH, Livery},
};

use crate::paints::Look;

/// One of the mechs that nobody puts together, in the paint of its design.
fn ready_made(livery: Livery, kit: Kit) -> Look {
    Look { paint: [livery; ZONES], kit, marks: Marks::default(), extras: Extras::default() }
}

pub fn look(name: &str) -> Option<Look> {
    match name.split('-').next()? {
        "ammonite" => {
            let livery = Livery {
                armor: Vec3::new(0.159, 0.130, 0.084),
                accent: Vec3::new(0.102, 0.018, 0.007),
                bone: Vec3::new(0.584, 0.503, 0.332),
                sensor: Vec3::new(6.5, 2.1, 0.15),
                wear: 0.6,
                ..LIONFISH
            };
            let kit = Kit {
                head: "anchorite",
                torso: "whorl",
                arms: "stevedore",
                legs: "pedestal",
                engines: "bellows",
                right_hand: "volute",
                left_hand: "volute",
                ..default()
            };
            Some(Look { paint: [livery; ZONES], kit, marks: Marks::default(), extras: Extras::default() })
        }
        "crosscurrent" => {
            let livery = Livery {
                armor: Vec3::new(0.0953, 0.0723, 0.133),
                accent: Vec3::new(0.0152, 0.0116, 0.0222),
                bone: Vec3::new(0.527, 0.485, 0.539),
                sensor: Vec3::new(3.6, 2.1, 6.5),
                wear: 0.5,
                ..LIONFISH
            };
            let kit = Kit {
                head: "crosscurrent_head",
                torso: "crosscurrent_torso",
                arms: "crosscurrent_arms",
                legs: "crosscurrent_legs",
                engines: "crosscurrent_engines",
                right_hand: "crosscurrent_gun",
                left_hand: "crosscurrent_gun",
                shoulders: "bare",
            };
            Some(Look { paint: [livery; ZONES], kit, marks: Marks::default(), extras: Extras::default() })
        }
        "carapace" => {
            let livery = Livery {
                armor: Vec3::new(0.0704, 0.1022, 0.1144),
                accent: Vec3::new(0.0242, 0.0369, 0.0452),
                bone: Vec3::new(0.275, 0.296, 0.262),
                sensor: Vec3::new(2.0, 4.2, 6.5),
                wear: 0.5,
                ..LIONFISH
            };
            let kit = Kit {
                head: "carapace_head",
                torso: "carapace_torso",
                arms: "carapace_arms",
                legs: "carapace_legs",
                engines: "carapace_engines",
                right_hand: "carapace_gun",
                left_hand: "carapace_gun",
                shoulders: "bare",
            };
            Some(Look { paint: [livery; ZONES], kit, marks: Marks::default(), extras: Extras::default() })
        }
        "hermit" => {
            let paint = |armor: [f32; 3], accent: [f32; 3], bone: [f32; 3]| Livery {
                armor: armor.into(),
                accent: accent.into(),
                bone: bone.into(),
                sensor: Vec3::new(2.0, 5.2, 6.5),
                wear: 0.7,
                ..LIONFISH
            };
            let crab = paint([0.195, 0.034, 0.009], [0.546, 0.323, 0.098], [0.361, 0.397, 0.347]);
            let ship = paint([0.105, 0.138, 0.156], [0.258, 0.028, 0.008], [0.27, 0.319, 0.328]);
            let mut paint = [crab; ZONES];
            for zone in [Zone::Head, Zone::Torso, Zone::RightHand, Zone::Shoulders] {
                paint[zone as usize] = ship;
            }
            let kit = Kit {
                head: "masthead",
                torso: "barbette",
                arms: "bosun",
                legs: "outrigger",
                engines: "stokehold",
                right_hand: "epitaph",
                left_hand: "epitaph",
                shoulders: "carillon",
            };
            Some(Look { paint, kit, marks: Marks::default(), extras: Extras::default() })
        }
        "thumbsplitter" => {
            let livery = Livery {
                armor: Vec3::new(0.0137, 0.0497, 0.0452),
                accent: Vec3::new(0.479, 0.0887, 0.0103),
                bone: Vec3::new(0.397, 0.418, 0.262),
                sensor: Vec3::new(6.5, 0.66, 0.15),
                wear: 0.75,
                ..LIONFISH
            };
            let kit = Kit {
                head: "gimlet",
                torso: "hogback",
                arms: "pugilist",
                legs: "hobnail",
                engines: "catapult",
                right_hand: "haymaker",
                left_hand: "haymaker",
                shoulders: "stampede",
            };
            Some(Look { paint: [livery; ZONES], kit, marks: Marks::default(), extras: Extras::default() })
        }
        "man_o_war" => {
            let livery = Livery {
                armor: Vec3::new(0.0232, 0.0296, 0.0931),
                accent: Vec3::new(0.2541, 0.0232, 0.1022),
                bone: Vec3::new(0.485, 0.509, 0.604),
                sensor: Vec3::new(3.0, 1.7, 6.5),
                wear: 0.35,
                ..LIONFISH
            };
            let kit = Kit {
                head: "ocelli",
                torso: "canopy",
                arms: "palps",
                legs: "pendant",
                engines: "siphon",
                right_hand: "medusa",
                left_hand: "medusa",
                shoulders: "brood",
            };
            Some(Look { paint: [livery; ZONES], kit, marks: Marks::default(), extras: Extras::default() })
        }
        "fiddler" => {
            let livery = Livery {
                armor: Vec3::new(0.0262, 0.0212, 0.0544),
                accent: Vec3::new(0.546, 0.0648, 0.0123),
                bone: Vec3::new(0.584, 0.497, 0.342),
                sensor: Vec3::new(6.5, 3.3, 0.9),
                wear: 0.45,
                ..LIONFISH
            };
            let kit = Kit {
                head: "lorgnette",
                torso: "doublet",
                arms: "braggart",
                legs: "fleche",
                engines: "coattails",
                right_hand: "estoc",
                left_hand: "estoc",
                shoulders: "quiver",
            };
            Some(Look { paint: [livery; ZONES], kit, marks: Marks::default(), extras: Extras::default() })
        }
        "wrecklight" => {
            let livery = Livery {
                armor: Vec3::new(0.0252, 0.0395, 0.0452),
                accent: Vec3::new(0.352, 0.181, 0.008),
                bone: Vec3::new(0.181, 0.205, 0.174),
                sensor: Vec3::new(4.4, 6.5, 3.4),
                wear: 0.75,
                ..LIONFISH
            };
            let kit = Kit {
                head: "souwester",
                torso: "keelson",
                arms: "longshore",
                legs: "wader",
                engines: "snuffer",
                right_hand: "gaffer",
                left_hand: "gaffer",
                shoulders: "falselight",
            };
            let cloak = if name.contains("-bare") { Cloak::Bare } else { Cloak::Full };
            let extras = Extras { cloak, cloth: Some([0x8a, 0x66, 0x18]), ..Extras::default() };
            Some(Look { paint: [livery; ZONES], kit, marks: Marks::default(), extras })
        }
        "volans" => {
            let livery = Livery {
                armor: Vec3::new(0.0168, 0.0203, 0.0252),
                accent: Vec3::new(0.105, 0.0232, 0.0116),
                bone: Vec3::new(0.624, 0.565, 0.445),
                sensor: Vec3::new(8.0, 3.6, 1.1),
                wear: 0.35,
                ..LIONFISH
            };
            let kit = Kit {
                head: "diadem",
                torso: "corselet",
                arms: "openhand",
                legs: "procession",
                engines: "regalia",
                right_hand: "entourage",
                left_hand: "entourage",
                shoulders: "vestment",
            };
            Some(Look { paint: [livery; ZONES], kit, marks: Marks::default(), extras: Extras::default() })
        }
        "seawall" => {
            let livery = Livery {
                armor: Vec3::new(0.0782, 0.1095, 0.0953),
                accent: Vec3::new(0.0252, 0.0307, 0.0343),
                bone: Vec3::new(0.5841, 0.5520, 0.4621),
                sensor: Vec3::new(1.6, 6.0, 4.4),
                wear: 0.4,
                ..LIONFISH
            };
            let kit = Kit {
                head: "seawall_head",
                torso: "seawall_torso",
                arms: "seawall_arms",
                legs: "seawall_legs",
                engines: "seawall_engines",
                right_hand: "seawall_gun",
                left_hand: "seawall_gun",
                shoulders: "bare",
            };
            Some(Look { paint: [livery; ZONES], kit, marks: Marks::default(), extras: Extras::default() })
        }
        "penitent" => {
            let livery = Livery {
                armor: Vec3::new(0.0252, 0.0152, 0.0116),
                accent: Vec3::new(0.0685, 0.0284, 0.016),
                bone: Vec3::new(0.323, 0.283, 0.209),
                sensor: Vec3::new(8.0, 1.56, 0.34),
                wear: 0.45,
                ..LIONFISH
            };
            let kit = Kit {
                head: "cowl",
                torso: "sackcloth",
                arms: "penance",
                legs: "pilgrim",
                engines: "censer",
                right_hand: "vow",
                left_hand: "vow",
                shoulders: "litany",
            };
            Some(Look { paint: [livery; ZONES], kit, marks: Marks::default(), extras: Extras::default() })
        }
        "verdict" => Some(ready_made(
            Livery {
                armor: Vec3::new(0.0052, 0.0056, 0.0068),
                accent: Vec3::new(0.04, 0.008, 0.008),
                bone: Vec3::new(0.32, 0.31, 0.28),
                sensor: Vec3::new(9.0, 0.9, 0.35),
                wear: 0.3,
                ..LIONFISH
            },
            Kit {
                head: "blackcap",
                torso: "tribunal",
                arms: "bailiff",
                legs: "gown",
                engines: "adjournment",
                right_hand: "foregone",
                left_hand: "foregone",
                shoulders: "mantle",
            },
        )),
        "vigil" => Some(ready_made(
            Livery {
                armor: Vec3::new(0.36, 0.375, 0.36),
                accent: Vec3::new(0.0085, 0.021, 0.066),
                bone: Vec3::new(0.36, 0.37, 0.34),
                sensor: Vec3::new(4.2, 6.4, 9.0),
                wear: 0.4,
                ..LIONFISH
            },
            Kit {
                head: "sallet",
                torso: "gatehouse",
                arms: "wardens",
                legs: "footings",
                engines: "curfew",
                right_hand: "lychgate",
                left_hand: "lychgate",
                shoulders: "vespers",
            },
        )),
        "marshal" => Some(ready_made(
            Livery {
                armor: Vec3::new(0.0052, 0.0194, 0.0137),
                accent: Vec3::new(0.253, 0.149, 0.0369),
                bone: Vec3::new(0.584, 0.527, 0.381),
                sensor: Vec3::new(8.0, 7.2, 5.0),
                wear: 0.25,
                ..LIONFISH
            },
            Kit {
                head: "armet",
                torso: "tabard",
                arms: "epaulets",
                legs: "parade",
                engines: "cortege",
                right_hand: "precedence",
                left_hand: "precedence",
                shoulders: "ensigns",
            },
        )),
        "cinder" => Some(ready_made(
            Livery {
                armor: Vec3::new(0.0165, 0.0165, 0.019),
                accent: Vec3::new(0.069, 0.023, 0.0116),
                bone: Vec3::new(0.156, 0.13, 0.107),
                sensor: Vec3::new(9.0, 2.5, 0.5),
                wear: 0.4,
                ..LIONFISH
            },
            Kit {
                head: "cresset",
                torso: "athanor",
                arms: "brands",
                legs: "ashwalk",
                engines: "flue",
                right_hand: "misericords",
                left_hand: "misericords",
                shoulders: "brazier",
            },
        )),
        "marlin" => Some(ready_made(
            Livery {
                armor: Vec3::new(0.018, 0.038, 0.088),
                accent: Vec3::new(0.0052, 0.0091, 0.0185),
                bone: Vec3::new(0.474, 0.485, 0.491),
                sensor: Vec3::new(6.0, 6.9, 8.5),
                wear: 0.35,
                ..LIONFISH
            },
            Kit {
                head: "marlin_head",
                torso: "marlin_torso",
                arms: "marlin_arms",
                legs: "marlin_legs",
                engines: "marlin_engines",
                right_hand: "marlin_gun",
                left_hand: "marlin_gun",
                shoulders: "bare",
            },
        )),
        "groundswell" => Some(ready_made(
            Livery {
                armor: Vec3::new(0.078, 0.047, 0.032),
                accent: Vec3::new(0.21, 0.058, 0.018),
                bone: Vec3::new(0.33, 0.27, 0.19),
                sensor: Vec3::new(8.5, 1.3, 0.1),
                wear: 0.6,
                ..LIONFISH
            },
            Kit {
                head: "groundswell_head",
                torso: "groundswell_torso",
                arms: "groundswell_arms",
                legs: "groundswell_legs",
                engines: "groundswell_engines",
                right_hand: "groundswell_gun",
                left_hand: "groundswell_gun",
                shoulders: "bare",
            },
        )),
        "cloudburst" => Some(ready_made(
            Livery {
                armor: Vec3::new(0.402, 0.337, 0.222),
                accent: Vec3::new(0.0648, 0.0497, 0.0382),
                bone: Vec3::new(0.604, 0.539, 0.423),
                sensor: Vec3::new(7.0, 3.0, 0.35),
                wear: 0.5,
                ..LIONFISH
            },
            Kit {
                head: "cloudburst_head",
                torso: "cloudburst_torso",
                arms: "cloudburst_arms",
                legs: "cloudburst_legs",
                engines: "cloudburst_engines",
                right_hand: "cloudburst_gun",
                left_hand: "cloudburst_gun",
                shoulders: "bare",
            },
        )),
        "skipjack" => Some(ready_made(
            Livery {
                armor: Vec3::new(0.133, 0.168, 0.205),
                accent: Vec3::new(0.266, 0.238, 0.037),
                bone: Vec3::new(0.624, 0.591, 0.497),
                sensor: Vec3::new(4.6, 6.4, 0.7),
                wear: 0.4,
                ..LIONFISH
            },
            Kit {
                head: "skipjack_head",
                torso: "skipjack_torso",
                arms: "skipjack_arms",
                legs: "skipjack_legs",
                engines: "skipjack_engines",
                right_hand: "skipjack_gun",
                left_hand: "skipjack_gun",
                shoulders: "bare",
            },
        )),
        "moving" => {
            let kit = Kit {
                head: "lookout",
                torso: "crucible",
                arms: "stonemason",
                legs: "buttress",
                engines: "thunderhead",
                ..default()
            };
            Some(Look { paint: [LIONFISH; ZONES], kit, marks: Marks::default(), extras: Extras::default() })
        }
        _ => None,
    }
}

/// Aims, wound up and with its jaws open, unless the name says otherwise.
pub fn pose(name: &str, m: &mut Mech) {
    let drive = &mut m.drive;
    (drive.aim, drive.open, drive.wound) = match name.split_once('-') {
        Some((_, "carried" | "grip-carried")) => (0.0, 0.0, 0.0),
        Some((_, "half")) => (1.0, 0.12, 0.5),
        _ => (1.0, 1.0, 1.0),
    };
    m.drive.great = Some(Vec3::NEG_Z);
    m.drive.loads = if name.ends_with("-carried") { [0.18; 2] } else { [1.0; 2] };
    (m.drive.drawn, m.drive.leap, m.drive.struck) = match name.split_once('-') {
        Some((_, "drawn")) => (1.0, 0.0, 0.0),
        Some((_, "leap")) => (1.0, 1.0, 0.0),
        Some((_, "struck")) => (0.0, 0.6, 1.0),
        _ => (0.0, 0.0, 0.0),
    };
    if name.starts_with("seawall") && !name.ends_with("-carried") {
        // Only the arm with the gun is up. The other one has the shield.
        let far = m.at + Vec3::new(0.0, 9.0, -200.0);
        (m.drive.aims.hands, m.drive.aims.raised) = ([Some(far); 2], [1.0, 0.0]);
        if name.ends_with("-walks") {
            m.drive = Drive { walk: 1.0, stride: 1.3, ..default() };
        }
        if name.ends_with("-charge") {
            m.drive = Drive { charge: 1.0, ..default() };
        }
        if name.ends_with("-guard") {
            m.drive.guard = 1.0;
        }
        if name.ends_with("-flying") {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 6.0, false, Vec3::NEG_Z * 200.0);
            m.drive = Drive { launch: 1.0, thrust: 1.3, heat: 0.7, ..default() };
        }
    }
    if name.starts_with("man_o_war") {
        m.drive.aim = if name.ends_with("-throw") { 1.0 } else { 0.0 };
        m.drive.storm = if name.contains("-storm") { 1.0 } else { 0.0 };
        if name.ends_with("-flying") {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 4.0, false, Vec3::NEG_Z * 80.0);
            (m.drive.boost, m.drive.thrust) = (1.0, 1.0);
        }
    }
    if name.starts_with("fiddler") {
        m.drive.aim = if name.ends_with("-spits") { 1.0 } else { 0.0 };
        m.drive.swing = match name.split_once('-') {
            Some((_, "raised")) => Swing::Draws(Slash::Down),
            Some((_, "strikes")) => Swing::Through(Slash::Down, 0.5),
            Some((_, "sweeps")) => Swing::Sweep(0.5),
            Some((_, "reared")) => Swing::Cleave(0.0),
            Some((_, "cleaves")) => Swing::Cleave(0.75),
            _ => Swing::Low,
        };
    }
    if name.ends_with("-leap") {
        (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 4.0, false, Vec3::NEG_Z * 200.0);
    }
    if name.starts_with("volans") {
        m.drive = Drive { heat: 0.25, sweep: 16.0, ..default() };
        if name.contains("-open") {
            (m.drive.fins, m.drive.primed) = (1.0, 1.0);
        } else if name.contains("-flying") {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 6.0, false, Vec3::NEG_Z * 200.0);
            m.drive = Drive { launch: 1.0, thrust: 1.3, heat: 0.7, fins: 0.4, sweep: 48.0, ..default() };
        }
    }
    if let Some(does) = name.strip_prefix("penitent") {
        let part = does.split('-').find_map(|word| word.trim_start_matches(char::is_alphabetic).parse::<f32>().ok());
        let part = part.unwrap_or(150.0) / 100.0;
        let is = |what: &str| does.contains(what);
        m.drive = Drive { heat: 0.25, glow: 0.35, ..default() };
        m.drive.bout = match () {
            _ if is("-sweep") => Bout::Sweep(part),
            _ if is("-cleave") => Bout::Cleave(part),
            _ if is("-hook") => Bout::Hook(part),
            _ if is("-slam") => Bout::Slam(part),
            _ => Bout::Rest,
        };
        m.drive.vow = if is("-draws") { 1.0 - part } else { f32::from(is("-sealed") || is("-hook") || is("-slam")) };
        if is("-walks") {
            (m.drive.walk, m.drive.stride) = (1.0, part);
        }
        if is("-flying") {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 6.0, false, Vec3::NEG_Z * 200.0);
            (m.drive.launch, m.drive.thrust, m.drive.heat) = (1.0, 1.3, 0.7);
        }
    }
    if name.starts_with("crosscurrent") {
        let is = |what: &str| name.contains(what);
        m.drive = Drive { cells: [1.0, 1.0], heat: 0.2, ..default() };
        if is("-joined") {
            (m.drive.joined, m.drive.aim) = (1.0, 1.0);
        }
        if is("-aims") {
            m.drive.aim = 1.0;
        }
        if is("-empty") {
            (m.drive.cells, m.drive.doors) = ([0.15, 0.05], 1.0);
        }
        if is("-flying") {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 6.0, false, Vec3::NEG_Z * 200.0);
            (m.drive.launch, m.drive.thrust, m.drive.heat) = (1.0, 1.3, 0.7);
        }
    }
    if let Some(does) = ["marlin", "groundswell", "verdict"].iter().find_map(|long| name.strip_prefix(long)) {
        let is = |what: &str| does.contains(what);
        let aims = f32::from(!is("-carried") && !is("-flying"));
        m.drive = Drive { heat: 0.25, aim: aims, great: Some(Vec3::NEG_Z), ..default() };
        if is("-steady") {
            (m.drive.steady, m.drive.open, m.drive.wound, m.drive.land) = (1.0, 1.0, 1.0, 0.4);
        }
        if is("-walks") {
            (m.drive.walk, m.drive.stride) = (1.0, 0.3);
        }
        if is("-flying") {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 6.0, false, Vec3::NEG_Z * 200.0);
            (m.drive.launch, m.drive.thrust, m.drive.heat) = (1.0, 1.3, 0.7);
        }
    }
    if let Some(does) = name.strip_prefix("vigil") {
        let is = |what: &str| does.contains(what);
        let shut = f32::from(is("-shut") || is("-fires"));
        m.drive = Drive { heat: 0.25, guard: shut, open: f32::from(is("-fires")), great: Some(Vec3::NEG_Z), ..default() };
        m.drive.aim = shut;
        if is("-walks") {
            (m.drive.walk, m.drive.stride) = (1.0, 0.3);
        }
        if is("-flying") {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 6.0, false, Vec3::NEG_Z * 200.0);
            (m.drive.launch, m.drive.thrust, m.drive.heat) = (1.0, 1.3, 0.7);
        }
    }
    if let Some(does) = name.strip_prefix("marshal") {
        let is = |what: &str| does.contains(what);
        let bout = match does {
            _ if is("-draws") => Bout::Thrust(1.6),
            _ if is("-thrust") => Bout::Thrust(3.2),
            _ if is("-couched") => Bout::Charge(2.5),
            _ if is("-charge") => Bout::Charge(3.3),
            _ => Bout::Rest,
        };
        let up = f32::from(is("-orders"));
        m.drive = Drive { heat: 0.25, standards: up, orders: up, bout, ..default() };
        m.drive.glow = if bout == Bout::Rest { 0.16 } else { 1.0 };
        if is("-walks") {
            (m.drive.walk, m.drive.stride) = (1.0, 0.3);
        }
        if is("-flying") {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 6.0, false, Vec3::NEG_Z * 200.0);
            (m.drive.launch, m.drive.thrust, m.drive.heat) = (1.0, 1.3, 0.7);
        }
    }
    if let Some(does) = name.strip_prefix("cinder") {
        let is = |what: &str| does.contains(what);
        let bout = match does {
            _ if is("-draws") => Bout::Stab(1.6),
            _ if is("-stab") => Bout::Stab(3.2),
            _ if is("-spreads") => Bout::Shear(1.6),
            _ if is("-shear") => Bout::Shear(3.45),
            _ => Bout::Rest,
        };
        let lit = if is("-lit") || bout != Bout::Rest { 1.0 } else { 0.0 };
        m.drive = Drive { heat: 0.25, scales: lit, glow: if bout == Bout::Rest { 0.16 } else { 1.0 }, bout, ..default() };
        if is("-walks") {
            (m.drive.walk, m.drive.stride) = (1.0, 0.3);
        }
        if is("-flying") {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 6.0, false, Vec3::NEG_Z * 200.0);
            (m.drive.launch, m.drive.thrust, m.drive.heat, m.drive.scales) = (1.0, 1.3, 0.7, 1.0);
        }
    }
    if name.starts_with("carapace") {
        m.drive = Drive { shell: 1.0, heat: 0.2, ..default() };
        if name.contains("-out") {
            let turned = Quat::from_rotation_y(std::f32::consts::PI);
            for (i, jet) in m.drive.drones.iter_mut().enumerate() {
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let (x, y) = [(4.4, 16.0), (8.0, 9.5), (4.4, 3.0)][i / 2];
                *jet = mech_art::mech::Jet::Away(
                    m.at + Vec3::new(x * side, y, -11.0 + 0.05 * x * x),
                    Quat::from_rotation_y(-0.07 * x * side) * turned,
                    1.0,
                );
            }
        }
        if name.contains("-flying") {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 6.0, false, Vec3::NEG_Z * 200.0);
            (m.drive.launch, m.drive.thrust, m.drive.heat) = (1.0, 1.3, 0.7);
        }
    }
    if let Some(does) = name.strip_prefix("cloudburst").or(name.strip_prefix("skipjack")) {
        let is = |what: &str| does.contains(what);
        m.drive = Drive { aim: 1.0, seared: 0.8, heat: 0.3, ..default() };
        if is("-carried") {
            m.drive = Drive::default();
        }
        if is("-spent") {
            m.drive.spent = 1.0;
        }
        if is("-kneels") {
            m.drive.land = 1.0;
        }
        if is("-charge") {
            m.drive.charge = 0.9;
        }
        if is("-skate") {
            (m.drive.skate, m.drive.thrust, m.going) = (1.0, 1.0, Vec3::NEG_Z * 70.0);
        }
        if is("-flying") {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 6.0, false, Vec3::NEG_Z * 200.0);
            m.drive = Drive { launch: 1.0, thrust: 1.3, heat: 0.7, petals: 1.0, ..default() };
        }
    }
    if name.contains("-guard") {
        (m.drive.aim, m.drive.guard) = (0.0, 1.0);
    }
    if name.starts_with("moving") {
        let (rests, launches, dashes) = (name.contains("-rest"), name.contains("-launch"), name.contains("-dash"));
        m.drive = if rests {
            Drive::default()
        } else if launches {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 6.0, false, Vec3::NEG_Z * 200.0);
            Drive { launch: 1.0, thrust: 1.3, heat: 0.9, fins: 1.0, sweep: 48.0, scales: 0.9, ..default() }
        } else if dashes {
            (m.at, m.grounded, m.going) = (m.at + Vec3::Y * 4.0, false, Vec3::X * 120.0);
            let flick = [-17.0, 17.0];
            Drive { hover: 1.0, thrust: 1.0, heat: 0.6, fins: 0.5, sweep: 20.0, flick, scales: 0.4, ..default() }
        } else {
            let sweep = 16.0;
            Drive { fins: 1.0, sweep, shield: 1.0, visor: 1.0, flaps: 1.0, scales: 1.0, heat: 0.9, ..default() }
        };
    }
    let swing = match name.split_once('-') {
        Some((_, "blade" | "blade-left" | "blade-behind")) => Some(Swing::Low),
        Some((_, "lunge")) => Some(Swing::Lunge(Slash::Down)),
        Some((_, "cut")) => Some(Swing::Through(Slash::Down, 0.55)),
        _ => None,
    };
    if let Some(swing) = swing {
        m.drive = Drive { bare: 1.0, heat: 0.7, swing, aim: 0.0, open: 0.0, wound: 0.0, ..m.drive };
    }
    let burns = name.split_once("-burns").map(|(_, far)| far.split('-').next().and_then(|far| far.parse::<f32>().ok()));
    if let Some(far) = burns {
        let bare = far.expect("how many percent") / 100.0;
        m.drive = Drive { bare, heat: 0.7 * bare, aim: 0.0, open: 0.0, wound: 0.0, ..m.drive };
    }
    (0..240).for_each(|_| m.step(mech_art::moves::STEP));
}

pub fn view(name: &str, at: Vec3) -> (Vec3, Vec3, f32) {
    let (from, to) = match name.split_once('-').map_or("", |(_, side)| side) {
        "behind" | "half" | "storm-behind" => (Vec3::new(9.0, 14.0, 31.0), Vec3::new(0.5, 10.5, 0.0)),
        "drawn" | "leap" | "struck" => (Vec3::new(30.0, 11.0, -22.0), Vec3::new(0.0, 10.0, -3.0)),
        "left" => (Vec3::new(-31.0, 13.0, -14.0), Vec3::new(0.0, 10.5, -3.0)),
        // The hand that holds the gun, up close, from both sides.
        "grip" => (Vec3::new(16.0, 9.0, -15.0), Vec3::new(4.6, 9.6, -5.0)),
        "grip-inside" => (Vec3::new(-7.0, 7.5, -15.0), Vec3::new(4.6, 9.6, -4.5)),
        "grip-carried" => (Vec3::new(16.0, 8.0, -14.0), Vec3::new(4.8, 8.5, -2.5)),
        "above" => (Vec3::new(10.0, 36.0, -12.0), Vec3::new(0.5, 11.0, -2.0)),
        side if side.ends_with("behind") => (Vec3::new(13.0, 13.0, 34.0), Vec3::new(0.5, 10.5, 0.0)),
        side if side.ends_with("left") => (Vec3::new(-36.0, 11.0, -3.0), Vec3::new(0.0, 10.0, 0.0)),
        "carried" | "front" => (Vec3::new(-13.0, 7.0, -34.0), Vec3::new(0.5, 10.8, 0.0)),
        _ => (Vec3::new(22.0, 10.0, -33.0), Vec3::new(0.5, 11.0, -3.0)),
    };
    // Its legs reach further than those of others.
    let lens = if name.starts_with("hermit") || name.starts_with("man_o_war") { 54.0 } else { 46.0 };
    (at + from, at + to, lens)
}
