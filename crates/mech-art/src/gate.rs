//! A shield in two halves, one on each forearm, that close in front of the mech like a gate, and the gun in its chest that
//! comes out through the seam. The halves are called [`POSTERN`], and the pieces are in art/blender/vigil.py.
//!
//! With the arms down they hang on the outside of those, upright however the arm is bent. Shut, they stand before the chest
//! whatever the arms do, so that they always meet, and the hands go to the bars on the back of them.

use bevy::math::{Affine3A, Quat, Vec3};

/// Half of such a shield. The mesh is made the way it stands when it is shut.
pub(crate) const POSTERN: &str = "postern";

/// From the chest's joint to the pivot of the right half, shut, as in art/blender/vigil.py.
const LEAF: Vec3 = Vec3::new(1.75, -0.7, -4.55);
/// The bar on the back of it that the fist closes round, from there.
const GRIP: Vec3 = Vec3::new(0.25, 1.1, 1.15);
/// Where a strap holds it, and where that is on the forearm, from the elbow.
const STRAP: Vec3 = Vec3::new(0.1, -1.0, 1.05);
const ARM: Vec3 = Vec3::new(1.45, -1.5, 0.0);
/// How far the barrel comes out.
pub(crate) const OUT: f32 = 4.3;
/// How far each half moves aside for that, and how many degrees it turns.
const ASIDE: f32 = 0.72;
const TURNS: f32 = 9.0;
/// Degrees that they lean back on the arms, the upper end toward the shoulder.
const LEANS: f32 = 4.0;

fn sided(at: Vec3, left: bool) -> Vec3 {
    if left { at * Vec3::new(-1.0, 1.0, 1.0) } else { at }
}

/// Where a half hangs on its arm. `turn` is how the body stands, and `forearm` where that arm is.
pub(crate) fn on_the_arm(left: bool, turn: Quat, forearm: Affine3A) -> Affine3A {
    let side = if left { 1.0 } else { -1.0 };
    let turn = turn * Quat::from_rotation_y(side * 84f32.to_radians()) * Quat::from_rotation_z(-side * LEANS.to_radians());
    Affine3A::from_rotation_translation(turn, forearm.transform_point3(sided(ARM, left)) - turn * sided(STRAP, left))
}

/// Where it stands when it is shut, `apart` from the other one or not, from 0 to 1. `chest` is where the chest's joint is.
pub(crate) fn shut(left: bool, turn: Quat, chest: Vec3, apart: f32) -> Affine3A {
    let side = if left { -1.0 } else { 1.0 };
    let at = sided(LEAF, left) + Vec3::X * side * ASIDE * apart;
    let turned = turn * Quat::from_rotation_y(-side * (TURNS * apart).to_radians());
    Affine3A::from_rotation_translation(turned, chest + turn * at)
}

/// Where the right half goes when that hand is needed for something else: flat on the back.
pub(crate) fn on_the_back(chest: Affine3A) -> Affine3A {
    chest * Affine3A::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(0.3, 0.2, 3.9))
}

/// The fist that holds a half which is there: its place, and how it is turned. The palm looks inwards and the thumb is up.
pub(crate) fn held(left: bool, leaf: Affine3A) -> (Vec3, Quat) {
    let side = if left { -1.0 } else { 1.0 };
    let turn = leaf.to_scale_rotation_translation().1;
    (leaf.transform_point3(sided(GRIP, left)), turn * Quat::from_rotation_y(side * 0.35) * Quat::from_rotation_x(1.4))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_halves_meet_and_the_hands_reach_them() {
        let chest = Vec3::new(0.0, 9.9, 0.0);
        let [right, left] = [false, true].map(|left| shut(left, Quat::IDENTITY, chest, 0.0));
        // The seam is this far from either pivot.
        let seams = [right.transform_point3(Vec3::NEG_X * LEAF.x), left.transform_point3(Vec3::X * LEAF.x)];
        assert!(seams[0].distance(seams[1]) < 1e-4);
        // The shoulders are at 4.05 and an arm is a little over 6 m long.
        for (left, leaf) in [(false, right), (true, left)] {
            let far = held(left, leaf).0.distance(sided(Vec3::new(4.05, 13.0, 0.1), left));
            assert!((2.0..6.0).contains(&far), "{far} m");
        }
    }
}
