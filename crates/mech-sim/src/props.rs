//! What breaks: containers, fuel tanks, masts and low walls standing about the arena.

use crate::arena::{Arena, Solid};
use crate::giant::Deck;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, wide_mul};
use crate::tuning::Tuning;
use crate::units::Size;
use crate::world::{EventKind, World};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PropKind {
    /// A container, alone or stacked. A mech at speed goes straight through it.
    Cargo,
    /// Fuel, which explodes and sets off what is near it.
    Tank,
    /// Tall and thin.
    Mast,
    /// A low wall that takes some shooting, or an afterburner, to get through.
    Barrier,
    /// A plate of thin ice over a crevasse, level with the ground. What stands on it wears it out.
    /// How is in `crust.rs`.
    Crust,
    /// One leaf of a great gate. An afterburner goes through it.
    Gate,
    /// A low house. An afterburner goes through it, and so does a fortress that walks.
    House,
    /// A building that takes more than a gun to bring down.
    Tower,
    /// A block of a ship's section. Nothing that anybody carries breaks it: it goes when its section does, and
    /// that is up to the mission.
    Section,
    /// A girder that hangs in a roof and may come down. Until it has it counts as broken, and nothing touches it.
    /// Once it lies there it can be cut in two, or gone through.
    Girder,
    /// A rib of a ship, the barrel of a great gun or a chimney. To everything but a blade it is a part of the place.
    Spar,
}

/// Something that breaks, as it stands when a game starts.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Prop {
    pub kind: PropKind,
    pub solid: Solid,
}

/// What has become of one of the arena's props.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct PropState {
    pub damage: Fp,
    /// It is gone, and nothing touches it any more.
    pub broken: bool,
    /// Ticks until a tank that another one set off goes up as well, or until thin ice that others broke away
    /// from gives way. 0 is not lit.
    pub fuse: u16,
    /// Who lit it.
    pub(crate) lit_by: u8,
}

impl PropKind {
    /// The damage that breaks it.
    pub fn armor(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Cargo => tuning.cargo_armor,
            Self::Tank => tuning.tank_armor,
            Self::Mast => tuning.mast_armor,
            Self::Barrier => tuning.barrier_armor,
            Self::Crust => tuning.crust_armor,
            Self::Gate => tuning.gate_armor,
            Self::House => tuning.house_armor,
            Self::Tower => tuning.house_armor * 6,
            Self::Section | Self::Spar => Fp::MAX,
            Self::Girder => tuning.girder_armor,
        }
    }

    /// Whether one stroke of a blade goes all the way through it.
    pub fn is_cut(self) -> bool {
        matches!(self, Self::Cargo | Self::Tank | Self::Mast | Self::Barrier | Self::Girder | Self::Spar)
    }

    /// Whether no gun and no mech that runs into it does anything to it.
    pub fn holds(self) -> bool {
        matches!(self, Self::Section | Self::Spar)
    }

    /// How fast a mech has to run into it to go through it.
    pub fn smash_speed(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Cargo | Self::Tank | Self::Mast => tuning.smash_speed,
            Self::Barrier | Self::Gate | Self::Girder | Self::House => tuning.smash_wall_speed,
            Self::Crust => tuning.crust_smash,
            Self::Section | Self::Tower | Self::Spar => Fp::MAX,
        }
    }
}

/// From a tank blowing up to the ones it reaches going up too: long enough to see it spread.
const FUSE: u16 = 7;

/// What a moving mech meets: the arena, and the props it may break on its way.
pub(crate) struct Ground<'a> {
    pub arena: &'a Arena,
    pub props: &'a mut [PropState],
    pub tuning: &'a Tuning,
    /// How big what moves is.
    pub size: Size,
    /// The height of the ground under all of it. Not that of the arena if it sinks.
    pub floor: Fp,
    /// What moves by itself and can be stood on, if there is anything like it near.
    pub deck: Option<Deck<'a>>,
    /// Blocks that it goes through for now.
    pub through: &'a [Solid],
    /// What was run through, and how fast. Already gone, but nothing has come of it yet.
    pub smashed: Vec<(usize, Vec3Fp)>,
}

impl<'a> Ground<'a> {
    pub fn new(arena: &'a Arena, props: &'a mut [PropState], tuning: &'a Tuning, size: Size) -> Self {
        Self { arena, props, tuning, size, floor: arena.floor, deck: None, through: &[], smashed: Vec::new() }
    }

    /// Goes through a prop if `speed` straight into it is enough, and says whether it did.
    pub fn smash(&mut self, prop: Option<usize>, speed: Fp, velocity: Vec3Fp) -> bool {
        let Some(prop) = prop else {
            return false;
        };
        let goes = speed > self.arena.props()[prop].kind.smash_speed(self.tuning);
        if goes {
            self.go_through(prop, velocity);
        }
        goes
    }

    /// Goes through what floats over a body that flies up fast enough. Its head goes from `from` to `to`.
    pub fn break_up(&mut self, at: Vec2Fp, from: Fp, to: Fp, velocity: Vec3Fp) {
        if self.arena.space.is_none() {
            return;
        }
        for (index, prop) in self.arena.props().iter().enumerate() {
            let solid = &prop.solid;
            if !self.props[index].broken && (from..to).contains(&solid.min.y) && solid.under(at, self.size.radius) {
                self.smash(Some(index), velocity.y, velocity);
            }
        }
    }

    pub fn go_through(&mut self, prop: usize, velocity: Vec3Fp) {
        self.props[prop].broken = true;
        self.smashed.push((prop, velocity));
    }
}

impl World {
    /// Everything solid that is still standing.
    pub fn solids(&self) -> impl Iterator<Item = &Solid> {
        self.arena.standing(&self.props).map(|(solid, _)| solid)
    }

    /// Burns down the fuses that other explosions lit.
    pub(crate) fn burn_fuses(&mut self) {
        for prop in 0..self.props.len() {
            let state = &mut self.props[prop];
            if state.fuse == 0 || state.broken {
                continue;
            }
            state.fuse -= 1;
            if state.fuse == 0 {
                let by = usize::from(state.lit_by);
                self.break_prop(prop, Vec3Fp::ZERO, by);
            }
        }
    }

    /// Damages a prop with something moving at `way`, and says whether that broke it.
    pub(crate) fn hit_prop(&mut self, prop: usize, damage: Fp, at: Vec3Fp, way: Vec3Fp, by: usize) -> bool {
        if damage > 0 && self.arena.props()[prop].kind == PropKind::Section && self.side(by) == 1 && self.is_rocket(prop) {
            self.hurt_rocket(mul(damage, self.tuning.rocket_share / 100));
        }
        let state = &mut self.props[prop];
        if state.broken || damage <= 0 || self.arena.props()[prop].kind.holds() {
            return false;
        }
        let armor = self.arena.props()[prop].kind.armor(&self.tuning);
        state.damage = (state.damage + damage).min(armor);
        if state.damage < armor {
            self.tell(by, EventKind::PropHit { prop, at });
            return false;
        }
        self.break_prop(prop, way, by);
        true
    }

    pub(crate) fn break_prop(&mut self, prop: usize, way: Vec3Fp, by: usize) {
        self.take_down(prop, way, by, false);
    }

    /// A mech at speed went through it. In a lunge its blade got there first.
    pub(crate) fn run_through(&mut self, prop: usize, way: Vec3Fp, by: usize) {
        let cut = self.mechs[by].blade.lunging() && self.arena.props()[prop].kind.is_cut();
        self.take_down(prop, way, by, cut);
    }

    /// If it was `cut` then by a blade.
    pub(crate) fn take_down(&mut self, prop: usize, way: Vec3Fp, by: usize, cut: bool) {
        self.props[prop].broken = true;
        let arena = self.arena.clone();
        let Prop { kind, solid } = arena.props()[prop];
        let at = solid.middle();
        // Fuel doesn't fall in two.
        let cut = cut && kind != PropKind::Tank;
        self.tell(by, EventKind::PropBroken { prop, at, way, cut });
        // What stood on it comes down as well.
        for (index, above) in arena.props().iter().enumerate() {
            if !self.props[index].broken && above.solid.min.y == solid.max.y && above.solid.overlaps_from_above(&solid) {
                self.take_down(index, way.scaled(Fp::lit("0.5")), by, cut);
            }
        }
        match kind {
            PropKind::Tank => self.blow_up(at, by),
            PropKind::Crust => self.break_away(prop, by),
            _ => {}
        }
    }

    /// Fire doesn't take sides: a tank hurts whoever set it off as much as anyone.
    fn blow_up(&mut self, at: Vec3Fp, by: usize) {
        let tuning = self.tuning;
        self.blast_units(at, tuning.tank_blast, tuning.tank_damage, tuning.tank_impact, tuning.tank_push, by, None);
        self.blast_props(at, tuning.tank_blast, tuning.tank_damage, by, None);
    }

    /// Damages every prop within `reach` but `spared`, less the further off it is.
    pub(crate) fn blast_props(&mut self, at: Vec3Fp, reach: Fp, damage: Fp, by: usize, spared: Option<usize>) {
        for index in 0..self.props.len() {
            let Prop { kind, solid } = self.arena.props()[index];
            let state = self.props[index];
            if state.broken || state.fuse > 0 || Some(index) == spared || kind.holds() {
                continue;
            }
            let away = solid.closest(at) - at;
            // Checked by the axes first, because the square of a long way off would not fit.
            if away.x.abs().max(away.y.abs()).max(away.z.abs()) >= reach || away.length_squared() >= wide_mul(reach, reach) {
                continue;
            }
            let share = Fp::ONE - away.length() / reach;
            let damage = crate::math::mul(damage, share);
            let fuse = match kind {
                PropKind::Tank => FUSE,
                // It breaks up outward from the middle of the blast.
                PropKind::Crust => FUSE + (away.length() / 3).to_num::<u16>(),
                _ => 0,
            };
            if fuse > 0 && state.damage + damage >= kind.armor(&self.tuning) {
                let state = &mut self.props[index];
                (state.fuse, state.lit_by) = (fuse, by as u8);
                continue;
            }
            // Thrown outward, faster the nearer it was.
            let out = (solid.middle() - at).normalized().scaled(crate::math::mul(fp_int(70), share));
            self.hit_prop(index, damage, solid.closest(at), out, by);
        }
    }
}

/// A box by its middle on the ground, its size, and the height of its underside, in metres.
pub(crate) const fn boxed(kind: PropKind, x: i32, z: i32, wide: i32, deep: i32, bottom: i32, tall: i32) -> Prop {
    let min = Vec3Fp::ints(x - wide / 2, bottom, z - deep / 2);
    Prop { kind, solid: Solid { min, max: Vec3Fp::ints(x + wide / 2, bottom + tall, z + deep / 2) } }
}

/// Containers side by side and on top of each other, with the top layer half empty.
pub(crate) struct Stack {
    pub x: i32,
    pub z: i32,
    /// The height of what it stands on.
    pub on: i32,
    /// Whether the long side of a container runs along x.
    pub across: bool,
    /// How many next to each other, end to end, and high.
    pub size: (i32, i32, i32),
}

pub(crate) const fn stack(x: i32, z: i32, across: bool, size: (i32, i32, i32)) -> Stack {
    Stack { x, z, on: 0, across, size }
}

const STACKS: &[Stack] = &[
    // Either side of the way out from the start, to skate between or straight through.
    stack(-44, 370, false, (2, 1, 2)),
    stack(56, 404, true, (2, 1, 1)),
    stack(-24, 260, true, (2, 1, 1)),
    // A yard in front of the towers.
    stack(130, 330, false, (3, 1, 3)),
    stack(172, 350, true, (3, 1, 2)),
    stack(150, 400, false, (2, 2, 2)),
    stack(150, 270, true, (2, 1, 3)),
    // In the streets between them.
    stack(285, 235, true, (2, 1, 2)),
    stack(285, 170, false, (2, 1, 1)),
    stack(384, 200, false, (2, 1, 3)),
    // By the stair of rooftops, and one on a roof.
    stack(-360, 330, false, (2, 2, 2)),
    stack(-480, 320, false, (2, 1, 3)),
    Stack { x: -420, z: 330, on: 34, across: true, size: (2, 1, 1) },
    Stack { x: 240, z: 280, on: 60, across: true, size: (2, 1, 2) },
    // Out where there is room to launch.
    stack(610, 330, false, (3, 1, 3)),
    stack(640, 420, true, (3, 1, 2)),
    stack(-640, 420, false, (3, 1, 3)),
    stack(-600, 340, true, (2, 1, 2)),
    stack(340, 640, true, (3, 1, 3)),
    stack(-340, 640, false, (3, 1, 2)),
];

const LOOSE: &[Prop] = &[
    // Fuel under the bridge: one shot clears the lot.
    boxed(PropKind::Tank, -205, 150, 10, 10, 0, 14),
    boxed(PropKind::Tank, -230, 146, 10, 10, 0, 14),
    boxed(PropKind::Tank, -255, 154, 10, 10, 0, 14),
    boxed(PropKind::Tank, 200, 322, 10, 10, 0, 14),
    boxed(PropKind::Tank, 200, 340, 10, 10, 0, 14),
    boxed(PropKind::Tank, 390, 292, 10, 10, 0, 14),
    boxed(PropKind::Tank, 660, 250, 10, 10, 0, 14),
    boxed(PropKind::Tank, 676, 262, 10, 10, 0, 14),
    boxed(PropKind::Tank, -620, 250, 10, 10, 0, 14),
    boxed(PropKind::Tank, 400, 560, 10, 10, 0, 14),
    boxed(PropKind::Tank, -420, 600, 10, 10, 0, 14),
    // Lamps down the middle, and aerials further out.
    boxed(PropKind::Mast, -24, 140, 4, 4, 0, 46),
    boxed(PropKind::Mast, 24, 140, 4, 4, 0, 46),
    boxed(PropKind::Mast, -24, 220, 4, 4, 0, 46),
    boxed(PropKind::Mast, 24, 220, 4, 4, 0, 46),
    boxed(PropKind::Mast, -24, 300, 4, 4, 0, 46),
    boxed(PropKind::Mast, 24, 300, 4, 4, 0, 46),
    boxed(PropKind::Mast, -24, 500, 4, 4, 0, 46),
    boxed(PropKind::Mast, 24, 500, 4, 4, 0, 46),
    boxed(PropKind::Mast, 510, 180, 4, 4, 0, 46),
    boxed(PropKind::Mast, 510, 260, 4, 4, 0, 46),
    boxed(PropKind::Mast, -300, 260, 4, 4, 0, 46),
    boxed(PropKind::Mast, -300, 340, 4, 4, 0, 46),
    // Low walls across the open ground, to fight from behind for as long as they last.
    boxed(PropKind::Barrier, -120, 240, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -150, 240, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 60, 150, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 90, 150, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -200, 90, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -230, 90, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 200, 90, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 200, 60, 4, 24, 0, 9),
    boxed(PropKind::Barrier, -150, 380, 24, 4, 0, 9),
    boxed(PropKind::Barrier, -180, 380, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 420, 60, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 420, 30, 4, 24, 0, 9),
];

/// Everything breakable in the colony arena.
pub(crate) fn colony() -> Vec<Prop> {
    both_sides(STACKS, LOOSE)
}

/// The near side's props, and their twins on the far side.
pub(crate) fn both_sides(stacks: &[Stack], loose: &[Prop]) -> Vec<Prop> {
    let mut near = one_side(stacks, loose);
    let far: Vec<Prop> = near.iter().map(|prop| Prop { solid: prop.solid.across_the_middle(), ..*prop }).collect();
    near.extend(far);
    near
}

/// The same without twins.
pub(crate) fn one_side(stacks: &[Stack], loose: &[Prop]) -> Vec<Prop> {
    /// A container's width and height, and its length.
    const SIDE: i32 = 8;
    const LONG: i32 = 16;
    let mut near = Vec::new();
    for Stack { x, z, on, across, size: (beside, along, high) } in stacks {
        let (wide, deep) = if *across { (LONG, SIDE) } else { (SIDE, LONG) };
        let (columns, rows) = if *across { (*along, *beside) } else { (*beside, *along) };
        for layer in 0..*high {
            for spot in 0..columns * rows {
                // A stack nobody has touched since the last loading looks less like a wall.
                if layer > 0 && layer == high - 1 && spot % 2 == 1 {
                    continue;
                }
                let at = |middle: i32, spot: i32, count: i32, size: i32| middle + spot * size - (count - 1) * size / 2;
                let (x, z) = (at(*x, spot % columns, columns, wide), at(*z, spot / columns, rows, deep));
                near.push(boxed(PropKind::Cargo, x, z, wide, deep, on + layer * SIDE, SIDE));
            }
        }
    }
    near.extend(loose);
    near
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Place;
    use crate::mech;

    #[test]
    fn every_prop_stands_on_something_and_in_nothing() {
        for place in Place::ALL.into_iter().chain(Place::OF_MISSIONS) {
            check(&place.arena());
        }
    }

    fn check(arena: &Arena) {
        // The rocket is built of blocks that lie in each other and is held by its tower, as what falls is by nothing.
        let sections = arena.place.sections().iter().map(|section| section.count()).sum::<usize>();
        let props = if arena.space.is_some() { arena.props() } else { &arena.props()[sections..] };
        println!("{} props in the {}", props.len(), arena.place.name());
        let meet = |a: &Solid, b: &Solid| a.overlaps_from_above(b) && a.min.y < b.max.y && b.min.y < a.max.y;
        let touch = |a: &Solid, b: &Solid| {
            let along = |a: [Fp; 2], b: [Fp; 2]| a[0] <= b[1] && b[0] <= a[1];
            along([a.min.x, a.max.x], [b.min.x, b.max.x])
                && along([a.min.y, a.max.y], [b.min.y, b.max.y])
                && along([a.min.z, a.max.z], [b.min.z, b.max.z])
        };
        let adrift = |rib: &Solid| arena.place == Place::Shipfall && [315, 338].contains(&rib.middle().x.abs().to_num::<i32>());
        let mut wrong = Vec::new();
        for (index, prop) in props.iter().enumerate() {
            for solid in arena.solids.iter().filter(|solid| meet(&prop.solid, solid)) {
                wrong.push(format!("{prop:?} is in {solid:?}"));
            }
            // What takes the place of something else is never there at the same time.
            let both = |other: &&Prop| [prop.kind, other.kind] != [PropKind::Section; 2];
            for other in props[..index].iter().filter(both).filter(|other| meet(&prop.solid, &other.solid)) {
                wrong.push(format!("{prop:?} is in {other:?}"));
            }
            let under = arena.solids.iter().chain(props.iter().map(|prop| &prop.solid));
            // Thin ice lies between what it is frozen to, and sections hold on to each other.
            // In space everything floats.
            let stands = arena.space.is_some()
                || prop.solid.min.y == 0
                || prop.kind == PropKind::Section
                // A barrel is held by its turret, and two ribs across the hole in the wreck's deck by nothing that can be seen.
                || prop.kind == PropKind::Spar && (arena.solids.iter().any(|solid| touch(&prop.solid, solid)) || adrift(&prop.solid))
                || prop.kind == PropKind::Crust && prop.solid.max.y == 0
                || under.into_iter().any(|under| under.max.y == prop.solid.min.y && prop.solid.overlaps_from_above(under));
            if !stands {
                wrong.push(format!("{prop:?} hangs in the air"));
            }
            for (spawn, _) in arena.spawns {
                // In space whoever starts may do so high above something.
                let room = mech::RADIUS * 4;
                let beside = arena.space.is_some()
                    && (prop.solid.max.y + room < spawn.y || spawn.y + mech::HEIGHT + room < prop.solid.min.y);
                if !beside && prop.solid.under(spawn.flat(), room) {
                    wrong.push(format!("{prop:?} is in the way of a start"));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
