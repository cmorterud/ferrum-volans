//! A city inside a turning colony. Land curves up on both sides and closes overhead.
//!
//! Something went through the hull right under the middle of it. The square is now a hole with the
//! hull's bare frame across it, and when the shutters under that give way, the air rushes out:
//! it drags in whatever flies nearby and bends the way of missiles.
//!
//! Two avenues 120 m wide cross at the hole. Around them the lots are 90 m wide, 45 m apart, with
//! roofs at every height up to 290 m. Lots are numbered from the avenues outward, and the middle of
//! lot `n` is `135 n - 30` from the avenue's middle. Both sides start on a square of 390 m by
//! 270 m, because the largest fights have 18 mechs on each.

use crate::arena::{Arena, Place, Solid, block};
use crate::breach::Breach;
use crate::math::{Vec2Fp, Vec3Fp, fp_int};
use crate::props::{self, Prop, PropKind, Stack, boxed, stack};

const CITY: &[Solid] = &[
    // One of the two spokes that hold the lamp in the drum's axis. It goes on far above.
    block(375, 105, 84, 84, 0, 520),
    // Along the cross avenue: low roofs, to look into the hole from.
    block(240, 105, 90, 90, 0, 16),
    block(240, 105, 60, 60, 16, 34),
    block(-240, 105, 90, 90, 0, 20),
    block(-375, 85, 90, 50, 0, 60),
    block(-375, 137, 90, 26, 0, 24),
    block(510, 105, 90, 90, 0, 30),
    block(510, 105, 52, 52, 30, 190),
    block(645, 105, 90, 90, 0, 44),
    block(-645, 105, 90, 90, 0, 30),
    block(-645, 105, 44, 70, 30, 130),
    block(-780, 105, 90, 90, 0, 70),
    block(915, 105, 90, 90, 0, 26),
    block(-915, 105, 60, 60, 0, 110),
    // Two towers at the corners of the square where the start is.
    block(105, 240, 90, 90, 0, 34),
    block(105, 240, 56, 56, 34, 210),
    block(-105, 240, 90, 90, 0, 26),
    block(-105, 240, 70, 40, 26, 96),
    block(240, 240, 90, 90, 0, 52),
    block(-240, 240, 70, 70, 0, 84),
    block(-240, 240, 46, 46, 84, 150),
    block(-240, 240, 24, 24, 150, 186),
    block(375, 260, 90, 50, 0, 100),
    block(375, 208, 90, 26, 0, 24),
    // The stadium: walls with stands on them round an open field, and a way in on each side.
    block(577, 213, 224, 30, 0, 40),
    block(505, 402, 82, 30, 0, 40),
    block(649, 402, 82, 30, 0, 40),
    block(479, 262, 30, 68, 0, 40),
    block(479, 353, 30, 68, 0, 40),
    block(675, 262, 30, 68, 0, 40),
    block(675, 353, 30, 68, 0, 40),
    // The railway on stilts between them, to run along, land on or go under.
    block(352, 172, 404, 24, 30, 38),
    block(-352, 172, 404, 24, 30, 38),
    block(240, 172, 10, 10, 0, 30),
    block(375, 172, 10, 10, 0, 30),
    block(510, 172, 10, 10, 0, 30),
    block(-240, 172, 10, 10, 0, 30),
    block(-375, 172, 10, 10, 0, 30),
    block(-510, 172, 10, 10, 0, 30),
    // The west side: a park, and roofs in steps.
    block(-375, 240, 40, 40, 0, 12),
    block(-510, 240, 90, 90, 0, 30),
    block(-510, 240, 52, 52, 30, 190),
    block(-645, 240, 90, 90, 0, 44),
    block(-780, 240, 90, 90, 0, 26),
    block(780, 240, 90, 90, 0, 34),
    block(780, 240, 56, 56, 34, 210),
    block(915, 240, 90, 90, 0, 70),
    // Beside the starting square.
    block(240, 375, 90, 90, 0, 20),
    block(-240, 375, 90, 90, 0, 34),
    block(-240, 375, 56, 56, 34, 210),
    block(375, 375, 70, 70, 0, 84),
    block(375, 375, 46, 46, 84, 150),
    block(375, 375, 24, 24, 150, 186),
    block(-375, 375, 90, 90, 0, 52),
    // One roof over two lots, with a tower at one end.
    block(-577, 375, 224, 90, 0, 36),
    block(-640, 375, 60, 60, 36, 146),
    block(780, 395, 90, 50, 0, 60),
    block(780, 343, 90, 26, 0, 24),
    block(-780, 375, 60, 60, 0, 110),
    block(915, 375, 90, 90, 0, 26),
    block(-915, 375, 90, 90, 0, 44),
    // Behind it.
    block(240, 510, 90, 50, 0, 100),
    block(-240, 510, 90, 90, 0, 20),
    block(375, 510, 90, 90, 0, 44),
    block(-375, 510, 90, 90, 0, 30),
    block(-375, 510, 44, 70, 30, 130),
    block(510, 510, 90, 90, 0, 30),
    block(510, 510, 52, 52, 30, 190),
    block(780, 510, 90, 90, 0, 52),
    block(-645, 510, 90, 90, 0, 70),
    block(-780, 510, 90, 90, 0, 30),
    block(-780, 510, 44, 70, 30, 130),
    // The great arch over the avenue: two legs, and a hall across them.
    block(105, 645, 70, 60, 0, 104),
    block(-105, 645, 70, 60, 0, 104),
    block(0, 645, 280, 60, 104, 140),
    // The tallest are far out, where they frame the way down the drum.
    block(375, 645, 90, 90, 0, 52),
    block(645, 645, 110, 110, 0, 60),
    block(645, 645, 76, 76, 60, 220),
    block(645, 645, 44, 44, 220, 290),
    block(-240, 645, 90, 90, 0, 26),
    block(-510, 645, 110, 110, 0, 60),
    block(-510, 645, 76, 76, 60, 220),
    block(-510, 645, 44, 44, 220, 290),
    block(915, 645, 60, 60, 0, 110),
    block(-780, 645, 90, 90, 0, 44),
    block(240, 780, 90, 90, 0, 34),
    block(240, 780, 56, 56, 34, 210),
    block(-240, 780, 90, 90, 0, 70),
    block(510, 780, 90, 90, 0, 26),
    block(-375, 780, 60, 60, 0, 110),
    block(780, 780, 90, 90, 0, 30),
    block(780, 780, 52, 52, 30, 190),
    block(-645, 780, 90, 90, 0, 20),
    block(-915, 780, 90, 90, 0, 34),
    block(-915, 780, 56, 56, 34, 210),
    block(375, 915, 90, 50, 0, 100),
    block(-510, 915, 90, 90, 0, 52),
    block(645, 915, 90, 90, 0, 44),
    block(-780, 915, 90, 90, 0, 26),
];

const STACKS: &[Stack] = &[
    // What they were carrying into the shelters when it happened.
    stack(-100, 330, true, (2, 1, 2)),
    stack(120, 350, false, (3, 1, 1)),
    stack(150, 440, true, (2, 1, 2)),
    stack(-160, 470, false, (2, 1, 2)),
    stack(100, 180, true, (1, 2, 1)),
    // In the streets.
    stack(172, 240, false, (2, 1, 2)),
    stack(-172, 270, false, (2, 1, 1)),
    stack(307, 330, false, (2, 1, 2)),
    stack(-307, 230, true, (1, 1, 2)),
    stack(442, 90, false, (2, 1, 2)),
    stack(712, 170, true, (2, 1, 3)),
    stack(-577, 172, true, (2, 1, 2)),
    stack(-442, 440, true, (2, 1, 2)),
    // The parks are full of them.
    stack(-490, 95, true, (3, 1, 2)),
    stack(-530, 120, true, (2, 2, 1)),
    stack(790, 90, false, (3, 1, 2)),
    stack(645, 510, false, (3, 1, 3)),
    stack(620, 530, true, (2, 1, 2)),
    stack(-510, 510, true, (3, 1, 2)),
    // On roofs.
    Stack { x: -240, z: 105, on: 20, across: true, size: (2, 1, 2) },
    Stack { x: 240, z: 375, on: 20, across: false, size: (2, 1, 1) },
    Stack { x: -520, z: 380, on: 36, across: true, size: (2, 1, 2) },
];

const LOOSE: &[Prop] = &[
    // Fuel for the machines that were to patch the hole, and by the railway.
    boxed(PropKind::Tank, 150, 60, 10, 10, 0, 14),
    boxed(PropKind::Tank, 164, 68, 10, 10, 0, 14),
    boxed(PropKind::Tank, -140, 130, 10, 10, 0, 14),
    boxed(PropKind::Tank, 306, 172, 10, 10, 0, 14),
    boxed(PropKind::Tank, 292, 168, 10, 10, 0, 14),
    boxed(PropKind::Tank, -442, 172, 10, 10, 0, 14),
    boxed(PropKind::Tank, 577, 440, 10, 10, 0, 14),
    boxed(PropKind::Tank, 592, 448, 10, 10, 0, 14),
    boxed(PropKind::Tank, -712, 300, 10, 10, 0, 14),
    boxed(PropKind::Tank, -712, 316, 10, 10, 0, 14),
    boxed(PropKind::Tank, 172, 560, 10, 10, 0, 14),
    boxed(PropKind::Tank, -172, 590, 10, 10, 0, 14),
    // Lamps down both avenues.
    boxed(PropKind::Mast, -44, 180, 4, 4, 0, 40),
    boxed(PropKind::Mast, 44, 180, 4, 4, 0, 40),
    boxed(PropKind::Mast, -44, 250, 4, 4, 0, 40),
    boxed(PropKind::Mast, 44, 250, 4, 4, 0, 40),
    boxed(PropKind::Mast, -44, 320, 4, 4, 0, 40),
    boxed(PropKind::Mast, 44, 320, 4, 4, 0, 40),
    boxed(PropKind::Mast, -44, 560, 4, 4, 0, 40),
    boxed(PropKind::Mast, 44, 560, 4, 4, 0, 40),
    boxed(PropKind::Mast, -44, 720, 4, 4, 0, 40),
    boxed(PropKind::Mast, 44, 720, 4, 4, 0, 40),
    boxed(PropKind::Mast, 240, 44, 4, 4, 0, 40),
    boxed(PropKind::Mast, 310, 44, 4, 4, 0, 40),
    boxed(PropKind::Mast, 450, 44, 4, 4, 0, 40),
    boxed(PropKind::Mast, 590, 44, 4, 4, 0, 40),
    boxed(PropKind::Mast, -240, 44, 4, 4, 0, 40),
    boxed(PropKind::Mast, -310, 44, 4, 4, 0, 40),
    boxed(PropKind::Mast, -450, 44, 4, 4, 0, 40),
    boxed(PropKind::Mast, -590, 44, 4, 4, 0, 40),
    // Barriers round the hole, and across the streets that lead to it.
    boxed(PropKind::Barrier, -50, 122, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -20, 128, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 20, 128, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 50, 122, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 130, 20, 4, 24, 0, 9),
    boxed(PropKind::Barrier, -130, 20, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 90, 480, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -90, 400, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 172, 140, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -172, 140, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 577, 140, 4, 24, 0, 9),
    boxed(PropKind::Barrier, -712, 40, 4, 24, 0, 9),
];

pub(crate) fn drum() -> Arena {
    let solids = CITY.iter().copied().chain(CITY.iter().map(Solid::across_the_middle)).collect();
    let spawns = [(Vec3Fp::ints(0, 0, 440), 0), (Vec3Fp::ints(0, 0, -440), 0x8000)];
    let breach = Breach { at: Vec2Fp::ZERO, radius: fp_int(84), reach: fp_int(360), height: fp_int(320), first: 600 };
    Arena::new(fp_int(1000), fp_int(450), solids, spawns)
        .in_place(Place::Drum)
        .breached(breach)
        .with_props(props::both_sides(STACKS, LOOSE))
        .with_landmarks(
            &[(105, 240, 34), (510, 105, 30), (-240, 375, 34), (-510, 240, 30), (780, 240, 34), (-645, 105, 30), (-375, 510, 30)],
            &[(0, 645, 104), (352, 172, 30), (-352, 172, 30)],
        )
}
