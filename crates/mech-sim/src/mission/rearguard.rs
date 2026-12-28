//! Rearguard: the last stand under the cable, until the last lift goes up.
//!
//! What comes against it, and what the cable does about that, is in `stand.rs`.

use super::{Goal, Objective, Outcome, PLAIN, Plan, USUAL};
use crate::arena::Place;
use crate::math::Vec3Fp;
use crate::stand::{self, Part};

pub(super) const PLAN: Plan = Plan {
    name: "rearguard",
    place: Place::Moorings,
    goals: GOALS,
    start: (stand::START, 0),
    light: 35,
    // Where nobody sees them: they are put where they are needed when their time comes.
    friends: &[(Vec3Fp::ints(0, 0, 700), 0)],
    rival: (Vec3Fp::ints(-70, 0, -1_320), 0x8000),
    more: &[(Vec3Fp::ints(70, 0, -1_320), 0x8000)],
    fixtures: stand::fixtures,
    begins: |world| world.begin_the_stand(),
    goes_on: |world, next| {
        if let Objective::Stand(part) = next.objective {
            world.begin_part(part);
        }
    },
    too_late: |world| world.is_cut_down(),
    ends: |world, outcome| {
        if outcome == Outcome::Won {
            world.give_all();
        }
    },
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal { objective: Objective::Stand(Part::Charge), order: "BREAK THROUGH THEIR LINE", lands: true, mends: false, ..PLAIN },
    Goal { objective: Objective::Stand(Part::Tide), order: "KEEP THEM IN THE WATER", ..PLAIN },
    Goal { objective: Objective::Stand(Part::Crawlers), order: "BREAK THE MASTS OFF THEM", gap: Some(95), ..PLAIN },
    Goal { objective: Objective::Stand(Part::Guns), order: "BRING IT DOWN ON THE GUNS", ..PLAIN },
    Goal { objective: Objective::Stand(Part::Line), order: "HOLD THE LINE", ..PLAIN },
    // He stands next to the player from here on.
    Goal { objective: Objective::Stand(Part::Friend), order: "BEAT THEM TOGETHER", rival: Some(0), ..PLAIN },
    Goal { objective: Objective::Stand(Part::Lift), order: "GET ON THE LIFT", ..PLAIN },
];
