//! Breakaway: how far the station is cut, where to cut next, and then the rival's armor.

use super::{LOST, PALE, SHOWN, Show, goals, rival};
use crate::halyard;
use crate::radio::{self, call, script::breakaway as lines};
use crate::sound::Wish;
use mech_sim::{Objective, TICKS_PER_SECOND};

pub(super) const SHOW: Show = Show {
    par: 120,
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
        call(|now| now.at(0, 7.0), lines::ANNEKE_SEES),
        call(|now| now.at(1, 0.0), lines::NECK),
        call(|now| now.at(2, 0.0), lines::ADRIFT),
        call(|now| now.at(2, 17.0), lines::BOTH),
        call(|now| halyard::is_rolling(now.world), lines::ROLLS),
        call(|now| now.at(2, 0.0) && now.rival(0.5), lines::HURT),
        call(|now| now.won(1.0), lines::WON).waits(15.0),
    ],
    background: halyard::scenes,
    music,
    ..SHOWN
};

/// It comes in at full speed, and so does the music.
fn music(now: &radio::Scene) -> Wish {
    let (wish, world) = (Wish::NONE, now.world);
    let Some(rend) = world.rend() else { return wish };
    if let Some(ticks) = world.arm_goes() {
        return wish.strikes(halyard::GOES - ticks as f32 / TICKS_PER_SECOND as f32);
    }
    let next = rend.next_goes(&world.tuning).map(i64::from);
    let wish = wish.least(if now.mission.goal == 0 { 2.0 } else { 1.6 }).strikes_at(world, rend.parted);
    match rend.gone {
        // The whole arm rolls over with the first piece that goes.
        0 if rend.parted.is_some() => wish.strikes_in(next),
        0 => wish,
        1 => wish.strikes_in(halyard::rolls_since(world).map(|since| -i64::from(since))),
        _ => wish.least(2.9),
    }
}
