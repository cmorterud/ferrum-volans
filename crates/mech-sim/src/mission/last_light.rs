//! Last Light: the last duel, on the way down through the burning air, and the last order after it.
//!
//! How the fall goes is in `plunge.rs`.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::places::karman;
use crate::plunge::Plunge;

pub(super) const PLAN: Plan = Plan {
    name: "last-light",
    place: Place::Karman,
    goals: GOALS,
    start: (karman::START, 0),
    rival: (karman::RIVAL, 0x8000),
    ace: Ace::Volans,
    // The hardest there is. On hard the rival plays better, and doesn't hit any harder.
    counts: [110, 155, 155],
    begins: |world| world.mission.as_mut().expect("just made").plunge = Some(Plunge::new()),
    ..USUAL
};

/// Its two halves, the end of it, and what comes after.
const GOALS: &[Goal] = &[
    fight(50, "THEY STAND OPEN WHEN THEIR NEEDLES ARE OUT"),
    fight(8, "NO GUNS LEFT. FINISH IT WITH THE BLADE"),
    fight(0, "ONE LAST PASS. STRIKE AS YOU MEET"),
    Goal { objective: Objective::Choose, order: "THE WAR IS OVER", mends: false, ..PLAIN },
];

/// The turn between the halves mends the player, and nothing else does.
const fn fight(left: i32, order: &'static str) -> Goal {
    Goal { objective: Objective::Beat(left), order, rival: Some(0), mends: false, ..PLAIN }
}
