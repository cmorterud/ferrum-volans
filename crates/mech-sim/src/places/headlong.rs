//! The back of a starship at full speed. It flies toward -z, so whoever starts at the near end looks
//! at the bow and the other side at the engines.
//!
//! Down the middle runs an open avenue under three great hoops. Either side of it, the ship's cargo
//! tracks still run: strips of deck that carry a mech along the hull, one to the bow and one to the
//! stern, and two more further out that go the other way. Everything that stands on the hull is
//! drawn out along the ship, so there is cover from the side almost everywhere and hardly any from
//! ahead or behind.

use crate::arena::{Arena, Place, Solid, block};
use crate::lanes::Lane;
use crate::math::{Vec2Fp, Vec3Fp, fp_int};
use crate::props::{self, Prop, PropKind, Stack, boxed, stack};

const HULL: &[Solid] = &[
    // The avenue. A beacon on each side of the middle, and fins to fight round.
    block(0, 70, 64, 60, 0, 28),
    block(0, 70, 34, 34, 28, 72),
    block(-54, 190, 14, 90, 0, 22),
    block(50, 270, 14, 90, 0, 22),
    block(-56, 330, 26, 44, 0, 11),
    block(64, 160, 26, 44, 0, 11),
    block(-40, 540, 14, 80, 0, 22),
    block(48, 600, 26, 44, 0, 11),
    // The hoops over it: the one in the middle, one short of the start and one behind it.
    block(112, 0, 20, 30, 0, 130),
    block(61, 0, 122, 26, 130, 148),
    block(112, 300, 20, 30, 0, 104),
    block(-112, 300, 20, 30, 0, 104),
    block(0, 300, 244, 26, 104, 120),
    block(112, 660, 20, 30, 0, 130),
    block(-112, 660, 20, 30, 0, 130),
    block(0, 660, 244, 26, 130, 148),
    // Bridges from its legs over the tracks, level with the roofs they lead to.
    block(178, 300, 112, 20, 38, 46),
    block(-175, 300, 106, 20, 62, 70),
    // The citadel: a stair of decks up to the bridge the ship is flown from.
    block(300, 190, 130, 240, 0, 46),
    block(306, 180, 90, 160, 46, 92),
    block(310, 170, 50, 90, 92, 168),
    block(310, 160, 36, 50, 168, 216),
    // A hangar in two halves, open at both ends: wide enough to launch through. The gap between them lets
    // whoever is inside and whoever is on the roof get at each other.
    block(-235, 122, 16, 84, 0, 56),
    block(-365, 122, 16, 84, 0, 56),
    block(-300, 122, 146, 84, 56, 70),
    block(-235, 278, 16, 84, 0, 56),
    block(-365, 278, 16, 84, 0, 56),
    block(-300, 278, 146, 84, 56, 70),
    block(-300, 278, 60, 64, 70, 96),
    // Fields of radiators, edge on to the way it flies.
    block(450, 120, 10, 180, 0, 62),
    block(494, 120, 10, 180, 0, 62),
    block(538, 120, 10, 180, 0, 62),
    block(-450, 400, 10, 200, 0, 88),
    block(-498, 400, 10, 200, 0, 88),
    block(-546, 400, 10, 200, 0, 88),
    // Between the citadel and the outer track.
    block(440, 330, 70, 110, 0, 34),
    block(545, 330, 60, 60, 0, 58),
    block(-460, 170, 80, 120, 0, 40),
    block(-560, 190, 50, 90, 0, 74),
    // Batteries beyond it.
    block(800, 230, 120, 140, 0, 36),
    block(800, 230, 80, 80, 36, 66),
    block(-800, 480, 120, 140, 0, 36),
    block(-800, 480, 80, 80, 36, 66),
    // Further out, with room to launch between.
    block(300, 470, 110, 130, 0, 78),
    block(304, 480, 60, 70, 78, 126),
    block(-280, 480, 100, 150, 0, 52),
    block(-290, 500, 60, 80, 52, 112),
    block(500, 520, 90, 160, 0, 112),
    block(510, 540, 50, 90, 112, 158),
    block(-500, 680, 110, 150, 0, 140),
    block(-505, 690, 60, 80, 140, 210),
    block(800, 460, 90, 170, 0, 72),
    block(890, 100, 60, 130, 0, 96),
    block(-860, 200, 80, 190, 0, 108),
    block(-870, 210, 50, 110, 108, 150),
    block(-740, 100, 60, 90, 0, 44),
    block(850, 760, 130, 210, 0, 170),
    block(858, 780, 80, 120, 170, 240),
    block(-840, 800, 120, 200, 0, 126),
    block(320, 740, 90, 180, 0, 96),
    block(-300, 760, 80, 170, 0, 118),
    block(520, 840, 120, 120, 0, 62),
    block(-530, 900, 120, 70, 0, 74),
    block(0, 850, 200, 50, 0, 40),
    block(0, 855, 110, 30, 40, 74),
    block(200, 930, 90, 60, 0, 54),
    block(-180, 940, 70, 60, 0, 66),
];

/// The cargo tracks, 40 m wide and a whole number of the deck's 125 m tiles long. The one on a side's right hand always goes its way.
const LANES: &[Lane] = &[track(170, 750, -TRACK_SPEED), track(640, 875, TRACK_SPEED)];

/// Metres a second. A mech boosts at 78, so nobody boosts against a track, but a quick boost makes way.
const TRACK_SPEED: i32 = 100;

const fn track(x: i32, half: i32, speed: i32) -> Lane {
    Lane {
        min: Vec2Fp::new(fp_int(x - 20), fp_int(-half)),
        max: Vec2Fp::new(fp_int(x + 20), fp_int(half)),
        flow: Vec2Fp::new(fp_int(0), fp_int(speed)),
    }
}

const STACKS: &[Stack] = &[
    // Along the avenue.
    stack(-20, 250, false, (2, 1, 2)),
    stack(24, 350, false, (2, 1, 1)),
    stack(80, 60, false, (2, 1, 2)),
    stack(-84, 110, false, (1, 2, 2)),
    stack(-84, 420, false, (2, 1, 3)),
    stack(86, 480, false, (2, 2, 2)),
    stack(12, 740, true, (2, 2, 2)),
    // Waiting beside the tracks to be loaded.
    stack(212, 40, false, (2, 1, 2)),
    stack(214, 350, false, (2, 1, 3)),
    stack(-208, 400, false, (2, 1, 2)),
    stack(-208, 40, false, (1, 2, 3)),
    stack(600, 210, false, (2, 1, 3)),
    stack(600, 440, false, (2, 2, 2)),
    stack(-604, 300, false, (2, 1, 2)),
    stack(-604, 520, false, (2, 2, 3)),
    stack(690, 330, false, (2, 1, 2)),
    stack(-690, 250, false, (2, 2, 2)),
    // In the hangar, along its walls, and on its roof.
    stack(-248, 130, false, (1, 2, 2)),
    stack(-351, 270, false, (1, 3, 3)),
    Stack { x: -345, z: 110, on: 70, across: false, size: (2, 1, 2) },
    // On the citadel's lowest deck.
    Stack { x: 280, z: 285, on: 46, across: true, size: (2, 1, 2) },
    stack(400, 590, true, (2, 1, 3)),
    stack(-390, 600, false, (3, 1, 3)),
    stack(700, 640, false, (3, 1, 3)),
    stack(-700, 660, true, (3, 1, 2)),
];

const LOOSE: &[Prop] = &[
    // Fuel for whatever the hangar holds, and for the batteries.
    boxed(PropKind::Tank, -262, 286, 10, 10, 0, 14),
    boxed(PropKind::Tank, -262, 302, 10, 10, 0, 14),
    boxed(PropKind::Tank, -340, 110, 10, 10, 0, 14),
    boxed(PropKind::Tank, 472, 40, 10, 10, 0, 14),
    boxed(PropKind::Tank, 516, 230, 10, 10, 0, 14),
    boxed(PropKind::Tank, 400, 60, 10, 10, 0, 14),
    boxed(PropKind::Tank, 710, 180, 10, 10, 0, 14),
    boxed(PropKind::Tank, 710, 196, 10, 10, 0, 14),
    boxed(PropKind::Tank, -710, 440, 10, 10, 0, 14),
    boxed(PropKind::Tank, -710, 456, 10, 10, 0, 14),
    boxed(PropKind::Tank, -400, 320, 10, 10, 0, 14),
    boxed(PropKind::Tank, 90, 210, 10, 10, 0, 14),
    boxed(PropKind::Tank, 390, 700, 10, 10, 0, 14),
    boxed(PropKind::Tank, -400, 760, 10, 10, 0, 14),
    // Aerials down both sides of the avenue, and out among the batteries.
    boxed(PropKind::Mast, -92, 160, 4, 4, 0, 46),
    boxed(PropKind::Mast, 92, 120, 4, 4, 0, 46),
    boxed(PropKind::Mast, -92, 240, 4, 4, 0, 46),
    boxed(PropKind::Mast, 92, 250, 4, 4, 0, 46),
    boxed(PropKind::Mast, -92, 380, 4, 4, 0, 46),
    boxed(PropKind::Mast, 92, 380, 4, 4, 0, 46),
    boxed(PropKind::Mast, -92, 560, 4, 4, 0, 46),
    boxed(PropKind::Mast, 92, 560, 4, 4, 0, 46),
    boxed(PropKind::Mast, 400, 420, 4, 4, 0, 46),
    boxed(PropKind::Mast, -400, 480, 4, 4, 0, 46),
    boxed(PropKind::Mast, 720, 60, 4, 4, 0, 46),
    boxed(PropKind::Mast, -720, 330, 4, 4, 0, 46),
    boxed(PropKind::Mast, 700, 560, 4, 4, 0, 46),
    boxed(PropKind::Mast, -700, 850, 4, 4, 0, 46),
    // Blast screens across the open ground.
    boxed(PropKind::Barrier, 0, 150, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -20, 390, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 30, 500, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 62, 410, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -300, 70, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -300, 330, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 400, 250, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 600, 90, 4, 24, 0, 9),
    boxed(PropKind::Barrier, -400, 120, 4, 24, 0, 9),
    boxed(PropKind::Barrier, -690, 380, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 700, 420, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 400, 500, 24, 4, 0, 9),
    // The barrels of the great turrets.
    boxed(PropKind::Spar, 784, 140, 8, 100, 46, 8),
    boxed(PropKind::Spar, 816, 140, 8, 100, 46, 8),
    boxed(PropKind::Spar, -816, 390, 8, 100, 46, 8),
    boxed(PropKind::Spar, -784, 390, 8, 100, 46, 8),
];

pub(crate) fn headlong() -> Arena {
    let hull = HULL.iter().copied().chain(HULL.iter().map(Solid::across_the_middle)).collect();
    let lanes = LANES.iter().copied().chain(LANES.iter().map(Lane::across_the_middle)).collect();
    let spawns = [(Vec3Fp::ints(0, 0, 440), 0), (Vec3Fp::ints(0, 0, -440), 0x8000)];
    Arena::new(fp_int(1000), fp_int(450), hull, spawns)
        .in_place(Place::Headlong)
        .with_lanes(lanes)
        .with_props(props::both_sides(STACKS, LOOSE))
        .with_landmarks(&[], &[(0, 300, 104), (0, 660, 130)])
}
