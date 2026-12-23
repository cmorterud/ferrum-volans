//! The Gravamen, a fortress nine kilometres long that is being driven down on a planet. Only a mission goes
//! here. There is no ground: everybody flies, and what that is like is in `space.rs`.
//!
//! Two hulls lie side by side with an open nave between them. At their bow a yoke reaches out to both sides, and
//! the four drives on it push the whole ship along. In front of the yoke is its head: two and a half kilometres of
//! armor round a reactor, which falls on alone when all the rest has broken away. The only way to that reactor
//! is a shaft in the middle of the head's face. The ship stands still here and the planet comes nearer, toward
//! -z and below.
//!
//! It is made of sections, and those break away one after another as the mission goes on.

use crate::arena::{Arena, Place, Solid, block};
use crate::fixtures::FixtureKind::{self, Drive, Heart, Needle, Rake, Scythe};
use crate::math::{Vec3Fp, fp_int};
use crate::props::{Prop, PropKind, boxed};
use crate::space::Space;

/// How far play goes to each side of the middle, and up.
const HALF: i32 = 9_500;
const CEILING: i32 = 2_200;
/// The height of the ship's axis.
const LEVEL: i32 = 1_100;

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
    /// With this drive.
    Drive(usize),
    /// When both of these are gone.
    Drives(usize, usize),
    /// So many ticks into the goal of this number.
    Goal(usize, u32),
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
    blocks: &'static [Solid],
}

impl Section {
    /// Its blocks where they are.
    pub fn solids(&self) -> impl Iterator<Item = Solid> + use<> {
        let Self { at, lies, blocks, .. } = *self;
        blocks.iter().map(move |block| {
            let (min, max) = (block.min, block.max);
            let (min, max) = match lies {
                Lies::AsBuilt => (min, max),
                Lies::Turned => (Vec3Fp::new(-max.x, min.y, -max.z), Vec3Fp::new(-min.x, max.y, -min.z)),
                Lies::Mirrored => (Vec3Fp { x: -max.x, ..min }, Vec3Fp { x: -min.x, ..max }),
                Lies::Rolled => (Vec3Fp::new(-max.x, -max.y, min.z), Vec3Fp::new(-min.x, -min.y, max.z)),
            };
            Solid { min: min + at, max: max + at }
        })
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
    Section { name, at: Vec3Fp::ints(at[0], at[1], at[2]), lies, breaks, blocks }
}

const fn hull(name: &'static str, blocks: &'static [Solid], left: bool, lies: Lies, z: i32, when: (usize, u32)) -> Section {
    section(name, blocks, [if left { -380 } else { 380 }, LEVEL, z], lies, Breaks::Goal(when.0, when.1))
}

const fn across(name: &'static str, blocks: &'static [Solid], z: i32, when: (usize, u32)) -> Section {
    section(name, blocks, [0, LEVEL, z], Lies::AsBuilt, Breaks::Goal(when.0, when.1))
}

/// One half of the head.
const fn half(name: &'static str, blocks: &'static [Solid], left: bool, z: i32, when: u32) -> Section {
    section(name, blocks, [0, LEVEL, z], if left { Lies::Rolled } else { Lies::AsBuilt }, Breaks::Won(when))
}

const fn tusk(x: i32, y: i32, when: u32) -> Section {
    section("tusk", TUSK, [x, LEVEL + y, FACE - 310], Lies::AsBuilt, Breaks::Won(when))
}

const fn picket(x: i32, y: i32, z: i32) -> Section {
    section("picket", PICKET, [x, y, z], Lies::AsBuilt, Breaks::Never)
}

/// The middle of the yoke, from the bow to the stern.
const YOKE: i32 = -800;
/// How high the deck of its wings is, where the drives stand.
const WING: i32 = LEVEL + 90;
/// Half way from side to side to an inner and to an outer drive.
const INNER: i32 = 820;
const OUTER: i32 = 1_400;
/// Where the head ends, and the shaft to the reactor begins.
pub(crate) const FACE: i32 = -3_800;

/// Everything the place is made of. The stern goes first, and the head last.
pub(crate) const SECTIONS: &[Section] = &[
    hull("stern", STERN, false, Lies::AsBuilt, 4_500, (1, 100)),
    hull("stern_left", STERN, true, Lies::Mirrored, 4_500, (1, 170)),
    across("nave", NAVE, 4_500, (1, 130)),
    across("lock_a", LOCK_A, 4_000, (1, 130)),
    hull("rampart", RAMPART, false, Lies::AsBuilt, 3_500, (2, 200)),
    hull("rampart", RAMPART, true, Lies::Turned, 3_500, (2, 110)),
    across("nave", NAVE, 3_500, (2, 150)),
    across("lock_b", LOCK_B, 3_000, (2, 150)),
    hull("gallery", GALLERY, false, Lies::AsBuilt, 2_500, (3, 20)),
    hull("gallery", GALLERY, true, Lies::Turned, 2_500, (3, 6)),
    across("nave", NAVE, 2_500, (3, 12)),
    across("lock_c", LOCK_C, 2_000, (3, 12)),
    hull("rampart", RAMPART, false, Lies::AsBuilt, 1_500, (3, 34)),
    hull("rampart", RAMPART, true, Lies::Turned, 1_500, (3, 44)),
    across("nave", NAVE, 1_500, (3, 38)),
    across("lock_b", LOCK_B, 1_000, (3, 38)),
    hull("prow", PROW, false, Lies::AsBuilt, 500, (3, 62)),
    hull("prow_left", PROW, true, Lies::Mirrored, 500, (3, 54)),
    across("nave", NAVE, 500, (3, 58)),
    section("neck", NECK, [400, LEVEL, -300], Lies::AsBuilt, Breaks::Goal(3, 4)),
    section("neck", NECK, [-400, LEVEL, -300], Lies::AsBuilt, Breaks::Goal(3, 4)),
    across("arch", ARCH, YOKE, (3, 10)),
    section("collar", COLLAR, [620, LEVEL, -1_200], Lies::AsBuilt, Breaks::Goal(3, 1)),
    section("collar", COLLAR, [-620, LEVEL, -1_200], Lies::AsBuilt, Breaks::Goal(3, 1)),
    section("wing_in", WING_IN, [710, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drives(2, 3)),
    section("wing_in", WING_IN, [-710, LEVEL, YOKE], Lies::Turned, Breaks::Drives(0, 1)),
    section("wing_out", WING_OUT, [1_515, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drive(3)),
    section("wing_out", WING_OUT, [-1_515, LEVEL, YOKE], Lies::Turned, Breaks::Drive(0)),
    section("engine", ENGINE, [-OUTER, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drive(0)),
    section("engine", ENGINE, [-INNER, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drive(1)),
    section("engine", ENGINE, [INNER, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drive(2)),
    section("engine", ENGINE, [OUTER, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drive(3)),
    half("hilt", HILT, false, -1_800, 150),
    half("hilt", HILT, true, -1_800, 172),
    half("shank", SHANK, false, -2_600, 118),
    half("shank", SHANK, true, -2_600, 96),
    half("brow", BROW, false, -3_400, 58),
    half("brow", BROW, true, -3_400, 72),
    tusk(470, 370, 40),
    tusk(-470, 370, 66),
    tusk(470, -370, 84),
    tusk(-470, -370, 48),
    picket(-260, 1_190, 8_000),
    picket(290, 1_020, 7_700),
    picket(-170, 940, 7_400),
    picket(420, 1_300, 7_100),
    picket(-430, 1_130, 6_800),
    picket(210, 990, 6_550),
    picket(-300, 1_310, 6_300),
    picket(360, 1_150, 6_000),
    picket(-190, 960, 5_750),
    picket(180, 1_270, 5_500),
];

/// Where the attack begins: behind the ship, and high enough to see how long it is.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(0, 1_640, 9_050);
/// Past this line it is through the ship and out at the bow.
pub(crate) const BOW: i32 = -300;
/// Where the other side's full mech appears.
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(0, LEVEL + 60, -1_200);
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
pub(crate) const HEART: Vec3Fp = Vec3Fp::ints(0, LEVEL - 110, FACE + 400);
/// Where the great cannon waits: in front of the head, where the shaft can be seen into.
pub(crate) const CANNON: Vec3Fp = Vec3Fp::ints(0, LEVEL, FACE - 1_500);
/// How far to each side of the middle the head reaches at its widest, and how far ahead it goes with its tusks.
pub(crate) const HEAD: (i32, i32) = (850, FACE - 780);

/// From the drive's foot to the mouth of its nozzle, and how long and how wide the fire behind it is.
pub(crate) const PLUME: (i32, i32, i32) = (352, 1_500, 104);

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
        put(Rake, side * 480, -200, 4_950, BACK);
        put(Needle, side * 320, -200, 4_950, BACK);
        put(Scythe, side * 360, 150, 4_950, BACK);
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
    // On the head. What is on top on the right is underneath on the left.
    put(Scythe, 620, 200, -1_560, BACK);
    put(Needle, -620, 300, -1_560, BACK);
    put(Rake, 190, 660, -1_640, BACK);
    put(Needle, 810, 330, -2_400, BACK);
    put(Scythe, -810, 380, -2_400, BACK);
    put(Needle, 430, 810, -2_400, BACK);
    put(Rake, -430, 600, -2_300, BACK);
    put(Needle, 690, 260, -3_200, BACK);
    put(Needle, -690, 300, -3_200, BACK);
    // Round its face, looking at whoever is in front of it.
    put(Scythe, 300, 590, -3_580, AHEAD);
    put(Scythe, -300, 500, -3_760, AHEAD);
    for side in [-1, 1] {
        put(Rake, side * 260, 260, -3_830, AHEAD);
        put(Needle, side * 470, 480, -4_380, AHEAD);
        put(Needle, side * 470, -260, -4_380, AHEAD);
    }
    // In the nave, on its floor.
    put(Needle, -84, -250, 3_250, BACK);
    put(Needle, 84, -250, 1_250, BACK);
    for x in [-OUTER, -INNER, INNER, OUTER] {
        all.push((Drive, Vec3Fp::ints(x, WING, YOKE), AHEAD));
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
    let landings = [(Vec3Fp::ints(0, LEVEL + 320, -330), 0), (Vec3Fp::ints(0, LEVEL + 40, -1_200), BACK)];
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
