//! Liftoff: the rocket's hull, how long until it does what next, and how high it is.

use super::{Bar, GOLD, LOST, Now, PALE, SHOWN, Said, Show, WON, clock, distance, goals, guns, left};
use crate::liftoff;
use crate::radio::{self, call, script::liftoff as lines};
use crate::sim::vec3;
use crate::sound::Wish;
use bevy::prelude::*;
use mech_sim::{Fixture, FixtureKind, Objective, TICKS_PER_SECOND, TORCH_WARNS, World};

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
        // All that comes for the rocket, for as long as there is any of it.
        Some(Objective::Hold) => comes(now).map(|fixture| vec3(fixture.muzzle())).collect(),
        // Ahead of it, where whoever flies there meets it.
        Some(Objective::Catch) => {
            let world = &now.sim.world;
            let far = world.way_to_go().map_or(0.0, |way| way.to_num::<f32>());
            world.way_to_the_rocket().map(|way| me + vec3(way) * far).into_iter().collect()
        }
        Some(Objective::Climb(height)) => vec![deck(height, me)],
        _ => goals(now, me),
    },
    cries: |world| {
        let launch = world.rocket()?;
        let since = |tick: Option<u32>| tick.map_or(u32::MAX, |tick| world.tick - tick);
        (launch.caught.is_none() && since(launch.missed) < 240).then_some("IT THROTTLES BACK. LAST CHANCE")
    },
    moment: liftoff::shot,
    ends: |sim| liftoff::ends(&sim.world),
    is_outside: liftoff::is_outside,
    radio: &[
        call(|now| now.at(0, 0.0), lines::BEGINS),
        call(
            |now| now.mission.fixtures.iter().any(|gun| gun.kind == FixtureKind::Breaker && gun.standing() && !gun.shut),
            lines::SIEGE,
        ),
        call(|now| now.at(1, 2.0), lines::THANKS),
        call(|now| now.at(2, 1.0), lines::SPOTTER),
        call(
            |now| {
                let stands = |fixture: &Fixture| fixture.kind == FixtureKind::Spotter && fixture.standing();
                now.at(2, 9.0) && now.mission.fixtures.iter().any(stands)
            },
            lines::STILL_POINTING,
        )
        .waits(3.0),
        call(|now| now.world.rocket().is_some_and(|launch| launch.ignited.is_some()), lines::LIGHTS),
        call(|now| now.at(3, 0.0), lines::LEFT_BEHIND),
        call(|now| now.at(4, 1.0), lines::ABOARD),
        call(|now| now.at(4, 13.0), lines::BOOSTERS),
        call(|now| now.at(6, 0.0), lines::GUNSHIPS),
        call(|now| now.at(7, 0.0), lines::SPACE),
        call(|now| now.rival(1.0), lines::MERRIN_COMES),
        call(|now| now.rival(0.5), lines::MERRIN_HURT),
        call(|now| now.beaten, lines::MERRIN_BEATEN),
        call(|now| now.won(4.0), lines::WON).waits(15.0),
    ],
    music,
    ..SHOWN
};

/// It counts down with the rocket, and starts anew with each thing that it does.
fn music(now: &radio::Scene) -> Wish {
    let (wish, world) = (Wish::NONE, now.world);
    let Some(launch) = world.rocket() else { return wish };
    if let Some(since) = now.is_won() {
        return wish.strikes(liftoff::CUTS - since);
    }
    let lifts = (launch.lifted.is_none() && now.mission.goal < 3).then(|| i64::from(world.until_liftoff()));
    let wish = (wish.strikes_in(lifts))
        .strikes_at(world, launch.torched.map(|torched| torched + TORCH_WARNS))
        .strikes_at(world, launch.lifted)
        .strikes_at(world, launch.caught)
        .strikes_at(world, launch.staged);
    match now.mission.goal {
        // Until the camera has shown all of it.
        0 if now.goes_on() < 6.6 => wish.most(0.6),
        3 => wish.least(2.9),
        4 => wish.least(2.0),
        5 => wish.least(2.6),
        // Out of the air, and all of a sudden there is nothing to be heard.
        _ if launch.floats.is_some_and(|floats| world.tick < floats + 290) => wish.most(0.3),
        _ => wish,
    }
}

/// How much is left of the rocket, from 0 to 1.
fn hull(world: &World) -> Option<f32> {
    world.rocket().map(|launch| (launch.hull / launch.whole).to_num())
}

/// What has come for the rocket and can be shot at.
fn comes<'a>(now: &'a Now) -> impl Iterator<Item = &'a Fixture> {
    let kinds = [FixtureKind::Breaker, FixtureKind::Raider, FixtureKind::Spotter];
    now.mission.fixtures.iter().filter(move |fixture| kinds.contains(&fixture.kind) && fixture.standing() && !fixture.shut)
}

/// How long until the rocket does something, and what.
fn until(now: &Now) -> Said {
    let world = &now.sim.world;
    let Some(launch) = world.rocket() else { return default() };
    let seconds = world.time_to_go().map(|ticks| ticks.div_ceil(TICKS_PER_SECOND as u32));
    match (now.objective(), seconds, world.way_to_go()) {
        (Some(Objective::Hold), Some(_), _) if launch.lifted.is_none() => {
            let left = world.until_liftoff().div_ceil(TICKS_PER_SECOND as u32);
            let hint = if comes(now).any(Fixture::exposed) { "   IT IS OPEN: HIT IT NOW" } else { "" };
            let color = if left <= 10 || !hint.is_empty() { GOLD } else { PALE };
            (format!("lift-off in {}{hint}", clock(left)), color)
        }
        (Some(Objective::Hold), Some(left), _) => (format!("boosters burn for {}", clock(left)), PALE),
        (Some(Objective::Catch), _, Some(way)) => {
            let burns = now.sim.player().burn_ticks > 0;
            let how = if burns { "tanks feed your afterburner" } else { "wind up the afterburner and fly at the mark" };
            (format!("{} away   {how}", distance(way.to_num())), if burns { PALE } else { GOLD })
        }
        (Some(Objective::Climb(_)), Some(left), Some(way)) if way == 0 => {
            (format!("get in over the deck   {}", clock(left)), PALE)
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
    let height = launch.height().to_num::<f32>();
    (if height < 10.0 { format!("{height:.1} km up") } else { format!("{height:.0} km up") }, PALE)
}

/// Where to get onto a deck of the rocket at this height: the nearest side of it.
fn deck(height: i32, from: Vec3) -> Vec3 {
    from.with_y(0.0).normalize_or(Vec3::Z) * 118.0 + Vec3::Y * (height as f32 + 9.0)
}
