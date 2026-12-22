//! Where the fight happens: a flat stretch of a colony's outer hull with solid blocks on it.

use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int};

/// A block nothing passes through.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Solid {
    pub min: Vec3Fp,
    pub max: Vec3Fp,
}

impl Solid {
    /// The nearest point of this block to `at`, seen from above.
    pub fn nearest(&self, at: Vec2Fp) -> Vec2Fp {
        Vec2Fp::new(at.x.clamp(self.min.x, self.max.x), at.z.clamp(self.min.z, self.max.z))
    }

    /// Whether a circle on the ground plane reaches over this block.
    pub fn under(&self, at: Vec2Fp, radius: Fp) -> bool {
        (at - self.nearest(at)).length_squared() < crate::math::wide_mul(radius, radius)
    }
}

/// The floor is y = 0. The play area is a square around the middle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arena {
    /// From the middle to each edge.
    pub half: Fp,
    /// No mech's feet go higher than this.
    pub ceiling: Fp,
    pub solids: Vec<Solid>,
    /// Each side's starting place and the way it faces.
    pub spawns: [(Vec3Fp, u16); 2],
}

/// A block by its middle on the ground, its size, and the height of its underside, in metres.
const fn block(x: i32, z: i32, wide: i32, deep: i32, bottom: i32, top: i32) -> Solid {
    Solid { min: Vec3Fp::ints(x - wide / 2, bottom, z - deep / 2), max: Vec3Fp::ints(x + wide / 2, top, z + deep / 2) }
}

/// Blocks on the near side. Each has a twin turned half way round the middle, so neither side
/// starts with the better ground.
const NEAR_SIDE: &[Solid] = &[
    // The middle: low steps to skim over, then a pair of masts to circle.
    block(0, 60, 120, 40, 0, 2),
    block(0, 60, 80, 20, 2, 4),
    block(110, 40, 24, 24, 0, 130),
    // A bridge to boost under, land on or fight along.
    block(-150, 150, 20, 28, 0, 42),
    block(-330, 150, 20, 28, 0, 42),
    block(-240, 150, 240, 36, 42, 52),
    // A block of towers with streets between them.
    block(240, 190, 56, 56, 0, 95),
    block(330, 190, 56, 56, 0, 150),
    block(240, 280, 56, 56, 0, 60),
    block(330, 280, 56, 56, 0, 112),
    block(430, 235, 48, 130, 0, 44),
    // A stair of rooftops, each a jump above the last.
    block(-420, 260, 60, 60, 0, 16),
    block(-420, 330, 60, 60, 0, 34),
    block(-420, 400, 60, 60, 0, 56),
    block(-340, 420, 60, 60, 0, 82),
    // Waist-high to chest-high cover in the open.
    block(-60, 200, 40, 10, 0, 12),
    block(60, 260, 10, 48, 0, 12),
    block(-90, 320, 48, 10, 0, 20),
    block(90, 370, 48, 10, 0, 20),
    block(40, 330, 24, 24, 0, 9),
    block(150, 110, 16, 60, 0, 18),
    block(-90, 90, 16, 40, 0, 18),
    // Long hull ribs down one flank, a lane between them.
    block(480, 60, 14, 190, 0, 30),
    block(540, 60, 14, 190, 0, 30),
    // Outer blocks, spaced wide: room for an afterburner to run between them.
    block(700, 700, 120, 120, 0, 210),
    block(860, 520, 70, 160, 0, 84),
    block(480, 820, 200, 60, 0, 64),
    block(-760, 640, 140, 100, 0, 150),
    block(-880, 860, 80, 80, 0, 240),
    block(-520, 840, 60, 200, 0, 48),
    block(780, 200, 90, 90, 0, 128),
    block(-740, 260, 60, 220, 0, 70),
    block(0, 760, 260, 24, 0, 24),
    block(170, 640, 40, 40, 0, 74),
    block(-170, 680, 40, 40, 0, 74),
    // A gate wide enough to launch through.
    block(-90, 560, 20, 40, 0, 80),
    block(90, 560, 20, 40, 0, 80),
    block(0, 560, 200, 40, 80, 96),
    block(520, 480, 90, 90, 0, 170),
    block(-540, 520, 70, 70, 0, 120),
    block(200, 480, 130, 40, 0, 26),
    block(-220, 500, 40, 90, 0, 38),
];

impl Arena {
    /// The first arena: 2 km across, because an afterburner covers half of that.
    pub fn colony() -> Self {
        let mut solids = NEAR_SIDE.to_vec();
        solids.extend(
            NEAR_SIDE
                .iter()
                .map(|s| Solid { min: Vec3Fp::new(-s.max.x, s.min.y, -s.max.z), max: Vec3Fp::new(-s.min.x, s.max.y, -s.min.z) }),
        );
        Self {
            half: fp_int(1000),
            ceiling: fp_int(450),
            solids,
            spawns: [(Vec3Fp::ints(0, 0, 440), 0), (Vec3Fp::ints(0, 0, -440), 0x8000)],
        }
    }

    /// A bare floor, for tests and measurements.
    pub fn flat(half: i32) -> Self {
        Self { half: fp_int(half), ceiling: fp_int(1000), solids: Vec::new(), spawns: [(Vec3Fp::ZERO, 0); 2] }
    }
}
