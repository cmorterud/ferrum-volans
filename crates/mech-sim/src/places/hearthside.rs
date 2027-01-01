//! Hearthside: a city that is snowed in to the first floor, with a bunker at the end of its main street that drinks the heat
//! out of it. Only a mission goes here.
//!
//! The street runs from +z to -z: first between tall fronts, then over a square with low ones round it, then on between
//! fronts that carry too much snow, and out onto open ground round the bunker. What the bunker and the snow do is in
//! `whiteout.rs`. Here is only what stands.

use crate::arena::{Arena, Place, Solid, block};
use crate::fixtures::FixtureKind::{self, Glare, Needle, Scythe, Shelf};
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul};

/// How far it goes to each side of the middle, and up.
const HALF: i32 = 1_900;
const CEILING: i32 = 620;

/// From the middle of the street to the fronts on either side, and the same in the square.
pub const STREET: i32 = 56;
pub const SQUARE: i32 = 150;
/// The fronts stand one behind the other, so far apart, and this is the first of them and how many there are.
const ROW: i32 = 96;
const FIRST_ROW: i32 = 1_746;
const ROWS: i32 = 25;
/// Those round the square, and those whose snow comes down behind it.
const OF_THE_SQUARE: std::ops::Range<i32> = 16..19;
const LOADED: std::ops::Range<i32> = 19..24;

/// The sizes that the buildings have, along x, along z and up. They are those of the other cities, whose models stand here
/// as well.
const TALL: [[i32; 3]; 5] = [[64, 64, 130], [56, 56, 210], [72, 60, 170], [60, 60, 290], [84, 50, 90]];
const LOW: [[i32; 3]; 2] = [[84, 50, 90], [60, 60, 70]];
const BEHIND: [[i32; 3]; 7] =
    [[64, 64, 130], [80, 80, 240], [56, 56, 210], [52, 52, 350], [72, 60, 170], [60, 60, 290], [84, 50, 90]];

/// The middle of the bunker on the ground, and how far its shield is from there.
pub const BUNKER: Vec3Fp = Vec3Fp::ints(0, 0, -940);
pub const SHIELD: i32 = 76;
/// What stands under the shield: the bunker, its upper floor, and the thing that it drinks with.
pub const CASEMATE: [Solid; 3] = [block(0, -940, 76, 60, 0, 22), block(0, -944, 46, 38, 22, 36), block(0, -944, 16, 16, 36, 58)];
/// What its guns stand on.
pub const PIERS: [Solid; 4] = [
    block(-150, -700, 26, 26, 0, 40),
    block(150, -700, 26, 26, 0, 40),
    block(-270, -880, 26, 26, 0, 40),
    block(270, -880, 26, 26, 0, 40),
];
/// Trams that got no further, two of them across the street and two in the square, and the fountain in the middle of that.
pub const TRAMS: [Solid; 4] = [
    block(-22, 1_252, 52, 13, 0, 13),
    block(24, 842, 52, 13, 0, 13),
    block(-64, 158, 13, 52, 0, 13),
    block(58, 40, 13, 52, 0, 13),
];
pub const FOUNTAIN: [Solid; 2] = [block(0, 108, 40, 40, 0, 5), block(0, 108, 10, 10, 5, 26)];

/// Where the player starts, and where the one comes down who is still on guard here.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(0, 0, 1_640);
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(0, 0, -40);

/// Light mechs that were left here, how many of those are in the street and in the square, and how many at the bunker.
pub(crate) const LEFT_HERE: usize = 30;
pub const IN_THE_STREET: usize = 13;
pub const IN_THE_SQUARE: usize = 12;

/// How high the snow hangs on the fronts, and how far it reaches from there over the street and to either side.
pub const HANGS: i32 = 60;
pub const REACHES: (i32, i32) = (50, 27);

const BACK: u16 = 0x8000;
const LEFT: u16 = 0x4000;
const RIGHT: u16 = 0xC000;

/// How far along the street a row of fronts stands.
const fn along(row: i32) -> i32 {
    FIRST_ROW - ROW * row
}

/// Everything that hangs: the side of the street it is on, and where. The first six are round the square.
pub fn shelves() -> impl Iterator<Item = (i32, Vec3Fp)> {
    let of = |rows: std::ops::Range<i32>, out: i32| {
        rows.flat_map(move |row| [-1, 1].map(|side| (side, Vec3Fp::ints(side * (out - 9), HANGS, along(row)))))
    };
    of(OF_THE_SQUARE, SQUARE).chain(of(LOADED, STREET))
}

/// How many of those are round the square.
pub const OVER_THE_SQUARE: usize = 6;

/// Every building, and whether it is at the street.
pub fn buildings() -> Vec<(Solid, bool)> {
    let mut all = Vec::new();
    for row in 0..ROWS {
        let z = along(row);
        for side in [-1, 1] {
            let square = OF_THE_SQUARE.contains(&row);
            let pick = (row * 5 + if side > 0 { 2 } else { 0 } + row / 3) as usize;
            let (front, [wide, deep, tall]) = if square { (SQUARE, LOW[pick % 2]) } else { (STREET, TALL[pick % 5]) };
            all.push((block(side * (front + wide / 2), z, wide, deep, 0, tall), true));
            // And what is behind that, as far as anybody gets.
            for column in 0..4 {
                let x = front + 150 + column * 122;
                let [wide, deep, tall] = BEHIND[(row * 3 + column * 5 + row * column + side + 1) as usize % 7];
                // Some of them are only snow and what it lies on.
                if (row * 7 + column * 3 + side) % 9 != 0 {
                    all.push((block(side * x, z + (column % 2) * 12, wide, deep, 0, tall), false));
                }
            }
        }
    }
    // Round the open ground at the bunker.
    for (index, (x, z)) in
        [(430, -700), (440, -830), (430, -960), (445, -1_090), (420, -1_220), (300, -1_240), (170, -1_245), (40, -1_240)]
            .into_iter()
            .enumerate()
    {
        for side in [-1, 1] {
            let [wide, deep, tall] = TALL[(index * 2 + (side + 1) as usize) % 5];
            all.push((block(side * x, z, wide, deep, 0, tall), false));
        }
    }
    all
}

/// What nobody gets through while the shield stands: steps just under it, for feet to find. Shots meet the shield itself.
pub(crate) fn steps() -> Vec<Solid> {
    /// How high each of them is, and the ways in which its blocks reach to its edge.
    const EACH: i32 = 8;
    const WAYS: [u16; 4] = [0x0D00, 0x1A00, 0x2600, 0x3300];
    let radius = fp_int(SHIELD);
    let steps = (0..SHIELD / EACH).flat_map(|step| {
        let top = fp_int((step + 1) * EACH);
        let wide = crate::math::sqrt_wide(crate::math::wide_mul(radius, radius) - crate::math::wide_mul(top, top)) - Fp::ONE;
        WAYS.map(|way| {
            let (cos, sin) = cos_sin(way);
            let (x, z) = (mul(wide, cos), mul(wide, sin));
            let out = Vec2Fp::new(x, z);
            let bottom = Vec3Fp::up(fp_int(step * EACH));
            Solid { min: BUNKER + bottom.with_flat(-out), max: BUNKER + Vec3Fp::up(top).with_flat(out) }
        })
    });
    steps.filter(|step| step.max.x - step.min.x > 2 && step.max.z - step.min.z > 2).collect()
}

/// Where each of those who were left here stands, and which way it looks.
pub(crate) fn posts(index: usize) -> (Vec3Fp, u16) {
    const STREET_POSTS: [(i32, i32); IN_THE_STREET] = [
        (-34, 1_330),
        (30, 1_296),
        (14, 1_214),
        (-36, 1_120),
        (38, 1_070),
        (-6, 985),
        (-38, 900),
        (-12, 800),
        (36, 735),
        (-36, 690),
        (12, 610),
        (-28, 545),
        (32, 500),
    ];
    /// Under what hangs over the square, by threes.
    const UNDER: [(i32, i32); 4] = [(-1, 210), (1, 114), (-1, 18), (1, 18)];
    const AT_THE_BUNKER: [(i32, i32); 5] = [(-90, -800), (90, -800), (-150, -920), (150, -920), (0, -820)];
    if let Some((x, z)) = STREET_POSTS.get(index) {
        return (Vec3Fp::ints(*x, 0, *z), BACK);
    }
    let index = index - IN_THE_STREET;
    if index < IN_THE_SQUARE {
        let (side, z) = UNDER[index / 3];
        let off = index as i32 % 3 - 1;
        let at = Vec3Fp::ints(side * (SQUARE - 30 + off.abs() * 8), 0, z + off * 17);
        return (at, if side < 0 { RIGHT } else { LEFT });
    }
    let (x, z) = AT_THE_BUNKER[(index - IN_THE_SQUARE) % 5];
    (Vec3Fp::ints(x, 0, z), BACK)
}

/// What hangs, the guns on their piers, and the bunker's own.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp, u16)> {
    let hang = shelves().map(|(side, at)| (Shelf, at, if side < 0 { RIGHT } else { LEFT }));
    let guns = PIERS.iter().zip([Needle, Scythe, Scythe, Needle]);
    let guns = guns.map(|(pier, kind)| (kind, Vec3Fp::up(pier.max.y).with_flat(pier.middle().flat()), BACK));
    hang.chain(guns).chain([(Glare, BUNKER, BACK)]).collect()
}

pub(crate) fn hearthside() -> Arena {
    let spawns = [(START, 0), (RIVAL, BACK)];
    let stands = buildings().into_iter().map(|(building, _)| building);
    let all: Vec<Solid> = stands.chain(CASEMATE).chain(PIERS).chain(TRAMS).chain(FOUNTAIN).chain(steps()).collect();
    // Nothing of it breaks: what comes down here is snow.
    Arena::new(fp_int(HALF), fp_int(CEILING), Vec::new(), spawns).in_place(Place::Hearthside).with_changed(&[], &all, false)
}
