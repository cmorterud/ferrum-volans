//! Puts it all together: where each sound is, how many at once, what gives way to what, and how loud.

use crate::bank::{Bank, Manner, Sound};
use crate::dsp::{Noise, Soft, fade, share};
use crate::engine::{Engine, EngineLevel};
use crate::music::{MusicLevel, Player, Suite};
use crate::ray::{Ray, RayLevel};
use crate::ship::{Ship, ShipLevel};
use crate::{BANK_RATE, dsp::Cut};
use std::f32::consts::FRAC_PI_4;
use std::sync::Arc;

/// How many sounds can play at once. A dense fight asks for far more.
pub const MOST_VOICES: usize = 32;
/// Mechs whose engines are heard.
pub const MOST_ENGINES: usize = 4;
/// Nearer than this, in metres, is as loud as it gets. The camera is about 50 m behind the player.
const NEAR: f32 = 60.0;
/// How far to one side a sound can go. Some of it always reaches the other ear.
const MOST_PAN: f32 = 0.75;
/// The mix is held under this.
const CEILING: f32 = 0.5;

/// Where something is from the camera, in metres: to the right, up, and behind.
pub type Offset = [f32; 3];

/// One sound to play.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Play {
    pub sound: Sound,
    /// `None` is right here: the player's own mech, or a cue.
    pub at: Option<Offset>,
    /// Louder or softer than usual.
    pub level: f32,
    /// Higher or lower than usual.
    pub pitch: f32,
}

impl Play {
    pub fn here(sound: Sound) -> Self {
        Self { sound, at: None, level: 1.0, pitch: 1.0 }
    }

    pub fn at(sound: Sound, offset: Offset) -> Self {
        Self { at: Some(offset), ..Self::here(sound) }
    }

    pub fn level(self, level: f32) -> Self {
        Self { level: self.level * level, ..self }
    }

    pub fn pitch(self, pitch: f32) -> Self {
        Self { pitch: self.pitch * pitch, ..self }
    }
}

/// Everything that goes on rather than plays once. The mixer moves toward it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Levels {
    /// 0 to 1. 0 is muted.
    pub volume: f32,
    /// How loud engines and warnings are, next to the rest. 1 is as usual.
    pub engine_volume: f32,
    pub cue_volume: f32,
    /// Off while the game is paused: what was playing stops where it is.
    pub running: bool,
    /// The player's first.
    pub engines: [(EngineLevel, Option<Offset>); MOST_ENGINES],
    /// Missiles rushing past, 0 to 1, and from where.
    pub swarm: (f32, Offset),
    /// The ship underfoot, if there is one.
    pub ship: ShipLevel,
    /// Beam cannons: the player's, and the nearest of the others, and where that one is.
    pub rays: [RayLevel; 2],
    pub ray_at: Offset,
    /// What a place lets loose, such as steam or the air through a hole: 0 to 1, and from where.
    pub roar: (f32, Offset),
    /// How far everything is slowed down for a finishing cut, from 0 to 1. What belongs to that is heard as ever.
    pub slow: f32,
    /// How much of the air is gone, from 0 to 1. Whatever is left to hear is dull and far off. It is much the same under
    /// water.
    pub airless: f32,
    pub music: MusicLevel,
    /// 1 is as usual, next to the rest.
    pub music_volume: f32,
}

impl Default for Levels {
    fn default() -> Self {
        Self {
            volume: 1.0,
            engine_volume: 1.0,
            cue_volume: 1.0,
            running: true,
            engines: Default::default(),
            swarm: (0.0, [0.0; 3]),
            ship: ShipLevel::default(),
            rays: Default::default(),
            ray_at: [0.0; 3],
            roar: (0.0, [0.0; 3]),
            slow: 0.0,
            airless: 0.0,
            music: MusicLevel::default(),
            music_volume: 1.0,
        }
    }
}

/// How a place sounds.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Place {
    left: f32,
    right: f32,
    /// How dull: the pitch above which it is gone.
    bright: f32,
    /// How much of it comes back from the buildings.
    echo: f32,
    /// How many seconds it takes to arrive.
    late: f32,
}

impl Place {
    fn new(at: Option<Offset>) -> Self {
        let Some([right, up, back]) = at else {
            return Self { left: FRAC_PI_4.cos(), right: FRAC_PI_4.sin(), bright: 20_000.0, echo: 0.12, late: 0.0 };
        };
        let flat = right.hypot(back);
        let away = flat.hypot(up);
        // Sounds near the camera stay near the middle rather than jump from ear to ear.
        let pan = right / flat.max(NEAR) * MOST_PAN;
        let level = (NEAR / away.max(NEAR)).powf(0.72);
        let far = (away - NEAR).max(0.0);
        // Behind is a little duller, which is all two speakers can tell of it.
        let behind = (back / flat.max(NEAR)).max(0.0) * 0.35;
        let turn = (pan + 1.0) * FRAC_PI_4;
        Self {
            left: turn.cos() * level,
            right: turn.sin() * level,
            bright: 20_000.0 / (1.0 + far / 70.0) * (1.0 - behind),
            echo: 0.16 + 0.5 * (far / (far + 400.0)),
            // Sound is slow enough over a colony to hear, but the real delay would feel like lag.
            late: (far / 1_500.0).min(0.4),
        }
    }

    fn toward(&mut self, other: &Self, by: f32) {
        let close = |now: &mut f32, target: f32| *now += (target - *now) * by;
        close(&mut self.left, other.left);
        close(&mut self.right, other.right);
        close(&mut self.bright, other.bright);
        close(&mut self.echo, other.echo);
    }
}

struct Voice {
    sound: Sound,
    version: usize,
    /// Where in the clip, in its samples. Under zero, it is still on its way.
    at: f64,
    step: f64,
    place: Place,
    level: f32,
    dull: Soft,
    dull_share: f32,
    /// Goes to zero once it has been pushed out.
    held: f32,
    leaving: bool,
}

impl Voice {
    fn loudness(&self) -> f32 {
        self.level * self.place.left.hypot(self.place.right)
    }
}

/// The buildings all around: four long delays that feed each other, darker every time.
struct Echo {
    lines: [Vec<f32>; 4],
    at: [usize; 4],
    dark: [Soft; 4],
    share: f32,
}

impl Echo {
    fn new(rate: f32) -> Self {
        let line = |seconds: f32| vec![0.0; (seconds * rate) as usize];
        Self {
            lines: [line(0.0717), line(0.1031), line(0.1373), line(0.1811)],
            at: [0; 4],
            dark: [Soft::default(); 4],
            share: share(1_900.0, rate),
        }
    }

    fn run(&mut self, input: f32) -> [f32; 2] {
        let mut out = [0.0; 4];
        for ((out, line), at) in out.iter_mut().zip(&self.lines).zip(&self.at) {
            *out = line[*at];
        }
        // Each hears all the others, and nothing grows.
        let half = 0.5 * out.iter().sum::<f32>();
        for (index, now) in out.iter().enumerate() {
            let back = self.dark[index].run(half - now, self.share) * 0.74;
            // Too small to hear, and slow to work with.
            let back = if back.abs() < 1e-12 { 0.0 } else { back };
            self.lines[index][self.at[index]] = input + back;
            self.at[index] = (self.at[index] + 1) % self.lines[index].len();
        }
        [out[0] + 0.6 * out[2], out[1] + 0.6 * out[3]]
    }
}

pub struct Mixer {
    rate: f32,
    bank: Option<Arc<Bank>>,
    voices: Vec<Voice>,
    /// Since each sound last started, in seconds, and how loud that was. The player's own are kept
    /// apart, so that nobody else's launch at the same moment swallows theirs.
    since: [[(f32, f32); Sound::ALL.len()]; 2],
    engines: Vec<(Engine, Place, f32)>,
    engine_dull: [Soft; MOST_ENGINES],
    ship: Ship,
    swarm: Rush,
    roar: Rush,
    rays: [(Ray, Place, Soft); 2],
    noise: Noise,
    echo: Echo,
    levels: Levels,
    volume: f32,
    /// Follows `running`.
    awake: f32,
    /// What everything else is turned down to under something great, and what brings it back.
    dip: f32,
    dip_to: f32,
    dip_back: f32,
    /// How loud the mix has just been.
    heard: f32,
    /// Follows `slow`.
    slow: f32,
    slow_dull: [Soft; 2],
    /// Follows `airless`.
    airless: f32,
    air_dull: [Soft; 2],
    music: Player,
    music_volume: f32,
}

/// Noise that goes on, from one side.
struct Rush {
    level: f32,
    place: Place,
    noise: Noise,
    soft: Soft,
    rough: Soft,
    cut: Cut,
}

impl Rush {
    fn new(seed: u32) -> Self {
        Self {
            level: 0.0,
            place: Place::new(None),
            noise: Noise::new(seed),
            soft: Soft::default(),
            rough: Soft::default(),
            cut: Cut::default(),
        }
    }

    /// Goes on toward how loud it is meant to be and from where. False while there is nothing to hear.
    fn toward(&mut self, (level, at): (f32, Offset), seconds: f32, rate: f32) -> bool {
        self.level += (level - self.level) * fade(seconds, rate);
        if self.level < 0.001 {
            return false;
        }
        // Only the side it is on: the level already says how near.
        let near = at.map(|part| part / at.iter().map(|part| part * part).sum::<f32>().sqrt().max(1.0) * NEAR);
        self.place.toward(&Place::new(Some(near)), fade(0.04, rate));
        true
    }
}

impl Mixer {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            bank: None,
            // Room for those still fading out: nothing is allocated while it plays.
            voices: Vec::with_capacity(MOST_VOICES * 2),
            since: [[(f32::INFINITY, 0.0); Sound::ALL.len()]; 2],
            engines: (0..MOST_ENGINES).map(|index| (Engine::new(index as u32 + 1), Place::new(None), 0.0)).collect(),
            engine_dull: [Soft::default(); MOST_ENGINES],
            ship: Ship::new(41),
            swarm: Rush::new(77),
            roar: Rush::new(78),
            rays: [101, 102].map(|seed| (Ray::new(seed), Place::new(None), Soft::default())),
            noise: Noise::new(5),
            echo: Echo::new(rate),
            levels: Levels { running: false, ..Levels::default() },
            volume: 0.0,
            awake: 0.0,
            dip: 1.0,
            dip_to: 1.0,
            dip_back: 0.0,
            heard: 0.0,
            slow: 0.0,
            slow_dull: Default::default(),
            airless: 0.0,
            air_dull: Default::default(),
            music: Player::new(rate),
            music_volume: 1.0,
        }
    }

    /// Music that it can play from now on. Until it has some there is none.
    pub fn score(&mut self, suite: Arc<Suite>) {
        self.music.shelve(suite);
    }

    /// Until it has one, only what goes on is heard.
    pub fn fill(&mut self, bank: Arc<Bank>) {
        self.bank = Some(bank);
    }

    pub fn set(&mut self, levels: Levels) {
        self.levels = levels;
    }

    /// How many sounds are playing, those being faded out aside.
    pub fn voices(&self) -> usize {
        self.voices.iter().filter(|voice| !voice.leaving).count()
    }

    /// Starts a sound, unless there is no room for it. Whether it did.
    pub fn play(&mut self, play: Play) -> bool {
        let Some(bank) = self.bank.clone() else { return false };
        let manner = play.sound.manner();
        let place = Place::new(play.at);
        let level = play.level * manner.level;
        let loudness = level * place.left.hypot(place.right);
        if loudness < 0.004 {
            return false;
        }
        let own = usize::from(play.at.is_none());
        let (ago, last) = self.since[own][play.sound as usize];
        if ago < manner.gap && loudness < last * 1.5 {
            return false;
        }
        if !self.make_room(&bank, play.sound, &manner, loudness, own == 1) {
            return false;
        }
        self.since[own][play.sound as usize] = (0.0, loudness);
        if let Some((to, seconds)) = manner.dips {
            // Far away, it covers less.
            let cover = (loudness / manner.level).min(1.0);
            self.dip_to = self.dip_to.min(1.0 - (1.0 - to) * cover);
            self.dip_back = fade(seconds, self.rate);
        }
        let versions = bank.versions(play.sound).len();
        let version = (self.noise.between(0.0, versions as f32) as usize).min(versions - 1);
        // Cues are always the same note.
        let loose = if manner.cue { 1.0 } else { self.noise.between(0.96, 1.04) };
        let step = f64::from(play.pitch * loose * BANK_RATE / self.rate);
        self.voices.push(Voice {
            sound: play.sound,
            version,
            at: -f64::from(place.late * BANK_RATE),
            step,
            dull_share: share(place.bright, self.rate),
            place,
            level,
            dull: Soft::default(),
            held: 1.0,
            leaving: false,
        });
        true
    }

    /// Makes room by pushing out what matters least. Whether this sound matters more than that,
    /// which the player's own always does.
    fn make_room(&mut self, bank: &Bank, sound: Sound, manner: &Manner, loudness: f32, own: bool) -> bool {
        if self.voices.len() >= MOST_VOICES * 2 {
            return false;
        }
        // What is left of a sound counts for less and less.
        let left = |voice: &Voice| {
            let length = bank.versions(voice.sound)[voice.version].len() as f64;
            (1.0 - voice.at.max(0.0) / length).max(0.0) as f32
        };
        let worth = |voice: &Voice| voice.loudness() * voice.sound.manner().weight * left(voice);
        let least = |voices: &[Voice], only: Option<Sound>| {
            (voices.iter().enumerate())
                .filter(|(_, voice)| !voice.leaving && only.is_none_or(|only| voice.sound == only))
                .map(|(index, voice)| (index, worth(voice)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
        };
        let playing = self.voices.iter().filter(|voice| !voice.leaving);
        let (all, same) = playing.fold((0, 0), |(all, same), voice| (all + 1, same + usize::from(voice.sound == sound)));
        let out = if same >= manner.most {
            least(&self.voices, Some(sound))
        } else if all >= MOST_VOICES {
            least(&self.voices, None)
        } else {
            return true;
        };
        match out {
            Some((index, worth)) if own || worth < loudness * manner.weight => {
                self.voices[index].leaving = true;
                true
            }
            _ => false,
        }
    }

    /// The next sample for each ear.
    pub fn next_frame(&mut self) -> [f32; 2] {
        let rate = self.rate;
        self.volume += (self.levels.volume - self.volume) * fade(0.03, rate);
        self.awake += (f32::from(u8::from(self.levels.running)) - self.awake) * fade(0.06, rate);
        for (ago, _) in self.since.as_flattened_mut() {
            *ago += 1.0 / rate;
        }
        // The menu is heard over a fight that stands still, and never waits for it.
        let mut menu = [0.0_f32; 2];
        self.clips(&mut menu, &mut 0.0, 1.0, true);
        let menu = menu.map(limit);
        self.slow += (self.levels.slow - self.slow) * fade(0.09, rate);
        self.music_volume += (self.levels.music_volume - self.music_volume) * fade(0.03, rate);
        // It makes way for what is loud, but never goes: a fight is loud from start to end.
        let room = 1.0 - (0.3 * (self.heard / CEILING).min(1.0) + 0.35 * (1.0 - self.dip)) * self.awake;
        let music = self.music.next(&self.levels.music, self.slow, room).map(|sample| sample * self.music_volume);
        if self.awake < 0.001 && !self.levels.running {
            return [0, 1].map(|ear| limit(menu[ear] + music[ear]) * self.volume);
        }
        // Quickly under, slowly back.
        self.dip += (self.dip_to - self.dip) * if self.dip_to < self.dip { fade(0.006, rate) } else { fade(0.05, rate) };
        self.dip_to += (1.0 - self.dip_to) * self.dip_back;
        // The world holds its breath as the player's afterburner fills.
        let hush = (1.0 - 0.35 * self.levels.engines[0].0.charge.powi(2)) * (1.0 - 0.45 * self.slow);
        let under = self.dip * hush;

        let mut out = [0.0_f32; 2];
        let mut send = 0.0;
        self.engines(&mut out, &mut send);
        self.swarm(&mut out, &mut send, hush);
        self.rays(&mut out, &mut send, hush);
        self.roar(&mut out, &mut send, under);
        // What goes on is dull and far off then.
        if self.slow > 0.001 {
            let dull = share(20_000.0 * (1.0 - 0.97 * self.slow.sqrt()), rate);
            out = [0, 1].map(|ear| self.slow_dull[ear].run(out[ear], dull) * (1.0 - 0.4 * self.slow));
        } else {
            self.slow_dull = Default::default();
        }
        self.clips(&mut out, &mut send, under, false);
        let ship = self.ship.next(&self.levels.ship, rate);
        out[0] += ship[0] * under;
        out[1] += ship[1] * under;
        let back = self.echo.run(send);
        out[0] += back[0] * 0.7;
        out[1] += back[1] * 0.7;
        self.airless += (self.levels.airless - self.airless) * fade(0.5, rate);
        if self.airless > 0.001 {
            let dull = share(20_000.0 * (1.0 - 0.92 * self.airless.sqrt()), rate);
            out = [0, 1].map(|ear| self.air_dull[ear].run(out[ear], dull) * (1.0 - 0.15 * self.airless));
        } else {
            self.air_dull = Default::default();
        }

        // Held under a ceiling as a whole, so that a fight gets denser and not just louder.
        let now = out[0].abs().max(out[1].abs());
        self.heard += (now - self.heard) * if now > self.heard { fade(0.004, rate) } else { fade(0.18, rate) };
        let hold = CEILING / self.heard.max(CEILING);
        // The volume comes after the limit, so turning it down doesn't change how it sounds.
        let fight = out.map(|sample| limit(sample * hold) * self.awake);
        [0, 1].map(|ear| (limit(fight[ear] + music[ear]) + menu[ear]).clamp(-1.0, 1.0) * self.volume)
    }

    fn engines(&mut self, out: &mut [f32; 2], send: &mut f32) {
        let ease = fade(0.05, self.rate);
        for (index, (engine, place, going)) in self.engines.iter_mut().enumerate() {
            let (level, at) = &self.levels.engines[index];
            // One that is off costs nothing, once it has wound down.
            *going = if level.idle > 0.0 { 1.0 } else { *going - 0.5 / self.rate };
            if *going <= 0.0 {
                continue;
            }
            place.toward(&Place::new(*at), ease);
            let [middle, side] = engine.next(level, self.rate);
            // The player's own stays out of the way of what is dangerous. Far away it has no width.
            let loud = self.levels.engine_volume * going.min(0.5) * 2.0 * if index == 0 { self.dip } else { 1.25 };
            let side = if index == 0 { side } else { 0.0 };
            let made = self.engine_dull[index].run(middle, share(place.bright, self.rate)) * loud;
            out[0] += (made + side * loud) * place.left;
            out[1] += (made - side * loud) * place.right;
            *send += made * place.echo * place.left.hypot(place.right) * 0.5;
        }
    }

    fn swarm(&mut self, out: &mut [f32; 2], send: &mut f32, under: f32) {
        let swarm = &mut self.swarm;
        if !swarm.toward(self.levels.swarm, 0.05, self.rate) {
            return;
        }
        let rough = 1.0 + 8.0 * swarm.rough.run(swarm.noise.next(), share(38.0, self.rate));
        let rush = swarm.soft.run(swarm.noise.next(), share(700.0 + 2_600.0 * swarm.level, self.rate));
        let made = swarm.cut.run(rush, share(160.0, self.rate)) * rough * swarm.level * 0.8 * under;
        out[0] += made * swarm.place.left;
        out[1] += made * swarm.place.right;
        *send += made * 0.1;
    }

    fn rays(&mut self, out: &mut [f32; 2], send: &mut f32, under: f32) {
        let places = [None, Some(self.levels.ray_at)];
        for (((ray, place, dull), level), at) in self.rays.iter_mut().zip(&self.levels.rays).zip(places) {
            if ray.rests(level) {
                *place = Place::new(at);
                continue;
            }
            place.toward(&Place::new(at), fade(0.05, self.rate));
            let made = dull.run(ray.next(level, self.rate), share(place.bright, self.rate)) * under;
            out[0] += made * place.left;
            out[1] += made * place.right;
            *send += made * place.echo * place.left.hypot(place.right);
        }
    }

    fn roar(&mut self, out: &mut [f32; 2], send: &mut f32, under: f32) {
        let roar = &mut self.roar;
        if !roar.toward(self.levels.roar, 0.12, self.rate) {
            return;
        }
        // Low and heavy, and it flutters. The harder it blows, the more there is on top.
        let flutter = 1.0 + 9.0 * roar.rough.run(roar.noise.next(), share(11.0, self.rate));
        let rush = roar.soft.run(roar.noise.next(), share(150.0 + 750.0 * roar.level * roar.level, self.rate));
        let made = roar.cut.run(rush, share(38.0, self.rate)) * flutter * roar.level.sqrt() * roar.level * 2.4 * under;
        // It is too big to come from one side alone.
        let both = 0.35;
        out[0] += made * (both + (1.0 - both) * roar.place.left);
        out[1] += made * (both + (1.0 - both) * roar.place.right);
        *send += made * 0.25;
    }

    /// Moves on the sounds of the menu, or those of the fight.
    fn clips(&mut self, out: &mut [f32; 2], send: &mut f32, under: f32, menu: bool) {
        let Some(bank) = &self.bank else { return };
        let leave = 1.0 / (0.012 * self.rate);
        let slow = self.slow;
        self.voices.retain_mut(|voice| {
            let manner = voice.sound.manner();
            if manner.menu != menu {
                return true;
            }
            let clip = &bank.versions(voice.sound)[voice.version];
            let own = matches!(voice.sound, Sound::Hush | Sound::Sever | Sound::Part | Sound::Destroyed) || manner.menu;
            voice.at += if own { voice.step } else { voice.step * f64::from(1.0 - 0.6 * slow) };
            if voice.leaving {
                voice.held -= leave;
            }
            if voice.at < 0.0 {
                return voice.held > 0.0;
            }
            let index = voice.at as usize;
            if index + 1 >= clip.len() || voice.held <= 0.0 {
                return false;
            }
            let part = (voice.at - index as f64) as f32;
            let sample = clip[index] + (clip[index + 1] - clip[index]) * part;
            let under = if manner.cue || manner.dips.is_some() { 1.0 } else { under };
            let made = voice.dull.run(sample, voice.dull_share)
                * voice.level
                * voice.held
                * under
                * if manner.cue && !manner.menu { self.levels.cue_volume } else { 1.0 };
            out[0] += made * voice.place.left;
            out[1] += made * voice.place.right;
            if !manner.cue {
                *send += made * voice.place.echo * voice.place.left.hypot(voice.place.right);
            }
            true
        });
    }
}

/// Straight through while quiet, and never past 1.
fn limit(sample: f32) -> f32 {
    const KNEE: f32 = 0.6;
    let size = sample.abs();
    if size <= KNEE { sample } else { (KNEE + (1.0 - KNEE) * ((size - KNEE) / (1.0 - KNEE)).tanh()).copysign(sample) }
}
