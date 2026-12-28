//! Only for the trailer: the player's own theme, conducted by hand. Bars are 100 ticks long.
#![allow(clippy::disallowed_types)]
use mech_sound::music::{MusicLevel, Suite, Theme};
use mech_sound::{Levels, Mixer};
use std::path::Path;
use std::sync::Arc;
mod shared;
use shared::{RATE, write};

/// `trailer OUT PLAN`: a line for each change, "BAR heat H", "BAR strike", "BAR won", "BAR slow S", "BAR end".
fn main() -> std::io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let plan = std::fs::read_to_string(&args[1])?;
    let lines: Vec<(f32, String, f32)> = plan
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| {
            let mut words = line.split_whitespace();
            let bar: f32 = words.next().unwrap().parse().unwrap();
            let what = words.next().unwrap().to_string();
            (bar * 100.0, what, words.next().map_or(0.0, |n| n.parse().unwrap()))
        })
        .collect();
    let end = lines.iter().find(|line| line.1 == "end").expect("an end").0 as i32;
    let mut mixer = Mixer::new(RATE as f32);
    mixer.score(Arc::new(Suite::new(Theme::StandDown)));
    let (mut heat, mut slow, mut ended, mut turns) = (0.0, 0.0, None, 0);
    let mut samples = Vec::new();
    for tick in 0..end {
        let now = tick as f32;
        for (_, what, value) in lines.iter().filter(|line| line.0 as i32 == tick) {
            match what.as_str() {
                "heat" => heat = *value,
                "slow" => slow = *value,
                "won" => ended = Some(true),
                "turn" => turns += 1,
                _ => {}
            }
        }
        // `won` with a strike on the same bar is what it leads up to.
        let strikes = lines
            .iter()
            .filter(|line| line.1 == "strike" || line.1 == "blow")
            .map(|line| (line.0 - now) / 60.0)
            .find(|left| *left > -0.05)
            .filter(|left| *left < 9.0);
        // What isn't seen coming.
        let strikes = strikes
            .filter(|left| *left <= 0.0 || !lines.iter().any(|l| l.1 == "blow" && ((l.0 - now) / 60.0 - left).abs() < 0.001));
        let music = MusicLevel { theme: Theme::StandDown, heat, ended, strikes, turns, behind: 0.0 };
        mixer.set(Levels { music, slow, running: false, ..Levels::default() });
        samples.extend((0..RATE / 60).map(|_| mixer.next_frame()));
    }
    let out = Path::new(&args[0]);
    std::fs::create_dir_all(out)?;
    write(out, "trailer-music", &samples)
}
