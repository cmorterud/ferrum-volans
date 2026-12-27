//! Freefall: how far down it still is, how many of them are awake, and how much the rival can take before they leave.

use super::{Bar, GOLD, LOST, Now, PALE, SHOWN, Said, Show, goals};
use crate::bindings::Act;
use crate::freefall;
use bevy::prelude::*;
use mech_sim::{Objective, TICKS_PER_SECOND, World};

/// Seconds into the mission until which it says how a shell is steered.
const TEACHES: i32 = 17;

pub(super) const SHOW: Show = Show {
    state,
    bar: patience,
    tally: |now| {
        let troops = now.sim.world.battle.iter().flat_map(|battle| &battle.troops);
        let gone: Vec<bool> = troops.filter(|troop| troop.side == 1).map(|troop| !troop.alive()).collect();
        format!("Mechs wrecked   {} of {}", gone.iter().filter(|gone| **gone).count(), gone.len())
    },
    marks: |now, me| match now.objective() {
        Some(Objective::Wreck(_)) => freefall::marks(&now.sim.world, me),
        _ => goals(now, me),
    },
    moment: freefall::shot,
    ends: |sim| freefall::ends(&sim.world),
    ..SHOWN
};

/// How much the rival's armor can still lose before they have seen enough, once they are there.
fn patience(world: &World) -> Option<Bar> {
    let Objective::Beat(until) = world.mission.as_ref()?.goal()?.objective else { return None };
    let rival = world.mechs.get(1).filter(|rival| rival.alive())?;
    let share = rival.armor.to_num::<f32>() / world.tuning_of(1).armor_max.to_num::<f32>();
    let until = until as f32 / 100.0;
    Some(Bar { left: ((share - until) / (1.0 - until)).clamp(0.0, 1.0), whose: "", color: LOST, parted: false })
}

/// How many are awake, and before that what the keys do in the shell, since nothing of it is as in a fight.
fn state(now: &Now) -> Said {
    let world = &now.sim.world;
    let key = |act: Act, pad: &'static str| if now.controls.on_pad { pad } else { now.bindings.label(act).unwrap_or("?") };
    if world.can_break_out() {
        let height = world.mechs[0].position.y.to_num::<f32>();
        return (format!("{height:.0} m        {}   break out", key(Act::Jump, "LB")), GOLD);
    }
    if !world.in_the_shell() || world.tick > (TEACHES * TICKS_PER_SECOND) as u32 {
        let awake = freefall::awake(world);
        return (if awake > 0 { format!("{awake} awake") } else { default() }, if awake > 5 { GOLD } else { PALE });
    }
    let moves = if now.controls.on_pad { "left stick".into() } else { now.bindings.moves() };
    (format!("{moves}   steer        {}   jerk it aside", key(Act::Dash, "LT")), PALE)
}
