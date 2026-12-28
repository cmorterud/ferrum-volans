//! The way that a blade goes through something as large as a tower: its mech flies along the wall with the blade buried in it,
//! from one side to the other.
//!
//! A strike does this by itself if there is one of the great towers or bridges in front of it and no enemy. The mech goes to
//! the right end of the wall, turns its sword arm to it, and runs along. As the blade comes out at the other end, what it cut
//! comes loose (`topple.rs`). A stagger ends it before that, and so does a dash.

use crate::arena::Solid;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, yaw_of};
use crate::mech::{Buttons, Input, Mech, forward};
use crate::topple::{Fate, Footing, Landmark, NEAR};
use crate::tuning::Tuning;
use crate::units::Size;
use crate::world::{Checksum, EventKind, World};

/// How far off a wall may be for a strike to go for it, and how far in front.
const SEES: Fp = fp_int(48);
const AHEAD: Fp = Fp::lit("0.7");
/// How far from the wall the mech's middle is meanwhile, and how high its feet are over a bridge.
const STANDS: Fp = fp_int(16);
const OVER: Fp = fp_int(3);
/// How high over its feet the blade goes into a wall.
const HAND: Fp = fp_int(11);
/// How far before the wall it begins and goes on after it.
const BEFORE: Fp = fp_int(2);
const PAST: Fp = fp_int(13);
/// How fast it gets there, and how fast it goes along, in metres a tick.
const COMES: Fp = Fp::lit("3.4");
const GOES: Fp = Fp::lit("1.9");
/// How far the line that it cuts rises for each metre.
const RISES: Fp = Fp::lit("0.14");

/// A mech on such a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rip {
    pub by: u8,
    /// Its place in [`Arena::landmarks`](crate::Arena::landmarks).
    pub landmark: usize,
    /// The line that it cuts on the outside, from where the blade goes in to where it comes out.
    pub line: [Vec3Fp; 2],
    /// The way into the wall.
    pub into: Vec3Fp,
    /// Where the mech began.
    from: Vec3Fp,
    /// Ticks until it is at the wall, how many it takes along that, and how many are over.
    comes: u16,
    goes: u16,
    age: u16,
}

impl Rip {
    fn way(&self) -> Vec3Fp {
        (self.line[1] - self.line[0]).normalized()
    }

    fn long(&self) -> Fp {
        (self.line[1] - self.line[0]).length()
    }

    /// Where the feet of the mech are with the blade so far along the line.
    fn beside(&self, along: Fp) -> Vec3Fp {
        let on = self.line[0] + self.way().scaled(along);
        if self.into.y < 0 { on + Vec3Fp::up(OVER) } else { on - self.into.scaled(STANDS) - Vec3Fp::up(HAND) }
    }

    /// How far along the line the blade is after so many ticks, in metres. Less than nothing, or more than all of it, if it
    /// isn't in there.
    pub fn along(&self, age: Fp) -> Fp {
        let share = (age - fp_int(self.comes.into())) / i32::from(self.goes);
        mul(share, self.long() + BEFORE + PAST) - BEFORE
    }

    /// How many ticks it has been on its way.
    pub fn age(&self) -> u16 {
        self.age
    }

    /// How many ticks it takes to get to the wall, and then along that.
    pub fn starts(&self) -> u16 {
        self.comes
    }

    pub fn lasts(&self) -> u16 {
        self.goes
    }

    /// Where the blade is in the wall, if it is in there.
    pub fn bites(&self) -> Option<Vec3Fp> {
        let along = self.along(fp_int(self.age.into()));
        (self.runs() && along > 0 && along < self.long()).then(|| self.line[0] + self.way().scaled(along))
    }

    /// Whether it is at the wall.
    pub fn runs(&self) -> bool {
        self.age >= self.comes
    }

    fn at(&self, age: u16) -> Vec3Fp {
        if age >= self.comes {
            return self.beside(self.along(fp_int(age.into())));
        }
        let share = Fp::from_num(age) / i32::from(self.comes);
        let eased = mul(mul(share, share), fp_int(3) - share * 2);
        self.from + (self.beside(-BEFORE) - self.from).scaled(eased)
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { by, landmark, line, into, from, comes, goes, age } = self;
        [line[0], line[1], *into, *from].into_iter().for_each(|at| sum.vec3(at));
        for value in [i64::from(*by), *landmark as i64, i64::from(*comes), i64::from(*goes), i64::from(*age)] {
            sum.add(value);
        }
    }
}

impl Mech {
    /// A tick of it. All that its pilot does meanwhile is to look round.
    pub(crate) fn rip_along(&mut self, rip: &mut Rip, input: Input, tuning: &Tuning) {
        self.read_buttons(input, tuning);
        self.jump_pressed = 0;
        (self.aim_yaw, self.aim_pitch) = (input.yaw, input.pitch);
        let was = self.position;
        rip.age += 1;
        self.position = rip.at(rip.age);
        self.velocity = (self.position - was).scaled(fp_int(crate::TICKS_PER_SECOND));
        self.grounded = false;
        // It turns to where it will go.
        let turn = i32::from(yaw_of(rip.way().flat()).wrapping_sub(self.body_yaw) as i16);
        let left = i32::from(rip.comes.saturating_sub(rip.age)) + 1;
        self.body_yaw = self.body_yaw.wrapping_add_signed((turn / left) as i16);
    }
}

/// The way out of a block that a place beside it is on, and how wide the block is across that.
pub(crate) fn side(block: &Solid, at: Vec3Fp) -> (Vec2Fp, Fp) {
    let (gap, size) = ((at - block.closest(at)).flat(), block.max - block.min);
    if gap.x.abs() > gap.z.abs() {
        (Vec2Fp::new(gap.x.signum(), Fp::ZERO), size.z)
    } else {
        (Vec2Fp::new(Fp::ZERO, gap.z.signum()), size.x)
    }
}

/// The line across this side of a wall at this height, and the way into it. Whoever goes along it has the wall on their right.
fn across(block: &Solid, from: Vec3Fp, high: Fp) -> ([Vec3Fp; 2], Vec3Fp) {
    let (out, wide) = side(block, from);
    let into = -out;
    let way = Vec2Fp::new(into.z, -into.x);
    let size = block.max - block.min;
    let deep = if out.x == 0 { size.z } else { size.x };
    let middle = Vec3Fp::up(high).with_flat(block.middle().flat() + out.scaled(deep / 2));
    let half = Vec3Fp::up(mul(wide / 2, RISES).min(fp_int(4))).with_flat(way.scaled(wide / 2));
    ([middle - half, middle + half], Vec3Fp::ZERO.with_flat(into))
}

impl Landmark {
    /// The line on the outside of a tower or a bridge along which somebody here would cut through this block of it, and the way
    /// into it. None if there is too little of it over that.
    pub fn cut_from(&self, part: usize, from: Vec3Fp) -> Option<([Vec3Fp; 2], Vec3Fp)> {
        /// How much of a bridge is left on both sides at least.
        const SHORT: Fp = fp_int(14);
        let block = self.blocks[part];
        if self.fate == Fate::Topples {
            let high = self.cut_at(from.y)?;
            let block = self.blocks.iter().find(|block| block.max.y > high).unwrap_or(&block);
            return Some(across(block, from, high + NEAR));
        }
        if part > 0 {
            let high = (from.y + fp_int(2)).clamp(block.min.y + fp_int(8), block.max.y - fp_int(8));
            return Some(across(&block, from, high));
        }
        // Over it from this side to the other one, with the blade down through it.
        let size = block.max - block.min;
        let along_x = size.x > size.z;
        let (long, wide) = if along_x { (size.x, size.z) } else { (size.z, size.x) };
        let on = if along_x { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { Vec2Fp::new(Fp::ZERO, Fp::ONE) };
        let over = Vec2Fp::new(on.z, on.x);
        let gap = (from - block.middle()).flat();
        let off = gap.dot(on).clamp(SHORT - long / 2, long / 2 - SHORT);
        let place = Vec3Fp::up(block.max.y).with_flat(block.middle().flat() + on.scaled(off));
        let near = if gap.dot(over) < 0 { -wide / 2 } else { wide / 2 };
        let half = Vec3Fp::ZERO.with_flat(over.scaled(near));
        Some(([place + half, place - half], Vec3Fp::up(Fp::NEG_ONE)))
    }
}

impl World {
    /// Whether this mech cuts through something great just now.
    pub fn rips(&self, index: usize) -> Option<&Rip> {
        self.ruins.rips.iter().find(|rip| usize::from(rip.by) == index)
    }

    /// A strike with nobody to strike at goes for a tower or a bridge, if one is in front of it.
    pub(crate) fn begin_to_rip(&mut self, index: usize) -> bool {
        if !self.topples() {
            return false;
        }
        let mech = &self.mechs[index];
        let (middle, look) = (mech.middle(), forward(mech.aim_yaw));
        let near = |block: &Solid| {
            let gap = block.closest(middle) - middle;
            let close = gap.x.abs().max(gap.y.abs()).max(gap.z.abs()) < SEES && gap.length() < SEES;
            (close && gap.flat().normalized().dot(look) > AHEAD).then(|| gap.length())
        };
        let all = self.arena.landmarks.iter().enumerate().filter(|(landmark, _)| self.is_up(*landmark));
        let all =
            all.flat_map(|(landmark, mark)| mark.blocks.iter().enumerate().map(move |(part, block)| (landmark, part, block)));
        let seen = all.filter_map(|(landmark, part, block)| Some((near(block)?, landmark, part)));
        let Some((_, landmark, part)) = seen.min() else { return false };
        let Some((line, into)) = self.arena.landmarks[landmark].cut_from(part, middle) else { return false };
        let mut rip = Rip { by: index as u8, landmark, line, into, from: self.mechs[index].position, comes: 1, goes: 1, age: 0 };
        let count = |far: Fp, speed: Fp| (far / speed).to_num::<u16>();
        rip.comes = count((rip.beside(-BEFORE) - rip.from).length(), COMES).max(12);
        rip.goes = count(rip.long() + BEFORE + PAST, GOES).max(16);
        if !self.has_room(&rip) {
            return false;
        }
        let blade = &mut self.mechs[index].blade;
        blade.end_strike();
        blade.wait = rip.comes + rip.goes + 10;
        let mech = &mut self.mechs[index];
        (mech.charging, mech.charge, mech.burn_ticks, mech.burst_ticks, mech.coasting) = (false, Fp::ZERO, 0, 0, false);
        (mech.quick_ticks, mech.quick_windup, mech.dash_ticks, mech.hovering) = (0, 0, 0, false);
        self.ruins.rips.push(rip);
        self.tell(index, EventKind::BladeRaised { strike: crate::Strike::Sweep });
        true
    }

    /// Whether nothing is in the way of all of it.
    fn has_room(&self, rip: &Rip) -> bool {
        const STEPS: u16 = 12;
        let all = rip.comes + rip.goes;
        (1..=STEPS).all(|step| {
            let feet = rip.at((u32::from(all) * u32::from(step) / u32::from(STEPS)) as u16);
            let (low, high) = (feet + Vec3Fp::up(fp_int(3)), feet + Vec3Fp::up(Size::MECH.height));
            let room = Size::MECH.radius;
            let hits = |solid: &Solid| {
                let gap = solid.nearest(feet.flat()) - feet.flat();
                gap.x.abs() < room && gap.z.abs() < room && solid.max.y > low.y && solid.min.y < high.y
            };
            feet.x.abs() < self.arena.half
                && feet.z.abs() < self.arena.half
                && feet.y > self.arena.floor
                && !self.arena.solids.iter().any(hits)
        })
    }

    /// Ends those that are through, and those that something keeps from it.
    pub(crate) fn finish_rips(&mut self, inputs: &[Input]) {
        for rip in std::mem::take(&mut self.ruins.rips) {
            let index = usize::from(rip.by);
            let mech = &self.mechs[index];
            let dashes = inputs[index].buttons.has(Buttons::QUICK_BOOST) && mech.quick_pressed > 0;
            let able = mech.alive() && mech.stagger_ticks == 0 && !mech.grab.busy() && !dashes;
            let up = matches!(self.wear(rip.landmark).footing, Footing::Stands | Footing::Cracked);
            if !able || !up {
                self.mechs[index].blade.wait = 0;
                continue;
            }
            if rip.age == rip.comes {
                self.tell(index, EventKind::BladeSwung { strike: crate::Strike::Sweep });
            }
            if rip.age < rip.comes + rip.goes {
                self.ruins.rips.push(rip);
                continue;
            }
            let way = if rip.into.y < 0 { rip.way() } else { rip.into };
            let relief = self.rigs[index].body.blade_relief / 100;
            self.cool_blade(index, relief);
            self.loosen(index, rip.landmark, way.flat(), Some(rip.line));
        }
    }
}
