//! `--autotest SECONDS`: the same scripted run every time, for comparing frame times and pictures.

use crate::{Options, frame_stats::FrameStats, look::Look, offscreen::Offscreen, sim::Sim};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use mech_sim::{Buttons, Input};

/// The script's length in ticks, after which it starts again from wherever the mech is.
const LOOP: u32 = 900;

pub fn script(tick: u32) -> Input {
    let at = tick % LOOP;
    let (right, forward, buttons) = match at {
        // Stand, boost off, dodge both ways.
        0..45 => (0, 0, Buttons::default()),
        45..130 => (0, 127, Buttons::default()),
        130..134 => (127, 0, Buttons::QUICK_BOOST),
        134..170 => (127, 0, Buttons::default()),
        170..174 => (-127, 0, Buttons::QUICK_BOOST),
        174..210 => (-127, 0, Buttons::default()),
        // Jump, climb, hover.
        210..290 => (0, 60, Buttons::JUMP),
        290..292 => (0, 0, Buttons::HOVER),
        292..340 => (40, 40, Buttons::default()),
        340..342 => (0, 0, Buttons::HOVER),
        342..450 => (0, 0, Buttons::default()),
        // Charge, launch, coast, break off.
        450..510 => (0, 0, Buttons::AFTERBURNER),
        510..640 => (0, 127, Buttons::default()),
        640..644 => (-127, 0, Buttons::QUICK_BOOST),
        644..720 => (0, -127, Buttons::default()),
        // And one launched into the air.
        720..780 => (0, 0, Buttons::AFTERBURNER),
        _ => (0, 0, Buttons::default()),
    };
    // Turning back down the arena at the end of each pass keeps it off the far wall.
    let pass = if (tick / LOOP).is_multiple_of(2) { 0 } else { 0x8000 };
    let turned = (at.saturating_sub(650) * 600).min(0x8000);
    let pitch = if at > 720 { ((at - 720) * 120).min(0x1400) as i16 } else { -0x0200 };
    Input { move_right: right, move_forward: forward, yaw: (pass + turned) as u16, pitch, buttons }
}

/// The ticks worth a picture.
const SHOTS: &[u32] = &[30, 75, 125, 139, 178, 255, 325, 420, 505, 514, 522, 545, 585, 610, 648, 800, 830];

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    let only_shots = options.only_shots;
    if options.autotest.is_some() {
        app.add_systems(PostUpdate, watch);
    }
    if only_shots {
        app.add_systems(Update, rest_between_shots);
    }
}

/// With `--shots` each frame is one tick, so the frames to draw are known.
fn rest_between_shots(sim: Res<Sim>, look: Res<Look>, mut cameras: Query<&mut Camera>) {
    let draw = look.is_loading || SHOTS.contains(&sim.world.tick);
    for mut camera in &mut cameras {
        camera.is_active = draw;
    }
}

fn watch(
    mut commands: Commands,
    options: Res<Options>,
    sim: Res<Sim>,
    stats: Res<FrameStats>,
    offscreen: Option<Res<Offscreen>>,
    mut exit: MessageWriter<AppExit>,
    mut taken: Local<usize>,
    mut done: Local<bool>,
) {
    let tick = sim.world.tick;
    if let Some(folder) = &options.shots
        && SHOTS.get(*taken).is_some_and(|shot| tick >= *shot)
    {
        *taken += 1;
        let picture = offscreen.map_or_else(Screenshot::primary_window, |offscreen| Screenshot::image(offscreen.image.clone()));
        commands.spawn(picture).observe(save_to_disk(folder.join(format!("tick-{tick:04}.png"))));
    }
    if tick >= options.autotest.unwrap_or(0) * mech_sim::TICKS_PER_SECOND as u32 && !*done {
        *done = true;
        let run = stats.whole_run();
        println!("autotest: {} frames, {run}", run.frames);
        println!("autotest: tick {tick}, checksum {:016x}", sim.world.checksum());
        exit.write(AppExit::Success);
    }
}
