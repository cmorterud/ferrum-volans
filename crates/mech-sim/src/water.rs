//! What the water does to a fight at the bottom of a sea.
//!
//! It takes speed, and it gives something back for that. Engines stay cool and fill up sooner, so that the next burst is
//! never far off. Hardly anything falls, so that up and down are as free as left and right. And what goes off in water
//! shoves all of that water along, so that a blast reaches much further than in the air.
//!
//! All of it is a share of a mech's own numbers. So the bots, the scripted pilot and the screens know it without having to
//! be told that they are under water.

use crate::arena::Arena;
use crate::loadout::Rig;
use crate::math::{Fp, fp_int, mul};
use crate::tuning::{Param, Tuning, param};

/// Which of the water's numbers counts for what.
const SHARES: &[(Param, &[Param])] = &[
    (param::water_walk, &[param::walk_speed]),
    (param::water_boost, &[param::boost_speed]),
    (param::water_push, &[param::walk_accel, param::boost_accel, param::air_accel, param::climb_accel, param::dash_turn]),
    (param::water_burst, &[param::quick_speed]),
    (param::water_stops, &[param::quick_brake, param::burn_coast_brake, param::air_brake, param::glide_brake]),
    (param::water_rest, &[param::quick_cooldown, param::vault_rest]),
    (param::water_costs, &[param::quick_cost, param::vault_cost, param::dash_drain]),
    (param::water_dash, &[param::dash_speed]),
    (param::water_burn, &[param::burn_speed]),
    (param::water_weight, &[param::gravity]),
    (param::water_sinks, &[param::fall_speed]),
    (param::water_rise, &[param::climb_speed, param::jump_speed]),
    (param::water_floats, &[param::climb_drain, param::hover_drain]),
    (param::water_cools, &[param::heat_cool, param::heat_glide]),
    (param::water_heat, &[param::heat_dash, param::heat_quick, param::heat_burn]),
    (param::water_fills, &[param::regen_ground, param::regen_boost, param::regen_air]),
];

/// `value`, in percent.
fn share(value: Fp, percent: Fp) -> Fp {
    mul(value, percent / 100)
}

impl Arena {
    /// A mech's own numbers as they are here. Anywhere but under water that is what they always are.
    pub(crate) fn soaked(&self, mut rig: Rig, tuning: &Tuning) -> Rig {
        if self.water {
            for (percent, what) in SHARES {
                let percent = percent.get(tuning);
                for param in *what {
                    let wet = share(param.get(&rig.body), percent);
                    param.set(&mut rig.body, wet);
                }
            }
        }
        rig
    }

    /// How far a blast reaches here that would reach so far in the air.
    pub(crate) fn blast_reach(&self, reach: Fp, tuning: &Tuning) -> Fp {
        if self.water { share(reach, tuning.water_blast).min(fp_int(400)) } else { reach }
    }
}
