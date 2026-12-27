//! Breakaway: how far the station is cut, where to cut next, and then the rival's armor.

use super::{LOST, PALE, SHOWN, Show, goals, rival};
use crate::halyard;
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
    background: halyard::scenes,
    ..SHOWN
};
