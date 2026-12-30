//! The instruments. Each works out one note or one hit as samples, at a peak near 1.

use super::parts::{HOLD, RATE, Sieve, cents, close, even, key, pitch, saw, seeded, sines};
use crate::dsp::{Noise, share};
use std::f32::consts::TAU;

/// Everything that is struck.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Drum {
    /// Large drums, several players at once.
    Great,
    Tall,
    /// Far under everything: the floor gives way.
    Quake,
    /// A row of snares.
    Snare,
    /// Iron on iron.
    Anvil,
    /// A plate as large as a door.
    Plate,
    Hat,
    OpenHat,
    Shaker,
    Crash,
    /// Two soft beats of a heart.
    Heart,
    /// Air drawn in for one bar.
    Swell,
    /// One foot, tight and hard.
    Kick,
    /// One snare, hit as hard as it goes.
    Crack,
    /// A dozen pairs of hands.
    Clap,
    /// As many boots on a floor of planks.
    Stomp,
    /// A fist on a heavy door.
    Knock,
    /// A machine's foot: a pitch that falls, and nothing else.
    Thump,
    /// The smallest wheel in a clock.
    Tick,
    /// A rifle, far off in the open: the blow of it, and what the hills give back.
    Shot,
    /// A small drum with a skin as hard as a table, as whole rows of them march.
    Field,
    /// One blade drawn along another.
    Blade,
    /// Water on hot iron.
    Steam,
}

/// Everything that has a pitch.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Voice {
    /// A low guitar with the hand on its strings: root, fifth and octave.
    Chug,
    /// The same, left to ring.
    Power,
    /// One string, sung on.
    Lead,
    Bass,
    /// Short bows, many of them.
    Spiccato,
    Strings,
    /// The same high up, trembling.
    Tremolo,
    Horns,
    /// Low brass blown until it tears.
    Trombones,
    /// Brass struck short.
    Stab,
    Choir,
    Low,
    Piano,
    Glass,
    Pluck,
    Organ,
    Drone,
    /// A bell in a tower.
    Bell,
    /// A string that is plucked and left alone.
    Harp,
    /// The same under the flat of a finger.
    Pizz,
    /// Many strings plucked by a quill, all of them bright.
    Quill,
    /// Reeds in a box that is pulled open and pushed shut.
    Reeds,
    /// A wide machine: saws by the dozen.
    Swarm,
    /// A low guitar without the anger: one bright string, and an amplifier that trembles.
    Twang,
    /// A comb of steel in a small box, and a pin that lifts its teeth.
    Tines,
    /// The two pipes of a bagpipe that only know one note.
    Drones,
}

/// Whoever plays or sings one long note together.
#[derive(Copy, Clone, Debug)]
struct Section {
    players: usize,
    /// How far apart they are tuned, and how far under the note they start.
    cents: f32,
    scoop: f32,
    vibrato: f32,
    attack: f32,
    /// What is left of the note after its start, and how many seconds that takes.
    settle: (f32, f32),
    release: f32,
    /// The pitch above which it is gone, at its softest and at its loudest.
    open: (f32, f32),
    drive: f32,
    /// Where a throat or a bell rings: pitch, how sharply, how much.
    rings: &'static [(f32, f32, f32)],
    /// How much of it is only what rings.
    throat: f32,
    breath: f32,
}

const HORNS: Section = Section {
    players: 4,
    cents: 7.0,
    scoop: 45.0,
    vibrato: 7.0,
    attack: 0.055,
    settle: (0.8, 0.35),
    release: 0.16,
    open: (300.0, 2_300.0),
    drive: 1.4,
    rings: &[(620.0, 0.9, 0.35), (1_350.0, 0.8, 0.3)],
    throat: 0.0,
    breath: 0.012,
};

const TROMBONES: Section = Section {
    players: 5,
    cents: 11.0,
    scoop: 60.0,
    vibrato: 3.0,
    attack: 0.07,
    settle: (0.86, 0.5),
    release: 0.2,
    open: (180.0, 2_900.0),
    drive: 3.2,
    rings: &[(480.0, 0.8, 0.4), (980.0, 0.7, 0.3), (2_100.0, 0.7, 0.16)],
    throat: 0.0,
    breath: 0.015,
};

const STAB: Section = Section { attack: 0.018, settle: (0.45, 0.12), release: 0.1, open: (260.0, 4_200.0), ..TROMBONES };

const STRINGS: Section = Section {
    players: 7,
    cents: 13.0,
    scoop: 12.0,
    vibrato: 11.0,
    attack: 0.32,
    settle: (0.95, 0.8),
    release: 0.45,
    open: (700.0, 3_100.0),
    drive: 0.0,
    rings: &[(290.0, 1.0, 0.2), (520.0, 1.0, 0.2), (1_150.0, 1.0, 0.15)],
    throat: 0.0,
    breath: 0.01,
};

const CHOIR: Section = Section {
    players: 7,
    cents: 16.0,
    scoop: 35.0,
    vibrato: 16.0,
    attack: 0.16,
    settle: (0.9, 0.6),
    release: 0.35,
    open: (900.0, 4_600.0),
    drive: 0.0,
    // An open "ah".
    rings: &[(700.0, 0.22, 1.0), (1_120.0, 0.16, 0.6), (2_550.0, 0.12, 0.34), (3_350.0, 0.12, 0.16)],
    throat: 0.86,
    breath: 0.05,
};

/// Low men, on an "oh".
const LOW: Section = Section {
    attack: 0.2,
    open: (500.0, 2_600.0),
    rings: &[(430.0, 0.25, 1.0), (780.0, 0.2, 0.6), (2_350.0, 0.12, 0.2)],
    ..CHOIR
};

impl Section {
    fn play(&self, hz: f32, seconds: f32, seed: u32) -> Vec<f32> {
        let mut noise = seeded(seed);
        let count = ((seconds + self.release * 2.2) * RATE) as usize;
        struct Player {
            phase: f32,
            tune: f32,
            sway: f32,
            pace: f32,
            late: f32,
            step: f32,
        }
        let mut players: Vec<_> = (0..self.players)
            .map(|index| Player {
                phase: noise.between(0.0, 1.0),
                tune: self.cents * (2.0 * index as f32 / (self.players - 1).max(1) as f32 - 1.0) + noise.between(-2.0, 2.0),
                sway: noise.between(0.0, 1.0),
                pace: noise.between(4.7, 5.9),
                late: noise.between(0.0, 0.014),
                step: 0.0,
            })
            .collect();
        let mut out = Vec::with_capacity(count);
        let (mut first, mut second, mut hiss) = (Sieve::default(), Sieve::default(), Sieve::default());
        let mut rings = vec![Sieve::default(); self.rings.len()];
        let at: Vec<_> = self.rings.iter().map(|(hz, ..)| pitch(*hz, RATE)).collect();
        let (mut loud, mut open) = (0.0_f32, 0.0);
        let (mut target, mut slope) = (0.0_f32, 0.0);
        let hiss_at = pitch((hz * 3.0).clamp(900.0, 5_000.0), RATE);
        let share = 1.0 / (self.players as f32).sqrt();
        for index in 0..count {
            if index % HOLD == 0 {
                let age = index as f32 / RATE;
                loud = target;
                let held = age.min(seconds);
                let rise = 1.0 - (-3.0 * held / self.attack).exp();
                let settle = self.settle.0 + (1.0 - self.settle.0) * (-held / self.settle.1).exp();
                target = rise * settle * (-(age - seconds).max(0.0) / (self.release * 0.45)).exp();
                slope = (target - loud) / HOLD as f32;
                let bright = self.open.0 + (self.open.1 - self.open.0) * target.powf(1.5);
                open = pitch(bright.max(hz * 1.1), RATE);
                let sway = self.vibrato * ((age - 0.22) / 0.5).clamp(0.0, 1.0);
                for player in &mut players {
                    let bend = sway * (TAU * (player.sway + player.pace * age)).sin();
                    let scoop = self.scoop * (-(age - player.late).max(0.0) / 0.035).exp();
                    player.step = hz * cents(player.tune + bend - scoop) / RATE;
                }
            }
            loud += slope;
            let mut sum: f32 = players.iter_mut().map(|player| saw(&mut player.phase, player.step)).sum::<f32>() * share;
            sum += hiss.run(noise.next(), hiss_at, 1.0).band * self.breath * 8.0;
            let made = second.run(first.run(sum, open, 1.3).low, open, 1.0).low;
            let mut rung = 0.0;
            for ((sieve, at), (_, ring, level)) in rings.iter_mut().zip(&at).zip(self.rings) {
                rung += sieve.run(made, *at, *ring).band * ring * level;
            }
            let made = (made * (1.0 - self.throat) + rung * (1.0 + 3.0 * self.throat)) * loud;
            out.push(if self.drive > 0.0 { (made * self.drive).tanh() } else { made });
        }
        close(&mut out, 0.02);
        out
    }
}

impl Voice {
    /// Whether two takes of it make a left and a right, or one take stands in the middle.
    pub fn is_wide(self) -> bool {
        !matches!(self, Self::Bass | Self::Piano | Self::Harp | Self::Pizz)
    }

    pub fn play(self, note: f32, seconds: f32, seed: u32) -> Vec<f32> {
        let hz = key(note);
        let mut out = match self {
            Self::Chug => guitar(&[hz, hz * 1.4983, hz * 2.0], seconds, seed, 1.0, 16.0),
            Self::Power => guitar(&[hz, hz * 1.4983, hz * 2.0], seconds, seed, 0.0, 14.0),
            Self::Lead => guitar(&[hz], seconds, seed, 0.0, 26.0),
            Self::Bass => bass(hz, seconds, seed),
            Self::Spiccato => bow(hz, seconds, seed),
            Self::Strings => STRINGS.play(hz, seconds, seed),
            Self::Tremolo => {
                let mut out = Section { attack: 0.08, open: (900.0, 5_200.0), ..STRINGS }.play(hz, seconds, seed);
                let start = seed as f32 * 0.31;
                for (index, sample) in out.iter_mut().enumerate() {
                    *sample *= 0.62 + 0.38 * (TAU * (start + 13.5 * index as f32 / RATE)).sin();
                }
                out
            }
            Self::Horns => HORNS.play(hz, seconds, seed),
            Self::Trombones => TROMBONES.play(hz, seconds, seed),
            Self::Stab => STAB.play(hz, seconds, seed),
            Self::Choir => CHOIR.play(hz, seconds, seed),
            Self::Low => LOW.play(hz, seconds, seed),
            Self::Piano => piano(hz, seconds, seed),
            Self::Glass => glass(hz, seed),
            Self::Pluck => pluck(hz, seconds, seed),
            Self::Organ => organ(hz, seconds, seed),
            Self::Drone => drone(hz, seconds, seed),
            Self::Bell => bell(hz, seed),
            Self::Harp => string(hz, seconds + 1.4, seed, (3_600.0, 2.2, 0.3, 0.22)),
            Self::Pizz => string(hz, 0.5, seed, (1_900.0, 0.22, 0.5, 0.3)),
            Self::Quill => {
                let mut out = string(hz, seconds + 0.12, seed, (16_000.0, 1.2, 0.07, 0.05));
                for (sample, over) in out.iter_mut().zip(string(hz * 2.0, seconds + 0.12, seed + 3, (16_000.0, 0.8, 0.1, 0.05))) {
                    *sample += 0.6 * over;
                }
                out
            }
            Self::Reeds => reeds(hz, seconds, seed),
            Self::Swarm => swarm(hz, seconds, seed),
            Self::Twang => twang(hz, seconds, seed),
            Self::Tines => tines(hz, seed),
            Self::Drones => drones(hz, seconds, seed),
        };
        even(&mut out, 1.0);
        out
    }
}

/// Strings that are plucked, all through one amplifier that is turned up too far. `mute` is how much of the
/// hand lies on them.
fn guitar(strings: &[f32], seconds: f32, seed: u32, mute: f32, gain: f32) -> Vec<f32> {
    // At twice the rate, or what the amplifier adds would fold back down.
    const FINE: f32 = RATE * 2.0;
    let mut noise = seeded(seed);
    let release = 0.05;
    let count = ((seconds + release) * FINE) as usize;
    let mut sum = vec![0.0_f32; count];
    for (index, hz) in strings.iter().enumerate() {
        let hz = hz * cents(noise.between(-3.0, 3.0));
        let around = FINE / hz;
        // Bright strings under a pick, dull ones under a hand.
        let damp = 0.3 + 0.28 * mute;
        let length = (around - damp) as usize;
        let mut line = vec![0.0_f32; length + 2];
        let mut soft = 0.0;
        let hard = share(7_500.0 - 3_500.0 * mute, FINE);
        for sample in &mut line {
            soft += hard * (noise.next() - soft);
            *sample = soft;
        }
        // Where along the string the pick is.
        let comb = (length as f32 * 0.13) as usize;
        for at in (comb..line.len()).rev() {
            line[at] -= 0.85 * line[at - comb];
        }
        let mean = line.iter().sum::<f32>() / line.len() as f32;
        line.iter_mut().for_each(|sample| *sample -= mean);
        // What is left after each time round.
        let fades = if mute > 0.0 { 0.2 } else { 3.2 };
        let keep = (-1.0 / (hz * fades)).exp();
        let (mut at, mut last) = (0, 0.0);
        let late = (index as f32 * 0.0022 * FINE) as usize;
        let level = [1.0, 0.8, 0.6][index.min(2)];
        let sways = strings.len() == 1;
        let mut wander = 0.0_f32;
        for (index, out) in sum.iter_mut().skip(late).enumerate() {
            if sways && index % 64 == 0 {
                let age = index as f32 / FINE;
                wander = 0.0035 * around * ((age - 0.18) / 0.4).clamp(0.0, 1.0) * (0.5 + 0.5 * (TAU * 5.4 * age).sin());
            }
            let back = around - damp - wander;
            let whole = back as usize;
            let share = back - whole as f32;
            let size = line.len();
            let read = |back: usize| line[(at + size - back) % size];
            let now = read(whole) * (1.0 - share) + read(whole + 1) * share;
            let damped = (now * (1.0 - damp) + last * damp) * keep;
            last = now;
            line[at] = damped;
            at = (at + 1) % size;
            *out += damped * level;
        }
    }
    // The amplifier: what is too low for it is taken out first, then two stages that give way, then a box
    // with a speaker in it that has nothing on top.
    let [mut tight, mut body, mut box_one, mut box_two, mut bite, mut chest] = [Sieve::default(); 6];
    let (tight_at, body_at) = (pitch(130.0, FINE), pitch(75.0, FINE));
    let (one, two, bite_at) = (pitch(4_300.0, FINE), pitch(5_200.0, FINE), pitch(2_300.0, FINE));
    let chest_at = pitch(230.0, FINE);
    let most = sum.iter().fold(1e-6_f32, |most, sample| most.max(sample.abs()));
    let mut out = Vec::with_capacity(count / 2);
    let mut kept = 0.0;
    for (index, sample) in sum.iter().enumerate() {
        let age = index as f32 / FINE;
        let clean = sample / most;
        let pre = tight.run(clean, tight_at, 1.2);
        let first = ((pre.high + 0.35 * clean) * gain).tanh();
        let second = (first * 2.2 + 0.22).tanh() - 0.22_f32.tanh();
        let shaped = body.run(second, body_at, 0.8).high;
        let bitten = shaped + 0.6 * bite.run(shaped, bite_at, 0.9).band + 1.1 * chest.run(shaped, chest_at, 0.8).band;
        let boxed = box_two.run(box_one.run(bitten, one, 0.9).low, two, 1.1).low;
        // The amplifier evens the string out, so a hand on it has to be played here too.
        let hand = if mute > 0.0 { (-age / 0.16).exp() } else { (-age / 2.4).exp() };
        let loud = hand * (1.0 - ((age - seconds) / release).clamp(0.0, 1.0)) * (age / 0.0015).min(1.0);
        if index % 2 == 0 {
            kept = boxed * loud;
        } else {
            out.push(0.5 * (kept + boxed * loud));
        }
    }
    out
}

fn bass(hz: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let mut noise = seeded(seed);
    let mut phases = [noise.between(0.0, 1.0), noise.between(0.0, 1.0)];
    let mut under = 0.0_f32;
    let (mut low, mut cut) = (Sieve::default(), Sieve::default());
    let mut open = 0.0;
    let cut_at = pitch(60.0, RATE);
    let count = ((seconds + 0.08) * RATE) as usize;
    let mut out: Vec<_> = (0..count)
        .map(|index| {
            let age = index as f32 / RATE;
            if index % HOLD == 0 {
                open = pitch(240.0 + 1_900.0 * (-age / 0.07).exp() + hz * 3.0, RATE);
            }
            let saws = saw(&mut phases[0], hz * 0.998 / RATE) + saw(&mut phases[1], hz * 1.002 / RATE);
            under = (under + hz / RATE).fract();
            let made = low.run(saws * 0.6, open, 0.7).low;
            let grit = cut.run((made * 2.8).tanh(), cut_at, 1.2).high;
            let loud =
                (age / 0.004).min(1.0) * (0.55 + 0.45 * (-age / 0.12).exp()) * (1.0 - ((age - seconds) / 0.08).clamp(0.0, 1.0));
            (0.8 * grit + 0.42 * (TAU * under).sin()) * loud
        })
        .collect();
    close(&mut out, 0.01);
    out
}

/// A bow that bounces off the string.
fn bow(hz: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let mut noise = seeded(seed);
    const PLAYERS: usize = 6;
    let mut players: [_; PLAYERS] = std::array::from_fn(|index| {
        let tune = 9.0 * (index as f32 / 2.5 - 1.0) + noise.between(-3.0, 3.0);
        (noise.between(0.0, 1.0), hz * cents(tune) / RATE, noise.between(0.0, 0.009))
    });
    let mut open = 0.0;
    let [mut low, mut cut, mut hair] = [Sieve::default(); 3];
    let mut wood = [Sieve::default(); 3];
    let wood_at = [270.0, 480.0, 1_250.0].map(|hz| pitch(hz, RATE));
    let rings = 0.1 + 0.35 * seconds;
    let count = ((seconds + 0.25) * RATE) as usize;
    let (cut_at, hair_at) = (pitch(hz * 0.8, RATE), pitch(2_800.0, RATE));
    let mut out: Vec<_> = (0..count)
        .map(|index| {
            let age = index as f32 / RATE;
            if index % HOLD == 0 {
                open = pitch(650.0 + hz + 4_200.0 * (-age / 0.055).exp(), RATE);
            }
            let mut sum = 0.0;
            for (phase, step, late) in &mut players {
                let own = age - *late;
                let made = saw(phase, *step);
                if own > 0.0 {
                    sum += made * (own / 0.007).min(1.0) * (-own / rings).exp();
                }
            }
            sum += hair.run(noise.next(), hair_at, 0.8).band * 1.6 * (-age / 0.018).exp();
            let made = cut.run(low.run(sum * 0.4, open, 1.0).low, cut_at, 1.3).high;
            let ring: f32 = wood.iter_mut().zip(wood_at).map(|(wood, at)| wood.run(made, at, 0.35).band * 0.35).sum();
            made + 0.8 * ring
        })
        .collect();
    close(&mut out, 0.05);
    out
}

fn piano(hz: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let mut noise = seeded(seed);
    let count = ((seconds + 1.2) * RATE) as usize;
    let mut out = vec![0.0; count];
    let long = 5.5 * (110.0 / hz).sqrt().min(1.4);
    for partial in 1..=10 {
        let number = partial as f32;
        let bent = hz * number * (1.0 + 0.000_35 * number * number).sqrt();
        if bent > 9_000.0 {
            break;
        }
        let level = (-0.42 * number).exp() * if partial % 7 == 0 { 0.2 } else { 1.0 };
        let fades = long / (1.0 + 0.55 * number);
        // Three strings to a key, never quite in tune, which is what makes it sing.
        for off in [-0.5, 0.0, 0.6] {
            let (step, mut phase) = (bent * cents(off) / RATE, noise.between(0.0, 1.0));
            for (index, sample) in out.iter_mut().enumerate() {
                phase = (phase + step).fract();
                *sample += level * (TAU * phase).sin() * (-(index as f32) / (RATE * fades)).exp();
            }
        }
    }
    let mut felt = Sieve::default();
    let felt_at = pitch(420.0, RATE);
    for (index, sample) in out.iter_mut().enumerate() {
        let age = index as f32 / RATE;
        *sample += 1.4 * felt.run(noise.next(), felt_at, 1.0).low * (-age / 0.02).exp();
        *sample *= (age / 0.003).min(1.0) * (-(age - seconds).max(0.0) / 0.3).exp();
    }
    close(&mut out, 0.1);
    out
}

/// The overtones of a great bell, the one under the note among them, and none of them in tune.
fn bell(hz: f32, seed: u32) -> Vec<f32> {
    let glide = seed as f32 * 0.017;
    let partials = [
        (0.5, 0.7, 4.2),
        (1.0, 1.0, 2.6),
        (1.002, 0.5, 2.9),
        (1.19, 0.75, 2.0),
        (1.5, 0.4, 1.4),
        (2.0, 0.8, 1.5),
        (2.52, 0.3, 0.8),
        (3.01, 0.35, 0.7),
        (4.17, 0.3, 0.4),
        (5.43, 0.2, 0.22),
        (6.8, 0.12, 0.12),
    ];
    let mut noise = seeded(seed);
    let mut out: Vec<_> = (0..(5.0 * RATE) as usize)
        .map(|index| {
            let age = index as f32 / RATE;
            (sines(age, &partials, hz, glide) + 0.8 * noise.next() * (-age / 0.006).exp()) * (age / 0.0015).min(1.0)
        })
        .collect();
    close(&mut out, 0.5);
    out
}

/// One string that is plucked: how bright that is, how many seconds it rings, where along it that happens, and how soon
/// it goes dull.
fn string(hz: f32, seconds: f32, seed: u32, (bright, rings, at, damp): (f32, f32, f32, f32)) -> Vec<f32> {
    let mut noise = seeded(seed);
    let around = RATE / hz;
    let whole = (around - damp) as usize;
    let part = around - damp - whole as f32;
    let mut line = vec![0.0_f32; whole + 2];
    let (mut soft, hard) = (0.0, share(bright, RATE));
    for sample in line.iter_mut().take(whole) {
        soft += hard * (noise.next() - soft);
        *sample = soft;
    }
    let comb = ((whole as f32 * at) as usize).max(1);
    for index in (comb..whole).rev() {
        line[index] -= 0.9 * line[index - comb];
    }
    let mean = line.iter().sum::<f32>() / whole as f32;
    line.iter_mut().take(whole).for_each(|sample| *sample -= mean);
    let keep = (-1.0 / (hz * rings)).exp();
    let size = line.len();
    let (mut now, mut last) = (whole % size, 0.0);
    let [mut one, mut two] = [Sieve::default(); 2];
    let (one_at, two_at) = (pitch(210.0, RATE), pitch(420.0, RATE));
    let mut out: Vec<_> = (0..(seconds * RATE) as usize)
        .map(|_| {
            let read = |back: usize| line[(now + size - back) % size];
            let sample = read(whole) * (1.0 - part) + read(whole + 1) * part;
            let next = (sample * (1.0 - damp) + last * damp) * keep;
            last = sample;
            line[now] = next;
            now = (now + 1) % size;
            next + 0.35 * one.run(next, one_at, 0.5).band + 0.25 * two.run(next, two_at, 0.5).band
        })
        .collect();
    close(&mut out, 0.09_f32.min(seconds * 0.4));
    out
}

/// Three reeds to a note, one of them out of tune on purpose.
fn reeds(hz: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let mut noise = seeded(seed);
    let mut phases = [noise.between(0.0, 1.0), noise.between(0.0, 1.0), noise.between(0.0, 1.0)];
    let steps = [hz / RATE, hz * cents(14.0) / RATE, hz * 0.5 * cents(-3.0) / RATE];
    let [mut low, mut nose, mut box_one] = [Sieve::default(); 3];
    let (low_at, nose_at, box_at) = (pitch(5_200.0, RATE), pitch(1_700.0, RATE), pitch(850.0, RATE));
    let mut out: Vec<_> = (0..((seconds + 0.06) * RATE) as usize)
        .map(|index| {
            let age = index as f32 / RATE;
            let mut sum = 0.0;
            for ((phase, step), level) in phases.iter_mut().zip(steps).zip([1.0, 0.8, 0.4]) {
                // The difference of two saws: a reed that is open for a fifth of the time.
                let mut other = (*phase + 0.21).fract();
                sum += level * (saw(phase, step) - saw(&mut other, step));
            }
            let made = low.run(sum * 0.4, low_at, 1.2).low;
            let made = 0.6 * made + 0.6 * nose.run(made, nose_at, 0.7).band + 0.4 * box_one.run(made, box_at, 0.8).band;
            made * (age / 0.018).min(1.0)
                * (0.85 + 0.15 * (age / 0.3).min(1.0))
                * (1.0 - ((age - seconds) / 0.06).clamp(0.0, 1.0))
        })
        .collect();
    close(&mut out, 0.01);
    out
}

fn swarm(hz: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let mut noise = seeded(seed);
    let mut saws: [_; 7] = std::array::from_fn(|index| {
        (noise.between(0.0, 1.0), hz * cents(17.0 * (index as f32 / 3.0 - 1.0) + noise.between(-1.5, 1.5)) / RATE)
    });
    let (mut one, mut cut, mut open) = (Sieve::default(), Sieve::default(), 0.0);
    let cut_at = pitch(hz * 0.8, RATE);
    let mut out: Vec<_> = (0..((seconds + 0.16) * RATE) as usize)
        .map(|index| {
            let age = index as f32 / RATE;
            if index % HOLD == 0 {
                open = pitch(2_400.0 + 6_000.0 * (-age / 0.25).exp(), RATE);
            }
            let sum: f32 = saws.iter_mut().map(|(phase, step)| saw(phase, *step)).sum();
            let made = cut.run(one.run(sum * 0.25, open, 1.0).low, cut_at, 1.3).high;
            made * (age / 0.006).min(1.0) * (0.75 + 0.25 * (-age / 0.2).exp()) * (1.0 - ((age - seconds) / 0.16).clamp(0.0, 1.0))
        })
        .collect();
    close(&mut out, 0.02);
    out
}

fn twang(hz: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let mut out = string(hz, seconds + 1.1, seed, (9_000.0, 1.9, 0.09, 0.12));
    even(&mut out, 1.0);
    let [mut bite, mut cut] = [Sieve::default(); 2];
    let (bite_at, cut_at) = (pitch(1_900.0, RATE), pitch(5_200.0, RATE));
    let start = seed as f32 * 0.37;
    // A spring in a box, which gives everything back a few times and always a little late.
    let mut springs = [(vec![0.0_f32; (0.033 * RATE) as usize], 0), (vec![0.0_f32; (0.041 * RATE) as usize], 0)];
    for (index, sample) in out.iter_mut().enumerate() {
        let age = index as f32 / RATE;
        let warm = (1.8 * *sample).tanh();
        let made = cut.run(warm + 0.7 * bite.run(warm, bite_at, 0.8).band, cut_at, 1.1).low;
        let mut back = 0.0;
        for (line, at) in &mut springs {
            let late = line[*at];
            line[*at] = made - 0.62 * late;
            *at = (*at + 1) % line.len();
            back += late;
        }
        let trembles = 1.0 - 0.34 * (0.5 + 0.5 * (TAU * (start + 6.1 * age)).sin()) * (age / 0.2).min(1.0);
        *sample = (made + 0.16 * back) * trembles * (-(age - seconds).max(0.0) / 0.45).exp();
    }
    close(&mut out, 0.1);
    out
}

fn tines(hz: f32, seed: u32) -> Vec<f32> {
    let mut noise = seeded(seed);
    let glide = seed as f32 * 0.011;
    let partials = [(1.0, 1.0, 0.95), (2.0, 0.12, 0.5), (3.01, 0.05, 0.3), (6.27, 0.24, 0.12), (17.5, 0.05, 0.02)];
    let partials: Vec<_> = partials.into_iter().filter(|(ratio, ..)| hz * ratio < 0.4 * RATE).collect();
    let (mut wood, wood_at) = (Sieve::default(), pitch(1_400.0, RATE));
    let mut out: Vec<_> = (0..(2.4 * RATE) as usize)
        .map(|index| {
            let age = index as f32 / RATE;
            // The pin lets go, and the box knocks a little.
            let knock = 0.5 * wood.run(noise.next(), wood_at, 0.5).band * (-age / 0.008).exp();
            (sines(age, &partials, hz, glide) + knock) * (age / 0.0012).min(1.0)
        })
        .collect();
    close(&mut out, 0.2);
    out
}

fn drones(hz: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let mut noise = seeded(seed);
    let mut pipes = [(1.0, 1.0, -2.0), (2.0, 0.55, 1.5), (2.0, 0.45, -1.0)]
        .map(|(ratio, level, tune)| (noise.between(0.0, 1.0), hz * ratio * cents(tune) / RATE, level));
    let [mut low, mut nose, mut wood] = [Sieve::default(); 3];
    let (low_at, nose_at, wood_at) = (pitch(3_000.0, RATE), pitch(1_150.0, RATE), pitch(480.0, RATE));
    let mut out: Vec<_> = (0..((seconds + 0.12) * RATE) as usize)
        .map(|index| {
            let age = index as f32 / RATE;
            // An arm that presses, and is only human.
            let presses = 1.0 + 0.05 * (TAU * 0.7 * age).sin();
            let mut sum = 0.0;
            for (phase, step, level) in &mut pipes {
                let mut other = (*phase + 0.3).fract();
                sum += *level * (saw(phase, *step) - saw(&mut other, *step));
            }
            let made = low.run(0.5 * sum, low_at, 1.1).low;
            let made = 0.5 * made + 0.5 * nose.run(made, nose_at, 0.6).band + 0.5 * wood.run(made, wood_at, 0.6).band;
            made * presses * (age / 0.1).min(1.0) * (1.0 - ((age - seconds) / 0.12).clamp(0.0, 1.0))
        })
        .collect();
    close(&mut out, 0.02);
    out
}

/// Something small and clear, far up.
fn glass(hz: f32, seed: u32) -> Vec<f32> {
    let glide = seed as f32 * 0.013;
    let partials = [(1.0, 1.0, 1.5), (2.003, 0.3, 0.9), (2.76, 0.35, 0.6), (5.4, 0.2, 0.25), (8.93, 0.1, 0.1)];
    let mut out: Vec<_> = (0..(3.4 * RATE) as usize)
        .map(|index| {
            let age = index as f32 / RATE;
            sines(age, &partials, hz, glide) * (age / 0.002).min(1.0)
        })
        .collect();
    close(&mut out, 0.2);
    out
}

fn pluck(hz: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let mut noise = seeded(seed);
    let mut phases = [noise.between(0.0, 1.0), noise.between(0.0, 1.0), noise.between(0.0, 1.0)];
    let (mut one, mut two) = (Sieve::default(), Sieve::default());
    let mut open = 0.0;
    let mut out: Vec<_> = (0..((seconds + 0.22) * RATE) as usize)
        .map(|index| {
            let age = index as f32 / RATE;
            if index % HOLD == 0 {
                open = pitch(280.0 + hz + 5_200.0 * (-age / 0.05).exp(), RATE);
            }
            let tunes = [0.996, 1.0, 1.0045];
            let sum: f32 = phases.iter_mut().zip(tunes).map(|(phase, tune)| saw(phase, hz * tune / RATE)).sum();
            let made = two.run(one.run(sum * 0.4, open, 0.55).low, open, 1.2).low;
            made * (age / 0.002).min(1.0) * (-age / (0.09 + 0.3 * seconds)).exp()
        })
        .collect();
    close(&mut out, 0.04);
    out
}

/// Pipes in a great room: no swell and no mercy.
fn organ(hz: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let mut noise = seeded(seed);
    let stops = [(0.5, 0.7), (1.0, 1.0), (2.0, 0.75), (3.0, 0.35), (4.0, 0.42), (6.0, 0.2), (8.0, 0.22), (12.0, 0.08)];
    let count = ((seconds + 0.3) * RATE) as usize;
    let mut out = vec![0.0; count];
    for (ratio, level) in stops {
        for tune in [-2.5, 2.5] {
            let step = hz * ratio * cents(tune + noise.between(-1.0, 1.0)) / RATE;
            if step > 0.2 {
                continue;
            }
            let mut phase = noise.between(0.0, 1.0);
            let speaks = 0.03 + 0.02 / ratio;
            for (index, sample) in out.iter_mut().enumerate() {
                phase = (phase + step).fract();
                let wave = (TAU * phase).sin();
                *sample += level * (wave + 0.18 * wave * wave * wave) * (1.0 - (-(index as f32) / (RATE * speaks)).exp());
            }
        }
    }
    let mut wind = Sieve::default();
    let wind_at = pitch(1_800.0, RATE);
    for (index, sample) in out.iter_mut().enumerate() {
        let age = index as f32 / RATE;
        *sample += 0.12 * wind.run(noise.next(), wind_at, 0.8).band * (1.0 + 3.0 * (-age / 0.04).exp());
        *sample *= (-(age - seconds).max(0.0) / 0.07).exp();
    }
    close(&mut out, 0.03);
    out
}

/// A low note that never stands still.
fn drone(hz: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let mut noise = seeded(seed);
    let tunes = [(1.0, -6.0), (1.0, 5.0), (0.5, 0.0), (1.5, 3.0), (2.0, -4.0)];
    let mut saws = tunes.map(|(ratio, tune)| (noise.between(0.0, 1.0), hz * ratio * cents(tune) / RATE));
    let start = noise.between(0.0, 1.0);
    let [mut one, mut two, mut air] = [Sieve::default(); 3];
    let mut open = 0.0;
    let count = ((seconds + 1.4) * RATE) as usize;
    let air_at = pitch(520.0, RATE);
    let mut out: Vec<_> = (0..count)
        .map(|index| {
            let age = index as f32 / RATE;
            if index % HOLD == 0 {
                open = pitch(hz * (3.6 + 2.2 * (TAU * (start + age * 0.11)).sin()), RATE);
            }
            let sum: f32 = saws.iter_mut().map(|(phase, step)| saw(phase, *step)).sum();
            let made = two.run(one.run(sum * 0.3, open, 0.8).low, open, 1.2).low;
            let made = made + 0.1 * air.run(noise.next(), air_at, 0.6).band;
            made * (age / 1.1).min(1.0) * (1.0 - ((age - seconds) / 1.4).clamp(0.0, 1.0))
        })
        .collect();
    close(&mut out, 0.05);
    out
}

impl Drum {
    pub fn seconds(self) -> f32 {
        match self {
            Self::Great => 1.5,
            Self::Tall => 0.8,
            Self::Quake => 3.0,
            Self::Snare => 0.6,
            Self::Anvil => 1.1,
            Self::Plate => 2.6,
            Self::Hat => 0.12,
            Self::OpenHat => 0.45,
            Self::Shaker => 0.09,
            Self::Crash => 3.0,
            Self::Heart => 0.8,
            Self::Swell => 1.7,
            Self::Kick => 0.35,
            Self::Crack => 0.45,
            Self::Clap => 0.3,
            Self::Stomp => 0.6,
            Self::Knock => 0.5,
            Self::Thump => 0.4,
            Self::Tick => 0.06,
            Self::Shot => 3.4,
            Self::Field => 0.22,
            Self::Blade => 1.3,
            Self::Steam => 2.2,
        }
    }

    pub fn play(self, seed: u32) -> Vec<f32> {
        let mut noise = seeded(seed + 1_000 * self as u32);
        let tune = noise.between(0.985, 1.015);
        let count = (self.seconds() * RATE) as usize;
        let mut out = vec![0.0; count];
        match self {
            Self::Great => {
                for (late, tune, level) in [(0.0, 1.0, 1.0), (0.007, 1.09, 0.7), (0.013, 0.93, 0.7)] {
                    skin(&mut out, &mut noise, (66.0 * tune, 0.42), late, level);
                }
                drive(&mut out, 2.4);
            }
            Self::Tall => {
                for (late, own, level) in [(0.0, 1.0, 1.0), (0.005, 1.13, 0.6), (0.011, 0.92, 0.6)] {
                    skin(&mut out, &mut noise, (118.0 * tune * own, 0.2), late, level);
                }
                drive(&mut out, 1.7);
            }
            Self::Quake => {
                let mut phase = 0.0_f32;
                let mut low = Sieve::default();
                let low_at = pitch(230.0, RATE);
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    phase = (phase + (31.0 + 95.0 * (-age / 0.07).exp()) / RATE).fract();
                    let rubble = low.run(noise.next(), low_at, 1.0).low * 3.2 * (-age / 0.45).exp();
                    *sample = 1.5 * (TAU * phase).sin() * (-age / 0.8).exp() + rubble * (age / 0.004).min(1.0);
                }
                drive(&mut out, 2.0);
            }
            Self::Snare => {
                let [mut wires, mut top] = [Sieve::default(); 2];
                let (wires_at, top_at) = (pitch(2_100.0, RATE), pitch(5_200.0, RATE));
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    let hits = [0.0, 0.006, 0.014].map(|late| if age < late { 0.0 } else { (-(age - late) / 0.1).exp() });
                    let loud = hits[0] + 0.7 * hits[1] + 0.6 * hits[2];
                    let hiss = noise.next();
                    let rattle = 1.3 * wires.run(hiss, wires_at, 1.0).band + 0.8 * top.run(hiss, top_at, 1.0).band;
                    let shell = [(1.0, 1.0, 0.09), (1.73, 0.5, 0.06), (2.4, 0.3, 0.04)];
                    *sample = rattle * loud + 1.3 * sines(age, &shell, 178.0 * tune, 0.0);
                }
                drive(&mut out, 1.8);
            }
            Self::Anvil => {
                let rings = [
                    (1.0, 0.8, 0.30),
                    (1.37, 0.7, 0.34),
                    (1.81, 0.8, 0.26),
                    (2.43, 0.6, 0.22),
                    (3.19, 0.6, 0.17),
                    (4.07, 0.5, 0.13),
                    (5.63, 0.4, 0.09),
                    (7.41, 0.3, 0.06),
                ];
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    let struck = sines(age, &rings, 392.0 * tune, 0.21 * tune) * (age / 0.0008).min(1.0);
                    *sample = 0.5 * struck + 0.9 * noise.next() * (-age / 0.004).exp();
                }
                drive(&mut out, 1.6);
            }
            Self::Plate => {
                let rings = [
                    (1.0, 1.0, 1.0),
                    (1.29, 0.7, 0.8),
                    (1.74, 0.8, 0.9),
                    (2.31, 0.7, 0.6),
                    (2.92, 0.6, 0.55),
                    (3.77, 0.6, 0.4),
                    (5.21, 0.5, 0.3),
                    (6.9, 0.4, 0.2),
                    (9.3, 0.3, 0.12),
                ];
                let mut rush = Sieve::default();
                let rush_at = pitch(1_500.0, RATE);
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    let clang = sines(age, &rings, 121.0 * tune, 0.17) * (age / 0.001).min(1.0);
                    *sample = 0.5 * clang + 1.6 * rush.run(noise.next(), rush_at, 0.9).band * (-age / 0.09).exp();
                }
                drive(&mut out, 2.2);
            }
            Self::Hat | Self::OpenHat | Self::Shaker => {
                let decay = match self {
                    Self::Hat => 0.022,
                    Self::OpenHat => 0.13,
                    _ => 0.02,
                };
                let attack = if self == Self::Shaker { 0.012 } else { 0.0008 };
                let mut high = Sieve::default();
                let high_at = pitch(if self == Self::Shaker { 5_600.0 } else { 7_000.0 }, RATE);
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    let made = 0.6 * brass_plate(age, tune) * f32::from(u8::from(self != Self::Shaker)) + noise.next();
                    *sample = high.run(made, high_at, 1.1).high * (age / attack).min(1.0) * (-age / decay).exp();
                }
            }
            Self::Crash => {
                let mut high = Sieve::default();
                let high_at = pitch(2_600.0, RATE);
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    let made = high.run(0.7 * brass_plate(age, tune * 0.9) + noise.next(), high_at, 1.2);
                    *sample = (made.high + 0.4 * made.band) * (0.7 * (-age / 0.75).exp() + 0.5 * (-age / 0.12).exp());
                }
            }
            Self::Heart => {
                for (late, level) in [(0.0, 1.0), (0.21, 0.7)] {
                    let mut phase = 0.0_f32;
                    for (index, sample) in out.iter_mut().skip((late * RATE) as usize).enumerate() {
                        let age = index as f32 / RATE;
                        phase = (phase + (39.0 + 45.0 * (-age / 0.03).exp()) / RATE).fract();
                        *sample += level * (TAU * phase).sin() * (age / 0.006).min(1.0) * (-age / 0.11).exp();
                    }
                }
            }
            Self::Kick => {
                let mut phase = 0.0_f32;
                let mut click = Sieve::default();
                let click_at = pitch(3_400.0, RATE);
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    phase = (phase + (52.0 + 150.0 * (-age / 0.012).exp()) * tune / RATE).fract();
                    let snap = click.run(noise.next(), click_at, 0.9).band * (-age / 0.006).exp();
                    *sample = 1.3 * (TAU * phase).sin() * (-age / 0.085).exp() + 1.9 * snap;
                }
                drive(&mut out, 2.2);
            }
            Self::Crack => {
                let [mut wires, mut top] = [Sieve::default(); 2];
                let (wires_at, top_at) = (pitch(1_800.0, RATE), pitch(4_800.0, RATE));
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    let hiss = noise.next();
                    let rattle = 1.1 * wires.run(hiss, wires_at, 1.0).band + 0.8 * top.run(hiss, top_at, 1.0).band;
                    let loud = 1.2 * (-age / 0.012).exp() + 0.8 * (-age / 0.11).exp();
                    let bend = 1.0 + 0.35 * (-age / 0.01).exp();
                    let shell = [(1.0, 1.3, 0.1), (1.58, 0.8, 0.06), (2.24, 0.4, 0.04)];
                    *sample = rattle * loud + sines(age * bend, &shell, 196.0 * tune, 0.0);
                }
                drive(&mut out, 2.4);
            }
            Self::Clap => {
                for hands in 0..9 {
                    let late = if hands == 0 { 0.0 } else { noise.between(0.0, 0.034) };
                    let (level, at) = (noise.between(0.5, 1.0), pitch(noise.between(950.0, 2_300.0), RATE));
                    let (mut palm, mut low) = (Sieve::default(), Sieve::default());
                    let low_at = pitch(700.0, RATE);
                    for (index, sample) in out.iter_mut().skip((late * RATE) as usize).enumerate() {
                        let age = index as f32 / RATE;
                        let hiss = noise.next() * ((-age / 0.0035).exp() + 0.12 * (-age / 0.03).exp());
                        let made = palm.run(hiss, at, 0.55);
                        *sample += level * low.run(made.band + 0.25 * made.high, low_at, 1.2).high;
                    }
                }
                drive(&mut out, 1.1);
            }
            Self::Stomp => {
                for (part, level) in [1.0, 0.8, 0.8, 0.6].into_iter().enumerate() {
                    let late = if part == 0 { 0.0 } else { noise.between(0.002, 0.024) };
                    let deep = noise.between(58.0, 84.0);
                    skin(&mut out, &mut noise, (deep, 0.11), late, level);
                }
                let mut planks = Sieve::default();
                let planks_at = pitch(340.0 * tune, RATE);
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    *sample += 2.4 * planks.run(noise.next(), planks_at, 0.6).band * (-age / 0.035).exp();
                }
                drive(&mut out, 1.9);
            }
            Self::Knock => {
                let wood = [(1.0, 1.0, 0.03), (1.73, 0.8, 0.022), (2.61, 0.6, 0.016), (4.2, 0.4, 0.01), (6.7, 0.25, 0.006)];
                let (mut planks, planks_at) = (Sieve::default(), pitch(620.0 * tune, RATE));
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    let struck = sines(age, &wood, 142.0 * tune, 0.0) * (age / 0.0006).min(1.0);
                    // The room behind it.
                    let hollow = 0.45 * (TAU * 83.0 * tune * age).sin() * (-age / 0.05).exp() * (age / 0.006).min(1.0);
                    let thud = 2.2 * planks.run(noise.next(), planks_at, 0.7).band * (-age / 0.012).exp();
                    *sample = struck + hollow + thud;
                }
                drive(&mut out, 1.7);
            }
            Self::Thump => {
                let mut phase = 0.0_f32;
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    phase = (phase + (47.0 + 210.0 * (-age / 0.018).exp() + 60.0 * (-age / 0.06).exp()) / RATE).fract();
                    *sample = (TAU * phase).sin() * (-age / 0.14).exp() + 0.4 * noise.next() * (-age / 0.0015).exp();
                }
                drive(&mut out, 2.0);
            }
            Self::Tick => {
                let steel = [(1.0, 1.0, 0.007), (1.71, 0.7, 0.005), (2.6, 0.4, 0.003)];
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    *sample = sines(age, &steel, 2_950.0 * tune, 0.3) + 0.5 * noise.next() * (-age / 0.0012).exp();
                }
            }
            Self::Shot => {
                let mut open = Sieve::default();
                let mut at = 0.0;
                let hills = [
                    (0.0, 1.0, 9_000.0),
                    (0.19, 0.2, 2_300.0),
                    (0.43, 0.24, 1_700.0),
                    (0.78, 0.14, 1_200.0),
                    (1.31, 0.08, 800.0),
                ];
                let mut phase = 0.0_f32;
                for (late, level, bright) in hills {
                    let first = late == 0.0;
                    for (index, sample) in out.iter_mut().skip((late * RATE) as usize).enumerate() {
                        let age = index as f32 / RATE;
                        if index % HOLD == 0 {
                            at = pitch(300.0 + bright * (-age / if first { 0.05 } else { 0.16 }).exp(), RATE);
                        }
                        let long =
                            if first { 0.9 * (-age / 0.022).exp() + 0.35 * (-age / 0.26).exp() } else { (-age / 0.3).exp() };
                        let soft = if first { (age / 0.0004).min(1.0) } else { (age / 0.05).min(1.0) };
                        let mut made = 1.5 * open.run(noise.next(), at, 0.9).low * long * soft;
                        if first {
                            phase = (phase + (44.0 + 190.0 * (-age / 0.02).exp()) * tune / RATE).fract();
                            made += 1.2 * (TAU * phase).sin() * (-age / 0.16).exp();
                        }
                        *sample += level * made;
                    }
                }
                drive(&mut out, 2.6);
            }
            Self::Field => {
                let [mut wires, mut top] = [Sieve::default(); 2];
                let (wires_at, top_at) = (pitch(3_100.0, RATE), pitch(6_800.0, RATE));
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    let hits = [0.0, 0.004, 0.009].map(|late| if age < late { 0.0 } else { (-(age - late) / 0.032).exp() });
                    let hiss = noise.next();
                    let rattle = 1.2 * wires.run(hiss, wires_at, 0.9).band + 0.8 * top.run(hiss, top_at, 1.0).band;
                    let shell = [(1.0, 1.0, 0.035), (1.63, 0.7, 0.025), (2.71, 0.35, 0.015)];
                    *sample = rattle * (hits[0] + 0.7 * hits[1] + 0.5 * hits[2]) + 1.1 * sines(age, &shell, 335.0 * tune, 0.0);
                }
                drive(&mut out, 1.6);
            }
            Self::Blade => {
                let rings =
                    [(1.0, 0.7, 0.4), (1.47, 0.6, 0.5), (2.09, 0.7, 0.32), (2.83, 0.5, 0.26), (3.62, 0.5, 0.2), (4.9, 0.3, 0.12)];
                let mut edge = Sieve::default();
                let mut at = 0.0;
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    if index % HOLD == 0 {
                        // It gets higher the nearer it is to the tip.
                        at = pitch(3_200.0 + 6_000.0 * (age / 0.14).min(1.0), RATE);
                    }
                    let scrape =
                        edge.run(noise.next(), at, 0.3).band * (age / 0.004).min(1.0) * (-(age - 0.12).max(0.0) / 0.03).exp();
                    let struck = sines(age, &rings, 1_310.0 * tune, 0.19) * (age / 0.001).min(1.0);
                    *sample = 0.32 * struck + 0.7 * scrape;
                }
                drive(&mut out, 1.4);
            }
            Self::Steam => {
                let [mut low, mut high] = [Sieve::default(); 2];
                let (low_at, mut high_at) = (pitch(1_500.0, RATE), 0.0);
                let mut spits = 0.0_f32;
                for (index, sample) in out.iter_mut().enumerate() {
                    let age = index as f32 / RATE;
                    if index % HOLD == 0 {
                        high_at = pitch(8_500.0 - 5_500.0 * (age / 1.6).min(1.0), RATE);
                        spits = (spits * 0.93).max(if noise.between(0.0, 1.0) > 0.985 { noise.between(0.3, 1.0) } else { 0.0 });
                    }
                    let made = high.run(low.run(noise.next(), low_at, 1.2).high, high_at, 0.9).low;
                    *sample = made * (age / 0.02).min(1.0) * (0.3 + 0.7 * (-age / 0.3).exp() + 0.5 * spits) * (-age / 0.7).exp();
                }
            }
            Self::Swell => {
                let mut high = Sieve::default();
                let mut at = 0.0;
                for (index, sample) in out.iter_mut().enumerate() {
                    let part = index as f32 / count as f32;
                    if index % HOLD == 0 {
                        at = pitch(900.0 + 4_800.0 * part * part, RATE);
                    }
                    let made = high.run(noise.next() + 0.4 * brass_plate(index as f32 / RATE, 0.9), at, 0.9);
                    *sample = (made.band + 0.4 * made.high) * part.powi(3);
                }
            }
        }
        close(&mut out, 0.02);
        even(&mut out, 1.0);
        out
    }
}

/// A large skin and the stick on it.
fn skin(out: &mut [f32], noise: &mut Noise, (hz, long): (f32, f32), late: f32, level: f32) {
    let mut phases = [0.0_f32; 4];
    let modes = [(1.0, 1.0, 1.0), (1.594, 0.75, 0.6), (2.136, 0.6, 0.45), (2.653, 0.4, 0.34)];
    let [mut thud, mut stick] = [Sieve::default(); 2];
    let (thud_at, stick_at) = (pitch(hz * 9.0, RATE), pitch(2_600.0, RATE));
    for (index, sample) in out.iter_mut().skip((late * RATE) as usize).enumerate() {
        let age = index as f32 / RATE;
        // It is tight as it is hit, and slackens.
        let bend = 1.0 + 0.75 * (-age / 0.022).exp();
        let mut sum = 0.0;
        for (phase, (ratio, loud, fades)) in phases.iter_mut().zip(modes) {
            *phase = (*phase + hz * ratio * bend / RATE).fract();
            sum += loud * (TAU * *phase).sin() * (-age / (long * fades)).exp();
        }
        let hiss = noise.next();
        sum += 3.4 * thud.run(hiss, thud_at, 1.0).low * (-age / 0.04).exp();
        sum += 2.4 * stick.run(hiss, stick_at, 0.9).band * (-age / 0.009).exp();
        *sample += level * sum * (age / 0.0012).min(1.0);
    }
}

/// Six squares that don't belong together, which is what thin metal sounds like.
fn brass_plate(age: f32, tune: f32) -> f32 {
    let sum: f32 = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0]
        .iter()
        .map(|hz| if (age * hz * 2.1 * tune).fract() < 0.5 { 1.0 } else { -1.0 })
        .sum();
    sum / 6.0
}

fn drive(samples: &mut [f32], by: f32) {
    even(samples, 1.0);
    samples.iter_mut().for_each(|sample| *sample = (*sample * by).tanh());
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Voice; 17] = [
        Voice::Chug,
        Voice::Power,
        Voice::Lead,
        Voice::Bass,
        Voice::Spiccato,
        Voice::Strings,
        Voice::Tremolo,
        Voice::Horns,
        Voice::Trombones,
        Voice::Stab,
        Voice::Choir,
        Voice::Low,
        Voice::Piano,
        Voice::Glass,
        Voice::Pluck,
        Voice::Organ,
        Voice::Drone,
    ];

    /// How much of a sound there is at one pitch.
    fn there(samples: &[f32], hz: f32) -> f32 {
        let (mut sine, mut cosine) = (0.0, 0.0);
        for (index, sample) in samples.iter().enumerate() {
            let at = TAU * ((f64::from(hz) * index as f64 / f64::from(RATE)).fract() as f32);
            let window = (std::f32::consts::PI * index as f32 / samples.len() as f32).sin();
            sine += sample * window * at.sin();
            cosine += sample * window * at.cos();
        }
        sine.hypot(cosine)
    }

    /// How many hundredths of a half tone it is off, by where its lowest harmonics are strongest.
    fn off(voice: Voice, note: f32) -> f32 {
        let made = voice.play(note, 1.0, 5);
        let heard = &made[(0.12 * RATE) as usize..made.len().min((0.95 * RATE) as usize)];
        let sum = |off: i32| (1..=4).map(|number| there(heard, key(note) * number as f32 * cents(off as f32))).sum::<f32>();
        (-60..=60).step_by(4).max_by(|a, b| sum(*a).total_cmp(&sum(*b))).expect("some") as f32
    }

    #[test]
    fn everybody_plays_in_tune() {
        for voice in ALL {
            for note in [38.0, 45.0, 57.0, 69.0] {
                let off = off(voice, note);
                println!("{voice:?} {note}: {off}");
                assert!(off.abs() <= 16.0, "{voice:?} at {note} is off by {off}");
            }
        }
    }

    #[test]
    fn nothing_clicks_or_breaks() {
        let notes = ALL.iter().flat_map(|voice| [26.0, 50.0, 81.0].map(|note| voice.play(note, 0.4, 3)));
        for made in notes.chain((0..3).map(|seed| Drum::Great.play(seed))) {
            assert!(made.iter().all(|sample| sample.is_finite() && sample.abs() <= 1.001));
            assert!(made[0].abs() < 0.25 && made[made.len() - 1].abs() < 0.002);
        }
    }
}
