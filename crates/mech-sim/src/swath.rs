//! What a beam that is as wide as a house does along its way. A thin one only burns what its middle meets. This one takes
//! everything that it reaches to each side: props go, plates of thin ice give way, and the walls that it grazes break open.
//! Only what is behind something that still stands is safe from it.

use crate::beam::{BITE, Beam};
use crate::combat::Weapon;
use crate::loadout::Slot;
use crate::math::{Fp, Vec3Fp, fp_int, mul, wide_mul};
use crate::shelter::Lee;
use crate::world::World;

/// Half as wide as this, and it is one of those.
const WIDE: Fp = fp_int(4);
/// It leaves the barrel narrow, and is as wide as it gets so many metres on.
const OPENS: Fp = fp_int(30);
/// Its edge, where it tears at walls, as a share of half its width.
const EDGE: Fp = Fp::lit("0.8");
/// One bite in so many is one for the walls to each side of it, which then get all of those at once.
const GRAZES: u16 = 3;

/// A beam in the middle of a bite.
pub(crate) struct Swath {
    pub from: Vec3Fp,
    /// As far as it gets.
    pub line: Vec3Fp,
    /// Half its width.
    pub half: Fp,
}

impl Swath {
    pub fn is_wide(half: Fp) -> bool {
        half > WIDE
    }

    /// The place on its middle that is nearest to `at`, and how far along that is.
    fn beside(&self, at: Vec3Fp) -> (Vec3Fp, Fp) {
        let way = self.line.normalized();
        let along = Fp::from_num((at - self.from).wide_dot(way)).clamp(Fp::ZERO, self.line.length());
        (self.from + way.scaled(along), along)
    }

    /// Half its width so far along.
    fn half_at(&self, along: Fp) -> Fp {
        mul(self.half, (along / OPENS).clamp(Fp::lit("0.2"), Fp::ONE))
    }

    /// Its edges: where a line along each begins, and how it goes on.
    fn edges(&self) -> Vec<(Vec3Fp, Vec3Fp)> {
        let (way, long) = (self.line.normalized(), self.line.length());
        if long <= OPENS {
            return Vec::new();
        }
        let flat = way.flat().normalized();
        let side = Vec3Fp::new(-flat.z, Fp::ZERO, flat.x);
        let up = Vec3Fp::new(-mul(side.z, way.y), mul(side.z, way.x) - mul(side.x, way.z), mul(side.x, way.y));
        let off = mul(self.half, EDGE);
        let start = self.from + way.scaled(OPENS);
        let rest = way.scaled(long - OPENS);
        [side, side.scaled(-Fp::ONE), up].map(|out| (start + out.scaled(off), rest)).to_vec()
    }
}

impl World {
    /// Half the width of what this weapon burns, if it is a beam that is as wide as a house.
    pub fn swath_of(&self, index: usize, mount: usize) -> Option<Fp> {
        let own = &self.rigs.get(index)?.weapons[mount];
        let mech = &self.mechs[index];
        let half = match mech.loadout.weapon(Slot::MOUNTS[mount]) {
            Weapon::Beam => own.beam_size,
            Weapon::Swell => mul(own.swell_size, mech.flooding()?),
            _ => return None,
        };
        Swath::is_wide(half).then_some(half)
    }

    /// Where the edges of a beam that burns now run into something.
    pub fn grazed(&self, beam: &Beam, half: Fp) -> Vec<Vec3Fp> {
        let swath = Swath { from: beam.from, line: beam.to - beam.from, half };
        let round = beam.met.is_some_and(|met| !met.ends);
        let lees = if round { self.lees(self.side(beam.owner.into()), swath.from, swath.line, half) } else { Vec::new() };
        let touch = |(from, line): (Vec3Fp, Vec3Fp)| Some(from + line.scaled(self.first_touch(from, line)?.0));
        let lit = |at: &Vec3Fp| !lees.iter().any(|lee| lee.covers(*at));
        swath.edges().into_iter().filter_map(touch).filter(lit).collect()
    }

    /// Takes a bite out of all that stands in it but `spared`, which has had its share.
    pub(crate) fn lay_waste(
        &mut self,
        by: usize,
        weapon: Weapon,
        swath: &Swath,
        (to_props, to_walls): (Fp, Fp),
        spared: Option<usize>,
        lees: &[Lee],
    ) {
        let arena = self.arena.clone();
        for (index, prop) in arena.props().iter().enumerate() {
            if self.props[index].broken || Some(index) == spared {
                continue;
            }
            let (on, _) = swath.beside(prop.solid.middle());
            // What is long may be nearest to it somewhere else.
            let (on, along) = swath.beside(prop.solid.closest(on));
            let at = prop.solid.closest(on);
            let half = swath.half_at(along);
            let sheltered = lees.iter().any(|lee| lee.covers(at));
            if (at - on).length_squared() < wide_mul(half, half) && !sheltered && self.lit_by(swath, at, Fp::ONE) {
                self.hit_prop(index, to_props, at, swath.line, by);
            }
        }
        if !(self.tick / u32::from(BITE)).is_multiple_of(u32::from(GRAZES)) {
            return;
        }
        for (from, line) in swath.edges() {
            if let Some((share, None)) = self.first_touch(from, line)
                && !lees.iter().any(|lee| lee.covers(from + line.scaled(share)))
            {
                self.graze_wall(by, weapon, to_walls * i32::from(GRAZES), from + line.scaled(share), line);
            }
        }
    }

    /// Whether nothing that holds stands between the gun and this place in its beam, up to so far short of it.
    pub(crate) fn lit_by(&self, swath: &Swath, at: Vec3Fp, short: Fp) -> bool {
        let way = swath.line.normalized();
        let (_, along) = swath.beside(at);
        let back = along - OPENS / 2 - short;
        if back <= 0 {
            return true;
        }
        let at = at - way.scaled(short);
        !matches!(self.first_touch(at - way.scaled(back), way.scaled(back)), Some((_, None)))
    }

    /// A shield that went up just before a beam struck it stops all of that for as long as it is held against it: the moment
    /// lasts until the next bite, and the one after that.
    pub(crate) fn hold_the_moment(&mut self, victim: usize) {
        let Some(mech) = self.mechs.get_mut(victim) else { return };
        let Some(hand) = mech.guarding() else { return };
        let mount = &mut mech.weapons[hand.mount()];
        if mount.windup > 0 {
            mount.windup = mount.windup.max(BITE + 2);
        }
    }
}
