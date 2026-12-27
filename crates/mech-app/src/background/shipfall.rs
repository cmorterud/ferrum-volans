//! The ice moon: the battle that brought the warship down goes on high over it, and pieces of it burn up as they fall.

use super::{Scene, When};
use bevy::prelude::*;
use mech_art::background::{Group, Path, Traffic, War, models};

pub fn scenes() -> Vec<Scene> {
    let (ours, theirs) = (Vec3::new(-3_300.0, 1_900.0, -5_200.0), Vec3::new(1_300.0, 2_300.0, -6_000.0));
    // Each goes slowly on its way, and round again: too slow to see where it turns.
    let lies = |model: fn() -> models::Shape, at: Vec3, toward: Vec3, size: f32| Traffic {
        model,
        path: Path::new([at - toward * 1_500.0, at + toward * 1_500.0]),
        speed: 9.0,
        count: 1,
        gap: 1.0,
        spread: Vec3::new(0.0, 0.0, 700.0),
        size: [size; 2],
        ..default()
    };
    let right = Vec3::new(0.95, 0.02, -0.3).normalize();
    let fleets = vec![
        Traffic { count: 0, gap: 3_000.0, ..lies(models::battleship, ours, right, 1.5) },
        Traffic { count: 0, gap: 1_500.0, ..lies(models::cruiser, ours + Vec3::new(300.0, 700.0, 500.0), right, 1.4) },
        Traffic { count: 0, gap: 3_000.0, ..lies(models::battleship, theirs, -right, 1.4) },
        Traffic { count: 0, gap: 1_000.0, ..lies(models::frigate, theirs + Vec3::new(-200.0, -600.0, 700.0), -right, 1.8) },
    ];
    let war = War {
        sides: [(ours, Vec3::new(900.0, 500.0, 500.0)), (theirs, Vec3::new(900.0, 500.0, 500.0))],
        bursts: 60,
        speed: 1_700.0,
        wide: 17.0,
        beams: 5,
        blasts: 14,
        blast: 260.0,
        ..default()
    };
    // What they lose comes down far behind the ridges.
    let falls = [
        [Vec3::new(-900.0, 4_200.0, -6_500.0), Vec3::new(-2_700.0, 1_900.0, -6_200.0), Vec3::new(-4_700.0, -100.0, -6_000.0)],
        [Vec3::new(4_800.0, 4_800.0, -5_500.0), Vec3::new(3_700.0, 2_100.0, -5_200.0), Vec3::new(3_000.0, -100.0, -5_000.0)],
        [Vec3::new(4_600.0, 4_000.0, 3_000.0), Vec3::new(3_000.0, 1_800.0, 4_100.0), Vec3::new(1_700.0, -100.0, 5_200.0)],
    ];
    let falls = falls
        .map(|through| Traffic {
            model: models::falling,
            path: Path::new(through),
            speed: 260.0,
            gap: 2_600.0,
            spread: Vec3::new(500.0, 200.0, 900.0),
            size: [2.0, 4.0],
            ..default()
        })
        .to_vec();
    vec![
        Scene::new(When::Always, Group { traffic: fleets, wars: vec![war], ..default() }),
        Scene::new(When::Always, Group { traffic: falls, ..default() }),
    ]
}
