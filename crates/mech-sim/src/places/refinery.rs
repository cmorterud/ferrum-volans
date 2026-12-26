//! A refinery on stilts over the storms of a giant planet. There is no ground: only decks at
//! different heights, and between them a long way down into the clouds.
//!
//! The two sides start at either end of a causeway. In its middle a column goes down through a hole in the
//! great deck and draws up what the storm holds. Everything at [`DECK`] can be walked to. The rest takes
//! thrusters. What falling into the clouds does is in `storm.rs`.

use crate::arena::{Arena, Place, Solid, block};
use crate::math::{Vec3Fp, fp_int};
use crate::props::{self, Prop, PropKind, Stack, boxed};
use crate::storm::Storm;

/// The height of the decks that can be reached on foot.
const DECK: i32 = 150;

/// The clouds end this high up, and lightning strikes what sinks to the second height.
const STORM: Storm = Storm { top: fp_int(62), strikes: fp_int(22) };

/// The column in the middle, a storey at a time, and the walk round it. They are their own twins.
const COLUMN: &[Solid] = &[block(0, 0, 60, 60, 0, 300), block(0, 0, 44, 44, 300, 420)];

const NEAR_SIDE: &[Solid] = &[
    // Where a side starts, and the causeway to the middle.
    block(0, 440, 360, 260, 136, 150),
    block(0, 230, 64, 160, 136, 150),
    // The great deck, in four pieces round the hole that the column goes down through.
    block(0, 112, 420, 76, 136, 150),
    block(142, 0, 136, 148, 136, 150),
    // A yard to one side of it, and the short way over.
    block(-375, 150, 210, 260, 136, 150),
    block(-240, 60, 60, 48, 140, 150),
    // The works, on foot from the start.
    block(-560, 480, 260, 200, 136, 150),
    block(-305, 500, 250, 36, 140, 150),
    // A terrace that looks down on the middle.
    block(400, 250, 260, 200, 176, 190),
    // The tank farm, close over the clouds, and a stepping stone to it.
    block(600, 560, 240, 220, 96, 110),
    block(330, 510, 90, 90, 126, 140),
    // Further out: behind the start, to both sides, and in the corners.
    block(0, 790, 340, 140, 166, 180),
    block(820, 180, 180, 260, 136, 150),
    block(630, 250, 200, 28, 180, 190),
    block(-800, 150, 180, 220, 120, 134),
    block(-595, 150, 230, 28, 140, 150),
    block(-720, 790, 220, 200, 196, 210),
    block(420, 830, 180, 160, 126, 140),
    block(800, 830, 160, 160, 226, 240),
    // The walk round the column, high up.
    block(0, 47, 128, 34, 230, 240),
    block(47, 0, 34, 60, 230, 240),
    // Buildings. At the start they stand along the edges.
    block(-146, 536, 56, 56, 150, 218),
    block(142, 540, 64, 48, 150, 186),
    // On the great deck.
    block(-150, 112, 48, 48, 150, 200),
    block(162, 116, 60, 52, 150, 240),
    block(160, 0, 60, 90, 150, 276),
    // In the yard.
    block(-428, 232, 60, 60, 150, 296),
    block(-336, 236, 40, 40, 150, 216),
    block(-426, 72, 56, 48, 150, 184),
    // On the terrace.
    block(470, 304, 80, 60, 190, 330),
    block(316, 310, 48, 48, 190, 236),
    block(480, 186, 52, 40, 190, 214),
    // Silos on the tank farm.
    block(530, 500, 48, 48, 110, 152),
    block(594, 500, 48, 48, 110, 152),
    block(658, 500, 48, 48, 110, 152),
    block(530, 620, 48, 48, 110, 152),
    // The works: three cracking towers on a line, and the hall that feeds them.
    block(-640, 420, 32, 32, 150, 310),
    block(-592, 420, 32, 32, 150, 310),
    block(-544, 420, 32, 32, 150, 310),
    block(-610, 530, 110, 56, 150, 222),
    // The rest.
    block(0, 812, 70, 52, 180, 310),
    block(-116, 806, 56, 56, 180, 214),
    block(844, 236, 90, 72, 150, 270),
    block(786, 100, 50, 50, 150, 186),
    block(-822, 178, 70, 100, 134, 236),
    block(-746, 814, 100, 90, 210, 370),
    block(434, 856, 60, 60, 140, 236),
    block(812, 846, 60, 60, 240, 306),
    // What it all stands on, down into the clouds.
    block(-120, 360, 36, 36, 0, 136),
    block(120, 360, 36, 36, 0, 136),
    block(-120, 520, 36, 36, 0, 136),
    block(120, 520, 36, 36, 0, 136),
    block(-150, 112, 36, 36, 0, 136),
    block(150, 112, 36, 36, 0, 136),
    block(-420, 80, 36, 36, 0, 136),
    block(-420, 220, 36, 36, 0, 136),
    block(-330, 150, 36, 36, 0, 136),
    block(-630, 430, 36, 36, 0, 136),
    block(-490, 430, 36, 36, 0, 136),
    block(-560, 530, 36, 36, 0, 136),
    block(340, 250, 36, 36, 0, 176),
    block(470, 250, 36, 36, 0, 176),
    block(530, 560, 36, 36, 0, 96),
    block(670, 560, 36, 36, 0, 96),
    block(330, 510, 36, 36, 0, 126),
    block(-100, 790, 36, 36, 0, 166),
    block(100, 790, 36, 36, 0, 166),
    block(820, 110, 36, 36, 0, 136),
    block(820, 250, 36, 36, 0, 136),
    block(-800, 150, 36, 36, 0, 120),
    block(-770, 790, 36, 36, 0, 196),
    block(-670, 790, 36, 36, 0, 196),
    block(420, 830, 36, 36, 0, 126),
    block(800, 830, 36, 36, 0, 226),
];

const fn stack(x: i32, z: i32, on: i32, across: bool, size: (i32, i32, i32)) -> Stack {
    Stack { x, z, on, across, size }
}

const STACKS: &[Stack] = &[
    // By the start, and along the causeway's ends.
    stack(-110, 420, DECK, false, (2, 1, 2)),
    stack(116, 440, DECK, true, (2, 1, 2)),
    stack(60, 350, DECK, true, (2, 1, 1)),
    stack(-80, 340, DECK, false, (3, 1, 2)),
    stack(-24, 180, DECK, false, (1, 1, 2)),
    // The great deck.
    stack(-70, 120, DECK, true, (2, 1, 2)),
    stack(90, 100, DECK, false, (3, 1, 2)),
    stack(96, -20, DECK, false, (2, 1, 1)),
    // The yard is full of them.
    stack(-340, 170, DECK, true, (3, 1, 3)),
    stack(-430, 150, DECK, false, (3, 1, 3)),
    stack(-360, 60, DECK, false, (2, 2, 2)),
    stack(-300, 120, DECK, true, (2, 1, 1)),
    stack(-300, 240, DECK, false, (2, 1, 2)),
    // The works, the terrace and the rest.
    stack(-480, 470, DECK, false, (3, 1, 3)),
    stack(-500, 550, DECK, true, (3, 1, 2)),
    stack(330, 200, 190, true, (3, 1, 2)),
    stack(410, 230, 190, false, (2, 1, 2)),
    stack(800, 170, DECK, true, (3, 1, 3)),
    stack(-840, 90, 134, false, (2, 1, 2)),
    stack(370, 800, 140, true, (3, 1, 2)),
    stack(-650, 750, 210, false, (3, 1, 2)),
];

const LOOSE: &[Prop] = &[
    // Gas, and a great deal of it on the farm.
    boxed(PropKind::Tank, 640, 566, 10, 10, 110, 14),
    boxed(PropKind::Tank, 654, 566, 10, 10, 110, 14),
    boxed(PropKind::Tank, 668, 566, 10, 10, 110, 14),
    boxed(PropKind::Tank, 640, 582, 10, 10, 110, 14),
    boxed(PropKind::Tank, 654, 582, 10, 10, 110, 14),
    boxed(PropKind::Tank, 580, 610, 10, 10, 110, 14),
    boxed(PropKind::Tank, 594, 616, 10, 10, 110, 14),
    boxed(PropKind::Tank, 530, 560, 10, 10, 110, 14),
    boxed(PropKind::Tank, 340, 524, 10, 10, 140, 14),
    boxed(PropKind::Tank, -164, 160 - 24, 10, 10, 150 + 50, 14),
    boxed(PropKind::Tank, 150, 480, 10, 10, 150, 14),
    boxed(PropKind::Tank, 164, 486, 10, 10, 150, 14),
    boxed(PropKind::Tank, -140, 82, 10, 10, 150, 14),
    boxed(PropKind::Tank, 100, 56, 10, 10, 150, 14),
    boxed(PropKind::Tank, -300, 200, 10, 10, 150, 14),
    boxed(PropKind::Tank, -314, 206, 10, 10, 150, 14),
    boxed(PropKind::Tank, -470, 82, 10, 10, 150, 14),
    boxed(PropKind::Tank, -560, 480, 10, 10, 150, 14),
    boxed(PropKind::Tank, -576, 478, 10, 10, 150, 14),
    boxed(PropKind::Tank, -640, 480, 10, 10, 150, 14),
    boxed(PropKind::Tank, 380, 310, 10, 10, 190, 14),
    boxed(PropKind::Tank, 394, 316, 10, 10, 190, 14),
    boxed(PropKind::Tank, 780, 270, 10, 10, 150, 14),
    boxed(PropKind::Tank, 60, 760, 10, 10, 180, 14),
    boxed(PropKind::Tank, 74, 766, 10, 10, 180, 14),
    boxed(PropKind::Tank, -680, 860, 10, 10, 210, 14),
    // Lamps along the causeway and at the corners of the decks.
    boxed(PropKind::Mast, -28, 290, 4, 4, 150, 34),
    boxed(PropKind::Mast, 28, 290, 4, 4, 150, 34),
    boxed(PropKind::Mast, -28, 230, 4, 4, 150, 34),
    boxed(PropKind::Mast, 28, 230, 4, 4, 150, 34),
    boxed(PropKind::Mast, 28, 170, 4, 4, 150, 34),
    boxed(PropKind::Mast, -174, 316, 4, 4, 150, 42),
    boxed(PropKind::Mast, 174, 316, 4, 4, 150, 42),
    boxed(PropKind::Mast, 274, 156, 4, 4, 190, 42),
    boxed(PropKind::Mast, -276, 272, 4, 4, 150, 42),
    boxed(PropKind::Mast, 486, 456, 4, 4, 110, 42),
    boxed(PropKind::Mast, 714, 456, 4, 4, 110, 42),
    boxed(PropKind::Mast, -684, 574, 4, 4, 150, 42),
    boxed(PropKind::Mast, 736, 56, 4, 4, 150, 42),
    boxed(PropKind::Mast, -164, 726, 4, 4, 180, 42),
    // Low walls to fight from behind.
    boxed(PropKind::Barrier, 0, 140, 24, 4, 150, 9),
    boxed(PropKind::Barrier, -40, 380, 24, 4, 150, 9),
    boxed(PropKind::Barrier, 16, 330, 24, 4, 150, 9),
    boxed(PropKind::Barrier, 86, 390, 24, 4, 150, 9),
    boxed(PropKind::Barrier, 196, 60, 4, 24, 150, 9),
    boxed(PropKind::Barrier, 200, -30, 4, 24, 150, 9),
    boxed(PropKind::Barrier, -390, 110, 24, 4, 150, 9),
    boxed(PropKind::Barrier, -300, 84, 4, 24, 150, 9),
    boxed(PropKind::Barrier, 290, 260, 4, 24, 190, 9),
    boxed(PropKind::Barrier, 360, 160, 24, 4, 190, 9),
    boxed(PropKind::Barrier, 388, 160, 24, 4, 190, 9),
    boxed(PropKind::Barrier, -540, 390, 24, 4, 150, 9),
    boxed(PropKind::Barrier, 740, 160, 4, 24, 150, 9),
    boxed(PropKind::Barrier, 740, 190, 4, 24, 150, 9),
    // Flare stacks.
    boxed(PropKind::Spar, 684, 636, 14, 14, 110, 190),
    boxed(PropKind::Spar, -752, 74, 14, 14, 134, 190),
    boxed(PropKind::Spar, 120, 832, 14, 14, 180, 190),
];

pub(crate) fn refinery() -> Arena {
    let far = NEAR_SIDE.iter().map(Solid::across_the_middle);
    let solids = COLUMN.iter().chain(NEAR_SIDE).copied().chain(far).collect();
    let spawns = [(Vec3Fp::ints(0, DECK, 440), 0), (Vec3Fp::ints(0, DECK, -440), 0x8000)];
    let arena = Arena::new(fp_int(1000), fp_int(620), solids, spawns);
    // The three cracking towers knock each other over, and three of the bridges go down into the clouds.
    arena.over_a_storm(Place::Refinery, STORM).with_props(props::both_sides(STACKS, LOOSE)).with_landmarks(
        &[
            (-640, 420, DECK),
            (-592, 420, DECK),
            (-544, 420, DECK),
            (-428, 232, DECK),
            (160, 0, DECK),
            (162, 116, DECK),
            (470, 304, 190),
        ],
        &[(-305, 500, 140), (-595, 150, 140), (630, 250, 180)],
    )
}
