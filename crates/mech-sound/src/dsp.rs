//! The small parts that sounds are built from.

use std::f32::consts::TAU;

/// White noise from a seed, so that the same sound comes out the same every time.
#[derive(Clone, Debug)]
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        // Neighbouring seeds would otherwise start out alike.
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }

    /// -1 to 1.
    pub fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * (self.next() * 0.5 + 0.5)
    }
}

/// How much of the gap a one-pole filter with this cutoff closes each sample.
pub fn share(cutoff: f32, rate: f32) -> f32 {
    1.0 - (-TAU * cutoff / rate).exp()
}

/// How much of the gap something that fades in about this many seconds closes each sample.
pub fn fade(seconds: f32, rate: f32) -> f32 {
    1.0 - (-1.0 / (seconds * rate)).exp()
}

/// Two low-passes in a row, whose cutoff can move: noise through it is a rush and not a hiss.
#[derive(Copy, Clone, Debug, Default)]
pub struct Soft(f32, f32);

impl Soft {
    pub fn run(&mut self, input: f32, share: f32) -> f32 {
        self.0 += share * (input - self.0);
        self.1 += share * (self.0 - self.1);
        self.1
    }
}

/// Takes out what is below a pitch.
#[derive(Copy, Clone, Debug, Default)]
pub struct Cut(f32);

impl Cut {
    pub fn run(&mut self, input: f32, share: f32) -> f32 {
        self.0 += share * (input - self.0);
        input - self.0
    }
}

/// Something going round, 0 to 1.
#[derive(Copy, Clone, Debug, Default)]
pub struct Phase(pub f32);

impl Phase {
    /// A sine at this pitch, which may change from sample to sample.
    pub fn sine(&mut self, pitch: f32, rate: f32) -> f32 {
        self.bent(pitch, 0.0, rate)
    }

    /// The same with its phase pushed about, which gives it an edge.
    pub fn bent(&mut self, pitch: f32, by: f32, rate: f32) -> f32 {
        let now = self.0;
        self.0 = (now + pitch / rate).fract();
        ((now + by) * TAU).sin()
    }
}

/// Up over `attack` seconds and then away by `decay`.
pub fn hit(age: f32, attack: f32, decay: f32) -> f32 {
    if age < 0.0 { 0.0 } else { (age / attack).min(1.0) * (-age / decay).exp() }
}

/// From `from` toward `to`, most of the way in `seconds`.
pub fn slide(age: f32, from: f32, to: f32, seconds: f32) -> f32 {
    to + (from - to) * (-age / seconds).exp()
}
