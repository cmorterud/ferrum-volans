//! What hits leave behind, for as long as the fight lasts. The shaders draw it (scars.wesl); this
//! keeps the lists they read: one of the colony's scars, and one for each part of each mech, held
//! in that part's own space so that a scar moves with the joint.
//!
//! Both lists have a fixed size. When one is full the oldest scar gives way, and great scars never
//! give way to bullet holes.

use bevy::{asset::RenderAssetUsages, platform::collections::HashSet, prelude::*, render::storage::ShaderBuffer};

/// Only the graphics card keeps the data.
macro_rules! card {
    ($data:expr) => {
        ShaderBuffer::new($data, RenderAssetUsages::RENDER_WORLD)
    };
}

/// What made a scar. The order is the one in scars.wesl.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Bullet,
    Shell,
    Beam,
    Blast,
    /// The two sides' plasma burns in different colors.
    PlasmaCool,
    PlasmaWarm,
}

impl Mark {
    fn small(self) -> bool {
        self == Self::Bullet
    }

    /// How far it shows from its middle on a mech and on the colony, in meters.
    pub fn reach(self, on_mech: bool) -> f32 {
        let (mech, colony) = match self {
            Self::Bullet => (0.95, 2.3),
            Self::Shell => (2.9, 9.0),
            Self::Beam => (2.5, 6.5),
            Self::Blast => (2.5, 7.5),
            Self::PlasmaCool | Self::PlasmaWarm => (2.4, 6.5),
        };
        if on_mech { mech } else { colony }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Scar {
    pub at: Vec3,
    /// Out of the surface.
    pub out: Vec3,
    /// The way the shot was going.
    pub way: Vec3,
    pub reach: f32,
    pub mark: Mark,
    /// From 0 to 1, so that no two look alike.
    pub seed: f32,
    /// By [`Time::elapsed_secs_wrapped`], which is the shaders' clock.
    pub born: f32,
}

/// `Scar` as scars.wesl has it.
type Packed = [[f32; 4]; 3];
const NOTHING: Packed = [[0.0; 4]; 3];

/// Seconds after which a scar has nothing left that glows.
const COLD: f32 = 60.0;
/// The shaders' clock starts again after an hour.
const HOUR: f32 = 3600.0;

impl Scar {
    fn age(&self, now: f32) -> f32 {
        if self.born < 0.0 { COLD } else { (now - self.born).rem_euclid(HOUR) }
    }

    fn packed(&self) -> Packed {
        [
            self.at.extend(self.reach).to_array(),
            self.out.extend(self.mark as u32 as f32 + self.seed.clamp(0.001, 0.99)).to_array(),
            self.way.extend(self.born).to_array(),
        ]
    }
}

/// A list where the newest takes the place of the oldest.
#[derive(Clone)]
struct Ring {
    all: Vec<Scar>,
    most: usize,
    next: usize,
}

impl Ring {
    fn new(most: usize) -> Self {
        Self { all: Vec::new(), most, next: 0 }
    }

    /// A hit on top of one like it heats that one up again and widens it.
    fn add(&mut self, scar: Scar) {
        let same = |old: &&mut Scar| {
            old.mark == scar.mark && old.at.distance(scar.at) < scar.reach * 0.22 && old.out.dot(scar.out) > 0.8
        };
        if let Some(old) = self.all.iter_mut().find(same) {
            old.born = scar.born;
            old.reach = (old.reach * 1.12).min(scar.reach * 1.5);
        } else if self.all.len() < self.most {
            self.all.push(scar);
        } else {
            self.all[self.next] = scar;
            self.next = (self.next + 1) % self.most;
        }
    }

    /// Newest first.
    fn newest(&self) -> impl Iterator<Item = &Scar> {
        let (new, old) = self.all.split_at(self.next);
        new.iter().rev().chain(old.iter().rev())
    }

    fn clear(&mut self) {
        self.all.clear();
        self.next = 0;
    }

    fn settle(&mut self, now: f32) {
        for scar in &mut self.all {
            if scar.age(now) >= COLD {
                scar.born = -1.0;
            }
        }
    }
}

// The colony's scars are found through a table: the world is cut into cubes, and each cube has room
// for this many. These match colony.wesl.
const CELL: f32 = 8.0;
const CELLS: usize = 4096;
const WORDS: usize = 8;
/// Scars on the colony at once.
const GREAT: usize = 320;
const SMALL: usize = 704;

/// Scars on one part of a mech at once. The sum matches battle.wesl.
const PART_GREAT: usize = 7;
const PART_SMALL: usize = 9;
const PER_PART: usize = PART_GREAT + PART_SMALL;
/// A part's number has to fit in the last byte of its mesh tag, and 0 is for parts without scars.
const PARTS: usize = 256;

struct Part {
    great: Ring,
    small: Ring,
}

#[derive(Resource)]
pub struct Scars {
    great: Ring,
    small: Ring,
    parts: Vec<Part>,
    /// Numbers of parts that are gone, to be given out again.
    free: Vec<u32>,
    colony_changed: bool,
    parts_changed: bool,
    pub(crate) list: Handle<ShaderBuffer>,
    pub(crate) cells: Handle<ShaderBuffer>,
    pub(crate) wounds: Handle<ShaderBuffer>,
}

impl FromWorld for Scars {
    fn from_world(world: &mut World) -> Self {
        let mut buffers = world.resource_mut::<Assets<ShaderBuffer>>();
        Self {
            great: Ring::new(GREAT),
            small: Ring::new(SMALL),
            parts: Vec::new(),
            free: Vec::new(),
            colony_changed: false,
            parts_changed: false,
            list: buffers.add(card!(vec![NOTHING; GREAT + SMALL])),
            cells: buffers.add(card!(vec![0_u32; CELLS * WORDS])),
            wounds: buffers.add(card!(vec![NOTHING; PARTS * PER_PART])),
        }
    }
}

impl Scars {
    /// A number for one more part that can be scarred, or 0 when they have run out.
    pub(crate) fn new_part(&mut self) -> u32 {
        if let Some(part) = self.free.pop() {
            return part;
        }
        if self.parts.len() + 1 >= PARTS {
            return 0;
        }
        self.parts.push(Part { great: Ring::new(PART_GREAT), small: Ring::new(PART_SMALL) });
        self.parts.len() as u32
    }

    /// Takes a number back.
    pub(crate) fn no_part(&mut self, part: u32) {
        if part != 0 {
            self.heal(part);
            self.free.push(part);
        }
    }

    pub(crate) fn wound(&mut self, part: u32, scar: Scar) {
        let Some(part) = (part as usize).checked_sub(1).and_then(|i| self.parts.get_mut(i)) else { return };
        if scar.mark.small() { &mut part.small } else { &mut part.great }.add(scar);
        self.parts_changed = true;
    }

    pub(crate) fn heal(&mut self, part: u32) {
        let Some(part) = (part as usize).checked_sub(1).and_then(|i| self.parts.get_mut(i)) else { return };
        if !(part.great.all.is_empty() && part.small.all.is_empty()) {
            part.great.clear();
            part.small.clear();
            self.parts_changed = true;
        }
    }

    /// A scar on the colony, in the world.
    pub fn add(&mut self, scar: Scar) {
        if scar.mark.small() { &mut self.small } else { &mut self.great }.add(scar);
        self.colony_changed = true;
    }

    /// Takes the colony's scars away in a box, for things that are gone.
    pub fn clear_box(&mut self, min: Vec3, max: Vec3) {
        for ring in [&mut self.great, &mut self.small] {
            let before = ring.all.len();
            // The order is what tells old from new.
            ring.all.rotate_left(ring.next);
            ring.all.retain(|scar| scar.at.clamp(min, max) != scar.at);
            ring.next = 0;
            self.colony_changed |= ring.all.len() != before;
        }
    }

    /// Everything on the colony, for a new game.
    pub fn clear(&mut self) {
        self.great.clear();
        self.small.clear();
        self.colony_changed = true;
    }

    /// The colony's list and its table of cubes.
    fn colony(&self) -> (Vec<Packed>, Vec<u32>) {
        let mut list: Vec<Packed> = Vec::with_capacity(GREAT + SMALL);
        let mut cells = vec![0_u32; CELLS * WORDS];
        for scar in self.great.newest().chain(self.small.newest()) {
            list.push(scar.packed());
            let number = list.len() as u32;
            let mut seen = HashSet::new();
            for cell in cubes(scar) {
                // Two cubes can share a place in the table. The scar is only needed there once.
                if !seen.insert(cell) {
                    continue;
                }
                let words = &mut cells[cell * WORDS..][..WORDS];
                if let Some(word) = words.iter_mut().find(|word| **word >> 16 == 0) {
                    *word |= if *word == 0 { number } else { number << 16 };
                }
            }
        }
        list.resize(GREAT + SMALL, NOTHING);
        (list, cells)
    }

    fn wounds(&self) -> Vec<Packed> {
        let mut out = vec![NOTHING; PARTS * PER_PART];
        for (i, part) in self.parts.iter().enumerate() {
            let place = &mut out[(i + 1) * PER_PART..][..PER_PART];
            for (to, scar) in place.iter_mut().zip(part.great.all.iter().chain(&part.small.all)) {
                *to = scar.packed();
            }
        }
        out
    }
}

/// The place in the table of a cube of the world. The same sum as in colony.wesl.
fn cell(cube: IVec3) -> usize {
    let c = cube.as_uvec3();
    let mixed = c.x.wrapping_mul(73_856_093) ^ c.y.wrapping_mul(19_349_663) ^ c.z.wrapping_mul(83_492_791);
    mixed as usize % CELLS
}

/// The cubes that a scar can show in: the ones near it that its surface runs through.
fn cubes(scar: &Scar) -> impl Iterator<Item = usize> {
    let (from, to) = ((scar.at - scar.reach) / CELL, (scar.at + scar.reach) / CELL);
    let (from, to) = (from.floor().as_ivec3(), to.floor().as_ivec3());
    let (at, out, reach) = (scar.at, scar.out, scar.reach);
    let all =
        (from.x..=to.x).flat_map(move |x| (from.y..=to.y).flat_map(move |y| (from.z..=to.z).map(move |z| IVec3::new(x, y, z))));
    all.filter(move |cube| {
        let low = cube.as_vec3() * CELL;
        let near = at.clamp(low, low + CELL).distance_squared(at) < reach * reach;
        let off = (low + CELL / 2.0 - at).dot(out).abs();
        near && off < reach * 0.8 + CELL / 2.0 * out.abs().element_sum()
    })
    .map(cell)
}

/// Sends the lists to the graphics card when they have changed.
pub fn upload(mut scars: ResMut<Scars>, time: Res<Time>, mut buffers: ResMut<Assets<ShaderBuffer>>) {
    if !scars.colony_changed && !scars.parts_changed {
        return;
    }
    let now = time.elapsed_secs_wrapped();
    let scars = &mut *scars;
    if std::mem::take(&mut scars.colony_changed) {
        scars.great.settle(now);
        scars.small.settle(now);
        let (list, cells) = scars.colony();
        let _ = buffers.insert(&scars.list, card!(list));
        let _ = buffers.insert(&scars.cells, card!(cells));
    }
    if std::mem::take(&mut scars.parts_changed) {
        for part in &mut scars.parts {
            part.great.settle(now);
            part.small.settle(now);
        }
        let _ = buffers.insert(&scars.wounds, card!(scars.wounds()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::Dice;

    fn scars() -> Scars {
        Scars {
            great: Ring::new(GREAT),
            small: Ring::new(SMALL),
            parts: Vec::new(),
            free: Vec::new(),
            colony_changed: false,
            parts_changed: false,
            list: Handle::default(),
            cells: Handle::default(),
            wounds: Handle::default(),
        }
    }

    fn scar(at: Vec3, mark: Mark) -> Scar {
        Scar { at, out: Vec3::Y, way: Vec3::NEG_Y, reach: mark.reach(false), mark, seed: 0.5, born: 1.0 }
    }

    /// The scars that colony.wesl would look at for a place.
    fn seen(list: &[Packed], cells: &[u32], at: Vec3) -> Vec<Vec3> {
        let cube = (at / CELL).floor().as_ivec3();
        let words = &cells[cell(cube) * WORDS..][..WORDS];
        let numbers = words.iter().flat_map(|word| [word & 0xffff, word >> 16]).filter(|number| *number > 0);
        numbers.map(|number| Vec4::from(list[number as usize - 1][0]).truncate()).collect()
    }

    #[test]
    fn a_scar_is_found_from_everywhere_it_shows() {
        let mut all = scars();
        let mut dice = Dice(9);
        let mut places = Vec::new();
        for i in 0..60 {
            let at = dice.ball() * Vec3::new(900.0, 0.0, 900.0) + Vec3::Y * dice.range(0.0, 200.0);
            let mark = [Mark::Bullet, Mark::Shell, Mark::Beam][i % 3];
            let mut scar = scar(at, mark);
            scar.out = [Vec3::X, Vec3::Y, Vec3::NEG_Z][i % 3];
            all.add(scar);
            places.push(scar);
        }
        let (list, cells) = all.colony();
        for scar in places {
            for _ in 0..200 {
                let off = dice.ball() * scar.reach * 0.99;
                let on = scar.at + off - scar.out * off.dot(scar.out);
                assert!(seen(&list, &cells, on).contains(&scar.at), "{scar:?} is not found at {on}");
            }
        }
    }

    #[test]
    fn old_scars_give_way_to_new_ones_and_great_ones_not_to_small_ones() {
        let mut all = scars();
        all.add(scar(Vec3::new(-300.0, 0.0, 0.0), Mark::Shell));
        for i in 0..SMALL * 2 {
            all.add(scar(Vec3::new(i as f32 * 3.0, 0.0, 0.0), Mark::Bullet));
        }
        assert_eq!((all.great.all.len(), all.small.all.len()), (1, SMALL));
        let first = all.small.newest().next().unwrap().at.x;
        let last = all.small.newest().last().unwrap().at.x;
        assert_eq!((first, last), ((SMALL * 2 - 1) as f32 * 3.0, SMALL as f32 * 3.0));
        let (list, _) = all.colony();
        assert_eq!(list.len(), GREAT + SMALL);
    }

    #[test]
    fn hits_on_one_spot_make_one_deeper_scar() {
        let mut all = scars();
        for i in 0..20 {
            all.add(Scar { born: i as f32, ..scar(Vec3::X * 0.01 * i as f32, Mark::Beam) });
        }
        assert_eq!(all.great.all.len(), 1);
        assert_eq!(all.great.all[0].born, 19.0);
        assert!(all.great.all[0].reach <= Mark::Beam.reach(false) * 1.5);
    }

    #[test]
    fn a_new_machine_has_no_wounds() {
        let mut all = scars();
        let (one, two) = (all.new_part(), all.new_part());
        all.wound(one, scar(Vec3::ZERO, Mark::Beam));
        all.wound(two, scar(Vec3::ZERO, Mark::Bullet));
        all.wound(0, scar(Vec3::ZERO, Mark::Bullet));
        all.heal(one);
        let wounds = all.wounds();
        assert_eq!(wounds[one as usize * PER_PART], NOTHING);
        assert_ne!(wounds[two as usize * PER_PART], NOTHING);
        assert_eq!(wounds[..PER_PART], [NOTHING; PER_PART]);
    }

    #[test]
    fn what_stood_in_a_box_takes_its_scars_along() {
        let mut all = scars();
        for x in 0..10 {
            all.add(scar(Vec3::X * x as f32 * 20.0, Mark::Shell));
        }
        all.clear_box(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(45.0, 1.0, 1.0));
        assert_eq!(all.great.all.len(), 7);
        assert_eq!(all.great.newest().next().unwrap().at.x, 180.0);
    }

    #[test]
    fn a_scar_goes_cold_even_when_the_clock_starts_again() {
        let mut ring = Ring::new(4);
        ring.add(Scar { born: HOUR - 10.0, ..scar(Vec3::ZERO, Mark::Beam) });
        ring.settle(5.0);
        assert_eq!(ring.all[0].born, HOUR - 10.0);
        ring.settle(70.0);
        assert_eq!(ring.all[0].born, -1.0);
    }
}
