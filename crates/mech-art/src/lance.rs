//! A lance in the right hand that is longer than its mech, and two standards that swing up over the shoulders: see
//! mech-sim/src/greatsword.rs for the thrusts, and salvo.rs there for what the standards order. At rest the lance stands
//! upright and the other fist is on the hip. The pieces are in art/blender/commander.py.
//!
//! All places are counted from the middle between the shoulders, and all ways are as seen from the mech, without any lean
//! or twist of its chest.

use crate::greatsword::{Bout, Held, fist};
use crate::knives::turned;
use bevy::{math::Affine3A, prelude::*};
use std::f32::consts::PI;

/// Whatever has one of these holds it like this. mech.glb has a piece called `lance` already.
pub(crate) const LANCE: &str = "pike";
/// A standard, folded down along the back.
pub(crate) const MAST: &str = "mast";
/// Where the head of it begins and ends, from the middle of the right fist.
const ROOT: f32 = 7.8;
const TIP: f32 = 12.6;
/// The way it points out of a fist whose knuckles are straight down.
const POINTS: Vec3 = Vec3::NEG_Z;
/// From the joint of the hand to the middle of the fist.
const FIST: Vec3 = Vec3::new(0.0, -1.02, 0.0);
/// The way a mast lies while it is folded, on the right, and how far round it swings, in radians.
const FOLDED: Vec3 = Vec3::new(0.09, -1.0, 0.04);
const SWINGS: f32 = 2.86;

/// Both hands on their way to where they should be, and how far the lance is pushed out through the right one, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Couch {
    pub hands: [Held; 2],
    pub slides: f32,
}

impl Default for Couch {
    fn default() -> Self {
        Self { hands: [upright(0.0), on_the_hip()], slides: 0.0 }
    }
}

impl Couch {
    /// `fast` is how fast the mech goes, and `orders` how far it holds the lance up for everybody to see, both from 0 to 1.
    pub(crate) fn follow(&mut self, bout: Bout, fast: f32, orders: f32, dt: f32) {
        let (right, left, slides) = wants(bout, fast, orders);
        let share = 1.0 - (-bout.haste() * dt).exp();
        for (held, want) in self.hands.iter_mut().zip([right, left]) {
            held.at = held.at.lerp(want.at, share);
            held.turn = held.turn.slerp(want.turn, share);
        }
        self.slides += (slides - self.slides) * share;
    }
}

fn wants(bout: Bout, fast: f32, orders: f32) -> (Held, Held, f32) {
    let (done, rests) = bout.done();
    let point = |at: Vec3, way: Vec3| Held { at, turn: turned(false, POINTS, way, Vec3::X) };
    match bout {
        // Drawn back behind the shoulder with the other hand out ahead, and then as far as all of that reaches.
        Bout::Thrust(_) if rests < 0.3 => (
            point(Vec3::new(4.3, -1.6, 3.0).lerp(Vec3::new(1.3, -1.0, -6.5), done), Vec3::new(-0.06, 0.03 - 0.05 * done, -1.0)),
            guards(done),
            0.4 + 6.4 * done,
        ),
        // Held fast under the arm all the way there.
        Bout::Charge(_) if rests < 0.3 => (
            point(Vec3::new(3.5, -2.7, 0.9).lerp(Vec3::new(2.4, -1.9, -4.6), done), Vec3::new(-0.07, 0.02, -1.0)),
            guards(0.45 + 0.55 * done),
            1.4 + 4.6 * done,
        ),
        _ => {
            let level = point(Vec3::new(3.9, -3.3, -0.4), Vec3::new(0.04, 0.2, -1.0));
            let stands = upright(orders);
            let share = fast * (1.0 - orders);
            let right = Held { at: stands.at.lerp(level.at, share), turn: stands.turn.slerp(level.turn, share) };
            let trails = fist(true, Vec3::new(-4.6, -4.7, 0.9), Vec3::new(-0.2, -0.85, 0.4), Vec3::X);
            let hip = on_the_hip();
            let left = Held { at: hip.at.lerp(trails.at, fast), turn: hip.turn.slerp(trails.turn, fast) };
            (right, left, 0.0)
        }
    }
}

/// Upright beside it. As an order it is lifted as high as the arm goes.
fn upright(orders: f32) -> Held {
    let at = Vec3::new(4.9, -2.7, -2.5).lerp(Vec3::new(4.6, 1.7, -2.3), orders);
    let way = Vec3::new(0.03, 1.0, -0.03).lerp(Vec3::new(-0.05, 1.0, -0.12), orders);
    Held { at, turn: turned(false, POINTS, way, Vec3::X) }
}

fn on_the_hip() -> Held {
    fist(true, Vec3::new(-3.0, -3.7, 0.35), Vec3::new(0.62, -0.5, -0.55), Vec3::new(0.3, -0.25, 1.0))
}

/// The left hand out ahead, and flung back as the right one goes.
fn guards(done: f32) -> Held {
    let at = Vec3::new(-2.6, -1.9, -4.6).lerp(Vec3::new(-5.4, -3.2, 1.8), done);
    let way = Vec3::new(0.25, 0.35, -0.9).lerp(Vec3::new(-0.5, -0.6, 0.55), done);
    fist(true, at, way, Vec3::X)
}

/// Where the lance is in a hand that is there.
pub(crate) fn in_hand(hand: Affine3A, slides: f32) -> Affine3A {
    hand * Affine3A::from_translation(FIST + POINTS * slides)
}

/// Where it is across the back while there is something else in that hand, from the middle between the shoulders.
pub(crate) fn on_the_back() -> Affine3A {
    let turn = Transform::default().looking_to(Vec3::new(0.42, 1.0, 0.1), Vec3::X).rotation;
    Affine3A::from_rotation_translation(turn, Vec3::new(-0.5, -2.2, 3.7))
}

/// Where its head begins and ends, and which way its edge looks, as seen from the lance.
pub(crate) fn head() -> (Vec3, Vec3, Vec3) {
    (POINTS * ROOT, POINTS * TIP, Vec3::NEG_Y)
}

/// How a mast is turned that is up so far, from 0 to 1. It swings out sideways and up, and turns round once on the way, so
/// that its banner is on the outside again.
pub(crate) fn raised(left: bool, up: f32) -> Quat {
    let side = if left { -1.0 } else { 1.0 };
    let swung = up * up * (3.0 - 2.0 * up);
    let round = ((up - 0.25) / 0.7).clamp(0.0, 1.0);
    let axis = (FOLDED * Vec3::new(side, 1.0, 1.0)).normalize();
    Quat::from_rotation_z(side * SWINGS * swung) * Quat::from_axis_angle(axis, side * PI * round * round * (3.0 - 2.0 * round))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lance_stands_up_at_rest_and_points_ahead_in_a_blow() {
        let way = |held: Held| held.turn * POINTS;
        let couch = Couch::default();
        assert!(way(couch.hands[0]).y > 0.98);
        // The knuckles are ahead then, and not the elbow.
        assert!((couch.hands[0].turn * Vec3::NEG_Y).z < -0.95);
        for blow in [Bout::Thrust, Bout::Charge] {
            let (from, to) = (wants(blow(1.5), 0.0, 0.0), wants(blow(3.3), 0.0, 0.0));
            assert!(way(from.0).z < -0.98 && way(to.0).z < -0.98);
            let reach = |(held, _, slides): (Held, Held, f32)| -held.at.z + slides;
            assert!(reach(to) > reach(from) + 9.0);
        }
    }

    #[test]
    fn a_standard_goes_from_the_heels_to_over_the_shoulder() {
        for left in [false, true] {
            let side = if left { -1.0 } else { 1.0 };
            let mast = |up: f32| raised(left, up) * (FOLDED * Vec3::new(side, 1.0, 1.0)).normalize();
            let banner = |up: f32| raised(left, up) * Vec3::X * side;
            assert!(mast(0.0).y < -0.99 && mast(1.0).y > 0.95, "{left}: {}", mast(1.0));
            assert!(mast(0.5).x * side > 0.8, "it swings out, and not through its own back");
            assert!(banner(0.0).x * side > 0.99 && banner(1.0).x * side > 0.9, "{left}: {}", banner(1.0));
        }
    }
}
