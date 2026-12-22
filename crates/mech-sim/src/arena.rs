//! Where the fight happens: a flat stretch of a colony's outer hull with solid blocks on it.

use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int};

/// A block nothing passes through.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Solid {
    pub min: Vec3Fp,
    pub max: Vec3Fp,
}

impl Solid {
    /// The nearest point of this block to `at`, seen from above.
    pub fn nearest(&self, at: Vec2Fp) -> Vec2Fp {
        Vec2Fp::new(at.x.clamp(self.min.x, self.max.x), at.z.clamp(self.min.z, self.max.z))
    }

    /// Whether a circle on the ground plane reaches over this block.
    pub fn under(&self, at: Vec2Fp, radius: Fp) -> bool {
        (at - self.nearest(at)).length_squared() < crate::math::wide_mul(radius, radius)
    }

    /// How far along `way` a line from `from` first touches this block, as a share of `way`.
    /// 0 if it starts inside, and nothing if it misses.
    pub fn first_touch(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
        let (mut first, mut last) = (0, 1 << 16);
        for (from, way, min, max) in [
            (from.x, way.x, self.min.x, self.max.x),
            (from.y, way.y, self.min.y, self.max.y),
            (from.z, way.z, self.min.z, self.max.z),
        ] {
            if way == 0 {
                if from < min || from > max {
                    return None;
                }
                continue;
            }
            // In 64 bits, since a line nearly along a face reaches it a very long way off.
            let share = |to: Fp| (i64::from(to.to_bits()) - i64::from(from.to_bits())) * (1 << 16) / i64::from(way.to_bits());
            let (a, b) = (share(min), share(max));
            first = first.max(a.min(b));
            last = last.min(a.max(b));
        }
        (first <= last).then(|| Fp::from_bits(first as i32))
    }
}

/// Which blocks stand on which square of the ground, so that a thousand projectiles don't each
/// have to look at every block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Grid {
    /// Squares from one side to the other.
    across: i32,
    /// For each square, the blocks over it.
    squares: Vec<Vec<u16>>,
}

/// A square's side, in metres.
const SQUARE: i32 = 64;

impl Grid {
    fn new(half: Fp, solids: &[Solid]) -> Self {
        let across = (half.to_num::<i32>() * 2 + SQUARE - 1) / SQUARE;
        // A bare test floor can be tens of kilometres across with nothing on it.
        if solids.is_empty() {
            return Self::default();
        }
        let mut grid = Self { across, squares: vec![Vec::new(); (across * across) as usize] };
        for (index, solid) in solids.iter().enumerate() {
            let (x0, z0) = grid.square(half, solid.min);
            let (x1, z1) = grid.square(half, solid.max);
            for z in z0..=z1 {
                for x in x0..=x1 {
                    grid.squares[(z * across + x) as usize].push(index as u16);
                }
            }
        }
        grid
    }

    /// The square a place is on, or the nearest one.
    fn square(&self, half: Fp, at: Vec3Fp) -> (i32, i32) {
        let part = |value: Fp| ((value.to_num::<i32>() + half.to_num::<i32>()) / SQUARE).clamp(0, self.across - 1);
        (part(at.x), part(at.z))
    }
}

/// The floor is y = 0. The play area is a square around the middle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arena {
    /// From the middle to each edge.
    pub half: Fp,
    /// No mech's feet go higher than this.
    pub ceiling: Fp,
    pub solids: Vec<Solid>,
    /// Each side's starting place and the way it faces.
    pub spawns: [(Vec3Fp, u16); 2],
    grid: Grid,
}

/// A block by its middle on the ground, its size, and the height of its underside, in metres.
const fn block(x: i32, z: i32, wide: i32, deep: i32, bottom: i32, top: i32) -> Solid {
    Solid { min: Vec3Fp::ints(x - wide / 2, bottom, z - deep / 2), max: Vec3Fp::ints(x + wide / 2, top, z + deep / 2) }
}

/// Blocks on the near side. Each has a twin turned half way round the middle, so neither side
/// starts with the better ground.
const NEAR_SIDE: &[Solid] = &[
    // The middle: low steps to skim over, then a pair of masts to circle.
    block(0, 60, 120, 40, 0, 2),
    block(0, 60, 80, 20, 2, 4),
    block(110, 40, 24, 24, 0, 130),
    // A bridge to boost under, land on or fight along.
    block(-150, 150, 20, 28, 0, 42),
    block(-330, 150, 20, 28, 0, 42),
    block(-240, 150, 240, 36, 42, 52),
    // A block of towers with streets between them.
    block(240, 190, 56, 56, 0, 95),
    block(330, 190, 56, 56, 0, 150),
    block(240, 280, 56, 56, 0, 60),
    block(330, 280, 56, 56, 0, 112),
    block(430, 235, 48, 130, 0, 44),
    // A stair of rooftops, each a jump above the last.
    block(-420, 260, 60, 60, 0, 16),
    block(-420, 330, 60, 60, 0, 34),
    block(-420, 400, 60, 60, 0, 56),
    block(-340, 420, 60, 60, 0, 82),
    // Waist-high to chest-high cover in the open.
    block(-60, 200, 40, 10, 0, 12),
    block(60, 260, 10, 48, 0, 12),
    block(-90, 320, 48, 10, 0, 20),
    block(90, 370, 48, 10, 0, 20),
    block(40, 330, 24, 24, 0, 9),
    block(150, 110, 16, 60, 0, 18),
    block(-90, 90, 16, 40, 0, 18),
    // Long hull ribs down one flank, a lane between them.
    block(480, 60, 14, 190, 0, 30),
    block(540, 60, 14, 190, 0, 30),
    // Outer blocks, spaced wide: room for an afterburner to run between them.
    block(700, 700, 120, 120, 0, 210),
    block(860, 520, 70, 160, 0, 84),
    block(480, 820, 200, 60, 0, 64),
    block(-760, 640, 140, 100, 0, 150),
    block(-880, 860, 80, 80, 0, 240),
    block(-520, 840, 60, 200, 0, 48),
    block(780, 200, 90, 90, 0, 128),
    block(-740, 260, 60, 220, 0, 70),
    block(0, 760, 260, 24, 0, 24),
    block(170, 640, 40, 40, 0, 74),
    block(-170, 680, 40, 40, 0, 74),
    // A gate wide enough to launch through.
    block(-90, 560, 20, 40, 0, 80),
    block(90, 560, 20, 40, 0, 80),
    block(0, 560, 200, 40, 80, 96),
    block(520, 480, 90, 90, 0, 170),
    block(-540, 520, 70, 70, 0, 120),
    block(200, 480, 130, 40, 0, 26),
    block(-220, 500, 40, 90, 0, 38),
];

impl Arena {
    pub fn new(half: Fp, ceiling: Fp, solids: Vec<Solid>, spawns: [(Vec3Fp, u16); 2]) -> Self {
        let grid = Grid::new(half, &solids);
        Self { half, ceiling, solids, spawns, grid }
    }

    /// How far along `way` a line from `from` first meets a block or the floor, as a share of
    /// `way`. Nothing if the way is clear.
    pub fn first_touch(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
        let solids = self.solids.iter().filter_map(|solid| solid.first_touch(from, way));
        solids.chain(floor_touch(from, way)).min()
    }

    /// The same for a line no longer than a square of the grid, and much faster.
    pub(crate) fn first_touch_nearby(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
        let mut first = floor_touch(from, way);
        if self.solids.is_empty() {
            return first;
        }
        let to = from + way;
        let (a, b) = (self.grid.square(self.half, from), self.grid.square(self.half, to));
        for z in a.1.min(b.1)..=a.1.max(b.1) {
            for x in a.0.min(b.0)..=a.0.max(b.0) {
                for &solid in &self.grid.squares[(z * self.grid.across + x) as usize] {
                    let touch = self.solids[usize::from(solid)].first_touch(from, way);
                    first = first.into_iter().chain(touch).min();
                }
            }
        }
        first
    }

    /// The way the surface at `at` faces. Nothing if `at` isn't on one.
    pub fn facing(&self, at: Vec3Fp) -> Option<Vec3Fp> {
        /// As near as arithmetic puts something that touched it.
        const ON: Fp = Fp::lit("0.1");
        let floor = (at.y.abs(), Vec3Fp::ints(0, 1, 0));
        let on = self.solids.iter().filter(|Solid { min, max }| {
            let within = |at: Fp, min: Fp, max: Fp| at >= min - ON && at <= max + ON;
            within(at.x, min.x, max.x) && within(at.y, min.y, max.y) && within(at.z, min.z, max.z)
        });
        let faces = on.flat_map(|Solid { min, max }| {
            [
                ((at.x - min.x).abs(), Vec3Fp::ints(-1, 0, 0)),
                ((at.x - max.x).abs(), Vec3Fp::ints(1, 0, 0)),
                ((at.y - min.y).abs(), Vec3Fp::ints(0, -1, 0)),
                ((at.y - max.y).abs(), Vec3Fp::ints(0, 1, 0)),
                ((at.z - min.z).abs(), Vec3Fp::ints(0, 0, -1)),
                ((at.z - max.z).abs(), Vec3Fp::ints(0, 0, 1)),
            ]
        });
        let nearest = faces.chain([floor]).min_by_key(|(gap, _)| *gap)?;
        (nearest.0 <= ON).then_some(nearest.1)
    }

    /// Whether nothing stands between two places.
    pub fn in_sight(&self, from: Vec3Fp, to: Vec3Fp) -> bool {
        let way = to - from;
        !self.solids.iter().any(|solid| solid.first_touch(from, way).is_some())
    }

    /// The first arena: 2 km across, because an afterburner covers half of that.
    pub fn colony() -> Self {
        let mut solids = NEAR_SIDE.to_vec();
        solids.extend(
            NEAR_SIDE
                .iter()
                .map(|s| Solid { min: Vec3Fp::new(-s.max.x, s.min.y, -s.max.z), max: Vec3Fp::new(-s.min.x, s.max.y, -s.min.z) }),
        );
        let spawns = [(Vec3Fp::ints(0, 0, 440), 0), (Vec3Fp::ints(0, 0, -440), 0x8000)];
        Self::new(fp_int(1000), fp_int(450), solids, spawns)
    }

    /// A bare floor, for tests and measurements.
    pub fn flat(half: i32) -> Self {
        Self::new(fp_int(half), fp_int(1000), Vec::new(), [(Vec3Fp::ZERO, 0); 2])
    }
}

fn floor_touch(from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
    if from.y <= 0 {
        return Some(Fp::ZERO);
    }
    let drop = i64::from(-way.y.to_bits());
    let height = i64::from(from.y.to_bits());
    (drop >= height).then(|| Fp::from_bits(((height << 16) / drop) as i32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_finds_the_near_face_of_a_block() {
        let solid = block(0, 0, 10, 10, 0, 20);
        let half = Some(Fp::lit("0.5"));
        assert_eq!(solid.first_touch(Vec3Fp::ints(-15, 5, 0), Vec3Fp::ints(20, 0, 0)), half);
        assert_eq!(solid.first_touch(Vec3Fp::ints(15, 5, 0), Vec3Fp::ints(-20, 0, 0)), half);
        assert_eq!(solid.first_touch(Vec3Fp::ints(-15, 5, 0), Vec3Fp::ints(9, 0, 0)), None, "too short");
        assert_eq!(solid.first_touch(Vec3Fp::ints(-15, 5, 6), Vec3Fp::ints(20, 0, 0)), None, "to one side");
        assert_eq!(solid.first_touch(Vec3Fp::ints(-15, 25, 0), Vec3Fp::ints(20, 0, 0)), None, "over it");
        assert_eq!(solid.first_touch(Vec3Fp::ints(0, 5, 0), Vec3Fp::ints(20, 0, 0)), Some(Fp::ZERO), "from inside");
    }

    #[test]
    fn the_grid_finds_what_looking_at_every_block_finds() {
        let arena = Arena::colony();
        let mut dice = 7_u32;
        let mut roll = |most: i32| {
            dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (dice >> 8) as i32 % (most * 2) - most
        };
        let mut touches = 0;
        for _ in 0..20_000 {
            let from = Vec3Fp::ints(roll(1_000), roll(60) + 61, roll(1_000));
            let way = Vec3Fp::ints(roll(30), roll(30), roll(30));
            let slow = arena.first_touch(from, way);
            assert_eq!(arena.first_touch_nearby(from, way), slow, "from {from:?} along {way:?}");
            touches += u32::from(slow.is_some());
        }
        assert!(touches > 1_000, "only {touches} touched anything");
    }
}
