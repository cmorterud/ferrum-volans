//! Perigee: through a fortress ship on its way down on a planet, to break its drives and then what is left of it.
//!
//! How it falls is in `fall.rs`, and the last shot in `great_shot.rs`.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::fixtures::FixtureKind;
use crate::math::fp_int;
use crate::places::gravamen;

pub(super) const PLAN: Plan = Plan {
    name: "perigee",
    place: Place::Gravamen,
    goals: GOALS,
    line: gravamen::BOW,
    start: (gravamen::START, 0),
    light: 8,
    rival: (gravamen::RIVAL, 0x8000),
    ace: Ace::Volans,
    fixtures: gravamen::fixtures,
    height: Some(420),
    // It is down.
    too_late: |world| world.mission.as_ref().and_then(|mission| mission.fall).is_some_and(|fall| fall.left == 0),
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal {
        objective: Objective::Reach(gravamen::BOW),
        order: "FLY THROUGH THE SHIP",
        tanks: true,
        falls: Some((300, |_| fp_int(90))),
        gap: Some(16),
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Drive),
        order: "BREAK TWO OF ITS DRIVES",
        spare: 2,
        falls: Some((90, |tuning| tuning.fall_time)),
        gap: Some(150),
        lands: true,
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Drive),
        order: "BREAK THE LAST TWO DRIVES",
        gap: Some(195),
        rival: Some(1_950),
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
