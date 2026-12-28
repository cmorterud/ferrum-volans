//! A fortress on a cape, and the sea in front of it. Only a mission goes here: one side has all of the base
//! and the other comes over eleven kilometres of open water, so nothing has a twin.
//!
//! The base sits in a bay between two headlands, behind a wall with one gate for ships. Inside, a basin
//! lies between two yards, and behind it the ground goes up in steps to a lighthouse.

use crate::arena::{Arena, Place, Solid, Stuff, block};
use crate::fixtures::FixtureKind::{self, Brace, Dynamo, Hinge, Lamp, Needle, Rake, Scythe};
use crate::math::{Vec3Fp, fp_int};
use crate::props::{self, Prop, PropKind, Stack, boxed, stack};

/// How far the sea and the coast go to each side of the middle.
const HALF: i32 = 7_000;
/// The heights of the wall and of the ground behind it: the yards, the terrace and the lighthouse's hill.
const WALL: i32 = 110;
const YARD: i32 = 14;
const TERRACE: i32 = 44;
const HILL: i32 = 96;
/// The platform on the cliff behind it.
const LEDGE: i32 = 344;
/// Half of the gate's opening.
const GATE: i32 = 80;

/// The coast, from the headlands outward. Its cliffs are drawn over these, a little uneven.
pub(crate) const COAST: &[Solid] = &[
    block(-1620, -5480, 680, 1240, 0, 330),
    block(-2320, -5900, 720, 1500, 0, 390),
    block(-3080, -5700, 800, 1900, 0, 300),
    block(-4080, -6050, 1200, 1500, 0, 420),
    block(-5840, -5850, 2320, 2000, 0, 340),
    block(1620, -5480, 680, 1240, 0, 330),
    block(2360, -5800, 800, 1700, 0, 300),
    block(3260, -6050, 1000, 1500, 0, 440),
    block(4360, -5750, 1200, 2000, 0, 330),
    block(5980, -6000, 2040, 1700, 0, 400),
    // What stands higher on them.
    block(-1810, -5640, 280, 800, 0, 455),
    block(-2360, -6050, 460, 1000, 0, 560),
    block(-2960, -5500, 380, 700, 0, 420),
    block(-3300, -6200, 440, 800, 0, 610),
    block(-4200, -5900, 620, 800, 0, 690),
    block(-5300, -6050, 760, 900, 0, 520),
    block(-6300, -5800, 900, 900, 0, 470),
    block(1800, -5700, 300, 820, 0, 480),
    block(2260, -5550, 360, 900, 0, 400),
    block(2620, -6150, 420, 900, 0, 590),
    block(3300, -6000, 560, 860, 0, 660),
    block(4240, -5900, 560, 1000, 0, 480),
    block(4700, -5400, 420, 700, 0, 430),
    block(5700, -6050, 900, 1000, 0, 620),
    // Behind the lighthouse.
    block(0, -6945, 2600, 110, 0, 330),
    block(-880, -6920, 460, 160, 0, 470),
    block(-1240, -6900, 380, 200, 0, 560),
    block(760, -6920, 520, 160, 0, 430),
    block(1180, -6900, 420, 200, 0, 540),
];

/// What art/blender/cape.py makes a model for, by its size.
const FORT: &[Solid] = &[
    // The wall, in lengths, with a tower on both sides of the gate and an arch over it.
    block(-235, -5040, 190, 70, 0, WALL),
    block(-425, -5040, 190, 70, 0, WALL),
    block(-615, -5040, 190, 70, 0, WALL),
    block(-805, -5040, 190, 70, 0, WALL),
    block(-995, -5040, 190, 70, 0, WALL),
    block(-1185, -5040, 190, 70, 0, WALL),
    block(235, -5040, 190, 70, 0, WALL),
    block(425, -5040, 190, 70, 0, WALL),
    block(615, -5040, 190, 70, 0, WALL),
    block(805, -5040, 190, 70, 0, WALL),
    block(995, -5040, 190, 70, 0, WALL),
    block(1185, -5040, 190, 70, 0, WALL),
    block(-110, -5040, 60, 110, 0, 170),
    block(110, -5040, 60, 110, 0, 170),
    block(0, -5040, 160, 50, 104, 134),
    // Under each dynamo, and a mast beside it that reaches as far as that if it goes over.
    block(-890, -5560, 64, 64, YARD, YARD + 14),
    block(890, -5700, 64, 64, YARD, YARD + 14),
    block(0, -6240, 64, 64, TERRACE, TERRACE + 14),
    block(-822, -5524, 30, 30, YARD, YARD + 120),
    block(828, -5650, 30, 30, YARD, YARD + 120),
    block(0, -6160, 30, 30, TERRACE, TERRACE + 120),
    // Halls and silos in the yards.
    block(-640, -5290, 120, 60, YARD, YARD + 40),
    block(640, -5320, 120, 60, YARD, YARD + 40),
    block(-1110, -5790, 120, 60, YARD, YARD + 40),
    block(1110, -5420, 120, 60, YARD, YARD + 40),
    block(-1090, -5290, 60, 60, YARD, YARD + 60),
    block(690, -5880, 60, 60, YARD, YARD + 60),
    block(-690, -5880, 60, 60, YARD, YARD + 60),
    block(1090, -5890, 60, 60, YARD, YARD + 60),
    block(-560, -5560, 50, 50, YARD, YARD + 70),
    block(-560, -5626, 50, 50, YARD, YARD + 70),
    block(560, -5590, 50, 50, YARD, YARD + 70),
    block(560, -5524, 50, 50, YARD, YARD + 70),
    block(-1200, -5520, 30, 30, YARD, YARD + 120),
    block(1200, -5640, 30, 30, YARD, YARD + 120),
    // On the terrace: barracks, and towers with a gun on each.
    block(-520, -6110, 160, 50, TERRACE, TERRACE + 34),
    block(520, -6110, 160, 50, TERRACE, TERRACE + 34),
    block(-820, -6330, 160, 50, TERRACE, TERRACE + 34),
    block(820, -6330, 160, 50, TERRACE, TERRACE + 34),
    block(-300, -6070, 50, 50, TERRACE, TERRACE + 80),
    block(300, -6070, 50, 50, TERRACE, TERRACE + 80),
    block(-1120, -6150, 50, 50, TERRACE, TERRACE + 80),
    block(1120, -6150, 50, 50, TERRACE, TERRACE + 80),
    // The lighthouse. Its neck is thin, so that the lamp can be seen from the foot of the hill.
    block(0, -6680, 190, 190, HILL, HILL + 54),
    block(0, -6680, 110, 110, HILL + 54, 400),
    block(0, -6680, 60, 60, 400, 446),
    // What it hangs on from behind: a platform on the edge of the cliff, and a girder from there to its neck.
    block(0, -6935, 260, 90, LEDGE - 90, LEDGE),
    block(0, -6811, 14, 152, LEDGE + 6, LEDGE + 18),
    // In the basin: piers, and ships that never got out.
    block(-380, -5640, 200, 24, 0, 12),
    block(380, -5330, 200, 24, 0, 12),
    block(-380, -5300, 200, 24, 0, 12),
    block(380, -5700, 200, 24, 0, 12),
    block(-300, -5590, 150, 34, 0, 18),
    block(300, -5380, 150, 34, 0, 18),
];

/// The ground behind the wall, in steps. It is drawn as one piece.
const GROUND: &[Solid] = &[
    block(-890, -5532, 820, 916, 0, YARD),
    block(890, -5532, 820, 916, 0, YARD),
    block(0, -6240, 2600, 500, 0, TERRACE),
    block(0, -6690, 2600, 400, 0, HILL),
    // Half a storey at a time, from the basin and from each step to the next.
    block(0, -5960, 300, 60, 0, 22),
    block(-890, -5960, 200, 60, YARD, 30),
    block(890, -5960, 200, 60, YARD, 30),
    block(-520, -6460, 200, 60, TERRACE, 70),
    block(520, -6460, 200, 60, TERRACE, 70),
];

/// The roads along the cliffs on both sides, which lead away from here: out of the rock behind the lighthouse, over the gap
/// beside it on piers, and round behind the headland. Nobody but whoever flees uses them.
const ROADS: &[Solid] = &[
    block(-ROAD, -5_990, 24, 1_680, 337, 345),
    block(ROAD, -5_990, 24, 1_680, 337, 345),
    block(-1_670, -5_162, 626, 24, 337, 345),
    block(1_670, -5_162, 626, 24, 337, 345),
    pier(-ROAD, -6_680),
    pier(-ROAD, -6_480),
    pier(-ROAD, -6_280),
    pier(-ROAD, -6_080),
    pier(-ROAD, -5_880),
    pier(-ROAD, -5_680),
    pier(-ROAD, -5_480),
    pier(-ROAD, -5_280),
    pier(-1_540, -5_162),
    pier(-1_740, -5_162),
    pier(-1_940, -5_162),
    pier(1_540, -5_162),
    pier(1_740, -5_162),
    pier(1_940, -5_162),
    pier(ROAD, -6_680),
    pier(ROAD, -6_480),
    pier(ROAD, -6_280),
    pier(ROAD, -6_080),
    pier(ROAD, -5_880),
    pier(ROAD, -5_680),
    pier(ROAD, -5_480),
    pier(ROAD, -5_280),
];
const ROAD: i32 = 1_345;

const fn pier(x: i32, z: i32) -> Solid {
    block(x, z, 14, 20, 0, 337)
}

/// Out in the water: forts with a gun on each, rocks, and what is left of ships.
const SEA: &[Solid] = &[
    fort(-560, 3_300),
    fort(520, 2_500),
    fort(-240, 1_500),
    fort(1_050, 900),
    fort(-980, 100),
    fort(330, -500),
    fort(-430, -1_700),
    fort(860, -2_300),
    fort(210, -3_300),
    fort(-900, -3_600),
    rock(-330, 5_100, 90),
    rock(760, 4_500, 130),
    rock(300, 3_700, 60),
    rock(-1_150, 4_100, 130),
    rock(-820, 2_300, 60),
    rock(230, 1_200, 90),
    rock(1_500, 2_000, 130),
    rock(-1_500, 1_300, 90),
    rock(-300, 400, 130),
    rock(760, -200, 60),
    rock(-640, -900, 90),
    rock(260, -1_500, 60),
    rock(1_250, -1_400, 130),
    rock(-1_300, -2_100, 60),
    rock(-250, -2_700, 90),
    rock(620, -3_000, 130),
    rock(-560, -4_100, 60),
    rock(700, -4_200, 90),
    rock(2_300, 3_000, 130),
    rock(-2_200, -500, 130),
    rock(2_100, -3_200, 90),
    rock(-2_000, -3_900, 130),
    block(430, 5_300, 180, 40, 0, 34),
    block(-520, 4_400, 180, 40, 0, 34),
    block(620, 1_800, 180, 40, 0, 34),
    block(-230, -1_100, 180, 40, 0, 34),
    block(470, -3_900, 180, 40, 0, 34),
];

const FORT_TOP: i32 = 34;

const fn fort(x: i32, z: i32) -> Solid {
    block(x, z, 44, 44, 0, FORT_TOP)
}

/// There are three, by height. The low one is wide and the high one thin.
const fn rock(x: i32, z: i32, tall: i32) -> Solid {
    let wide = 150 - tall;
    block(x, z, wide + wide % 2, wide * 4 / 5 / 2 * 2, 0, tall)
}

const STACKS: &[Stack] = &[
    aboard(-760, -5420, YARD, false, (3, 1, 3)),
    aboard(-740, -5480, YARD, true, (2, 1, 2)),
    aboard(-1000, -5700, YARD, true, (3, 2, 2)),
    aboard(-820, -5760, YARD, false, (2, 2, 3)),
    aboard(760, -5480, YARD, false, (3, 1, 3)),
    aboard(1010, -5560, YARD, true, (3, 2, 2)),
    aboard(740, -5760, YARD, true, (2, 2, 2)),
    aboard(960, -5300, YARD, false, (2, 2, 3)),
    aboard(-200, -6180, TERRACE, true, (2, 1, 2)),
    aboard(210, -6300, TERRACE, false, (2, 1, 2)),
    aboard(-420, -5300, 12, true, (2, 2, 2)),
    aboard(420, -5700, 12, true, (2, 2, 2)),
];

const fn aboard(x: i32, z: i32, on: i32, across: bool, size: (i32, i32, i32)) -> Stack {
    Stack { on, ..stack(x, z, across, size) }
}

const LOOSE: &[Prop] = &[
    // The gate, in four leaves.
    boxed(PropKind::Gate, -60, -5040, 40, 10, 0, 104),
    boxed(PropKind::Gate, -20, -5040, 40, 10, 0, 104),
    boxed(PropKind::Gate, 20, -5040, 40, 10, 0, 104),
    boxed(PropKind::Gate, 60, -5040, 40, 10, 0, 104),
    // Fuel, round the generators and on the piers.
    tank(-850, -5488, YARD),
    tank(-850, -5502, YARD),
    tank(-950, -5610, YARD),
    tank(-936, -5610, YARD),
    tank(862, -5622, YARD),
    tank(862, -5636, YARD),
    tank(946, -5750, YARD),
    tank(960, -5750, YARD),
    tank(-54, -6196, TERRACE),
    tank(-54, -6210, TERRACE),
    tank(54, -6290, TERRACE),
    tank(-330, -5640, 12),
    tank(-316, -5640, 12),
    tank(330, -5330, 12),
    tank(316, -5330, 12),
    tank(-1150, -5400, YARD),
    tank(1150, -5530, YARD),
    // Low walls, to fight from behind.
    low_wall(-760, -5620, YARD),
    low_wall(-730, -5620, YARD),
    low_wall(760, -5620, YARD),
    low_wall(730, -5620, YARD),
    low_wall(-120, -6120, TERRACE),
    low_wall(-90, -6120, TERRACE),
    low_wall(120, -6120, TERRACE),
    low_wall(90, -6120, TERRACE),
    low_wall(-400, -6240, TERRACE),
    low_wall(400, -6240, TERRACE),
];

const fn tank(x: i32, z: i32, on: i32) -> Prop {
    boxed(PropKind::Tank, x, z, 10, 10, on, 14)
}

const fn low_wall(x: i32, z: i32, on: i32) -> Prop {
    boxed(PropKind::Barrier, x, z, 24, 4, on, 9)
}

/// Where the attack begins, looking at the coast.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(0, 0, 6_400);
/// Past this line it is ashore: just inside the gate.
pub(crate) const SHORE: i32 = -5_090;

/// What is on this side of it is a part of the base and not out at sea.
pub(crate) const ASHORE: i32 = -4_800;
/// The steps from the yards up to the terrace are here.
pub(crate) const STEPS_UP: i32 = -5_990;
/// Where the other side's full mech waits: up beside the hinge, over all of it.
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(80, LEDGE, -6_940);

/// Where the Stokers stand, each beside one of the two braces.
pub(crate) const POSTS: [Vec3Fp; 2] = [Vec3Fp::ints(-200, TERRACE, -6_375), Vec3Fp::ints(200, TERRACE, -6_375)];

/// The guns, the dynamos, what holds the lighthouse up, and its lamp.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp)> {
    let at_sea = [Needle, Scythe, Rake, Needle, Scythe, Rake, Needle, Scythe, Rake, Needle];
    let forts = SEA.iter().filter(|solid| solid.max.y == FORT_TOP && solid.max.x - solid.min.x == 44);
    let mut all: Vec<_> =
        at_sea.into_iter().zip(forts).map(|(kind, fort)| (kind, Vec3Fp { y: fort.max.y, ..fort.middle() })).collect();
    let mut put = |kind, x, y, z| all.push((kind, Vec3Fp::ints(x, y, z)));
    for side in [-1, 1] {
        for (index, kind) in [Rake, Needle, Scythe, Needle, Rake, Needle].into_iter().enumerate() {
            put(kind, side * (235 + 190 * index as i32), WALL, -5_034);
        }
        put(Needle, side * 110, 170, -5_030);
        put(Scythe, side * 1_480, 330, -4_900);
        put(Needle, side * 78, HILL + 54, -6_602);
        put(Needle, side * 300, TERRACE + 80, -6_070);
        put(Rake, side * 1_120, TERRACE + 80, -6_150);
    }
    // In the order of `beacon::quarter`.
    put(Dynamo, -890, YARD + 14, -5_560);
    put(Dynamo, 890, YARD + 14, -5_700);
    put(Dynamo, 0, TERRACE + 14, -6_240);
    put(Lamp, 0, 446, -6_680);
    for side in [-1, 1] {
        put(Brace, side * 170, TERRACE, -6_400);
    }
    put(Hinge, 0, LEDGE, -6_904);
    all
}

pub(crate) fn cape() -> Arena {
    let solids = COAST.iter().chain(FORT).chain(GROUND).chain(ROADS).chain(SEA).copied().collect();
    let mut props = props::one_side(STACKS, LOOSE);
    // Lit buoys along the way in, which make the speed plain to see.
    for index in 0..27 {
        let z = 5_900 - index * 400;
        props.extend([-1, 1].map(|side| boxed(PropKind::Mast, side * (GATE + 70), z, 4, 4, 0, 24)));
    }
    // Where each side's light mechs come down.
    let landings = [(Vec3Fp::ints(0, 0, -5_250), 0), (Vec3Fp::ints(0, TERRACE, -6_330), 0x8000)];
    let towers = [(-822, -5_524, YARD), (828, -5_650, YARD), (0, -6_160, TERRACE)];
    let gun_towers = [-1_120, -300, 300, 1_120].map(|x: i32| (x, if x.abs() == 300 { -6_070 } else { -6_150 }, TERRACE));
    let arena = Arena::new(fp_int(HALF), fp_int(900), solids, landings).in_place(Place::Cape);
    let mut arena = arena.with_these_landmarks(&[&towers[..], &gun_towers].concat(), &[]).with_props(props);
    arena.ground = Stuff::Water;
    arena
}
