//! Holes that weapons blast into buildings, where [`Ruins::breaks`] says so.
//!
//! A building is a box, and a hole is a smaller box taken out of it. What is left is again boxes, at most six, so
//! everything else goes on as before: what flies, walks or looks for a way asks the same list of solids. The
//! ground never breaks, and neither do low steps, nor ice. What nothing holds up any more comes down: see collapse.rs.

use crate::arena::{Arena, Solid, Stuff};
use crate::burst::{Burst, Passage};
use crate::collapse::Falling;
use crate::combat::Weapon;
use crate::math::{Fp, Vec3Fp, fp_int, wide_mul};
use crate::mech::HEIGHT;
use crate::rip::Rip;
use crate::topple::{Left, Toppling, Wear};
use crate::world::{Checksum, EventKind, World};
use std::sync::Arc;

/// Blocks no higher than this are part of the ground.
const LOW: Fp = fp_int(5);
/// What is thinner than this goes along with the hole.
const SLIVER: Fp = fp_int(3);
/// After so many the rest of the buildings hold. It bounds how many boxes there can ever be.
pub(crate) const MOST: usize = 60;

/// Shots that land no further apart than this wear out the same place.
const SAME: Fp = fp_int(9);
/// So many worn places are kept, and the oldest are forgotten.
const WORN: usize = 24;

/// What has become of an arena's buildings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ruins {
    /// Whether they break at all.
    pub breaks: bool,
    /// Every hole so far. Once there is one, the world's arena is no longer the one that it began with.
    pub holes: Vec<Solid>,
    /// What came loose and has not landed yet.
    pub falling: Vec<Falling>,
    /// How each of the arena's landmarks is doing, by its place in [`Arena::landmarks`]. Empty until one is hit.
    pub wear: Vec<Wear>,
    /// Those of them that are on their way down.
    pub toppling: Vec<Toppling>,
    /// Mechs with their blades in one of them.
    pub rips: Vec<Rip>,
    /// Mechs on their way through a wall, and the ways that those before them left.
    pub bursts: Vec<Burst>,
    pub passages: Vec<Passage>,
    /// And through tilted wrecks.
    pub bores: Vec<crate::burst::Bore>,
    /// What is left of landmarks that came down.
    pub pieces: Vec<Left>,
    /// Places that have been hit, but not enough yet, and the damage there.
    worn: Vec<(Vec3Fp, Fp)>,
    /// The solids as they were when all was whole. Empty until something breaks.
    pub(crate) buildings: Arc<[Solid]>,
}

impl Ruins {
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        for Solid { min, max } in &self.holes {
            sum.vec3(*min);
            sum.vec3(*max);
        }
        for (at, damage) in &self.worn {
            sum.vec3(*at);
            sum.fp(*damage);
        }
        self.falling.iter().for_each(|falling| falling.add_to(sum));
        self.wear.iter().for_each(|wear| wear.add_to(sum));
        self.toppling.iter().for_each(|one| one.add_to(sum));
        self.rips.iter().for_each(|rip| rip.add_to(sum));
        self.bursts.iter().for_each(|burst| burst.add_to(sum));
        self.passages.iter().for_each(|passage| passage.add_to(sum));
        self.bores.iter().for_each(|bore| bore.add_to(sum));
    }
}

impl Weapon {
    /// Half the size of the hole that it blasts, across and along the way it goes, and how much more than its damage
    /// it does to a wall.
    fn breaks(self) -> (i32, i32, i32) {
        match self {
            // Each of these is a hole by itself.
            Self::Shell => (7, 9, 4),
            Self::Mortar => (8, 8, 4),
            // Large enough for a mech to go through, after half a second or so.
            Self::Beam | Self::Coil => (11, 11, 4),
            // As wide as its beam.
            Self::Swell => (16, 14, 2),
            _ => (6, 7, 1),
        }
    }
}

/// What is left of a box around a hole in it.
pub(crate) fn around(solid: Solid, hole: &Solid) -> Vec<Solid> {
    let mut left = Vec::new();
    let mut rest = solid;
    let mut keep = |piece: Solid| {
        let size = piece.max - piece.min;
        if size.x.min(size.y).min(size.z) >= SLIVER {
            left.push(piece);
        }
    };
    // Above and below it first, so that floors stay in one piece as long as they can.
    if hole.max.y < rest.max.y {
        keep(Solid { min: Vec3Fp { y: hole.max.y, ..rest.min }, ..rest });
        rest.max.y = hole.max.y;
    }
    if hole.min.y > rest.min.y {
        keep(Solid { max: Vec3Fp { y: hole.min.y, ..rest.max }, ..rest });
        rest.min.y = hole.min.y;
    }
    if hole.max.x < rest.max.x {
        keep(Solid { min: Vec3Fp { x: hole.max.x, ..rest.min }, ..rest });
        rest.max.x = hole.max.x;
    }
    if hole.min.x > rest.min.x {
        keep(Solid { max: Vec3Fp { x: hole.min.x, ..rest.max }, ..rest });
        rest.min.x = hole.min.x;
    }
    if hole.max.z < rest.max.z {
        keep(Solid { min: Vec3Fp { z: hole.max.z, ..rest.min }, ..rest });
    }
    if hole.min.z > rest.min.z {
        keep(Solid { max: Vec3Fp { z: hole.min.z, ..rest.max }, ..rest });
    }
    left
}

pub(crate) fn meet(a: &Solid, b: &Solid) -> bool {
    a.overlaps_from_above(b) && a.min.y < b.max.y && b.min.y < a.max.y
}

impl Arena {
    /// Whether a blast can take something out of this block.
    fn gives_way(&self, index: usize) -> bool {
        self.stuff(index) == Stuff::Metal && self.breaks(&self.solids[index])
    }

    /// Whether this is a building, and not a part of the ground.
    pub(crate) fn breaks(&self, solid: &Solid) -> bool {
        solid.max.y > LOW && !self.firm.contains(solid)
    }

    /// The same arena with a hole in whatever it goes through.
    fn with_hole(self, hole: &Solid) -> Self {
        let broken: Vec<bool> =
            (0..self.solids.len()).map(|index| self.gives_way(index) && meet(&self.solids[index], hole)).collect();
        let pieces = |(solid, broken): (&Solid, &bool)| if *broken { around(*solid, hole) } else { vec![*solid] };
        let solids = self.solids.iter().zip(&broken).flat_map(pieces).collect();
        self.with_solids(solids)
    }
}

impl World {
    /// Something struck a wall with so much damage. One heavy shot blasts a hole there, and lighter ones do once enough of them
    /// have landed in the same place.
    pub(crate) fn break_wall(&mut self, by: usize, weapon: Weapon, damage: Fp, at: Vec3Fp, way: Vec3Fp) {
        self.wear_wall(by, weapon, damage, at, way, weapon.breaks());
    }

    /// The same for the edge of a beam that goes by. It takes less out of it than the middle does.
    pub(crate) fn graze_wall(&mut self, by: usize, weapon: Weapon, damage: Fp, at: Vec3Fp, way: Vec3Fp) {
        self.wear_wall(by, weapon, damage, at, way, (8, 9, 1));
    }

    fn wear_wall(&mut self, by: usize, weapon: Weapon, damage: Fp, at: Vec3Fp, way: Vec3Fp, size: (i32, i32, i32)) {
        let way = way.normalized();
        // A step into the wall, to know which one it is.
        let inside = at + way.scaled(Fp::ONE / 2);
        if self.wear_down(by, weapon, damage, inside, way) {
            return;
        }
        // Those of light mechs are far too many, and too light.
        if !self.ruins.breaks || self.ruins.holes.len() >= MOST || !self.is_mech(by) || damage <= 0 {
            return;
        }
        let (wide, deep, more) = size;
        let is_in = |solid: &Solid| solid.closest(inside) == inside;
        let Some(struck) =
            (0..self.arena.solids.len()).find(|index| self.arena.gives_way(*index) && is_in(&self.arena.solids[*index]))
        else {
            return;
        };
        // In quarters, or a large enough hit would not fit.
        let (hit, armor) = (damage / 4 * more, self.tuning.wall_armor / 4);
        let near = |(place, _): &(Vec3Fp, Fp)| {
            let away = *place - at;
            away.x.abs().max(away.y.abs()).max(away.z.abs()) < SAME && away.length_squared() < wide_mul(SAME, SAME)
        };
        let worn = &mut self.ruins.worn;
        let known = worn.iter().position(near);
        let so_far = hit + known.map_or(Fp::ZERO, |known| worn[known].1);
        if so_far < armor {
            match known {
                Some(known) => worn[known].1 = so_far,
                None => {
                    if worn.len() == WORN {
                        worn.remove(0);
                    }
                    worn.push((at, so_far));
                }
            }
            return;
        }
        worn.retain(|one| !near(one));
        self.open_wall(by, struck, at, way, (wide, deep));
    }

    /// Somebody is driven into this block with all of an afterburner behind them, and says whether that made a hole. One who
    /// goes on through needs a larger one than one who is stopped by it.
    pub(crate) fn drive_through(&mut self, by: usize, block: usize, at: Vec3Fp, way: Vec3Fp, through: bool) -> bool {
        if let Some(landmark) = self.arena.landmark_of(&self.arena.solids[block]).filter(|_| self.topples()) {
            self.fell(by, landmark, way.flat().normalized());
            return true;
        }
        let breaks = self.ruins.breaks && self.ruins.holes.len() < MOST && self.arena.gives_way(block);
        if breaks {
            self.open_wall(by, block, at, way, if through { (11, 11) } else { (8, 6) });
        }
        breaks
    }

    /// Takes a hole out of this block, half so wide and so deep, and lets whatever stood on that come down.
    pub(crate) fn open_wall(&mut self, by: usize, struck: usize, at: Vec3Fp, way: Vec3Fp, (wide, deep): (i32, i32)) {
        let block = self.arena.solids[struck];
        // Along the axis that it went in by, more or less.
        let along = way.x.abs() > way.z.abs();
        let half = if along { Vec3Fp::ints(deep, wide, wide) } else { Vec3Fp::ints(wide, wide, deep) };
        let middle = at + way.scaled(fp_int(deep) * 7 / 8);
        // Whole meters, so that holes side by side leave no splinters between them.
        let whole = |v: Vec3Fp| Vec3Fp::new(v.x.round(), v.y.round(), v.z.round());
        let (mut min, mut max) = (whole(middle - half), whole(middle + half));
        // One near the foot of a wall goes down to the ground, and is high enough to walk through if it nearly is.
        if min.y < fp_int(8) {
            min.y = block.min.y.min(min.y.max(Fp::ZERO));
            if max.y > HEIGHT - fp_int(3) && max.y < HEIGHT + fp_int(2) {
                max.y = HEIGHT + fp_int(2);
            }
        }
        // A thin rest goes too.
        for (low, high, least, most) in [
            (&mut min.x, &mut max.x, block.min.x, block.max.x),
            (&mut min.y, &mut max.y, block.min.y, block.max.y),
            (&mut min.z, &mut max.z, block.min.z, block.max.z),
        ] {
            if (*low - least).abs() < SLIVER {
                *low = least;
            }
            if (most - *high).abs() < SLIVER {
                *high = most;
            }
        }
        let hole = Solid { min, max };
        if self.ruins.buildings.is_empty() {
            self.ruins.buildings = self.arena.solids.iter().copied().collect();
        }
        self.take_out(&hole);
        self.ruins.holes.push(hole);
        self.tell(by, EventKind::WallBroken { hole, way });
        self.undermine(by, way);
    }

    pub(crate) fn take_out(&mut self, hole: &Solid) {
        self.arena = Arc::new(Arena::clone(&self.arena).with_hole(hole));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{Place, block};
    use crate::tuning::Tuning;

    fn volume(solid: &Solid) -> i64 {
        let size = solid.max - solid.min;
        size.x.to_num::<i64>() * size.y.to_num::<i64>() * size.z.to_num::<i64>()
    }

    #[test]
    fn what_is_left_round_a_hole_is_all_but_the_hole_and_never_overlaps() {
        let wall = block(0, 0, 60, 40, 0, 90);
        for (x, z, y) in [(0, 0, 30), (-30, 0, 0), (25, 10, 80), (30, 20, 90)] {
            let hole = block(x, z, 20, 20, y, y + 20);
            let left = around(wall, &hole);
            let clip = |a: Fp, low: Fp, high: Fp| a.clamp(low, high);
            let inside = Solid {
                min: Vec3Fp::new(clip(hole.min.x, wall.min.x, wall.max.x), hole.min.y, clip(hole.min.z, wall.min.z, wall.max.z)),
                max: Vec3Fp::new(
                    clip(hole.max.x, wall.min.x, wall.max.x),
                    hole.max.y.min(wall.max.y),
                    clip(hole.max.z, wall.min.z, wall.max.z),
                ),
            };
            assert!(left.len() <= 6);
            assert_eq!(left.iter().map(volume).sum::<i64>() + volume(&inside), volume(&wall));
            for (index, one) in left.iter().enumerate() {
                assert!(!meet(one, &hole));
                assert!(left[index + 1..].iter().all(|other| !meet(one, other)));
            }
        }
    }

    #[test]
    fn a_shell_opens_a_wall_and_the_next_shot_goes_in_there() {
        let mut world = World::new(Place::Colony.arena(), Tuning::default(), 2);
        // At a face that looks toward +z.
        let (from, way) = (Vec3Fp::ints(700, 10, 900), Vec3Fp::ints(0, 0, -200));
        let far = |world: &World| {
            let (share, _) = world.arena.first_touch(&world.props, from, way).unwrap();
            (from + way.scaled(share)).z.to_num::<i32>()
        };
        let before = far(&world);
        assert!((758..=760).contains(&before), "{before}");
        let at = Vec3Fp::ints(700, 10, 760);
        world.break_wall(0, Weapon::Shell, fp_int(300), at, way);
        assert_eq!(far(&world), before, "nothing breaks unless it is asked for");
        world.ruins.breaks = true;
        let sum = world.checksum();
        world.break_wall(0, Weapon::Rotary, fp_int(44), at, way);
        assert_eq!(far(&world), before, "nor by a light round");
        world.break_wall(0, Weapon::Shell, fp_int(300), at, way);
        assert!(far(&world) < before - 14, "{}", far(&world));
        assert_ne!(world.checksum(), sum);
        // Down to the ground and no further.
        let below = world.arena.first_touch(&world.props, Vec3Fp::ints(700, 10, 755), Vec3Fp::ints(0, -20, 0)).unwrap();
        assert_eq!(below, (Fp::ONE / 2, None));
        let ground = Vec3Fp::ints(0, 0, 0);
        let solids = world.arena.solids.len();
        world.break_wall(0, Weapon::Shell, fp_int(300), ground, Vec3Fp::ints(0, -1, 0));
        assert_eq!(world.arena.solids.len(), solids, "the ground holds");
    }

    /// `cargo test --release -p mech-sim holes -- --ignored --nocapture`
    #[test]
    #[ignore = "it measures"]
    fn what_a_hole_costs() {
        let mut world = World::new(Place::Colony.arena(), Tuning::default(), 2);
        world.ruins.breaks = true;
        let blocks: Vec<Solid> =
            world.arena.solids.iter().copied().filter(|solid| solid.max.y > fp_int(40) && solid.min.y == 0).collect();
        #[allow(clippy::disallowed_types, clippy::disallowed_methods)]
        let now = std::time::Instant::now;
        let (before, from) = (world.arena.solids.len(), now());
        for block in blocks.iter().cycle().take(MOST) {
            let at = block.middle()
                + Vec3Fp::new(Fp::ZERO, Fp::from_num(world.ruins.holes.len() as i32 % 20), (block.max.z - block.min.z) / 2);
            world.break_wall(0, Weapon::Shell, fp_int(300), at, Vec3Fp::ints(0, 0, -1));
        }
        let took = from.elapsed();
        println!("{} holes: {took:?} in all, {before} boxes became {}", world.ruins.holes.len(), world.arena.solids.len());
        for (name, world) in [("whole", World::new(Place::Colony.arena(), Tuning::default(), 2)), ("holed", world)] {
            let mut world = world;
            let mut bots: Vec<_> = [1, 2].map(|seed| crate::Bot::new(seed, 0)).into();
            let from = now();
            for _ in 0..3000 {
                let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
                world.step(&inputs);
            }
            println!("a step {name}: {:?}", from.elapsed() / 3000);
        }
    }
}
