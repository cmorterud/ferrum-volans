//! The body of a mech with nothing to draw it by: how it moves, how it holds its weapons and where their barrels are. It is
//! read straight from the models, so a test can ask where a gun really points without a window or a graphics card.

use crate::kit::{Kit, Wanted, Zone};
use crate::mech::{Mech, Piece};
use crate::models::{on_the_side_of, plain};
use crate::shape::Shape;
use bevy::{
    asset::RenderAssetUsages,
    gltf::gltf::{Gltf, Node, Primitive},
    mesh::{Indices, PrimitiveTopology},
    platform::collections::HashMap,
    prelude::*,
};
use std::path::Path;
use std::sync::Arc;

/// Reads a mech of this kit from the models in the repository. Only what is in its hands has a surface, since that says where
/// a barrel ends.
pub fn body(kit: &Kit) -> Mech {
    read(kit, |zone| matches!(zone, Zone::RightHand | Zone::LeftHand))
}

/// The same with a surface on every part of it.
pub fn whole(kit: &Kit) -> Mech {
    read(kit, |_| true)
}

fn read(kit: &Kit, has_surface: fn(Zone) -> bool) -> Mech {
    let folder = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../mech-assets/assets/models"));
    let read = |name: &str| {
        let file = std::fs::read(folder.join(name).with_extension("glb")).expect("a model that is in the repository");
        Gltf::from_slice(&file).expect("a model that can be read")
    };
    let files: Vec<Gltf> = kit.files().map(read).collect();
    let named: Vec<HashMap<&str, Node>> =
        files.iter().map(|file| file.nodes().filter_map(|node| Some((node.name()?, node))).collect()).collect();
    let parents: Vec<HashMap<&str, &str>> = named
        .iter()
        .map(|nodes| {
            nodes.iter().flat_map(|(name, node)| node.children().filter_map(|child| Some((child.name()?, *name)))).collect()
        })
        .collect();
    let pieces = kit.pieces(named[0].keys().copied(), named[1..].iter().flat_map(|nodes| nodes.keys().copied()));
    let piece = |Wanted { own, model, name, build, zone }: Wanted| {
        let has = |nodes: &HashMap<&str, Node>| nodes.contains_key(model.as_str());
        let from = if own { 1 + named[1..].iter().position(has).expect("it was named in one of them") } else { 0 };
        let node = &named[from][model.as_str()];
        Piece {
            shape: if has_surface(zone) { surface(node, files[from].blob.as_deref()) } else { Arc::default() },
            parent: parents[from].get(model.as_str()).map(|parent| on_the_side_of(&name, plain(parent))),
            name,
            rest: node.transform().decomposed().0.into(),
            bulk: build.bulk,
            entity: Entity::PLACEHOLDER,
            scars: 0,
            swing: None,
            puffers: Vec::new(),
            glows: false,
        }
    };
    let mut mech = Mech::new(pieces.into_iter().map(piece).collect());
    mech.grips = kit.grips();
    mech
}

fn surface(node: &Node, bytes: Option<&[u8]>) -> Arc<Shape> {
    let mesh = |primitive: Primitive| {
        let reader = primitive.reader(|_| bytes);
        let at: Vec<[f32; 3]> = reader.read_positions()?.collect();
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::MAIN_WORLD);
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, at);
        mesh.insert_indices(Indices::U32(reader.read_indices()?.into_u32().collect()));
        Some(mesh)
    };
    // As in `models::solid`.
    let solid = |primitive: &Primitive| !matches!(primitive.material().name(), Some("decal" | "heat"));
    let meshes: Vec<Mesh> = node.mesh().into_iter().flat_map(|mesh| mesh.primitives()).filter(solid).filter_map(mesh).collect();
    Arc::new(Shape::new(meshes.iter()))
}
