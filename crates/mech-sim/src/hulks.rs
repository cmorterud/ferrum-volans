//! Wrecks that float at any angle. Each is a few blocks that are fixed to each other, in a frame of its
//! own that is turned as a whole. Shots, eyes and bodies meet them as they meet any other block.
//!
//! One that floats level has its blocks among the arena's own as well, and there a mech can stand on it.

use crate::arena::Solid;
use crate::holes::{around, meet};
use crate::math::{Fp, FpWide, Vec3Fp, cos_sin, wide_mul};
use crate::units::Size;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hulk {
    /// Which wreck it is, for its look.
    pub name: &'static str,
    /// Where its own middle is.
    pub middle: Vec3Fp,
    /// The way its own x, y and z go in the world.
    pub axes: [Vec3Fp; 3],
    /// Its blocks are among [`Arena::solids`](crate::Arena::solids), and nothing here has to look at them again.
    pub level: bool,
    /// What it is made of, seen from its middle and along its axes.
    pub blocks: Vec<Solid>,
    /// Nothing of it is further from its middle than this.
    pub reach: Fp,
}

impl Hulk {
    /// `turn` is its yaw, pitch and roll in degrees, applied from the last to the first.
    pub(crate) fn new(name: &'static str, blocks: &[Solid], middle: Vec3Fp, turn: [i32; 3]) -> Self {
        let part = |degrees: i32| cos_sin((i64::from(degrees) * 65_536 / 360) as u16);
        let [(cy, sy), (cx, sx), (cz, sz)] = turn.map(part);
        let mul = crate::math::mul;
        let axes = [
            Vec3Fp::new(mul(cy, cz) + mul(mul(sy, sx), sz), mul(cx, sz), mul(mul(cy, sx), sz) - mul(sy, cz)),
            Vec3Fp::new(mul(mul(sy, sx), cz) - mul(cy, sz), mul(cx, cz), mul(sy, sz) + mul(mul(cy, sx), cz)),
            Vec3Fp::new(mul(sy, cx), -sx, mul(cy, cx)),
        ];
        let far = |block: &Solid| {
            let most = |a: Fp, b: Fp| a.abs().max(b.abs());
            let (a, b) = (block.min, block.max);
            Vec3Fp::new(most(a.x, b.x), most(a.y, b.y), most(a.z, b.z)).length()
        };
        let reach = blocks.iter().map(far).max().unwrap_or_default() + Fp::ONE;
        let level = turn[1] == 0 && turn[2] == 0 && turn[0] % 90 == 0;
        Self { name, middle, axes, level, blocks: blocks.to_vec(), reach }
    }

    /// Its twin on the other side, half way round the middle.
    pub(crate) fn across_the_middle(&self) -> Self {
        let turned = |way: Vec3Fp| way.with_flat(-way.flat());
        Self { middle: turned(self.middle), axes: self.axes.map(turned), ..self.clone() }
    }

    /// Its blocks where they are in the world. Only right for one that is level.
    pub(crate) fn solids(&self) -> impl Iterator<Item = Solid> {
        self.blocks.iter().map(|block| {
            // The axes of one that is level are exact but for the last bit or two.
            let whole = |at: Vec3Fp| {
                let at = self.world(at) + self.middle;
                Vec3Fp::new(at.x.round(), at.y.round(), at.z.round())
            };
            let (a, b) = (whole(block.min), whole(block.max));
            Solid {
                min: Vec3Fp::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)),
                max: Vec3Fp::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)),
            }
        })
    }

    /// A block round all of it, square to the world.
    pub(crate) fn bounds(&self) -> Solid {
        let room = Vec3Fp::new(self.reach, self.reach, self.reach);
        Solid { min: self.middle - room, max: self.middle + room }
    }

    /// A way in the world, along its own axes.
    pub fn own(&self, way: Vec3Fp) -> Vec3Fp {
        let [x, y, z] = self.axes.map(|axis| axis.dot(way));
        Vec3Fp::new(x, y, z)
    }

    /// A way along its own axes, in the world.
    pub fn world(&self, way: Vec3Fp) -> Vec3Fp {
        let [x, y, z] = self.axes;
        x.scaled(way.x) + y.scaled(way.y) + z.scaled(way.z)
    }

    /// Takes out all that a mech needs to get through on its way from one place to another.
    pub(crate) fn bore(&mut self, from: Vec3Fp, to: Vec3Fp) {
        /// Half of what is taken out at each step, and how far those are apart. A mech is upright, and this may lie any way.
        const HALF: Fp = crate::math::fp_int(15);
        const STEP: i32 = 9;
        let gap = to - from;
        let steps = (gap.length() / STEP).to_num::<i32>() + 1;
        for step in 0..=steps {
            let at = from + gap.scaled(Fp::ONE * step / steps) + Vec3Fp::up(Size::MECH.height / 2);
            let at = self.own(at - self.middle);
            let whole = |at: Vec3Fp| Vec3Fp::new(at.x.round(), at.y.round(), at.z.round());
            let half = Vec3Fp::new(HALF, HALF, HALF);
            let hole = Solid { min: whole(at - half), max: whole(at + half) };
            let left = |block: Solid| if meet(&block, &hole) { around(block, &hole) } else { vec![block] };
            self.blocks = std::mem::take(&mut self.blocks).into_iter().flat_map(left).collect();
        }
    }

    /// How far along `way` a line from `from` first touches it, as a share of `way`.
    pub fn first_touch(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
        let from = from - self.middle;
        // Most lines go nowhere near it. Where is this one nearest?
        let length = way.length_squared();
        if length > FpWide::ZERO {
            let share = Fp::from_num((-from.wide_dot(way) / length).clamp(FpWide::ZERO, FpWide::ONE));
            if (from + way.scaled(share)).length_squared() > wide_mul(self.reach, self.reach) {
                return None;
            }
        }
        let (from, way) = (self.own(from), self.own(way));
        self.blocks.iter().filter_map(|block| block.first_touch(from, way)).min()
    }

    /// Whether any of it is within `room` of a place.
    pub(crate) fn is_near(&self, at: Vec3Fp, room: Fp) -> bool {
        let at = at - self.middle;
        let far = self.reach + room;
        if at.length_squared() > wide_mul(far, far) {
            return false;
        }
        let at = self.own(at);
        self.blocks.iter().any(|block| (block.closest(at) - at).length_squared() < wide_mul(room, room))
    }

    /// Pushes a body out of it and takes out its speed into it. The body counts as three balls, one over
    /// the other, because it stands upright and this may not.
    pub(crate) fn push_out(&self, size: Size, position: &mut Vec3Fp, velocity: &mut Vec3Fp) {
        let far = self.reach + size.height;
        if (*position - self.middle).length_squared() > wide_mul(far, far) {
            return;
        }
        for block in &self.blocks {
            for height in [size.radius, size.height / 2, size.height - size.radius] {
                let at = self.own(*position + Vec3Fp::up(height) - self.middle);
                let Some((normal, deep)) = out_of(block, at, size.radius) else { continue };
                let normal = self.world(normal);
                *position = *position + normal.scaled(deep);
                let into = velocity.dot(normal);
                if into < 0 {
                    *velocity = *velocity - normal.scaled(into);
                }
            }
        }
    }
}

/// The shortest way out of a block for a ball that touches it, and how far that is.
fn out_of(block: &Solid, at: Vec3Fp, radius: Fp) -> Option<(Vec3Fp, Fp)> {
    let gap = at - block.closest(at);
    if gap != Vec3Fp::ZERO {
        if gap.x.abs().max(gap.y.abs()).max(gap.z.abs()) >= radius || gap.length_squared() >= wide_mul(radius, radius) {
            return None;
        }
        return Some((gap.normalized(), radius - gap.length()));
    }
    // Its middle is inside: leave by the nearest face.
    let faces = [
        (at.x - block.min.x, Vec3Fp::ints(-1, 0, 0)),
        (block.max.x - at.x, Vec3Fp::ints(1, 0, 0)),
        (at.y - block.min.y, Vec3Fp::ints(0, -1, 0)),
        (block.max.y - at.y, Vec3Fp::ints(0, 1, 0)),
        (at.z - block.min.z, Vec3Fp::ints(0, 0, -1)),
        (block.max.z - at.z, Vec3Fp::ints(0, 0, 1)),
    ];
    let (deep, normal) = faces.into_iter().min_by_key(|(deep, _)| *deep)?;
    Some((normal, deep + radius))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::block;
    use crate::math::fp_int;

    const LONG: &[Solid] = &[block(0, 0, 200, 20, -10, 10), block(80, 0, 20, 20, 10, 60)];

    #[test]
    fn it_turns_the_way_the_art_turns_it() {
        // As bevy's Quat::from_euler(YXZ) turns these: worked out with it for 30, 20 and 50 degrees.
        let hulk = Hulk::new("", LONG, Vec3Fp::ZERO, [30, 20, 50]);
        let near = |a: Vec3Fp, b: [&str; 3]| {
            let b = b.map(|part| part.parse::<Fp>().unwrap());
            (a - Vec3Fp::new(b[0], b[1], b[2])).length() < Fp::lit("0.002")
        };
        assert!(near(hulk.axes[0], ["0.6877", "0.7198", "-0.0945"]), "{:?}", hulk.axes);
        assert!(near(hulk.axes[1], ["-0.5535", "0.6040", "0.5734"]), "{:?}", hulk.axes);
        assert!(near(hulk.axes[2], ["0.4698", "-0.3420", "0.8138"]), "{:?}", hulk.axes);
    }

    #[test]
    fn a_line_meets_it_where_it_is_turned_to() {
        // Its long side upright, so its mast points to -x.
        let hulk = Hulk::new("", LONG, Vec3Fp::ints(100, 200, 0), [0, 0, 90]);
        let touch = |x: i32, y: i32| hulk.first_touch(Vec3Fp::ints(x, y, 0), Vec3Fp::ints(200, 0, 0));
        assert!((touch(0, 200).unwrap() - Fp::lit("0.45")).abs() < Fp::lit("0.002"));
        assert!((touch(0, 280).unwrap() - Fp::lit("0.2")).abs() < Fp::lit("0.002"));
        assert_eq!(touch(0, 320), None, "over it");
        assert_eq!(touch(-300, 200), None, "too short");
    }

    #[test]
    fn it_pushes_a_body_out_and_stops_it() {
        let hulk = Hulk::new("", LONG, Vec3Fp::ZERO, [25, 40, 10]);
        for start in [Vec3Fp::ints(3, 2, 5), Vec3Fp::ints(-40, 8, 12), Vec3Fp::ints(0, -14, 0)] {
            let (mut at, mut going) = (start, -start.scaled(fp_int(3)));
            (0..12).for_each(|_| hulk.push_out(Size::MECH, &mut at, &mut going));
            for height in [4, 13] {
                assert!(!hulk.is_near(at + Vec3Fp::up(fp_int(height)), Fp::lit("3.9")), "from {start:?} to {at:?}");
            }
        }
    }
}
