//! A flooded plain at sunset, round the foot of a cable to orbit.
//!
//! The foot stands in the middle on four legs, wide enough apart to launch between, and the two sides
//! start on either side of it. The water is open and fast, but every so often a surge runs out over
//! it, so there are barges, quays and a railway on stilts to be on by then.

use crate::arena::{Arena, Place, Solid, Stuff, block};
use crate::math::{Vec3Fp, fp_int};
use crate::props::{self, Prop, PropKind, Stack, boxed, stack};
use crate::surge::{self, Surge};

/// The foot of the cable, which has no twin because it is in the middle. One model covers it all.
const FOOT: &[Solid] = &[
    block(70, 70, 44, 44, 0, 96),
    block(-70, 70, 44, 44, 0, 96),
    block(70, -70, 44, 44, 0, 96),
    block(-70, -70, 44, 44, 0, 96),
    // The deck they carry, with its corners cut off.
    block(0, 0, 220, 130, 70, 88),
    block(0, 0, 130, 220, 70, 88),
    // What hangs under it, and leads the current down.
    block(0, 0, 16, 16, 34, 70),
    // The works on top of it, in steps.
    block(0, 0, 120, 76, 88, 130),
    block(0, 0, 76, 120, 88, 130),
    block(0, 0, 64, 64, 130, 190),
    // And the cable.
    block(0, 0, 40, 40, 190, 480),
];

/// What art/blender/tether.py makes a model for, by its size.
const HARBOUR: &[Solid] = &[
    // The railway that brings what goes up. One span of it lies in the water.
    block(190, 0, 160, 30, 44, 54),
    block(350, 0, 160, 30, 44, 54),
    block(670, 0, 160, 30, 44, 54),
    block(830, 0, 160, 30, 44, 54),
    block(955, 0, 90, 30, 44, 54),
    block(270, 0, 16, 40, 0, 44),
    block(430, 0, 16, 40, 0, 44),
    block(590, 0, 16, 40, 0, 44),
    block(750, 0, 16, 40, 0, 44),
    block(910, 0, 16, 40, 0, 44),
    block(512, 10, 120, 32, 0, 16),
    // Cars for the cable: two that wait on the railway, and two that fell.
    block(700, 0, 80, 16, 54, 72),
    block(860, 0, 80, 16, 54, 72),
    block(150, 480, 80, 34, 0, 28),
    block(-150, 135, 34, 80, 0, 28),
    // Barges.
    block(-150, 300, 100, 30, 0, 9),
    block(145, 215, 30, 100, 0, 9),
    block(-60, 580, 100, 30, 0, 9),
    block(420, 560, 100, 30, 0, 9),
    block(-520, 190, 100, 30, 0, 9),
    block(610, 330, 30, 100, 0, 9),
    block(-390, 660, 30, 100, 0, 9),
    // Breakwaters.
    block(60, 330, 90, 12, 0, 14),
    block(-60, 210, 90, 12, 0, 14),
    block(-255, 420, 12, 120, 0, 14),
    block(235, 640, 12, 120, 0, 14),
    // Cranes, each over a quay.
    block(320, 330, 90, 170, 0, 6),
    block(258, 330, 14, 40, 0, 80),
    block(382, 330, 14, 40, 0, 80),
    block(320, 330, 150, 20, 80, 98),
    block(-640, 420, 90, 170, 0, 6),
    block(-702, 420, 14, 40, 0, 80),
    block(-578, 420, 14, 40, 0, 80),
    block(-640, 420, 150, 20, 80, 98),
    block(640, 600, 90, 170, 0, 6),
    block(578, 600, 14, 40, 0, 80),
    block(702, 600, 14, 40, 0, 80),
    block(640, 600, 150, 20, 80, 98),
    // A hall to fly through.
    block(-400, 392, 170, 10, 0, 58),
    block(-400, 488, 170, 10, 0, 58),
    block(-400, 440, 170, 110, 58, 70),
    // The harbour's lookout.
    block(480, 180, 60, 60, 0, 14),
    block(480, 180, 26, 26, 14, 120),
    block(480, 180, 64, 64, 120, 146),
    // Silos.
    block(-300, 170, 50, 50, 0, 46),
    block(-300, 236, 50, 50, 0, 46),
    block(-366, 236, 50, 50, 0, 46),
    block(170, 740, 50, 50, 0, 46),
    block(236, 740, 50, 50, 0, 46),
];

/// Buildings of the same make as the colony's, further out.
const TOWN: &[Solid] = &[
    block(720, 180, 90, 90, 0, 128),
    block(-760, 210, 60, 220, 0, 70),
    block(840, 440, 70, 160, 0, 84),
    block(720, 850, 120, 120, 0, 210),
    block(-800, 700, 140, 100, 0, 150),
    block(-900, 880, 80, 80, 0, 240),
    block(440, 850, 200, 60, 0, 64),
    block(-520, 850, 60, 200, 0, 48),
    block(-160, 740, 40, 40, 0, 74),
    block(-100, 860, 40, 40, 0, 74),
    block(910, 700, 90, 90, 0, 170),
    block(-600, 640, 70, 70, 0, 120),
    block(-910, 470, 90, 90, 0, 170),
    block(520, 440, 40, 40, 0, 74),
];

const fn aboard(x: i32, z: i32, on: i32, across: bool, size: (i32, i32, i32)) -> Stack {
    Stack { on, ..stack(x, z, across, size) }
}

const STACKS: &[Stack] = &[
    // On the barges.
    aboard(-170, 300, 9, true, (3, 2, 2)),
    aboard(145, 235, 9, false, (3, 2, 2)),
    aboard(-80, 580, 9, true, (2, 2, 1)),
    aboard(440, 560, 9, true, (3, 3, 2)),
    aboard(-540, 190, 9, true, (3, 2, 3)),
    aboard(610, 345, 9, false, (3, 3, 2)),
    // On the quays, under the cranes.
    aboard(300, 300, 6, false, (3, 2, 3)),
    aboard(340, 370, 6, false, (2, 2, 2)),
    aboard(-660, 390, 6, false, (3, 2, 2)),
    aboard(-620, 460, 6, false, (3, 2, 3)),
    aboard(640, 570, 6, false, (4, 2, 3)),
    // On the railway, on the deck of the foot, and in the hall.
    aboard(200, 0, 54, true, (2, 3, 1)),
    aboard(88, 0, 88, false, (2, 2, 2)),
    stack(-430, 440, true, (3, 2, 2)),
    stack(-360, 466, true, (2, 2, 1)),
    // What washed off, standing in the shallows.
    stack(-60, 260, true, (2, 1, 1)),
    stack(200, 420, false, (2, 1, 2)),
    stack(-200, 520, true, (2, 1, 1)),
];

const LOOSE: &[Prop] = &[
    // Fuel, on a barge, on the quays and beside the silos.
    boxed(PropKind::Tank, -110, 294, 10, 10, 9, 14),
    boxed(PropKind::Tank, -110, 306, 10, 10, 9, 14),
    boxed(PropKind::Tank, 145, 180, 10, 10, 9, 14),
    boxed(PropKind::Tank, -30, 580, 10, 10, 9, 14),
    boxed(PropKind::Tank, 300, 400, 10, 10, 6, 14),
    boxed(PropKind::Tank, -390, 640, 10, 10, 9, 14),
    boxed(PropKind::Tank, -390, 656, 10, 10, 9, 14),
    boxed(PropKind::Tank, -390, 672, 10, 10, 9, 14),
    boxed(PropKind::Tank, 620, 650, 10, 10, 6, 14),
    boxed(PropKind::Tank, 634, 656, 10, 10, 6, 14),
    boxed(PropKind::Tank, -250, 200, 10, 10, 0, 14),
    boxed(PropKind::Tank, -340, 196, 10, 10, 0, 14),
    boxed(PropKind::Tank, -500, 190, 10, 10, 9, 14),
    boxed(PropKind::Tank, -88, 36, 10, 10, 88, 14),
    boxed(PropKind::Tank, -88, 24, 10, 10, 88, 14),
    // The way in for ships: lights on both sides of it, all the way to the foot.
    boxed(PropKind::Mast, -36, 120, 4, 4, 0, 46),
    boxed(PropKind::Mast, 36, 120, 4, 4, 0, 46),
    boxed(PropKind::Mast, -36, 180, 4, 4, 0, 46),
    boxed(PropKind::Mast, 36, 180, 4, 4, 0, 46),
    boxed(PropKind::Mast, -36, 280, 4, 4, 0, 46),
    boxed(PropKind::Mast, 36, 280, 4, 4, 0, 46),
    boxed(PropKind::Mast, -36, 500, 4, 4, 0, 46),
    boxed(PropKind::Mast, 36, 500, 4, 4, 0, 46),
    boxed(PropKind::Mast, 36, 620, 4, 4, 0, 46),
    boxed(PropKind::Mast, -36, 700, 4, 4, 0, 46),
    boxed(PropKind::Mast, 36, 700, 4, 4, 0, 46),
    boxed(PropKind::Mast, 440, 260, 4, 4, 0, 46),
    boxed(PropKind::Mast, 520, 300, 4, 4, 0, 46),
    boxed(PropKind::Mast, -460, 300, 4, 4, 0, 46),
    boxed(PropKind::Mast, -500, 560, 4, 4, 0, 46),
    boxed(PropKind::Mast, 320, 700, 4, 4, 0, 46),
    // Floating booms across the open water.
    boxed(PropKind::Barrier, -100, 390, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -130, 390, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 210, 150, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 240, 150, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -210, 90, 4, 24, 0, 9),
    boxed(PropKind::Barrier, -210, 60, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 330, 110, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 360, 110, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -430, 110, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -460, 110, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 480, 380, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 480, 410, 4, 24, 0, 9),
];

pub(crate) fn tether() -> Arena {
    let near = || HARBOUR.iter().chain(TOWN);
    let solids = FOOT.iter().copied().chain(near().copied()).chain(near().map(Solid::across_the_middle)).collect();
    let spawns = [(Vec3Fp::ints(0, 0, 440), 0), (Vec3Fp::ints(0, 0, -440), 0x8000)];
    let mut arena = Arena::new(fp_int(1000), fp_int(450), solids, spawns)
        .in_place(Place::Tether)
        .with_props(props::both_sides(STACKS, LOOSE))
        .with_landmarks(&[(480, 180, 14)], &[(320, 330, 80), (-640, 420, 80), (640, 600, 80)]);
    (arena.ground, arena.surge) = (Stuff::Water, Some(Surge { first: 1_080, every: surge::EVERY }));
    arena
}

/// The same with room for two armies, and nothing in the water until somebody lets it run.
pub(crate) fn moorings() -> Arena {
    let mut arena = tether().in_place(Place::Moorings);
    (arena.half, arena.surge) = (fp_int(1_400), None);
    // The front rows stand a little ahead of these, with the open plain between them.
    arena.spawns = [(Vec3Fp::ints(0, 0, -250), 0), (Vec3Fp::ints(0, 0, -966), 0x8000)];
    arena
}
