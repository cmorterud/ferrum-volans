//! The blast that ends a whole ship. Balls of fire swell out of it until they have swallowed all of it, and then
//! a wall of fire comes out of them, goes over whoever watches, and is torn to shreds behind them.
//!
//! It is made of solid skins and not of see-through clouds: at this size every cloud would fill the screen, and
//! those are what is dear.

use super::Scenery;
use super::gravamen::Descent;
use crate::fx::{Dice, clouds};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError};
use bevy::shader::ShaderRef;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FireballMaterial {
    #[uniform(0)]
    sun: Vec4,
    #[texture(1)]
    #[sampler(2)]
    clouds: Handle<Image>,
}

impl Material for FireballMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/fireball.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // It is seen from inside too.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// How the blast that ends the ship is doing.
#[derive(Clone, Copy, Debug)]
pub struct Blast {
    pub middle: Vec3,
    /// Seconds since it went off.
    pub seconds: f32,
    /// How far out the wall of fire at its front is. 0 while it hasn't left the ship.
    pub front: f32,
}

/// Seconds after which all of the ship's head is inside the fire. From then on it isn't drawn.
pub(super) const SWALLOWED: f32 = 1.75;

/// One of the balls it is made of.
struct Swells {
    /// From the middle of the blast, and how far it goes on from there in a second.
    at: Vec3,
    goes: Vec3,
    /// When it breaks out, and how large it gets.
    from: f32,
    radius: f32,
}

const fn swells(at: [f32; 3], goes: [f32; 3], from: f32, radius: f32) -> Swells {
    Swells { at: Vec3::from_array(at), goes: Vec3::from_array(goes), from, radius }
}

/// First out of the shaft in the ship's face, which is toward -z, then out of its sides, and then all of it.
const BALLS: [Swells; 11] = [
    swells([0.0, 20.0, -330.0], [0.0, 14.0, -70.0], 0.05, 900.0),
    swells([-470.0, 90.0, 60.0], [-60.0, 20.0, -20.0], 0.3, 960.0),
    swells([500.0, -60.0, 140.0], [66.0, -8.0, -26.0], 0.42, 920.0),
    swells([90.0, 430.0, 180.0], [10.0, 66.0, -10.0], 0.52, 900.0),
    swells([-120.0, -400.0, 260.0], [-14.0, -50.0, -14.0], 0.6, 860.0),
    swells([-330.0, -130.0, -640.0], [-40.0, -20.0, -80.0], 0.7, 640.0),
    swells([360.0, 170.0, -660.0], [44.0, 30.0, -76.0], 0.78, 660.0),
    swells([0.0, 0.0, 900.0], [0.0, 10.0, 30.0], 0.66, 1_150.0),
    swells([0.0, 40.0, 1_600.0], [0.0, 20.0, 60.0], 0.85, 1_100.0),
    swells([-620.0, 620.0, 500.0], [-70.0, 90.0, 0.0], 1.3, 820.0),
    swells([680.0, 520.0, 700.0], [84.0, 76.0, 10.0], 1.5, 880.0),
];

/// How much further out the highest bumps are than the deepest creases.
const BUMPS: f32 = 0.46;
/// Seconds until the front that went over the camera has been torn away, and the same for all the rest.
const FRONT_TEARS: f32 = 1.5;
const TEARS: (f32, f32) = (6.0, 17.0);

/// A ball, or the front.
#[derive(Component, Clone, Copy)]
pub(crate) enum Ball {
    Swells(usize),
    Front,
}

pub(super) fn materials(app: &mut App) {
    app.add_plugins(MaterialPlugin::<FireballMaterial>::default()).add_systems(Update, swell);
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, sun: Vec3) {
    let (paint, shapes) = balls(scenery, sun);
    let all = (0..BALLS.len()).map(Ball::Swells).chain([Ball::Front]);
    for (index, ball) in all.enumerate() {
        commands.spawn((
            ball,
            Mesh3d(shapes[index % 2].clone()),
            MeshMaterial3d(paint.clone()),
            MeshTag::new(0),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    }
}

/// Lets it grow, cool and go.
fn swell(descent: Res<Descent>, mut balls: Query<(&Ball, &mut Transform, &mut MeshTag, &mut Visibility)>) {
    for (ball, mut place, mut tag, mut visibility) in &mut balls {
        let seen = descent.blast.and_then(|blast| ball.at(&blast));
        visibility.set_if_neq(if seen.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((to, looks)) = seen {
            *place = to;
            tag.set_if_neq(MeshTag::new(looks));
        }
    }
}

impl Ball {
    /// Where it is, and what its shader has to know. Nothing if there is nothing to see of it.
    fn at(self, blast: &Blast) -> Option<(Transform, u32)> {
        let (number, at, radius, heat, torn, turn) = match self {
            Self::Swells(index) => {
                let ball = &BALLS[index];
                let age = blast.seconds - ball.from;
                let radius = ball.radius * (1.0 - (-age * 2.3).exp()) + 30.0 * age;
                // White at once, and it burns for a while before it is only smoke.
                let heat = 0.5 * (-age * 1.5).exp() + 0.62 * (-age * 0.1).exp();
                let torn = (blast.seconds - TEARS.0 - index as f32 * 0.25) / (TEARS.1 - TEARS.0);
                let at = blast.middle + ball.at * (1.0 - (-age * 3.0).exp()) + ball.goes * age;
                (index, at, if age > 0.0 { radius } else { 0.0 }, heat, torn, 0.05 * age)
            }
            Self::Front => {
                let torn = (blast.seconds - 2.75) / FRONT_TEARS;
                (BALLS.len(), blast.middle, blast.front, 0.7 - 0.2 * torn.max(0.0), torn, 0.16 * blast.seconds)
            }
        };
        if radius <= 0.0 || torn >= 1.0 {
            return None;
        }
        let mut dice = Dice(number as u32 * 71 + 9);
        let axis = dice.ball().normalize_or(Vec3::Y);
        let rotation = Quat::from_axis_angle(axis, number as f32 * 2.1 + turn);
        // Its bumps come on top of its radius.
        let place = Transform { translation: at, rotation, scale: Vec3::splat(radius / (1.0 + BUMPS * 0.4)) };
        Some((place, looks(heat, torn, number)))
    }
}

/// What the shader has to know of a ball: how hot it is, how much of it is torn away, and which one it is.
pub(super) fn looks(heat: f32, torn: f32, number: usize) -> u32 {
    let part = |share: f32| (share.clamp(0.0, 1.0) * 1023.0) as u32;
    part(heat) | part(torn) << 10 | (number as u32) << 20
}

/// What such balls are made of, and two shapes for them.
pub(super) fn balls(scenery: &mut Scenery, sun: Vec3) -> (Handle<FireballMaterial>, [Handle<Mesh>; 2]) {
    let paint = scenery.fireball.add(FireballMaterial { sun: sun.extend(BUMPS), clouds: scenery.images.add(clouds()) });
    (paint, [3, 11].map(|seed| scenery.workshop.meshes.add(billows(seed))))
}

/// A ball of 1 with bumps all over it, as fire has that boils: round on their backs, with sharp creases between.
fn billows(seed: u32) -> Mesh {
    let mut mesh = Sphere::new(1.0).mesh().ico(70).expect("not too fine");
    let bump = |way: Vec3| {
        let layers = [(1.9, 0.5), (4.1, 0.29), (8.7, 0.15), (17.0, 0.06)];
        let of = |(layer, (often, share)): (usize, (f32, f32))| {
            let n = noise(way * often + layer as f32 * 17.3, seed + layer as u32);
            (n.abs() * 2.3).min(1.0).sqrt() * share
        };
        1.0 + BUMPS * layers.into_iter().enumerate().map(of).sum::<f32>()
    };
    let points: Vec<Vec3> = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|points| points.as_float3())
        .expect("a ball has some")
        .iter()
        .map(|point| Vec3::from(*point).normalize())
        .map(|way| way * bump(way))
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, points);
    mesh.compute_smooth_normals();
    let indices = mesh.indices().cloned().expect("it has some");
    let part = |id| mesh.attribute(id).cloned().expect("it has it");
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, part(Mesh::ATTRIBUTE_POSITION))
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, part(Mesh::ATTRIBUTE_NORMAL))
        .with_inserted_indices(indices)
}

/// Smooth noise in space, from -1 to 1 and mostly near 0.
fn noise(p: Vec3, seed: u32) -> f32 {
    let (cell, f) = (p.floor().as_ivec3(), p - p.floor());
    let ease = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    // How much it slopes toward one corner of the cell.
    let slope = |x: i32, y: i32, z: i32| {
        let at = cell + IVec3::new(x, y, z);
        let mut h = (at.x as u32).wrapping_mul(0x8da6_b343)
            ^ (at.y as u32).wrapping_mul(0xd816_3841)
            ^ (at.z as u32).wrapping_mul(0xcb1a_b31f)
            ^ seed.wrapping_mul(0x9e37_79b9);
        h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
        h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
        Dice(h ^ (h >> 15)).ball().normalize_or(Vec3::X).dot(f - Vec3::new(x as f32, y as f32, z as f32))
    };
    let row = |y: i32, z: i32| slope(0, y, z).lerp(slope(1, y, z), ease.x);
    let side = |z: i32| row(0, z).lerp(row(1, z), ease.y);
    side(0).lerp(side(1), ease.z)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From the moment that the ship is no longer drawn, there is fire round all of its head.
    #[test]
    fn the_fire_has_swallowed_all_of_the_head_by_the_time_it_is_gone() {
        let blast = Blast { middle: Vec3::ZERO, seconds: SWALLOWED, front: 0.0 };
        let balls: Vec<(Vec3, f32)> = (0..BALLS.len())
            .filter_map(|index| Ball::Swells(index).at(&blast))
            .map(|(place, _)| (place.translation, place.scale.x))
            .collect();
        // As far as it reaches from its heart, as the simulation has it: its body, and then its tusks.
        for (x, y, z) in [(650.0, 400.0, -390.0), (650.0, 400.0, 600.0), (500.0, 330.0, 1_900.0), (420.0, 260.0, -1_000.0)] {
            for (one, other) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let corner = Vec3::new(x * one, y * other, z);
                assert!(balls.iter().any(|(at, radius)| at.distance(corner) < *radius), "{corner}");
            }
        }
    }

    #[test]
    fn it_all_goes_in_the_end() {
        let blast = |seconds| Blast { middle: Vec3::ZERO, seconds, front: 3_000.0 };
        let left = |seconds| {
            let all = (0..BALLS.len()).map(Ball::Swells).chain([Ball::Front]);
            all.filter(|ball| ball.at(&blast(seconds)).is_some()).count()
        };
        assert_eq!((left(2.5), left(5.0), left(22.0)), (12, 11, 0));
    }
}
