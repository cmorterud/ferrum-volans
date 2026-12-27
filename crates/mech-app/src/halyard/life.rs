//! What goes on around the station while it is cut apart: shuttles that undock in a hurry, tugs that hold on to its arm,
//! lights that go out with every support of the neck, and lifeboats from then on.
//!
//! All of it goes along with the station or is left behind by the arm as that rolls over, so all of it is driven.

use super::NECK;
use crate::background::{Drive, Scene, When};
use crate::sim::Sim;
use bevy::prelude::*;
use mech_art::background::{Burns, Ends, Group, Lights, Path, Traffic, models};
use mech_art::places::halyard::Rending;
use mech_sim::{HALYARD_LEVEL, LEGS, RING, TICKS_PER_SECOND, World};
use std::f32::consts::TAU;

const LEVEL: f32 = HALYARD_LEVEL as f32;
const HUB: Vec3 = Vec3::new(0.0, LEVEL, RING as f32);
/// How far the ring is from the hub's axis.
const ROUND: f32 = 1_250.0;
/// Where the four tugs hang, and where on the arm their lines are made fast, seen from its axis. Each is mirrored.
const TUGS: [(Vec3, Vec3); 2] = [
    (Vec3::new(690.0, 250.0, -330.0), Vec3::new(222.0, 90.0, 520.0)),
    (Vec3::new(640.0, -330.0, -210.0), Vec3::new(222.0, -90.0, 640.0)),
];
const WARM: Vec3 = Vec3::new(1.7, 1.05, 0.5);
const COLD: Vec3 = Vec3::new(0.5, 1.2, 1.7);

pub fn scenes() -> Vec<Scene> {
    let held = |when, group| Scene::new(when, group).driven(with_the_station);
    let free = |when, group| Scene::new(when, group).driven(left_behind);
    let mut all = vec![
        held(When::Until(2), Group { traffic: leaving(), ..default() }),
        held(When::Until(2), Group { ends: Ends::Vanishes, traffic: tugs(), ..default() }),
        held(When::From(1), Group { traffic: from_the_ring(), ..default() }),
        held(When::From(2), Group { traffic: from_the_hub(), ..default() }),
        free(When::From(2), Group { traffic: torn_off(), ..default() }),
        free(When::Until(2), Group { lights: along_the_arm(), ..default() }),
    ];
    // A quarter of the ring goes dark with each support.
    let holds: [fn(&Sim) -> bool; 4] = [|sim| cut(sim) < 1, |sim| cut(sim) < 2, |sim| cut(sim) < 3, |sim| cut(sim) < 4];
    all.extend(holds.into_iter().enumerate().map(|(quarter, holds)| held(When::If(holds), round_the_ring(quarter))));
    all
}

/// How many of the neck's supports are cut.
fn cut(sim: &Sim) -> usize {
    sim.world.rend().map_or(0, |rend| (LEGS..LEGS + 4).filter(|line| rend.is_through(*line)).count())
}

/// How far the station is apart by now, as far as it moves what is around it.
fn rending(world: &World, part: f32) -> Rending {
    let Some((rend, parted)) = world.rend().and_then(|rend| Some((rend, rend.parted?))) else { return default() };
    let since = |tick: u32| ((world.tick - tick) as f32 + part) / TICKS_PER_SECOND as f32;
    let each = u32::from(rend.lasts(&world.tuning)) / mech_sim::PAIRS as u32;
    let gone = (0..rend.gone * 2).map(|half| Some(since(world.tick.min(parted + each * (half as u32 / 2 + 1)))));
    Rending { parted: Some(since(parted)), gone: gone.collect(), ..default() }
}

fn with_the_station(sim: &Sim, part: f32) -> Drive {
    Drive { at: rending(&sim.world, part).station(), ..default() }
}

fn left_behind(sim: &Sim, part: f32) -> Drive {
    let rending = rending(&sim.world, part);
    Drive { at: rending.left_behind(Transform::IDENTITY, rending.parted.unwrap_or_default()), ..default() }
}

/// Away from a dock in the side of the arm or the hub, and then far out and down.
fn away(from: Vec3, by: Vec3, far: Vec3) -> Path {
    Path::new([from, from + by * 0.25, from + by, from + by + far * 0.35, from + by + far])
}

fn leaving() -> Vec<Traffic> {
    let shuttle = |path: Path, gap: f32| Traffic {
        model: models::shuttle,
        path,
        speed: 135.0,
        gap,
        spread: Vec3::new(6.0, 6.0, 110.0),
        size: [0.9, 1.15],
        ..default()
    };
    let dock = |side: f32, z: f32| Vec3::new(side * 200.0, LEVEL, z);
    let mut all = vec![
        shuttle(away(dock(1.0, 2_350.0), Vec3::new(700.0, -90.0, -260.0), Vec3::new(4_600.0, -900.0, -2_600.0)), 560.0),
        shuttle(away(dock(-1.0, 3_310.0), Vec3::new(-760.0, -60.0, -340.0), Vec3::new(-5_000.0, -700.0, -2_400.0)), 640.0),
        shuttle(away(dock(-1.0, 910.0), Vec3::new(-700.0, -120.0, 200.0), Vec3::new(-4_400.0, -1_300.0, 900.0)), 600.0),
        shuttle(away(dock(1.0, 430.0), Vec3::new(760.0, -160.0, 380.0), Vec3::new(4_800.0, -1_000.0, 2_000.0)), 620.0),
        shuttle(away(HUB + Vec3::X * 330.0, Vec3::new(700.0, 60.0, 330.0), Vec3::new(5_200.0, 300.0, 1_100.0)), 520.0),
        shuttle(away(HUB + Vec3::NEG_X * 330.0, Vec3::new(-700.0, 160.0, 260.0), Vec3::new(-5_200.0, 500.0, 400.0)), 580.0),
    ];
    // These dive under the arm and go out along its belly, on the way that a blade takes.
    let under = |side: f32, z: f32, low: f32| {
        let at = |x: f32, high: f32, z: f32| Vec3::new(side * x, LEVEL - high, z);
        Path::new([
            at(200.0, 0.0, z),
            at(330.0, 90.0, z + 60.0),
            at(230.0, low, z + 420.0),
            at(70.0, low + 60.0, z + 1_500.0),
            at(260.0, low + 330.0, 4_900.0),
            at(900.0, low + 900.0, 8_200.0),
        ])
    };
    all.extend([
        Traffic { speed: 170.0, ..shuttle(under(1.0, 430.0, 300.0), 430.0) },
        Traffic { speed: 170.0, ..shuttle(under(-1.0, 910.0, 380.0), 470.0) },
    ]);
    // What is too large for a dock casts off from the hub.
    let large = |path: Path| Traffic { model: models::freighter, path, speed: 46.0, gap: 2_300.0, size: [1.0, 1.3], ..default() };
    all.extend([
        large(away(HUB + Vec3::new(420.0, 260.0, -300.0), Vec3::new(600.0, 240.0, 300.0), Vec3::new(4_600.0, 900.0, 2_600.0))),
        // And past the crown go those that were on their way here, and turn round.
        Traffic {
            speed: 60.0,
            ..large(Path::new([
                Vec3::new(-2_600.0, 900.0, 7_800.0),
                Vec3::new(-300.0, 700.0, 6_600.0),
                Vec3::new(1_900.0, 1_000.0, 7_400.0),
                Vec3::new(3_800.0, 1_500.0, 9_500.0),
            ]))
        },
        large(away(HUB + Vec3::new(-420.0, 330.0, -500.0), Vec3::new(-600.0, 260.0, 200.0), Vec3::new(-5_000.0, 700.0, 1_600.0))),
    ]);
    all
}

/// The four places of [`TUGS`], as where one hangs and the way it pulls.
fn moorings() -> impl Iterator<Item = (Vec3, Vec3)> {
    let axis = Vec3::Y * LEVEL;
    let both = |(at, fast): (Vec3, Vec3)| [1.0, -1.0].map(|side| [at, fast].map(|place| place * Vec3::new(side, 1.0, 1.0)));
    TUGS.into_iter().flat_map(both).map(move |[at, fast]| (axis + at, (at - fast).normalize()))
}

/// How long their lines are. Both are.
const LINE: f32 = 980.0;

/// A tug that pulls with all it has, with a line behind it that has lamps on it.
fn pulls() -> models::Shape {
    let mut tug = models::tug();
    let steel = models::Paint::plain(0.3, 0.28, 0.25);
    tug.tube(Vec3::Z * 12.0, Vec3::Z * LINE, [0.7, 0.7], 4, steel);
    (1..14).for_each(|lamp| {
        tug.flash(Vec3::new(0.0, 1.2, lamp as f32 * LINE / 14.0), 3.2, WARM * 1.4, Vec2::new(1.4, 0.5));
    });
    for side in [-6.0, 6.0] {
        tug.jet(Vec3::new(side, 0.0, 16.0), 8.0, 210.0, WARM * 1.5);
    }
    tug
}

/// The same with what is left of the line once it has snapped.
fn snapped() -> models::Shape {
    let mut tug = models::tug();
    let steel = models::Paint::plain(0.3, 0.28, 0.25);
    let bends = [Vec3::Z * 12.0, Vec3::new(9.0, 14.0, 60.0), Vec3::new(-12.0, 40.0, 104.0), Vec3::new(18.0, 84.0, 122.0)];
    bends.windows(2).for_each(|two| {
        tug.tube(two[0], two[1], [0.7, 0.7], 4, steel);
    });
    tug.fire(bends[3], 9.0, WARM);
    tug
}

fn tugs() -> Vec<Traffic> {
    let tug = |(at, way)| Traffic { model: pulls, path: Path::stand(at, way), speed: 0.0, count: 1, ..default() };
    moorings().map(tug).collect()
}

/// What the break throws off: the tugs, whose lines snap, and scraps of the neck.
fn torn_off() -> Vec<Traffic> {
    let tug = |(at, way): (Vec3, Vec3)| {
        let path = Path::new([at, at + way * 260.0, at + way * 700.0 + Vec3::Y * 240.0, at + way * 3_600.0 + Vec3::Y * 2_000.0]);
        Traffic { model: snapped, path, speed: 74.0, count: 1, once: true, roll: 0.5, ..default() }
    };
    let scraps = |model: fn() -> models::Shape, to: Vec3, speed: f32, count: usize, size: [f32; 2]| Traffic {
        model,
        path: Path::new([NECK - to.normalize() * 50.0, NECK + to]),
        speed,
        gap: 34.0,
        count,
        once: true,
        spread: Vec3::new(210.0, 170.0, 90.0),
        size,
        roll: 0.5,
        ..default()
    };
    let mut all: Vec<Traffic> = moorings().map(tug).collect();
    all.extend([
        scraps(models::debris, Vec3::new(500.0, -500.0, -2_400.0), 38.0, 14, [0.5, 2.2]),
        scraps(models::debris, Vec3::new(-1_900.0, 300.0, -900.0), 27.0, 9, [0.4, 1.6]),
        scraps(models::debris, Vec3::new(1_800.0, 700.0, -700.0), 24.0, 9, [0.4, 1.6]),
    ]);
    all
}

/// Where the ring is at this share of its way round.
fn on_the_ring(share: f32, radius: f32) -> Vec3 {
    let (sin, cos) = (share * TAU).sin_cos();
    HUB + Vec3::new(sin * radius, cos * radius, 0.0)
}

/// Lifeboats from all round the ring, down to the planet.
fn from_the_ring() -> Vec<Traffic> {
    let boats = |index: i32| {
        let share = (index as f32 + 0.5) / 7.0;
        let (at, out) = (on_the_ring(share, ROUND), on_the_ring(share, 1.0) - HUB);
        let path = Path::new([
            at + out * 40.0,
            at + out * 330.0 + Vec3::Z * 60.0,
            at + out * 900.0 + Vec3::new(0.0, -600.0, 260.0),
            at + out * 1_500.0 + Vec3::new(0.0, -5_200.0, 700.0),
        ]);
        let spread = Vec3::new(30.0, 30.0, 140.0);
        Traffic { model: models::lifeboat, path, speed: 120.0, gap: 380.0, spread, size: [1.0, 1.4], ..default() }
    };
    (0..7).map(boats).collect()
}

/// And from the hub, once the arm is gone.
fn from_the_hub() -> Vec<Traffic> {
    let boats = |index: i32| {
        let (sin, cos) = ((index as f32 + 0.3) / 6.0 * TAU).sin_cos();
        let out = Vec3::new(sin, cos, 0.0);
        let at = HUB + Vec3::new(sin * 330.0, cos * 330.0, -420.0 + index as f32 * 170.0);
        let path = Path::new([
            at,
            at + out * 420.0,
            at + out * 1_900.0 + Vec3::new(0.0, -500.0, 900.0),
            at + out * 3_000.0 + Vec3::new(0.0, -5_000.0, 1_500.0),
        ]);
        let model = if index % 2 == 0 { models::pod } else { models::lifeboat };
        Traffic { model, path, speed: 150.0, gap: 240.0, spread: Vec3::new(50.0, 50.0, 110.0), size: [1.2, 1.7], ..default() }
    };
    (0..6).map(boats).collect()
}

/// Lamps along both edges of the arm's back and belly, from the neck on. They go out in that order.
fn along_the_arm() -> Vec<Lights> {
    let rows = [(1.0, 153.0), (-1.0, 153.0), (1.0, -153.0), (-1.0, -153.0)];
    let row = |(side, high): (f32, f32)| {
        let at = |z: f32| Vec3::new(side * 212.0, LEVEL + high, z);
        Lights { at: Lights::row(at(200.0), at(3_540.0), 42), color: COLD, wide: 7.0, after: 0.045, ..default() }
    };
    rows.map(row).into()
}

/// A quarter of the lamps round the ring, on both of its rims.
fn round_the_ring(quarter: usize) -> Group {
    let rim = |radius: f32, side: f32| {
        let at = |lamp: usize| on_the_ring((quarter as f32 + lamp as f32 / 26.0) / 4.0, radius) + Vec3::Z * side * 124.0;
        Lights { at: (0..26).map(at).collect(), color: WARM * 1.2, wide: 15.0, after: 0.06, ..default() }
    };
    // The last to go are red, and flash as long as they are there.
    let warns = Lights {
        at: (0..5).map(|lamp| on_the_ring((quarter as f32 + lamp as f32 / 5.0) / 4.0, ROUND + 75.0)).collect(),
        color: Vec3::new(2.4, 0.3, 0.12),
        wide: 34.0,
        burns: Burns::Flashes(1.6, 0.3),
        after: 0.4,
    };
    Group { lights: vec![rim(ROUND + 40.0, 1.0), rim(ROUND - 40.0, 1.0), warns], ..default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_lines_reach_from_the_tug_to_the_arm() {
        for (at, fast) in TUGS {
            assert!((at.distance(fast) - LINE).abs() < 45.0, "{}", at.distance(fast));
        }
    }

    #[test]
    fn nobody_flies_through_where_a_blade_goes() {
        for scene in scenes() {
            for traffic in &scene.group.traffic {
                let near = traffic.path.through.iter().filter(|at| {
                    let off = (**at - NECK).abs();
                    off.x < 420.0 && off.y < 350.0 && off.z < 90.0
                });
                assert!(near.count() == 0 || traffic.once, "{:?}", traffic.path.through);
            }
        }
    }
}
