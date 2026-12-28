//! A shield that is strapped to the left forearm, and how that arm brings it up in front of the chest. The piece of it is
//! called [`BULWARK`] and hangs from the forearm, so that it goes wherever that goes. Where it hangs with the arm down, its
//! face looks away from the mech and its upper end ahead: that end is up once the forearm lies across the chest.

use bevy::math::{Affine3A, Vec3};

use crate::shape::Shape;

/// The shield itself. Only a mech with one like that has it.
pub(crate) const BULWARK: &str = "bulwark";

/// How far the upper end leans ahead of straight up with the arm down, in degrees. The models are made that way.
pub(crate) const LEANS: f32 = 75.0;

/// How long one is that must not hang like that, in meters.
pub(crate) const TOWERS: f32 = 8.0;

/// Where such a shield is in the world: the middle of its face, and from there to its edge on the right of whoever is
/// behind it and to its upper end.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub middle: Vec3,
    pub right: Vec3,
    pub up: Vec3,
}

impl Face {
    pub(crate) fn of(shape: &Shape, drawn: Affine3A) -> Option<Self> {
        if shape.is_empty() {
            return None;
        }
        let (sin, cos) = LEANS.to_radians().sin_cos();
        // It looks to the left as it is made.
        let (out, up) = (Vec3::NEG_X, Vec3::new(0.0, cos, -sin));
        let right = out.cross(up);
        let [a, b, c] = [out, up, right].map(|way| shape.along(way));
        let half = |(least, most): (f32, f32)| (most - least) / 2.0;
        let mid = |(least, most): (f32, f32)| (most + least) / 2.0;
        Some(Self {
            middle: drawn.transform_point3(out * a.1 + up * mid(b) + right * mid(c)),
            right: drawn.transform_vector3(right * half(c)),
            up: drawn.transform_vector3(up * half(b)),
        })
    }
}

/// The mech behind it: the elbow high, the forearm level across the chest, that shoulder ahead and the head down.
/// Degrees, as in the tables of mech.rs.
const BEHIND_IT: &[(&str, [f32; 3])] = &[
    ("torso", [-7.0, -16.0, 0.0]),
    ("head", [2.0, 16.0, 0.0]),
    ("shoulder_L", [8.0, 0.0, 4.0]),
    ("upper_arm_L", [66.0, 0.0, 28.0]),
    ("forearm_L", [16.0, -18.3, 49.7]),
    ("hand_L", [-6.0, 0.0, 0.0]),
    ("upper_arm_R", [-22.0, 0.0, 16.0]),
];

/// The angles `a` of the part `name`, with the shield so far up, from 0 to 1.
pub(crate) fn behind_it(name: &str, a: Vec3, up: f32) -> Vec3 {
    let there = BEHIND_IT.iter().find(|(part, _)| *part == name);
    there.map_or(a, |(_, there)| a.lerp(Vec3::from(*there), up.clamp(0.0, 1.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_parts_behind_it_move() {
        let a = Vec3::new(10.0, 2.0, 3.0);
        assert_eq!(behind_it("thigh_L", a, 1.0), a);
        assert_eq!(behind_it("forearm_L", a, 0.0), a);
        assert_eq!(behind_it("forearm_L", a, 2.0), Vec3::new(16.0, -18.3, 49.7));
        assert_eq!(behind_it("forearm_R", a, 1.0), a);
    }
}
