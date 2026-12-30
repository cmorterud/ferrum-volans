//! The numbers that decide how it looks and handles, as opposed to how it moves: the simulation
//! never sees these. Same shape as `mech_sim::Tuning`, so the panel lists both alike.

use bevy::prelude::*;

pub struct ViewParam {
    pub name: &'static str,
    pub unit: &'static str,
    pub help: &'static str,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    get: fn(&ViewTuning) -> f32,
    set: fn(&mut ViewTuning, f32),
}

impl ViewParam {
    pub fn get(&self, tuning: &ViewTuning) -> f32 {
        (self.get)(tuning)
    }

    pub fn set(&self, tuning: &mut ViewTuning, value: f32) {
        (self.set)(tuning, value.clamp(self.min, self.max));
    }
}

macro_rules! view_tuning {
    ($($name:ident = $default:literal, $min:literal ..= $max:literal by $step:literal $unit:literal, $help:literal;)*) => {
        #[derive(Resource, Clone, Debug, PartialEq)]
        pub struct ViewTuning {
            $(#[doc = $help] pub $name: f32,)*
        }

        impl Default for ViewTuning {
            fn default() -> Self {
                Self { $($name: $default,)* }
            }
        }

        impl ViewTuning {
            pub const PARAMS: &'static [ViewParam] = &[$(ViewParam {
                name: stringify!($name),
                unit: $unit,
                help: $help,
                min: $min,
                max: $max,
                step: $step,
                get: |tuning| tuning.$name,
                set: |tuning, value| tuning.$name = value,
            },)*];
        }
    };
}

view_tuning! {
    mouse_speed = 1.0, 0.1 ..= 5.0 by 0.05 "x", "Mouse look";
    pad_speed = 1.0, 0.1 ..= 4.0 by 0.05 "x", "Right stick look";
    pad_dead_zone = 0.14, 0.02 ..= 0.4 by 0.02 "", "Share of a stick's travel ignored in the middle";
    invert_y = 0.0, 0.0 ..= 1.0 by 1.0 "", "1 makes up look down";
    track_rate = 7.0, 0.5 ..= 30.0 by 0.5 "/s", "How hard the view follows a locked target, with tracking on";
    rumble = 1.0, 0.0 ..= 1.0 by 0.1 "x", "Controller rumble";
    slow_cuts = 1.0, 0.0 ..= 1.0 by 1.0 "", "1 slows time down when a blade ends a mech, if it is yours or you are the one it ends";
    commit_slow = 0.03, 0.0 ..= 1.0 by 0.01 "x", "COMMIT: how fast the fight goes on while you decide";
    commit_decides = 6.0, 0.5 ..= 30.0 by 0.5 "s", "COMMIT: how long you have for that before it is called off";
    weapon_hints = 8.0, 0.0 ..= 60.0 by 1.0 "s", "A weapon that could have been fired for this long gets a word. 0 is never";
    fov = 58.0, 30.0 ..= 100.0 by 1.0 "deg", "Vertical field of view, standing still";
    fov_boost = 7.0, 0.0 ..= 40.0 by 1.0 "deg", "Extra at boost speed";
    fov_burn = 24.0, 0.0 ..= 60.0 by 2.0 "deg", "Extra at afterburner speed";
    fov_charge = 8.0, 0.0 ..= 30.0 by 1.0 "deg", "Taken off by a full charge";
    camera_back = 46.0, 10.0 ..= 120.0 by 1.0 "m", "How far behind the mech";
    camera_up = 20.0, 0.0 ..= 60.0 by 0.5 "m", "How far above its feet";
    camera_side = 0.0, -20.0 ..= 20.0 by 0.5 "m", "To the right of it";
    camera_follow = 4.5, 1.0 ..= 60.0 by 0.5 "/s", "WEIGHT: how tightly the camera keeps up. Lower lets the mech pull away";
    camera_most_lag = 48.0, 0.0 ..= 80.0 by 1.0 "m", "WEIGHT: the furthest the mech can pull away";
    camera_catch_up = 0.35, 0.0 ..= 1.0 by 0.05 "", "WEIGHT: share of that it wins back once the mech keeps its speed";
    surge_lag = 45.0, 0.0 ..= 150.0 by 5.0 "% more", "WEIGHT: how much further a full launch pulls away from the camera. A tap doesn't";
    surge_fov = 8.0, 0.0 ..= 30.0 by 1.0 "deg", "Extra on top of that while a full launch surges";
    burn_flame = 0.9, 0.0 ..= 1.4 by 0.05 "x", "Flame an afterburner keeps after its launch";
    camera_roll = 2.5, 0.0 ..= 15.0 by 0.5 "deg", "Tilt when moving sideways at boost speed";
    dash_swing = 5.0, 0.0 ..= 15.0 by 0.5 "deg", "DASH: how far the view tips when a dash throws the mech to one side. 0 leaves that out";
    shake = 1.0, 0.0 ..= 3.0 by 0.1 "x", "Camera shake";
    gun_kick = 1.0, 0.0 ..= 3.0 by 0.1 "x", "How hard the player's own guns throw the camera back. 0 leaves that out";
    dodge_ring = 1.0, 0.0 ..= 3.0 by 0.25 "x", "The ring that closes on the mech when missiles come: how bold. 0 leaves it out";
    blast_light = 1.0, 0.0 ..= 3.0 by 0.25 "x", "LIGHT: how far blasts, shots and beams light up what is around them. 0 is a short flash";
    light_rays = 1.0, 0.0 ..= 3.0 by 0.25 "x", "LIGHT: rays out of blasts and off the sun. 0 leaves them out";
    bent_air = 0.0, 0.0 ..= 3.0 by 0.25 "x", "AIR: how far blasts and hot engines bend it. 0 leaves that out";
    speed_blur = 1.0, 0.0 ..= 3.0 by 0.25 "x", "SPEED: how much the edges of the picture smear in an afterburner or a dash. 0 leaves that out";
    background = 1.0, 0.0 ..= 1.0 by 1.0 "", "What goes on far off: ships, traffic, the war. 0 leaves it out";
    lean = 1.0, 0.0 ..= 3.0 by 0.1 "x", "WEIGHT: how far the body leans";
    lean_rate = 1.5, 0.3 ..= 6.0 by 0.1 "Hz", "WEIGHT: how fast it leans. Lower is heavier";
    lean_settle = 0.55, 0.1 ..= 1.5 by 0.05 "", "WEIGHT: 1 settles without a sway, lower sways past";
    heft = 1.0, 0.0 ..= 3.0 by 0.1 "x", "WEIGHT: how far a mech gives, hangs back and swings after its own moves and after hits";
    hip_turn = 1.0, 0.0 ..= 1.4 by 0.1 "x", "WEIGHT: how far the hips turn to where the mech slides, while its chest stays on the aim";
    footing = 1.0, 0.0 ..= 1.0 by 1.0 "", "WEIGHT: 1 keeps both feet where they are put down, and it steps to turn";
    blade_body = 1.0, 0.0 ..= 2.0 by 0.1 "x", "BLADE: how much of its body a mech puts into a cut";
    volume = 0.8, 0.0 ..= 1.0 by 0.05 "x", "SOUND: how loud the game is. Also the - and = keys, and M mutes";
    music_volume = 1.0, 0.0 ..= 2.0 by 0.1 "x", "SOUND: music, next to the rest. 0 is none";
    engine_volume = 1.0, 0.0 ..= 2.0 by 0.1 "x", "SOUND: engines, next to the rest";
    radio_volume = 1.0, 0.0 ..= 2.0 by 0.1 "x", "SOUND: voices on the radio, next to the rest";
    radio_size = 1.0, 0.8 ..= 1.8 by 0.1 "x", "How large the words of the radio are";
    warning_volume = 1.0, 0.0 ..= 2.0 by 0.1 "x", "SOUND: lock and missile warnings, next to the rest";
    squat = 1.0, 0.0 ..= 3.0 by 0.1 "x", "WEIGHT: how far a landing bends the knees";
}
