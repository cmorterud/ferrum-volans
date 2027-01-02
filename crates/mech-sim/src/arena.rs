//! Where the fight happens: flat ground with solid blocks on it, and what else a place does to a
//! mech. The colony is here. Every other place has a file of its own in `places`.

use crate::breach::Breach;
use crate::hulks::Hulk;
use crate::lanes::Lane;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int};
use crate::melts::Melt;
use crate::props::{self, Prop, PropState};
use crate::space::Space;
use crate::storm::Storm;
use crate::surge::Surge;
use crate::topple::Landmark;
use crate::vents::Vent;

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

    /// The nearest point of this block to `at`.
    pub fn closest(&self, at: Vec3Fp) -> Vec3Fp {
        Vec3Fp::up(at.y.clamp(self.min.y, self.max.y)).with_flat(self.nearest(at.flat()))
    }

    pub fn middle(&self) -> Vec3Fp {
        let half = |a: Fp, b: Fp| (a + b) / 2;
        Vec3Fp::new(half(self.min.x, self.max.x), half(self.min.y, self.max.y), half(self.min.z, self.max.z))
    }

    /// Whether the two would touch if one were let down on the other. Side by side is not enough.
    pub fn overlaps_from_above(&self, other: &Self) -> bool {
        self.min.x < other.max.x && other.min.x < self.max.x && self.min.z < other.max.z && other.min.z < self.max.z
    }

    /// Its twin on the other side, half way round the middle.
    pub(crate) fn across_the_middle(&self) -> Self {
        Self { min: Vec3Fp::new(-self.max.x, self.min.y, -self.max.z), max: Vec3Fp::new(-self.min.x, self.max.y, -self.min.z) }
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
    /// For each square, what stands on it: the blocks, then the props as numbers after them, and then the hulks.
    squares: Vec<Vec<u16>>,
}

/// A square's side, in metres.
const SQUARE: i32 = 64;

impl Grid {
    fn new<'a>(half: Fp, solids: impl ExactSizeIterator<Item = &'a Solid>) -> Self {
        let across = (half.to_num::<i32>() * 2 + SQUARE - 1) / SQUARE;
        // A bare test floor can be tens of kilometres across with nothing on it.
        if solids.len() == 0 {
            return Self::default();
        }
        let mut grid = Self { across, squares: vec![Vec::new(); (across * across) as usize] };
        for (index, solid) in solids.enumerate() {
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

/// The places there are to fight in.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Place {
    /// A stretch of a space colony's rim.
    #[default]
    Colony,
    /// A warship that broke its back on an ice moon.
    Shipfall,
    /// The back of a starship at full speed.
    Headlong,
    /// A city inside a turning colony, with a hole torn in the hull under it.
    Drum,
    /// A refinery on stilts over the storms of a giant planet.
    Refinery,
    /// A glacier split by crevasses, with thin ice over some of them.
    Glacier,
    /// A foundry that hangs beside a star.
    Forge,
    /// A flooded plain round the foot of a cable to orbit.
    Tether,
    /// An open sea that froze in a storm, under a black hole.
    FrozenSea,
    /// What is left of a fleet and its harbour, in orbit. There is no ground, and everybody flies.
    Drift,
    /// A fortress by the sea, and the sea. Only a mission goes there.
    Cape,
    /// A fortress ship on its way down from orbit. Only a mission goes there, and everybody flies.
    Gravamen,
    /// A ship of great halls that burns from the stern to the bow. Only a mission goes there.
    Candlemas,
    /// The end of a turning colony, whose wall is about to be broken open. Only a mission goes there.
    Bulkhead,
    /// A launch site and its rocket, and all that is on the way up from there. Only a mission goes there.
    Spaceport,
    /// The outskirts of a city, with a fortress that walks through them. Only a mission goes there.
    Outskirts,
    /// One arm of a space station, and its neck. Only a mission goes there, and everybody flies.
    Halyard,
    /// The far end of the dead fleet, and the cannon that killed it. Only a mission goes there, and everybody flies.
    Umbra,
    /// A garrison on a plain, asleep, with a carrier on its pad. Only a mission goes there.
    Cantonment,
    /// The edge of space over a planet at night, among burning wreckage. Only a mission goes there, and everybody falls.
    Karman,
    /// The tether once more, in a war that has come to the foot of its cable. Only a mission goes there.
    Moorings,
    /// A city that is snowed in, with a bunker at the end of its main street. Only a mission goes there.
    Hearthside,
    /// A harbour on the floor of a sea, and the basin behind it. Only a mission goes there.
    Keelrest,
}

impl Place {
    /// The places that only missions go to.
    pub const OF_MISSIONS: [Self; 13] = [
        Self::Cape,
        Self::Gravamen,
        Self::Candlemas,
        Self::Bulkhead,
        Self::Spaceport,
        Self::Outskirts,
        Self::Halyard,
        Self::Umbra,
        Self::Cantonment,
        Self::Karman,
        Self::Moorings,
        Self::Hearthside,
        Self::Keelrest,
    ];

    /// The places for a duel or a battle, which can be picked by themselves.
    pub const ALL: [Self; 10] = [
        Self::Colony,
        Self::Shipfall,
        Self::Drum,
        Self::Refinery,
        Self::Glacier,
        Self::Forge,
        Self::Tether,
        Self::Headlong,
        Self::FrozenSea,
        Self::Drift,
    ];

    /// Where it is in [`Place::ALL`], which need not be the order they are written down in above.
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|place| *place == self).expect("every place is in ALL")
    }

    /// What the command line and the screen call it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Colony => "colony",
            Self::Shipfall => "shipfall",
            Self::Headlong => "headlong",
            Self::Drum => "drum",
            Self::Refinery => "refinery",
            Self::Glacier => "glacier",
            Self::Forge => "forge",
            Self::Tether => "tether",
            Self::FrozenSea => "frozen-sea",
            Self::Drift => "drift",
            Self::Cape => "cape",
            Self::Gravamen => "gravamen",
            Self::Candlemas => "candlemas",
            Self::Bulkhead => "bulkhead",
            Self::Spaceport => "spaceport",
            Self::Outskirts => "outskirts",
            Self::Halyard => "halyard",
            Self::Umbra => "umbra",
            Self::Cantonment => "cantonment",
            Self::Karman => "karman",
            Self::Moorings => "moorings",
            Self::Hearthside => "hearthside",
            Self::Keelrest => "keelrest",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|place| place.name() == name)
    }

    /// Whether it has room for a battle. One that hasn't is for duels.
    pub fn holds_battles(self) -> bool {
        match self {
            Self::Colony | Self::Shipfall | Self::Drum | Self::Glacier => true,
            Self::Forge | Self::Tether | Self::Refinery | Self::Headlong | Self::Drift => true,
            Self::FrozenSea => false,
            Self::Cape | Self::Gravamen | Self::Candlemas | Self::Bulkhead | Self::Spaceport | Self::Outskirts => false,
            Self::Halyard | Self::Umbra | Self::Cantonment | Self::Karman | Self::Moorings | Self::Hearthside => false,
            Self::Keelrest => false,
        }
    }

    /// What it is made of that can break away as one. Their blocks are the first of the arena's props, in this order.
    pub fn sections(self) -> &'static [crate::Section] {
        match self {
            Self::Gravamen => crate::places::gravamen::SECTIONS,
            Self::Spaceport => crate::places::spaceport::SECTIONS,
            Self::Halyard => crate::places::halyard::SECTIONS,
            Self::Cantonment => crate::places::cantonment::SECTIONS,
            _ => &[],
        }
    }

    pub fn arena(self) -> Arena {
        match self {
            Self::Colony => Arena::colony(),
            Self::Shipfall => crate::places::shipfall(),
            Self::Headlong => crate::places::headlong(),
            Self::Drum => crate::places::drum(),
            Self::Refinery => crate::places::refinery(),
            Self::Glacier => crate::places::glacier(),
            Self::Forge => crate::places::forge(),
            Self::Tether => crate::places::tether(),
            Self::FrozenSea => crate::places::frozen_sea(),
            Self::Drift => crate::places::drift(),
            Self::Cape => crate::places::cape(),
            Self::Gravamen => crate::places::gravamen(),
            Self::Candlemas => crate::places::candlemas(),
            Self::Bulkhead => crate::places::bulkhead(),
            Self::Spaceport => crate::places::spaceport::arena(crate::places::spaceport::Stage::Ground),
            Self::Outskirts => crate::places::outskirts(),
            Self::Halyard => crate::places::halyard::arena(false),
            Self::Umbra => crate::places::umbra::umbra(),
            Self::Cantonment => crate::places::cantonment(),
            Self::Karman => crate::places::karman::arena(0),
            Self::Moorings => crate::places::moorings(),
            Self::Hearthside => crate::places::hearthside::hearthside(),
            Self::Keelrest => crate::places::keelrest::keelrest(),
        }
    }
}

/// What something solid is made of. Every place's blocks say, for the marks that hits leave.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Stuff {
    #[default]
    Metal,
    Ice,
    /// Only ever the ground. It is shallow enough to stand in.
    Water,
}

/// The ground is y = 0. The play area is a square around the middle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arena {
    pub place: Place,
    /// What nothing falls past. It is the ground itself, except in a place with crevasses: there it is their
    /// bottom, and the ground is the tops of blocks that stand on it.
    pub floor: Fp,
    /// From the middle to each edge.
    pub half: Fp,
    /// No mech's feet go higher than this.
    pub ceiling: Fp,
    /// What never breaks.
    pub solids: Vec<Solid>,
    /// The blocks from this one on are ice, and the ones before it are metal.
    first_ice: usize,
    /// What the ground is made of.
    pub ground: Stuff,
    pub vents: Vec<Vent>,
    /// Strips of deck that carry a mech along.
    pub lanes: Vec<Lane>,
    pub breach: Option<Breach>,
    /// Clouds in place of ground. The floor is still there, under them, but no mech gets that far.
    pub storm: Option<Storm>,
    /// Channels and pools of molten metal.
    pub melts: Vec<Melt>,
    /// The current that runs out over the ground now and then.
    pub surge: Option<Surge>,
    /// There is no ground, and nothing falls.
    pub space: Option<Space>,
    /// It is at the bottom of a sea: see `water.rs`.
    pub water: bool,
    /// Wrecks that float in it, at any angle. The blocks of those that are level are among the solids too.
    pub hulks: Vec<Hulk>,
    /// What does. How each is doing is in [`World::props`](crate::World::props).
    props: Vec<Prop>,
    /// The great things that can be brought down, as they stood when the fight began.
    pub landmarks: Vec<Landmark>,
    /// Blocks that no hole is blasted into.
    pub(crate) firm: Vec<Solid>,
    /// Each side's starting place and the way it faces.
    pub spawns: [(Vec3Fp, u16); 2],
    grid: Grid,
}

/// A block by its middle on the ground, its size, and the height of its underside, in metres.
pub(crate) const fn block(x: i32, z: i32, wide: i32, deep: i32, bottom: i32, top: i32) -> Solid {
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
        let grid = Grid::new(half, solids.iter());
        let first_ice = solids.len();
        Self {
            place: Place::default(),
            floor: Fp::ZERO,
            half,
            ceiling,
            solids,
            first_ice,
            ground: Stuff::Metal,
            vents: Vec::new(),
            lanes: Vec::new(),
            breach: None,
            storm: None,
            melts: Vec::new(),
            surge: None,
            space: None,
            water: false,
            hulks: Vec::new(),
            props: Vec::new(),
            landmarks: Vec::new(),
            firm: Vec::new(),
            spawns,
            grid,
        }
    }

    /// The same arena with these lanes in its deck.
    pub(crate) fn with_lanes(self, lanes: Vec<Lane>) -> Self {
        Self { lanes, ..self }
    }

    /// The same arena as part of this place. One of metal needs nothing else.
    pub(crate) fn in_place(self, place: Place) -> Self {
        Self { place, ..self }
    }

    /// The same arena in a place of ice, with these blocks of it and these vents.
    pub(crate) fn on_ice(self, place: Place, ice: Vec<Solid>, vents: Vec<Vent>) -> Self {
        let first_ice = self.solids.len();
        let solids: Vec<Solid> = self.solids.into_iter().chain(ice).collect();
        Self { grid: Grid::new(self.half, solids.iter()), solids, first_ice, ground: Stuff::Ice, vents, ..self }.in_place(place)
    }

    /// The same arena with a storm under it.
    pub(crate) fn over_a_storm(self, place: Place, storm: Storm) -> Self {
        Self { place, storm: Some(storm), ..self }
    }

    /// The same arena with the bottom of its crevasses at this height.
    pub(crate) fn with_floor(self, floor: Fp) -> Self {
        Self { floor, ..self }
    }

    /// The height of the ground at a place, with nothing that breaks: 0, or the floor down in a crevasse.
    pub fn ground_at(&self, at: Vec2Fp) -> Fp {
        let covers = |solid: &Solid| solid.max.y == 0 && solid.nearest(at) == at;
        if self.floor == 0 || self.solids.iter().any(covers) { Fp::ZERO } else { self.floor }
    }

    /// The same arena at the bottom of a sea.
    pub fn under_water(self) -> Self {
        Self { water: true, ..self }
    }

    /// The same arena with molten metal in these places.
    pub(crate) fn with_melts(self, melts: Vec<Melt>) -> Self {
        Self { melts, ..self }
    }

    /// What one of the solid blocks is made of.
    pub fn stuff(&self, solid: usize) -> Stuff {
        if solid < self.first_ice { Stuff::Metal } else { Stuff::Ice }
    }

    /// The same arena with these standing in it.
    pub fn with_props(self, props: Vec<Prop>) -> Self {
        let everything = self.solids.iter().copied().chain(props.iter().map(|prop| prop.solid));
        let everything: Vec<Solid> = everything.chain(self.hulks.iter().map(Hulk::bounds)).collect();
        Self { grid: Grid::new(self.half, everything.iter()), props, ..self }
    }

    /// The same arena in open space with these wrecks in it. Its props come after them.
    pub(crate) fn in_space(self, place: Place, space: Space, hulks: Vec<Hulk>) -> Self {
        /// Whatever flies out of play below goes on for a while.
        const FAR_BELOW: Fp = fp_int(-900);
        let level = hulks.iter().filter(|hulk| hulk.level).flat_map(Hulk::solids);
        let solids: Vec<Solid> = self.solids.iter().copied().chain(level).collect();
        let first_ice = solids.len();
        Self { place, floor: FAR_BELOW, space: Some(space), hulks, solids, first_ice, ..self }.with_props(Vec::new())
    }

    /// The wrecks that no block of the arena's own stands for.
    pub fn tilted(&self) -> impl Iterator<Item = &Hulk> {
        self.hulks.iter().filter(|hulk| !hulk.level)
    }

    /// The same arena with these in place of the metal blocks and the ice that it has.
    pub(crate) fn with_solids(mut self, solids: Vec<Solid>) -> Self {
        // The ice comes last, and none of it was touched.
        self.first_ice = solids.len() - (self.solids.len() - self.first_ice);
        let props = std::mem::take(&mut self.props);
        Self { solids, ..self }.with_props(props)
    }

    /// The same arena without these blocks, and with these in it that nothing breaks.
    pub(crate) fn with_changed(mut self, gone: &[Solid], new: &[Solid], ice: bool) -> Self {
        let (metal, frozen) = self.solids.split_at(self.first_ice);
        let kept = |solids: &[Solid]| solids.iter().filter(|solid| !gone.contains(solid)).copied().collect::<Vec<_>>();
        let (mut metal, mut frozen) = (kept(metal), kept(frozen));
        if ice {
            frozen.extend(new)
        } else {
            metal.extend(new)
        }
        self.firm.extend(new);
        self.first_ice = metal.len();
        metal.extend(frozen);
        let props = std::mem::take(&mut self.props);
        Self { solids: metal, ..self }.with_props(props)
    }

    pub fn props(&self) -> &[Prop] {
        &self.props
    }

    /// Everything solid that is not broken, and which prop it is if it is one.
    pub(crate) fn standing(&self, states: &[PropState]) -> impl Iterator<Item = (&Solid, Option<usize>)> {
        let props = self.props.iter().zip(states).enumerate();
        let props = props.filter(|(_, (_, state))| !state.broken).map(|(index, (prop, _))| (&prop.solid, Some(index)));
        self.solids.iter().map(|solid| (solid, None)).chain(props)
    }

    /// How far along `way` a line from `from` first meets something solid or the floor, as a share
    /// of `way`, and which prop that is if it is one. Nothing if the way is clear.
    pub(crate) fn first_touch(&self, states: &[PropState], from: Vec3Fp, way: Vec3Fp) -> Option<Touch> {
        let solids = self.standing(states).filter_map(|(solid, prop)| Some((solid.first_touch(from, way)?, prop)));
        let hulks = self.tilted().filter_map(|hulk| Some((hulk.first_touch(from, way)?, None)));
        solids.chain(hulks).chain(self.floor_touch(from, way).map(|share| (share, None))).min()
    }

    /// The same for a line no longer than a square of the grid, and much faster.
    pub(crate) fn first_touch_nearby(&self, states: &[PropState], from: Vec3Fp, way: Vec3Fp) -> Option<Touch> {
        let mut first = self.floor_touch(from, way).map(|share| (share, None));
        if self.grid.squares.is_empty() {
            return first;
        }
        let to = from + way;
        let (a, b) = (self.grid.square(self.half, from), self.grid.square(self.half, to));
        for z in a.1.min(b.1)..=a.1.max(b.1) {
            for x in a.0.min(b.0)..=a.0.max(b.0) {
                for &index in &self.grid.squares[(z * self.grid.across + x) as usize] {
                    let index = usize::from(index);
                    let prop = index.checked_sub(self.solids.len());
                    if let Some(hulk) = prop.and_then(|prop| prop.checked_sub(self.props.len())) {
                        let hulk = Some(&self.hulks[hulk]).filter(|hulk| !hulk.level);
                        let touch = hulk.and_then(|hulk| hulk.first_touch(from, way)).map(|share| (share, None));
                        first = first.into_iter().chain(touch).min();
                        continue;
                    }
                    let solid = match prop {
                        Some(prop) if states[prop].broken => continue,
                        Some(prop) => &self.props[prop].solid,
                        None => &self.solids[index],
                    };
                    let touch = solid.first_touch(from, way).map(|share| (share, prop));
                    first = first.into_iter().chain(touch).min();
                }
            }
        }
        first
    }

    pub(crate) fn floor_touch(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
        // Some floors are so far down that the distance to them doesn't fit in an `Fp`.
        let height = i64::from(from.y.to_bits()) - i64::from(self.floor.to_bits());
        let drop = i64::from(-way.y.to_bits());
        if height <= 0 {
            return Some(Fp::ZERO);
        }
        (drop >= height).then(|| Fp::from_bits(((height << 16) / drop) as i32))
    }

    /// Whether nothing stands between two places.
    pub(crate) fn in_sight(&self, states: &[PropState], from: Vec3Fp, to: Vec3Fp) -> bool {
        let way = to - from;
        !self.standing(states).any(|(solid, _)| solid.first_touch(from, way).is_some())
            && !self.tilted().any(|hulk| hulk.first_touch(from, way).is_some())
    }

    /// The first arena: 2 km across, because an afterburner covers half of that.
    pub fn colony() -> Self {
        let mut solids = NEAR_SIDE.to_vec();
        solids.extend(NEAR_SIDE.iter().map(Solid::across_the_middle));
        let spawns = [(Vec3Fp::ints(0, 0, 440), 0), (Vec3Fp::ints(0, 0, -440), 0x8000)];
        Self::new(fp_int(1000), fp_int(450), solids, spawns)
            .with_props(props::colony())
            .with_landmarks(&[(110, 40, 0), (170, 640, 0), (-540, 520, 0)], &[(-240, 150, 42), (0, 560, 80)])
    }

    /// A bare floor, for tests and measurements.
    pub fn flat(half: i32) -> Self {
        Self::new(fp_int(half), fp_int(1000), Vec::new(), [(Vec3Fp::ZERO, 0); 2])
    }
}

/// How far along a line something is, and which prop it is if it is one.
pub(crate) type Touch = (Fp, Option<usize>);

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
        for place in Place::ALL {
            check_grid(&place.arena());
        }
    }

    fn check_grid(arena: &Arena) {
        let mut states = vec![PropState::default(); arena.props().len()];
        states.iter_mut().step_by(3).for_each(|state| state.broken = true);
        let mut dice = 7_u32;
        let mut roll = |most: i32| {
            dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (dice >> 8) as i32 % (most * 2) - most
        };
        let mut touches = 0;
        for _ in 0..20_000 {
            let from = Vec3Fp::ints(roll(1_000), roll(60) + 61 + arena.floor.to_num::<i32>(), roll(1_000));
            let way = Vec3Fp::ints(roll(30), roll(30), roll(30));
            let slow = arena.first_touch(&states, from, way);
            assert_eq!(arena.first_touch_nearby(&states, from, way), slow, "from {from:?} along {way:?}");
            touches += u32::from(slow.is_some());
        }
        assert!(touches > 1_000, "only {touches} touched anything");
    }
}
