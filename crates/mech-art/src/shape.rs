//! The mech's real surface, so that a hit lands on the plate that is there and not on the simple
//! cylinder that the simulation checks.

use bevy::{
    math::Affine3A,
    mesh::{Indices, VertexAttributeValues},
    prelude::*,
};

/// Triangles in one bundle. A line that misses the bundle's box skips them all.
const BUNDLE: usize = 24;

#[derive(Clone, Copy)]
struct Triangle {
    corners: [Vec3; 3],
    /// The damage at which the plate it belongs to breaks off. 2 for never.
    breaks: f32,
}

#[derive(Clone, Copy)]
struct Bounds {
    min: Vec3,
    max: Vec3,
}

impl Bounds {
    const NONE: Self = Self { min: Vec3::MAX, max: Vec3::MIN };

    fn around(points: impl Iterator<Item = Vec3>) -> Self {
        points.fold(Self::NONE, |b, p| Self { min: b.min.min(p), max: b.max.max(p) })
    }

    fn has(&self, at: Vec3) -> bool {
        at.cmpge(self.min).all() && at.cmple(self.max).all()
    }

    fn touches(&self, other: &Self) -> bool {
        self.min.cmple(other.max).all() && self.max.cmpge(other.min).all()
    }

    /// The box around this one after it has gone `there`.
    fn carried(&self, there: Affine3A) -> Self {
        let (middle, half) = (there.transform_point3((self.min + self.max) / 2.0), (self.max - self.min) / 2.0);
        let half = Vec3::from(there.matrix3.abs() * bevy::math::Vec3A::from(half));
        Self { min: middle - half, max: middle + half }
    }

    /// Whether a line from `from` along `way`, no longer than `far`, comes through.
    fn meets(&self, from: Vec3, per_way: Vec3, far: f32) -> bool {
        let (a, b) = ((self.min - from) * per_way, (self.max - from) * per_way);
        a.min(b).max_element().max(0.0) <= a.max(b).min_element().min(far)
    }
}

/// One part of the mech, in its own space.
#[derive(Default)]
pub struct Shape {
    triangles: Vec<Triangle>,
    bundles: Vec<Bounds>,
    whole: Option<Bounds>,
    /// The middle of its foremost end.
    front: Option<Vec3>,
}

/// Where a line met a part.
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    /// Along the line.
    pub far: f32,
    pub at: Vec3,
    /// Out of the surface, toward where the line came from.
    pub out: Vec3,
}

impl Shape {
    /// Takes the triangles of a part's meshes. Ones the main world no longer holds are left out.
    pub fn new<'a>(meshes: impl Iterator<Item = &'a Mesh>) -> Self {
        let mut triangles = Vec::new();
        for mesh in meshes {
            let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { continue };
            let alpha = |i: usize| match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
                Some(VertexAttributeValues::Float32x4(colors)) => colors[i][3],
                Some(VertexAttributeValues::Unorm8x4(colors)) => f32::from(colors[i][3]) / 255.0,
                Some(VertexAttributeValues::Unorm16x4(colors)) => f32::from(colors[i][3]) / 65_535.0,
                _ => 1.0,
            };
            let mut add = |a: usize, b: usize, c: usize| {
                triangles.push(Triangle { corners: [a, b, c].map(|i| Vec3::from(points[i])), breaks: alpha(a) * 2.0 });
            };
            match mesh.indices() {
                Some(Indices::U16(all)) => all.chunks_exact(3).for_each(|t| add(t[0].into(), t[1].into(), t[2].into())),
                Some(Indices::U32(all)) => all.chunks_exact(3).for_each(|t| add(t[0] as usize, t[1] as usize, t[2] as usize)),
                None => {}
            }
        }
        sort(&mut triangles);
        let around = |all: &[Triangle]| Bounds::around(all.iter().flat_map(|t| t.corners));
        let bundles = triangles.chunks(BUNDLE).map(around).collect();
        let whole = (!triangles.is_empty()).then(|| around(&triangles));
        // Asked for in every frame, of parts with thousands of triangles.
        let front = whole.as_ref().map(|whole: &Bounds| {
            let end = whole.min.z + 0.2;
            let ahead = Bounds::around(triangles.iter().flat_map(|t| t.corners).filter(|p| p.z <= end));
            (ahead.min + ahead.max) / 2.0
        });
        Self { triangles, bundles, whole, front }
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    /// The lowest and the highest corner of the box it is in.
    pub(crate) fn bounds(&self) -> Option<(Vec3, Vec3)> {
        self.whole.map(|whole| (whole.min, whole.max))
    }

    /// How far it goes along `way`, from the least to the most.
    pub(crate) fn along(&self, way: Vec3) -> (f32, f32) {
        let far = self.triangles.iter().flat_map(|triangle| triangle.corners).map(|corner| corner.dot(way));
        far.fold((f32::MAX, f32::MIN), |(least, most), far| (least.min(far), most.max(far)))
    }

    pub fn middle(&self) -> Vec3 {
        self.whole.map_or(Vec3::ZERO, |whole| (whole.min + whole.max) / 2.0)
    }

    /// The middle of its foremost end, which is where a gun's shots come out.
    pub fn front(&self) -> Option<Vec3> {
        self.front
    }

    /// High on one side of it, `side` being -1 or 1, toward the back, where a gun throws out its empty casings.
    pub fn port(&self, side: f32) -> Option<Vec3> {
        let Bounds { min, max } = self.whole?;
        let middle = (min + max) / 2.0;
        Some(Vec3::new(middle.x + side * (max.x - min.x) * 0.4, min.y.lerp(max.y, 0.8), max.z.lerp(min.z, 0.35)))
    }

    /// The corner of it that is deepest inside `other`, and how deep that is, in meters. `there` is the way from this one's space
    /// to that one's. Nothing if none is deeper than `least`.
    pub fn sinks_into(&self, other: &Self, there: Affine3A, least: f32) -> Option<(f32, Vec3)> {
        let within = other.whole?;
        let mut deepest = (least, None);
        // Up to six triangles meet in one corner.
        let mut known = std::collections::BTreeSet::new();
        for (triangles, bounds) in self.triangles.chunks(BUNDLE).zip(&self.bundles) {
            let there_now = bounds.carried(there);
            let (middle, reach) = ((there_now.min + there_now.max) / 2.0, bounds.min.distance(bounds.max) / 2.0);
            // Nothing of what is so far outside is in it.
            if !there_now.touches(&within) || other.further_than(middle, reach).is_some() && !other.is_around(middle) {
                continue;
            }
            for own in triangles.iter().flat_map(|triangle| triangle.corners) {
                let at = there.transform_point3(own);
                if within.has(at)
                    && known.insert(own.to_array().map(f32::to_bits))
                    && let Some(deep) = other.further_than(at, deepest.0)
                    && other.is_around(at)
                {
                    deepest = (deep, Some(own));
                }
            }
        }
        deepest.1.map(|own| (deepest.0, own))
    }

    /// How far its surface is from `at`, if none of it is within `reach`.
    fn further_than(&self, at: Vec3, reach: f32) -> Option<f32> {
        let from = |bounds: &Bounds| at.clamp(bounds.min, bounds.max).distance(at);
        let far = |which: usize| {
            self.triangles.chunks(BUNDLE).nth(which).into_iter().flatten().map(|t| near(t.corners, at)).fold(f32::MAX, f32::min)
        };
        let first = (0..self.bundles.len()).min_by(|a, b| from(&self.bundles[*a]).total_cmp(&from(&self.bundles[*b])))?;
        let mut nearest = far(first);
        for (which, bounds) in self.bundles.iter().enumerate() {
            if nearest <= reach {
                return None;
            }
            if which != first && from(bounds) < nearest {
                nearest = nearest.min(far(which));
            }
        }
        if nearest <= reach {
            return None;
        }
        Some(nearest)
    }

    /// Whether `at` is inside of it. It is made of many closed pieces that go through each other, so a line from there has to leave
    /// more of them than it comes into, and two lines have to agree, since some of the pieces have a gap.
    fn is_around(&self, at: Vec3) -> bool {
        [Vec3::new(0.531, 0.789, 0.309), Vec3::new(-0.622, -0.411, 0.667)].into_iter().all(|way| {
            let per_way = way.recip();
            let bundles =
                self.triangles.chunks(BUNDLE).zip(&self.bundles).filter(|(_, bounds)| bounds.meets(at, per_way, f32::MAX));
            let leaves = |triangle: &Triangle| {
                let [a, b, c] = triangle.corners;
                let out = (b - a).cross(c - a).dot(way);
                meet(triangle.corners, at, way).map_or(0, |_| if out > 0.0 { 1 } else { -1 })
            };
            bundles.flat_map(|(triangles, _)| triangles).map(leaves).sum::<i32>() > 0
        })
    }

    /// Whether any of it may be within `reach` of `at`.
    pub fn near(&self, at: Vec3, reach: f32) -> bool {
        self.whole.is_some_and(|b| at.clamp(b.min, b.max).distance_squared(at) < reach * reach)
    }

    /// The first place a line from `from` along `way` meets, no further than `far`. Plates that
    /// `damage` has broken off are not there.
    pub fn first_touch(&self, from: Vec3, way: Vec3, far: f32, damage: f32) -> Option<Touch> {
        let per_way = way.recip();
        let mut best: Option<(f32, usize)> = None;
        if !self.whole?.meets(from, per_way, far) {
            return None;
        }
        for (i, bounds) in self.bundles.iter().enumerate() {
            let limit = best.map_or(far, |(far, _)| far);
            if !bounds.meets(from, per_way, limit) {
                continue;
            }
            let start = i * BUNDLE;
            for (j, triangle) in self.triangles[start..].iter().take(BUNDLE).enumerate() {
                if triangle.breaks >= damage
                    && let Some(far) = meet(triangle.corners, from, way)
                    && far < best.map_or(limit, |(far, _)| far)
                {
                    best = Some((far, start + j));
                }
            }
        }
        let (far, i) = best?;
        let [a, b, c] = self.triangles[i].corners;
        let out = (b - a).cross(c - a).normalize_or(-way);
        Some(Touch { far, at: from + way * far, out: if out.dot(way) > 0.0 { -out } else { out } })
    }
}

/// Puts triangles that are near each other next to each other, by halving along the longest side.
fn sort(all: &mut [Triangle]) {
    if all.len() <= BUNDLE {
        return;
    }
    let middle = |t: &Triangle| t.corners[0] + t.corners[1] + t.corners[2];
    let bounds = Bounds::around(all.iter().map(middle));
    let axis = (bounds.max - bounds.min).max_position();
    // At a whole number of bundles, so that none ends up with some of each half.
    let half = (all.len() / 2).next_multiple_of(BUNDLE).min(all.len() - 1);
    all.select_nth_unstable_by(half, |a, b| middle(a)[axis].total_cmp(&middle(b)[axis]));
    let (left, right) = all.split_at_mut(half);
    sort(left);
    sort(right);
}

/// How far along a line meets a triangle, from either side.
fn meet([a, b, c]: [Vec3; 3], from: Vec3, way: Vec3) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let p = way.cross(ac);
    let det = ab.dot(p);
    if det.abs() < 1.0e-9 {
        return None;
    }
    let s = from - a;
    let u = s.dot(p) / det;
    let q = s.cross(ab);
    let v = way.dot(q) / det;
    let far = ac.dot(q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far >= 0.0).then_some(far)
}

/// How far a point is from a triangle.
fn near([a, b, c]: [Vec3; 3], at: Vec3) -> f32 {
    let out = (b - a).cross(c - a);
    let beside = |from: Vec3, to: Vec3| out.cross(to - from).dot(at - from) < 0.0;
    if out.length_squared() > 1.0e-12 && !beside(a, b) && !beside(b, c) && !beside(c, a) {
        return out.normalize().dot(at - a).abs();
    }
    let edge = |from: Vec3, to: Vec3| {
        let along = ((at - from).dot(to - from) / (to - from).length_squared().max(1.0e-12)).clamp(0.0, 1.0);
        at.distance(from + (to - from) * along)
    };
    edge(a, b).min(edge(b, c)).min(edge(c, a))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::Dice;

    #[test]
    fn a_ball_sinks_into_another_as_deep_as_they_overlap() {
        let ball = Sphere::new(2.0).mesh().uv(48, 32);
        let shape = Shape::new([&ball].into_iter());
        let deep = |far: f32| shape.sinks_into(&shape, Affine3A::from_translation(Vec3::new(far * 0.6, far * 0.8, 0.0)), 0.05);
        assert!((deep(3.0).unwrap().0 - 1.0).abs() < 0.03, "{:?}", deep(3.0));
        assert!((deep(1.0).unwrap().0 - 1.0).abs() < 1.05, "{:?}", deep(1.0));
        assert!(deep(4.1).is_none() && deep(9.0).is_none());
    }

    #[test]
    fn a_line_meets_a_ball_where_it_should_from_anywhere() {
        let ball = Sphere::new(2.0).mesh().uv(48, 32);
        let shape = Shape::new([&ball].into_iter());
        let mut dice = Dice(3);
        for _ in 0..500 {
            let from = dice.ball().normalize() * 9.0;
            let to = dice.ball() * 0.9;
            let way = (to - from).normalize();
            let touch = shape.first_touch(from, way, 20.0, 0.0).expect("the ball is in the way");
            assert!((touch.at.length() - 2.0).abs() < 0.03, "at {}", touch.at);
            assert!(touch.out.dot(touch.at.normalize()) > 0.95);
            assert!(shape.first_touch(from, -way, 20.0, 0.0).is_none(), "behind");
            assert!(shape.first_touch(from, way, 5.0, 0.0).is_none(), "too far");
        }
        assert!(shape.near(Vec3::new(3.0, 0.0, 0.0), 1.2) && !shape.near(Vec3::new(4.0, 0.0, 0.0), 1.2));
    }

    #[test]
    fn a_broken_plate_lets_the_shot_through_to_what_is_behind() {
        let plate = |z: f32, alpha: f32| {
            let mut mesh = Rectangle::new(4.0, 4.0).mesh().build().translated_by(Vec3::Z * z);
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0, 1.0, 1.0, alpha]; 4]);
            mesh
        };
        let (front, back) = (plate(1.0, 0.25), plate(0.0, 1.0));
        let shape = Shape::new([&front, &back].into_iter());
        let hit = |damage| shape.first_touch(Vec3::Z * 5.0, Vec3::NEG_Z, 9.0, damage).unwrap().at.z;
        assert_eq!((hit(0.4), hit(0.6)), (1.0, 0.0));
    }
}
