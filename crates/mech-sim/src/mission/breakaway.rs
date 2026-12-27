//! Breakaway: along the arm of a space station with a blade in it, and then a duel on what that cuts loose.
//!
//! How the station is cut is in `rend.rs`.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::arena::Place;
use crate::blade::Stance;
use crate::math::Fp;
use crate::places::halyard;
use crate::rend::Rend;
use crate::tuning::Tuning;
use crate::world::World;

pub(super) const PLAN: Plan = Plan {
    name: "breakaway",
    place: Place::Halyard,
    goals: GOALS,
    start: (halyard::START, 0),
    rival: (halyard::RIVAL, 0x8000),
    fixtures: halyard::fixtures,
    // A blade that has a station to cut doesn't go out before that is done.
    tuned: |tuning| Tuning { blade_endless: Fp::ONE, ..tuning },
    begins: |world| {
        let rend = Rend::new(&world.tuning);
        world.mission.as_mut().expect("just made").rend = Some(rend);
        // It is out from the start, and the armor open.
        world.mechs[0].blade.stance = Stance::Drawn;
    },
    goes_on: |world, next| {
        if matches!(next.objective, Objective::Beat(_)) {
            world.part_the_arm();
        }
    },
    // The last of the arm is gone.
    too_late: World::is_all_gone,
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal {
        objective: Objective::Sever(0, 1),
        order: "DRAG YOUR BLADE DOWN ITS SPINE",
        tanks: true,
        gap: Some(34),
        rival: Some(0),
        ..PLAIN
    },
    Goal { objective: Objective::Sever(1, 5), order: "CUT THE NECK ON ALL FOUR SIDES", gap: Some(200), ..PLAIN },
    Goal { objective: Objective::Beat(0), order: "IT IS ADRIFT. END IT THERE", ..PLAIN },
];
