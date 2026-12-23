//! A launch site in a desert, the rocket that stands there, and the ship that waits for it over the air. Only a
//! mission goes here, and it goes all the way up: from the ground, on the rocket, into open space.
//!
//! The rocket never moves. When it lifts off the ground is taken away from under it, and from then on it is all the
//! ground there is, with decks round it at three heights. Its engines press everybody down on those. When they
//! go out nothing falls any more, and the ship that is in its way is put in over it.

use crate::arena::{Arena, Place, Solid, block};
use crate::fixtures::FixtureKind::{self, Breaker, Generator, Gunship, Needle, Rake, Rocket, Scythe};
use crate::math::{Vec3Fp, fp_int};
use crate::places::gravamen::{Lies, Section, piece};
use crate::props::{self, Prop, PropKind, Stack, boxed, stack};
use crate::space::Space;

/// Where the mission is on its way up.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// The rocket is on its pad.
    Ground,
    /// It climbs, and only it is there.
    Climb,
    /// Its engines are out, and everybody floats.
    Orbit,
}

/// How far play goes to each side of the rocket, and up, in each of them.
const GROUND: (i32, i32) = (1_500, 1_150);
const CLIMB: (i32, i32) = (430, 1_260);
const ORBIT: (i32, i32) = (2_700, 2_600);

/// How high the pad is.
const PAD: i32 = 34;
/// The decks round the rocket, from below: round its boosters, over them, and round what goes on into space.
pub(crate) const DECKS: [i32; 3] = [150, 496, 714];
/// Whoever is this near its middle, to each side, is on it.
pub(crate) const ABOARD: i32 = 150;

// Each kind of section's blocks, seen from its own foot. art/blender/spaceport.py reads them from here, and
// dresses them as one model with the name in the comment.

/// booster
const BOOSTER: &[Solid] = &[
    block(0, 0, 64, 28, 52, 408),
    block(0, 0, 28, 64, 52, 408),
    block(0, 0, 48, 48, 52, 408),
    block(0, 0, 40, 40, 408, 446),
    block(0, 0, 18, 18, 446, 474),
];

/// skirt
const SKIRT: &[Solid] = &[
    block(0, 100, 210, 90, 138, 150),
    block(0, -100, 210, 90, 138, 150),
    block(100, 0, 90, 110, 138, 150),
    block(-100, 0, 90, 110, 138, 150),
    block(124, 76, 38, 42, 138, 150),
    block(-124, 76, 38, 42, 138, 150),
    block(124, -76, 38, 42, 138, 150),
    block(-124, -76, 38, 42, 138, 150),
    // Cover on it, on each side.
    block(0, 128, 34, 8, 150, 162),
    block(0, -128, 34, 8, 150, 162),
    block(128, 0, 8, 34, 150, 162),
    block(-128, 0, 8, 34, 150, 162),
];

/// core
const CORE: &[Solid] = &[
    block(0, 0, 110, 46, 48, 568),
    block(0, 0, 46, 110, 48, 568),
    block(0, 0, 84, 84, 48, 568),
    // The deck over the boosters.
    block(0, 0, 230, 110, 482, 496),
    block(0, 0, 110, 230, 482, 496),
    block(0, 0, 178, 178, 482, 496),
    block(0, 100, 30, 8, 496, 508),
    block(0, -100, 30, 8, 496, 508),
    block(100, 0, 8, 30, 496, 508),
    block(-100, 0, 8, 30, 496, 508),
];

/// upper
const UPPER: &[Solid] = &[
    block(0, 0, 90, 38, 568, 880),
    block(0, 0, 38, 90, 568, 880),
    block(0, 0, 70, 70, 568, 880),
    // Its own deck.
    block(0, 0, 210, 100, 700, 714),
    block(0, 0, 100, 210, 700, 714),
    block(0, 0, 162, 162, 700, 714),
    // What it carries.
    block(0, 0, 112, 48, 880, 1_010),
    block(0, 0, 48, 112, 880, 1_010),
    block(0, 0, 86, 86, 880, 1_010),
    block(0, 0, 66, 66, 1_010, 1_056),
    block(0, 0, 28, 28, 1_056, 1_092),
];

/// arm
const ARM: &[Solid] = &[block(-109, 0, 106, 20, 0, 16)];

/// bow
const BOW: &[Solid] = &[
    block(120, 0, 560, 240, -90, 100),
    block(-250, 0, 180, 170, -60, 70),
    block(180, 0, 300, 160, 100, 160),
    block(150, 0, 360, 150, -150, -90),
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

/// The edge of the basin that all of this lies in. The cliffs are drawn over these, a little uneven.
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

/// Where the mission begins: on the far side of the rocket from where the attack comes, to see all of it.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(150, 0, 640);
/// Where the other side's full mech appears: in front of its ship.
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(0, SHIP[1] - 260, SHIP[2] + 420);

/// The way each of the siege guns comes in, from and to.
pub(crate) const TRACKS: [(Vec3Fp, Vec3Fp); 3] = [
    (Vec3Fp::ints(-520, 0, -1_460), Vec3Fp::ints(-420, 0, -760)),
    (Vec3Fp::ints(520, 0, -1_460), Vec3Fp::ints(500, 0, -800)),
    (Vec3Fp::ints(20, 0, -1_480), Vec3Fp::ints(40, 0, -940)),
];

/// How many of the fixtures come before the ship's: what stands for the rocket, the siege guns and the gunships.
pub(crate) const GUNSHIPS: usize = 4;

const AHEAD: u16 = 0;
const BACK: u16 = 0x8000;

/// The rocket as something to shoot at, by where on it: low for whoever stands on the ground, and higher up for whoever
/// flies. Then the guns that come for it, and then the ship's.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp, u16)> {
    let mut all: Vec<_> = [96, 420, 790].map(|y| (Rocket, Vec3Fp::ints(0, y, 0), AHEAD)).to_vec();
    all.extend(TRACKS.map(|(from, _)| (Breaker, from, BACK)));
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
        Stage::Climb => CLIMB,
        Stage::Orbit => ORBIT,
    };
    // Where each side's light mechs come from.
    let from = match stage {
        Stage::Ground => [(Vec3Fp::ints(0, 0, -420), AHEAD), (Vec3Fp::ints(0, 0, -940), BACK)],
        Stage::Climb => [(Vec3Fp::ints(0, 200, 0), AHEAD), (Vec3Fp::ints(0, 420, -330), BACK)],
        Stage::Orbit => [(Vec3Fp::ints(0, 900, 300), AHEAD), (Vec3Fp::ints(0, SHIP[1] - 220, SHIP[2] + 200), BACK)],
    };
    let solids = if stage == Stage::Ground { SITE.iter().chain(MESAS).copied().collect() } else { Vec::new() };
    let arena = Arena::new(fp_int(half), fp_int(ceiling), solids, from).in_place(Place::Spaceport);
    let arena = match stage {
        Stage::Ground => arena,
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
