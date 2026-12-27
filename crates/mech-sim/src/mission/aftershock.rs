//! Aftershock: under, onto and into a fortress that walks toward a city.
//!
//! The fortress is in `giant.rs`.

use super::{Goal, Objective, Outcome, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::fixtures::FixtureKind;
use crate::giant::{self, Giant};
use crate::math::Vec3Fp;
use crate::places::outskirts;
use crate::world::World;

pub(super) const PLAN: Plan = Plan {
    name: "aftershock",
    place: Place::Outskirts,
    goals: GOALS,
    line: outskirts::LINE,
    start: (outskirts::START, 0),
    rival: (Vec3Fp::ints(0, 0, -2_300), 0x8000),
    ace: Ace::Patience,
    // Where they are on the fortress. It puts them where it is.
    fixtures: outskirts::fixtures,
    begins: |world| {
        let mission = world.mission.as_mut().expect("just made");
        world.giant = Some(Giant::new(&mut mission.fixtures, 2));
    },
    goes_on: |world, next| {
        let fuse = giant::fuse(&world.tuning);
        if let Some(giant) = world.giant.as_mut().filter(|_| next.objective == Objective::GetClear) {
            giant.fuse = Some(fuse);
        }
    },
    // It is in the city, or has gone up.
    too_late: |world| world.giant.as_ref().is_some_and(|giant| giant.arrived()) || is_burnt_down(world),
    ends: |world, outcome| {
        if outcome == Outcome::Won || is_burnt_down(world) {
            world.blow_the_giant();
        }
    },
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal {
        objective: Objective::Destroy(FixtureKind::Ankle),
        order: "BREAK THREE OF ITS LEGS",
        spare: 3,
        gap: Some(58),
        mends: false,
        ..PLAIN
    },
    Goal { objective: Objective::Destroy(FixtureKind::Lock), order: "CLIMB IT AND BREAK THE LOCKS", gap: Some(48), ..PLAIN },
    Goal { objective: Objective::Enter, order: "DROP IN THROUGH THE TOP", gap: Some(48), mends: false, ..PLAIN },
    Goal { objective: Objective::Destroy(FixtureKind::Furnace), order: "PUT OUT ITS FURNACE", gap: Some(75), ..PLAIN },
    Goal { objective: Objective::GetClear, order: "GET OUT OF THERE", tanks: true, ..PLAIN },
];

/// Whether what was lit in it has reached the end.
fn is_burnt_down(world: &World) -> bool {
    world.giant.as_ref().is_some_and(|giant| giant.fuse == Some(0))
}
