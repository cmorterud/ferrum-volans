//! Leaves out of each layer of the sun's shadows what can't throw one into the picture.
//!
//! A layer is for a stretch of what the camera sees, from so many meters on to so many. Bevy puts everything into it that
//! is in a square around that stretch, and the last layer's is more than two kilometers wide: most of the arena is in
//! there, behind the camera and beside it, and all that is close by, whose shadows come from the layers before. In a battle
//! that is as much to draw as the picture itself. But a shadow falls straight along the light. Whatever isn't between
//! the sun and that very stretch is never looked up, so leaving it out changes no pixel.
//!
//! Of the stretch only the part counts that has something in it for a shadow to fall on, or half of it would lie below the
//! ground, and all that stands between that and the sun would seem to matter. So it ends at the lowest and the highest
//! of the things that are seen in it.

use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{CascadesVisibleEntities, NoFrustumCulling, VisibilitySystems, VisibleEntities};
use bevy::light::{CascadeShadowConfig, Cascades, NotShadowReceiver, SimulationLightSystems};
use bevy::prelude::*;

/// How far from its place on the ground a shadow is looked up, in dots of its layer. Its edges are softened over a few,
/// and Bevy goes some two more along the surface, so that nothing shades itself.
const AROUND: f32 = 8.0;
/// How much further than their boxes things may reach up and down, in meters: a few are moved by their shaders.
const BEYOND: f32 = 5.0;
/// The same for those that Bevy is told never to leave out, such as a sea with waves: their boxes say little.
const FAR_BEYOND: f32 = 60.0;
/// For what is so new that nobody knows its size yet. No large thing is ever new in the middle of a picture.
const UNKNOWN: Aabb = Aabb { center: Vec3A::ZERO, half_extents: Vec3A::splat(15.0) };

pub fn plugin(app: &mut App) {
    use SimulationLightSystems::{CheckLightVisibility, UpdateDirectionalLightCascades, UpdateLightFrusta};
    let leave_out = leave_out.after(CheckLightVisibility).before(VisibilitySystems::MarkNewlyHiddenEntitiesInvisible);
    let only_where_seen = only_where_seen.after(UpdateDirectionalLightCascades).before(UpdateLightFrusta);
    app.add_systems(PostUpdate, (only_where_seen, leave_out));
}

/// The camera of the readouts has nothing with a shadow in its picture, and Bevy sorts out what would be in them all the same.
fn only_where_seen(mut suns: Query<&mut Cascades>, cameras: Query<(), With<Camera3d>>) {
    for mut layers in &mut suns {
        layers.cascades.retain(|camera, _| cameras.contains(*camera));
    }
}

/// Takes them out of what Bevy has found for each layer.
fn leave_out(
    mut suns: Query<(&GlobalTransform, &CascadeShadowConfig, &Cascades, &mut CascadesVisibleEntities)>,
    cameras: Query<(&GlobalTransform, &Projection, &VisibleEntities)>,
    things: Query<(&GlobalTransform, Option<&Aabb>, Has<NoFrustumCulling>), (With<Mesh3d>, Without<NotShadowReceiver>)>,
    casters: Query<(&GlobalTransform, &Aabb), Without<NoFrustumCulling>>,
    mut parts: Local<Vec<Part>>,
) {
    for (sun, config, layers, mut all) in &mut suns {
        for (camera, casting) in &mut all.entities {
            let (Ok((camera, projection, seen)), Some(layers)) = (cameras.get(*camera), layers.cascades.get(camera)) else {
                continue;
            };
            parts.clear();
            parts.extend(stretches(config));
            for (place, size, always) in things.iter_many(seen.entities.values().flatten()).flatten() {
                let beyond = if always { FAR_BEYOND } else { BEYOND };
                reach(&mut parts, camera, place, size.unwrap_or(&UNKNOWN), beyond);
            }
            for ((casting, layer), part) in casting.iter_mut().zip(layers).zip(parts.iter()) {
                let Some(walls) = Walls::around(part, camera, projection, sun, AROUND * layer.texel_size) else { continue };
                // What has no size, or is never to be left out, isn't among the casters.
                casting.entities.retain(|caster| casters.get(*caster).map_or(true, |(place, size)| walls.hold(place, size)));
            }
        }
    }
}

/// What a layer is for: from how far in front of the camera to how far, and how low and how high there is something, in
/// meters.
#[derive(Clone, Copy, Debug)]
struct Part {
    near: f32,
    far: f32,
    lowest: f32,
    highest: f32,
}

fn stretches(config: &CascadeShadowConfig) -> impl Iterator<Item = Part> {
    // Two layers are mixed where one goes over into the next.
    let begins = config.bounds.iter().map(|end| end * (1.0 - config.overlap_proportion));
    let near = std::iter::once(config.minimum_distance).chain(begins);
    near.zip(&config.bounds).map(|(near, far)| Part { near, far: *far, lowest: f32::MAX, highest: f32::MIN })
}

/// Has the parts that a thing is in go as low and as high as it does, and so much further.
fn reach(parts: &mut [Part], camera: &GlobalTransform, place: &GlobalTransform, size: &Aabb, beyond: f32) {
    let (place, ahead) = (place.affine(), Vec3A::from(*camera.forward()));
    let middle = place.transform_point3a(size.center);
    let far = (middle - camera.translation_vec3a()).dot(ahead);
    let deep = size.relative_radius(&ahead, &place.matrix3);
    let high = size.relative_radius(&Vec3A::Y, &place.matrix3) + beyond;
    for part in parts.iter_mut().filter(|part| far + deep >= part.near && far - deep <= part.far) {
        part.lowest = part.lowest.min(middle.y - high);
        part.highest = part.highest.max(middle.y + high);
    }
}

/// Planes around all that is between a part and the sun, each by the direction away from it and how far in that direction it
/// is.
#[derive(Debug, Default)]
struct Walls(Vec<(Vec3A, f32)>);

impl Walls {
    /// None if there is nothing that a shadow could fall on.
    fn around(part: &Part, camera: &GlobalTransform, projection: &Projection, sun: &GlobalTransform, more: f32) -> Option<Self> {
        let corners = projection.get_frustum_corners(-part.near, -part.far);
        let corners = corners.map(|corner| camera.affine().transform_point3a(corner));
        let points = between(&corners, part.lowest, part.highest);
        if points.is_empty() {
            return None;
        }
        // Along the light, its outline as the sun sees it.
        let (right, up, back) = (Vec3A::from(*sun.right()), Vec3A::from(*sun.up()), Vec3A::from(*sun.back()));
        let outline = around(points.iter().map(|at| Vec2::new(at.dot(right), at.dot(up))).collect());
        let next = outline.iter().cycle().skip(1);
        let along = outline.iter().zip(next).map(|(from, to)| {
            let side = to - from;
            right * side.y - up * side.x
        });
        // And its own sides, but only those that are turned away from the sun. The others have the sun behind them.
        let ahead = Vec3A::from(*camera.forward());
        let sides = (0..4).map(|n| {
            let [a, b, far] = [corners[n], corners[(n + 1) % 4], corners[n + 4]];
            let out = (b - a).cross(far - a);
            // Whichever way round they come, the middle of the picture is inside.
            out * -out.dot(corners[4] + corners[6] - 2.0 * a).signum()
        });
        let away = sides.chain([ahead, -ahead, Vec3A::Y, Vec3A::NEG_Y]).filter(|out| out.dot(back) <= 0.0);
        let walls = along.chain(away).filter_map(Vec3A::try_normalize).map(|out| {
            let at = points.iter().map(|point| out.dot(*point)).fold(f32::MIN, f32::max);
            (out, at + more)
        });
        Some(Self(walls.collect()))
    }

    /// Whether any of a thing is within them.
    fn hold(&self, place: &GlobalTransform, size: &Aabb) -> bool {
        let place = place.affine();
        let middle = place.transform_point3a(size.center);
        self.0.iter().all(|(out, at)| out.dot(middle) - size.relative_radius(out, &place.matrix3) <= *at)
    }
}

/// The corners of what is left of a stretch between two heights. Its own come as Bevy has them: four that are near, going
/// round, and then the four behind those.
fn between(corners: &[Vec3A; 8], lowest: f32, highest: f32) -> Vec<Vec3A> {
    let within = corners.iter().copied().filter(|corner| (lowest..=highest).contains(&corner.y));
    let edges = (0..4).flat_map(|n| [(n, (n + 1) % 4), (n + 4, (n + 1) % 4 + 4), (n, n + 4)]);
    let cut = edges.flat_map(|(from, to)| {
        let (from, to) = (corners[from], corners[to]);
        [lowest, highest].into_iter().filter_map(move |height| {
            let part = (height - from.y) / (to.y - from.y);
            (0.0..=1.0).contains(&part).then(|| from.lerp(to, part))
        })
    });
    within.chain(cut).collect()
}

/// The corners of the smallest polygon without dents around all of these points, counterclockwise.
fn around(mut points: Vec<Vec2>) -> Vec<Vec2> {
    points.sort_unstable_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |points: &mut dyn Iterator<Item = Vec2>| {
        let mut line: Vec<Vec2> = Vec::with_capacity(8);
        for point in points {
            while let [.., a, b] = line[..]
                && (b - a).perp_dot(point - b) <= 0.0
            {
                line.pop();
            }
            line.push(point);
        }
        // The other half begins with it.
        line.pop();
        line
    };
    let mut all = half(&mut points.iter().copied());
    all.extend(half(&mut points.iter().rev().copied()));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAYERS: [(f32, f32); 4] = [(0.1, 45.0), (36.0, 145.0), (116.0, 466.0), (373.0, 1_500.0)];

    fn part(near: f32, far: f32) -> Part {
        Part { near, far, lowest: -20.0, highest: 150.0 }
    }

    fn eye(at: Vec3, to: Vec3) -> (GlobalTransform, Projection) {
        let projection = PerspectiveProjection { fov: 1.1, aspect_ratio: 1.78, ..default() };
        (Transform::from_translation(at).looking_to(to, Vec3::Y).into(), projection.into())
    }

    fn house(at: Vec3) -> (GlobalTransform, Aabb) {
        let size = Aabb { center: Vec3A::new(0.0, 2.0, 0.0), half_extents: Vec3A::new(5.0, 2.0, 8.0) };
        (Transform::from_translation(at).with_rotation(Quat::from_rotation_y(at.x)).into(), size)
    }

    /// Cameras and suns that look anywhere, a spot somewhere in the picture, and a thing between that and the sun.
    #[test]
    fn whatever_throws_a_shadow_into_the_picture_stays() {
        let mut seen = 0;
        for n in 0..40_000 {
            let some = |by: f32| (n as f32 * by).sin();
            let round = |turn: f32, up: f32| Vec3::new(turn.cos() * up.cos(), up.sin(), turn.sin() * up.cos());
            let (near, far) = LAYERS[n % 4];
            let part = part(near, far);
            let (camera, projection) =
                eye(Vec3::new(some(1.3), 0.2, some(0.9)) * 300.0, round(n as f32 * 0.37, some(0.23) * 1.5));
            let light = round(n as f32 * 0.07, -0.1 - some(0.31).abs() * 1.4);
            let sun = GlobalTransform::from(Transform::default().looking_to(light, Vec3::Y));
            let walls = Walls::around(&part, &camera, &projection, &sun, 0.05);
            let corner = projection.get_frustum_corners(-1.0, -2.0)[1];
            let ahead = near + (far - near) * some(0.71).abs();
            let spot = Vec3::new(corner.x * some(0.53), corner.y * some(0.47), -1.0) * ahead;
            let spot = camera.transform_point(spot);
            if !(part.lowest..=part.highest).contains(&spot.y) {
                continue;
            }
            seen += 1;
            let walls = walls.expect("that spot is in it");
            let (place, size) = house(Vec3::ZERO);
            let middle = place.transform_point(size.center.into());
            let toward = spot - light * (some(0.19).abs() * 900.0) - middle;
            let (place, size) = (Transform::from_translation(toward).with_rotation(place.rotation()).into(), size);
            assert!(walls.hold(&place, &size), "{n}: {toward} throws a shadow on {spot}, {ahead} m off, but is left out");
        }
        assert!(seen > 8_000, "only {seen} of them had a spot to look at");
    }

    #[test]
    fn what_throws_none_there_is_left_out() {
        // The sun is high up in the south, and the camera looks north, along the ground.
        let sun = GlobalTransform::from(Transform::default().looking_to(Vec3::new(0.0, -1.0, -1.0), Vec3::Y));
        let (camera, projection) = eye(Vec3::new(0.0, 10.0, 0.0), Vec3::NEG_Z);
        let part = |(near, far)| Part { lowest: -5.0, highest: 30.0, ..part(near, far) };
        let [close, .., off] = LAYERS.map(|layer| Walls::around(&part(layer), &camera, &projection, &sun, 1.0).unwrap());
        let holds = |walls: &Walls, x: f32, y: f32, z: f32| {
            let (place, size) = house(Vec3::new(x, y, z));
            walls.hold(&place, &size)
        };
        assert!(holds(&close, 0.0, 0.0, -30.0) && !holds(&off, 0.0, 0.0, -30.0), "close by, only in the first");
        assert!(!holds(&close, 0.0, 0.0, -600.0) && holds(&off, 0.0, 0.0, -600.0), "far off, only in the last");
        assert!(holds(&close, 0.0, 60.0, 30.0), "behind the camera, but so high that its shadow falls in front of it");
        assert!(!holds(&close, 0.0, 0.0, 40.0) && !holds(&off, 0.0, 0.0, 40.0), "behind it on the ground");
        assert!(!holds(&off, 900.0, 0.0, -450.0), "beside the picture");
        // The other way round, with the sun ahead, what is close by lies on the line from the last layer to the sun's back.
        let (camera, projection) = eye(Vec3::new(0.0, 10.0, 0.0), Vec3::Z);
        let off = Walls::around(&part(LAYERS[3]), &camera, &projection, &sun, 1.0).unwrap();
        assert!(!holds(&off, 0.0, 0.0, 60.0) && holds(&off, 0.0, 0.0, 700.0) && holds(&off, 0.0, 300.0, 900.0));
    }

    #[test]
    fn nothing_is_left_out_of_a_layer_that_nobody_can_judge() {
        let (camera, projection) = eye(Vec3::ZERO, Vec3::NEG_Z);
        let empty = Part { near: 1.0, far: 9.0, lowest: f32::MAX, highest: f32::MIN };
        assert!(Walls::around(&empty, &camera, &projection, &GlobalTransform::default(), 1.0).is_none());
    }

    #[test]
    fn a_layer_reaches_as_low_and_as_high_as_what_is_seen_in_it() {
        let config = CascadeShadowConfig { bounds: vec![45.0, 145.0], overlap_proportion: 0.2, minimum_distance: 0.1 };
        let mut parts: Vec<_> = stretches(&config).collect();
        assert_eq!((parts[1].near, parts[1].far), (36.0, 145.0), "it begins where the one before is mixed with it");
        let (camera, _) = eye(Vec3::ZERO, Vec3::NEG_Z);
        for at in [Vec3::new(0.0, -30.0, -100.0), Vec3::new(9.0, 40.0, -70.0), Vec3::new(0.0, 500.0, -300.0)] {
            let (place, size) = house(at);
            reach(&mut parts, &camera, &place, &size, BEYOND);
        }
        assert_eq!((parts[1].lowest, parts[1].highest), (-30.0 - BEYOND, 44.0 + BEYOND));
        assert!(parts[0].lowest > parts[0].highest, "nothing is as near as that");
    }
}
