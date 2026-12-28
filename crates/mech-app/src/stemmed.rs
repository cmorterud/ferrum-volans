//! What it looks like when a shield stops something. A beam spreads out over the face of it in tongues of light that run to its
//! edges, for as long as it burns there. A shot does the same for a moment. One that is far wider than the shield is torn into
//! streams that go on round it, and leaves whoever is right behind it in a lee.

use crate::combat::Quads;
use bevy::prelude::*;
use std::f32::consts::TAU;

/// The faces of all of them bend back this much.
const BENDS: f32 = 11.0;

/// Something that runs into a shield right now.
pub struct Contact {
    pub at: Vec3,
    /// The way it goes.
    pub way: Vec3,
    /// Half as wide as what runs into it, and as the shield.
    pub half: f32,
    pub wide: f32,
    pub hot: Vec3,
    /// What the shield itself glows with.
    pub shield: Vec3,
    /// From 1 down to 0 as it ends.
    pub left: f32,
    /// Whether whoever looks stands behind that shield and has to see past it.
    pub mine: bool,
}

pub fn splash(contact: &Contact, now: f32, view: &Transform, glow: &mut Quads) {
    let Contact { at, way, half, wide, hot, shield, left, mine } = *contact;
    if left <= 0.01 {
        return;
    }
    let (right, up) = way.any_orthonormal_pair();
    // A strong one gets to the edges and over them.
    let reach = (3.5 + half * 2.6).min(wide * 1.6).max(3.5);
    let strong = left * if mine { 0.8 } else { 1.0 };
    let on = |out: Vec3, far: f32| {
        // Off the face at first, and past the edge it is swept along with what goes by.
        let past = (far - wide).max(0.0);
        at + out * far + way * (far * far / (2.0 * BENDS) + past * 0.8 - 0.8)
    };
    let flicker = 1.0 + 0.12 * (now * 190.0).sin();
    let white = hot * 0.35 + Vec3::splat(4.5);
    let hits = half.min(wide * 0.55);
    glow.spot(at - way * 0.8, (hits * 2.5 + 2.6) * flicker, view, (hot * 0.6).extend(1.0) * strong);
    glow.spot(at - way * 0.8, (hits * 0.9 + 1.0) * flicker, view, (white * 0.6).extend(1.0) * strong);
    let tongues = if half > 2.0 { 17 } else { 11 };
    for tongue in 0..tongues {
        let seed = tongue as f32 * 2.399;
        // Each licks out, goes and comes again somewhere else.
        let beat = now * (6.5 + 2.0 * (seed * 3.7).sin()) + seed;
        let (turn, age) = (beat.floor(), beat.fract());
        let (sin, cos) = (tongue as f32 / tongues as f32 * TAU + 0.5 * (turn * 12.9 + seed).sin()).sin_cos();
        let out = right * cos + up * sin;
        let long = reach * (0.7 + 0.45 * (turn * 7.1 + seed * 5.3).sin().abs());
        let front = 0.3 + 0.7 * (age * 2.2).min(1.0);
        let fades = (1.0 - age).sqrt();
        const STEPS: usize = 5;
        let line: [(Vec3, f32, Vec4); STEPS + 1] = std::array::from_fn(|step| {
            let share = step as f32 / STEPS as f32;
            let thick = (0.5 + hits * 0.42) * (1.0 - share * 0.85);
            let color = white.lerp(hot * 1.3, share.sqrt()) * (1.0 - share * share);
            (on(out, long * front * share), thick, color.extend(1.0) * strong * fades)
        });
        glow.band(&line, 0.25, view);
    }
    // Waves of its own light run out over the shield from there.
    for wave in 0..2 {
        let age = (now * 3.4 + wave as f32 * 0.5).fract();
        let far = reach * (0.2 + 1.0 * age);
        let color = (shield * 0.7 + hot * 0.25).extend(1.0) * strong * (1.0 - age);
        glow.ring(on(Vec3::ZERO, far), (right, up), far, 0.14 + 0.05 * half, color);
    }
}

/// A shot that a shield has just stopped, for so many seconds.
pub const SHOT: f32 = 0.26;

/// The same for something that is over at once, `age` seconds ago.
pub fn burst(contact: &Contact, age: f32, view: &Transform, glow: &mut Quads) {
    let Contact { at, way, half, wide, hot, shield, left, mine } = *contact;
    let old = (age / SHOT).clamp(0.0, 1.0);
    let strong = left * (1.0 - old * old) * if mine { 0.85 } else { 1.0 };
    if strong <= 0.01 {
        return;
    }
    let (right, up) = way.any_orthonormal_pair();
    // Far enough that a mech's own back doesn't hide it.
    let reach = (2.6 + half * 3.6).min(wide * 1.3);
    let far = reach * (1.0 - (1.0 - old).powi(3));
    let at = at - way * 0.5;
    glow.spot(at, (half * 1.6 + 1.6) * (1.6 - old), view, (hot * 0.6 + 0.8).extend(1.0) * strong);
    glow.spot(at, (half * 0.8 + 0.6) * (1.4 - old), view, (hot * 0.4 + 3.0).extend(1.0) * strong);
    for tongue in 0..7 {
        let (sin, cos) = (tongue as f32 / 7.0 * TAU + (at.x + at.y * 3.0) * 1.7).sin_cos();
        let out = (right * cos + up * sin) * (0.75 + 0.35 * (tongue as f32 * 2.3 + at.z).sin());
        let to = at + out * far + way * (far * far / (2.0 * BENDS));
        let from = at.lerp(to, old * 0.7);
        let color = (hot * 1.1 + 2.0).extend(1.0) * strong;
        glow.stripe(from, to, (0.35 + half * 0.4, 0.12), (0.5, 0.8), view, (color, color * 0.35));
    }
    glow.ring(
        at + way * (far * far / (2.0 * BENDS)),
        (right, up),
        far,
        0.15 + 0.12 * half,
        (shield + hot * 0.3).extend(1.0) * strong,
    );
}

/// What a beam that is wider than a shield goes round.
#[derive(Clone, Copy, Debug)]
pub struct Parts {
    /// How far along it that is.
    pub along: f32,
    /// From the middle of the beam to the middle of the shield, across.
    pub off: Vec3,
    /// Half as wide as what stays free behind it.
    pub half: f32,
}

/// How many streams there are of it beyond a shield.
pub const STREAMS: usize = 9;

impl Parts {
    /// Where each stream runs, as steps from the middle of the beam, and half as wide as what. `whole` is half the beam's width.
    pub fn streams(&self, whole: f32, (right, up): (Vec3, Vec3)) -> ([Vec3; STREAMS], f32) {
        let half = whole * 0.36;
        let place = |stream: usize| {
            let (sin, cos) = ((stream as f32 + 0.5) / STREAMS as f32 * TAU).sin_cos();
            let from = (right * cos + up * sin) * whole * 0.68;
            let gap = from - self.off;
            let least = self.half + half * 0.85;
            self.off + gap.normalize_or(up) * gap.length().max(least)
        };
        (std::array::from_fn(place), half)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_stream_runs_through_the_lee() {
        for off in [Vec3::ZERO, Vec3::X * 7.0, Vec3::new(-9.0, 3.0, 0.0)] {
            let parts = Parts { along: 60.0, off, half: 9.0 };
            let (streams, half) = parts.streams(15.4, (Vec3::X, Vec3::Y));
            for at in streams {
                assert!(at.distance(off) > 9.0 + half * 0.8, "{at}");
                assert!(at.length() < 40.0);
            }
        }
    }

    #[test]
    fn every_contact_can_be_drawn_from_both_sides() {
        for behind in [-40.0, 40.0] {
            for half in [0.3, 2.0, 5.5, 15.0] {
                let view = Transform::from_xyz(3.0, 14.0, behind).looking_at(Vec3::Y * 10.0, Vec3::Y);
                let contact = Contact {
                    at: Vec3::Y * 10.0,
                    way: Vec3::NEG_Z,
                    half,
                    wide: 9.0,
                    hot: Vec3::new(4.0, 2.0, 1.0),
                    shield: Vec3::new(1.0, 2.0, 4.0),
                    left: 1.0,
                    mine: behind < 0.0,
                };
                let mut glow = Quads::default();
                splash(&contact, 3.0, &view, &mut glow);
                assert!(glow.sound() && (20..260).contains(&glow.len()), "{}", glow.len());
                let mut glow = Quads::default();
                burst(&contact, 0.1, &view, &mut glow);
                assert!(glow.sound() && (5..90).contains(&glow.len()), "{}", glow.len());
            }
        }
    }
}
