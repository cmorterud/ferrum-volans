//! The Gravamen, a fortress fourteen kilometres long that is being driven down on a planet. Only a mission goes
//! here. There is no ground: everybody flies, and what that is like is in `space.rs`.
//!
//! Two hulls lie side by side with an open nave between them, and the two main engines at their stern are what
//! drives it down. At their bow a yoke reaches out to both sides, with four more engines that only steer. In front of
//! the yoke is its head: nearly eight kilometres of armor round a reactor, which falls on alone when all the rest has
//! broken away. The only way to that reactor is a shaft in the middle of the head's face. The ship stands still here
//! and the planet comes nearer, toward -z and below.
//!
//! It is made of sections, and those break away one after another as the mission goes on: the stern with its engines,
//! then the hulls round whoever flies through the nave, and at last the yoke.

use crate::arena::{Arena, Place, Solid, block};
use crate::fixtures::FixtureKind::{self, Drive, Heart, Needle, Rake, Scythe};
use crate::math::{Fp, Vec3Fp, fp_int};
use crate::props::{Prop, PropKind, boxed};
use crate::space::Space;

/// How far play goes to each side of the middle, and up.
const HALF: i32 = 14_000;
const CEILING: i32 = 4_400;
/// The height of the ship's axis.
pub(crate) const LEVEL: i32 = 2_200;

// Each kind of section's blocks, seen from its own middle. art/blender/gravamen.py reads them from here, and
// dresses them as one model with the name in the comment. The outside of a hull is toward +x.

/// rampart
const RAMPART: &[Solid] = &[
    block(0, 0, 520, 1_000, -420, 300),
    block(-30, 0, 420, 1_000, 300, 420),
    block(-20, -200, 190, 300, 420, 560),
    block(-90, 300, 130, 200, 420, 500),
];

/// gallery
const GALLERY: &[Solid] = &[
    block(-90, 0, 340, 1_000, -420, 300),
    // A trench along its side.
    block(170, 0, 180, 1_000, -420, -120),
    block(170, 0, 180, 1_000, 90, 300),
    block(-30, 0, 420, 1_000, 300, 420),
    block(20, 90, 150, 420, 420, 530),
];

/// stern
const STERN: &[Solid] = &[
    block(0, -50, 520, 900, -420, 300),
    block(-30, -50, 420, 900, 300, 420),
    block(-30, 100, 220, 240, 420, 620),
    // Ledges for its guns, that look back.
    block(30, 450, 420, 100, -420, -200),
    block(-20, 450, 300, 100, 40, 150),
];

/// prow
const PROW: &[Solid] = &[
    block(0, 50, 520, 900, -420, 300),
    block(-30, 100, 420, 800, 300, 420),
    block(-30, 150, 210, 280, 420, 580),
    block(40, -450, 380, 100, -300, 170),
];

/// nave
const NAVE: &[Solid] = &[
    block(0, 0, 240, 1_000, -280, -250),
    block(0, 0, 120, 1_000, -400, -280),
    // The ribs over it.
    block(0, -400, 240, 40, 230, 285),
    block(0, -200, 240, 40, 230, 285),
    block(0, 0, 240, 40, 230, 285),
    block(0, 200, 240, 40, 230, 285),
    block(0, 400, 240, 40, 230, 285),
];

// Each lock leaves an opening of 130 by 140 m.

/// lock_a
const LOCK_A: &[Solid] = &[
    block(-115, 0, 10, 30, -250, 230),
    block(70, 0, 100, 30, -250, 230),
    block(-45, 0, 130, 30, -250, -200),
    block(-45, 0, 130, 30, -60, 230),
];

/// lock_b
const LOCK_B: &[Solid] = &[
    block(-70, 0, 100, 30, -250, 230),
    block(115, 0, 10, 30, -250, 230),
    block(45, 0, 130, 30, -250, -20),
    block(45, 0, 130, 30, 120, 230),
];

/// lock_c
const LOCK_C: &[Solid] = &[
    block(-93, 0, 54, 30, -250, 230),
    block(93, 0, 54, 30, -250, 230),
    block(0, 0, 132, 30, -250, -200),
    block(0, 0, 132, 30, -60, 230),
];

/// neck
const NECK: &[Solid] = &[block(0, 0, 220, 600, -130, 130), block(0, 40, 120, 360, 130, 210)];

/// wing_in
const WING_IN: &[Solid] = &[block(0, 0, 840, 400, -110, 90), block(-90, 0, 520, 240, -190, -110)];

/// wing_out
const WING_OUT: &[Solid] = &[block(0, 0, 770, 360, -90, 90), block(397, 0, 24, 500, -260, 350)];

/// arch
const ARCH: &[Solid] = &[
    block(-370, 0, 150, 280, 90, 540),
    block(370, 0, 150, 280, 90, 540),
    block(0, 0, 920, 340, 540, 710),
    block(0, 20, 190, 220, 710, 840),
];

/// engine
const ENGINE: &[Solid] = &[
    // The nozzle, and what is in front of the drive's bottle.
    block(0, 230, 312, 240, 98, 418),
    block(0, -252, 264, 280, 110, 390),
    // What holds the two together, over it.
    block(0, 0, 80, 220, 378, 418),
];

/// collar
const COLLAR: &[Solid] = &[block(0, 0, 280, 400, -170, 90), block(0, 0, 120, 400, 90, 190)];

// The head is made of halves. The one on the left is the one on the right rolled over, so each is seen from
// the ship's axis.

/// hilt
const HILT: &[Solid] = &[
    block(275, 0, 550, 800, -450, 450),
    block(610, 60, 120, 560, -300, 200),
    block(260, 0, 380, 640, 450, 540),
    block(190, 120, 170, 240, 540, 660),
];

/// shank
const SHANK: &[Solid] = &[
    block(375, 0, 750, 800, -600, 600),
    block(800, -40, 100, 600, -380, 330),
    block(380, 40, 500, 600, 600, 690),
    block(430, 120, 190, 280, 690, 810),
];

/// brow
const BROW: &[Solid] = &[
    // What is behind the reactor, and round the shaft that leads to it.
    block(310, 260, 620, 280, -500, 500),
    block(385, -140, 470, 520, -500, 500),
    block(75, -140, 150, 520, 150, 500),
    block(75, -140, 150, 520, -500, -150),
    block(680, 0, 120, 600, -300, 260),
    block(300, 60, 420, 560, 500, 590),
    // The lip of the shaft.
    block(255, -430, 210, 60, -260, 260),
];

/// tusk
const TUSK: &[Solid] = &[block(0, 0, 200, 620, -110, 110), block(0, -390, 120, 160, -70, 70)];

/// picket
const PICKET: &[Solid] = &[block(0, 0, 44, 44, -10, 0), block(0, 0, 16, 16, -60, -10)];

/// How a section stands in the ship.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Lies {
    AsBuilt,
    /// Half way round, which is how a hull's section goes on the other side.
    Turned,
    /// As in a mirror, for what has a front and a back. The model is another one, with `_left` to its name.
    Mirrored,
    /// Upside down, with its front still ahead, which is how one half of the head goes on the other side.
    Rolled,
}

/// What a section breaks away with.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Breaks {
    Never,
    /// With this one of the two engines that can be broken.
    Drive(usize),
    /// So many ticks into the goal of this number.
    Goal(usize, u32),
    /// When the fire that rolls through the ship gets to it, or so many ticks after somebody has got out at the bow.
    Fire(u32),
    /// So many ticks after the mission is won.
    Won(u32),
}

/// A piece of the ship that breaks away as one.
#[derive(Copy, Clone, Debug)]
pub struct Section {
    /// Its model.
    pub name: &'static str,
    /// Its middle.
    pub at: Vec3Fp,
    pub lies: Lies,
    pub(crate) breaks: Breaks,
    /// How large it is, in halves of its model.
    halves: i32,
    blocks: &'static [Solid],
}

impl Section {
    /// Its blocks where they are.
    pub fn solids(&self) -> impl Iterator<Item = Solid> + use<> {
        let Self { at, lies, blocks, .. } = *self;
        let scale = self.scale();
        blocks.iter().map(move |block| {
            let (min, max) = (block.min.scaled(scale), block.max.scaled(scale));
            let (min, max) = match lies {
                Lies::AsBuilt => (min, max),
                Lies::Turned => (Vec3Fp::new(-max.x, min.y, -max.z), Vec3Fp::new(-min.x, max.y, -min.z)),
                Lies::Mirrored => (Vec3Fp { x: -max.x, ..min }, Vec3Fp { x: -min.x, ..max }),
                Lies::Rolled => (Vec3Fp::new(-max.x, -max.y, min.z), Vec3Fp::new(-min.x, -min.y, max.z)),
            };
            Solid { min: min + at, max: max + at }
        })
    }

    /// The blocks of its model, as large as that is, seen from its own middle.
    pub(crate) fn model(&self) -> &'static [Solid] {
        self.blocks
    }

    /// How large it is beside its model.
    pub fn scale(&self) -> Fp {
        fp_int(self.halves) / 2
    }

    /// How many blocks it has. The arena's props begin with them, section after section.
    pub fn count(&self) -> usize {
        self.blocks.len()
    }
}

/// One that stays where it is, for a place whose own rules say what breaks away and when.
pub(crate) const fn piece(name: &'static str, blocks: &'static [Solid], at: [i32; 3], lies: Lies) -> Section {
    section(name, blocks, at, lies, Breaks::Never)
}

const fn section(name: &'static str, blocks: &'static [Solid], at: [i32; 3], lies: Lies, breaks: Breaks) -> Section {
    Section { name, at: Vec3Fp::ints(at[0], at[1], at[2]), lies, breaks, halves: 2, blocks }
}

const fn hull(name: &'static str, blocks: &'static [Solid], left: bool, lies: Lies, z: i32, when: (usize, u32)) -> Section {
    section(name, blocks, [if left { -380 } else { 380 }, LEVEL, z], lies, Breaks::Goal(when.0, when.1))
}

const fn wall(name: &'static str, blocks: &'static [Solid], left: bool, lies: Lies, z: i32, wait: u32) -> Section {
    section(name, blocks, [if left { -380 } else { 380 }, LEVEL, z], lies, Breaks::Fire(wait))
}

const fn across(name: &'static str, blocks: &'static [Solid], z: i32, wait: u32) -> Section {
    section(name, blocks, [0, LEVEL, z], Lies::AsBuilt, Breaks::Fire(wait))
}

const fn engine(x: i32) -> Section {
    section("engine", ENGINE, [x, LEVEL, YOKE], Lies::AsBuilt, Breaks::Goal(LAST_LEG, if x < 0 { 4 } else { 14 }))
}

/// One half of the head.
const fn half(name: &'static str, blocks: &'static [Solid], left: bool, z: i32, when: u32) -> Section {
    let at = Vec3Fp::ints(0, LEVEL, z);
    Section { name, at, lies: if left { Lies::Rolled } else { Lies::AsBuilt }, breaks: Breaks::Won(when), halves: LARGE, blocks }
}

const fn tusk(x: i32, y: i32, when: u32) -> Section {
    let at = Vec3Fp::ints(x * LARGE / 2, LEVEL + y * LARGE / 2, FACE - 310 * LARGE / 2);
    Section { name: "tusk", at, lies: Lies::AsBuilt, breaks: Breaks::Won(when), halves: LARGE, blocks: TUSK }
}

const fn picket(x: i32, y: i32, z: i32) -> Section {
    section("picket", PICKET, [x, LEVEL + y, z], Lies::AsBuilt, Breaks::Never)
}

/// The middle of the yoke, from the bow to the stern.
const YOKE: i32 = -800;
/// Half way from side to side to an inner and to an outer drive.
const INNER: i32 = 820;
const OUTER: i32 = 1_400;
/// Where the head ends, and the shaft to the reactor begins.
pub(crate) const FACE: i32 = -7_800;
/// How large the head is beside its models, in halves. It is what everything else on the ship is measured by.
const LARGE: i32 = 4;

/// The goals by their place in the list: the way through the ship while it breaks up, and the one that begins when the
/// yoke goes and only the head falls on.
pub(crate) const THROUGH: usize = 2;
pub(crate) const LAST_LEG: usize = 4;

/// The middle of the main engines: half way from side to side, how far under the ship's axis their model's own middle
/// is, and how far back.
const MAIN: (i32, i32, i32) = (390, -258, 5_392);

const fn main_engine(side: i32, drive: usize) -> Section {
    section("engine", ENGINE, [side * MAIN.0, LEVEL + MAIN.1, MAIN.2], Lies::AsBuilt, Breaks::Drive(drive))
}

/// Everything the place is made of. The stern goes first, and the head last. The right side of the hall is torn open
/// ahead of whoever flies through it, and the rest goes with the fire behind them.
pub(crate) const SECTIONS: &[Section] = &[
    main_engine(-1, 0),
    main_engine(1, 1),
    hull("stern", STERN, false, Lies::AsBuilt, 4_500, (THROUGH, 20)),
    hull("stern_left", STERN, true, Lies::Mirrored, 4_500, (THROUGH, 70)),
    across("nave", NAVE, 4_500, 1),
    across("lock_a", LOCK_A, 4_000, 1),
    hull("rampart", RAMPART, false, Lies::AsBuilt, 3_500, (THROUGH, 45)),
    wall("rampart", RAMPART, true, Lies::Turned, 3_500, 2),
    across("nave", NAVE, 3_500, 2),
    across("lock_b", LOCK_B, 3_000, 2),
    wall("gallery", GALLERY, false, Lies::AsBuilt, 2_500, 20),
    hull("gallery", GALLERY, true, Lies::Turned, 2_500, (THROUGH, 110)),
    across("nave", NAVE, 2_500, 12),
    across("lock_c", LOCK_C, 2_000, 12),
    hull("rampart", RAMPART, false, Lies::AsBuilt, 1_500, (THROUGH, 170)),
    wall("rampart", RAMPART, true, Lies::Turned, 1_500, 44),
    across("nave", NAVE, 1_500, 38),
    across("lock_b", LOCK_B, 1_000, 38),
    wall("prow", PROW, false, Lies::AsBuilt, 500, 62),
    wall("prow_left", PROW, true, Lies::Mirrored, 500, 54),
    across("nave", NAVE, 500, 58),
    section("neck", NECK, [400, LEVEL, -300], Lies::AsBuilt, Breaks::Goal(LAST_LEG, 4)),
    section("neck", NECK, [-400, LEVEL, -300], Lies::AsBuilt, Breaks::Goal(LAST_LEG, 4)),
    section("arch", ARCH, [0, LEVEL, YOKE], Lies::AsBuilt, Breaks::Goal(LAST_LEG, 10)),
    section("collar", COLLAR, [620, LEVEL, -1_200], Lies::AsBuilt, Breaks::Goal(LAST_LEG, 1)),
    section("collar", COLLAR, [-620, LEVEL, -1_200], Lies::AsBuilt, Breaks::Goal(LAST_LEG, 1)),
    section("wing_in", WING_IN, [710, LEVEL, YOKE], Lies::AsBuilt, Breaks::Goal(LAST_LEG, 24)),
    section("wing_in", WING_IN, [-710, LEVEL, YOKE], Lies::Turned, Breaks::Goal(LAST_LEG, 18)),
    section("wing_out", WING_OUT, [1_515, LEVEL, YOKE], Lies::AsBuilt, Breaks::Goal(LAST_LEG, 40)),
    section("wing_out", WING_OUT, [-1_515, LEVEL, YOKE], Lies::Turned, Breaks::Goal(LAST_LEG, 30)),
    engine(-OUTER),
    engine(-INNER),
    engine(INNER),
    engine(OUTER),
    half("hilt", HILT, false, -2_200, 150),
    half("hilt", HILT, true, -2_200, 172),
    half("shank", SHANK, false, -3_800, 134),
    half("shank", SHANK, true, -3_800, 142),
    half("shank", SHANK, false, -5_400, 112),
    half("shank", SHANK, true, -5_400, 96),
    half("brow", BROW, false, -7_000, 58),
    half("brow", BROW, true, -7_000, 72),
    tusk(470, 370, 40),
    tusk(-470, 370, 66),
    tusk(470, -370, 84),
    tusk(-470, -370, 48),
    picket(-260, 90, 8_000),
    picket(290, -80, 7_700),
    picket(-170, -160, 7_400),
    picket(420, 200, 7_100),
    picket(-430, 30, 6_800),
    picket(210, -110, 6_550),
    picket(-300, 210, 6_300),
    picket(360, 50, 6_000),
    picket(-190, -380, 5_750),
    picket(180, 460, 5_500),
];

/// Where the attack begins: behind the ship, and high enough to see how long it is.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(0, LEVEL + 540, 9_050);
/// Past this line it is in between the fires of the two main engines.
pub(crate) const BETWEEN: i32 = 6_250;
/// Past this one it is through the ship and out at the bow.
pub(crate) const BOW: i32 = -300;
/// Where the other side's full mech appears.
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(0, LEVEL + 60, -1_200);
/// How many ticks after somebody has got out at the bow, and how much armor they still have when they leave, in percent.
pub(crate) const RIVAL_COMES: u16 = 40;
pub(crate) const RIVAL_LEAVES: i32 = 50;
/// The way through the nave: the middle of the stern, of each lock, and of the bow, at a mech's feet.
pub(crate) const WAY: [Vec3Fp; 6] = [
    Vec3Fp::ints(0, LEVEL - 100, 5_250),
    Vec3Fp::ints(-45, LEVEL - 139, 4_000),
    Vec3Fp::ints(45, LEVEL + 41, 3_000),
    Vec3Fp::ints(0, LEVEL - 139, 2_000),
    Vec3Fp::ints(45, LEVEL + 41, 1_000),
    Vec3Fp::ints(0, LEVEL + 20, -440),
];

/// The foot of the reactor, at the bottom of its shaft.
pub(crate) const HEART: Vec3Fp = Vec3Fp::ints(0, LEVEL - 110, FACE + 800);
/// Where the great cannon waits: far in front of the head, and off to a side of it. From there the shaft can't be seen into
/// yet.
pub(crate) const CANNON: Vec3Fp = Vec3Fp::ints(1_250, LEVEL + 280, FACE - 2_500);
/// Where the other side's light mechs come to: over the engines' mouths and in between their fires, and later on the last of
/// the way to the cannon.
pub(crate) const BETWEEN_THE_FIRES: Vec3Fp = Vec3Fp::ints(0, LEVEL + 130, 5_800);
pub(crate) const BEFORE_THE_CANNON: Vec3Fp = Vec3Fp::ints(1_250, LEVEL + 280, FACE - 2_260);
/// How far to each side of the middle the head reaches at its widest, and how far ahead it goes with its tusks.
pub(crate) const HEAD: (i32, i32) = (1_700, FACE - 1_560);

/// From the middle of an engine's section to its lowest point, up, and to the mouth of its nozzle, back.
const FOOT: i32 = 90;
const MOUTH: i32 = 352;

/// The fire of an engine: where it begins, how long and how wide it is, and which section it is part of.
#[derive(Copy, Clone, Debug)]
pub(crate) struct Fire {
    pub(crate) from: Vec3Fp,
    pub(crate) long: i32,
    pub(crate) radius: i32,
    pub(crate) section: usize,
}

/// All six. Those of the main engines are the first two, in the order of the drives.
pub(crate) fn fires() -> impl Iterator<Item = Fire> {
    SECTIONS.iter().enumerate().filter(|(_, section)| section.name == "engine").map(|(index, engine)| {
        let from = engine.at + Vec3Fp::ints(0, -MAIN.1, MOUTH);
        let (long, radius) = if index < 2 { (1_650, 128) } else { (1_500, 104) };
        Fire { from, long, radius, section: index }
    })
}

/// A burning piece that is torn off the hull and goes across the nave: how far along that is, and from where to where
/// its middle goes, seen from the ship's axis.
pub(crate) const ACROSS: [(i32, [i32; 2], [i32; 2]); 5] = [
    (3_480, [330, 210], [-170, -120]),
    (2_560, [-330, 60], [170, 150]),
    (1_720, [330, -190], [-170, 170]),
    (1_240, [330, 260], [-170, -190]),
    (420, [60, 430], [-60, -330]),
];

const BACK: u16 = 0x8000;
const AHEAD: u16 = 0;

/// The guns, the drives and the heart, and which way each looks. The heart comes last.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp, u16)> {
    let pickets = SECTIONS.iter().filter(|section| section.name == "picket");
    let kinds = [Needle, Scythe, Rake, Needle, Scythe, Needle, Rake, Scythe, Needle, Rake];
    let mut all: Vec<_> = kinds.into_iter().zip(pickets).map(|(kind, picket)| (kind, picket.at, BACK)).collect();
    let mut put = |kind, x, y, z, yaw| all.push((kind, Vec3Fp::ints(x, LEVEL + y, z), yaw));
    for side in [-1, 1] {
        // On the stern, looking back at who comes.
        put(Rake, side * 590, -200, 4_980, BACK);
        put(Needle, side * 590, -200, 4_915, BACK);
        put(Scythe, side * 300, 620, 4_670, BACK);
        put(Needle, side * 350, 620, 4_620, BACK);
        put(Rake, side * 230, 420, 4_860, BACK);
        // Along the backs of the hulls.
        put(Needle, side * 360, 560, if side < 0 { 3_700 } else { 3_300 }, BACK);
        put(Scythe, side * 400, 530, if side < 0 { 2_410 } else { 2_590 }, BACK);
        put(Needle, side * 360, 560, if side < 0 { 1_700 } else { 1_300 }, BACK);
        // On the bow and the yoke, looking both ways.
        put(Needle, side * 350, 580, 650, AHEAD);
        put(Rake, side * 350, 420, 260, AHEAD);
        put(Scythe, side * 420, 170, 50, AHEAD);
        put(Needle, side * 560, 90, -900, AHEAD);
        put(Needle, side * 1_170, 90, -900, BACK);
        put(Scythe, side * 300, 710, -800, AHEAD);
        put(Needle, side * 1_780, 90, -900, AHEAD);
    }
    // On the head, by where they would be on its models, seen from the middle of each. What is on top on the right is
    // underneath on the left.
    let mut on = |section: i32, kind, x: i32, y: i32, z: i32, yaw| {
        put(kind, x * LARGE / 2, y * LARGE / 2, section + z * LARGE / 2, yaw);
    };
    on(-2_200, Scythe, 620, 200, 240, BACK);
    on(-2_200, Needle, -620, 300, 240, BACK);
    on(-2_200, Rake, 190, 660, 160, BACK);
    for (section, side) in [(-3_800, 1), (-5_400, -1)] {
        // What is on top on one side of it, and on the other.
        let (high, low) = if side > 0 { (330, 380) } else { (380, 330) };
        on(section, Needle, side * 810, high, 200, BACK);
        on(section, Scythe, side * -810, low, 200, BACK);
        on(section, Needle, 430, 810, 200, BACK);
        on(section, Rake, -430, 600, 300, BACK);
    }
    on(-7_000, Needle, 690, 260, 200, BACK);
    on(-7_000, Needle, -690, 300, 200, BACK);
    // Round its face, looking at whoever is in front of it.
    on(-7_000, Scythe, 300, 590, -180, AHEAD);
    on(-7_000, Scythe, -300, 500, -360, AHEAD);
    for side in [-1, 1] {
        on(FACE, Rake, side * 260, 260, -30, AHEAD);
        on(FACE, Needle, side * 470, 480, -580, AHEAD);
        on(FACE, Needle, side * 470, -260, -580, AHEAD);
    }
    // In the nave, on its floor.
    put(Needle, -84, -250, 3_250, BACK);
    put(Needle, 84, -250, 1_250, BACK);
    for side in [-1, 1] {
        // In the mouth of its nozzle, where its fire comes from. All the rest of it is armor.
        all.push((Drive, Vec3Fp::ints(side * MAIN.0, LEVEL + MAIN.1 + FOOT, MAIN.2 + MOUTH + 16), BACK));
    }
    all.push((Heart, HEART, AHEAD));
    all
}

/// Something that floats or stands: a prop by the middle of its foot, and its size.
const fn loose(kind: PropKind, at: [i32; 3], size: [i32; 3]) -> Prop {
    boxed(kind, at[0], at[2], size[0], size[2], at[1], size[1])
}

/// What stands about in the nave, on its floor.
fn cargo() -> Vec<Prop> {
    const FLOOR: i32 = LEVEL - 250;
    let mut all = Vec::new();
    for (index, z) in [
        4_850, 4_640, 4_430, 4_200, 3_780, 3_560, 3_320, 3_130, 2_800, 2_560, 2_330, 2_140, 1_830, 1_610, 1_380, 1_160, 800, 590,
        420, 180,
    ]
    .into_iter()
    .enumerate()
    {
        let side = if index % 2 == 0 { -1 } else { 1 };
        for row in 0..3 {
            all.push(loose(PropKind::Cargo, [side * 104, FLOOR, z + row * 17], [8, 8, 16]));
            if row != 1 {
                all.push(loose(PropKind::Cargo, [side * 104, FLOOR + 8, z + row * 17], [8, 8, 16]));
            }
        }
        all.push(loose(PropKind::Tank, [side * -102, FLOOR, z], [10, 14, 10]));
        if index % 3 == 0 {
            all.push(loose(PropKind::Tank, [side * -102, FLOOR, z + 14], [10, 14, 10]));
        }
    }
    all
}

pub(crate) fn gravamen() -> Arena {
    let blocks = SECTIONS.iter().flat_map(Section::solids).map(|solid| Prop { kind: PropKind::Section, solid });
    let mut props: Vec<Prop> = blocks.collect();
    props.extend(cargo());
    // Lit buoys along the way in, which make the speed plain to see.
    for index in 0..10 {
        let z = 8_400 - index * 330;
        props.extend([-1, 1].map(|side| loose(PropKind::Mast, [side * 130, LEVEL - 60, z], [4, 24, 4])));
    }
    // Where each side's light mechs come from.
    let landings = [(Vec3Fp::ints(0, LEVEL + 260, 7_100), AHEAD), (Vec3Fp::ints(0, LEVEL + 520, 5_250), BACK)];
    let space = Space { edge: fp_int(300) };
    Arena::new(fp_int(HALF), fp_int(CEILING), Vec::new(), landings).in_space(Place::Gravamen, space, Vec::new()).with_props(props)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_sections_are_in_each_other() {
        let solids: Vec<_> = SECTIONS.iter().flat_map(|section| section.solids().map(move |solid| (section, solid))).collect();
        for (index, (a, one)) in solids.iter().enumerate() {
            for (b, other) in &solids[..index] {
                let into = |low: Vec3Fp, high: Vec3Fp| low.x < high.x && low.y < high.y && low.z < high.z;
                let meet = into(one.min, other.max) && into(other.min, one.max);
                assert!(!meet, "{} at {:?} is in {} at {:?}", a.name, a.at, b.name, b.at);
            }
        }
    }

    #[test]
    fn the_way_through_is_open() {
        let arena = gravamen();
        let whole = vec![crate::PropState::default(); arena.props().len()];
        for pair in WAY.windows(2) {
            let (from, to) = (pair[0] + Vec3Fp::up(fp_int(9)), pair[1] + Vec3Fp::up(fp_int(9)));
            assert!(arena.in_sight(&whole, from, to), "from {from:?} to {to:?}");
        }
    }
}
