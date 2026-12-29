//! The few great things in a place that can be brought down: a tower that topples, or a bridge that drops.
//!
//! Each is one or more of the arena's blocks, a [`Landmark`]. Whatever a full mech fires into any part of it wears it down.
//! Half way there it cracks and leans the way it was hit, and in the end it goes that way: away from whoever shot, and so
//! onto somebody who hides behind it. It bends a little toward an enemy who is nearly in its way, and never falls into something
//! that would hold it up. Two hammers fell it with one stroke, and so does somebody who is driven through it. From then on
//! nothing stops shots or mechs where it stood, whoever is in its way on the way down is crushed, and what is left of it lies there
//! for the rest of the fight, as something to hide behind.
//!
//! A blade cuts it in two where it strikes. What is over the cut slides off and goes down in the same way, and what is under it
//! stands there from then on.
//!
//! Elsewhere, holes in walls are in `holes.rs` and what those bring down is in `collapse.rs`. All of this is behind `topple_on`
//! in the [`Tuning`](crate::Tuning).

use crate::arena::{Arena, Solid, Stuff};
use crate::combat::{Weapon, degrees};
use crate::math::{Fp, Vec2Fp, Vec3Fp, angle_of, fp_int, mul, sqrt_wide, ticks, wide_mul, yaw_of};
use crate::mech::forward;
use crate::props::PropKind;
use crate::units::Unit;
use crate::world::{Checksum, EventKind, World};
use std::sync::Arc;

/// What is lower than this doesn't keep something from falling across it.
const CRUSHED: Fp = fp_int(14);
/// A quarter of a full turn.
const RIGHT_ANGLE: i64 = 0x4000;
/// How much of its thickness still stands out of the ground once it lies there.
pub const STANDS_OUT: Fp = Fp::lit("0.6");
/// How much higher than the middle of a cut the line is where a blade went in: it goes down the way that the tower falls.
pub(crate) const NEAR: Fp = fp_int(4);
/// How much of a tower at least stands under a cut and comes down from over it, and how far that slides before it goes over.
const STUMP: Fp = fp_int(12);
const TOP: Fp = fp_int(18);
const SLIDES: Fp = fp_int(7);
/// Ticks before it lands in which getting out from under it was close.
const CLOSE: u16 = 40;

/// How something comes down.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    /// Over the edge of its foot, to any side.
    Topples,
    /// Straight down, once what holds it up is gone.
    Drops,
    /// It is too wide for either. What is over a cut slips down along that a little way, or not at all if it holds up something.
    Slips,
}

/// Something great that can be brought down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landmark {
    /// What it is made of, from the bottom up. Of a bridge the first is what drops, and the rest hold it up.
    pub blocks: Vec<Solid>,
    pub fate: Fate,
    pub ice: bool,
    /// How far it slides before it goes over: only what was cut off does. If it slips that is all it does.
    pub slides: Fp,
    /// It is a building like any other, and only one of these because a mech is about to burst through it: see `burst.rs`.
    pub made: bool,
    /// Where the one model of all of its blocks stands, if they don't have one each.
    pub foot: Option<Vec3Fp>,
}

/// What has become of one of them.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Wear {
    pub damage: Fp,
    /// The way it was hit last, or fell.
    pub yaw: u16,
    pub footing: Footing,
    /// The height that it lies at, once it has fallen.
    pub low: Fp,
    /// The line on its outside along which a blade went through it. A tower stands up to there, and a bridge breaks in two
    /// there.
    pub cut: Option<[Vec3Fp; 2]>,
}

impl Wear {
    /// How high a tower still stands under its cut.
    pub fn stump(&self) -> Option<Fp> {
        self.cut.map(|line| middle_of(line) - NEAR)
    }
}

fn middle_of([from, to]: [Vec3Fp; 2]) -> Fp {
    (from.y + to.y) / 2
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Footing {
    #[default]
    Stands,
    /// Half way there.
    Cracked,
    Falls,
    Lies,
}

/// A block that is left of one of them, which stands or lies there for the rest of the fight.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Left {
    pub landmark: usize,
    /// Whether it came down, or came loose at least. If not, it is what a tower was cut off from.
    pub top: bool,
    pub solid: Solid,
}

/// One on its way down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toppling {
    /// Its place in [`Arena::landmarks`].
    pub landmark: usize,
    pub lane: Strip,
    /// Ticks from coming loose to landing, and how many are left.
    pub takes: u16,
    pub left: u16,
    pub by: u8,
    /// Whom it has struck.
    pub(crate) struck: Vec<u8>,
    /// Who was under it a moment before it landed.
    pub(crate) under: Vec<u8>,
}

/// The strip of ground that something falls on.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Strip {
    /// The middle of the edge that it goes over.
    pub from: Vec2Fp,
    pub yaw: u16,
    /// Half its width, and how far it reaches.
    pub half: Fp,
    pub long: Fp,
    /// The height of its foot, and of what it lands on.
    pub foot: Fp,
    pub low: Fp,
    /// How thick it is, as it lies there.
    pub thick: Fp,
}

impl Strip {
    pub fn way(&self) -> Vec2Fp {
        forward(self.yaw)
    }

    /// How far along it a place is, and how far to the side of its middle.
    pub fn own(&self, at: Vec2Fp) -> Vec2Fp {
        let (gap, way) = (at - self.from, self.way());
        Vec2Fp::new(gap.dot(way), gap.dot(Vec2Fp::new(-way.z, way.x)))
    }

    pub(crate) fn holds(&self, at: Vec2Fp, room: Fp) -> bool {
        let own = self.own(at);
        own.x > -room && own.x < self.long + room && own.z.abs() < self.half + room
    }
}

impl Toppling {
    /// How far over it is by now, as a binary angle: 0 upright, and a quarter turn once it lies there.
    pub fn tilt(&self) -> u16 {
        self.tilt_at(self.takes - self.left)
    }

    /// The same this many ticks after it came loose.
    pub fn tilt_at(&self, ticks: u16) -> u16 {
        tilt(Fp::from_num(ticks.min(self.takes)) / i32::from(self.takes))
    }
}

/// Slowly at first, so that everybody sees which way it goes.
fn tilt(share: Fp) -> u16 {
    let lean = mul(Fp::lit("0.06"), share) + mul(Fp::lit("0.94"), mul(share, mul(share, share)));
    ((i64::from(lean.to_bits()) * RIGHT_ANGLE) >> 16) as u16
}

impl Weapon {
    /// How much more than its damage it does to something this large. It takes a great weapon.
    fn fells(self) -> Fp {
        match self {
            Self::Shell | Self::Mortar | Self::Beam | Self::Coil | Self::Swell | Self::Rail | Self::Greatsword | Self::Hammer => {
                fp_int(3)
            }
            Self::Twin | Self::Cannon | Self::Plasma | Self::Rocket => fp_int(2),
            Self::Missile | Self::Slug => Fp::ONE,
            _ => Fp::ONE / 2,
        }
    }
}

impl Landmark {
    fn foot(&self) -> Fp {
        self.blocks[0].min.y
    }

    pub fn height(&self) -> Fp {
        self.blocks.iter().map(|block| block.max.y).max().unwrap_or_default() - self.foot()
    }

    /// What comes down of it: all, or what is over the cut.
    pub fn loose(&self, wear: &Wear) -> Self {
        match (self.fate, wear.stump()) {
            (Fate::Topples, Some(height)) => self.over(height, SLIDES),
            (Fate::Slips, Some(height)) => self.over(height, self.slides),
            _ => self.clone(),
        }
    }

    /// What there is of it over this height.
    fn over(&self, height: Fp, slides: Fp) -> Self {
        let over = self.blocks.iter().filter(|block| block.max.y > height);
        let blocks = over.map(|block| Solid { min: Vec3Fp { y: block.min.y.max(height), ..block.min }, ..*block });
        Self { blocks: blocks.collect(), slides, ..self.clone() }
    }

    /// What still stands under it.
    fn under(&self, height: Fp) -> Vec<Solid> {
        let under = self.blocks.iter().filter(|block| block.min.y < height);
        under.map(|block| Solid { max: Vec3Fp { y: block.max.y.min(height), ..block.max }, ..*block }).collect()
    }

    /// The height that a blade cuts a tower at that is swung at this one, if it is tall enough to be cut at all.
    pub(crate) fn cut_at(&self, height: Fp) -> Option<Fp> {
        let (low, high) = (self.foot() + STUMP, self.foot() + self.height() - TOP);
        (low < high).then(|| height.clamp(low, high))
    }

    /// The strip that it falls on if it goes this way. It turns as it falls, and lands on one of its sides.
    pub fn lane(&self, yaw: u16) -> Strip {
        let base = &self.blocks[0];
        let (deep, half) = halves(base, yaw);
        let from = base.middle().flat() + forward(yaw).scaled(deep + self.slides);
        Strip { from, yaw, half, long: self.height(), foot: self.foot(), low: Fp::ZERO, thick: deep * 2 }
    }

    /// Where all of it comes to rest that slips this way.
    fn slipped(&self, way: Vec2Fp) -> Vec<Solid> {
        let aside = Vec3Fp::ZERO.with_flat(way.scaled(self.slides));
        self.blocks.iter().map(|block| Solid { min: block.min + aside, max: block.max + aside }).collect()
    }

    /// What is left of it once it lies there. At an angle that is a row of blocks, because blocks never are at one.
    fn wreck(&self, lane: &Strip) -> Vec<Solid> {
        if self.fate == Fate::Drops {
            let deck = &self.blocks[0];
            let thick = deck.max.y - deck.min.y;
            return vec![Solid { min: Vec3Fp { y: lane.low, ..deck.min }, max: Vec3Fp { y: lane.low + thick, ..deck.max } }];
        }
        if self.fate == Fate::Slips {
            return self.slipped(lane.way());
        }
        let mut all = Vec::new();
        for block in &self.blocks {
            let (deep, half) = halves(block, lane.yaw);
            let (start, end) = (block.min.y - lane.foot, block.max.y - lane.foot);
            let top = lane.low + mul(deep * 2, STANDS_OUT);
            all.extend(
                pieces(lane, start, end, half)
                    .map(|(min, max)| Solid { min: Vec3Fp::up(lane.low).with_flat(min), max: Vec3Fp::up(top).with_flat(max) }),
            );
        }
        all
    }
}

/// Half of a block's depth along the way that it falls, and half of its width across that.
fn halves(block: &Solid, yaw: u16) -> (Fp, Fp) {
    let size = block.max - block.min;
    let way = forward(yaw);
    if way.x.abs() > way.z.abs() { (size.x / 2, size.z / 2) } else { (size.z / 2, size.x / 2) }
}

/// A part of a lane as boxes that are square to the world: one if the lane is, too, and otherwise many small ones.
fn pieces(lane: &Strip, start: Fp, end: Fp, half: Fp) -> impl Iterator<Item = (Vec2Fp, Vec2Fp)> {
    const STRAIGHT: Fp = Fp::lit("0.05");
    let (way, from) = (lane.way(), lane.from);
    let straight = way.x.abs().min(way.z.abs()) < STRAIGHT;
    let long = end - start;
    let count = if straight { 1 } else { (long / half).to_num::<i32>().max(1) };
    (0..count).map(move |index| {
        let each = long / count;
        let middle = from + way.scaled(start + each * index + each / 2);
        let reach = if straight {
            let (along, across) = (each / 2, half);
            if way.x.abs() > way.z.abs() { Vec2Fp::new(along, across) } else { Vec2Fp::new(across, along) }
        } else {
            // As wide as the strip from edge to edge, more or less.
            let side = mul(half, Fp::lit("0.9"));
            Vec2Fp::new(side, side)
        };
        (middle - reach, middle + reach)
    })
}

fn flat_box((min, max): (Vec2Fp, Vec2Fp)) -> Solid {
    Solid { min: Vec3Fp::ZERO.with_flat(min), max: Vec3Fp::up(Fp::ONE).with_flat(max) }
}

impl Arena {
    /// The same arena in which these can be brought down. Towers are where they stand, with all that stands on each other
    /// there from this height up. Bridges are the same for what drops, and what holds it up is found from that. Each has
    /// a twin half way round the middle.
    pub(crate) fn with_landmarks(self, towers: &[(i32, i32, i32)], bridges: &[(i32, i32, i32)]) -> Self {
        let twins = |near: &[(i32, i32, i32)]| near.iter().flat_map(|&(x, z, y)| [(x, z, y), (-x, -z, y)]).collect::<Vec<_>>();
        self.with_these_landmarks(&twins(towers), &twins(bridges))
    }

    /// The same in a place where nothing has a twin.
    pub(crate) fn with_these_landmarks(mut self, towers: &[(i32, i32, i32)], bridges: &[(i32, i32, i32)]) -> Self {
        let there = |solid: &Solid, x: i32, z: i32| {
            let at = Vec2Fp::new(fp_int(x), fp_int(z));
            solid.nearest(at) == at
        };
        for &(x, z, foot) in towers {
            let mut blocks: Vec<Solid> =
                self.solids.iter().filter(|solid| there(solid, x, z) && solid.min.y >= foot).copied().collect();
            blocks.sort_by_key(|block| block.min.y);
            self.add_landmark(blocks, Fate::Topples);
        }
        for &(x, z, foot) in bridges {
            let deck = self.solids.iter().find(|solid| there(solid, x, z) && solid.min.y == foot).copied();
            let mut blocks: Vec<Solid> = deck.into_iter().collect();
            let legs = |solid: &&Solid| deck.is_some_and(|deck| solid.max.y == deck.min.y && solid.overlaps_from_above(&deck));
            blocks.extend(self.solids.iter().filter(legs));
            self.add_landmark(blocks, Fate::Drops);
        }
        self
    }

    fn add_landmark(&mut self, blocks: Vec<Solid>, fate: Fate) {
        let index = self.solids.iter().position(|solid| Some(solid) == blocks.first()).expect("a landmark is made of blocks");
        self.landmarks.push(Landmark {
            ice: self.stuff(index) == Stuff::Ice,
            blocks,
            fate,
            slides: Fp::ZERO,
            made: false,
            foot: None,
        });
    }

    /// The landmark that this block belongs to.
    pub fn landmark_of(&self, solid: &Solid) -> Option<usize> {
        self.landmarks.iter().position(|landmark| landmark.blocks.contains(solid))
    }
}

impl World {
    /// Whether great things can be brought down here.
    pub fn topples(&self) -> bool {
        // In the last stand nothing else stops a siege gun.
        (self.tuning.topple_on > 0 || self.stand.is_some()) && !self.arena.landmarks.is_empty()
    }

    /// What has become of a landmark.
    pub fn wear(&self, landmark: usize) -> Wear {
        self.ruins.wear.get(landmark).copied().unwrap_or_default()
    }

    /// The middle of a landmark that fell, where it lies.
    pub fn lies(&self, landmark: usize) -> Vec3Fp {
        let wear = self.wear(landmark);
        let mark = self.arena.landmarks[landmark].loose(&wear);
        let base = mark.blocks[0].middle();
        let out = match mark.fate {
            Fate::Drops => Fp::ZERO,
            Fate::Slips => mark.slides,
            Fate::Topples => mark.height() / 2 + mark.lane(wear.yaw).thick / 2 + mark.slides,
        };
        Vec3Fp::up(wear.low).with_flat(base.flat() + forward(wear.yaw).scaled(out))
    }

    /// Whether it stands there and can be brought down as one of them.
    pub(crate) fn is_up(&self, landmark: usize) -> bool {
        let made = self.arena.landmarks.get(landmark).is_some_and(|mark| mark.made);
        !made && matches!(self.wear(landmark).footing, Footing::Stands | Footing::Cracked)
    }

    /// Nothing else breaks what a landmark is made of.
    pub(crate) fn mind_landmarks(&mut self) {
        let on = self.topples();
        if on == self.arena.firm.is_empty() && !self.arena.landmarks.is_empty() {
            let mut arena = Arena::clone(&self.arena);
            let firm = arena.landmarks.iter().flat_map(|landmark| &landmark.blocks).copied().collect();
            arena.firm = if on { firm } else { Vec::new() };
            self.arena = Arc::new(arena);
        }
    }

    /// The way that a landmark goes down if this unit hits it that way now, and the strip that it falls on.
    pub fn would_fall(&self, by: usize, landmark: usize, way: Vec2Fp) -> Strip {
        self.goes_down(by, landmark, &self.arena.landmarks[landmark], way)
    }

    /// The same for what comes loose of it.
    pub(crate) fn goes_down(&self, by: usize, landmark: usize, mark: &Landmark, way: Vec2Fp) -> Strip {
        let straight = yaw_of(way);
        match mark.fate {
            Fate::Drops => return self.under(mark),
            Fate::Slips => return Strip { low: mark.foot(), ..mark.lane(straight) },
            Fate::Topples => {}
        }
        let base = mark.blocks[0].middle();
        let reach = mark.height() + mark.lane(straight).thick;
        let most = degrees(self.tuning.topple_bends);
        let off = |unit: &Unit| {
            let gap = (unit.position - base).flat();
            let near = gap.x.abs() < reach && gap.z.abs() < reach && gap.length() < reach;
            let off = i32::from(yaw_of(gap).wrapping_sub(straight) as i16);
            (near && off.abs() <= most).then_some(off)
        };
        let side = self.side(by);
        let foes = self.units().filter(|(_, unit)| unit.alive && unit.side != side);
        // A full mech before a light one, and then whoever is nearest to its way.
        let bend = foes.filter_map(|(index, unit)| Some((!self.is_mech(index), off(&unit)?)));
        let bend = bend.min_by_key(|(light, off)| (*light, off.abs(), *off)).map_or(0, |(_, off)| off);
        let wanted = straight.wrapping_add_signed(bend as i16);
        // A sixteenth of half a turn at a time, to one side and the other.
        let turns = (0..=32i32).map(|step| if step % 2 == 0 { step / 2 } else { -(step + 1) / 2 });
        let mut lanes = turns.map(|turn| self.lands(mark, mark.lane(wanted.wrapping_add_signed((turn * 0x800) as i16))));
        lanes.find(|lane| self.is_free(landmark, lane)).unwrap_or_else(|| self.lands(mark, mark.lane(wanted)))
    }

    /// The strip under something that drops.
    fn under(&self, mark: &Landmark) -> Strip {
        let deck = &mark.blocks[0];
        let size = deck.max - deck.min;
        let yaw = if size.x > size.z { 0xC000 } else { 0 };
        let (deep, half) = halves(deck, yaw);
        let from = deck.middle().flat() - forward(yaw).scaled(deep);
        let lane = Strip { from, yaw, half, long: deep * 2, foot: deck.min.y, low: Fp::ZERO, thick: size.y };
        self.lands(mark, lane)
    }

    /// The same lane at the height that it comes to lie at: on the highest thing under it that isn't higher than its foot. If
    /// all that would hold it up is under its near half it tips over the edge of that, and goes on down.
    fn lands(&self, mark: &Landmark, lane: Strip) -> Strip {
        const STEPS: i32 = 12;
        let arena = &self.arena;
        let (way, reach) = (lane.way(), lane.long + lane.thick + lane.half);
        let under = |solid: &&Solid| {
            let gap = solid.nearest(lane.from) - lane.from;
            solid.max.y <= lane.foot && gap.x.abs() < reach && gap.z.abs() < reach && !mark.blocks.contains(solid)
        };
        let under: Vec<&Solid> = arena.solids.iter().filter(under).collect();
        let ground = |step: i32| {
            let middle = lane.from + way.scaled(lane.long * (step * 2 + 1) / (STEPS * 2));
            let aside = Vec2Fp::new(-way.z, way.x).scaled(lane.half * 3 / 4);
            let over = [middle, middle - aside, middle + aside];
            let tops = under.iter().filter(|solid| over.iter().any(|at| solid.nearest(*at) == *at));
            tops.map(|solid| solid.max.y).max().unwrap_or(arena.floor).max(arena.floor)
        };
        let places: Vec<Fp> = (0..STEPS).map(ground).collect();
        let near = |from: usize| places[from..].iter().copied().max().unwrap_or(arena.floor);
        let (low, beyond) = (near(0), near(STEPS as usize / 2));
        let often = |height: &Fp| places.iter().filter(|other| *other == height).count();
        // What drops lies on most of what is under it, and breaks its back over the rest.
        let most = || places.iter().copied().max_by_key(|height| (often(height), *height)).unwrap_or(arena.floor);
        Strip { low: if mark.fate == Fate::Drops { most() } else { low.min(beyond) }, ..lane }
    }

    /// Whether nothing stands in this lane that would hold up what falls. Another landmark doesn't: that falls as well.
    pub(crate) fn is_free(&self, landmark: usize, lane: &Strip) -> bool {
        let half = self.arena.half;
        let end = lane.from + lane.way().scaled(lane.long);
        if end.x.abs() > half || end.z.abs() > half {
            return false;
        }
        let high = |solid: &&Solid| {
            solid.max.y > lane.low.max(lane.foot) + CRUSHED
                && self.arena.landmark_of(solid).is_none_or(|of| of != landmark && !self.is_up(of))
        };
        let high: Vec<&Solid> = self.arena.solids.iter().filter(high).collect();
        !pieces(lane, Fp::ZERO, lane.long, lane.half).any(|piece| {
            let piece = flat_box(piece);
            high.iter().any(|solid| solid.overlaps_from_above(&piece))
        })
    }

    /// Something struck here. If that is part of a landmark it is worn down, and nothing else breaks.
    pub(crate) fn wear_down(&mut self, by: usize, weapon: Weapon, damage: Fp, inside: Vec3Fp, way: Vec3Fp) -> bool {
        if !self.topples() {
            return false;
        }
        let struck = |landmark: &Landmark| landmark.blocks.iter().any(|block| block.closest(inside) == inside);
        let Some(landmark) = (0..self.arena.landmarks.len()).find(|index| struck(&self.arena.landmarks[*index])) else {
            return false;
        };
        // Those of light mechs are far too many, and too light.
        if self.is_mech(by) && damage > 0 && self.is_up(landmark) {
            self.batter_landmark(by, landmark, mul(damage, weapon.fells()), way.flat().normalized());
        }
        true
    }

    fn batter_landmark(&mut self, by: usize, landmark: usize, damage: Fp, way: Vec2Fp) {
        let all = self.arena.landmarks.len();
        self.ruins.wear.resize(all, Wear::default());
        let armor = self.tuning.topple_armor;
        let wear = &mut self.ruins.wear[landmark];
        wear.damage = wear.damage.saturating_add(damage).min(armor);
        wear.yaw = yaw_of(way);
        if wear.damage >= armor {
            self.fell(by, landmark, way);
        } else if wear.damage >= armor / 2 && wear.footing == Footing::Stands {
            wear.footing = Footing::Cracked;
            self.tell(by, EventKind::LandmarkCracks { landmark });
        }
    }

    /// Down it comes, whatever it still took.
    pub fn fell(&mut self, by: usize, landmark: usize, way: Vec2Fp) {
        self.loosen(by, landmark, way, None);
    }

    /// Down comes all of it, or what is over a cut.
    pub(crate) fn loosen(&mut self, by: usize, landmark: usize, way: Vec2Fp, cut: Option<[Vec3Fp; 2]>) {
        let whole = self.arena.landmarks[landmark].clone();
        let worn = Wear { cut, ..Wear::default() };
        let mark = whole.loose(&worn);
        let stump = worn.stump().filter(|_| mark.fate != Fate::Drops).map_or(Vec::new(), |height| whole.under(height));
        let lane = self.goes_down(by, landmark, &mark, way);
        let all = self.arena.landmarks.len();
        self.ruins.wear.resize(all, Wear::default());
        self.ruins.wear[landmark] =
            Wear { damage: self.tuning.topple_armor, yaw: lane.yaw, footing: Footing::Falls, low: lane.low, cut };
        // What only slips never leaves its place for long enough to let anything through.
        let top = if mark.fate == Fate::Slips { mark.slipped(lane.way()) } else { Vec::new() };
        let stays: Vec<Solid> = stump.iter().chain(&top).copied().collect();
        self.arena = Arc::new(Arena::clone(&self.arena).with_changed(&whole.blocks, &stays, mark.ice));
        self.ruins.pieces.extend(stump.into_iter().map(|solid| Left { landmark, top: false, solid }));
        self.ruins.pieces.extend(top.into_iter().map(|solid| Left { landmark, top: true, solid }));
        let drop = sqrt_wide(wide_mul((lane.foot - lane.low).max(Fp::ZERO), Fp::ONE / 16));
        let tips = mul(self.tuning.topple_time, sqrt_wide(wide_mul(lane.long, Fp::ONE)));
        let takes = match mark.fate {
            // It slides off first, and what was cut high up has a long way down.
            Fate::Topples if cut.is_some() => tips.max(Fp::lit("1.2") + drop),
            Fate::Topples => tips,
            // As anything falls, after a moment.
            Fate::Drops => Fp::lit("0.35") + drop,
            Fate::Slips => Fp::lit("1.1"),
        };
        let takes = ticks(takes).max(2);
        self.tell(by, EventKind::LandmarkFalls { landmark, takes });
        self.ruins.toppling.push(Toppling {
            landmark,
            lane,
            takes,
            left: takes,
            by: by as u8,
            struck: Vec::new(),
            under: Vec::new(),
        });
        self.drop_what_stood_there(by, Vec3Fp::ZERO.with_flat(way));
    }

    /// Everything great on its way down is a tick further.
    pub(crate) fn topple(&mut self) {
        let mut landed = Vec::new();
        for index in 0..self.ruins.toppling.len() {
            let was = self.ruins.toppling[index].tilt();
            let one = &mut self.ruins.toppling[index];
            one.left -= 1;
            let (one, now) = (one.clone(), one.tilt());
            let fate = self.arena.landmarks[one.landmark].fate;
            if fate == Fate::Topples {
                self.sweep_down(index, &one, was, now);
                self.knock_over(&one, now);
            }
            if one.left < CLOSE && fate != Fate::Slips {
                let under = |victim: &usize| self.stands_under(&one.lane, *victim);
                let under: Vec<u8> = (0..self.crowd()).filter(under).map(|victim| victim as u8).collect();
                let known = &mut self.ruins.toppling[index].under;
                known.extend(under.into_iter().filter(|victim| !one.under.contains(victim)));
            }
            if one.left == 0 {
                landed.push(self.ruins.toppling[index].clone());
            }
        }
        self.ruins.toppling.retain(|one| one.left > 0);
        for one in landed {
            self.lands_on(&one);
        }
    }

    fn stands_under(&self, lane: &Strip, unit: usize) -> bool {
        let unit = self.unit(unit);
        let high = unit.position.y < lane.low + lane.thick && unit.position.y + unit.size.height > lane.low;
        unit.alive && high && lane.holds(unit.position.flat(), unit.size.radius)
    }

    /// Strikes whoever is between where its front was and where it is now. Those on the ground come last.
    fn sweep_down(&mut self, index: usize, one: &Toppling, was: u16, now: u16) {
        let lane = &one.lane;
        for victim in 0..self.crowd() {
            let unit = self.unit(victim);
            if !unit.alive || one.struck.contains(&(victim as u8)) {
                continue;
            }
            let own = lane.own(unit.position.flat());
            let near = own.x > 0 && own.x < lane.long && own.z.abs() < lane.half + unit.size.radius;
            let (feet, head) = (unit.position.y - lane.foot, unit.position.y + unit.size.height - lane.foot);
            if !near || head <= 0 || feet >= lane.long {
                continue;
            }
            let near_side = (own.x - unit.size.radius).max(Fp::ONE);
            let far = Vec2Fp::new(near_side, head).length();
            // How far over it is when it gets to their head, and to their feet.
            let [first, last] = [head, feet.max(Fp::ZERO)].map(|height| angle_of(height, near_side));
            if far < lane.long && now >= first && was <= last {
                self.ruins.toppling[index].struck.push(victim as u8);
                self.squash(victim, one);
            }
        }
    }

    /// What it falls against falls too, if that is one of them.
    fn knock_over(&mut self, one: &Toppling, now: u16) {
        let lane = &one.lane;
        for other in 0..self.arena.landmarks.len() {
            if !self.is_up(other) || self.arena.landmarks[other].fate == Fate::Drops {
                continue;
            }
            let mark = &self.arena.landmarks[other];
            let base = &mark.blocks[0];
            let hit = pieces(lane, Fp::ZERO, lane.long, lane.half).any(|piece| flat_box(piece).overlaps_from_above(base));
            if !hit {
                continue;
            }
            let far = (lane.own(base.middle().flat()).x - halves(base, lane.yaw).0).max(Fp::ONE);
            // Its end is as high as that where they meet, or it falls onto the other's top.
            let high = sqrt_wide((wide_mul(lane.long, lane.long) - wide_mul(far, far)).max(Default::default()));
            if now >= angle_of(high.min(mark.height()), far) {
                self.fell(one.by.into(), other, lane.way());
            }
        }
    }

    /// Whoever it comes down on is thrown out of the way.
    fn squash(&mut self, victim: usize, one: &Toppling) {
        let (tuning, by) = (self.tuning, usize::from(one.by));
        let own = one.lane.own(self.unit(victim).position.flat());
        let way = one.lane.way();
        let side = Vec2Fp::new(-way.z, way.x).scaled(if own.z < 0 { Fp::NEG_ONE } else { Fp::ONE });
        self.tell(victim, EventKind::Blasted { damage: tuning.topple_damage, by });
        // Enough for anybody to reel.
        self.hurt(victim, by, tuning.topple_damage, tuning.topple_impact, side.scaled(tuning.topple_push));
    }

    /// It has come down: on those under it, with a blow through the ground to those beside it.
    fn lands_on(&mut self, one: &Toppling) {
        let (lane, by, tuning) = (&one.lane, usize::from(one.by), self.tuning);
        let mark = self.arena.landmarks[one.landmark].loose(&self.wear(one.landmark));
        self.tell(by, EventKind::LandmarkFell { landmark: one.landmark });
        if mark.fate == Fate::Slips {
            // It is there already, and nobody was under it.
            self.ruins.wear[one.landmark].footing = Footing::Lies;
            return;
        }
        for victim in 0..self.crowd() {
            let known = one.struck.contains(&(victim as u8));
            if known || !self.unit(victim).alive {
                continue;
            }
            if self.stands_under(lane, victim) {
                self.squash(victim, one);
                continue;
            }
            let unit = self.unit(victim);
            let own = lane.own(unit.position.flat());
            let along = own.x.clamp(Fp::ZERO, lane.long);
            let beside = Vec2Fp::new(own.x - along, own.z - own.z.clamp(-lane.half, lane.half));
            let near = beside.x.abs().max(beside.z.abs()) < tuning.topple_reach && beside.length() < tuning.topple_reach;
            let low = unit.position.y < lane.low + fp_int(10) && unit.position.y > lane.low - fp_int(10);
            if near && low {
                let share = Fp::ONE - beside.length() / tuning.topple_reach.max(Fp::ONE);
                let away = (unit.position.flat() - (lane.from + lane.way().scaled(along))).normalized();
                let damage = mul(tuning.topple_shock, share);
                self.tell(victim, EventKind::Blasted { damage, by });
                self.hurt(victim, by, damage, mul(tuning.topple_impact, share), away.scaled(mul(tuning.topple_push, share)));
            }
            if one.under.contains(&(victim as u8)) && self.is_mech(victim) && self.rewards_nerve() {
                let way = lane.way();
                self.near_miss(victim, tuning.topple_damage, Fp::ZERO, unit.middle(), Vec3Fp::ZERO.with_flat(way));
            }
        }
        // Nothing is left of what falls into the clouds.
        let sinks = self.arena.storm.is_some() && lane.low <= self.arena.floor;
        let wreck = if sinks { Vec::new() } else { mark.wreck(lane) };
        for prop in 0..self.props.len() {
            let crate::Prop { kind, solid } = self.arena.props()[prop];
            let weak = matches!(kind, PropKind::Cargo | PropKind::Tank | PropKind::Mast | PropKind::Barrier);
            if weak && !self.props[prop].broken && wreck.iter().any(|part| meets(part, &solid)) {
                let out = (solid.middle().flat() - lane.from).normalized();
                self.break_prop(prop, Vec3Fp::up(fp_int(14)).with_flat(out.scaled(fp_int(30))), by);
            }
        }
        self.ruins.wear[one.landmark].footing = Footing::Lies;
        self.arena = Arc::new(Arena::clone(&self.arena).with_changed(&[], &wreck, mark.ice));
        self.ruins.pieces.extend(wreck.into_iter().map(|solid| Left { landmark: one.landmark, top: true, solid }));
    }

    /// One stroke of a great sword or two hammers is enough for any of them, and it goes down this way. The sword cuts it in
    /// two there, and hammers fell it whole. For a blade see `rip.rs`.
    pub(crate) fn strike_landmarks(&mut self, index: usize, way: Vec2Fp, reach: Fp, cuts: bool) {
        if !self.topples() {
            return;
        }
        let mech = &self.mechs[index];
        let (middle, facing) = (mech.middle(), forward(mech.body_yaw));
        for landmark in 0..self.arena.landmarks.len() {
            let mark = &self.arena.landmarks[landmark];
            let near = |(part, block): (usize, &Solid)| {
                let at = block.closest(middle);
                let gap = at - middle;
                let close = gap.x.abs().max(gap.y.abs()).max(gap.z.abs()) < reach && gap.length() < reach;
                (close && gap.flat().normalized().dot(facing) > Fp::ONE / 2).then_some(part)
            };
            let Some(part) = mark.blocks.iter().enumerate().find_map(near).filter(|_| self.is_up(landmark)) else { continue };
            let cut = mark.cut_from(part, middle).map(|(line, _)| line);
            self.loosen(index, landmark, way, cut.filter(|_| cuts));
        }
    }

    /// In how many seconds something great comes down on this unit, if it stays where it is or goes on as it does.
    pub fn comes_down_on(&self, index: usize) -> Option<(&Toppling, Fp)> {
        let unit = self.unit(index);
        let all = self.ruins.toppling.iter().filter(|one| {
            let soon = Fp::from_num(one.left) / crate::TICKS_PER_SECOND;
            let then = unit.position.flat() + unit.velocity.flat().scaled(soon.min(Fp::ONE / 2));
            // Its weight is felt beside it too, but that is not worth a warning.
            self.arena.landmarks[one.landmark].fate != Fate::Slips
                && unit.position.y < one.lane.low + one.lane.thick
                && unit.position.y + unit.size.height > one.lane.low
                && !one.struck.contains(&(index as u8))
                && (one.lane.holds(unit.position.flat(), unit.size.radius) && one.lane.holds(then, unit.size.radius))
        });
        all.map(|one| (one, Fp::from_num(one.left) / crate::TICKS_PER_SECOND)).min_by_key(|(_, left)| *left)
    }

    /// The landmark that this mech's shots would strike if it fired at a place now, and what would come of it.
    pub fn in_the_way(&self, by: usize, to: Vec3Fp) -> Option<(usize, Strip)> {
        if !self.topples() {
            return None;
        }
        let from = self.mechs[by].middle();
        let way = to - from;
        let (share, prop) = self.arena.first_touch(&self.props, from, way)?;
        let inside = from + way.scaled(share) + way.normalized().scaled(Fp::ONE / 2);
        let struck = |mark: &Landmark| mark.blocks.iter().any(|block| block.closest(inside) == inside);
        let landmark = (0..self.arena.landmarks.len())
            .find(|index| prop.is_none() && self.is_up(*index) && struck(&self.arena.landmarks[*index]))?;
        Some((landmark, self.would_fall(by, landmark, way.flat().normalized())))
    }

    /// Whether a lane would hold this unit.
    pub fn is_in_lane(&self, unit: usize, lane: &Strip) -> bool {
        self.stands_under(lane, unit)
    }
}

fn meets(a: &Solid, b: &Solid) -> bool {
    a.overlaps_from_above(b) && a.min.y < b.max.y && b.min.y < a.max.y
}

impl Wear {
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { damage, yaw, footing, low, cut } = *self;
        sum.fp(damage);
        sum.fp(low);
        if let Some(cut) = cut {
            cut.into_iter().for_each(|end| sum.vec3(end));
        }
        sum.add(i64::from(yaw) << 8 | footing as i64);
    }
}

impl Toppling {
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { landmark, lane, takes, left, by, struck, under } = self;
        let Strip { from, yaw, half, long, foot, low, thick } = *lane;
        for value in [from.x, from.z, half, long, foot, low, thick] {
            sum.fp(value);
        }
        for value in [*landmark as i64, i64::from(yaw), i64::from(*takes), i64::from(*left), i64::from(*by)] {
            sum.add(value);
        }
        for list in [struck, under] {
            sum.add(list.len() as i64);
            list.iter().for_each(|unit| sum.add(i64::from(*unit)));
        }
    }
}
