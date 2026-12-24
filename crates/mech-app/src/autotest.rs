//! `--autotest SECONDS`: the same run every time, for comparing frame times and pictures. First a
//! script goes through every movement, and then a bot takes the player's place and fights.

use crate::{Options, frame_stats::FrameStats, loading::Loading, offscreen::Offscreen, sim::Sim};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::time::TimeUpdateStrategy;
use mech_sim::{Buttons, Input};

/// The script's length in ticks.
pub const SCRIPT: u32 = 1_200;

pub fn script(at: u32) -> Input {
    let (right, forward, buttons) = match at {
        // Stand, boost off, dodge to one side, then hold a dash to the other, round a curve and back again.
        0..45 => (0, 0, Buttons::default()),
        45..130 => (0, 127, Buttons::default()),
        130..134 => (127, 0, Buttons::QUICK_BOOST),
        134..150 => (127, 0, Buttons::default()),
        150..172 => (-127, 0, Buttons::QUICK_BOOST),
        172..182 => (-90, 90, Buttons::QUICK_BOOST),
        182..210 => (127, 0, Buttons::QUICK_BOOST),
        // Jump, climb, hover.
        210..290 => (0, 60, Buttons::JUMP),
        290..292 => (0, 0, Buttons::HOVER),
        292..340 => (40, 40, Buttons::default()),
        340..342 => (0, 0, Buttons::HOVER),
        342..450 => (0, 0, Buttons::default()),
        // Charge, launch, coast, break off with a dash that is held, charge again in that, and flow into a second launch.
        450..510 => (0, 0, Buttons::AFTERBURNER),
        510..640 => (0, 127, Buttons::default()),
        640..665 => (-127, 0, Buttons::QUICK_BOOST),
        665..701 => (-127, 0, Buttons::QUICK_BOOST.with(Buttons::AFTERBURNER)),
        701..740 => (0, 0, Buttons::default()),
        // Cut the engines, glide on and turn round, and dash off with all of that speed.
        740..742 => (0, 0, Buttons::AFTERBURNER),
        742..800 => (0, 0, Buttons::default()),
        800..830 => (127, 0, Buttons::QUICK_BOOST),
        // And one launched into the air.
        830..886 => (0, 0, Buttons::AFTERBURNER),
        // Hot by now, one more dash and launch, until the engines go out.
        960..985 => (127, 0, Buttons::QUICK_BOOST),
        985..1021 => (127, 0, Buttons::QUICK_BOOST.with(Buttons::AFTERBURNER)),
        _ => (0, 0, Buttons::default()),
    };
    // Turning back down the arena at the end keeps it off the far wall.
    let back = at.saturating_sub(745) * 1_000;
    let turned = (at.saturating_sub(650) * 600).min(0x8000).saturating_sub(back);
    let fire = match at {
        60..63 | 345..348 => Buttons::SHOULDERS,
        90..130 | 380..440 | 782..790 => Buttons::RIGHT_HAND,
        300..303 | 460..463 => Buttons::LEFT_HAND,
        _ => Buttons::default(),
    };
    let pitch = match at {
        // Over what stands on the ground.
        695..745 => 0x0700,
        1_000.. => 0,
        841.. => ((at - 840) * 120).min(0x1400) as i16,
        _ => -0x0200,
    };
    Input { move_right: right, move_forward: forward, yaw: turned as u16, pitch, buttons: buttons.with(fire) }
}

/// The ticks worth a picture.
const SHOTS: &[u32] = &[
    30, 75, 125, 139, 178, 192, 255, 325, 420, 505, 514, 522, 545, 585, 610, 648, 690, 712, 750, 775, 808, 880, //
    960, 1010, 1060, 1110, 1160, 1210, 1260, 1310, 1360, 1410, 1460, 1510, 1560, 1610, 1660, 1710, 1760,
];

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    let (autotest, shots, only_shots) = (options.autotest.is_some(), options.shots.is_some(), options.only_shots);
    if autotest {
        app.add_systems(PostUpdate, watch);
        if shots {
            app.init_resource::<Frames>().add_systems(PreUpdate, one_tick_a_frame);
        }
    }
    if only_shots {
        app.add_systems(Update, rest_between_shots);
    }
}

/// Frames since it was loaded. With `--finishes` or `--commit` time runs slower now and then, so that there are more of them than ticks.
#[derive(Resource, Default)]
struct Frames(u32);

/// The first tick from this one on that is worth a picture.
fn next_shot(options: &Options, sim: &Sim, from: u32) -> Option<u32> {
    // The script is for a duel. A battle has nothing at the same moment twice.
    match options.every.or(sim.world.battle.as_ref().map(|_| 100)) {
        Some(every) => Some(from.max(options.from).max(1).next_multiple_of(every)),
        None => SHOTS.iter().copied().find(|shot| *shot >= from.max(options.from)),
    }
}

/// Pictures of two builds can only be compared if nothing in them depends on how long frames took.
fn one_tick_a_frame(loading: Res<Loading>, mut time: ResMut<TimeUpdateStrategy>, mut frames: ResMut<Frames>) {
    if loading.ready {
        frames.0 += 1;
        *time = TimeUpdateStrategy::FixedTimesteps(1);
    }
}

/// With `--shots` each frame is one tick, so the frames to draw are known.
fn rest_between_shots(
    options: Res<Options>,
    sim: Res<Sim>,
    loading: Res<Loading>,
    frames: Res<Frames>,
    mut cameras: Query<&mut Camera>,
) {
    let due =
        slowed(&options, &sim, &frames).unwrap_or_else(|| next_shot(&options, &sim, sim.world.tick) == Some(sim.world.tick));
    let draw = !loading.ready || due;
    for mut camera in &mut cameras {
        camera.is_active = draw;
    }
}

/// Whether this frame is worth a picture, where they are counted by frames and not by ticks.
fn slowed(options: &Options, sim: &Sim, frames: &Frames) -> Option<bool> {
    let every = options.every.filter(|_| options.finishes || options.commit)?;
    Some(sim.world.tick >= options.from && frames.0.is_multiple_of(every))
}

fn watch(
    mut commands: Commands,
    options: Res<Options>,
    sim: Res<Sim>,
    stats: Res<FrameStats>,
    offscreen: Option<Res<Offscreen>>,
    mut exit: MessageWriter<AppExit>,
    frames: Option<Res<Frames>>,
    mut next: Local<u32>,
    mut done: Local<bool>,
) {
    let tick = sim.world.tick;
    let slowed = frames.as_ref().and_then(|frames| slowed(&options, &sim, frames));
    if let Some(folder) = &options.shots
        && slowed.unwrap_or_else(|| next_shot(&options, &sim, *next).is_some_and(|shot| tick >= shot))
    {
        *next = tick + 1;
        let number = if slowed.is_some() { frames.map_or(0, |frames| frames.0) } else { tick };
        let picture = offscreen.map_or_else(Screenshot::primary_window, |offscreen| Screenshot::image(offscreen.image.clone()));
        commands.spawn(picture).observe(save_to_disk(folder.join(format!("tick-{number:04}.png"))));
    }
    if tick >= options.autotest.unwrap_or(0) * mech_sim::TICKS_PER_SECOND as u32 && !*done {
        *done = true;
        let run = stats.whole_run();
        println!("autotest: {} frames, {run}", run.frames);
        println!("autotest: tick {tick}, checksum {:016x}", sim.world.checksum());
        exit.write(AppExit::Success);
    }
}
