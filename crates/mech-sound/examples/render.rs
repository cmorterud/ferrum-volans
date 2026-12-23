//! Writes every sound, the engines going through what they do, and a minute of two bots fighting, as
//! WAV files.
//!
//!     cargo run --release -p mech-sound --example render -- out

use mech_sim::{Arena, Bot, Loadout, Slot, TICKS_PER_SECOND, Tuning, World};
use mech_sound::{Bank, Director, Ears, EngineLevel, Levels, Mixer, Play, Sound};
use std::path::Path;
use std::sync::Arc;

const RATE: u32 = 48_000;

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

/// Where the game's camera would be.
fn behind(world: &World) -> Ears {
    let (mech, turn) = (&world.mechs[0], f32::from(world.mechs[0].aim_yaw as i16) / 32_768.0 * std::f32::consts::PI);
    let (sin, cos) = turn.sin_cos();
    let back = [sin, 0.0, cos];
    let at = [mech.position.x, mech.position.y, mech.position.z].map(|part| part.to_num::<f32>());
    Ears {
        at: [at[0] + back[0] * 46.0, at[1] + 20.0, at[2] + back[2] * 46.0],
        right: [cos, 0.0, -sin],
        up: [0.0, 1.0, 0.0],
        back,
    }
}

/// A mixer that has settled.
fn ready(bank: &Arc<Bank>) -> Mixer {
    let mut mixer = Mixer::new(RATE as f32);
    mixer.fill(bank.clone());
    mixer.set(Levels::default());
    for _ in 0..RATE {
        mixer.next_frame();
    }
    mixer
}

/// Its peak and loudness, and how much of it is under 150 Hz and over 4 kHz.
fn describe(name: &str, samples: &[[f32; 2]]) {
    let power = |values: &mut dyn Iterator<Item = f32>| values.map(|value| value * value).sum::<f32>();
    let peak = samples.iter().fold(0.0_f32, |most, frame| most.max(frame[0].abs()).max(frame[1].abs()));
    let share = |cutoff: f32| 1.0 - (-std::f32::consts::TAU * cutoff / RATE as f32).exp();
    let (mut low, mut dull) = ([0.0; 2], [0.0; 2]);
    let (mut lows, mut highs) = (0.0, 0.0);
    for frame in samples {
        low[0] += share(150.0) * (frame[0] - low[0]);
        low[1] += share(150.0) * (low[0] - low[1]);
        dull[0] += share(4_000.0) * (frame[0] - dull[0]);
        lows += low[1] * low[1];
        highs += (frame[0] - dull[0]).powi(2);
    }
    let all = power(&mut samples.iter().map(|frame| frame[0])).max(1e-12);
    // The loudest twentieth of a second.
    let loud = samples.chunks(2_400).map(|part| power(&mut part.iter().map(|frame| frame[0])) / 2_400.0).fold(0.0, f32::max);
    println!("{name:<14}{peak:>8.2}{:>7.1}dB{:>8.0}%{:>8.0}%", 10.0 * loud.log10(), 100.0 * lows / all, 100.0 * highs / all);
}

fn write(folder: &Path, name: &str, samples: &[[f32; 2]]) -> std::io::Result<()> {
    let bytes = samples.len() as u32 * 4;
    let mut file = Vec::with_capacity(44 + bytes as usize);
    file.extend(b"RIFF");
    file.extend((36 + bytes).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16_u32.to_le_bytes());
    file.extend(1_u16.to_le_bytes());
    file.extend(2_u16.to_le_bytes());
    file.extend(RATE.to_le_bytes());
    file.extend((RATE * 4).to_le_bytes());
    file.extend(4_u16.to_le_bytes());
    file.extend(16_u16.to_le_bytes());
    file.extend(b"data");
    file.extend(bytes.to_le_bytes());
    file.extend(samples.iter().flatten().flat_map(|sample| ((sample.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes()));
    std::fs::write(folder.join(format!("{name}.wav")), file)
}
