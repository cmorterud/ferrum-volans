//! A long knife in each hand, and what the rest of a mech does as it strikes with them: see mech-sim/src/greatsword.rs for
//! the blows. Between those they hang low at the ends of its arms, which do as anybody's do. Here are the tiles over a fire
//! as well, on its shoulders and forearms, that lift when it burns brighter. The pieces are in art/blender/cinder.py.
//!
//! All places are counted from the middle between the shoulders, and all ways are as seen from the mech, without any lean
//! or twist of its chest.

use crate::greatsword::{Bout, Held};
use bevy::prelude::*;

/// Whatever has one of these in each hand fights like this.
pub(crate) const KNIFE: &str = "knife";
/// A row of tiles over a shoulder, and one round a forearm.
pub(crate) const EAVE: &str = "eave";
pub(crate) const TILE: &str = "tile";
/// How far the lowest row lifts, in degrees, and each one above it.
const LIFTS: f32 = 30.0;
const HIGHER: f32 = 5.0;
/// The way that a knife points out of the right fist, with the knuckles straight down. As in art/blender/cinder.py.
const POINTS: Vec3 = Vec3::new(0.05, -0.6, -0.8);
/// Where the blade begins and ends, on its way out of the fist.
const ROOT: f32 = 1.1;
const TIP: f32 = 7.3;
/// From the joint of the hand to the middle of the fist.
const FIST: Vec3 = Vec3::new(0.0, -1.02, 0.0);
/// The middle between the shoulders, as seen from the joint of the chest.
pub(crate) const MIDDLE: Vec3 = Vec3::new(0.0, 3.1, 0.0);

/// Both hands, on their way to where they should be, and how far they do that at all, from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Brace {
    pub hands: Option<[Held; 2]>,
    pub on: f32,
}

impl Brace {
    pub(crate) fn follow(&mut self, bout: Bout, dt: f32) {
        let want = [false, true].map(|left| hand(bout, left));
        let on = want.iter().all(Option::is_some);
        self.on = if on { (self.on + dt * 9.0).min(1.0) } else { (self.on - dt * 3.2).max(0.0) };
        let [Some(right), Some(left)] = want else { return };
        let share = 1.0 - (-bout.haste() * dt).exp();
        let hands = self.hands.filter(|_| self.on > dt * 9.0).unwrap_or([right, left]);
        self.hands = Some(
            [(hands[0], right), (hands[1], left)]
                .map(|(held, want)| Held { at: held.at.lerp(want.at, share), turn: held.turn.slerp(want.turn, share) }),
        );
    }
}

/// Where a hand is during a blow and how it is turned. Nothing for what isn't done with knives, or once that is over.
fn hand(bout: Bout, left: bool) -> Option<Held> {
    let (done, rests) = bout.done();
    if rests > 0.35 {
        return None;
    }
    let (at, way, back) = match (bout, left) {
        // Drawn back to the hip, and then all of the arm and the shoulder behind the point.
        (Bout::Stab(_), false) if done == 0.0 => (Vec3::new(4.5, -3.3, 2.9), Vec3::new(-0.08, 0.12, -1.0), Vec3::X),
        (Bout::Stab(_), false) => {
            (Vec3::new(4.5, -3.3, 2.9).lerp(Vec3::new(0.7, -0.9, -6.6), done), Vec3::new(-0.06, -0.04, -1.0), Vec3::X)
        }
        // The other one lies across before it, and is flung back as it goes.
        (Bout::Stab(_), true) => (
            Vec3::new(-2.0, -2.0, -4.2).lerp(Vec3::new(-5.2, -3.6, 1.6), done),
            Vec3::new(0.8, 0.3, -0.5).lerp(Vec3::new(-0.45, -0.35, 0.5), done),
            Vec3::new(-0.4, 0.3, -1.0).lerp(Vec3::NEG_X, done),
        ),
        (Bout::Shear(_), _) => {
            let angle = 1.85 - 2.75 * done;
            let (sin, cos) = angle.sin_cos();
            // One goes over the other.
            let over = if left { 0.45 } else { -0.45 };
            let at = Vec3::new(1.3 + 4.1 * sin, -1.0 - 1.1 * done + over * done, -0.7 - 4.1 * cos);
            let (sin, cos) = (angle * 1.12).sin_cos();
            (at, Vec3::new(sin, 0.12 - 0.16 * done, -cos), Vec3::Y)
        }
        _ => return None,
    };
    let side = if left && matches!(bout, Bout::Shear(_)) { Vec3::new(-1.0, 1.0, 1.0) } else { Vec3::ONE };
    Some(Held { at: at * side, turn: turned(left, points(left), way * side, back * side) })
}

/// How a hand is turned so that what `points` out of it, as seen from the hand, goes that way, with its back as nearly as it can
/// to that side.
pub(crate) fn turned(left: bool, points: Vec3, way: Vec3, back: Vec3) -> Quat {
    let side = if left { -1.0 } else { 1.0 };
    let own = basis(points, Vec3::X * side);
    Quat::from_mat3(&(basis(way, back) * own.transpose())).normalize()
}

fn basis(way: Vec3, back: Vec3) -> Mat3 {
    let way = way.normalize();
    let back = back.reject_from_normalized(way).normalize_or(way.any_orthonormal_vector());
    Mat3::from_cols(way, back, way.cross(back))
}

fn points(left: bool) -> Vec3 {
    (POINTS * Vec3::new(if left { -1.0 } else { 1.0 }, 1.0, 1.0)).normalize()
}

/// Where the blade in a hand begins and ends, and which way its edge looks, all as seen from that hand.
pub(crate) fn blade(left: bool) -> (Vec3, Vec3, Vec3) {
    let way = points(left);
    let edge = way.cross(Vec3::X).normalize();
    (FIST + way * ROOT, FIST + way * TIP, if edge.y > 0.0 { -edge } else { edge })
}

/// Which row of tiles this is, from above, if it is one.
pub(crate) fn row(base: &str) -> Option<usize> {
    base.strip_prefix(EAVE).or(base.strip_prefix(TILE))?.parse().ok()
}

/// How far a row stands off, in degrees. The lowest ones go first.
pub(crate) fn lifted(row: usize, lift: f32) -> f32 {
    let above = 2_usize.saturating_sub(row) as f32;
    let own = (lift * 1.4 - 0.2 * above).clamp(0.0, 1.0);
    own * own * (3.0 - 2.0 * own) * (LIFTS + HIGHER * above)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(held: Held, left: bool) -> Vec3 {
        held.turn * points(left)
    }

    #[test]
    fn a_stab_ends_with_the_point_ahead() {
        for part in [0.5, 1.5, 2.5, 3.2] {
            let held = hand(Bout::Stab(part), false).unwrap();
            assert!(way(held, false).z < -0.95, "{part}: {}", way(held, false));
        }
        assert!(hand(Bout::Stab(0.5), false).unwrap().at.z > 2.0 && hand(Bout::Stab(3.2), false).unwrap().at.z < -6.0);
    }

    #[test]
    fn crossed_knives_stay_level_and_pass_each_other_in_front() {
        for step in 0..=20 {
            let part = 2.9 + step as f32 / 40.0;
            for left in [false, true] {
                let held = hand(Bout::Shear(part), left).unwrap();
                assert!(way(held, left).y.abs() < 0.2, "{part} {left}: {}", way(held, left));
            }
        }
        let [from, to] = [0.5, 3.45].map(|part| hand(Bout::Shear(part), false).unwrap());
        assert!(from.at.x > 4.0 && to.at.x < -0.5, "{from:?} {to:?}");
        assert!(way(from, false).x > 0.8 && way(to, false).x < -0.6);
    }

    #[test]
    fn it_lets_go_of_a_blow_that_is_over() {
        let mut brace = Brace::default();
        (0..60).for_each(|_| brace.follow(Bout::Stab(1.5), 1.0 / 60.0));
        assert_eq!(brace.on, 1.0);
        (0..60).for_each(|_| brace.follow(Bout::Rest, 1.0 / 60.0));
        assert_eq!(brace.on, 0.0);
    }

    #[test]
    fn tiles_lift_from_below() {
        assert_eq!([0, 1, 2].map(|row| lifted(row, 0.0)), [0.0; 3]);
        assert!(lifted(2, 0.3) > lifted(0, 0.3) && lifted(0, 1.0) > lifted(2, 1.0));
        assert_eq!((row("eave1"), row("tile2"), row("tiles")), (Some(1), Some(2), None));
    }
}
