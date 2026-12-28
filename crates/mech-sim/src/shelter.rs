//! What a shield that is up stops, it stops where it stands, and not only at the body behind it. A shot ends there, and so does a
//! beam, whoever else is behind that. Only a beam that is far wider than any shield goes on to both sides of it, and whatever is
//! right behind the shield is in its lee and gets nothing.

use crate::combat::{Weapon, touch};
use crate::math::{Fp, Vec3Fp, fp_int, wide_mul};
use crate::mech::forward;
use crate::units::Size;
use crate::world::{EventKind, World};

/// A beam that is more than twice as wide as this goes on round a shield.
const PARTS: Fp = fp_int(8);
/// How high one reaches.
const TALL: Fp = fp_int(20);
/// Where a [`Weapon::Ward`] stands, and half as wide as what it covers.
const WARD: (Fp, Fp) = (Fp::lit("12.5"), fp_int(12));
/// The cosine of how far to the side something may come from. A little less than what a shield takes for its mech.
const REACHES: Fp = Fp::lit("0.15");
/// Half as wide as what is safe behind one that is no wider than its mech.
const LEAST: Fp = Fp::lit("4.5");

/// A shield in the way of a beam that burns.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Met {
    /// Whose it is, by place in [`World::mechs`].
    pub whose: u8,
    /// Where on the middle of the beam it stands.
    pub at: Vec3Fp,
    /// Half as wide as what it covers.
    pub half: Fp,
    /// Whether the beam ends there. If not, it goes on round it.
    pub ends: bool,
}

/// What is behind a shield while a beam goes on round it.
pub(crate) struct Lee {
    pub whose: usize,
    /// How far along the beam it begins.
    pub along: Fp,
    /// How far beside the middle of the beam its own middle is.
    pub beside: Fp,
    pub half: Fp,
    middle: Vec3Fp,
    way: Vec3Fp,
}

impl Lee {
    /// Whether this place is in it.
    pub fn covers(&self, at: Vec3Fp) -> bool {
        let gap = at - self.middle;
        let along = gap.dot(self.way);
        along > 0 && (gap - self.way.scaled(along)).length_squared() < wide_mul(self.half, self.half)
    }
}

impl World {
    /// How far before this mech its shield stands, if one is up, and half as wide as the wall that it is. That is 0 for one that
    /// only stops what would strike its mech.
    fn wall_of(&self, index: usize) -> Option<(Fp, Fp)> {
        let mech = self.mechs.get(index).filter(|mech| mech.alive())?;
        if mech.ward().is_some() {
            return Some(WARD);
        }
        let own = &self.rigs[index].weapons[mech.guarding()?.mount()];
        Some((own.guard_stands, own.guard_wide))
    }

    /// Half as wide as what is safe behind the shield of this mech.
    pub(crate) fn covers(&self, index: usize) -> Fp {
        self.wall_of(index).map_or(LEAST, |(_, wide)| wide.max(LEAST))
    }

    /// Whether something that moves by `way` runs into the shield of this mech, and how far along that is. `from` is seen from its
    /// feet. Nothing for what is behind the shield already.
    pub(crate) fn meets_a_shield(&self, index: usize, from: Vec3Fp, way: Vec3Fp, radius: Fp) -> Option<Fp> {
        let (stands, wide) = self.wall_of(index)?;
        let share = touch(from, way, Size { radius: stands, height: TALL, ..Size::MECH }, radius).filter(|share| *share > 0)?;
        let at = from + way.scaled(share);
        let (out, ahead) = (at.flat(), forward(self.mechs[index].aim_yaw));
        let far = out.length();
        // What comes from above gets in over its edge.
        if far < stands + radius - Fp::ONE || out.dot(ahead) <= far * REACHES {
            return None;
        }
        let beside = (out.x * ahead.z - out.z * ahead.x).abs();
        let strikes = || touch(at, way.normalized().scaled(stands * 2), Size::MECH, radius).is_some();
        (beside < wide || strikes()).then_some(share)
    }

    /// The first shield of another side that a line runs into, and how far along it is.
    pub fn shield_on(&self, side: u8, from: Vec3Fp, line: Vec3Fp) -> Option<(Fp, usize)> {
        let others = (0..self.mechs.len()).filter(|index| self.side(*index) != side);
        others
            .filter_map(|index| Some((self.meets_a_shield(index, from - self.mechs[index].position, line, Fp::ZERO)?, index)))
            .min()
    }

    /// Whether a beam `half` so wide each way goes on round a shield.
    pub(crate) fn goes_round(half: Fp) -> bool {
        half > PARTS
    }

    /// All shields that such a beam goes round, the nearest first.
    pub(crate) fn lees(&self, side: u8, from: Vec3Fp, line: Vec3Fp, half: Fp) -> Vec<Lee> {
        let (way, long) = (line.normalized(), line.length());
        let others = (0..self.mechs.len()).filter(|index| self.side(*index) != side);
        let lee = |index: usize| {
            let ((stands, _), covers) = (self.wall_of(index)?, self.covers(index));
            let middle = self.mechs[index].middle();
            let gap = middle - from;
            let along = gap.dot(way);
            let beside = (gap - way.scaled(along)).length();
            let faces = -way.flat().normalized().dot(forward(self.mechs[index].aim_yaw)) > REACHES;
            let along = along - stands;
            (faces && along > 0 && along < long && beside < half + covers).then_some(Lee {
                whose: index,
                along,
                beside,
                half: covers,
                middle,
                way,
            })
        };
        let mut lees: Vec<_> = others.filter_map(lee).collect();
        lees.sort_by_key(|lee| lee.along);
        lees
    }

    /// Tells that a shield has stopped this, on its way there.
    pub(crate) fn fended(&mut self, victim: usize, id: u32, weapon: Weapon, by: usize, at: Vec3Fp, way: Vec3Fp) {
        self.tell(victim, EventKind::Fended { id, weapon, by, at, way: way.normalized() });
    }
}
