//! The Halyard, a station of which one arm alone is four kilometres long. Only a mission goes here. There is no
//! ground: everybody flies, and what that is like is in `space.rs`.
//!
//! The arm lies along z, from its crown at +z to its neck. Along the middle of its back runs the line that feeds
//! it, and that is where a blade goes in first. At the neck four webs as large as city blocks hold it to
//! everything else: a hub, the ring round that, and the far arms, which are only drawn. Once all four are cut the arm
//! is a wreck of its own. It stays where it is here, and the rest of the station is what drifts away.
//!
//! The arm is made of halves, left and right of that line.

use crate::arena::{Arena, Place, Solid, block};
use crate::fixtures::FixtureKind::{self, Needle, Rake, Scythe};
use crate::hulks::Hulk;
use crate::math::{Vec3Fp, fp_int};
use crate::places::gravamen::{Lies, Section, piece};
use crate::props::{Prop, PropKind, boxed};
use crate::space::Space;

/// How far play goes to each side of the middle, and up.
const HALF: i32 = 5_200;
const CEILING: i32 = 3_000;
/// The height of the arm's axis.
pub const LEVEL: i32 = 1_500;

// Each kind of section's blocks, seen from its own middle. art/blender/halyard.py reads them from here, and
// dresses them as one model with the name in the comment. The outside of a half is toward +x.

/// reach
const REACH: &[Solid] = &[
    block(110, 0, 220, 480, -150, 150),
    // What the line is laid in, and the hoops over it.
    block(15, 0, 30, 480, 150, 175),
    block(56, 120, 20, 24, 150, 250),
    block(33, 120, 66, 24, 250, 274),
    block(56, -120, 20, 24, 150, 250),
    block(33, -120, 66, 24, 250, 274),
    // Tanks along its side.
    block(250, 0, 60, 380, -80, 50),
];

/// wing
const WING: &[Solid] = &[
    block(110, 0, 220, 480, -150, 150),
    block(15, 0, 30, 480, 150, 175),
    block(56, 0, 20, 24, 150, 250),
    block(33, 0, 66, 24, 250, 274),
    // What carries the panel, and the panel.
    block(255, 0, 70, 300, -28, 28),
    block(570, 0, 560, 270, -5, 5),
];

/// yard
const YARD: &[Solid] = &[
    block(85, 0, 170, 480, -150, 150),
    // A dock is let into its side.
    block(195, 0, 50, 480, 80, 150),
    block(195, 0, 50, 480, -150, -80),
    block(195, 215, 50, 50, -80, 80),
    block(195, -215, 50, 50, -80, 80),
    block(15, 0, 30, 480, 150, 175),
    block(56, -170, 20, 24, 150, 250),
    block(33, -170, 66, 24, 250, 274),
    // A tower on its back.
    block(150, 90, 70, 110, 150, 280),
    block(150, 90, 40, 60, 280, 340),
];

/// crown
const CROWN: &[Solid] = &[
    block(95, -40, 190, 320, -130, 150),
    block(15, -40, 30, 320, 150, 175),
    block(60, 160, 120, 80, -80, 80),
    block(230, -90, 80, 140, -40, 40),
];

/// collar
const COLLAR: &[Solid] = &[block(0, -40, 700, 100, -250, 250), block(0, 50, 560, 80, -200, 200)];

/// web
const WEB: &[Solid] = &[block(0, 0, 520, 300, -20, 20)];

/// cheek
const CHEEK: &[Solid] = &[block(0, 0, 40, 300, -190, 190)];

/// trunk
const TRUNK: &[Solid] = &[block(0, 0, 100, 600, -50, 50)];

/// hub
const HUB: &[Solid] = &[
    block(0, 0, 640, 1_300, -230, 230),
    block(0, 0, 460, 1_300, 230, 320),
    block(0, 0, 460, 1_300, -320, -230),
    block(0, -120, 260, 500, 320, 460),
    block(0, 160, 300, 420, -430, -320),
];

/// rim
const RIM: &[Solid] = &[block(0, 0, 441, 240, -60, 60)];

/// spoke
const SPOKE: &[Solid] = &[block(0, 0, 70, 90, 300, 1_200)];

/// How long a pair of halves is, where the first one begins, and how many there are before the crown.
const LONG: i32 = 480;
const FIRST: i32 = 190;
/// How many pieces the arm loses one after another, from the crown to the neck. Each is a pair of halves.
pub const PAIRS: usize = 8;
/// Where the crown begins.
const TIP: i32 = FIRST + LONG * (PAIRS as i32 - 1);

/// The middle of the hub and of the ring round it.
pub const RING: i32 = -1_440;
/// How far the ring's middle line is from its axis.
const ROUND: i32 = 1_250;

/// One pair of halves, by its place from the neck.
const fn pair(name: (&'static str, &'static [Solid]), left: bool, place: i32) -> Section {
    let z = FIRST + LONG * place + LONG / 2;
    piece(name.0, name.1, [0, LEVEL, z], if left { Lies::Turned } else { Lies::AsBuilt })
}

const fn at(name: &'static str, blocks: &'static [Solid], x: i32, up: i32, z: i32, lies: Lies) -> Section {
    piece(name, blocks, [x, LEVEL + up, z], lies)
}

const A_REACH: (&str, &[Solid]) = ("reach", REACH);
const A_WING: (&str, &[Solid]) = ("wing", WING);
const A_YARD: (&str, &[Solid]) = ("yard", YARD);

/// Everything the arm and its neck are made of: first the halves of the arm, pair after pair from the crown, then
/// its end of the neck, and then what stays with the station.
pub(crate) const SECTIONS: &[Section] = &[
    at("crown", CROWN, 0, 0, TIP + 200, Lies::AsBuilt),
    at("crown_left", CROWN, 0, 0, TIP + 200, Lies::Mirrored),
    pair(A_REACH, false, 6),
    pair(A_YARD, true, 6),
    pair(A_WING, false, 5),
    pair(A_WING, true, 5),
    pair(A_YARD, false, 4),
    pair(A_REACH, true, 4),
    pair(A_REACH, false, 3),
    pair(A_REACH, true, 3),
    pair(A_WING, false, 2),
    pair(A_WING, true, 2),
    pair(A_REACH, false, 1),
    pair(A_YARD, true, 1),
    pair(A_YARD, false, 0),
    pair(A_REACH, true, 0),
    at("collar", COLLAR, 0, 0, 90, Lies::AsBuilt),
    at("web", WEB, 0, 230, -150, Lies::AsBuilt),
    at("cheek", CHEEK, 330, 0, -150, Lies::AsBuilt),
    at("web", WEB, 0, -230, -150, Lies::Rolled),
    at("cheek", CHEEK, -330, 0, -150, Lies::Rolled),
    // From here on it is the station's.
    at("web", WEB, 0, 230, -450, Lies::Turned),
    at("cheek", CHEEK, 330, 0, -450, Lies::AsBuilt),
    at("web", WEB, 0, -230, -450, Lies::Rolled),
    at("cheek", CHEEK, -330, 0, -450, Lies::Turned),
    at("trunk", TRUNK, 0, 0, -300, Lies::AsBuilt),
    at("collar", COLLAR, 0, 0, -690, Lies::Turned),
    at("hub", HUB, 0, 0, RING, Lies::AsBuilt),
];

/// The first of the four walls of the neck that are on the arm's side.
pub(crate) const WALLS: usize = 17;
/// The first of the sections that stay with the station.
pub const STAYS: usize = 21;

/// A line that a blade can be dragged along to cut through what is under it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Seam {
    pub from: Vec3Fp,
    pub to: Vec3Fp,
    /// Away from the metal that it is in.
    pub out: Vec3Fp,
}

const fn seam(from: [i32; 3], to: [i32; 3], out: [i32; 3]) -> Seam {
    Seam {
        from: Vec3Fp::ints(from[0], LEVEL + from[1], from[2]),
        to: Vec3Fp::ints(to[0], LEVEL + to[1], to[2]),
        out: Vec3Fp::ints(out[0], out[1], out[2]),
    }
}

/// Where the neck is cut through.
const CUT: i32 = -300;

/// How many of the lines are one after another, from the crown to the neck: a blade that comes to the end of one goes on
/// along the next.
pub const LEGS: usize = 11;

/// The long line, which goes down the arm's back, over its right edge and along its side to the neck, under its belly
/// back up to where it left the back, and along the rest of that. Then the four round the neck.
pub const SEAMS: [Seam; LEGS + 4] = [
    seam([0, 175, TIP + 300], [0, 175, 2_780], UP),
    seam([30, 150, 2_760], [220, 150, 2_650], UP),
    seam([220, 150, 2_650], [220, 100, 2_570], RIGHT),
    seam([220, 100, 2_570], [220, 100, 705], RIGHT),
    seam([220, 100, 705], [220, -150, 640], RIGHT),
    seam([220, -150, 640], [0, -150, 800], DOWN),
    seam([0, -150, 800], [0, -150, 2_450], DOWN),
    seam([0, -150, 2_450], [-220, -150, 2_570], DOWN),
    seam([-220, -150, 2_570], [-220, 150, 2_650], LEFT),
    seam([-220, 150, 2_650], [-30, 150, 2_540], UP),
    seam([0, 175, 2_520], [0, 175, FIRST + 10], UP),
    seam([-260, 250, CUT], [260, 250, CUT], UP),
    seam([350, 190, CUT], [350, -190, CUT], RIGHT),
    seam([260, -250, CUT], [-260, -250, CUT], DOWN),
    seam([-350, -190, CUT], [-350, 190, CUT], LEFT),
];

const UP: [i32; 3] = [0, 1, 0];
const DOWN: [i32; 3] = [0, -1, 0];
const RIGHT: [i32; 3] = [1, 0, 0];
const LEFT: [i32; 3] = [-1, 0, 0];

/// Where the mission begins: well beyond the crown, on the way to the line at full speed.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(0, LEVEL + 200, TIP + 1_200);
/// Where the other side's full mech appears.
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(0, LEVEL + 420, -260);

const BACK: u16 = 0x8000;

/// The guns, which all look down the arm.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp, u16)> {
    let mut all = Vec::new();
    let mut put = |kind, x: i32, up: i32, z: i32| all.push((kind, Vec3Fp::ints(x, LEVEL + up, z), BACK));
    // On the back of the arm, by turns left and right of the line.
    for (index, z) in (0..12).map(|index| (index, TIP + 60 - index * 275)) {
        let side = if index % 2 == 0 { 1 } else { -1 };
        let kind = [Needle, Rake, Needle, Scythe][index as usize % 4];
        // Clear of the towers.
        put(kind, side * 112, 150, z);
    }
    // On the station's side of the neck.
    for side in [-1, 1] {
        put(Needle, side * 250, 250, -660);
        put(Scythe, side * 90, 460, -1_420);
        put(Needle, side * 275, 230, -1_130);
    }
    put(Rake, 0, 250, -700);
    all
}

/// Something that stands on the arm's back: a prop by the middle of its foot, and its size.
const fn loose(kind: PropKind, at: [i32; 3], size: [i32; 3]) -> Prop {
    boxed(kind, at[0], at[2], size[0], size[2], at[1], size[1])
}

/// What stands about on the arm's back, close enough to the line to go up as the blade goes by.
fn cargo() -> Vec<Prop> {
    const DECK: i32 = LEVEL + 150;
    let mut all = Vec::new();
    for index in 0..22 {
        let z = TIP - 70 - index * 148;
        let side = if index % 2 == 0 { -1 } else { 1 };
        for row in 0..3 {
            all.push(loose(PropKind::Tank, [side * 88, DECK, z + row * 14], [10, 14, 10]));
        }
        for row in 0..2 {
            all.push(loose(PropKind::Cargo, [side * -92, DECK, z + row * 17], [8, 8, 16]));
            all.push(loose(PropKind::Cargo, [side * -92, DECK + 8, z + row * 17], [8, 8, 16]));
        }
        all.push(loose(PropKind::Mast, [side * 196, DECK, z + 40], [4, 24, 4]));
    }
    // Lit buoys on the way in.
    for index in 0..7 {
        let z = TIP + 1_150 - index * 110;
        all.extend([-1, 1].map(|side| loose(PropKind::Mast, [side * 120, LEVEL + 270 - index * 6, z], [4, 24, 4])));
    }
    all
}

/// The ring round the hub, and what holds it. None of it lies square to the world.
fn ring() -> Vec<Hulk> {
    let mut all = Vec::new();
    for index in 0..18 {
        let roll = index * 20;
        let (cos, sin) = crate::math::cos_sin((i64::from(roll) * 65_536 / 360) as u16);
        let middle = Vec3Fp::new(-sin * ROUND, fp_int(LEVEL) + cos * ROUND, fp_int(RING));
        all.push(Hulk::new("rim", RIM, middle, [0, 0, roll]));
    }
    all.extend((0..6).map(|index| Hulk::new("spoke", SPOKE, Vec3Fp::ints(0, LEVEL, RING), [0, 0, 30 + index * 60])));
    all
}

/// The place with all of the station there, or with only the arm. What can break is the same in both.
pub(crate) fn arena(adrift: bool) -> Arena {
    let blocks = SECTIONS.iter().flat_map(Section::solids).map(|solid| Prop { kind: PropKind::Section, solid });
    let mut props: Vec<Prop> = blocks.collect();
    props.extend(cargo());
    let starts = [(START, 0), (RIVAL, BACK)];
    let space = Space { edge: fp_int(300) };
    let hulks = if adrift { Vec::new() } else { ring() };
    Arena::new(fp_int(HALF), fp_int(CEILING), Vec::new(), starts).in_space(Place::Halyard, space, hulks).with_props(props)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Fp, PropState};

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
    fn every_seam_lies_on_metal_and_has_room_over_it() {
        let arena = arena(false);
        let whole = vec![PropState::default(); arena.props().len()];
        for seam in SEAMS {
            let way = seam.to - seam.from;
            for step in 1..40 {
                let at = seam.from + way.scaled(Fp::from_num(step) / 40);
                let over = at + seam.out.scaled(fp_int(60));
                let (share, _) = arena.first_touch(&whole, over, seam.out.scaled(fp_int(-70))).expect("there is metal under it");
                assert!((share * 70 - fp_int(60)).abs() < Fp::ONE, "{seam:?} at {step}: metal after {}", share * 70);
            }
        }
    }

    #[test]
    fn nothing_that_stands_there_is_in_the_metal() {
        let arena = arena(false);
        let count: usize = SECTIONS.iter().map(Section::count).sum();
        let (metal, rest) = arena.props().split_at(count);
        let into = |low: Vec3Fp, high: Vec3Fp| low.x < high.x && low.y < high.y && low.z < high.z;
        for prop in rest {
            let inside =
                metal.iter().find(|metal| into(prop.solid.min, metal.solid.max) && into(metal.solid.min, prop.solid.max));
            assert!(inside.is_none(), "{prop:?} is in {inside:?}");
        }
        for (kind, at, _) in fixtures() {
            let round = |metal: &&Prop| metal.solid.nearest(at.flat()) == at.flat();
            let stands = metal.iter().filter(round).any(|metal| metal.solid.max.y == at.y);
            let chest = at.y + fp_int(4);
            let buried = metal.iter().filter(round).any(|metal| metal.solid.max.y > chest && metal.solid.min.y < chest);
            assert!(stands && !buried, "{kind:?} at {at:?} stands: {stands}, buried: {buried}");
        }
    }
}
