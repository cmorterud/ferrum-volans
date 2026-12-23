//! The Gravamen, a fortress three kilometres long that is being driven down on a planet. Only a mission goes
//! here. There is no ground: everybody flies, and what that is like is in `space.rs`.
//!
//! Two hulls lie side by side with an open nave between them. At the bow a yoke reaches out to both sides, and
//! the four drives on it pull the whole ship along. Its heart hangs under the yoke. The ship stands still
//! here and the planet comes nearer, toward -z and below.
//!
//! It is made of sections, and those break away one after another as the mission goes on.

use crate::arena::{Arena, Place, Solid, block};
use crate::fixtures::FixtureKind::{self, Drive, Heart, Needle, Rake, Scythe};
use crate::math::{Vec3Fp, fp_int};
use crate::props::{Prop, PropKind, boxed};
use crate::space::Space;

/// How far play goes to each side of the middle.
const HALF: i32 = 7_000;
/// The height of the ship's axis.
const LEVEL: i32 = 400;

// Each kind of section's blocks, seen from its own middle. art/blender/gravamen.py reads them from here, and
// dresses them as one model with the name in the comment. The outside of a hull is toward +x.

/// rampart
const RAMPART: &[Solid] = &[
    block(0, 0, 260, 620, -200, 120),
    block(-20, 0, 200, 620, 120, 200),
    block(-10, -120, 90, 170, 200, 262),
    block(-50, 190, 60, 110, 200, 236),
];

/// gallery
const GALLERY: &[Solid] = &[
    block(-40, 0, 180, 620, -200, 120),
    // A trench along its side.
    block(90, 0, 80, 620, -200, -50),
    block(90, 0, 80, 620, 40, 120),
    block(-20, 0, 200, 620, 120, 200),
    block(10, 60, 70, 240, 200, 248),
];

/// stern
const STERN: &[Solid] = &[
    block(0, -30, 260, 560, -200, 120),
    block(-20, -30, 200, 560, 120, 200),
    block(-20, 60, 110, 130, 200, 290),
    // Ledges for its guns, that look back.
    block(20, 280, 200, 60, -200, -90),
    block(-10, 280, 140, 60, 20, 70),
];

/// prow
const PROW: &[Solid] = &[
    block(0, 30, 260, 560, -200, 120),
    block(-20, 60, 200, 500, 120, 200),
    block(-20, 90, 100, 150, 200, 270),
    block(20, -280, 180, 60, -140, 80),
];

/// nave
const NAVE: &[Solid] = &[
    block(0, 0, 180, 620, -170, -150),
    block(0, 0, 60, 620, -230, -170),
    // The ribs over it.
    block(0, -248, 180, 24, 140, 170),
    block(0, -124, 180, 24, 140, 170),
    block(0, 0, 180, 24, 140, 170),
    block(0, 124, 180, 24, 140, 170),
    block(0, 248, 180, 24, 140, 170),
];

// Each lock leaves an opening of 96 by 104 m.

/// lock_a
const LOCK_A: &[Solid] = &[
    block(-86, 0, 8, 22, -150, 140),
    block(52, 0, 76, 22, -150, 140),
    block(-34, 0, 96, 22, -150, -118),
    block(-34, 0, 96, 22, -14, 140),
];

/// lock_b
const LOCK_B: &[Solid] = &[
    block(-52, 0, 76, 22, -150, 140),
    block(86, 0, 8, 22, -150, 140),
    block(34, 0, 96, 22, -150, -8),
    block(34, 0, 96, 22, 96, 140),
];

/// lock_c
const LOCK_C: &[Solid] = &[
    block(-69, 0, 42, 22, -150, 140),
    block(69, 0, 42, 22, -150, 140),
    block(0, 0, 96, 22, -150, -118),
    block(0, 0, 96, 22, -14, 140),
];

/// neck
const NECK: &[Solid] = &[block(0, 0, 110, 174, -60, 60), block(0, 20, 60, 100, 60, 96)];

/// wing_in
const WING_IN: &[Solid] = &[block(0, 0, 400, 170, -50, 40), block(-60, 0, 240, 100, -84, -50)];

/// wing_out
const WING_OUT: &[Solid] = &[block(0, 0, 380, 150, -40, 40), block(196, 0, 12, 220, -110, 150)];

/// arch
const ARCH: &[Solid] = &[
    block(-255, 0, 70, 120, 40, 190),
    block(255, 0, 70, 120, 40, 190),
    block(0, 0, 580, 140, 190, 270),
    block(0, 10, 90, 100, 270, 330),
];

/// cradle
const CRADLE: &[Solid] = &[block(0, 0, 350, 40, -140, -118), block(-88, 0, 16, 60, -290, -140), block(88, 0, 16, 60, -290, -140)];

/// engine
const ENGINE: &[Solid] = &[
    // The nozzle, and what is in front of the drive's bottle.
    block(0, 115, 156, 120, 44, 204),
    block(0, -126, 132, 140, 50, 190),
    // What holds the two together, over it.
    block(0, 0, 40, 110, 184, 204),
];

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
            };
            Solid { min: min + at, max: max + at }
        })
    }

    /// How many blocks it has. The arena's props begin with them, section after section.
    pub fn count(&self) -> usize {
        self.blocks.len()
    }
}

const fn section(name: &'static str, blocks: &'static [Solid], at: [i32; 3], lies: Lies, breaks: Breaks) -> Section {
    Section { name, at: Vec3Fp::ints(at[0], at[1], at[2]), lies, breaks, blocks }
}

const fn hull(name: &'static str, blocks: &'static [Solid], left: bool, lies: Lies, z: i32, when: (usize, u32)) -> Section {
    section(name, blocks, [if left { -220 } else { 220 }, LEVEL, z], lies, Breaks::Goal(when.0, when.1))
}

const fn across(name: &'static str, blocks: &'static [Solid], z: i32, when: (usize, u32)) -> Section {
    section(name, blocks, [0, LEVEL, z], Lies::AsBuilt, Breaks::Goal(when.0, when.1))
}

const fn picket(x: i32, y: i32, z: i32) -> Section {
    section("picket", PICKET, [x, y, z], Lies::AsBuilt, Breaks::Never)
}

/// The middle of the yoke, from the bow to the stern.
const YOKE: i32 = -960;
/// How high the deck of its wings is, where the drives stand.
const WING: i32 = LEVEL + 40;
/// Half way from side to side to an inner and to an outer drive.
const INNER: i32 = 470;
const OUTER: i32 = 850;

/// Everything the place is made of. The stern goes first, and the bow last.
pub(crate) const SECTIONS: &[Section] = &[
    hull("stern", STERN, false, Lies::AsBuilt, 2_090, (1, 100)),
    hull("stern_left", STERN, true, Lies::Mirrored, 2_090, (1, 170)),
    across("nave", NAVE, 2_090, (1, 130)),
    across("lock_a", LOCK_A, 1_780, (1, 130)),
    hull("rampart", RAMPART, false, Lies::AsBuilt, 1_470, (2, 200)),
    hull("rampart", RAMPART, true, Lies::Turned, 1_470, (2, 110)),
    across("nave", NAVE, 1_470, (2, 150)),
    across("lock_b", LOCK_B, 1_160, (2, 150)),
    hull("gallery", GALLERY, false, Lies::AsBuilt, 850, (3, 20)),
    hull("gallery", GALLERY, true, Lies::Turned, 850, (3, 6)),
    across("nave", NAVE, 850, (3, 12)),
    across("lock_c", LOCK_C, 540, (3, 12)),
    hull("rampart", RAMPART, false, Lies::AsBuilt, 230, (3, 34)),
    hull("rampart", RAMPART, true, Lies::Turned, 230, (3, 44)),
    across("nave", NAVE, 230, (3, 38)),
    across("lock_b", LOCK_B, -80, (3, 38)),
    hull("prow", PROW, false, Lies::AsBuilt, -390, (3, 62)),
    hull("prow_left", PROW, true, Lies::Mirrored, -390, (3, 54)),
    across("nave", NAVE, -390, (3, 58)),
    section("neck", NECK, [230, LEVEL, -787], Lies::AsBuilt, Breaks::Goal(3, 4)),
    section("neck", NECK, [-230, LEVEL, -787], Lies::AsBuilt, Breaks::Goal(3, 4)),
    across("arch", ARCH, YOKE, (3, 10)),
    across("cradle", CRADLE, YOKE, (3, 1)),
    section("wing_in", WING_IN, [430, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drives(2, 3)),
    section("wing_in", WING_IN, [-430, LEVEL, YOKE], Lies::Turned, Breaks::Drives(0, 1)),
    section("wing_out", WING_OUT, [820, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drive(3)),
    section("wing_out", WING_OUT, [-820, LEVEL, YOKE], Lies::Turned, Breaks::Drive(0)),
    section("engine", ENGINE, [-OUTER, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drive(0)),
    section("engine", ENGINE, [-INNER, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drive(1)),
    section("engine", ENGINE, [INNER, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drive(2)),
    section("engine", ENGINE, [OUTER, LEVEL, YOKE], Lies::AsBuilt, Breaks::Drive(3)),
    picket(-210, 470, 5_650),
    picket(230, 350, 5_250),
    picket(-130, 260, 4_850),
    picket(330, 560, 4_600),
    picket(-360, 420, 4_250),
    picket(170, 300, 3_900),
    picket(-240, 580, 3_600),
    picket(300, 440, 3_250),
    picket(-150, 300, 2_950),
    picket(140, 520, 2_850),
];

/// Where the attack begins: behind the ship, and high enough to see how long it is.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(0, 800, 6_500);
/// Past this line it is through the ship and out at the bow.
pub(crate) const BOW: i32 = -790;
/// Where the other side's full mech appears.
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(0, LEVEL + 60, -1_900);
/// The way through the nave: the middle of the stern, of each lock, and of the bow, at a mech's feet.
pub(crate) const WAY: [Vec3Fp; 6] = [
    Vec3Fp::ints(0, 350, 2_500),
    Vec3Fp::ints(-34, 325, 1_780),
    Vec3Fp::ints(34, 436, 1_160),
    Vec3Fp::ints(0, 325, 540),
    Vec3Fp::ints(34, 436, -80),
    Vec3Fp::ints(0, 420, -900),
];

/// Where the heart hangs until it falls, and where it stops falling faster than everything else.
pub(crate) const HEART: Vec3Fp = Vec3Fp::ints(0, 112, YOKE);
pub(crate) const HEART_ENDS: Vec3Fp = Vec3Fp::ints(0, 400, -5_500);
/// The guns that sit on the heart and fall with it, from its foot.
pub(crate) const RIDERS: [(FixtureKind, Vec3Fp); 11] = [
    (Needle, Vec3Fp::ints(-96, 92, 40)),
    (Needle, Vec3Fp::ints(96, 92, 40)),
    (Needle, Vec3Fp::ints(0, 152, 30)),
    (Scythe, Vec3Fp::ints(-60, 146, -20)),
    (Scythe, Vec3Fp::ints(60, 146, -20)),
    (Rake, Vec3Fp::ints(-112, 30, 0)),
    (Rake, Vec3Fp::ints(112, 30, 0)),
    (Needle, Vec3Fp::ints(-134, 78, -30)),
    (Needle, Vec3Fp::ints(134, 78, -30)),
    (Scythe, Vec3Fp::ints(0, 152, -34)),
    (Rake, Vec3Fp::ints(0, -14, 56)),
];

/// From the drive's foot to the mouth of its nozzle, and how long and how wide the fire behind it is.
pub(crate) const PLUME: (i32, i32, i32) = (176, 760, 52);

const BACK: u16 = 0x8000;
const AHEAD: u16 = 0;

/// The guns, the drives and the heart, and which way each looks. The heart's own come last.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp, u16)> {
    let pickets = SECTIONS.iter().filter(|section| section.name == "picket");
    let kinds = [Needle, Scythe, Rake, Needle, Scythe, Needle, Rake, Scythe, Needle, Rake];
    let mut all: Vec<_> = kinds.into_iter().zip(pickets).map(|(kind, picket)| (kind, picket.at, BACK)).collect();
    let mut put = |kind, x, y, z, yaw| all.push((kind, Vec3Fp::ints(x, LEVEL + y, z), yaw));
    for side in [-1, 1] {
        // On the stern, looking back at who comes.
        put(Rake, side * 280, -90, 2_376, BACK);
        put(Needle, side * 200, -90, 2_376, BACK);
        put(Scythe, side * 210, 70, 2_374, BACK);
        put(Needle, side * 200, 290, 2_170, BACK);
        put(Rake, side * 170, 200, 2_320, BACK);
        // Along the backs of the hulls.
        put(Needle, side * 210, 262, if side < 0 { 1_590 } else { 1_350 }, BACK);
        put(Scythe, side * 230, 248, if side < 0 { 790 } else { 910 }, BACK);
        put(Needle, side * 210, 262, if side < 0 { 350 } else { 110 }, BACK);
        // On the bow and the yoke, looking both ways.
        put(Needle, side * 200, 270, -340, AHEAD);
        put(Rake, side * 200, 200, -560, AHEAD);
        put(Scythe, side * 210, 80, -670, AHEAD);
        put(Needle, side * 330, 40, YOKE, AHEAD);
        put(Needle, side * 660, 40, YOKE, BACK);
        put(Scythe, side * 180, 270, YOKE, AHEAD);
    }
    // In the nave, on its floor.
    put(Needle, -64, -150, 1_330, BACK);
    put(Needle, 64, -150, 720, BACK);
    put(Needle, -64, -150, 60, BACK);
    for x in [-OUTER, -INNER, INNER, OUTER] {
        all.push((Drive, Vec3Fp::ints(x, WING, YOKE), AHEAD));
    }
    all.push((Heart, HEART, BACK));
    all.extend(RIDERS.map(|(kind, off)| (kind, HEART + off, BACK)));
    all
}

/// Something that floats or stands: a prop by the middle of its foot, and its size.
const fn loose(kind: PropKind, at: [i32; 3], size: [i32; 3]) -> Prop {
    boxed(kind, at[0], at[2], size[0], size[2], at[1], size[1])
}

/// What stands about in the nave, on its floor.
fn cargo() -> Vec<Prop> {
    const FLOOR: i32 = LEVEL - 150;
    let mut all = Vec::new();
    for (index, z) in [2_300, 2_180, 2_020, 1_900, 1_640, 1_520, 1_260, 1_010, 900, 620, 420, 300, 180, -200, -330, -470]
        .into_iter()
        .enumerate()
    {
        let side = if index % 2 == 0 { -1 } else { 1 };
        for row in 0..3 {
            all.push(loose(PropKind::Cargo, [side * 76, FLOOR, z + row * 17], [8, 8, 16]));
            if row != 1 {
                all.push(loose(PropKind::Cargo, [side * 76, FLOOR + 8, z + row * 17], [8, 8, 16]));
            }
        }
        all.push(loose(PropKind::Tank, [side * -74, FLOOR, z], [10, 14, 10]));
        if index % 3 == 0 {
            all.push(loose(PropKind::Tank, [side * -74, FLOOR, z + 14], [10, 14, 10]));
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
        let z = 6_100 - index * 380;
        props.extend([-1, 1].map(|side| loose(PropKind::Mast, [side * 110, LEVEL - 60, z], [4, 24, 4])));
    }
    // Where each side's light mechs come from.
    let landings = [(Vec3Fp::ints(0, LEVEL + 320, -740), 0), (Vec3Fp::ints(0, LEVEL + 20, -1_500), BACK)];
    let space = Space { edge: fp_int(300) };
    Arena::new(fp_int(HALF), fp_int(1_000), Vec::new(), landings).in_space(Place::Gravamen, space, Vec::new()).with_props(props)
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
