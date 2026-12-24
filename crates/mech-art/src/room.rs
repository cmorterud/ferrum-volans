//! Room on the graphics card for models that only come up in the middle of a fight.
//!
//! Bevy keeps all models whose corners are of the same make in one buffer. When that is full, a larger one takes its place
//! and everything is copied over, which holds up the game for as long as it takes: twice the time of a frame on a T4 for what
//! the mechs are made of. What a blade cuts, or a blast blows open, is what first fills it up. So while an arena loads
//! something large is put there, and taken away again before the fight begins. The room that it had stays.

use bevy::mesh::{Indices, MeshVertexAttribute, PrimitiveTopology, VertexAttributeValues, VertexFormat};
use bevy::{asset::RenderAssetUsages, platform::collections::HashMap, prelude::*};

/// Corners that there is room for. Both halves of what a blade cuts of one mech have up to 125,000.
const ROOM: usize = 200_000;
/// A buffer with fewer corners than this is copied in no time.
const LARGE: usize = 60_000;

/// Takes the room that may be needed, for each make of model that there is much of. It is there once these are gone again.
pub fn take(meshes: &mut Assets<Mesh>) -> Vec<Handle<Mesh>> {
    let mut makes: HashMap<Vec<_>, (usize, Vec<(MeshVertexAttribute, VertexFormat)>)> = HashMap::default();
    for (_, mesh) in meshes.iter() {
        // What can't be read here can't be cut either.
        let Ok(attributes) = mesh.try_attributes() else { continue };
        let make: Vec<_> = attributes.map(|(attribute, values)| (*attribute, VertexFormat::from(values))).collect();
        let known = makes.entry(make.iter().map(|(attribute, _)| attribute.id).collect()).or_insert((0, make));
        known.0 += mesh.count_vertices();
    }
    let large = makes.into_values().filter(|(corners, _)| *corners > LARGE);
    large.filter_map(|(_, make)| nothing(&make)).map(|mesh| meshes.add(mesh)).collect()
}

/// A model of this make that takes up room and shows nothing.
fn nothing(make: &[(MeshVertexAttribute, VertexFormat)]) -> Option<Mesh> {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    for (attribute, format) in make {
        let values = match format {
            VertexFormat::Float32x2 => VertexAttributeValues::Float32x2(vec![[0.0; 2]; ROOM]),
            VertexFormat::Float32x3 => VertexAttributeValues::Float32x3(vec![[0.0; 3]; ROOM]),
            VertexFormat::Float32x4 => VertexAttributeValues::Float32x4(vec![[0.0; 4]; ROOM]),
            VertexFormat::Unorm16x4 => VertexAttributeValues::Unorm16x4(vec![[0; 4]; ROOM]),
            _ => return None,
        };
        mesh.insert_attribute(*attribute, values);
    }
    Some(mesh.with_inserted_indices(Indices::U32(vec![0; ROOM * 3])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_room_for_what_there_is_much_of() {
        let mut meshes = Assets::<Mesh>::default();
        let many = Mesh::from(Cuboid::default()).with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, vec![[0.0f32; 4]; 24]);
        for _ in 0..=LARGE / 24 {
            meshes.add(many.clone());
        }
        meshes.add(Cuboid::default());
        let taken = take(&mut meshes);
        assert_eq!(taken.len(), 1, "there is only one cube without tangents");
        let room = meshes.get(&taken[0]).unwrap();
        assert_eq!(room.count_vertices(), ROOM);
        let make = |mesh: &Mesh| {
            mesh.attributes().map(|(attribute, values)| (attribute.id, values.into())).collect::<Vec<(_, VertexFormat)>>()
        };
        assert_eq!(make(room), make(&many));
    }
}
