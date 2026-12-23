//! The shapes of a glacier that is split by crevasses: its surface with the walls going down from it, the
//! plates of thin ice over some of them, what hangs under an arch, and the mountains behind it all.
//!
//! The simulation has straight edges on a grid of 5 m. The ones drawn here break this way and that by up to
//! two metres, which is less than the half of a mech that stands on one. Everything that ends at the same
//! place on the grid breaks the same way there, so a plate fits the hole it lies in.

use crate::{fx::Dice, ice::Facets};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// The side of a square of the grid that the ground is drawn in, and what its edges are broken at.
const SQUARE: i32 = 10;
const STEP: i32 = 5;

/// Three numbers from -1 to 1 for a place on the grid, the same wherever it is asked for.
fn chance(x: i32, y: i32, z: i32) -> Vec3 {
    let mut dice = Dice(
        (x as u32).wrapping_mul(0x8DA6_B343) ^ (y as u32).wrapping_mul(0xD816_3841) ^ (z as u32).wrapping_mul(0xCB1A_B31F) | 1,
    );
    dice.unit();
    Vec3::new(dice.spread(1.0), dice.spread(1.0), dice.spread(1.0))
}

/// How far a broken edge is off the grid at a place on it.
fn broken(x: i32, z: i32) -> Vec3 {
    (chance(x, 0, z) * Vec3::new(1.7, 0.0, 1.7)).with_y(0.0)
}

/// Which squares are firm ground.
struct Ground {
    /// Squares from the middle to each edge.
    half: i32,
    firm: Vec<bool>,
}

impl Ground {
    fn new(half: f32, blocks: &[(Vec3, Vec3)]) -> Self {
        let half = (half / SQUARE as f32).round() as i32;
        let middle = |square: i32| (square * SQUARE + SQUARE / 2) as f32;
        let across = -half..half;
        let squares = across.clone().flat_map(|z| across.clone().map(move |x| Vec2::new(middle(x), middle(z))));
        let covers = |at: Vec2| blocks.iter().any(|(min, max)| at.x > min.x && at.x < max.x && at.y > min.z && at.y < max.z);
        Self { half, firm: squares.map(covers).collect() }
    }

    /// Past the edge it is firm, which closes a crevasse that goes on that far.
    fn firm(&self, x: i32, z: i32) -> bool {
        let inside = |at: i32| (-self.half..self.half).contains(&at);
        !inside(x) || !inside(z) || self.firm[((z + self.half) * self.half * 2 + x + self.half) as usize]
    }
}

/// The heights at which a wall's face changes, and how much light gets there.
const ROWS: [(f32, f32); 7] = [(0.0, 1.0), (0.07, 0.96), (0.2, 0.86), (0.38, 0.74), (0.58, 0.62), (0.8, 0.52), (1.0, 0.42)];

/// The ground of a glacier `half` across its half. `blocks` are the least and greatest corners of the firm
/// parts of it, which go down to `floor`.
pub fn surface(half: f32, floor: f32, blocks: &[(Vec3, Vec3)]) -> Mesh {
    let ground = Ground::new(half, blocks);
    let mut out = Facets::default();
    // Along a side of a square: its start, its way, and the square beyond it. Turning so that the ground is on the left.
    let sides = [((0, 1), (1, 0), (0, 1)), ((1, 1), (0, -1), (1, 0)), ((1, 0), (-1, 0), (0, -1)), ((0, 0), (0, 1), (-1, 0))];
    let across = -ground.half..ground.half;
    for (x, z) in across.clone().flat_map(|z| across.clone().map(move |x| (x, z))) {
        let firm = ground.firm(x, z);
        let place = |at: (i32, i32)| (at.0 * STEP, at.1 * STEP);
        let on_rim = |x: i32, z: i32| {
            // The squares that meet there, for a corner or for the middle of a side.
            let near = |at: i32| [(at - 1).div_euclid(SQUARE), at.div_euclid(SQUARE)];
            let all = near(x).into_iter().flat_map(|x| near(z).map(|z| ground.firm(x, z)));
            let firm = all.filter(|firm| *firm).count();
            firm != 0 && firm != 4
        };
        let high = if firm { 0.0 } else { floor };
        let mut round = Vec::new();
        for ((sx, sz), (wx, wz), (bx, bz)) in sides {
            let rim = firm != ground.firm(x + bx, z + bz);
            for half in 0..if rim { 2 } else { 1 } {
                let (gx, gz) = place((x * 2 + sx * 2 + wx * half, z * 2 + sz * 2 + wz * half));
                let off = if on_rim(gx, gz) { broken(gx, gz) } else { Vec3::ZERO };
                round.push(Vec3::new(gx as f32, high, gz as f32) + off * if firm { 1.0 } else { 0.0 });
                if firm && rim {
                    let (nx, nz) = (gx + wx * STEP, gz + wz * STEP);
                    let way = Vec3::new(bx as f32, 0.0, bz as f32);
                    wall(&mut out, [(gx, gz), (nx, nz)], way, floor);
                }
            }
        }
        let middle = Vec3::new((x * SQUARE + STEP) as f32, high, (z * SQUARE + STEP) as f32);
        let shade = if firm { 1.0 } else { 0.42 };
        if round.len() == 4 {
            out.quad([round[0], round[1], round[2], round[3]], [shade; 4]);
        } else {
            for (index, &corner) in round.iter().enumerate() {
                out.triangle([corner, round[(index + 1) % round.len()], middle], shade);
            }
        }
    }
    out.mesh()
}

/// Five metres of a crevasse's wall, from one place on the grid to the next, with icicles under some of its
/// edge. `out` is the way it faces.
fn wall(to: &mut Facets, ends: [(i32, i32); 2], out: Vec3, floor: f32) {
    let place = |(x, z): (i32, i32), row: usize| {
        let (down, light) = ROWS[row];
        let top = Vec3::new(x as f32, 0.0, z as f32) + broken(x, z);
        // The bottom stays on the grid, where the floor meets it.
        let rough = chance(x, row as i32, z) * Vec3::new(2.4, 1.6, 2.4);
        let at = match row {
            0 => top,
            _ if row == ROWS.len() - 1 => Vec3::new(x as f32, floor, z as f32),
            _ => top.lerp(Vec3::new(x as f32, 0.0, z as f32), 0.5) + Vec3::Y * floor * down + rough,
        };
        (at, light)
    };
    for row in 0..ROWS.len() - 1 {
        let corners = [place(ends[0], row + 1), place(ends[1], row + 1), place(ends[1], row), place(ends[0], row)];
        to.quad(corners.map(|corner| corner.0), corners.map(|corner| corner.1));
    }
    let [(x, z), next] = ends;
    let mut dice = Dice((x as u32).wrapping_mul(0x9E37_79B9) ^ (z as u32).wrapping_mul(0x85EB_CA6B) | 1);
    if dice.unit() < 0.42 {
        let (from, on) = (place((x, z), 0).0, place(next, 0).0);
        for _ in 0..1 + (dice.unit() * 3.0) as usize {
            let foot = from.lerp(on, dice.unit()) - out * 0.5 - Vec3::Y * 0.2;
            let long = 2.0 + dice.unit().powi(2) * 13.0;
            icicle(to, foot, long, &mut dice);
        }
    }
}

fn icicle(to: &mut Facets, foot: Vec3, long: f32, dice: &mut Dice) {
    let tip = foot - Vec3::Y * long + Vec3::new(dice.spread(0.04), 0.0, dice.spread(0.04)) * long;
    to.splinter(foot, tip, 0.5 + long * 0.11, dice);
}

/// A plate of thin ice of this size. `at` is the middle of its underside, which is the mesh's own origin.
pub fn plate(size: Vec3, at: Vec3) -> Mesh {
    let mut out = Facets::default();
    let (x0, z0) = ((at.x - size.x / 2.0).round() as i32, (at.z - size.z / 2.0).round() as i32);
    let (nx, nz) = ((size.x / STEP as f32).round() as i32, (size.z / STEP as f32).round() as i32);
    let corner = |i: i32, k: i32, y: f32| {
        let (x, z) = (x0 + i * STEP, z0 + k * STEP);
        let edge = i == 0 || k == 0 || i == nx || k == nz;
        // A little smaller than its hole, so that its outline shows.
        let inward = Vec3::new(x as f32 - at.x, 0.0, z as f32 - at.z) / size * -0.5;
        let off = if edge { broken(x, z) + inward } else { chance(x, 7, z) * Vec3::new(1.0, 0.12, 1.0) };
        Vec3::new(x as f32 - at.x, y, z as f32 - at.z) + off
    };
    let (low, high) = (0.4, size.y - 0.2);
    for (i, k) in (0..nx).flat_map(|i| (0..nz).map(move |k| (i, k))) {
        let round = [(i, k), (i, k + 1), (i + 1, k + 1), (i + 1, k)];
        out.quad(round.map(|(i, k)| corner(i, k, high)), [1.0; 4]);
        let under = [round[3], round[2], round[1], round[0]];
        out.quad(under.map(|(i, k)| corner(i, k, low)), [0.7; 4]);
    }
    let along = (0..nx).flat_map(|i| [((i, nz), (i + 1, nz)), ((i + 1, 0), (i, 0))]);
    let down = (0..nz).flat_map(|k| [((nx, k + 1), (nx, k)), ((0, k), (0, k + 1))]);
    for (a, b) in along.chain(down) {
        out.quad(
            [corner(a.0, a.1, low), corner(b.0, b.1, low), corner(b.0, b.1, high), corner(a.0, a.1, high)],
            [0.7, 0.7, 1.0, 1.0],
        );
    }
    out.mesh()
}

/// The underside of a block that hangs in the air, `size` seen from above, with icicles. Its origin is the middle
/// of the block's foot.
pub fn vault(size: Vec3, seed: u32) -> Mesh {
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9) | 1);
    let mut out = Facets::default();
    let half = Vec2::new(size.x, size.z) / 2.0 - 1.5;
    let count = (half * 2.0 / 7.0).round().max(Vec2::ONE).as_uvec2();
    let rows: Vec<Vec<Vec3>> = (0..=count.y)
        .map(|k| {
            let at = |i: u32| {
                let share = Vec2::new(i as f32 / count.x as f32, k as f32 / count.y as f32) * 2.0 - 1.0;
                let edge = i == 0 || k == 0 || i == count.x || k == count.y;
                let off = if edge { Vec3::Y * 0.6 } else { Vec3::new(dice.spread(1.8), -dice.unit() * 2.4, dice.spread(1.8)) };
                Vec3::new(share.x * half.x, 0.0, share.y * half.y) + off
            };
            (0..=count.x).map(at).collect()
        })
        .collect();
    for pair in rows.windows(2) {
        for i in 0..pair[0].len() - 1 {
            out.quad([pair[0][i], pair[0][i + 1], pair[1][i + 1], pair[1][i]], [0.6; 4]);
        }
    }
    for _ in 0..(size.x * size.z / 45.0) as usize {
        let foot = Vec3::new(dice.spread(half.x - 1.0), 0.0, dice.spread(half.y - 1.0));
        let long = 2.0 + dice.unit().powi(3) * 19.0;
        icicle(&mut out, foot, long, &mut dice);
    }
    out.mesh()
}

/// A ring of mountains round the glacier, from `near` to `far` away. Smooth, since they are far off.
pub fn mountains(near: f32, far: f32) -> Mesh {
    const ROUND: usize = 420;
    const OUT: usize = 46;
    let at = |step: usize, ring: usize| {
        let (sin, cos) = (step as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
        let share = ring as f32 / (OUT - 1) as f32;
        let away = near * (far / near).powf(share);
        let place = Vec2::new(cos, sin) * away;
        // Nothing where they begin, highest two thirds of the way out, and lower behind that.
        let rise = smooth(0.0, 0.62, share) * (1.0 - 0.55 * smooth(0.7, 1.0, share));
        // The glacier comes down between them, straight ahead of both sides.
        let gate = 1.0 - 0.86 * (-(place.x / (900.0 + away * 0.16)).powi(2)).exp();
        let high = ridges(place / 3_100.0) * 3_000.0 * rise * gate;
        Vec3::new(place.x, high - 60.0 - away * away / 840_000.0, place.y)
    };
    let mut points = Vec::with_capacity(ROUND * OUT);
    let mut normals = Vec::with_capacity(ROUND * OUT);
    for ring in 0..OUT {
        for step in 0..ROUND {
            points.push(at(step, ring));
            let (a, b) = (at(step, ring.saturating_sub(1)), at(step, (ring + 1).min(OUT - 1)));
            let (c, d) = (at((step + ROUND - 1) % ROUND, ring), at((step + 1) % ROUND, ring));
            normals.push((d - c).cross(b - a).normalize_or(Vec3::Y));
        }
    }
    let mut indices = Vec::new();
    for (ring, step) in (0..OUT - 1).flat_map(|ring| (0..ROUND).map(move |step| (ring, step))) {
        let next = (step + 1) % ROUND;
        let [a, b, c, d] = [ring * ROUND + step, ring * ROUND + next, (ring + 1) * ROUND + next, (ring + 1) * ROUND + step];
        indices.extend([a, b, c, a, c, d].map(|index| index as u32));
    }
    let count = points.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0_f32; 4]; count])
        .with_inserted_indices(Indices::U32(indices))
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A height from 0 to about 1 with sharp crests, that repeats nowhere near.
pub(crate) fn ridges(at: Vec2) -> f32 {
    let noise = |p: Vec2| {
        let (cell, f) = (p.floor(), p - p.floor());
        let u = f * f * (3.0 - 2.0 * f);
        let value = |x: f32, z: f32| chance((cell.x + x) as i32, 91, (cell.y + z) as i32).x;
        value(0.0, 0.0).lerp(value(1.0, 0.0), u.x).lerp(value(0.0, 1.0).lerp(value(1.0, 1.0), u.x), u.y)
    };
    // Bent out of line, or crests stand in rows.
    let at = at + Vec2::new(noise(at * 1.3 + 9.4), noise(at * 1.3 + 31.7)) * 0.4;
    let (mut sum, mut size, mut place, mut weight) = (0.0, 0.52, at + 40.0, 1.0);
    for _ in 0..6 {
        let crest = (1.0 - noise(place).abs() * 1.5).max(0.0).powi(2) * weight;
        sum += crest * size;
        // Small crests stand on large ones and not in the valleys.
        weight = (crest * 1.7).min(1.0);
        size *= 0.5;
        place = Vec2::new(place.x * 1.7 - place.y * 1.1, place.x * 1.1 + place.y * 1.7) + 7.3;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corners(mesh: &Mesh) -> Vec<[Vec3; 3]> {
        let values = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).expect("it has positions");
        values.chunks(3).map(|three| [0, 1, 2].map(|i| Vec3::from(three[i]))).collect()
    }

    /// Firm all round a hole 20 m by 30 m in the middle.
    fn holed() -> Vec<(Vec3, Vec3)> {
        let block = |x0: f32, x1: f32, z0: f32, z1: f32| (Vec3::new(x0, -56.0, z0), Vec3::new(x1, 0.0, z1));
        vec![
            block(-50.0, -10.0, -50.0, 50.0),
            block(10.0, 50.0, -50.0, 50.0),
            block(-10.0, 10.0, -50.0, -20.0),
            block(-10.0, 10.0, 10.0, 50.0),
        ]
    }

    #[test]
    fn the_ground_is_closed_and_faces_up_and_into_the_hole() {
        let mesh = surface(50.0, -56.0, &holed());
        let mut top = 0.0;
        for [a, b, c] in corners(&mesh) {
            let across = (b - a).cross(c - a);
            if a.y == 0.0 && b.y == 0.0 && c.y == 0.0 {
                assert!(across.y >= 0.0);
                top += across.y / 2.0;
            }
        }
        // The edge is broken both ways, so what is firm is nearly as large as it was.
        assert!((top - (10_000.0 - 600.0)).abs() < 60.0, "{top} square metres");
    }

    #[test]
    fn a_plate_fits_the_hole_it_lies_in() {
        let (size, at) = (Vec3::new(20.0, 3.0, 30.0), Vec3::new(0.0, -3.0, -5.0));
        let plate = corners(&plate(size, at));
        let reach = |pick: fn(Vec3) -> f32| plate.iter().flatten().map(|p| pick(*p).abs()).fold(0.0, f32::max);
        assert!(reach(|p| p.x) < 11.8 && reach(|p| p.z) < 16.8);
        let up: f32 = plate.iter().map(|[a, b, c]| (*b - *a).cross(*c - *a).y.max(0.0) / 2.0).sum();
        assert!((up - 600.0).abs() < 60.0, "{up} square metres");
        assert!(plate.iter().flatten().all(|p| p.y <= size.y && p.y >= 0.0), "a mech stands on the top of its box");
    }

    #[test]
    fn mountains_stand_clear_of_the_glacier() {
        let mesh = mountains(2_400.0, 16_000.0);
        let all = corners(&mesh);
        assert!(all.iter().flatten().all(|p| p.xz().length() > 2_300.0));
        let highest = all.iter().flatten().map(|p| p.y).fold(0.0, f32::max);
        assert!((900.0..3_400.0).contains(&highest), "{highest}");
    }
}
