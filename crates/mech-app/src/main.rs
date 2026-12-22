//! The game: a window, the arena, and one mech to move about in.
//!
//! The simulation (`mech-sim`) runs 60 times a second whatever the frame rate. Everything here
//! reads it, smooths between its last two ticks, and sends it one input per tick.
// clippy.toml bans clocks and hash maps for the simulation's sake. This crate is not the simulation.
#![allow(clippy::disallowed_types)]

mod animate;
mod autotest;
mod camera;
mod controls;
mod effects;
mod frame_stats;
mod hud;
mod panel;
mod scene;
mod sim;
mod view_tuning;

use bevy::prelude::*;
use bevy::window::PresentMode;

/// What the command line asked for.
#[derive(Resource, Clone, Default)]
pub struct Options {
    /// Plays a fixed script for this many seconds, prints the frame times and quits.
    pub autotest: Option<u32>,
    /// With `autotest`, saves pictures here, and steps one tick a frame so that they repeat.
    pub shots: Option<std::path::PathBuf>,
    pub no_vsync: bool,
}

const USAGE: &str = "usage: mech-app [--no-vsync] [--autotest SECONDS [--shots FOLDER]]";

impl Options {
    fn read(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Self::default();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--no-vsync" => options.no_vsync = true,
                "--autotest" => {
                    let seconds = args.next().and_then(|value| value.parse().ok());
                    options.autotest = Some(seconds.ok_or("--autotest needs a whole number of seconds")?);
                }
                "--shots" => options.shots = Some(args.next().ok_or("--shots needs a folder")?.into()),
                _ => return Err(format!("unknown option {arg}")),
            }
        }
        if options.shots.is_some() && options.autotest.is_none() {
            return Err("--shots only works with --autotest".into());
        }
        Ok(options)
    }
}

/// The order things happen in once a frame's ticks are done.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
enum Draw {
    Mech,
    Camera,
    Effects,
    Hud,
}

fn main() {
    let options = match Options::read(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(why) => {
            eprintln!("{why}\n{USAGE}");
            std::process::exit(2);
        }
    };
    let window = Window {
        title: "ferrum volans: graybox".into(),
        resolution: (1600, 900).into(),
        present_mode: if options.no_vsync { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync },
        ..default()
    };
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }))
        .insert_resource(options)
        .configure_sets(Update, (Draw::Mech, Draw::Camera, Draw::Effects, Draw::Hud).chain())
        .add_plugins((
            sim::plugin,
            controls::plugin,
            scene::plugin,
            animate::plugin,
            camera::plugin,
            effects::plugin,
            hud::plugin,
            panel::plugin,
            frame_stats::plugin,
            autotest::plugin,
        ))
        .run();
}
