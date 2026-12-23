//! Loads the models and pictures, and puts mechs and buildings together from them.

use crate::ROOT;
use crate::kit::{Kit, Wanted};
use crate::mech::{Drive, Mech, Piece};
use crate::places::Own;
use crate::scars::Scars;
use crate::shape::Shape;
use crate::sky::{self, SkyImages};
use crate::surfaces::{self, BattleMaterial, ColonyMaterial, Livery, Textures};
use bevy::{
    asset::AssetId,
    ecs::system::SystemParam,
    gltf::{Gltf, GltfMesh, GltfNode},
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::MeshTag,
    platform::collections::HashMap,
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};
use std::sync::Arc;

/// Everything that is loaded, and how far along it is.
#[derive(Resource)]
pub struct Models {
    mech: Handle<Gltf>,
    parts: Handle<Gltf>,
    /// The weapons that take both hands.
    great: Handle<Gltf>,
    colony: Handle<Gltf>,
    arena: Handle<Gltf>,
    props: Handle<Gltf>,
    /// What only the place being fought in needs.
    place: Option<Handle<Gltf>>,
    pub textures: Textures,
    work: Option<Work>,
    /// Made as they are first needed, and then shared, so that things of one kind draw together.
    paints: HashMap<String, Handle<ColonyMaterial>>,
    /// The mech's parts as plain triangles, by name, for finding what a shot strikes.
    /// By which file they are in and their name there.
    shapes: HashMap<(bool, String), Arc<Shape>>,
    /// The files whose meshes have been prepared, and whether the pictures have.
    prepared: Vec<AssetId<Gltf>>,
    pictures: bool,
    ready: bool,
}

/// Slow preparation, done beside the game rather than in the middle of a frame.
struct Work {
    meshes: Vec<(AssetId<Mesh>, Task<Mesh>)>,
    images: Vec<(AssetId<Image>, Task<Image>)>,
}

impl Models {
    pub fn is_ready(&self) -> bool {
        self.ready
    }

    /// Goes to another place: lets go of what only the last one needed.
    pub fn go_to(&mut self, own: Own) {
        if let Some(last) = &self.place {
            self.prepared.retain(|file| *file != last.id());
        }
        // Work that has begun goes on, because most of it is on what every place needs.
        self.textures.owned = own.pictures.into_iter().collect();
        (self.place, self.pictures, self.ready) = (own.models, false, false);
    }
}

/// Starts loading. [`Models::is_ready`] says when mechs and the place can be made.
/// `own` is what only the place being fought in needs, from [`Place::own`](crate::places::Place::own).
pub fn load(commands: &mut Commands, assets: &AssetServer, own: Own) {
    commands.insert_resource(SkyImages::load(assets));
    commands.insert_resource(Models {
        mech: assets.load(format!("{ROOT}/models/mech.glb")),
        parts: assets.load(format!("{ROOT}/models/parts.glb")),
        great: assets.load(format!("{ROOT}/models/great.glb")),
        colony: assets.load(format!("{ROOT}/models/colony.glb")),
        arena: assets.load(format!("{ROOT}/models/arena.glb")),
        props: assets.load(format!("{ROOT}/models/props.glb")),
        place: own.models,
        textures: Textures::new(assets, own.pictures),
        work: None,
        paints: HashMap::default(),
        prepared: Vec::new(),
        pictures: false,
        shapes: HashMap::default(),
        ready: false,
    });
}

/// Gives the meshes the tangents that normal maps need, and the pictures their smaller copies.
/// The files leave both out to stay small.
pub fn prepare(
    models: Option<ResMut<Models>>,
    sky: Option<ResMut<SkyImages>>,
    gltfs: Res<Assets<Gltf>>,
    gmeshes: Res<Assets<GltfMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
) {
    let (Some(mut models), Some(mut sky)) = (models, sky) else { return };
    if models.ready {
        return;
    }
    let Some(work) = &mut models.work else {
        let textures = if models.pictures { Vec::new() } else { models.textures.all() };
        let files = [&models.mech, &models.parts, &models.great, &models.colony, &models.arena, &models.props];
        let ids: Vec<_> =
            files.into_iter().chain(&models.place).map(|h| h.id()).filter(|id| !models.prepared.contains(id)).collect();
        let files: Vec<_> = ids.iter().map(|id| gltfs.get(*id)).collect();
        if files.iter().any(Option::is_none) || textures.iter().any(|h| images.get(h).is_none()) || !sky.finish(&mut images) {
            return;
        }
        let pool = AsyncComputeTaskPool::get();
        let primitives = files.into_iter().flatten().flat_map(|g| &g.meshes).filter_map(|m| gmeshes.get(m));
        let meshes = primitives.flat_map(|m| &m.primitives).filter_map(|p| {
            let mut mesh = meshes.get(&p.mesh)?.clone();
            let task = pool.spawn(async move {
                if let Err(why) = mesh.generate_tangents() {
                    warn!("a model is left without a normal map: {why}");
                }
                mesh
            });
            Some((p.mesh.id(), task))
        });
        let meshes = meshes.collect();
        let images = textures.iter().filter_map(|h| {
            let mut image = images.get(h)?.clone();
            let task = pool.spawn(async move {
                sky::add_mips(&mut image);
                image
            });
            Some((h.id(), task))
        });
        let images = images.collect();
        models.work = Some(Work { meshes, images });
        models.prepared.extend(ids);
        models.pictures = true;
        return;
    };
    take_finished(&mut work.meshes, &mut meshes);
    take_finished(&mut work.images, &mut images);
    if work.meshes.is_empty() && work.images.is_empty() {
        models.work = None;
        // The fight may have gone to another place meanwhile, whose own models are then next.
        models.ready = models.pictures && models.place.as_ref().is_none_or(|own| models.prepared.contains(&own.id()));
    }
}

fn take_finished<A: Asset>(waiting: &mut Vec<(AssetId<A>, Task<A>)>, assets: &mut Assets<A>) {
    waiting.retain_mut(|(id, task)| {
        let Some(done) = block_on(poll_once(task)) else { return true };
        let _ = assets.insert(*id, done);
        false
    });
}

/// Builds things out of the loaded models. Only once [`Models::is_ready`].
#[derive(SystemParam)]
pub struct Workshop<'w> {
    pub models: ResMut<'w, Models>,
    gltfs: Res<'w, Assets<Gltf>>,
    nodes: Res<'w, Assets<GltfNode>>,
    gmeshes: Res<'w, Assets<GltfMesh>>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
    colony: ResMut<'w, Assets<ColonyMaterial>>,
    battle: ResMut<'w, Assets<BattleMaterial>>,
    pub scars: ResMut<'w, Scars>,
}

/// A piece of a mech, and about what color it is from afar.
#[derive(Component)]
pub struct MechPart(pub Vec3);

/// The names of a file's materials, which is all it says about them.
fn names(file: &Gltf) -> HashMap<AssetId<bevy::gltf::GltfMaterial>, String> {
    file.named_materials.iter().map(|(name, h)| (h.id(), name.to_string())).collect()
}

fn slot<'a>(known: &'a HashMap<AssetId<bevy::gltf::GltfMaterial>, String>, primitive: &bevy::gltf::GltfPrimitive) -> &'a str {
    &known[&primitive.material.as_ref().expect("every material in our files has a name").id()]
}

/// `millstone/gun_L` as `gun_L`.
fn plain(name: &str) -> &str {
    name.split_once('/').map_or(name, |(_, name)| name)
}

/// `parent`, but on the side that `name` is on.
fn on_the_side_of(name: &str, parent: &str) -> String {
    let base = parent.strip_suffix("_L").or(parent.strip_suffix("_R"));
    let side = name.get(name.len().saturating_sub(2)..);
    match (base, side) {
        (Some(base), Some(side @ ("_L" | "_R"))) => format!("{base}{side}"),
        _ => parent.to_string(),
    }
}

impl Workshop<'_> {
    /// A mech, under `parent`, made of these parts. Its [`Mech`] is on the entity that comes back.
    pub fn mech(&mut self, commands: &mut Commands, parent: Entity, livery: &Livery, kit: &Kit) -> Entity {
        let files = [&self.models.mech, &self.models.parts, &self.models.great].map(|file| self.gltfs.get(file).expect("loaded"));
        let known = files.map(names);
        let mut paints: HashMap<String, Handle<BattleMaterial>> = HashMap::default();
        // What each piece hangs from, by the names they have on a mech.
        let mut parents: [HashMap<String, String>; 3] = default();
        for (file, parents) in files.iter().zip(&mut parents) {
            for (name, h) in &file.named_nodes {
                for child in &self.nodes.get(h).expect("loaded").children {
                    parents.insert(self.nodes.get(child).expect("loaded").name.clone(), plain(name).to_string());
                }
            }
        }
        let owner = commands.spawn((Transform::default(), Visibility::default(), ChildOf(parent))).id();
        let mut pieces = Vec::new();
        let [default, parts, great] = files.map(|file| file.named_nodes.keys().map(|name| &**name));
        for Wanted { own, model, name, build } in kit.pieces(default, parts.chain(great)) {
            let from = if !own {
                0
            } else if files[1].named_nodes.contains_key(model.as_str()) {
                1
            } else {
                2
            };
            let node = self.nodes.get(&files[from].named_nodes[model.as_str()]).expect("loaded");
            let part = commands
                .spawn((
                    Transform::default(),
                    Visibility::default(),
                    MechPart(livery.armor.lerp(livery.accent, 0.3)),
                    ChildOf(owner),
                ))
                .id();
            for p in node.mesh.as_ref().and_then(|m| self.gmeshes.get(m)).into_iter().flat_map(|m| &m.primitives) {
                let slot = slot(&known[from], p);
                let paint = paints
                    .entry(slot.to_string())
                    .or_insert_with(|| self.battle.add(surfaces::mech(slot, livery, &self.models.textures, &self.scars)))
                    .clone();
                let mut e = commands.spawn((Mesh3d(p.mesh.clone()), MeshMaterial3d(paint), MeshTag::new(0), ChildOf(part)));
                if slot == "decal" {
                    e.insert(NotShadowCaster);
                }
            }
            let solid = |p: &&bevy::gltf::GltfPrimitive| !matches!(slot(&known[from], p), "decal" | "heat");
            let shape = self.models.shapes.entry((own, model.clone())).or_insert_with(|| {
                let mesh = node.mesh.as_ref().and_then(|m| self.gmeshes.get(m));
                let primitives = mesh.into_iter().flat_map(|m| &m.primitives).filter(solid);
                // What spins or flutters is too small to be worth a list of its own.
                let still = !["fan", "petal", "vane"].iter().any(|small| name.starts_with(small));
                Arc::new(Shape::new(primitives.filter(|_| still).filter_map(|p| self.meshes.get(&p.mesh))))
            });
            pieces.push(Piece {
                scars: if shape.is_empty() { 0 } else { self.scars.new_part() },
                shape: shape.clone(),
                // A model made for one hand hangs from the other when it is held there.
                parent: parents[from].get(&model).map(|parent| on_the_side_of(&name, parent)),
                name,
                rest: node.transform.translation,
                bulk: build.bulk,
                entity: part,
            });
        }
        commands.entity(owner).insert(Mech::new(pieces));
        owner
    }

    /// A mech that never moves again, for scenery: one mesh for each of its materials, by name. It faces -z.
    /// Pieces whose names begin with one of `lost` are gone.
    pub fn still(&self, kit: &Kit, drive: Drive, lost: &[&str]) -> Vec<(String, Mesh)> {
        let files = [&self.models.mech, &self.models.parts].map(|file| self.gltfs.get(file).expect("loaded"));
        let known = files.map(names);
        let node = |h: &Handle<GltfNode>| self.nodes.get(h).expect("loaded");
        let hangs_from = |own: usize, name: &str, model: &str| {
            let parent = files[own].named_nodes.iter().find(|(_, h)| node(h).children.iter().any(|c| node(c).name == model));
            parent.map(|(parent, _)| on_the_side_of(name, plain(parent)))
        };
        let [default, own] = files.map(|file| file.named_nodes.keys().map(|name| &**name));
        let wanted = kit.pieces(default, own);
        let pieces = wanted.iter().map(|Wanted { own, model, name, build }| Piece {
            name: name.clone(),
            parent: hangs_from(usize::from(*own), name, model),
            rest: node(&files[usize::from(*own)].named_nodes[model.as_str()]).transform.translation,
            bulk: build.bulk,
            entity: Entity::PLACEHOLDER,
            shape: Arc::default(),
            scars: 0,
        });
        let mut mech = Mech::new(pieces.collect());
        mech.drive = drive;
        (0..300).for_each(|_| mech.step(1.0 / 60.0));
        let mut whole: Vec<(String, Mesh)> = Vec::new();
        for (name, _, place) in mech.placed().filter(|(name, ..)| !lost.iter().any(|lost| name.starts_with(lost))) {
            let Some(Wanted { own, model, .. }) = wanted.iter().find(|wanted| wanted.name == name) else { continue };
            let from = usize::from(*own);
            let mesh = node(&files[from].named_nodes[model.as_str()]).mesh.as_ref().and_then(|mesh| self.gmeshes.get(mesh));
            for part in mesh.into_iter().flat_map(|mesh| &mesh.primitives) {
                let slot = slot(&known[from], part);
                let Some(mesh) = self.meshes.get(&part.mesh).map(|mesh| mesh.clone().transformed_by(place)) else { continue };
                match whole.iter_mut().find(|(its, _)| its == slot) {
                    Some((_, all)) => all.merge(&mesh).expect("the pieces of a mech have the same attributes"),
                    None => whole.push((slot.to_string(), mesh)),
                }
            }
        }
        whole
    }

    /// Colony pieces at the places given, under `parent`.
    pub fn colony(&mut self, commands: &mut Commands, parent: Entity, places: Vec<(&'static str, Transform)>) {
        let file = self.models.colony.clone();
        for (name, place) in places {
            let far = name.starts_with("ring") || name == "hub" || (name == "spoke" && place.translation.y > 700.0);
            self.building(commands, parent, &file, name, place, far);
        }
    }

    /// The arena's blocks, dressed to fill each box from `min` to `max` exactly.
    pub fn arena(&mut self, commands: &mut Commands, parent: Entity, boxes: impl Iterator<Item = (Vec3, Vec3)>) {
        let file = self.models.arena.clone();
        for (min, max) in boxes {
            let size = max - min;
            let foot = ((min + max) / 2.0).with_y(min.y);
            // The far half of the arena is the near half turned half way round.
            let turn = Quat::from_rotation_y(if foot.z < 0.0 { std::f32::consts::PI } else { 0.0 });
            let place = Transform::from_translation(foot).with_rotation(turn);
            if !self.building(commands, parent, &file, &block_name(size), place, false) {
                warn!("no model for a block {size} in size, so it is drawn plain. art/blender/arena.py makes them.");
                let paint = self.paint("hull");
                let cube = self.meshes.add(Cuboid::from_size(size));
                let middle = Transform::from_translation((min + max) / 2.0);
                commands.spawn((Mesh3d(cube), MeshMaterial3d(paint), middle, ChildOf(parent)));
            }
        }
    }

    /// The arena's buildings and colony pieces again, far off, where no shadow would be seen.
    pub fn skyline(&mut self, commands: &mut Commands, parent: Entity, places: Vec<(String, Transform)>) {
        let file = self.models.arena.clone();
        for (name, place) in places {
            self.building(commands, parent, &file, &name, place, true);
        }
    }

    /// The meshes of one of the place's own models, each with the name of its material.
    pub fn pieces(&self, name: &str) -> Option<Vec<(Handle<Mesh>, String)>> {
        let file = self.gltfs.get(self.models.place.as_ref()?).expect("loaded");
        let mesh = file.named_meshes.get(name).and_then(|m| self.gmeshes.get(m))?;
        let known = names(file);
        Some(mesh.primitives.iter().map(|p| (p.mesh.clone(), slot(&known, p).to_string())).collect())
    }

    /// The same for a piece of the colony or one of its blocks.
    pub fn colony_pieces(&self, name: &str) -> Option<Vec<(Handle<Mesh>, String)>> {
        let files = [&self.models.colony, &self.models.arena].map(|file| self.gltfs.get(file).expect("loaded"));
        let (file, mesh) = files.into_iter().find_map(|file| Some((file, file.named_meshes.get(name)?)))?;
        let known = names(file);
        let mesh = self.gmeshes.get(mesh)?;
        Some(mesh.primitives.iter().map(|p| (p.mesh.clone(), slot(&known, p).to_string())).collect())
    }

    /// A colony material, by the name the models give it.
    pub fn paint(&mut self, slot: &str) -> Handle<ColonyMaterial> {
        let models = &mut *self.models;
        let textures = &models.textures;
        models
            .paints
            .entry(slot.to_string())
            .or_insert_with(|| self.colony.add(surfaces::colony(slot, textures, &self.scars)))
            .clone()
    }

    /// The same paint after a fire.
    pub fn scorched(&mut self, paint: &Handle<ColonyMaterial>) -> Handle<ColonyMaterial> {
        let name = format!("scorched {:?}", paint.id());
        if let Some(made) = self.models.paints.get(&name) {
            return made.clone();
        }
        let mut material = self.colony.get(paint).expect("a paint of ours").clone();
        let color = material.base.base_color.to_linear();
        material.base.base_color = Color::linear_rgb(color.red * 0.22, color.green * 0.2, color.blue * 0.19);
        material.base.emissive = LinearRgba::BLACK;
        let made = self.colony.add(material);
        self.models.paints.insert(name, made.clone());
        made
    }

    /// The meshes and materials of something breakable, or of a scrap of it.
    pub fn prop(&mut self, name: &str) -> Vec<(Handle<Mesh>, Handle<ColonyMaterial>)> {
        let file = self.gltfs.get(&self.models.props).expect("loaded");
        let mesh = file.named_meshes.get(name).and_then(|m| self.gmeshes.get(m));
        let Some(mesh) = mesh else {
            warn!("no model for {name}. art/blender/props.py makes them.");
            return Vec::new();
        };
        let known = names(file);
        let slots: Vec<_> = mesh.primitives.iter().map(|p| (p.mesh.clone(), slot(&known, p).to_string())).collect();
        slots.into_iter().map(|(mesh, slot)| (mesh, self.paint(&slot))).collect()
    }

    /// `far` ones neither cast shadows nor have any fall on them.
    fn building(
        &mut self,
        commands: &mut Commands,
        parent: Entity,
        file: &Handle<Gltf>,
        name: &str,
        place: Transform,
        far: bool,
    ) -> bool {
        let file = self.gltfs.get(file).expect("loaded");
        let Some(mesh) = file.named_meshes.get(name).and_then(|m| self.gmeshes.get(m)) else { return false };
        let known = names(file);
        let slots: Vec<_> = mesh.primitives.iter().map(|p| (p.mesh.clone(), slot(&known, p).to_string())).collect();
        for (mesh, slot) in slots {
            let paint = self.paint(&slot);
            let mut e = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), place, ChildOf(parent)));
            if far || slot == "decal" || slot == "lamp" || name.starts_with("deck") {
                e.insert(NotShadowCaster);
            }
            if far {
                e.insert(NotShadowReceiver);
            }
        }
        true
    }
}

/// What art/blender/arena.py calls the model for a block of this size.
pub fn block_name(size: Vec3) -> String {
    format!("block_{}x{}x{}", size.x.round(), size.z.round(), size.y.round())
}
