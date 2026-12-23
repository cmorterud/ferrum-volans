//! The computer's sound output. The mixer runs on its thread, and is told things over a channel.
//!
//! From Calculus Belli's audio, by the same author and under the same license.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use mech_sound::{Bank, Levels, Mixer, Play};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

// Levels in a box would have the sound's thread free memory, which can take too long there.
#[expect(clippy::large_enum_variant)]
enum Tell {
    Bank(Arc<Bank>),
    Levels(Levels),
    Play(Play),
}

pub struct Speakers {
    /// Playing ends when this goes.
    _stream: cpal::Stream,
    tell: Sender<Tell>,
    played: Arc<AtomicU64>,
}

impl Speakers {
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
        Ok(Self { _stream: stream, tell, played })
    }

    pub fn fill(&self, bank: Arc<Bank>) {
        self.tell(Tell::Bank(bank));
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
            match tell {
                Tell::Bank(bank) => mixer.fill(bank),
                Tell::Levels(levels) => mixer.set(levels),
                Tell::Play(play) => {
                    mixer.play(play);
                }
            }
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
