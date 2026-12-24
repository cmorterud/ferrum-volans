//! A moon of ice under a ringed giant, where a warship came down and broke its back.
//!
//! The hull lies across the middle, 1,400 m from end to end, and the two sides start on either
//! side of it with the break between them. There are three ways past it: through the break, through
//! the holes in its sides, or over the top. It is hollow, so an afterburner can go through it from
//! end to end. Steam vents throw a mech onto its back and cut the line of sight across the break.

use crate::arena::{Arena, Place, Solid, block};
use crate::math::{Vec2Fp, Vec3Fp, fp_int};
use crate::props::{self, Prop, PropKind, Stack, boxed, stack};
use crate::vents::Vent;

/// The warship. Its middle is along z = 0. The wall nearer the start is at z = 58.
const SHIP: &[Solid] = &[
    // The side, with a hole where each gap in x is.
    block(235, 58, 130, 14, 0, 78),
    block(440, 58, 160, 14, 0, 78),
    block(640, 58, 120, 14, 0, 78),
    block(-220, 58, 140, 14, 0, 78),
    block(-455, 58, 210, 14, 0, 78),
    block(-670, 58, 60, 14, 0, 78),
    // The deck overhead, from which the light comes in through one long hole.
    block(235, 0, 130, 130, 78, 90),
    block(550, 0, 300, 130, 78, 90),
    // The back above it, in steps, up to a tower that stands over everything.
    block(240, 0, 100, 84, 90, 110),
    block(560, 0, 260, 84, 90, 110),
    block(500, 0, 110, 64, 110, 158),
    block(510, 0, 70, 44, 158, 232),
    block(516, 0, 36, 28, 232, 330),
    // A gun turret.
    block(622, 0, 56, 44, 110, 128),
    // Armor belts along the side: a ledge half way up.
    block(235, 72, 130, 14, 0, 40),
    block(-455, 72, 210, 14, 0, 40),
    // What fell off: plates that stand in the ice, and another turret on its back.
    block(-42, 290, 52, 8, 0, 22),
    block(130, 156, 70, 8, 0, 30),
    block(-140, 210, 8, 60, 0, 34),
    block(310, 440, 10, 90, 0, 40),
    block(-320, 480, 90, 10, 0, 44),
    block(-160, 430, 44, 44, 0, 20),
    block(700, 130, 90, 10, 0, 52),
];

/// The ice, which froze into blocks after it last broke up.
const ICE: &[Solid] = &[
    // Between the start and the wreck.
    block(-250, 250, 100, 70, 0, 64),
    block(220, 260, 110, 80, 0, 88),
    block(350, 190, 70, 50, 0, 34),
    block(-400, 190, 80, 60, 0, 48),
    block(-80, 360, 40, 28, 0, 15),
    block(110, 370, 44, 28, 0, 20),
    block(60, 220, 36, 24, 0, 12),
    block(-66, 180, 24, 40, 0, 14),
    // Terraces up to a place that looks over the wreck.
    block(440, 340, 130, 100, 0, 58),
    block(455, 350, 80, 60, 58, 112),
    block(-450, 380, 140, 120, 0, 92),
    block(-476, 396, 70, 70, 92, 146),
    // An arch to go under.
    block(150, 620, 34, 44, 0, 70),
    block(290, 620, 34, 44, 0, 70),
    block(220, 620, 174, 44, 70, 94),
    // Further out, with room to launch between.
    block(580, 230, 80, 60, 0, 58),
    block(660, 430, 90, 130, 0, 140),
    block(-650, 260, 100, 80, 0, 108),
    block(-630, 500, 80, 120, 0, 62),
    block(240, 500, 70, 50, 0, 42),
    block(-230, 560, 80, 60, 0, 70),
    block(0, 640, 170, 40, 0, 36),
    block(520, 660, 130, 120, 0, 186),
    block(820, 300, 120, 150, 0, 216),
    block(830, 640, 100, 100, 0, 100),
    block(700, 840, 180, 90, 0, 150),
    block(400, 840, 80, 80, 0, 70),
    block(-390, 780, 160, 100, 0, 170),
    block(-720, 760, 140, 140, 0, 240),
    block(-870, 440, 90, 180, 0, 130),
    block(-870, 160, 80, 70, 0, 80),
    block(890, 120, 60, 60, 0, 60),
    block(90, 840, 110, 70, 0, 110),
    block(-140, 820, 60, 60, 0, 54),
    // Shoulders and tops for the large ones: steps up, and not one block alone.
    block(-215, 292, 60, 40, 0, 30),
    block(170, 262, 50, 60, 0, 52),
    block(610, 460, 50, 70, 0, 78),
    block(-600, 285, 50, 60, 0, 60),
    block(475, 620, 60, 60, 0, 104),
    block(535, 675, 80, 80, 186, 222),
    block(760, 340, 60, 90, 0, 120),
    block(836, 290, 76, 90, 216, 258),
    block(-320, 740, 70, 60, 0, 88),
    block(-650, 710, 80, 80, 0, 130),
    block(-735, 775, 90, 90, 240, 292),
    block(-830, 500, 50, 80, 0, 66),
    block(630, 800, 80, 50, 0, 84),
];

const STACKS: &[Stack] = &[
    // The ship's stores, where they slid to: inside it, and out through the holes.
    stack(210, 28, true, (3, 1, 2)),
    stack(270, -30, false, (3, 1, 3)),
    stack(440, 26, true, (3, 2, 2)),
    stack(520, -26, true, (2, 1, 3)),
    stack(640, 24, false, (2, 2, 2)),
    stack(350, 110, false, (3, 1, 1)),
    stack(-320, 100, true, (2, 1, 2)),
    stack(-310, 130, false, (2, 1, 1)),
    stack(-540, 130, true, (3, 1, 2)),
    stack(-30, 120, false, (2, 1, 1)),
    stack(56, 130, true, (2, 1, 2)),
    // And on its back, where it was loading.
    Stack { x: 220, z: 0, on: 110, across: true, size: (3, 1, 2) },
];

const LOOSE: &[Prop] = &[
    // Fuel, some of it still inside the hull.
    boxed(PropKind::Tank, 200, -34, 10, 10, 0, 14),
    boxed(PropKind::Tank, 216, -38, 10, 10, 0, 14),
    boxed(PropKind::Tank, 580, 36, 10, 10, 0, 14),
    boxed(PropKind::Tank, 596, 32, 10, 10, 0, 14),
    boxed(PropKind::Tank, 612, 38, 10, 10, 0, 14),
    boxed(PropKind::Tank, 340, 90, 10, 10, 0, 14),
    boxed(PropKind::Tank, -590, 100, 10, 10, 0, 14),
    boxed(PropKind::Tank, -575, 112, 10, 10, 0, 14),
    boxed(PropKind::Tank, 180, 190, 10, 10, 0, 14),
    boxed(PropKind::Tank, -190, 330, 10, 10, 0, 14),
    boxed(PropKind::Tank, -204, 340, 10, 10, 0, 14),
    boxed(PropKind::Tank, 540, 420, 10, 10, 0, 14),
    // Needles of ice.
    boxed(PropKind::Mast, -40, 230, 4, 4, 0, 34),
    boxed(PropKind::Mast, 14, 180, 4, 4, 0, 42),
    boxed(PropKind::Mast, 150, 320, 4, 4, 0, 38),
    boxed(PropKind::Mast, -150, 300, 4, 4, 0, 46),
    boxed(PropKind::Mast, 60, 510, 4, 4, 0, 44),
    boxed(PropKind::Mast, -60, 540, 4, 4, 0, 36),
    boxed(PropKind::Mast, 370, 540, 4, 4, 0, 48),
    boxed(PropKind::Mast, 560, 520, 4, 4, 0, 40),
    boxed(PropKind::Mast, -540, 250, 4, 4, 0, 46),
    boxed(PropKind::Mast, -520, 620, 4, 4, 0, 44),
    boxed(PropKind::Mast, 740, 560, 4, 4, 0, 46),
    boxed(PropKind::Mast, -780, 600, 4, 4, 0, 40),
    // Sheets of ice that stand on edge.
    boxed(PropKind::Barrier, -110, 250, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 30, 320, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 170, 440, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -240, 420, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 270, 130, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -470, 110, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -340, 330, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 520, 150, 24, 4, 0, 9),
    // Bare ribs of the ship in the break, and across the holes in the back and the side.
    boxed(PropKind::Spar, 100, 58, 6, 14, 0, 78),
    boxed(PropKind::Spar, 125, 58, 6, 14, 0, 78),
    boxed(PropKind::Spar, 150, 58, 6, 14, 0, 78),
    boxed(PropKind::Spar, -100, 58, 6, 14, 0, 78),
    boxed(PropKind::Spar, -125, 58, 6, 14, 0, 78),
    boxed(PropKind::Spar, -600, 58, 6, 14, 0, 78),
    boxed(PropKind::Spar, 100, 0, 6, 130, 78, 12),
    boxed(PropKind::Spar, 125, 0, 6, 130, 78, 12),
    boxed(PropKind::Spar, 150, 0, 6, 130, 78, 12),
    boxed(PropKind::Spar, 315, 0, 6, 130, 78, 12),
    boxed(PropKind::Spar, 338, 0, 6, 130, 78, 12),
    // The barrels of its turret.
    boxed(PropKind::Spar, 680, -10, 60, 6, 116, 6),
    boxed(PropKind::Spar, 680, 10, 60, 6, 116, 6),
];

const fn vent(x: i32, z: i32, radius: i32, height: i32, first: u32) -> Vent {
    Vent { at: Vec2Fp::new(fp_int(x), fp_int(z)), radius: fp_int(radius), height: fp_int(height), first }
}

/// In the middle of the break, between the two starts. It has no twin.
const GREAT_VENT: Vent = vent(0, 0, 30, 330, 560);

const VENTS: &[Vent] = &[
    // Beside the wreck, to be thrown onto its back.
    vent(-190, 118, 20, 200, 240),
    // Inside it, under the hole in its back.
    vent(370, 0, 22, 220, 480),
    vent(330, 310, 20, 220, 700),
    vent(-560, 380, 20, 240, 120),
    vent(440, 560, 20, 260, 360),
    vent(740, 260, 20, 240, 600),
];

pub(crate) fn shipfall() -> Arena {
    let both = |near: &[Solid]| near.iter().copied().chain(near.iter().map(Solid::across_the_middle)).collect::<Vec<_>>();
    let far = VENTS.iter().map(|vent| Vent { at: -vent.at, ..*vent });
    let vents = [GREAT_VENT].into_iter().chain(VENTS.iter().copied()).chain(far).collect();
    let spawns = [(Vec3Fp::ints(0, 0, 440), 0), (Vec3Fp::ints(0, 0, -440), 0x8000)];
    Arena::new(fp_int(1000), fp_int(450), both(SHIP), spawns)
        .on_ice(Place::Shipfall, both(ICE), vents)
        .with_props(props::both_sides(STACKS, LOOSE))
}
