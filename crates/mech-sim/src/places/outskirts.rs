//! The outskirts of a city, and the Ostinato, a fortress that walks through them. Only a mission goes here.
//!
//! The fortress comes from -z and marches toward the city at +z. It hangs between six spars that go right
//! through it, each as long as a tower is tall, and it goes along on them like a boat that is poled. What moves it and
//! what it does is in `giant.rs`. Here are its shape, what stands on it, and the ground.

use crate::arena::{Arena, Place, Solid, block};
use crate::fixtures::FixtureKind::{self, Ankle, Furnace, Lock, Needle, Rake, Scythe};
use crate::math::{Vec3Fp, fp_int};
use crate::props::{Prop, PropKind, boxed};

/// How far the outskirts go to each side of the middle, and up.
const HALF: i32 = 2_600;
const CEILING: i32 = 950;
/// Where the city itself begins. The fortress must not get here with its bow.
pub(crate) const LINE: i32 = 1_500;

// The fortress, seen from the middle of its main deck, with its bow toward +z. art/blender/ostinato.py reads the
// blocks from here, and dresses them as one model with the name in the comment.

/// hull
pub(crate) const HULL: &[Solid] = &[
    // The keel, and the floor of the hall.
    block(0, 0, 60, 420, -158, -130),
    block(0, -5, 230, 270, -130, -115),
    // The sides of the hall, and what is behind it.
    block(-100, -5, 30, 270, -115, -15),
    block(100, -5, 30, 270, -115, -15),
    block(0, -195, 230, 110, -130, -15),
    // The bow, with a way out through it, and the beak over that.
    block(-75, 190, 80, 120, -130, -15),
    block(75, 190, 80, 120, -130, -15),
    block(0, 190, 70, 120, -130, -115),
    block(0, 190, 70, 120, -55, -15),
    block(0, 275, 140, 50, -55, -8),
    block(0, 318, 104, 36, -52, -10),
    block(0, 358, 68, 44, -46, -14),
    // The main deck, round the shaft.
    block(0, 92, 230, 316, -15, 0),
    block(0, -182, 230, 136, -15, 0),
    block(-70, -90, 90, 48, -15, 0),
    block(70, -90, 90, 48, -15, 0),
    // What holds the spars.
    block(-140, -170, 50, 64, -78, -5),
    block(-140, 0, 50, 64, -78, -5),
    block(-140, 170, 50, 64, -78, -5),
    block(140, -170, 50, 64, -78, -5),
    block(140, 0, 50, 64, -78, -5),
    block(140, 170, 50, 64, -78, -5),
    // The keep, in steps round the shaft.
    block(0, -28, 190, 76, 0, 45),
    block(0, -152, 190, 76, 0, 45),
    block(-60, -90, 70, 48, 0, 45),
    block(60, -90, 70, 48, 0, 45),
    block(0, -40, 146, 52, 45, 90),
    block(0, -140, 146, 52, 45, 90),
    block(-49, -90, 48, 48, 45, 90),
    block(49, -90, 48, 48, 45, 90),
    block(0, -52, 102, 28, 90, 135),
    block(0, -128, 102, 28, 90, 135),
    block(-38, -90, 26, 48, 90, 135),
    block(38, -90, 26, 48, 90, 135),
    // Its funnels.
    block(-38, -226, 24, 24, 0, 84),
    block(0, -226, 24, 24, 0, 104),
    block(38, -226, 24, 24, 0, 84),
    // On the foredeck: a barbette, and walls to hide behind.
    block(0, 140, 70, 70, 0, 20),
    block(-85, 70, 12, 60, 0, 16),
    block(85, 70, 12, 60, 0, 16),
    block(-60, 215, 60, 12, 0, 16),
    block(60, 215, 60, 12, 0, 16),
];

/// hatch
pub(crate) const HATCH: Solid = block(0, -90, 50, 48, 118, 135);
/// gate
pub(crate) const GATE: Solid = block(0, 236, 70, 12, -115, -55);

/// A spar, seen from its foot and along itself: the shoe, the ankle's lower half, and all the rest. Between the
/// lower half and the rest is the joint, which is a target of its own. The last block is the weight at its top.
pub(crate) const SPAR: &[Solid] =
    &[block(0, 0, 66, 66, 0, 12), block(0, 0, 34, 34, 12, 30), block(0, 0, 34, 34, 72, 640), block(0, 0, 58, 58, 640, 700)];
/// The joint is this far up, all that is over it begins here, and it ends there.
pub(crate) const ANKLE: i32 = 30;
pub(crate) const SHAFT: i32 = 72;
pub(crate) const LONG: i32 = 700;

/// Where the spars go through the hull: how far to the side, how high, and how far along.
pub(crate) const COLLAR: (i32, i32) = (140, -42);
pub(crate) const ALONG: [i32; 3] = [170, 0, -170];

/// The hall inside: half its width, its two ends, its floor and its roof.
pub(crate) const HALL: (i32, [i32; 2], [i32; 2]) = (85, [-140, 130], [-115, -15]);
/// The foot of what it is driven by.
pub(crate) const FURNACE: Vec3Fp = Vec3Fp::ints(0, -115, 30);
/// One of the three plates that go round it, seen from its foot.
pub(crate) const PLATE: Solid = block(0, 39, 54, 6, 0, 90);

/// Where the attack begins, and where the fortress is then.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(60, 0, 760);
pub(crate) const FAR: i32 = -900;

const BACK: u16 = 0x8000;
const AHEAD: u16 = 0;
const LEFT: u16 = 0x4000;
const RIGHT: u16 = 0xC000;

/// Its joints, guns, locks and furnace, and which way each looks. All but the joints are where they are on the
/// fortress. Those come first: the ones on the left from the bow to the stern, and then the ones on the right.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp, u16)> {
    let mut all = vec![(Ankle, Vec3Fp::ZERO, BACK); 6];
    let mut put = |kind, x, y, z, yaw| all.push((kind, Vec3Fp::ints(x, y, z), yaw));
    for side in [-1, 1] {
        let out = if side < 0 { LEFT } else { RIGHT };
        // Hanging under it, where the ground can be seen.
        put(Needle, side * 85, -152, 215, BACK);
        put(Scythe, side * 95, -152, 90, out);
        put(Needle, side * 95, -152, -40, out);
        put(Rake, side * 85, -152, -210, AHEAD);
        put(Rake, side * 95, -152, 150, out);
        put(Needle, side * 95, -152, 30, out);
        put(Scythe, side * 95, -152, -125, out);
        // On what holds the spars.
        put(Needle, side * 150, -5, 85 * side, out);
        // On its decks.
        put(Scythe, side * 95, 0, 180, BACK);
        put(Needle, side * 84, 45, 0, BACK);
        put(Needle, side * 62, 90, -155, out);
        put(Rake, side * 95, 0, -225, AHEAD);
    }
    put(Needle, 0, 20, 140, BACK);
    // In the hall.
    put(Needle, -72, -115, 116, AHEAD);
    put(Needle, 72, -115, -126, BACK);
    // One on the foredeck, and one on each of two steps of the keep.
    put(Lock, 0, 0, 60, BACK);
    put(Lock, -82, 45, -90, LEFT);
    put(Lock, 61, 90, -90, RIGHT);
    all.push((Furnace, FURNACE, BACK));
    all
}

/// Whatever the fortress walks over stands in here, to each side of the middle.
const TRODDEN: i32 = 250;

/// The kinds of low houses there are, by their size: along x, along z and up.
pub(crate) const HOUSES: [[i32; 3]; 4] = [[30, 22, 14], [22, 34, 20], [40, 26, 26], [26, 26, 38]];

fn houses() -> Vec<Prop> {
    let mut all = Vec::new();
    // Blocks of streets, a little uneven.
    for row in 0..19 {
        let z = -1_150 + row * 130;
        for column in 0..7_i32 {
            let x = (column - 3) * 74 + if row % 2 == 0 { 12 } else { -12 };
            let pick = (row * 5 + column * 3 + row * column) % 7;
            // Some room to move, and some for the one who starts here.
            let start = (z - 760).abs() < 90 && (x - 60).abs() < 90;
            if pick > 4 || x.abs() > TRODDEN || start {
                continue;
            }
            let [wide, deep, tall] = HOUSES[(pick % 4) as usize];
            all.push(boxed(PropKind::House, x, z, wide, deep, 0, tall));
            if pick < 3 {
                all.push(boxed(PropKind::House, x + 4, z + 44, HOUSES[0][0], HOUSES[0][1], 0, HOUSES[0][2]));
            }
        }
    }
    all
}

/// Taller ones to both sides: along x and z, and which of these sizes.
pub(crate) const TALLER: [[i32; 3]; 5] = [[64, 64, 130], [56, 56, 210], [72, 60, 170], [84, 50, 90], [60, 60, 70]];
const TOWERS: [[i32; 3]; 18] = [
    [-330, 900, 0],
    [-420, 700, 2],
    [-340, 480, 3],
    [-460, 300, 0],
    [-350, 60, 3],
    [-440, -180, 4],
    [-350, -420, 0],
    [-470, -640, 3],
    [-340, -880, 4],
    [330, 980, 0],
    [430, 760, 3],
    [350, 560, 1],
    [450, 340, 0],
    [340, 120, 4],
    [440, -80, 0],
    [350, -330, 3],
    [460, -560, 0],
    [340, -800, 4],
];

/// The sizes that the buildings of the city itself have, by theirs along x, along z and up.
pub(crate) const HIGH_RISES: [[i32; 3]; 8] =
    [[64, 64, 130], [56, 56, 210], [72, 60, 170], [60, 60, 290], [80, 80, 240], [52, 52, 350], [70, 70, 420], [84, 50, 90]];

/// The city that it marches on, with an avenue through its middle.
fn city() -> Vec<Solid> {
    let mut all = Vec::new();
    for row in 0..7 {
        for column in 0..12 {
            let x: i32 = (column - 6) * 128 + 64;
            let side = x.abs();
            // Highest in its middle, with something low then and then.
            let pick = match (row * 7 + column * 5 + row * column) % 6 {
                0 => 7,
                1 | 2 if side < 420 => 3 + (row + column) % 4,
                3 if side < 560 => 4,
                pick => pick % 3,
            };
            let [wide, deep, tall] = HIGH_RISES[pick as usize];
            all.push(block(x, LINE + 70 + row * 150 + (column % 3) * 9, wide, deep, 0, tall));
        }
    }
    all
}

pub(crate) fn outskirts() -> Arena {
    let spawns = [(START, AHEAD), (Vec3Fp::ints(0, 0, -2_300), BACK)];
    let towers = TOWERS.map(|[x, z, size]| {
        let [wide, deep, tall] = TALLER[size as usize];
        boxed(PropKind::Tower, x, z, wide, deep, 0, tall)
    });
    let props = houses().into_iter().chain(towers).collect();
    Arena::new(fp_int(HALF), fp_int(CEILING), city(), spawns).in_place(Place::Outskirts).with_props(props)
}
