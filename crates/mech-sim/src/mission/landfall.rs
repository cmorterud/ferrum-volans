//! Landfall: across the open sea to a fortress on a cape, and into it, to bring its lighthouse down across it. How it is
//! taken apart is in beacon.rs.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::beacon::{Keep, LIGHT};
use crate::fixtures::FixtureKind;
use crate::places::cape;

pub(super) const PLAN: Plan = Plan {
    name: "landfall",
    place: Place::Cape,
    goals: GOALS,
    line: cape::SHORE,
    start: (cape::START, 0),
    light: LIGHT.len(),
    foes: LIGHT,
    rival: (cape::RIVAL, 0x8000),
    ace: Ace::Odile,
    counts: [37, 62, 95],
    // Guns look out over the sea.
    fixtures: || cape::fixtures().into_iter().map(|(kind, at)| (kind, at, 0x8000)).collect(),
    begins: |world| {
        world.mission.as_mut().expect("it has begun").keep = Some(Keep::default());
        world.man_the_keep();
    },
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal { objective: Objective::Reach(cape::SHORE), order: "CROSS THE WATER", tanks: true, lands: true, ..PLAIN },
    Goal { objective: Objective::Destroy(FixtureKind::Dynamo), order: "HIT THE DYNAMOS WHEN THEY OPEN", ..PLAIN },
    Goal { objective: Objective::Destroy(FixtureKind::Brace), order: "BURN ITS BRACES IN ITS LIGHT", ..PLAIN },
    Goal { objective: Objective::Beat(50), order: "DRIVE OFF ITS GUARDIAN", rival: Some(60), ..PLAIN },
    Goal { objective: Objective::Destroy(FixtureKind::Hinge), order: "CUT IT LOOSE", ..PLAIN },
];
