//! The light of the two ready-made mechs with a gun in both hands. Marlin's rifle: a needle of light that is there at once
//! and gone in a blink, and longer and brighter from a steady one. Groundswell's cannon: what gathers in front of it. Its beam
//! is in river.rs.

use crate::combat::Quads;
use crate::sim::vec3;
use bevy::prelude::*;
use mech_art::aim::Burn;
use mech_sim::{Mech, Rig, Slot, Weapon, World};
use std::f32::consts::TAU;

/// Seconds that a needle takes to go out, and one from a steady rifle.
const BLINK: f32 = 0.3;
const LINGERS: f32 = 0.55;

/// One shot of a rifle.
pub struct Needle {
    pub from: Vec3,
    pub to: Vec3,
    /// Where it went in the simulation. What is drawn leaves the drawn barrel for the same place.
    pub shot: Burn,
    pub owner: usize,
    pub born: f32,
    pub sharp: bool,
}

impl Needle {
    pub fn lasts(&self) -> f32 {
        if self.sharp { LINGERS } else { BLINK }
    }
}

/// How full the cannon in both its hands is, or how near the shot of its rifle, and which of them it is.
pub fn gathers(mech: &Mech, rig: &Rig) -> Option<(Weapon, f32)> {
    if let Some(full) = mech.swelling(rig) {
        return Some((Weapon::Swell, full.to_num()));
    }
    let hand = Slot::RightHand.mount();
    let (windup, own) = (mech.weapons[hand].windup, &rig.weapons[hand]);
    (mech.loadout.weapon(Slot::RightHand) == Weapon::Rifle && windup > 0).then(|| {
        let whole = own.rifle_windup.to_num::<f32>() * mech_sim::TICKS_PER_SECOND as f32;
        (Weapon::Rifle, 1.0 - (f32::from(windup) / whole.max(1.0)).min(1.0))
    })
}

/// A white wire in a colored sheath. As it goes out the sheath comes apart into two threads that drift away from it.
pub fn draw_needle(needle: &Needle, now: f32, hot: Vec3, view: &Transform, glow: &mut Quads) {
    let old = ((now - needle.born) / needle.lasts()).clamp(0.0, 1.0);
    let long = needle.from.distance(needle.to);
    let way = (needle.to - needle.from) / long.max(0.01);
    let (right, up) = way.any_orthonormal_pair();
    let left = (1.0 - old).powi(2);
    let bold = if needle.sharp { 1.5 } else { 1.0 };
    // Close together by the gun, where it is seen from nearby.
    let places: Vec<f32> = (0..28).map(|step| long * (step as f32 / 27.0).powi(2)).collect();
    let line = |half: f32, color: Vec3| {
        let point = |at: &f32| {
            let place = needle.from + way * *at;
            (place, (half * bold * left).max(view.translation.distance(place) * 0.0011), color.extend(1.0) * left)
        };
        places.iter().map(point).collect::<Vec<_>>()
    };
    glow.band(&line(2.3, hot * 0.7), 0.7, view);
    glow.band(&line(0.6, hot * 0.35 + 6.0), 1.0, view);
    let wound = (now - needle.born) * 7.0;
    for side in if needle.sharp { &[0.0, 0.5][..] } else { &[0.0][..] } {
        let thread = |step: i32| {
            let at = (step as f32 * 7.0).min(long);
            let (sin, cos) = (at * 0.075 + wound + side * TAU).sin_cos();
            let fades = (1.0 - at / 420.0).max(0.0) * (1.0 - old) * (old * 6.0).min(1.0);
            let place = needle.from + way * at + (right * cos + up * sin) * (0.8 + 2.6 * old) * bold;
            (place, 0.22 * bold, (hot * 0.8).extend(1.0) * fades)
        };
        glow.band(&(0..60).map(thread).collect::<Vec<_>>(), 0.0, view);
    }
    glow.spot(needle.from, 6.0 * bold, view, hot.extend(1.0) * left);
    glow.spot(needle.from, 2.4 * bold, view, Vec4::splat(6.0) * left);
    glow.spot(needle.to, 7.0 * bold, view, hot.extend(1.0) * left);
    glow.spot(needle.to, 2.6 * bold, view, Vec4::splat(6.0) * left);
}

/// The line that a rifle is about to shoot along. It is a faint thread for as long as it follows its target. Once it stands
/// still it is bright, and two more close in on it from both sides, which meet as the shot goes: whoever is on it has until
/// then to leave. `nears` is how much of that time is over, or nothing before it.
pub fn draw_sight((from, to): (Vec3, Vec3), nears: Option<f32>, hot: Vec3, view: &Transform, glow: &mut Quads) {
    /// How far off those two begin, in metres.
    const APART: f32 = 9.0;
    let aside = (to - from).cross(view.translation - from).normalize_or(Vec3::X);
    // `least` is how thin it may look from far away.
    let line = |off: f32, half: f32, least: f32, color: Vec3| {
        let point = |step: i32| {
            // Close together by the gun, where it is seen from nearby.
            let share = (step as f32 / 27.0).powi(2);
            // They leave the barrel together.
            let at = from.lerp(to, share) + aside * off * (share * 40.0).min(1.0);
            (at, half.max(view.translation.distance(at) * least), color.extend(1.0))
        };
        (0..28).map(point).collect::<Vec<_>>()
    };
    let Some(nears) = nears else {
        glow.band(&line(0.0, 0.12, 0.0009, hot * 0.4), 0.4, view);
        return;
    };
    glow.band(&line(0.0, 0.9, 0.0028, hot * (0.35 + 0.35 * nears)), 0.4, view);
    glow.band(&line(0.0, 0.25, 0.0012, hot * 0.6 + 2.0), 0.8, view);
    for side in [-1.0, 1.0] {
        glow.band(&line(side * APART * (1.0 - nears), 0.16, 0.001, hot * (0.4 + 0.6 * nears)), 0.4, view);
    }
}

/// What gathers in front of the cannon: rings of light that are drawn in to its bore one after another, and a hard point in
/// the middle that swells until it is let go.
pub fn draw_gathering(at: Vec3, ahead: Vec3, full: f32, hot: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    let (right, up) = ahead.any_orthonormal_pair();
    let brimming = full >= 1.0;
    let throb = if brimming { 1.0 + 0.14 * (now * 34.0).sin() } else { 1.0 };
    let color = hot.extend(1.0);
    for ring in 0..3 {
        let inward = (now * (1.1 + 1.6 * full) + ring as f32 / 3.0).fract();
        let shows = inward * (1.0 - inward) * 4.0 * (0.25 + 0.75 * full);
        let wide = 1.0 + (3.0 + 4.0 * full) * (1.0 - inward);
        glow.ring(at + ahead * (1.0 + 9.0 * (1.0 - inward)), (right, up), wide, 0.22 + 0.25 * full, color * shows * 0.8);
    }
    let middle = at + ahead * (0.6 + 1.2 * full);
    glow.spot(middle, (2.0 + 6.0 * full) * throb, view, color * (0.2 + 0.5 * full));
    glow.spot(middle, (0.7 + 2.0 * full) * throb, view, (hot * 0.4 + 4.0).extend(1.0));
}

/// Which way the gun in both its hands points.
pub fn ahead(world: &World, index: usize) -> Vec3 {
    let mech = &world.mechs[index];
    (vec3(world.points_at(index, Slot::RightHand.mount())) - vec3(mech.muzzle(Slot::RightHand))).normalize_or(Vec3::NEG_Z)
}
