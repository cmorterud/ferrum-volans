//! Joins the pieces of a model that differ only in how they are painted. A building comes as a
//! piece for each material, up to ten, and most of those are the same pictures in another color. As
//! one mesh they are one thing to keep track of and to draw instead of five, in the picture and in
//! each layer of shadows. Every corner carries its own paint instead.

use bevy::{
    asset::{AssetId, RenderAssetUsages},
    math::Affine2,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

/// What two materials have to share for their pieces to be joined: color, roughness and bumps.
pub(crate) type Pictures = [AssetId<Image>; 3];

/// All that joined pieces may differ in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Paint {
    pub color: Vec3,
    /// For a building how rough and how metallic it is. For a mech, whose paints can be changed, the
    /// number of the paint in its material, and nothing.
    pub more: [f32; 2],
}

/// The pictures and the paint of a material, unless there is more to it than that.
pub(crate) fn paint_of(material: &StandardMaterial) -> Option<(Pictures, Paint)> {
    let plain = StandardMaterial::default();
    let nothing_more = material.emissive == LinearRgba::BLACK
        && material.emissive_texture.is_none()
        && material.occlusion_texture.is_none()
        && material.alpha_mode == AlphaMode::Opaque
        && material.reflectance == plain.reflectance
        && material.clearcoat == 0.0
        && material.depth_bias == 0.0
        && material.cull_mode == plain.cull_mode
        && !material.unlit
        && !material.double_sided
        && material.uv_transform == Affine2::IDENTITY;
    let pictures = [&material.base_color_texture, &material.metallic_roughness_texture, &material.normal_map_texture];
    let [Some(color), Some(rough), Some(bumps)] = pictures else { return None };
    let paint =
        Paint { color: material.base_color.to_linear().to_vec3(), more: [material.perceptual_roughness, material.metallic] };
    nothing_more.then_some(([color.id(), rough.id(), bumps.id()], paint))
}

/// The same material without a paint, for joined pieces, which bring their own.
pub(crate) fn unpainted(material: StandardMaterial) -> StandardMaterial {
    StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 1.0, metallic: 1.0, ..material }
}

/// One mesh of several, each in its paint: its color goes over the colors of the corners, and the
/// rest into the second texture coordinates, where the shaders look for it. Nothing if one is not the kind of mesh our models have.
pub(crate) fn join(pieces: &[(Mesh, Paint)]) -> Option<Mesh> {
    let (mut at, mut out, mut uv) = (Vec::<[f32; 3]>::new(), Vec::<[f32; 3]>::new(), Vec::<[f32; 2]>::new());
    let (mut colors, mut own, mut index) = (Vec::<[f32; 4]>::new(), Vec::<[f32; 2]>::new(), Vec::<u32>::new());
    for (mesh, paint) in pieces {
        let first = at.len() as u32;
        let known = [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL, Mesh::ATTRIBUTE_UV_0, Mesh::ATTRIBUTE_COLOR];
        if mesh.attributes().any(|(attribute, _)| known.iter().all(|known| known.id != attribute.id)) {
            return None;
        }
        let Some(VertexAttributeValues::Float32x3(more)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { return None };
        at.extend(more);
        let Some(VertexAttributeValues::Float32x3(more)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else { return None };
        out.extend(more);
        let Some(VertexAttributeValues::Float32x2(more)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else { return None };
        uv.extend(more);
        let Some(VertexAttributeValues::Float32x4(more)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else { return None };
        colors.extend(more.iter().map(|&[r, g, b, a]| {
            let [r, g, b] = (Vec3::new(r, g, b) * paint.color).to_array();
            [r, g, b, a]
        }));
        own.resize(at.len(), paint.more);
        index.extend(mesh.indices()?.iter().map(|corner| first + corner as u32));
    }
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, out)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, own)
        .with_inserted_indices(Indices::U32(index));
    Some(mesh)
}

/// Paints joined pieces anew. For each it takes how many corners it has, its paint and the new one.
pub(crate) fn repaint(joined: &mut Mesh, pieces: &[(usize, Paint, Paint)]) {
    let ranges = || {
        pieces.iter().scan(0, |first, (corners, old, new)| {
            *first += corners;
            Some((*first - corners..*first, old, new))
        })
    };
    if let Some(VertexAttributeValues::Float32x4(colors)) = joined.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
        for (range, old, new) in ranges() {
            let change = new.color / old.color;
            colors[range].iter_mut().for_each(|[r, g, b, _]| [*r, *g, *b] = (Vec3::new(*r, *g, *b) * change).to_array());
        }
    }
    if let Some(VertexAttributeValues::Float32x2(own)) = joined.attribute_mut(Mesh::ATTRIBUTE_UV_1) {
        for (range, _, new) in ranges() {
            own[range].fill(new.more);
        }
    }
}

/// Takes the joined pieces of a mech apart again: each comes with the number of its paint.
pub(crate) fn apart(joined: &Mesh) -> Vec<(usize, Mesh)> {
    let Some(VertexAttributeValues::Float32x2(own)) = joined.attribute(Mesh::ATTRIBUTE_UV_1) else { return Vec::new() };
    let Some(index) = joined.indices() else { return Vec::new() };
    let index: Vec<_> = index.iter().collect();
    let (mut pieces, mut first) = (Vec::new(), 0);
    // The corners of a piece lie side by side, and so do its triangles. The rest of the number is a place.
    for corners in own.chunk_by(|a, b| a[0].round() == b[0].round()) {
        let range = first..first + corners.len();
        first = range.end;
        let mut piece = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        for (attribute, values) in joined.attributes().filter(|(attribute, _)| attribute.id != Mesh::ATTRIBUTE_UV_1.id) {
            let values = match values {
                VertexAttributeValues::Float32x2(all) => VertexAttributeValues::Float32x2(all[range.clone()].to_vec()),
                VertexAttributeValues::Float32x3(all) => VertexAttributeValues::Float32x3(all[range.clone()].to_vec()),
                VertexAttributeValues::Float32x4(all) => VertexAttributeValues::Float32x4(all[range.clone()].to_vec()),
                _ => continue,
            };
            piece.insert_attribute(*attribute, values);
        }
        let its = index.iter().filter(|corner| range.contains(corner)).map(|corner| (corner - range.start) as u32);
        pieces.push((corners[0][0].round() as usize, piece.with_inserted_indices(Indices::U32(its.collect()))));
    }
    pieces
}

/// How many meters to the side one whole number of a paint stands for. This matches battle.wesl.
const ACROSS: f32 = 40.0;

/// Tells every corner of a joined piece of a mech where it is on the whole mech, as that stands unposed,
/// so that a pattern runs on from part to part. How far to the right goes into the fraction of the
/// paint's number, and how high up takes the place of the nothing after it.
pub(crate) fn place_on_mech(mesh: &mut Mesh, pivot: Vec3) {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { return };
    let at: Vec<Vec3> = at.iter().map(|at| pivot + Vec3::from(*at)).collect();
    let Some(VertexAttributeValues::Float32x2(own)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_1) else { return };
    for (own, at) in own.iter_mut().zip(at) {
        // Less than half a number, or it would be taken for the next one.
        *own = [own[0] + (at.x / ACROSS).clamp(-0.45, 0.45), at.y];
    }
}

/// Leaves only the numbers of the paints, so that a copy can go somewhere else on the mech.
pub(crate) fn forget_place(mesh: &mut Mesh) {
    let Some(VertexAttributeValues::Float32x2(own)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_1) else { return };
    own.iter_mut().for_each(|own| *own = [own[0].round(), 0.0]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(at: f32) -> Mesh {
        let mesh = Mesh::from(Cuboid::from_length(1.0)).translated_by(Vec3::X * at);
        let corners = mesh.count_vertices();
        mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.5, 0.5, 0.5, 0.25]; corners])
    }

    #[test]
    fn each_piece_keeps_its_paint() {
        let red = Paint { color: Vec3::new(1.0, 0.2, 0.1), more: [0.8, 0.25] };
        let steel = Paint { color: Vec3::splat(0.6), more: [0.55, 1.5] };
        let joined = join(&[(piece(0.0), red), (piece(5.0), steel)]).unwrap();
        let half = piece(0.0).count_vertices();
        assert_eq!(joined.count_vertices(), half * 2);
        assert_eq!(joined.indices().unwrap().iter().max(), Some(half * 2 - 1));
        let Some(VertexAttributeValues::Float32x4(colors)) = joined.attribute(Mesh::ATTRIBUTE_COLOR) else { panic!() };
        assert_eq!((colors[0], colors[half]), ([0.5, 0.1, 0.05, 0.25], [0.3, 0.3, 0.3, 0.25]));
        let Some(VertexAttributeValues::Float32x2(own)) = joined.attribute(Mesh::ATTRIBUTE_UV_1) else { panic!() };
        assert_eq!((own[0], own[half]), ([0.8, 0.25], [0.55, 1.5]));
        let mut other = join(&[(piece(0.0), red), (piece(5.0), red)]).unwrap();
        repaint(&mut other, &[(half, red, red), (half, red, steel)]);
        let Some(VertexAttributeValues::Float32x2(own)) = other.attribute(Mesh::ATTRIBUTE_UV_1) else { panic!() };
        assert_eq!((own[0], own[half]), ([0.8, 0.25], [0.55, 1.5]));
        assert!(join(&[(Mesh::from(Cuboid::from_length(1.0)), red)]).is_none(), "it has no colors to paint over");
    }

    #[test]
    fn a_corner_knows_its_paint_and_its_place() {
        let paint = |number: f32| Paint { color: Vec3::ONE, more: [number, 0.0] };
        for pivot in [Vec3::new(-4.1, 13.0, 0.0), Vec3::new(4.1, 1.0, 0.0), Vec3::X * 90.0] {
            let mut mesh = join(&[(piece(0.0), paint(0.0)), (piece(0.0), paint(8.0))]).unwrap();
            place_on_mech(&mut mesh, pivot);
            let Some(VertexAttributeValues::Float32x2(own)) = mesh.attribute(Mesh::ATTRIBUTE_UV_1) else { panic!() };
            let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
            for (index, (own, at)) in own.iter().zip(at).enumerate() {
                let number = (own[0] + 0.5).floor();
                assert_eq!(number, if index < mesh.count_vertices() / 2 { 0.0 } else { 8.0 });
                if pivot.x < 18.0 {
                    assert!(((own[0] - number) * ACROSS - (pivot.x + at[0])).abs() < 0.001);
                }
                assert_eq!(own[1], pivot.y + at[1]);
            }
        }
    }

    #[test]
    fn a_mech_comes_apart_into_the_pieces_it_was_made_of() {
        let paint = |number: f32| Paint { color: Vec3::ONE, more: [number, 0.0] };
        let mut mesh = join(&[(piece(0.0), paint(3.0)), (piece(5.0), paint(4.0))]).unwrap();
        place_on_mech(&mut mesh, Vec3::new(-4.1, 13.0, 0.0));
        let again = apart(&mesh);
        assert_eq!(again.iter().map(|(number, _)| *number).collect::<Vec<_>>(), [3, 4]);
        assert_eq!(again[1].1.attribute(Mesh::ATTRIBUTE_POSITION), piece(5.0).attribute(Mesh::ATTRIBUTE_POSITION));
        let corners = |mesh: &Mesh| mesh.indices().unwrap().iter().collect::<Vec<_>>();
        assert_eq!(corners(&again[1].1), corners(&piece(5.0)));
    }

    #[test]
    fn what_shines_or_has_holes_is_left_alone() {
        let maps = std::array::from_fn(|_| Some(Handle::<Image>::default()));
        let [base_color_texture, metallic_roughness_texture, normal_map_texture] = maps;
        let plain = StandardMaterial { base_color_texture, metallic_roughness_texture, normal_map_texture, ..default() };
        assert!(paint_of(&plain).is_some());
        assert!(paint_of(&StandardMaterial { emissive: LinearRgba::RED, ..plain.clone() }).is_none());
        assert!(paint_of(&StandardMaterial { alpha_mode: AlphaMode::Mask(0.5), ..plain }).is_none());
    }
}
