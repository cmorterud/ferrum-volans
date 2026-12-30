//! Every sound of the game, made in code.
//!
//! A [`Director`] listens to the simulation and says what is heard and from where.
//!
//! Sounds that play once are worked out before the game starts, into a [`Bank`], a few versions of
//! each so that none repeats exactly. Engines run without end and follow what a mech does, so a
//! [`Mixer`] makes those as it goes. It places everything left and right and near and far, keeps a
//! dense fight from piling up, and hands out stereo samples.
//!
//! Parts of this come from Calculus Belli's audio, by the same author and under the same license:
//! the noise, the low-passes, the envelopes, and running it all from targets that fade.

mod bank;
mod director;
mod dsp;
mod engine;
mod mixer;
pub mod music;
pub mod parcel;
mod ray;
mod ship;

pub use bank::{Bank, PASSING, Sound};
pub use director::{Director, Ears};
pub use engine::EngineLevel;
pub use mixer::{Levels, MOST_ENGINES, MOST_VOICES, Mixer, Offset, Play};
pub use ray::RayLevel;
pub use ship::ShipLevel;

/// What the bank is worked out at. The mixer plays it at any rate.
pub const BANK_RATE: f32 = 48_000.0;
