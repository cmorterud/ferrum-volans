//! Parts that move with what a mech is doing: spines that open like a lionfish's, half a shield on each side, a visor,
//! plates round the calves, and scales over a furnace. Which pieces a mech has is found by their names, so any item can
//! bring them. The numbers here are those of art/blender/moving.py, which models everything shut.

use crate::mech::Mech;
use bevy::{asset::AssetEventSystems, light::NotShadowCaster, math::Vec3A, mesh::VertexAttributeValues, prelude::*};
use std::sync::Arc;

/// What the hub of a fan of spines is called, and its spines, numbered from the uppermost one.
pub(crate) const HUB: &str = "hub";
pub(crate) const SPINE: &str = "spine";
pub(crate) const SHIELD: &str = "shield";
pub(crate) const VISOR: &str = "visor";
pub(crate) const FLAP: &str = "flap";
/// The scales come one by one in the file and are drawn as one piece, which is called this.
pub(crate) const SCALES: &str = "scales";

const SPINES: usize = 7;
/// How far from straight up the first and the last spine stand when open, in degrees.
const FIRST: f32 = 18.0;
const LAST: f32 = 150.0;
/// How far below its hub a slim engine ends, and how wide the flame of one is.
pub(crate) const MOUTH: (f32, f32) = (4.6, 0.8);
/// How long each spine is.
const LONG: [f32; SPINES] = [8.4, 10.2, 11.0, 10.7, 9.6, 8.2, 6.8];

/// From how a thing is turned where x is right, y ahead and z up, to how it is where y is up and -z ahead.
fn turned(m: Mat3) -> Quat {
    let axes = Mat3::from_cols(Vec3::X, Vec3::NEG_Z, Vec3::Y);
    Quat::from_mat3(&(axes * m * axes.transpose()))
}

fn placed(at: Vec3) -> Vec3 {
    Vec3::new(at.x, at.z, -at.y)
}

/// Where the root of a spine is from its hub, and how it hangs there when shut: round the back quarter, one lapping over
/// the next.
fn hung(i: usize) -> (Vec3, Mat3) {
    let (sin, cos) = (6.0 - 86.0 * i as f32 / (SPINES - 1) as f32).to_radians().sin_cos();
    let (out, odd) = (Vec3::new(cos, sin, 0.0), (i % 2) as f32);
    let tilt = (10.0 + 1.2 * odd).to_radians();
    let z = (out * tilt.sin() - Vec3::Z * tilt.cos()).normalize();
    let x = (-out).cross(z).normalize();
    (out * (0.85 + 0.12 * odd) - Vec3::Z * 0.1, Mat3::from_cols(x, z.cross(x), z))
}

/// The same when it stands open: a ray round the hub. `sweep` is how far its end lies back along the flames, and `flick` how
/// far it is turned up, both in degrees.
fn stands(i: usize, sweep: f32, flick: f32) -> (Vec3, Mat3) {
    let angle = FIRST + (LAST - FIRST) * i as f32 / (SPINES - 1) as f32 - flick;
    let ((sin, cos), (back, level)) = (angle.to_radians().sin_cos(), sweep.to_radians().sin_cos());
    let z = (Vec3::new(sin, 0.0, cos) * level + Vec3::new(0.0, -0.62, -0.78) * back).normalize();
    let x = Vec3::new(cos, 0.0, -sin).reject_from_normalized(z).normalize();
    let frame = Mat3::from_cols(x, z.cross(x), z);
    (z * 0.75, frame)
}

/// Mirrored to the other side of the mech.
fn other_side((at, turn): (Vec3, Quat)) -> (Vec3, Quat) {
    (at * Vec3::new(-1.0, 1.0, 1.0), Quat::from_xyzw(turn.x, -turn.y, -turn.z, turn.w))
}

/// How far a spine has moved from its place when shut, and how it has turned. `open` may go a little past 0 and 1.
/// `size` is how large its fan is next to the usual one.
pub(crate) fn spine(i: usize, left: bool, size: f32, open: f32, sweep: f32, flick: f32) -> (Vec3, Quat) {
    let i = i.min(SPINES - 1);
    let ((from, shut), (to, out)) = (hung(i), stands(i, sweep, flick));
    let (shut, out) = (turned(shut), turned(out));
    let moved = placed(to - from) * size * open;
    let made = (moved, shut.slerp(out, open) * shut.inverse());
    if left { other_side(made) } else { made }
}

/// How large a fan is, from where the root of one of its spines is.
pub(crate) fn fan_size(i: usize, from_hub: Vec3) -> f32 {
    from_hub.length() / hung(i.min(SPINES - 1)).0.length()
}

/// The end of a spine, from its root, as it is modelled.
pub(crate) fn spine_end(i: usize, left: bool, size: f32) -> Vec3 {
    let i = i.min(SPINES - 1);
    let (_, shut) = hung(i);
    let end = placed(shut * Vec3::new(0.0, -0.95 * LONG[i] / 11.0, LONG[i])) * size;
    if left { end * Vec3::new(-1.0, 1.0, 1.0) } else { end }
}

/// The number of a spine, if this is one.
pub(crate) fn which_spine(base: &str) -> Option<usize> {
    base.strip_prefix(SPINE)?.parse().ok()
}

/// The post behind the shoulder that a half of a shield swings on, and how far it does, in degrees.
const POST: Vec3 = Vec3::new(2.4, 0.0, 2.2);
const SWINGS: f32 = 64.0;

/// How far a half of a shield has moved from where it is when shut, and how it has turned: round to the outside of the
/// arm.
pub(crate) fn shield(left: bool, shut: f32) -> (Vec3, Quat) {
    let turn = Quat::from_rotation_y((-SWINGS * (1.0 - shut)).to_radians());
    let made = (POST - turn * POST, turn);
    if left { other_side(made) } else { made }
}

/// How far a visor is thrown up, in degrees.
pub(crate) const VISOR_UP: f32 = 72.0;
/// How far the plates round the calves are thrown open.
pub(crate) const FLAPS_OPEN: f32 = 54.0;

/// One scale: where it is hinged, about what it turns, which row it is in from below, and which corners of the mesh are its.
#[derive(Clone, Debug)]
struct Scale {
    at: Vec3,
    axis: Vec3,
    row: usize,
    corners: std::ops::Range<usize>,
}

/// Scales over a furnace, all in one mesh, as they lie when it is cold.
#[derive(Clone, Debug)]
pub(crate) struct Coat {
    scales: Vec<Scale>,
    at: Vec<Vec3>,
    normals: Vec<Vec3>,
    tangents: Vec<Vec4>,
}

impl Coat {
    /// Out of the scales one by one, each with the place of its hinge. Gives the mesh of all of them as well.
    pub(crate) fn sew(pieces: &[(Vec3, Mesh)]) -> Option<(Self, Mesh)> {
        let mut rows: Vec<f32> = pieces.iter().map(|(at, _)| at.y).collect();
        rows.sort_by(f32::total_cmp);
        rows.dedup_by(|a, b| (*a - *b).abs() < 0.05);
        let (mut whole, mut scales, mut first): (Option<Mesh>, _, _) = (None, Vec::new(), 0);
        for (at, mesh) in pieces {
            let mesh = mesh.clone().translated_by(*at);
            let corners = first..first + mesh.count_vertices();
            first = corners.end;
            // There is more to its front than to its back.
            let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else { return None };
            let out = normals.iter().copied().map(Vec3::from).sum::<Vec3>().with_y(0.0).normalize_or(Vec3::NEG_Z);
            let row = rows.iter().position(|row| (row - at.y).abs() < 0.05)?;
            // Turned about this its lower end goes out.
            scales.push(Scale { at: *at, axis: out.cross(Vec3::Y).normalize(), row, corners });
            match &mut whole {
                Some(all) => all.merge(&mesh).ok()?,
                None => whole = Some(mesh),
            }
        }
        let whole = whole?;
        let three = |attribute| match whole.attribute(attribute) {
            Some(VertexAttributeValues::Float32x3(all)) => Some(all.iter().copied().map(Vec3::from).collect()),
            _ => None,
        };
        let (at, normals) = (three(Mesh::ATTRIBUTE_POSITION)?, three(Mesh::ATTRIBUTE_NORMAL)?);
        let tangents = match whole.attribute(Mesh::ATTRIBUTE_TANGENT) {
            Some(VertexAttributeValues::Float32x4(all)) => all.iter().copied().map(Vec4::from).collect(),
            _ => Vec::new(),
        };
        Some((Self { scales, at, normals, tangents }, whole))
    }

    /// How far one is lifted, in radians: the lower rows first, and the upper ones farther.
    fn lift(scale: &Scale, number: usize, lift: f32) -> f32 {
        let own = (lift * 1.5 - 0.12 * scale.row as f32).clamp(0.0, 1.0);
        let uneven = 1.0 + 0.14 * (number as f32 * 2.4).sin();
        (own * own * (3.0 - 2.0 * own) * (38.0 + 2.5 * scale.row as f32) * uneven).to_radians()
    }

    fn fill(&self, mesh: &mut Mesh, lift: f32) {
        let turns: Vec<_> = self
            .scales
            .iter()
            .enumerate()
            .map(|(i, scale)| Quat::from_axis_angle(scale.axis, Self::lift(scale, i, lift)))
            .collect();
        let each =
            || self.scales.iter().zip(&turns).flat_map(|(scale, turn)| scale.corners.clone().map(move |i| (i, scale, *turn)));
        if let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
            each().for_each(|(i, scale, turn)| at[i] = (scale.at + turn * (self.at[i] - scale.at)).to_array());
        }
        if let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
            each().for_each(|(i, _, turn)| normals[i] = (turn * self.normals[i]).to_array());
        }
        if let Some(VertexAttributeValues::Float32x4(tangents)) = mesh.attribute_mut(Mesh::ATTRIBUTE_TANGENT)
            && !self.tangents.is_empty()
        {
            each().for_each(|(i, _, turn)| {
                let own = self.tangents[i];
                tangents[i] = (turn * own.truncate()).extend(own.w).to_array();
            });
        }
    }
}

/// The scales that one mech wears.
#[derive(Clone, Debug)]
pub struct Worn {
    coat: Arc<Coat>,
    mesh: Handle<Mesh>,
    /// How far they are lifted, from 0 to 1, and how fast that changes.
    pub(crate) lift: f32,
    speed: f32,
    /// How far they were when they were last drawn.
    drawn: f32,
}

impl Worn {
    pub(crate) fn new(coat: Arc<Coat>) -> Self {
        Self { coat, mesh: Handle::default(), lift: 0.0, speed: 0.0, drawn: 0.0 }
    }

    /// Whichever mesh it is drawn as is its own from now on.
    pub(crate) fn make_of(&mut self, mesh: Handle<Mesh>) {
        self.mesh = mesh;
    }

    pub(crate) fn step(&mut self, want: f32, dt: f32) {
        self.speed += ((want - self.lift) * 90.0 - self.speed * 13.0) * dt;
        self.lift += self.speed * dt;
    }

    pub(crate) fn take_over(&mut self, other: &Self) {
        (self.lift, self.speed) = (other.lift, other.speed);
    }
}

/// What the entity that scales are drawn as needs. What is under them casts nearly the same shadow.
pub(crate) fn bounds(like: &Mesh) -> impl Bundle {
    use bevy::camera::primitives::{Aabb, MeshAabb as _};
    let own = like.get_aabb().unwrap_or_default();
    let round = Aabb { center: own.center, half_extents: own.half_extents + Vec3A::splat(1.5) };
    (NotShadowCaster, bevy::camera::visibility::NoAutoAabb, round)
}

/// Shows all scales as they are lifted now. Most of the time nothing about them changes.
fn draw(mut mechs: Query<&mut Mech, Changed<Mech>>, mut meshes: ResMut<Assets<Mesh>>) {
    /// Less than this can't be seen: a fifth of a degree.
    const LITTLE: f32 = 0.004;
    for mut mech in &mut mechs {
        // Nothing else is moved by this.
        let Some(worn) = &mut mech.bypass_change_detection().scales else { continue };
        if (worn.lift - worn.drawn).abs() > LITTLE
            && let Some(mut mesh) = meshes.get_mut(&worn.mesh)
        {
            worn.coat.fill(&mut mesh, worn.lift);
            worn.drawn = worn.lift;
        }
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, draw.before(AssetEventSystems));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shut_spine_is_where_it_was_modelled_and_an_open_one_stands_out() {
        for left in [false, true] {
            let side = if left { -1.0 } else { 1.0 };
            for (i, long) in LONG.into_iter().enumerate() {
                let (moved, turn) = spine(i, left, 1.0, 0.0, 20.0, 0.0);
                assert!(moved.length() < 1e-4 && turn.angle_between(Quat::IDENTITY) < 1e-3, "{i}");
                let end = spine_end(i, left, 1.0);
                assert!(end.y < -0.9 * long && end.is_finite(), "it hangs down, and ends at {end}");
                let (_, turn) = spine(i, left, 1.0, 1.0, 0.0, 0.0);
                let way = (turn * end).normalize();
                assert!(way.x * side > 0.25, "{i} points to its own side, {way}");
            }
            let up = |i| (spine(i, left, 1.0, 1.0, 0.0, 0.0).1 * spine_end(i, left, 1.0)).normalize().y;
            assert!(up(0) > 0.9 && up(SPINES - 1) < -0.8 && (1..SPINES).all(|i| up(i) < up(i - 1)));
        }
    }

    #[test]
    fn a_fan_knows_its_size() {
        for size in [0.8, 1.0, 1.4] {
            assert!((0..SPINES).all(|i| (fan_size(i, placed(hung(i).0) * size) - size).abs() < 1e-3));
        }
        assert_eq!((which_spine("spine3"), which_spine("shin")), (Some(3), None));
    }

    #[test]
    fn half_a_shield_goes_round_to_its_own_side() {
        for (left, side) in [(false, 1.0), (true, -1.0)] {
            let (moved, turn) = shield(left, 1.0);
            assert!(moved.length() < 1e-4 && turn.angle_between(Quat::IDENTITY) < 1e-3);
            // Its middle when shut, straight ahead of the chest.
            let (moved, turn) = shield(left, 0.0);
            let middle = moved + turn * Vec3::new(1.9 * side, 0.0, -2.8);
            assert!(middle.x * side > 6.0 && middle.z.abs() < 1.5, "{middle}");
        }
    }

    /// Two rows of plates round a middle, as they come out of the file.
    fn plates() -> Vec<(Vec3, Mesh)> {
        let plate = |i: usize| {
            let out = Quat::from_rotation_y(i as f32) * Vec3::NEG_Z;
            let at = out * 2.0 + Vec3::Y * (3.0 + (i % 2) as f32);
            let mesh = Mesh::from(Rectangle::new(1.0, 1.0)).translated_by(Vec3::NEG_Y * 0.5);
            (at, mesh.rotated_by(Quat::from_rotation_arc(Vec3::Z, out)))
        };
        (0..6).map(plate).collect()
    }

    #[test]
    fn scales_lift_at_their_lower_edge_and_stay_on_their_hinges() {
        let (coat, whole) = Coat::sew(&plates()).unwrap();
        let far = |mesh: &Mesh| -> Vec<(f32, f32)> {
            let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
            let of = |scale: &Scale| {
                let corners = scale.corners.clone().map(|i| Vec3::from(at[i]));
                let out = |at: Vec3| at.xz().length();
                let (high, low): (Vec<_>, Vec<_>) = corners.partition(|at| at.y > scale.at.y - 0.2);
                (high.into_iter().map(out).fold(0.0, f32::max), low.into_iter().map(out).fold(0.0, f32::max))
            };
            coat.scales.iter().map(of).collect()
        };
        let mut hot = whole.clone();
        coat.fill(&mut hot, 1.0);
        for ((hinge, low), (hinged, lifted)) in far(&whole).into_iter().zip(far(&hot)) {
            assert!((hinge - hinged).abs() < 0.01 && lifted > low + 0.3, "{low} to {lifted}");
        }
        coat.fill(&mut hot, 0.0);
        assert_eq!(far(&hot), far(&whole));
    }
}
