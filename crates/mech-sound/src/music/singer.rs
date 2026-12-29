//! One voice that sings a line without words, from breath to breath: a throat that opens and shuts, and a mouth that
//! never stands still.

use super::parts::{HOLD, RATE, Sieve, cents, close, even, key, pitch, seeded};
use std::f32::consts::{PI, TAU};

/// What the mouth does. A capital letter in a score starts with the tongue, as an "l" or an "n" does.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Vowel {
    Ah,
    Oh,
    Eh,
    Oo,
}

impl Vowel {
    pub fn of(letter: char) -> Self {
        match letter.to_ascii_lowercase() {
            'a' => Self::Ah,
            'o' => Self::Oh,
            'e' => Self::Eh,
            'u' => Self::Oo,
            _ => panic!("nobody can sing {letter}"),
        }
    }

    /// Where a man's mouth and throat ring with it, in Hz.
    pub fn rings(self) -> [f32; 3] {
        match self {
            Self::Ah => [720.0, 1_180.0, 2_620.0],
            Self::Oh => [500.0, 880.0, 2_560.0],
            Self::Eh => [560.0, 1_680.0, 2_600.0],
            Self::Oo => [360.0, 800.0, 2_400.0],
        }
    }
}

/// One note of a line, in seconds from its start.
#[derive(Copy, Clone, Debug)]
pub struct Syllable {
    pub key: f32,
    pub at: f32,
    pub long: f32,
    pub vowel: Vowel,
    pub tongue: bool,
}

/// Who sings, and how.
#[derive(Copy, Clone, Debug)]
pub struct Singer {
    /// How large the head is: 1 for a man, more for higher rings.
    pub small: f32,
    /// 0 is soft, 1 with all there is.
    pub hard: f32,
    pub breath: f32,
    /// How far a long note sways, in hundredths of a half tone.
    pub sways: f32,
    /// 0 is a voice that sings, 1 one that has been shouting all day.
    pub rough: f32,
}

impl Singer {
    pub const MAN: Self = Self { small: 1.0, hard: 1.0, breath: 0.1, sways: 48.0, rough: 0.0 };
    pub const WOMAN: Self = Self { small: 1.17, hard: 0.8, breath: 0.14, sways: 42.0, rough: 0.0 };
}

/// Half a tone and a half under the note at first, as somebody reaches for it.
const REACH: f32 = 1.6;
/// The throat is worked out at twice the rate, or its snap would fold back down.
const FINE: f32 = RATE * 2.0;

/// A ring that lets everything below it through as it is.
#[derive(Copy, Clone, Default)]
struct Ring {
    now: [f32; 3],
    was: [f32; 2],
}

impl Ring {
    fn tune(&mut self, hz: f32, wide: f32) {
        let back = -(-TAU * wide / FINE).exp();
        let turn = 2.0 * (-PI * wide / FINE).exp() * (TAU * hz / FINE).cos();
        self.now = [1.0 - turn - back, turn, back];
    }

    fn run(&mut self, input: f32) -> f32 {
        let out = self.now[0] * input + self.now[1] * self.was[0] + self.now[2] * self.was[1];
        self.was = [out, self.was[0]];
        out
    }
}

/// The line, at a peak of 1. Notes that touch are sung on one breath.
pub fn sing(line: &[Syllable], singer: &Singer, seed: u32) -> Vec<f32> {
    const RELEASE: f32 = 0.16;
    let mut noise = seeded(seed);
    let Some(last) = line.last() else { return Vec::new() };
    let count = ((last.at + last.long + 0.5) * FINE) as usize;
    let mut out = Vec::with_capacity(count / 2);
    let touches = |index: usize| line.get(index + 1).is_some_and(|next| next.at - line[index].at - line[index].long < 0.05);
    let mut rings = [Ring::default(); 7];
    let mut mouth = [600.0, 1_100.0, 2_600.0];
    let (mut at, mut speed) = (line[0].key - REACH, 0.0_f32);
    let (mut phase, mut period, mut index) = (0.0_f32, 0_u32, 0);
    let (mut sway, mut pace) = (noise.between(0.0, 1.0), 5.5);
    let (mut wander, mut drift) = (0.0_f32, 0.0_f32);
    let (mut loud, mut step, mut open, mut shake) = (0.0_f32, 0.0_f32, 0.55, 1.0_f32);
    let (mut edge, edge_at) = (Sieve::default(), pitch(1_100.0, FINE));
    let (mut air, mut air_at) = (Sieve::default(), 0.0);
    let (mut push, mut kept, mut level) = (0.0_f32, 0.0_f32, 0.0_f32);
    let block = HOLD as f32 / FINE;
    let mut jolt = 0.0_f32;
    for sample in 0..count {
        if sample % HOLD == 0 {
            let now = sample as f32 / FINE;
            // The pitch sets off for the next note a moment before that is due.
            while index + 1 < line.len() && now >= line[index + 1].at - if touches(index) { 0.035 } else { 0.0 } {
                index += 1;
                if !touches(index - 1) {
                    (at, speed) = (line[index].key - REACH, 0.0);
                }
            }
            let note = line[index];
            let (age, left) = (now - note.at, note.at + note.long - now);
            let quick = TAU * 6.5;
            // Whoever shouts lets go of a note before it is over.
            let falls = 2.5
                * singer.rough
                * (1.0 - left / 0.09).clamp(0.0, 1.0)
                * f32::from(u8::from(!touches(index) || note.long < 0.3));
            speed += (quick * quick * (note.key - falls - at) - 1.7 * quick * speed) * block;
            at += speed * block;
            // A long note stands still first and then begins to sway, further and further.
            let long = ((note.long - 0.35) / 0.5).clamp(0.0, 1.0);
            let deep = singer.sways * long * ((age - 0.32) / 0.7).clamp(0.0, 1.0);
            pace += ((5.3 + 0.5 * ((age - 0.4) / 1.5).clamp(0.0, 1.0)) - pace) * 0.01 + noise.next() * 0.004;
            sway = (sway + pace * block).fract();
            wander += noise.next() * 0.35 - wander * 0.004;
            drift += (wander - drift) * 0.01;
            let hz = key(at) * cents(deep * (TAU * sway).sin() + drift.clamp(-14.0, 14.0));
            step = hz / FINE;

            // Nobody holds a note at one strength: it swells, and gives way right before the next.
            let starts = if index == 0 || !touches(index - 1) { 1.0 - (-3.0 * age.max(0.0) / 0.07).exp() } else { 1.0 };
            let swells = 0.8 + 0.2 * (age / 0.7).clamp(0.0, 1.0);
            let dips = if touches(index) || left > 0.0 { 1.0 } else { (left / (RELEASE * 0.4)).exp() };
            let tapped = if note.tongue { 1.0 - 0.62 * (-((age - 0.012) / 0.03).powi(2)).exp() } else { 1.0 };
            let high = ((note.key - 59.0) / 12.0).clamp(0.0, 1.0);
            let want = starts * swells * dips * tapped * (0.78 + 0.22 * high);
            level += (want - level) * 0.09;
            // The higher and the louder, the sooner the throat snaps shut and the brighter it is.
            push = singer.hard * (0.45 + 0.35 * high + 0.2 * (age / 0.9).clamp(0.0, 1.0)) * level;
            open = 0.66 - 0.2 * push;

            let mut wants = note.vowel.rings().map(|ring| ring * singer.small);
            if note.tongue && age < 0.045 {
                wants = [380.0, 1_500.0, 2_700.0];
            }
            // Whoever sings loud and high opens the mouth until it rings with the first overtone.
            wants[0] = wants[0].max((2.02 * hz * singer.hard).min(940.0)).max(1.03 * hz);
            wants[1] = wants[1].max(wants[0] + 300.0);
            for (mouth, want) in mouth.iter_mut().zip(wants) {
                *mouth += (want - *mouth) * (block / 0.032);
            }
            let head = singer.small;
            for (ring, (hz, wide)) in rings.iter_mut().zip([
                (mouth[0], 210.0),
                (mouth[1], 110.0),
                // These three stand close together, which is what carries over a band.
                (mouth[2], 200.0),
                (3_050.0 * head, 230.0),
                (3_480.0 * head, 190.0),
                (4_700.0 * head, 420.0),
                (6_100.0 * head, 700.0),
            ]) {
                ring.tune(hz, wide);
            }
            air_at = pitch(3_000.0, FINE);
        }
        phase += step * (1.0 + jolt);
        if phase >= 1.0 {
            phase -= 1.0;
            period += 1;
            jolt = (0.008 + 0.05 * singer.rough) * noise.next();
            // No two are the same, and when it is pushed every second one is less.
            shake = 1.0 + (0.03 + 0.35 * singer.rough) * noise.next()
                - if period.is_multiple_of(2) { 0.1 * push * push } else { 0.0 };
        }
        let shuts = 0.035 - 0.027 * push;
        let throat = if phase < open {
            let part = phase / open;
            (2.0 - 3.0 * part) * part
        } else {
            -(-(phase - open) / shuts).exp()
        };
        let blows = if phase < open { (PI * phase / open).sin() } else { 0.15 };
        let hiss = air.run(noise.next(), air_at, 1.2);
        loud += (level - loud) * 0.002;
        // What a throat that is pressed adds up high.
        let snap = throat + 3.0 * singer.hard * edge.run(throat, edge_at, 1.4).high;
        let mut made = (snap * shake + (hiss.band + 0.5 * hiss.high) * singer.breath * 1.3 * (0.4 + blows)) * loud;
        for ring in &mut rings {
            made = ring.run(made);
        }
        if sample % 2 == 0 {
            kept = made;
        } else {
            out.push(0.5 * (kept + made));
        }
    }
    even(&mut out, 1.0);
    // A microphone that is sung into too loud, and what lies under the voice taken away.
    let (mut low, low_at) = (Sieve::default(), pitch(110.0, RATE));
    let (mut near, near_at) = (Sieve::default(), pitch(2_600.0, RATE));
    let mut held = 0.0_f32;
    for sample in &mut out {
        let clean = low.run(*sample, low_at, 1.2).high;
        let bright = clean + 0.2 * near.run(clean, near_at, 1.6).band;
        held = bright.abs().max(held * 0.999_7);
        // Holds the loud parts down, as every record does.
        let even = bright / (0.25 + held);
        *sample = (1.6 * even).tanh();
    }
    close(&mut out, 0.05);
    even(&mut out, 1.0);
    out
}
