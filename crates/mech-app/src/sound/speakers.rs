//! The computer's sound output. The mixer runs on its thread, and is told things over a channel.
//!
//! From Calculus Belli's audio, by the same author and under the same license.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
pub use mech_sound::Bank;
pub use mech_sound::music::Suite;
use mech_sound::music::Theme;
use mech_sound::{Levels, Mixer, Play};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

/// Something that is being worked out, on a thread of its own.
pub type Making<T> = Receiver<T>;

pub fn make_bank() -> Making<Bank> {
    let (done, making) = channel();
    std::thread::spawn(move || done.send(Bank::new()));
    making
}

pub fn make_suite(theme: Theme) -> Making<Suite> {
    let (done, making) = channel();
    std::thread::spawn(move || done.send(Suite::new(theme)));
    making
}

// Levels in a box would have the sound's thread free memory, which can take too long there.
#[expect(clippy::large_enum_variant)]
enum Tell {
    Bank(Arc<Bank>),
    Suite(Arc<Suite>),
    Levels(Levels),
    Play(Play),
}

pub struct Speakers {
    out: Out,
    tell: Sender<Tell>,
    played: Arc<AtomicU64>,
}

enum Out {
    /// Playing ends when this goes.
    #[expect(dead_code, reason = "it is only kept")]
    Stream(cpal::Stream),
    Tape(Box<Tape>),
}

/// Puts down what would be heard with each picture of a scripted run, to go with a film of it.
struct Tape {
    mixer: Mixer,
    told: Receiver<Tell>,
    file: BufWriter<File>,
}

/// Samples a second on a tape, and in each of its 60 frames.
const TAPED: u32 = 48_000;
const A_FRAME: u32 = TAPED / 60;

impl Speakers {
    /// Writes to a file instead: 16 bits a sample, left and right in turn, and nothing else.
    pub fn tape(file: &Path) -> std::io::Result<Self> {
        let (tell, told) = channel();
        let tape = Tape { mixer: Mixer::new(TAPED as f32), told, file: BufWriter::new(File::create(file)?) };
        Ok(Self { out: Out::Tape(Box::new(tape)), tell, played: Arc::default() })
    }

    /// A frame is over. A tape goes on by as much, and keeps it if it is `kept`. Speakers go on by themselves.
    pub fn next_frame(&mut self, kept: bool) {
        let Out::Tape(tape) = &mut self.out else { return };
        tape.told.try_iter().for_each(|tell| hear(&mut tape.mixer, tell));
        for _ in 0..A_FRAME {
            let frame = tape.mixer.next_frame();
            for sample in frame.into_iter().filter(|_| kept) {
                let _ = tape.file.write_all(&((sample * 32_767.0) as i16).to_le_bytes());
            }
        }
    }

    /// Fails if there is nothing to play on.
    pub fn open() -> Result<Self, String> {
        let device = cpal::default_host().default_output_device().ok_or("no sound output")?;
        let config = device.default_output_config().map_err(|why| why.to_string())?;
        let (tell, told) = channel();
        let played = Arc::new(AtomicU64::new(0));
        let format = config.sample_format();
        let config: cpal::StreamConfig = config.into();
        let stream = match format {
            SampleFormat::F32 => stream::<f32>(&device, config, told, &played),
            SampleFormat::F64 => stream::<f64>(&device, config, told, &played),
            SampleFormat::I16 => stream::<i16>(&device, config, told, &played),
            SampleFormat::I32 => stream::<i32>(&device, config, told, &played),
            SampleFormat::U16 => stream::<u16>(&device, config, told, &played),
            other => Err(format!("it wants samples as {other}, which the game can't make")),
        }?;
        stream.play().map_err(|why| why.to_string())?;
        Ok(Self { out: Out::Stream(stream), tell, played })
    }

    pub fn fill(&self, bank: Arc<Bank>) {
        self.tell(Tell::Bank(bank));
    }

    /// More music to play. Whoever hands it over has to keep it until nobody else has it: the sound's own thread
    /// must not be the one that frees it.
    pub fn score(&self, suite: Arc<Suite>) {
        self.tell(Tell::Suite(suite));
    }

    pub fn set(&self, levels: Levels) {
        self.tell(Tell::Levels(levels));
    }

    pub fn play(&self, play: Play) {
        self.tell(Tell::Play(play));
    }

    /// How many samples the output has asked for, which shows that it runs.
    pub fn played(&self) -> u64 {
        self.played.load(Ordering::Relaxed)
    }

    fn tell(&self, what: Tell) {
        // Only fails once the output is gone, when there is nothing to hear anyway.
        let _ = self.tell.send(what);
    }
}

fn hear(mixer: &mut Mixer, tell: Tell) {
    match tell {
        Tell::Bank(bank) => mixer.fill(bank),
        Tell::Suite(suite) => mixer.score(suite),
        Tell::Levels(levels) => mixer.set(levels),
        Tell::Play(play) => {
            mixer.play(play);
        }
    }
}

fn stream<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    told: Receiver<Tell>,
    played: &Arc<AtomicU64>,
) -> Result<cpal::Stream, String> {
    let channels = usize::from(config.channels).max(1);
    let mut mixer = Mixer::new(config.sample_rate as f32);
    let played = Arc::clone(played);
    let fill = move |output: &mut [T], _: &cpal::OutputCallbackInfo| {
        for tell in told.try_iter() {
            hear(&mut mixer, tell);
        }
        for frame in output.chunks_mut(channels) {
            let [left, right] = mixer.next_frame();
            match frame {
                // One speaker gets both, and speakers past the first two get the middle.
                [only] => *only = T::from_sample(0.5 * (left + right)),
                [first, second, rest @ ..] => {
                    *first = T::from_sample(left);
                    *second = T::from_sample(right);
                    rest.fill(T::from_sample(0.5 * (left + right)));
                }
                [] => {}
            }
        }
        played.fetch_add((output.len() / channels) as u64, Ordering::Relaxed);
    };
    let failed = |why| bevy::log::warn!("sound output: {why}");
    device.build_output_stream(config, fill, failed, None).map_err(|why| why.to_string())
}
