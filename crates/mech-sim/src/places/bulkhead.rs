//! The end of a turning colony, just after its wall was broken open. The city is the one in `drum.rs`, up against
//! the wall that closes the drum, and all its air is on the way out through a hole in that wall.
//!
//! The hole is at -z. What made it stands in it: a machine that pries the wall apart, the crowbar. It holds itself
//! there with cables that are anchored in the streets, and keeps two emergency doors from closing with its rams.
//!
//! An avenue 120 m wide leads to the hole, and another crosses it at z = 0. Lots are laid out as in the drum:
//! 90 m wide, 45 m apart.

use crate::arena::{Arena, Place, Solid, block};
use crate::fixtures::FixtureKind;
use crate::math::{Vec3Fp, fp_int};
use crate::props::{self, Prop, PropKind, Stack, boxed, stack};

/// The wall's inner face, and how thick it is.
pub(crate) const WALL: i32 = -800;
pub(crate) const THICK: i32 = 40;
/// From the middle of the hole to either side of it.
pub(crate) const MOUTH: i32 = 230;
/// How wide each of the doors is, and how thick.
pub(crate) const DOOR: i32 = 240;
const SLAB: i32 = 22;
/// How far from the middle the edge of each door stands: to begin with, in its slot, as each cable is cut and as each
/// ram breaks. Then they are shut.
pub const GAPS: [i32; 8] = [300, 206, 182, 158, 134, 112, 90, 0];

pub(crate) const START: Vec3Fp = Vec3Fp::ints(0, 0, -380);
/// In front of the machine, with the wind in the face.
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(0, 0, -640);
/// Whoever gets this far up the avenue is away from the worst of it.
pub(crate) const UPWIND: i32 = 540;
/// And whoever gets back this far is out of the doors' way.
pub(crate) const INSIDE: i32 = WALL + 170;

/// Something that stands only for a while. The first of the arena's props are the blocks of these, in this order.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// The wall where the hole is going to be.
    Plug,
    /// A door in one of the places where it comes to stand, by its place in the list of those.
    Door(usize),
    /// The machine in the hole.
    Crowbar,
    /// The top of a building, which the air tears off. By its place among these.
    Top(usize),
}

pub(crate) const PIECES: &[(Piece, Solid)] = &[
    (Piece::Plug, block(0, WALL - THICK / 2, 2 * MOUTH, THICK, 0, 460)),
    (Piece::Crowbar, block(0, -838, 96, 96, 0, 240)),
    (Piece::Crowbar, block(0, -774, 44, 32, 60, 200)),
    // Tops of buildings, with when they go in `gale.rs`.
    (Piece::Top(0), block(-105, -645, 44, 70, 30, 130)),
    (Piece::Top(1), block(105, -510, 56, 56, 34, 210)),
    (Piece::Top(2), block(240, -375, 52, 52, 30, 190)),
    (Piece::Top(3), block(0, 645, 280, 60, 104, 140)),
    (Piece::Top(4), block(-240, -240, 44, 70, 30, 130)),
    (Piece::Top(5), block(105, 105, 70, 40, 26, 96)),
    (Piece::Top(6), block(-105, -240, 70, 40, 26, 96)),
    (Piece::Top(7), TOWER),
];

/// The one of them that falls across the avenue and sails off. `tower.rs` has what it does.
pub(crate) const TOWER: Solid = block(-105, 240, 56, 56, 34, 210);
/// Where that stands.
pub const TOWER_FOOT: Vec3Fp = Vec3Fp::ints(-105, 34, 240);
/// Its place among the tops.
pub const TOWER_TOP: usize = 7;

const WALLS: &[Solid] = &[
    block(-620, WALL - THICK / 2, 780, THICK, 0, 460),
    block(620, WALL - THICK / 2, 780, THICK, 0, 460),
    // The ground, up to the wall and a little way out of the hole.
    block(0, 92, 2_000, 1_864, -20, 0),
    block(-60, -856, 300, 32, -20, 0),
];

const CITY: &[Solid] = &[
    // The great arch over the avenue. Its hall is one of the parts.
    block(105, 645, 70, 60, 0, 104),
    block(-105, 645, 70, 60, 0, 104),
    // Lots along z = -645.
    block(105, -645, 90, 90, 0, 26),
    block(-105, -645, 90, 90, 0, 30),
    block(240, -645, 90, 90, 0, 16),
    block(-240, -645, 90, 90, 0, 30),
    block(375, -645, 90, 90, 0, 26),
    block(-375, -645, 70, 70, 0, 84),
    block(-375, -645, 46, 46, 84, 150),
    block(-375, -645, 24, 24, 150, 186),
    block(510, -645, 90, 90, 0, 52),
    block(-510, -645, 90, 90, 0, 30),
    block(645, -645, 90, 90, 0, 30),
    block(645, -645, 52, 52, 30, 190),
    block(-645, -645, 90, 90, 0, 30),
    block(-645, -645, 52, 52, 30, 190),
    block(780, -645, 90, 90, 0, 52),
    block(-780, -645, 90, 90, 0, 34),
    block(-780, -645, 56, 56, 34, 210),
    block(915, -645, 110, 110, 0, 60),
    block(915, -645, 76, 76, 60, 220),
    block(915, -645, 44, 44, 220, 290),
    block(-915, -645, 90, 90, 0, 30),
    block(-915, -645, 52, 52, 30, 190),
    // Lots along z = -510.
    block(105, -510, 90, 90, 0, 34),
    block(-105, -510, 90, 90, 0, 26),
    block(-105, -510, 70, 40, 26, 96),
    block(240, -510, 90, 90, 0, 26),
    block(240, -510, 70, 40, 26, 96),
    block(-240, -510, 90, 90, 0, 34),
    block(-240, -510, 56, 56, 34, 210),
    block(375, -510, 90, 90, 0, 34),
    block(-375, -510, 90, 90, 0, 34),
    block(-375, -510, 56, 56, 34, 210),
    block(510, -510, 90, 90, 0, 30),
    block(-510, -510, 60, 60, 0, 110),
    block(-645, -510, 110, 110, 0, 60),
    block(-645, -510, 76, 76, 60, 220),
    block(-645, -510, 44, 44, 220, 290),
    block(780, -510, 70, 70, 0, 84),
    block(780, -510, 46, 46, 84, 150),
    block(780, -510, 24, 24, 150, 186),
    block(-780, -510, 90, 90, 0, 30),
    block(-780, -510, 52, 52, 30, 190),
    block(915, -510, 70, 70, 0, 84),
    block(915, -510, 46, 46, 84, 150),
    block(915, -510, 24, 24, 150, 186),
    block(-915, -510, 110, 110, 0, 60),
    block(-915, -510, 76, 76, 60, 220),
    block(-915, -510, 44, 44, 220, 290),
    // Lots along z = -375.
    block(105, -375, 90, 90, 0, 34),
    block(-105, -375, 90, 90, 0, 26),
    block(240, -375, 90, 90, 0, 30),
    block(-240, -375, 90, 90, 0, 30),
    block(-240, -375, 52, 52, 30, 190),
    block(375, -375, 90, 90, 0, 70),
    block(-375, -375, 90, 90, 0, 26),
    block(510, -375, 90, 90, 0, 26),
    block(-510, -375, 90, 90, 0, 34),
    block(-510, -375, 56, 56, 34, 210),
    block(645, -375, 90, 90, 0, 44),
    block(-645, -375, 90, 90, 0, 16),
    block(780, -375, 90, 90, 0, 52),
    block(-780, -375, 110, 110, 0, 60),
    block(-780, -375, 76, 76, 60, 220),
    block(-780, -375, 44, 44, 220, 290),
    block(915, -375, 90, 90, 0, 70),
    block(-915, -375, 90, 90, 0, 30),
    block(-915, -375, 52, 52, 30, 190),
    // Lots along z = -240.
    block(105, -240, 90, 90, 0, 20),
    block(-105, -240, 90, 90, 0, 26),
    block(240, -240, 90, 90, 0, 34),
    block(240, -240, 56, 56, 34, 210),
    block(-240, -240, 90, 90, 0, 30),
    block(375, -240, 90, 90, 0, 70),
    block(-375, -240, 90, 90, 0, 30),
    block(-375, -240, 52, 52, 30, 190),
    block(-510, -240, 90, 90, 0, 34),
    block(645, -240, 90, 90, 0, 20),
    block(-645, -240, 90, 90, 0, 44),
    block(780, -240, 90, 90, 0, 16),
    block(-780, -240, 90, 90, 0, 34),
    block(-780, -240, 56, 56, 34, 210),
    block(915, -240, 110, 110, 0, 60),
    block(915, -240, 76, 76, 60, 220),
    block(915, -240, 44, 44, 220, 290),
    block(-915, -240, 90, 90, 0, 26),
    // Lots along z = -105.
    block(105, -105, 90, 90, 0, 34),
    block(-105, -105, 90, 50, 0, 100),
    block(240, -105, 90, 90, 0, 34),
    block(240, -105, 56, 56, 34, 210),
    block(-240, -105, 90, 90, 0, 26),
    block(375, -105, 90, 90, 0, 34),
    block(510, -105, 90, 90, 0, 26),
    block(-510, -105, 90, 90, 0, 20),
    block(645, -105, 90, 90, 0, 52),
    block(-645, -105, 60, 60, 0, 110),
    block(780, -105, 90, 90, 0, 34),
    block(-780, -105, 110, 110, 0, 60),
    block(-780, -105, 76, 76, 60, 220),
    block(-780, -105, 44, 44, 220, 290),
    block(915, -105, 60, 60, 0, 110),
    block(-915, -105, 110, 110, 0, 60),
    block(-915, -105, 76, 76, 60, 220),
    block(-915, -105, 44, 44, 220, 290),
    // Lots along z = 105.
    block(105, 105, 90, 90, 0, 26),
    block(-105, 105, 90, 90, 0, 20),
    block(240, 105, 90, 50, 0, 100),
    block(375, 105, 90, 90, 0, 26),
    block(-375, 105, 90, 90, 0, 52),
    block(510, 105, 110, 110, 0, 60),
    block(510, 105, 76, 76, 60, 220),
    block(510, 105, 44, 44, 220, 290),
    block(-510, 105, 90, 90, 0, 34),
    block(-510, 105, 56, 56, 34, 210),
    block(645, 105, 90, 90, 0, 34),
    block(-645, 105, 110, 110, 0, 60),
    block(-645, 105, 76, 76, 60, 220),
    block(-645, 105, 44, 44, 220, 290),
    block(780, 105, 90, 90, 0, 70),
    block(-780, 105, 90, 90, 0, 44),
    block(915, 105, 70, 70, 0, 84),
    block(915, 105, 46, 46, 84, 150),
    block(915, 105, 24, 24, 150, 186),
    block(-915, 105, 90, 90, 0, 30),
    block(-915, 105, 52, 52, 30, 190),
    // Lots along z = 240. The first is what the tower stands on.
    block(-105, 240, 90, 90, 0, 34),
    block(240, 240, 90, 90, 0, 26),
    block(240, 240, 70, 40, 26, 96),
    block(-240, 240, 90, 90, 0, 26),
    block(375, 240, 90, 90, 0, 70),
    block(-375, 240, 90, 90, 0, 26),
    block(510, 240, 70, 70, 0, 84),
    block(510, 240, 46, 46, 84, 150),
    block(510, 240, 24, 24, 150, 186),
    block(-510, 240, 90, 90, 0, 44),
    block(645, 240, 70, 70, 0, 84),
    block(645, 240, 46, 46, 84, 150),
    block(645, 240, 24, 24, 150, 186),
    block(-645, 240, 90, 90, 0, 16),
    block(780, 240, 90, 90, 0, 44),
    block(-780, 240, 90, 90, 0, 34),
    block(915, 240, 90, 90, 0, 34),
    block(-915, 240, 90, 90, 0, 34),
    // Lots along z = 375.
    block(105, 375, 90, 90, 0, 26),
    block(-105, 375, 90, 90, 0, 34),
    block(240, 375, 90, 90, 0, 70),
    block(-240, 375, 90, 90, 0, 34),
    block(-375, 375, 90, 90, 0, 30),
    block(-375, 375, 52, 52, 30, 190),
    block(510, 375, 90, 90, 0, 44),
    block(645, 375, 60, 60, 0, 110),
    block(-645, 375, 110, 110, 0, 60),
    block(-645, 375, 76, 76, 60, 220),
    block(-645, 375, 44, 44, 220, 290),
    block(780, 375, 90, 90, 0, 30),
    block(780, 375, 52, 52, 30, 190),
    block(-780, 375, 90, 90, 0, 70),
    block(915, 375, 90, 90, 0, 44),
    block(-915, 375, 110, 110, 0, 60),
    block(-915, 375, 76, 76, 60, 220),
    block(-915, 375, 44, 44, 220, 290),
    // Lots along z = 510.
    block(240, 510, 90, 90, 0, 30),
    block(-240, 510, 90, 90, 0, 70),
    block(375, 510, 90, 90, 0, 30),
    block(375, 510, 44, 70, 30, 130),
    block(-375, 510, 90, 90, 0, 52),
    block(510, 510, 110, 110, 0, 60),
    block(510, 510, 76, 76, 60, 220),
    block(510, 510, 44, 44, 220, 290),
    block(-510, 510, 90, 90, 0, 52),
    block(645, 510, 110, 110, 0, 60),
    block(645, 510, 76, 76, 60, 220),
    block(645, 510, 44, 44, 220, 290),
    block(-645, 510, 90, 90, 0, 34),
    block(780, 510, 90, 90, 0, 16),
    block(-780, 510, 110, 110, 0, 60),
    block(-780, 510, 76, 76, 60, 220),
    block(-780, 510, 44, 44, 220, 290),
    block(915, 510, 60, 60, 0, 110),
    block(-915, 510, 60, 60, 0, 110),
    // Lots along z = 645.
    block(240, 645, 90, 50, 0, 100),
    block(-240, 645, 70, 70, 0, 84),
    block(-240, 645, 46, 46, 84, 150),
    block(-240, 645, 24, 24, 150, 186),
    block(375, 645, 90, 90, 0, 26),
    block(-375, 645, 90, 90, 0, 34),
    block(-375, 645, 56, 56, 34, 210),
    block(510, 645, 90, 90, 0, 30),
    block(510, 645, 52, 52, 30, 190),
    block(-510, 645, 90, 90, 0, 16),
    block(645, 645, 70, 70, 0, 84),
    block(645, 645, 46, 46, 84, 150),
    block(645, 645, 24, 24, 150, 186),
    block(-645, 645, 110, 110, 0, 60),
    block(-645, 645, 76, 76, 60, 220),
    block(-645, 645, 44, 44, 220, 290),
    block(780, 645, 90, 90, 0, 30),
    block(780, 645, 52, 52, 30, 190),
    block(-780, 645, 70, 70, 0, 84),
    block(-780, 645, 46, 46, 84, 150),
    block(-780, 645, 24, 24, 150, 186),
    block(915, 645, 110, 110, 0, 60),
    block(915, 645, 76, 76, 60, 220),
    block(915, 645, 44, 44, 220, 290),
    block(-915, 645, 90, 90, 0, 52),
    // Lots along z = 780.
    block(240, 780, 90, 90, 0, 44),
    block(-240, 780, 90, 90, 0, 34),
    block(375, 780, 60, 60, 0, 110),
    block(-375, 780, 90, 90, 0, 34),
    block(510, 780, 90, 90, 0, 26),
    block(-510, 780, 110, 110, 0, 60),
    block(-510, 780, 76, 76, 60, 220),
    block(-510, 780, 44, 44, 220, 290),
    block(645, 780, 90, 90, 0, 44),
    block(-645, 780, 90, 90, 0, 26),
    block(780, 780, 90, 90, 0, 70),
    block(-780, 780, 90, 90, 0, 26),
    block(915, 780, 90, 90, 0, 44),
    block(-915, 780, 90, 90, 0, 16),
    // Lots along z = 915.
    block(105, 915, 90, 90, 0, 26),
    block(-105, 915, 90, 90, 0, 34),
    block(240, 915, 90, 90, 0, 44),
    block(-240, 915, 90, 90, 0, 52),
    block(375, 915, 90, 90, 0, 30),
    block(-375, 915, 90, 90, 0, 70),
    block(510, 915, 90, 90, 0, 52),
    block(-510, 915, 90, 90, 0, 30),
    block(-510, 915, 52, 52, 30, 190),
    block(645, 915, 90, 90, 0, 34),
    block(-645, 915, 90, 90, 0, 34),
    block(780, 915, 110, 110, 0, 60),
    block(780, 915, 76, 76, 60, 220),
    block(780, 915, 44, 44, 220, 290),
    block(-780, 915, 70, 70, 0, 84),
    block(-780, 915, 46, 46, 84, 150),
    block(-780, 915, 24, 24, 150, 186),
    block(915, 915, 70, 70, 0, 84),
    block(915, 915, 46, 46, 84, 150),
    block(915, 915, 24, 24, 150, 186),
    block(-915, 915, 90, 90, 0, 34),
    block(-915, 915, 56, 56, 34, 210),
];

const STACKS: &[Stack] = &[
    // On the square in front of the wall.
    stack(-150, -740, true, (2, 1, 2)),
    stack(160, -735, false, (3, 1, 2)),
    stack(300, -745, true, (2, 1, 2)),
    stack(-330, -740, false, (3, 1, 1)),
    // Along the avenue and in the streets.
    stack(-48, -300, false, (1, 2, 2)),
    stack(46, -170, false, (1, 2, 1)),
    stack(172, -300, false, (2, 1, 2)),
    stack(-172, -110, false, (2, 1, 2)),
    stack(307, -172, true, (2, 1, 2)),
    stack(-307, -440, false, (2, 1, 2)),
    stack(-48, 140, false, (1, 2, 2)),
    stack(46, 330, false, (1, 2, 2)),
    stack(172, 105, false, (2, 1, 2)),
    stack(-172, 330, false, (2, 1, 1)),
    stack(-442, 172, true, (2, 1, 2)),
    stack(442, 40, false, (2, 1, 2)),
    // The parks are full of them.
    stack(-375, -105, true, (3, 1, 2)),
    stack(510, -240, false, (3, 1, 3)),
    stack(-510, 375, true, (3, 1, 2)),
    stack(375, 375, false, (3, 1, 2)),
    stack(-240, 105, true, (3, 1, 2)),
    stack(105, 510, false, (3, 1, 2)),
    stack(-105, 510, true, (2, 1, 2)),
    stack(645, -510, false, (3, 1, 2)),
];

const LOOSE: &[Prop] = &[
    boxed(PropKind::Tank, 140, -730, 10, 10, 0, 14),
    boxed(PropKind::Tank, -190, -735, 10, 10, 0, 14),
    boxed(PropKind::Tank, -204, -729, 10, 10, 0, 14),
    boxed(PropKind::Tank, 172, -430, 10, 10, 0, 14),
    boxed(PropKind::Tank, -172, -240, 10, 10, 0, 14),
    boxed(PropKind::Tank, 307, 40, 10, 10, 0, 14),
    boxed(PropKind::Tank, 321, 34, 10, 10, 0, 14),
    boxed(PropKind::Tank, -307, 105, 10, 10, 0, 14),
    boxed(PropKind::Tank, 172, 375, 10, 10, 0, 14),
    boxed(PropKind::Tank, -442, -240, 10, 10, 0, 14),
    // Lamps down the avenue.
    boxed(PropKind::Mast, -44, -640, 4, 4, 0, 40),
    boxed(PropKind::Mast, 44, -640, 4, 4, 0, 40),
    boxed(PropKind::Mast, -44, -520, 4, 4, 0, 40),
    boxed(PropKind::Mast, 44, -520, 4, 4, 0, 40),
    boxed(PropKind::Mast, -44, -200, 4, 4, 0, 40),
    boxed(PropKind::Mast, 44, -240, 4, 4, 0, 40),
    boxed(PropKind::Mast, -44, -100, 4, 4, 0, 40),
    boxed(PropKind::Mast, 44, -100, 4, 4, 0, 40),
    boxed(PropKind::Mast, -44, 200, 4, 4, 0, 40),
    boxed(PropKind::Mast, 44, 200, 4, 4, 0, 40),
    boxed(PropKind::Mast, -44, 400, 4, 4, 0, 40),
    boxed(PropKind::Mast, 44, 440, 4, 4, 0, 40),
    // Low walls, to walk from one to the next against the wind.
    boxed(PropKind::Barrier, -24, -560, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 26, -470, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 172, -200, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -172, -380, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -28, 60, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 28, 270, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 172, 172, 24, 4, 0, 9),
];

/// Where the doors stand with this gap from the middle to either.
const fn doors(gap: i32) -> [Solid; 2] {
    let (off, z) = (gap + DOOR / 2, WALL + SLAB / 2);
    [block(-off, z, DOOR, SLAB, 0, 460), block(off, z, DOOR, SLAB, 0, 460)]
}

/// Everything that stands only for a while.
pub(crate) fn parts() -> impl Iterator<Item = (Piece, Solid)> {
    let doors = GAPS.iter().enumerate().flat_map(|(place, gap)| doors(*gap).map(|solid| (Piece::Door(place), solid)));
    PIECES.iter().copied().chain(doors)
}

/// Everything there that can be shot at. The rams come last.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp, u16)> {
    let on = |x, y, z| Vec3Fp::ints(x, y, z);
    // The crowbar's guns look back up the avenue.
    [
        (FixtureKind::Needle, on(-30, 240, -806)),
        (FixtureKind::Needle, on(30, 240, -806)),
        (FixtureKind::Scythe, on(0, 240, -822)),
        (FixtureKind::Rake, on(0, 200, -772)),
        // On the roofs beside the avenue.
        (FixtureKind::Anchor, on(-172, 0, 172)),
        (FixtureKind::Anchor, on(172, 0, 0)),
        (FixtureKind::Anchor, on(-172, 0, -307)),
        (FixtureKind::Anchor, on(172, 0, -560)),
        (FixtureKind::Ram, on(-74, 60, -778)),
        (FixtureKind::Ram, on(74, 60, -778)),
        (FixtureKind::Ram, on(0, 130, -752)),
    ]
    .map(|(kind, at)| (kind, at, 0x8000))
    .to_vec()
}

pub(crate) fn bulkhead() -> Arena {
    let solids = WALLS.iter().chain(CITY).copied().collect();
    let spawns = [(Vec3Fp::ints(0, 0, 700), 0), (Vec3Fp::ints(0, 0, 60), 0x8000)];
    let parts = parts().map(|(_, solid)| Prop { kind: PropKind::Section, solid });
    let props = parts.chain(props::one_side(STACKS, LOOSE)).collect();
    // Outside there is nothing to stand on.
    Arena::new(fp_int(1000), fp_int(450), solids, spawns).in_place(Place::Bulkhead).with_floor(fp_int(-700)).with_props(props)
}
