//! The refinery over the clouds: tankers come up out of the haze, go slowly along its sides and leave full, and small craft
//! go to and fro between them and the works.

use super::{Scene, When};
use bevy::prelude::*;
use mech_art::background::{Group, Path, Traffic, models};

pub fn scenes() -> Vec<Scene> {
    let line = |model: fn() -> models::Shape, through: Vec<Vec3>, speed: f32, gap: f32, size: f32| Traffic {
        model,
        path: Path::new(through),
        speed,
        gap,
        spread: Vec3::new(30.0, 25.0, gap * 0.15),
        size: [size, size * 1.2],
        ..default()
    };
    let tankers = vec![
        line(
            models::tanker_ship,
            vec![
                Vec3::new(-8_500.0, 1_500.0, -6_500.0),
                Vec3::new(-3_200.0, 900.0, -3_400.0),
                Vec3::new(-1_250.0, 760.0, -1_500.0),
                Vec3::new(-1_300.0, 740.0, 600.0),
                Vec3::new(-2_800.0, 1_000.0, 2_900.0),
                Vec3::new(-8_000.0, 1_900.0, 6_000.0),
            ],
            38.0,
            1_900.0,
            1.25,
        ),
        line(
            models::tanker_ship,
            vec![
                Vec3::new(8_000.0, 1_700.0, 5_000.0),
                Vec3::new(2_600.0, 900.0, 2_200.0),
                Vec3::new(1_300.0, 780.0, 300.0),
                Vec3::new(1_350.0, 720.0, -1_700.0),
                Vec3::new(3_000.0, 1_000.0, -4_200.0),
                Vec3::new(6_500.0, 2_000.0, -9_000.0),
            ],
            38.0,
            1_900.0,
            1.25,
        ),
        // One line goes right across, behind the great stack.
        line(
            models::airship,
            vec![
                Vec3::new(6_500.0, 900.0, -4_000.0),
                Vec3::new(1_200.0, 640.0, -1_900.0),
                Vec3::new(-1_500.0, 660.0, -2_000.0),
                Vec3::new(-7_000.0, 1_100.0, -4_600.0),
            ],
            30.0,
            1_500.0,
            2.2,
        ),
    ];
    let small = vec![
        line(
            models::copter,
            vec![
                Vec3::new(-1_080.0, 560.0, -1_100.0),
                Vec3::new(-1_200.0, 900.0, -400.0),
                Vec3::new(-1_100.0, 700.0, 500.0),
                Vec3::new(-1_300.0, 480.0, 1_200.0),
            ],
            60.0,
            420.0,
            2.0,
        ),
        line(
            models::copter,
            vec![
                Vec3::new(1_300.0, 480.0, 1_100.0),
                Vec3::new(1_120.0, 800.0, 200.0),
                Vec3::new(1_180.0, 720.0, -900.0),
                Vec3::new(1_500.0, 500.0, -2_200.0),
            ],
            60.0,
            420.0,
            2.0,
        ),
    ];
    vec![
        Scene::new(When::Always, Group { traffic: tankers, ..default() }),
        Scene::new(When::Always, Group { traffic: small, ..default() }),
    ]
}
