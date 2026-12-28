//! Guns that are worn over the forearms like sleeves, and the belts that feed them from a drum on the back. How they are
//! made, and the numbers here, are in art/blender/cloudburst.py.

use bevy::{
    math::{Affine3A, Mat3A},
    prelude::*,
};

/// A piece of a belt. The first is at the drum. Only a mech with guns like that has any.
pub(crate) const BELT: &str = "belt";
/// The missiles in a rack, which can be seen as long as they are there.
pub(crate) const SALVO: &str = "salvo";
/// How the hand is turned against the forearm in such a gun, in degrees: the barrels go on where the arm ends.
pub(crate) const GRIPS: Vec3 = Vec3::new(-90.0, 0.0, 0.0);
/// How far up the arm that hand is drawn in, in metres.
pub(crate) const IN: f32 = 2.0;
/// How long a piece of a belt is, in metres.
const LINK: f32 = 1.0;
/// Where a belt runs into the gun, from the wrist, on the right.
const INLET: Vec3 = Vec3::new(-0.5, -0.6, 4.75);
/// The way back into the tubes of the right rack, and how far spent missiles are from the mouths, in metres.
const BACK: Vec3 = Vec3::new(-0.035, -0.2, 0.979);
const EMPTY: f32 = 1.1;

/// Which piece of a belt this is, counted from the drum.
pub(crate) fn which_link(base: &str) -> Option<usize> {
    base.strip_prefix(BELT)?.parse().ok()
}

/// How far the missiles have gone into a rack that has fired `spent` of them, from 0 to 1.
pub(crate) fn sunk(left: bool, spent: f32) -> Vec3 {
    BACK * Vec3::new(if left { -1.0 } else { 1.0 }, 1.0, 1.0) * EMPTY * spent.clamp(0.0, 1.0)
}

/// A belt as it hangs between a drum and a gun, neither of which it holds back.
pub(crate) struct Belt {
    /// The four points of the curve that it follows.
    curve: [Vec3; 4],
    /// Its broad side where it begins and where it ends.
    broad: [Vec3; 2],
}

impl Belt {
    /// `drum` is where it leaves that, with the space of the chest, and `gun` is the gun. `down` is where things fall, or
    /// nothing where they don't.
    pub fn between(drum: Affine3A, gun: Affine3A, left: bool, links: usize, down: Vec3) -> Self {
        let side = if left { -1.0 } else { 1.0 };
        let (from, to) = (Vec3::from(drum.translation), gun.transform_point3(INLET * Vec3::new(side, 1.0, 1.0)));
        let (leaves, behind) = (drum.transform_vector3(Vec3::X * side), gun.transform_vector3(Vec3::Z));
        let curve = |slack: f32| {
            let hangs = down * 0.75 * slack;
            [from, from + leaves * 0.8 * slack + hangs, to + behind * slack + hangs, to]
        };
        // It is as long as it is, so the closer the gun comes, the lower it hangs.
        let long = links as f32 * LINK;
        let (mut low, mut high) = (0.15, long);
        for _ in 0..12 {
            let slack = (low + high) / 2.0;
            if length(&curve(slack)) < long { low = slack } else { high = slack }
        }
        Self { curve: curve(low), broad: [drum.transform_vector3(Vec3::Z), gun.transform_vector3(Vec3::X * side)] }
    }

    /// Where the piece with this number goes, of so many.
    pub fn link(&self, i: usize, links: usize) -> Affine3A {
        let at = |i: usize| along(&self.curve, i as f32 / links as f32);
        let (from, to) = (at(i), at(i + 1));
        let way = (to - from).normalize_or(Vec3::NEG_Y);
        let broad = self.broad[0].lerp(self.broad[1], (i as f32 + 0.5) / links as f32);
        let broad = broad.reject_from_normalized(way).normalize_or(way.any_orthonormal_vector());
        // A little longer than from one to the next, or there would be gaps where it bends.
        let long = (from.distance(to) / LINK).max(0.05) * 1.06;
        Affine3A {
            matrix3: Mat3A::from_cols(broad.into(), (way * long).into(), broad.cross(way).into()),
            translation: from.into(),
        }
    }
}

fn along([a, b, c, d]: &[Vec3; 4], t: f32) -> Vec3 {
    let s = 1.0 - t;
    *a * s * s * s + *b * 3.0 * s * s * t + *c * 3.0 * s * t * t + *d * t * t * t
}

fn length(curve: &[Vec3; 4]) -> f32 {
    const STEPS: usize = 10;
    (0..STEPS).map(|i| along(curve, i as f32 / STEPS as f32).distance(along(curve, (i + 1) as f32 / STEPS as f32))).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_belt_runs_from_the_drum_into_the_gun_and_keeps_its_length() {
        let drum = Affine3A::from_translation(Vec3::new(2.9, 10.9, 2.7));
        for (turn, at) in [(0.0, Vec3::new(4.8, 9.0, -3.0)), (-0.8, Vec3::new(5.5, 7.4, -1.0)), (0.5, Vec3::new(4.0, 11.0, -3.5))]
        {
            for left in [false, true] {
                let side = Vec3::new(if left { -1.0 } else { 1.0 }, 1.0, 1.0);
                let drum = Affine3A::from_translation(Vec3::from(drum.translation) * side);
                let gun = Affine3A::from_rotation_translation(Quat::from_rotation_x(turn), at * side);
                let belt = Belt::between(drum, gun, left, 5, Vec3::NEG_Y);
                let pieces: Vec<_> = (0..5).map(|i| belt.link(i, 5)).collect();
                assert!(pieces[0].translation.distance(drum.translation) < 0.01);
                let end = pieces[4].transform_point3(Vec3::Y * LINK);
                assert!(end.distance(gun.transform_point3(INLET * side)) < 0.2, "{end}");
                let long: f32 = pieces.iter().map(|piece| piece.transform_vector3(Vec3::Y * LINK).length()).sum();
                assert!((4.4..6.0).contains(&long), "{long}");
                assert!(pieces.iter().all(|piece| piece.is_finite() && piece.matrix3.determinant() > 0.1));
            }
        }
    }

    #[test]
    fn links_are_counted_from_the_drum() {
        assert_eq!((which_link("belt0"), which_link("belt4"), which_link("barrel")), (Some(0), Some(4), None));
    }
}
