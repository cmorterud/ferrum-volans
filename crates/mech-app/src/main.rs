//! The game: a window, the arena, your mech and a bot to fight.
//!
//! The simulation (`mech-sim`) runs 60 times a second whatever the frame rate. Everything here
//! reads it, smooths between its last two ticks, and sends it one input per tick.
// clippy.toml bans clocks and hash maps for the simulation's sake. This crate is not the simulation.
#![allow(clippy::disallowed_types)]

mod animate;
mod art;
mod autotest;
mod camera;
mod combat;
mod controls;
mod design;
mod editor;
mod effects;
mod frame_stats;
mod gpu_times;
mod hud;
mod loading;
mod look;
mod offscreen;
mod panel;
mod profile;
mod props;
mod props_art;
mod resolution;
mod scene;
mod sim;
mod sound;
mod strikes;
mod targeting;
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
    /// With `shots`, draws only the frames it saves. Quick without a graphics card; frame times mean nothing.
    pub only_shots: bool,
    pub no_vsync: bool,
    /// Where the first fight is.
    pub arena: mech_sim::Place,
    /// The player's mech and the bot's.
    pub designs: [Option<design::Design>; 2],
    /// Starts in grey blocks, without loading the art.
    pub plain: bool,
    /// With `autotest`, opens no window and draws to an image this big.
    pub no_window: Option<UVec2>,
    /// Times a few heavy moments with one thing at a time left out, and quits.
    pub profile: bool,
}

const USAGE: &str = "usage: mech-app [--mech DESIGN] [--rival DESIGN] [--arena colony|shipfall]
    [--plain] [--no-vsync] [--autotest SECONDS [--shots FOLDER [--only-shots]]
    [--no-window WIDTHxHEIGHT]]
       mech-app --profile [--arena ARENA] [--no-window WIDTHxHEIGHT] [--shots FOLDER]";

impl Options {
    /// Whether it plays by itself.
    pub fn scripted(&self) -> bool {
        self.autotest.is_some() || self.profile
    }

    fn read(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Self::default();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--mech" | "--rival" => {
                    let name = args.next().ok_or_else(|| format!("{arg} needs the name of a design, or a file"))?;
                    options.designs[usize::from(arg == "--rival")] = Some(design::Design::find(&name)?);
                }
                "--plain" => options.plain = true,
                "--no-vsync" => options.no_vsync = true,
                "--arena" => {
                    let place = args.next().and_then(|name| mech_sim::Place::named(&name));
                    options.arena = place.ok_or_else(|| {
                        let names = mech_sim::Place::ALL.map(mech_sim::Place::name);
                        format!("--arena needs one of: {}", names.join(", "))
                    })?;
                }
                "--autotest" => {
                    let seconds = args.next().and_then(|value| value.parse().ok());
                    options.autotest = Some(seconds.ok_or("--autotest needs a whole number of seconds")?);
                }
                "--shots" => options.shots = Some(args.next().ok_or("--shots needs a folder")?.into()),
                "--only-shots" => options.only_shots = true,
                "--profile" => options.profile = true,
                "--no-window" => {
                    let size = args.next().and_then(|value| offscreen::read_size(&value));
                    options.no_window = Some(size.ok_or("--no-window needs a size, such as 1920x1080")?);
                }
                _ => return Err(format!("unknown option {arg}")),
            }
        }
        if options.profile {
            if options.autotest.is_some() || options.only_shots || options.plain {
                return Err("--profile goes with --no-window and --shots only".into());
            }
            return Ok(options);
        }
        if options.shots.is_some() && options.autotest.is_none() {
            return Err("--shots only works with --autotest".into());
        }
        if options.only_shots && options.shots.is_none() {
            return Err("--only-shots only works with --shots".into());
        }
        if options.no_window.is_some() && options.autotest.is_none() {
            return Err("--no-window only works with --autotest: nobody could play it".into());
        }
        Ok(options)
    }
}

/// The order things happen in once a frame's ticks are done.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
enum Draw {
    Mech,
    Art,
    Camera,
    Effects,
    Hud,
}

fn main() {
    let mut options = match Options::read(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(why) => {
            eprintln!("{why}\n{USAGE}");
            std::process::exit(2);
        }
    };
    if let Some(folder) = &options.shots
        && let Err(why) = std::fs::create_dir_all(folder)
    {
        eprintln!("could not make {}: {why}", folder.display());
        std::process::exit(2);
    }
    if options.profile && options.no_window.is_none() {
        options.no_window = Some(profile::size_last_played(std::fs::read_to_string(frame_stats::FILE).ok().as_deref()));
    }
    let window = Window {
        title: "ferrum volans".into(),
        resolution: (1600, 900).into(),
        present_mode: if options.no_vsync { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync },
        ..default()
    };
    App::new()
        .add_plugins(offscreen::engine(&options, window))
        .insert_resource(options)
        .configure_sets(Update, (Draw::Mech, Draw::Art, Draw::Camera, Draw::Effects, Draw::Hud).chain())
        .add_plugins((
            offscreen::plugin,
            (loading::plugin, look::plugin),
            sim::plugin,
            controls::plugin,
            scene::plugin,
            (animate::plugin, art::plugin),
            (camera::plugin, resolution::plugin),
            effects::plugin,
            (combat::plugin, strikes::plugin),
            (props::plugin, props_art::plugin),
            targeting::plugin,
            hud::plugin,
            (panel::plugin, editor::plugin),
            frame_stats::plugin,
            (autotest::plugin, gpu_times::plugin, profile::plugin),
        ))
        .add_plugins(sound::plugin)
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Options, String> {
        Options::read(line.split_whitespace().map(String::from))
    }

    #[test]
    fn options_are_read_and_the_ones_that_need_each_other_are_checked() {
        assert_eq!(read("").unwrap().designs, [None, None]);
        let options = read("--rival juggernaut --mech kestrel").unwrap();
        assert_eq!(options.designs.map(|design| design.unwrap().name), ["Kestrel", "Juggernaut"]);
        let options = read("--autotest 30 --no-vsync --no-window 1920x1080 --shots out").unwrap();
        assert_eq!((options.autotest, options.no_vsync, options.no_window), (Some(30), true, Some(UVec2::new(1920, 1080))));
        assert_eq!(read("--arena shipfall").unwrap().arena, mech_sim::Place::Shipfall);
        assert!(read("--profile").unwrap().profile);
        for wrong in [
            "--mech",
            "--rival no-such-design",
            "--arena",
            "--arena moon",
            "--autotest",
            "--autotest x",
            "--shots out",
            "--autotest 1 --only-shots",
            "--no-window 1920x1080",
            "--fly",
            "--profile --autotest 30",
        ] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
        for wrong in ["1920", "0x10", "-1x10", "99999x10", "x"] {
            assert!(read(&format!("--autotest 1 --no-window {wrong}")).is_err(), "{wrong}");
        }
    }
}
