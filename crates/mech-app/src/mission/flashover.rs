//! Flashover: the rival's armor, and how long the hall holds.

use super::{LOST, Now, PALE, SHOWN, Said, Show, clock, goals, rival};
use crate::candlemas;
use crate::radio::{call, script::flashover as lines};
use crate::sim::vec3;
use bevy::prelude::*;
use mech_sim::TICKS_PER_SECOND;

pub(super) const SHOW: Show = Show {
    par: 150,
    state: hall,
    bar: rival,
    marks: |now, me| match now.sim.world.next_door() {
        Some(at) => vec![vec3(at) + Vec3::Y * 9.0],
        None => goals(now, me),
    },
    moment: candlemas::shot,
    ends: |sim| sim.world.ship_goes().map(|_| candlemas::ENDS),
    is_outside: candlemas::is_outside,
    radio: &[
        call(|now| now.at(0, 0.0), lines::BEGINS),
        call(|now| now.at(0, 10.0), lines::WHY),
        call(|now| now.at(1, 0.0), lines::COME_ON),
        call(|now| now.at(2, 6.0), lines::SLEEPLESS),
        call(|now| now.at(3, 0.0), lines::SECOND_HALL_GOES),
        call(|now| now.at(4, 6.0), lines::YOU_TOO),
        call(|now| now.at(6, 4.5) && now.world.blaze().is_some_and(|blaze| blaze.torn == 0), lines::LAST_HALL),
        call(|now| now.world.blaze().is_some_and(|blaze| blaze.torn > 100), lines::OPENS).waits(4.0),
        call(|now| now.world.mechs[1].lost.any(), lines::LOSES_AN_ARM),
        call(|now| now.won(2.0), lines::WON).waits(15.0),
    ],
    ..SHOWN
};

/// How long the hall holds, whoever is winning.
fn hall(now: &Now) -> Said {
    let Some(blaze) = now.sim.world.blaze().filter(|blaze| blaze.going == 0 && !now.fresh) else { return default() };
    let left = blaze.left.div_ceil(TICKS_PER_SECOND as u32);
    let what = if blaze.is_last() { "the ship goes" } else { "the hall goes" };
    (format!("{what} in {}", clock(left)), if left <= 10 { LOST } else { PALE })
}
