//! Lays out the arena from the pieces in colony.glb.

use bevy::prelude::*;
use std::f32::consts::PI;

use crate::fx::Dice;

pub const RADIUS: f32 = 3000.0;
const DECK: f32 = 1080.0;
const TILE: f32 = 120.0;

/// The deck, the walls round it `half` from the middle, and the rim that closes overhead. y is up
/// and the open sides of the rim face -z and +z.
pub fn surroundings(half: f32) -> Vec<(&'static str, Transform)> {
    let mut out = Vec::new();
    let mut dice = Dice(5);
    let turn = |q: i32| Quat::from_rotation_y(q as f32 * PI / 2.0);
    let place = |name, x: f32, y: f32, z: f32, r: Quat| (name, Transform::from_xyz(x, y, z).with_rotation(r));

    for i in -9..=9 {
        for j in -9..=9 {
            let (x, z) = (i as f32 * TILE, j as f32 * TILE);
            // Two runways cross the deck; numbered pads sit beside them.
            let (kind, r) = if i == 0 {
                ("deck_b", turn(0))
            } else if j == 0 {
                ("deck_b", turn(1))
            } else if (i * 3 + j * 5) % 7 == 0 {
                ("deck_c", turn((dice.unit() * 4.0) as i32))
            } else {
                ("deck_a", turn((dice.unit() * 4.0) as i32))
            };
            out.push(place(kind, x, 0.0, z, r));
        }
        for s in [-1.0, 1.0] {
            out.push(place("wall", i as f32 * TILE, 0.0, s * (half + 6.0), if s < 0.0 { turn(0) } else { turn(2) }));
        }
    }
    // Lamps along the walls: the edge of play from anywhere on the deck.
    for i in -8..=8 {
        for s in [-1.0, 1.0] {
            out.push(place("mast", i as f32 * TILE, 0.0, s * (half + 16.0), turn(0)));
        }
    }

    // The rim climbs away from both ends of the deck and closes overhead.
    let hub = Vec3::Y * RADIUS;
    let first = (DECK / RADIUS).asin().to_degrees();
    let kinds = ["ring_a", "ring_b", "ring_c", "ring_a", "ring_c"];
    let mut a = first + 2.5;
    let mut k = 0;
    while a < 360.0 - first {
        let q = Quat::from_rotation_z(a.to_radians());
        out.push((kinds[k % 5], Transform::from_translation(hub + q * Vec3::NEG_Y * RADIUS).with_rotation(q)));
        a += 5.0;
        k += 1;
    }
    for (s, q) in [(1.0, -1), (-1.0, 1)] {
        out.push((
            "end_wall",
            Transform::from_xyz(s * (half + 18.0), 0.0, 0.0).with_rotation(Quat::from_rotation_y(q as f32 * -PI / 2.0)),
        ));
    }
    for d in [24.0_f32, 84.0, 144.0, 204.0, 264.0, 324.0] {
        let q = Quat::from_rotation_z(d.to_radians());
        out.push(("spoke", Transform::from_translation(hub + q * Vec3::NEG_Y * RADIUS).with_rotation(q)));
    }
    out.push(("hub", Transform::from_translation(hub)));
    out
}

/// Buildings and cargo for the viewer's scenes. The game's arena has its own, from the simulation.
pub fn landmarks() -> Vec<(&'static str, Transform)> {
    let mut out = Vec::new();
    let mut dice = Dice(7);
    let turn = |q: i32| Quat::from_rotation_y(q as f32 * PI / 2.0);
    let place = |name, x: f32, y: f32, z: f32, r: Quat| (name, Transform::from_xyz(x, y, z).with_rotation(r));
    // Landmarks first, then cover near the middle. The lanes between them stay wide open.
    for (name, x, z, q) in [
        ("tower_a", -360.0, -420.0, 0),
        ("tower_b", 350.0, -250.0, 1),
        ("tower_a", 400.0, 330.0, 2),
        ("tower_b", -390.0, 260.0, 3),
        ("tower_c", 175.0, -430.0, 0),
        ("tower_c", -150.0, 440.0, 1),
        ("tower_c", 540.0, 60.0, 2),
        ("tower_c", -540.0, -60.0, 0),
        ("tower_a", -760.0, -720.0, 1),
        ("tower_a", 790.0, -640.0, 0),
        ("tower_b", 720.0, 690.0, 2),
        ("tower_a", -700.0, 760.0, 3),
        ("tower_b", -860.0, 120.0, 1),
        ("tower_b", 880.0, 80.0, 3),
        ("tower_b", 420.0, -840.0, 0),
        ("tower_c", -330.0, 880.0, 0),
        ("hall", -620.0, -330.0, 0),
        ("hall", 640.0, 300.0, 1),
        ("hall", 560.0, -420.0, 2),
        ("hall", -560.0, 480.0, 3),
        ("hall", -170.0, -95.0, 0),
        ("hall", 180.0, 110.0, 2),
        ("hall", -230.0, 170.0, 1),
        ("hall", 260.0, -90.0, 3),
        ("hall", 120.0, 330.0, 0),
        ("hall", -110.0, -330.0, 2),
        ("tanks", -95.0, -190.0, 1),
        ("tanks", 100.0, 205.0, 1),
        ("tanks", 320.0, -400.0, 0),
        ("tanks", -330.0, 420.0, 0),
        ("gantry", 0.0, -210.0, 0),
        ("gantry", 0.0, 300.0, 0),
        ("dish", 235.0, -200.0, 0),
        ("dish", -260.0, 60.0, 1),
        ("dish", -470.0, -440.0, 2),
        ("dish", 480.0, 480.0, 3),
        ("radiators", 120.0, -110.0, 0),
        ("radiators", -120.0, 120.0, 0),
        ("radiators", 460.0, -120.0, 1),
        ("radiators", -450.0, 110.0, 1),
    ] {
        out.push(place(name, x, 0.0, z, turn(q)));
    }
    for i in -9..=9 {
        for s in [-1.0, 1.0] {
            if i != 0 {
                out.push(place("mast", s * 46.0, 0.0, i as f32 * 112.0, turn(0)));
            }
        }
    }
    // Cargo in loose yards: the first things a fight will break.
    for (cx, cz, n) in [
        (-70.0, -60.0, 7),
        (75.0, 60.0, 7),
        (70.0, -165.0, 6),
        (-80.0, 215.0, 8),
        (210.0, 20.0, 9),
        (-215.0, -10.0, 8),
        (330.0, 180.0, 8),
        (-320.0, -160.0, 8),
    ] {
        for k in 0..n {
            let (x, z) = (cx + (k % 3) as f32 * 16.5 + dice.spread(1.2), cz + (k / 3) as f32 * 9.0 + dice.spread(0.8));
            let r = Quat::from_rotation_y(dice.spread(0.07));
            out.push(place("container", x, 0.0, z, r));
            if dice.unit() < 0.35 {
                out.push(place("container", x, 6.3, z, r * Quat::from_rotation_y(0.05)));
            }
        }
    }
    out
}
