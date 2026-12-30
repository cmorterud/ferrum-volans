//! A launch site in a desert, the rocket that stands there, and the ship that waits for it over the air. Only a
//! mission goes here, and it goes all the way up: from the ground, on the rocket, into open space.
//!
//! The rocket never moves. When it lifts off the ground is taken away from under it, and from then on it is all the
//! ground there is, with decks round it at three heights. Its engines press everybody down on those. When they
//! go out nothing falls any more, and the ship that is in its way is put in over it.

use crate::arena::{Arena, Place, Solid, block};
use crate::fixtures::FixtureKind::{self, Breaker, Generator, Gunship, Needle, Raider, Rake, Rocket, Scythe};
use crate::math::{Vec3Fp, fp_int};
use crate::places::gravamen::{Lies, Section, piece};
use crate::props::{self, Prop, PropKind, Stack, boxed, stack};
use crate::space::Space;

/// Where the mission is on its way up.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// The rocket is on its pad.
    Ground,
    /// It has left, and the player is still behind it. The ground sinks.
    Chase,
    /// It climbs, and only it is there.
    Climb,
    /// Its engines are out, and everybody floats.
    Orbit,
}

/// How far play goes to each side of the rocket, and up, in each of them.
const GROUND: (i32, i32) = (1_500, 1_150);
const CHASE: (i32, i32) = (1_700, 1_260);
const CLIMB: (i32, i32) = (430, 1_260);
const ORBIT: (i32, i32) = (2_700, 2_600);

/// How high the pad is.
const PAD: i32 = 34;
/// The decks round the rocket, from below: round its boosters, over them, and round what goes on into space.
pub const DECKS: [i32; 3] = [150, 496, 714];
/// Whoever is this near its middle, to each side, is on it.
pub(crate) const ABOARD: i32 = 150;

// Each kind of section's blocks, seen from its own foot. art/blender/spaceport.py reads them from here, and
// dresses them as one model with the name in the comment.

/// booster
const BOOSTER: &[Solid] = &[
    block(0, 0, 64, 26, 52, 408),
    block(0, 0, 26, 64, 52, 408),
    block(0, 0, 48, 48, 52, 408),
    // Its nose.
    block(0, 0, 60, 24, 408, 424),
    block(0, 0, 24, 60, 408, 424),
    block(0, 0, 46, 46, 408, 424),
    block(0, 0, 50, 20, 424, 440),
    block(0, 0, 20, 50, 424, 440),
    block(0, 0, 38, 38, 424, 440),
    block(0, 0, 34, 14, 440, 454),
    block(0, 0, 14, 34, 440, 454),
    block(0, 0, 26, 26, 440, 454),
    block(0, 0, 12, 12, 454, 474),
];

/// skirt
const SKIRT: &[Solid] = &[
    // Eight sides, in steps that nobody's feet notice. It is drawn as one plate, and goes round what stands on it.
    block(0, 0, 290, 210, 138, 150),
    block(0, 0, 276, 224, 138, 150),
    block(0, 0, 264, 236, 138, 150),
    block(0, 0, 250, 250, 138, 150),
    block(0, 0, 236, 264, 138, 150),
    block(0, 0, 224, 276, 138, 150),
    block(0, 0, 210, 290, 138, 150),
    // The longest struts between the boosters.
    block(78, 0, 4, 92, 224, 228),
    block(-78, 0, 4, 92, 224, 228),
    block(0, 78, 92, 4, 224, 228),
    block(0, -78, 92, 4, 224, 228),
    block(78, 0, 4, 92, 334, 338),
    block(-78, 0, 4, 92, 334, 338),
    block(0, 78, 92, 4, 334, 338),
    block(0, -78, 92, 4, 334, 338),
    // Cover on it, on each side. These are the last.
    block(0, 128, 34, 8, 150, 162),
    block(0, -128, 34, 8, 150, 162),
    block(128, 0, 8, 34, 150, 162),
    block(-128, 0, 8, 34, 150, 162),
];

/// core
const CORE: &[Solid] = &[
    block(0, 0, 110, 46, 48, 528),
    block(0, 0, 46, 110, 48, 528),
    block(0, 0, 84, 84, 48, 528),
    // Where it narrows to what stands on it.
    block(0, 0, 106, 44, 528, 545),
    block(0, 0, 44, 106, 528, 545),
    block(0, 0, 80, 80, 528, 545),
    block(0, 0, 102, 42, 545, 562),
    block(0, 0, 42, 102, 545, 562),
    block(0, 0, 78, 78, 545, 562),
    block(0, 0, 96, 40, 562, 568),
    block(0, 0, 40, 96, 562, 568),
    block(0, 0, 72, 72, 562, 568),
    // The deck over the boosters.
    block(0, 0, 230, 178, 482, 496),
    block(0, 0, 218, 190, 482, 496),
    block(0, 0, 204, 204, 482, 496),
    block(0, 0, 190, 218, 482, 496),
    block(0, 0, 178, 230, 482, 496),
    block(0, 100, 30, 8, 496, 508),
    block(0, -100, 30, 8, 496, 508),
    block(100, 0, 8, 30, 496, 508),
    block(-100, 0, 8, 30, 496, 508),
];

/// upper
const UPPER: &[Solid] = &[
    block(0, 0, 90, 36, 568, 880),
    block(0, 0, 36, 90, 568, 880),
    block(0, 0, 68, 68, 568, 880),
    // Its own deck.
    block(0, 0, 210, 162, 700, 714),
    block(0, 0, 198, 174, 700, 714),
    block(0, 0, 186, 186, 700, 714),
    block(0, 0, 174, 198, 700, 714),
    block(0, 0, 162, 210, 700, 714),
    // What it carries, and its nose.
    block(0, 0, 112, 46, 880, 1_010),
    block(0, 0, 46, 112, 880, 1_010),
    block(0, 0, 86, 86, 880, 1_010),
    block(0, 0, 102, 42, 1_010, 1_022),
    block(0, 0, 42, 102, 1_010, 1_022),
    block(0, 0, 78, 78, 1_010, 1_022),
    block(0, 0, 94, 38, 1_022, 1_036),
    block(0, 0, 38, 94, 1_022, 1_036),
    block(0, 0, 72, 72, 1_022, 1_036),
    block(0, 0, 82, 34, 1_036, 1_047),
    block(0, 0, 34, 82, 1_036, 1_047),
    block(0, 0, 62, 62, 1_036, 1_047),
    block(0, 0, 70, 28, 1_047, 1_058),
    block(0, 0, 28, 70, 1_047, 1_058),
    block(0, 0, 52, 52, 1_047, 1_058),
    block(0, 0, 56, 22, 1_058, 1_067),
    block(0, 0, 22, 56, 1_058, 1_067),
    block(0, 0, 42, 42, 1_058, 1_067),
    block(0, 0, 42, 16, 1_067, 1_076),
    block(0, 0, 16, 42, 1_067, 1_076),
    block(0, 0, 32, 32, 1_067, 1_076),
    block(0, 0, 18, 18, 1_076, 1_092),
];

/// arm
const ARM: &[Solid] = &[block(-109, 0, 106, 20, 0, 16)];

/// bow
const BOW: &[Solid] = &[
    block(120, 0, 560, 240, -90, 100),
    block(-250, 0, 180, 170, -60, 70),
    block(180, 0, 300, 160, 100, 160),
    block(150, 0, 360, 150, -150, -90),
    // The ram at its front end and the guns on that, which the script draws by itself.
    block(-353, 0, 26, 152, -57, 57),
    block(-379, 0, 26, 130, -48, 48),
    block(-404, 0, 24, 84, -30, 30),
    block(-428, 0, 24, 36, -17, 17),
    block(-381, 40, 86, 14, 67, 81),
    block(-381, -40, 86, 14, 67, 81),
];

/// waist
const WAIST: &[Solid] = &[
    block(0, 0, 620, 300, -120, 120),
    block(0, -30, 480, 190, 120, 200),
    // Ledges for its power cells, on the side that looks at the rocket.
    block(0, 185, 200, 70, -60, -30),
    block(0, 0, 420, 200, -190, -120),
];

/// tail
const TAIL: &[Solid] = &[
    block(-60, 0, 560, 280, -130, 130),
    block(-110, 0, 260, 180, 130, 260),
    block(-90, 0, 120, 110, 260, 340),
    block(270, 90, 100, 90, -90, 90),
    block(270, -90, 100, 90, -90, 90),
    block(-40, 0, 300, 440, -30, 10),
    // Its engines, which the script draws by itself.
    block(348, 90, 60, 70, -84, 84),
    block(348, -90, 60, 70, -84, 84),
];

/// What every section is of, and so when it goes and comes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Of {
    /// The arms that hold the rocket on its pad.
    Tower,
    /// Its boosters, and the deck round them.
    Boosters,
    Core,
    Upper,
    /// The ship in its way.
    Ship,
}

impl Of {
    pub(crate) fn section(section: &Section) -> Self {
        match section.name {
            "arm" => Self::Tower,
            "booster" | "skirt" => Self::Boosters,
            "core" => Self::Core,
            "upper" => Self::Upper,
            _ => Self::Ship,
        }
    }
}

/// The middle of the ship.
const SHIP: [i32; 3] = [0, 1_560, -1_750];

const fn of_ship(name: &'static str, blocks: &'static [Solid], x: i32) -> Section {
    piece(name, blocks, [SHIP[0] + x, SHIP[1], SHIP[2]], Lies::AsBuilt)
}

pub(crate) const SECTIONS: &[Section] = &[
    piece("arm", ARM, [0, 206, 0], Lies::AsBuilt),
    piece("arm", ARM, [0, 520, 0], Lies::AsBuilt),
    piece("arm", ARM, [0, 760, 0], Lies::AsBuilt),
    piece("booster", BOOSTER, [78, 0, 78], Lies::AsBuilt),
    piece("booster", BOOSTER, [-78, 0, 78], Lies::AsBuilt),
    piece("booster", BOOSTER, [78, 0, -78], Lies::AsBuilt),
    piece("booster", BOOSTER, [-78, 0, -78], Lies::AsBuilt),
    piece("skirt", SKIRT, [0, 0, 0], Lies::AsBuilt),
    piece("core", CORE, [0, 0, 0], Lies::AsBuilt),
    piece("upper", UPPER, [0, 0, 0], Lies::AsBuilt),
    of_ship("bow", BOW, -720),
    of_ship("waist", WAIST, -10),
    of_ship("tail", TAIL, 640),
];

/// What art/blender/spaceport.py makes a model for, by its size.
const SITE: &[Solid] = &[
    // The pad, with a trench for the fire through the middle of it, and ramps up to it.
    block(136, 0, 152, 440, 0, PAD),
    block(-136, 0, 152, 440, 0, PAD),
    block(136, 250, 152, 60, 0, 17),
    block(-136, 250, 152, 60, 0, 17),
    block(136, -250, 152, 60, 0, 17),
    block(-136, -250, 152, 60, 0, 17),
    // The tower that serves the rocket.
    block(-190, 0, 56, 56, PAD, 850),
    // Masts that take the lightning.
    block(330, 330, 26, 26, 0, 660),
    block(-330, 330, 26, 26, 0, 660),
    block(330, -330, 26, 26, 0, 660),
    block(-330, -330, 26, 26, 0, 660),
    // The hall that it was built in.
    block(-900, 760, 360, 300, 0, 560),
    block(-640, 700, 120, 180, 0, 150),
    // Stores, control and quarters.
    block(520, 640, 180, 90, 0, 60),
    block(760, 560, 120, 120, 0, 96),
    block(900, 760, 90, 180, 0, 44),
    block(560, 860, 180, 90, 0, 60),
    block(-560, 300, 100, 60, 0, 40),
    block(620, 240, 100, 60, 0, 40),
    block(-620, -260, 100, 60, 0, 40),
    block(560, -340, 100, 60, 0, 40),
    // Floodlights.
    block(230, 420, 14, 14, 0, 110),
    block(-230, 420, 14, 14, 0, 110),
    block(430, 60, 14, 14, 0, 110),
    block(-430, -60, 14, 14, 0, 110),
    block(230, -440, 14, 14, 0, 110),
    block(-230, -440, 14, 14, 0, 110),
    // Walls against the blast, out in front, to fight behind.
    block(-120, -640, 90, 12, 0, 22),
    block(150, -700, 90, 12, 0, 22),
    block(-400, -620, 90, 12, 0, 22),
    block(420, -640, 90, 12, 0, 22),
    block(-260, -860, 90, 12, 0, 22),
    block(300, -900, 90, 12, 0, 22),
];

/// What holds the rocket down, and what it stands on: drawn as the one model called clamps.
const CLAMPS: &[Solid] = &[
    // What throws the fire to both sides of the trench, in steps.
    block(0, 0, 120, 160, 0, 6),
    block(0, 0, 120, 100, 6, 12),
    block(0, 0, 120, 62, 12, 18),
    block(0, 0, 120, 34, 18, 24),
    block(0, 0, 120, 10, 24, 29),
    // Beams over the trench.
    block(0, 128, 120, 10, 27, 40),
    block(0, 40, 120, 10, 27, 40),
    block(0, -40, 120, 10, 27, 40),
    block(0, -128, 120, 10, 27, 40),
];

/// Four claws round the foot of each booster, and the post under it.
fn claws() -> impl Iterator<Item = Solid> {
    let feet = [(78, 78), (-78, 78), (78, -78), (-78, -78)];
    let around = [(26, 26), (-26, 26), (26, -26), (-26, -26)];
    feet.into_iter().flat_map(move |(x, z)| {
        let claw = move |(dx, dz): (i32, i32)| block(x + dx, z + dz, 14, 14, PAD, 76);
        around.into_iter().map(claw).chain([block(x, z, 26, 26, PAD, 52)])
    })
}

/// The edge of the basin that all of this lies in. The cliffs are drawn in these, a little uneven, and further in the
/// higher they are: see [`cliffs`].
const MESAS: &[Solid] = &[
    block(-1_380, -1_060, 240, 520, 0, 250),
    block(-1_400, 60, 200, 900, 0, 330),
    block(1_390, -700, 220, 760, 0, 290),
    block(1_400, 420, 200, 820, 0, 360),
    block(-760, 1_400, 980, 200, 0, 300),
    block(660, 1_410, 1_100, 180, 0, 240),
    block(-980, -1_410, 560, 180, 0, 210),
    block(1_000, -1_400, 560, 200, 0, 270),
];

/// What stands in the way of one of them: steps that are as far in as its slope and its cliffs are drawn. The first is as
/// large as it is, and the last as high.
fn cliffs(mesa: &Solid) -> impl Iterator<Item = Solid> {
    /// How much of its height each step has, and how far in it is.
    const STEPS: [(i32, i32); 6] = [(4, 0), (14, 8), (24, 17), (40, 34), (70, 46), (100, 56)];
    let Solid { min, max } = *mesa;
    STEPS.into_iter().scan(min.y, move |low, (share, inward)| {
        let inward = fp_int(inward);
        let top = max.y / 100 * share;
        let step = Solid {
            min: Vec3Fp::new(min.x + inward, *low, min.z + inward),
            max: Vec3Fp::new(max.x - inward, top, max.z - inward),
        };
        *low = top;
        Some(step)
    })
}

const STACKS: &[Stack] = &[
    stack(-300, 190, true, (2, 2, 2)),
    stack(300, 170, false, (2, 1, 3)),
    stack(320, -150, true, (2, 2, 2)),
    stack(-320, -190, false, (2, 1, 2)),
    stack(60, -560, true, (3, 1, 2)),
    stack(-560, -520, false, (2, 2, 2)),
    stack(600, -560, false, (2, 1, 3)),
    stack(420, 460, true, (3, 1, 2)),
    stack(-420, 520, false, (2, 2, 3)),
];

const LOOSE: &[Prop] = &[
    tank(470, 210),
    tank(486, 210),
    tank(470, 226),
    tank(486, 226),
    tank(-470, -190),
    tank(-486, -190),
    tank(-470, -206),
    tank(480, -260),
    tank(496, -260),
    tank(-440, 240),
    tank(-456, 240),
    tank(-200, -560),
    tank(-216, -560),
    tank(230, -580),
];

const fn tank(x: i32, z: i32) -> Prop {
    boxed(PropKind::Tank, x, z, 10, 10, 0, 14)
}

/// Where the mission begins: in front of the pad, with the rocket behind and the desert that they come from ahead.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(70, 0, -350);
/// Where the other side's full mech appears: in front of its ship.
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(0, SHIP[1] - 260, SHIP[2] + 420);

/// Inside the ship, over the gate that it takes rockets in through. Whoever leaves it comes from there.
pub(crate) const GATE: Vec3Fp = Vec3Fp::ints(SHIP[0], SHIP[1] - 100, SHIP[2]);

/// The way each of the siege guns comes in, from and to.
pub(crate) const TRACKS: [(Vec3Fp, Vec3Fp); 2] =
    [(Vec3Fp::ints(-330, 0, -1_260), Vec3Fp::ints(-300, 0, -960)), (Vec3Fp::ints(420, 0, -1_300), Vec3Fp::ints(380, 0, -1_010))];

/// Where the one hangs that shows the ship in space the way to the rocket.
pub(crate) const SPOTTER: Vec3Fp = Vec3Fp::ints(690, 250, -760);

/// How many raiders come over the desert, and how many gunships on the way up.
pub(crate) const RAIDERS: usize = 4;
pub(crate) const GUNSHIPS: usize = 4;

const AHEAD: u16 = 0;
const BACK: u16 = 0x8000;

/// The rocket as something to shoot at, by where on it: low for whoever stands on the ground, and higher up for whoever
/// flies. Then the guns that come for it, and then the ship's.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp, u16)> {
    let mut all: Vec<_> = [96, 420, 790].map(|y| (Rocket, Vec3Fp::ints(0, y, 0), AHEAD)).to_vec();
    all.extend(TRACKS.map(|(from, _)| (Breaker, from, BACK)));
    all.extend([(Raider, Vec3Fp::ints(0, -200, 0), AHEAD); RAIDERS]);
    all.push((FixtureKind::Spotter, Vec3Fp::ints(0, -200, 0), AHEAD));
    all.extend([(Gunship, Vec3Fp::ints(0, -200, 0), AHEAD); GUNSHIPS]);
    let mut put = |kind, x, y, z| all.push((kind, Vec3Fp::ints(SHIP[0] + x, SHIP[1] + y, SHIP[2] + z), BACK));
    put(Generator, -1_010, 70, 40);
    put(Generator, -10, -30, 184);
    put(Generator, 640, 10, 170);
    put(Breaker, -330, 120, 60);
    put(Needle, -900, 70, 40);
    put(Rake, -560, 160, 40);
    put(Scythe, 60, 200, 30);
    put(Needle, 200, 120, 110);
    put(Rake, 420, 130, 100);
    put(Scythe, 600, 260, 60);
    put(Needle, 760, 130, 90);
    all
}

/// The place as it is at one stage of the way. What can break is the same in all of them, in the same order.
pub(crate) fn arena(stage: Stage) -> Arena {
    let blocks = SECTIONS.iter().flat_map(Section::solids).map(|solid| Prop { kind: PropKind::Section, solid });
    let mut props: Vec<Prop> = blocks.collect();
    props.extend(props::one_side(STACKS, LOOSE));
    let (half, ceiling) = match stage {
        Stage::Ground => GROUND,
        Stage::Chase => CHASE,
        Stage::Climb => CLIMB,
        Stage::Orbit => ORBIT,
    };
    // Where each side's light mechs come from.
    let from = match stage {
        Stage::Ground => [(Vec3Fp::ints(0, 0, -420), AHEAD), (Vec3Fp::ints(0, 0, -940), BACK)],
        Stage::Chase | Stage::Climb => [(Vec3Fp::ints(0, 200, 0), AHEAD), (Vec3Fp::ints(0, 420, -330), BACK)],
        Stage::Orbit => [(Vec3Fp::ints(0, 900, 300), AHEAD), (Vec3Fp::ints(0, SHIP[1] - 220, SHIP[2] + 200), BACK)],
    };
    let ground = || SITE.iter().copied().chain(MESAS.iter().flat_map(cliffs)).chain(CLAMPS.iter().copied()).chain(claws());
    let solids = if stage == Stage::Ground { ground().collect() } else { Vec::new() };
    let arena = Arena::new(fp_int(half), fp_int(ceiling), solids, from).in_place(Place::Spaceport);
    let arena = match stage {
        Stage::Ground => arena,
        // Further down than the ground ever is before it is caught or lost.
        Stage::Chase => arena.with_floor(fp_int(-30_000)),
        // There is nothing under it but its fire.
        Stage::Climb => arena.with_floor(fp_int(-900)),
        Stage::Orbit => arena.in_space(Place::Spaceport, Space { edge: fp_int(300) }, Vec::new()),
    };
    arena.with_props(props)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Loadout, MissionKind, Tuning, World};

    /// The decks are drawn as squares with their corners cut off, so many metres to each side and with so much cut off:
    /// `gallery` in art/blender/spaceport.py.
    #[test]
    fn a_deck_holds_whoever_stands_anywhere_on_it() {
        let arena = arena(Stage::Climb);
        let whole = vec![crate::PropState::default(); arena.props().len()];
        for (deck, (half, corner)) in DECKS.into_iter().zip([(145, 40), (115, 26), (105, 24)]) {
            for (x, z) in (-half..=half).flat_map(|x| (-half..=half).map(move |z| (x, z))) {
                if i32::abs(x) + i32::abs(z) > 2 * half - corner {
                    continue;
                }
                let at = Vec3Fp::ints(x, 0, z).flat();
                let holds = |solid: &Solid| solid.max.y >= deck && solid.min.y < deck && solid.under(at, crate::mech::RADIUS);
                assert!(arena.standing(&whole).any(|(solid, _)| holds(solid)), "nothing at {x}, {z} on the deck at {deck}");
            }
        }
    }

    /// The fire goes out over a slope, and claws hold the boosters. All of that is drawn, so nobody may walk through it.
    #[test]
    fn what_the_rocket_stands_on_is_in_the_way() {
        let arena = arena(Stage::Ground);
        let inside = |x, y, z| {
            let at = Vec3Fp::ints(x, y, z);
            arena.solids.iter().any(|solid| solid.closest(at) == at)
        };
        for side in [1, -1] {
            assert!(inside(0, 3, 70 * side) && inside(40, 10, 40 * side) && inside(-40, 20, 12 * side), "the slope");
            assert!(inside(0, 34, 40 * side) && inside(0, 34, 128 * side), "the beams over the trench");
            assert!(inside(104, 60, 104 * side) && inside(-104, 60, 52 * side), "the claws");
            assert!(!inside(0, 10, 100 * side) && !inside(130, 60, 78 * side), "there is room beside it");
        }
    }

    #[test]
    fn nothing_that_has_to_go_is_shut_in() {
        let mut world = World::for_mission(MissionKind::Liftoff, Tuning::default(), Loadout::default(), Loadout::default());
        world.arena = std::sync::Arc::new(arena(Stage::Orbit));
        world.set_ship(false);
        let on_the_ship = world.fixtures().iter().filter(|fixture| fixture.position.z < -1_500 && fixture.position.y > 1_000);
        let mut seen = 0;
        for fixture in on_the_ship {
            let at = fixture.muzzle();
            let ways = [[0, 60, 220], [160, 60, 160], [-160, 60, 160]].map(|[x, y, z]| at + Vec3Fp::ints(x, y, z));
            let open = ways.iter().filter(|from| world.arena.in_sight(&world.props, **from, at)).count();
            assert!(open >= 2, "{:?} at {at:?} is seen from {open}", fixture.kind);
            seen += 1;
        }
        assert_eq!(seen, 11);
    }
}
