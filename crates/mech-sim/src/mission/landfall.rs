//! Landfall: across the open sea to a fortress on a cape, and into it.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::fixtures::FixtureKind;
use crate::math::Vec3Fp;
use crate::places::cape;

pub(super) const PLAN: Plan = Plan {
    name: "landfall",
    place: Place::Cape,
    goals: GOALS,
    line: cape::SHORE,
    start: (cape::START, 0),
    light: 10,
    rival: (Vec3Fp::ints(0, 96, -6_540), 0x8000),
    ace: Ace::Odile,
    // Guns look out over the sea.
    fixtures: || cape::fixtures().into_iter().map(|(kind, at)| (kind, at, 0x8000)).collect(),
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal { objective: Objective::Reach(cape::SHORE), order: "CROSS THE WATER", tanks: true, ..PLAIN },
    Goal { objective: Objective::Destroy(FixtureKind::Generator), order: "DESTROY THE GENERATORS", lands: true, ..PLAIN },
    Goal { objective: Objective::Destroy(FixtureKind::Lamp), order: "PUT OUT THE LIGHT", rival: Some(150), ..PLAIN },
];
