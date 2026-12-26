//! A foundry that hangs so near a star that it needs no other fire.
//!
//! A ladle that holds a lake of metal hangs over the middle, between two towers. Below it is a
//! pool, and out of that two channels run through the works and past both starts, in bends. Metal
//! burns whoever stands in it, and a jump or a quick boost gets a mech across. When the ladle
//! pours, a wave of fire runs down every channel to its end, and lights up whoever is low over one.

use crate::arena::{Arena, Place, Solid, block};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int};
use crate::melts::Melt;
use crate::props::{self, Prop, PropKind, Stack, boxed, stack};

/// What stands in the middle and is its own twin.
const MIDDLE: &[Solid] = &[
    // The beam that the ladle hangs from.
    block(0, 0, 356, 44, 300, 330),
    // The ladle: eight-sided, from above.
    block(0, 0, 120, 84, 110, 230),
    block(0, 0, 84, 120, 110, 230),
];

/// Buildings of the same size as one of the colony's have the colony's model, black from smoke.
const WORKS: &[Solid] = &[
    // A tower that holds up one end of the beam, with a gallery round it, and an arm of the ladle.
    block(150, 0, 56, 64, 0, 300),
    block(150, 0, 84, 92, 148, 156),
    block(56, 0, 10, 24, 230, 300),
    // A runner that crosses the near channel on two legs. Under it, over it or along it.
    block(60, 180, 240, 36, 42, 52),
    block(-40, 180, 20, 28, 0, 42),
    block(160, 180, 20, 28, 0, 42),
    // And one across the long channel on the right.
    block(500, 260, 36, 200, 42, 52),
    block(500, 180, 28, 20, 0, 42),
    block(500, 340, 28, 20, 0, 42),
    // The great furnace, each step of it a ledge, and its stoves.
    block(-270, 160, 90, 90, 0, 116),
    block(-270, 160, 64, 64, 116, 190),
    block(-270, 160, 36, 36, 190, 236),
    block(-190, 226, 34, 34, 0, 104),
    block(-234, 246, 34, 34, 0, 104),
    block(-280, 256, 34, 34, 0, 104),
    // A second one, on the right behind the channel.
    block(400, 430, 90, 90, 0, 116),
    block(400, 430, 64, 64, 116, 190),
    block(400, 430, 36, 36, 190, 236),
    block(324, 390, 34, 34, 0, 104),
    // The rolling mill: a hall open at both ends, wide enough to launch through.
    block(-474, 330, 16, 220, 0, 50),
    block(-386, 330, 16, 220, 0, 50),
    block(-430, 330, 104, 220, 50, 62),
    // Casting halls beside the pool.
    block(310, 110, 120, 80, 0, 62),
    block(310, 110, 40, 40, 62, 136),
    block(430, 150, 56, 56, 0, 60),
    // Roofs to climb by, on the left of the start.
    block(-170, 350, 60, 60, 0, 16),
    block(-240, 400, 60, 60, 0, 34),
    block(-300, 460, 60, 60, 0, 56),
    // Blocks of cast metal, still hot: cover in the open.
    block(-60, 260, 48, 12, 0, 13),
    block(-16, 344, 12, 44, 0, 13),
    block(110, 340, 48, 12, 0, 13),
    block(-116, 196, 24, 24, 0, 20),
    block(130, 440, 24, 24, 0, 20),
    block(-96, 480, 24, 24, 0, 20),
    block(250, 330, 12, 44, 0, 13),
    block(210, 70, 24, 24, 0, 20),
    // Fins that throw the heat away, with a lane between them.
    block(590, 70, 14, 190, 0, 44),
    block(650, 70, 14, 190, 0, 44),
    block(710, 70, 14, 190, 0, 44),
    // Chimneys.
    block(284, 362, 26, 26, 0, 190),
    block(-540, 200, 26, 26, 0, 210),
    block(-560, 480, 26, 26, 0, 170),
    block(640, 420, 26, 26, 0, 230),
    // Further out, with room to launch between.
    block(770, 470, 120, 120, 0, 210),
    block(900, 420, 70, 160, 0, 84),
    block(560, 520, 90, 90, 0, 128),
    block(-730, 420, 140, 100, 0, 150),
    block(-710, 426, 70, 70, 150, 270),
    block(-860, 180, 90, 90, 0, 170),
    block(-650, 160, 56, 56, 0, 60),
    block(-600, 780, 200, 60, 0, 64),
    block(-560, 840, 56, 56, 0, 150),
    block(-300, 800, 90, 90, 0, 116),
    block(-300, 800, 64, 64, 116, 190),
    block(-300, 800, 36, 36, 190, 236),
    block(-840, 820, 80, 80, 0, 240),
    block(340, 760, 120, 80, 0, 62),
    block(520, 820, 90, 90, 0, 170),
    block(760, 780, 140, 100, 0, 150),
    block(740, 780, 70, 70, 150, 270),
    block(20, 780, 130, 40, 0, 26),
    block(-110, 820, 56, 56, 0, 95),
    block(310, 600, 60, 60, 0, 34),
    block(-420, 500, 48, 130, 0, 44),
];

const STACKS: &[Stack] = &[
    // Moulds and billets by the way out from the start.
    stack(-50, 380, false, (2, 1, 2)),
    stack(70, 380, true, (2, 1, 1)),
    stack(-110, 290, true, (2, 1, 2)),
    stack(20, 330, true, (2, 1, 1)),
    // Between the halls.
    stack(250, 190, true, (3, 1, 2)),
    stack(360, 196, false, (2, 1, 3)),
    stack(410, 90, true, (2, 1, 2)),
    stack(-200, 90, true, (3, 1, 2)),
    stack(-340, 240, false, (2, 2, 2)),
    stack(-330, 330, true, (2, 1, 3)),
    // In the rolling mill, to go straight through.
    stack(-430, 330, false, (2, 1, 2)),
    // On a roof, and further out.
    Stack { x: -240, z: 400, on: 34, across: true, size: (2, 1, 2) },
    Stack { x: 430, z: 150, on: 60, across: true, size: (2, 1, 1) },
    stack(640, 330, true, (3, 1, 3)),
    stack(560, 440, false, (3, 1, 2)),
    stack(-620, 300, false, (3, 1, 3)),
    stack(-560, 360, true, (2, 1, 2)),
    stack(440, 700, true, (3, 1, 3)),
    stack(-440, 700, false, (3, 1, 2)),
    stack(100, 710, true, (2, 1, 2)),
];

const LOOSE: &[Prop] = &[
    // Gas for the burners, in threes: one shot clears the lot.
    boxed(PropKind::Tank, -150, 130, 10, 10, 0, 14),
    boxed(PropKind::Tank, -150, 146, 10, 10, 0, 14),
    boxed(PropKind::Tank, -164, 138, 10, 10, 0, 14),
    boxed(PropKind::Tank, 200, 200, 10, 10, 0, 14),
    boxed(PropKind::Tank, 214, 206, 10, 10, 0, 14),
    boxed(PropKind::Tank, 460, 60, 10, 10, 0, 14),
    boxed(PropKind::Tank, 474, 66, 10, 10, 0, 14),
    boxed(PropKind::Tank, 466, 80, 10, 10, 0, 14),
    boxed(PropKind::Tank, 300, 480, 10, 10, 0, 14),
    boxed(PropKind::Tank, 314, 488, 10, 10, 0, 14),
    boxed(PropKind::Tank, -340, 390, 10, 10, 0, 14),
    boxed(PropKind::Tank, -354, 382, 10, 10, 0, 14),
    boxed(PropKind::Tank, 620, 180, 10, 10, 0, 14),
    boxed(PropKind::Tank, -520, 420, 10, 10, 0, 14),
    boxed(PropKind::Tank, -506, 428, 10, 10, 0, 14),
    boxed(PropKind::Tank, 680, 640, 10, 10, 0, 14),
    // Lamps on masts, along the channels.
    boxed(PropKind::Mast, 14, 230, 4, 4, 0, 40),
    boxed(PropKind::Mast, 14, 130, 4, 4, 0, 40),
    boxed(PropKind::Mast, 106, 130, 4, 4, 0, 40),
    boxed(PropKind::Mast, 300, 306, 4, 4, 0, 44),
    boxed(PropKind::Mast, 400, 214, 4, 4, 0, 44),
    boxed(PropKind::Mast, 600, 306, 4, 4, 0, 44),
    boxed(PropKind::Mast, 700, 214, 4, 4, 0, 44),
    boxed(PropKind::Mast, 144, 500, 4, 4, 0, 40),
    boxed(PropKind::Mast, 236, 420, 4, 4, 0, 40),
    boxed(PropKind::Mast, 236, 560, 4, 4, 0, 40),
    boxed(PropKind::Mast, 0, 584, 4, 4, 0, 44),
    boxed(PropKind::Mast, -200, 676, 4, 4, 0, 44),
    boxed(PropKind::Mast, -400, 584, 4, 4, 0, 44),
    boxed(PropKind::Mast, -640, 584, 4, 4, 0, 44),
    // Low walls that keep the splashes off.
    boxed(PropKind::Barrier, -90, 330, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 60, 320, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 130, 306, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 240, 212, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -120, 420, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 130, 390, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 560, 214, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -350, 150, 4, 24, 0, 9),
    boxed(PropKind::Barrier, -130, 60, 4, 24, 0, 9),
    boxed(PropKind::Barrier, -250, 570, 24, 4, 0, 9),
];

/// A stretch of channel by its corners, where the metal comes into it, and how far that is from
/// the ladle.
const fn channel(min: (i32, i32), max: (i32, i32), source: (i32, i32), begins: i32) -> Melt {
    const fn at((x, z): (i32, i32)) -> Vec2Fp {
        Vec2Fp::new(fp_int(x), fp_int(z))
    }
    Melt { min: at(min), max: at(max), level: Fp::ZERO, source: at(source), begins: fp_int(begins) }
}

/// Under the ladle, and what it holds.
const POOL: Melt = channel((-110, -110), (110, 110), (0, 0), 0);
const LADLE: Melt = Melt { level: fp_int(230), ..channel((-60, -60), (60, 60), (0, 0), 0) };

/// From the pool past one start. Each has a twin.
const CHANNELS: &[Melt] = &[
    channel((30, 110), (90, 290), (60, 110), 110),
    channel((90, 230), (1000, 290), (90, 260), 260),
    channel((160, 290), (220, 1000), (190, 290), 390),
    channel((-1000, 600), (160, 660), (160, 630), 730),
];

pub(crate) fn forge() -> Arena {
    let twins = WORKS.iter().map(Solid::across_the_middle);
    let solids = MIDDLE.iter().copied().chain(WORKS.iter().copied()).chain(twins).collect();
    let far = CHANNELS.iter().map(Melt::across_the_middle);
    let melts = [POOL, LADLE].into_iter().chain(CHANNELS.iter().copied()).chain(far).collect();
    let spawns = [(Vec3Fp::ints(0, 0, 440), 0), (Vec3Fp::ints(0, 0, -440), 0x8000)];
    Arena::new(fp_int(1000), fp_int(450), solids, spawns)
        .in_place(Place::Forge)
        .with_melts(melts)
        .with_props(props::both_sides(STACKS, LOOSE))
        // The chimneys, and the runners over the channels.
        .with_landmarks(&[(284, 362, 0), (-540, 200, 0), (-560, 480, 0), (640, 420, 0)], &[(60, 180, 42), (500, 260, 42)])
}
