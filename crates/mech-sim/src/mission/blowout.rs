//! Blowout: in a colony whose wall is broken open, against the pull of its air, to get the hole shut.
//!
//! The wind is in `gale.rs`.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::fixtures::FixtureKind;
use crate::gale::Gale;
use crate::places::bulkhead;

pub(super) const PLAN: Plan = Plan {
    name: "blowout",
    place: Place::Bulkhead,
    goals: GOALS,
    line: bulkhead::WALL,
    start: (bulkhead::START, 0),
    light: 6,
    rival: (bulkhead::RIVAL, 0),
    ace: Ace::Penitent,
    fixtures: bulkhead::fixtures,
    begins: |world| {
        let gale = Gale::new(world.first_fixture());
        world.mission.as_mut().expect("just made").gale = Some(gale);
    },
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal { objective: Objective::Upwind(bulkhead::UPWIND), order: "GET AWAY FROM THE BREACH", gap: Some(210), ..PLAIN },
    Goal {
        objective: Objective::Destroy(FixtureKind::Anchor),
        order: "CUT TWO OF ITS CABLES",
        spare: 2,
        gap: Some(150),
        lands: true,
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Anchor),
        order: "CUT THE LAST CABLES",
        gap: Some(130),
        rival: Some(780),
        ..PLAIN
    },
    Goal { objective: Objective::Destroy(FixtureKind::Ram), order: "BREAK THE RAMS AT THE DOORS", gap: Some(110), ..PLAIN },
];
