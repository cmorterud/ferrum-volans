//! A glacier in the long dusk of a cold world, split from side to side by a crevasse 56 m deep.
//!
//! The two sides start on either side of it. There are firm bridges of ice across, and thin ice over
//! much of the rest, which gives way under a mech that stops on it. Beside each start is a frozen lake
//! with nothing under it but the dark, and one spire in the middle that holds. Down in the crevasses a mech is
//! out of sight and out of most locks. Every mech climbs out of one with its thrusters, up through thin ice too.

use crate::arena::{Arena, Place, Solid, block};
use crate::math::{Fp, Vec3Fp, fp_int};
use crate::props::{self, Prop, PropKind, Stack, boxed, stack};

/// The bottom of the crevasses.
const DEEP: i32 = -56;
/// How thick a bridge is, and thin ice.
const BRIDGE: i32 = -14;
const THIN: i32 = -3;

/// Where there is no ground, seen from above: from x to x and from z to z. All on a grid of 10 m.
#[derive(Copy, Clone, Debug)]
struct Gap {
    x: (i32, i32),
    z: (i32, i32),
}

const fn gap(x0: i32, x1: i32, z0: i32, z1: i32) -> Gap {
    Gap { x: (x0, x1), z: (z0, z1) }
}

/// The widest part of the great crevasse, in the middle. It is its own twin.
const WELL: Gap = gap(-80, 80, -60, 60);

const GAPS: &[Gap] = &[
    // The great crevasse, on to the edge.
    gap(80, 260, -60, 20),
    gap(240, 430, -110, -20),
    gap(410, 610, -80, 10),
    gap(590, 800, -40, 50),
    gap(780, 1000, -10, 90),
    // The lake, round the one place in it that holds.
    gap(-440, -240, 150, 230),
    gap(-440, -360, 230, 270),
    gap(-320, -240, 230, 270),
    gap(-440, -240, 270, 350),
    // A crack across the way to the right of the start.
    gap(110, 210, 190, 240),
    gap(190, 310, 220, 280),
    gap(290, 420, 260, 320),
    // And further out.
    gap(-120, 200, 660, 710),
    gap(700, 760, 300, 600),
    gap(-800, -740, 250, 560),
];

/// Thin ice over part of a gap, in so many plates along x and z.
struct Lid {
    over: Gap,
    plates: (i32, i32),
}

const fn lid(over: Gap, plates: (i32, i32)) -> Lid {
    Lid { over, plates }
}

const LIDS: &[Lid] = &[
    lid(gap(80, 260, -60, 20), (4, 2)),
    lid(gap(430, 590, -80, 10), (4, 2)),
    lid(gap(-440, -240, 150, 230), (5, 2)),
    lid(gap(-440, -360, 230, 270), (2, 1)),
    lid(gap(-320, -240, 230, 270), (2, 1)),
    lid(gap(-440, -240, 270, 350), (5, 2)),
    lid(gap(110, 190, 190, 240), (2, 1)),
    lid(gap(310, 420, 260, 320), (2, 1)),
    lid(gap(-120, -40, 660, 710), (2, 1)),
    lid(gap(120, 200, 660, 710), (2, 1)),
    lid(gap(700, 760, 420, 480), (1, 2)),
    lid(gap(-800, -740, 300, 360), (1, 2)),
];

/// Firm ways across.
const BRIDGES: &[Solid] = &[
    block(340, -65, 30, 90, BRIDGE, 0),
    block(700, 5, 30, 90, BRIDGE, 0),
    block(250, 250, 24, 60, BRIDGE, 0),
    block(730, 530, 60, 24, BRIDGE, 0),
    block(-770, 460, 60, 24, BRIDGE, 0),
];

/// Towers and blocks of ice that stand on the ground.
const ICE: &[Solid] = &[
    // An arch in front of the well, to fly through or stand on.
    block(-95, 100, 50, 44, 0, 112),
    block(95, 100, 50, 44, 0, 112),
    block(-68, 100, 64, 40, 112, 142),
    block(68, 100, 64, 40, 112, 142),
    block(0, 100, 124, 34, 128, 164),
    // The spire in the lake.
    block(-340, 250, 36, 36, 0, 128),
    // Cover between the start and the well.
    block(50, 270, 44, 30, 0, 18),
    block(-60, 200, 50, 28, 0, 14),
    block(64, 330, 36, 26, 0, 12),
    block(-60, 350, 30, 40, 0, 20),
    block(-170, 270, 60, 50, 0, 46),
    block(-170, 150, 60, 60, 0, 64),
    block(230, 110, 60, 40, 0, 40),
    block(330, 150, 60, 50, 0, 30),
    // Up to a place that looks over the crack, by steps.
    block(330, 410, 70, 60, 0, 38),
    block(250, 370, 90, 60, 0, 70),
    block(470, 390, 60, 50, 0, 60),
    block(500, 300, 110, 110, 0, 120),
    block(505, 290, 70, 70, 120, 166),
    block(420, 180, 60, 60, 0, 52),
    block(590, 200, 80, 90, 0, 90),
    block(520, 80, 90, 60, 0, 60),
    // The far shore of the lake.
    block(-520, 220, 80, 110, 0, 130),
    block(-528, 214, 50, 64, 130, 182),
    block(-500, 330, 50, 60, 0, 70),
    block(-340, 420, 120, 70, 0, 88),
    block(-316, 424, 60, 50, 88, 126),
    block(-420, 430, 50, 60, 0, 44),
    block(-180, 520, 70, 50, 0, 56),
    block(160, 540, 80, 60, 0, 64),
    // Further out they are as high as towers, with room to launch between.
    block(620, 440, 100, 120, 0, 190),
    block(628, 430, 60, 80, 190, 240),
    block(570, 480, 50, 60, 0, 84),
    block(850, 250, 120, 180, 0, 250),
    block(860, 240, 80, 110, 250, 318),
    block(850, 480, 110, 140, 0, 170),
    block(880, 760, 160, 170, 0, 290),
    block(800, 700, 60, 90, 0, 140),
    block(640, 720, 140, 110, 0, 130),
    block(420, 640, 110, 90, 0, 104),
    block(420, 840, 150, 90, 0, 180),
    block(180, 850, 140, 80, 0, 84),
    block(-140, 800, 130, 90, 0, 120),
    block(-380, 700, 150, 120, 0, 210),
    block(-388, 706, 90, 80, 210, 262),
    block(-300, 660, 50, 60, 0, 96),
    block(-560, 560, 90, 90, 0, 110),
    block(-640, 400, 80, 100, 0, 150),
    block(-880, 420, 110, 220, 0, 230),
    block(-850, 720, 140, 130, 0, 296),
    block(-620, 820, 150, 110, 0, 160),
    block(-880, 160, 120, 100, 0, 110),
    block(-680, 150, 90, 70, 0, 74),
];

const STACKS: &[Stack] = &[
    // An expedition's stores, some of them left on the thin ice.
    stack(-90, 410, false, (2, 1, 2)),
    stack(90, 410, true, (2, 1, 2)),
    stack(20, 200, true, (2, 1, 1)),
    stack(-300, 190, true, (2, 2, 2)),
    stack(-400, 310, false, (2, 1, 2)),
    stack(150, 215, true, (2, 1, 2)),
    stack(490, 170, false, (3, 1, 2)),
    stack(380, 490, true, (3, 1, 3)),
    stack(-560, 440, false, (3, 1, 3)),
    stack(-240, 590, true, (2, 1, 2)),
    stack(300, 750, true, (3, 1, 2)),
    stack(680, 180, false, (3, 1, 3)),
];

const LOOSE: &[Prop] = &[
    // Fuel. A tank that goes up on the ice takes the ice along.
    boxed(PropKind::Tank, -384, 170, 10, 10, 0, 14),
    boxed(PropKind::Tank, -368, 180, 10, 10, 0, 14),
    boxed(PropKind::Tank, 120, 232, 10, 10, 0, 14),
    boxed(PropKind::Tank, 440, 120, 10, 10, 0, 14),
    boxed(PropKind::Tank, 456, 128, 10, 10, 0, 14),
    boxed(PropKind::Tank, -204, 420, 10, 10, 0, 14),
    boxed(PropKind::Tank, -218, 430, 10, 10, 0, 14),
    boxed(PropKind::Tank, 540, 560, 10, 10, 0, 14),
    boxed(PropKind::Tank, 556, 568, 10, 10, 0, 14),
    boxed(PropKind::Tank, -460, 590, 10, 10, 0, 14),
    boxed(PropKind::Tank, 60, 590, 10, 10, 0, 14),
    boxed(PropKind::Tank, 74, 602, 10, 10, 0, 14),
    // Needles of ice.
    boxed(PropKind::Mast, -30, 260, 4, 4, 0, 40),
    boxed(PropKind::Mast, 30, 160, 4, 4, 0, 44),
    boxed(PropKind::Mast, 110, 300, 4, 4, 0, 36),
    boxed(PropKind::Mast, -120, 330, 4, 4, 0, 46),
    boxed(PropKind::Mast, 60, 520, 4, 4, 0, 38),
    boxed(PropKind::Mast, -70, 540, 4, 4, 0, 44),
    boxed(PropKind::Mast, 370, 210, 4, 4, 0, 42),
    boxed(PropKind::Mast, 340, 560, 4, 4, 0, 46),
    boxed(PropKind::Mast, -450, 130, 4, 4, 0, 40),
    boxed(PropKind::Mast, -540, 660, 4, 4, 0, 46),
    boxed(PropKind::Mast, 560, 620, 4, 4, 0, 40),
    boxed(PropKind::Mast, -700, 640, 4, 4, 0, 48),
    boxed(PropKind::Mast, 700, 240, 4, 4, 0, 44),
    boxed(PropKind::Mast, 240, 470, 4, 4, 0, 36),
    // Sheets of ice that stand on edge.
    boxed(PropKind::Barrier, -110, 240, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 100, 160, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 0, 140, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 160, 440, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -210, 480, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 400, 90, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -600, 160, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 640, 330, 24, 4, 0, 9),
];

impl Gap {
    fn across_the_middle(&self) -> Self {
        gap(-self.x.1, -self.x.0, -self.z.1, -self.z.0)
    }
}

/// A large block with its corners broken off and its shoulders lower than its top, as three that go through each
/// other. A small one stays as it is.
fn carved(block: &Solid) -> Vec<Solid> {
    let (size, middle) = (block.max - block.min, block.middle());
    if size.x.min(size.z) < 70 || size.y < 70 {
        return vec![*block];
    }
    let bite = size.x.min(size.z) / 6;
    // Which way its higher shoulder goes. A twin goes the same way, because it stands as far out.
    let first = ((middle.x.abs() + middle.z.abs()) / 10).to_num::<i32>() % 2 == 0;
    let (along, across) = if first { (7, 9) } else { (9, 7) };
    let part = |x: Fp, z: Fp, tenths: i32| Solid {
        min: Vec3Fp::new(block.min.x + x, block.min.y, block.min.z + z),
        // Whole metres, so that nothing is lost in turning it round.
        max: Vec3Fp::new(block.max.x - x, block.min.y + (size.y * tenths / 10).floor(), block.max.z - z),
    };
    vec![part(bite, bite, 10), part(Fp::ZERO, bite, along), part(bite, Fp::ZERO, across)]
}

/// The ground: what is left of a square between the gaps, as blocks that stand on the floor.
fn sheet(half: i32, gaps: &[Gap]) -> Vec<Solid> {
    let mut lines: Vec<i32> = gaps.iter().flat_map(|gap| [gap.z.0, gap.z.1]).chain([-half, half]).collect();
    lines.sort_unstable();
    lines.dedup();
    let mut done: Vec<Gap> = Vec::new();
    // Stretches of ground that reach the line above, each with where it began.
    let mut open: Vec<Gap> = Vec::new();
    for band in lines.windows(2) {
        let (near, far) = (band[0], band[1]);
        let mut holes: Vec<(i32, i32)> = gaps.iter().filter(|gap| gap.z.0 < far && gap.z.1 > near).map(|gap| gap.x).collect();
        holes.sort_unstable();
        let (mut from, mut firm) = (-half, Vec::new());
        for (start, end) in holes.into_iter().chain([(half, half)]) {
            if start > from {
                firm.push((from, start));
            }
            from = from.max(end);
        }
        let (on, ended): (Vec<Gap>, Vec<Gap>) = open.into_iter().partition(|block| firm.contains(&block.x));
        done.extend(ended);
        open = firm
            .into_iter()
            .map(|x| {
                on.iter().find(|block| block.x == x).map_or(Gap { x, z: (near, far) }, |block| gap(x.0, x.1, block.z.0, far))
            })
            .collect();
    }
    done.extend(open);
    let solid = |gap: Gap| Solid { min: Vec3Fp::ints(gap.x.0, DEEP, gap.z.0), max: Vec3Fp::ints(gap.x.1, 0, gap.z.1) };
    done.into_iter().map(solid).collect()
}

/// The plates of thin ice on the near side.
fn plates() -> Vec<Prop> {
    let mut plates = Vec::new();
    for Lid { over, plates: (columns, rows) } in LIDS {
        let part = |(from, to): (i32, i32), count: i32, index: i32| {
            let at = |index: i32| fp_int(from) + fp_int(to - from) * index / count;
            (at(index), at(index + 1))
        };
        for row in 0..*rows {
            for column in 0..*columns {
                let (x, z) = (part(over.x, *columns, column), part(over.z, *rows, row));
                let solid = Solid { min: Vec3Fp::new(x.0, fp_int(THIN), z.0), max: Vec3Fp::new(x.1, Fp::ZERO, z.1) };
                plates.push(Prop { kind: PropKind::Crust, solid });
            }
        }
    }
    plates
}

pub(crate) fn glacier() -> Arena {
    const HALF: i32 = 1000;
    let both = |near: &[Solid]| near.iter().copied().chain(near.iter().map(Solid::across_the_middle)).collect::<Vec<_>>();
    let gaps: Vec<Gap> = GAPS.iter().copied().chain(GAPS.iter().map(Gap::across_the_middle)).chain([WELL]).collect();
    let towers: Vec<Solid> = ICE.iter().flat_map(carved).collect();
    let ice = [sheet(HALF, &gaps), both(BRIDGES), both(&towers)].concat();
    let plates = plates();
    let far: Vec<Prop> = plates.iter().map(|prop| Prop { solid: prop.solid.across_the_middle(), ..*prop }).collect();
    let props = [plates, far, props::both_sides(STACKS, LOOSE)].concat();
    let spawns = [(Vec3Fp::ints(0, 0, 440), 0), (Vec3Fp::ints(0, 0, -440), 0x8000)];
    Arena::new(fp_int(HALF), fp_int(450), Vec::new(), spawns)
        .on_ice(Place::Glacier, ice, Vec::new())
        .with_floor(fp_int(DEEP))
        .with_props(props)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec2Fp;

    /// Looks at the middle of every square of 10 m.
    #[test]
    fn the_ground_is_whole_except_in_the_gaps() {
        let arena = glacier();
        let gaps: Vec<Gap> = GAPS.iter().copied().chain(GAPS.iter().map(Gap::across_the_middle)).chain([WELL]).collect();
        for (x, z) in (-100..100).flat_map(|x| (-100..100).map(move |z| (x * 10 + 5, z * 10 + 5))) {
            let within = |gap: &Gap| (gap.x.0..gap.x.1).contains(&x) && (gap.z.0..gap.z.1).contains(&z);
            let at = Vec2Fp::new(fp_int(x), fp_int(z));
            let holds = |solid: &Solid| solid.min.y == DEEP && solid.nearest(at) == at;
            let blocks = arena.solids.iter().filter(|solid| holds(solid)).count();
            assert_eq!(blocks, usize::from(!gaps.iter().any(within)), "at {x}, {z}");
        }
    }

    #[test]
    fn what_stands_on_the_ground_has_ground_under_all_of_it() {
        for block in ICE.iter().filter(|block| block.min.y == 0) {
            for gap in GAPS.iter().chain([&WELL]) {
                let hole = Solid { min: Vec3Fp::ints(gap.x.0, 0, gap.z.0), max: Vec3Fp::ints(gap.x.1, 0, gap.z.1) };
                assert!(!block.overlaps_from_above(&hole), "{block:?} hangs over {gap:?}");
                assert!(!block.overlaps_from_above(&hole.across_the_middle()), "{block:?} hangs over the twin of {gap:?}");
            }
        }
    }

    #[test]
    fn thin_ice_lies_only_over_gaps() {
        let arena = glacier();
        for plate in arena.props().iter().filter(|prop| prop.kind == PropKind::Crust) {
            for solid in &arena.solids {
                assert!(!(solid.max.y <= 0 && plate.solid.overlaps_from_above(solid)), "{plate:?} lies on {solid:?}");
            }
        }
    }
}
