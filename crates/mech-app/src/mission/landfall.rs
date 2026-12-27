//! Landfall: how what the fortress stands on is broken, its guardian's armor, and how long its end is looked at.

use super::{PALE, SHOWN, Show, rival};
use crate::beacon;
use mech_sim::{FixtureKind, Objective};

pub(super) const SHOW: Show = Show {
    state: |now| {
        // Once one is broken it has been understood.
        let first = now.mission.left().is_some_and(|(all, left)| all == left);
        let said = match now.objective().filter(|_| first) {
            Some(Objective::Destroy(FixtureKind::Dynamo)) => "they open once they have struck, and a blade gets through any time",
            Some(Objective::Destroy(FixtureKind::Brace)) => "stand beside one as the light fires at you, or use a blade",
            _ => "",
        };
        (said.into(), PALE)
    },
    bar: |world| {
        let duel = world.mission.as_ref()?.goal().is_some_and(|goal| matches!(goal.objective, Objective::Beat(_)));
        duel.then(|| rival(world)).flatten()
    },
    tally: |now| format!("Guns silenced   {} of {}", now.mission.guns_silent(), now.mission.guns_down().1),
    moment: beacon::shot,
    ends: |sim| sim.world.light_falls().map(|_| beacon::ENDS),
    is_outside: beacon::is_outside,
    ..SHOWN
};
