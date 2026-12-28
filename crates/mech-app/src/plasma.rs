//! How plasma looks from its first glow to its burst. The glow is the warning, so it can be told apart from every other
//! gun's from across an arena, and the burst is as wide as what it does.

use crate::combat::Quads;
use bevy::prelude::*;
use mech_art::fx::{Dice, Fx, Kind, Puff};
use mech_sim::{Slot, World};

/// Metres that the burst of a plain one reaches.
pub const PLAIN: f32 = 16.0;
/// Seconds that a bolt's wake takes to fade.
pub const WAKE: f32 = 0.3;

/// How large the shots of the gun at this mount are, next to a plain one, by how far they burst.
pub fn size(world: &World, unit: usize, mount: usize) -> f32 {
    let own = match world.light_arms(unit) {
        Some(arms) => arms,
        None if !world.is_mech(unit) => return 1.0,
        None => &world.rig(unit).weapons[mount.min(Slot::MOUNTS.len() - 1)],
    };
    (own.plasma_blast.to_num::<f32>() / PLAIN).clamp(0.5, 4.0)
}

/// It gathers in the muzzle: a wide, thin cloud that is pressed into a hard bright point, with rays that are drawn in
/// from all round. `full` goes from 0 to 1, when it leaves.
pub fn gathers(at: Vec3, full: f32, size: f32, color: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    let size = size.sqrt();
    let cloud = size * (17.0 - 11.0 * full * full);
    glow.spot(at, cloud, view, color.extend(1.0) * (0.12 + 0.45 * full));
    glow.spot(at, size * (1.5 + 4.5 * full), view, color.extend(1.0) * (0.5 + full));
    // Just before it goes it is white and flickers.
    let set = if full > 0.8 { 1.3 + 0.3 * (now * 130.0).sin() } else { 1.0 };
    glow.spot(at, size * (0.6 + 2.2 * full) * set, view, (color * 0.4 + 3.2).extend(1.0));
    for ray in 0..7 {
        // Each starts over as soon as it has gone in.
        let turn = ray as f32 * 2.4;
        let inward = (now * 4.0 + ray as f32 * 0.37).fract();
        let way = Vec3::new(turn.sin(), (turn * 1.7).cos(), (turn * 0.6).sin()).normalize_or(Vec3::Y);
        let far = cloud * 1.1 * (1.0 - inward);
        let bright = color.extend(1.0) * (0.3 + full) * inward;
        glow.stripe(at + way * (far + 5.0 * size), at + way * far, (0.1, 0.45 * size), (0.1, 0.8), view, (bright * 0.1, bright));
    }
}

/// The bolt in flight: a long hard lance with a head as wide as it strikes. `flown` is how far it has come.
pub fn bolt(at: Vec3, way: Vec3, flown: f32, size: f32, color: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    let half = size.sqrt();
    let (tail, long) = (at - way * flown.min(58.0 * half), at - way * flown.min(34.0 * half));
    let (color, white) = (color.extend(1.0), Vec3::splat(5.0).extend(1.0));
    let pulse = 1.0 + 0.12 * (now * 90.0).sin();
    glow.stripe(tail, at + way * 5.0 * half, (0.8 * half, 6.0 * half), (0.1, 0.85), view, (color * 0.15, color));
    glow.stripe(long, at + way * 3.0 * half, (0.4 * half, 2.6 * half), (0.2, 0.85), view, (color * 0.4, white));
    glow.spot(at, 10.0 * half * pulse, view, color * 0.7);
    glow.spot(at, 3.6 * half, view, white);
}

/// Where it lands: a flash, a shell of light that goes out as far as it does harm, and lumps that are flung out with it.
pub fn bursts(fx: &mut Fx, at: Vec3, out: Vec3, size: f32, tint: Vec3, dice: &mut Dice) {
    let reach = PLAIN * size;
    let base = Puff {
        kind: Kind::Glow,
        born: fx.now,
        life: 0.2,
        at: at + out,
        velocity: Vec3::ZERO,
        drag: 0.0,
        size: Vec2::new(reach * 1.3, reach * 0.5),
        color: tint * 0.9 + 0.5,
        hide: 0.0,
        seed: dice.unit(),
        weight: 0.0,
    };
    fx.puff(base);
    fx.puff(Puff { life: 0.32, size: Vec2::new(reach * 0.5, reach * 0.15), color: tint * 0.6 + 2.6, ..base });
    // One along whatever it struck, and one that faces no way in particular.
    for (way, life) in [(out, 0.38), (dice.ball().normalize_or(Vec3::Y), 0.3)] {
        let size = Vec2::new(reach * 0.15, reach);
        fx.puff(Puff { kind: Kind::Ring, life, velocity: way, size, color: tint * 0.8, seed: dice.unit(), ..base });
    }
    for _ in 0..(12.0 * size.min(2.0)) as u32 {
        let mut way = dice.ball().normalize_or(out);
        if way.dot(out) < 0.0 {
            way = -way;
        }
        let life = dice.range(0.3, 0.55);
        fx.puff(Puff {
            life,
            velocity: way * reach * dice.range(2.6, 4.4),
            drag: 3.4,
            size: Vec2::new(0.17, 0.03) * reach,
            color: tint * dice.range(0.8, 1.5) + 0.4,
            weight: 9.0,
            seed: dice.unit(),
            ..base
        });
    }
}
