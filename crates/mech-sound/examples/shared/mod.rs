//! What the examples have in common.
#![allow(dead_code, reason = "each uses a part of it")]

use mech_sim::World;
use mech_sound::{Bank, Ears, Levels, Mixer};
use std::path::Path;
use std::sync::Arc;

pub const RATE: u32 = 48_000;

/// Where the game's camera would be.
pub fn behind(world: &World) -> Ears {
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
pub fn ready(bank: &Arc<Bank>) -> Mixer {
    let mut mixer = Mixer::new(RATE as f32);
    mixer.fill(bank.clone());
    mixer.set(Levels::default());
    for _ in 0..RATE {
        mixer.next_frame();
    }
    mixer
}

/// Its peak and loudness, and how much of it is under 150 Hz and over 4 kHz.
pub fn describe(name: &str, samples: &[[f32; 2]]) {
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

pub fn write(folder: &Path, name: &str, samples: &[[f32; 2]]) -> std::io::Result<()> {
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
