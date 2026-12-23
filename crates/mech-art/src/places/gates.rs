//! The great rings that a starship at full speed goes through, one after another. They mark its way.
//! Each throws its light over the hull from the bow to the engines as it goes by, and that moving
//! light says more about the ship's speed than all the stars do.

use super::Scenery;
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
};
use std::f32::consts::PI;

/// How fast they come, in metres a second: a little faster than the nearest stars.
const SPEED: f32 = 4_500.0;
/// Seconds from one to the next.
const EVERY: f32 = 14.0;
/// How many there are at once, from the first glint of one to where it is lost astern.
const COUNT: usize = 3;
/// How far from the ship's middle they are, which has to clear its hull and its fins.
const RADIUS: f32 = 2_300.0;

/// How far along z the nearest gate is after this many seconds: from half the way to the next one
/// ahead, which is negative, to half the way to the one before.
pub fn nearest(seconds: f32) -> f32 {
    ((seconds / EVERY).rem_euclid(1.0) - 0.5) * EVERY * SPEED
}

/// Seconds until the next gate goes over the middle of the ship.
pub fn until_next(seconds: f32) -> f32 {
    (0.5 - (seconds / EVERY).rem_euclid(1.0)).rem_euclid(1.0) * EVERY
}

/// One of the rings, counted from the furthest astern.
#[derive(Component)]
pub(super) struct Gate(usize);

/// The light from ahead, which a gate takes along with it for a moment.
#[derive(Component)]
pub(super) struct Glow {
    pub toward: Vec3,
    pub color: Vec3,
    pub lux: f32,
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity) {
    for (slot, mesh) in [("liner_dark", frame()), ("liner_glow", lamps())] {
        let (mesh, paint) = (scenery.workshop.meshes.add(mesh), scenery.workshop.paint(slot));
        for index in 0..COUNT {
            commands.spawn((
                Gate(index),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                // Beyond where the camera stops looking for things to draw.
                NoFrustumCulling,
                NotShadowCaster,
                NotShadowReceiver,
                Transform::from_xyz(0.0, 0.0, place(index, 0.0)),
                ChildOf(parent),
            ));
        }
    }
}

/// Where along z a gate is. The first is astern, and the last far ahead.
fn place(index: usize, seconds: f32) -> f32 {
    nearest(seconds) + (1.0 - index as f32) * EVERY * SPEED
}

pub(super) fn pass(
    time: Res<Time>,
    mut gates: Query<(&Gate, &mut Transform), Without<Glow>>,
    mut glows: Query<(&Glow, &mut Transform, &mut DirectionalLight)>,
) {
    let seconds = time.elapsed_secs_wrapped();
    for (gate, mut stand) in &mut gates {
        stand.translation.z = place(gate.0, seconds);
    }
    for (glow, mut stand, mut light) in &mut glows {
        let at = nearest(seconds);
        // It is as near as it gets when it goes over, and gone soon after.
        let near = 1.0 / (1.0 + (at / RADIUS).powi(2)).powf(1.5);
        let toward = glow.toward.lerp(Vec3::new(0.25 * RADIUS, RADIUS, at).normalize(), near.sqrt()).normalize();
        let color = glow.color.lerp(Vec3::new(0.45, 0.8, 1.0), near);
        *stand = Transform::default().looking_to(-toward, Vec3::X);
        light.color = Color::linear_rgb(color.x, color.y, color.z);
        light.illuminance = glow.lux * (1.0 + 2.6 * near);
    }
}

/// Boxes set round the ring, each `size` across, outward and along, `out` from the ring's line.
fn round(count: usize, turn: f32, size: Vec3, out: f32, along: f32) -> impl Iterator<Item = Mesh> {
    (0..count).map(move |index| {
        let angle = (index as f32 + turn) / count as f32 * PI * 2.0;
        let stand = Transform::from_rotation(Quat::from_rotation_z(angle)) * Transform::from_xyz(0.0, RADIUS + out, along);
        Cuboid::from_size(size).mesh().build().transformed_by(stand)
    })
}

fn together(mut parts: impl Iterator<Item = Mesh>) -> Mesh {
    let mut whole = parts.next().expect("a gate has parts");
    parts.for_each(|part| whole.merge(&part).expect("boxes are alike"));
    whole
}

/// Two hoops of plates with braces between them, and a great pylon at each quarter.
fn frame() -> Mesh {
    let hoop = |along| round(48, 0.0, Vec3::new(330.0, 70.0, 90.0), 0.0, along);
    let braces = round(24, 0.5, Vec3::new(60.0, 50.0, 420.0), 0.0, 0.0);
    let ribs = round(24, 0.0, Vec3::new(120.0, 190.0, 300.0), 90.0, 0.0);
    let pylons = round(4, 0.5, Vec3::new(260.0, 900.0, 420.0), 430.0, 0.0);
    let heads = round(4, 0.5, Vec3::new(520.0, 160.0, 640.0), 900.0, 0.0);
    together(hoop(-210.0).chain(hoop(210.0)).chain(braces).chain(ribs).chain(pylons).chain(heads))
}

/// A row of lamps on the inside of each hoop, and a strip down each pylon.
fn lamps() -> Mesh {
    let row = |along| round(48, 0.0, Vec3::new(230.0, 16.0, 46.0), -42.0, along);
    let strips = round(4, 0.5, Vec3::new(50.0, 760.0, 440.0), 460.0, 0.0);
    together(row(-210.0).chain(row(210.0)).chain(strips))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn they_come_from_ahead_one_after_another() {
        assert!(nearest(1.0) < 0.0 && nearest(EVERY - 1.0) > 0.0);
        for seconds in [0.0, 3.0, 6.9, 7.1, 13.0, 40.0] {
            let next = until_next(seconds);
            assert!((0.0..=EVERY).contains(&next));
            // Just before it goes over it is ahead, and just after it is astern.
            assert!(nearest(seconds + next - 0.01) < 0.0 && nearest(seconds + next + 0.01) > 0.0, "{seconds}");
        }
    }

    /// The ship's hull reaches 1,400 m to each side, and its fins 780 m up.
    #[test]
    fn they_clear_the_ship() {
        for mesh in [frame(), lamps()] {
            let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
            assert!(points.iter().all(|[x, y, _]| x.hypot(*y) > 2_000.0));
        }
    }
}
