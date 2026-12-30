//! What a mech does by itself that flies at a wall on its afterburner with the blade out: it swings, cuts whatever stands there in
//! two, and bursts out on the other side as fast as it went in.
//!
//! Any building will do. It becomes a [`Landmark`] of its own the moment that a mech is about to go through it, and comes apart as
//! those do that a blade cuts (`topple.rs`): a slim one topples over to the side, a wide one slips down along the cut, and one that
//! holds up something stays where it is. The mech leaves a way through it that others can take, and shots too. What was cut
//! once can be burst through again. The ground holds, and so does all that is flat enough to be a floor: it hops over the edge of
//! that, or dives under it.
//!
//! Smaller things that a blade goes through fall to it on the way, and so do light mechs. A full mech is not its business.

use crate::arena::{Arena, Place, Solid, Stuff};
use crate::combat::Weapon;
use crate::holes::{MOST, around, meet};
use crate::hulks::Hulk;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, per_tick, yaw_of};
use crate::mech::{Mech, forward};
use crate::props::PropKind;
use crate::rip::side as side_of;
use crate::topple::{Fate, Footing, Landmark, Left};
use crate::units::Size;
use crate::world::{Checksum, EventKind, World};
use std::sync::Arc;

/// How many ticks ahead it looks, which is how long the arm has to come round.
const AHEAD: i32 = 12;
/// How fast it has to be once the engines have burned out, and how fast it is at least until it is out again.
const FAST: Fp = fp_int(240);
const LEAST: Fp = fp_int(180);
/// How squarely it has to come at a wall, as a sine. Otherwise it slides along that.
const SQUARE: Fp = Fp::lit("0.3");
/// How high over the feet the blade goes in, and how much of a building there has to be under the cut and over it.
const HAND: Fp = fp_int(12);
const UNDER: Fp = fp_int(10);
const OVER: Fp = fp_int(12);
/// How far the cut rises for each metre, and to each side at the most.
const RISES: Fp = Fp::lit("0.24");
const HIGHEST: Fp = fp_int(9);
/// Half as wide as the way that it leaves, and how much higher than its feet that is.
pub const WIDE: Fp = fp_int(10);
const HIGH: Fp = fp_int(22);
/// What is flatter than this, and wider than that, is a floor.
const FLAT: Fp = fp_int(20);
const FLOOR: Fp = fp_int(70);
/// How far to the side of its way the blade reaches, and how far in front.
const REACH: Fp = fp_int(15);
const FRONT: Fp = fp_int(14);
/// Ticks after which a swing is over, and how many more than it needs at its slowest somebody may be in a wall.
const FOLLOWS: u16 = 9;
const SPARE: u16 = 10;
/// So many blocks at the most are left of all that was cut. After that nobody else fits through where a mech went.
const PIECES: usize = 500;

/// What is in its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meets {
    /// A building, by its place in [`Arena::landmarks`]. It is cut along the line, or was `before`.
    Building { landmark: usize, before: bool },
    /// One that shots have made holes in already.
    Holed(Solid),
    /// A wreck that floats at an angle, by its place in [`Arena::hulks`]. It is torn open, and hangs there as it did.
    Hulk(usize),
    /// Something small.
    Thing,
}

/// One swing on the way through something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Burst {
    pub by: u8,
    pub goal: Meets,
    /// The block that it gets to.
    block: Solid,
    /// The line that the blade draws on it, if it is large enough to be cut.
    pub line: Option<[Vec3Fp; 2]>,
    /// Where the blade meets it, and the way out of the wall there.
    pub at: Vec3Fp,
    pub out: Vec3Fp,
    /// The feet of the mech where it goes in and where it comes out.
    pub path: [Vec3Fp; 2],
    /// The side that the top goes to.
    aside: Vec2Fp,
    /// Ticks until it is there, and how many are over.
    pub comes: u16,
    pub age: u16,
}

/// The way that somebody burst through a building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Passage {
    pub landmark: usize,
    pub path: [Vec3Fp; 2],
}

/// The way that somebody burst through a wreck that floats at an angle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bore {
    /// Which one of the [`Arena::hulks`](crate::Arena::hulks).
    pub hulk: usize,
    pub path: [Vec3Fp; 2],
}

impl Bore {
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        sum.add(self.hulk as i64);
        self.path.into_iter().for_each(|at| sum.vec3(at));
    }
}

impl Burst {
    fn way(&self) -> Vec3Fp {
        (self.path[1] - self.path[0]).normalized()
    }

    /// Whether the mech is in there.
    pub fn is_in(&self) -> bool {
        self.goal != Meets::Thing && self.age >= self.comes
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { by, goal, block, line, at, out, path, aside, comes, age } = self;
        match goal {
            Meets::Building { landmark, before } => sum.add((*landmark as i64) << 1 | i64::from(*before)),
            Meets::Holed(solid) => [solid.min, solid.max].into_iter().for_each(|at| sum.vec3(at)),
            Meets::Hulk(hulk) => sum.add(-2 - *hulk as i64),
            Meets::Thing => sum.add(-1),
        }
        [block.min, block.max].into_iter().for_each(|at| sum.vec3(at));
        line.iter().flatten().chain([at, out]).chain(path).for_each(|at| sum.vec3(*at));
        sum.fp(aside.x);
        sum.fp(aside.z);
        [*by as u16, *comes, *age].into_iter().for_each(|value| sum.add(i64::from(value)));
    }
}

impl Passage {
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        sum.add(self.landmark as i64);
        self.path.into_iter().for_each(|at| sum.vec3(at));
    }

    /// It as boxes, because blocks have no other holes. At an angle they are a row of them.
    fn boxes(&self) -> Vec<Solid> {
        let [from, to] = self.path;
        let gap = to - from;
        let along_x = gap.x.abs() > gap.z.abs();
        let shifts = if along_x { gap.z } else { gap.x }.abs().max(gap.y.abs());
        let count = (shifts / 9).to_num::<i32>().clamp(0, 7) + 1;
        let each = gap.scaled(Fp::ONE / count);
        let half = Vec3Fp::new(WIDE, Fp::ZERO, WIDE);
        // Whole metres, so that no splinters are left between them.
        let whole = |v: Vec3Fp| Vec3Fp::new(v.x.round(), v.y.round(), v.z.round());
        let one = |step: i32| {
            let ends = [from + each.scaled(fp_int(step)), from + each.scaled(fp_int(step + 1))];
            let [low, high] = [ends[0].lower(ends[1]), ends[0].higher(ends[1])];
            Solid { min: whole(low - half - Vec3Fp::up(Fp::ONE)), max: whole(high + half + Vec3Fp::up(HIGH)) }
        };
        (0..count).map(one).collect()
    }
}

/// Where the middle of a mech goes into a block and comes out of it that flies this way from here with its feet: how far off
/// that is. Nothing if it misses, or only comes down on its roof.
fn through(solid: &Solid, from: Vec3Fp, way: Vec3Fp, step: Fp) -> Option<[Fp; 2]> {
    let size = Size::MECH;
    let room = Vec3Fp::new(size.radius, Fp::ZERO, size.radius);
    let (min, max) = (solid.min - room - Vec3Fp::up(size.height), solid.max + room - Vec3Fp::up(step));
    let (mut first, mut last, mut level) = (Fp::MIN, Fp::MAX, Fp::MIN);
    for (axis, from, way, min, max) in
        [(0, from.x, way.x, min.x, max.x), (1, from.y, way.y, min.y, max.y), (2, from.z, way.z, min.z, max.z)]
    {
        if way.abs() < Fp::lit("0.01") {
            if from <= min || from >= max {
                return None;
            }
            continue;
        }
        let share = |to: Fp| (to - from).saturating_div(way);
        let (a, b) = (share(min), share(max));
        let near = a.min(b);
        if axis == 1 {
            level = near;
        }
        first = first.max(near);
        last = last.min(a.max(b));
    }
    (first < last && last > 0 && level < first).then_some([first, last])
}

impl Arena {
    /// Whether a blade goes through this block at all.
    pub fn is_cut(&self, index: usize) -> bool {
        let solid = &self.solids[index];
        // The waves of the frozen sea are all of one piece.
        let holds = self.stuff(index) == Stuff::Ice && self.place == Place::FrozenSea;
        !holds && solid.max.y > fp_int(5) && !is_floor(solid) && self.is_plain(solid)
    }

    /// Whether nothing in a mission depends on this block. Elsewhere that is all of them. The hulls of ships and the walls
    /// of a fortress hold, or somebody would be past a gate, or outside.
    fn is_plain(&self, solid: &Solid) -> bool {
        let size = solid.max - solid.min;
        let within = |wide: i32, high: i32| size.x.max(size.z) <= wide && size.y >= 20 && size.y <= high;
        match self.place {
            Place::Outskirts => solid.min.y == 0 && within(100, 430),
            // What stands in its yards. Rocks and walls stand on the ground.
            Place::Cape => solid.min.y > 0 && within(170, 130),
            Place::Spaceport => solid.min.y == 0 && within(180, 160),
            place => !Place::OF_MISSIONS.contains(&place),
        }
    }

    /// The blocks of something that is all of one piece, if this is one of them, and where that stands. It is too large to be
    /// cut through, but somebody gets through a part of it.
    fn one_piece(&self, block: &Solid) -> Option<(Vec<Solid>, Vec3Fp)> {
        // What floats level has one model, whatever it is made of.
        if let Some(hulk) = self.hulks.iter().find(|hulk| hulk.level && hulk.solids().any(|own| own == *block)) {
            return Some((hulk.solids().collect(), hulk.middle));
        }
        // The pillars under the refinery's decks hang from those.
        if self.place == Place::Refinery && block.min.y == 0 && block.max.x - block.min.x == 36 {
            return Some((vec![*block], Vec3Fp::up(block.max.y).with_flat(block.middle().flat())));
        }
        /// So much sets its model apart from all else that is drawn from the middle: see mech-art's tether.rs.
        const FOOT: Vec3Fp = Vec3Fp { x: Fp::ZERO, y: Fp::lit("-0.2"), z: Fp::ZERO };
        // The foot of the cable up to space: what stands in the very middle, and four legs round it.
        let is_foot = |block: &Solid| {
            let middle = block.middle().flat();
            let leg = middle.x.abs() == 70 && middle.z.abs() == 70 && block.max.x - block.min.x == 44;
            middle == Vec2Fp::ZERO || leg
        };
        let foot = || self.solids.iter().filter(|block| is_foot(block)).copied().collect();
        (self.place == Place::Tether && is_foot(block)).then(|| (foot(), FOOT))
    }

    /// A building with all that stands on it and on nothing else, and whether it holds up something, or hangs.
    fn stack(&self, block: Solid) -> (Vec<Solid>, bool) {
        let on = |above: &Solid, below: &Solid| above.min.y == below.max.y && above.overlaps_from_above(below);
        let mut stack = vec![block];
        let mut holds = block.min.y > self.floor.max(Fp::ZERO) && !self.solids.iter().any(|below| on(&block, below));
        let mut next = 0;
        while next < stack.len() {
            for above in self.solids.iter().filter(|above| on(above, &stack[next])).copied().collect::<Vec<_>>() {
                let alone = self.solids.iter().filter(|below| on(&above, below)).all(|below| stack.contains(below));
                if alone && !stack.contains(&above) {
                    stack.push(above);
                } else {
                    holds |= !alone;
                }
            }
            next += 1;
        }
        stack.sort_by_key(|block| block.min.y);
        (stack, holds)
    }
}

impl Mech {
    /// Lifts it over the edge of a floor that it would stop dead at, or lowers it under that, before it gets there.
    fn clear_the_edge(&mut self, edge: &Solid, far: Fp, speed: Fp, floor: Fp) {
        /// The most of it in one tick.
        const MOST: Fp = fp_int(4);
        let left = ((far / speed.max(Fp::ONE)).to_num::<i32>() - 1).max(1);
        let (up, down) = (edge.max.y - self.position.y, self.position.y + Size::MECH.height - edge.min.y);
        let over = up <= down || self.position.y - down < floor.max(Fp::ZERO);
        let gap = if over { up } else { down } / left;
        self.position.y += if over { gap.min(MOST) } else { -gap.min(MOST) };
        self.grounded &= !over;
    }

    /// Whether it cuts its way through whatever comes.
    fn bursts(&self) -> bool {
        let flies = self.burn_ticks > 0 || self.coasting && self.velocity.flat().length() > FAST;
        self.alive() && flies && self.blade.lit() && !self.blade.lunging() && self.stagger_ticks == 0 && !self.grab.busy()
    }
}

impl World {
    /// The swing of this mech on its way through something, the one that is nearest to being there if there are more.
    pub fn bursts(&self, index: usize) -> Option<&Burst> {
        let own = self.ruins.bursts.iter().filter(|burst| usize::from(burst.by) == index && burst.age < burst.comes + FOLLOWS);
        own.min_by_key(|burst| (burst.age > burst.comes + 3, burst.age.abs_diff(burst.comes)))
    }

    /// Whether this mech is in a building just now, on its way through.
    pub fn is_in_a_wall(&self, index: usize) -> bool {
        self.ruins.bursts.iter().any(|burst| usize::from(burst.by) == index && burst.is_in())
    }

    /// Looks where each mech is headed, and lets it into what it gets to in this tick.
    pub(crate) fn begin_bursts(&mut self) {
        if self.tuning.topple_on <= 0 {
            return;
        }
        for index in 0..self.mechs.len() {
            let bursts = self.mechs[index].bursts();
            if bursts {
                self.mow_down(index);
            }
            // Whoever brakes in there still has to get out, whatever is behind the wall.
            if bursts || self.is_in_a_wall(index) {
                self.look_ahead(index);
            }
        }
        for number in 0..self.ruins.bursts.len() {
            self.keep_time(number);
            let burst = self.ruins.bursts[number].clone();
            let (by, at) = (usize::from(burst.by), burst.at);
            if burst.age == 1 {
                self.tell(by, EventKind::BladeRaised { strike: crate::Strike::Sweep });
            }
            if burst.age != burst.comes {
                continue;
            }
            self.tell(by, EventKind::BladeSwung { strike: crate::Strike::Sweep });
            if burst.goal != Meets::Thing {
                self.go_in(&burst);
                self.tell(by, EventKind::BurstIn { at, way: burst.way() });
            }
        }
    }

    /// It is a tick later. How fast a mech gets there changes on the way, and so does where it goes in.
    fn keep_time(&mut self, number: usize) {
        /// How much further it may get in the next tick than in the last one.
        const FASTER: Fp = Fp::lit("1.2");
        let burst = &self.ruins.bursts[number];
        let index = usize::from(burst.by);
        let mech = &self.mechs[index];
        let (from, way, speed) = (mech.position, mech.velocity.normalized(), per_tick(mech.velocity.length()));
        let ahead = self.still_ahead(index, burst);
        let burst = &mut self.ruins.bursts[number];
        burst.age += 1;
        if burst.goal == Meets::Thing || burst.age > burst.comes {
            return;
        }
        if let Some([enter, leave]) = ahead {
            burst.path = [enter, leave].map(|far| from + way.scaled(far));
            let left = if enter <= speed + FASTER { 0 } else { (enter / speed.max(Fp::ONE)).to_num::<u16>().max(1) };
            burst.comes = burst.age + left;
        } else {
            // It turned away, or got past.
            burst.comes = burst.age + 1;
        }
    }

    /// The blocks that this mech is let through for now.
    pub(crate) fn lets_through(&self, index: usize) -> Vec<Solid> {
        let own = self.ruins.bursts.iter().filter(|burst| usize::from(burst.by) == index && burst.is_in());
        let within = |solid: &Solid, all: &Solid| solid.min.higher(all.min) == solid.min && solid.max.lower(all.max) == solid.max;
        own.flat_map(|burst| match burst.goal {
            Meets::Building { landmark, .. } => {
                self.ruins.pieces.iter().filter(|piece| piece.landmark == landmark).map(|piece| piece.solid).collect()
            }
            Meets::Holed(all) => self.arena.solids.iter().filter(|solid| within(solid, &all)).copied().collect(),
            Meets::Hulk(_) | Meets::Thing => Vec::new(),
        })
        .collect()
    }

    /// Ends those that are out again, and keeps the others going.
    pub(crate) fn finish_bursts(&mut self) {
        let inside: Vec<u8> = self.ruins.bursts.iter().filter(|burst| burst.is_in()).map(|burst| burst.by).collect();
        for burst in std::mem::take(&mut self.ruins.bursts) {
            let index = usize::from(burst.by);
            let mech = &self.mechs[index];
            let able = mech.alive() && mech.stagger_ticks == 0;
            if burst.goal == Meets::Thing {
                if able && burst.age < burst.comes + FOLLOWS {
                    self.ruins.bursts.push(burst);
                }
                continue;
            }
            if !burst.is_in() {
                // It may have turned away since.
                if (mech.bursts() || inside.contains(&burst.by)) && self.still_ahead(index, &burst).is_some() {
                    self.ruins.bursts.push(burst);
                }
                continue;
            }
            let (way, long) = (burst.way(), (burst.path[1] - burst.path[0]).length());
            // Should anything hold them, they are free to go back.
            let most = (long / per_tick(LEAST)).to_num::<u16>() + SPARE;
            let gone = (mech.position - burst.path[0]).dot(way);
            if mech.alive() && gone < long && burst.age < burst.comes + most {
                let slow = mech.velocity.dot(way) < LEAST;
                if slow {
                    let mech = &mut self.mechs[index];
                    mech.velocity = way.scaled(LEAST);
                }
                self.ruins.bursts.push(burst);
                continue;
            }
            self.step_up_onto(index, burst.path[1].y);
            let at = self.mechs[index].middle();
            self.tell(index, EventKind::BurstOut { at, way });
            if burst.age < burst.comes + FOLLOWS {
                // The arm still has to come round.
                self.ruins.bursts.push(Burst { goal: Meets::Thing, ..burst });
            }
        }
    }

    /// Nobody is stopped in a wall, so whoever strikes in there or runs out of fuel can sink into a floor that they would have come
    /// out over. They are put back on top of that, or it would throw them out at its nearest edge, however far off that is.
    fn step_up_onto(&mut self, index: usize, height: Fp) {
        let (at, size) = (self.mechs[index].position, Size::MECH);
        let is_in = |solid: &Solid| {
            solid.max.y > at.y && solid.max.y <= height && solid.min.y < at.y + size.height && solid.under(at.flat(), size.radius)
        };
        let floor = self.arena.solids.iter().filter(|solid| is_in(solid)).map(|solid| solid.max.y).max();
        if let Some(floor) = floor.filter(|_| self.mechs[index].alive()) {
            self.mechs[index].position.y = floor;
        }
    }

    /// How far it still is to where it goes into what it is about to cut, and to where it comes out. Nothing if it turned away.
    fn still_ahead(&self, index: usize, burst: &Burst) -> Option<[Fp; 2]> {
        let mech = &self.mechs[index];
        let (from, way) = (mech.position, mech.velocity.normalized());
        match burst.goal {
            Meets::Hulk(hulk) => through_hulk(&self.arena.hulks[hulk], from, way),
            _ => through(&burst.block, from, way, self.rigs[index].body.step_height),
        }
    }

    /// The tilted wrecks in its way.
    fn look_for_hulks(&mut self, index: usize, far: Fp) {
        let mech = &self.mechs[index];
        let (from, way, speed) = (mech.position, mech.velocity.normalized(), per_tick(mech.velocity.length()));
        let near = |hulk: &Hulk| {
            let room = hulk.reach + far + fp_int(20);
            !hulk.level && hulk.blocks.len() < PIECES && (hulk.middle - from).length() < room
        };
        let all = self.arena.hulks.iter().enumerate().filter(|(_, hulk)| near(hulk));
        let all =
            all.filter_map(|(number, hulk)| Some((number, through_hulk(hulk, from, way).filter(|[enter, _]| *enter < far)?)));
        for (number, [enter, leave]) in all.collect::<Vec<_>>() {
            let goal = Meets::Hulk(number);
            if self.ruins.bursts.iter().any(|burst| usize::from(burst.by) == index && burst.goal == goal) {
                continue;
            }
            let path = [enter, leave].map(|far| from + way.scaled(far));
            let at = path[0] + Vec3Fp::up(HAND);
            let comes = (enter.max(Fp::ZERO) / speed.max(Fp::ONE)).to_num::<u16>().max(1);
            let out = Vec3Fp::ZERO.with_flat(-way.flat().normalized());
            let block = Solid { min: at, max: at };
            let aside = Vec2Fp::new(-out.z, out.x);
            self.ruins.bursts.push(Burst { by: index as u8, goal, block, line: None, at, out, path, aside, comes, age: 0 });
        }
    }

    /// Everything in its way that it gets to soon. Some stand in each other, so the first is not enough.
    fn look_ahead(&mut self, index: usize) {
        let mech = &self.mechs[index];
        let (from, speed) = (mech.position, per_tick(mech.velocity.length()));
        let (way, step) = (mech.velocity.normalized(), self.rigs[index].body.step_height);
        let far = speed * AHEAD;
        let (known, floor) = (self.lets_through(index), self.arena.floor);
        let near = |solid: &Solid| {
            let gap = solid.nearest(from.flat()) - from.flat();
            gap.x.abs().max(gap.z.abs()) < far + fp_int(12) && !known.contains(solid)
        };
        let all = self.arena.solids.iter().enumerate().filter(|(_, solid)| near(solid));
        let all = all.filter_map(|(block, solid)| Some((through(solid, from, way, step)?, block)));
        // What fell is no floor, however flat it lies.
        let lies = |solid: &Solid| self.ruins.pieces.iter().any(|piece| piece.solid == *solid);
        let mut all: Vec<([Fp; 2], Solid, bool)> = all
            .filter(|([enter, _], _)| *enter < far)
            .map(|(there, block)| (there, self.arena.solids[block], self.arena.is_cut(block) || lies(&self.arena.solids[block])))
            .collect();
        all.sort_by_key(|(there, ..)| *there);
        if let Some(([enter, _], solid, _)) = all.first().filter(|(_, solid, _)| is_floor(solid) && !lies(solid)) {
            self.mechs[index].clear_the_edge(solid, *enter, speed, floor);
        }
        // A clash comes first.
        let side = self.side(index);
        let ahead = |other: usize| {
            let other = &self.mechs[other];
            let gap = other.position - from;
            (other.alive() && gap.normalized().dot(way) > Fp::lit("0.9")).then(|| gap.length())
        };
        let foe = (0..self.mechs.len()).filter(|other| self.side(*other) != side).filter_map(ahead).min().unwrap_or(Fp::MAX);
        // A mission's wrecks are its goal.
        if !Place::OF_MISSIONS.contains(&self.arena.place) {
            self.look_for_hulks(index, far.min(foe));
        }
        for ([enter, leave], solid, is_cut) in all {
            let path = [enter, leave].map(|far| from + way.scaled(far));
            let (out, wide) = side_of(&solid, path[0]);
            if foe < enter || !is_cut || -out.dot(way.flat()) < SQUARE {
                return;
            }
            let Some((goal, line, aside)) = self.how_to_cut(index, solid, path[0], out, wide) else { return };
            let same = |other: &Meets| match (other, &goal) {
                (Meets::Building { landmark, .. }, Meets::Building { landmark: own, .. }) => landmark == own,
                _ => *other == goal,
            };
            if self.ruins.bursts.iter().any(|burst| usize::from(burst.by) == index && same(&burst.goal)) {
                continue;
            }
            let comes = (enter.max(Fp::ZERO) / speed.max(Fp::ONE)).to_num::<u16>().max(1);
            let at = Vec3Fp::up(path[0].y + HAND).with_flat(solid.nearest(path[0].flat()));
            let out = Vec3Fp::ZERO.with_flat(out);
            self.ruins.bursts.push(Burst { by: index as u8, goal, block: solid, line, at, out, path, aside, comes, age: 0 });
        }
    }

    /// What it does to this block: the line that it cuts it along, and the side that what is over that goes to.
    fn how_to_cut(
        &mut self,
        index: usize,
        solid: Solid,
        at: Vec3Fp,
        out: Vec2Fp,
        wide: Fp,
    ) -> Option<(Meets, Option<[Vec3Fp; 2]>, Vec2Fp)> {
        // Whoever goes along the line has the wall on their right.
        let along = Vec2Fp::new(-out.z, out.x);
        if let Some(piece) = self.ruins.pieces.iter().find(|piece| piece.solid == solid) {
            return Some((Meets::Building { landmark: piece.landmark, before: true }, None, along));
        }
        let known = self.arena.landmark_of(&solid);
        if known.is_none() && !self.ruins.buildings.is_empty() && !self.ruins.buildings.contains(&solid) {
            let within = |all: &&Solid| all.min.lower(solid.min) == all.min && all.max.higher(solid.max) == all.max;
            let all = self.ruins.buildings.iter().find(within)?;
            return (self.ruins.holes.len() < MOST).then_some((Meets::Holed(*all), None, along));
        }
        let landmark = known.unwrap_or_else(|| {
            let foot = self.arena.one_piece(&solid);
            let (blocks, holds) = foot.as_ref().map_or_else(|| self.arena.stack(solid), |(blocks, _)| (blocks.clone(), true));
            // A gun on the roof would be left in the air.
            let manned = |block: &Solid| {
                self.fixtures().iter().any(|gun| gun.position.y >= block.max.y && block.under(gun.position.flat(), Fp::ONE))
            };
            let holds = holds || blocks.iter().any(manned);
            let ice =
                self.arena.solids.iter().position(|one| *one == solid).is_some_and(|one| self.arena.stuff(one) == Stuff::Ice);
            let slides = if holds { Fp::ZERO } else { (wide / 14).clamp(fp_int(3), fp_int(6)) };
            let arena = Arc::make_mut(&mut self.arena);
            arena.landmarks.push(Landmark {
                blocks,
                fate: Fate::Slips,
                ice,
                slides,
                made: true,
                foot: foot.map(|(_, foot)| foot),
            });
            arena.landmarks.len() - 1
        });
        let goal = Meets::Building { landmark, before: false };
        let mark = self.arena.landmarks[landmark].clone();
        if mark.fate == Fate::Drops {
            let part = mark.blocks.iter().position(|block| *block == solid)?;
            let (line, _) = mark.cut_from(part, at)?;
            return Some((goal, Some(line), -out));
        }
        let (foot, top) = (mark.blocks[0].min.y, mark.blocks[0].min.y + mark.height());
        // At the middle of the wall it is as high as it has to be for the blade to go in at the height of the hand.
        let (low, high) = (foot + UNDER, top - OVER);
        if low >= high || mark.foot.is_some() {
            return Some((goal, None, along));
        }
        let middle = solid.middle().flat() + out.scaled(half_deep(&solid, out));
        let off = (at.flat() - middle).dot(along);
        // It goes down to this side first, and to the other one if there is no room.
        let first = if (self.tick / 32).is_multiple_of(2) { Fp::ONE } else { Fp::NEG_ONE };
        let lines = [first, -first].map(|down| {
            let hand = (at.y + HAND + mul(mul(off, RISES), down)).clamp(low, high);
            let half = mul(wide / 2, RISES).min(HIGHEST).min(hand - foot - fp_int(5)).min(top - hand - fp_int(5));
            let rise = Vec3Fp::up(-mul(half, down)).with_flat(along.scaled(wide / 2));
            let hand = Vec3Fp::up(hand).with_flat(middle);
            ([hand - rise, hand + rise], along.scaled(down))
        });
        let slim = |line: [Vec3Fp; 2]| {
            let base = mark.blocks[0].max - mark.blocks[0].min;
            top - line[0].y.max(line[1].y) > base.x.max(base.z) && mark.slides > 0
        };
        if mark.made {
            let tall = Landmark { fate: Fate::Topples, ..mark.clone() };
            let free = lines.into_iter().find(|(line, aside)| {
                let wear = crate::Wear { cut: Some(*line), ..Default::default() };
                let lane = self.goes_down(index, landmark, &tall.loose(&wear), *aside);
                slim(*line) && lane.way().dot(*aside) > Fp::lit("0.6") && self.is_free(landmark, &lane)
            });
            let fate = if free.is_some() { Fate::Topples } else { Fate::Slips };
            Arc::make_mut(&mut self.arena).landmarks[landmark].fate = fate;
            let (line, aside) = free.unwrap_or(lines[0]);
            return Some((goal, Some(line), aside));
        }
        let (line, aside) = lines[0];
        Some((goal, Some(line), aside))
    }

    /// The blade is in it, and the mech right behind.
    fn go_in(&mut self, burst: &Burst) {
        let (by, way) = (usize::from(burst.by), burst.way());
        let relief = self.rigs[by].body.blade_relief / 100;
        self.cool_blade(by, relief);
        let landmark = match burst.goal {
            Meets::Building { landmark, before } => {
                if !before && matches!(self.wear(landmark).footing, Footing::Stands | Footing::Cracked) {
                    let blocks = self.arena.landmarks[landmark].blocks.clone();
                    self.loosen(by, landmark, burst.aside, burst.line);
                    // It is no longer what stands or falls with the holes in it.
                    let left = self.ruins.buildings.iter().filter(|building| !blocks.contains(building));
                    self.ruins.buildings = left.copied().collect();
                }
                landmark
            }
            Meets::Holed(all) => {
                let [from, to] = burst.path;
                let long = (to - from).length();
                for step in 0..(long / 18).to_num::<i32>() + 1 {
                    let at = from + way.scaled(fp_int(step * 18)) + Vec3Fp::up(fp_int(9));
                    let inside = at + way.scaled(fp_int(9));
                    let block = self.arena.solids.iter().position(|solid| {
                        solid.min.higher(all.min) == solid.min
                            && solid.closest(inside) == inside
                            && !self.arena.firm.contains(solid)
                    });
                    if let Some(block) = block.filter(|_| self.ruins.holes.len() < MOST) {
                        self.open_wall(by, block, at, way, (11, 11));
                    }
                }
                return;
            }
            Meets::Hulk(hulk) => {
                let [from, to] = burst.path;
                self.ruins.bores.push(Bore { hulk, path: burst.path });
                let arena = Arc::make_mut(&mut self.arena);
                arena.hulks[hulk].bore(from, to);
                return;
            }
            Meets::Thing => return,
        };
        let passage = Passage { landmark, path: burst.path };
        self.ruins.passages.push(passage);
        if self.arena.landmarks[landmark].fate != Fate::Drops && self.ruins.pieces.len() < PIECES {
            self.open_up(&passage);
        }
    }

    /// Takes the way of a mech out of what is left of a building.
    fn open_up(&mut self, passage: &Passage) {
        let holes = passage.boxes();
        let (own, others): (Vec<Left>, Vec<Left>) =
            self.ruins.pieces.iter().partition(|piece| piece.landmark == passage.landmark);
        let mut left = own.clone();
        for hole in &holes {
            left = left
                .into_iter()
                .flat_map(|piece| {
                    let solids = if meet(&piece.solid, hole) { around(piece.solid, hole) } else { vec![piece.solid] };
                    solids.into_iter().map(move |solid| Left { solid, ..piece })
                })
                .collect();
        }
        let ice = self.arena.landmarks[passage.landmark].ice;
        let solids = |pieces: &[Left]| pieces.iter().map(|piece| piece.solid).collect::<Vec<_>>();
        self.arena = Arc::new(Arena::clone(&self.arena).with_changed(&solids(&own), &solids(&left), ice));
        self.ruins.pieces = others.into_iter().chain(left).collect();
    }

    /// Cuts down whatever small stands in its way.
    fn mow_down(&mut self, index: usize) {
        let mech = &self.mechs[index];
        let (middle, way, speed) = (mech.middle(), mech.velocity.normalized(), per_tick(mech.velocity.length()));
        let far = speed * AHEAD + FRONT;
        // The arm that holds a rocket is a tower to everybody else.
        let town = self.arena.place == Place::Outskirts;
        let is_house = |kind: PropKind| town && matches!(kind, PropKind::House | PropKind::Tower);
        // How far in front it is, if the blade gets there.
        let ahead = |solid: &Solid| {
            let near = solid.closest(middle) - middle;
            if near.x.abs().max(near.y.abs()).max(near.z.abs()) > far {
                return None;
            }
            let along = near.dot(way);
            let at = solid.closest(middle + way.scaled(along.max(Fp::ZERO)));
            let off = (at - middle) - way.scaled((at - middle).dot(way));
            (along > -FRONT && along < far && off.length() < REACH).then_some((along, at))
        };
        let props = self.arena.props().iter().enumerate();
        let props = props.filter(|(prop, one)| !self.props[*prop].broken && (one.kind.is_cut() || is_house(one.kind)));
        let props: Vec<_> = props.filter_map(|(prop, one)| Some((ahead(&one.solid)?, prop))).collect();
        let side = self.side(index);
        let light = (self.mechs.len()..self.first_fixture()).filter_map(|unit| {
            let one = self.unit(unit);
            let half = Vec3Fp::new(one.size.radius, one.size.height / 2, one.size.radius);
            let solid = Solid { min: one.middle() - half, max: one.middle() + half };
            (one.alive && one.side != side).then(|| ahead(&solid)).flatten().map(|there| (there, unit))
        });
        let light: Vec<_> = light.collect();
        let first = props.iter().chain(&light).map(|(there, _)| *there).min_by_key(|(along, _)| *along);
        let Some((along, at)) = first else { return };
        if self.bursts(index).is_none() {
            let comes = ((along - FRONT).max(Fp::ZERO) / speed.max(Fp::ONE)).to_num::<u16>().max(1);
            let out = Vec3Fp::ZERO.with_flat(-way.flat().normalized());
            let feet = self.mechs[index].position;
            let path = [feet + way.scaled(along), feet + way.scaled(along + FRONT)];
            let burst = Burst {
                by: index as u8,
                goal: Meets::Thing,
                block: Solid { min: at, max: at },
                line: None,
                at,
                out,
                path,
                aside: out.flat(),
                comes,
                age: 0,
            };
            self.ruins.bursts.push(burst);
        }
        let there = |along: Fp| along < speed + FRONT;
        for ((along, _), prop) in props {
            if there(along) && !self.props[prop].broken {
                self.take_down(prop, self.mechs[index].velocity, index, true);
            }
        }
        for ((along, at), unit) in light {
            // Once is enough for one of them.
            if there(along) && self.unit(unit).alive {
                let body = self.rigs[index].body;
                let away = forward(yaw_of(way.flat()));
                self.sear(unit, index, Weapon::Blade, at, body.lunge_damage, body.lunge_impact, away.scaled(body.lunge_push));
                self.cool_blade(index, body.blade_relief / 400);
            }
        }
    }
}

/// How far it is to where a mech's body meets a tilted wreck on this way, and to where it is out of it again.
fn through_hulk(hulk: &Hulk, from: Vec3Fp, way: Vec3Fp) -> Option<[Fp; 2]> {
    /// From one place where it is looked at to the next, and how much room a body needs there.
    const STEP: Fp = fp_int(5);
    const ROOM: Fp = fp_int(6);
    let heights = [fp_int(4), fp_int(9), fp_int(14)];
    let meets = |far: Fp| heights.iter().any(|height| hulk.is_near(from + way.scaled(far) + Vec3Fp::up(*height), ROOM));
    // Only where the way is near it at all.
    let middle = (hulk.middle - from).dot(way);
    let (first, last) = ((middle - hulk.reach - ROOM).max(Fp::ZERO), middle + hulk.reach + ROOM);
    if last <= first {
        return None;
    }
    let steps = ((last - first) / STEP).to_num::<i32>() + 1;
    let mut inside = (0..=steps).map(|step| first + STEP * step).filter(|far| meets(*far));
    let enter = inside.next()?;
    let leave = inside.next_back().unwrap_or(enter);
    Some([(enter - STEP).max(Fp::ZERO), leave + STEP])
}

/// Whether people stand on it more than it stands in their way.
fn is_floor(solid: &Solid) -> bool {
    let size = solid.max - solid.min;
    size.y < FLAT && size.x.min(size.z) > FLOOR
}

fn half_deep(solid: &Solid, out: Vec2Fp) -> Fp {
    let size = solid.max - solid.min;
    if out.x == 0 { size.z / 2 } else { size.x / 2 }
}
