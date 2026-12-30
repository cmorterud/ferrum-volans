//! A garrison on a plain, asleep in the last hour of the night: rows of light mechs on their apron, a carrier on its
//! pad behind them, and a wall round it all. Only a mission goes here, and it comes from orbit.
//!
//! How the way down goes, who wakes up when, and what becomes of the carrier is in `drop`.

use crate::arena::{Arena, Place, Solid, block};
use crate::fixtures::FixtureKind::{self, Lifter, Needle, Rake, Scythe};
use crate::math::{Vec3Fp, fp_int};
use crate::places::gravamen::{Lies, Section, piece};
use crate::props::{self, Prop, PropKind, Stack, boxed, stack};

/// How far play goes to each side of the middle, and up.
const HALF: i32 = 1_000;
const CEILING: i32 = 900;

/// Where the shell comes down if it isn't steered: on the avenue, between the first two rows.
pub(crate) const TARGET: Vec3Fp = Vec3Fp::ints(0, 0, 250);
/// The middle of the carrier's pad, and of the gate behind it.
pub const CARRIER: Vec3Fp = Vec3Fp::ints(0, 0, PAD);
const PAD: i32 = -520;
/// The edge of its back over the apron, half way between two of its engines.
pub(crate) const BACK: Vec3Fp = Vec3Fp::ints(8, 79, PAD + 40);
pub(crate) const GATE: i32 = -860;
/// Where the other side's full mech walks in, once there is no gate any more.
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(-40, 0, GATE - 90);

// Each kind of section's blocks, seen from its own foot. art/blender/cantonment.py reads them from here, and
// dresses them as one model with the name in the comment.

/// carrier
const HULL: &[Solid] = &[
    block(10, 0, 300, 92, 14, 78),
    block(190, 0, 60, 74, 20, 68),
    block(-170, 0, 60, 116, 14, 92),
    block(-120, 0, 70, 56, 78, 116),
    // What its four engines hang on.
    block(118, 54, 40, 18, 34, 52),
    block(118, -54, 40, 18, 34, 52),
    block(-104, 54, 40, 18, 34, 52),
    block(-104, -54, 40, 18, 34, 52),
    // The lids of those. What is under them can be shot at, so it is no block: see [`fixtures`].
    block(118, 88, 44, 44, 60, 64),
    block(118, -88, 44, 44, 60, 64),
    block(-104, 88, 44, 44, 60, 64),
    block(-104, -88, 44, 44, 60, 64),
];

/// gate
const LEAF: &[Solid] = &[block(0, 0, 100, 16, 0, 44)];

/// The carrier is the first, and the two leaves of the gate that it goes down on are the others.
pub(crate) const SECTIONS: &[Section] = &[
    piece("carrier", HULL, [0, 0, PAD], Lies::AsBuilt),
    piece("gate", LEAF, [-50, 0, GATE], Lies::AsBuilt),
    piece("gate", LEAF, [50, 0, GATE], Lies::Turned),
];

/// What art/blender/cantonment.py makes a model for, by its size.
const SITE: &[Solid] = &[
    // Two hangars whose doors are open: their backs, their ends and their roofs.
    block(-384, 170, 12, 230, 0, 46),
    block(384, 170, 12, 230, 0, 46),
    block(-324, 61, 108, 12, 0, 46),
    block(324, 61, 108, 12, 0, 46),
    block(-324, 279, 108, 12, 0, 46),
    block(324, 279, 108, 12, 0, 46),
    block(-330, 170, 120, 230, 46, 58),
    block(330, 170, 120, 230, 46, 58),
    // And two that are shut.
    block(-350, -130, 120, 230, 0, 58),
    block(350, -130, 120, 230, 0, 58),
    // The control tower, and what it stands on.
    block(-215, -330, 70, 70, 0, 22),
    block(-215, -330, 26, 26, 22, 128),
    block(-215, -330, 46, 46, 128, 152),
    // A mast for the radar on the other side.
    block(225, -330, 60, 60, 0, 34),
    block(225, -330, 18, 18, 34, 96),
    // Quarters, in rows.
    block(-210, 560, 150, 36, 0, 26),
    block(210, 560, 150, 36, 0, 26),
    block(-210, 640, 150, 36, 0, 26),
    block(210, 640, 150, 36, 0, 26),
    block(-430, 600, 150, 36, 0, 26),
    block(430, 600, 150, 36, 0, 26),
    // Stores and power.
    block(-560, 230, 90, 130, 0, 38),
    block(560, 230, 90, 130, 0, 38),
    block(-590, -420, 130, 90, 0, 46),
    block(590, -420, 130, 90, 0, 46),
    // What the guns stand on.
    tower(-500, 440),
    tower(500, 440),
    tower(-520, -170),
    tower(520, -170),
    tower(-330, -690),
    tower(330, -690),
];

const fn tower(x: i32, z: i32) -> Solid {
    block(x, z, 32, 32, 0, 64)
}

/// The wall round it, which is drawn as one.
const WALL: &[Solid] = &[
    block(-430, GATE, 660, 24, 0, 34),
    block(430, GATE, 660, 24, 0, 34),
    block(-760, -30, 24, 1_660, 0, 34),
    block(760, -30, 24, 1_660, 0, 34),
    block(-430, 800, 660, 24, 0, 34),
    block(430, 800, 660, 24, 0, 34),
];

const STACKS: &[Stack] = &[
    stack(-250, -30, false, (1, 2, 2)),
    stack(250, 30, false, (1, 2, 2)),
    stack(-420, -300, true, (2, 1, 2)),
    stack(420, -300, true, (2, 1, 2)),
    stack(-640, 60, false, (2, 1, 3)),
    stack(640, 60, false, (2, 1, 3)),
    stack(-140, -660, true, (2, 1, 1)),
    stack(150, -650, true, (2, 1, 2)),
    stack(-560, -600, false, (2, 2, 2)),
    stack(560, -600, false, (2, 2, 2)),
    stack(-330, 390, true, (2, 1, 2)),
    stack(330, 390, true, (2, 1, 2)),
];

const LOOSE: &[Prop] = &[
    // Fuel right by the rows, as nobody expects anything.
    tank(-86, 206),
    tank(-138, 206),
    tank(86, 206),
    tank(138, 206),
    tank(-86, 36),
    tank(-138, 36),
    tank(86, 36),
    tank(138, 36),
    tank(-86, -104),
    tank(86, -104),
    // And in a row by the carrier.
    tank(-60, -400),
    tank(-46, -400),
    tank(60, -400),
    tank(46, -400),
    tank(-470, 330),
    tank(-484, 330),
    tank(470, 330),
    tank(484, 330),
    // Lamps along the avenue.
    lamp(-24, 330),
    lamp(24, 330),
    lamp(-24, 130),
    lamp(24, 130),
    lamp(-24, 10),
    lamp(24, 10),
    lamp(-24, -110),
    lamp(24, -110),
    lamp(-24, -230),
    lamp(24, -230),
    // Low walls against the blast of engines, to fight behind.
    low_wall(-120, -260),
    low_wall(120, -260),
    low_wall(-60, -300),
    low_wall(60, -300),
    low_wall(-120, 420),
    low_wall(120, 420),
];

const fn tank(x: i32, z: i32) -> Prop {
    boxed(PropKind::Tank, x, z, 10, 10, 0, 14)
}

const fn lamp(x: i32, z: i32) -> Prop {
    boxed(PropKind::Mast, x, z, 4, 4, 0, 40)
}

const fn low_wall(x: i32, z: i32) -> Prop {
    boxed(PropKind::Barrier, x, z, 40, 4, 0, 10)
}

/// How many light mechs are parked there: eight rows of five on the apron and one in each hangar, each of them a squad.
pub(crate) const PARKED: usize = 50;

/// How many of them stand in a row. A row is crewed together, so it gets up together.
pub(crate) const ROW: usize = 5;
/// How many of the rows are out on the apron. Those after them are in the hangars.
pub(crate) const ROWS: usize = 8;

/// Where one of them stands, and which way it faces: at the avenue.
pub(crate) fn parked(index: usize) -> (Vec3Fp, u16) {
    let (row, place) = (index / ROW, (index % ROW) as i32);
    let side = if row % 2 == 0 { -1 } else { 1 };
    let at = match row / 2 {
        0 => (52 + place * 26, 236),
        1 => (52 + place * 26, 66),
        2 => (52 + place * 26, 151),
        3 => (52 + place * 26, -60),
        _ => (332, 118 + place * 26),
    };
    (Vec3Fp::ints(side * at.0, 0, at.1), if side < 0 { 0xC000 } else { 0x4000 })
}

/// The carrier's engines, and the guns on their towers. All of them look at the middle.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp, u16)> {
    let engines = [(118, 88), (-104, 88), (118, -88), (-104, -88)];
    let mut all: Vec<_> =
        engines.map(|(x, z)| (Lifter, CARRIER + Vec3Fp::ints(x, 16, z), if z > 0 { 0x8000 } else { 0 })).to_vec();
    let towers = SITE.iter().filter(|solid| solid.max.y == 64);
    for (kind, tower) in [Needle, Needle, Scythe, Needle, Needle, Rake].into_iter().zip(towers) {
        let at = tower.middle();
        all.push((kind, Vec3Fp { y: tower.max.y, ..at }, if at.x < 0 { 0xC000 } else { 0x4000 }));
    }
    all
}

pub(crate) fn cantonment() -> Arena {
    let blocks = SECTIONS.iter().flat_map(Section::solids).map(|solid| Prop { kind: PropKind::Section, solid });
    let mut props: Vec<Prop> = blocks.collect();
    props.extend(props::one_side(STACKS, LOOSE));
    let solids = SITE.iter().chain(WALL).copied().collect();
    // Where the light mechs that come from orbit land. Those of the other side are there already.
    let landings = [(Vec3Fp::ints(0, 0, 440), 0), (Vec3Fp::ints(0, 0, -330), 0x8000)];
    Arena::new(fp_int(HALF), fp_int(CEILING), solids, landings).in_place(Place::Cantonment).with_props(props)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::Size;

    #[test]
    fn everybody_who_is_parked_has_room() {
        let arena = cantonment();
        for index in 0..PARKED {
            let (at, _) = parked(index);
            let room = Size::TROOP.radius + fp_int(2);
            let near = arena
                .solids
                .iter()
                .chain(arena.props().iter().map(|prop| &prop.solid))
                .find(|solid| solid.min.y < Size::TROOP.height && solid.under(at.flat(), room));
            assert!(near.is_none(), "{index} at {at:?} stands in {near:?}");
        }
    }
}
