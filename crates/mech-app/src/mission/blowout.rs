//! Blowout: what the air is about to do to whoever is in it.

use super::{GOLD, LOST, PALE, SHOWN, Show, distance, goals, left};
use crate::outrush;
use crate::radio::{call, script::blowout as lines};
use crate::sim::{PLAYER, vec3};
use bevy::prelude::*;
use mech_sim::{Course, Objective, Stretch, Vow};

pub(super) const SHOW: Show = Show {
    par: 140,
    warns: |now| match outrush::warning(&now.sim.world) {
        Some((said, grave)) => (said, if grave { LOST } else { GOLD }),
        None => default(),
    },
    left: |now| match (now.objective(), now.sim.world.tower()) {
        (Some(Objective::Breach(Stretch::Ride)), Some(tower)) if tower.floats() => {
            (format!("{} to the rams", distance(tower.left_to_go().to_num())), PALE)
        }
        _ => left(now),
    },
    cries: |world| {
        let rides = world.mission.as_ref()?.goal()?.objective == Objective::Breach(Stretch::Ride);
        let tower = world.tower().filter(|tower| rides && tower.floats())?;
        // Said once, and from then on there is the mark.
        let new = matches!(tower.course, Course::Sails(since) if world.tick < since + 180);
        if tower.left_to_go() < 190 && tower.carries(PLAYER) {
            Some("HOLD ON")
        } else {
            (new && !tower.boarded).then_some("GET ON THE TOWER")
        }
    },
    marks: |now, me| match now.objective() {
        Some(Objective::Upwind(z)) => vec![Vec3::new(0.0, 40.0, z as f32)],
        Some(Objective::Breach(Stretch::Quiet)) => vec![Vec3::new(0.0, 60.0, -790.0)],
        // On top of it, for as long as nobody is there.
        Some(Objective::Breach(Stretch::Ride)) => {
            let tower = now.sim.world.tower().filter(|tower| tower.floats() && !tower.carries(PLAYER));
            tower.map(|tower| vec3(tower.top()) + Vec3::Y * 12.0).into_iter().collect()
        }
        Some(Objective::Breach(Stretch::Back)) => vec![Vec3::new(0.0, 40.0, -600.0)],
        _ => goals(now, me),
    },
    moment: outrush::shot,
    ends: |sim| outrush::is_closing(sim).then_some(outrush::ENDS),
    radio: &[
        call(|now| now.at(0, 1.0), lines::QUIET),
        call(|now| now.at(1, 3.0), lines::THE_WALL),
        call(|now| now.at(2, 0.0), lines::CABLES),
        call(|now| now.at(3, 0.0), lines::TWO_CUT),
        call(|now| now.rival(1.0), lines::PENITENT_COMES),
        call(|now| (0..now.world.mechs.len()).any(|mech| matches!(now.world.vow(mech), Some(Vow::Breaks(_)))), lines::DRAWS),
        // While the camera watches it fall.
        call(|now| now.at(5, 1.0), lines::TOWER_LOOSE),
        call(|now| now.at(5, 14.0), lines::RAMS),
        call(|now| now.beaten, lines::PENITENT_BEATEN),
        call(|now| now.won(3.0), lines::WON).waits(15.0),
    ],
    ..SHOWN
};
