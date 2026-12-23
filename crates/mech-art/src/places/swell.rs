//! Waves that froze as they broke: the great ones at the edge of the frozen sea, and the ones to
//! fight round, which have to fill the blocks that the simulation has standing there.

use crate::fx::Dice;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// A wave's outline from the side, from the foot of its back over the top to the foot of its front.
/// It breaks toward +x of this. The last number is how much light gets through.
type Outline = Vec<Vec3>;

/// A smooth line of `count` places through the points.
fn smooth(points: &[[f32; 3]], count: usize) -> Outline {
    let last = points.len() - 1;
    let point = |i: usize| Vec3::from(points[i]);
    let place = |step: usize| {
        let at = step as f32 / (count - 1) as f32 * last as f32;
        let i = (at as usize).min(last - 1);
        let t = at - i as f32;
        let [a, b, c, d] = [point(i.saturating_sub(1)), point(i), point(i + 1), point((i + 2).min(last))];
        let bends = (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t;
        (2.0 * b + (c - a) * t + bends) / 2.0
    };
    (0..count).map(place).collect()
}

/// A great wave, 1 high.
const BREAKING: &[[f32; 3]] = &[
    [-2.3, 0.0, 0.0],
    [-1.4, 0.14, 0.02],
    [-0.75, 0.42, 0.08],
    [-0.28, 0.79, 0.28],
    [0.06, 0.97, 0.5],
    [0.36, 1.0, 0.75],
    [0.62, 0.9, 0.95],
    [0.77, 0.73, 1.0],
    [0.66, 0.78, 0.9],
    [0.46, 0.8, 0.6],
    [0.24, 0.7, 0.38],
    [0.1, 0.48, 0.2],
    [0.12, 0.24, 0.1],
    [0.32, 0.06, 0.03],
    [0.62, 0.0, 0.0],
];

/// The same before it breaks, point for point.
const RISING: &[[f32; 3]] = &[
    [-2.3, 0.0, 0.0],
    [-1.5, 0.12, 0.02],
    [-0.9, 0.36, 0.06],
    [-0.42, 0.7, 0.2],
    [-0.16, 0.92, 0.45],
    [-0.02, 1.0, 0.8],
    [0.06, 0.96, 0.85],
    [0.1, 0.88, 0.7],
    [0.14, 0.76, 0.5],
    [0.18, 0.62, 0.34],
    [0.24, 0.46, 0.2],
    [0.32, 0.3, 0.12],
    [0.42, 0.16, 0.06],
    [0.6, 0.05, 0.02],
    [0.9, 0.0, 0.0],
];

/// Points along an outline and along a crest, joined up.
struct Sheet {
    points: Vec<Vec3>,
    uvs: Vec<Vec2>,
    colors: Vec<[f32; 4]>,
    normals: Vec<Vec3>,
    indices: Vec<u32>,
}

impl Sheet {
    fn empty() -> Mesh {
        let none = Self { points: vec![], uvs: vec![], colors: vec![], normals: vec![], indices: vec![] };
        none.mesh()
    }

    /// `rows` points for each step along the crest, already in `points`. The outside is to the left of
    /// the way along the outline when +z points at whoever looks.
    fn new(points: Vec<Vec3>, thin: impl Fn(usize) -> f32, shade: impl Fn(Vec3, usize) -> f32, rows: usize) -> Self {
        let steps = points.len() / rows;
        let mut far = 0.0;
        let mut uvs = Vec::with_capacity(points.len());
        let middle = steps / 2 * rows;
        let mut along = Vec::with_capacity(rows);
        for row in 0..rows {
            far += if row > 0 { points[middle + row].distance(points[middle + row - 1]) } else { 0.0 };
            along.push(far);
        }
        for step in 0..steps {
            for v in &along {
                uvs.push(Vec2::new(points[step * rows + rows / 3].z, *v));
            }
        }
        let mut indices = Vec::new();
        let mut normals = vec![Vec3::ZERO; points.len()];
        for step in 0..steps - 1 {
            for row in 0..rows - 1 {
                let a = step * rows + row;
                let corners = [a, a + rows, a + rows + 1, a + 1];
                for [i, j, k] in [[0, 1, 2], [0, 2, 3]] {
                    let [i, j, k] = [corners[i], corners[j], corners[k]];
                    let out = (points[j] - points[i]).cross(points[k] - points[i]);
                    for corner in [i, j, k] {
                        normals[corner] += out;
                    }
                    indices.extend([i as u32, j as u32, k as u32]);
                }
            }
        }
        let normals = normals.into_iter().map(|normal| normal.normalize_or(Vec3::Y)).collect();
        let colors = points.iter().enumerate().map(|(i, p)| [shade(*p, i % rows), thin(i % rows), 0.0, 1.0]).collect();
        Self { points, uvs, colors, normals, indices }
    }

    fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Chance that changes slowly along a line, from -1 to 1.
struct Sway(Vec<f32>);

impl Sway {
    fn new(dice: &mut Dice) -> Self {
        Self((0..64).map(|_| dice.spread(1.0)).collect())
    }

    fn at(&self, x: f32) -> f32 {
        let (whole, part) = (x.floor(), x - x.floor());
        let one = |i: f32| self.0[(i as i32).rem_euclid(64) as usize];
        let ease = part * part * (3.0 - 2.0 * part);
        one(whole) * (1.0 - ease) + one(whole + 1.0) * ease
    }
}

/// A great wave that nothing touches, `long` from end to end and `high` where it is highest. It runs
/// along z and breaks toward +x, and its ends sink into the ice.
pub fn great_wave(long: f32, high: f32, seed: u32) -> Mesh {
    const ROWS: usize = 44;
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9) | 1);
    let (breaking, rising) = (smooth(BREAKING, ROWS), smooth(RISING, ROWS));
    let sways: Vec<Sway> = (0..4).map(|_| Sway::new(&mut dice)).collect();
    let steps = (long / 9.0) as usize;
    let mut points = Vec::with_capacity((steps + 1) * ROWS);
    for step in 0..=steps {
        let share = step as f32 / steps as f32;
        let z = (share - 0.5) * long;
        // Highest in the middle, and jagged along the top.
        let taper = (share * std::f32::consts::PI).sin().max(0.0).powf(0.55);
        let tall = high * taper * (0.86 + 0.14 * sways[0].at(share * 7.0));
        // It breaks here before it does there.
        let breaks = (0.85 + 0.5 * sways[1].at(share * 5.0)).clamp(0.0, 1.0) * taper;
        let bow = 0.32 * long * (share - 0.5).powi(2) + high * 0.22 * sways[2].at(share * 6.0);
        let drip = sways[3].at(step as f32 * 0.83);
        for row in 0..ROWS {
            let at = rising[row].lerp(breaking[row], breaks);
            // Icicles along the lip.
            let lip = at.z.powi(6) * breaks;
            let ragged = Vec2::new(0.05 * drip, -0.12 * drip.max(0.0) - 0.02 * sways[1].at(step as f32 * 1.7)) * lip;
            let ribs = 0.012 * sways[2].at(step as f32 * 0.61) * at.y;
            let place = Vec2::new(at.x + ribs, at.y) + ragged;
            points.push(Vec3::new(place.x * tall.max(high * 0.04) - bow, place.y * tall - 0.6, z));
        }
    }
    let shade = |_: Vec3, row: usize| {
        // Dark inside, under the lip.
        let share = row as f32 / ROWS as f32;
        1.0 - 0.55 * (1.0 - ((share - 0.76) / 0.16).abs()).max(0.0)
    };
    Sheet::new(points, |row| breaking[row].z, shade, ROWS).mesh()
}

/// The blocks in one stretch of a wave to fight round, seen from the side with its front to +x. What
/// a stretch doesn't have lies inside what it has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parts {
    /// The two terraces up its back: how far back they reach (x), and how high (y).
    pub terraces: [Vec2; 2],
    /// How far back the wall reaches (x), how far to the front (y), and how high (z).
    pub wall: Vec3,
    /// How far to the front the lip reaches (x), how low (y) and how high (z).
    pub lip: Vec3,
    /// The same of the lip's edge.
    pub nose: Vec3,
}

impl Parts {
    /// `ground` are the blocks on the ground and `hung` the ones off it, each from the back to the
    /// front as its two corners.
    pub fn new(ground: &[[Vec2; 2]], hung: &[[Vec2; 2]]) -> Option<Self> {
        let ([.., [low, high]], back) = (ground, &ground[..ground.len().checked_sub(1)?]) else { return None };
        let wall = Vec3::new(low.x, high.x, high.y);
        let second = back.last().map_or(Vec2::new(low.x, high.y * 0.5), |[low, high]| Vec2::new(low.x, high.y));
        let first = back.iter().rev().nth(1).map_or(Vec2::new(second.x, second.y * 0.5), |[low, high]| Vec2::new(low.x, high.y));
        let part = |[low, high]: &[Vec2; 2]| Vec3::new(high.x, low.y, high.y);
        // Where nothing hangs over, the crest only leans.
        let lip = hung.first().map_or(Vec3::new(wall.y, wall.z - (wall.z * 0.2).min(4.0), wall.z), part);
        let nose = hung.get(1).map_or(Vec3::new(lip.x, lip.y, lip.z - (lip.z - lip.y) * 0.25), part);
        Some(Self { terraces: [first, second], wall, lip, nose })
    }

    fn mix(&self, other: &Self, t: f32) -> Self {
        Self {
            terraces: [0, 1].map(|i| self.terraces[i].lerp(other.terraces[i], t)),
            wall: self.wall.lerp(other.wall, t),
            lip: self.lip.lerp(other.lip, t),
            nose: self.nose.lerp(other.nose, t),
        }
    }

    /// Always the same number of points, one for one from stretch to stretch.
    fn outline(&self) -> Vec<[f32; 3]> {
        let Self { terraces: [first, second], wall, lip, nose } = *self;
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let (front, under, top) = (lip.x, lip.y, lip.z);
        // How far it has broken.
        let open = ((front - wall.y) / 6.0).clamp(0.0, 1.0);
        // How much of a terrace there is to stand on.
        let deep = |from: f32, to: f32| ((to - from) / 12.0).clamp(0.0, 1.0);
        let (low, high) = (deep(first.x, second.x), deep(second.x, wall.x));
        vec![
            [first.x - 3.0, -1.5, 0.05],
            [first.x - 0.8, first.y * 0.4, 0.05],
            [first.x + 2.6 * low, first.y - 1.3, 0.1],
            [first.x + 6.0 * low, first.y, 0.14],
            [second.x - 4.0 * low, first.y + 0.2, 0.12],
            [second.x - 0.8, mix(first.y, second.y, 0.35), 0.12],
            [second.x + 2.6 * high, second.y - 1.5, 0.16],
            [second.x + 6.0 * high, second.y, 0.2],
            [wall.x - 4.0 * high, second.y + 0.2, 0.14],
            [wall.x - 1.2, mix(second.y, top, 0.25), 0.16],
            [wall.x + 1.2, mix(second.y, top, 0.7), 0.26],
            [wall.x + 3.6, top - 1.4, 0.4],
            [wall.x + 7.0, top, 0.5],
            [front - 6.0, top, 0.7],
            [front - 1.2, mix(top, nose.z, 0.35), 0.88],
            [mix(front, nose.x, 0.5), nose.z + 0.4, 0.95],
            [nose.x - 1.4, nose.z - 2.0, 1.0],
            [nose.x - 0.3, mix(nose.z, nose.y, 0.5), 1.0],
            [nose.x - 1.2, nose.y + 0.8, 1.0],
            [mix(front, nose.x, 0.4), nose.y + 0.9, 0.9],
            [front - 1.5, mix(nose.y, under, 0.7), 0.75],
            [mix(front, wall.y, 0.5), under + 0.7 * open, 0.5],
            [wall.y + 2.8 * open, under - 0.6, 0.34],
            [wall.y + 0.7 * open, under - 4.0, 0.25],
            [wall.y - 1.4, under * 0.66, 0.2],
            [wall.y - 2.4, under * 0.42, 0.15],
            [wall.y - 1.9, under * 0.2, 0.12],
            [wall.y - 0.2, 3.0, 0.08],
            [wall.y + 2.0, 0.6, 0.06],
            [wall.y + 4.0, -1.5, 0.05],
        ]
    }
}

/// The most that the ice lies inside its blocks, or that an icicle hangs out of them.
pub const DEEP: f32 = 3.0;

/// How high the spray on its crest stands.
pub const SPRAY: f32 = 3.0;

/// A wave that fills its blocks, stretch by stretch. It runs along z and breaks toward +x. Each
/// stretch comes with where it begins and ends.
pub fn wave(stretches: &[(Vec2, Parts)], seed: u32) -> Mesh {
    // How far to either side of where two stretches meet the ice goes from one to the other.
    const JOINT: f32 = 6.5;
    const ROWS: usize = 88;
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9) | 1);
    let (Some((first, _)), Some((last, _))) = (stretches.first(), stretches.last()) else { return Sheet::empty() };
    let (from, to) = (first.x, last.y);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let parts_at = |z: f32| {
        let mut parts = stretches[0].1;
        for (reach, next) in &stretches[1..] {
            let t = ((z - reach.x) / (2.0 * JOINT) + 0.5).clamp(0.0, 1.0);
            parts = parts.mix(next, ease(t));
        }
        parts
    };
    let sways: Vec<Sway> = (0..5).map(|_| Sway::new(&mut dice)).collect();
    let steps = ((to - from) / 2.4).round() as usize;
    let mut points = Vec::with_capacity((steps + 1) * ROWS);
    let mut colors = Vec::with_capacity(points.capacity());
    for step in 0..=steps {
        let share = step as f32 / steps as f32;
        let z = from + (to - from) * share;
        let parts = parts_at(z);
        let Parts { terraces, wall, lip, nose } = parts;
        // Its ends run out into the ice.
        let sinks = ease((share.min(1.0 - share) * (to - from) / 6.0).min(1.0));
        let (slow, quick, wide) = (sways[0].at(z * 0.09), sways[1].at(step as f32 * 0.7), sways[2].at(z * 0.21));
        for at in smooth(&parts.outline(), ROWS) {
            let mut place = at.xy();
            // Tops are level, because a mech stands on them.
            let level = [terraces[0].y, terraces[1].y, lip.z].iter().any(|top| (at.y - top).abs() < 0.3);
            if !level {
                // Ribs, and the slow bend of water. No two heights bend alike.
                let bend = sways[3].at(z * 0.06 + at.y * 0.05);
                place.x += if at.x > (wall.x + wall.y) / 2.0 {
                    -(0.8 + 0.6 * slow + 0.4 * quick + 0.6 * bend).clamp(0.0, 2.0)
                } else {
                    1.1 * bend + 0.8 * sways[4].at(z * 0.17 + at.y * 0.11) + 0.3 * quick
                };
            }
            let hangs = at.x > wall.y + 1.0 && at.y < nose.y + 3.0 && at.y > wall.z * 0.6;
            if hangs {
                place.y -= (quick * at.z * 3.4).clamp(0.0, DEEP);
            }
            // Spray froze along the crest, too thin to stand on.
            let crest = 1.0 - ((at.x - (lip.x - 1.5)) / 4.0).abs();
            if crest > 0.0 && at.y > lip.z - 3.0 {
                place.y += crest * (0.6 + 1.8 * quick.max(0.0) + 1.4 * wide).clamp(0.0, SPRAY);
            }
            place.y = -1.5 + (place.y + 1.5) * sinks;
            let hollow = if at.x > wall.y - 4.0 && at.y < lip.y { ((lip.y - at.y) / lip.y).clamp(0.0, 1.0) } else { 1.0 };
            let sheltered = ((lip.x - wall.y) / 10.0).clamp(0.0, 1.0);
            let bright = 0.45 + 0.55 * hollow.max(((at.x - wall.y) / (nose.x - wall.y).max(1.0)).clamp(0.0, 1.0) * 0.8);
            colors.push([1.0 + (bright - 1.0) * sheltered, at.z]);
            points.push(place.extend(z));
        }
    }
    let mut sheet = Sheet::new(points, |_| 0.0, |_, _| 1.0, ROWS);
    for (color, [bright, thin]) in sheet.colors.iter_mut().zip(colors) {
        *color = [bright, thin.clamp(0.0, 1.0), 0.0, 1.0];
    }
    sheet.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(mesh: &Mesh, what: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        mesh.attribute(what).and_then(|a| a.as_float3()).unwrap().iter().map(|p| Vec3::from(*p)).collect()
    }

    /// Where a stretch begins and ends, its blocks on the ground, and those that hang over.
    type Stretch = (Vec2, Vec<[Vec2; 2]>, Vec<[Vec2; 2]>);

    /// One arm of a wave and its middle, as mech-sim/src/places/frozen_sea.rs has them.
    fn blocks() -> [Stretch; 5] {
        let blocks = |all: &[[f32; 4]]| -> Vec<[Vec2; 2]> {
            all.iter().map(|[back, front, low, high]| [Vec2::new(*back, *low), Vec2::new(*front, *high)]).collect()
        };
        let stretch =
            |from: f32, to: f32, ground: &[[f32; 4]], hung: &[[f32; 4]]| (Vec2::new(from, to), blocks(ground), blocks(hung));
        [
            stretch(-75.0, -62.0, &[[-20.0, 0.0, 0.0, 9.0]], &[]),
            stretch(-62.0, -49.0, &[[-27.0, -10.0, 0.0, 9.0], [-10.0, 4.0, 0.0, 21.0]], &[]),
            stretch(-49.0, -36.0, &[[-36.0, -23.0, 0.0, 8.0], [-23.0, -10.0, 0.0, 20.0], [-10.0, 7.0, 0.0, 35.0]], &[]),
            stretch(
                -36.0,
                -21.0,
                &[[-40.0, -25.0, 0.0, 10.0], [-25.0, -10.0, 0.0, 24.0], [-10.0, 9.0, 0.0, 33.0]],
                &[[-10.0, 17.0, 33.0, 47.0]],
            ),
            stretch(
                -21.0,
                64.0,
                &[[-42.0, -26.0, 0.0, 12.0], [-26.0, -10.0, 0.0, 28.0], [-10.0, 10.0, 0.0, 38.0]],
                &[[-10.0, 20.0, 38.0, 56.0], [20.0, 28.0, 34.0, 50.0]],
            ),
        ]
    }

    fn sample(seed: u32) -> Mesh {
        wave(&blocks().map(|(reach, ground, hung)| (reach, Parts::new(&ground, &hung).unwrap())), seed)
    }

    /// A mech must land on the top it sees and stop at the wall it sees.
    #[test]
    fn a_wave_fills_its_blocks_and_hardly_stands_out_of_them() {
        let boxes: Vec<[Vec3; 2]> = blocks()
            .into_iter()
            .flat_map(|(reach, ground, hung)| {
                ground
                    .into_iter()
                    .chain(hung)
                    .map(move |[low, high]| [low.extend(reach.x), high.extend(reach.y)])
                    .collect::<Vec<_>>()
            })
            .collect();
        for seed in 0..5 {
            let points = read(&sample(seed), Mesh::ATTRIBUTE_POSITION);
            // Its foot runs out ankle deep, and what lies below the ice touches nobody. The middle ends here only for this.
            for p in points.iter().filter(|p| p.y >= 1.0 && p.z < 54.0) {
                let near = |[low, high]: &[Vec3; 2]| p.distance(p.clamp(*low, *high));
                let off = boxes.iter().map(near).fold(f32::INFINITY, f32::min);
                assert!(off <= DEEP + 1.2, "{p} stands {off} m out of its blocks");
            }
            // And over the middle of every top there is ice at its height.
            for [low, high] in &boxes {
                let middle = (low + high) / 2.0;
                let covered =
                    boxes.iter().any(|[a, b]| a.y >= high.y - 0.1 && a.x <= middle.x && b.x >= middle.x && b.y > high.y);
                let near = |p: &&Vec3| (p.x - middle.x).abs() < 4.0 && (p.z - middle.z).abs() < 2.0;
                let off = points.iter().filter(near).map(|p| (p.y - high.y).abs()).fold(f32::INFINITY, f32::min);
                assert!(covered || off < 1.5, "{off} m of nothing on the top at {middle}");
            }
        }
    }

    #[test]
    fn faces_look_outward() {
        let wave = sample(3);
        let up = |mesh: &Mesh, high: f32| {
            let (points, normals) = (read(mesh, Mesh::ATTRIBUTE_POSITION), read(mesh, Mesh::ATTRIBUTE_NORMAL));
            let top =
                points.iter().zip(normals).filter(|(p, n)| p.y > high && n.z.abs() < 0.9).map(|(_, n)| n.y).collect::<Vec<_>>();
            top.iter().sum::<f32>() / top.len() as f32
        };
        assert!(up(&wave, 55.5) > 0.6);
        assert!(up(&great_wave(900.0, 120.0, 1), 100.0) > 0.3);
    }
}
