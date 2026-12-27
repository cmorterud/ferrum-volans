//! The Candlemas: a ship of great halls, one behind the other, that burns from the stern to the bow while two mechs
//! fight in it. The way through it is toward -z.

use crate::arena::{Arena, Place, Solid, block};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int};
use crate::props::{Prop, PropKind, boxed};
use crate::vents::Vent;

/// One of the halls: where it begins, and the wall it ends at.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Hall {
    pub from: i32,
    pub to: i32,
}

/// From the stern to the bow: the boat deck, the cargo hold, the well with a deck of loose plates over it, and the
/// great window.
pub const HALLS: [Hall; 4] =
    [Hall { from: 860, to: 460 }, Hall { from: 440, to: 40 }, Hall { from: 20, to: -380 }, Hall { from: -400, to: -840 }];

const HALF: i32 = 900;
/// From the middle to the side walls, and to their outsides.
pub const WALL: i32 = 180;
const OUTSIDE: i32 = 210;
/// The underside of the roof.
pub const ROOF: i32 = 150;
/// The bottom of the well, which burns.
pub const WELL: i32 = -60;
/// Half the width of a doorway, and its height.
pub const DOOR: i32 = 45;
pub const LINTEL: i32 = 70;
/// The middle of the great window's hall, which the fire closes in on.
pub const MIDDLE: Vec2Fp = Vec2Fp::new(fp_int(0), fp_int(-620));

pub(crate) const START: Vec3Fp = Vec3Fp::ints(0, 0, 780);
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(0, 0, 590);
/// In the mission: where the player is, and the rival behind the first gate and once they are through it.
pub(crate) const ABOARD: Vec3Fp = Vec3Fp::ints(0, 0, 680);
pub(crate) const BEHIND: Vec3Fp = Vec3Fp::ints(0, 0, 424);
pub(crate) const THROUGH: Vec3Fp = Vec3Fp::ints(0, 0, 486);

/// What hangs in the roof, by its middle and whether it lies across the ship. They come down one by one.
const GIRDERS: &[(i32, i32, bool)] = &[
    // The boat deck.
    (-62, 806, true),
    (66, 770, false),
    (-88, 716, false),
    (20, 700, true),
    (98, 664, true),
    (-34, 650, false),
    (52, 604, false),
    (-84, 590, true),
    (4, 550, true),
    (92, 540, false),
    // The engines: along the nave, and between the cylinders.
    (0, 392, true),
    (-46, 330, false),
    (44, 260, false),
    (-10, 208, true),
    (110, 146, true),
    (-108, 146, true),
    (6, 122, true),
    // The great window: what is left of its frame.
    (-76, -480, true),
    (80, -500, false),
    (0, -540, true),
    (-96, -580, false),
    (72, -600, true),
    (-20, -650, false),
    (96, -690, true),
    (-80, -710, true),
    (10, -740, true),
];
/// How long, wide and high one is.
const GIRDER: (i32, i32) = (64, 9);
/// How high the underside of one hangs.
pub const HANGS: i32 = 126;

/// The loose plates of the deck over the well: how many beside each other on each side of the middle, how many one
/// after the other, and how wide and deep one is.
const PLATES: (i32, i32) = (3, 6);
const PLATE: (i32, i32) = (50, 60);
/// Half the width of the way down the middle, which holds, and how deep the ledges at both ends are.
pub const SPINE: i32 = 30;
const LEDGE: i32 = 20;
/// How thick the deck is there.
const DECK: i32 = 6;

/// How many props the gates are, two leaves each. They are the first ones, and then come the girders and the plates.
pub const LEAVES: usize = 6;

/// How many things come down, girders first.
pub const LOOSE: usize = GIRDERS.len() + (PLATES.0 * PLATES.1 * 2) as usize;

/// When the ship breaks in two and then once more, in ticks after the end of the duel.
pub const BREAKS: [u32; 2] = [330, 440];

/// The arena's prop of one of the things that come down.
pub fn prop_of(loose: usize) -> usize {
    LEAVES + loose
}

/// Whether that is a girder and not a plate of the deck.
pub fn is_girder(loose: usize) -> bool {
    loose < GIRDERS.len()
}

/// The hall that a place is in or, in a doorway, the one that comes next.
pub fn hall_at(z: Fp) -> usize {
    HALLS.iter().position(|hall| z > hall.to).unwrap_or(HALLS.len() - 1)
}

fn solids() -> Vec<Solid> {
    let along =
        |from: i32, to: i32, x: i32, wide: i32, bottom: i32, top: i32| block(x, (from + to) / 2, wide, from - to, bottom, top);
    let mut all = Vec::new();
    // The decks. Their tops are the ground, and between them is the well.
    let [_, _, well, last] = HALLS;
    all.push(along(HALF, well.from - LEDGE, 0, OUTSIDE * 2, WELL, 0));
    all.push(along(well.to + LEDGE, -HALF, 0, OUTSIDE * 2, WELL, 0));
    // All the way down, or somebody could be under it with no way up.
    all.push(along(well.from - LEDGE, well.to + LEDGE, 0, SPINE * 2, WELL, 0));
    for side in [-1, 1] {
        all.push(along(HALF, -HALF, side * (WALL + OUTSIDE) / 2, OUTSIDE - WALL, WELL, ROOF));
        // Racks with boats in them.
        for z in [800, 704, 608, 512] {
            all.push(block(side * (WALL - 15), z, 30, 56, 0, 58));
        }
        // The cylinders.
        for z in [380, 290, 190, 100] {
            all.push(block(side * 108, z, 40, 40, 0, 112));
        }
        // The corners of the last hall, which is round.
        all.push(block(side * (WALL - 25), last.from - 25, 50, 50, 0, ROOF));
        all.push(block(side * (WALL - 25), last.to + 25, 50, 50, 0, ROOF));
        // The walls between the halls, beside their doors.
        for pair in HALLS.windows(2) {
            all.push(along(pair[0].to, pair[1].from, side * (WALL + DOOR) / 2, WALL - DOOR, 0, ROOF));
        }
    }
    for pair in HALLS.windows(2) {
        all.push(along(pair[0].to, pair[1].from, 0, DOOR * 2, LINTEL, ROOF));
    }
    all.push(along(HALF, HALLS[0].from, 0, WALL * 2, 0, ROOF));
    all.push(along(last.to, -HALF, 0, WALL * 2, 0, ROOF));
    // The roof. The last hall's is glass, and most of that is gone.
    all.push(along(HALF, last.from, 0, OUTSIDE * 2, ROOF, ROOF + 20));
    all
}

fn props() -> Vec<Prop> {
    let mut all = Vec::new();
    for pair in HALLS.windows(2) {
        let (z, deep) = ((pair[0].to + pair[1].from) / 2, pair[0].to - pair[1].from);
        for side in [-1, 1] {
            // The leaves are thinner than the wall that they shut.
            let min = Vec3Fp::ints(if side < 0 { -DOOR } else { 0 }, 0, z - deep / 4);
            let max = Vec3Fp::ints(if side < 0 { 0 } else { DOOR }, LINTEL, z + deep / 4);
            all.push(Prop { kind: PropKind::Section, solid: Solid { min, max } });
        }
    }
    for &(x, z, across) in GIRDERS {
        let (long, wide) = GIRDER;
        let (dx, dz) = if across { (long, wide) } else { (wide, long) };
        let min = Vec3Fp::ints(x - dx / 2, 0, z - dz / 2);
        all.push(Prop { kind: PropKind::Girder, solid: Solid { min, max: min + Vec3Fp::ints(dx, wide, dz) } });
    }
    for side in [-1, 1] {
        for column in 0..PLATES.0 {
            for row in 0..PLATES.1 {
                let x = side * (SPINE + PLATE.0 / 2 + column * PLATE.0);
                let z = HALLS[2].from - LEDGE - PLATE.1 / 2 - row * PLATE.1;
                all.push(boxed(PropKind::Section, x, z, PLATE.0, PLATE.1, -DECK, DECK));
            }
        }
    }
    // What the boats fly on, and what else stood about.
    for side in [-1, 1] {
        all.push(boxed(PropKind::Tank, side * 140, 752, 10, 10, 0, 14));
        all.push(boxed(PropKind::Tank, side * 140, 656, 10, 10, 0, 14));
        all.push(boxed(PropKind::Tank, side * 154, 560, 10, 10, 0, 14));
        for (x, z) in [(138, 772), (138, 676), (138, 580)] {
            all.push(boxed(PropKind::Cargo, side * x, z, 16, 8, 0, 8));
            all.push(boxed(PropKind::Cargo, side * x, z, 16, 8, 8, 8));
        }
        all.push(boxed(PropKind::Cargo, side * 164, 335, 8, 16, 0, 8));
        all.push(boxed(PropKind::Tank, side * 160, 240, 10, 10, 0, 14));
    }
    all
}

/// The fire that shoots up through the deck between the engines.
fn vents() -> Vec<Vent> {
    let places = [(0, 350, 0), (-108, 335, 260), (108, 240, 520), (0, 170, 390), (-108, 240, 650), (108, 335, 130), (0, 74, 200)];
    let vent = |(x, z, first)| Vent {
        at: Vec2Fp::new(fp_int(x), fp_int(z)),
        radius: fp_int(17),
        height: fp_int(110),
        first: first as u32 + 120,
    };
    places.map(vent).to_vec()
}

pub(crate) fn candlemas() -> Arena {
    let mut arena = Arena::new(fp_int(HALF), fp_int(96), solids(), [(START, 0), (RIVAL, 0x8000)])
        .in_place(Place::Candlemas)
        .with_floor(fp_int(WELL))
        .with_props(props());
    arena.vents = vents();
    arena
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_that_comes_down_shuts_a_door_or_lands_in_another() {
        let arena = candlemas();
        for loose in (0..LOOSE).filter(|loose| is_girder(*loose)) {
            let girder = &arena.props()[prop_of(loose)];
            assert_eq!(girder.kind, PropKind::Girder);
            let hall = HALLS[hall_at(girder.solid.max.z)];
            assert!(girder.solid.min.z > hall.to + 20 && girder.solid.max.z < hall.from, "{girder:?}");
            assert!(arena.vents.iter().all(|vent| !girder.solid.under(vent.at, fp_int(8))), "{girder:?} is on a vent");
        }
        assert!((0..LOOSE).skip(GIRDERS.len()).all(|loose| arena.props()[prop_of(loose)].solid.max.y == 0));
    }

    #[test]
    fn the_deck_is_whole_and_the_well_is_under_the_plates() {
        let arena = candlemas();
        for z in (-838..860).step_by(10) {
            for x in [-170, -120, -20, 40, 175] {
                let at = Vec2Fp::new(fp_int(x), fp_int(z));
                let plate = arena.props().iter().any(|prop| prop.solid.max.y == 0 && prop.solid.nearest(at) == at);
                assert!(plate || arena.ground_at(at) == 0, "a hole at {x}, {z}");
            }
        }
        assert_eq!(arena.ground_at(Vec2Fp::new(fp_int(100), fp_int(-180))), WELL);
        assert_eq!(arena.ground_at(Vec2Fp::new(fp_int(10), fp_int(-180))), 0);
    }
}
