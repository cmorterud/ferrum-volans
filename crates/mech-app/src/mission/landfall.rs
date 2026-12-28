//! Landfall: how what the fortress stands on is broken, its guardian's armor, and how long its end is looked at.

use super::{PALE, SHOWN, Show, rival};
use crate::background::{Scene, When};
use crate::beacon;
use crate::radio::{self, call, script::landfall as lines};
use crate::sound::Wish;
use bevy::prelude::*;
use mech_art::background::{Ends, Group, Lights, Path, Traffic, War, models};
use mech_sim::{FixtureKind, LIGHT_LANDS, Objective};

pub(super) const SHOW: Show = Show {
    par: 210,
    state: |now| {
        // Once one is broken it has been understood.
        let first = now.mission.left().is_some_and(|(all, left)| all == left);
        let said = match now.objective().filter(|_| first) {
            Some(Objective::Destroy(FixtureKind::Dynamo)) => "they open once they have struck, and a blade gets through any time",
            Some(Objective::Destroy(FixtureKind::Brace)) => "stand beside one as the light fires at you, or use a blade",
            _ => "",
        };
        (said.into(), PALE)
    },
    bar: |world| {
        let duel = world.mission.as_ref()?.goal().is_some_and(|goal| matches!(goal.objective, Objective::Beat(_)));
        duel.then(|| rival(world)).flatten()
    },
    tally: |now| format!("Guns silenced   {} of {}", now.mission.guns_silent(), now.mission.guns_down().1),
    radio: &[
        call(|now| now.at(0, 0.0), lines::BEGINS),
        call(|now| now.at(0, 5.0), lines::SEEN),
        call(|now| now.at(1, 0.0), lines::INSIDE),
        call(|now| now.left(1, 1), lines::ONE_LEFT),
        call(|now| now.at(2, 0.0), lines::THE_LIGHT).waits(20.0),
        call(|now| now.at(3, 0.0) && now.rival(1.0), lines::ODILE_COMES),
        call(|now| now.beaten, lines::ODILE_BEATEN),
        call(|now| now.won(0.0), lines::IT_FALLS).waits(3.0),
        call(|now| now.won(6.0), lines::WON).waits(15.0),
    ],
    background: scenes,
    moment: beacon::shot,
    ends: |sim| sim.world.light_falls().map(|_| beacon::ENDS),
    is_outside: beacon::is_outside,
    music,
    ..SHOWN
};

/// Nothing but wind until the coast is in sight, and nothing again from the last cut until the light is in the sea.
fn music(now: &radio::Scene) -> Wish {
    let (wish, since) = (Wish::NONE, now.goes_on());
    let falls = now.world.light_falls().map(|ticks| i64::from(LIGHT_LANDS) - i64::from(ticks));
    match now.mission.goal {
        _ if falls.is_some() => wish.strikes_in(falls),
        0 if since < 5.0 => wish.most(0.5),
        // The nearer the coast is, the more comes from it.
        0 => wish.least(if since < 18.0 { 2.0 } else { 2.9 }),
        4 => wish.least(2.9),
        _ => wish.least(1.0),
    }
}

/// Warships fight the coast on both sides of the way over, until its last guns are dark. Meanwhile whoever can get out of
/// the fortress drives off along the cliffs, and it burns behind them.
fn scenes() -> Vec<Scene> {
    let squadron = |side: f32, near: f32| {
        let ship = |x: f32, z: f32, size: f32| Traffic {
            model: models::warship,
            // Along the coast, there and back, too slow to be seen turning.
            path: Path { round: true, ..Path::new([Vec3::new(side * x, 0.0, z), Vec3::new(side * (x + 260.0), 0.0, z - 900.0)]) },
            speed: 9.0,
            count: 1,
            size: [size; 2],
            ..default()
        };
        vec![ship(near, 2_400.0, 3.0), ship(near + 350.0, 400.0, 2.8), ship(near + 900.0, -1_700.0, 3.4)]
    };
    let duel = |side: f32, near: f32| War {
        sides: [
            (Vec3::new(side * (near + 500.0), 70.0, 0.0), Vec3::new(400.0, 20.0, 2_300.0)),
            (Vec3::new(side * (near + 1_500.0), 300.0, -5_250.0), Vec3::new(1_300.0, 110.0, 260.0)),
        ],
        bursts: 34,
        speed: 850.0,
        climb: 800.0,
        wide: 11.0,
        beams: 2,
        blasts: 9,
        blast: 150.0,
        ..default()
    };
    let burns = |side: f32| War {
        sides: [(Vec3::new(side * 4_200.0, 300.0, -5_600.0), Vec3::new(1_600.0, 60.0, 300.0)); 2],
        bursts: 0,
        blasts: 5,
        blast: 120.0,
        smokes: 5,
        smoke: 1_300.0,
        ..default()
    };
    let road = |side: f32, trucks: fn() -> models::Shape, gap: f32| Traffic {
        model: trucks,
        path: Path::new(
            [[1_345.0, -6_800.0], [1_345.0, -5_260.0], [1_440.0, -5_162.0], [1_980.0, -5_162.0]]
                .map(|[x, z]| Vec3::new(side * x, 345.0, z)),
        ),
        speed: 34.0,
        gap,
        spread: Vec3::new(3.0, 0.0, gap * 0.3),
        size: [1.7, 2.1],
        ..default()
    };
    let lamps = |side: f32| {
        let mut at = Lights::row(Vec3::new(side * 1_335.0, 356.0, -6_760.0), Vec3::new(side * 1_335.0, 356.0, -5_200.0), 27);
        at.extend(Lights::row(Vec3::new(side * 1_400.0, 356.0, -5_152.0), Vec3::new(side * 1_960.0, 356.0, -5_152.0), 10));
        Lights { at, wide: 7.0, ..default() }
    };
    vec![
        Scene::new(
            When::Always,
            Group { ends: Ends::Leaves, traffic: [squadron(-1.0, 1_900.0), squadron(1.0, 2_300.0)].concat(), ..default() },
        ),
        Scene::new(When::Until(4), Group { wars: vec![duel(-1.0, 1_900.0), duel(1.0, 2_300.0)], ..default() }),
        Scene::new(When::From(3), Group { wars: vec![burns(-1.0), burns(1.0)], ..default() }),
        Scene::new(When::Always, Group { lights: vec![lamps(-1.0), lamps(1.0)], ..default() }),
        Scene::new(
            When::From(1),
            Group {
                traffic: vec![
                    road(-1.0, models::truck, 95.0),
                    road(1.0, models::truck, 95.0),
                    road(1.0, models::fuel_truck, 310.0),
                ],
                ..default()
            },
        ),
    ]
}
