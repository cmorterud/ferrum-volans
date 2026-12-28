//! The light of the two ready-made mechs with a gun in both hands. Marlin's rifle: a needle of light that is there at once
//! and gone in a blink, and longer and brighter from a steady one. Groundswell's cannon: a slow, heavy ball of light, wider
//! than a mech is tall, that drags the air along behind it.

use crate::combat::{Paint, Quads};
use crate::sim::vec3;
use bevy::prelude::*;
use mech_sim::{Mech, Rig, Slot, Weapon, World};
use std::f32::consts::TAU;

/// Seconds that a needle takes to go out, and one from a steady rifle.
const BLINK: f32 = 0.3;
const LINGERS: f32 = 0.55;
/// Half as wide as the blast of a full cannon is where the simulation has it.
const HALF: f32 = 11.0;
/// Metres it flies until it is as wide as that: at the muzzle it is no wider than the gun can let out.
const SWELLS: f32 = 45.0;

/// One shot of a rifle.
pub struct Needle {
    pub from: Vec3,
    pub to: Vec3,
    pub owner: usize,
    pub born: f32,
    pub sharp: bool,
}

impl Needle {
    pub fn lasts(&self) -> f32 {
        if self.sharp { LINGERS } else { BLINK }
    }
}

/// How large the blast with this number is next to a whole one, and 1 for all that is none.
pub fn share(world: &World, id: u32) -> f32 {
    let shot = world.projectiles.iter().rev().find(|shot| shot.id == id);
    shot.filter(|shot| shot.weapon == Weapon::Swell).map_or(1.0, |shot| shot.swelled().to_num())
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

/// The blast in flight. `flown` is how far it has come, and `share` how large it is next to a whole one.
#[expect(clippy::too_many_arguments, reason = "all of it is what a shot looks like")]
pub fn draw_blast(at: Vec3, way: Vec3, flown: f32, share: f32, hot: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    let half = HALF * share * (0.3 + 0.7 * (flown / SWELLS).min(1.0));
    let (right, up) = way.any_orthonormal_pair();
    let (color, white) = (hot.extend(1.0), (hot * 0.3 + 5.0).extend(1.0));
    let tail = |most: f32| at - way * flown.min(most * share);
    glow.stripe(tail(230.0), at + way * half * 0.9, (half * 0.5, half * 1.6), (0.05, 0.85), view, (color * 0.12, color * 0.8));
    glow.stripe(tail(170.0), at + way * half * 0.6, (half * 0.3, half * 0.95), (0.05, 0.85), view, (color * 0.35, color * 1.4));
    glow.stripe(tail(80.0), at + way * half * 0.3, (half * 0.08, half * 0.42), (0.1, 0.85), view, (color * 0.5, white * 0.7));
    // It has an edge, or nobody could tell how far aside is far enough.
    let shiver = 1.0 + 0.04 * (now * 71.0).sin();
    glow.ring(at, (*view.right(), *view.up()), half * shiver, half * 0.08, (hot + 0.4).extend(1.0));
    glow.spot(at, half * 2.4, view, color * 0.3);
    glow.spot(at, half * 1.4, view, color * 1.5);
    glow.spot(at, half * 0.8, view, white * 0.8);
    // Bands that are wound round it and run back along the tail.
    for band in 0..3 {
        let start = now * 9.0 + band as f32 * TAU / 3.0;
        let point = |step: i32| -> (Vec3, f32, Paint) {
            let back = step as f32 / 14.0;
            let (sin, cos) = (start + back * 5.0).sin_cos();
            let out = half * (1.02 - 0.55 * back);
            let place = at - way * (back * 90.0 * share).min(flown) + (right * cos + up * sin) * out;
            (place, half * 0.13 * (1.0 - 0.7 * back), (hot * 0.9 + 0.4).extend(1.0) * (1.0 - back))
        };
        glow.band(&(0..=14).map(point).collect::<Vec<_>>(), 0.0, view);
    }
}

/// How far the burst of a blast reaches, next to that of a plain plasma bolt.
pub fn burst(world: &World, by: usize, share: f32) -> f32 {
    if !world.is_mech(by) {
        return share;
    }
    world.rig(by).weapons[Slot::RightHand.mount()].swell_blast.to_num::<f32>() / crate::plasma::PLAIN * share
}

/// Which way the gun in both its hands points.
pub fn ahead(world: &World, index: usize) -> Vec3 {
    let mech = &world.mechs[index];
    (vec3(world.points_at(index, Slot::RightHand.mount())) - vec3(mech.muzzle(Slot::RightHand))).normalize_or(Vec3::NEG_Z)
}
