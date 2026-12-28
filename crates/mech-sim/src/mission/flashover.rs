//! Flashover: a duel with blades and nothing else, through the halls of a burning ship.
//!
//! It begins with the rival behind the first gate, who cuts their own way in. How the halls burn is in `blaze.rs`, and how
//! the rival fights in `fencer.rs`.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::blaze::Blaze;
use crate::places::candlemas::{self, HALLS};
use crate::world::World;

pub(super) const PLAN: Plan = Plan {
    name: "flashover",
    place: Place::Candlemas,
    goals: GOALS,
    line: HALLS[0].to,
    start: (candlemas::ABOARD, 0),
    rival: (candlemas::BEHIND, 0x8000),
    ace: Ace::Marrow,
    // Normal is as it was before there were levels, which plays well.
    counts: [70, 100, 110],
    begins: set_alight,
    goes_on: |world, next| {
        let tuning = world.tuning;
        if let Some(blaze) = world.mission.as_mut().and_then(|mission| mission.blaze.as_mut()) {
            blaze.go_on(next.objective, &tuning);
        }
    },
    // The ship has gone up.
    too_late: |world| world.blaze().is_some_and(|blaze| blaze.is_last() && blaze.left == 0),
    ..USUAL
};

/// Fights and ways out by turns. What a hall is worth to the rival is a quarter of all armor.
const GOALS: &[Goal] = &[
    fight(75, "DRIVE THEM BACK"),
    run(0),
    fight(50, "DRIVE THEM BACK AGAIN"),
    run(1),
    fight(25, "WATCH THE DECK. DRIVE THEM BACK"),
    run(2),
    fight(0, "END IT BEFORE THE SHIP GOES"),
];

const fn fight(left: i32, order: &'static str) -> Goal {
    Goal { objective: Objective::Beat(left), order, rival: Some(0), mends: false, ..PLAIN }
}

const fn run(hall: usize) -> Goal {
    Goal { objective: Objective::Reach(HALLS[hall + 1].from - 14), order: "THE HALL IS GOING. GET OUT", ..PLAIN }
}

fn set_alight(world: &mut World) {
    let blaze = Blaze::new(&world.tuning);
    world.mission.as_mut().expect("just made").blaze = Some(blaze);
    world.hang_the_girders();
    world.light_the_blades();
}
