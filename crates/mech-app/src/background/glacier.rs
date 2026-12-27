//! The glacier: guns fire over the mountains at each other, and a column of mechs marches past them, with trucks beside
//! it and aircraft over it.

use super::{Scene, When};
use bevy::prelude::*;
use mech_art::background::{Group, Path, Traffic, War, models};

pub fn scenes() -> Vec<Scene> {
    let past = |model: fn() -> models::Shape, through: Vec<Vec3>, speed: f32, gap: f32, spread: Vec3, size: f32| Traffic {
        model,
        path: Path::new(through),
        speed,
        gap,
        spread,
        size: [size, size * 1.15],
        ..default()
    };
    let march = |high: f32| {
        vec![
            Vec3::new(-4_200.0, high, -2_300.0),
            Vec3::new(-1_300.0, high, -1_750.0),
            Vec3::new(1_300.0, high, -1_700.0),
            Vec3::new(4_200.0, high, -2_400.0),
        ]
    };
    let column = vec![
        past(models::mech, march(0.0), 26.0, 190.0, Vec3::new(30.0, 0.0, 25.0), 6.0),
        past(models::truck, march(0.0), 38.0, 420.0, Vec3::new(130.0, 0.0, 90.0), 5.0),
    ];
    let over = vec![
        past(
            models::bomber,
            vec![
                Vec3::new(-6_500.0, 1_500.0, -4_500.0),
                Vec3::new(0.0, 1_150.0, -3_300.0),
                Vec3::new(6_500.0, 1_700.0, -3_900.0),
            ],
            190.0,
            1_100.0,
            Vec3::new(260.0, 90.0, 300.0),
            2.6,
        ),
        past(
            models::airship,
            vec![Vec3::new(5_000.0, 900.0, -2_600.0), Vec3::new(-200.0, 700.0, -2_000.0), Vec3::new(-5_200.0, 950.0, -3_000.0)],
            24.0,
            3_300.0,
            Vec3::new(60.0, 40.0, 500.0),
            2.2,
        ),
    ];
    // The ice hides the column from who stands on the ground. The guns behind it are seen from anywhere.
    let guns = |x: f32| (Vec3::new(x, 260.0, -3_600.0), Vec3::new(420.0, 90.0, 350.0));
    let war = War {
        sides: [guns(-2_300.0), guns(2_100.0)],
        bursts: 36,
        speed: 620.0,
        climb: 1_150.0,
        wide: 13.0,
        blasts: 12,
        blast: 170.0,
        glare: 1_100.0,
        smokes: 5,
        smoke: 1_300.0,
        ..default()
    };
    vec![
        Scene::new(When::Always, Group { wars: vec![war], ..default() }),
        Scene::new(When::Always, Group { traffic: column, ..default() }),
        Scene::new(When::Always, Group { traffic: over, ..default() }),
    ]
}
