//! The city in the drum: trains go round it and down it on the land that rises at both sides and closes overhead, where
//! the street lights are on, and airships drift about its lamp.

use super::{Scene, When};
use bevy::prelude::*;
use mech_art::background::{Group, Lights, Path, Traffic, Up, models};

/// How high the axis is over the arena, which is how far the land is from it, too.
const AXIS: f32 = 3040.0;

/// A place on the land, or this high over it: so many degrees round from the arena, and how far down the drum.
fn on_land(degrees: f32, along: f32, high: f32) -> Vec3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Vec3::new(sin * (AXIS - high), AXIS - cos * (AXIS - high), along)
}

fn way(through: Vec<Vec3>, back: bool) -> Path {
    let through = if back { through.into_iter().rev().collect() } else { through };
    Path::new(through).up(Up::Line(Vec2::new(0.0, AXIS)))
}

/// All the way round the drum, but for the city in the middle of which the fight is.
fn round(along: f32, high: f32, back: bool) -> Path {
    way((0..=16).map(|step| on_land(26.0 + step as f32 * 19.25, along, high)).collect(), back)
}

/// Down the drum.
fn down(degrees: f32, high: f32, back: bool) -> Path {
    way((0..=4).map(|step| on_land(degrees, -6_500.0 + step as f32 * 2_700.0, high)).collect(), back)
}

fn train(path: Path, speed: f32) -> Traffic {
    Traffic { model: models::tram, path, speed, gap: 4_200.0, train: (9, 176.0), size: [7.0, 7.0], ..default() }
}

pub fn scenes() -> Vec<Scene> {
    // On the roads that art/blender/drum_textures.py painted: round the drum every 1375 m, and down it every 30 degrees.
    let trains = vec![
        train(round(-687.5, 40.0, false), 150.0),
        train(round(-2_062.5, 40.0, true), 170.0),
        train(round(2_062.5, 40.0, false), 160.0),
        train(down(45.0, 40.0, true), 140.0),
        train(down(-45.0, 40.0, false), 150.0),
        train(down(75.0, 40.0, false), 160.0),
        train(down(-75.0, 40.0, true), 145.0),
    ];
    let cars = |path: Path, speed: f32| Traffic {
        model: models::bus,
        path,
        speed,
        gap: 240.0,
        spread: Vec3::new(14.0, 0.0, 80.0),
        size: [4.0, 7.0],
        ..default()
    };
    let streets = vec![
        cars(down(105.0, 4.0, false), 60.0),
        cars(down(-105.0, 4.0, true), 55.0),
        cars(down(135.0, 4.0, false), 60.0),
        cars(down(-135.0, 4.0, true), 60.0),
    ];
    // They go round the lamp, which runs down the axis.
    let about = |far: f32, along: f32, start: f32, turn: f32| {
        let place = |step: i32| {
            let (sin, cos) = (start + turn * step as f32 * std::f32::consts::TAU / 8.0).sin_cos();
            Vec3::new(sin * far, AXIS - cos * far, along + cos * 500.0)
        };
        Path { round: true, ..Path::new((0..8).map(place).collect::<Vec<_>>()) }.up(Up::Line(Vec2::new(0.0, AXIS)))
    };
    let airships = vec![
        Traffic {
            model: models::airship,
            path: about(2_150.0, -2_100.0, 0.5, 1.0),
            speed: 32.0,
            count: 3,
            gap: 4_500.0,
            size: [3.6, 4.4],
            ..default()
        },
        Traffic {
            model: models::airship,
            path: about(1_900.0, 1_700.0, 2.0, -1.0),
            speed: 30.0,
            count: 2,
            gap: 6_000.0,
            size: [3.6, 4.4],
            ..default()
        },
        Traffic {
            model: models::copter,
            path: about(2_400.0, -1_300.0, 1.0, -1.0),
            speed: 85.0,
            count: 9,
            gap: 1_600.0,
            spread: Vec3::new(120.0, 90.0, 500.0),
            size: [2.5, 3.0],
            ..default()
        },
    ];
    // Rows of street lights where it is dark enough to need them: on the far side, over the lamp.
    let mut lamps = Vec::new();
    for street in 0..6 {
        let degrees = 105.0 + street as f32 * 30.0;
        lamps.extend((0..46).map(|step| on_land(degrees, -6_600.0 + step as f32 * 190.0, 20.0)));
    }
    for road in [-3_437.5, -2_062.5, -687.5, 687.5, 2_062.5] {
        lamps.extend((0..54).map(|step| on_land(100.0 + step as f32 * 3.0, road, 20.0)));
    }
    let lamps = Lights { at: lamps, color: Vec3::new(5.0, 3.8, 2.2), wide: 26.0, ..default() };
    vec![
        Scene::new(When::Always, Group { traffic: trains, ..default() }),
        Scene::new(When::Always, Group { traffic: streets, lights: vec![lamps], ..default() }),
        Scene::new(When::Always, Group { traffic: airships, ..default() }),
    ]
}
