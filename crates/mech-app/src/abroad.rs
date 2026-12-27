//! What goes on around a launch while the player has their hands full: other rockets that rise from the desert, and one of
//! them that doesn't get far, a battle behind the hills, flyers that chase each other over the site and among the
//! clouds, the site at work, and two fleets that shoot at each other in space.
//!
//! None of it is there for the simulation. All of it follows from the tick, so it is the same in every run, and it is
//! nothing but light and smoke in the one mesh that has all of that.

use crate::Draw;
use crate::cinema::smooth;
use crate::look::{Look, Style};
use crate::sim::Sim;
use bevy::prelude::*;
use mech_art::{
    fx::{Burns, Dice, Fx},
    places::spaceport::Ascent,
};
use mech_sim::TICKS_PER_SECOND;

/// How high the clouds are, in metres.
const CLOUDS: f32 = 3_200.0;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, go_on.in_set(Draw::Effects));
}

fn go_on(sim: Res<Sim>, fixed: Res<Time<Fixed>>, look: Res<Look>, ascent: Res<Ascent>, mut fx: ResMut<Fx>) {
    let Some(launch) = sim.world.rocket().filter(|_| look.shown == Style::Art) else { return };
    let time = (sim.world.tick as f32 + fixed.overstep_fraction()) / TICKS_PER_SECOND as f32;
    let up = ascent.height * 1_000.0;
    let fx = &mut *fx;
    if up < CLOUDS {
        behind_the_hills(fx, time, up);
        flyers(fx, time, Vec3::new(-300.0, 900.0 - up, -1_500.0), 0);
        flyers(fx, time, Vec3::new(1_300.0, 650.0 - up, 700.0), 1);
    }
    if launch.lifted.is_none() {
        site(fx, time);
    }
    if up < 40_000.0 {
        others(fx, time, up);
    }
    // Up among the clouds and over them, where the rocket goes by.
    for (index, (high, x, z)) in [(5_200.0, 900.0, -1_500.0), (9_500.0, -1_300.0, -900.0)].into_iter().enumerate() {
        if (up - high).abs() < 4_500.0 {
            flyers(fx, time, Vec3::new(x, high - up, z), index + 2);
        }
    }
    if launch.floats.is_some() {
        fleets(fx, time);
    }
}

/// Seconds since something that comes back every `every` seconds last did, and the how manieth time that was. `off` is how
/// much later than the others.
fn beat(time: f32, every: f32, off: f32) -> (f32, u32) {
    let count = ((time - off) / every).floor();
    (time - off - count * every, count.max(0.0) as u32)
}

/// Guns that fire at each other below the horizon, with now and then something large that goes up.
fn behind_the_hills(fx: &mut Fx, time: f32, up: f32) {
    let dim = 1.0 - smooth(up / CLOUDS);
    for gun in 0..14_u32 {
        let (since, count) = beat(time, 1.7 + 0.23 * (gun % 5) as f32, gun as f32 * 0.37);
        let mut dice = Dice(gun * 71 + count * 13 + 3);
        let turn = -0.95 + 1.9 * (gun as f32 / 13.0) + dice.spread(0.05);
        let far = dice.range(5_200.0, 8_200.0);
        let place = Vec3::new(turn.sin() * far, 40.0 - up, -turn.cos() * far);
        let large = dice.unit() < 0.14;
        let (size, lasts) = if large { (1_250.0, 1.5) } else { (420.0, 0.3) };
        let left = (1.0 - since / lasts).max(0.0);
        if left > 0.0 {
            fx.glow(place + Vec3::Y * size * 0.12, size, Vec3::new(2.4, 1.15, 0.42) * left * left * dim);
        }
        // What it fired arcs over to the others.
        let flies = since / 1.5;
        if !large && flies < 1.0 {
            let over = |share: f32| {
                let across = Vec3::new(if gun.is_multiple_of(2) { 1_900.0 } else { -1_900.0 }, 0.0, 300.0) * share;
                place + across + Vec3::Y * 620.0 * 4.0 * share * (1.0 - share)
            };
            let (head, tail) = (over(flies), over((flies - 0.05).max(0.0)));
            fx.streak(tail, head, 13.0, Vec3::new(3.4, 1.5, 0.5) * dim);
        }
    }
}

/// Six of them round a place, in pairs: one flees, and one is after it and shoots.
fn flyers(fx: &mut Fx, time: f32, middle: Vec3, seed: usize) {
    /// Seconds of its way that the smoke behind one shows.
    const TAIL: f32 = 1.5;
    for pair in 0..3 {
        let own = (seed * 3 + pair) as f32;
        let way = |t: f32| {
            let t = t * (0.42 + 0.05 * pair as f32) + own * 2.4;
            let reach = Vec3::new(620.0 + 90.0 * pair as f32, 190.0, 520.0);
            middle + Vec3::new(t.sin(), (t * 1.7 + own).sin(), (t * 1.31 + own).cos()) * reach
        };
        for (behind, color) in [(0.0, Vec3::new(1.0, 2.0, 4.2)), (0.55, Vec3::new(4.2, 1.5, 0.5))] {
            let at = way(time - behind);
            fx.glow(at, 30.0, color);
            fx.streak(way(time - behind - 0.12), at, 7.0, color * 0.8);
            let points = (0..9).map(|step| way(time - behind - step as f32 / 8.0 * TAIL)).collect();
            fx.trail(points, Vec2::new(3.0, 15.0), Vec3::new(0.3, 0.27, 0.27), 0.3, own * 0.13 + behind);
        }
        // Three shots in a row, and a pause.
        let (since, _) = beat(time, 1.9, own * 0.6);
        for shot in 0..3 {
            let flies = (since - shot as f32 * 0.13) / 0.5;
            if (0.0..1.0).contains(&flies) {
                let (from, to) = (way(time - since - 0.55), way(time - since + 0.12));
                let ahead = (to - from).normalize_or(Vec3::X);
                let head = from + ahead * 900.0 * flies;
                fx.streak(head - ahead * 46.0, head, 6.0, Vec3::new(5.0, 2.2, 0.7));
            }
        }
        let (since, _) = beat(time, 13.0, 4.0 + own * 3.1);
        if since < 1.1 {
            let left = 1.0 - since / 1.1;
            fx.glow(way(time - since), 190.0 * (0.5 + since), Vec3::new(4.6, 2.2, 0.8) * left * left);
        }
    }
}

/// Lamps that blink, cars on their way out, and what boils off in the tanks of the rocket.
fn site(fx: &mut Fx, time: f32) {
    let blinks = |off: f32| (1.0 - beat(time, 1.6, off).0 * 2.4).max(0.0);
    for (index, (x, z)) in [(330.0, 330.0), (-330.0, 330.0), (330.0, -330.0), (-330.0, -330.0)].into_iter().enumerate() {
        fx.glow(Vec3::new(x, 663.0, z), 34.0, Vec3::new(6.0, 0.5, 0.25) * blinks(index as f32 * 0.4));
    }
    fx.glow(Vec3::new(-190.0, 868.0, 0.0), 46.0, Vec3::new(6.0, 0.5, 0.25) * blinks(0.8));
    // Two columns, away from the pad along the road to the hall, and back for more.
    for car in 0..10 {
        let share = ((time / 26.0 + car as f32 / 10.0).fract(), car % 2);
        let (near, far) = (Vec3::new(-300.0, 3.0, 390.0), Vec3::new(-760.0, 3.0, 610.0));
        let place = if share.1 == 0 { near.lerp(far, share.0) } else { far.lerp(near, share.0) + Vec3::new(9.0, 0.0, -14.0) };
        let ahead = if share.1 == 0 { (far - near).normalize() } else { (near - far).normalize() };
        fx.glow(place + ahead * 5.0, 11.0, Vec3::new(3.4, 3.0, 2.2));
        fx.glow(place - ahead * 5.0, 7.0, Vec3::new(3.2, 0.3, 0.15));
        fx.streak(place + ahead * 6.0, place + ahead * 42.0 - Vec3::Y * 2.0, 9.0, Vec3::new(0.32, 0.28, 0.2));
    }
    // White, and it falls along the hull before it is gone.
    for (vent, (high, turn)) in [(208.0, 0.8), (392.0, 2.5), (560.0, -0.7), (690.0, 3.9), (868.0, 1.7)].into_iter().enumerate() {
        let out = Vec3::new(f32::sin(turn), 0.0, f32::cos(turn));
        let breath = 0.6 + 0.4 * (time * 0.9 + vent as f32 * 1.9).sin();
        let points = (0..9)
            .map(|step| {
                let t = step as f32 / 8.0;
                let sway = (time * 1.7 - t * 5.0 + vent as f32).sin() * 7.0 * t;
                out * (48.0 + 62.0 * t * breath) + Vec3::new(sway, high - 74.0 * t * t, -sway)
            })
            .collect();
        fx.trail(points, Vec2::new(5.0, 36.0), Vec3::new(0.72, 0.76, 0.84) * breath, 0.36 * breath, vent as f32 * 0.21);
    }
}

/// Where another rocket stands, seen from ours, and when it leaves, in seconds from the beginning. The last is how high it
/// gets, if somebody shoots it down.
const OTHERS: [(Vec2, f32, Option<f32>); 4] = [
    (Vec2::new(-3_400.0, -5_600.0), 9.0, Some(2_350.0)),
    (Vec2::new(4_700.0, -5_000.0), 25.0, None),
    (Vec2::new(6_800.0, 1_400.0), 39.0, None),
    (Vec2::new(-6_300.0, 2_900.0), 44.0, None),
];

fn others(fx: &mut Fx, time: f32, up: f32) {
    /// How many points the smoke behind one has.
    const POINTS: usize = 14;
    for (index, (place, leaves, ends)) in OTHERS.into_iter().enumerate() {
        let since = time - leaves;
        if since < -3.0 {
            continue;
        }
        let high = |t: f32| 5.2 * t.max(0.0).powf(2.05).min(9_000.0);
        let ended = ends.map(|ends: f32| since - (ends / 5.2).powf(1.0 / 2.05)).filter(|ended| *ended > 0.0);
        let now = ends.unwrap_or(f32::MAX).min(high(since));
        let at = Vec3::new(place.x, now - up, place.y);
        let catches = smooth((since + 3.0) / 3.0);
        // Its smoke stands in the sky from the ground up to it, and drifts.
        let from = (now - 5_500.0).max(0.0);
        let seen = (1.0 - ended.unwrap_or_default() / 40.0).max(0.0);
        if now > 30.0 && up < 12_000.0 {
            let points: Vec<Vec3> = (0..POINTS)
                .map(|step| {
                    let share = step as f32 / (POINTS - 1) as f32;
                    let height = now + (from - now) * share;
                    let drift = 55.0 * share * (height / 420.0 + index as f32).sin();
                    Vec3::new(place.x + drift, height - up, place.y + 0.6 * drift)
                })
                .collect();
            let lit = Vec3::new(0.52, 0.38, 0.32) * seen;
            fx.trail(points, Vec2::new(46.0, 210.0), lit, 0.62 * seen, index as f32 * 0.29);
        }
        if let Some(ended) = ended {
            shot_down(fx, at, ended, index);
            continue;
        }
        let flicker = 0.93 + 0.07 * (time * 37.0 + index as f32).sin();
        fx.jet(at, Vec3::NEG_Y * (120.0 + 330.0 * catches), 60.0, catches, index as f32 * 0.3, time, Burns::default());
        fx.glow(at, 330.0 * flicker, Vec3::new(5.0, 3.0, 1.5) * catches);
        fx.glow(at, 1_500.0, Vec3::new(1.0, 0.42, 0.13) * catches * flicker);
        // The hull over it, which only the fire lights.
        fx.streak(at, at + Vec3::Y * 420.0, 46.0, Vec3::new(0.3, 0.2, 0.14) * catches);
    }
}

/// The beam that was meant for it, the fire, and what is left of it on its way down.
fn shot_down(fx: &mut Fx, at: Vec3, since: f32, index: usize) {
    if since < 0.7 {
        let left = 1.0 - since / 0.7;
        fx.beam(at + Vec3::new(-1_500.0, 9_000.0, -3_000.0), at, 34.0 * left, Vec3::new(3.0, 5.0, 8.5) * left, since);
    }
    if since < 5.0 {
        let left = 1.0 - since / 5.0;
        fx.glow(at, 700.0 + 900.0 * smooth(since / 1.6), Vec3::new(6.0, 2.7, 0.9) * left * left);
        fx.glow(at, 260.0 + 1_100.0 * smooth(since / 0.5), Vec3::new(6.0, 5.0, 4.0) * (1.0 - since / 0.9).max(0.0));
    }
    if since < 11.0 {
        let mut dice = Dice(index as u32 * 53 + 9);
        for piece in 0..8 {
            let away = Vec3::new(dice.spread(1.0), dice.range(-0.2, 1.0), dice.spread(1.0)) * dice.range(80.0, 230.0);
            let way = |t: f32| at + away * t - Vec3::Y * 13.0 * t * t;
            let points = (0..8).map(|step| way((since - step as f32 * 0.34).max(0.0))).collect();
            let left = 1.0 - since / 11.0;
            fx.trail(points, Vec2::new(18.0, 70.0), Vec3::new(0.3, 0.2, 0.17) * left, 0.5 * left, piece as f32 * 0.17);
            fx.glow(way(since), 90.0, Vec3::new(4.0, 1.6, 0.4) * left);
        }
    }
}

/// Two lines of ships far beyond the one in the way, that burn at each other.
fn fleets(fx: &mut Fx, time: f32) {
    const SHIPS: u32 = 7;
    let place = |side: f32, ship: u32| {
        let mut dice = Dice(ship * 37 + if side > 0.0 { 5 } else { 91 });
        let along = (ship as f32 / (SHIPS - 1) as f32 - 0.5) * 8_500.0;
        Vec3::new(side * (4_300.0 + dice.range(0.0, 1_500.0)), 2_600.0 + dice.spread(900.0), -9_500.0 + along * 0.3)
            + Vec3::new(0.0, along * 0.22, 0.0)
    };
    for ship in 0..SHIPS {
        for (side, color) in [(-1.0, Vec3::new(1.1, 2.0, 4.0)), (1.0, Vec3::new(4.0, 1.4, 0.5))] {
            let at = place(side, ship);
            // Its hull catches the sun, and its engines burn.
            fx.streak(at - Vec3::X * 150.0, at + Vec3::X * 150.0, 26.0, Vec3::new(0.55, 0.52, 0.5));
            fx.glow(at + Vec3::X * side * 160.0, 90.0, color);
            let (since, count) = beat(time, 2.3 + 0.31 * ship as f32, ship as f32 * 0.7 + if side > 0.0 { 1.1 } else { 0.0 });
            if since < 0.45 {
                let to = place(-side, (ship * 3 + count) % SHIPS);
                let left = 1.0 - since / 0.45;
                fx.streak(at, to, 13.0 * left, color * 1.3);
                fx.glow(to, 420.0 * (0.5 + since), color * left);
            }
        }
    }
    let (since, count) = beat(time, 9.0, 3.0);
    if since < 2.6 {
        let left = 1.0 - since / 2.6;
        let at = place(if count.is_multiple_of(2) { 1.0 } else { -1.0 }, count % SHIPS);
        fx.glow(at, 500.0 + 700.0 * smooth(since / 1.2), Vec3::new(5.0, 3.0, 1.6) * left * left);
    }
}
