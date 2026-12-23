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

    /// Closes an end with flat faces. `ring` is the outline there, and `out` the way it faces.
    fn close(&mut self, ring: &[Vec3], out: Vec3) {
        let first = self.points.len() as u32;
        for point in ring {
            self.points.push(*point);
            self.normals.push(out);
            self.uvs.push(Vec2::new(point.x, point.y));
            self.colors.push([0.85, 0.25, 0.0, 1.0]);
        }
        let flat: Vec<Vec2> = ring.iter().map(|p| Vec2::new(p.x, p.y)).collect();
        for [a, b, c] in ears(&flat) {
            let turned = out.z * (flat[b] - flat[a]).perp_dot(flat[c] - flat[a]) < 0.0;
            let [b, c] = if turned { [c, b] } else { [b, c] };
            self.indices.extend([a, b, c].map(|corner| first + corner as u32));
        }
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

/// Cuts a flat shape with one edge, which may be hollow in places, into triangles.
fn ears(shape: &[Vec2]) -> Vec<[usize; 3]> {
    let area: f32 = (0..shape.len()).map(|i| shape[i].perp_dot(shape[(i + 1) % shape.len()])).sum();
    let mut left: Vec<usize> = (0..shape.len()).collect();
    let mut cut = Vec::new();
    while left.len() > 3 {
        let count = left.len();
        let ear = (0..count).find(|&i| {
            let [a, b, c] = [left[(i + count - 1) % count], left[i], left[(i + 1) % count]];
            let turn = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a) * area.signum();
            let [pa, pb, pc] = [shape[a], shape[b], shape[c]];
            let holds = |p: Vec2| turn(pa, pb, p) >= 0.0 && turn(pb, pc, p) >= 0.0 && turn(pc, pa, p) >= 0.0;
            turn(pa, pb, pc) > 0.0 && !left.iter().any(|&i| ![a, b, c].contains(&i) && holds(shape[i]))
        });
        // What is left without one has no area worth covering.
        let ear = ear.unwrap_or(0);
        cut.push([left[(ear + count - 1) % count], left[ear], left[(ear + 1) % count]]);
        left.remove(ear);
    }
    cut.push([left[0], left[1], left[2]]);
    cut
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

/// Where the parts of a wave to fight round begin and end, seen from the side: how far back its step,
/// wall and lip reach (x), how far to the front (y) and how high (z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parts {
    pub step: Vec3,
    pub wall: Vec3,
    pub lip: Vec3,
    /// The underside of the lip.
    pub under: f32,
}

/// The most that the ice lies inside its blocks, or that an icicle hangs out of them.
pub const DEEP: f32 = 3.0;

/// How high the spray on its crest stands.
pub const SPRAY: f32 = 5.0;

/// A wave that fills three blocks, `long` from end to end. It runs along z and breaks toward +x.
pub fn wave(parts: &Parts, long: f32, seed: u32) -> Mesh {
    let Parts { step, wall, lip, under } = *parts;
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9) | 1);
    // Tops are level, because a mech stands on them.
    let outline: Vec<[f32; 3]> = vec![
        [step.x, -1.0, 0.05],
        [step.x + 0.4, step.z * 0.5, 0.05],
        [step.x + 1.6, step.z - 1.2, 0.1],
        [step.x + 3.0, step.z, 0.12],
        [wall.x - 1.5, step.z, 0.12],
        [wall.x + 0.6, step.z + 2.0, 0.12],
        [wall.x + 0.6, under, 0.2],
        [lip.x + 0.8, lip.z - 3.5, 0.3],
        [lip.x + 2.6, lip.z, 0.4],
        [lip.y - 8.0, lip.z, 0.62],
        [lip.y - 3.0, lip.z - 0.8, 0.85],
        [lip.y - 0.4, lip.z - 5.0, 1.0],
        [lip.y - 0.9, under + 7.0, 1.0],
        [lip.y - 3.2, under + 1.2, 0.95],
        [lip.y - 8.0, under + 1.4, 0.7],
        [wall.y + 5.0, under + 1.0, 0.4],
        [wall.y + 0.4, under - 4.0, 0.25],
        [wall.y - 1.4, under * 0.55, 0.18],
        [wall.y - 0.8, under * 0.2, 0.12],
        [wall.y + 0.8, 1.2, 0.08],
        [wall.y + 2.4, -1.0, 0.05],
    ];
    // Each stretch is cut into pieces a few meters long, so that ribs and light have something to hold on to.
    let mut fine = vec![Vec3::from(outline[0])];
    for pair in outline.windows(2) {
        let (from, to) = (Vec3::from(pair[0]), Vec3::from(pair[1]));
        let count = ((from.xy().distance(to.xy()) / 5.0).ceil() as usize).max(1);
        fine.extend((1..=count).map(|i| from.lerp(to, i as f32 / count as f32)));
    }
    let rows = fine.len();
    let sways: Vec<Sway> = (0..3).map(|_| Sway::new(&mut dice)).collect();
    let steps = (long / 3.5).round() as usize;
    let mut points = Vec::with_capacity((steps + 1) * rows);
    for step_along in 0..=steps {
        let z = (step_along as f32 / steps as f32 - 0.5) * long;
        let (slow, quick) = (sways[0].at(z * 0.09), sways[1].at(step_along as f32 * 0.9));
        for at in &fine {
            let level = (at.y - lip.z).abs() < 0.01 || (at.y - step.z).abs() < 0.01;
            let front = at.x > wall.y && at.y > under - 1.0;
            let mut place = at.xy();
            if !level {
                // Ribs, and the slow bend of water.
                let inward = if at.x > (wall.x + wall.y) / 2.0 { -1.0 } else { 1.0 };
                place.x += inward * (0.9 + 0.6 * slow + 0.45 * quick).clamp(0.0, 2.0);
            }
            if front && at.y < under + 3.0 {
                place.y -= (quick * at.z * 3.4).max(0.0).min(DEEP);
            }
            // Spray froze along the crest, too thin to stand on.
            let crest = 1.0 - ((at.x - (lip.y - 3.0)) / 4.5).abs();
            if crest > 0.0 && at.y > lip.z - 1.0 {
                place.y += crest * (1.2 + 2.2 * quick.max(0.0) + 1.8 * sways[2].at(z * 0.31)).clamp(0.0, SPRAY);
            }
            // The ends are broken off unevenly.
            let edge =
                if step_along == 0 || step_along == steps { DEEP * sways[2].at(at.y * 0.2 + at.x * 0.13).abs() } else { 0.0 };
            points.push(place.extend(z - z.signum() * edge));
        }
    }
    let ends = [points[..rows].to_vec(), points[points.len() - rows..].to_vec()];
    let shade = |p: Vec3, _: usize| {
        let sheltered = if p.x > wall.x + 4.0 && p.y < under + 1.6 { ((under - p.y) / under).clamp(0.0, 1.0) } else { 1.0 };
        0.45 + 0.55 * sheltered.max(((p.x - wall.y) / (lip.y - wall.y)).clamp(0.0, 1.0) * 0.8)
    };
    let mut sheet = Sheet::new(points, |row| fine[row].z, shade, rows);
    sheet.close(&ends[0], Vec3::NEG_Z);
    sheet.close(&ends[1], Vec3::Z);
    sheet.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(mesh: &Mesh, what: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        mesh.attribute(what).and_then(|a| a.as_float3()).unwrap().iter().map(|p| Vec3::from(*p)).collect()
    }

    const PARTS: Parts = Parts {
        step: Vec3::new(-30.0, -10.0, 20.0),
        wall: Vec3::new(-10.0, 10.0, 36.0),
        lip: Vec3::new(-10.0, 28.0, 56.0),
        under: 36.0,
    };

    /// A mech must land on the top it sees and stop at the wall it sees.
    #[test]
    fn a_wave_fills_its_blocks_and_hardly_stands_out_of_them() {
        let boxes = [(PARTS.step, 0.0), (PARTS.wall, 0.0), (PARTS.lip, PARTS.under)];
        for seed in 0..5 {
            let mesh = wave(&PARTS, 110.0, seed);
            for p in read(&mesh, Mesh::ATTRIBUTE_POSITION) {
                let outside =
                    boxes.map(|(part, low)| {
                        p.xy().distance(p.xy().clamp(
                            Vec2::new(part.x, low),
                            Vec2::new(part.y, part.z + if p.x > part.y - 8.0 { SPRAY } else { 0.0 }),
                        ))
                    });
                let off = outside.into_iter().fold(f32::INFINITY, f32::min);
                assert!(off <= DEEP && p.z.abs() <= 55.0, "{p} stands {off} m out of its blocks");
            }
        }
    }

    #[test]
    fn faces_look_outward() {
        let wave = wave(&PARTS, 110.0, 3);
        let up = |mesh: &Mesh, high: f32| {
            let (points, normals) = (read(mesh, Mesh::ATTRIBUTE_POSITION), read(mesh, Mesh::ATTRIBUTE_NORMAL));
            let top =
                points.iter().zip(normals).filter(|(p, n)| p.y > high && n.z.abs() < 0.9).map(|(_, n)| n.y).collect::<Vec<_>>();
            top.iter().sum::<f32>() / top.len() as f32
        };
        assert!(up(&wave, 55.9) > 0.6);
        assert!(up(&great_wave(900.0, 120.0, 1), 100.0) > 0.3);
    }

    #[test]
    fn ears_cover_a_hollow_shape() {
        let shape =
            [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [3.0, 4.0], [3.0, 1.0], [1.0, 1.0], [1.0, 4.0], [0.0, 4.0]].map(Vec2::from);
        let area: f32 = ears(&shape).iter().map(|[a, b, c]| (shape[*b] - shape[*a]).perp_dot(shape[*c] - shape[*a]) / 2.0).sum();
        assert!((area - 10.0).abs() < 1e-4, "{area}");
    }
}
