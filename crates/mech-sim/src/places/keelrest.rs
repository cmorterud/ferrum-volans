//! Keelrest: a harbour on the floor of a sea, where ships that dive were kept. Only a mission goes here.
//!
//! A road with lamps runs from +z to -z: down a canyon between wrecks, through the pens where the ships lay, and out into a
//! round basin with a trench behind it. The rock to both sides of that is as good as endless. What goes on here is in
//! `deep.rs`, and what the water does is in `water.rs`. Here is only what stands.

use crate::arena::{Arena, Place, Solid, block};
use crate::fixtures::FixtureKind::{self, Cradle, Mine};
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int};

/// How far it goes to each side of the middle, and up.
const HALF: i32 = 1_600;
pub const CEILING: i32 = 460;
/// How high the rock is to both sides.
pub const CLIFF: i32 = 150;
/// Where the ground ends and the trench begins, and how deep that is for whoever gets into it.
pub const TRENCH: i32 = -1_330;
pub const DEEP: i32 = -260;
/// The surface is so high over the ground.
pub const SURFACE: i32 = 1_140;

/// How far the open ground reaches to the left and to the right at a few places along the way. In between it goes straight.
const SIDES: &[(i32, i32, i32)] = &[
    (1_600, -90, 90),
    (1_420, -100, 100),
    (1_330, -62, 70),
    (1_200, -40, 104),
    (1_060, -92, 58),
    (920, -118, 34),
    (790, -66, 84),
    (690, -70, 78),
    (620, -150, 150),
    (150, -150, 150),
    (100, -76, 76),
    (20, -80, 80),
    (-60, -270, 270),
    (-160, -420, 420),
    (-300, -540, 540),
    (-460, -614, 614),
    (-640, -640, 640),
    (-820, -614, 614),
    (-980, -560, 560),
    (-1_140, -560, 560),
    (-1_330, -700, 700),
    (-1_600, -1_500, 1_500),
];
/// The rock is made of blocks so long.
const STEP: i32 = 20;

/// The middle of the basin, how far out the submarine circles in it, and how far from the middle those cradles are that
/// aren't under that circle.
pub const BASIN: Vec3Fp = Vec3Fp::ints(0, 0, -640);
pub const CIRCLE: i32 = 330;
const INNER: i32 = 135;
/// Cradles under the circle, and nearer to the middle.
const OUTSIDE: usize = 8;
const INSIDE: usize = 4;
pub const CRADLES: usize = OUTSIDE + INSIDE;

/// Where the player starts sinking, and where the one stands who still has the watch.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(0, 290, 1_470);
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(0, 0, 250);

/// Light mechs that were left at the road, and those that the submarine has aboard.
pub const ON_THE_ROAD: usize = 12;
pub const ABOARD: usize = 8;

/// Ships that lie across the road and beside it: where, and how wide, deep and high what is left of each is.
pub const WRECKS: [Solid; 5] = [
    block(-34, 1_262, 26, 74, 0, 20),
    block(66, 1_130, 30, 60, 0, 24),
    block(-62, 985, 64, 24, 0, 22),
    block(-14, 862, 24, 62, 0, 18),
    block(44, 742, 54, 22, 0, 20),
];
/// The docks of the pens: a long pier on either side, and the posts of the roof that once was over them.
pub const PIERS: [Solid; 2] = [block(-128, 390, 44, 380, 0, 12), block(128, 390, 44, 380, 0, 12)];
pub const POSTS: [Solid; 8] = [
    block(-100, 540, 12, 12, 0, 92),
    block(100, 540, 12, 12, 0, 92),
    block(-100, 440, 12, 12, 0, 92),
    block(100, 440, 12, 12, 0, 92),
    block(-100, 340, 12, 12, 0, 92),
    block(100, 340, 12, 12, 0, 92),
    block(-100, 240, 12, 12, 0, 92),
    block(100, 240, 12, 12, 0, 92),
];
/// Rocks in the basin that are good to stand behind. None is so high that a keel would touch it.
pub const ROCKS: [Solid; 14] = [
    block(0, -150, 46, 26, 0, 32),
    block(-170, -240, 40, 30, 0, 36),
    block(184, -262, 34, 40, 0, 32),
    block(-60, -372, 30, 36, 0, 28),
    block(104, -420, 40, 26, 0, 34),
    block(-420, -500, 44, 36, 0, 38),
    block(430, -560, 40, 44, 0, 36),
    block(-232, -610, 30, 40, 0, 32),
    block(226, -700, 32, 38, 0, 34),
    block(0, -640, 44, 30, 0, 30),
    block(-430, -800, 40, 40, 0, 34),
    block(92, -872, 42, 28, 0, 30),
    block(-130, -940, 34, 34, 0, 36),
    block(300, -1_010, 46, 34, 0, 36),
];
/// Mines that hang over the road on their chains: where, and how high.
const MINES: [(i32, i32, i32); 15] = [
    (22, 24, 1_236),
    (44, 34, 1_214),
    (8, 30, 1_190),
    (-14, 22, 1_082),
    (-44, 30, 1_066),
    (14, 36, 1_052),
    (-90, 26, 940),
    (-64, 34, 918),
    (-30, 26, 930),
    (10, 30, 902),
    (-52, 24, 800),
    (26, 32, 806),
    (-20, 30, 776),
    (58, 28, 786),
    (4, 26, 700),
];

/// How far the open ground reaches to the left and to the right here.
pub fn sides(z: i32) -> (i32, i32) {
    let after = SIDES.iter().position(|(at, ..)| *at <= z).unwrap_or(SIDES.len() - 1).max(1);
    let ((from, left, right), (to, next_left, next_right)) = (SIDES[after - 1], SIDES[after]);
    let gone = (from - z).clamp(0, from - to);
    let along = |here: i32, there: i32| here + (there - here) * gone / (from - to);
    (along(left, next_left), along(right, next_right))
}

/// Everything to both sides of the way, in blocks that lie behind one another.
fn cliffs() -> Vec<Solid> {
    let rows = (TRENCH..HALF).step_by(STEP as usize);
    let blocks = rows.flat_map(|z| {
        let (middle, next) = (z + STEP / 2, (z + STEP).min(HALF));
        let (left, right) = sides(middle);
        let of = |from: i32, to: i32| Solid { min: Vec3Fp::ints(from, 0, z), max: Vec3Fp::ints(to, CLIFF, next) };
        [of(-HALF, left), of(right, HALF)]
    });
    blocks.filter(|block| block.max.x > block.min.x).collect()
}

/// Where a cradle with a mine in it stands.
pub fn cradle(index: usize) -> Vec3Fp {
    let (out, angle) = if index < OUTSIDE {
        (CIRCLE, (index * 0x1_0000 / OUTSIDE) as u16)
    } else {
        (INNER, ((index - OUTSIDE) * 0x1_0000 / INSIDE) as u16 + 0x1000)
    };
    let (cos, sin) = cos_sin(angle);
    BASIN + Vec3Fp::ZERO.with_flat(Vec2Fp::new(cos, sin).scaled(fp_int(out)))
}

/// Where each of those who were left at the road stands. They look up it.
pub(crate) fn posts(index: usize) -> (Vec3Fp, u16) {
    /// By threes, each under a few mines.
    const AT: [(i32, i32); ON_THE_ROAD] = [
        (20, 1_214),
        (44, 1_190),
        (2, 1_176),
        (-20, 1_062),
        (-48, 1_044),
        (10, 1_030),
        (-84, 918),
        (-46, 906),
        (-4, 894),
        (-36, 784),
        (14, 770),
        (44, 790),
    ];
    let (x, z) = AT[index % ON_THE_ROAD];
    (Vec3Fp::ints(x, 0, z), 0x8000)
}

/// The mines over the road, and then those in their cradles.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp, u16)> {
    let hang = MINES.iter().map(|(x, y, z)| (Mine, Vec3Fp::ints(*x, *y, *z), 0));
    hang.chain((0..CRADLES).map(|index| (Cradle, cradle(index), 0))).collect()
}

pub(crate) fn keelrest() -> Arena {
    let ground = Solid { min: Vec3Fp::ints(-HALF, DEEP, TRENCH), max: Vec3Fp { y: Fp::ZERO, ..Vec3Fp::ints(HALF, 0, HALF) } };
    let all: Vec<Solid> = [ground].into_iter().chain(cliffs()).chain(WRECKS).chain(PIERS).chain(POSTS).chain(ROCKS).collect();
    let spawns = [(START, 0), (RIVAL, 0x8000)];
    // None of it breaks: it lies still since long ago.
    Arena::new(fp_int(HALF), fp_int(CEILING), Vec::new(), spawns)
        .in_place(Place::Keelrest)
        .with_floor(fp_int(DEEP))
        .with_changed(&[], &all, false)
        .under_water()
}
