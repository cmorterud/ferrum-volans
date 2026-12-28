//! What is left of a fleet and the harbour it died over, in orbit. There is no ground: everybody flies, and
//! what that is like is in `space.rs`.
//!
//! The harbour's hub floats in the middle, with a gate through it. Each side starts over the deck of a
//! carrier. Those and a few plates float level and can be stood on. Everything else is tilted every way.

use crate::arena::{Arena, Place, Solid, block};
use crate::hulks::Hulk;
use crate::math::{Vec3Fp, fp_int};
use crate::props::{Prop, PropKind, boxed};
use crate::space::Space;

/// Half way between the bottom of play and its top, where the fight begins.
const LEVEL: i32 = 350;

// Each wreck's blocks, seen from its own middle. art/blender/drift.py reads them from here, and dresses
// them as one model with the name in the comment.

/// hub
const HUB: &[Solid] = &[
    // A deck in four pieces round the gate.
    block(0, 105, 300, 90, -10, 10),
    block(0, -105, 300, 90, -10, 10),
    block(105, 0, 90, 120, -10, 10),
    block(-105, 0, 90, 120, -10, 10),
    // A tower on two of its corners, up and down.
    block(-112, 112, 56, 56, 10, 190),
    block(112, -112, 56, 56, 10, 190),
    block(112, 112, 56, 56, -190, -10),
    block(-112, -112, 56, 56, -190, -10),
    // What holds each pair together at its end.
    block(-112, 0, 30, 168, 150, 176),
    block(112, 0, 30, 168, 150, 176),
    block(112, 0, 30, 168, -176, -150),
    block(-112, 0, 30, 168, -176, -150),
];

/// carrier
pub(super) const CARRIER: &[Solid] = &[
    block(0, 0, 90, 300, -14, 0),
    block(0, 20, 64, 250, -52, -14),
    block(36, 60, 18, 70, 0, 38),
    block(36, 66, 10, 24, 38, 74),
    block(0, 158, 50, 40, -46, -10),
];

/// bow
pub(super) const BOW: &[Solid] = &[
    block(20, 0, 170, 64, -30, 28),
    block(-95, 0, 70, 42, -22, 18),
    block(-150, 0, 44, 22, -14, 8),
    block(60, 0, 70, 36, 28, 54),
    block(78, 0, 22, 20, 54, 92),
    block(10, 0, 110, 16, -52, -30),
];

/// ribs
pub(super) const RIBS: &[Solid] = &[
    block(0, 0, 330, 18, -62, -44),
    block(-140, 48, 12, 14, -56, 40),
    block(-140, -48, 12, 14, -56, 40),
    block(-84, 56, 12, 14, -56, 56),
    block(-84, -56, 12, 14, -56, 56),
    block(-84, 0, 12, 126, 56, 68),
    block(-28, 58, 12, 14, -56, 60),
    block(-28, -58, 12, 14, -56, 60),
    block(-28, 0, 12, 130, 60, 72),
    block(28, 58, 12, 14, -56, 60),
    block(28, -58, 12, 14, -56, 18),
    block(84, 56, 12, 14, -56, 56),
    block(84, -56, 12, 14, -56, 56),
    block(84, 0, 12, 126, 56, 68),
    block(140, 48, 12, 14, -56, 14),
    block(140, -48, 12, 14, -56, 40),
    block(0, 0, 300, 130, -56, -48),
];

/// drive
pub(super) const DRIVE: &[Solid] = &[
    block(0, 0, 100, 110, -48, 48),
    block(-68, 0, 36, 80, -34, 34),
    block(74, 30, 48, 46, 2, 48),
    block(74, -30, 48, 46, 2, 48),
    block(74, 30, 48, 46, -48, -2),
    block(74, -30, 48, 46, -48, -2),
    block(-6, 0, 70, 12, 48, 96),
];

/// turret
pub(super) const TURRET: &[Solid] = &[
    block(-20, 0, 84, 76, -14, 22),
    block(-24, 0, 50, 50, -40, -14),
    block(76, 22, 108, 12, -2, 10),
    block(76, 0, 108, 12, -2, 10),
    block(60, -22, 76, 12, -2, 10),
];

/// slab
pub(super) const SLAB: &[Solid] = &[block(0, 0, 150, 96, -5, 5), block(48, -6, 34, 60, 5, 15)];

/// spoke
pub(super) const SPOKE: &[Solid] =
    &[block(0, 0, 40, 40, -150, 110), block(0, 0, 120, 60, 110, 150), block(0, 0, 66, 66, -40, -10), block(0, 0, 66, 66, 50, 80)];

struct Float {
    name: &'static str,
    blocks: &'static [Solid],
    at: [i32; 3],
    /// Yaw, pitch and roll in degrees.
    turn: [i32; 3],
}

const fn float(name: &'static str, blocks: &'static [Solid], at: [i32; 3], turn: [i32; 3]) -> Float {
    Float { name, blocks, at, turn }
}

/// The near side's wrecks: x, height and z of the middle of each. All have a twin on the far side.
const NEAR_SIDE: &[Float] = &[
    // Under the start.
    float("carrier", CARRIER, [0, LEVEL - 62, 520], [0, 0, 0]),
    // Between the start and the middle, off the line between the two.
    float("ribs", RIBS, [-235, LEVEL + 24, 330], [64, 8, -14]),
    float("turret", TURRET, [130, LEVEL + 74, 262], [205, -16, 28]),
    float("slab", SLAB, [100, LEVEL - 88, 244], [30, 24, 12]),
    float("slab", SLAB, [-60, LEVEL + 150, 330], [100, -30, 38]),
    // To the right of it.
    float("bow", BOW, [330, LEVEL - 40, 300], [118, -18, 22]),
    float("drive", DRIVE, [420, LEVEL + 140, 60], [38, 22, -30]),
    float("spoke", SPOKE, [250, LEVEL + 170, 480], [10, 34, 52]),
    float("slab", SLAB, [330, LEVEL - 190, 110], [0, 0, 0]),
    // To the left.
    float("bow", BOW, [-400, LEVEL + 190, 420], [250, 14, -34]),
    float("drive", DRIVE, [-330, LEVEL - 190, 330], [160, -26, 12]),
    float("turret", TURRET, [-452, LEVEL + 6, 116], [330, 30, -50]),
    float("spoke", SPOKE, [-190, LEVEL - 210, 170], [70, -58, 20]),
    // Further out.
    float("ribs", RIBS, [612, LEVEL - 74, 420], [140, -20, 30]),
    float("bow", BOW, [640, LEVEL + 200, 640], [40, 30, 14]),
    float("drive", DRIVE, [-640, LEVEL + 40, 560], [290, 12, 40]),
    float("spoke", SPOKE, [-660, LEVEL - 160, 230], [20, 40, -36]),
    float("slab", SLAB, [-560, LEVEL + 120, 300], [90, 0, 0]),
    float("slab", SLAB, [700, LEVEL + 110, 160], [200, 46, -20]),
    float("turret", TURRET, [330, LEVEL + 40, 700], [75, 20, 65]),
    float("ribs", RIBS, [-300, LEVEL - 60, 720], [8, 28, -44]),
];

/// Something that floats: a prop by the middle of it, and its size.
const fn afloat(kind: PropKind, at: [i32; 3], size: [i32; 3]) -> Prop {
    boxed(kind, at[0], at[2], size[0], size[2], at[1] - size[1] / 2, size[1])
}

const fn cargo(x: i32, up: i32, z: i32) -> Prop {
    afloat(PropKind::Cargo, [x, LEVEL + up, z], [8, 8, 16])
}

const fn crosswise(x: i32, up: i32, z: i32) -> Prop {
    afloat(PropKind::Cargo, [x, LEVEL + up, z], [16, 8, 8])
}

const fn fuel(x: i32, up: i32, z: i32) -> Prop {
    afloat(PropKind::Tank, [x, LEVEL + up, z], [10, 14, 10])
}

const fn plate(x: i32, up: i32, z: i32) -> Prop {
    afloat(PropKind::Barrier, [x, LEVEL + up, z], [24, 9, 4])
}

const fn edgewise(x: i32, up: i32, z: i32) -> Prop {
    afloat(PropKind::Barrier, [x, LEVEL + up, z], [4, 9, 24])
}

const LOOSE: &[Prop] = &[
    // What was on the carrier's deck when it was hit, still drifting off over it.
    cargo(-30, -30, 396),
    cargo(-44, 12, 408),
    crosswise(38, -14, 398),
    cargo(58, 22, 380),
    crosswise(-70, 34, 372),
    fuel(-96, -6, 430),
    fuel(-112, 8, 442),
    // A line of tanks spilled from the hub toward the start. One sets off the next.
    fuel(-166, 0, 40),
    fuel(-180, 14, 64),
    fuel(-194, 22, 88),
    fuel(-60, -44, 176),
    fuel(-44, -56, 194),
    fuel(-26, -64, 212),
    // Containers in a trail across the middle.
    cargo(44, 40, 140),
    cargo(62, 52, 158),
    crosswise(84, 46, 176),
    cargo(30, 64, 170),
    crosswise(10, 76, 196),
    cargo(-20, 60, 210),
    cargo(-42, 82, 226),
    crosswise(190, 20, 190),
    cargo(212, 34, 176),
    cargo(230, 12, 160),
    crosswise(206, 0, 214),
    // Plates off a hull, to hide behind for as long as they last.
    plate(-30, 0, 270),
    plate(-58, 4, 268),
    plate(-44, 14, 270),
    plate(50, -20, 320),
    plate(78, -16, 322),
    edgewise(178, 60, 90),
    edgewise(180, 70, 118),
    plate(-120, 60, 150),
    plate(-92, 66, 148),
    edgewise(-300, 40, 110),
    edgewise(-302, 30, 82),
    plate(400, -90, 220),
    plate(428, -84, 222),
    // In the ribs of the great wreck, which was carrying it all.
    cargo(-236, 8, 340),
    crosswise(-250, 30, 322),
    fuel(-214, 36, 316),
    // Out to the sides.
    cargo(300, 90, 220),
    crosswise(322, 104, 232),
    cargo(344, 82, 216),
    fuel(306, 60, 180),
    fuel(326, 52, 166),
    cargo(-300, 120, 210),
    crosswise(-322, 132, 196),
    cargo(-280, 142, 190),
    fuel(-360, 60, 260),
    fuel(-376, 48, 276),
    cargo(-480, -60, 240),
    crosswise(-500, -44, 256),
    fuel(-486, -84, 226),
    cargo(520, 40, 300),
    crosswise(540, 56, 316),
    fuel(500, 90, 250),
    fuel(516, 104, 236),
    cargo(180, -110, 420),
    crosswise(200, -96, 436),
    fuel(160, -130, 400),
    cargo(-160, 170, 440),
    crosswise(-180, 186, 452),
    fuel(-140, 200, 430),
    cargo(450, 60, 520),
    cargo(470, 76, 540),
    fuel(480, 40, 560),
    cargo(-460, -90, 520),
    cargo(-440, -110, 540),
    fuel(-420, -80, 560),
];

pub(crate) fn drift() -> Arena {
    let new = |float: &Float| {
        let [x, y, z] = float.at;
        Hulk::new(float.name, float.blocks, Vec3Fp::ints(x, y, z), float.turn)
    };
    let mut hulks = vec![new(&float("hub", HUB, [0, LEVEL, 0], [0, 0, 0]))];
    let near: Vec<Hulk> = NEAR_SIDE.iter().map(new).collect();
    hulks.extend(near.iter().cloned());
    hulks.extend(near.iter().map(Hulk::across_the_middle));
    let far = LOOSE.iter().map(|prop| Prop { solid: prop.solid.across_the_middle(), ..*prop });
    let props = LOOSE.iter().copied().chain(far).collect();
    // High enough that a launch straight ahead goes over the harbour's deck, between its towers.
    let spawns = [(Vec3Fp::ints(0, LEVEL + 30, 440), 0), (Vec3Fp::ints(0, LEVEL + 30, -440), 0x8000)];
    Arena::new(fp_int(940), fp_int(2 * LEVEL), Vec::new(), spawns)
        .in_space(Place::Drift, Space { edge: fp_int(150) }, hulks)
        .with_props(props)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Fp;

    /// Points all over a wreck, close enough together that nothing a mech could be caught in is missed.
    fn points(hulk: &Hulk) -> Vec<Vec3Fp> {
        let along = |from: Fp, to: Fp| {
            let steps: i32 = ((to - from) / 12).to_num::<i32>() + 1;
            (0..=steps).map(move |step| from + (to - from) * step / steps)
        };
        let of = |block: &Solid| {
            let (a, b) = (block.min, block.max);
            let mut all = Vec::new();
            for x in along(a.x, b.x) {
                for y in along(a.y, b.y) {
                    all.extend(along(a.z, b.z).map(|z| hulk.middle + hulk.world(Vec3Fp::new(x, y, z))));
                }
            }
            all
        };
        hulk.blocks.iter().flat_map(of).collect()
    }

    /// A mech is 16 m tall. Anywhere it fits between two wrecks it can get out again.
    #[test]
    fn a_mech_fits_between_any_two_wrecks() {
        let arena = drift();
        for (index, hulk) in arena.hulks.iter().enumerate().take(1 + NEAR_SIDE.len()) {
            let points = points(hulk);
            for (other, near) in arena.hulks.iter().enumerate().filter(|(other, _)| *other != index) {
                let tight = points.iter().find(|at| near.is_near(**at, fp_int(24)));
                assert!(tight.is_none(), "{} {index} and {} {other} are too close at {tight:?}", hulk.name, near.name);
            }
        }
    }

    #[test]
    fn the_starts_and_what_floats_are_clear_of_the_wrecks() {
        let arena = drift();
        for (start, _) in arena.spawns {
            assert!(arena.is_open(start + Vec3Fp::up(fp_int(8)), fp_int(45)));
        }
        for prop in arena.props() {
            let half = prop.solid.max - prop.solid.middle();
            let room = half.x.min(half.y).min(half.z);
            let hulk = arena.hulks.iter().find(|hulk| hulk.is_near(prop.solid.middle(), room));
            assert!(hulk.is_none(), "{prop:?} is in {}", hulk.unwrap().name);
        }
    }
}
