//! The light of two beams that are as wide as a house and stay on. Seawall's is an unbroken shaft from its gun to whatever stops it, and
//! Groundswell's leaves the bore as narrow as that and swells until it is far wider than a mech is tall.

use crate::combat::{Paint, Quads, clear_of};
use crate::stemmed::Parts;
use bevy::prelude::*;
use mech_sim::{Slot, Weapon, World};
use std::f32::consts::TAU;

/// Which of them, and what it looks like.
#[derive(Clone, Copy, PartialEq)]
pub enum River {
    Sea,
    Ground,
}

/// One of them right now: from where to where, and how far open it is.
pub struct Flow {
    pub kind: River,
    /// Half as wide as it gets, in metres.
    pub half: f32,
    pub from: Vec3,
    pub to: Vec3,
    pub lands: bool,
    /// A shield in its way that it goes round.
    pub parts: Option<Parts>,
    /// Seconds since it came on.
    pub age: f32,
    /// 1 while it burns, and down to 0 as it goes out.
    pub left: f32,
    /// How high the ground is under the gun.
    pub floor: f32,
    /// Whether it is the player's, who has to see through it whom it burns.
    pub mine: bool,
}

/// The light of one is a little wider than what the simulation burns, because it is soft at its edges.
const SOFT: f32 = 1.1;

impl River {
    /// Which of them comes out of this weapon, and half as wide as what it is.
    pub fn of(world: &World, index: usize, slot: Slot) -> Option<(Self, f32)> {
        let half = world.swath_of(index, slot.mount())?.to_num::<f32>() * SOFT;
        let great = world.mechs[index].loadout.weapon(slot) == Weapon::Swell;
        Some((if great { Self::Ground } else { Self::Sea }, half))
    }

    /// Half as wide as it is at the bore, and how far out it is as wide as it gets, in metres.
    fn opens(self) -> (f32, f32) {
        match self {
            Self::Sea => (1.9, 18.0),
            Self::Ground => (3.0, 34.0),
        }
    }
}

impl Flow {
    /// Half its width so far from the gun.
    pub fn half_at(&self, at: f32) -> f32 {
        let (bore, opens) = self.kind.opens();
        let out = (at / opens).clamp(0.0, 1.0);
        bore.min(self.half) + (self.half - bore).max(0.0) * (out * out * (3.0 - 2.0 * out)).sqrt()
    }
}

pub fn draw(flow: &Flow, hot: Vec3, now: f32, view: &Transform, glow: &mut Quads, smoke: &mut Quads) {
    let Flow { kind, half: whole, from, to, lands, parts, age, left, floor, mine } = *flow;
    let all = from.distance(to);
    let way = (to - from) / all.max(0.01);
    // As one it only gets as far as a shield that it goes round.
    let parts = parts.filter(|parts| parts.along > 1.0 && parts.along < all);
    let long = parts.map_or(all, |parts| parts.along);
    let (right, up) = way.any_orthonormal_pair();
    let great = kind == River::Ground;
    // It slams open wider than it stays, and closes to a thread.
    let open = (age / 0.07 + 0.15).clamp(0.0, 1.0) * (1.0 + 0.35 * (-age * 8.0).exp()) * left.powf(0.7);
    let steps = if great { 80 } else { 64 };
    let places: Vec<f32> =
        (0..steps).map(|step| 1.4 * step as f32 * (1.0 + step as f32 * 0.16)).take_while(|at| *at < long).chain([long]).collect();
    let throb = |at: f32| (at * 0.115 - now * 58.0).sin() * 0.55 + (at * 0.047 - now * 31.0).sin() * 0.45;
    // It is so wide that it would run half in the ground, so it rides up on it.
    let place = |at: f32| {
        let there = from + way * at;
        let sinks = flow.half_at(at) * 0.92 - (there.y - floor);
        there + Vec3::Y * if great { sinks.clamp(0.0, 3.0) * (at / 34.0).min(1.0) } else { 0.0 }
    };
    let line = |share: f32, waves: f32, color: Vec3| -> Vec<(Vec3, f32, Paint)> {
        let point = |at: &f32| {
            let wave = throb(*at);
            let half = flow.half_at(*at) * share * open * (1.0 + waves * wave);
            // Never so thin far away that it flickers.
            let half = half.max(view.translation.distance(place(*at)) * 0.0012 * share);
            (place(*at), half, (color * (1.0 + 1.4 * waves * wave)).extend(1.0) * left)
        };
        places.iter().map(point).collect()
    };
    let white = if great { hot * 0.6 + Vec3::splat(2.0) } else { hot * 0.5 + Vec3::splat(3.0) };
    // Whoever looks along it sees all of its light on one spot, so that has to be less.
    let aside = way.cross((from + way * 60.0f32.min(long) - view.translation).normalize_or(Vec3::Y)).length();
    let aside = ((aside - 0.25) / 0.55).clamp(0.0, 1.0);
    // Light alone is lost in front of a sunlit deck, so there is a body to it that hides what is behind.
    let body = |share: f32, waves: f32, color: Vec3, solid: f32| {
        let mut line = line(share, waves, color);
        for (at, point) in places.iter().zip(&mut line) {
            // Whoever is in it far away still shows, and most of all to whoever fires it.
            let hides = solid * (1.08 - 0.08 * aside) * if mine { 1.0 - 0.3 * ((at - 35.0) / 25.0).clamp(0.0, 1.0) } else { 1.0 };
            point.2.w = hides * left * (1.0 - 0.22 * ((at - 60.0) / 60.0).clamp(0.0, 1.0));
        }
        line
    };
    let deep = hot / hot.max_element().max(0.01) * if great { Vec3::new(1.0, 0.62, 0.45) } else { Vec3::ONE };
    smoke.bar(&body(1.0, 0.04, deep * if great { 2.6 } else { 1.3 }, 0.88), 0.5, view);
    smoke.bar(&body(0.74, 0.07, deep * if great { 5.5 } else { 3.0 }, 0.8), 0.7, view);
    let mut core =
        body(if great { 0.46 } else { 0.5 }, 0.1, deep * 3.0 + if great { 2.4 } else { 3.2 } * (0.35 + 0.65 * aside), 0.95);
    for (at, point) in places.iter().zip(&mut core) {
        // Narrow by the gun, where its pilot is right behind it.
        point.1 *= aside + (1.0 - aside) * (0.35 + 0.5 * (at / 160.0).min(1.0));
    }
    smoke.bar(&core, 0.85, view);
    if great {
        // The deck under it burns.
        let color = |at: f32| (hot * 0.55).extend(1.0) * left * (at / 30.0).min(1.0) * (1.0 - at / 420.0).max(0.0);
        let side = way.cross(Vec3::Y).normalize_or(Vec3::X) * whole * 1.5;
        for pair in places.windows(2).filter(|pair| pair[1] < 420.0) {
            let (a, b) = (from + way * pair[0], from + way * pair[1]);
            let (a, b) = (Vec3::new(a.x, floor + 0.4, a.z), Vec3::new(b.x, floor + 0.4, b.z));
            glow.quad([a - side, a + side, b + side, b - side], (0.5, 0.5), (color(pair[0]), color(pair[1])));
        }
    }
    // Air that glows, the body of it, and what is too hot to have a color.
    glow.band(
        &line(if great { 2.0 } else { 2.6 }, 0.05, hot * if great { 0.05 } else { 0.08 } * (0.25 + 0.75 * aside)),
        0.0,
        view,
    );
    // It has hard sides, so that everybody sees how wide it is.
    for side in [-1.0, 1.0] {
        let edge = |at: &f32| {
            let there = place(*at);
            let across = way.cross(view.translation - there).normalize_or_zero();
            let half = flow.half_at(*at) * open * (1.0 + 0.05 * throb(*at + side * 9.0));
            let thick = (half * 0.09).max(view.translation.distance(there) * 0.0011);
            (
                there + across * half * side,
                thick,
                (hot * 1.1 + 0.6).extend(1.0) * left * (0.7 + 0.3 * aside) * (*at / 12.0).min(1.0),
            )
        };
        glow.band(&places.iter().map(edge).collect::<Vec<_>>(), 0.4, view);
    }
    // Streams that are wound round it and race along.
    let streams = if great { 7 } else { 3 };
    let (pace, turn) = if great { (2.4, 0.0085) } else { (3.6, 0.016) };
    for stream in 0..streams {
        let start = stream as f32 / streams as f32;
        let reach = long.min(if great { 420.0 } else { 260.0 });
        let point = |step: i32| {
            let at = reach * (step as f32 / 90.0).powf(1.3);
            let (sin, cos) = ((at * turn - now * pace + start) * TAU).sin_cos();
            let out = flow.half_at(at) * open * (1.02 + 0.1 * (at * 0.09 - now * 21.0 + start * 40.0).sin());
            let bright = (0.5 + 0.5 * (at * 0.06 - now * 44.0 + start * 17.0).sin()) * (1.0 - at / reach) * (at / 10.0).min(1.0);
            let there = place(at) + (right * cos + up * sin) * out;
            let color = if great { hot * 0.5 + 0.2 } else { hot * 0.7 + 0.5 };
            (there, whole * if great { 0.15 } else { 0.12 }, color.extend(1.0) * left * bright.powi(2) * (0.6 + 0.4 * aside))
        };
        glow.band(&(0..=90).map(point).collect::<Vec<_>>(), 0.0, view);
    }
    // Collars of thrown air that run out along it.
    let (apart, speed) = if great { (95.0, 430.0) } else { (60.0, 520.0) };
    let mut at = (now * speed) % apart;
    while at < long.min(700.0) {
        let half = flow.half_at(at) * open;
        let fades = (at / 25.0).min(1.0) * (1.0 - at / 700.0) * left * (0.35 + 0.65 * aside);
        let color = (hot * 0.55 + 0.3).extend(1.0) * fades * crate::combat::clear_of(view, place(at), half);
        glow.ring(place(at), (right, up), half * 1.22, half * 0.09, color);
        at += apart;
    }
    // The bore.
    let flicker = 1.0 + 0.1 * (now * 190.0).sin();
    let mouth = if great { 6.5 } else { 4.2 };
    glow.spot(from, mouth * 2.2 * open * flicker, view, (hot * 0.5).extend(1.0) * left * (0.4 + 0.6 * aside));
    glow.spot(from, mouth * open, view, white.extend(1.0) * left * (0.5 + 0.5 * aside));
    if let Some(parts) = parts {
        let bright = [deep * 2.6, deep * 5.5, deep * 3.0 + 2.4];
        go_round(&parts, (whole * open, all, lands), (from, way), (bright, hot), (now, left), floor, view, (glow, smoke));
        return;
    }
    if lands {
        // It splashes on what stops it.
        let half = whole * open;
        let to = place(long);
        glow.spot(to, half * 3.4 * flicker, view, (hot * 0.45).extend(1.0) * left);
        glow.spot(to, half * 1.5 * flicker, view, (white * 0.75).extend(1.0) * left);
        for ray in 0..9 {
            let seed = ray as f32 * 2.399 + (now * 24.0).floor() * 1.7;
            let (sin, cos) = seed.sin_cos();
            let out = (right * cos + up * sin - way * 0.45).normalize();
            let far = half * (1.6 + 1.8 * (seed * 7.3).sin().abs());
            glow.stripe(
                to,
                to + out * far,
                (half * 0.22, half * 0.03),
                (0.5, 0.95),
                view,
                (white.extend(1.0) * left * 0.7, hot.extend(1.0) * left * 0.2),
            );
        }
    }
}

/// What is left of a beam beyond a shield in its way: streams that bend round that and go on beside each other.
#[allow(clippy::too_many_arguments)]
fn go_round(
    parts: &Parts,
    (whole, all, lands): (f32, f32, bool),
    (from, way): (Vec3, Vec3),
    (body, hot): ([Vec3; 3], Vec3),
    (now, left): (f32, f32),
    floor: f32,
    view: &Transform,
    (glow, smoke): (&mut Quads, &mut Quads),
) {
    /// It parts so far before the shield, and is round it so far behind that.
    const BEFORE: f32 = 9.0;
    const BEHIND: f32 = 12.0;
    let (streams, half) = parts.streams(whole, way.any_orthonormal_pair());
    let start = (parts.along - BEFORE).max(0.0);
    let places: Vec<f32> = (0..40).map(|step| 2.6 * step as f32 * (1.0 + step as f32 * 0.24)).collect();
    let places: Vec<f32> = places.into_iter().map(|at| start + at).take_while(|at| *at < all).chain([all]).collect();
    let mut order: Vec<usize> = (0..streams.len()).collect();
    // Those far away first, as they hide what is behind them.
    let near = |stream: &usize| (from + way * (parts.along + BEHIND) + streams[*stream]).distance(view.translation);
    order.sort_by(|a, b| near(b).total_cmp(&near(a)));
    for stream in order {
        let off = streams[stream];
        let seed = stream as f32 * 1.9;
        let point = |at: f32| {
            let share = ((at - start) / (BEFORE + BEHIND)).clamp(0.0, 1.0);
            let round = share * share * (3.0 - 2.0 * share);
            // They weave a little, each in its own time.
            let weaves = (at * 0.05 - now * 19.0 + seed).sin() * half * 0.08 * round;
            from + way * at + off * (0.62 + 0.38 * round) + off.normalize_or_zero() * weaves
        };
        // What would run in the ground doesn't show.
        if point(parts.along + BEHIND).y < floor - half * 0.6 {
            continue;
        }
        let line = |share: f32, color: Vec3, solid: f32| -> Vec<(Vec3, f32, Paint)> {
            let one = |at: &f32| {
                let there = point(*at);
                let wave = (at * 0.115 - now * 58.0 + seed).sin();
                // Whoever stands behind the shield looks out between them.
                let clear = 0.12 + 0.88 * clear_of(view, there, half);
                let half = (half * share * (1.0 + 0.07 * wave)).max(view.translation.distance(there) * 0.0011);
                (there, half, (color * (1.0 + 0.1 * wave)).extend(solid * clear) * Vec4::new(left, left, left, left))
            };
            places.iter().map(one).collect()
        };
        smoke.bar(&line(1.0, body[0], 0.8), 0.5, view);
        smoke.bar(&line(0.62, body[1], 0.75), 0.7, view);
        smoke.bar(&line(0.3, body[2], 0.9), 0.8, view);
        glow.band(&line(1.9, hot * 0.07, 1.0), 0.0, view);
        if lands {
            let end = point(all);
            glow.spot(end, half * 3.0, view, (hot * 0.45).extend(1.0) * left);
            glow.spot(end, half * 1.2, view, (hot * 0.5 + 2.0).extend(1.0) * left);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flow(kind: River, half: f32) -> Flow {
        let (from, to) = (Vec3::Y * 9.0, Vec3::new(0.0, 9.0, -1400.0));
        Flow { kind, half, from, to, lands: true, parts: None, age: 1.0, left: 1.0, floor: 0.0, mine: true }
    }

    #[test]
    fn it_leaves_the_bore_narrow_and_only_ever_opens() {
        for (kind, half) in [(River::Sea, 5.9), (River::Ground, 15.4)] {
            let flow = flow(kind, half);
            assert!(flow.half_at(0.0) < half * 0.4);
            assert!((0..100).all(|at| flow.half_at(at as f32) <= flow.half_at(at as f32 + 1.0)));
            assert_eq!(flow.half_at(100.0), half);
        }
    }

    /// Whoever looks along it, or stands in it, must not get a picture with holes in it.
    #[test]
    fn it_can_be_drawn_from_anywhere() {
        for kind in [River::Sea, River::Ground] {
            for at in [Vec3::new(25.0, 30.0, 40.0), Vec3::new(0.0, 9.0, 60.0), Vec3::new(0.0, 9.0, -200.0)] {
                let view = Transform::from_translation(at).looking_at(Vec3::new(0.0, 9.0, -400.0), Vec3::Y);
                let (mut glow, mut smoke) = (Quads::default(), Quads::default());
                draw(&flow(kind, 10.0), Vec3::new(4.0, 2.0, 1.0), 3.0, &view, &mut glow, &mut smoke);
                assert!(glow.sound() && smoke.sound());
                assert!((50..1_500).contains(&(glow.len() + smoke.len())), "{}", glow.len() + smoke.len());
                // With a shield in its way.
                let (mut glow, mut smoke) = (Quads::default(), Quads::default());
                let parts = Some(Parts { along: 170.0, off: Vec3::X * 3.0, half: 9.0 });
                draw(&Flow { parts, ..flow(kind, 15.0) }, Vec3::new(4.0, 2.0, 1.0), 3.0, &view, &mut glow, &mut smoke);
                assert!(glow.sound() && smoke.sound());
                assert!((50..2_600).contains(&(glow.len() + smoke.len())), "{}", glow.len() + smoke.len());
            }
        }
    }
}
