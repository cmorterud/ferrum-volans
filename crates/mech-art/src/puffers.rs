//! The small thrusters on the shoulders, which push the ways that the engines on the back can't swing to: two on the
//! outside of each and one on its front. Some arms are modelled with their own, and the rest get a pair of housings from
//! bolt_ons.glb that are fixed to whatever is there, like everything in [`extras`](crate::extras).

use crate::extras::{self, Fixed, Mount, Side};
use crate::shape::Shape;
use bevy::prelude::*;

/// The mouth of a thruster, in the space of the part that it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puffer {
    pub at: Vec3,
    /// The way it blows.
    pub way: Vec3,
    pub bore: f32,
}

const SHOULDER: &str = "shoulder";
/// Where the joint of the right shoulder is on the unposed mech. As in art/blender/mech.py.
const JOINT: Vec3 = Vec3::new(2.55, 13.0, 0.1);

/// The housings, and for each the bells in it, from the place where it is fixed. As in art/blender/bolt_ons.py.
const ON_THE_SIDE: Mount =
    extras::mount("puffer_side", &[SHOULDER], Side::Both, Vec3::new(10.0, -0.75, 0.0), Vec3::NEG_X).pushed_in(0.1);
const IN_FRONT: Mount =
    extras::mount("puffer_front", &[SHOULDER], Side::Both, Vec3::new(1.55, -0.45, -8.0), Vec3::Z).pushed_in(0.1);
const SIDE_BELLS: [Puffer; 2] = [
    Puffer { at: Vec3::new(0.66, -0.35, -0.36), way: Vec3::new(0.9, -0.42, 0.0), bore: 0.36 },
    Puffer { at: Vec3::new(0.66, -0.35, 0.36), way: Vec3::new(0.9, -0.42, 0.0), bore: 0.36 },
];
const FRONT_BELL: [Puffer; 1] = [Puffer { at: Vec3::new(0.22, -0.3, -0.79), way: Vec3::new(0.3, -0.3, -0.9), bore: 0.46 }];

/// Arms that are modelled with thrusters on their sides, and where those end on the unposed mech. A mech with a sword for
/// its right arm has none on the left.
const OWN: [(&str, bool, [Puffer; 2]); 3] = [
    ("journeyman", false, own([Vec3::new(5.98, 11.74, 0.62), Vec3::new(5.98, 11.74, -0.5)], Vec3::new(0.85, -0.5, 0.0), 0.36)),
    ("stonemason", false, own([Vec3::new(5.55, 11.56, 0.7), Vec3::new(5.55, 11.56, -0.55)], Vec3::new(0.8, -0.6, 0.0), 0.36)),
    ("braggart", true, own([Vec3::new(6.75, 10.74, -0.75), Vec3::new(6.75, 10.74, 0.95)], Vec3::new(0.85, -0.6, 0.0), 0.42)),
];

/// The same for arms that have all three of their own, and nothing bolted on.
const SLIM: [(&str, [Puffer; 3]); 2] = [("bailiff", WHOLE), ("wardens", UNDER)];
/// As in art/blender/verdict.py.
const WHOLE: [Puffer; 3] = [
    Puffer { at: Vec3::new(3.95, 12.1, -0.26), way: Vec3::new(0.8, -0.6, 0.0), bore: 0.24 },
    Puffer { at: Vec3::new(3.95, 12.1, 0.46), way: Vec3::new(0.8, -0.6, 0.0), bore: 0.24 },
    Puffer { at: Vec3::new(2.75, 12.72, -0.86), way: Vec3::new(0.15, -0.3, -0.95), bore: 0.24 },
];

/// Under the plate over the shoulder: THRUSTERS in art/blender/vigil.py.
const UNDER: [Puffer; 3] = [
    Puffer { at: Vec3::new(5.2, 12.55, -0.75), way: Vec3::new(0.8, -0.6, 0.0), bore: 0.27 },
    Puffer { at: Vec3::new(5.2, 12.55, 0.95), way: Vec3::new(0.8, -0.6, 0.0), bore: 0.27 },
    Puffer { at: Vec3::new(3.3, 12.75, 1.45), way: Vec3::new(0.1, -0.3, 0.95), bore: 0.27 },
];

const fn own(at: [Vec3; 2], way: Vec3, bore: f32) -> [Puffer; 2] {
    [Puffer { at: at[0], way, bore }, Puffer { at: at[1], way, bore }]
}

impl Puffer {
    fn sided(self, left: bool) -> Self {
        Self { at: extras::sided(self.at, left), way: extras::sided(self.way.normalize(), left), ..self }
    }
}

/// What a mech with these arms gets on the part of this name and shape: the housings to bolt on, and every thruster there.
pub(crate) fn on(arms: &str, part: &str, shape: &Shape) -> (Vec<Fixed>, Vec<Puffer>) {
    let (mut fixed, mut all) = (Vec::new(), Vec::new());
    let left = match part {
        "shoulder_R" => false,
        "shoulder_L" => true,
        _ => return (fixed, all),
    };
    if let Some((_, bells)) = SLIM.iter().find(|(its, _)| *its == arms) {
        all.extend(bells.map(|bell| Puffer { at: bell.at - JOINT, ..bell }.sided(left)));
        return (fixed, all);
    }
    let has = OWN.iter().find(|(its, right_only, _)| *its == arms && !(*right_only && left));
    if let Some((.., bells)) = has {
        all.extend(bells.map(|bell| Puffer { at: bell.at - JOINT, ..bell }.sided(left)));
    }
    let housings = [(ON_THE_SIDE, &SIDE_BELLS[..]), (IN_FRONT, &FRONT_BELL[..])];
    for (mount, bells) in housings.into_iter().skip(usize::from(has.is_some())) {
        let Some(at) = extras::surface(shape, &mount, left) else { continue };
        fixed.push(Fixed { model: mount.model, at, turn: Quat::IDENTITY, mirrored: left, hangs: None });
        all.extend(bells.iter().map(|bell| {
            let bell = bell.sided(left);
            Puffer { at: at + bell.at, ..bell }
        }));
    }
    (fixed, all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shoulder_has_some_that_blow_out_and_some_that_blow_ahead() {
        let mesh = Mesh::from(Cuboid::from_size(Vec3::new(3.0, 3.0, 3.0))).translated_by(Vec3::X * 1.5);
        let right = Shape::new(std::iter::once(&mesh));
        let left = Shape::new(std::iter::once(&mesh.translated_by(Vec3::X * -3.0)));
        for arms in ["journeyman", "stevedore", "braggart"] {
            for (part, shape, out) in [("shoulder_R", &right, Vec3::X), ("shoulder_L", &left, Vec3::NEG_X)] {
                let (fixed, all) = on(arms, part, shape);
                let blow = |way: Vec3| all.iter().filter(|puffer| puffer.way.dot(way) > 0.75).count();
                assert_eq!((blow(out), blow(Vec3::NEG_Z), all.len()), (2, 1, 3), "{arms}, {part}");
                assert!(!fixed.is_empty() && fixed.iter().all(|piece| piece.mirrored == (out.x < 0.0)));
            }
            assert!(on(arms, "torso", &right).1.is_empty());
        }
    }
}
