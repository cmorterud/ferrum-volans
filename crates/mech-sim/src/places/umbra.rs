//! The rest of the dead fleet, further along its orbit, and the cannon that killed it. Only a mission goes here. There
//! is no ground: everybody flies, and what that is like is in `space.rs`.
//!
//! The Gnomon is a cannon more than a kilometre long. It lies along z and looks toward +z, and the wrecks in front of it
//! are all that there is to hide behind. What it does is in `gnomon.rs`. Its barrel is open: a mech can fly down it, into
//! the chamber at its end, and out through the top of that to the seat of whoever aims it.

use super::drift::{BOW, CARRIER, DRIVE, RIBS, SLAB, SPOKE, TURRET};
use crate::arena::{Arena, Place, Solid, block};
use crate::hulks::Hulk;
use crate::math::{Fp, Vec3Fp, fp_int};
use crate::props::{Prop, PropKind, boxed};
use crate::space::Space;

/// How far play goes to each side of the middle, and up.
const HALF: i32 = 5_200;
const CEILING: i32 = 1_800;
/// The height of the barrel's axis, and of the fight.
pub const LEVEL: i32 = 900;

/// Where the barrel begins and where it ends, and how wide it is inside, from its axis.
pub const MUZZLE: i32 = -2_400;
pub const BREECH: i32 = MUZZLE - LONG * SEGMENTS;
pub const BORE: i32 = 95;
/// How long one length of it is, and how many there are.
const LONG: i32 = 260;
const SEGMENTS: i32 = 5;

/// Where its light comes from: a little in front of the barrel, so that nothing of that is in its way.
pub(crate) const MOUTH: Vec3Fp = Vec3Fp::ints(0, LEVEL, MUZZLE + 30);
/// Where whoever aims it stands.
pub const SEAT: Vec3Fp = Vec3Fp::ints(0, LEVEL + 262, BREECH - 300);

// Each kind of piece of the cannon, seen from its own middle. art/blender/umbra.py reads them from here, and dresses
// them as one model with the name in the comment.

/// barrel
const BARREL: &[Solid] = &[
    block(0, 0, 92, 260, 95, 160),
    block(0, 0, 92, 260, -160, -95),
    block(128, 0, 65, 260, -46, 46),
    block(-128, 0, 65, 260, -46, 46),
];

/// breech
const BREECH_ROOM: &[Solid] = &[
    // The roof, with the way out in it.
    block(-108, 0, 104, 300, 150, 214),
    block(108, 0, 104, 300, 150, 214),
    block(0, 112, 112, 76, 150, 214),
    block(0, -118, 112, 64, 150, 214),
    // The floor, the sides and the back.
    block(0, 0, 320, 300, -214, -150),
    block(190, 0, 60, 300, -214, 214),
    block(-190, 0, 60, 300, -214, 214),
    block(0, -180, 440, 60, -214, 214),
];

/// seat
const SEAT_DECK: &[Solid] = &[block(0, 0, 130, 90, -12, 0), block(0, -58, 60, 26, -12, 34)];

/// fin
const FIN: &[Solid] = &[block(0, 0, 40, 620, 160, 620)];

/// core
const CORE: &[Solid] = &[block(0, 0, 460, 460, -230, 230), block(0, 300, 200, 200, -90, 90)];

struct Float {
    name: &'static str,
    blocks: &'static [Solid],
    at: [i32; 3],
    /// Yaw, pitch and roll in degrees.
    turn: [i32; 3],
}

const fn bow(x: i32, up: i32, z: i32, turn: [i32; 3]) -> Float {
    Float { name: "bow", blocks: BOW, at: [x, up, z], turn }
}

const fn ribs(x: i32, up: i32, z: i32, turn: [i32; 3]) -> Float {
    Float { name: "ribs", blocks: RIBS, at: [x, up, z], turn }
}

const fn drive(x: i32, up: i32, z: i32, turn: [i32; 3]) -> Float {
    Float { name: "drive", blocks: DRIVE, at: [x, up, z], turn }
}

const fn turret(x: i32, up: i32, z: i32, turn: [i32; 3]) -> Float {
    Float { name: "turret", blocks: TURRET, at: [x, up, z], turn }
}

const fn spoke(x: i32, up: i32, z: i32, turn: [i32; 3]) -> Float {
    Float { name: "spoke", blocks: SPOKE, at: [x, up, z], turn }
}

/// A sheet of armor that has its face to the cannon.
const fn slab(x: i32, up: i32, z: i32, turn: [i32; 3]) -> Float {
    Float { name: "slab", blocks: SLAB, at: [x, up, z], turn }
}

/// The wrecks, from where the mission begins to the cannon. Each is within one dash of a few others.
const WRECKS: &[Float] = &[
    bow(20, -10, 3_960, [8, 6, -10]),
    ribs(-430, 60, 3_640, [16, -30, 12]),
    slab(210, 80, 3_590, [12, 74, 18]),
    bow(520, -90, 3_480, [-24, 10, 16]),
    turret(-70, -80, 3_260, [150, 24, -20]),
    bow(-330, -30, 3_020, [20, -8, 14]),
    drive(240, 40, 2_980, [40, 20, 24]),
    slab(-690, 110, 3_040, [-14, 80, -30]),
    slab(20, 170, 2_780, [-8, 70, 8]),
    ribs(400, -110, 2_610, [-18, 34, -12]),
    drive(-240, -50, 2_560, [70, -14, 30]),
    spoke(-560, 60, 2_600, [10, 20, 74]),
    bow(80, 40, 2_300, [-12, 14, 26]),
    turret(520, 110, 2_190, [60, -30, 34]),
    slab(-400, -90, 2_190, [18, 68, -14]),
    drive(-110, -110, 1_940, [20, 30, -16]),
    ribs(330, 60, 1_770, [14, -40, 16]),
    bow(-280, 120, 1_640, [-20, 6, -24]),
    slab(80, -20, 1_460, [6, 78, 40]),
    turret(-540, -70, 1_420, [200, 12, 40]),
    bow(470, -60, 1_290, [26, -12, 12]),
    drive(-200, 20, 1_170, [110, 24, 10]),
    slab(190, 130, 1_010, [-16, 72, -20]),
    ribs(-440, 110, 840, [-10, -34, -18]),
    bow(130, -90, 730, [10, 10, -20]),
    drive(480, 60, 640, [30, -20, 38]),
    slab(-190, -10, 480, [10, 76, 10]),
    turret(170, 60, 330, [170, -10, 14]),
    bow(-430, -60, 200, [-14, 16, 22]),
    slab(520, -50, 160, [-10, 70, 30]),
    drive(30, 80, -20, [60, 10, -30]),
    ribs(330, -30, -200, [12, 30, 20]),
    slab(-250, 90, -300, [14, 74, -26]),
    bow(-20, -130, -480, [-8, -14, 12]),
    turret(-520, 40, -430, [20, 26, 60]),
];

/// The carrier that the light mechs come out of. It floats level, and nothing burns it away.
const CARRIER_AT: [i32; 3] = [-760, -170, 900];

/// Whoever is only one of many comes out of the end of its hangar. The rival has their own way here.
pub(crate) fn door(to: Vec3Fp) -> Option<Vec3Fp> {
    let [x, up, z] = CARRIER_AT;
    ((to - RIVAL).length() > 60).then(|| Vec3Fp::ints(x, LEVEL + up - 34, z - 190))
}

/// Where the mission begins: right behind the first of the wrecks.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(10, LEVEL - 6, 4_190);
/// Where the other side comes from: past the last of the wrecks but a few.
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(170, LEVEL + 40, 190);
/// The lines at which the first and the second part of the crossing are over.
pub(crate) const HALFWAY: i32 = 2_080;
pub(crate) const ACROSS: i32 = 560;

/// Something that floats: a prop by the middle of it, and its size.
const fn afloat(kind: PropKind, at: [i32; 3], size: [i32; 3]) -> Prop {
    boxed(kind, at[0], at[2], size[0], size[2], LEVEL + at[1] - size[1] / 2, size[1])
}

/// What drifts between the wrecks: tanks that go up when the light strikes them, and containers. In rows, so that it
/// shows which way the cannon is.
fn loose() -> Vec<Prop> {
    let mut all = Vec::new();
    let mut dice = 91_u32;
    let mut roll = |most: i32| {
        dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (dice >> 8) as i32 % (most * 2 + 1) - most
    };
    for row in 0..22 {
        let (x, up, z) = (roll(560), roll(190), 3_760 - row * 200);
        let tank = row % 2 == 0;
        for step in 0..3 {
            let at = [x + roll(9) + step * 7, up + roll(9), z - step * 24];
            all.push(if tank {
                afloat(PropKind::Tank, at, [10, 14, 10])
            } else {
                afloat(PropKind::Cargo, at, if step % 2 == 0 { [8, 8, 16] } else { [16, 8, 8] })
            });
        }
    }
    all
}

/// The first of the hulks that belong to the cannon. Those before it are wrecks, and can burn away.
pub(crate) const FIRST_OF_CANNON: usize = WRECKS.len();

fn cannon() -> Vec<Hulk> {
    let mut all = Vec::new();
    for index in 0..SEGMENTS {
        let middle = Vec3Fp::ints(0, LEVEL, MUZZLE - LONG * index - LONG / 2);
        // Two squares, one turned in the other, are as good as round.
        all.push(Hulk::new("barrel", BARREL, middle, [0, 0, 0]));
        all.push(Hulk::new("barrel", BARREL, middle, [0, 0, 45]));
    }
    all.push(Hulk::new("breech", BREECH_ROOM, Vec3Fp::ints(0, LEVEL, BREECH - 150), [0, 0, 0]));
    for turn in [45, 135, 225, 315] {
        all.push(Hulk::new("fin", FIN, Vec3Fp::ints(0, LEVEL, BREECH + 330), [0, 0, turn]));
    }
    all.push(Hulk::new("core", CORE, Vec3Fp::ints(0, LEVEL, BREECH - 720), [0, 0, 0]));
    all.push(Hulk::new("seat", SEAT_DECK, SEAT, [0, 0, 0]));
    all
}

pub(crate) fn umbra() -> Arena {
    let wreck = |float: &Float| {
        let [x, up, z] = float.at;
        Hulk::new(float.name, float.blocks, Vec3Fp::ints(x, LEVEL + up, z), float.turn)
    };
    let mut hulks: Vec<Hulk> = WRECKS.iter().map(wreck).collect();
    hulks.extend(cannon());
    let [x, up, z] = CARRIER_AT;
    hulks.push(Hulk::new("carrier", CARRIER, Vec3Fp::ints(x, LEVEL + up, z), [0, 0, 0]));
    let open = |prop: &Prop| {
        let half = prop.solid.max - prop.solid.middle();
        !hulks.iter().any(|hulk| hulk.is_near(prop.solid.middle(), half.x.max(half.y).max(half.z) + Fp::ONE))
    };
    let props = loose().into_iter().filter(open).collect();
    Arena::new(fp_int(HALF), fp_int(CEILING), Vec::new(), [(START, 0), (RIVAL, 0x8000)])
        .in_space(Place::Umbra, Space { edge: fp_int(220) }, hulks)
        .with_props(props)
}

/// Whether a place is in the barrel.
pub(crate) fn in_the_bore(at: Vec3Fp) -> bool {
    let off = at - Vec3Fp::ints(0, LEVEL, 0);
    off.x.abs().max(off.y.abs()) < BORE + 20 && at.z < MUZZLE && at.z > BREECH
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mech is 16 m tall. Anywhere it fits between two wrecks it can get out again.
    #[test]
    fn a_mech_fits_between_any_two_wrecks() {
        let arena = umbra();
        for (index, hulk) in arena.hulks[..FIRST_OF_CANNON].iter().enumerate() {
            for (other, near) in arena.hulks.iter().enumerate().filter(|(other, _)| *other != index) {
                let tight = hulk.blocks.iter().any(|block| {
                    let part = |a: Fp, b: Fp, step: i32| a + (b - a) * step / 12;
                    (0..13 * 13 * 13).any(|step| {
                        let (x, y, z) = (step % 13, step / 13 % 13, step / 169);
                        let at = Vec3Fp::new(
                            part(block.min.x, block.max.x, x),
                            part(block.min.y, block.max.y, y),
                            part(block.min.z, block.max.z, z),
                        );
                        near.is_near(hulk.middle + hulk.world(at), fp_int(24))
                    })
                });
                assert!(!tight, "{} {index} and {} {other} are too close", hulk.name, near.name);
            }
        }
    }

    #[test]
    fn the_way_down_the_barrel_and_up_to_the_seat_is_open() {
        let arena = umbra();
        let clear = |from: Vec3Fp, to: Vec3Fp| {
            let states = vec![Default::default(); arena.props().len()];
            assert!(arena.in_sight(&states, from, to), "{from:?} to {to:?}");
        };
        let chamber = Vec3Fp::ints(0, LEVEL, BREECH - 130);
        clear(Vec3Fp::ints(0, LEVEL, MUZZLE + 900), chamber);
        for (x, y) in [(70, 0), (-70, 0), (0, 70), (0, -70), (55, 55)] {
            clear(Vec3Fp::ints(x, LEVEL + y, MUZZLE + 40), Vec3Fp::ints(x, LEVEL + y, BREECH - 40));
        }
        let over = Vec3Fp::up(fp_int(300)).with_flat(chamber.flat()) + Vec3Fp::up(fp_int(LEVEL));
        clear(chamber, over);
        clear(over, SEAT + Vec3Fp::up(fp_int(10)));
        assert!(arena.is_open(START + Vec3Fp::up(fp_int(8)), fp_int(45)));
        assert!(arena.is_open(RIVAL + Vec3Fp::up(fp_int(8)), fp_int(40)));
        assert!(arena.props().len() > 40, "{}", arena.props().len());
    }
}
