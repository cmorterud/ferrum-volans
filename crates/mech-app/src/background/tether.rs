//! The tether: ships bring to the town what goes up, great lifts take it up the cable, and shuttles leave the works high
//! over the water.

use super::{Scene, When};
use bevy::prelude::*;
use mech_art::background::{Group, Path, Traffic, Up, models};

pub fn scenes() -> Vec<Scene> {
    // Larger than the cars that are part of the cable, and slower.
    let lifts = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z]
        .into_iter()
        .enumerate()
        .map(|(index, side)| {
            let (low, high) = (side * 34.0 + Vec3::Y * 640.0, side * 34.0 + Vec3::Y * 9_000.0);
            let through = if index % 2 == 0 { [low, high] } else { [high, low] };
            Traffic {
                model: models::lift,
                path: Path::new(through).up(Up::Upright(side)),
                speed: 85.0,
                gap: 1_150.0,
                spread: Vec3::new(0.0, 0.0, 300.0),
                size: [2.2, 2.2],
                ..default()
            }
        })
        .collect();
    let sails = |model: fn() -> models::Shape, through: Vec<Vec3>, speed: f32, gap: f32, size: f32| Traffic {
        model,
        path: Path::new(through),
        speed,
        gap,
        spread: Vec3::new(50.0, 0.0, gap * 0.2),
        size: [size, size * 1.3],
        ..default()
    };
    let ships = vec![
        // Between the town and the sun.
        sails(
            models::boat,
            vec![
                Vec3::new(-4_500.0, 0.0, -2_700.0),
                Vec3::new(-900.0, 0.0, -1_650.0),
                Vec3::new(1_500.0, 0.0, -1_500.0),
                Vec3::new(5_000.0, 0.0, -3_300.0),
            ],
            22.0,
            620.0,
            2.6,
        ),
        sails(
            models::boat,
            vec![
                Vec3::new(1_350.0, 0.0, 3_600.0),
                Vec3::new(1_450.0, 0.0, 300.0),
                Vec3::new(1_700.0, 0.0, -1_200.0),
                Vec3::new(4_200.0, 0.0, -4_300.0),
            ],
            26.0,
            700.0,
            2.2,
        ),
        sails(
            models::boat,
            vec![
                Vec3::new(-3_000.0, 0.0, 3_300.0),
                Vec3::new(-1_500.0, 0.0, 700.0),
                Vec3::new(-1_550.0, 0.0, -900.0),
                Vec3::new(-3_800.0, 0.0, -4_000.0),
            ],
            24.0,
            800.0,
            2.4,
        ),
        sails(
            models::warship,
            vec![Vec3::new(6_000.0, 0.0, -4_200.0), Vec3::new(0.0, 0.0, -3_300.0), Vec3::new(-6_500.0, 0.0, -5_200.0)],
            18.0,
            2_600.0,
            1.6,
        ),
    ];
    let air = vec![
        sails(
            models::shuttle,
            vec![
                Vec3::new(120.0, 760.0, -120.0),
                Vec3::new(900.0, 900.0, -1_200.0),
                Vec3::new(1_600.0, 1_700.0, -4_000.0),
                Vec3::new(1_200.0, 4_500.0, -9_000.0),
            ],
            170.0,
            1_500.0,
            2.4,
        ),
        sails(
            models::airship,
            vec![
                Vec3::new(-5_500.0, 1_300.0, -3_600.0),
                Vec3::new(-1_400.0, 820.0, -1_500.0),
                Vec3::new(1_500.0, 780.0, -1_300.0),
                Vec3::new(5_500.0, 1_200.0, -3_000.0),
            ],
            28.0,
            2_300.0,
            2.0,
        ),
    ];
    vec![
        Scene::new(When::Always, Group { traffic: lifts, ..default() }),
        Scene::new(When::Always, Group { traffic: ships, ..default() }),
        Scene::new(When::Always, Group { traffic: air, ..default() }),
    ]
}
