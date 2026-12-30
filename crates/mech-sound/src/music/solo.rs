//! Whoever plays a whole line alone, on one bow or one breath: nothing is as easily told from a machine as that, so none
//! of it is put together from single notes.

use super::parts::{HOLD, RATE, Sieve, cents, close, even, key, pitch, saw, seeded};
use super::singer::Syllable;
use std::f32::consts::TAU;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Solo {
    Fiddle,
    /// A whistle of tin, with fingers that flick at every note.
    Whistle,
    Trumpet,
    /// A machine that sings: three saws and a filter that opens with each note.
    Machine,
    /// Breath and no voice.
    Whisper,
    /// Somebody who whistles through their teeth and has all the time there is.
    Lips,
    /// The one pipe of a bagpipe that has holes. It can't be played softly, and it can't be stopped: what parts one note
    /// from the next is another one, far up and too short to be heard as that.
    Chanter,
}

/// How a line is led.
struct Hand {
    /// Seconds from one note to the next, on one bow.
    glides: f32,
    /// Hundredths of a half tone, how fast, and from when on.
    sways: (f32, f32, f32),
    /// How far under a note it starts, in half tones.
    scoop: f32,
    starts: f32,
    ends: f32,
    /// What is left between two notes.
    dip: f32,
    /// And how long that takes, in seconds.
    gap: f32,
}

/// Where the wood of a fiddle rings, and how much.
const WOOD: [(f32, f32); 15] = [
    (275.0, 1.6),
    (450.0, 1.7),
    (540.0, 1.8),
    (700.0, 1.0),
    (860.0, 1.3),
    (1_020.0, 1.1),
    (1_230.0, 0.8),
    (1_530.0, 1.2),
    (1_880.0, 1.0),
    (2_250.0, 1.6),
    (2_640.0, 1.9),
    (3_060.0, 1.8),
    (3_600.0, 1.2),
    (4_300.0, 0.9),
    (5_400.0, 0.7),
];

impl Solo {
    fn hand(self) -> Hand {
        match self {
            Self::Fiddle => {
                Hand { glides: 0.022, sways: (22.0, 5.7, 0.14), scoop: 0.35, starts: 0.1, ends: 0.12, dip: 0.3, gap: 0.04 }
            }
            Self::Whistle => {
                Hand { glides: 0.006, sways: (13.0, 5.2, 0.3), scoop: 0.25, starts: 0.014, ends: 0.03, dip: 0.55, gap: 0.012 }
            }
            Self::Trumpet => {
                Hand { glides: 0.004, sways: (13.0, 5.2, 0.5), scoop: 0.2, starts: 0.035, ends: 0.07, dip: 0.0, gap: 0.03 }
            }
            Self::Machine => {
                Hand { glides: 0.03, sways: (14.0, 6.0, 0.25), scoop: 0.0, starts: 0.005, ends: 0.07, dip: 0.5, gap: 0.015 }
            }
            Self::Lips => {
                Hand { glides: 0.034, sways: (45.0, 5.3, 0.25), scoop: 1.2, starts: 0.07, ends: 0.1, dip: 0.5, gap: 0.03 }
            }
            Self::Chanter => {
                Hand { glides: 0.0015, sways: (0.0, 5.0, 1.0), scoop: 0.0, starts: 0.02, ends: 0.03, dip: 1.0, gap: 0.01 }
            }
            Self::Whisper => {
                Hand { glides: 0.03, sways: (0.0, 5.0, 1.0), scoop: 0.0, starts: 0.12, ends: 0.12, dip: 0.0, gap: 0.05 }
            }
        }
    }

    /// The line, at a peak of 1.
    pub fn play(self, line: &[Syllable], seed: u32) -> Vec<f32> {
        let Some(last) = line.last() else { return Vec::new() };
        let mut noise = seeded(seed);
        let hand = self.hand();
        let count = ((last.at + last.long + 0.4) * RATE) as usize;
        let mut out = Vec::with_capacity(count);
        let touches = |index: usize| line.get(index + 1).is_some_and(|next| next.at - line[index].at - line[index].long < 0.04);
        let block = HOLD as f32 / RATE;
        let (mut index, mut at) = (0, line[0].key - hand.scoop);
        let (mut sway, mut drift, mut wander) = (noise.between(0.0, 1.0), 0.0_f32, 0.0_f32);
        let (mut level, mut goal, mut slope) = (0.0_f32, 0.0_f32, 0.0_f32);
        let mut phases = [0.0_f32, 0.37, 0.71];
        let mut step = 0.0;
        let (mut one, mut two, mut open) = (Sieve::default(), Sieve::default(), 0.05);
        let mut rings = [Sieve::default(); 5];
        let mut wood = WOOD.map(|(hz, level)| (Sieve::default(), pitch(hz, RATE), level));
        let mut rings_at = [0.1; 5];
        let (mut hiss, mut hiss_at, mut chiff) = (Sieve::default(), 0.1, 0.0_f32);
        for sample in 0..count {
            if sample % HOLD == 0 {
                let now = sample as f32 / RATE;
                while index + 1 < line.len() && now >= line[index + 1].at {
                    index += 1;
                    if !touches(index - 1) {
                        at = line[index].key - hand.scoop;
                    }
                }
                let note = line[index];
                let (age, left) = ((now - note.at).max(0.0), note.at + note.long - now);
                let mut to = note.key;
                // The finger that flicks, too short to be a note.
                if self == Self::Whistle && note.tongue && age < 0.026 && note.long > 0.17 {
                    to += 2.6;
                }
                // One such note before every note, and two before those that have the time for it.
                if self == Self::Chanter && note.tongue {
                    let flicks = if note.long > 0.3 { 0.052 } else { 0.024 };
                    if age < flicks {
                        let high = if (age / 0.026) as i32 == 1 { -5.0 } else { 12.0 };
                        to = (line[0].key + 7.0 + high).clamp(note.key - 5.0, note.key + 12.0);
                        if (to - note.key).abs() < 1.5 {
                            to += 3.0;
                        }
                    }
                }
                at += (to - at) * (1.0 - (-block / hand.glides).exp());
                let (far, fast, late) = hand.sways;
                let deep = far * ((age - late) / 0.35).clamp(0.0, 1.0) * f32::from(u8::from(note.long > 0.32));
                sway = (sway + fast * block * (1.0 + 0.1 * noise.next())).fract();
                wander += noise.next() * 0.3 - wander * 0.004;
                drift += (wander - drift) * 0.01;
                let hz = key(at) * cents(deep * (TAU * sway).sin() + drift.clamp(-9.0, 9.0));
                step = hz / RATE;

                let fresh = index == 0 || !touches(index - 1);
                let from = if fresh {
                    0.0
                } else if note.tongue {
                    hand.dip
                } else {
                    0.92
                };
                let rises = from + (1.0 - from) * (1.0 - (-3.0 * age / hand.starts).exp());
                // Every long note is led somewhere.
                let swells = 0.82 + 0.18 * (age / 0.6).clamp(0.0, 1.0);
                let struck = 0.25 * (-age / 0.06).exp() * f32::from(u8::from(note.tongue));
                // The bow turns and the tongue shuts a moment before the next note is due.
                let anew = line.get(index + 1).is_some_and(|next| next.tongue);
                let goes = match touches(index) {
                    true if anew => hand.dip + (1.0 - hand.dip) * (left / hand.gap).clamp(0.0, 1.0),
                    true => 1.0,
                    false if left > 0.0 => 1.0,
                    false => (left / (hand.ends * 0.5)).exp(),
                };
                level = goal;
                let shape = match self {
                    // Falls off like anything that is said.
                    Self::Whisper => rises * (1.0 - 0.75 * (age / note.long.max(0.05)).clamp(0.0, 1.0)),
                    Self::Chanter => rises,
                    // The lips give way with every sway.
                    Self::Lips => rises * swells * (1.0 + 0.3 * deep / far * (TAU * sway + 1.0).sin()),
                    _ => rises * swells + struck * from.max(0.4),
                };
                goal = shape * goes;
                slope = (goal - level) / HOLD as f32;
                chiff = (-age / 0.03).exp() * f32::from(u8::from(note.tongue));
                let bright = match self {
                    Self::Fiddle => 2_500.0 + 6_500.0 * goal + hz,
                    Self::Trumpet => 500.0 + hz + 4_600.0 * goal.powf(1.5),
                    Self::Machine => 900.0 + 1.5 * hz + 5_500.0 * (-age / 0.18).exp() + 1_800.0 * goal,
                    Self::Whistle | Self::Whisper | Self::Lips => 9_000.0,
                    Self::Chanter => 7_800.0,
                };
                open = pitch(bright.min(15_000.0), RATE);
                let mouth = if note.tongue && age < 0.09 { [1_500.0, 2_400.0, 3_300.0] } else { note.vowel.rings() };
                let at = match self {
                    Self::Trumpet => [1_050.0, 1_450.0, 2_300.0, 3_100.0, 4_500.0],
                    Self::Chanter => [1_150.0, 1_900.0, 2_700.0, 3_600.0, 5_200.0],
                    _ => [mouth[0], mouth[1], mouth[2], 3_900.0, 6_000.0],
                };
                for (ring, at) in rings_at.iter_mut().zip(at) {
                    *ring += (pitch(at, RATE) - *ring) * 0.12;
                }
                hiss_at = match self {
                    Self::Whistle => pitch(hz * 1.02, RATE),
                    Self::Lips => pitch(hz, RATE),
                    _ => pitch(3_400.0, RATE),
                };
            }
            level += slope;
            let air = noise.next();
            let made = match self {
                Self::Fiddle => {
                    let rosin = hiss.run(air, hiss_at, 0.8).band * (0.12 + 0.5 * chiff);
                    let string = one.run(saw(&mut phases[0], step) + rosin, open, 1.3).low;
                    // Each overtone falls into another of these, and a finger that sways moves all of them in and out.
                    let body: f32 =
                        wood.iter_mut().map(|(ring, at, level)| ring.run(string, *at, 0.11).band * 0.11 * *level).sum();
                    0.12 * string + body
                }
                Self::Trumpet => {
                    let lips = saw(&mut phases[0], step) + 0.05 * air * (0.3 + chiff);
                    let tube = two.run(one.run(lips, open, 0.95).low, open, 1.3).low;
                    let bell: f32 = rings
                        .iter_mut()
                        .zip(rings_at)
                        .zip([0.7, 1.4, 1.2, 0.6, 0.2])
                        .map(|((ring, at), level)| ring.run(tube, at, 0.6).band * 0.6 * level)
                        .sum();
                    (1.5 * (0.45 * tube + 1.2 * bell)).tanh()
                }
                Self::Machine => {
                    let sum: f32 = phases.iter_mut().zip([0.9945, 1.0, 1.006]).map(|(phase, tune)| saw(phase, step * tune)).sum();
                    two.run(one.run(0.4 * sum, open, 0.6).low, open, 1.2).low
                }
                Self::Whistle => {
                    phases[0] = (phases[0] + step).fract();
                    let wave = TAU * phases[0];
                    let tone = wave.sin() + 0.16 * (2.0 * wave).sin() + 0.07 * (3.0 * wave + 0.6).sin();
                    tone + hiss.run(air, hiss_at, 0.12).band * (0.1 + 0.5 * chiff) + 0.02 * air
                }
                Self::Lips => {
                    phases[0] = (phases[0] + step).fract();
                    let wave = TAU * phases[0];
                    let tone = wave.sin() + 0.006 * (2.0 * wave + 0.4).sin();
                    // The air goes the same way as the note, and some of it past that.
                    let near = hiss.run(air, hiss_at, 0.09).band * (0.07 + 0.25 * chiff);
                    tone + near + 0.02 * one.run(air, open, 1.0).band * (0.5 + chiff)
                }
                Self::Chanter => {
                    let mut other = (phases[0] + 0.12).fract();
                    let reed = saw(&mut phases[0], step) - saw(&mut other, step);
                    let tube = one.run(reed, open, 1.0).low;
                    let cone: f32 = rings
                        .iter_mut()
                        .zip(rings_at)
                        .zip([1.0, 1.1, 0.9, 0.55, 0.3])
                        .map(|((ring, at), level)| ring.run(tube, at, 0.45).band * 0.45 * level)
                        .sum();
                    0.35 * tube + 1.2 * cone
                }
                Self::Whisper => {
                    let throat: f32 = rings
                        .iter_mut()
                        .zip(rings_at)
                        .zip([1.0, 0.9, 0.7, 0.4, 0.3])
                        .map(|((ring, at), level)| ring.run(air, at, 0.3).band * level)
                        .sum();
                    throat + 0.05 * hiss.run(air, hiss_at, 1.0).high
                }
            };
            out.push(made * level);
        }
        if self != Self::Whisper {
            // Rosin and spit: a line like this is played close to the microphone, and that is turned down where it is loud.
            let near = if self == Self::Machine { 0.35 } else { 0.9 };
            let mut held = 0.0_f32;
            even(&mut out, 1.0);
            for sample in &mut out {
                held = sample.abs().max(held * 0.999_7);
                *sample /= near + held;
            }
        }
        close(&mut out, 0.03);
        even(&mut out, 1.0);
        out
    }
}
