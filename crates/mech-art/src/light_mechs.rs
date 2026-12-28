//! The light mechs of a battle, as models. All of a kind share every mesh, and all of a side one paint, so a
//! crowd of them costs the graphics card hardly more than one.

use crate::models::Workshop;
use crate::shadows::{self, Shapes};
use crate::surfaces::{self, BattleMaterial, LIONFISH, Livery, MECH_PAINTED, RABBLE, RIVAL};
use bevy::{camera::primitives::MeshAabb as _, mesh::MeshTag, platform::collections::HashMap, prelude::*};

/// One piece, in its own space: its joint is at the origin.
#[derive(Clone)]
pub struct Model {
    pub mesh: Handle<Mesh>,
    /// What casts its shadow. What glows casts none.
    pub shadow: Option<Handle<Mesh>>,
    /// The box round it, by its least and its greatest corner.
    pub bounds: (Vec3, Vec3),
    /// What of it sticks out farthest, all around: enough to tell what it would lie on.
    pub corners: Vec<Vec3>,
}

/// All pieces by the names that `light_mechs.py` and `flyers.py` give them, and what they are painted with.
#[derive(Resource, Clone)]
pub struct Models {
    pieces: HashMap<String, Model>,
    /// In the colors of the full mechs they follow: friends, and foes.
    pub paints: [Handle<BattleMaterial>; 2],
    /// What foes that nobody pilots are painted with.
    pub rabble: Handle<BattleMaterial>,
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

/// Of these points, the one that is farthest out in each of 26 directions.
pub fn corners(points: &[Vec3]) -> Vec<Vec3> {
    let along = [-1.0, 0.0, 1.0];
    let ways = along.iter().flat_map(|x| along.iter().flat_map(move |y| along.map(|z| Vec3::new(*x, *y, z))));
    let far = |way: Vec3| points.iter().copied().max_by(|a, b| a.dot(way).total_cmp(&b.dot(way)));
    ways.filter(|way| *way != Vec3::ZERO).filter_map(far).collect()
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
            let drawn = self.meshes.get(&mesh)?;
            let bounds = drawn.get_aabb()?;
            let points = drawn.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|points| points.as_float3()).unwrap_or(&[]);
            let corners = corners(&points.iter().copied().map(Vec3::from_array).collect::<Vec<_>>());
            let shadow = (slot == MECH_PAINTED).then(|| Shapes::of(&mut self.shadows, &[mesh.id()], &mut self.meshes)).flatten();
            Some((name, Model { mesh, shadow, bounds: (bounds.min().into(), bounds.max().into()), corners }))
        });
        let pieces = pieces.collect();
        let mut paint =
            |livery: &Livery| self.battle.add(surfaces::mech(MECH_PAINTED, livery, &self.models.textures, &self.scars));
        Models { pieces, paints: [paint(&LIONFISH), paint(&RIVAL)], rabble: paint(&RABBLE), shade }
    }
}
