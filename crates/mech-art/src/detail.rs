//! Fewer triangles for what is far away. The models carry bolts, vents and chamfers that are
//! smaller than a pixel from across the arena, and cost as much there as they do close up. So each
//! mesh gets a few simpler versions at load, each with a known error in meters, and is drawn with
//! the simplest one whose error is less than a pixel from where the camera is.

use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use meshopt::{SimplifyOptions, VertexDataAdapter, simplify_with_attributes_and_locks};
use std::sync::Arc;

/// How far off, in meters, a surface of each simpler version may be.
const ERRORS: [f32; 4] = [0.1, 0.25, 0.65, 1.7];
/// The most of a pixel that this may come to. In between, whatever is shown stays, so that nothing
/// goes back and forth.
const PIXELS: [f32; 2] = [0.5, 0.65];
/// How much of the error a surface may use up by looking different: the change of its normal, of its
/// place in the picture on it, and of its paint, that each count as much as all of the error.
const LOOKS: [f32; 3] = [1.0, 1.0, 0.33];
/// A version is only worth having with this share of the triangles of the one before it.
const WORTH: f32 = 0.8;
/// Not everything has to be looked at in every frame: nothing gets far in this many.
const TURNS: u32 = 4;

/// A mesh with its simpler versions, and the box it fills.
#[derive(Debug)]
struct Versions {
    low: Vec3,
    high: Vec3,
    /// From the whole mesh, with no error, to the simplest one.
    all: Vec<(f32, Handle<Mesh>)>,
}

#[derive(Resource, Default)]
pub struct Details {
    of: HashMap<AssetId<Mesh>, Arc<Versions>>,
    /// Draws everything in full. The profile uses it.
    pub full: bool,
    turn: u32,
}

/// Is drawn with one of its versions.
#[derive(Component)]
pub(crate) struct Distant {
    versions: Arc<Versions>,
    shown: usize,
}

impl Details {
    pub(crate) fn add(&mut self, whole: AssetId<Mesh>, simpler: Vec<(f32, Mesh)>, meshes: &mut Assets<Mesh>) {
        let corners = meshes.get(whole).and_then(|mesh| mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3());
        let (Some(corners), false) = (corners, simpler.is_empty()) else { return };
        let (low, high) = corners.iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), corner| {
            let corner = Vec3::from(*corner);
            (low.min(corner), high.max(corner))
        });
        let Some(handle) = meshes.get_strong_handle(whole) else { return };
        let mut all = vec![(0.0, handle)];
        all.extend(simpler.into_iter().map(|(error, mesh)| (error, meshes.add(mesh))));
        self.of.insert(whole, Arc::new(Versions { low, high, all }));
    }
}

/// Whatever is put up with a mesh that has versions uses them from then on.
pub(crate) fn begin(mut commands: Commands, details: Res<Details>, new: Query<(Entity, &Mesh3d), Added<Mesh3d>>) {
    for (entity, mesh) in &new {
        if let Some(versions) = details.of.get(&mesh.0.id()) {
            commands.entity(entity).insert(Distant { versions: versions.clone(), shown: 0 });
        }
    }
}

/// Only what no longer casts its own shadow: the shapes for that are made from the whole meshes.
pub(crate) fn choose(
    mut details: ResMut<Details>,
    camera: Single<(&Camera, &Projection, &GlobalTransform), With<Camera3d>>,
    mut drawn: Query<(Entity, &GlobalTransform, &mut Distant, &mut Mesh3d), With<NotShadowCaster>>,
) {
    let (camera, projection, eye) = *camera;
    let (Some(size), Projection::Perspective(lens)) = (camera.physical_viewport_size(), projection) else { return };
    // How many meters a pixel covers, a meter away.
    let pixel = 2.0 * (lens.fov / 2.0).tan() / size.y.max(1) as f32;
    let (eye, full) = (eye.translation(), details.full);
    details.turn = (details.turn + 1) % TURNS;
    let turn = details.turn;
    drawn.par_iter_mut().for_each(|(entity, place, mut distant, mut mesh)| {
        if entity.index_u32() % TURNS != turn {
            return;
        }
        let versions = &distant.versions;
        let near = place.affine().inverse().transform_point3(eye).clamp(versions.low, versions.high);
        let away = place.transform_point(near).distance(eye);
        let shown = if full { 0 } else { pick(&versions.all, distant.shown, away * pixel) };
        if shown != distant.shown {
            mesh.0 = distant.versions.all[shown].1.clone();
            distant.shown = shown;
        }
    });
}

/// The version to show where a pixel covers `pixel` meters, if `shown` is what is there now.
fn pick<T>(versions: &[(f32, T)], shown: usize, pixel: f32) -> usize {
    let best = |most: f32| versions.iter().rposition(|(error, _)| *error <= most * pixel).unwrap_or(0);
    // Never one that is too coarse, and a finer one only once it has to be.
    shown.clamp(best(PIXELS[0]), best(PIXELS[1]))
}

/// Simpler versions of a mesh with the error of each. None if there is little to leave out.
pub(crate) fn simpler(mesh: &Mesh) -> Vec<(f32, Mesh)> {
    let mut made = Vec::new();
    let (Some(VertexAttributeValues::Float32x3(at)), Some(VertexAttributeValues::Float32x3(normals)), Some(indices)) =
        (mesh.attribute(Mesh::ATTRIBUTE_POSITION), mesh.attribute(Mesh::ATTRIBUTE_NORMAL), mesh.indices())
    else {
        return made;
    };
    let (uvs, paint) = (mesh.attribute(Mesh::ATTRIBUTE_UV_0), mesh.attribute(Mesh::ATTRIBUTE_COLOR));
    let own = mesh.attribute(Mesh::ATTRIBUTE_UV_1);
    let looks: Vec<[f32; 8]> = (0..at.len())
        .map(|corner| {
            let [x, y, z] = normals[corner];
            let [u, v] = if let Some(VertexAttributeValues::Float32x2(uvs)) = uvs { uvs[corner] } else { [0.0; 2] };
            let shade = if let Some(VertexAttributeValues::Float32x4(paint)) = paint { paint[corner][0] } else { 0.0 };
            // Joined pieces: what is rough stays apart from what is smooth.
            let [rough, metal] = if let Some(VertexAttributeValues::Float32x2(paint)) = own { paint[corner] } else { [0.0; 2] };
            [x, y, z, u, v, shade, rough, metal]
        })
        .collect();
    let indices: Vec<u32> = indices.iter().map(|corner| corner as u32).collect();
    let bytes: Vec<u8> = at.iter().flatten().flat_map(|number| number.to_ne_bytes()).collect();
    let Ok(corners) = VertexDataAdapter::new(&bytes, size_of::<[f32; 3]>(), 0) else { return made };
    // The same place is in the mesh once for each face around it, lit and painted as that face is.
    let mut same: HashMap<[u32; 3], Vec<u32>> = HashMap::default();
    for (index, at) in at.iter().enumerate() {
        same.entry(at.map(f32::to_bits)).or_default().push(index as u32);
    }
    // Edges between faces may go too. Bits smaller than the error, which hang on nothing, vanish.
    let options = SimplifyOptions::ErrorAbsolute | SimplifyOptions::Permissive | SimplifyOptions::Prune;
    let free = vec![false; at.len()];
    let mut before = indices.len();
    for error in ERRORS {
        let [normal, uv, shade] = LOOKS.map(|change| error / change);
        let weights = [normal, normal, normal, uv, uv, shade, shade, shade];
        let (looks, stride) = (looks.as_flattened(), size_of::<[f32; 8]>());
        let mut left =
            simplify_with_attributes_and_locks(&indices, &corners, looks, &weights, stride, &free, 0, error, options, None);
        if left.len() as f32 > before as f32 * WORTH {
            continue;
        }
        before = left.len();
        if left.is_empty() {
            // All of it is too small to see. A mesh can't be empty, so this one has no size.
            left = vec![indices[0]; 3];
        }
        for triangle in left.as_chunks_mut::<3>().0 {
            let [a, b, c] = triangle.map(|corner| Vec3::from(at[corner as usize]));
            let facing = (b - a).cross(c - a).normalize_or_zero();
            for corner in triangle {
                let along = |index: &u32| Vec3::from(normals[*index as usize]).dot(facing);
                let all = &same[&at[*corner as usize].map(f32::to_bits)];
                *corner = all.iter().copied().max_by(|a, b| along(a).total_cmp(&along(b))).unwrap_or(*corner);
            }
        }
        let Some(part) = only(mesh, &left) else { return Vec::new() };
        made.push((error, part));
    }
    made
}

/// The part of a mesh that these triangles use. Nothing if it has something our models don't.
fn only(mesh: &Mesh, triangles: &[u32]) -> Option<Mesh> {
    let mut kept: Vec<u32> = Vec::new();
    let mut to: HashMap<u32, u32> = HashMap::default();
    let indices = triangles
        .iter()
        .map(|&corner| {
            *to.entry(corner).or_insert_with(|| {
                kept.push(corner);
                kept.len() as u32 - 1
            })
        })
        .collect();
    let mut part = Mesh::new(mesh.primitive_topology(), RenderAssetUsages::RENDER_WORLD);
    for (attribute, values) in mesh.attributes() {
        part.insert_attribute(*attribute, picked(values, &kept)?);
    }
    part.insert_indices(Indices::U32(indices));
    Some(part)
}

fn picked(values: &VertexAttributeValues, kept: &[u32]) -> Option<VertexAttributeValues> {
    fn of<T: Copy>(all: &[T], kept: &[u32]) -> Vec<T> {
        kept.iter().map(|&index| all[index as usize]).collect()
    }
    Some(match values {
        VertexAttributeValues::Float32x2(all) => VertexAttributeValues::Float32x2(of(all, kept)),
        VertexAttributeValues::Float32x3(all) => VertexAttributeValues::Float32x3(of(all, kept)),
        VertexAttributeValues::Float32x4(all) => VertexAttributeValues::Float32x4(of(all, kept)),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_shown_is_never_too_coarse_and_does_not_flicker() {
        let versions = [(0.0, ()), (0.1, ()), (1.0, ())];
        assert_eq!(pick(&versions, 0, 0.001), 0);
        assert_eq!(pick(&versions, 2, 0.001), 0);
        assert_eq!(pick(&versions, 0, 100.0), 2);
        // Where an error of 0.1 is 0.6 pixels, both stay as they are.
        let between = 0.1 / 0.6;
        assert_eq!(pick(&versions, 0, between), 0);
        assert_eq!(pick(&versions, 1, between), 1);
        assert_eq!(pick(&versions, 2, between), 1);
    }

    #[test]
    fn a_bolt_goes_and_the_plate_it_is_on_stays() {
        let mut plate = Mesh::from(Cuboid::new(10.0, 1.0, 10.0));
        let bolt = Mesh::from(Sphere::new(0.05)).translated_by(Vec3::Y * 0.5);
        let bolts = bolt.indices().unwrap().len();
        plate.merge(&bolt).unwrap();
        let versions = simpler(&plate);
        assert_eq!(simpler(&bolt).last().unwrap().1.indices().unwrap().len(), 3);
        let (error, simple) = &versions[0];
        assert_eq!(*error, ERRORS[0]);
        assert!(simple.indices().unwrap().len() <= plate.indices().unwrap().len() - bolts);
        // Each side of the plate is still lit as that side.
        let (at, normals) = (simple.attribute(Mesh::ATTRIBUTE_POSITION), simple.attribute(Mesh::ATTRIBUTE_NORMAL));
        let (at, normals) = (at.unwrap().as_float3().unwrap(), normals.unwrap().as_float3().unwrap());
        let corners: Vec<usize> = simple.indices().unwrap().iter().collect();
        for &[a, b, c] in corners.as_chunks::<3>().0 {
            let place = |corner: usize| Vec3::from(at[corner]);
            let facing = (place(b) - place(a)).cross(place(c) - place(a)).normalize();
            assert!([a, b, c].iter().all(|&corner| Vec3::from(normals[corner]).dot(facing) > 0.99));
        }
    }
}
