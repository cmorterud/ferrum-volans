//! Aftershock: how far the fortress still is from the city, when to jump, and the way into it.

use super::{LOST, PALE, SHOWN, Show, goals};
use crate::ostinato;
use crate::sim::vec3;
use mech_sim::Objective;

pub(super) const SHOW: Show = Show {
    par: 150,
    state: |now| {
        let (said, soon) = ostinato::says(&now.sim.world);
        (said, if soon { LOST } else { PALE })
    },
    // What stands on the deck of a fortress when that heaves is thrown off.
    cries: |world| ostinato::jump_now(world).then_some("JUMP"),
    marks: |now, me| {
        // Where it is open.
        let opening = match now.objective() {
            Some(Objective::Enter) => 0,
            Some(Objective::GetClear) => 1,
            _ => return goals(now, me),
        };
        now.sim.world.giant.iter().map(|giant| vec3(giant.openings()[opening])).collect()
    },
    moment: ostinato::shot,
    ends: |sim| {
        let (won, lost) = ostinato::ENDS;
        sim.world.giant_goes().map(|_| if sim.player().alive() { won } else { lost })
    },
    ..SHOWN
};
