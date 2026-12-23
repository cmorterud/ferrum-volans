//! A ship under way: its engines, felt through the hull more than heard, and the tracks that run
//! along it.

use crate::dsp::{Cut, Noise, Phase, Soft, fade, share};

/// How a ship that is fought on sounds, all from 0 to 1.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct ShipLevel {
    /// Under way at all: 0 in a place that stands still.
    pub drive: f32,
    /// How near the track is that carries you. 1 is on it.
    pub track: f32,
}

#[derive(Clone, Debug)]
pub(crate) struct Ship {
    now: ShipLevel,
    noise: Noise,
    low: Soft,
    side: Soft,
    swell: Soft,
    rush: Soft,
    rush_cut: Cut,
    deep: Phase,
    beat: Phase,
    ties: Phase,
    hum: Phase,
}

impl Ship {
    pub fn new(seed: u32) -> Self {
        Self {
            now: ShipLevel::default(),
            noise: Noise::new(seed),
            low: Soft::default(),
            side: Soft::default(),
            swell: Soft::default(),
            rush: Soft::default(),
            rush_cut: Cut::default(),
            deep: Phase::default(),
            beat: Phase::default(),
            ties: Phase::default(),
            hum: Phase::default(),
        }
    }

    /// The next sample for each ear.
    pub fn next(&mut self, target: &ShipLevel, rate: f32) -> [f32; 2] {
        self.now.drive += (target.drive - self.now.drive) * fade(0.4, rate);
        self.now.track += (target.track - self.now.track) * fade(0.12, rate);
        let ShipLevel { drive, track } = self.now;
        if drive < 0.001 && track < 0.001 {
            return [0.0; 2];
        }
        let noise = &mut self.noise;
        // Two low notes a little apart, which swell and sink against each other.
        let swell = 1.0 + 20.0 * self.swell.run(noise.next(), share(0.6, rate));
        let notes = self.deep.sine(41.0, rate) + 0.7 * self.beat.sine(41.4, rate);
        let low = self.low.run(noise.next(), share(95.0, rate)) * 1.5;
        let side = self.side.run(noise.next(), share(95.0, rate)) * 0.25 * drive;
        let ship = (notes * 0.009 + low * swell.clamp(0.4, 1.6) * 0.32) * drive;
        // The ties of the track going by under your feet, and the hum of what drives it.
        let ties = 0.6 + 0.4 * self.ties.sine(16.0, rate);
        let rush = self.rush_cut.run(self.rush.run(noise.next(), share(900.0, rate)), share(180.0, rate));
        let hum = self.hum.bent(110.0, 0.2, rate) * 0.02;
        let ride = (rush * 0.5 * ties + hum) * track;
        [ship + side + ride, ship - side + ride]
    }
}
