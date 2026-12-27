//! Breakaway: how far the station is cut, where to cut next, and then the rival's armor.

use super::{LOST, PALE, SHOWN, Show, goals, rival};
use crate::halyard;
use crate::radio::{call, script::breakaway as lines};
use mech_sim::Objective;

pub(super) const SHOW: Show = Show {
    par: 180,
    state: |now| {
        let (said, soon) = halyard::says(&now.sim.world).unwrap_or_default();
        (said, if soon { LOST } else { PALE })
    },
    bar: rival,
    marks: |now, me| match now.objective() {
        Some(Objective::Sever(..)) => halyard::marks(&now.sim.world, me),
        _ => goals(now, me),
    },
    moment: halyard::shot,
    ends: |sim| sim.world.arm_goes().map(|_| halyard::ENDS),
    is_outside: halyard::is_outside,
    radio: &[
        call(|now| now.at(0, 0.0), lines::BEGINS),
        call(|now| now.at(0, 9.0), lines::ANNEKE_SEES),
        call(|now| now.at(1, 0.0), lines::NECK),
        call(|now| now.at(2, 0.0), lines::ADRIFT),
        call(|now| now.at(2, 12.0), lines::BOTH),
        call(|now| halyard::is_rolling(now.world), lines::ROLLS),
        call(|now| now.at(2, 0.0) && now.rival(0.5), lines::HURT),
        call(|now| now.won(1.0), lines::WON).waits(15.0),
    ],
    background: halyard::scenes,
    ..SHOWN
};
