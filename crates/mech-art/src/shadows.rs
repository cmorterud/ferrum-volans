//! What casts the sun's shadows. A shadow shows an outline and nothing of the detail inside it, but
//! the detailed models would be drawn into the shadow maps in full, up to four times a frame. So
//! each model gets a simple shape of its own that is only ever drawn there.
//!
//! The shapes are made from the models as those appear, so no model has to bring one along.

use bevy::{asset::AssetId, asset::RenderAssetUsages};
use bevy::{
    camera::visibility::RenderLayers,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::Face,
};

use crate::{
    loose,
    models::{BETWEEN_FRAMES, Models},
    places::keelrest::SeabedMaterial,
    severed,
    surfaces::{BattleMaterial, ColonyMaterial, FrostMaterial},
};

/// What the sun sees and no camera does.
const LAYER: usize = 9;

/// A shape that is only there to cast a shadow.
#[derive(Component)]
pub struct Caster;

/// The layers of a light whose shadows the shapes cast.
pub fn layers() -> RenderLayers {
    RenderLayers::layer(0).with(LAYER)
}

#[derive(Resource, Default)]
pub(crate) struct Shapes {
    paint: Option<Handle<StandardMaterial>>,
    /// By the meshes each was made from.
    made: HashMap<Vec<AssetId<Mesh>>, Option<Handle<Mesh>>>,
}

impl Shapes {
    /// The shape for a thing of these meshes, sorted, which is worked out once. Do that early for what first shows in
    /// the middle of a fight: all those of a mech together take most of a frame.
    pub(crate) fn of(&mut self, parts: &[AssetId<Mesh>], meshes: &mut Assets<Mesh>) -> Option<Handle<Mesh>> {
        if let Some(known) = self.made.get(parts) {
            return known.clone();
        }
        let shape = simple(parts.iter().filter_map(|mesh| meshes.get(*mesh))).map(|simple| {
            let triangles = |mesh: &Mesh| mesh.indices().map_or(0, |all| all.len() / 3);
            let before: usize = parts.iter().filter_map(|mesh| meshes.get(*mesh)).map(triangles).sum();
            debug!("a shadow of {} triangles for a model of {before}", triangles(&simple));
            meshes.add(simple)
        });
        self.made.insert(parts.to_vec(), shape.clone());
        shape
    }
}

impl Shapes {
    /// What all of them are drawn with.
    pub(crate) fn paint(&mut self, materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
        // Only the far side of a shape casts. The near side is not exactly where the model's is, and
        // would shade it in patches.
        let paint = || materials.add(StandardMaterial { cull_mode: Some(Face::Front), ..default() });
        self.paint.get_or_insert_with(paint).clone()
    }
}

/// A shape that casts a shadow and is seen by nobody.
pub(crate) fn cast(shape: Handle<Mesh>, paint: Handle<StandardMaterial>) -> impl Bundle {
    (Caster, Mesh3d(shape), MeshMaterial3d(paint), RenderLayers::layer(LAYER))
}

/// What gives new things their shapes. Before it has, they still cast shadows of their own.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct TakeOver;

/// It gets its shape in a later frame, and casts no shadow until then. Its own would need steps that the graphics card
/// has never prepared.
#[derive(Component)]
pub(crate) struct Unshaped;

/// Something newly drawn that would cast its own shadow.
type New = (
    Or<((Added<Mesh3d>, Without<NotShadowCaster>), With<Unshaped>)>,
    Without<Caster>,
    // They fly about, and are simple as they are.
    Without<loose::Piece>,
    Or<(
        With<MeshMaterial3d<BattleMaterial>>,
        With<MeshMaterial3d<ColonyMaterial>>,
        With<MeshMaterial3d<StandardMaterial>>,
        With<MeshMaterial3d<FrostMaterial>>,
        With<MeshMaterial3d<SeabedMaterial>>,
    )>,
);

/// Takes the shadows over from whatever has just been put together under `parent`s. The parts of
/// one thing have the same parent and the same place, and share one shape.
pub(crate) fn take_over(
    mut commands: Commands,
    new: Query<(Entity, &Mesh3d, &Transform, &ChildOf), New>,
    mut shapes: ResMut<Shapes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut models: Option<ResMut<Models>>,
) {
    let mut things: HashMap<(Entity, [u32; 12]), (Transform, Vec<(Entity, AssetId<Mesh>)>)> = HashMap::default();
    for (entity, mesh, place, parent) in &new {
        // What gets its mesh later is left alone.
        if mesh.0 == Handle::default() {
            continue;
        }
        let key = place.compute_affine().to_cols_array().map(f32::to_bits);
        things.entry((parent.0, key)).or_insert_with(|| (*place, Vec::new())).1.push((entity, mesh.0.id()));
    }
    if things.is_empty() {
        return;
    }
    let (since, gently, mut left) = (severed::stopwatch(), models.as_ref().is_some_and(|models| models.gently), false);
    // Those of a place that was left.
    shapes.made.retain(|of, _| of.iter().all(|mesh| meshes.contains(*mesh)));
    let paint = shapes.paint(&mut materials);
    for ((parent, _), (place, mut parts)) in things {
        let making = models.as_ref().is_some_and(|models| parts.iter().any(|(_, mesh)| models.is_making(*mesh)));
        let can_wait = parts.iter().all(|(_, mesh)| meshes.get(*mesh).is_none_or(is_kept));
        if making || gently && can_wait && since.elapsed() > BETWEEN_FRAMES {
            parts.iter().for_each(|(part, _)| _ = commands.entity(*part).insert((Unshaped, NotShadowCaster)));
            left = true;
            continue;
        }
        parts.sort_unstable_by_key(|(_, mesh)| *mesh);
        let of: Vec<_> = parts.iter().map(|(_, mesh)| *mesh).collect();
        let shape = shapes.of(&of, &mut meshes);
        for (part, _) in parts {
            let mut part = commands.entity(part);
            part.remove::<Unshaped>();
            if shape.is_some() {
                part.insert(NotShadowCaster);
            } else {
                part.remove::<NotShadowCaster>();
            }
        }
        let Some(shape) = shape else { continue };
        commands.spawn((cast(shape, paint.clone()), place, ChildOf(parent)));
    }
    if let Some(models) = &mut models {
        models.bypass_change_detection().shaping = left;
    }
}

/// Whether its corners can still be read in a later frame. Those of some are then on the graphics card alone.
fn is_kept(mesh: &Mesh) -> bool {
    mesh.asset_usage.contains(RenderAssetUsages::MAIN_WORLD)
}

/// One mesh with the outline of several and few of their triangles: all corners that lie in one
/// small cell become the one furthest out. Nothing if they hold no triangles that can be read.
pub(crate) fn simple<'a>(parts: impl Iterator<Item = &'a Mesh>) -> Option<Mesh> {
    let (mut corners, mut triangles) = (Vec::<Vec3>::new(), Vec::<[u32; 3]>::new());
    for mesh in parts {
        let at = mesh.try_attribute_option(Mesh::ATTRIBUTE_POSITION).ok()??;
        let VertexAttributeValues::Float32x3(at) = at else { return None };
        let first = corners.len() as u32;
        corners.extend(at.iter().copied().map(Vec3::from));
        let index: Vec<u32> = mesh.try_indices().ok()?.iter().map(|corner| first + corner as u32).collect();
        triangles.extend(index.as_chunks::<3>().0);
    }
    let low = corners.iter().copied().reduce(Vec3::min)?;
    let high = corners.iter().copied().reduce(Vec3::max)?;
    let (middle, half) = ((low + high) / 2.0, ((high - low) / 2.0).max(Vec3::splat(0.001)));
    let cell = (half.max_element() / 28.0).clamp(0.12, 2.0);

    // Which corner each cell keeps, and which cell each corner is in.
    let mut cells: HashMap<IVec3, u32> = HashMap::default();
    let mut kept: Vec<Vec3> = Vec::new();
    let out = |at: Vec3| ((at - middle) / half).length_squared();
    let to: Vec<u32> = corners
        .iter()
        .map(|&at| {
            let index = *cells.entry(((at - low) / cell).floor().as_ivec3()).or_insert_with(|| {
                kept.push(at);
                kept.len() as u32 - 1
            });
            if out(at) > out(kept[index as usize]) {
                kept[index as usize] = at;
            }
            index
        })
        .collect();
    let mut left: Vec<[u32; 3]> = triangles
        .into_iter()
        .map(|corners| corners.map(|corner| to[corner as usize]))
        .filter(|[a, b, c]| a != b && b != c && a != c)
        .map(|[a, b, c]| {
            // The same triangle always begins at the same corner, so that doubles can be told.
            let least = a.min(b).min(c);
            if least == a {
                [a, b, c]
            } else if least == b {
                [b, c, a]
            } else {
                [c, a, b]
            }
        })
        .collect();
    left.sort_unstable();
    left.dedup();
    let simple = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, kept.iter().map(Vec3::to_array).collect::<Vec<_>>())
        .with_inserted_indices(Indices::U32(left.into_iter().flatten().collect()));
    Some(simple)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_keeps_the_outline_and_drops_the_detail() {
        // A 20 m block and hundreds of small bumps on it.
        let block = Mesh::from(Cuboid::from_length(20.0));
        let bump = |i: i32| Vec3::new((i % 20) as f32 * 0.9 - 8.0, 9.9, (i / 20) as f32 * 0.9 - 8.0);
        let bumps: Vec<Mesh> =
            (0..400).map(|i| Mesh::from(Sphere::new(0.15)).transformed_by(Transform::from_translation(bump(i)))).collect();
        let detailed: usize = bumps.iter().map(|mesh| mesh.indices().unwrap().len() / 3).sum();
        let made = simple(std::iter::once(&block).chain(&bumps)).unwrap();
        assert!(made.indices().unwrap().len() / 3 < detailed / 20);
        let Some(VertexAttributeValues::Float32x3(at)) = made.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
        for corner in [Vec3::splat(10.0), Vec3::splat(-10.0), Vec3::new(10.0, -10.0, 10.0)] {
            assert!(at.contains(&corner.to_array()), "{corner} is gone");
        }
        assert!(simple(std::iter::empty()).is_none());
    }

    /// This once ended the game on the way to a fight.
    #[test]
    fn what_only_the_graphics_card_holds_has_no_shape_and_is_not_put_off() {
        let mut mesh = Mesh::from(Cuboid::from_length(20.0));
        assert!(is_kept(&mesh) && simple(std::iter::once(&mesh)).is_some());
        mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
        assert!(!is_kept(&mesh) && simple(std::iter::once(&mesh)).is_some());
        mesh.take_gpu_data().unwrap();
        assert!(simple(std::iter::once(&mesh)).is_none());
    }
}
