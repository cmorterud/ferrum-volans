//! The signature mechs, one at a time and from several sides: `shot ammonite` or `shot hermit`, and then with `-behind`,
//! `-left`, `-above`, `-carried` (at rest) or `-half` (half wound, from behind) after the name.
//! `-blade`, `-lunge` and `-cut` show it with its firebrand.

use bevy::prelude::*;
use mech_art::{
    blade::Swing,
    extras::Extras,
    kit::{Kit, ZONES, Zone},
    marks::Marks,
    mech::{Drive, Mech},
    surfaces::{LIONFISH, Livery},
};

use crate::paints::Look;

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
        _ => None,
    }
}

/// Aims, wound up and with its jaws open, unless the name says otherwise.
pub fn pose(name: &str, m: &mut Mech) {
    let drive = &mut m.drive;
    (drive.aim, drive.open, drive.wound) = match name.split_once('-') {
        Some((_, "carried")) => (0.0, 0.0, 0.0),
        Some((_, "half")) => (1.0, 0.12, 0.5),
        _ => (1.0, 1.0, 1.0),
    };
    m.drive.great = Some(Vec3::NEG_Z);
    let swing = match name.split_once('-') {
        Some((_, "blade")) => Some(Swing::Low),
        Some((_, "lunge")) => Some(Swing::Lunge),
        Some((_, "cut")) => Some(Swing::Through(0.55)),
        _ => None,
    };
    if let Some(swing) = swing {
        m.drive = Drive { bare: 1.0, heat: 0.7, swing, aim: 0.0, open: 0.0, wound: 0.0, ..m.drive };
    }
    (0..240).for_each(|_| m.step(mech_art::moves::STEP));
}

pub fn view(name: &str, at: Vec3) -> (Vec3, Vec3, f32) {
    let (from, to) = match name.split_once('-').map_or("", |(_, side)| side) {
        "behind" | "half" => (Vec3::new(9.0, 14.0, 31.0), Vec3::new(0.5, 10.5, 0.0)),
        "left" => (Vec3::new(-31.0, 13.0, -14.0), Vec3::new(0.0, 10.5, -3.0)),
        "above" => (Vec3::new(10.0, 36.0, -12.0), Vec3::new(0.5, 11.0, -2.0)),
        "carried" => (Vec3::new(-13.0, 7.0, -34.0), Vec3::new(0.5, 10.8, 0.0)),
        _ => (Vec3::new(22.0, 10.0, -33.0), Vec3::new(0.5, 11.0, -3.0)),
    };
    // Its legs reach further than those of others.
    let lens = if name.starts_with("hermit") { 54.0 } else { 46.0 };
    (at + from, at + to, lens)
}
