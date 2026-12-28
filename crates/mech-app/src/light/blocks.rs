//! Light mechs in plain blocks, for the plain look. They have the joints of the models.

use super::{ANKLE, Build, FAN, HIPS, LANCE, PIECES, REACH, SHIELD, slot};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use mech_art::light_mechs::corners;
use mech_art::surfaces::{Livery, RIVAL};
use mech_sim::TroopKind;
use std::f32::consts::TAU;

/// Triangles as they are put together: flat plates with their own colors.
#[derive(Default)]
pub struct Plates {
    at: Vec<Vec3>,
    colors: Vec<Vec3>,
}

/// How much is cut off the edges of a block, in metres.
const CUT: f32 = 0.16;

impl Plates {
    fn face(&mut self, corners: &[Vec3], middle: Vec3, color: Vec3) {
        for index in 1..corners.len() - 1 {
            let [a, mut b, mut c] = [corners[0], corners[index], corners[index + 1]];
            let out = (b - a).cross(c - a);
            if out.length_squared() < 1e-8 {
                continue;
            }
            // Always the outside in front.
            if out.dot((a + b + c) / 3.0 - middle) < 0.0 {
                std::mem::swap(&mut b, &mut c);
            }
            self.at.extend([a, b, c]);
            self.colors.extend([color; 3]);
        }
    }

    /// A block with its edges cut off. Its top is `top` times as large as its foot, and moved back by `back`.
    fn block(&mut self, middle: Vec3, size: Vec3, top: Vec2, back: f32, color: Vec3) {
        let half = size / 2.0;
        let cut = CUT.min(half.min_element() * 0.5);
        // Each corner of the block becomes three, one on each of its faces.
        let place = |corner: Vec3, along: usize| {
            let mut at = corner * (half - cut);
            at[along] = corner[along] * half[along];
            let high = (at.y / half.y + 1.0) / 2.0;
            let shrunk = Vec2::ONE.lerp(top, high);
            middle + Vec3::new(at.x * shrunk.x, at.y, at.z * shrunk.y + back * high)
        };
        let sign = |bit: usize| if bit == 0 { -1.0 } else { 1.0 };
        for axis in 0..3 {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let corner = |a: f32, b: f32, c: f32| {
                let mut corner = Vec3::ZERO;
                (corner[axis], corner[u], corner[v]) = (a, b, c);
                corner
            };
            for side in [-1.0, 1.0] {
                let around = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
                self.face(&around.map(|(b, c)| place(corner(side, b, c), axis)), middle, color);
                // The strip between this face and the next, along `v`.
                for other in [-1.0, 1.0] {
                    let (low, high) = (corner(side, other, -1.0), corner(side, other, 1.0));
                    self.face(&[place(low, axis), place(high, axis), place(high, u), place(low, u)], middle, color * 1.12);
                }
            }
        }
        for corner in 0..8 {
            let corner = Vec3::new(sign(corner & 1), sign(corner & 2), sign(corner & 4));
            self.face(&[0, 1, 2].map(|axis| place(corner, axis)), middle, color * 1.12);
        }
    }

    /// Seen from a joint that is here instead.
    fn from(mut self, joint: Vec3) -> Self {
        self.at.iter_mut().for_each(|at| *at -= joint);
        self
    }

    /// A round bar along z, from its back end to its front one.
    fn bar(&mut self, back: Vec3, front: Vec3, thick: [f32; 2], color: Vec3) {
        const SIDES: usize = 10;
        let ring = |at: Vec3, radius: f32| -> [Vec3; SIDES] {
            std::array::from_fn(|side| {
                let angle = side as f32 / SIDES as f32 * TAU;
                at + Vec3::new(angle.cos(), angle.sin(), 0.0) * radius
            })
        };
        let (a, b, middle) = (ring(back, thick[0]), ring(front, thick[1]), (back + front) / 2.0);
        for side in 0..SIDES {
            let next = (side + 1) % SIDES;
            self.face(&[a[side], a[next], b[next], b[side]], middle, color);
        }
        self.face(&a, middle, color * 0.7);
        self.face(&b, middle, color * 0.35);
    }

    pub fn mesh(self) -> Mesh {
        let normals = self.at.as_chunks::<3>().0.iter().flat_map(|[a, b, c]| [(b - a).cross(c - a).normalize_or(Vec3::Y); 3]);
        let normals: Vec<Vec3> = normals.collect();
        let (low, high) = self.at.iter().fold((f32::MAX, f32::MIN), |(low, high), at| (low.min(at.y), high.max(at.y)));
        // Darker toward the ground, where dust and shade gather.
        let shaded = self.at.iter().zip(&self.colors).map(|(at, color)| {
            let up = (at.y - low) / (high - low).max(0.1);
            (*color * (0.55 + 0.45 * up)).extend(1.0)
        });
        let colors: Vec<Vec4> = shaded.collect();
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
    }
}

/// Bare metal between the plates.
const STEEL: Vec3 = Vec3::new(0.075, 0.078, 0.084);
const SAME: Vec2 = Vec2::ONE;

/// All that one is made of: where each piece belongs, and whether it glows.
pub fn pieces(kind: TroopKind, paint: &Livery) -> Vec<(usize, bool, Plates)> {
    let [hull, eyes] = if super::has_models(kind) { [hull(kind, paint), eyes()] } else { upright(kind, paint) };
    let mut pieces = vec![(slot::HULL, false, hull), (slot::HULL, true, eyes), (slot::GUN, false, gun(kind, paint))];
    if kind == TroopKind::Lancer {
        pieces.push((slot::SHIELD, false, shield(paint)));
    }
    for leg in [0, 1] {
        pieces.push((slot::THIGHS + leg, false, thigh(paint)));
        pieces.push((slot::SHINS + leg, false, shin(paint)));
        pieces.push((slot::FEET + leg, false, foot()));
    }
    pieces
}

pub fn build(kind: TroopKind) -> Build {
    let (mut boxes, mut outer): (_, [Vec<Vec3>; PIECES]) = ([None; PIECES], default());
    for (slot, _, plates) in pieces(kind, &RIVAL).into_iter().filter(|(_, lit, _)| !lit) {
        let ends = |from: Vec3, of: fn(Vec3, Vec3) -> Vec3| plates.at.iter().copied().fold(from, of);
        boxes[slot] = Some((ends(Vec3::MAX, Vec3::min), ends(Vec3::MIN, Vec3::max)));
        outer[slot] = corners(&plates.at);
    }
    let (joint, reach, apart, scale) = match kind {
        TroopKind::Lancer => (LANCE, REACH, 0.0, 1.0),
        TroopKind::Rocketeer => (FAN, REACH, 0.0, 1.0),
        _ => {
            // Where the simulation has the ends of its guns.
            let scale = scale(kind);
            let end = muzzle(kind) / scale;
            let joint = if kind == TroopKind::Stoker { end.with_x(0.0) } else { end };
            (joint.with_z(-0.4), -end.z - 0.4, if kind == TroopKind::Stoker { end.x } else { 0.0 }, scale)
        }
    };
    Build { kind, shape: None, joint, reach, apart, scale, boxes, corners: outer }
}

/// How much larger one is than its blocks.
fn scale(kind: TroopKind) -> f32 {
    match kind {
        TroopKind::Stoker | TroopKind::Grouper => 1.24,
        TroopKind::Skate | TroopKind::Garfish => 1.05,
        _ => 1.14,
    }
}

/// The end of its right gun, as `Troop::muzzle` has it.
fn muzzle(kind: TroopKind) -> Vec3 {
    match kind {
        TroopKind::Drummer => Vec3::new(1.8, 6.6, -6.0),
        TroopKind::Stoker => Vec3::new(3.0, 11.6, -5.0),
        TroopKind::Skate => Vec3::new(0.5, 6.0, -6.0),
        TroopKind::Garfish => Vec3::new(1.8, 8.6, -10.0),
        TroopKind::Grouper => Vec3::new(1.1, 8.4, -10.0),
        TroopKind::Lancer | TroopKind::Rocketeer => LANCE.with_z(-REACH),
    }
}

// The hull and what hangs from it are built from the hips, and then seen from their own joints.

/// It has no head, which tells it from a full mech from afar.
fn hull(kind: TroopKind, paint: &Livery) -> Plates {
    let v = Vec3::new;
    let mut plates = Plates::default();
    // The turning ring and the engine block.
    plates.block(v(0.0, 0.1, 0.0), v(3.0, 1.0, 2.2), v2(0.8, 0.9), 0.0, STEEL);
    plates.block(v(0.0, 2.0, 1.7), v(2.7, 2.3, 1.7), v2(0.85, 0.8), -0.1, STEEL);
    // A wedge of armor, low and wide, with a brow over the eyes.
    plates.block(v(0.0, 1.5, -0.3), v(3.9, 1.9, 3.9), v2(1.0, 0.86), 0.2, paint.armor * 1.5);
    plates.block(v(0.0, 3.2, 0.1), v(3.9, 1.5, 3.4), v2(0.62, 0.55), 0.5, paint.armor * 1.5);
    plates.block(v(0.0, 2.72, -1.75), v(3.0, 0.36, 0.9), v2(0.92, 0.7), 0.1, paint.accent);
    plates.block(v(-2.35, 2.0, 0.1), v(1.0, 1.4, 1.6), SAME, 0.0, STEEL);
    plates.block(v(2.35, 2.0, 0.1), v(1.0, 1.4, 1.6), SAME, 0.0, STEEL);
    if kind == TroopKind::Rocketeer {
        plates.block(v(0.0, 4.0, 1.0), v(2.0, 1.2, 1.6), SAME, 0.0, STEEL);
    }
    plates
}

/// A body with a head and two arms, for those that have no models yet, and the slit that it sees through.
fn upright(kind: TroopKind, paint: &Livery) -> [Plates; 2] {
    let v = Vec3::new;
    let (mut plates, mut eyes) = (Plates::default(), Plates::default());
    let (armor, dark) = (paint.armor * 1.5, paint.accent * 1.5);
    let wide = match kind {
        TroopKind::Stoker => 4.0,
        TroopKind::Grouper => 3.6,
        TroopKind::Drummer => 3.0,
        _ => 2.4,
    };
    plates.block(v(0.0, 0.1, 0.0), v(2.7, 1.0, 1.8), v2(0.8, 0.9), 0.0, STEEL);
    plates.block(v(0.0, 0.95, 0.0), v(1.6, 1.0, 1.3), SAME, 0.0, STEEL);
    plates.block(v(0.0, 2.6, 0.0), v(wide * 0.85, 2.6, 2.1), v2(1.2, 1.1), 0.0, armor);
    plates.block(v(0.0, 2.8, -1.15), v(wide * 0.5, 1.4, 0.4), v2(1.3, 1.0), 0.0, dark);
    plates.block(v(0.0, 4.65, -0.1), v(1.3, 1.1, 1.4), v2(0.8, 0.8), 0.0, armor);
    plates.block(v(0.0, 4.35, -0.75), v(1.0, 0.5, 0.4), SAME, 0.0, paint.bone);
    eyes.block(v(0.0, 4.75, -0.78), v(1.05, 0.22, 0.3), SAME, 0.0, Vec3::ONE);
    for side in [-1.0, 1.0] {
        let out = wide / 2.0 + 0.55;
        plates.block(v(out * side, 3.35, 0.0), v(1.3, 1.3, 1.7), v2(0.8, 0.8), 0.0, dark);
        plates.block(v((out + 0.1) * side, 2.2, 0.15), v(0.7, 1.5, 0.8), SAME, 0.0, STEEL);
        // A Stoker lets its arms hang, and everybody else holds a gun.
        let hand = if kind == TroopKind::Stoker { v((out + 0.2) * side, 0.7, -0.3) } else { v(out * 0.8 * side, 1.5, -1.0) };
        let size = if kind == TroopKind::Stoker { v(1.3, 2.2, 1.4) } else { v(0.9, 0.9, 2.2) };
        plates.block(hand, size, SAME, 0.0, armor);
    }
    match kind {
        TroopKind::Drummer => {
            // The drum, on edge across its back.
            plates.block(v(0.0, 3.9, 2.1), v(1.7, 4.4, 2.6), SAME, 0.0, armor);
            plates.block(v(0.0, 3.9, 2.1), v(1.6, 2.6, 4.4), SAME, 0.0, armor);
            plates.block(v(0.0, 3.9, 2.1), v(2.1, 1.5, 1.5), SAME, 0.0, STEEL);
        }
        TroopKind::Skate => {
            for side in [-1.0, 1.0] {
                plates.block(v(1.9 * side, 4.4, 1.0), v(2.2, 0.4, 0.5), SAME, 0.0, armor);
                plates.block(v(4.3 * side, 4.7, 1.0), v(3.6, 0.6, 2.2), SAME, 0.0, armor);
                plates.block(v(4.3 * side, 4.7, 1.0), v(2.2, 0.6, 3.6), SAME, 0.0, armor);
                plates.block(v(4.3 * side, 4.75, 1.0), v(2.4, 0.7, 2.4), SAME, 0.0, STEEL);
            }
        }
        TroopKind::Garfish => {
            for side in [-1.0, 1.0] {
                plates.block(v(0.8 * side, 3.4, 3.2), v(0.25, 0.8, 4.6), v2(1.0, 0.8), 0.0, armor);
            }
            plates.block(v(0.0, 3.0, 1.5), v(1.5, 1.6, 1.2), SAME, 0.0, STEEL);
        }
        TroopKind::Grouper => {
            for (x, y, z, size) in [(3.0, 4.0, 0.2, 3.0), (1.6, 2.4, 2.4, 2.6)] {
                for side in [-1.0, 1.0] {
                    plates.block(v(x * side, y, z), v(size, size * 0.62, size * 0.62), SAME, 0.0, armor);
                    plates.block(v(x * side, y, z), v(size * 0.62, size, size * 0.62), SAME, 0.0, armor);
                    plates.block(v(x * side, y, z), v(size * 0.62, size * 0.62, size), SAME, 0.0, armor);
                    plates.block(v(x * side, y, z), Vec3::splat(size * 0.82), SAME, 0.0, paint.bone);
                }
            }
        }
        TroopKind::Stoker | TroopKind::Lancer | TroopKind::Rocketeer => {}
    }
    [plates, eyes]
}

fn eyes() -> Plates {
    let mut plates = Plates::default();
    plates.block(Vec3::new(0.0, 2.35, -1.98), Vec3::new(2.3, 0.26, 0.5), SAME, 0.0, Vec3::ONE);
    plates.block(Vec3::new(0.0, 1.9, 2.55), Vec3::new(1.7, 0.3, 0.2), SAME, 0.0, Vec3::splat(0.6));
    plates
}

/// The lance, or the fan of tubes.
fn gun(kind: TroopKind, paint: &Livery) -> Plates {
    let v = Vec3::new;
    let mut plates = Plates::default();
    match kind {
        TroopKind::Lancer => {
            plates.block(v(2.5, 1.0, 0.6), v(1.2, 1.5, 3.0), v2(0.8, 0.9), 0.0, paint.armor * 1.5);
            plates.bar(v(2.4, 1.0, -0.8), v(2.4, 1.0, -4.0), [0.5, 0.42], STEEL * 1.4);
            plates.bar(v(2.4, 1.0, -4.0), v(2.4, 1.0, -5.8), [0.34, 0.3], STEEL * 1.9);
            plates.block(v(2.4, 1.0, -5.1), v(1.1, 0.8, 0.8), SAME, 0.0, paint.bone);
            plates.from(LANCE - HIPS)
        }
        TroopKind::Rocketeer => {
            plates.block(v(0.0, 5.0, 1.5), v(5.6, 2.6, 1.3), v2(1.1, 1.0), 0.0, paint.armor * 1.5);
            plates.block(v(0.0, 6.4, 1.5), v(6.0, 0.34, 1.1), SAME, 0.0, paint.accent);
            for tube in [-2.0, -1.0, 0.0, 1.0, 2.0] {
                plates.bar(v(tube, 5.4, 1.0), v(tube, 5.4, 0.6), [0.42, 0.42], paint.bone);
            }
            plates.from(FAN - HIPS)
        }
        // These are built from the joint itself, and are straight or get thinner toward the end.
        TroopKind::Drummer | TroopKind::Skate => {
            let end = muzzle(kind).z / scale(kind) + 0.4;
            plates.block(v(0.0, 0.0, -0.6), v(1.1, 1.1, 2.4), SAME, 0.0, paint.accent * 1.5);
            for turn in 0..5 {
                let (up, side) = (turn as f32 / 5.0 * TAU).sin_cos();
                plates.bar(v(side * 0.32, up * 0.32, -1.6), v(side * 0.32, up * 0.32, end), [0.15, 0.15], STEEL * 1.9);
            }
            plates.bar(v(0.0, 0.0, end + 0.9), v(0.0, 0.0, end + 0.6), [0.56, 0.56], STEEL);
            plates
        }
        TroopKind::Stoker => {
            let end = muzzle(kind) / scale(kind);
            let long = end.z + 0.4;
            for x in [-end.x, end.x] {
                plates.block(v(x, 0.0, 0.6), v(2.0, 1.9, 4.6), v2(0.8, 0.95), 0.0, paint.armor * 1.5);
                plates.bar(v(x, 0.0, -1.6), v(x, 0.0, long), [0.75, 0.5], STEEL * 1.4);
                for ring in [0.3, 0.6] {
                    let z = -1.6 + (long + 1.6) * ring;
                    plates.block(v(x, 0.0, z), v(1.5, 1.5, 0.3), SAME, 0.0, STEEL * 1.9);
                }
            }
            plates
        }
        TroopKind::Garfish | TroopKind::Grouper => {
            let (end, thick) = (muzzle(kind).z / scale(kind) + 0.4, if kind == TroopKind::Grouper { 1.0 } else { 0.5 });
            plates.block(v(0.0, 0.0, -0.4), v(2.1 * thick, 2.1 * thick, 3.6), v2(0.9, 1.0), 0.0, paint.accent * 1.5);
            plates.bar(v(0.0, 0.0, -2.0), v(0.0, 0.0, end), [0.85 * thick, 0.5 * thick], STEEL * 1.4);
            plates.bar(v(0.0, 0.0, -2.9), v(0.0, 0.0, -3.4), [1.0 * thick, 1.0 * thick], STEEL * 1.9);
            plates
        }
    }
}

fn shield(paint: &Livery) -> Plates {
    let v = Vec3::new;
    let mut plates = Plates::default();
    plates.block(v(-3.0, 1.0, -0.9), v(0.5, 6.0, 3.2), v2(1.0, 0.8), 0.15, paint.armor * 1.5);
    plates.block(v(-3.2, 1.6, -0.9), v(0.34, 0.9, 2.4), v2(1.0, 0.9), 0.05, paint.accent);
    plates.from(SHIELD - HIPS)
}

fn thigh(paint: &Livery) -> Plates {
    let v = Vec3::new;
    let mut plates = Plates::default();
    plates.block(v(0.0, -0.1, 0.0), v(1.3, 1.3, 1.5), SAME, 0.0, STEEL);
    plates.block(v(0.0, -1.35, -0.1), v(1.3, 2.4, 1.7), v2(1.15, 1.1), 0.0, paint.armor * 1.5);
    plates
}

fn shin(paint: &Livery) -> Plates {
    let v = Vec3::new;
    let mut plates = Plates::default();
    plates.block(v(0.0, 0.0, 0.0), v(1.1, 1.1, 1.2), SAME, 0.0, STEEL);
    plates.block(v(0.0, -1.0, 0.0), v(1.2, 2.0, 1.4), v2(1.25, 1.2), -0.1, paint.armor * 1.5);
    plates.block(v(0.0, -0.1, -0.85), v(1.1, 1.0, 0.5), v2(0.8, 1.0), 0.0, paint.bone);
    plates
}

fn foot() -> Plates {
    let mut plates = Plates::default();
    let middle = Vec3::new(0.0, 0.35 - ANKLE, -0.5);
    plates.block(middle, Vec3::new(1.9, 0.7, 3.3), v2(0.7, 0.72), 0.2, STEEL * 1.5);
    plates
}

const fn v2(x: f32, z: f32) -> Vec2 {
    Vec2::new(x, z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_light_mech_of_blocks_is_a_small_share_of_a_full_one() {
        let triangles = |plates: Plates| plates.at.len() / 3;
        for kind in TroopKind::ALL {
            let all: usize = pieces(kind, &RIVAL).into_iter().map(|(_, _, plates)| triangles(plates)).sum();
            assert!((600..2_000).contains(&all), "{all} triangles");
        }
    }
}
