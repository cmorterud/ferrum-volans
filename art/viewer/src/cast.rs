//! The signature mechs, one at a time and from several sides: `shot ammonite`, and then with `-behind`,
//! `-left`, `-above`, `-carried` (at rest) or `-half` (half wound, from behind) after the name.

use bevy::prelude::*;
use mech_art::{
    extras::Extras,
    kit::{Kit, ZONES},
    marks::Marks,
    mech::Mech,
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
    (at + from, at + to, 46.0)
}
