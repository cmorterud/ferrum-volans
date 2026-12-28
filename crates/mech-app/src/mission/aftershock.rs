//! Aftershock: how far the fortress still is from the city, when to jump, and the way into it.

use super::{LOST, PALE, SHOWN, Show, goals};
use crate::ostinato;
use crate::radio::{call, script::aftershock as lines};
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
    radio: &[
        call(|now| now.at(0, 0.0), lines::BEGINS),
        call(|now| now.left(0, 2), lines::FIRST_LEG),
        call(|now| now.left(0, 1), lines::LAST_LEG),
        call(|now| now.at(1, 0.0), lines::ON_TOP),
        call(|now| now.at(2, 0.0), lines::THE_HATCH),
        call(|now| now.at(3, 0.0), lines::FURNACE),
        call(|now| now.at(4, 0.0), lines::GET_OUT),
        call(|now| now.won(4.0), lines::WON).waits(20.0),
    ],
    ..SHOWN
};
