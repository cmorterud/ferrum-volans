//! Writes the music as WAV files: each theme going through all that it does, and two bots fighting to it.
//!
//!     cargo run --release -p mech-sound --example music -- out
//!
//! With `--layers` it writes each layer by itself instead, and with `--only Volans` nothing but that theme.
#![allow(clippy::disallowed_types, reason = "it says how long the work takes")]

use mech_sim::{Arena, Bot, Fp, Loadout, TICKS_PER_SECOND, Tuning, World};
use mech_sound::music::{Conductor, Layer, MusicLevel, Sting, Suite, Theme};
use mech_sound::{Bank, Director, Levels, Mixer};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

mod shared;
use shared::{RATE, behind, describe, ready, write};

fn main() -> std::io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let only = args.iter().position(|arg| arg == "--only").map(|at| at + 1);
    let folder = args.iter().enumerate().find(|(at, arg)| !arg.starts_with("--") && Some(*at) != only);
    let folder = folder.map_or("music", |(_, arg)| arg);
    let only = only.and_then(|at| args.get(at));
    let folder = Path::new(folder);
    std::fs::create_dir_all(folder)?;
    for &theme in Theme::ALL.iter().filter(|theme| only.is_none_or(|only| format!("{theme:?}") == *only)) {
        let start = Instant::now();
        let suite = Arc::new(Suite::new(theme));
        println!("{theme:?}: {:.1} s to work out, {:.0} MB", start.elapsed().as_secs_f32(), suite.bytes() as f32 / 1e6);
        if args.iter().any(|arg| arg == "--layers") {
            layers(folder, &suite)?;
        } else {
            tour(folder, &suite)?;
        }
    }
    if args.iter().any(|arg| arg == "--fight") {
        fight(folder)?;
    }
    Ok(())
}

fn layers(folder: &Path, suite: &Suite) -> std::io::Result<()> {
    let tapes = Layer::ALL.iter().map(|layer| (format!("{layer:?}"), suite.layer(*layer)));
    for (name, tape) in tapes.chain(Sting::ALL.iter().map(|sting| (format!("{sting:?}"), suite.sting(*sting)))) {
        let pairs = tape.samples.iter().map(|pair| pair.map(|sample| f32::from(sample) * tape.level));
        let samples: Vec<_> = pairs.flat_map(|pair| std::iter::repeat_n(pair, tape.every as usize)).collect();
        describe(&name, &samples);
        write(folder, &format!("{:?}-{name}", suite.theme).to_lowercase(), &samples)?;
    }
    Ok(())
}

/// Nobody there, somebody near, a fight, a goal, as hard as one gets, time standing still, something that comes down,
/// and the end.
fn tour(folder: &Path, suite: &Arc<Suite>) -> std::io::Result<()> {
    let mut mixer = Mixer::new(RATE as f32);
    mixer.score(suite.clone());
    let mut samples = Vec::new();
    let parts = [
        ("calm", 14.0, 0.0, 0.0),
        ("closing in", 11.0, 1.0, 0.0),
        ("fight", 27.0, 2.0, 0.0),
        ("peak", 20.0, 3.0, 0.0),
        ("slow", 4.0, 3.0, 1.0),
        ("peak", 8.0, 3.0, 0.0),
        ("comes down", 10.0, 2.0, 0.0),
        ("down", 14.0, 2.0, 0.0),
        ("won", 19.0, 0.0, 0.0),
    ];
    // A song winds itself up for a while and then opens, all of it once. It has no other way to begin.
    let bar = suite.bar as f32 / mech_sound::BANK_RATE;
    let bars = |bars: u32| (bars * suite.bar) as f32 / mech_sound::BANK_RATE;
    let whole = |seconds: f32| bars(((seconds / bar / 4.0).round() * 4.0).max(4.0) as u32);
    let song = [
        ("winds up", bars(suite.winds()).min(whole(27.0)), 1.5, 0.0),
        ("opens", bars(suite.bars()) - 0.02, 3.0, 0.0),
        ("won", 15.0, 0.0, 0.0),
    ];
    let parts = if suite.is_song { &song[..] } else { &parts[..] };
    let mut turns = 0;
    for &(name, seconds, heat, slow) in parts {
        let from = samples.len();
        turns += u32::from(name == "peak");
        let ended = (name == "won").then_some(true);
        for tick in 0..(seconds * TICKS_PER_SECOND as f32) as i32 {
            let left = seconds - tick as f32 / TICKS_PER_SECOND as f32;
            let strikes = (name == "comes down").then_some(left);
            let music = MusicLevel { theme: suite.theme, heat, ended, strikes, turns, behind: 0.0 };
            mixer.set(Levels { music, slow, running: false, ..Levels::default() });
            samples.extend((0..RATE / TICKS_PER_SECOND as u32).map(|_| mixer.next_frame()));
        }
        println!("{:>5.0} s", from as f32 / RATE as f32);
        describe(name, &samples[from..]);
    }
    write(folder, &format!("{:?}", suite.theme).to_lowercase(), &samples)
}

/// Two bots, with everything else that is heard of it.
fn fight(folder: &Path) -> std::io::Result<()> {
    const SECONDS: i32 = 80;
    let tuning = Tuning { nerve_on: Fp::ONE, ..Tuning::default() };
    let mut world = World::with_loadouts(Arena::colony(), tuning, &[Loadout::default(); 2]);
    let mut bots: Vec<_> = (0..2).map(|index| Bot::new(900 + index as u32, world.mechs[index].aim_yaw)).collect();
    let bank = Arc::new(Bank::new());
    let (mut mixer, mut director, mut conductor) = (ready(&bank), Director::new(0), Conductor::new(0));
    mixer.score(Arc::new(Suite::new(Theme::default())));
    let mut samples = Vec::new();
    for tick in 0..SECONDS * TICKS_PER_SECOND {
        let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
        world.step(&inputs);
        let ears = behind(&world);
        let mut plays: Vec<_> = world.events.iter().flat_map(|event| director.hear(&world, event, &ears)).collect();
        world.events.iter().for_each(|event| conductor.hear(&world, event));
        let seconds = 1.0 / TICKS_PER_SECOND as f32;
        plays.extend(director.pass(&world, &ears, seconds));
        for play in plays {
            mixer.play(play);
        }
        let music = conductor.level(&world, seconds);
        if tick % (2 * TICKS_PER_SECOND) == 0 {
            println!("{:>4} s  heat {:.2}", tick / TICKS_PER_SECOND, music.heat);
        }
        mixer.set(Levels { music, ..director.levels(&world, &ears) });
        samples.extend((0..RATE / TICKS_PER_SECOND as u32).map(|_| mixer.next_frame()));
    }
    describe("fight", &samples);
    write(folder, "fight-with-music", &samples)
}
