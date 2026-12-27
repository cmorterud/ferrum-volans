//! The field of wrecks: salvage crews are at work on what is left out there, tugs haul pieces of it home, and further off
//! another fight has just begun.

use super::{Scene, When};
use bevy::prelude::*;
use mech_art::background::{Burns, Group, Lights, Path, Traffic, War, models};

pub fn scenes() -> Vec<Scene> {
    let line = |model: fn() -> models::Shape, through: Vec<Vec3>, speed: f32, gap: f32, size: f32| Traffic {
        model,
        path: Path::new(through),
        speed,
        gap,
        spread: Vec3::new(60.0, 60.0, gap * 0.25),
        size: [size, size * 1.3],
        ..default()
    };
    let crews = vec![
        line(
            models::tug,
            vec![
                Vec3::new(-3_800.0, 900.0, -2_600.0),
                Vec3::new(-300.0, 760.0, -1_700.0),
                Vec3::new(1_600.0, 900.0, -1_500.0),
                Vec3::new(4_200.0, 1_700.0, -2_800.0),
            ],
            70.0,
            800.0,
            3.0,
        ),
        line(
            models::shuttle,
            vec![
                Vec3::new(4_600.0, 1_300.0, 2_200.0),
                Vec3::new(1_600.0, 700.0, 600.0),
                Vec3::new(1_400.0, 640.0, -1_300.0),
                Vec3::new(2_600.0, 1_600.0, -5_200.0),
            ],
            120.0,
            900.0,
            2.6,
        ),
        line(
            models::freighter,
            vec![
                Vec3::new(-6_500.0, 1_800.0, -4_200.0),
                Vec3::new(0.0, 1_350.0, -3_600.0),
                Vec3::new(6_500.0, 2_100.0, -4_600.0),
            ],
            45.0,
            3_800.0,
            1.8,
        ),
    ];
    // The lamps and torches of those who cut the wrecks up.
    let work = |min: Vec3, max: Vec3, seed: u32| {
        [
            Lights { at: Lights::strewn(min, max, 50, seed), color: Vec3::new(1.9, 1.6, 1.1), wide: 7.0, ..default() },
            Lights {
                at: Lights::strewn(min, max, 12, seed + 1),
                color: Vec3::new(1.3, 1.7, 2.6),
                wide: 16.0,
                burns: Burns::Flickers,
                ..default()
            },
        ]
    };
    let lights = [
        work(Vec3::new(-2_600.0, -300.0, -1_900.0), Vec3::new(-1_150.0, 700.0, 300.0), 7),
        work(Vec3::new(1_150.0, -300.0, -1_500.0), Vec3::new(2_600.0, 700.0, 900.0), 17),
    ]
    .concat();
    let far = |x: f32, y: f32| (Vec3::new(x, y, -7_500.0), Vec3::new(700.0, 350.0, 600.0));
    let war = War {
        sides: [far(-2_900.0, 1_700.0), far(1_900.0, 1_500.0)],
        bursts: 40,
        speed: 1_700.0,
        wide: 18.0,
        beams: 4,
        blasts: 12,
        blast: 280.0,
        ..default()
    };
    vec![
        Scene::new(When::Always, Group { traffic: crews, lights, ..default() }),
        Scene::new(When::Always, Group { wars: vec![war], ..default() }),
    ]
}
