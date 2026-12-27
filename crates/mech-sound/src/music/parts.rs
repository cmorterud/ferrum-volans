//! What the instruments are built from.

use crate::dsp::Noise;
use std::f32::consts::{PI, TAU};

/// What the music is worked out at.
pub const RATE: f32 = crate::BANK_RATE;

/// How many samples a filter keeps its pitch for: working that out is what costs.
pub const HOLD: usize = 32;

/// A filter that gives what is below a pitch, around it and above it.
#[derive(Copy, Clone, Debug, Default)]
pub struct Sieve {
    band: f32,
    low: f32,
}

#[derive(Copy, Clone, Debug, Default)]
pub struct Sieved {
    pub low: f32,
    pub band: f32,
    pub high: f32,
}

impl Sieve {
    /// `pitch` is from [`pitch`]. `ring` is 1.4 for a plain one, and rings more the lower it is.
    pub fn run(&mut self, input: f32, pitch: f32, ring: f32) -> Sieved {
        let band = (self.band + pitch * (input - self.low)) / (1.0 + pitch * (pitch + ring));
        let low = self.low + pitch * band;
        self.band = 2.0 * band - self.band;
        self.low = 2.0 * low - self.low;
        Sieved { low, band, high: input - ring * band - low }
    }
}

/// A pitch in Hz, as a [`Sieve`] wants it.
pub fn pitch(hz: f32, rate: f32) -> f32 {
    (PI * (hz / rate).min(0.45)).tan()
}

/// A saw's wave without the pitches that it can't have at this rate.
pub fn saw(phase: &mut f32, step: f32) -> f32 {
    *phase += step;
    if *phase >= 1.0 {
        *phase -= 1.0;
    }
    let at = *phase;
    let round = if at < step {
        let part = at / step;
        2.0 * part - part * part - 1.0
    } else if at > 1.0 - step {
        let part = (at - 1.0) / step;
        part * part + 2.0 * part + 1.0
    } else {
        0.0
    };
    2.0 * at - 1.0 - round
}

/// How far apart two pitches are that lie this many hundredths of a half tone apart.
pub fn cents(cents: f32) -> f32 {
    (cents / 1_200.0).exp2()
}

/// The pitch in Hz of a key on a piano, where 69 is the A above the middle.
pub fn key(key: f32) -> f32 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}

/// Two channels of the same length.
#[derive(Clone, Debug, Default)]
pub struct Wide {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl Wide {
    pub fn new(samples: usize) -> Self {
        Self { left: vec![0.0; samples], right: vec![0.0; samples] }
    }

    pub fn len(&self) -> usize {
        self.left.len()
    }

    /// Lays a sound over it, `at` samples in.
    pub fn lay(&mut self, clip: &Self, at: usize, left: f32, right: f32) {
        for (ours, theirs, level) in [(&mut self.left, &clip.left, left), (&mut self.right, &clip.right, right)] {
            let Some(ours) = ours.get_mut(at..) else { continue };
            for (sum, sample) in ours.iter_mut().zip(theirs) {
                *sum += sample * level;
            }
        }
    }
}

/// A large hall: eight long delays that feed each other. Only for what is worked out beforehand.
pub struct Hall {
    lines: [Vec<f32>; 8],
    at: [usize; 8],
    dark: [f32; 8],
    low: [f32; 8],
    keep: [f32; 8],
    smear: [(Vec<f32>, usize); 6],
    share: f32,
    wait: (Vec<[f32; 2]>, usize),
}

impl Hall {
    /// How long it takes to fade away, and the pitch above which it fades sooner.
    pub fn new(seconds: f32, bright: f32) -> Self {
        let long = [0.0409, 0.0487, 0.0563, 0.0617, 0.0719, 0.0797, 0.0893, 0.0971];
        let short = [0.0047, 0.0113, 0.0071, 0.0053, 0.0127, 0.0067];
        Self {
            lines: long.map(|part: f32| vec![0.0; (part * RATE) as usize]),
            at: [0; 8],
            dark: [0.0; 8],
            low: [0.0; 8],
            keep: long.map(|part| 10_f32.powf(-3.0 * part / seconds)),
            smear: short.map(|part: f32| (vec![0.0; (part * RATE) as usize], 0)),
            share: crate::dsp::share(bright, RATE),
            wait: (vec![[0.0; 2]; (0.022 * RATE) as usize], 0),
        }
    }

    pub fn run(&mut self, input: [f32; 2]) -> [f32; 2] {
        let (line, at) = &mut self.wait;
        let input = std::mem::replace(&mut line[*at], input);
        *at = (*at + 1) % line.len();
        // Smeared first, so that a hit comes back as a wash and not as echoes.
        let mut sides = input;
        for (index, (line, at)) in self.smear.iter_mut().enumerate() {
            let side = &mut sides[index / 3];
            let late = line[*at];
            let fresh = *side + 0.62 * late;
            line[*at] = fresh;
            *side = late - 0.62 * fresh;
            *at = (*at + 1) % line.len();
        }
        let mut out = [0.0; 8];
        for (index, out) in out.iter_mut().enumerate() {
            let sample = self.lines[index][self.at[index]];
            let (dark, low) = (&mut self.dark[index], &mut self.low[index]);
            *dark += self.share * (sample - *dark);
            // The lowest pitches would only pile up.
            *low += 0.009 * (*dark - *low);
            *out = (*dark - 0.8 * *low) * self.keep[index];
        }
        // Each hears all the others, and nothing grows.
        let mut mixed = out;
        for size in [1, 2, 4] {
            for start in (0..8).filter(|index| index & size == 0) {
                let (a, b) = (mixed[start], mixed[start + size]);
                (mixed[start], mixed[start + size]) = (a + b, a - b);
            }
        }
        for (index, back) in mixed.into_iter().enumerate() {
            let back = back * 0.353_55;
            self.lines[index][self.at[index]] = sides[index % 2] + if back.abs() < 1e-12 { 0.0 } else { back };
            self.at[index] = (self.at[index] + 1) % self.lines[index].len();
        }
        [0.4 * (out[0] + out[2] - out[4] + out[6]), 0.4 * (out[1] - out[3] + out[5] + out[7])]
    }
}

/// Half as many samples a second, without folding what is too high for that back down.
pub fn halve(samples: &[f32], loops: bool) -> Vec<f32> {
    // Every second one of these is zero but for the middle.
    const REACH: isize = 23;
    let weigh = |away: isize| {
        let x = away as f32 * 0.5 * PI;
        let window = 0.5 + 0.5 * (PI * away as f32 / (REACH + 1) as f32).cos();
        0.5 * window * if away == 0 { 1.0 } else { x.sin() / x }
    };
    let weights: Vec<_> = (-REACH..=REACH).filter(|away| away % 2 != 0).map(|away| (away, weigh(away))).collect();
    let length = samples.len() as isize;
    let get = |at: isize| match (0..length).contains(&at) {
        true => samples[at as usize],
        false if loops => samples[at.rem_euclid(length) as usize],
        false => 0.0,
    };
    (0..length / 2)
        .map(|index| 0.5 * get(2 * index) + weights.iter().map(|(away, weight)| weight * get(2 * index + away)).sum::<f32>())
        .collect()
}

/// A few sines with a start of their own: struck metal, bells, skins.
pub fn sines(age: f32, partials: &[(f32, f32, f32)], base: f32, glide: f32) -> f32 {
    partials.iter().map(|(ratio, level, decay)| level * (TAU * base * ratio * (age + glide)).sin() * (-age / decay).exp()).sum()
}

/// Fades the last few milliseconds, so that nothing ends with a click.
pub fn close(samples: &mut [f32], seconds: f32) {
    let count = ((seconds * RATE) as usize).min(samples.len());
    let from = samples.len() - count;
    for (index, sample) in samples[from..].iter_mut().enumerate() {
        *sample *= 1.0 - (index + 1) as f32 / count as f32;
    }
}

/// As loud as asked for at its loudest.
pub fn even(samples: &mut [f32], peak: f32) {
    let most = samples.iter().fold(1e-9_f32, |most, sample| most.max(sample.abs()));
    samples.iter_mut().for_each(|sample| *sample *= peak / most);
}

pub fn seeded(seed: u32) -> Noise {
    Noise::new(seed.wrapping_mul(7_919).wrapping_add(13))
}
