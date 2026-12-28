//! Freefall: down from orbit in a burning shell, and into a garrison that is asleep.
//!
//! The way down, the alarm and the carrier are in `drop.rs`.

use super::{Goal, Objective, Outcome, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::drop::FLIES;
use crate::fixtures::FixtureKind;
use crate::math::Fp;
use crate::places::cantonment;
use crate::troops::TroopKind;
use crate::world::World;

pub(super) const PLAN: Plan = Plan {
    name: "freefall",
    place: Place::Cantonment,
    goals: GOALS,
    start: (cantonment::TARGET, 0),
    light: cantonment::PARKED,
    // In each row of five, so that a drum that goes up takes a Lancer along on either side.
    foes: &[TroopKind::Lancer, TroopKind::Drummer, TroopKind::Lancer, TroopKind::Drummer, TroopKind::Lancer],
    rival: (cantonment::RIVAL, 0x8000),
    ace: Ace::Marrow,
    counts: [35, 50, 64],
    fixtures: cantonment::fixtures,
    begins: World::begin_the_drop,
    ends: |world, outcome| {
        if outcome == Outcome::Won {
            world.see_the_rival_off();
        }
    },
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal { objective: Objective::Fall, order: "STEER THROUGH THE FLAK", lands: true, mends: false, ..PLAIN },
    Goal { objective: Objective::Land, order: "BREAK OUT OF THE SHELL", ..PLAIN },
    Goal { objective: Objective::Wreck(40), order: "WRECK THEM BEFORE THEY WAKE", gap: Some(130), ..PLAIN },
    Goal {
        objective: Objective::Destroy(FixtureKind::Lifter),
        order: "KEEP THE CARRIER ON THE GROUND",
        spare: 1,
        gap: Some(110),
        lasts: Some(|tuning| tuning.start_time),
        ..PLAIN
    },
    Goal {
        objective: Objective::Hold,
        order: "LOOK UP. IT WON'T GET FAR",
        gap: Some(130),
        lasts: Some(|_| Fp::from_num(FLIES) / 60),
        mends: false,
        ..PLAIN
    },
    // Out of the fire of it. At half of their armor Marrow stops playing, and a while after that they have seen enough.
    Goal { objective: Objective::Beat(35), order: "DRIVE MARROW OFF", gap: Some(130), rival: Some(50), ..PLAIN },
];
