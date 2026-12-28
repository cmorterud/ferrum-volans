//! Steam vents: cracks in the ground that go off on a beat, throw up a column of steam, lift any
//! mech that stands in it, and hide what is behind it.

use crate::math::{Fp, Vec2Fp, Vec3Fp, approach, fp_int, mul, per_tick, wide_mul};
use crate::world::World;

const BEAT: Beat = Beat { every: 780, warning: 100, lasts: 270 };
/// How fast the steam carries a mech up at the ground. It gets weaker with height.
const LIFT: Fp = fp_int(120);
/// How hard it pushes: enough to win against gravity and a landing mech's fall.
const PUSH: Fp = fp_int(330);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Vent {
    pub at: Vec2Fp,
    pub radius: Fp,
    /// How high the column reaches.
    pub height: Fp,
    /// The tick of its first eruption.
    pub first: u32,
}

/// The beat that something keeps going off on, in ticks.
pub(crate) struct Beat {
    /// From one eruption to the next.
    pub every: u32,
    /// How long it rumbles and leaks before: enough to get onto it or off it.
    pub warning: u32,
    /// How long it blows.
    pub lasts: u32,
}

impl Beat {
    /// What something is doing whose first eruption is at `first`.
    pub fn at(&self, tick: u32, first: u32) -> Blow {
        // Counted from the start of the rumbling, which is never before the game starts.
        let Some(since) = (tick + self.warning).checked_sub(first) else { return Blow::Quiet };
        let part = |now: u32, all: u32| Fp::from_num(now) / all as i32;
        match since % self.every {
            now if now < self.warning => Blow::Rumbles(part(now, self.warning)),
            now if now < self.warning + self.lasts => Blow::Erupts(part(now - self.warning, self.lasts)),
            _ => Blow::Quiet,
        }
    }
}

/// What a vent or a breach is doing, and how far through that it is, from 0 to 1.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Blow {
    Quiet,
    Rumbles(Fp),
    Erupts(Fp),
}

impl Vent {
    pub fn blow(&self, tick: u32) -> Blow {
        BEAT.at(tick, self.first)
    }

    fn erupts(&self, tick: u32) -> bool {
        matches!(self.blow(tick), Blow::Erupts(_))
    }

    /// Pushes a mech up if it is in the steam.
    pub(crate) fn lift(&self, tick: u32, position: Vec3Fp, velocity: &mut Vec3Fp, grounded: &mut bool) {
        if !self.erupts(tick) || position.y >= self.height || !self.reaches(position.flat()) {
            return;
        }
        let speed = mul(LIFT, Fp::ONE - position.y / self.height * 3 / 4);
        if velocity.y < speed {
            velocity.y = approach(velocity.y, speed, per_tick(PUSH));
            *grounded &= velocity.y <= 0;
        }
    }

    /// Whether a mech is in the column when it blows.
    pub(crate) fn holds(&self, at: Vec3Fp) -> bool {
        at.y < self.height && self.reaches(at.flat())
    }

    fn reaches(&self, at: Vec2Fp) -> bool {
        let away = at - self.at;
        away.x.abs() < self.radius && away.z.abs() < self.radius && away.length_squared() < wide_mul(self.radius, self.radius)
    }

    /// Whether the column stands between two places.
    fn hides(&self, from: Vec3Fp, to: Vec3Fp) -> bool {
        // The nearest the line comes to the column's middle, as a share of the line.
        let (way, off) = ((to - from).flat(), self.at - from.flat());
        let long = way.length();
        if long < 1 {
            return false;
        }
        let ahead = way.normalized();
        let along = off.dot(ahead).clamp(Fp::ZERO, long);
        let nearest = from.flat() + ahead.scaled(along);
        let height = from.y + mul(to.y - from.y, along / long);
        // The edge is too thin to hide anything.
        let thick = self.radius * 3 / 4;
        height < self.height && (nearest - self.at).length_squared() < wide_mul(thick, thick)
    }
}

impl World {
    /// Whether nothing solid and no steam or cloud stands between two places.
    pub(crate) fn in_sight(&self, from: Vec3Fp, to: Vec3Fp) -> bool {
        self.arena.in_sight(&self.props, from, to)
            && self.giant.as_ref().is_none_or(|giant| giant.first_touch(from, to - from).is_none())
            && self.tower().is_none_or(|tower| tower.first_touch(from, to - from).is_none())
            && self.stand.as_ref().is_none_or(|stand| stand.first_touch(from, to - from).is_none())
            && !self.arena.storm.is_some_and(|storm| storm.hides(from, to))
            && !self.arena.vents.iter().any(|vent| vent.erupts(self.tick) && vent.hides(from, to))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VENT: Vent = Vent { at: Vec2Fp::new(fp_int(100), fp_int(0)), radius: fp_int(20), height: fp_int(200), first: 300 };

    #[test]
    fn it_warns_before_it_blows_and_then_rests() {
        assert_eq!(VENT.blow(0), Blow::Quiet);
        assert_eq!(VENT.blow(300 - BEAT.warning), Blow::Rumbles(Fp::ZERO));
        assert_eq!(VENT.blow(300), Blow::Erupts(Fp::ZERO));
        assert_eq!(VENT.blow(300 + BEAT.lasts), Blow::Quiet);
        assert_eq!(VENT.blow(300 + BEAT.every), Blow::Erupts(Fp::ZERO));
    }

    #[test]
    fn it_hides_what_is_behind_it_and_nothing_else() {
        let hides = |from: [i32; 3], to: [i32; 3]| {
            let place = |[x, y, z]: [i32; 3]| Vec3Fp::ints(x, y, z);
            VENT.hides(place(from), place(to))
        };
        assert!(hides([0, 10, 0], [200, 10, 0]));
        assert!(!hides([0, 10, 0], [60, 10, 0]), "short of it");
        assert!(!hides([0, 10, 30], [200, 10, 30]), "past its side");
        assert!(!hides([0, 260, 0], [200, 260, 0]), "over it");
        assert!(hides([0, 260, 0], [200, 10, 0]), "down through it");
        assert!(!hides([100, 10, 0], [100, 10, 0]));
    }
}
