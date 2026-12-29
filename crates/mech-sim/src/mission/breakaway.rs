//! Breakaway: along the arm of a space station with a blade in it, and then a duel on what that cuts loose.
//!
//! How the station is cut is in `rend.rs`.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::blade::Stance;
use crate::math::{Fp, ticks};
use crate::mech::look;
use crate::places::halyard::{self, LEGS};
use crate::rend::Rend;
use crate::world::World;

pub(super) const PLAN: Plan = Plan {
    name: "breakaway",
    place: Place::Halyard,
    goals: GOALS,
    start: (halyard::START, 0),
    rival: (halyard::RIVAL, 0x8000),
    ace: Ace::Anneke,
    // Here the level is only how well the rival plays: on hard that is enough.
    counts: [100, 100, 100],
    fixtures: halyard::fixtures,
    begins: |world| {
        let rend = Rend::new(&world.tuning);
        world.mission.as_mut().expect("just made").rend = Some(rend);
        // It is out from the start, and the armor open. So are the tanks: it comes in at full speed, and as low as the line
        // will take it.
        let tuning = world.tuning_of(0);
        let mech = &mut world.mechs[0];
        mech.blade.stance = Stance::Drawn;
        (mech.grounded, mech.boosting) = (false, true);
        (mech.charge, mech.burn_ticks) = (Fp::ONE, ticks(tuning.burn_time));
        mech.velocity = look(mech.aim_yaw, 0).scaled(tuning.burn_speed);
    },
    goes_on: |world, next| {
        if matches!(next.objective, Objective::Beat(_)) {
            world.part_the_arm();
            // Whoever chased the blade with their own decides anew what to fight with.
            if world.mechs[1].blade.open() {
                world.stow_blade(1, world.tuning.blade_stow, false);
            }
        }
    },
    // The last of the arm is gone.
    too_late: World::is_all_gone,
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal {
        objective: Objective::Sever(0, LEGS),
        order: "DRAG YOUR BLADE ALONG THE LINE",
        tanks: true,
        gap: Some(34),
        rival: Some(0),
        ..PLAIN
    },
    Goal { objective: Objective::Sever(LEGS, LEGS + 4), order: "CUT THE NECK ON ALL FOUR SIDES", gap: Some(200), ..PLAIN },
    Goal { objective: Objective::Beat(0), order: "IT IS ADRIFT. END IT THERE", ..PLAIN },
];
