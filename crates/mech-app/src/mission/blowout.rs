//! Blowout: what the air is about to do to whoever is in it.

use super::{GOLD, LOST, SHOWN, Show, goals};
use crate::outrush;
use bevy::prelude::*;
use mech_sim::Objective;

pub(super) const SHOW: Show = Show {
    par: 110,
    warns: |now| match outrush::warning(&now.sim.world) {
        Some((said, grave)) => (said, if grave { LOST } else { GOLD }),
        None => default(),
    },
    marks: |now, me| match now.objective() {
        Some(Objective::Upwind(z)) => vec![Vec3::new(0.0, 40.0, z as f32)],
        _ => goals(now, me),
    },
    ends: |sim| outrush::is_closing(sim).then_some(outrush::ENDS),
    ..SHOWN
};
