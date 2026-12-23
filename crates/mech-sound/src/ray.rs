//! A beam cannon: one sound without end, from the first hum of the charge to the roar of the beam.

use crate::dsp::{Cut, Noise, Phase, Soft, fade, share};

/// What a beam cannon is doing, both from 0 to 1.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct RayLevel {
    /// How far it is charged.
    pub charge: f32,
    /// The beam itself.
    pub burn: f32,
}

#[derive(Clone, Debug)]
pub(crate) struct Ray {
    now: RayLevel,
    noise: Noise,
    hum: Phase,
    edge: Phase,
    fifth: Phase,
    sub: Phase,
    beat: Phase,
    tear: Soft,
    tear_cut: Cut,
    roar: Soft,
    wander: Soft,
}

impl Ray {
    pub fn new(seed: u32) -> Self {
        Self {
            now: RayLevel::default(),
            noise: Noise::new(seed),
            hum: Phase::default(),
            edge: Phase::default(),
            fifth: Phase::default(),
            sub: Phase::default(),
            beat: Phase::default(),
            tear: Soft::default(),
            tear_cut: Cut::default(),
            roar: Soft::default(),
            wander: Soft::default(),
        }
    }

    /// Whether it is, or is still about to become, silent.
    pub fn rests(&self, target: &RayLevel) -> bool {
        *target == RayLevel::default() && self.now.charge < 0.001 && self.now.burn < 0.001
    }

    /// The next sample, on the way to `target`.
    pub fn next(&mut self, target: &RayLevel, rate: f32) -> f32 {
        let toward = |now: &mut f32, target: f32, up: f32, down: f32| {
            *now += (target - *now) * fade(if target > *now { up } else { down }, rate);
        };
        toward(&mut self.now.charge, target.charge, 0.03, 0.05);
        // It is there at once, and dies away as the barrel empties.
        toward(&mut self.now.burn, target.burn, 0.006, 0.09);
        let RayLevel { charge, burn } = self.now;
        let noise = &mut self.noise;
        let roll = 1.0 + 10.0 * self.wander.run(noise.next(), share(13.0, rate));

        // Two notes that don't quite agree climb together, shaking harder and harder.
        let pitch = 52.0 + 330.0 * charge * charge;
        let shake = 1.0 - 0.6 * charge * (0.5 + 0.5 * self.beat.sine(9.0 + 22.0 * charge, rate));
        let push = self.edge.sine(pitch * 2.01, rate) * (0.08 + 0.2 * charge);
        let climb = (self.hum.bent(pitch, push, rate) + 0.5 * self.fifth.sine(pitch * 1.507, rate)) * shake;

        // And the beam: air torn open, over a floor that shakes.
        let roar = self.roar.run(noise.next(), share(340.0, rate)) * 3.6 * roll;
        let tear = self.tear_cut.run(self.tear.run(noise.next(), share(4_200.0, rate)), share(900.0, rate)) * 1.1;
        let sub = self.sub.sine(41.0, rate) * 0.55 * roll;
        climb * charge * 0.42 + (roar + tear + sub) * burn * 0.62
    }
}
