//! A black hole that is pulling a star apart, and the way light goes round it.
//!
//! Following light through bent space for every pixel would cost far too much. But how it bends
//! depends on two numbers only: how far off the hole one looks, and how far round it the light has
//! gone. So it is followed once, here, for every pair of those, and kept in a small picture. The
//! shader reads from that where the light met the disk, and then only has to say what the gas looks
//! like there.

use super::Scenery;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
    shader::ShaderRef,
};
use std::f32::consts::PI;

// Lengths are in radii of the hole. art/blender/frozen_sea.py paints what the ice mirrors, and has the
// same numbers.

/// How far off the hole is.
const EYE: f32 = 20.0;
/// Which way it is, in degrees: to the right of straight ahead, and up.
const YAW: f32 = 6.0;
const HIGH: f32 = 17.0;
/// How far above the plane of the disk we are, and how that plane leans, in degrees.
const ABOVE: f32 = 10.0;
const ROLL: f32 = -20.0;
/// The star it feeds on: how far from the hole, which way round it, and half its width.
const STAR: (f32, f32, f32) = (26.0, 200.0, 1.5);

/// How far off the edge of its shadow the picture of bent light reaches, in radians.
const REACH: f32 = 1.75;
/// How far round the hole light is followed.
const TURNS: f32 = 3.0 * PI;
/// The picture's sides.
const SIZE: usize = 512;

/// Half the width of its shadow, in radians.
fn shadow() -> f32 {
    ((6.75 * (1.0 - 1.0 / EYE)).sqrt() / EYE).asin()
}

/// Toward the hole.
pub fn hole() -> Vec3 {
    let (sin, cos) = YAW.to_radians().sin_cos();
    Vec3::new(sin, HIGH.to_radians().tan(), -cos).normalize()
}

/// Two directions in the plane of the disk, and the way out of it.
fn disk() -> [Vec3; 3] {
    let right = hole().cross(Vec3::Y).normalize();
    let (sin, cos) = ROLL.to_radians().sin_cos();
    let first = right * cos + right.cross(hole()) * sin;
    let (sin, cos) = ABOVE.to_radians().sin_cos();
    let out = first.cross(hole()) * cos - hole() * sin;
    [first, out.cross(first), out]
}

/// Toward the star, and half its width in radians.
fn star_seen() -> (Vec3, f32) {
    let [first, second, _] = disk();
    let (far, turn, size) = STAR;
    let (sin, cos) = turn.to_radians().sin_cos();
    let place = (first * cos + second * sin) * far + hole() * EYE;
    (place.normalize(), size / place.length())
}

/// Toward the star.
pub fn star() -> Vec3 {
    star_seen().0
}

/// Matches `Hole` in black_hole.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Hole {
    /// Toward the hole, and half the width of its shadow in radians.
    toward: Vec4,
    /// Two directions in the plane of the disk, and out of it. After them how far off the hole is,
    /// how far the picture of bent light reaches off the shadow, and how far round.
    first: Vec4,
    second: Vec4,
    out: Vec4,
    /// Toward the star, and half its width in radians.
    star: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct HoleMaterial {
    #[uniform(0)]
    hole: Hole,
    #[texture(1)]
    #[sampler(2)]
    bent: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    gas: Handle<Image>,
    #[texture(5, dimension = "cube")]
    #[sampler(6)]
    stars: Handle<Image>,
}

impl Material for HoleMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/black_hole.wesl".into()
    }
    // As `HeavensMaterial` has it, and for the same reasons.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn depth_bias(&self) -> f32 {
        -1.0e7
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// The sky with the hole in it.
pub(super) fn sky(scenery: &mut Scenery) -> HoleMaterial {
    let [first, second, out] = disk();
    let (star, size) = star_seen();
    HoleMaterial {
        hole: Hole {
            toward: hole().extend(shadow()),
            first: first.extend(EYE),
            second: second.extend(REACH),
            out: out.extend(TURNS),
            star: star.extend(size),
        },
        bent: scenery.images.add(picture(&bend())),
        gas: scenery.workshop.models.textures.own("sea_gas.jpg"),
        stars: scenery.sky.stars(),
    }
}

/// For each angle off the hole (across) and round it (down), one over how far out the light is.
/// Below 0 it has left for good, and above 1 it has fallen in.
fn bend() -> Vec<f32> {
    const STEPS: usize = 8;
    let step = TURNS / (SIZE - 1) as f32 / STEPS as f32;
    // Light that has left goes straight on, or the sums would bring it back.
    let pull = |u: f32| if u < 0.0 { 0.0 } else { 1.5 * u * u - u };
    let mut table = vec![0.0; SIZE * SIZE];
    for column in 0..SIZE {
        // Closest together at the edge of the shadow, where a hair's breadth decides everything.
        let side = 2.0 * (column as f32 + 0.5) / SIZE as f32 - 1.0;
        let angle = (shadow() + side.signum() * side * side * REACH).max(1e-4);
        let (mut u, mut v) = (1.0 / EYE, (1.0 - 1.0 / EYE).sqrt() / EYE / angle.tan());
        for row in 0..SIZE {
            table[row * SIZE + column] = u;
            for _ in 0..STEPS {
                if !(-0.29..1.29).contains(&u) {
                    break;
                }
                let (u1, v1) = (v, pull(u));
                let (u2, v2) = (v + step / 2.0 * v1, pull(u + step / 2.0 * u1));
                let (u3, v3) = (v + step / 2.0 * v2, pull(u + step / 2.0 * u2));
                let (u4, v4) = (v + step * v3, pull(u + step * u3));
                u += step / 6.0 * (u1 + 2.0 * u2 + 2.0 * u3 + u4);
                v += step / 6.0 * (v1 + 2.0 * v2 + 2.0 * v3 + v4);
                u = u.clamp(-0.3, 1.3);
            }
        }
    }
    table
}

fn picture(table: &[f32]) -> Image {
    let data = table.iter().flat_map(|value| half(*value).to_le_bytes()).collect();
    let size = Extent3d { width: SIZE as u32, height: SIZE as u32, depth_or_array_layers: 1 };
    let mut image = Image::new(size, TextureDimension::D2, data, TextureFormat::R16Float, RenderAssetUsages::RENDER_WORLD);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
    image
}

/// A number in 16 bits, as graphics cards read it. Good for those a picture of this kind holds:
/// smaller than 2, and nothing where they are too small to matter.
fn half(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = (bits >> 16) as u16 & 0x8000;
    let power = (bits >> 23 & 0xff) as i32 - 112;
    if power <= 0 { sign } else { sign | (((power as u32) << 10) + ((bits >> 13) & 0x3ff)) as u16 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_falls_in_only_where_the_shadow_is() {
        let table = bend();
        let last = &table[(SIZE - 1) * SIZE..];
        assert!(last[..SIZE / 2 - 20].iter().all(|u| *u > 1.0), "some light got out of the shadow");
        assert!(last[SIZE / 2 + 24..].iter().all(|u| *u < 0.0), "some light fell in beside the shadow");
        // Far off the hole it goes nearly straight, and is gone after not much more than half a turn.
        let half_way = SIZE / 3 + SIZE / 30;
        assert!(table[half_way * SIZE + SIZE * 3 / 4] < 0.0);
    }

    #[test]
    fn the_star_and_the_hole_are_both_up_and_apart() {
        assert!((hole().y.asin().to_degrees() - HIGH).abs() < 1.0);
        let star = star();
        assert!(star.y > 0.25 && star.x < -0.6, "{star}");
        let [first, second, out] = disk();
        assert!(first.dot(second).abs() < 1e-5 && second.dot(out).abs() < 1e-5 && out.y > 0.8);
    }

    #[test]
    fn numbers_survive_in_half_the_bits() {
        assert_eq!([0.0, 1.0, -0.25, 1.3].map(half), [0, 0x3c00, 0xb400, 0x3d33]);
    }
}
