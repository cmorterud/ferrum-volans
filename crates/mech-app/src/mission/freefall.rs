//! Freefall: how far down it still is, how many of them are awake, and how much the rival can take before they leave.

use super::{Bar, GOLD, LOST, PALE, SHOWN, Show, goals};
use crate::freefall;
use mech_sim::{Objective, World};

pub(super) const SHOW: Show = Show {
    state: |now| {
        let (said, soon) = freefall::says(&now.sim.world).unwrap_or_default();
        (said, if soon { GOLD } else { PALE })
    },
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
