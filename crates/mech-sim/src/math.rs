//! Fixed-point numbers. Adapted from `calculus-belli` (`crates/sim-core/src/math/fp.rs`), with
//! four more fractional bits: a mech arena is far smaller than an RTS map and moves in finer steps.

use crate::TICKS_PER_SECOND;
use fixed::types::{I16F16, I32F32};
use std::ops::{Add, Neg, Sub};

/// Positions in metres, speeds in metres per second, and everything else. Reaches ±32,767.
pub type Fp = I16F16;
/// The exact product of two `Fp`. Squared lengths and dot products use this.
pub type FpWide = I32F32;

const FRAC_BITS: u32 = 16;

pub const fn fp_int(value: i32) -> Fp {
    Fp::from_bits(value << FRAC_BITS)
}

pub fn wide_mul(a: Fp, b: Fp) -> FpWide {
    FpWide::from_bits(i64::from(a.to_bits()) * i64::from(b.to_bits()))
}

/// `a * b` rounded toward zero. `Fp`'s own `*` rounds toward negative infinity, which would make
/// a mech heading one way along an axis a hair faster than one heading the other way.
pub fn mul(a: Fp, b: Fp) -> Fp {
    Fp::from_bits((i64::from(a.to_bits()) * i64::from(b.to_bits()) / (1 << FRAC_BITS)) as i32)
}

/// A rate per second as an amount per tick, rounded toward zero.
pub fn per_tick(rate: Fp) -> Fp {
    Fp::from_bits(rate.to_bits() / TICKS_PER_SECOND)
}

/// A duration in seconds as a whole number of ticks, to the nearest.
pub fn ticks(seconds: Fp) -> u16 {
    let raw = i64::from(seconds.to_bits()) * i64::from(TICKS_PER_SECOND);
    ((raw + (1 << (FRAC_BITS - 1))) >> FRAC_BITS).clamp(0, i64::from(u16::MAX)) as u16
}

/// The raw bits of an `FpWide` have 32 fractional bits, so their integer square root has 16:
/// exactly the raw bits of an `Fp`.
pub fn sqrt_wide(value: FpWide) -> Fp {
    Fp::from_bits((value.to_bits() as u64).isqrt() as i32)
}

/// `value` moved toward `target` by at most `step`.
pub fn approach(value: Fp, target: Fp, step: Fp) -> Fp {
    if value < target { (value + step).min(target) } else { (value - step).max(target) }
}

/// Degrees per second as a binary angle per tick, no more than half a turn.
pub fn turn_per_tick(degrees_per_second: Fp) -> i32 {
    (i64::from(degrees_per_second.to_bits()) / i64::from(360 * TICKS_PER_SECOND)).clamp(0, 0x7FFF) as i32
}

/// `angle` turned toward `target` the short way round, by at most `most`.
pub fn turn_toward(angle: u16, target: u16, most: i32) -> u16 {
    // The difference of two binary angles, read as signed, is the short way.
    let gap = i32::from(target.wrapping_sub(angle) as i16);
    angle.wrapping_add(gap.clamp(-most, most) as u16)
}

/// The cosine and sine of a binary angle, where 65,536 is a full turn.
pub fn cos_sin(angle: u16) -> (Fp, Fp) {
    /// A right angle in radians, with 32 fractional bits.
    const HALF_PI: i64 = 6_746_518_852;
    let within = i64::from(angle & 0x3FFF);
    let x = FpWide::from_bits(HALF_PI * within / 0x4000);
    let x2 = x * x;
    let one = FpWide::ONE;
    // Taylor series, with enough terms for a right angle to stay within a few Fp steps.
    let sin = x * (one - x2 / 6 * (one - x2 / 20 * (one - x2 / 42 * (one - x2 / 72))));
    let cos = one - x2 / 2 * (one - x2 / 12 * (one - x2 / 30 * (one - x2 / 56 * (one - x2 / 90))));
    let narrow = |value: FpWide| Fp::from_bits((value.to_bits() >> (32 - FRAC_BITS)) as i32);
    let (cos, sin) = (narrow(cos), narrow(sin));
    match angle >> 14 {
        0 => (cos, sin),
        1 => (-sin, cos),
        2 => (-cos, -sin),
        _ => (sin, -cos),
    }
}

/// A direction or place on the ground: x to the east, z to the south.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Vec2Fp {
    pub x: Fp,
    pub z: Fp,
}

impl Vec2Fp {
    pub const ZERO: Self = Self { x: Fp::ZERO, z: Fp::ZERO };

    pub const fn new(x: Fp, z: Fp) -> Self {
        Self { x, z }
    }

    pub fn length_squared(self) -> FpWide {
        wide_mul(self.x, self.x) + wide_mul(self.z, self.z)
    }

    pub fn length(self) -> Fp {
        sqrt_wide(self.length_squared())
    }

    pub fn dot(self, other: Self) -> Fp {
        Fp::from_num(wide_mul(self.x, other.x) + wide_mul(self.z, other.z))
    }

    pub fn scaled(self, factor: Fp) -> Self {
        Self::new(mul(self.x, factor), mul(self.z, factor))
    }

    /// `ZERO` for a zero-length vector.
    pub fn normalized(self) -> Self {
        let length = i64::from(self.length().to_bits());
        if length == 0 {
            return Self::ZERO;
        }
        let part = |value: Fp| Fp::from_bits(((i64::from(value.to_bits()) << FRAC_BITS) / length) as i32);
        Self::new(part(self.x), part(self.z))
    }

    /// This vector moved toward `target` by at most `step`, in a straight line.
    pub fn approach(self, target: Self, step: Fp) -> Self {
        let gap = target - self;
        if gap.length_squared() <= wide_mul(step, step) { target } else { self + gap.normalized().scaled(step) }
    }
}

impl Add for Vec2Fp {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.z + rhs.z)
    }
}

impl Sub for Vec2Fp {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.z - rhs.z)
    }
}

impl Neg for Vec2Fp {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.z)
    }
}

/// A place or velocity. y is up.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Vec3Fp {
    pub x: Fp,
    pub y: Fp,
    pub z: Fp,
}

impl Vec3Fp {
    pub const ZERO: Self = Self { x: Fp::ZERO, y: Fp::ZERO, z: Fp::ZERO };

    pub const fn new(x: Fp, y: Fp, z: Fp) -> Self {
        Self { x, y, z }
    }

    pub const fn ints(x: i32, y: i32, z: i32) -> Self {
        Self::new(fp_int(x), fp_int(y), fp_int(z))
    }

    /// The part along the ground.
    pub const fn flat(self) -> Vec2Fp {
        Vec2Fp::new(self.x, self.z)
    }

    pub const fn with_flat(self, flat: Vec2Fp) -> Self {
        Self::new(flat.x, self.y, flat.z)
    }
}

#[cfg(test)]
#[allow(clippy::float_arithmetic)]
mod tests {
    use super::*;

    #[test]
    fn cosine_and_sine_match_the_true_values_all_the_way_round() {
        for angle in (0..=u16::MAX).step_by(37) {
            let (cos, sin) = cos_sin(angle);
            let radians = f64::from(angle) / 65_536.0 * std::f64::consts::TAU;
            assert!((cos.to_num::<f64>() - radians.cos()).abs() < 1e-4, "cos of {angle} was {cos}");
            assert!((sin.to_num::<f64>() - radians.sin()).abs() < 1e-4, "sin of {angle} was {sin}");
        }
    }

    #[test]
    fn scaling_a_mirrored_vector_gives_the_mirrored_result() {
        let v = Vec2Fp::new(Fp::lit("3.1"), Fp::lit("-4.7"));
        let factor = Fp::lit("1.37");
        assert_eq!((-v).scaled(factor), -(v.scaled(factor)));
        assert_eq!((-v).normalized(), -(v.normalized()));
    }

    #[test]
    fn approach_stops_at_the_target() {
        let target = Vec2Fp::new(fp_int(3), fp_int(4));
        assert_eq!(Vec2Fp::ZERO.approach(target, fp_int(5)), target);
        let part = Vec2Fp::ZERO.approach(target, Fp::ONE).length();
        assert!((part - Fp::ONE).abs() < Fp::lit("0.001"), "moved {part}");
        assert_eq!(approach(fp_int(-2), fp_int(5), fp_int(3)), fp_int(1));
        assert_eq!(approach(fp_int(9), fp_int(5), fp_int(30)), fp_int(5));
    }

    #[test]
    fn turning_goes_the_short_way_round() {
        assert_eq!(turn_toward(10, 65_530, 5), 5);
        assert_eq!(turn_toward(65_530, 10, 100), 10);
        assert_eq!(turn_toward(0, 0x4000, 0x100), 0x100);
        // 60 degrees a second is one degree a tick.
        assert_eq!(turn_per_tick(fp_int(60)), 65_536 / 360);
    }

    #[test]
    fn seconds_become_the_nearest_whole_tick() {
        assert_eq!(ticks(Fp::ONE), 60);
        assert_eq!(ticks(Fp::lit("0.2")), 12);
        assert_eq!(ticks(Fp::ZERO), 0);
    }
}
