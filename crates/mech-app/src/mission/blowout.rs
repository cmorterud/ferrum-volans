//! Blowout: what the air is about to do to whoever is in it.

use super::{GOLD, LOST, SHOWN, Show, goals};
use crate::outrush;
use crate::radio::{call, script::blowout as lines};
use bevy::prelude::*;
use mech_sim::{Objective, Vow};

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
    radio: &[
        call(|now| now.at(0, 3.0), lines::THE_WALL),
        call(|now| now.at(1, 0.0), lines::CABLES),
        call(|now| now.at(2, 0.0), lines::TWO_CUT),
        call(|now| now.rival(1.0), lines::PENITENT_COMES),
        call(|now| (0..now.world.mechs.len()).any(|mech| matches!(now.world.vow(mech), Some(Vow::Breaks(_)))), lines::DRAWS),
        call(|now| now.beaten, lines::PENITENT_BEATEN),
        call(|now| now.at(3, 0.0), lines::RAMS),
        call(|now| now.won(3.0), lines::WON).waits(15.0),
    ],
    ..SHOWN
};
