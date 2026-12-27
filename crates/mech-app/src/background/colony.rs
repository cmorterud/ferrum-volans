//! The colony: ships come in from the dark and dock at the rim, a line of traders goes by in front of the Earth, and
//! trains run round the inside of the ring.

use super::{Scene, When};
use bevy::prelude::*;
use mech_art::background::{Group, Lights, Path, Traffic, Up, models};
use mech_art::colony::RADIUS;

/// A way round the inside of the ring, this far along its axis and this high over its ground. It leaves out the deck that
/// the fight is on.
fn round(along: f32, high: f32, back: bool) -> Path {
    let place = |step: i32| {
        let angle = (28.0 + step as f32 * 19.0).to_radians();
        let far = RADIUS - high;
        Vec3::new(angle.sin() * far, RADIUS - angle.cos() * far, along)
    };
    let mut through: Vec<Vec3> = (0..=16).map(place).collect();
    if back {
        through.reverse();
    }
    Path::new(through).up(Up::Line(Vec2::new(0.0, RADIUS)))
}

pub fn scenes() -> Vec<Scene> {
    // Far out, across the face of the Earth.
    let traders = vec![
        Traffic {
            model: models::freighter,
            path: Path::new([
                Vec3::new(-6_500.0, 2_600.0, -4_600.0),
                Vec3::new(-1_500.0, 1_350.0, -4_300.0),
                Vec3::new(2_600.0, 1_000.0, -4_700.0),
                Vec3::new(8_000.0, 1_500.0, -6_500.0),
            ]),
            speed: 75.0,
            gap: 3_300.0,
            spread: Vec3::new(120.0, 160.0, 500.0),
            size: [1.5, 2.0],
            ..default()
        },
        Traffic {
            model: models::tanker_ship,
            path: Path::new([
                Vec3::new(7_500.0, 2_400.0, -6_800.0),
                Vec3::new(1_000.0, 1_900.0, -6_000.0),
                Vec3::new(-7_000.0, 3_200.0, -5_200.0),
            ]),
            speed: 60.0,
            gap: 4_600.0,
            spread: Vec3::new(100.0, 150.0, 600.0),
            size: [1.8, 2.2],
            ..default()
        },
        // An escort goes along, much nearer.
        Traffic {
            model: models::frigate,
            path: Path::new([
                Vec3::new(-5_200.0, 1_900.0, -5_000.0),
                Vec3::new(-1_300.0, 900.0, -2_300.0),
                Vec3::new(1_900.0, 760.0, -2_000.0),
                Vec3::new(6_500.0, 1_800.0, -3_800.0),
            ]),
            speed: 95.0,
            gap: 5_000.0,
            size: [1.3, 1.3],
            ..default()
        },
    ];
    // In from the dark to the edge of the ring, and out again on the other side.
    let dock = |side: f32, back: bool| {
        let mut through = vec![
            Vec3::new(side * 500.0, 1_900.0, -7_500.0),
            Vec3::new(side * 900.0, 900.0, -3_600.0),
            Vec3::new(side * 1_900.0, 760.0, -1_700.0),
            Vec3::new(side * 2_250.0, 1_020.0, -1_050.0),
        ];
        if back {
            through.reverse();
        }
        Path::new(through)
    };
    let small = |model: fn() -> models::Shape, path: Path, speed: f32, gap: f32, size: f32| Traffic {
        model,
        path,
        speed,
        gap,
        spread: Vec3::new(60.0, 40.0, gap * 0.25),
        size: [size, size * 1.4],
        ..default()
    };
    let docks = vec![
        small(models::shuttle, dock(-1.0, false), 130.0, 800.0, 2.0),
        small(models::shuttle, dock(1.0, true), 130.0, 900.0, 2.0),
        small(models::tug, dock(1.0, false), 80.0, 1_500.0, 2.0),
    ];
    // Eight cars to a train.
    let train = |along: f32, back: bool| Traffic {
        model: models::tram,
        path: round(along, 14.0, back),
        speed: 110.0,
        gap: 2_300.0,
        train: (8, 75.0),
        size: [3.0, 3.0],
        ..default()
    };
    let mut ring = vec![train(-520.0, false), train(520.0, true)];
    ring.push(Traffic {
        model: models::truck,
        path: round(-760.0, 6.0, true),
        speed: 45.0,
        gap: 160.0,
        size: [3.0, 4.0],
        ..default()
    });
    // The edge of the ring has lights that run along it.
    let edge = |side: f32| {
        let place = |step: i32| {
            let angle = (26.0 + step as f32 * 4.0).to_radians();
            Vec3::new(angle.sin() * RADIUS, RADIUS - angle.cos() * RADIUS, side * 1_060.0)
        };
        Lights { at: (0..78).map(place).collect(), color: Vec3::new(2.4, 2.2, 1.8), wide: 11.0, ..default() }
    };
    vec![
        Scene::new(When::Always, Group { traffic: traders, ..default() }),
        Scene::new(When::Always, Group { traffic: docks, ..default() }),
        Scene::new(When::Always, Group { traffic: ring, lights: vec![edge(-1.0), edge(1.0)], ..default() }),
    ]
}
