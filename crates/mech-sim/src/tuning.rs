//! Every number that decides how a mech moves and fights, in one table, so that the game can list them,
//! change them while it runs and save them without naming each one again.

use crate::math::Fp;

/// One tunable number: what it is, how far it may go, and how to reach it in a [`Tuning`].
#[derive(Debug)]
pub struct Param {
    pub name: &'static str,
    /// What it belongs to: dash, water, movement, aim, weapons, parry, moving, props, walls, topple, ice, space, bot, levels, commit, grab, joust, limb, battle, kinds, cover, mission,
    /// blaze, gale, launch, rend, giant, drop, survival, plunge, stand, white, deep, gnomon or goals.
    pub group: &'static str,
    pub unit: &'static str,
    pub help: &'static str,
    pub min: Fp,
    pub max: Fp,
    /// What one press changes it by.
    pub step: Fp,
    get: fn(&Tuning) -> Fp,
    set: fn(&mut Tuning, Fp),
}

impl Param {
    pub fn get(&self, tuning: &Tuning) -> Fp {
        (self.get)(tuning)
    }

    /// Sets it, held within its range: the range is what the arithmetic is tested over.
    pub fn set(&self, tuning: &mut Tuning, value: Fp) {
        (self.set)(tuning, value.clamp(self.min, self.max));
    }
}

macro_rules! tuning {
    ($($group:ident { $($name:ident = $default:literal, $min:literal ..= $max:literal by $step:literal $unit:literal, $help:literal;)* })*) => {
        #[derive(Copy, Clone, Debug, PartialEq, Eq)]
        pub struct Tuning {
            $($(#[doc = $help] pub $name: Fp,)*)*
        }

        impl Default for Tuning {
            fn default() -> Self {
                Self { $($($name: Fp::lit($default),)*)* }
            }
        }

        impl Tuning {
            pub const PARAMS: &'static [Param] = &[$($(param::$name,)*)*];
        }

        /// Every parameter under its own name, for code that picks one out: a part that changes it.
        #[allow(non_upper_case_globals)]
        pub mod param {
            use super::{Fp, Param};

            $($(pub const $name: Param = Param {
                name: stringify!($name),
                group: stringify!($group),
                unit: $unit,
                help: $help,
                min: Fp::lit($min),
                max: Fp::lit($max),
                step: Fp::lit($step),
                get: |tuning| tuning.$name,
                set: |tuning, value| tuning.$name = value,
            };)*)*
        }
    };
}

tuning! {
    dash {
        dash_speed = "165", "10" ..= "400" by "5" "m/s", "Speed of a held dash, once its first burst is over";
        dash_turn = "150", "0" ..= "720" by "10" "deg/s", "How fast a held dash curves to where you push";
        dash_reverse = "900", "50" ..= "5000" by "50" "m/s2", "WEIGHT: how hard it throws itself round when you push the other way";
        dash_drain = "55", "0" ..= "300" by "1" "energy/s", "Cost of holding it, after what its first burst costs";
        dash_level = "12", "0" ..= "90" by "1" "deg", "VIEW: a dash goes where you look, but up to this far up or down it stays level. 90 is always level";
        dash_lift = "60", "0" ..= "500" by "5" "%", "VIEW: how much more energy a dash costs that goes straight up";
        vault_speed = "330", "100" ..= "800" by "10" "% of a jump", "UP: speed of the burst that a climb begins with, which is all there is of a tap";
        vault_time = "0.1167", "0.02" ..= "1" by "0.0167" "s", "UP: how long that burst holds its speed";
        vault_cost = "17", "0" ..= "100" by "1" "energy", "UP: what that burst costs";
        vault_rest = "0.5", "0" ..= "3" by "0.05" "s", "UP: from one burst to the next";
        vault_lands = "140", "50" ..= "500" by "5" "% of heavy_landing", "UP: how hard it has to land to have to recover, so that a tap doesn't end in that";
        vault_bot = "20", "0" ..= "100" by "5" "%", "UP: how often the bot dodges with one instead of a dash";
        rise_speed = "220", "50" ..= "600" by "10" "% of climb_speed", "UP: how fast it climbs with the button held";
        rise_accel = "250", "50" ..= "1000" by "10" "% of climb_accel", "UP: how hard the thrusters lift it then";
        rise_drain = "250", "0" ..= "1000" by "10" "% of climb_drain", "UP: what that costs";
        dash_upset = "260", "50" ..= "5000" by "10" "m/s", "AIM: a change of speed this big throws the aim off all the way. Higher is steadier";
        dash_sway = "60", "0" ..= "100" by "5" "% of all the way", "AIM: how far off it stays while a dash is held. Over 50 the lock slips";
        dash_spread = "7", "0" ..= "30" by "0.5" "deg", "AIM: how far shots stray when it is off all the way";
        dash_settle = "0.9", "0.05" ..= "5" by "0.05" "s", "AIM: from off all the way to steady again";
        chain_time = "0.55", "0.05" ..= "5" by "0.05" "s", "CHAIN: a full charge of the afterburner, wound up in a held dash";
        burn_tap = "73", "10" ..= "100" by "1" "% of full", "AFTERBURNER: speed of a tap. From there it grows with the charge, the more the longer it is held";
        burn_even = "50", "0" ..= "100" by "10" "%", "AFTERBURNER: how evenly a longer hold pays. At 100 each moment adds as much as the last, at 0 the end adds the most";
        burn_surge = "60", "0" ..= "100" by "5" "% faster", "SURGE: how much faster a full charge kicks off. It settles to burn_speed as it burns, and a tap has none of it";
        burst_window = "0.13", "0" ..= "1" by "0.0167" "s", "BURST: let go of a charge this soon after it is full, or half of that before, and the launch is a burst. 0 is never";
        burst_speed = "118", "100" ..= "200" by "1" "% of the usual", "BURST: how fast it launches";
        burst_time = "0.7", "0" ..= "5" by "0.1" "s", "BURST: how long it is that fast";
        burst_cost = "50", "0" ..= "100" by "5" "% of the usual", "BURST: what the launch costs";
        burst_bot = "50", "0" ..= "100" by "5" "%", "BURST: how often the bot gets it right";
        glide_from = "110", "80" ..= "400" by "5" "m/s", "GLIDE: pressing the afterburner's button again at this speed or faster cuts the engines and keeps the speed";
        glide_brake = "35", "0" ..= "500" by "5" "m/s2", "GLIDE: how fast the speed bleeds off. A third of that in space";
        glide_steer = "20", "0" ..= "360" by "5" "deg/s", "GLIDE: how far the stick can still bend its way";
        glide_fall = "35", "0" ..= "100" by "5" "% of gravity", "GLIDE: how hard it falls";
        glide_turn = "200", "100" ..= "500" by "10" "% of the usual", "GLIDE: how fast it turns to face where you look, and how fast its aim settles";
        glide_regen = "60", "0" ..= "500" by "2" "energy/s", "GLIDE: refill while the engines rest";
        glide_bot = "40", "0" ..= "100" by "5" "%", "GLIDE: how often the bot ends a launch with one";
        heat_dash = "20", "0" ..= "100" by "1" "% per s", "HEAT: what a held dash adds";
        heat_quick = "10", "0" ..= "50" by "1" "%", "HEAT: what the burst that a dash begins with adds";
        heat_burn = "34", "0" ..= "100" by "2" "% per s", "HEAT: what the afterburner adds";
        heat_cool = "18", "0" ..= "100" by "1" "% per s", "HEAT: what goes while the engines aren't burning";
        heat_glide = "35", "0" ..= "200" by "5" "% per s", "HEAT: what goes with the engines cut, and no launch being wound up";
        heat_hot = "60", "10" ..= "100" by "5" "%", "HEAT: from here on the engines run hot and push harder";
        heat_push = "15", "0" ..= "100" by "1" "%", "HEAT: how much harder that is, for dashes and the afterburner";
        blast_damage = "260", "0" ..= "2000" by "10" "armor", "EXHAUST: what a full launch does to whoever is right behind it";
        blast_impact = "55", "0" ..= "500" by "5" "impact", "EXHAUST: how far that goes toward a stagger";
        blast_push = "130", "0" ..= "400" by "5" "m/s", "EXHAUST: how hard that throws them back";
        blast_reach = "55", "0" ..= "200" by "5" "m", "EXHAUST: how far behind it is felt. Half of that behind a dash";
        blast_burn = "360", "0" ..= "2000" by "20" "armor/s", "EXHAUST: what the afterburner's flame does to whoever is in it";
        blast_shove = "80", "0" ..= "400" by "5" "m/s2", "EXHAUST: how hard the flame pushes them";
        blast_dash = "45", "0" ..= "200" by "5" "% of that", "EXHAUST: how strong the flame of a dash is";
        blast_hot = "40", "0" ..= "200" by "5" "%", "EXHAUST: how much stronger all of it is from hot engines";
        dash_bot = "45", "0" ..= "100" by "5" "%", "How often a dash of the bot's is a held one, and not a tap";
    }
    water {
        water_walk = "72", "10" ..= "200" by "1" "% of normal", "UNDER WATER: how fast it walks";
        water_boost = "65", "10" ..= "200" by "1" "% of normal", "UNDER WATER: how fast it skates and flies";
        water_push = "62", "10" ..= "200" by "1" "% of normal", "UNDER WATER: how hard its engines get it going, and how fast they turn it";
        water_burst = "94", "10" ..= "200" by "1" "% of normal", "UNDER WATER: speed of the burst that a dash begins with. It pushes off from the water itself";
        water_stops = "210", "10" ..= "500" by "5" "% of normal", "UNDER WATER: how hard the water stops that burst, and what is left of a launch";
        water_rest = "70", "10" ..= "200" by "5" "% of normal", "UNDER WATER: how long until the next burst";
        water_costs = "80", "0" ..= "200" by "5" "% of normal", "UNDER WATER: what bursts cost";
        water_dash = "74", "10" ..= "200" by "1" "% of normal", "UNDER WATER: speed of a held dash";
        water_burn = "78", "10" ..= "200" by "1" "% of normal", "UNDER WATER: speed of the afterburner, which tears a hole in the water and flies in that";
        water_weight = "24", "0" ..= "200" by "1" "% of normal", "UNDER WATER: how hard it is pulled down";
        water_sinks = "28", "1" ..= "200" by "1" "% of normal", "UNDER WATER: how fast it sinks at most";
        water_rise = "66", "10" ..= "200" by "1" "% of normal", "UNDER WATER: how fast it climbs";
        water_floats = "30", "0" ..= "200" by "5" "% of normal", "UNDER WATER: what climbing and hovering cost";
        water_cools = "300", "0" ..= "1000" by "10" "% of normal", "UNDER WATER: how fast the engines cool";
        water_heat = "45", "0" ..= "200" by "5" "% of normal", "UNDER WATER: how much heat they make";
        water_fills = "135", "10" ..= "500" by "5" "% of normal", "UNDER WATER: how fast the energy comes back, since the engines never run hot";
        water_blast = "160", "10" ..= "500" by "5" "% of normal", "UNDER WATER: how far a blast reaches";
    }
    movement {
        walk_speed = "22", "0" ..= "150" by "1" "m/s", "Top speed with boost off";
        walk_accel = "140", "10" ..= "2000" by "10" "m/s2", "How fast walking reaches top speed";
        boost_speed = "78", "10" ..= "250" by "2" "m/s", "Top speed with boost on";
        boost_accel = "185", "10" ..= "2000" by "10" "m/s2", "Boost pickup on the ground, and how hard it turns";
        boost_spool = "0.5", "0" ..= "2" by "0.05" "s", "WEIGHT: how long boost takes to build to full thrust";
        boost_kick = "35", "5" ..= "100" by "5" "% of thrust", "WEIGHT: how much thrust boost starts with";
        air_accel = "150", "10" ..= "2000" by "10" "m/s2", "The same in the air";
        ground_brake = "125", "10" ..= "2000" by "10" "m/s2", "Slowing on the ground with the stick let go";
        air_brake = "45", "0" ..= "2000" by "5" "m/s2", "Slowing in the air with the stick let go";
        quick_speed = "210", "10" ..= "400" by "5" "m/s", "DASH: speed of the burst it begins with, which is all there is of a tap";
        quick_windup = "0.05", "0" ..= "0.5" by "0.0167" "s", "WEIGHT: from the press of a dash to its burst";
        quick_time = "0.2", "0.02" ..= "1" by "0.0167" "s", "DASH: how long that burst holds its speed";
        quick_accel = "4000", "100" ..= "20000" by "250" "m/s2", "DASH: how fast the burst gets to speed";
        quick_brake = "520", "10" ..= "5000" by "20" "m/s2", "How fast its extra speed bleeds off after";
        quick_cooldown = "0.5", "0" ..= "3" by "0.05" "s", "DASH: from one to the next";
        quick_cost = "17", "0" ..= "100" by "1" "energy", "DASH: what the burst costs";
        burn_charge_time = "0.9", "0.05" ..= "5" by "0.05" "s", "AFTERBURNER: holding it this long is a full charge";
        burn_least_charge = "35", "0" ..= "100" by "5" "% of full", "AFTERBURNER: let go sooner and it waits for this much";
        burn_brace_speed = "14", "0" ..= "100" by "2" "m/s", "AFTERBURNER: top speed while charging";
        burn_brace_brake = "130", "10" ..= "2000" by "10" "m/s2", "AFTERBURNER: how hard charging digs in";
        burn_speed = "400", "50" ..= "900" by "10" "m/s", "AFTERBURNER: speed on a full charge";
        burn_accel = "2400", "50" ..= "10000" by "50" "m/s2", "AFTERBURNER: how hard the launch kicks";
        burn_time = "1.3", "0.1" ..= "6" by "0.1" "s", "AFTERBURNER: how long a full charge burns";
        burn_weakest = "55", "10" ..= "100" by "5" "% of full", "AFTERBURNER: how long an empty charge burns";
        burn_turn = "70", "0" ..= "720" by "5" "deg/s", "AFTERBURNER: how fast it steers to the aim";
        burn_coast_brake = "150", "10" ..= "2000" by "10" "m/s2", "AFTERBURNER: how fast the speed bleeds off after, and after a held dash";
        burn_cost = "40", "0" ..= "100" by "2" "energy", "AFTERBURNER: what a launch costs";
        jump_speed = "38", "0" ..= "150" by "1" "m/s", "Upward speed of a jump";
        climb_delay = "0.18", "0" ..= "1" by "0.02" "s", "From a jump to the thrusters lifting, with jump held";
        climb_speed = "46", "0" ..= "150" by "2" "m/s", "Top speed going up on thrusters";
        climb_accel = "130", "10" ..= "1000" by "10" "m/s2", "How hard the thrusters lift";
        climb_drain = "19", "0" ..= "200" by "1" "energy/s", "Cost of going up";
        hover_accel = "190", "10" ..= "1000" by "10" "m/s2", "How fast a hover stops a fall";
        hover_drain = "7", "0" ..= "200" by "1" "energy/s", "Cost of hovering";
        air_boost_drain = "5", "0" ..= "200" by "1" "energy/s", "What boosting in the air takes off the refill there";
        gravity = "62", "0" ..= "300" by "2" "m/s2", "Pull downward";
        fall_speed = "95", "5" ..= "250" by "5" "m/s", "Fastest fall";
        heavy_landing = "50", "0" ..= "250" by "5" "m/s", "WEIGHT: landing faster than this makes the mech recover";
        landing_time = "0.3", "0" ..= "2" by "0.05" "s", "WEIGHT: how long that recovery takes (a dash cuts it short)";
        landing_grip = "30", "0" ..= "100" by "5" "% of normal", "WEIGHT: how well it moves off while recovering";
        energy_max = "200", "10" ..= "1000" by "10" "energy", "A full tank";
        regen_delay = "0.4", "0" ..= "3" by "0.05" "s", "From the last spend to refilling";
        regen_ground = "124", "0" ..= "500" by "2" "energy/s", "Refill standing or walking";
        regen_boost = "68", "0" ..= "500" by "2" "energy/s", "Refill boosting along the ground";
        regen_air = "60", "0" ..= "500" by "1" "energy/s", "Refill in the air, unless it climbs or hovers";
        burnout_until = "45", "0" ..= "100" by "5" "% of tank", "An emptied tank locks the thrusters until this full";
        turn_speed = "420", "30" ..= "3000" by "30" "deg/s", "How fast the body turns to the aim";
        step_height = "2.5", "0" ..= "8" by "0.5" "m", "Ledges this low are walked straight over";
    }
    aim {
        aim_up = "55", "10" ..= "90" by "1" "deg", "How steeply up it can point its guns";
        aim_down = "80", "10" ..= "90" by "1" "deg", "How steeply down in the air, and any way in open space";
        aim_down_ground = "45", "10" ..= "90" by "1" "deg", "How steeply down on its feet";
    }
    weapons {
        lock_range = "900", "50" ..= "2000" by "50" "m", "How far off a target can be locked";
        lock_cone = "16", "2" ..= "60" by "1" "deg", "How far from the middle of the view it can be";
        lock_time = "0.5", "0" ..= "5" by "0.05" "s", "How long a lock takes";
        cannon_damage = "270", "0" ..= "2000" by "10" "armor", "LASER CANNON: damage";
        cannon_speed = "1400", "50" ..= "3000" by "50" "m/s", "LASER CANNON: speed of the bolt";
        cannon_reload = "1.5", "0.05" ..= "10" by "0.05" "s", "LASER CANNON: from one shot to the next";
        cannon_windup = "0.4", "0" ..= "3" by "0.05" "s", "LASER CANNON: it glows this long before it fires, which is the warning";
        cannon_flash = "0.15", "0" ..= "2" by "0.0167" "s", "LASER CANNON: how long before that it flashes and holds its aim. This is the time to dodge";
        cannon_impact = "40", "0" ..= "500" by "2" "impact", "LASER CANNON: how far one hit goes toward a stagger";
        cannon_push = "34", "0" ..= "200" by "2" "m/s", "LASER CANNON: how hard a hit shoves the target";
        cannon_recoil = "16", "0" ..= "200" by "2" "m/s", "LASER CANNON: how hard a shot shoves the shooter";
        missile_count = "16", "1" ..= "64" by "1" "", "MISSILES: how many in a barrage";
        missile_gap = "0.0334", "0" ..= "0.5" by "0.0167" "s", "MISSILES: from one to the next in a barrage";
        missile_reload = "4.5", "0.1" ..= "30" by "0.1" "s", "MISSILES: from one barrage to the next";
        missile_damage = "34", "0" ..= "1000" by "2" "armor", "MISSILES: damage of each";
        missile_impact = "9", "0" ..= "500" by "1" "impact", "MISSILES: how far each goes toward a stagger";
        missile_push = "5", "0" ..= "200" by "1" "m/s", "MISSILES: how hard each shoves the target";
        missile_speed = "250", "20" ..= "1000" by "10" "m/s", "MISSILES: top speed";
        missile_accel = "420", "10" ..= "5000" by "20" "m/s2", "MISSILES: how fast they get there";
        missile_fan = "0.3", "0" ..= "3" by "0.05" "s", "MISSILES: how long they fan out before they home";
        missile_turn = "190", "0" ..= "720" by "5" "deg/s", "MISSILES: how fast they turn on the way in";
        missile_last = "150", "0" ..= "1000" by "10" "m", "MISSILES: this near they commit, and turn no faster than below";
        missile_last_turn = "50", "0" ..= "720" by "5" "deg/s", "MISSILES: how fast they turn at the end. Lower is easier to dodge";
        missile_life = "6", "0.5" ..= "20" by "0.5" "s", "MISSILES: how long they fly";
        missile_blast = "10", "0" ..= "60" by "1" "m", "MISSILES: reach of a blast on a wall or the ground";
        plasma_windup = "0.6", "0" ..= "3" by "0.05" "s", "PLASMA: it gathers this long before it leaves, which is the warning";
        plasma_flash = "0.1", "0" ..= "2" by "0.0167" "s", "PLASMA: how long before that it flashes and holds its aim. This is the time to dodge";
        plasma_reload = "2.8", "0.1" ..= "30" by "0.1" "s", "PLASMA: from one shot to the next";
        plasma_speed = "700", "10" ..= "3000" by "20" "m/s", "PLASMA: how fast it leaves. Lower is easier to dodge";
        plasma_size = "3", "0.5" ..= "12" by "0.5" "m", "PLASMA: half its width";
        plasma_damage = "360", "0" ..= "2000" by "10" "armor", "PLASMA: damage";
        plasma_melts = "290", "100" ..= "600" by "10" "% of that", "PLASMA: damage to guns, generators and whatever else is built into a place";
        plasma_impact = "50", "0" ..= "500" by "2" "impact", "PLASMA: how far it goes toward a stagger";
        plasma_push = "40", "0" ..= "200" by "2" "m/s", "PLASMA: how hard it shoves the target";
        plasma_recoil = "8", "0" ..= "200" by "2" "m/s", "PLASMA: how hard a shot shoves the shooter";
        plasma_blast = "16", "0" ..= "80" by "1" "m", "PLASMA: how far it reaches where it bursts";
        rotary_rounds = "26", "1" ..= "200" by "1" "", "ROTARY CANNON: rounds in a drum";
        rotary_gap = "0.0834", "0.0167" ..= "1" by "0.0167" "s", "ROTARY CANNON: from one round to the next";
        rotary_windup = "0.6", "0" ..= "3" by "0.05" "s", "ROTARY CANNON: how long it spins up before the first round";
        rotary_reload = "4", "0.1" ..= "30" by "0.1" "s", "ROTARY CANNON: from starting on one drum to the next one being in";
        rotary_speed = "950", "50" ..= "3000" by "50" "m/s", "ROTARY CANNON: speed of a round";
        rotary_turn = "22", "0" ..= "720" by "1" "deg/s", "ROTARY CANNON: how fast the stream follows the aim. Lower is easier to outrun";
        rotary_spread = "0.7", "0" ..= "15" by "0.1" "deg", "ROTARY CANNON: how far off its line a round can go";
        rotary_damage = "84", "0" ..= "1000" by "2" "armor", "ROTARY CANNON: damage of each round";
        rotary_impact = "6", "0" ..= "500" by "1" "impact", "ROTARY CANNON: how far each goes toward a stagger";
        rotary_push = "4", "0" ..= "200" by "1" "m/s", "ROTARY CANNON: how hard each shoves the target";
        rotary_recoil = "1.5", "0" ..= "200" by "0.5" "m/s", "ROTARY CANNON: how hard each shoves the shooter";
        shell_reload = "2.4", "0.05" ..= "30" by "0.05" "s", "SHELL CANNON: from one shell to the next";
        shell_windup = "0.5", "0" ..= "3" by "0.05" "s", "SHELL CANNON: its barrel glows this long before it fires, which is the warning";
        shell_flash = "0.15", "0" ..= "2" by "0.0167" "s", "SHELL CANNON: how long before that it flashes and holds its aim. This is the time to dodge";
        shell_speed = "640", "50" ..= "3000" by "20" "m/s", "SHELL CANNON: speed of the shell";
        shell_damage = "520", "0" ..= "2000" by "10" "armor", "SHELL CANNON: damage";
        shell_impact = "62", "0" ..= "500" by "2" "impact", "SHELL CANNON: how far one hit goes toward a stagger";
        shell_push = "60", "0" ..= "200" by "2" "m/s", "SHELL CANNON: how hard a hit shoves the target";
        shell_recoil = "38", "0" ..= "200" by "2" "m/s", "SHELL CANNON: how hard a shot shoves the shooter";
        shell_blast = "18", "0" ..= "60" by "1" "m", "SHELL CANNON: reach of a blast on a wall or the ground";
        armor_max = "2400", "50" ..= "20000" by "50" "armor", "What a mech takes before it is destroyed";
        stagger_limit = "100", "10" ..= "2000" by "5" "impact", "Impact that staggers a mech";
        stagger_fade = "24", "0" ..= "500" by "2" "impact/s", "How fast impact wears off";
        stagger_time = "1.1", "0" ..= "5" by "0.05" "s", "How long a stagger lasts. A dash still works";
        respawn_time = "3.5", "0.5" ..= "30" by "0.5" "s", "From being destroyed to starting again";
    }
    beam {
        beam_charge = "1.1", "0" ..= "5" by "0.05" "s", "BEAM CANNON: held this long, it fires. This is the warning";
        beam_burn = "2", "0.1" ..= "10" by "0.1" "s", "BEAM CANNON: how long it burns if it is held";
        beam_vent = "6", "0.1" ..= "30" by "0.1" "s", "BEAM CANNON: how long it cools after a whole burn, and less after a shorter one";
        beam_damage = "40", "0" ..= "1000" by "2" "armor", "BEAM CANNON: damage, 12 times a second";
        beam_impact = "7", "0" ..= "500" by "1" "impact", "BEAM CANNON: how far each of those goes toward a stagger";
        beam_push = "3", "0" ..= "200" by "1" "m/s", "BEAM CANNON: how hard each of those shoves the target";
        beam_turn = "16", "0" ..= "720" by "1" "deg/s", "BEAM CANNON: how fast it swings to the aim. Lower is easier to dodge";
        beam_size = "3", "0.5" ..= "20" by "0.2" "m", "BEAM CANNON: half as wide as it is. Over 4 it breaks all that it reaches to each side, too";
        beam_reach = "1400", "50" ..= "2000" by "50" "m", "BEAM CANNON: how far it reaches";
        beam_brace = "55", "5" ..= "100" by "5" "% of normal", "BEAM CANNON: how fast the shooter still moves";
        beam_recoil = "50", "0" ..= "500" by "5" "m/s2", "BEAM CANNON: how hard it pushes the shooter back";
    }
    coil {
        coil_wind = "3", "0.2" ..= "15" by "0.1" "s", "COIL: held this long, all of it is wound. It waits like that";
        coil_fuse = "0.3", "0" ..= "3" by "0.05" "s", "COIL: from letting go to the beam. This is the warning";
        coil_burn = "2.6", "0.1" ..= "10" by "0.1" "s", "COIL: how long the beam burns if all of it was wound";
        coil_vent = "5", "0.1" ..= "30" by "0.1" "s", "COIL: how long it cools after that, and less if less was wound";
        coil_damage = "56", "0" ..= "1000" by "2" "armor", "COIL: damage, 12 times a second";
        coil_impact = "9", "0" ..= "500" by "1" "impact", "COIL: how far each of those goes toward a stagger";
        coil_push = "5", "0" ..= "200" by "1" "m/s", "COIL: how hard each of those shoves the target";
        coil_turn = "16", "0" ..= "720" by "1" "deg/s", "COIL: how fast the beam swings to the aim. Lower is easier to dodge";
        coil_reach = "1800", "50" ..= "2000" by "50" "m", "COIL: how far it reaches";
        coil_brace = "70", "5" ..= "100" by "5" "% of normal", "COIL: how fast the shooter still moves";
        coil_recoil = "80", "0" ..= "500" by "5" "m/s2", "COIL: how hard it pushes the shooter back";
    }
    hammer {
        hammer_draw = "0.8", "0.1" ..= "5" by "0.05" "s", "HAMMERS: held this long, the springs are drawn all the way. They wait like that";
        hammer_leap = "0.42", "0.05" ..= "3" by "0.02" "s", "HAMMERS: how long the leap lasts if nobody is in the way";
        hammer_speed = "290", "20" ..= "800" by "10" "m/s", "HAMMERS: how fast it leaps with the springs drawn all the way";
        hammer_turn = "110", "0" ..= "720" by "10" "deg/s", "HAMMERS: how fast the leap bends after its target. Lower is easier to dodge";
        hammer_seeks = "170", "10" ..= "600" by "10" "m", "HAMMERS: a locked target this near is leapt at";
        hammer_reach = "42", "5" ..= "300" by "1" "m", "HAMMERS: how far in front of them the air bursts";
        hammer_arc = "95", "10" ..= "360" by "5" "deg", "HAMMERS: how wide it bursts";
        hammer_damage = "560", "0" ..= "3000" by "10" "armor", "HAMMERS: damage of both, close by";
        hammer_impact = "85", "0" ..= "500" by "5" "impact", "HAMMERS: how far that goes toward a stagger";
        hammer_push = "110", "0" ..= "400" by "5" "m/s", "HAMMERS: how hard it throws its target";
        hammer_reload = "1.7", "0.1" ..= "30" by "0.1" "s", "HAMMERS: from one strike until they can be drawn again";
    }
    flares {
        flare_count = "12", "2" ..= "60" by "2" "", "FLARES: how many in a salvo";
        flare_gap = "0.07", "0" ..= "1" by "0.01" "s", "FLARES: from one pair to the next";
        flare_reload = "14", "1" ..= "60" by "1" "s", "FLARES: from one salvo to the next";
        flare_speed = "230", "10" ..= "600" by "10" "m/s", "FLARES: how fast they leave the back";
        flare_burn = "3.2", "0.5" ..= "15" by "0.1" "s", "FLARES: how long each burns";
        flare_fools = "65", "0" ..= "100" by "5" "% of missiles", "FLARES: how many missiles go after them. The rest must be dodged";
    }
    scatter {
        scatter_slugs = "14", "1" ..= "40" by "1" "", "SCATTER CANNON: slugs in one shot";
        scatter_spread = "6", "0" ..= "30" by "0.5" "deg", "SCATTER CANNON: how far off its line a slug can go";
        scatter_reload = "2.4", "0.1" ..= "30" by "0.1" "s", "SCATTER CANNON: from one shot to the next";
        scatter_windup = "0.4", "0" ..= "3" by "0.05" "s", "SCATTER CANNON: its shutters open and it glows this long before it fires, which is the warning";
        scatter_flash = "0.2", "0" ..= "2" by "0.0167" "s", "SCATTER CANNON: how long before that it flashes and holds its aim. This is the time to dodge";
        scatter_speed = "800", "50" ..= "3000" by "20" "m/s", "SCATTER CANNON: speed of the slugs";
        scatter_damage = "80", "0" ..= "1000" by "2" "armor", "SCATTER CANNON: damage of each slug";
        scatter_impact = "8", "0" ..= "500" by "1" "impact", "SCATTER CANNON: how far each goes toward a stagger";
        scatter_push = "7", "0" ..= "200" by "1" "m/s", "SCATTER CANNON: how hard each shoves the target";
        scatter_recoil = "44", "0" ..= "200" by "2" "m/s", "SCATTER CANNON: how hard a shot shoves the shooter";
    }
    bolts {
        scatter_light = "0", "0" ..= "1" by "1" "", "SCATTER CANNON: 1 makes its slugs bolts of light";
    }
    volley {
        volley_count = "40", "2" ..= "100" by "2" "", "ROCKETS: how many in all";
        volley_gap = "0.0167", "0.0167" ..= "1" by "0.0167" "s", "ROCKETS: from one to the next";
        volley_reload = "8", "0.5" ..= "30" by "0.5" "s", "ROCKETS: from one volley to the next";
        volley_windup = "0.5", "0" ..= "3" by "0.05" "s", "ROCKETS: the tubes glow this long before the first volley, which is the warning";
        volley_flash = "0.25", "0" ..= "2" by "0.0167" "s", "ROCKETS: how long before each volley they flash and hold their aim. This is the time to dodge";
        volley_rolls = "4", "1" ..= "20" by "1" "", "ROCKETS: how many volleys they come in";
        volley_rest = "0.6", "0" ..= "5" by "0.05" "s", "ROCKETS: from one of those to the next";
        volley_speed = "600", "20" ..= "1500" by "10" "m/s", "ROCKETS: how fast they fly";
        volley_spread = "2", "0" ..= "20" by "0.1" "deg", "ROCKETS: how far off its line each can go";
        volley_damage = "60", "0" ..= "1000" by "2" "armor", "ROCKETS: damage of each";
        volley_impact = "6", "0" ..= "500" by "1" "impact", "ROCKETS: how far each goes toward a stagger";
        volley_push = "5", "0" ..= "200" by "1" "m/s", "ROCKETS: how hard each shoves the target";
        volley_blast = "11", "0" ..= "60" by "1" "m", "ROCKETS: reach of a blast on a wall or the ground";
    }
    salvo {
        shell_count = "1", "1" ..= "12" by "1" "", "SHELL CANNON: barrels that fire one after another on one pull";
        shell_gap = "0.5", "0.0167" ..= "2" by "0.0167" "s", "SHELL CANNON: from one barrel to the next";
    }
    mortar {
        mortar_count = "8", "1" ..= "40" by "1" "", "MORTARS: shells in a salvo";
        mortar_gap = "0.18", "0.0167" ..= "2" by "0.0167" "s", "MORTARS: from one to the next";
        mortar_reload = "9", "0.5" ..= "60" by "0.5" "s", "MORTARS: from one salvo to the next";
        mortar_fall = "1.6", "0.4" ..= "6" by "0.1" "s", "MORTARS: from a place being marked to the shell landing on it. This is the warning";
        mortar_scatter = "20", "0" ..= "120" by "2" "m", "MORTARS: how far from the target a place can be";
        mortar_ranks = "0", "0" ..= "120" by "2" "m", "MORTARS: how far apart two files of shells are that come down all along both sides of the way to the target. At 0 they come down round it";
        mortar_rally = "0", "0" ..= "200" by "5" "%", "STANDARDS: how much sooner light mechs near them load, while they are up";
        mortar_rally_reach = "160", "0" ..= "600" by "10" "m", "STANDARDS: how near is near";
        mortar_damage = "360", "0" ..= "2000" by "10" "armor", "MORTARS: damage in the middle of the blast";
        mortar_impact = "55", "0" ..= "500" by "1" "impact", "MORTARS: how far that goes toward a stagger";
        mortar_push = "60", "0" ..= "200" by "2" "m/s", "MORTARS: how hard that shoves the target";
        mortar_blast = "26", "0" ..= "80" by "1" "m", "MORTARS: reach of the blast";
    }
    cluster {
        cluster_reload = "3.4", "0.1" ..= "30" by "0.1" "s", "CLUSTER SHELL: from one shell to the next";
        cluster_speed = "560", "50" ..= "3000" by "20" "m/s", "CLUSTER SHELL: speed of the shell";
        cluster_height = "40", "5" ..= "200" by "1" "m", "CLUSTER SHELL: how high over the target it opens";
        cluster_count = "22", "1" ..= "60" by "1" "", "CLUSTER SHELL: bomblets in it";
        cluster_spread = "34", "0" ..= "200" by "2" "m/s", "CLUSTER SHELL: how fast they fly apart";
        cluster_damage = "110", "0" ..= "1000" by "2" "armor", "CLUSTER SHELL: damage of each bomblet";
        cluster_impact = "14", "0" ..= "500" by "1" "impact", "CLUSTER SHELL: how far each goes toward a stagger";
        cluster_push = "9", "0" ..= "200" by "1" "m/s", "CLUSTER SHELL: how hard each shoves the target";
        cluster_blast = "12", "0" ..= "60" by "1" "m", "CLUSTER SHELL: reach of each blast";
        cluster_recoil = "26", "0" ..= "200" by "2" "m/s", "CLUSTER SHELL: how hard a shot shoves the shooter";
    }
    drone {
        drone_count = "6", "1" ..= "24" by "1" "", "DRONES: in a pack";
        drone_reload = "20", "0.5" ..= "120" by "0.5" "s", "DRONES: from one pack to the next";
        drone_gap = "0.12", "0" ..= "2" by "0.02" "s", "DRONES: from one leaving the rack to the next";
        drone_life = "12", "0.5" ..= "120" by "0.5" "s", "DRONES: how long they fly";
        drone_armor = "80", "1" ..= "2000" by "5" "armor", "DRONES: what one takes before it is destroyed";
        drone_speed = "105", "10" ..= "500" by "5" "m/s", "DRONES: top speed. A mech that is faster gets away from them";
        drone_thrust = "150", "5" ..= "1000" by "5" "m/s2", "DRONES: how hard they turn and speed up";
        drone_circle = "50", "5" ..= "200" by "1" "m", "DRONES: how far from the target they circle";
        drone_fire = "2.7", "0.5" ..= "20" by "0.1" "s", "DRONES: from one volley of the pack to the next";
        drone_row = "1.1", "0" ..= "5" by "0.05" "s", "DRONES: how long before that they fly into a row and light their sights. This is the warning";
        drone_flash = "0.3", "0" ..= "3" by "0.0167" "s", "DRONES: how long before that they flash and hold their aim. This is the time to dodge";
        drone_bolt = "600", "20" ..= "3000" by "20" "m/s", "DRONES: speed of a shot";
        drone_spread = "1", "0" ..= "20" by "0.25" "deg", "DRONES: how far a shot strays";
        drone_damage = "62", "0" ..= "1000" by "1" "armor", "DRONES: damage of a shot";
        drone_impact = "8", "0" ..= "500" by "1" "impact", "DRONES: how far that goes toward a stagger";
    }
    ward {
        ward_time = "3", "0.1" ..= "20" by "0.1" "s", "SHIELD: the longest it stays up";
        ward_reload = "7", "0.1" ..= "60" by "0.1" "s", "SHIELD: from putting it up to when it can go up again";
        ward_most = "900", "0" ..= "10000" by "50" "armor", "SHIELD: the most damage it throws back. It swallows more than that";
        ward_least = "150", "0" ..= "5000" by "10" "armor", "SHIELD: damage of the wave if nothing was swallowed";
        ward_impact = "25", "0" ..= "500" by "1" "impact", "SHIELD: how far the wave goes toward a stagger, and a tenth of what it swallowed";
        ward_push = "70", "0" ..= "200" by "2" "m/s", "SHIELD: how hard the wave shoves the target";
        ward_speed = "430", "20" ..= "3000" by "10" "m/s", "SHIELD: speed of the wave";
        ward_recoil = "30", "0" ..= "200" by "2" "m/s", "SHIELD: how hard the wave shoves the shooter";
    }
    guard {
        guard_most = "900", "50" ..= "10000" by "50" "armor", "GUARD: how much damage it takes on itself before it breaks";
        guard_through = "30", "0" ..= "100" by "5" "%", "GUARD: how much of each hit gets through it";
        guard_mends = "6", "0.5" ..= "60" by "0.5" "s", "GUARD: how long it takes to mend from nothing, while it is down";
        guard_gone = "5", "0.5" ..= "60" by "0.5" "s", "GUARD: how long it is gone once it broke";
        guard_moment = "0.22", "0" ..= "1" by "0.02" "s", "GUARD: how long after it is raised it takes everything for nothing";
        guard_again = "0.9", "0" ..= "5" by "0.05" "s", "GUARD: how long it has to be down before there is such a moment again";
        guard_bite = "100", "0.5" ..= "100" by "0.5" "% of guard_most", "GUARD: the most that one bite of a beam wider than 8 m wears away, 12 times a second. 100: all that it does";
        guard_stands = "6", "4" ..= "20" by "0.5" "m", "GUARD: how far before its mech it stands. What it stops ends there";
        guard_wide = "0", "0" ..= "20" by "0.5" "m", "GUARD: how far to each side it is a wall, and stops what would miss its mech, too. 0: it is no wider than that";
        guard_gap = "0", "0" ..= "3" by "0.05" "s", "GUARD: how long after a shot of the gun behind it its seam stays open. It opens when that glows, and stops nothing meanwhile. 0: it has none";
        guard_fires = "0", "0" ..= "1" by "1" "", "GUARD: 1 lets the other hand fire from behind it";
    }
    rifle {
        rifle_windup = "0.52", "0" ..= "3" by "0.02" "s", "RIFLE: it glows this long before it fires, which is the warning";
        rifle_flash = "0.4", "0" ..= "2" by "0.0167" "s", "RIFLE: how long before that it flashes and holds its aim. This is the time to dodge";
        rifle_reload = "1.2", "0.05" ..= "10" by "0.05" "s", "RIFLE: from one shot to the next";
        rifle_damage = "400", "0" ..= "3000" by "10" "armor", "RIFLE: damage to everybody on the line";
        rifle_impact = "60", "0" ..= "500" by "2" "impact", "RIFLE: how far that goes toward a stagger";
        rifle_push = "40", "0" ..= "200" by "2" "m/s", "RIFLE: how hard it shoves them";
        rifle_recoil = "18", "0" ..= "200" by "2" "m/s", "RIFLE: how hard a shot shoves the shooter, and twice that if it was steady";
        rifle_reach = "900", "50" ..= "4000" by "50" "m", "RIFLE: how far it reaches";
        rifle_far = "2200", "50" ..= "4000" by "50" "m", "RIFLE: how far if it was held steady";
        rifle_sharp = "175", "100" ..= "500" by "5" "%", "RIFLE: how much of its damage it does then";
    }
    swell {
        swell_charge = "2.2", "0.1" ..= "10" by "0.1" "s", "GREAT CANNON: held this long, no more goes in. It waits like that";
        swell_hurry = "190", "100" ..= "500" by "5" "%", "GREAT CANNON: how fast it charges once its mech is braced";
        swell_burden = "80", "5" ..= "100" by "5" "% of normal", "GREAT CANNON: how fast its mech still moves while it charges";
        swell_fuse = "0.3", "0" ..= "3" by "0.05" "s", "GREAT CANNON: from letting go to the beam. This is the warning";
        swell_flash = "0.25", "0" ..= "2" by "0.0167" "s", "GREAT CANNON: how long before that it flashes and holds its aim";
        swell_burn = "1.8", "0.1" ..= "10" by "0.1" "s", "GREAT CANNON: how long the beam burns if it was full";
        swell_reload = "0.8", "0.05" ..= "10" by "0.05" "s", "GREAT CANNON: from the end of the beam to when it can charge again";
        swell_size = "14", "0.5" ..= "20" by "0.5" "m", "GREAT CANNON: half as wide as the beam is if it was full";
        swell_reach = "1400", "50" ..= "2000" by "50" "m", "GREAT CANNON: how far the beam reaches";
        swell_turn = "17", "0" ..= "720" by "1" "deg/s", "GREAT CANNON: how fast the beam swings to the aim. Lower is easier to dodge";
        swell_damage = "140", "0" ..= "1000" by "2" "armor", "GREAT CANNON: damage, 12 times a second";
        swell_impact = "18", "0" ..= "500" by "1" "impact", "GREAT CANNON: how far each of those goes toward a stagger";
        swell_push = "7", "0" ..= "200" by "1" "m/s", "GREAT CANNON: how hard each of those shoves the target";
        swell_brace = "50", "5" ..= "100" by "5" "% of normal", "GREAT CANNON: how fast its mech still moves while the beam burns";
        swell_recoil = "70", "0" ..= "500" by "5" "m/s2", "GREAT CANNON: how hard the beam pushes the shooter back";
    }
    brace {
        brace_settle = "0.8", "0" ..= "5" by "0.05" "s", "BRACE: how long it takes until the gun is the better for it";
        brace_speed = "45", "0" ..= "100" by "5" "% of normal", "BRACE: how fast its mech still moves";
        brace_sees = "100", "50" ..= "400" by "5" "%", "BRACE: how far off it can lock on then";
    }
    cores {
        core_need = "2200", "50" ..= "20000" by "50" "armor", "CORE: damage dealt and taken, together, that fills it";
        flood_time = "8", "0.5" ..= "60" by "0.5" "s", "FLOODTIDE: how long the energy doesn't run dry, and the engines give more than they should";
        flood_speed = "130", "100" ..= "300" by "5" "% of the usual", "FLOODTIDE: how fast it boosts, climbs and dashes then";
        flood_load = "50", "0" ..= "100" by "5" "% more", "FLOODTIDE: how much sooner every weapon has loaded";
        flood_quick = "50", "10" ..= "100" by "5" "% of the usual", "FLOODTIDE: time from one dash to the next";
        broadside_time = "1.35", "0.1" ..= "10" by "0.05" "s", "BROADSIDE: how long it holds every trigger down";
        molt_time = "0.4", "0.05" ..= "5" by "0.05" "s", "MOLT: how long the plates fly";
        molt_reach = "70", "5" ..= "500" by "5" "m", "MOLT: how far they fly. Shots they meet go off";
        molt_damage = "260", "0" ..= "5000" by "10" "armor", "MOLT: damage to enemies they meet";
        molt_impact = "70", "0" ..= "500" by "2" "impact", "MOLT: how far that goes toward a stagger";
        molt_push = "70", "0" ..= "200" by "2" "m/s", "MOLT: how hard it shoves them";
        molt_weight = "26", "0" ..= "80" by "1" "t", "MOLT: how much lighter it is afterwards";
        molt_weak = "130", "100" ..= "500" by "5" "% of the damage", "MOLT: what a hit does to it from then on";
    }
    rail {
        rail_charge = "1.2", "0" ..= "5" by "0.05" "s", "RAIL GUN: held this long, it fires. The line shows for as long, which is the warning";
        rail_reload = "4.5", "0.1" ..= "30" by "0.1" "s", "RAIL GUN: from one shot to when it can charge again";
        rail_rounds = "1", "1" ..= "6" by "1" "", "RAIL GUN: shots before it has to load again";
        rail_next = "1", "0.1" ..= "10" by "0.1" "s", "RAIL GUN: from one of those shots to when the next can charge";
        rail_leads = "0", "0" ..= "1" by "0.02" "s", "RAIL GUN: it points at where a locked target will be in so long. The line stands still for 0.18 s before the shot";
        rail_steady = "2", "1" ..= "4" by "1" "times", "RAIL GUN: how much faster one for both hands charges once its mech has braced";
        rail_damage = "860", "0" ..= "5000" by "20" "armor", "RAIL GUN: damage to everybody on the line";
        rail_impact = "110", "0" ..= "500" by "2" "impact", "RAIL GUN: how far that goes toward a stagger";
        rail_push = "90", "0" ..= "200" by "2" "m/s", "RAIL GUN: how hard it shoves them";
        rail_recoil = "90", "0" ..= "200" by "2" "m/s", "RAIL GUN: how hard a shot shoves the shooter";
        rail_turn = "55", "0" ..= "720" by "1" "deg/s", "RAIL GUN: how fast it swings to the aim while it charges. Lower is easier to dodge";
        rail_reach = "2000", "50" ..= "4000" by "50" "m", "RAIL GUN: how far it reaches";
    }
    arc {
        arc_windup = "0.45", "0" ..= "3" by "0.05" "s", "LIGHTNING: it crackles this long before it leaps, which is the warning";
        arc_reload = "2.6", "0.1" ..= "30" by "0.1" "s", "LIGHTNING: from one bolt to the next";
        arc_reach = "280", "10" ..= "1500" by "10" "m", "LIGHTNING: how far it leaps from the gun";
        arc_jump = "90", "0" ..= "500" by "5" "m", "LIGHTNING: how far it leaps from one enemy to the next";
        arc_jumps = "6", "0" ..= "30" by "1" "", "LIGHTNING: how many more it leaps to";
        arc_keeps = "85", "0" ..= "100" by "5" "% of the last", "LIGHTNING: what is left of it after each leap";
        arc_damage = "250", "0" ..= "2000" by "10" "armor", "LIGHTNING: damage to the first";
        arc_impact = "30", "0" ..= "500" by "1" "impact", "LIGHTNING: how far that goes toward a stagger";
        arc_drain = "28", "0" ..= "100" by "1" "energy", "LIGHTNING: what it takes out of the target's tank";
    }
    sting {
        sting_windup = "0.5", "0" ..= "5" by "0.05" "s", "STORM: it gathers this long before it strikes, which is the warning";
        sting_time = "2.8", "0.1" ..= "20" by "0.1" "s", "STORM: how long it can go on without a pause";
        sting_gap = "0.2", "0.05" ..= "3" by "0.0167" "s", "STORM: from one strike at everybody near to the next";
        sting_reload = "3.4", "0.1" ..= "30" by "0.1" "s", "STORM: how long it rests after all of it, and less after a part";
        sting_reach = "85", "5" ..= "500" by "1" "m", "STORM: how near they have to be";
        sting_cables = "8", "0" ..= "30" by "1" "", "STORM: how many it strikes at once. Those that find nobody strike missiles, shells and plasma";
        sting_damage = "66", "0" ..= "1000" by "2" "armor", "STORM: damage of each strike";
        sting_impact = "8", "0" ..= "500" by "1" "impact", "STORM: how far each goes toward a stagger";
        sting_drain = "5", "0" ..= "100" by "1" "energy", "STORM: what each takes out of the target's tank";
        sting_pull = "18", "0" ..= "200" by "1" "m/s", "STORM: how hard each draws the target in";
        sting_height = "18", "0" ..= "300" by "1" "m", "STORM: this far below it, a target gets all of it";
        sting_above = "140", "100" ..= "500" by "5" "% of the damage", "STORM: what all of it is";
    }
    crescent {
        crescent_windup = "0.3", "0" ..= "3" by "0.0167" "s", "FLYING CUT: the sword is drawn back this long before the first, which is the warning";
        crescent_cuts = "3", "1" ..= "9" by "1" "", "FLYING CUT: how many in a row. The first is flat, the next upright, and the last both";
        crescent_gap = "0.42", "0.05" ..= "3" by "0.0167" "s", "FLYING CUT: from one to the next";
        crescent_reload = "2.2", "0.1" ..= "30" by "0.1" "s", "FLYING CUT: how long the arm rests after all of them, and less after fewer";
        crescent_speed = "330", "50" ..= "1000" by "10" "m/s", "FLYING CUT: how fast they fly";
        crescent_reach = "260", "20" ..= "1000" by "10" "m", "FLYING CUT: how far they fly until they fade";
        crescent_width = "34", "2" ..= "120" by "2" "m", "FLYING CUT: how wide each is, from one end of its edge to the other";
        crescent_damage = "215", "0" ..= "2000" by "5" "armor", "FLYING CUT: damage of each";
        crescent_impact = "26", "0" ..= "500" by "1" "impact", "FLYING CUT: how far each goes toward a stagger";
        crescent_push = "26", "0" ..= "200" by "2" "m/s", "FLYING CUT: how hard each shoves the target";
        crescent_step = "26", "0" ..= "200" by "2" "m/s", "FLYING CUT: how far into each the mech steps";
    }
    harpoon {
        harpoon_windup = "0.2", "0" ..= "3" by "0.0167" "s", "HARPOON: from the press to the shot";
        harpoon_reload = "4.6", "0.1" ..= "30" by "0.1" "s", "HARPOON: from one shot to the next. A third of that if it only struck a wall";
        harpoon_speed = "430", "50" ..= "2000" by "10" "m/s", "HARPOON: how fast it flies";
        harpoon_reach = "270", "20" ..= "1000" by "10" "m", "HARPOON: how much line there is";
        harpoon_recoil = "20", "0" ..= "200" by "2" "m/s", "HARPOON: how hard the shot shoves the shooter";
        harpoon_damage = "240", "0" ..= "2000" by "10" "armor", "HARPOON: damage going in";
        harpoon_tear = "400", "0" ..= "2000" by "10" "armor", "HARPOON: damage coming out again, after half a second or more on the hook";
        harpoon_impact = "34", "0" ..= "500" by "1" "impact", "HARPOON: how far either goes toward a stagger";
        harpoon_push = "40", "0" ..= "200" by "2" "m/s", "HARPOON: how hard it shoves the target toward the shooter when it comes out";
        harpoon_hold = "1", "0.1" ..= "10" by "0.1" "s", "HARPOON: how long the reel pulls at the most";
        harpoon_bites = "0.33", "0" ..= "5" by "0.0167" "s", "HARPOON: for so long not even a dash snaps the line";
        harpoon_reel = "230", "10" ..= "600" by "10" "m/s", "HARPOON: how fast it pulls whoever is on the hook";
        harpoon_haul = "620", "10" ..= "3000" by "10" "m/s2", "HARPOON: how soon they are that fast";
    }
    lure {
        lure_reload = "15", "0.5" ..= "120" by "0.5" "s", "FALSE LIGHT: from one to the next";
        lure_burn = "4.5", "0.5" ..= "60" by "0.1" "s", "FALSE LIGHT: how long it burns";
        lure_throw = "75", "5" ..= "300" by "5" "m", "FALSE LIGHT: how far to the side it goes";
        lure_reach = "450", "20" ..= "2000" by "10" "m", "FALSE LIGHT: from how far off it is taken for its mech";
        lure_armor = "420", "1" ..= "5000" by "10" "armor", "FALSE LIGHT: what it takes before it bursts";
        lure_damage = "260", "0" ..= "2000" by "10" "armor", "FALSE LIGHT: damage of the burst";
        lure_impact = "50", "0" ..= "500" by "2" "impact", "FALSE LIGHT: how far that goes toward a stagger";
        lure_push = "50", "0" ..= "200" by "2" "m/s", "FALSE LIGHT: how hard it shoves";
        lure_blast = "42", "0" ..= "200" by "2" "m", "FALSE LIGHT: how far the burst reaches";
    }
    quill {
        quill_windup = "0.5", "0" ..= "5" by "0.05" "s", "NEEDLES: the spines open this long before the first one leaves";
        quill_out = "0.7", "0.05" ..= "5" by "0.05" "s", "NEEDLES: how long they take to their places round the target";
        quill_hang = "0.34", "0" ..= "3" by "0.0167" "s", "NEEDLES: they hang there and flash this long before they close in. This is the time to dodge";
        quill_ring = "44", "5" ..= "200" by "1" "m", "NEEDLES: how far from its middle they stand in the fan";
        quill_speed = "520", "50" ..= "2000" by "10" "m/s", "NEEDLES: how fast they close in";
        quill_reload = "4.8", "0.1" ..= "30" by "0.1" "s", "NEEDLES: from one fan to the next";
        quill_count = "14", "2" ..= "40" by "2" "", "NEEDLES: how many in a fan";
        quill_damage = "54", "0" ..= "2000" by "2" "armor", "NEEDLES: damage of each";
        quill_impact = "8", "0" ..= "500" by "1" "impact", "NEEDLES: how far each goes toward a stagger";
        quill_push = "2", "0" ..= "200" by "1" "m/s", "NEEDLES: how hard each shoves the target";
        quill_few = "4", "2" ..= "40" by "2" "", "NEEDLES: how many on the other trigger, from both sides";
        quill_few_reload = "1.9", "0.1" ..= "30" by "0.1" "s", "NEEDLES: from one of those to the next";
        quill_hurry = "65", "10" ..= "200" by "5" "% of the time", "NEEDLES: how much sooner those are there and close in";
    }
    sword {
        sword_windup = "0.6", "0.05" ..= "5" by "0.05" "s", "GREATSWORD: it is raised this long before a blow, which is the warning";
        sword_flash = "0.2", "0" ..= "2" by "0.0167" "s", "GREATSWORD: how long before that it flashes and goes the way it is meant to. This is the time to dodge";
        sword_speed = "250", "20" ..= "800" by "10" "m/s", "GREATSWORD: how fast its mech goes along with a blow";
        sword_lunge = "0.4", "0.05" ..= "3" by "0.0167" "s", "GREATSWORD: for how long at most. Half of that for a cleave";
        sword_reach = "34", "5" ..= "200" by "1" "m", "GREATSWORD: how far the blade reaches from the middle of its mech";
        sword_high = "10", "1" ..= "60" by "1" "m", "SWEEP: it goes through under whoever is this far off the ground";
        sword_damage = "780", "0" ..= "5000" by "10" "armor", "SWEEP: damage";
        sword_cleave = "880", "0" ..= "5000" by "10" "armor", "CLEAVE: damage of the blade itself";
        sword_impact = "76", "0" ..= "500" by "2" "impact", "GREATSWORD: how far a blow goes toward a stagger. Half of that for the split in the ground";
        sword_push = "110", "0" ..= "400" by "5" "m/s", "GREATSWORD: how hard a blow throws its target. Half of that for the split in the ground";
        sword_rift = "520", "0" ..= "5000" by "10" "armor", "CLEAVE: damage of the split that runs ahead along the ground";
        sword_rift_speed = "300", "20" ..= "1000" by "10" "m/s", "CLEAVE: how fast that runs";
        sword_rift_reach = "240", "10" ..= "1000" by "10" "m", "CLEAVE: how far it runs";
        sword_guard = "40", "0" ..= "100" by "5" "%", "GREATSWORD: what gets past the blade of a hit from ahead, from when it is raised until it has struck";
        sword_kind = "0", "0" ..= "2" by "1" "", "GREATSWORD: 0 is one for both hands, 1 a long knife in each, 2 a lance";
        sword_reload = "1.2", "0.1" ..= "30" by "0.1" "s", "GREATSWORD: from one blow until it can be raised again";
    }
    twin {
        twin_windup = "0.45", "0" ..= "3" by "0.05" "s", "TWIN BEAMS: a gun glows this long before it burns, which is the warning";
        twin_flash = "0.2", "0" ..= "2" by "0.0167" "s", "TWIN BEAMS: how long before that it flashes and holds its aim. This is the time to dodge";
        twin_burn = "0.35", "0.05" ..= "5" by "0.05" "s", "TWIN BEAMS: how long one gun burns";
        twin_turn = "28", "0" ..= "720" by "1" "deg/s", "TWIN BEAMS: how fast one follows its target while it burns. Lower is easier to dodge";
        twin_reload = "1.7", "0.1" ..= "30" by "0.1" "s", "TWIN BEAMS: from one shot of a gun to its next";
        twin_damage = "62", "0" ..= "1000" by "2" "armor", "TWIN BEAMS: damage of one gun, 12 times a second";
        twin_impact = "9", "0" ..= "500" by "1" "impact", "TWIN BEAMS: how far each of those goes toward a stagger";
        twin_push = "7", "0" ..= "200" by "1" "m/s", "TWIN BEAMS: how hard each of those shoves the target";
        twin_reach = "1200", "50" ..= "2000" by "50" "m", "TWIN BEAMS: how far they reach, alone and joined";
        twin_recoil = "30", "0" ..= "500" by "5" "m/s2", "TWIN BEAMS: how hard one pushes the shooter back";
        twin_join_charge = "0.8", "0.1" ..= "5" by "0.05" "s", "BOTH BEAMS: they gather this long before they burn as one, which is the warning";
        twin_join_burn = "1.1", "0.1" ..= "10" by "0.1" "s", "BOTH BEAMS: how long that burns";
        twin_join_damage = "84", "0" ..= "1000" by "2" "armor", "BOTH BEAMS: damage, 12 times a second";
        twin_join_impact = "13", "0" ..= "500" by "1" "impact", "BOTH BEAMS: how far each of those goes toward a stagger";
        twin_join_push = "8", "0" ..= "200" by "1" "m/s", "BOTH BEAMS: how hard each of those shoves the target";
        twin_join_size = "5", "0.5" ..= "12" by "0.5" "m", "BOTH BEAMS: half as wide as they are joined";
        twin_join_turn = "14", "0" ..= "720" by "1" "deg/s", "BOTH BEAMS: how fast they swing to the aim. Lower is easier to dodge";
        twin_join_recoil = "90", "0" ..= "500" by "5" "m/s2", "BOTH BEAMS: how hard they push the shooter back";
        twin_brace = "65", "5" ..= "100" by "5" "% of normal", "BOTH BEAMS: how fast the shooter still moves";
        twin_empty = "2.5", "0.1" ..= "30" by "0.1" "s", "BOTH BEAMS: how long both guns are empty after that";
    }
    fan {
        fan_windup = "0.6", "0" ..= "3" by "0.05" "s", "FAN: it glows this long before it burns, which is the warning";
        fan_burn = "1.1", "0.1" ..= "10" by "0.1" "s", "FAN: how long it takes to sweep from one side to the other";
        fan_reload = "4.6", "0.1" ..= "30" by "0.1" "s", "FAN: from one to the next";
        fan_beams = "8", "1" ..= "24" by "1" "", "FAN: beams in it";
        fan_wide = "60", "0" ..= "170" by "2" "deg", "FAN: how far round it sweeps";
        fan_comb = "14", "0" ..= "170" by "1" "deg", "FAN: how far apart its outermost beams are";
        fan_turn = "20", "0" ..= "720" by "1" "deg/s", "FAN: how fast its middle swings after the aim. It never follows up or down, so that is the way out of it";
        fan_reach = "420", "10" ..= "2000" by "10" "m", "FAN: how far it reaches";
        fan_damage = "140", "0" ..= "1000" by "1" "armor", "FAN: damage of each beam, 12 times a second";
        fan_impact = "9", "0" ..= "500" by "1" "impact", "FAN: how far each of those goes toward a stagger";
        fan_push = "1", "0" ..= "200" by "1" "m/s", "FAN: how hard each of those shoves the target";
    }
    gates {
        gates_weak = "150", "100" ..= "300" by "5" "% of normal", "CHEST GUNS: what a hit does while the gates are open";
    }
    moving {
        stop_brake = "100", "100" ..= "500" by "5" "%", "AIR BRAKES: how hard it brakes with the stick let go. More than 100 needs legs that have some";
        stop_jump = "100", "50" ..= "300" by "5" "%", "AIR BRAKES: how fast a jump out of a hard stop leaves the ground";
        stop_spring = "0.6", "0" ..= "3" by "0.05" "s", "AIR BRAKES: how long after the stop that lasts";
        shield_takes = "100", "0" ..= "100" by "5" "% of normal", "SHIELD: what a hit from ahead does while it is shut. Less than 100 needs arms that carry one";
        shield_time = "0.25", "0" ..= "3" by "0.05" "s", "SHIELD: to shut, or to open again";
        shield_from = "14", "0" ..= "200" by "2" "m/s", "SHIELD: below this it shuts, with the stick let go";
        shield_until = "30", "0" ..= "300" by "2" "m/s", "SHIELD: above this it is torn open, however it got that fast";
        visor_range = "100", "100" ..= "400" by "5" "%", "VISOR: how far it locks while it is down. More than 100 needs a head with one";
        visor_spread = "100", "0" ..= "100" by "5" "%", "VISOR: how far shots stray while it is down";
        visor_time = "0.5", "0" ..= "5" by "0.05" "s", "VISOR: how long to aim at somebody until it drops";
        scale_speed = "0", "0" ..= "100" by "1" "%", "SCALES: how much faster it boosts with its engines as hot as they get";
        scale_refill = "0", "0" ..= "300" by "5" "%", "SCALES: how much sooner its tank refills then";
        ember_speed = "0", "0" ..= "100" by "1" "%", "EMBERS: how much faster it boosts once there is nothing left of its armor";
        ember_sooner = "0", "0" ..= "300" by "5" "%", "EMBERS: how much sooner its tank refills and its blades are up again then";
        scale_weak = "0", "0" ..= "100" by "1" "%", "SCALES: how much more a hit does then";
    }
    blade {
        blade_draw = "0.55", "0.05" ..= "5" by "0.05" "s", "BLADE: from the press to the blade burning";
        blade_stow = "0.6", "0.05" ..= "5" by "0.05" "s", "BLADE: from the press to the guns being back";
        blade_time = "10", "0.5" ..= "120" by "0.5" "s", "BLADE: how long it burns until it is too hot, if it cuts nothing";
        blade_vent = "1.8", "0.05" ..= "10" by "0.05" "s", "BLADE: how long the armor stays open once it got too hot";
        blade_cool = "14", "0.5" ..= "120" by "0.5" "s", "BLADE: how long it takes to cool down, put away";
        blade_ready = "35", "0" ..= "100" by "5" "% of the heat", "BLADE: it can be drawn once there is no more than this left";
        blade_fill = "50", "0" ..= "100" by "5" "% of the tank", "BLADE: energy that it brings when it lights up";
        blade_relief = "20", "0" ..= "100" by "2" "% of the heat", "BLADE: what cutting a full mech takes off, and a light one that is only in the way a quarter of";
        blade_speed = "145", "100" ..= "300" by "5" "% of the usual", "BLADE: how fast the mech boosts, turns and climbs with its armor open";
        blade_quick = "130", "100" ..= "300" by "5" "% of the usual", "BLADE: how fast it dashes, and how hard it turns in one";
        blade_quick_wait = "60", "10" ..= "100" by "5" "% of the usual", "BLADE: time from one dash to the next";
        blade_quick_cost = "60", "0" ..= "100" by "5" "% of the usual", "BLADE: what a dash costs, held or not";
        blade_weak = "160", "100" ..= "500" by "5" "% of the damage", "BLADE: what a hit does to the mech while its armor is open";
        blade_rush = "50", "0" ..= "300" by "5" "% more", "BLADE: damage on top for a strike out of a dash";
        blade_stop = "0.0834", "0" ..= "0.5" by "0.0167" "s", "BLADE: how long both hang there when it goes in";
        blade_hesitate = "0.18", "0" ..= "5" by "0.05" "s", "BLADE: how long a hard bot lets a chance to strike go by, on average";
        blade_flank = "75", "0" ..= "100" by "5" "%", "BLADE: how often a hard bot goes round a guard and doesn't just strike at it";
        blade_rest = "8", "0" ..= "60" by "0.5" "s", "BLADE: how long a bot keeps to its guns, at least, once it has put it away";
        lunge_reach = "130", "10" ..= "500" by "5" "m", "LUNGE: how near an enemy has to be for it to go after them";
        lunge_windup = "0.2", "0" ..= "2" by "0.0167" "s", "LUNGE: from the press to the mech flying at them. This is the warning";
        lunge_speed = "430", "50" ..= "600" by "10" "m/s", "LUNGE: how fast it flies";
        lunge_time = "0.35", "0.05" ..= "2" by "0.0167" "s", "LUNGE: how long it flies at most";
        lunge_turn = "100", "0" ..= "720" by "5" "deg/s", "LUNGE: how fast it follows. Lower is easier to dodge";
        lunge_wait = "0.95", "0" ..= "10" by "0.05" "s", "LUNGE: from one strike to the next";
        lunge_next = "0.3", "0" ..= "10" by "0.0167" "s", "LUNGE: and how long after it went into somebody, if that is sooner";
        lunge_glide = "25", "0" ..= "430" by "5" "m/s", "LUNGE: how fast the mech still goes after that. One that ends somebody goes on through them";
        lunge_past = "10", "0" ..= "100" by "5" "% of the speed", "LUNGE: what is left once whoever it was after is behind it, uncut. 100: it flies on to its end";
        lunge_cost = "100", "0" ..= "500" by "5" "% of a dash", "LUNGE: the energy it takes, of what a dash held for as long would. Without enough for the start of one the mech strikes where it stands";
        lunge_stands = "12", "0" ..= "100" by "1" "m", "LUNGE: how far the blade reaches then";
        lunge_miss = "0.45", "0" ..= "5" by "0.05" "s", "LUNGE: how long the mech slides if it cut nobody";
        lunge_damage = "390", "0" ..= "5000" by "10" "armor", "LUNGE: damage";
        lunge_impact = "70", "0" ..= "500" by "2" "impact", "LUNGE: how far it goes toward a stagger";
        lunge_push = "80", "0" ..= "200" by "2" "m/s", "LUNGE: how hard it shoves the target";
        sweep_reach = "24", "5" ..= "100" by "1" "m", "SWEEP: how far it cuts";
        sweep_step = "18", "0" ..= "100" by "1" "m", "SWEEP: how far out of reach an enemy in front may be for the mech to step in and cut them. 0: never";
        sweep_speed = "170", "0" ..= "400" by "5" "m/s", "SWEEP: how fast it steps in";
        sweep_arc = "230", "10" ..= "360" by "10" "deg", "SWEEP: how far round it cuts";
        sweep_windup = "0.1334", "0" ..= "2" by "0.0167" "s", "SWEEP: from the press to the blade coming round";
        sweep_time = "0.2", "0.0167" ..= "2" by "0.0167" "s", "SWEEP: how long it takes to come round. It cuts missiles out of the air for as long";
        sweep_wait = "0.75", "0" ..= "10" by "0.05" "s", "SWEEP: from one strike to the next";
        sweep_damage = "270", "0" ..= "5000" by "10" "armor", "SWEEP: damage";
        sweep_impact = "45", "0" ..= "500" by "2" "impact", "SWEEP: how far it goes toward a stagger";
        sweep_push = "60", "0" ..= "200" by "2" "m/s", "SWEEP: how hard it shoves whom it cuts";
        guard_arc = "150", "0" ..= "360" by "5" "deg", "GUARD: how far round to the front a blade that is out catches another's strikes by itself. 0: never";
        guard_lunge = "40", "0" ..= "200" by "1" "% of the heat", "GUARD: what catching a lunge puts on the blade";
        guard_sweep = "30", "0" ..= "200" by "1" "% of the heat", "GUARD: what catching a sweep puts on it";
        guard_push = "120", "0" ..= "390" by "5" "m/s", "GUARD: how hard whoever struck is thrown back";
        guard_slide = "75", "0" ..= "390" by "5" "m/s", "GUARD: how hard whoever caught it is pushed back";
        guard_wait = "0.55", "0" ..= "5" by "0.05" "s", "GUARD: how long until whoever struck can strike again. The other one can almost at once";
        guard_broken = "1", "0" ..= "5" by "0.05" "s", "GUARD: how long a mech reels whose blade got too hot from catching strikes";
        blade_endless = "0", "0" ..= "1" by "1" "", "1: the blade never goes out and only catching strikes heats it";
        guard_cool = "6", "0.5" ..= "60" by "0.5" "s", "GUARD: how long a whole blade's heat takes to go, if it never goes out";
        guard_rest = "1.2", "0" ..= "10" by "0.1" "s", "GUARD: and how long after a strike it caught that begins";
        clash_heat = "12", "0" ..= "100" by "1" "% of the heat", "BLADES THAT MEET: what it puts on both, though it never breaks a guard";
        clash_lock = "0.25", "0" ..= "1" by "0.0167" "s", "BLADES THAT MEET: how long they are locked before they are thrown back";
        clash_push = "150", "0" ..= "390" by "5" "m/s", "BLADES THAT MEET: how hard both mechs are thrown back";
        clash_wait = "0.5", "0" ..= "5" by "0.05" "s", "BLADES THAT MEET: how long until either can strike again";
    }
    cut {
        cut_windup = "0.1", "0" ..= "2" by "0.0167" "s", "LIGHT CUT: from the press to the mech flying at them";
        cut_stop = "0.0667", "0" ..= "0.5" by "0.0167" "s", "LIGHT CUT: how long the blade catches in what it cuts";
        cut_next = "0.2", "0" ..= "5" by "0.0167" "s", "LIGHT CUT: how long after it went in until the next strike";
        cut_glide = "40", "0" ..= "430" by "5" "m/s", "LIGHT CUT: how fast the mech still goes after it";
        cut_relief = "1", "0" ..= "100" by "0.5" "% of the heat", "LIGHT CUT: what it takes off the blade";
    }
    parry {
        parry_on = "0", "0" ..= "1" by "1" "", "PARRIES: 1 puts a parry in place of the sweep, which turns aside a strike that arrives while it lasts, and then a blade guards nothing by itself. 0: a blade that is out catches strikes by itself";
        parry_time = "0.3", "0.05" ..= "3" by "0.0167" "s", "PARRY: for how long from the press it turns a strike aside, against a hard bot";
        normal_parry_time = "0.4", "0.05" ..= "3" by "0.0167" "s", "NORMAL: the same";
        easy_parry_time = "0.7", "0.05" ..= "3" by "0.0167" "s", "EASY: the same";
        parry_misses = "0.55", "0" ..= "5" by "0.05" "s", "PARRY: how long whoever parries nothing has no blade to use, if there is another one near. A dash still works";
        parry_calm = "1.5", "0" ..= "10" by "0.05" "s", "PARRY: how long after that another one is still a hurried one";
        parry_hurried = "35", "0" ..= "100" by "5" "% of the time", "PARRY: how long a hurried one lasts";
        parry_grazes = "30", "0" ..= "200" by "5" "% of the damage", "EASY AND NORMAL: what is left of a strike at somebody who parried it too early";
        parry_spam = "100", "0" ..= "300" by "5" "% of the damage", "PARRY: what a strike does to somebody whose hurried one met nothing, or to anybody who parried nothing against a hard bot";
        parry_opens = "1.1", "0" ..= "5" by "0.05" "s", "PARRY: how long whoever struck reels after it";
        parry_pays = "190", "0" ..= "500" by "5" "% of the damage", "PARRY: what a strike at them does meanwhile";
        parry_shot = "4", "0" ..= "100" by "1" "% of the heat", "PARRY: what stopping a shot takes off the blade. A strike takes off as much as a cut";
        parry_stop = "0.15", "0" ..= "1" by "0.0167" "s", "PARRY: how long both hang there as the blades meet";
        parry_answers = "0.05", "0" ..= "2" by "0.0167" "s", "PARRY: from the click to the lunge at whoever reels from one. Everybody else sees it coming for longer";
        parry_push = "100", "0" ..= "200" by "5" "% of the push", "PARRY: how hard it throws both apart, against what a guard does";
        block_lunge = "34", "0" ..= "200" by "1" "% of it", "BLOCK: what a lunge wears away. Whoever has none left has it broken";
        block_holds = "8", "0.5" ..= "120" by "0.5" "s", "BLOCK: how long it lasts if it is only held up. That alone doesn't break it, but the next strike does";
        block_mends = "4", "0.5" ..= "60" by "0.5" "s", "BLOCK: how long all of it takes to come back, while it is down";
        block_rest = "1", "0" ..= "10" by "0.1" "s", "BLOCK: and how long after it was last up that begins";
        block_pace = "45", "0" ..= "100" by "5" "% of the speed", "BLOCK: how fast the mech is meanwhile";
        parry_warns = "0.35", "0" ..= "3" by "0.0167" "s", "LUNGE: from the click to the mech flying at somebody who has a blade out too, so that it can be seen coming";
        normal_warns = "0.5", "0" ..= "3" by "0.0167" "s", "NORMAL: the same for a bot";
        easy_warns = "0.65", "0" ..= "3" by "0.0167" "s", "EASY: the same for a bot";
        parry_duel = "50", "10" ..= "200" by "5" "% of the damage", "BOTH STRIKES: what is left of it against somebody whose own blade is out";
        parry_early = "0.2", "0" ..= "2" by "0.0167" "s", "BOTH STRIKES: how long a click that comes too early still counts";
        parry_bot = "55", "0" ..= "100" by "5" "%", "How often a hard bot parries a lunge that it sees coming";
        normal_parry = "20", "0" ..= "100" by "5" "%", "NORMAL: the same";
        easy_parry = "15", "0" ..= "100" by "5" "%", "EASY: the same";
        parry_reads = "100", "0" ..= "100" by "5" "%", "How well a hard bot reads somebody who only keeps clicking: 100 parries all of it";
        normal_reads = "100", "0" ..= "100" by "5" "%", "NORMAL: the same";
        easy_reads = "20", "0" ..= "100" by "5" "%", "EASY: the same";
        parry_rival = "30", "1" ..= "500" by "5" "% of normal", "DUEL OF BLADES: what a hit does to the rival where strikes can be parried";
        parry_player = "35", "1" ..= "500" by "5" "% of normal", "DUEL OF BLADES: what a hit does to the player there";
        parry_guess = "15", "0" ..= "100" by "5" "%", "How often a bot parries too early, on a guess";
        parry_sees = "90", "0" ..= "100" by "5" "%", "How often a hard bot strikes at somebody who reels or has no guard";
        normal_sees = "55", "0" ..= "100" by "5" "%", "NORMAL: the same";
        easy_sees = "15", "0" ..= "100" by "5" "%", "EASY: the same";
    }
    props {
        smash_speed = "40", "5" ..= "500" by "5" "m/s", "A mech this fast goes through containers, tanks and masts";
        smash_wall_speed = "150", "5" ..= "500" by "10" "m/s", "And this fast through a low wall";
        smash_slows = "5", "0" ..= "100" by "1" "% of speed", "What going through something costs";
        cargo_armor = "60", "1" ..= "5000" by "5" "armor", "What breaks a container";
        mast_armor = "40", "1" ..= "5000" by "5" "armor", "What breaks a mast";
        barrier_armor = "360", "1" ..= "5000" by "10" "armor", "What breaks a low wall";
        tank_armor = "60", "1" ..= "5000" by "5" "armor", "What sets off a fuel tank";
        tank_blast = "42", "0" ..= "120" by "1" "m", "FUEL TANK: reach of the explosion. It hurts everybody, whoever set it off";
        tank_damage = "420", "0" ..= "5000" by "10" "armor", "FUEL TANK: damage at the middle of it";
        tank_impact = "70", "0" ..= "500" by "5" "impact", "FUEL TANK: how far it goes toward a stagger";
        tank_push = "90", "0" ..= "200" by "5" "m/s", "FUEL TANK: how hard it throws a mech";
    }
    walls {
        wall_armor = "550", "50" ..= "10000" by "50" "armor", "BUILDINGS: damage in one place that blasts a hole. Shells, mortars and great beams do four times theirs";
        crush_damage = "700", "0" ..= "5000" by "10" "armor", "BUILDINGS: damage to whoever is under one that comes down";
        crush_impact = "110", "0" ..= "500" by "5" "impact", "BUILDINGS: how far that goes toward a stagger";
        crush_push = "70", "0" ..= "200" by "5" "m/s", "BUILDINGS: how hard it throws whoever is under it";
    }
    topple {
        topple_on = "0", "0" ..= "1" by "1" "", "LANDMARKS: 1 lets the great towers and bridges be brought down whole, 0 leaves that out";
        topple_armor = "2200", "50" ..= "20000" by "50" "armor", "LANDMARKS: what one takes. Great weapons do two or three times their damage to it, light ones half";
        topple_time = "0.16", "0.05" ..= "1" by "0.01" "s", "LANDMARKS: how long one takes to fall, times the root of its height in metres";
        topple_bends = "28", "0" ..= "90" by "1" "deg", "LANDMARKS: how far from the way of the shot it still goes for an enemy";
        topple_damage = "950", "0" ..= "5000" by "10" "armor", "LANDMARKS: damage to whoever is under one";
        topple_impact = "160", "0" ..= "500" by "5" "impact", "LANDMARKS: how far that goes toward a stagger";
        topple_push = "85", "0" ..= "200" by "5" "m/s", "LANDMARKS: how hard it throws them aside";
        topple_shock = "240", "0" ..= "5000" by "10" "armor", "LANDMARKS: damage to whoever is on the ground right beside it";
        topple_reach = "28", "0" ..= "120" by "1" "m", "LANDMARKS: how far that goes";
        topple_bot = "70", "0" ..= "100" by "5" "%", "LANDMARKS: how often the bot shoots at one that would fall on somebody";
        normal_topples = "40", "0" ..= "100" by "5" "%", "NORMAL: the same";
        easy_topples = "10", "0" ..= "100" by "5" "%", "EASY: the same";
    }
    acts {
        acts_on = "0", "0" ..= "1" by "1" "", "RIVALS: 1 lets each come and leave in their own way, and fight in another one once half of their armor is gone. 0: they all fall from the sky and fly off";
    }
    ice {
        crust_armor = "300", "1" ..= "5000" by "10" "armor", "THIN ICE: what breaks a plate of it";
        crust_holds = "1.7", "0.1" ..= "30" by "0.1" "s", "THIN ICE: how long a plate bears a mech, all in all. A light one, twice as long";
        crust_smash = "75", "5" ..= "500" by "5" "m/s", "THIN ICE: a mech that lands this fast goes straight through";
        crust_landing = "55", "0" ..= "100" by "5" "% of armor", "THIN ICE: what landing at nearly that speed does to it";
        crust_spreads = "30", "0" ..= "100" by "5" "% of armor", "THIN ICE: what a plate that breaks does to each one beside it";
    }
    space {
        space_accel = "125", "10" ..= "2000" by "5" "m/s2", "IN SPACE: boost pickup, and how hard it changes direction";
        space_brake = "26", "0" ..= "2000" by "2" "m/s2", "IN SPACE: how fast it slows with the stick let go. 0 drifts for ever";
        space_weight = "1.6", "0" ..= "3" by "0.1" "x", "IN SPACE: how much more weight counts there than on the ground";
        space_regen = "84", "0" ..= "500" by "2" "energy/s", "IN SPACE: refill while flying";
        space_drain = "0", "0" ..= "200" by "1" "energy/s", "IN SPACE: cost of flying. 0 is free";
        space_troop_speed = "46", "0" ..= "150" by "2" "m/s", "IN SPACE: how fast a light mech flies";
    }
    nerve {
        nerve_on = "0", "0" ..= "1" by "1" "", "NEAR MISSES AND SPEED: 1 rewards both, 0 plays without them";
        near_reach = "15", "1" ..= "60" by "1" "m", "NEAR MISSES: how near a shot has to go by the armor";
        near_cools = "3", "0" ..= "100" by "1" "% of the heat", "NEAR MISSES: what the nearest takes off a blade that burns";
        near_speed = "35", "0" ..= "200" by "5" "m/s", "NEAR MISSES: how fast you have to be for one to count";
        nerve_need = "600", "50" ..= "20000" by "50" "armor", "NEAR MISSES: damage dodged, all in all, that fills the nerve. Less than a graze counts for less";
        reprisal_windup = "0.3", "0" ..= "3" by "0.05" "s", "REPRISAL: it flares up this long before the first spear leaves, which is the warning";
        reprisal_spears = "24", "2" ..= "80" by "2" "", "REPRISAL: how many spears";
        reprisal_damage = "38", "0" ..= "1000" by "2" "armor", "REPRISAL: damage of each";
        reprisal_impact = "7", "0" ..= "500" by "1" "impact", "REPRISAL: how far each goes toward a stagger";
        reprisal_push = "5", "0" ..= "200" by "1" "m/s", "REPRISAL: how hard each shoves the target";
        reprisal_speed = "430", "50" ..= "2000" by "10" "m/s", "REPRISAL: how fast they fly";
        reprisal_turn = "240", "0" ..= "1440" by "10" "deg/s", "REPRISAL: how fast they turn. Lower is easier to dodge";
        reprisal_fan = "0.2", "0" ..= "3" by "0.05" "s", "REPRISAL: how long they fan out before they home";
        reprisal_blast = "9", "0" ..= "60" by "1" "m", "REPRISAL: reach of a blast on a wall or the ground";
        momentum_most = "60", "0" ..= "300" by "5" "% more", "SPEED: what a shot at afterburner speed adds to its damage. A third of that at boost speed";
        momentum_builds = "0.5", "0" ..= "5" by "0.05" "s", "SPEED: how long the whole of it takes to build up";
        momentum_fades = "0.35", "0" ..= "5" by "0.05" "s", "SPEED: how long it takes to go, after slowing down or in a dash";
        ram_speed = "130", "20" ..= "600" by "10" "m/s", "RAMMING: two mechs that meet this fast are both staggered. A dash alone does not do it";
        ram_damage = "420", "0" ..= "5000" by "10" "armor", "RAMMING: damage to the other one at afterburner speed";
        ram_costs = "35", "0" ..= "200" by "5" "% of that", "RAMMING: damage to the one that rams";
        ram_push = "90", "0" ..= "200" by "5" "m/s", "RAMMING: how hard it throws the other one";
    }
    commit {
        commit_on = "0", "0" ..= "1" by "1" "", "COMMIT: 1 makes holding the reprisal's button slow time down to decide on a move, 0 leaves that out. It needs nerve_on too";
        commit_waste = "50", "0" ..= "100" by "10" "%", "COMMIT: how much of a full nerve it costs to call it off";
        commit_hold = "0.17", "0.0167" ..= "1" by "0.0167" "s", "COMMIT: held for less than this it is a reprisal";
        commit_time = "0.65", "0.1" ..= "3" by "0.05" "s", "COMMIT: how long it flies";
        commit_speed = "270", "20" ..= "600" by "10" "m/s", "COMMIT: how fast";
        commit_accel = "3000", "100" ..= "20000" by "100" "m/s2", "COMMIT: how fast it gets to that";
        commit_turn = "170", "0" ..= "720" by "10" "deg/s", "COMMIT: how fast its way bends from where you push to where you look";
        commit_brake = "900", "50" ..= "10000" by "50" "m/s2", "COMMIT: how hard it digs in at the end";
        commit_after = "0.3", "0" ..= "3" by "0.05" "s", "COMMIT: how long after that until it does what you press again";
        commit_heat = "85", "0" ..= "95" by "5" "%", "COMMIT: how hot the engines are at the end, at the least";
    }
    grab {
        grab_on = "0", "0" ..= "1" by "1" "", "GRAB: 1 gets hold of whoever is hit squarely on the afterburner, 0 leaves that out";
        grab_least = "185", "50" ..= "600" by "5" "m/s", "GRAB: how fast it takes to be. A launch with hardly any charge is slower";
        grab_still = "0.1", "0" ..= "0.5" by "0.0167" "s", "WEIGHT: how long both hang there as they meet, and half of that at every building they go through";
        grab_bend = "130", "0" ..= "720" by "10" "deg/s", "GRAB: how fast a launch that nearly hits bends to them";
        grab_speed = "270", "50" ..= "500" by "10" "m/s", "GRAB: how fast it goes on with them";
        grab_turn = "105", "0" ..= "720" by "5" "deg/s", "GRAB: how fast that steers to the aim";
        grab_time = "1.8", "0.2" ..= "6" by "0.1" "s", "GRAB: how long it holds on, if nothing ends it sooner";
        grab_costs = "0.08", "0" ..= "1" by "0.01" "s", "GRAB: how much of that every hole in a building takes";
        grab_throw = "330", "50" ..= "600" by "10" "m/s", "THROW: how fast they leave its hands";
        grab_flies = "1.3", "0.1" ..= "5" by "0.1" "s", "THROW: how long they can't do anything about that, at most";
        grab_tumble = "0.4", "0" ..= "3" by "0.05" "s", "THROW: after so long a dash rights them";
        grab_ring = "0.55", "0.1" ..= "3" by "0.05" "s", "ESCAPE: from the grab until the first ring is shut";
        grab_beat = "0.6", "0.2" ..= "3" by "0.05" "s", "ESCAPE: from one ring to the next";
        grab_window = "0.2", "0.0333" ..= "1" by "0.0167" "s", "ESCAPE: how long a dash breaks free, half of it before the ring is shut and half after";
        grab_reels = "0.7", "0" ..= "5" by "0.05" "s", "ESCAPE: how long the other one staggers then";
        grab_rest = "4", "0" ..= "30" by "0.5" "s", "GRAB: how long nobody gets hold of the same one again";
        grab_damage = "160", "0" ..= "2000" by "10" "armor", "GRAB: damage of the hit";
        grab_grind = "90", "0" ..= "2000" by "10" "armor/s", "GRAB: damage of being dragged along the ground or a wall, or skidding over it after a throw";
        grab_smash = "45", "0" ..= "2000" by "5" "armor", "GRAB: damage of going through a container. Half of it for a mast, twice for a low wall";
        grab_wall = "150", "0" ..= "2000" by "10" "armor", "GRAB: damage of going through a building";
        grab_crash = "340", "0" ..= "2000" by "10" "armor", "GRAB: damage of ending up against something that holds, or somebody";
        grab_bot = "45", "0" ..= "100" by "5" "%", "GRAB: how many of the bot's launches are for that";
        grab_escapes = "45", "0" ..= "100" by "5" "%", "ESCAPE: how many rings the bot gets out by";
        normal_grabs = "25", "0" ..= "100" by "5" "%", "NORMAL: how many of the bot's launches are for that";
        normal_escapes = "25", "0" ..= "100" by "5" "%", "NORMAL: how many rings the bot gets out by";
        easy_grabs = "5", "0" ..= "100" by "5" "%", "EASY: how many of the bot's launches are for that";
        easy_escapes = "10", "0" ..= "100" by "5" "%", "EASY: how many rings the bot gets out by";
        grab_shield = "70", "0" ..= "100" by "5" "%", "GRAB: how much of a blast the one it holds keeps off it";
    }
    joust {
        joust_on = "0", "0" ..= "1" by "1" "", "HEAD-ON: 1 locks two that launch at each other, 0 has them only crash. It takes grab_on as well";
        joust_least = "330", "50" ..= "1200" by "10" "m/s", "HEAD-ON: how fast they have to fly at each other";
        joust_slack = "4", "0" ..= "20" by "0.5" "m", "HEAD-ON: how far past each other they could fly and still lock";
        joust_still = "0.1", "0" ..= "0.5" by "0.0167" "s", "WEIGHT: how long nothing moves as they meet";
        joust_ring = "0.95", "0.3" ..= "3" by "0.05" "s", "LOCK: how long the ring takes to shut";
        joust_late = "0.2", "0" ..= "1" by "0.0167" "s", "LOCK: how long after that a press still counts";
        joust_wind = "0.05", "0" ..= "0.5" by "0.0083" "s", "LOCK: how much closer a full charge makes a press than it was, next to a tap";
        joust_even = "0.0167", "0" ..= "0.5" by "0.0083" "s", "LOCK: as good as each other are two presses that are no further apart than this";
        joust_damage = "460", "0" ..= "2000" by "10" "armor", "LOCK: damage to whoever is smashed through";
        joust_draw = "230", "0" ..= "2000" by "10" "armor", "LOCK: damage to both if they are blown apart. It never destroys anybody";
        joust_throw = "400", "50" ..= "600" by "10" "m/s", "LOCK: how fast the loser flies off. Both go three quarters as fast if there is none";
        joust_goes_on = "240", "0" ..= "600" by "10" "m/s", "LOCK: how fast the winner goes on";
        joust_blast = "85", "0" ..= "400" by "5" "m", "LOCK: how far off the shock of it breaks things and throws light mechs";
        joust_wave = "260", "0" ..= "2000" by "10" "armor", "LOCK: what it does to them close by";
        joust_bot = "55", "0" ..= "100" by "5" "%", "HEAD-ON: how often the bot answers a launch at it with its own";
        joust_off = "0.05", "0" ..= "0.5" by "0.0083" "s", "LOCK: how far off the bot's press is, on average";
        joust_rest = "12", "0" ..= "120" by "1" "s", "HEAD-ON: how long the bot doesn't answer after it did, at least";
        normal_jousts = "50", "0" ..= "100" by "5" "%", "NORMAL: how often the bot answers a launch at it with its own";
        normal_off = "0.1", "0" ..= "0.5" by "0.0083" "s", "NORMAL: how far off the bot's press is, on average";
        easy_jousts = "40", "0" ..= "100" by "5" "%", "EASY: how often the bot answers a launch at it with its own";
        easy_off = "0.17", "0" ..= "0.5" by "0.0083" "s", "EASY: how far off the bot's press is, on average";
    }
    limb {
        limb_on = "0", "0" ..= "1" by "1" "", "COMING APART: 1 has enemy mechs lose an arm once they are badly hit, 0 leaves that out";
        limb_at = "40", "0" ..= "100" by "5" "% of the armor", "COMING APART: with this much left";
        limb_reels = "0.5", "0" ..= "5" by "0.05" "s", "COMING APART: how long whoever loses one staggers";
        limb_slow = "50", "0" ..= "300" by "10" "% longer", "COMING APART: how much longer a weapon for both hands takes in one";
    }
    practice {
        practice_nerve = "1", "0" ..= "60" by "0.25" "s", "PRACTICE RANGE: how long your nerve takes to fill by itself";
        practice_core = "2", "0" ..= "60" by "0.25" "s", "PRACTICE RANGE: how long your core does, once what it did is over";
    }
    bot {
        bot_fights = "1", "0" ..= "1" by "1" "", "0 makes the bot hold its fire";
        bot_moves = "1", "0" ..= "1" by "1" "", "0 makes the bot stand still";
        bot_aim = "150", "10" ..= "1000" by "10" "deg/s", "How fast the bot turns its aim";
        bot_dodge = "55", "0" ..= "100" by "5" "%", "How often the bot tries to dodge what is about to hit it";
        bot_range = "190", "50" ..= "900" by "10" "m", "How far off the bot likes to fight";
        bot_wait = "0.7", "0" ..= "10" by "0.1" "s", "How long, on average, the bot waits with a weapon ready";
    }
    levels {
        normal_miss = "3.5", "0" ..= "20" by "0.25" "deg", "NORMAL: how far off its line a shot can go. Less at somebody who is slow, and nothing at somebody who stands";
        normal_aim = "120", "10" ..= "1000" by "10" "deg/s", "NORMAL: how fast the bot turns its aim";
        normal_dodge = "35", "0" ..= "100" by "5" "%", "NORMAL: how often it tries to dodge";
        normal_late = "0.05", "0" ..= "1" by "0.0167" "s", "NORMAL: how much later it does than it could";
        normal_wait = "0.9", "0" ..= "10" by "0.1" "s", "NORMAL: how long, on average, it waits with a weapon ready";
        normal_gap = "0.4", "0" ..= "5" by "0.05" "s", "NORMAL: at least this long between opening fire with two weapons";
        normal_attack = "9", "0.5" ..= "60" by "0.5" "s", "NORMAL: how long, on average, it attacks before it holds its fire";
        normal_lull = "2.5", "0" ..= "30" by "0.25" "s", "NORMAL: and how long it holds it. 0 is never";
        normal_nerve = "4", "0" ..= "60" by "0.5" "s", "NORMAL: how long, on average, it takes to use the reprisal it has ready";
        normal_reprisal = "30", "0" ..= "200" by "5" "%", "NORMAL: how much of its damage the reprisal of a bot does. Speed adds nothing to its shots";
        normal_flank = "25", "0" ..= "100" by "5" "%", "NORMAL: how often it goes round a guard and doesn't just strike at it";
        normal_blade = "12", "0" ..= "100" by "1" "%", "NORMAL: how readily it draws its blade, next to a hard one";
        normal_hesitate = "4", "0" ..= "10" by "0.1" "s", "NORMAL: how long it lets a chance to strike with its blade go by, on average";
        easy_miss = "6", "0" ..= "20" by "0.25" "deg", "EASY: how far off its line a shot can go. Less at somebody who is slow, and nothing at somebody who stands";
        easy_aim = "80", "10" ..= "1000" by "10" "deg/s", "EASY: how fast the bot turns its aim";
        easy_dodge = "15", "0" ..= "100" by "5" "%", "EASY: how often it tries to dodge";
        easy_late = "0.1", "0" ..= "1" by "0.0167" "s", "EASY: how much later it does than it could";
        easy_wait = "1.3", "0" ..= "10" by "0.1" "s", "EASY: how long, on average, it waits with a weapon ready";
        easy_gap = "0.8", "0" ..= "5" by "0.05" "s", "EASY: at least this long between opening fire with two weapons";
        easy_attack = "7", "0.5" ..= "60" by "0.5" "s", "EASY: how long, on average, it attacks before it holds its fire";
        easy_lull = "3.5", "0" ..= "30" by "0.25" "s", "EASY: and how long it holds it. 0 is never";
        easy_nerve = "9", "0" ..= "60" by "0.5" "s", "EASY: how long, on average, it takes to use the reprisal it has ready";
        easy_reprisal = "10", "0" ..= "200" by "5" "%", "EASY: how much of its damage the reprisal of a bot does. Speed adds nothing to its shots";
        easy_flank = "0", "0" ..= "100" by "5" "%", "EASY: how often it goes round a guard and doesn't just strike at it";
        easy_blade = "6", "0" ..= "100" by "1" "%", "EASY: how readily it draws its blade, next to a hard one";
        easy_hesitate = "5", "0" ..= "10" by "0.1" "s", "EASY: how long it lets a chance to strike with its blade go by, on average";
    }
    battle {
        battle_strength = "200", "1" ..= "2000" by "5" "", "What each side can lose before it has lost: a full mech is 4 and a light one 1. From the next restart";
        troop_armor = "130", "10" ..= "5000" by "10" "armor", "LIGHT MECH: what it takes before it is destroyed";
        troop_speed = "34", "0" ..= "150" by "2" "m/s", "LIGHT MECH: how fast it goes";
        troop_accel = "90", "10" ..= "2000" by "10" "m/s2", "LIGHT MECH: how fast it gets to speed, stops and turns";
        troop_turn = "160", "10" ..= "3000" by "10" "deg/s", "LIGHT MECH: how fast it turns to its target";
        troop_range = "170", "30" ..= "600" by "10" "m", "LIGHT MECH: how far from its target it stands. One with rockets stands half as far again";
        troop_reload = "3.2", "0.2" ..= "30" by "0.1" "s", "LIGHT MECH: from one shot to the next";
        troop_gap = "0.55", "0" ..= "5" by "0.05" "s", "LIGHT MECH: at least this long between two of them opening fire on the same full mech";
        troop_spread = "1.2", "0" ..= "15" by "0.1" "deg", "LIGHT MECH: how far off its line a shot can go";
        troop_trample = "95", "10" ..= "500" by "5" "m/s", "LIGHT MECH: a full mech this fast goes straight through it";
        lance_damage = "120", "0" ..= "2000" by "10" "armor", "LANCE: damage";
        lance_speed = "430", "50" ..= "3000" by "10" "m/s", "LANCE: speed of the bolt. Lower is easier to dodge";
        lance_windup = "0.6", "0" ..= "3" by "0.05" "s", "LANCE: it glows this long before it fires, which is the warning";
        lance_impact = "20", "0" ..= "500" by "2" "impact", "LANCE: how far one hit goes toward a stagger";
        lance_push = "14", "0" ..= "200" by "2" "m/s", "LANCE: how hard a hit shoves the target";
        rocket_count = "4", "1" ..= "24" by "1" "", "ROCKETS: how many at a time";
        rocket_damage = "44", "0" ..= "1000" by "2" "armor", "ROCKETS: damage of each";
        rocket_speed = "190", "20" ..= "1000" by "10" "m/s", "ROCKETS: top speed";
        rocket_impact = "8", "0" ..= "500" by "1" "impact", "ROCKETS: how far each goes toward a stagger";
    }
    kinds {
        army_more = "15", "0" ..= "200" by "5" "%", "MIXED ARMY: how much more its side can lose, as none of them has rockets. From the next restart";
        fleet_less = "10", "0" ..= "95" by "5" "%", "MIXED ARMY: in open space it can lose this much less, as those are better than what they stand in for";
        chatter_damage = "12", "0" ..= "500" by "1" "armor", "MACHINE GUN: damage of each round of a Drummer or a Skate";
        chatter_speed = "560", "50" ..= "3000" by "10" "m/s", "MACHINE GUN: speed of a round";
        chatter_gap = "0.0667", "0.0167" ..= "1" by "0.0167" "s", "MACHINE GUN: from one round to the next";
        chatter_spread = "1", "0" ..= "15" by "0.1" "deg", "MACHINE GUN: how far off its line a round can go";
        chatter_impact = "2", "0" ..= "500" by "1" "impact", "MACHINE GUN: how far each goes toward a stagger";
        chatter_push = "1", "0" ..= "200" by "1" "m/s", "MACHINE GUN: how hard each shoves the target";
        wreck_push = "40", "0" ..= "400" by "5" "m/s", "WRECKS: how hard one that bursts throws those beside it";
        drum_armor = "170", "10" ..= "5000" by "10" "armor", "DRUMMER: what it takes before it is destroyed";
        drum_speed = "26", "0" ..= "150" by "2" "m/s", "DRUMMER: how fast it walks";
        drum_range = "150", "30" ..= "600" by "10" "m", "DRUMMER: how far from its target it stands";
        drum_windup = "0.7", "0" ..= "3" by "0.05" "s", "DRUMMER: its gun spins this long before the first round, which is the warning";
        drum_rounds = "40", "1" ..= "200" by "1" "", "DRUMMER: rounds in one stream";
        drum_reload = "7", "0.2" ..= "30" by "0.1" "s", "DRUMMER: from the start of one stream to the next. What is left after the stream is the time to hit back";
        drum_turn = "11", "0" ..= "360" by "1" "deg/s", "DRUMMER: how fast the stream follows. Lower is easier to outrun";
        drum_most = "3", "1" ..= "60" by "1" "", "DRUMMER: at most so many fire at the same target at a time";
        drum_burst = "340", "0" ..= "2000" by "10" "armor", "DRUMMER: what its drum does to those of its side beside it when it is shot down";
        drum_reach = "38", "0" ..= "200" by "2" "m", "DRUMMER: how far that reaches";
        drum_fuse = "0.2", "0.0167" ..= "2" by "0.0167" "s", "DRUMMER: how long after that the drum goes up";
        stoke_armor = "480", "10" ..= "5000" by "10" "armor", "STOKER: what it takes before it is destroyed, while its guns don't glow";
        stoke_speed = "20", "0" ..= "150" by "2" "m/s", "STOKER: how fast it walks";
        stoke_range = "210", "30" ..= "600" by "10" "m", "STOKER: how far from its target it stands";
        stoke_windup = "1.5", "0.1" ..= "5" by "0.05" "s", "STOKER: its guns glow this long before they fire, and one hit blows it up";
        stoke_flash = "0.3", "0" ..= "2" by "0.0167" "s", "STOKER: how long before that its aim stands still. This is the time to dodge";
        stoke_reload = "6.5", "0.2" ..= "30" by "0.1" "s", "STOKER: from one time that it opens fire to the next";
        stoke_most = "2", "1" ..= "60" by "1" "", "STOKER: at most so many have their guns glow for the same target";
        stoke_damage = "240", "0" ..= "2000" by "10" "armor", "STOKER: damage of each of its two bolts";
        stoke_bolt = "560", "50" ..= "3000" by "10" "m/s", "STOKER: speed of a bolt";
        stoke_size = "3", "0.5" ..= "12" by "0.5" "m", "STOKER: half the width of a bolt";
        stoke_blast = "12", "0" ..= "80" by "1" "m", "STOKER: how far a bolt reaches where it bursts";
        stoke_impact = "34", "0" ..= "500" by "2" "impact", "STOKER: how far a bolt goes toward a stagger";
        stoke_push = "36", "0" ..= "200" by "2" "m/s", "STOKER: how hard a bolt shoves the target";
        stoke_spark = "25", "0" ..= "1000" by "5" "armor", "STOKER: a hit this hard sets off guns that glow";
        stoke_burst = "700", "0" ..= "2000" by "10" "armor", "STOKER: what that does to those of its side beside it";
        stoke_reach = "46", "0" ..= "200" by "2" "m", "STOKER: how far that reaches";
        skate_armor = "90", "10" ..= "5000" by "10" "armor", "SKATE: what it takes before it is destroyed";
        skate_speed = "62", "0" ..= "300" by "2" "m/s", "SKATE: how fast it circles";
        skate_accel = "120", "10" ..= "2000" by "10" "m/s2", "SKATE: how fast it gets to speed and turns";
        skate_range = "170", "30" ..= "600" by "10" "m", "SKATE: how far from its target it circles";
        skate_height = "70", "0" ..= "300" by "5" "m", "SKATE: and how high over it";
        skate_windup = "0.6", "0" ..= "3" by "0.05" "s", "SKATE: from when its gun begins to spin to its dive, which is the warning";
        skate_dive = "100", "0" ..= "300" by "5" "m/s", "SKATE: how fast it comes down, in a straight line";
        skate_time = "2", "0.1" ..= "10" by "0.1" "s", "SKATE: how long it dives at most";
        skate_rounds = "22", "1" ..= "200" by "1" "", "SKATE: rounds in one dive";
        skate_reload = "6", "0.2" ..= "30" by "0.1" "s", "SKATE: from one dive to the next";
        skate_turn = "14", "0" ..= "360" by "1" "deg/s", "SKATE: how fast the stream follows as it dives";
        skate_burst = "300", "0" ..= "2000" by "10" "armor", "SKATE: what its wreck does to those of its side where it comes down";
        skate_reach = "26", "0" ..= "200" by "2" "m", "SKATE: how far that reaches";
        gar_armor = "90", "10" ..= "5000" by "10" "armor", "GARFISH: what it takes before it is destroyed";
        gar_speed = "105", "0" ..= "300" by "5" "m/s", "GARFISH: how fast it darts";
        gar_accel = "360", "10" ..= "2000" by "10" "m/s2", "GARFISH: how fast it turns and stops";
        gar_range = "170", "30" ..= "600" by "10" "m", "GARFISH: how far from its target it keeps";
        gar_dart = "0.7", "0.1" ..= "5" by "0.05" "s", "GARFISH: how long it goes one way";
        gar_windup = "0.6", "0.1" ..= "3" by "0.05" "s", "GARFISH: it stands still and glows this long before it fires. This is the time to hit it, and to dodge";
        gar_reload = "3", "0.2" ..= "30" by "0.1" "s", "GARFISH: from one shot to the next";
        gar_damage = "120", "0" ..= "2000" by "10" "armor", "GARFISH: damage";
        gar_bolt = "560", "50" ..= "3000" by "10" "m/s", "GARFISH: speed of the bolt";
        group_armor = "460", "10" ..= "5000" by "10" "armor", "GROUPER: what it takes before it is destroyed, from ahead";
        group_behind = "300", "100" ..= "1000" by "10" "%", "GROUPER: what a hit from behind counts, where its tanks are";
        group_speed = "24", "0" ..= "300" by "2" "m/s", "GROUPER: how fast it flies";
        group_turn = "32", "0" ..= "3000" by "2" "deg/s", "GROUPER: how fast it turns. Lower is easier to get behind";
        group_range = "320", "30" ..= "900" by "10" "m", "GROUPER: how far from its target it keeps";
        group_windup = "1.4", "0.1" ..= "5" by "0.05" "s", "GROUPER: it glows this long before it fires, which is the warning";
        group_flash = "0.35", "0" ..= "2" by "0.0167" "s", "GROUPER: how long before that its aim stands still. This is the time to dodge";
        group_reload = "6", "0.2" ..= "30" by "0.1" "s", "GROUPER: from one shot to the next";
        group_most = "2", "1" ..= "60" by "1" "", "GROUPER: at most so many have their guns glow for the same target";
        group_damage = "440", "0" ..= "2000" by "10" "armor", "GROUPER: damage";
        group_bolt = "760", "50" ..= "3000" by "10" "m/s", "GROUPER: speed of the bolt";
        group_size = "4", "0.5" ..= "12" by "0.5" "m", "GROUPER: half the width of the bolt";
        group_blast = "10", "0" ..= "80" by "1" "m", "GROUPER: how far it reaches where it bursts";
        group_impact = "60", "0" ..= "500" by "2" "impact", "GROUPER: how far it goes toward a stagger";
        group_push = "50", "0" ..= "200" by "2" "m/s", "GROUPER: how hard it shoves the target";
        group_burst = "460", "0" ..= "2000" by "10" "armor", "GROUPER: what its tanks do to those of its side beside it when it is shot down";
        group_reach = "60", "0" ..= "200" by "2" "m", "GROUPER: how far that reaches";
        group_fuse = "0.35", "0.0167" ..= "2" by "0.0167" "s", "GROUPER: how long after that they go up";
    }
    cover {
        cover_near = "200", "20" ..= "900" by "10" "m", "DEPTH: whoever is this near counts for how deep in it you are";
        cover_foes = "7", "1" ..= "60" by "1" "", "DEPTH: so many more enemies than friends near you is as deep as it gets. A full mech counts for 3";
        cover_gap = "1.6", "0" ..= "10" by "0.1" "s", "LIGHT MECH: from one that aims at you to the next, at the edge. The others miss on purpose";
        cover_deep_gap = "0.4", "0" ..= "10" by "0.05" "s", "LIGHT MECH: the same in the thick of it";
        cover_easy = "30", "0" ..= "100" by "5" "%", "EASY: how much less deep in it you count as";
        cover_hard = "35", "0" ..= "100" by "5" "%", "HARD: how much deeper in it you count as";
        cover_two = "12", "0" ..= "100" by "2" "%", "TWO PEOPLE: how much more a side can lose that has both of them. What isn't aimed at them costs it more of the others. From the next battle";
        troop_lag = "80", "0" ..= "300" by "5" "%", "LIGHT MECH: how far its shots can fall behind a full mech at boost speed, of the way it goes until they arrive. Twice as fast, twice that";
    }
    mission {
        tank_burn = "42", "0" ..= "300" by "2" "s", "How long the tanks for the way in feed the afterburner. From the next restart";
        goal_repair = "900", "0" ..= "20000" by "50" "armor", "What the player gets back for each goal reached";
        target_repair = "600", "0" ..= "20000" by "50" "armor", "And for each thing destroyed that had to be";
        gun_pace = "100", "10" ..= "500" by "10" "% of normal", "GUNS: how fast they take turns";
        gun_warning = "0.8", "0.1" ..= "5" by "0.05" "s", "GUNS: how long a line follows its target before it stands still";
        gun_holds = "0.45", "0.05" ..= "3" by "0.05" "s", "GUNS: how long it stands still before it burns. That is the time to get off it";
        gun_impact = "12", "0" ..= "500" by "2" "impact", "GUNS: how far one hit goes toward a stagger";
        gun_armor = "240", "10" ..= "20000" by "10" "armor", "GUNS: what one takes before it is destroyed";
        needle_damage = "170", "0" ..= "5000" by "10" "armor", "NEEDLE: damage of its one beam";
        scythe_damage = "210", "0" ..= "5000" by "10" "armor", "SCYTHE: damage of its sweeping beam";
        rake_damage = "140", "0" ..= "5000" by "10" "armor", "RAKE: damage of each of its beams";
        lamp_damage = "500", "0" ..= "5000" by "10" "armor", "THE LAMP: damage";
        lamp_armor = "2600", "10" ..= "20000" by "100" "armor", "THE LAMP: what it takes";
        generator_armor = "1500", "10" ..= "20000" by "50" "armor", "GENERATORS: what one takes";
        drive_armor = "1200", "10" ..= "20000" by "50" "armor", "THE DRIVES: what one takes while it is open";
        drive_burns = "3.5", "0" ..= "20" by "0.1" "s", "THE DRIVES: how long one burns, and is shut";
        drive_opens = "3.2", "0.1" ..= "20" by "0.1" "s", "THE DRIVES: and how long it stands open after that";
        plume_damage = "420", "0" ..= "5000" by "10" "armor/s", "THE DRIVES: what their fire does to whoever is in it";
        chunk_damage = "260", "0" ..= "5000" by "10" "armor", "BURNING PIECES: what flying into one costs";
        fall_time = "170", "10" ..= "900" by "5" "s", "THE FALL: how long there is for the drives";
        head_gains = "150", "0" ..= "300" by "2" "m/s", "THE FALL: how fast its head comes nearer to whoever holds the great cannon";
        last_fall = "100", "10" ..= "900" by "5" "s", "THE FALL: how long there is for the heart";
        shot_charge = "5.5", "0.2" ..= "20" by "0.1" "s", "THE GREAT SHOT: how long it gathers";
        shot_burn = "2.2", "0.2" ..= "10" by "0.1" "s", "THE GREAT SHOT: how long it burns";
        heart_holds = "1.2", "0.1" ..= "10" by "0.1" "s", "THE HEART: how long it stands up to the great shot";
        house_armor = "700", "1" ..= "20000" by "50" "armor", "HOUSES: what a low one takes";
        gate_armor = "900", "1" ..= "20000" by "50" "armor", "GATE: what a leaf of it takes. A mech on its afterburner goes through";
    }
    keep {
        dynamo_armor = "420", "10" ..= "20000" by "10" "armor", "DYNAMOS: what one takes with its shell up";
        dynamo_shell = "12", "0" ..= "100" by "2" "%", "DYNAMOS: how much of a shot gets through the shell";
        dynamo_hears = "430", "50" ..= "2000" by "10" "m", "DYNAMOS: how near somebody has to be for one to wake";
        dynamo_gathers = "1.7", "0.2" ..= "20" by "0.1" "s", "DYNAMOS: how long one gathers before it strikes. That is the warning";
        dynamo_reach = "130", "10" ..= "1000" by "5" "m", "DYNAMOS: how far that reaches, to every side";
        dynamo_damage = "320", "0" ..= "5000" by "10" "armor", "DYNAMOS: what it does";
        dynamo_opens = "3.6", "0.2" ..= "30" by "0.1" "s", "DYNAMOS: how long the shell is up after that";
        dynamo_rests = "1.8", "0" ..= "30" by "0.1" "s", "DYNAMOS: how long it is shut before it gathers again";
        lamp_rests = "3.5", "0" ..= "60" by "0.5" "s", "THE LAMP: from one beam to the next once it has nothing else left";
        brace_armor = "900", "10" ..= "20000" by "50" "armor", "BRACES: what the foot of one takes. The lamp's beam burns through one";
        hinge_armor = "1200", "10" ..= "20000" by "50" "armor", "THE HINGE: what the last thing that holds the lighthouse takes";
    }
    blaze {
        duel_rival = "80", "1" ..= "500" by "5" "% of normal", "DUEL OF BLADES: what a hit does to the rival";
        duel_player = "80", "1" ..= "500" by "5" "% of normal", "DUEL OF BLADES: what a hit does to the player";
        duel_windup = "0.4", "0.05" ..= "2" by "0.05" "s", "DUEL OF BLADES: how long the rival winds up. That is the warning";
        hall_time = "50", "5" ..= "600" by "5" "s", "BURNING SHIP: how long a hall holds if nobody has lost enough before that";
        last_hall_time = "85", "10" ..= "600" by "5" "s", "BURNING SHIP: and the last one, which is all the time there is";
        front_waits = "1.2", "0" ..= "20" by "0.1" "s", "WALL OF FIRE: how long it waits once a hall goes";
        front_speed = "72", "5" ..= "400" by "2" "m/s", "WALL OF FIRE: how fast it comes";
        front_burn = "420", "0" ..= "20000" by "20" "armor/s", "WALL OF FIRE: what it does to whoever is in it";
        ring_burn = "180", "0" ..= "20000" by "10" "armor/s", "RING OF FIRE: the same for the last hall";
        vent_burn = "150", "0" ..= "20000" by "10" "armor/s", "ENGINES: what the fire from the deck does";
        well_burn = "200", "0" ..= "20000" by "10" "armor", "THE WELL: what falling into it costs";
        girder_damage = "380", "0" ..= "20000" by "10" "armor", "GIRDERS: what it costs to be under one";
        girder_impact = "100", "0" ..= "500" by "5" "impact", "GIRDERS: how far that goes toward a stagger";
        girder_armor = "300", "1" ..= "5000" by "10" "armor", "GIRDERS: what cuts through one that lies there";
        girder_gap = "3.2", "0.2" ..= "60" by "0.1" "s", "GIRDERS: from one to the next, on average";
        plate_gap = "1.7", "0.1" ..= "60" by "0.1" "s", "THE WELL: from one plate of its deck to the next, on average";
    }
    gale {
        air_speed = "44", "0" ..= "150" by "1" "m/s", "THE BREACH: how fast the air carries whoever flies, far from the hole. Beside it, twice that";
        air_feet = "30", "0" ..= "100" by "5" "% of that", "THE BREACH: and whoever has their feet on the ground";
        air_weight = "50", "0" ..= "100" by "5" "%", "THE BREACH: how much of a difference tons make to that. 100 blows a mech of 200 tons half as far";
        gust_adds = "45", "0" ..= "200" by "5" "%", "GUSTS: how much harder it blows in one";
        air_out = "7", "0.5" ..= "60" by "0.5" "s", "OUTSIDE: how long the player has to get back in";
        wreck_gap = "0.55", "0.05" ..= "20" by "0.05" "s", "WRECKAGE: from one piece to the next, at least. Up to twice that, and half of it in a gust";
        wreck_damage = "100", "0" ..= "500" by "5" "% of normal", "WRECKAGE: what being struck by it costs";
        tower_damage = "300", "0" ..= "5000" by "10" "armor", "THE TOWER: what being in its way costs";
        lash_damage = "260", "0" ..= "5000" by "10" "armor", "CABLES: what one does to a full mech when it is cut and whips across the street";
        breach_rival = "80", "1" ..= "500" by "5" "% of normal", "THE BREACH: what a hit does to the rival";
        breach_player = "50", "1" ..= "500" by "5" "% of normal", "THE BREACH: what a hit does to the player";
        anchor_armor = "260", "10" ..= "20000" by "50" "armor", "CABLES: what the anchor of one takes. One cut of the blade is more";
        ram_armor = "2000", "10" ..= "20000" by "50" "armor", "RAMS: what one takes";
    }
    launch {
        rocket_armor = "10000", "100" ..= "30000" by "500" "armor", "THE ROCKET: what its hull takes. From the next restart";
        rocket_repair = "1000", "0" ..= "20000" by "100" "armor", "THE ROCKET: what it gets back for each goal reached";
        rocket_share = "60", "0" ..= "500" by "5" "%", "THE ROCKET: how much of a light mech's damage gets through its hull";
        siege_time = "18", "5" ..= "120" by "1" "s", "THE PAD: how long the siege guns have before the next attack";
        raid_time = "13", "5" ..= "120" by "1" "s", "THE PAD: how long the raiders have";
        torch_time = "16", "6" ..= "120" by "1" "s", "THE PAD: how long the beam from space has until the rocket is off";
        light_time = "5", "1" ..= "60" by "1" "s", "THE ENGINES: how long they burn before the clamps let go";
        chase_speed = "330", "50" ..= "390" by "10" "m/s", "THE CHASE: how fast the rocket gets until it is caught";
        chase_slow = "110", "10" ..= "390" by "10" "m/s", "THE CHASE: how far it throttles back for whoever fell behind, once";
        chase_again = "14", "4" ..= "60" by "1" "s", "THE CHASE: how long it does that for";
        climb_time = "18", "1" ..= "120" by "1" "s", "THE CLIMB: how long until its boosters are nearly spent";
        spent_time = "11", "1" ..= "60" by "1" "s", "THE CLIMB: how long there is to get above them";
        breaker_armor = "2200", "10" ..= "20000" by "50" "armor", "SIEGE GUNS: what one takes";
        breaker_damage = "420", "0" ..= "5000" by "10" "armor", "SIEGE GUNS: damage to a mech in their beam";
        breaker_bite = "950", "0" ..= "20000" by "50" "armor", "SIEGE GUNS: what one beam takes off the rocket";
        charge_weak = "300", "100" ..= "1000" by "25" "% of the usual", "SIEGE GUNS, RAIDERS, GUNSHIPS: damage to one that is about to shoot";
        raider_armor = "420", "10" ..= "20000" by "20" "armor", "RAIDERS: what one takes";
        raider_bite = "650", "0" ..= "20000" by "50" "armor", "RAIDERS: what one beam takes off the rocket";
        spotter_armor = "440", "10" ..= "20000" by "10" "armor", "BEAM FROM SPACE: what the one takes that shows it the way";
        torch_bite = "3000", "0" ..= "20000" by "100" "armor", "BEAM FROM SPACE: what it takes off the rocket if it gets there";
        torch_damage = "900", "0" ..= "10000" by "50" "armor per s", "BEAM FROM SPACE: damage to a mech in it";
        gunship_armor = "740", "10" ..= "20000" by "10" "armor", "GUNSHIPS: what one takes";
        gunship_damage = "210", "0" ..= "5000" by "10" "armor", "GUNSHIPS: damage of their sweeping beam";
        gunship_bite = "120", "0" ..= "20000" by "10" "armor", "GUNSHIPS: what one beam takes off the rocket";
        backwash_damage = "150", "0" ..= "5000" by "10" "armor", "EXHAUST: what falling off the rocket costs. It throws you back up";
    }
    stand {
        stand_charge = "24", "5" ..= "120" by "1" "s", "THE CHARGE: how long it goes on if nobody gets through";
        stand_breaks = "7", "1" ..= "100" by "1" "", "THE CHARGE: how many of them the player has to break for it to be over sooner";
        stand_crawl = "26", "0" ..= "100" by "1" "m/s", "CRAWLERS: how fast they wade in";
        stand_mast = "620", "10" ..= "20000" by "20" "armor", "CRAWLERS: what the mast on one takes";
        stand_cuts = "2.5", "0" ..= "50" by "0.5" "% per s", "CRAWLERS: what one takes off the cable once it is there";
        stand_blast = "160", "0" ..= "5000" by "10" "armor", "CRAWLERS: damage to whoever is beside one that blows up";
        stand_repair = "350", "0" ..= "20000" by "50" "armor", "CRAWLERS: what the player gets back for each";
        stand_stay = "700", "10" ..= "20000" by "20" "armor", "SIEGE GUNS: what holds up the tower over one takes";
        stand_bite = "13", "0" ..= "100" by "1" "%", "SIEGE GUNS: what one beam takes off the cable";
        stand_line = "26", "5" ..= "120" by "1" "s", "THE LINE: how long it holds at most";
        stand_slam = "1600", "0" ..= "5000" by "10" "armor", "THE FRIEND: what coming down beside somebody does to them";
        stand_shared = "40", "1" ..= "500" by "5" "% of normal", "THE FRIEND: what a hit does to the player while there are two of them";
        stand_waits = "26", "5" ..= "300" by "1" "s", "THE LIFT: how long until the cable starts to give";
        stand_frays = "2.5", "0" ..= "50" by "0.5" "% per s", "THE LIFT: how fast it does";
    }
    white {
        white_shelf = "40", "1" ..= "5000" by "5" "armor", "SNOW ON THE FRONTS: what it takes to break it off";
        white_slide = "240", "0" ..= "5000" by "10" "armor", "SNOW ON THE FRONTS: damage to a full mech under it";
        white_cools = "420", "0" ..= "5000" by "10" "armor", "SNOW ON THE FRONTS: what it takes off Cinder, who is hot. It stops them for a moment as well";
        white_guard = "45", "1" ..= "500" by "5" "% of normal", "CINDER: what a hit of theirs does to the player here";
        white_bored = "70", "5" ..= "600" by "5" "s", "CINDER: how long until they let the player by anyway";
        white_mark = "13", "2" ..= "60" by "1" "m", "THE THREE SHOTS: how near to the middle of the mark one has to be";
        white_eye = "1", "0.1" ..= "10" by "0.05" "s", "SECOND SHOT: how long the eye is open. Longer on easy, shorter on hard";
        white_holds = "0.95", "0.1" ..= "10" by "0.05" "s", "THIRD SHOT: how long the light stands still before it fires. Longer on easy, shorter on hard";
        white_ring = "190", "0" ..= "5000" by "10" "armor", "THE SHIELD: damage of a ring that it lets go, right beside it";
        white_light = "420", "0" ..= "5000" by "10" "armor", "THIRD SHOT: damage of the light when it fires";
    }
    deep {
        deep_mine_armor = "40", "1" ..= "5000" by "5" "armor", "MINES: what it takes to set one off, or to open a cradle";
        deep_mine = "900", "0" ..= "5000" by "10" "armor", "MINES: damage right beside one. It hurts everybody";
        deep_mine_reach = "46", "5" ..= "300" by "1" "m", "MINES: how far that reaches, and how near another one has to be to go off as well";
        deep_guard = "60", "1" ..= "500" by "5" "% of normal", "VIGIL: what a hit of theirs does to the player here";
        deep_bored = "75", "5" ..= "600" by "5" "s", "VIGIL: how long until they let the player by anyway";
        deep_speed = "42", "5" ..= "200" by "1" "m/s", "SUBMARINE: how fast it goes round with its lamps lit";
        deep_dark_speed = "50", "5" ..= "200" by "1" "m/s", "SUBMARINE: and with its lamps out";
        deep_run_speed = "118", "20" ..= "300" by "2" "m/s", "SUBMARINE: how fast it comes at the player";
        deep_listens = "10", "2" ..= "60" by "0.5" "s", "SONAR: from one ring to the next. Longer on easy, shorter on hard";
        deep_torpedo = "420", "0" ..= "5000" by "10" "armor", "TORPEDOES: damage of each";
        deep_torpedo_reach = "26", "1" ..= "200" by "1" "m", "TORPEDOES: how far a burst reaches";
        deep_torpedo_speed = "88", "10" ..= "300" by "2" "m/s", "TORPEDOES: how fast they run";
        deep_charge = "620", "0" ..= "5000" by "10" "armor", "CHARGES: damage of each that falls from its belly";
        deep_charge_reach = "38", "1" ..= "200" by "1" "m", "CHARGES: how far a burst reaches";
        deep_ram = "700", "0" ..= "5000" by "10" "armor", "SUBMARINE: damage of its bow at speed";
        deep_crush = "60", "0" ..= "1000" by "5" "armor", "THE TRENCH: what the weight of the water takes three times a second, deep in it";
    }
    rend {
        rend_most = "320", "110" ..= "600" by "10" "m/s", "BLADE IN THE HULL: how fast it goes down the long line";
        rend_round = "260", "110" ..= "600" by "10" "m/s", "BLADE IN THE HULL: how fast it goes round the neck";
        rend_spine = "98", "5" ..= "100" by "1" "%", "BLADE IN THE HULL: how much of the line along the arm has to be cut";
        rend_neck = "60", "5" ..= "100" by "5" "%", "BLADE IN THE HULL: how much of each line round the neck has to be. The rest tears";
        chase_first = "1.2", "0" ..= "20" by "0.1" "s", "THE CHASE: how long the rival keeps ahead of whoever cuts before they strike";
        chase_every = "2.1", "0.2" ..= "20" by "0.1" "s", "THE CHASE: and before each further strike. Longer on easy and normal";
        station_rival = "80", "1" ..= "500" by "5" "% of normal", "DUEL ON THE STATION: what a hit does to the rival";
        station_player = "35", "1" ..= "500" by "5" "% of normal", "DUEL ON THE STATION: what a hit does to the player";
        station_spares = "75", "0" ..= "100" by "5" "% of armor", "DUEL ON THE STATION: what the rival keeps until the arm comes free";
        wreck_rival = "100", "1" ..= "1000" by "5" "% of normal", "THE WRECK: what a hit does to the rival";
        wreck_player = "95", "1" ..= "1000" by "5" "% of normal", "THE WRECK: what a hit does to the player";
        wreck_spares = "40", "0" ..= "100" by "5" "% of armor", "THE WRECK: what the rival keeps until the first piece goes, and half of it until the second";
        wreck_first = "7.5", "1" ..= "60" by "0.5" "s", "THE WRECK: how long until the first piece goes, and from there to the second";
        wreck_time = "120", "10" ..= "600" by "5" "s", "THE WRECK: how long until the last of it goes";
        wreck_hurts = "420", "0" ..= "5000" by "10" "armor", "THE WRECK: what being on a piece of it that goes costs";
    }
    gnomon {
        gnomon_first = "4.5", "1" ..= "60" by "0.5" "s", "THE GNOMON: how long until it takes aim for the first time";
        gnomon_rests = "5.4", "1" ..= "60" by "0.2" "s", "THE GNOMON: how long it rests after a shot";
        gnomon_gathers = "3.2", "0.5" ..= "20" by "0.2" "s", "THE GNOMON: how long it gathers for the next one";
        gnomon_holds = "0.8", "0" ..= "5" by "0.1" "s", "THE GNOMON: how much of that its aim stands still for";
        gnomon_burns = "1.2", "0.2" ..= "10" by "0.1" "s", "THE GNOMON: how long it burns";
        gnomon_hurts = "30", "0" ..= "100" by "1" "% of armor", "THE GNOMON: what a whole shot costs the player";
        gnomon_rival = "100", "0" ..= "100" by "1" "% of armor", "THE GNOMON: what a whole shot costs the rival";
        gnomon_wreck = "2", "1" ..= "20" by "1" "shots", "THE GNOMON: how many a large wreck keeps from somebody before it comes apart";
        gnomon_duel = "6", "1" ..= "60" by "0.5" "s", "THE GNOMON: how long it rests during the duel";
        gnomon_bore = "10", "1" ..= "60" by "0.5" "s", "THE GNOMON: how long it rests before the way down its barrel";
        seat_time = "45", "5" ..= "300" by "1" "s", "AT THE GNOMON: how long until the ships fire";
        seat_charge = "2.6", "0.2" ..= "20" by "0.2" "s", "AT THE GNOMON: how long the trigger is held for a full charge";
        seat_burns = "4.6", "0.5" ..= "20" by "0.2" "s", "AT THE GNOMON: how long it burns, and can be dragged across the ships";
    }
    giant {
        giant_speed = "12", "0" ..= "60" by "1" "m/s", "THE WALKING FORTRESS: how fast it walks on all of its spars";
        giant_drags = "5", "0" ..= "60" by "1" "m/s", "THE WALKING FORTRESS: how fast it drags itself on, with half of them gone";
        ankle_armor = "900", "10" ..= "20000" by "50" "armor", "THE WALKING FORTRESS: what the joint of a spar takes";
        lock_armor = "500", "10" ..= "20000" by "50" "armor", "THE WALKING FORTRESS: what a lock of its hatch takes";
        furnace_armor = "2100", "10" ..= "20000" by "50" "armor", "THE WALKING FORTRESS: what its furnace takes";
        maw_burns = "5.5", "1" ..= "30" by "0.5" "s", "ITS MAIN GUN: how long it burns";
        maw_speed = "92", "10" ..= "400" by "2" "m/s", "ITS MAIN GUN: how fast its beam runs after the player, the first time";
        maw_damage = "360", "0" ..= "5000" by "10" "armor", "ITS MAIN GUN: what being in the beam costs";
        giant_repair = "100", "0" ..= "20000" by "50" "armor", "THE WALKING FORTRESS: what the player gets back for each joint and each lock";
        step_damage = "300", "0" ..= "5000" by "10" "armor", "ITS STEPS: what the ring that goes out from one does to whoever is on the ground, close by";
        step_reach = "150", "10" ..= "1000" by "10" "m", "ITS STEPS: how far that ring goes";
        step_crush = "1100", "0" ..= "10000" by "50" "armor", "ITS STEPS: what being under one costs";
        heave_damage = "260", "0" ..= "5000" by "10" "armor", "SHAKING OFF: what it costs whoever stands on it when it heaves";
        heave_reels = "2", "0" ..= "10" by "0.1" "s", "SHAKING OFF: how long whoever guards its hatch reels then";
        spoke_damage = "420", "0" ..= "5000" by "10" "armor", "THE FURNACE: what one of its beams does";
        giant_fuse = "17", "2" ..= "120" by "1" "s", "THE FURNACE: how long there is to get away once it is broken";
    }
    drop {
        flak_damage = "200", "0" ..= "2000" by "10" "armor", "FLAK: what a burst does to whoever is in it";
        flak_warning = "2.1", "0.5" ..= "5" by "0.1" "s", "FLAK: how long a burst can be seen coming";
        shell_reach = "96", "10" ..= "300" by "2" "m", "THE SHELL: how far around it wrecks things when it strikes. A third more if it was left late";
        wake_gap = "6", "0.5" ..= "120" by "0.5" "s", "THE GARRISON: from one row of light mechs that wakes up to the next";
        lifter_armor = "900", "10" ..= "20000" by "10" "armor", "THE CARRIER: what one of its engines takes";
        start_time = "50", "5" ..= "600" by "5" "s", "THE CARRIER: how long until it goes, whatever is left of it";
    }
    survival {
        run_easy = "28", "1" ..= "200" by "2" "% of normal", "A RUN: what a hit does to the player in the first fight, on easy";
        run_normal = "34", "1" ..= "200" by "2" "% of normal", "A RUN: the same on normal";
        run_hard = "36", "1" ..= "200" by "2" "% of normal", "A RUN: the same on hard";
        run_grows = "3", "0" ..= "50" by "0.5" "% of normal", "A RUN: how much more that is with every fight";
        run_worn = "90", "10" ..= "100" by "5" "% of its armor", "A RUN: what a full mech has left in the first fight";
        run_wears = "2", "0" ..= "50" by "1" "% of its armor", "A RUN: how much more that is with every fight";
        run_rival = "65", "1" ..= "200" by "5" "% of normal", "A RUN: what a hit does to a rival who waits at the end of a leg";
        run_mends = "8", "0" ..= "100" by "2" "% of all armor", "A RUN: what the player gets back for every fight that is won";
        run_repair = "45", "0" ..= "100" by "5" "% of all armor", "A RUN: what a repair gives back, for whoever picks that";
        run_hold = "60", "5" ..= "600" by "5" "s", "A RUN: how long a fight lasts that only has to be seen out. It gets longer from one rival to the next";
        remora_heavy = "4", "0" ..= "100" by "0.5" "% of all armor", "REMORA: what a strike with the blade gives back that goes into a full mech";
        remora_light = "1.5", "0" ..= "100" by "0.5" "% of all armor", "REMORA: and into a light one";
        moray_near = "120", "10" ..= "900" by "10" "m", "MORAY, ARCHERFISH: nearer than this is close";
        moray_far = "250", "10" ..= "900" by "10" "m", "MORAY, ARCHERFISH: further off than this is far";
        moray_more = "40", "0" ..= "300" by "5" "% more", "MORAY, ARCHERFISH: how much harder a hit is from where it should come from";
        moray_less = "25", "0" ..= "100" by "5" "% less", "MORAY, ARCHERFISH: and how much less from where it shouldn't";
        slip_time = "1.2", "0" ..= "10" by "0.1" "s", "SLIPSTREAM: how long after a dash it lasts";
        slip_more = "50", "0" ..= "300" by "5" "% more", "SLIPSTREAM: how much harder a shot hits then";
        shrimp_reach = "75", "0" ..= "300" by "5" "m", "PISTOL SHRIMP: how far the air bursts around a launch";
        shrimp_damage = "320", "0" ..= "2000" by "10" "armor", "PISTOL SHRIMP: what that does in the middle of it";
        firetail_reach = "180", "100" ..= "500" by "10" "% of the usual", "FIRETAIL: how far the flame of the engines reaches";
        firetail_burn = "400", "100" ..= "1000" by "20" "% of the usual", "FIRETAIL: how hot it is";
        hammer_more = "220", "100" ..= "1000" by "10" "% of the usual", "HAMMERHEAD: what running into somebody does to them";
        charge_reach = "60", "0" ..= "300" by "5" "m", "DEPTH CHARGE: how far that which goes up reaches";
        charge_damage = "260", "0" ..= "2000" by "10" "armor", "DEPTH CHARGE: what it does in the middle of it";
        cold_loads = "0.35", "0" ..= "10" by "0.05" "s", "COLD BLOOD: how much sooner every gun is loaded for a near miss";
        cold_fills = "14", "0" ..= "200" by "1" "energy", "COLD BLOOD: what a near miss puts into the tank";
        quake_speed = "42", "0" ..= "300" by "2" "m/s", "BREAKER: coming down at least this fast slams the ground";
        quake_reach = "80", "0" ..= "300" by "5" "m", "BREAKER: how far that is felt";
        quake_damage = "300", "0" ..= "2000" by "10" "armor", "BREAKER: what it does in the middle of it";
        wind_armor = "40", "1" ..= "100" by "5" "% of all armor", "SECOND WIND: what it gets up again with";
        corner_armor = "35", "1" ..= "100" by "5" "% of all armor", "CORNERED: with less than this left, every gun loads twice as fast";
        husk_time = "9", "0.5" ..= "60" by "0.5" "s", "HUSK: after so long without a hit, the next one does nothing";
        husk_least = "40", "0" ..= "2000" by "10" "armor", "HUSK: less than this isn't worth it";
        mirror_more = "150", "0" ..= "1000" by "10" "% of what it was", "MIRROR SCALES: what a shot does that a parry sends back";
    }
    plunge {
        plunge_open = "75", "1" ..= "500" by "5" "% of normal", "THE FALL: what a hit does to the rival while its needles are out and it stands there";
        plunge_shut = "18", "1" ..= "500" by "5" "% of normal", "THE FALL: and at any other time";
        plunge_softens = "70", "5" ..= "300" by "5" "s", "THE FALL: after how long with guns the heat has softened its shell so far that it counts as open at any time";
        plunge_player = "33", "1" ..= "500" by "5" "% of normal", "THE FALL: what a hit does to the player while there are guns";
        plunge_rival = "80", "1" ..= "500" by "5" "% of normal", "THE FALL: what a blade does to the rival once there are only blades";
        plunge_blades = "120", "1" ..= "500" by "5" "% of normal", "THE FALL: and to the player";
        plunge_parried = "55", "1" ..= "500" by "5" "% of normal", "THE FALL: what a blade does to the rival where strikes can be parried";
        plunge_parries = "60", "1" ..= "500" by "5" "% of normal", "THE FALL: and to the player there";
        plunge_mends = "1000", "0" ..= "20000" by "50" "armor", "THE FALL: what the player gets back once the guns are gone";
        plunge_wears = "150", "0" ..= "500" by "5" "% more", "THE FALL: how much sooner a guard breaks once all of the air burns";
        plunge_push = "150", "0" ..= "1000" by "10" "m/s2", "THE FIRE AROUND THEM: how hard it presses back in whoever gets into it";
        plunge_burn = "60", "0" ..= "20000" by "5" "armor/s", "THE FIRE AROUND THEM: what it does to whoever is deep in it";
        pass_window = "0.7", "0.05" ..= "1.6" by "0.05" "s", "THE LAST PASS: how long before they meet a strike goes in";
        pass_costs = "260", "0" ..= "5000" by "10" "armor", "THE LAST PASS: what it costs to have missed it. It never ends the player";
    }
    goals {
        relay_ring = "55", "10" ..= "200" by "5" "m", "A RELAY: whoever is this near it counts there";
        relay_time = "5", "0.5" ..= "60" by "0.5" "s", "A RELAY: how long one full mech takes to make it its side's. Three light ones are as good as that, and with more it goes up to twice as fast";
        goal_charge = "50", "2" ..= "600" by "1" "s", "THE SIEGE GUN: how long a side that holds one relay more than the other takes to call it down. With two more it is half of that";
        goal_comes = "4", "0.5" ..= "30" by "0.5" "s", "THE SIEGE GUN: how long it takes to come down";
        goal_aims = "30", "2" ..= "300" by "1" "s", "THE SIEGE GUN: how long there is to break it before it fires";
        goal_field = "42", "20" ..= "150" by "1" "m", "ITS FIELD: this far around it nothing of the other side's gets in that was fired from outside. Half as far again in open space";
        goal_cell = "200", "5" ..= "5000" by "5" "armor", "ITS CELLS: what each of the three takes";
        goal_light = "35", "0" ..= "500" by "5" "% of normal", "ITS CELLS: what light mechs do to one";
        goal_worth = "40", "0" ..= "1000" by "5" "strength", "THE SIEGE GUN: what its shot costs the other side";
        goal_lost = "5", "0" ..= "1000" by "5" "strength", "THE SIEGE GUN: what losing it costs its own side";
        goal_strength = "40", "0" ..= "500" by "5" "% more", "A BATTLE WITH THAT: how much more each side can lose";
    }
}

impl Tuning {
    /// The parameter of this name, and nothing for a name that isn't one.
    pub fn param(name: &str) -> Option<&'static Param> {
        Self::PARAMS.iter().find(|param| param.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_default_is_in_range_and_reachable_by_name() {
        for param in Tuning::PARAMS {
            let mut tuning = Tuning::default();
            let default = param.get(&tuning);
            assert!(default >= param.min && default <= param.max, "{}", param.name);
            Tuning::param(param.name).unwrap().set(&mut tuning, Fp::MAX);
            assert_eq!(param.get(&tuning), param.max, "{}", param.name);
        }
        assert!(Tuning::param("no_such_thing").is_none());
    }
}
