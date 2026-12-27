//! The speeding starship: the rest of its fleet flies along on either side, and one of them is in a fight.

use super::{Scene, When};
use bevy::prelude::*;
use mech_art::background::{Group, Path, Traffic, Up, War, models};

/// A ship that keeps up with this one. It drifts round where it belongs, or it would look painted there.
fn beside(model: fn() -> models::Shape, at: Vec3, size: f32) -> Traffic {
    let sway = [Vec3::new(0.0, 0.0, -90.0), Vec3::new(34.0, 14.0, 0.0), Vec3::new(0.0, 0.0, 90.0), Vec3::new(-34.0, -14.0, 0.0)];
    let path = Path { round: true, ..Path::new(sway.map(|off| at + off)) };
    Traffic { model, path: path.up(Up::Upright(Vec3::NEG_Z)), speed: 7.0, count: 1, size: [size; 2], ..default() }
}

pub fn scenes() -> Vec<Scene> {
    // To the left, unharmed. All of them high enough to be seen over the roofs.
    let left = vec![
        beside(models::battleship, Vec3::new(-2_200.0, 980.0, -1_900.0), 1.0),
        beside(models::cruiser, Vec3::new(-1_350.0, 640.0, -500.0), 1.0),
        beside(models::frigate, Vec3::new(-1_150.0, 560.0, -1_700.0), 1.0),
        beside(models::frigate, Vec3::new(-1_900.0, 620.0, -700.0), 1.0),
        beside(models::frigate, Vec3::new(-1_300.0, 860.0, 900.0), 1.0),
        beside(models::freighter, Vec3::new(-1_900.0, 760.0, 1_700.0), 1.4),
        beside(models::freighter, Vec3::new(-1_200.0, 1_000.0, 2_500.0), 1.4),
        beside(models::cruiser, Vec3::new(700.0, 900.0, 2_600.0), 1.0),
        beside(models::frigate, Vec3::new(1_500.0, 640.0, 1_300.0), 1.0),
    ];
    // One of them fights a ship that lies in wait further ahead, right across the bow.
    let (ours, theirs) = (Vec3::new(1_250.0, 660.0, -1_250.0), Vec3::new(-150.0, 1_120.0, -3_100.0));
    let right = vec![
        beside(models::cruiser, ours, 1.3),
        beside(models::battleship, theirs, 1.1),
        beside(models::frigate, Vec3::new(1_900.0, 1_000.0, -300.0), 1.2),
        // Small ones go round and round between them.
        Traffic {
            model: models::fighter,
            path: Path {
                round: true,
                ..Path::new([
                    Vec3::new(1_100.0, 900.0, -1_500.0),
                    Vec3::new(300.0, 1_250.0, -2_300.0),
                    Vec3::new(-500.0, 1_350.0, -3_000.0),
                    Vec3::new(300.0, 900.0, -3_400.0),
                    Vec3::new(1_300.0, 760.0, -2_500.0),
                ])
            },
            speed: 260.0,
            gap: 330.0,
            spread: Vec3::new(70.0, 50.0, 90.0),
            size: [1.6, 2.2],
            ..default()
        },
    ];
    let along = |at: Vec3, wide: f32| (at, Vec3::new(30.0, 25.0, wide));
    let fight = War {
        sides: [along(ours, 350.0), along(theirs, 600.0)],
        bursts: 40,
        speed: 1_000.0,
        wide: 10.0,
        beams: 3,
        blasts: 12,
        blast: 150.0,
        ..default()
    };
    vec![
        Scene::new(When::Always, Group { traffic: left, ..default() }),
        Scene::new(When::Always, Group { traffic: right, wars: vec![fight], ..default() }),
    ]
}
