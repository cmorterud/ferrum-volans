//! Liftoff: the rocket's hull, how long until it does what next, and how high it is.

use super::{Bar, GOLD, LOST, Now, PALE, SHOWN, Said, Show, WON, clock, distance, goals, guns, left};
use crate::liftoff;
use crate::radio::{call, script::liftoff as lines};
use crate::sim::vec3;
use bevy::prelude::*;
use mech_sim::{DECKS, Fixture, FixtureKind, Objective, TICKS_PER_SECOND, World};

pub(super) const SHOW: Show = Show {
    par: 210,
    left: until,
    state: height,
    bar: |world| {
        let left = hull(world)?;
        Some(Bar { left, whose: "THE ROCKET", color: if left > 0.3 { WON } else { LOST }, parted: false })
    },
    tally: |now| format!("Rocket's hull   {:.0}%\n{}", hull(&now.sim.world).unwrap_or(0.0) * 100.0, guns(now)),
    marks: |now, me| match now.objective() {
        // The siege guns, for as long as there are any.
        Some(Objective::Hold) => {
            let there = |fixture: &&Fixture| fixture.kind == FixtureKind::Breaker && fixture.standing() && !fixture.shut;
            now.mission.fixtures.iter().filter(there).map(|fixture| vec3(fixture.muzzle())).collect()
        }
        Some(Objective::Board) => vec![deck(DECKS[0], me)],
        Some(Objective::Climb(height)) => vec![deck(height, me)],
        _ => goals(now, me),
    },
    ends: |sim| liftoff::ends(&sim.world),
    is_outside: liftoff::is_outside,
    radio: &[
        call(|now| now.at(0, 0.0), lines::BEGINS),
        call(|now| now.at(0, 24.0), lines::THANKS),
        call(
            |now| now.mission.fixtures.iter().any(|gun| gun.kind == FixtureKind::Breaker && gun.standing() && !gun.shut),
            lines::SIEGE,
        ),
        call(|now| now.at(1, 0.0), lines::LIGHTS),
        call(|now| now.at(2, 0.0), lines::ABOARD),
        call(|now| now.at(2, 15.0), lines::BOOSTERS),
        call(|now| now.at(4, 0.0), lines::GUNSHIPS),
        call(|now| now.at(5, 0.0), lines::SPACE),
        call(|now| now.rival(1.0), lines::MERRIN_COMES),
        call(|now| now.rival(0.5), lines::MERRIN_HURT),
        call(|now| now.beaten, lines::MERRIN_BEATEN),
        call(|now| now.won(4.0), lines::WON).waits(15.0),
    ],
    ..SHOWN
};

/// How much is left of the rocket, from 0 to 1.
fn hull(world: &World) -> Option<f32> {
    world.rocket().map(|launch| (launch.hull / launch.whole).to_num())
}

/// How long until the rocket does something, and what.
fn until(now: &Now) -> Said {
    let world = &now.sim.world;
    let lifted = world.rocket().is_some_and(|launch| launch.lifted.is_some());
    let seconds = world.time_to_go().map(|ticks| ticks.div_ceil(TICKS_PER_SECOND as u32));
    match (now.objective(), seconds, world.way_to_go()) {
        (Some(Objective::Hold), Some(left), _) if !lifted => {
            (format!("engines light in {}", clock(left)), if left <= 10 { GOLD } else { PALE })
        }
        (Some(Objective::Hold), Some(left), _) => (format!("boosters burn for {}", clock(left)), PALE),
        (Some(Objective::Board), Some(0), _) => ("it only waits for you".into(), PALE),
        (Some(Objective::Board), Some(left), _) => (format!("full thrust in {}", clock(left)), PALE),
        (Some(Objective::Climb(_)), Some(left), Some(way)) if way == 0 => {
            (format!("set down on the deck   {}", clock(left)), PALE)
        }
        (Some(Objective::Climb(_)), Some(left), Some(way)) => {
            let color = if left <= 5 { LOST } else { PALE };
            (format!("{} up   they fall away in {}", distance(way.to_num()), clock(left)), color)
        }
        _ => left(now),
    }
}

fn height(now: &Now) -> Said {
    let world = &now.sim.world;
    let Some(launch) = world.rocket().filter(|launch| launch.lifted.is_some()) else { return default() };
    let height = launch.height(world.tick).to_num::<f32>();
    (if height < 10.0 { format!("{height:.1} km up") } else { format!("{height:.0} km up") }, PALE)
}

/// Where to get onto a deck of the rocket at this height: the nearest side of it.
fn deck(height: i32, from: Vec3) -> Vec3 {
    from.with_y(0.0).normalize_or(Vec3::Z) * 118.0 + Vec3::Y * (height as f32 + 9.0)
}
