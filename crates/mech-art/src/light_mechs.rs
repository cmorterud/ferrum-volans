//! The light mechs of a battle, as models. All of a kind share every mesh, and all of a side one paint, so a
//! crowd of them costs the graphics card hardly more than one.

use crate::models::Workshop;
use crate::shadows::{self, Shapes};
use crate::surfaces::{self, BattleMaterial, LIONFISH, Livery, MECH_PAINTED, RIVAL};
use bevy::{camera::primitives::MeshAabb as _, mesh::MeshTag, platform::collections::HashMap, prelude::*};

/// One piece, in its own space: its joint is at the origin.
#[derive(Clone)]
pub struct Model {
    pub mesh: Handle<Mesh>,
    /// What casts its shadow. What glows casts none.
    pub shadow: Option<Handle<Mesh>>,
    /// The box round it, by its least and its greatest corner.
    pub bounds: (Vec3, Vec3),
}

/// All pieces by the names that `light_mechs.py` gives them, and what they are painted with.
#[derive(Resource, Clone)]
pub struct Models {
    pieces: HashMap<String, Model>,
    /// In the colors of the full mechs they follow: friends, and foes.
    pub paints: [Handle<BattleMaterial>; 2],
    pub shade: Handle<StandardMaterial>,
}

impl Models {
    pub fn piece(&self, name: &str) -> Option<&Model> {
        self.pieces.get(name)
    }

    /// Something that casts this shadow and isn't seen.
    pub fn cast(&self, shadow: Handle<Mesh>) -> impl Bundle + use<> {
        shadows::cast(shadow, self.shade.clone())
    }
}

/// What [`MeshTag`] says of a piece: how damaged it is, and how bright a hit still flashes on it, each from 0 to 1.
pub fn tag(damage: f32, flash: f32) -> MeshTag {
    let byte = |share: f32| (share.clamp(0.0, 1.0) * 255.0) as u32;
    MeshTag::new(byte(damage) | byte(flash) << 16)
}

impl Workshop<'_> {
    /// Everything that light mechs are made of. Only once the models are ready.
    pub fn light_mechs(&mut self, paints: &mut Assets<StandardMaterial>) -> Models {
        let shade = self.shadows.paint(paints);
        let made = self.light_pieces();
        let pieces = made.into_iter().filter_map(|(name, mesh, slot)| {
            let bounds = self.meshes.get(&mesh)?.get_aabb()?;
            let shadow = (slot == MECH_PAINTED).then(|| Shapes::of(&mut self.shadows, &[mesh.id()], &mut self.meshes)).flatten();
            Some((name, Model { mesh, shadow, bounds: (bounds.min().into(), bounds.max().into()) }))
        });
        let pieces = pieces.collect();
        let mut paint =
            |livery: &Livery| self.battle.add(surfaces::mech(MECH_PAINTED, livery, &self.models.textures, &self.scars));
        Models { pieces, paints: [paint(&LIONFISH), paint(&RIVAL)], shade }
    }
}
