//! What goes on around the falling ship. A fleet flies beside it and shoots at it all the way down, until the air gets
//! too thick for that and it falls behind. Once the ship breaks up, those on board get out, and pieces of it burn
//! up on either side.

use crate::background::{Drive, Scene, When};
use crate::cinema::smooth;
use crate::descent::BREAKS_UP;
use crate::sim::Sim;
use bevy::prelude::*;
use mech_art::background::{Group, Path, Traffic, Up, War, models};
use mech_art::places::gravamen::LEVEL;

/// How high the falling ship is, in kilometres, when the fleet begins to fall behind, and over how many it does.
const LETS_GO: (f32, f32) = (372.0, 130.0);
/// How far behind it is in the end. It has to stay in view from ahead of the bow.
const BEHIND: Vec3 = Vec3::new(0.0, 1_500.0, 5_200.0);

pub(super) fn scenes() -> Vec<Scene> {
    let (left, right) = (Vec3::new(-2_300.0, LEVEL + 700.0, 1_500.0), Vec3::new(2_100.0, LEVEL + 950.0, 2_100.0));
    let fleet = Group {
        traffic: vec![
            beside(models::battleship, left, 1.5),
            beside(models::cruiser, right, 1.8),
            beside(models::cruiser, Vec3::new(-1_900.0, LEVEL - 420.0, 3_900.0), 1.3),
            beside(models::battleship, Vec3::new(3_700.0, LEVEL + 100.0, -900.0), 1.3),
            beside(models::frigate, Vec3::new(3_000.0, LEVEL - 260.0, 2_800.0), 1.5),
            beside(models::frigate, Vec3::new(-3_400.0, LEVEL + 250.0, 2_600.0), 1.5),
            // These go in with whoever attacks the engines, well off to their sides.
            beside(models::frigate, Vec3::new(1_550.0, LEVEL + 560.0, 5_300.0), 1.2),
            beside(models::frigate, Vec3::new(-1_600.0, LEVEL + 880.0, 5_900.0), 1.2),
            // Small ones that fly at the ship and away again, on either side.
            attack(-1.0),
            attack(1.0),
        ],
        wars: vec![broadside(left, -1.0), broadside(right, 1.0)],
        ..default()
    };
    let escape = Group { traffic: vec![leaves(-1.0, 1_300.0), leaves(1.0, 300.0), leaves(1.0, -2_600.0), wreck()], ..default() };
    let burning = Group { traffic: vec![burns_up(-1.0), burns_up(1.0)], ..default() };
    vec![
        Scene::new(When::Always, fleet).driven(falls_behind),
        Scene::new(When::From(BREAKS_UP), escape).driven(falls_behind),
        Scene::new(When::From(BREAKS_UP + 1), burning).driven(|_, _| default()),
    ]
}

/// The planet pulls the ship down out of the middle of its enemies, who can't follow it into the air.
fn falls_behind(sim: &Sim, part: f32) -> Drive {
    let Some(fall) = sim.world.mission.as_ref().and_then(|mission| mission.fall) else { return default() };
    // As `Fall::height` has it, only between two ticks as well.
    let left = (fall.left as f32 - part).max(0.0) / fall.total.max(1) as f32;
    let (from, to) = (fall.from.to_num::<f32>(), fall.to.to_num::<f32>());
    let gone = smooth((LETS_GO.0 - to - (from - to) * left * left) / LETS_GO.1);
    Drive { at: Transform::from_translation(BEHIND * gone), full: 1.0 - gone }
}

/// A warship that keeps up with the falling one. It drifts a little, or it would look painted there.
fn beside(model: fn() -> models::Shape, at: Vec3, size: f32) -> Traffic {
    let sway = [Vec3::Z * -110.0, Vec3::new(30.0, 22.0, 0.0), Vec3::Z * 110.0, Vec3::new(-30.0, -22.0, 0.0)];
    let path = Path { round: true, ..Path::new(sway.map(|off| at + off)) };
    Traffic { model, path: path.up(Up::Upright(Vec3::NEG_Z)), speed: 9.0, count: 1, size: [size; 2], ..default() }
}

/// Fighters that go round and round between the fleet and the ship's side, which is to the left (-1) or right (1).
fn attack(side: f32) -> Traffic {
    let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, LEVEL + y, z);
    let through = [at(1_050.0, 160.0, 2_300.0), at(900.0, 60.0, 0.0), at(1_300.0, 380.0, -2_600.0), at(2_300.0, 700.0, 300.0)];
    Traffic {
        model: models::fighter,
        path: Path { round: true, ..Path::new(through) },
        speed: 300.0,
        gap: 420.0,
        spread: Vec3::new(70.0, 60.0, 110.0),
        size: [1.8, 2.6],
        ..default()
    }
}

/// The fire between a warship and the middle of the falling ship, far ahead of its engines, where others fight.
fn broadside(from: Vec3, side: f32) -> War {
    let hull = Vec3::new(side * 420.0, LEVEL, -700.0);
    War {
        sides: [(from, Vec3::new(120.0, 60.0, 900.0)), (hull, Vec3::new(60.0, 190.0, 2_300.0))],
        bursts: 26,
        speed: 1_100.0,
        wide: 10.0,
        beams: 2,
        blasts: 9,
        blast: 130.0,
        ..default()
    }
}

/// Those who still get out of the ship, from here along its side.
fn leaves(side: f32, z: f32) -> Traffic {
    let at = |x: f32, y: f32, back: f32| Vec3::new(side * x, LEVEL + y, z + back);
    Traffic {
        model: if z > 1_000.0 { models::lifeboat } else { models::pod },
        path: Path::new([at(420.0, 60.0, 0.0), at(1_000.0, 260.0, 300.0), at(2_600.0, 1_100.0, 2_600.0)]),
        speed: 130.0,
        gap: 190.0,
        spread: Vec3::new(60.0, 90.0, 60.0),
        size: [1.6, 2.4],
        ..default()
    }
}

/// One of the fleet that came too close.
fn wreck() -> Traffic {
    let at = Vec3::new(-1_500.0, LEVEL + 480.0, -900.0);
    Traffic {
        model: models::wreck,
        path: Path::stand(at, Vec3::new(0.5, -0.4, -1.0)),
        speed: 0.0,
        count: 1,
        roll: 0.09,
        size: [1.8; 2],
        ..default()
    }
}

/// Pieces of the ship that burn up, each with its own trail. The light ones among them fall back.
fn burns_up(side: f32) -> Traffic {
    let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, LEVEL + y, z);
    Traffic {
        model: models::shell,
        path: Path::new([at(2_300.0, 700.0, 4_500.0), at(2_600.0, -100.0, -5_000.0), at(3_000.0, -1_500.0, -15_000.0)]),
        speed: 170.0,
        gap: 1_300.0,
        spread: Vec3::new(1_100.0, 900.0, 500.0),
        size: [1.4, 3.2],
        ..default()
    }
}
