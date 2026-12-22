//! A mech's engines: one sound without end that follows what they do.

use crate::dsp::{Cut, Noise, Phase, Soft, fade, share};

/// What a mech's engines are doing, all from 0 to 1.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct EngineLevel {
    /// Turning over at all: 0 for a mech that is gone.
    pub idle: f32,
    /// Boosting along the ground or in the air.
    pub burn: f32,
    /// Holding itself up.
    pub lift: f32,
    /// How far the afterburner is charged.
    pub charge: f32,
    /// The afterburner lit.
    pub after: f32,
    /// Air going past.
    pub air: f32,
}

/// Levels are looked at once in this many samples.
const EVERY: u32 = 16;

#[derive(Clone, Debug)]
pub(crate) struct Engine {
    now: EngineLevel,
    noise: Noise,
    until: u32,
    /// Worked out from the levels, once in a while.
    set: Set,
    roar: Soft,
    wide: Soft,
    low: Soft,
    wander: Soft,
    draw: Soft,
    draw_cut: Cut,
    air: Soft,
    air_cut: Cut,
    shock: Soft,
    spike: f32,
    throb: Phase,
    sub: Phase,
    growl: Phase,
    growl_edge: Phase,
    whine: Phase,
    whine_edge: Phase,
    tremor: Phase,
}

#[derive(Copy, Clone, Debug, Default)]
struct Set {
    roar: f32,
    roar_share: f32,
    low: f32,
    sub: f32,
    sub_pitch: f32,
    growl: f32,
    growl_pitch: f32,
    whine: f32,
    whine_pitch: f32,
    whine_edge: f32,
    draw: f32,
    draw_share: f32,
    draw_cut: f32,
    tremor: f32,
    air: f32,
    air_share: f32,
    shock: f32,
    shock_chance: f32,
}

impl Engine {
    pub fn new(seed: u32) -> Self {
        Self {
            now: EngineLevel::default(),
            noise: Noise::new(seed),
            until: 0,
            set: Set::default(),
            roar: Soft::default(),
            wide: Soft::default(),
            low: Soft::default(),
            wander: Soft::default(),
            draw: Soft::default(),
            draw_cut: Cut::default(),
            air: Soft::default(),
            air_cut: Cut::default(),
            shock: Soft::default(),
            spike: 0.0,
            throb: Phase::default(),
            // Two mechs' engines are never in step.
            sub: Phase(seed as f32 * 0.37 % 1.0),
            growl: Phase(seed as f32 * 0.61 % 1.0),
            growl_edge: Phase::default(),
            whine: Phase::default(),
            whine_edge: Phase::default(),
            tremor: Phase::default(),
        }
    }

    /// The next sample, on the way to `target`: the middle, and what is added on the left and taken
    /// off on the right. Fire has width, and the engines are a pair.
    pub fn next(&mut self, target: &EngineLevel, rate: f32) -> [f32; 2] {
        if self.until == 0 {
            self.until = EVERY;
            self.follow(target, rate);
        }
        self.until -= 1;
        let set = &self.set;
        let noise = &mut self.noise;
        // Fire is never steady: it rolls slowly and flutters fast.
        let roll = 1.0 + 9.0 * self.wander.run(noise.next(), share_of(11.0, rate));
        let flutter = roll * (1.0 + 0.16 * self.throb.sine(23.0, rate));
        let roar = self.roar.run(noise.next(), set.roar_share) * set.roar * flutter;
        let low = self.low.run(noise.next(), share_of(85.0, rate)) * set.low * roll;
        let sub = self.sub.sine(set.sub_pitch, rate) * set.sub * flutter;
        let push = self.growl_edge.sine(set.growl_pitch * 0.5, rate) * 0.3;
        let growl = self.growl.bent(set.growl_pitch, push, rate) * set.growl * flutter;
        // Winding up: a turbine's note and the air it draws, shaking harder as it fills.
        let tremor = 1.0 - set.tremor * (0.5 + 0.5 * self.tremor.sine(17.0 + 9.0 * set.tremor, rate));
        let bend = self.whine_edge.sine(set.whine_pitch * 1.498, rate) * set.whine_edge;
        let whine = self.whine.bent(set.whine_pitch, bend, rate) * set.whine * tremor;
        let draw = self.draw_cut.run(self.draw.run(noise.next(), set.draw_share), set.draw_cut) * set.draw * tremor;
        // The crackle of a jet far past what the air can carry.
        if noise.next() * 0.5 + 0.5 < set.shock_chance {
            self.spike = noise.between(0.4, 1.0);
        }
        self.spike *= 0.991;
        let shock = self.shock.run(self.spike * (0.6 + 0.4 * noise.next()), 0.3) * set.shock;
        let air = self.air_cut.run(self.air.run(noise.next(), set.air_share), share_of(300.0, rate)) * set.air * roll;
        let wide = self.wide.run(noise.next(), set.roar_share) * set.roar * flutter * 0.7;
        [(roar + low + sub + growl + whine + draw + shock + air) * 0.5, wide * 0.5]
    }

    fn follow(&mut self, target: &EngineLevel, rate: f32) {
        let rate = rate / EVERY as f32;
        let toward = |now: &mut f32, target: f32, up: f32, down: f32| {
            let seconds = if target > *now { up } else { down };
            *now += (target - *now) * fade(seconds, rate);
        };
        let now = &mut self.now;
        // They bite at once and wind down slowly, as heavy things do.
        toward(&mut now.idle, target.idle, 0.3, 0.3);
        toward(&mut now.burn, target.burn, 0.05, 0.22);
        toward(&mut now.lift, target.lift, 0.07, 0.2);
        toward(&mut now.charge, target.charge, 0.04, 0.05);
        toward(&mut now.after, target.after, 0.03, 0.4);
        toward(&mut now.air, target.air, 0.15, 0.3);
        let now = self.now;
        let rate = rate * EVERY as f32;
        let fire = (now.burn + 0.6 * now.lift).min(1.2);
        let cutoff = 260.0 + 900.0 * fire + 2_600.0 * now.after;
        // Darker noise is quieter, so it is brought back up.
        let even = (9_000.0 / cutoff).sqrt();
        let draw = 350.0 + 3_600.0 * now.charge * now.charge;
        self.set = Set {
            roar: even * (0.29 * fire + 1.1 * now.after),
            roar_share: share(cutoff, rate),
            low: 0.35 * now.idle + 2.4 * fire + 7.5 * now.after + 6.5 * now.charge * now.charge,
            sub: 0.02 * now.idle + 0.12 * fire + 0.5 * now.after + 0.44 * now.charge * now.charge,
            sub_pitch: 34.0 + 7.0 * fire + 9.0 * now.after + 12.0 * now.charge,
            growl: 0.03 * now.idle + 0.1 * fire + 0.3 * now.after,
            growl_pitch: 58.0 + 22.0 * fire + 34.0 * now.after + 10.0 * now.lift,
            whine: 0.012 * now.idle + 0.02 * now.lift + 0.38 * now.charge.powf(1.3),
            whine_pitch: 120.0 + 60.0 * now.lift + 60.0 * fire + 560.0 * now.charge.powf(1.6),
            whine_edge: 0.05 + 0.2 * now.charge,
            draw: (9_000.0 / draw).sqrt() * 0.6 * now.charge,
            draw_share: share(draw, rate),
            draw_cut: share(draw * 0.35, rate),
            tremor: 0.55 * now.charge * now.charge,
            air: 1.1 * now.air * now.air,
            air_share: share(500.0 + 1_400.0 * now.air, rate),
            shock: 1.5 * now.after,
            shock_chance: 160.0 / rate * now.after,
        };
    }
}

/// [`share`] for low pitches that never move, near enough and without the cost.
fn share_of(cutoff: f32, rate: f32) -> f32 {
    std::f32::consts::TAU * cutoff / rate
}
