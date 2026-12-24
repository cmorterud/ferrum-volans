//! Ice, made when the game starts: blocks broken along flat faces, and the plain they stand on.
//!
//! A block of ice fills the box that things collide with. Its faces are set back from the box by
//! up to three metres, and its top is level with the box's top. What stands out of the box is
//! splinters: thin, close to it, and no higher than a mech's knee or hip.

use crate::{
    fx::Dice,
    models::Workshop,
    shape::{Shape, Touch},
};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::sync::{Arc, OnceLock};

/// The most a face is set back.
const DEEP: f32 = 3.0;

/// The surface of a block as it is drawn. The box that things collide with stands out from it.
#[derive(Component)]
pub struct Face(Arc<OnceLock<Shape>>);

impl Face {
    /// A block that is made beside the game like [`Workshop::later`], and its surface.
    pub fn carve(workshop: &mut Workshop, make: impl FnOnce() -> Mesh + Send + 'static) -> (Handle<Mesh>, Self) {
        let face = Arc::new(OnceLock::new());
        let shape = face.clone();
        let mesh = workshop.later(move || {
            let mesh = make();
            shape.get_or_init(|| Shape::new(std::iter::once(&mesh)));
            mesh
        });
        (mesh, Self(face))
    }

    /// Where a line in the world from `from` along `way` first meets it, no further than `far`.
    pub fn first_touch(&self, stand: &GlobalTransform, from: Vec3, way: Vec3, far: f32) -> Option<Touch> {
        let back = stand.affine().inverse();
        let (start, end) = (back.transform_point3(from), back.transform_point3(from + way * far));
        let touch = self.0.get()?.first_touch(start, (end - start).try_normalize()?, start.distance(end), 0.0)?;
        let at = stand.transform_point(touch.at);
        // A stretched thing's directions out of it stretch the other way.
        let out = back.matrix3.transpose().mul_vec3(touch.out).normalize_or(-way);
        Some(Touch { far: from.distance(at), at, out })
    }
}

/// Triangles with one normal each: ice breaks flat.
#[derive(Default)]
pub(crate) struct Facets {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
}

impl Facets {
    /// Four corners in turn, counter-clockwise from outside, and how much light reaches each.
    pub(crate) fn quad(&mut self, corners: [Vec3; 4], shade: [f32; 4]) {
        for [a, b, c] in [[0, 1, 2], [0, 2, 3]] {
            let normal = (corners[b] - corners[a]).cross(corners[c] - corners[a]).normalize_or(Vec3::Y);
            for i in [a, b, c] {
                self.positions.push(corners[i]);
                self.normals.push(normal);
                self.colors.push([shade[i], shade[i], shade[i], 1.0]);
            }
        }
    }

    pub(crate) fn triangle(&mut self, [a, b, c]: [Vec3; 3], shade: f32) {
        self.positions.extend([a, b, c]);
        self.normals.extend([(b - a).cross(c - a).normalize_or(Vec3::Y); 3]);
        self.colors.extend([[shade, shade, shade, 1.0]; 3]);
    }

    /// A crystal from `foot` to a point at `tip`, `thick` across, with five sides.
    pub(crate) fn splinter(&mut self, foot: Vec3, tip: Vec3, thick: f32, dice: &mut Dice) {
        let way = (tip - foot).normalize_or(Vec3::Y);
        let across = way.any_orthonormal_vector();
        let other = way.cross(across);
        let turn = dice.unit();
        let ring = |at: Vec3, wide: f32| {
            [0, 1, 2, 3, 4].map(|side| {
                let (sin, cos) = ((side as f32 / 5.0 + turn) * std::f32::consts::TAU).sin_cos();
                at + (across * cos + other * sin) * wide
            })
        };
        let (low, high) = (ring(foot, thick / 2.0), ring(foot.lerp(tip, 0.7), thick * 0.4));
        for side in 0..5 {
            let next = (side + 1) % 5;
            self.quad([low[side], low[next], high[next], high[side]], [0.6, 0.6, 0.95, 0.95]);
            self.quad([high[side], high[next], tip, tip], [0.95, 0.95, 1.0, 1.0]);
        }
    }

    pub(crate) fn mesh(self) -> Mesh {
        let count = self.positions.len() as u32;
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32((0..count).collect()))
    }
}

/// One flat piece of a broken face: where its middle is, how far back that is, and its lean.
struct Break {
    at: Vec2,
    back: f32,
    lean: Vec2,
}

/// A side of a block, `wide` by `high`, broken into upright slabs.
struct Side {
    wide: f32,
    high: f32,
    breaks: Vec<Break>,
    /// From 0 to 1, how much its corners and its upper edge have broken away.
    worn: f32,
}

impl Side {
    fn new(wide: f32, high: f32, worn: f32, dice: &mut Dice) -> Self {
        let count = ((wide / 15.0).ceil() * (high / 30.0).ceil()) as usize + 2;
        let breaks = (0..count).map(|_| Break {
            at: Vec2::new(dice.unit() * wide, dice.unit() * high),
            back: dice.unit().powf(1.4) * DEEP * (0.8 + 0.7 * worn),
            lean: Vec2::new(dice.spread(0.16), dice.spread(0.035)),
        });
        Self { wide, high, breaks: breaks.collect(), worn }
    }

    /// How far back the face is at a place on it.
    fn back(&self, at: Vec2) -> f32 {
        // Slabs are taller than they are wide.
        let off = |one: &Break| ((at - one.at) * Vec2::new(1.0, 0.42)).length_squared();
        let Some(one) = self.breaks.iter().min_by(|a, b| off(a).total_cmp(&off(b))) else { return 0.0 };
        let corner = at.x.min(self.wide - at.x);
        // The corners are broken off, here more and there less.
        let bite = (2.0 + 2.4 * ((at.y * 0.21 + one.lean.x * 40.0).sin() + 1.0)) * (1.0 + 1.5 * self.worn);
        // Slabs have come off its upper edge, from some places more than from others.
        let brow = 2.5 + self.worn * (5.0 + 60.0 * one.lean.x.abs());
        let rounded = (bite - corner).max(0.0) * 0.6 + (brow - (self.high - at.y)).max(0.0) * 0.45;
        let most = if corner < 6.0 { DEEP + 1.5 } else { DEEP };
        (one.back + (at - one.at).dot(one.lean) + rounded).clamp(0.0, most + 4.5 * self.worn)
    }
}

/// How many pieces a length is cut into, and never none.
fn cuts(length: f32, each: f32) -> usize {
    (length / each).round().max(1.0) as usize
}

/// A block of ice of this size, its foot in the middle of the ground. The same seed gives the same
/// block. `fine` is how long its smallest edges are.
pub fn block(size: Vec3, seed: u32, fine: f32) -> Mesh {
    broken(size, seed, fine, 0.0)
}

/// A block of ice whose corners and upper edge are the further gone the taller it is, up to eight metres. It is
/// for places where few get up to that edge.
pub fn tower(size: Vec3, seed: u32, fine: f32) -> Mesh {
    let (tall, thick) = ((size.y - 24.0) / 50.0, (size.x.min(size.z) - 16.0) / 28.0);
    broken(size, seed, fine, tall.min(thick).clamp(0.0, 1.0))
}

fn broken(size: Vec3, seed: u32, fine: f32, worn: f32) -> Mesh {
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9) | 1);
    let mut out = solid(size, fine, worn, &mut dice);
    splinters(&mut out, size, &mut dice);
    out.mesh()
}

/// Going round a block: along +x on the +z side, then the +x side, the -z side and the -x side.
/// For each the way along it, the way out, how wide it is and how far out.
fn turns(size: Vec3) -> [(Vec3, Vec3, f32, f32); 4] {
    let half = size / 2.0;
    [
        (Vec3::X, Vec3::Z, size.x, half.z),
        (Vec3::NEG_Z, Vec3::X, size.z, half.x),
        (Vec3::NEG_X, Vec3::NEG_Z, size.x, half.z),
        (Vec3::Z, Vec3::NEG_X, size.z, half.x),
    ]
}

/// The sides and the top of a block.
fn solid(size: Vec3, fine: f32, worn: f32, dice: &mut Dice) -> Facets {
    let turns = turns(size);
    let sides: Vec<Side> = turns.iter().map(|(_, _, wide, _)| Side::new(*wide, size.y, worn, dice)).collect();
    let rows = cuts(size.y, fine * 1.4);
    let mut out = Facets::default();
    let mut rims: Vec<Vec<Vec3>> = Vec::new();
    for (index, (along, outward, wide, far)) in turns.into_iter().enumerate() {
        let (before, after) = (&sides[(index + 3) % 4], &sides[(index + 1) % 4]);
        let columns = cuts(wide, fine);
        let place = |column: usize, row: usize| {
            let (u, v) = (wide * column as f32 / columns as f32, size.y * row as f32 / rows as f32);
            // At a corner it has to meet the side that comes next. Where much of the corner is gone, what is next to
            // it moves along.
            let near = |away: f32| (1.0 - away * columns as f32 / wide / (1.0 + 5.0 * worn)).max(0.0);
            let across = u - wide / 2.0 + before.back(Vec2::new(before.wide, v)) * near(u)
                - after.back(Vec2::new(0.0, v)) * near(wide - u);
            let back = sides[index].back(Vec2::new(u, v));
            let shade = (0.5 + 0.5 * (v / 14.0).min(1.0)) * (1.0 - 0.16 * back / DEEP);
            // The rim goes up and down. Two sides agree about it at the corner that they share.
            let rim = along * (u - wide / 2.0) + outward * far;
            let dip = if row == rows { ((rim.x * 0.19 + size.y).sin() + (rim.z * 0.23 + size.x).sin() + 2.0) * 1.2 } else { 0.0 };
            (along * across + outward * (far - back) + Vec3::Y * (v - dip * worn), shade)
        };
        for row in 0..rows {
            for column in 0..columns {
                let corners = [place(column, row), place(column + 1, row), place(column + 1, row + 1), place(column, row + 1)];
                out.quad(corners.map(|c| c.0), corners.map(|c| c.1));
            }
        }
        rims.push((0..=columns).map(|column| place(column, rows).0).collect());
    }
    // The top is level, and comes down a little only where it meets the edge.
    let (nx, nz) = (rims[0].len() - 1, rims[1].len() - 1);
    let top = |i: usize, k: usize| {
        if k == nz {
            rims[0][i]
        } else if k == 0 {
            rims[2][nx - i]
        } else if i == nx {
            rims[1][nz - k]
        } else if i == 0 {
            rims[3][k]
        } else {
            // Between the edges as they are, or it would stick out where much has broken off.
            let x = rims[3][k].x.lerp(rims[1][nz - k].x, i as f32 / nx as f32);
            let z = rims[2][nx - i].z.lerp(rims[0][i].z, k as f32 / nz as f32);
            Vec3::new(x, size.y, z)
        }
    };
    for i in 0..nx {
        for k in 0..nz {
            out.quad([top(i, k), top(i, k + 1), top(i + 1, k + 1), top(i + 1, k)], [1.0; 4]);
        }
    }
    out
}

/// Splinters that lean on the sides of a block, and a few along the edge of its top.
fn splinters(out: &mut Facets, size: Vec3, dice: &mut Dice) {
    let turns = turns(size);
    let count = ((size.x + size.z) / 13.0) as usize;
    for index in 0..count {
        let (along, outward, wide, far) = turns[index % 4];
        let across = dice.spread(0.46) * wide;
        let tall = dice.range(0.16, 0.75) * size.y.min(46.0);
        let foot = along * across + outward * (far - 0.4);
        let tip = foot + along * dice.spread(0.16) * tall - outward * dice.range(0.6, 2.4) + Vec3::Y * tall;
        out.splinter(foot - Vec3::Y, tip, dice.range(1.6, 3.4), dice);
    }
    for index in 0..count / 3 {
        let (along, outward, wide, far) = turns[(index * 3 + 1) % 4];
        let foot = along * dice.spread(0.44) * wide + outward * (far - dice.range(3.0, 6.0)) + Vec3::Y * (size.y - 1.0);
        let tip = foot + along * dice.spread(1.6) + outward * dice.range(0.0, 1.6) + Vec3::Y * dice.range(3.0, 6.5);
        out.splinter(foot, tip, dice.range(1.0, 2.0), dice);
    }
}

/// A berg that nothing touches, `size` at the most, its foot in the middle of the ground. `flat`
/// from 0 to 1 is how much of a table it is, and how little of a peak.
pub fn berg(size: Vec3, seed: u32, flat: f32) -> Mesh {
    const ROUND: usize = 11;
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9) | 1);
    let mut out = Facets::default();
    let half = Vec2::new(size.x, size.z) / 2.0;
    // Out from the middle at each turn: long flat faces between sharp corners.
    let round: Vec<Vec2> = (0..ROUND)
        .map(|step| {
            let (sin, cos) = ((step as f32 + dice.spread(0.36)) / ROUND as f32 * std::f32::consts::TAU).sin_cos();
            Vec2::new(cos, sin) * half * dice.range(0.74, 1.0)
        })
        .collect();
    let peak = Vec2::new(dice.spread(0.3), dice.spread(0.3)) * half;
    let slant = Vec2::new(dice.spread(0.35), dice.spread(0.35));
    let steep = 0.92_f32.lerp(0.42, 1.0 - flat);
    let levels = [
        (0.0, 1.0),
        (0.22, 0.95),
        (0.5, 0.9_f32.lerp(0.74, 1.0 - flat)),
        (0.8, steep),
        (1.0, steep * 0.86_f32.lerp(0.22, 1.0 - flat)),
    ];
    let rings: Vec<Vec<Vec3>> = levels
        .iter()
        .map(|&(high, wide)| {
            let ring = round.iter().map(|corner| {
                let at = corner.lerp(peak, 1.0 - wide) * dice.range(0.9, 1.06);
                let lean = 1.0 + (at / half).dot(slant) * high;
                Vec3::new(at.x, size.y * high * (lean * dice.range(0.93, 1.03)).min(1.0), at.y)
            });
            ring.collect()
        })
        .collect();
    for (level, pair) in rings.windows(2).enumerate() {
        let (low, high) = (0.62 + 0.095 * level as f32, 0.62 + 0.095 * (level + 1) as f32);
        for step in 0..ROUND {
            let next = (step + 1) % ROUND;
            out.quad([pair[0][next], pair[0][step], pair[1][step], pair[1][next]], [low, low, high, high]);
        }
    }
    let last = &rings[levels.len() - 1];
    let middle = last.iter().sum::<Vec3>() / ROUND as f32 + Vec3::Y * size.y * 0.02;
    for step in 0..ROUND {
        out.quad([last[(step + 1) % ROUND], last[step], middle, middle], [1.0; 4]);
    }
    out.mesh()
}

/// Snow blown up against the foot of a block of this size. Low enough to walk over.
pub fn drift(size: Vec3, seed: u32) -> Mesh {
    let mut dice = Dice(seed.wrapping_mul(0x85EB_CA6B) | 1);
    let mut out = Facets::default();
    let half = Vec2::new(size.x, size.z) / 2.0;
    let mut round = Vec::new();
    for (from, to) in [
        (Vec2::new(-1.0, 1.0), Vec2::ONE),
        (Vec2::ONE, Vec2::new(1.0, -1.0)),
        (Vec2::new(1.0, -1.0), Vec2::NEG_ONE),
        (Vec2::NEG_ONE, Vec2::new(-1.0, 1.0)),
    ] {
        let count = cuts((from * half).distance(to * half), 7.0);
        for step in 0..count {
            let on = from.lerp(to, step as f32 / count as f32);
            let out = Vec2::new(if on.x.abs() > 0.999 { on.x } else { 0.0 }, if on.y.abs() > 0.999 { on.y } else { 0.0 });
            let (high, far) = (0.7 + dice.unit() * 1.5, 2.5 + dice.unit() * 6.0);
            let (inner, foot) = (on * half - out * (DEEP + 0.5), on * half + out * far);
            round.push((Vec3::new(inner.x, high, inner.y), Vec3::new(foot.x, -0.05, foot.y)));
        }
    }
    for index in 0..round.len() {
        let (a, b) = (round[index], round[(index + 1) % round.len()]);
        out.quad([a.1, b.1, b.0, a.0], [1.0, 1.0, 0.75, 0.75]);
    }
    out.mesh()
}

/// The low lip round a vent, `radius` across its inside. Low enough to walk over.
pub fn crater(radius: f32, seed: u32) -> Mesh {
    const ROUND: usize = 22;
    let mut dice = Dice(seed.wrapping_mul(0xC2B2_AE35) | 1);
    let mut out = Facets::default();
    let ring: Vec<[Vec3; 3]> = (0..ROUND)
        .map(|step| {
            let (sin, cos) = (step as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
            let at = |far: f32, high: f32| Vec3::new(cos * far, high, sin * far);
            let high = 0.9 + dice.unit() * 1.3;
            [
                at(radius * (0.62 + dice.unit() * 0.12), 0.06),
                at(radius * (0.8 + dice.unit() * 0.1), high),
                at(radius * (1.15 + dice.unit() * 0.4), -0.05),
            ]
        })
        .collect();
    for step in 0..ROUND {
        let (a, b) = (ring[step], ring[(step + 1) % ROUND]);
        out.quad([a[1], b[1], b[0], a[0]], [1.0, 1.0, 0.45, 0.45]);
        out.quad([a[2], b[2], b[1], a[1]], [1.0; 4]);
    }
    out.mesh()
}

/// The ground from the middle out to where it curves away under the sky. Flat as far as `flat`.
pub fn plain(flat: f32, far: f32) -> Mesh {
    ground(flat, far, true)
}

/// The same without the flat part, for a place that has a ground of its own there.
pub fn surroundings(flat: f32, far: f32) -> Mesh {
    ground(flat, far, false)
}

fn ground(flat: f32, far: f32, whole: bool) -> Mesh {
    const ROUND: usize = 96;
    /// The moon's radius, small enough for the ground to fall away before the horizon.
    const MOON: f32 = 420_000.0;
    let mut dice = Dice(77);
    let mut out = Facets::default();
    if whole {
        out.quad(
            [Vec3::new(-flat, 0.0, flat), Vec3::new(flat, 0.0, flat), Vec3::new(flat, 0.0, -flat), Vec3::new(-flat, 0.0, -flat)],
            [1.0; 4],
        );
    }
    let mut rings: Vec<Vec<Vec3>> = Vec::new();
    // The first ring lies along the edge of the square, and the ones after it get rounder.
    let mut radius = flat;
    let mut round = 0.0_f32;
    while radius < far {
        let ring = (0..ROUND).map(|step| {
            let (sin, cos) = (step as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
            let square = 1.0 / sin.abs().max(cos.abs());
            let reach = radius * square.lerp(1.0, round);
            let rough = if round > 0.0 { dice.spread(1.0) * (radius * 0.012).min(60.0) } else { 0.0 };
            Vec3::new(cos * reach, rough - reach * reach / (2.0 * MOON) * round, sin * reach)
        });
        rings.push(ring.collect());
        (radius, round) = (radius * 1.22, (round + 0.34).min(1.0));
    }
    for pair in rings.windows(2) {
        for step in 0..ROUND {
            let next = (step + 1) % ROUND;
            out.quad([pair[0][step], pair[0][next], pair[1][next], pair[1][step]], [1.0; 4]);
        }
    }
    out.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let values = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).expect("it has positions");
        values.iter().map(|p| Vec3::from(*p)).collect()
    }

    /// A mech must land on the roof it sees and stop at the wall it sees.
    #[test]
    fn a_shot_at_a_turned_and_stretched_block_lands_on_what_is_drawn() {
        let size = Vec3::new(30.0, 40.0, 20.0);
        let face = Face(Arc::new(Shape::new(std::iter::once(&block(size, 5, 5.0))).into()));
        let turned = Transform::from_xyz(100.0, 0.0, -50.0).with_rotation(Quat::from_rotation_y(1.2));
        let stand = GlobalTransform::from(turned.with_scale(Vec3::new(1.0, 1.5, 2.0)));
        let side = turned.rotation * Vec3::Z;
        let middle = Vec3::new(100.0, 30.0, -50.0);
        let touch = face.first_touch(&stand, middle + side * 40.0, -side, 40.0).unwrap();
        let far = (touch.at - middle).dot(side);
        assert!((20.0 - DEEP * 2.0 - 0.01..=26.0).contains(&far), "{far}");
        assert!((touch.far - (40.0 - far)).abs() < 0.01 && touch.out.dot(side) > 0.6, "{touch:?}");
        assert!(face.first_touch(&stand, middle + side * 40.0, side, 40.0).is_none());
    }

    #[test]
    fn a_block_fills_its_box_and_hardly_stands_out_of_it() {
        for (seed, size) in
            [Vec3::new(130.0, 186.0, 120.0), Vec3::new(36.0, 12.0, 24.0), Vec3::new(174.0, 24.0, 44.0)].into_iter().enumerate()
        {
            let points = points(&block(size, seed as u32, 5.0));
            for p in &points {
                // Splinters may stand out by less than the half of a mech that never gets there.
                let inside = (size.x / 2.0 - p.x.abs()).min(size.z / 2.0 - p.z.abs());
                assert!(inside >= -2.5 && p.y >= -3.5 && p.y <= size.y + 6.6, "{p} stands out of {size}");
                assert!(inside.min(size.y - p.y) <= 7.5 || p.y <= 0.0, "{p} is {inside} m inside {size}");
            }
            assert!(points.iter().filter(|p| p.y == size.y).count() > points.len() / 40, "it has no top");
        }
    }

    #[test]
    fn a_worn_tower_stays_in_its_box_and_nowhere_folds_over() {
        for (seed, size) in
            [Vec3::new(50.0, 112.0, 44.0), Vec3::new(36.0, 128.0, 36.0), Vec3::new(160.0, 290.0, 170.0)].into_iter().enumerate()
        {
            let mesh = solid(size, 5.0, 1.0, &mut Dice(seed as u32 * 2 + 1)).mesh();
            let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).and_then(|a| a.as_float3()).unwrap().to_vec();
            let (mut inward, all) = (0, normals.len());
            for (p, n) in points(&mesh).iter().zip(normals) {
                let inside = (size.x / 2.0 - p.x.abs()).min(size.z / 2.0 - p.z.abs());
                assert!(inside > -0.01 && p.y <= size.y, "{p} stands out of {size}");
                assert!(inside.min(size.y - p.y) < 9.1, "{p} is {inside} m inside {size}");
                let out = (*p - Vec3::Y * size.y / 2.0) / size;
                inward += usize::from(out.dot(Vec3::from(n)) < 0.0);
            }
            assert!(inward * 50 < all, "{inward} of {all} corners of {size} face inward");
        }
    }

    #[test]
    fn faces_look_outward() {
        let size = Vec3::new(60.0, 40.0, 50.0);
        // Without its splinters, which have a far side.
        let mesh = solid(size, 5.0, 0.0, &mut Dice(3)).mesh();
        let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).and_then(|a| a.as_float3()).unwrap().to_vec();
        for (p, n) in points(&mesh).iter().zip(normals) {
            let out = (*p - Vec3::Y * 20.0) / size;
            // Where a slab broke off deep, the top stands over the hole as a ledge, and has an underside.
            let ledge = p.y > size.y - 3.0 && n[1] < -0.9;
            assert!(ledge || out.dot(Vec3::from(n)) > 0.0, "at {p} it faces {n:?}");
        }
        for flat in [0.0, 1.0] {
            let mesh = berg(size, 5, flat);
            let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).and_then(|a| a.as_float3()).unwrap().to_vec();
            let inward = points(&mesh)
                .iter()
                .zip(normals)
                .filter(|(p, n)| ((**p - Vec3::Y * 12.0) / size).dot(Vec3::from(*n)) < 0.0)
                .count();
            assert!(inward < 12, "{inward} corners of a berg face inward");
        }
        let ground = plain(1000.0, 9000.0);
        let up = ground.attribute(Mesh::ATTRIBUTE_NORMAL).and_then(|a| a.as_float3()).unwrap();
        assert!(up.iter().all(|n| n[1] > 0.5));
    }
}
