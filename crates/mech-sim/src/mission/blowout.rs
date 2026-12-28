//! Blowout: in a colony whose wall is broken open, against the pull of its air, to get the hole shut.
//!
//! The wind and the cables are in `gale.rs`, the tower that falls across the avenue in `tower.rs`.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::fixtures::FixtureKind;
use crate::gale::{Gale, Stretch};
use crate::places::bulkhead;
use crate::troops::TroopKind;

pub(super) const PLAN: Plan = Plan {
    name: "blowout",
    place: Place::Bulkhead,
    goals: GOALS,
    line: bulkhead::WALL,
    start: (bulkhead::START, 0),
    light: 10,
    // Drummers among Lancers: cut off a cable or a drum beside them, and the whole squad goes.
    foes: &[TroopKind::Lancer, TroopKind::Drummer, TroopKind::Lancer, TroopKind::Drummer, TroopKind::Lancer],
    rival: (bulkhead::RIVAL, 0x8000),
    ace: Ace::Penitent,
    counts: [54, 86, 122],
    fixtures: bulkhead::fixtures,
    begins: |world| {
        let gale = Gale::new(world.first_fixture());
        world.mission.as_mut().expect("just made").gale = Some(gale);
    },
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal { objective: Objective::Breach(Stretch::Quiet), order: "REPORT TO THE BULKHEAD", mends: false, ..PLAIN },
    Goal { objective: Objective::Upwind(bulkhead::UPWIND), order: "GET AWAY FROM THE BREACH", gap: Some(210), ..PLAIN },
    Goal {
        objective: Objective::Destroy(FixtureKind::Anchor),
        order: "CUT TWO OF ITS CABLES",
        spare: 2,
        gap: Some(150),
        lands: true,
        ..PLAIN
    },
    Goal { objective: Objective::Destroy(FixtureKind::Anchor), order: "CUT THE LAST CABLES", gap: Some(130), ..PLAIN },
    Goal { objective: Objective::Breach(Stretch::Face), order: "BREAK WHO DID THIS", gap: Some(260), rival: Some(60), ..PLAIN },
    Goal { objective: Objective::Breach(Stretch::Ride), order: "RIDE THE FALLING TOWER", gap: Some(130), ..PLAIN },
    Goal { objective: Objective::Breach(Stretch::Back), order: "GET BACK INSIDE", ..PLAIN },
];
