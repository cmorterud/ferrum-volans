//! Molten metal: channels in the ground that burn whoever lands in them, and the pour. Every so
//! often the great ladle opens over the middle, and a wave of fire runs down the channels from there.

use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, wide_mul};
use crate::world::{EventKind, World};

/// Ticks from one pour to the next, and to the first.
const EVERY: u32 = 1_560;
const FIRST: u32 = 900;
/// For this many ticks before, the ladle glows and its bells ring. Long enough to get clear.
const WARNING: u32 = 180;
/// And for this many the metal falls.
const LASTS: u32 = 300;
/// Half the width of what falls. It reaches from the ground to the ladle.
const STREAM: Fp = fp_int(13);
const UNDER_THE_LADLE: Fp = fp_int(110);
/// How fast the wave runs, in metres a second, and how long it is from front to back.
const WAVE_SPEED: i32 = 150;
const WAVE_LENGTH: Fp = fp_int(120);
/// Over the channel, the wave burns up to here.
const WAVE_HEIGHT: Fp = fp_int(26);
/// Feet this little over the metal are in it.
const DEEP: Fp = Fp::lit("1.5");
/// A mech in it burns once in so many ticks.
const BEAT: u32 = 6;
/// What each of those costs in armor: 260 a second for standing in it, more in the wave, and much
/// more under the stream.
const IN_THE_METAL: Fp = fp_int(26);
const IN_THE_WAVE: Fp = fp_int(44);
const IN_THE_STREAM: Fp = fp_int(110);

/// A stretch of a channel or a pool, seen from above.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Melt {
    pub min: Vec2Fp,
    pub max: Vec2Fp,
    /// The height of its surface. Only what lies on the ground carries the wave.
    pub level: Fp,
    /// Where the metal comes in, and how far that is from the ladle along the channels.
    pub source: Vec2Fp,
    pub begins: Fp,
}

/// What the ladle over the middle is doing, and how far through that it is, from 0 to 1.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Pour {
    Quiet,
    Glows(Fp),
    Falls(Fp),
}

impl Pour {
    pub fn at(tick: u32) -> Self {
        let Some(since) = (tick + WARNING).checked_sub(FIRST) else { return Self::Quiet };
        let part = |now: u32, all: u32| Fp::from_num(now) / all as i32;
        match since % EVERY {
            now if now < WARNING => Self::Glows(part(now, WARNING)),
            now if now < WARNING + LASTS => Self::Falls(part(now - WARNING, LASTS)),
            _ => Self::Quiet,
        }
    }

    /// How far down the channels the wave's front has come, if one is on its way.
    pub fn wave(tick: u32) -> Option<Fp> {
        let since = tick.checked_sub(FIRST)? % EVERY;
        Some(fp_int(since as i32 * WAVE_SPEED / 60))
    }
}

impl Melt {
    pub fn holds(&self, at: Vec2Fp) -> bool {
        at.x > self.min.x && at.x < self.max.x && at.z > self.min.z && at.z < self.max.z
    }

    /// Toward the nearest side of it, from a place in it.
    pub(crate) fn way_out(&self, at: Vec2Fp) -> Option<Vec2Fp> {
        let (one, none) = (Fp::ONE, Fp::ZERO);
        let sides = [
            (at.x - self.min.x, Vec2Fp::new(-one, none)),
            (self.max.x - at.x, Vec2Fp::new(one, none)),
            (at.z - self.min.z, Vec2Fp::new(none, -one)),
            (self.max.z - at.z, Vec2Fp::new(none, one)),
        ];
        sides.into_iter().filter(|_| self.holds(at)).min_by_key(|(far, _)| *far).map(|(_, out)| out)
    }

    /// How far a place in it is from the ladle, along the channels.
    pub fn along(&self, at: Vec2Fp) -> Fp {
        let size = self.max - self.min;
        self.begins + if size.x > size.z { (at.x - self.source.x).abs() } else { (at.z - self.source.z).abs() }
    }

    /// The box in which the wave burns at this tick, if it is over this stretch.
    pub fn fire(&self, tick: u32) -> Option<(Vec3Fp, Vec3Fp)> {
        let front = Pour::wave(tick).filter(|_| self.level == 0)? - self.begins;
        let size = self.max - self.min;
        let long = if size.x > size.z { size.x } else { size.z };
        // The pool has its source in its middle.
        let (from, to) = ((front - WAVE_LENGTH).max(Fp::ZERO), front.min(long));
        if from >= to {
            return None;
        }
        let mut min = Vec3Fp { x: self.min.x, y: self.level, z: self.min.z };
        let mut max = Vec3Fp { x: self.max.x, y: WAVE_HEIGHT, z: self.max.z };
        let reach = |least: &mut Fp, most: &mut Fp, source: Fp| {
            (*least, *most) = if source <= *least {
                (source + from, source + to)
            } else if source >= *most {
                (source - to, source - from)
            } else {
                ((source - to).max(*least), (source + to).min(*most))
            };
        };
        if size.x > size.z {
            reach(&mut min.x, &mut max.x, self.source.x);
        } else {
            reach(&mut min.z, &mut max.z, self.source.z);
        }
        Some((min, max))
    }

    /// Its twin on the other side, half way round the middle.
    pub(crate) fn across_the_middle(&self) -> Self {
        Self { min: -self.max, max: -self.min, source: -self.source, ..*self }
    }

    /// Whether feet at this height over a place in it would be in fire at this tick.
    fn is_afire(&self, tick: u32, at: Vec3Fp) -> bool {
        self.level == 0
            && at.y < WAVE_HEIGHT
            && Pour::wave(tick).is_some_and(|front| {
                let along = self.along(at.flat());
                along < front && along > front - WAVE_LENGTH
            })
    }
}

impl World {
    /// Burns every full mech that stands in the metal, and everybody in the wave or under the ladle.
    pub(crate) fn burn(&mut self) {
        if self.arena.melts.is_empty() || !self.tick.is_multiple_of(BEAT) {
            return;
        }
        for index in 0..self.mechs.len() {
            let mech = &self.mechs[index];
            if !mech.alive() {
                continue;
            }
            let damage = self.arena.heat(self.tick, mech.position);
            if damage > 0 {
                self.tell(index, EventKind::Burned { damage });
                self.scorch(index, damage);
            }
        }
        // Light mechs are built to wade through it, and only fire that comes from above gets at them.
        for index in self.mechs.len()..self.crowd() {
            let unit = self.unit(index);
            let damage = self.arena.heat(self.tick, unit.position);
            if unit.alive && damage > IN_THE_METAL {
                self.hurt(index, index, damage, Fp::ZERO, Vec2Fp::ZERO);
            }
        }
    }

    /// Whether the wave will be here in the next two seconds: time for a light mech to walk out of its way.
    pub(crate) fn wave_comes(&self, at: Vec3Fp) -> bool {
        let here = |melt: &&Melt| melt.holds(at.flat());
        self.arena.melts.iter().filter(here).any(|melt| (0..=4).any(|part| melt.is_afire(self.tick + part * 30, at)))
    }

    /// Whether a mech at `at` would burn within the next half second if it stayed that low.
    pub(crate) fn is_hot(&self, at: Vec3Fp) -> bool {
        [0, 30].into_iter().any(|soon| self.arena.heat(self.tick + soon, at) > 0)
    }
}

impl crate::arena::Arena {
    /// The box that the metal falls through at this tick, if it does.
    pub fn stream(&self, tick: u32) -> Option<(Vec3Fp, Vec3Fp)> {
        let falls = !self.melts.is_empty() && matches!(Pour::at(tick), Pour::Falls(_));
        let corner = |side: Fp, y| Vec3Fp { x: side, y, z: side };
        falls.then(|| (corner(-STREAM, Fp::ZERO), corner(STREAM, UNDER_THE_LADLE)))
    }

    /// What one beat of the heat costs a mech whose feet are here.
    fn heat(&self, tick: u32, at: Vec3Fp) -> Fp {
        let flat = at.flat();
        let under = matches!(Pour::at(tick), Pour::Falls(_))
            && at.y < UNDER_THE_LADLE
            && flat.x.abs().max(flat.z.abs()) < STREAM
            && flat.length_squared() < wide_mul(STREAM, STREAM);
        if under && !self.melts.is_empty() {
            return IN_THE_STREAM;
        }
        let here = self.melts.iter().filter(|melt| melt.holds(flat));
        let costs = here.map(|melt| {
            if melt.is_afire(tick, at) {
                IN_THE_WAVE
            } else if at.y >= melt.level - DEEP && at.y < melt.level + DEEP {
                IN_THE_METAL
            } else {
                Fp::ZERO
            }
        });
        costs.max().unwrap_or(Fp::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wave_is_drawn_where_it_burns() {
        let arena = crate::arena::Place::Forge.arena();
        let mut seen = 0;
        for tick in (FIRST..FIRST + 800).step_by(7) {
            for melt in arena.melts.iter().filter(|melt| melt.begins > 0) {
                let Some((min, max)) = melt.fire(tick) else { continue };
                seen += 1;
                let half = Fp::lit("0.5");
                let middle = Vec3Fp { x: (min.x + max.x) * half, y: fp_int(5), z: (min.z + max.z) * half };
                assert!(melt.is_afire(tick, middle), "{melt:?} at {tick}");
            }
        }
        assert!(seen > 100);
    }

    #[test]
    fn it_glows_before_it_falls_and_then_rests() {
        assert_eq!(Pour::at(0), Pour::Quiet);
        assert_eq!(Pour::at(FIRST - WARNING), Pour::Glows(Fp::ZERO));
        assert_eq!(Pour::at(FIRST), Pour::Falls(Fp::ZERO));
        assert_eq!(Pour::at(FIRST + LASTS), Pour::Quiet);
        assert_eq!(Pour::at(FIRST + EVERY), Pour::Falls(Fp::ZERO));
        assert_eq!(Pour::wave(FIRST - 1), None);
        assert_eq!(Pour::wave(FIRST + 60), Some(fp_int(WAVE_SPEED)));
    }

    #[test]
    fn the_wave_passes_a_place_and_is_gone() {
        let at = |x, z| Vec2Fp::new(fp_int(x), fp_int(z));
        // It flows away from the middle along z, and begins 100 m from the ladle.
        let melt = Melt { min: at(-30, 100), max: at(30, 900), level: Fp::ZERO, source: at(0, 100), begins: fp_int(100) };
        let place = |y| Vec3Fp::ints(10, y, 500);
        assert_eq!(melt.along(place(0).flat()), 500);
        let front = |metres: u32| FIRST + metres * 60 / WAVE_SPEED as u32;
        assert!(!melt.is_afire(front(490), place(5)));
        assert!(melt.is_afire(front(530), place(5)));
        assert!(!melt.is_afire(front(530), place(30)), "over the flames");
        assert!(!melt.is_afire(front(640), place(5)), "after they have passed");
    }
}
