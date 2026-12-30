//! The enemies on foot that nobody pilots: Lancer, Drummer and Stoker. They walk, reel and go down as light.rs and
//! falls.rs have it, on legs of their own length.
//!
//! The models are those of `art/blender/land.py`, which has the same joints and says what they are in meters.

use super::{Build, Drawn, PIECES, slot};
use bevy::prelude::*;
use mech_art::light_mechs::Models;
use mech_sim::TroopKind;

/// The legs of one that walks, in meters: how high its hips are while it stands straight, how far each is to the side,
/// from hip to knee, from knee to ankle, and how high an ankle is.
#[derive(Clone, Copy)]
pub struct Bones {
    pub hips: f32,
    pub hip: f32,
    pub thigh: f32,
    pub shin: f32,
    pub ankle: f32,
}

impl Bones {
    /// Those of a Rocketeer. How a light mech moves is written for these, and is longer or shorter with them.
    pub const USUAL: Self = Self { hips: 5.4, hip: 1.5, thigh: 2.7, shin: 1.95, ankle: 0.75 };

    /// How much longer they are than the usual ones.
    pub fn longer(&self) -> f32 {
        self.hips / Self::USUAL.hips
    }

    pub fn times(self, more: f32) -> Self {
        let Self { hips, hip, thigh, shin, ankle } = self;
        Self { hips: hips * more, hip: hip * more, thigh: thigh * more, shin: shin * more, ankle: ankle * more }
    }
}

/// What one is like that walks and has a head.
pub struct Walker {
    name: &'static str,
    bones: Bones,
    /// The joint of its gun, how far ahead of that the shots leave it, and how far apart its two are.
    joint: Vec3,
    reach: f32,
    apart: f32,
    /// The joint of what it has on its back.
    extra: Option<Vec3>,
}

const LANCER: Walker = Walker {
    name: "lancer",
    bones: Bones { hips: 6.768, hip: 1.044, thigh: 2.808, shin: 2.88, ankle: 1.08 },
    joint: Vec3::new(2.088, 7.272, -0.288),
    reach: 6.88,
    apart: 0.0,
    extra: None,
};

const DRUMMER: Walker = Walker {
    name: "drummer",
    bones: Bones { hips: 6.66, hip: 1.406, thigh: 2.738, shin: 2.738, ankle: 1.184 },
    joint: Vec3::new(1.406, 7.474, -1.184),
    reach: 4.74,
    apart: 0.0,
    extra: Some(Vec3::new(0.0, 10.656, 1.924)),
};

const STOKER: Walker = Walker {
    name: "stoker",
    bones: Bones { hips: 7.056, hip: 1.932, thigh: 2.856, shin: 2.604, ankle: 1.596 },
    joint: Vec3::new(0.0, 13.524, 0.336),
    reach: 6.26,
    apart: 3.15,
    extra: None,
};

pub fn walker(kind: TroopKind) -> Option<&'static Walker> {
    match kind {
        TroopKind::Lancer => Some(&LANCER),
        TroopKind::Drummer => Some(&DRUMMER),
        TroopKind::Stoker => Some(&STOKER),
        _ => None,
    }
}

impl Walker {
    /// Gives a build its joints.
    pub fn shape(&self, build: &mut Build) {
        (build.upright, build.bones) = (true, self.bones);
        (build.joint, build.reach, build.apart) = (self.joint, self.reach, self.apart);
        build.extra = self.extra.unwrap_or(self.joint);
        (build.boxes, build.corners) = ([None; PIECES], default());
    }

    /// What it is put together from, and what is known of those pieces.
    pub fn pieces(&self, models: &Models, build: &mut Build) -> Vec<Drawn> {
        self.shape(build);
        let all = [
            (slot::HULL, false, "hull"),
            (slot::HULL, true, "eyes"),
            (slot::GUN, false, "gun"),
            (slot::GUN, true, "charge"),
            (slot::EXTRA, false, "extra"),
            (slot::THIGHS, false, "thigh_L"),
            (slot::THIGHS + 1, false, "thigh_R"),
            (slot::SHINS, false, "shin_L"),
            (slot::SHINS + 1, false, "shin_R"),
            (slot::FEET, false, "foot_L"),
            (slot::FEET + 1, false, "foot_R"),
        ];
        let named = all.map(|(slot, lit, piece)| (slot, lit, format!("{}_{piece}", self.name)));
        super::drawn(models, build, named)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::fires;
    use super::super::{Doing, Gait, blocks};
    use super::*;

    #[test]
    fn their_guns_end_about_where_the_simulation_fires_them() {
        for kind in [TroopKind::Lancer, TroopKind::Drummer, TroopKind::Stoker] {
            for modelled in [false, true] {
                let mut build = blocks::build(kind);
                if modelled {
                    walker(kind).expect("it walks").shape(&mut build);
                }
                let mut gait = Gait::default();
                let stands = Doing {
                    going: Vec3::ZERO,
                    top: 34.0,
                    grounded: true,
                    winding: false,
                    nod: 0.0,
                    in_space: false,
                    parked: false,
                    turned: 0.0,
                    longer: build.bones.longer(),
                };
                (0..60).for_each(|_| gait.step(&stands, 1.0 / 60.0));
                let gun = gait.pose(&build).at(Transform::default(), &build).0[slot::GUN];
                let end = gun.transform_point(Vec3::new(build.apart, 0.0, -build.reach));
                assert!(end.distance(fires(kind)) < 1.5, "{kind:?} fires from {} but its gun ends at {end}", fires(kind));
            }
        }
    }
}
