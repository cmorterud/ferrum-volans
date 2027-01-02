//! The game: a window, the arena, your mech and a bot to fight.
//!
//! The simulation (`mech-sim`) runs 60 times a second whatever the frame rate. Everything here
//! reads it, smooths between its last two ticks, and sends it one input per tick.
// clippy.toml bans clocks and hash maps for the simulation's sake. This crate is not the simulation.
#![allow(clippy::disallowed_types)]
// On Windows a build that is handed to somebody opens no black window next to the game.
#![cfg_attr(feature = "packaged", windows_subsystem = "windows")]

mod abroad;
mod aces;
mod animate;
mod arms;
mod arrival;
mod art;
mod autotest;
mod background;
mod barrage;
mod battle;
mod beacon;
mod bindings;

mod blizzard;
mod bulwark;
mod camera;
mod campaign;
mod candlemas;
mod carapace;
mod chain;
mod cinema;
mod combat;
mod commit;
mod controls;
mod descent;
mod design;
mod downpour;
mod dust;
mod editor;
mod effects;
mod entrance;
mod finish;
mod firebrand;
mod flourish;
mod foresee;
mod fortress;
mod frame_stats;
mod freefall;
mod goals;
mod gpu_times;
mod grab;
mod graphics;
mod great_cannon;
mod greatsword;
mod halyard;
mod hands;
mod heed;
mod hewn;
mod home;
mod hud;
mod inbound;
mod interface;
mod joust;
mod kept;
mod lens;
mod lesson;
mod letters;
mod liftoff;
mod light;
mod limbs;
mod lines;
mod ostinato;
mod rearguard;

mod cuts;
mod loading;
mod long_guns;
mod look;
mod mantle;
mod maw;
mod menu;
mod mission;
mod nerve;
mod offscreen;
mod one_pass;
mod online;
mod outrush;
mod pack;
mod pads;
mod panel;
mod passing;
mod plain_sky;
mod plasma;
mod plough;
mod plunge;
mod practice;
mod profile;
mod props;
mod props_art;
mod quills;
mod radio;
mod record;
mod reel;
mod rehearse;
mod replay;
mod report;
mod resolution;
mod rip;
mod river;
mod roam;
mod ruins;
mod scene;
mod screen;
mod sever;
mod shots;
#[cfg(target_os = "macos")]
mod shut_out;
mod sim;
#[cfg(any(target_os = "macos", test))]
mod sony_pads;
mod sound;
mod stakes;
mod stemmed;
mod strikes;
mod survival;
mod targeting;
mod tempest;
mod topple;
mod tour;
mod twin;
mod umbra;
mod undersea;
mod view_tuning;
mod voyage;
mod words;
mod wrecks;

use bevy::prelude::*;
use bevy::window::PresentMode;

/// What the command line asked for.
#[derive(Resource, Clone, Default)]
pub struct Options {
    /// Plays a fixed script for this many seconds, prints the frame times and quits.
    pub autotest: Option<u32>,
    /// With `autotest`, saves pictures here, and steps one tick a frame so that they repeat.
    pub shots: Option<std::path::PathBuf>,
    /// With `shots`, saves one at every so many ticks and not at chosen moments.
    pub every: Option<u32>,
    /// And none before this tick.
    pub from: u32,
    /// With `shots`, draws only the frames it saves. Quick without a graphics card; frame times mean nothing.
    pub only_shots: bool,
    /// With `shots`, says which moment each picture is of and how the fight stands then, counts those of a mission from the start
    /// of each goal, and stops once a mission is over. For scripts/nightly.
    pub check: bool,
    /// Flies a scripted mission in another way than usual, one for each number.
    pub seed: Option<u32>,
    pub no_vsync: bool,
    /// How much the picture may cost, in place of what is saved. A scripted run is drawn as `high` otherwise.
    pub graphics: Option<graphics::Preset>,
    /// Where the first fight is. Naming one goes straight there, past the menu.
    pub arena: mech_sim::Place,
    arena_named: bool,
    /// Goes through the menu by itself and saves what it shows here, every frame of it with `film`.
    pub tour: Option<std::path::PathBuf>,
    pub film: bool,
    /// With `tour`, goes to the hangar and nowhere else.
    pub hangar: bool,
    /// The same for the settings.
    pub settings: bool,
    /// The same for the pages to meet somebody online.
    pub online_pages: bool,
    /// With `tour`, goes from every fight to every other.
    pub fights: bool,
    /// With `tour`, shows the way to this fight and how it begins.
    pub flight: Option<(mech_sim::Place, sim::Fight)>,
    /// Which fight the tour wins, to show what comes after that.
    pub won: Option<(mech_sim::Place, sim::Fight)>,
    /// The tour only goes through the campaign's page.
    pub campaign: bool,
    /// What kind of match it starts with.
    pub fight: sim::Fight,
    /// What the light mechs of the other side in a battle are, one after another.
    pub enemies: Vec<mech_sim::TroopKind>,
    /// The army on the other side of a battle, if one was asked for.
    pub army: Option<mech_sim::Army>,
    /// A scripted battle has relays and siege guns. For a player the menu says so.
    pub goals: bool,
    /// What there is to practice on, on a practice range.
    pub target: mech_sim::Target,
    /// How well the bot plays in a duel. Unless it is named, a scripted run has the best there is, so that runs
    /// compare, and a player has what was picked last.
    pub level: Option<mech_sim::Level>,
    /// A scripted run is a fight from the start, in which the player's mech goes for its blade.
    pub blades: bool,
    /// Who is in the bot's place, in a duel.
    pub ace: Option<mech_sim::Ace>,
    /// And how often they have been beaten, which says what they come in.
    pub beaten: u32,
    /// The player's mech and the bot's.
    pub designs: [Option<design::Design>; 2],
    /// Rewards near misses and speed in a scripted run too. Whoever plays has a setting for it.
    pub nerve: bool,
    /// Names the buttons of a PlayStation controller wherever keys are named, as if one were in use, to have pictures of it.
    pub pad: bool,
    /// Slows a blade's finishing cuts down in a scripted run too. Whoever plays has a setting for it.
    pub finishes: bool,
    /// Puts down what is heard with the pictures of a scripted run, in `sound.pcm` next to them.
    pub sound: bool,
    /// Slows time down to decide on a dash and an attack in a scripted run too. Whoever plays has it with near misses.
    pub commit: bool,
    /// A scripted run in which the player shoots down one building of the colony after another.
    pub breaks: bool,
    /// A scripted run in which mechs grab each other, and both are after nothing else. Whoever plays has it anyway.
    pub grab: bool,
    /// A scripted run in which mechs that are launched at launch as well, and lock head on. Whoever plays has it anyway.
    pub joust: bool,
    /// A scripted run with towers and bridges that can be brought down, and bots that never miss the chance. Whoever plays
    /// has it anyway.
    pub topples: bool,
    /// Lets every rival come and leave in their own way in a scripted run too.
    pub acts: bool,
    /// A scripted run in which mechs lose an arm early on. Whoever plays has a setting for it.
    pub limbs: bool,
    /// Blades of which the right button parries, in a scripted run too. Whoever plays has them.
    pub parry: bool,
    /// With `--autotest`: the player cuts down scenery with the blade while the rival stands still.
    pub hews: bool,
    /// The same with the player launched at one building after another with the blade out.
    pub bursts: bool,
    /// A duel of nothing but blades. Whoever plays picks it in the menu.
    pub blades_only: bool,
    /// Starts in grey blocks, without loading the art.
    pub plain: bool,
    /// With `autotest`, opens no window and draws to an image this big.
    pub no_window: Option<UVec2>,
    /// With `autotest`, lets the picture shrink while frames run late, as in play. Otherwise it stays
    /// as it is, so that times compare.
    pub keep_up: bool,
    /// Changes numbers of the F2 panel from the start, as in `--set light_rays=1`. For comparing.
    pub set: Vec<(String, f32)>,
    /// Times a few heavy moments with one thing at a time left out, and quits.
    pub profile: bool,
    /// How many ticks later than usual the profile's moments are, for what a long mission has toward its end.
    pub profile_later: u32,
    /// Crashes after so many seconds, to see what that leaves behind.
    pub crash: Option<f32>,
    /// A duel against somebody at another copy of the game.
    pub online: Option<online::Wanted>,
    /// With `autotest`: what was fought is kept in this file, to be watched again.
    pub keep: Option<std::path::PathBuf>,
    /// With `autotest`: the fight in this file is watched again in place of one that is fought. With `tour` it is on the list.
    pub watch: Option<std::path::PathBuf>,
    /// How large the window is at the start, for two of them on one screen.
    pub window: Option<UVec2>,
}

/// What it is asked to do: on the command line, or in a browser in the page's address, `?--arena+colony`.
#[cfg(not(target_arch = "wasm32"))]
fn asked() -> Vec<String> {
    std::env::args().skip(1).collect()
}
#[cfg(target_arch = "wasm32")]
fn asked() -> Vec<String> {
    let line = web_sys::window().and_then(|page| page.location().search().ok()).unwrap_or_default();
    line.trim_start_matches('?').split(['+', '&']).filter(|word| !word.is_empty()).map(String::from).collect()
}

#[cfg(not(target_arch = "wasm32"))]
fn misunderstood(why: &str) -> ! {
    eprintln!("{why}\n{}", usage());
    std::process::exit(2);
}
/// The page shows it.
#[cfg(target_arch = "wasm32")]
fn misunderstood(why: &str) -> ! {
    wasm_bindgen::throw_str(&format!("{why}\n{}", usage()))
}

/// What the game is called, in the window's title and in large letters in the menu. Only a working name.
pub const NAME: &str = "ferrum volans";

/// scripts/gpu_profile.sh reads the arenas from it.
fn usage() -> String {
    let arenas = mech_sim::Place::ALL.map(mech_sim::Place::name).join("|");
    let levels = mech_sim::Level::ALL.map(mech_sim::Level::name).join("|");
    let aces = mech_sim::Ace::ALL.map(mech_sim::Ace::id).join("|");
    let targets = mech_sim::Target::ALL.map(mech_sim::Target::name).join("|");
    let missions = mech_sim::MissionKind::ALL.map(mech_sim::MissionKind::name).join("|");
    let kinds = mech_sim::TroopKind::NAMES.join("|");
    let armies = mech_sim::Army::ALL.map(mech_sim::Army::name).join("|");
    let presets = graphics::Preset::NAMES.join("|");
    format!(
        "usage: mech-app [--mech DESIGN] [--rival DESIGN | --ace {aces} [--beaten TIMES]] [--arena {arenas}] [--level {levels}] [--blades-only]
    [--roam | --first-flight | --practice {targets} | --battle | --battle-of FULLxLIGHT [--enemies {armies} | --enemies {kinds}[,...]] [--goals] | --mission {missions}] [--plain] [--nerve] [--finishes] [--commit] [--breaks] [--hews] [--bursts] [--grab] [--joust] [--topples] [--acts] [--limbs] [--parry] [--pad] [--no-vsync] [--graphics {presets}] [--autotest SECONDS [--shots FOLDER [--only-shots]
    [--every TICKS] [--from TICK] [--check]] [--seed NUMBER] [--no-window WIDTHxHEIGHT] [--keep-up] [--blades] [--keep FILE | --watch FILE]] [--set NAME=NUMBER] [--crash SECONDS]
       mech-app --profile [--later TICKS] [--arena ARENA | --mission MISSION] [--no-window WIDTHxHEIGHT] [--shots FOLDER]
       mech-app --tour FOLDER [--hangar | --campaign | --won MISSION|hunt-ACE | --settings | --online | --fights | --flight MISSION|ARENA|ARENA-battle|first-flight | --watch FILE] [--film] [--no-window WIDTHxHEIGHT]
       mech-app --host | --join ADDRESS [--port PORT] [--name NAME] [--mech DESIGN] [--flown [--level {levels}]] [--window WIDTHxHEIGHT]
    [--lag MILLISECONDS] [--jitter MILLISECONDS] [--loss PERCENT] [--delay TICKS]; --host also with [--arena {arenas}] [--battle | --battle-of FULLxLIGHT] [--level {levels}]
    with --shots, --sound also saves what is heard"
    )
}

impl Options {
    /// Whether it starts with a fight and not with the menu: somebody said which.
    pub fn straight(&self) -> bool {
        // Whoever waits for somebody does so at the title, and a tour goes to its run from there.
        if self.online.is_some() || self.tour.is_some() && self.fight.run().is_some() {
            return false;
        }
        self.arena_named || self.fight != sim::Fight::default() || self.ace.is_some() || self.designs.iter().any(Option::is_some)
    }

    /// What there is to a duel of blades. Scripted runs that are compared with each other stay as they were.
    pub fn strikes(&self) -> mech_sim::Strikes {
        if self.as_new() && !self.parry { mech_sim::Strikes::Quick } else { mech_sim::Strikes::Parry }
    }

    /// Whether it leaves `garage/` alone, so that it shows the same wherever it is run.
    pub fn as_new(&self) -> bool {
        self.scripted() || self.tour.is_some() || self.online.as_ref().is_some_and(|online| online.flown)
    }

    /// Whether it plays by itself.
    pub fn scripted(&self) -> bool {
        self.autotest.is_some() || self.profile
    }

    fn read(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Self::default();
        // What only goes with one of the two that begin it.
        let (mut online, mut of_online) = (online::Wanted::default(), false);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--host" => options.online = Some(default()),
                "--join" => {
                    let typed = args.next().ok_or("--join needs the address of the host, as it says there")?;
                    online.join = Some(mech_net::address(&typed)?);
                    options.online = Some(default());
                }
                "--name" => {
                    (online.name, of_online) = (Some(args.next().ok_or("--name needs what you want to be called")?), true)
                }
                "--flown" => (online.flown, of_online) = (true, true),
                "--port" | "--lag" | "--jitter" | "--loss" | "--delay" => {
                    let most = match arg.as_str() {
                        "--port" => 65_535,
                        "--loss" => 90,
                        "--delay" => 10,
                        _ => 2_000,
                    };
                    let number = args.next().and_then(|value| value.parse::<u32>().ok()).filter(|number| *number <= most);
                    let number = number.ok_or_else(|| format!("{arg} needs a whole number up to {most}"))?;
                    of_online = true;
                    match arg.as_str() {
                        "--port" => online.port = number as u16,
                        "--lag" => online.lag = number,
                        "--jitter" => online.jitter = number,
                        "--loss" => online.loss = number,
                        _ => online.delay = number,
                    }
                }
                "--keep" => options.keep = Some(args.next().ok_or("--keep needs a file")?.into()),
                "--watch" => options.watch = Some(args.next().ok_or("--watch needs a file")?.into()),
                "--window" => {
                    let size = args.next().and_then(|value| offscreen::read_size(&value));
                    options.window = Some(size.ok_or("--window needs a size, such as 960x600")?);
                }
                "--mech" | "--rival" => {
                    let name = args.next().ok_or_else(|| format!("{arg} needs the name of a design, or a file"))?;
                    options.designs[usize::from(arg == "--rival")] = Some(design::Design::find(&name)?);
                }
                "--ace" => {
                    let ace = args.next().and_then(|name| mech_sim::Ace::named(&name));
                    let names = || mech_sim::Ace::ALL.map(mech_sim::Ace::id).join(", ");
                    options.ace = Some(ace.ok_or_else(|| format!("--ace needs one of: {}", names()))?);
                }
                "--level" => {
                    let level = args.next().and_then(|name| mech_sim::Level::named(&name));
                    options.level = Some(level.ok_or("--level needs one of: easy, normal, hard")?);
                }
                "--beaten" => {
                    let times = args.next().and_then(|value| value.parse().ok());
                    options.beaten = times.ok_or("--beaten needs how often the ace has been beaten before")?;
                }
                "--plain" => options.plain = true,
                "--nerve" => options.nerve = true,
                "--finishes" => options.finishes = true,
                "--pad" => options.pad = true,
                "--sound" => options.sound = true,
                "--commit" => options.commit = true,
                "--breaks" => options.breaks = true,
                "--hews" => options.hews = true,
                "--bursts" => options.bursts = true,
                "--grab" => options.grab = true,
                "--joust" => options.joust = true,
                "--topples" => options.topples = true,
                "--acts" => options.acts = true,
                "--limbs" => options.limbs = true,
                "--parry" => options.parry = true,
                "--roam" => options.fight = sim::Fight::Roam,
                "--practice" => {
                    let target = args.next().and_then(|name| mech_sim::Target::named(&name));
                    options.target = target.ok_or("--practice needs what the target does: moves or stands")?;
                    options.fight = sim::Fight::Practice;
                }
                "--first-flight" => (options.fight, options.arena) = (sim::Fight::Lesson, mech_sim::Place::Colony),
                "--battle" => options.fight = sim::Fight::BATTLE,
                "--battle-of" => {
                    let size = args.next().and_then(|value| sim::Fight::battle_of(&value));
                    options.fight =
                        size.ok_or("--battle-of needs a size for each side, such as 3x15: full mechs and light ones")?;
                }
                "--enemies" => {
                    let names = args.next().unwrap_or_default();
                    options.army = mech_sim::Army::named(&names);
                    if options.army.is_none() {
                        let kinds: Option<Vec<_>> = names.split(',').map(mech_sim::TroopKind::named).collect();
                        let names = || mech_sim::TroopKind::NAMES.join(", ");
                        options.enemies = kinds.ok_or_else(|| {
                            format!("--enemies needs mixed or rockets, or some of these, with commas: {}", names())
                        })?;
                    }
                    if options.fight == sim::Fight::default() {
                        options.fight = sim::Fight::BATTLE;
                    }
                }
                "--mission" => {
                    let kind = args.next().and_then(|name| mech_sim::MissionKind::named(&name));
                    let kind = kind.ok_or_else(|| {
                        let names = mech_sim::MissionKind::ALL.map(mech_sim::MissionKind::name);
                        format!("--mission needs one of: {}", names.join(", "))
                    })?;
                    (options.fight, options.arena) = (sim::Fight::Mission(kind), kind.place());
                }
                "--every" => {
                    let ticks = args.next().and_then(|value| value.parse().ok()).filter(|ticks| *ticks > 0);
                    options.every = Some(ticks.ok_or("--every needs a number of ticks, 60 to the second")?);
                }
                "--from" => {
                    let tick = args.next().and_then(|value| value.parse().ok());
                    options.from = tick.ok_or("--from needs a tick, 60 to the second")?;
                }
                "--tour" => options.tour = Some(args.next().ok_or("--tour needs a folder")?.into()),
                "--film" => options.film = true,
                "--hangar" => options.hangar = true,
                "--settings" => options.settings = true,
                "--online" => options.online_pages = true,
                "--fights" => options.fights = true,
                "--flight" => {
                    let fight = args.next().and_then(|name| sim::Fight::at(&name));
                    options.flight =
                        Some(fight.ok_or("--flight needs a mission or an arena, or an arena with -battle after its name")?);
                }
                "--campaign" => options.campaign = true,
                "--won" => {
                    let fight = args.next().and_then(|name| sim::Fight::at(&name)).filter(|(_, fight)| fight.place().is_some());
                    options.won = Some(fight.ok_or("--won needs a mission, or a hunt such as hunt-hush")?);
                }
                "--hunt" => {
                    let hunt = args.next().and_then(|name| sim::Fight::at(&format!("hunt-{name}")));
                    let (place, fight) =
                        hunt.ok_or("--hunt needs one of: hush, patience, merrin, penitent, verdict, vigil, cinder")?;
                    (options.fight, options.arena) = (fight, place);
                }
                "--survival" => {
                    let stage = args.next().and_then(|name| survival::stage_named(&name));
                    let stage = stage.ok_or("--survival needs a run and one of its fights, as in 7:4, and then what is carried, as in 7:4:remora,husk")?;
                    (options.fight, options.arena) = (sim::Fight::Run(stage), stage.place());
                }
                "--set" => {
                    let set = args.next().unwrap_or_default();
                    let known = |(name, value): (&str, &str)| {
                        let named = view_tuning::ViewTuning::PARAMS.iter().any(|param| param.name == name);
                        value.parse().ok().filter(|_| named).map(|value| (name.to_string(), value))
                    };
                    let set = set.split_once('=').and_then(known);
                    options
                        .set
                        .push(set.ok_or("--set needs a number of the F2 panel that isn't the simulation's, as in light_rays=1")?);
                }
                "--no-vsync" => options.no_vsync = true,
                "--graphics" => {
                    let preset = args.next().and_then(|name| graphics::Preset::named(&name));
                    let preset =
                        preset.ok_or_else(|| format!("--graphics needs one of: {}", graphics::Preset::NAMES.join(", ")))?;
                    options.graphics = Some(preset);
                }
                "--arena" => {
                    let place = args.next().and_then(|name| mech_sim::Place::named(&name));
                    options.arena_named = true;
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
                "--check" => options.check = true,
                "--seed" => {
                    let seed = args.next().and_then(|value| value.parse().ok());
                    options.seed = Some(seed.ok_or("--seed needs a whole number")?);
                }
                "--profile" => options.profile = true,
                "--later" => {
                    let later = args.next().and_then(|value| value.parse().ok());
                    options.profile_later = later.ok_or("--later needs a whole number of ticks")?;
                }
                "--crash" => {
                    let after = args.next().and_then(|value| value.parse().ok());
                    options.crash = Some(after.ok_or("--crash needs after how many seconds")?);
                }
                "--goals" => options.goals = true,
                "--keep-up" => options.keep_up = true,
                "--blades" => options.blades = true,
                "--blades-only" => options.blades_only = true,
                "--no-window" => {
                    let size = args.next().and_then(|value| offscreen::read_size(&value));
                    options.no_window = Some(size.ok_or("--no-window needs a size, such as 1920x1080")?);
                }
                _ => return Err(format!("unknown option {arg}")),
            }
        }
        if let (sim::Fight::Run(stage), Some(level)) = (&mut options.fight, options.level) {
            stage.level = level;
        }
        if options.online.is_some() {
            let fits = match options.fight {
                sim::Fight::Duel => true,
                // Whoever joins gets what the host has.
                sim::Fight::Battle { full, light } => {
                    let level = options.level.unwrap_or_default();
                    online.join.is_none() && mech_net::Together { full, light, level, ..default() }.is_possible()
                }
                _ => false,
            };
            let army = options.army.is_some() || !options.enemies.is_empty();
            if !fits || army || options.ace.is_some() || options.tour.is_some() || options.profile {
                return Err(format!(
                    "--host and --join are for two people. --battle and --battle-of, with 2x0 to {}x{}, go with --host",
                    mech_net::MOST[0],
                    mech_net::MOST[1]
                ));
            }
            if !options.fight.fits(options.arena) {
                return Err(format!("that can't be fought in the {}", options.arena.name()));
            }
            options.online = Some(online);
        } else if of_online {
            return Err("--port, --name, --flown, --lag, --jitter, --loss and --delay only work with --host or --join".into());
        }
        if !options.fight.fits(options.arena) {
            let what = if options.fight == sim::Fight::Lesson { "first flight" } else { "room for a battle" };
            return Err(format!("there is no {what} in the {}", options.arena.name()));
        }
        if options.profile {
            if options.autotest.is_some() || options.only_shots || options.plain || options.keep_up {
                return Err("--profile goes with --no-window and --shots only".into());
            }
            return Ok(options);
        }
        if options.fight == sim::Fight::Roam && options.scripted() {
            return Err("--roam is for a player: a scripted run needs somebody to fight".into());
        }
        if options.shots.is_some() && options.autotest.is_none() {
            return Err("--shots only works with --autotest".into());
        }
        if (options.every.is_some() || options.from > 0 || options.check) && options.shots.is_none() {
            return Err("--every, --from and --check only work with --shots".into());
        }
        if options.only_shots && options.shots.is_none() {
            return Err("--only-shots only works with --shots".into());
        }
        if options.tour.is_some() && (options.scripted() || options.straight()) {
            return Err("--tour starts with the menu, so it doesn't go with what skips that".into());
        }
        if (options.film
            || options.hangar
            || options.settings
            || options.online_pages
            || options.fights
            || options.flight.is_some())
            && options.tour.is_none()
        {
            return Err("--film, --hangar, --settings, --online, --fights and --flight only work with --tour".into());
        }
        if options.no_window.is_some() && options.autotest.is_none() && options.tour.is_none() {
            return Err("--no-window only works with --autotest or --tour: nobody could play it".into());
        }
        if options.keep.is_some() && options.autotest.is_none()
            || options.watch.is_some() && options.autotest.is_none() && options.tour.is_none()
        {
            return Err("--keep only works with --autotest, and --watch with that or --tour: a player has the menu for it".into());
        }
        if options.watch.is_some() && (options.keep.is_some() || options.straight()) {
            return Err("--watch shows what is in the file, so it doesn't go with --keep or what picks a fight".into());
        }
        if options.blades_only && options.fight != sim::Fight::Duel {
            return Err("--blades-only is for a duel".into());
        }
        if options.blades && options.autotest.is_none() {
            return Err("--blades only works with --autotest".into());
        }
        if options.keep_up && options.autotest.is_none() {
            return Err("--keep-up only works with --autotest: play always does".into());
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

fn main() -> AppExit {
    home::go();
    let mut options = match Options::read(asked().into_iter()) {
        Ok(options) => options,
        Err(why) => misunderstood(&why),
    };
    if cfg!(not(target_arch = "wasm32"))
        && let Some(folder) = options.shots.as_ref().or(options.tour.as_ref())
        && let Err(why) = std::fs::create_dir_all(folder)
    {
        eprintln!("could not make {}: {why}", folder.display());
        std::process::exit(2);
    }
    if options.profile && options.no_window.is_none() {
        options.no_window = Some(profile::size_last_played(std::fs::read_to_string(frame_stats::FILE).ok().as_deref()));
    }
    // Somebody who plays sees where the report is. A script only finds it there.
    report::begin(cfg!(feature = "packaged") && !options.as_new());
    let window = Window {
        title: NAME.into(),
        resolution: options.window.map_or((1600, 900), |size| (size.x, size.y)).into(),
        // In a browser it fills the page.
        fit_canvas_to_parent: true,
        present_mode: if options.no_vsync { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync },
        ..default()
    };
    let mut app = App::new();
    app.add_plugins(offscreen::engine(&options, window))
        .insert_resource(options)
        .configure_sets(Update, (Draw::Mech, Draw::Art, Draw::Camera, Draw::Effects, Draw::Hud).chain())
        .add_plugins((
            offscreen::plugin,
            (loading::plugin, look::plugin),
            (sim::plugin, controls::plugin, scene::plugin, online::plugin),
            (animate::plugin, light::plugin, art::plugin),
            (
                (camera::plugin, cinema::plugin),
                (resolution::plugin, graphics::plugin),
                one_pass::plugin,
                plain_sky::plugin,
                (roam::plugin, replay::plugin),
                screen::plugin,
                (lens::plugin, passing::plugin),
                rehearse::plugin,
            ),
            effects::plugin,
            (
                combat::plugin,
                firebrand::plugin,
                rip::plugin,
                greatsword::plugin,
                downpour::plugin,
                (tempest::plugin, twin::plugin, carapace::plugin),
                cuts::plugin,
                lines::plugin,
                (strikes::plugin, mantle::plugin),
                (barrage::plugin, sever::plugin, ruins::plugin, hewn::plugin, commit::plugin),
                (grab::plugin, plough::plugin, joust::plugin, topple::plugin, limbs::plugin),
                (
                    fortress::plugin,
                    beacon::plugin,
                    mission::plugin,
                    inbound::plugin,
                    descent::plugin,
                    great_cannon::plugin,
                    candlemas::plugin,
                    outrush::plugin,
                    liftoff::plugin,
                    abroad::plugin,
                    (ostinato::plugin, maw::plugin),
                    halyard::plugin,
                    (rearguard::plugin, umbra::plugin),
                    freefall::plugin,
                    (plunge::plugin, blizzard::plugin, stakes::plugin, undersea::plugin),
                ),
            ),
            (props::plugin, props_art::plugin, background::plugin),
            (
                words::plugin,
                radio::plugin,
                targeting::plugin,
                (battle::plugin, goals::plugin),
                nerve::plugin,
                heed::plugin,
                practice::plugin,
                lesson::plugin,
            ),
            (
                hud::plugin,
                arms::plugin,
                record::plugin,
                (campaign::plugin, survival::plugin),
                arrival::plugin,
                aces::plugin,
                entrance::plugin,
                flourish::plugin,
            ),
            (panel::plugin, editor::plugin, menu::plugin, interface::plugin, letters::plugin, voyage::plugin),
            (frame_stats::plugin, report::plugin),
            (autotest::plugin, reel::plugin, tour::plugin, gpu_times::plugin, profile::plugin),
        ))
        .add_plugins(sound::plugin);
    #[cfg(target_os = "macos")]
    app.add_plugins((shut_out::plugin, sony_pads::plugin));
    // Last, when everything has put its steps in.
    offscreen::one_after_another(&mut app);
    let exit = app.run();
    report::end(exit.is_success());
    exit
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
        assert_eq!((read("--level easy").unwrap().level, read("").unwrap().level), (Some(mech_sim::Level::Easy), None));
        let ace = read("--ace marrow").unwrap();
        assert!(ace.ace == Some(mech_sim::Ace::Marrow) && ace.straight() && read("--ace nobody").is_err());
        assert!(read("--level").is_err() && read("--level impossible").is_err());
        let mission = read("--mission landfall").unwrap();
        assert_eq!((mission.fight.name(), mission.arena, mission.straight()), ("landfall", mech_sim::Place::Cape, true));
        for (line, straight) in [("", false), ("--plain --no-vsync", false), ("--arena colony", true), ("--roam", true)] {
            assert_eq!(read(line).unwrap().straight(), straight, "{line}");
        }
        assert!(read("--rival kestrel").unwrap().straight());
        assert!(read("--profile").unwrap().profile);
        assert_eq!(read("--profile --later 2900").unwrap().profile_later, 2_900);
        assert!(read("--breaks").unwrap().breaks && !read("").unwrap().breaks && !read("--breaks").unwrap().straight());
        assert!(read("--commit").unwrap().commit && !read("--commit").unwrap().straight());
        assert_eq!(read("--graphics low").unwrap().graphics, Some(graphics::Preset::Low));
        assert_eq!(read("--battle").unwrap().fight, read("--battle-of 3x15").unwrap().fight);
        assert!(read("--battle").unwrap().straight());
        let asked = read("--enemies lancer,stoker").unwrap();
        assert_eq!((asked.fight, asked.enemies.len(), asked.army), (sim::Fight::BATTLE, 2, None));
        let mixed = read("--battle-of 1x10 --enemies mixed").unwrap();
        assert_eq!((mixed.army, mixed.enemies.len()), (Some(mech_sim::Army::Mixed), 0));
        assert!(read("--enemies").is_err() && read("--enemies lancer,nobody").is_err());
        let practice = read("--practice stands --arena drum").unwrap();
        assert_eq!((practice.fight, practice.target), (sim::Fight::Practice, mech_sim::Target::Stands));
        let first = read("--first-flight --autotest 9").unwrap();
        assert_eq!((first.fight, first.arena, first.straight()), (sim::Fight::Lesson, mech_sim::Place::Colony, true));
        assert_eq!(read("--autotest 9 --keep fight.toml").unwrap().keep, Some("fight.toml".into()));
        assert_eq!(read("--autotest 9 --watch fight.toml").unwrap().watch, Some("fight.toml".into()));
        assert!(read("--tour out --watch fight.toml").is_ok());
        assert_eq!(read("--set light_rays=0.5 --set bent_air=1").unwrap().set.len(), 2);
        // Whoever plays can parry.
        let parries = |line: &str| read(line).unwrap().strikes() == mech_sim::Strikes::Parry;
        assert_eq!(["", "--host", "--arena drum", "--autotest 9 --parry"].map(parries), [true; 4]);
        assert!(!parries("--autotest 9"));
        let host = read("--host --arena glacier --lag 80 --loss 3 --name Ada").unwrap();
        assert!(!host.straight() && !host.as_new());
        let host = host.online.unwrap();
        assert_eq!((host.join, host.lag, host.loss, host.delay, host.name.as_deref()), (None, 80, 3, 2, Some("Ada")));
        let guest = read("--join 127.0.0.1 --flown --level easy --window 960x600").unwrap();
        assert!(guest.as_new() && guest.window == Some(UVec2::new(960, 600)));
        let guest = guest.online.unwrap();
        assert!(guest.flown && guest.join == Some(([127, 0, 0, 1], mech_net::PORT).into()));
        assert!(read("--host --battle-of 4x30").is_ok() && read("--join 127.0.0.1 --battle").is_err());
        assert!(read("--host --battle-of 1x15").is_err() && read("--host --battle --arena frozen-sea").is_err());
        assert_eq!(read("--join 127.0.0.1:5000").unwrap().online.unwrap().join.unwrap().port(), 5000);
        for wrong in [
            "--join",
            "--lag 50",
            "--flown",
            "--host --lag",
            "--host --loss 95",
            "--host --port 70000",
            "--host --roam",
            "--host --battle --enemies mixed",
            "--host --ace marrow",
            "--host --tour out",
            "--window",
            "--crash",
            "--graphics",
            "--graphics ultra",
            "--set",
            "--set light_rays",
            "--set no_such_number=1",
            "--mech",
            "--rival no-such-design",
            "--arena",
            "--arena moon",
            "--mission",
            "--mission colony",
            "--autotest",
            "--autotest x",
            "--keep fight.toml",
            "--watch fight.toml",
            "--autotest 9 --watch",
            "--autotest 9 --watch fight.toml --keep other.toml",
            "--autotest 9 --watch fight.toml --arena drum",
            "--tour out --keep fight.toml",
            "--keep-up",
            "--shots out",
            "--autotest 1 --only-shots",
            "--autotest 1 --every 5",
            "--autotest 1 --from 5",
            "--autotest 1 --shots out --every 0",
            "--practice",
            "--practice colony",
            "--first-flight --arena drum",
            "--battle-of 0x5",
            "--battle-of 9x200",
            "--battle-of 3",
            "--no-window 1920x1080",
            "--fly",
            "--profile --autotest 30",
            "--film",
            "--fights",
            "--settings",
            "--online",
            "--flight colony",
            "--tour out --flight nowhere",
            "--tour out --flight drift-duel",
            "--tour",
            "--tour out --arena colony",
            "--roam --autotest 30",
        ] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
        let flight = |line: &str| read(line).unwrap().flight.unwrap();
        assert_eq!(flight("--tour out --flight glacier"), (mech_sim::Place::Glacier, sim::Fight::Duel));
        assert_eq!(flight("--tour out --flight colony-battle"), (mech_sim::Place::Colony, sim::Fight::BATTLE));
        assert_eq!(flight("--tour out --flight first-flight").1, sim::Fight::Lesson);
        assert_eq!(flight("--tour out --flight perigee").0, mech_sim::Place::Gravamen);
        for wrong in ["1920", "0x10", "-1x10", "99999x10", "x"] {
            assert!(read(&format!("--autotest 1 --no-window {wrong}")).is_err(), "{wrong}");
        }
    }
}
