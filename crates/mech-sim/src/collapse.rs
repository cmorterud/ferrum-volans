//! Buildings that come down. Once enough of one has been blasted away, what stood on that has nothing left to stand on:
//! a tall and narrow part topples over, along the way of the shot if there is room, and anything else drops. It is no
//! longer in anybody's way from then on, and whoever is under it when it lands is crushed.

use crate::arena::{Arena, Solid};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, sqrt_wide, ticks, wide_mul};
use crate::props::PropKind;
use crate::world::{Checksum, EventKind, World};

/// What stands on less than one part in so many of itself comes down.
const BEARS: i32 = 3;
/// Metres per second squared at which it comes down. Slower than a mech, because it is far larger.
const PULL: Fp = fp_int(32);
/// What is lower than this doesn't stop something that topples, which crushes it.
const CRUSHED: Fp = fp_int(14);

/// Something as large as a house on its way down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Falling {
    /// Where it was when it came loose.
    pub block: Solid,
    /// The way it topples, along x or z, or the end of it that goes down first. Nothing if it drops straight down.
    pub way: Vec3Fp,
    /// It still hangs by its other end, and swings down from there.
    pub swings: bool,
    /// The height it comes down to.
    pub low: Fp,
    /// Ticks from coming loose to landing, and how many of them are left.
    pub takes: u16,
    pub left: u16,
    /// Who shot it down.
    pub by: u8,
}

impl Falling {
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { block, way, swings, low, takes, left, by } = self;
        [block.min, block.max, *way].into_iter().for_each(|v| sum.vec3(v));
        sum.fp(*low);
        [*takes, *left, u16::from(*by), u16::from(*swings)].into_iter().for_each(|n| sum.add(i64::from(n)));
    }

    /// The box that it lies in once it is down.
    pub fn lies(&self) -> Solid {
        let Self { block, way, swings, low, .. } = self;
        let size = block.max - block.min;
        if *swings || *way == Vec3Fp::ZERO {
            return Solid { min: Vec3Fp { y: *low, ..block.min }, max: Vec3Fp { y: *low + size.y, ..block.max } };
        }
        let thick = if way.x == 0 { size.z } else { size.x };
        let mut lies = beyond(block, *way, size.y);
        (lies.min.y, lies.max.y) = (*low, *low + thick);
        lies
    }
}

/// What lies beside a block that way, as far as `far`.
fn beyond(block: &Solid, way: Vec3Fp, far: Fp) -> Solid {
    let Solid { mut min, mut max } = *block;
    if way.x > 0 {
        (min.x, max.x) = (block.max.x, block.max.x + far);
    } else if way.x < 0 {
        (min.x, max.x) = (block.min.x - far, block.min.x);
    } else if way.z > 0 {
        (min.z, max.z) = (block.max.z, block.max.z + far);
    } else {
        (min.z, max.z) = (block.min.z - far, block.min.z);
    }
    Solid { min, max }
}

/// How much of a side the two share, from above.
fn shared(a: &Solid, b: &Solid) -> i64 {
    let over = |low: [Fp; 2], high: [Fp; 2]| (high[0].min(high[1]) - low[0].max(low[1])).max(Fp::ZERO).to_num::<i64>();
    over([a.min.x, b.min.x], [a.max.x, b.max.x]) * over([a.min.z, b.min.z], [a.max.z, b.max.z])
}

fn floor_of(solid: &Solid) -> i64 {
    shared(solid, solid)
}

/// The box round all of them, if there are any.
fn round(solids: &[Solid]) -> Option<Solid> {
    solids.iter().copied().reduce(|a, b| Solid { min: a.min.lower(b.min), max: a.max.higher(b.max) })
}

/// Whether they lie side against side, and not only corner to corner.
fn hold(a: &Solid, b: &Solid) -> bool {
    let gap = |min_a: Fp, max_a: Fp, min_b: Fp, max_b: Fp| (max_a.min(max_b) - min_a.max(min_b)).signum().to_num::<i32>();
    let gaps = [
        gap(a.min.x, a.max.x, b.min.x, b.max.x),
        gap(a.min.y, a.max.y, b.min.y, b.max.y),
        gap(a.min.z, a.max.z, b.min.z, b.max.z),
    ];
    gaps.iter().all(|gap| *gap >= 0) && gaps.iter().filter(|gap| **gap == 0).count() <= 1
}

/// The part of a building that has nothing to stand on any more. `pieces` is what is left of it, and `others` is all
/// that it could stand on.
fn loose_part(building: &Solid, pieces: &[Solid], legs: &[Solid], others: &[Solid]) -> Option<Solid> {
    if pieces.is_empty() {
        return None;
    }
    let on = |solids: &[Solid], leg: &Solid| {
        let bearing = others.iter().filter(|other| other.max.y == building.min.y && shared(other, leg) > 0);
        bearing
            .map(|other| {
                solids.iter().filter(|piece| piece.min.y == building.min.y).map(|piece| shared(piece, other)).sum::<i64>()
            })
            .sum::<i64>()
    };
    // A bridge needs all of its legs.
    if legs.iter().any(|leg| on(pieces, leg) * i64::from(BEARS) < shared(building, leg)) {
        return round(pieces);
    }
    // From the bottom up: where there is too little of it for what is above.
    let mut heights: Vec<Fp> = pieces.iter().flat_map(|piece| [piece.min.y, piece.max.y]).collect();
    heights.sort_unstable();
    heights.dedup();
    let left = |low: Fp| pieces.iter().filter(|piece| piece.min.y <= low && piece.max.y > low).map(floor_of).sum::<i64>();
    let left: Vec<i64> = heights.iter().map(|low| left(*low)).collect();
    for (index, low) in heights.iter().enumerate() {
        let above = left[index + 1..].iter().max().copied().unwrap_or(0);
        if left[index] * i64::from(BEARS) < above {
            let above: Vec<_> = pieces.iter().filter(|piece| piece.max.y > *low).copied().collect();
            let mut part = round(&above)?;
            part.min.y = part.min.y.max(*low);
            return Some(part);
        }
    }
    // Whatever hangs together with nothing that stands.
    let stands = |piece: &Solid| piece.min.y == building.min.y;
    let mut firm: Vec<bool> = pieces.iter().map(stands).collect();
    loop {
        let more = (0..pieces.len())
            .find(|one| !firm[*one] && pieces.iter().zip(&firm).any(|(other, firm)| *firm && hold(&pieces[*one], other)));
        let Some(more) = more else { break };
        firm[more] = true;
    }
    let first = firm.iter().position(|firm| !firm)?;
    let mut part = vec![pieces[first]];
    let mut rest: Vec<_> = pieces.iter().zip(&firm).filter(|(_, firm)| !**firm).map(|(piece, _)| *piece).collect();
    rest.retain(|piece| *piece != pieces[first]);
    while let Some(next) = rest.iter().position(|piece| part.iter().any(|own| hold(own, piece))) {
        part.push(rest.swap_remove(next));
    }
    round(&part)
}

impl Arena {
    /// The first part of any of these buildings that has to come down.
    fn next_to_fall(&self, buildings: &[Solid]) -> Option<Solid> {
        let within = |piece: &Solid, building: &Solid| {
            piece.min.higher(building.min) == piece.min && piece.max.lower(building.max) == piece.max
        };
        buildings.iter().filter(|building| self.breaks(building)).find_map(|building| {
            let (own, others): (Vec<Solid>, Vec<Solid>) = self.solids.iter().partition(|solid| within(solid, building));
            let whole = own.len() == 1 && own[0] == *building;
            if whole && building.min.y <= 0 {
                return None;
            }
            let legs =
                buildings.iter().filter(|leg| building.min.y > 0 && leg.max.y == building.min.y && shared(leg, building) > 0);
            loose_part(building, &own, &legs.copied().collect::<Vec<_>>(), &others)
        })
    }
}

impl World {
    /// Lets whatever lost its hold come loose. `way` is the way that the last shot went.
    pub(crate) fn undermine(&mut self, by: usize, way: Vec3Fp) {
        /// One thing can bring down the next, but not without end.
        const AT_ONCE: usize = 8;
        for _ in 0..AT_ONCE {
            let Some(block) = self.arena.next_to_fall(&self.ruins.buildings) else { break };
            self.take_out(&block);
            let falling = self.comes_down(block, way, by as u8);
            self.tell(
                by,
                EventKind::WallFalls { block, way: falling.way, swings: falling.swings, low: falling.low, takes: falling.takes },
            );
            self.ruins.falling.push(falling);
        }
        self.drop_what_stood_there(by, way);
    }

    /// Where a loose part goes, and how long that takes.
    fn comes_down(&self, block: Solid, way: Vec3Fp, by: u8) -> Falling {
        let size = block.max - block.min;
        // Not on the one leg that is left.
        let lands = |solid: &&Solid| solid.max.y <= block.min.y && shared(solid, &block) * i64::from(BEARS) > floor_of(&block);
        let below = self.arena.solids.iter().filter(lands).map(|solid| solid.max.y).max().unwrap_or(Fp::ZERO);
        let ahead = if way.x.abs() > way.z.abs() {
            Vec3Fp::new(way.x.signum(), Fp::ZERO, Fp::ZERO)
        } else {
            Vec3Fp::new(Fp::ZERO, Fp::ZERO, way.z.signum())
        };
        let aside = Vec3Fp::new(-ahead.z, Fp::ZERO, ahead.x);
        let is_free = |way: &Vec3Fp| {
            let room = beyond(&block, *way, size.y);
            !self.arena.solids.iter().any(|solid| solid.max.y > CRUSHED && solid.overlaps_from_above(&room))
        };
        let slim = size.y > size.x.max(size.z) * 3 / 2;
        let topples = [ahead, aside, -aside, -ahead].into_iter().filter(|_| slim).find(is_free);
        let seconds = |far: Fp| sqrt_wide(wide_mul(far, Fp::ONE / PULL));
        let hangs = self.hangs_by(&block);
        let drop = mul(seconds((block.min.y - below).max(Fp::ONE)), Fp::SQRT_2);
        let (way, low, takes) = match topples.or(hangs) {
            Some(way) if hangs.is_none() => (way, Fp::ZERO, seconds(size.y) * 3 / 2),
            way => (way.unwrap_or(Vec3Fp::ZERO), below, drop),
        };
        let takes = ticks(takes).max(1);
        Falling { block, way, swings: hangs.is_some(), low, takes, left: takes, by }
    }

    /// For something long that lies on what is left under one end of it: the way to the other end.
    fn hangs_by(&self, block: &Solid) -> Option<Vec3Fp> {
        let (size, middle) = (block.max - block.min, block.middle());
        let bears = |solid: &&Solid| solid.max.y == block.min.y && shared(solid, block) > 0;
        let leg = round(&self.arena.solids.iter().filter(bears).copied().collect::<Vec<_>>())?;
        let along_x = size.x > size.z;
        let (long, from, to, half) =
            if along_x { (size.x, leg.min.x, leg.max.x, middle.x) } else { (size.z, leg.min.z, leg.max.z, middle.z) };
        let one = if to <= half {
            Fp::ONE
        } else if from >= half {
            Fp::NEG_ONE
        } else {
            return None;
        };
        let way = if along_x { Vec3Fp::new(one, Fp::ZERO, Fp::ZERO) } else { Vec3Fp::new(Fp::ZERO, Fp::ZERO, one) };
        (long > size.y * 3).then_some(way)
    }

    /// What stood on a roof that is gone goes to pieces.
    pub(crate) fn drop_what_stood_there(&mut self, by: usize, way: Vec3Fp) {
        let arena = self.arena.clone();
        for (index, prop) in arena.props().iter().enumerate() {
            let foot = prop.solid.min.y;
            if foot <= 0 || self.props[index].broken {
                continue;
            }
            let holds = |solid: &Solid| solid.max.y == foot && solid.overlaps_from_above(&prop.solid);
            if !arena.standing(&self.props).any(|(solid, _)| holds(solid)) {
                self.break_prop(index, way.scaled(fp_int(20)), by);
            }
        }
    }

    /// Everything on its way down is a tick further, and some of it lands.
    pub(crate) fn land_buildings(&mut self) {
        if self.ruins.falling.is_empty() {
            return;
        }
        let mut landed = Vec::new();
        self.ruins.falling.retain_mut(|falling| {
            falling.left -= 1;
            if falling.left == 0 {
                landed.push(falling.clone());
            }
            falling.left > 0
        });
        for falling in landed {
            self.hits_the_ground(&falling);
        }
    }

    fn hits_the_ground(&mut self, falling: &Falling) {
        /// Whoever is higher than this over the ground there got away.
        const HIGH: Fp = fp_int(24);
        let (by, lies) = (usize::from(falling.by), falling.lies());
        self.tell(by, EventKind::WallFell { block: falling.block, lies });
        let top = lies.max.y.min(lies.min.y + HIGH);
        let tuning = self.tuning;
        for victim in 0..self.crowd() {
            let unit = self.unit(victim);
            if !unit.alive
                || unit.position.y >= top
                || unit.position.y + unit.size.height < lies.min.y
                || !lies.under(unit.position.flat(), unit.size.radius)
            {
                continue;
            }
            let push = if falling.swings || falling.way == Vec3Fp::ZERO {
                (unit.position - lies.middle()).flat().normalized()
            } else {
                falling.way.flat()
            };
            self.tell(victim, EventKind::Blasted { damage: tuning.crush_damage, by });
            self.hurt(victim, by, tuning.crush_damage, tuning.crush_impact, push.scaled(tuning.crush_push));
        }
        for prop in 0..self.props.len() {
            let crate::Prop { kind, solid } = self.arena.props()[prop];
            let weak = matches!(kind, PropKind::Cargo | PropKind::Tank | PropKind::Mast | PropKind::Barrier);
            if weak
                && !self.props[prop].broken
                && solid.min.y < top
                && solid.max.y > lies.min.y
                && solid.overlaps_from_above(&lies)
            {
                let out: Vec2Fp = (solid.middle() - lies.middle()).flat().normalized();
                self.break_prop(prop, Vec3Fp::up(fp_int(14)).with_flat(out.scaled(fp_int(30))), by);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Place;
    use crate::combat::Weapon;
    use crate::tuning::Tuning;
    use crate::{Buttons, Input};

    fn colony() -> World {
        let mut world = World::new(Place::Colony.arena(), Tuning::default(), 2);
        world.ruins.breaks = true;
        world
    }

    /// Fires at a wall until something comes loose, and says after how many shots.
    fn shoot_down(world: &mut World, weapon: Weapon, from: Vec3Fp, way: Vec3Fp) -> Option<(usize, Falling)> {
        (1..=20).find_map(|shot| {
            let (share, prop) = world.arena.first_touch(&world.props, from, way)?;
            assert_eq!(prop, None);
            world.break_wall(0, weapon, fp_int(300), from + way.scaled(share), way);
            Some((shot, world.ruins.falling.first()?.clone()))
        })
    }

    fn top_at(world: &World, x: i32, z: i32) -> i32 {
        let here = Vec2Fp::new(fp_int(x), fp_int(z));
        world.arena.solids.iter().filter(|solid| solid.nearest(here) == here).map(|solid| solid.max.y.to_num()).max().unwrap_or(0)
    }

    fn wait(world: &mut World, ticks: u16) {
        for _ in 0..ticks {
            world.step(&[Input { buttons: Buttons::default(), ..Input::default() }; 2]);
        }
    }

    #[test]
    fn a_tower_shot_through_at_its_foot_topples_away_and_crushes_whoever_is_there() {
        let mut world = colony();
        assert_eq!(top_at(&world, 110, 40), 130);
        let (shots, falling) = shoot_down(&mut world, Weapon::Beam, Vec3Fp::ints(20, 10, 40), Vec3Fp::ints(200, 0, 0)).unwrap();
        assert_eq!(shots, 1, "a great beam takes nearly all of its foot");
        assert_eq!(falling.way, Vec3Fp::ints(1, 0, 0));
        assert!(top_at(&world, 110, 40) < 5);
        // Out of the start's way first, and then under it.
        world.mechs[1].position = Vec3Fp::ints(170, 0, 40);
        let armor = world.mechs[1].armor;
        wait(&mut world, falling.takes - 1);
        assert_eq!(world.mechs[1].armor, armor);
        let sum = world.checksum();
        wait(&mut world, 1);
        assert_ne!(world.checksum(), sum);
        assert!(world.ruins.falling.is_empty());
        assert_eq!(world.mechs[1].armor, armor - world.tuning.crush_damage);
        assert!(world.mechs[1].stagger_ticks > 0);
        assert!((120..240).contains(&falling.takes), "{}", falling.takes);
    }

    #[test]
    fn a_gate_and_a_bridge_come_down_without_a_leg() {
        for (leg, top, way) in [((-90, 560), 96, -1), ((-150, 150), 52, 1)] {
            let mut world = colony();
            assert_eq!(top_at(&world, leg.0, leg.1), top);
            let from = Vec3Fp::ints(leg.0, 10, leg.1 + 60);
            let mut shots = 0;
            while world.ruins.falling.is_empty() {
                shoot_down(&mut world, Weapon::Shell, from, Vec3Fp::ints(0, 0, -100));
                shots += 1;
                assert!(shots < 20);
            }
            let bridge = world.ruins.falling.iter().find(|falling| falling.swings).unwrap();
            assert_eq!((bridge.way, bridge.low), (Vec3Fp::ints(way, 0, 0), Fp::ZERO));
            // What is left of the leg, but not of what it bore.
            assert!(top_at(&world, leg.0, leg.1) < top - 9, "{}", top_at(&world, leg.0, leg.1));
        }
    }

    #[test]
    fn nothing_is_left_hanging_in_the_air_and_nothing_comes_down_by_itself() {
        let mut world = colony();
        world.undermine(0, Vec3Fp::ints(1, 0, 0));
        let nothing: [bool; 2] = [world.ruins.falling.is_empty(), world.props.iter().all(|prop| !prop.broken)];
        assert_eq!(nothing, [false, true].map(|_| true), "all of it stands as it was built");
        let mut dice = 7u32;
        let mut roll = |most: i32| {
            dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (dice >> 8) as i32 % most
        };
        let mut fell = 0;
        // The masts, a tower, both gates, a bridge, the stair with containers on it, and a low wall.
        for (x, z) in
            [(110, 40), (240, 190), (240, 280), (-90, 560), (90, -560), (-330, 150), (-240, 150), (-420, 330), (60, 260)]
        {
            let mut world = colony();
            for _ in 0..400 {
                let (aside, across) = (roll(200) - 100, roll(200) - 100);
                let from = Vec3Fp::ints(x + aside, 6 + roll(30), z + across);
                let way = Vec3Fp::ints(-aside * 2 + roll(60) - 30, roll(20) - 10, -across * 2 + roll(60) - 30);
                let Some((share, None)) = world.arena.first_touch(&world.props, from, way) else { continue };
                world.break_wall(0, Weapon::Shell, fp_int(300), from + way.scaled(share), way);
            }
            fell += world.ruins.falling.len();
            nothing_hangs(&world);
        }
        assert!(fell > 6, "{fell}");
    }

    fn nothing_hangs(world: &World) {
        let solids = &world.arena.solids;
        let mut firm: Vec<bool> = solids.iter().map(|solid| solid.min.y <= 0).collect();
        while let Some(more) = (0..solids.len())
            .find(|one| !firm[*one] && solids.iter().zip(&firm).any(|(other, firm)| *firm && hold(&solids[*one], other)))
        {
            firm[more] = true;
        }
        assert!(firm.iter().all(|firm| *firm));
        assert_eq!(world.arena.next_to_fall(&world.ruins.buildings), None);
        for (prop, _) in world.arena.props().iter().zip(&world.props).filter(|(_, state)| !state.broken) {
            let foot = prop.solid.min.y;
            assert!(foot == 0 || world.arena.standing(&world.props).any(|(solid, _)| solid.max.y == foot));
        }
    }

    #[test]
    fn a_light_gun_needs_several_shots_in_one_place() {
        let mut world = colony();
        let (from, way) = (Vec3Fp::ints(700, 10, 900), Vec3Fp::ints(0, 0, -200));
        let shot = |world: &mut World, aside: i32| {
            let from = from + Vec3Fp::ints(aside, 0, 0);
            let (share, _) = world.arena.first_touch(&world.props, from, way).unwrap();
            world.break_wall(0, Weapon::Cannon, fp_int(190), from + way.scaled(share), way);
            world.ruins.holes.len()
        };
        assert_eq!([0, 30, 2, -2, 30, 1].map(|aside| shot(&mut world, aside)), [0, 0, 0, 1, 1, 1]);
    }
}
