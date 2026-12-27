//! Writes every sound, the engines going through what they do, and a minute of two bots fighting, as
//! WAV files.
//!
//!     cargo run --release -p mech-sound --example render -- out

use mech_sim::{Arena, Bot, Loadout, Slot, TICKS_PER_SECOND, Tuning, World};
use mech_sound::{Bank, Director, EngineLevel, Levels, Play, Sound};
use std::path::Path;
use std::sync::Arc;

mod shared;
use shared::{RATE, behind, describe, ready, write};

fn main() -> std::io::Result<()> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "sounds".into());
    let folder = Path::new(&folder);
    std::fs::create_dir_all(folder)?;
    let bank = Arc::new(Bank::new());
    println!("{:<14}{:>8}{:>8}{:>9}{:>9}", "", "peak", "loud", "low", "high");

    for &sound in Sound::ALL {
        let mut mixer = ready(&bank);
        mixer.play(Play::here(sound));
        let samples = (0..RATE as usize * 5).map(|_| mixer.next_frame()).collect::<Vec<_>>();
        let last = samples.iter().rposition(|frame| frame[0].abs() > 0.0005).unwrap_or(0);
        write(folder, &format!("{sound:?}").to_lowercase(), &samples[..(last + 2_400).min(samples.len())])?;
        describe(&format!("{sound:?}"), &samples[..=last]);
    }

    // Boost, a dash, one that is held, the charge, the launch, and the wind-down.
    let mut mixer = ready(&bank);
    let mut samples = Vec::new();
    let mut part = |name: &str, seconds: f32, first: Option<Sound>, level: &dyn Fn(f32) -> EngineLevel| {
        if let Some(sound) = first {
            mixer.play(Play::here(sound));
        }
        let (count, from) = ((seconds * RATE as f32) as usize, samples.len());
        for index in 0..count {
            let mut levels = Levels::default();
            levels.engines[0] = (level(index as f32 / count as f32), None);
            mixer.set(levels);
            samples.push(mixer.next_frame());
        }
        describe(name, &samples[from..]);
    };
    let still = EngineLevel { idle: 1.0, ..Default::default() };
    let boost = EngineLevel { burn: 1.0, air: 0.25, ..still };
    part("idle", 1.5, None, &|_| still);
    part("boost", 2.0, None, &|_| boost);
    part("dash", 1.0, Some(Sound::QuickBoost), &|_| boost);
    part("held dash", 1.5, Some(Sound::QuickBoost), &|_| EngineLevel { after: 0.3, air: 0.7, ..boost });
    part("let go", 0.8, None, &|_| boost);
    part("lift", 1.2, None, &|_| EngineLevel { lift: 1.0, ..still });
    part("charge", 0.9, None, &|part| EngineLevel { charge: part, ..still });
    part("charge held", 0.5, None, &|_| EngineLevel { charge: 1.0, ..still });
    part("launch", 1.3, Some(Sound::Launch), &|_| EngineLevel { burn: 1.0, after: 1.0, air: 1.0, ..still });
    part("coast", 1.5, None, &|part| EngineLevel { air: 1.0 - part, ..still });
    write(folder, "engines", &samples)?;
    fight(folder, &bank)
}

/// Two bots, heard from behind the first.
fn fight(folder: &Path, bank: &Arc<Bank>) -> std::io::Result<()> {
    const SECONDS: i32 = 60;
    let mut world = World::with_loadouts(Arena::colony(), Tuning::default(), &[Loadout::default(), guns()]);
    let mut bots: Vec<_> = (0..2).map(|index| Bot::new(900 + index as u32, world.mechs[index].aim_yaw)).collect();
    let (mut mixer, mut director) = (ready(bank), Director::new(0));
    let (mut samples, mut most) = (Vec::new(), 0);
    let mut counts = [(0, 0); Sound::ALL.len()];
    for _ in 0..SECONDS * TICKS_PER_SECOND {
        let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
        world.step(&inputs);
        let ears = behind(&world);
        let mut plays: Vec<_> = world.events.iter().flat_map(|event| director.hear(&world, event, &ears)).collect();
        plays.extend(director.pass(&world, &ears, 1.0 / TICKS_PER_SECOND as f32));
        for play in plays {
            let (asked, played) = &mut counts[play.sound as usize];
            *asked += 1;
            *played += u32::from(mixer.play(play));
        }
        mixer.set(director.levels(&world, &ears));
        samples.extend((0..RATE / TICKS_PER_SECOND as u32).map(|_| mixer.next_frame()));
        most = most.max(mixer.voices());
    }
    describe("fight", &samples);
    println!("{most} sounds at once at most. Played, of those asked for:");
    for (sound, (asked, played)) in Sound::ALL.iter().zip(counts).filter(|(_, (asked, _))| *asked > 0) {
        println!("  {:<14}{played:>5} of {asked}", format!("{sound:?}"));
    }
    write(folder, "fight", &samples)
}

/// A mech with both of the guns, so that the fight has every weapon in it.
fn guns() -> Loadout {
    let mut loadout = Loadout::default();
    for (slot, id) in [(Slot::RightHand, "millstone"), (Slot::LeftHand, "bellringer")] {
        loadout.set(slot, id).expect("it is on the list");
    }
    loadout
}
