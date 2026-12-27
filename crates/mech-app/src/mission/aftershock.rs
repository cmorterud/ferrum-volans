//! Aftershock: how far the fortress still is from the city, when to jump and when to hide, and the way into it.

use super::{LOST, PALE, SHOWN, Show, goals, rival};
use crate::ostinato;
use crate::sim::vec3;
use bevy::prelude::*;
use mech_sim::{MawPhase, Objective, PropKind, World};

/// How many towers to hide behind have a mark.
const SHELTERS: usize = 2;

pub(super) const SHOW: Show = Show {
    state: |now| {
        let (said, soon) = ostinato::says(&now.sim.world);
        (said, if soon { LOST } else { PALE })
    },
    // What stands on the deck of a fortress when that heaves is thrown off.
    cries: |world| {
        let hides = matches!(gun(world), Some(MawPhase::Opens(_) | MawPhase::Warns(_)));
        let hides = hides.then_some("GET BEHIND A TOWER");
        ostinato::jump_now(world).then_some("JUMP").or(hides)
    },
    bar: rival,
    marks: |now, me| {
        // Where it is open.
        let opening = match now.objective() {
            Some(Objective::Enter) => 0,
            Some(Objective::GetClear) => 1,
            // Its joints are shut as long as its gun is out.
            Some(Objective::Destroy(_)) if gun(&now.sim.world).is_some() => return shelters(&now.sim.world, me),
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

/// What its main gun is doing, while it does something.
fn gun(world: &World) -> Option<MawPhase> {
    world.giant.as_ref().map(|giant| &giant.maw).filter(|maw| maw.is_out()).map(|maw| maw.phase)
}

/// The nearest towers that still stand.
fn shelters(world: &World, me: Vec3) -> Vec<Vec3> {
    let towers =
        world.arena.props().iter().zip(&world.props).filter(|(prop, state)| prop.kind == PropKind::Tower && !state.broken);
    let mut towers: Vec<Vec3> = towers.map(|(prop, _)| vec3(prop.solid.middle())).collect();
    towers.sort_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
    towers.truncate(SHELTERS);
    towers
}
