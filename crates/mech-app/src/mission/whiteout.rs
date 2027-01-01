//! Whiteout: who is left round the square, what the bunker is about to do, and where there is something to hit.

use super::{GOLD, LOST, PALE, SHOWN, Show, goals, left, rival};
use crate::background::{Scene, When};
use crate::blizzard;
use crate::radio::{self, call, script::whiteout as lines};
use crate::sim::vec3;
use crate::sound::Wish;
use bevy::prelude::*;
use mech_art::background::{Group, Path, Traffic, models};
use mech_sim::{Gaze, Objective, StormPart as Part};

pub(super) const SHOW: Show = Show {
    par: 135,
    left: |now| {
        let world = &now.sim.world;
        let Some(storm) = world.whiteout() else { return default() };
        match storm.part {
            Part::Square => match world.left_in_the_square() {
                Some((all, left)) => (format!("{left} of {all} left"), PALE),
                None => default(),
            },
            Part::Patch | Part::Eye | Part::Light => (format!("shot {} of 3", storm.cracks + 1), PALE),
            _ => left(now),
        }
    },
    state: |now| {
        let Some(storm) = now.sim.world.whiteout() else { return default() };
        match storm.part {
            Part::Street => ("engines iced, no afterburner".into(), PALE),
            Part::Patch => ("any weapon will do".into(), PALE),
            Part::Eye => ("too early only feeds it".into(), PALE),
            _ => default(),
        }
    },
    warns: |now| {
        let Some(storm) = now.sim.world.whiteout().filter(|storm| storm.part == Part::Light) else { return default() };
        match storm.gaze {
            Gaze::Looks => ("it looks for you".into(), GOLD),
            Gaze::Burns => ("get out of the light".into(), LOST),
            _ => default(),
        }
    },
    cries: blizzard::cries,
    bar: rival,
    marks: |now, me| {
        let world = &now.sim.world;
        let Some(storm) = world.whiteout() else { return Vec::new() };
        match now.objective() {
            // What hangs over those who are left.
            Some(Objective::Storm(Part::Square)) => {
                let troops =
                    world.battle.iter().flat_map(|battle| &battle.troops).filter(|troop| troop.side == 1 && troop.alive());
                let under: Vec<_> = troops.map(|troop| troop.position).collect();
                let whole = storm.shelves.iter().filter(|shelf| shelf.broke.is_none());
                let over = whole.filter(|shelf| under.iter().any(|at| shelf.is_over(*at, mech_sim::Fp::ZERO)));
                over.map(|shelf| vec3(shelf.at)).collect()
            }
            Some(Objective::Storm(_)) => world.bunker_target().map(|target| vec3(target.at)).into_iter().collect(),
            _ => goals(now, me),
        }
    },
    tally: |now| {
        let cracks = now.sim.world.whiteout().map_or(0, |storm| storm.cracks);
        format!("Shots that sat   {cracks} of 3")
    },
    moment: blizzard::shot,
    ends: |sim| sim.world.whiteout().filter(|storm| !storm.is_shut()).map(|_| blizzard::ENDS),
    radio: &[
        call(|now| now.at(0, 3.2), lines::BEGINS),
        call(|now| now.at(0, 0.0) && now.world.mechs[0].position.z < 1_180, lines::THEY_SLEEP),
        call(|now| now.at(0, 0.0) && now.world.mechs[0].position.z < 620, lines::THE_HEAT),
        call(|now| now.at(1, 0.3), lines::SQUARE),
        call(|now| now.rival(1.0), lines::CINDER_COMES),
        call(|now| now.beaten, lines::CINDER_LEAVES),
        call(|now| now.at(3, 3.0), lines::THE_RUN),
        call(|now| now.at(4, 0.6), lines::THE_ICEHOUSE),
        call(|now| now.at(5, 0.6), lines::ONE),
        call(|now| now.at(6, 0.6), lines::TWO),
        call(|now| now.won(4.2), lines::WON).waits(20.0),
    ],
    music,
    background: scenes,
    ..SHOWN
};

/// Hushed for as long as they sleep. After that it goes by what comes down.
fn music(now: &radio::Scene) -> Wish {
    let (wish, world) = (Wish::NONE, now.world);
    let Some(storm) = world.whiteout() else { return wish };
    if let Some(left) = blizzard::breaks_in(world) {
        return wish.strikes(left);
    }
    match storm.part {
        Part::Street => wish.most(1.3),
        Part::Square => wish.least(1.4),
        Part::Run => {
            let wish = wish.least(2.2);
            blizzard::lands_in(world).map_or(wish, |left| wish.strikes(left))
        }
        Part::Patch => wish.least(1.8),
        // It holds its breath as the shield draws one.
        Part::Eye => wish.least(2.0),
        Part::Light => wish.least(2.5),
        _ => wish,
    }
}

/// In the streets on both sides of this one everybody gets away from the bunker, with their lamps on. They are seen between the
/// houses. Once it is over somebody comes to look for them.
fn scenes() -> Vec<Scene> {
    let street = |side: f32, lane: f32| {
        Path::new([
            Vec3::new(side * (143.0 + lane), 0.0, -560.0),
            Vec3::new(side * (143.0 + lane), 0.0, -60.0),
            Vec3::new(side * (243.0 + lane), 0.0, 60.0),
            Vec3::new(side * (243.0 + lane), 0.0, 220.0),
            Vec3::new(side * (143.0 + lane), 0.0, 340.0),
            Vec3::new(side * (143.0 + lane), 0.0, 1_900.0),
        ])
    };
    let drives = |model: fn() -> models::Shape, side: f32, lane: f32, speed: f32, gap: f32, size: f32| Traffic {
        model,
        path: street(side, lane),
        speed,
        gap,
        spread: Vec3::new(2.0, 0.0, gap * 0.25),
        size: [size, size * 1.2],
        ..default()
    };
    let mut flight = Vec::new();
    for side in [-1.0, 1.0] {
        flight.push(drives(models::truck, side, 0.0, 19.0, 88.0, 1.7));
        flight.push(drives(models::bus, side, 11.0, 22.0, 130.0, 1.7));
        flight.push(drives(models::siren_car, side, -9.0, 30.0, 470.0, 2.0));
    }
    let search = |x: f32, high: f32| Traffic {
        model: models::copter,
        path: Path::new([
            Vec3::new(x * 1.6, high + 260.0, 2_900.0),
            Vec3::new(x, high, 300.0),
            Vec3::new(x * 0.7, high - 30.0, -700.0),
            Vec3::new(x * 2.0, high + 200.0, -2_600.0),
        ]),
        speed: 74.0,
        gap: 420.0,
        spread: Vec3::new(50.0, 30.0, 90.0),
        size: [1.8, 2.2],
        ..default()
    };
    vec![
        Scene::new(When::Always, Group { traffic: flight, ..default() }).nearby(),
        Scene::new(When::Won, Group { traffic: vec![search(-230.0, 210.0), search(260.0, 250.0)], ..default() }).nearby(),
    ]
}
