//! Perigee: through a fortress ship on its way down on a planet, to break its engines, get out through it as it breaks
//! up, and then shoot down what is left of it.
//!
//! How it falls is in `fall.rs`, and the last shot in `great_shot.rs`.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::fixtures::FixtureKind;
use crate::math::fp_int;
use crate::places::gravamen;
use crate::troops::TroopKind::{Garfish, Grouper};

pub(super) const PLAN: Plan = Plan {
    name: "perigee",
    place: Place::Gravamen,
    goals: GOALS,
    line: gravamen::BOW,
    start: (gravamen::START, 0),
    light: 8,
    // A squad of quick ones, and the slow ones with the great guns.
    foes: &[Garfish, Garfish, Garfish, Garfish, Garfish, Grouper, Grouper, Grouper],
    rival: (gravamen::RIVAL, 0x8000),
    ace: Ace::Volans,
    counts: [56, 88, 118],
    fixtures: gravamen::fixtures,
    height: Some(420),
    // It is down.
    too_late: |world| world.mission.as_ref().and_then(|mission| mission.fall).is_some_and(|fall| fall.left == 0),
    goes_on: |world, _| {
        world.clear_the_ship();
        world.clear_the_cannon();
        world.turn_round();
    },
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal {
        objective: Objective::Reach(gravamen::BETWEEN),
        order: "FLY IN BETWEEN ITS ENGINES",
        tanks: true,
        falls: Some((330, |_| fp_int(60))),
        gap: Some(13),
        mends: false,
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Drive),
        order: "BREAK ITS TWO ENGINES",
        falls: Some((90, |tuning| tuning.fall_time)),
        gap: Some(130),
        ..PLAIN
    },
    Goal {
        objective: Objective::Reach(gravamen::BOW),
        order: "IT IS BREAKING UP. GET OUT AT THE BOW",
        tanks: true,
        gap: Some(48),
        ..PLAIN
    },
    Goal {
        objective: Objective::Beat(gravamen::RIVAL_LEAVES),
        order: "DRIVE THEM OFF THE YOKE",
        gap: Some(230),
        rival: Some(gravamen::RIVAL_COMES),
        ..PLAIN
    },
    Goal {
        objective: Objective::Take(130),
        order: "TAKE THE CANNON AHEAD",
        falls: Some((0, |tuning| tuning.last_fall)),
        gap: Some(13),
        tanks: true,
        breaks_up: true,
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Heart),
        order: "SHOOT IT DOWN HEAD ON",
        gap: Some(24),
        breaks_up: true,
        great_shot: true,
        ..PLAIN
    },
];
