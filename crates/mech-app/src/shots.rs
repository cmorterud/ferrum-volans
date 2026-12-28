//! How a shot looks in flight: the slug or the bolt or the missile itself, and what it leaves in the air behind it.
//!
//! All of it goes into the two meshes of `combat.rs`. A shot is seen from behind by whoever fired it and from ahead
//! by whoever it comes for, so whatever says how heavy it is has to show from both.

use crate::combat::{POWDER, Paint, Quads, Side, Trail};
use crate::long_guns;
use crate::plasma;
use bevy::prelude::*;
use mech_sim::{Projectile, Slot, Weapon, World};

/// Iron that has just left a barrel.
const WHITE_HOT: Vec3 = Vec3::new(9.0, 6.8, 4.2);
/// Air that is pressed together until it shows.
const PRESSED: Vec3 = Vec3::new(0.75, 0.85, 1.0);
/// What the readouts warn of a missile with, only as bright as a lamp.
const ALARM: Vec3 = Vec3::new(7.0, 0.7, 0.35);

/// A shot as this frame shows it.
pub struct Flying<'a> {
    pub shot: &'a Projectile,
    /// What it looks like, which is not always what it is.
    pub weapon: Weapon,
    pub at: Vec3,
    pub way: Vec3,
    /// How far it has come.
    pub long: f32,
    pub might: f32,
    pub now: f32,
    /// Seconds since it committed, if it has, and whether it is after whoever looks on.
    pub committed: Option<f32>,
    pub for_you: bool,
}

/// Seconds that what a shot leaves behind takes to fade.
pub fn trail_life(weapon: Weapon) -> f32 {
    match weapon {
        Weapon::Cannon => 0.4,
        Weapon::Missile => 1.1,
        Weapon::Plasma => plasma::WAKE,
        Weapon::Rotary | Weapon::Scatter => 0.32,
        Weapon::Slug => 0.45,
        Weapon::Shell | Weapon::Cluster => 1.0,
        Weapon::Rocket => 0.8,
        Weapon::Mortar => 1.0,
        Weapon::Bomblet => 0.5,
        Weapon::Drone => 0.09,
        Weapon::Ward => 0.3,
        Weapon::Spear => 0.24,
        Weapon::Quill => 0.2,
        Weapon::Swell => 0.65,
        // Nothing of it flies.
        Weapon::Beam
        | Weapon::Coil
        | Weapon::Twin
        | Weapon::Rail
        | Weapon::Arc
        | Weapon::Fan
        | Weapon::Hammer
        | Weapon::Greatsword
        | Weapon::Downpour
        | Weapon::Sting
        | Weapon::Crescent
        | Weapon::Harpoon
        | Weapon::Lure
        | Weapon::Bare
        | Weapon::Guard
        | Weapon::Rifle
        | Weapon::Brace
        | Weapon::Blade => 0.0,
    }
}

/// How much larger a shot is than the usual one of its kind, by the damage that it does: one of six great missiles
/// is no match for one of thirty-two small ones, and has to look it.
pub fn might(world: &World, owner: usize, mount: usize, weapon: Weapon) -> f32 {
    let usual = &world.tuning;
    let own = match world.light_arms(owner) {
        // Rockets are what they are.
        Some(_) if weapon == Weapon::Missile => return 1.0,
        Some(arms) => arms,
        None if !world.is_mech(owner) => return 1.0,
        None => &world.rig(owner).weapons[mount.min(Slot::MOUNTS.len() - 1)],
    };
    let (own, usual) = match weapon {
        Weapon::Missile => (own.missile_damage, usual.missile_damage),
        Weapon::Rocket => (own.volley_damage, usual.volley_damage),
        Weapon::Plasma => return plasma::size(world, owner, mount),
        Weapon::Rotary => (own.rotary_damage, usual.rotary_damage),
        Weapon::Scatter => (own.scatter_damage, usual.scatter_damage),
        Weapon::Shell => (own.shell_damage, usual.shell_damage),
        _ => return 1.0,
    };
    (own.to_num::<f32>() / usual.to_num::<f32>().max(1.0)).sqrt().clamp(0.75, 1.7)
}

/// The color and the strength of the light that a shot throws on what it passes, in lumens.
pub fn lights(weapon: Weapon, colors: &Side, might: f32) -> (Vec3, f32) {
    let (color, strength) = match weapon {
        Weapon::Plasma => (colors.plasma, 3.0e7),
        Weapon::Cannon => (colors.hot, 2.2e7),
        Weapon::Swell => (colors.hot, 1.1e8),
        Weapon::Shell | Weapon::Cluster => (POWDER, 2.0e7),
        Weapon::Mortar => (POWDER, 4.0e7),
        Weapon::Missile | Weapon::Rocket => (POWDER, 5.0e6),
        Weapon::Slug => (POWDER, 9.0e6),
        Weapon::Spear => (colors.hot, 1.2e7),
        _ => (Vec3::ONE, 0.0),
    };
    (color, strength * might)
}

/// The shot itself.
pub fn draw(one: &Flying, colors: &Side, view: &Transform, glow: &mut Quads, smoke: &mut Quads) {
    let Flying { shot, at, way, long, might, now, .. } = *one;
    let tail = |most: f32| at - way * long.min(most);
    // However far away, it never gets thinner than about a pixel.
    let seen = view.translation.distance(at) * 0.0011;
    let paint = |color: Vec3, bright: f32| (color * bright).extend(1.0);
    match one.weapon {
        // One of many.
        Weapon::Cannon if shot.weapon == Weapon::Scatter => {
            let (hot, white) = (colors.hot.extend(1.0), Vec3::splat(5.0).extend(1.0));
            glow.stripe(tail(26.0), at + way * 2.5, (0.5, 2.9), (0.2, 0.8), view, (hot * 0.3, hot));
            glow.stripe(tail(20.0), at + way * 1.4, (0.2, 1.1), (0.3, 0.8), view, (white * 0.3, white));
            glow.spot(at, 3.6, view, hot * 0.8);
        }
        Weapon::Cannon => {
            let (hot, white) = (colors.hot.extend(1.0), Vec3::splat(5.0).extend(1.0));
            glow.stripe(tail(46.0), at + way * 4.0, (1.2, 5.0), (0.2, 0.8), view, (hot * 0.4, hot));
            glow.stripe(tail(46.0), at + way * 2.0, (0.5, 1.9), (0.3, 0.8), view, (white * 0.3, white));
            glow.spot(at, 7.0, view, hot);
        }
        Weapon::Missile | Weapon::Rocket => {
            // A pale dart with a flame much longer than itself. It flares when it commits.
            let flare = if shot.committed { 1.6 } else { 1.0 } * might;
            let flicker = 1.0 + 0.25 * (shot.id as f32 * 2.4 + now * 83.0).sin();
            let tail = at - way * 2.2 * might;
            let ends = (Vec4::splat(0.9), Vec4::splat(1.0));
            smoke.stripe(tail, at + way * 2.2 * might, (0.7 * might, 0.5 * might), (0.35, 0.75), view, ends);
            let fire = colors.hot * 0.12 + Vec3::new(2.6, 0.95, 0.22);
            let flame = |long: f32| tail - way * long * flare * flicker;
            let wide = (1.35 * flare).max(seen);
            glow.stripe(flame(14.0), tail + way, (0.15, wide), (0.1, 0.75), view, (paint(fire, 0.05), paint(fire, 0.62)));
            // The root of it is white, and the gas stands in knots behind that.
            let root = (paint(fire, 0.3), paint(WHITE_HOT, 0.8));
            glow.stripe(flame(4.5), tail + way, (0.1, wide * 0.42), (0.2, 0.8), view, root);
            for (back, bright) in [(3.4, 0.7), (6.2, 0.45), (8.8, 0.25)] {
                glow.spot(flame(back), wide * (0.95 - 0.05 * back), view, paint(WHITE_HOT, 0.3 * bright));
            }
            glow.spot(tail, 3.0 * flare, view, paint(fire, 0.4));
            if let Some(since) = one.committed {
                commit(at + way * 2.2 * might, since, one.for_you, view, glow);
            }
        }
        // A bar of white-hot iron as thick as a man, in the fire it was thrown out with.
        Weapon::Rotary | Weapon::Scatter => {
            let big = if shot.weapon == Weapon::Scatter { 1.2 } else { 1.0 } * might;
            let (wide, thin) = ((1.25 * big).max(seen * 1.6), (0.5 * big).max(seen * 0.7));
            glow.stripe(
                tail(30.0 * big),
                at + way * big,
                (0.2, wide),
                (0.15, 0.8),
                view,
                (paint(POWDER, 0.2), paint(POWDER, 1.3)),
            );
            let core = (paint(WHITE_HOT, 0.2), paint(WHITE_HOT, 1.0));
            glow.stripe(tail(13.0 * big), at + way * 1.5 * big, (0.12, thin), (0.2, 0.85), view, core);
            glow.spot(at, 2.5 * big, view, paint(POWDER, 0.9));
        }
        // A bullet: pointed steel, white-hot from behind, and a line after it as straight as a ruler.
        Weapon::Slug => {
            let foot = at - way * 1.4;
            let steel = (Vec3::new(0.34, 0.3, 0.27).extend(1.0), Vec3::new(0.62, 0.56, 0.5).extend(1.0));
            let (wide, thin) = ((0.75_f32).max(seen * 1.7), (0.34_f32).max(seen * 0.8));
            glow.stripe(tail(78.0), foot, (0.04, wide), (0.05, 0.7), view, (paint(POWDER, 0.1), paint(POWDER, 1.8)));
            glow.stripe(
                tail(40.0),
                at + way * 1.6,
                (0.03, thin),
                (0.1, 0.92),
                view,
                (paint(WHITE_HOT, 0.3), paint(WHITE_HOT, 2.6)),
            );
            smoke.stripe(foot, at + way * 3.4, (0.55, 0.05), (0.8, 0.9), view, steel);
        }
        // Heavy enough to push the air out of its way: that stands round it in a cone.
        Weapon::Shell | Weapon::Cluster => {
            let (wide, thin) = ((2.9 * might).max(seen * 2.0), (1.35 * might).max(seen));
            glow.stripe(tail(44.0), at + way * 3.0, (0.6, wide), (0.12, 0.8), view, (paint(POWDER, 0.15), paint(POWDER, 1.3)));
            let core = (paint(WHITE_HOT, 0.25), paint(WHITE_HOT, 1.2));
            glow.stripe(tail(20.0), at + way * 3.0, (0.3, thin), (0.2, 0.85), view, core);
            glow.spot(at, 7.0 * might, view, paint(POWDER, 0.75));
            glow.spot(at, 2.6 * might, view, paint(WHITE_HOT, 0.8));
            let across = way.any_orthonormal_pair();
            for (back, wide, bright) in [(-1.5, 2.2, 0.55), (4.5, 5.0, 0.3), (12.0, 8.6, 0.14)] {
                if long > back {
                    let color = paint(PRESSED + POWDER * 0.2, bright);
                    glow.ring(at - way * back, across, wide * might, 0.5 + 0.09 * back.max(0.0), color);
                }
            }
        }
        // It comes down out of the sky like a meteor.
        Weapon::Mortar => {
            let flicker = 1.0 + 0.12 * (shot.id as f32 * 3.1 + now * 71.0).sin();
            glow.stripe(
                tail(78.0),
                at + way * 5.0,
                (1.0, 6.0 * flicker),
                (0.1, 0.8),
                view,
                (paint(POWDER, 0.1), paint(POWDER, 1.2)),
            );
            let core = (paint(WHITE_HOT, 0.15), paint(WHITE_HOT, 1.1));
            glow.stripe(tail(34.0), at + way * 4.0, (0.5, 2.6), (0.2, 0.85), view, core);
            glow.spot(at, 12.0 * flicker, view, paint(POWDER, 0.6));
            glow.spot(at, 4.6, view, paint(WHITE_HOT, 0.8));
            glow.ring(at + way * 2.0, way.any_orthonormal_pair(), 6.5, 0.8, paint(PRESSED + POWDER * 0.4, 0.4));
        }
        // Burning, and flickering as it tumbles.
        Weapon::Bomblet => {
            let flicker = 1.0 + 0.3 * (shot.id as f32 * 2.6 + now * 60.0).sin();
            let hot = Vec3::new(3.4, 1.3, 0.35);
            glow.stripe(tail(12.0), at, (0.2, 1.3 * flicker), (0.1, 0.8), view, (paint(hot, 0.1), paint(hot, 1.0)));
            glow.spot(at, 3.4 * flicker, view, paint(hot, 0.7));
            glow.spot(at, 1.4, view, paint(Vec3::new(4.5, 3.4, 1.8), 1.0));
        }
        Weapon::Swell => long_guns::draw_blast(at, way, long, might, colors.hot, now, view, glow),
        Weapon::Plasma => plasma::bolt(at, way, long, might, colors.plasma, now, view, glow),
        Weapon::Drone => {
            let hot = colors.hot.extend(1.0);
            glow.stripe(tail(13.0), at + way, (0.3, 1.3), (0.2, 0.8), view, (hot * 0.3, hot));
            glow.stripe(tail(13.0), at + way, (0.1, 0.5), (0.3, 0.8), view, (hot * 0.3, Vec4::splat(4.0)));
        }
        Weapon::Spear => {
            let hot = colors.hot.extend(1.0);
            glow.stripe(tail(34.0), at + way * 5.0, (0.8, 3.2), (0.1, 0.9), view, (hot * 0.3, hot * 0.9));
            glow.stripe(tail(34.0), at + way * 4.0, (0.3, 1.0), (0.2, 0.9), view, (hot * 0.5, Vec4::splat(6.0)));
        }
        // Those have a look of their own in combat.rs, or nothing that flies.
        Weapon::Crescent
        | Weapon::Quill
        | Weapon::Ward
        | Weapon::Harpoon
        | Weapon::Beam
        | Weapon::Coil
        | Weapon::Twin
        | Weapon::Rail
        | Weapon::Arc
        | Weapon::Fan
        | Weapon::Hammer
        | Weapon::Greatsword
        | Weapon::Downpour
        | Weapon::Sting
        | Weapon::Lure
        | Weapon::Bare
        | Weapon::Guard
        | Weapon::Rifle
        | Weapon::Brace
        | Weapon::Blade => {}
    }
}

/// A missile that has committed hardly turns any more. From then on its nose burns red, and for a moment it flashes
/// like a star: get ready. [`closing_in`] says when.
fn commit(nose: Vec3, since: f32, for_you: bool, view: &Transform, glow: &mut Quads) {
    const FLASH: f32 = 0.3;
    let size = if for_you { 1.0 } else { 0.5 };
    // As large from far away as from nearby, or it would be lost among the lamps.
    let far = (view.translation.distance(nose) / 150.0).clamp(0.6, 2.0) * size;
    glow.spot(nose, 3.2 * far, view, (ALARM * 0.9).extend(1.0));
    glow.spot(nose, 1.2 * far, view, (ALARM * 0.5 + 2.5).extend(1.0));
    let left = 1.0 - since / FLASH;
    if left > 0.0 {
        let color = (ALARM * 0.4 + 5.0 * left).extend(1.0) * left;
        for (along, long) in [(view.right(), 15.0), (view.up(), 9.0)] {
            let reach = along * long * far * left.sqrt();
            glow.stripe(nose - reach, nose + reach, (0.75 * far, 0.75 * far), (0.0, 1.0), view, (color, color));
        }
        glow.spot(nose, 7.0 * far * left, view, color * 0.35);
    }
}

/// The moment to dodge: a ring that closes on whoever the missiles are after, and is shut when a dash throws off the
/// most of them. `left` is how many seconds the first has to go, once it has committed, and `bold` how thick it is.
pub fn closing_in(at: Vec3, left: f32, bold: f32, view: &Transform, glow: &mut Quads) {
    /// By `dodge_table` in `mech-sim/tests/combat.rs` a dash is best 6 to 12 ticks before the first would hit.
    const SHUT: f32 = 0.17;
    const OPENS: f32 = 0.45;
    let open = ((left - SHUT) / OPENS).clamp(0.0, 1.0);
    if bold <= 0.0 {
        return;
    }
    let color = if open > 0.0 { ALARM * (1.0 - 0.75 * open) } else { ALARM + 1.5 };
    let half = if open > 0.0 { 0.3 + 0.35 * (1.0 - open) } else { 1.0 };
    glow.ring(at, (*view.right(), *view.up()), 11.0 + 20.0 * open, half * bold, color.extend(1.0));
}

/// How a trail looks at a place that the shot passed `age` ago, from 0 for just now to 1 for gone: half its width,
/// and its color. `rough` is from -1 to 1, and different all along it.
fn cloud(trail: &Trail, colors: &Side, age: f32, rough: f32) -> (f32, Paint) {
    let left = 1.0 - age;
    // Near the engine or the shell the smoke is lit from inside.
    let lit = |fast: f32| colors.smoke + Vec3::new(3.6, 1.6, 0.5) * (-age * fast).exp();
    let might = trail.might;
    match trail.weapon {
        Weapon::Cannon => (0.3 + 1.5 * left, (colors.hot * 0.8).extend(1.0) * left * left),
        Weapon::Missile => {
            ((0.8 + 2.7 * age.sqrt()) * might * (1.0 + 0.28 * rough * age.sqrt()), lit(26.0).extend(0.52 * left.powf(1.4)))
        }
        Weapon::Rocket => (0.7 + 2.3 * age.sqrt() * (1.0 + 0.28 * rough), lit(20.0).extend(0.44 * left.powf(1.4))),
        Weapon::Plasma => ((0.8 + 1.8 * left) * might.sqrt(), (colors.plasma * 0.45).extend(1.0) * left * left),
        // The slug is gone in a moment, but the line that it tore stays for one.
        Weapon::Slug => (0.14 + 0.62 * age, lit(14.0).extend(0.4 * left * left)),
        Weapon::Rotary | Weapon::Scatter => (0.22 + 0.75 * age, lit(9.0).extend(0.17 * left * left)),
        Weapon::Shell | Weapon::Cluster => {
            ((0.9 + 2.9 * age.sqrt()) * (1.0 + 0.25 * rough * age.sqrt()), lit(14.0).extend(0.5 * left.powf(1.3)))
        }
        Weapon::Mortar => ((1.8 + 4.2 * age.sqrt()) * (1.0 + 0.25 * rough * age.sqrt()), lit(9.0).extend(0.55 * left.powf(1.2))),
        Weapon::Bomblet => (0.9 * left, Vec3::new(1.6, 0.5, 0.1).extend(1.0) * left * left),
        Weapon::Drone => (0.4 * left, (colors.hot * 0.2).extend(1.0) * left),
        Weapon::Ward => (7.0 * left, (colors.hot * 0.3).extend(1.0) * left),
        Weapon::Spear => (1.7 * left, (colors.hot * 0.5).extend(1.0) * left),
        // The air that it was pushed out of glows for as long as it takes to fall back in.
        Weapon::Swell => ((8.0 * left + 2.0) * might, (colors.hot * 0.4).extend(1.0) * left * left),
        Weapon::Quill => (0.9 * left, (colors.hot * 0.35).extend(1.0) * left * left),
        Weapon::Beam
        | Weapon::Coil
        | Weapon::Twin
        | Weapon::Rail
        | Weapon::Arc
        | Weapon::Fan
        | Weapon::Hammer
        | Weapon::Greatsword
        | Weapon::Downpour
        | Weapon::Sting
        | Weapon::Crescent
        | Weapon::Harpoon
        | Weapon::Lure
        | Weapon::Bare
        | Weapon::Guard
        | Weapon::Rifle
        | Weapon::Brace
        | Weapon::Blade => (0.0, Vec4::ZERO),
    }
}

/// What it leaves in the air.
pub fn draw_trail(trail: &Trail, colors: &Side, now: f32, view: &Transform, glow: &mut Quads, smoke: &mut Quads) {
    let life = trail_life(trail.weapon);
    // How old each end of a piece is, 0 new to 1 gone. Points from the tick still being drawn
    // toward are in the future, and wait.
    let age = |when: f32| ((now - when) / life).clamp(0.0, 1.0);
    let look = |when: f32| cloud(trail, colors, age(when), (when * 71.0 + trail.id as f32 * 1.9).sin());
    let mut line: Vec<(Vec3, f32, Paint)> = Vec::with_capacity(trail.points.len());
    for (index, &(at, when)) in trail.points.iter().enumerate() {
        if when <= now {
            let (half, color) = look(when);
            line.push((at, half, color));
            continue;
        }
        // The newest piece only reaches as far as the shot has been drawn to.
        if index > 0 {
            let (from, since) = trail.points[index - 1];
            let (half, color) = look(now);
            line.push((from.lerp(at, (now - since) / (when - since)), half, color));
        }
        break;
    }
    let smokes = matches!(
        trail.weapon,
        Weapon::Missile
            | Weapon::Shell
            | Weapon::Cluster
            | Weapon::Rocket
            | Weapon::Mortar
            | Weapon::Rotary
            | Weapon::Scatter
            | Weapon::Slug
    );
    if smokes { &mut *smoke } else { &mut *glow }.ribbon(&line, view);
    if matches!(trail.weapon, Weapon::Shell | Weapon::Cluster) {
        rings(trail, now, view, glow);
    }
    if trail.weapon == Weapon::Slug {
        scorch(&line, trail, now, view, glow);
    }
}

/// How long the way of a slug glows behind it, in seconds.
const SCORCHED: f32 = 0.13;

/// A slug is there before an eye can follow it, so its whole way glows for a moment, from the muzzle to what it hit.
fn scorch(line: &[(Vec3, f32, Paint)], trail: &Trail, now: f32, view: &Transform, glow: &mut Quads) {
    let hot: Vec<(Vec3, f32, Paint)> = line
        .iter()
        .zip(trail.points.iter())
        .map(|(&(at, ..), &(_, when))| {
            let left = (1.0 - (now - when).max(0.0) / SCORCHED).max(0.0);
            // As wide on the screen far away as close by, or it would flicker there.
            let half = (view.translation.distance(at) * 0.0011).max(0.1) * (0.4 + 0.6 * left);
            (at, half, (POWDER * 1.5 * left * left).extend(1.0))
        })
        .collect();
    glow.ribbon(&hot, view);
}

/// The air that a great shell burst through opens in rings along its way.
fn rings(trail: &Trail, now: f32, view: &Transform, glow: &mut Quads) {
    /// Ticks from one to the next, and seconds that each lasts.
    const APART: u32 = 4;
    const LASTS: f32 = 0.34;
    for pair in trail.points.iter().zip(trail.points.iter().skip(1)) {
        let (&(at, when), &(next, _)) = pair;
        let (age, tick) = ((now - when) / LASTS, (when * mech_sim::TICKS_PER_SECOND as f32).round().max(0.0) as u32);
        // Not in the face of whoever fired it.
        let far = view.translation.distance(at);
        if !(0.0..1.0).contains(&age) || !(tick + trail.id).is_multiple_of(APART) || far < 60.0 {
            continue;
        }
        let left = 1.0 - age;
        let way = (next - at).normalize_or(Vec3::Z);
        let color = (PRESSED * 0.42 * left * left).extend(1.0);
        glow.ring(at, way.any_orthonormal_pair(), (1.5 + 7.5 * age.sqrt()) * trail.might, 0.4 + 0.9 * age, color);
    }
}
