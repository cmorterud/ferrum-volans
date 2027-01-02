//! Loads the models and pictures, and puts mechs and buildings together from them.

use crate::ROOT;
use crate::cloak::{self, ClothMaterial, Cut};
use crate::coats::Pattern;
use crate::extras::{self, Extras, Fixed};
use crate::joined::{self, Paint, Pictures};
use crate::kit::{self, Kit, Wanted, ZONES, Zone};
use crate::mantle::Mantle;
use crate::marks::{self, Marks, Stencils};
use crate::mech::{Drive, Mech, Piece};
use crate::moving::{self, Coat, SCALES};
use crate::places::{Own, Place};
use crate::puffers::{self, Puffer};
use crate::scars::Scars;
use crate::severed;
use crate::shadows::Shapes;
use crate::shape::Shape;
use crate::sky::{self, SkyImages};
use crate::surfaces::{self, BattleMaterial, ColonyMaterial, Livery, Textures};
use bevy::{
    asset::AssetId,
    camera::visibility::NoFrustumCulling,
    ecs::system::SystemParam,
    gltf::{Gltf, GltfMesh, GltfNode},
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshTag, VertexAttributeValues},
    platform::collections::{HashMap, HashSet},
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};
use std::sync::Arc;
use std::time::Duration;

/// Where the pieces of the blade are among the files of mechs.
const BLADE: usize = 4;

/// Everything that is loaded, and how far along it is.
#[derive(Resource)]
pub struct Models {
    mech: Handle<Gltf>,
    parts: Handle<Gltf>,
    /// The weapons that take both hands.
    great: Handle<Gltf>,
    /// Four legs.
    trestle: Handle<Gltf>,
    /// What comes out of the armor with the blade.
    blade: Handle<Gltf>,
    /// What can be fixed to any of these for its looks.
    bolt_ons: Handle<Gltf>,
    /// The light mechs of a battle, which are no kit's parts: the Rocketeer, the others that walk, and those that fly.
    light: [Handle<Gltf>; 3],
    /// Those of [`kit::APART`] that somebody has asked for.
    apart: [Option<Handle<Gltf>>; kit::APART.len()],
    colony: Handle<Gltf>,
    arena: Handle<Gltf>,
    props: Handle<Gltf>,
    /// What a big battle is fought over.
    stakes: Handle<Gltf>,
    /// What only the place being fought in needs.
    place: Vec<Handle<Gltf>>,
    pub textures: Textures,
    stencils: Option<Stencils>,
    emblems: Option<Handle<Image>>,
    work: Option<Work>,
    /// Meshes that are still being worked out, see [`Workshop::later`].
    making: Vec<(AssetId<Mesh>, Task<Mesh>)>,
    /// Some of what was put up doesn't have what casts its shadow yet.
    pub(crate) shaping: bool,
    /// Something is being watched meanwhile that must not stutter, so no frame is given much to do.
    pub gently: bool,
    /// Made as they are first needed, and then shared, so that things of one kind draw together.
    paints: HashMap<String, Handle<ColonyMaterial>>,
    /// The meshes of each thing in a file, with the names of their materials, after those
    /// that differ only in paint were joined. And the file it is in.
    built: HashMap<AssetId<GltfMesh>, (AssetId<Gltf>, Vec<(Handle<Mesh>, String)>)>,
    /// The name of the material for joined pieces with these pictures.
    painted: HashMap<Pictures, String>,
    /// What each joined piece was made of: the names of the materials, and how many corners had each.
    made_of: HashMap<AssetId<Mesh>, Vec<(String, usize)>>,
    /// Joined pieces in the paints of the place being fought in.
    repainted: HashMap<AssetId<Mesh>, Handle<Mesh>>,
    /// The mech's parts as plain triangles, by name, for finding what a shot strikes.
    /// By which file they are in and their name there.
    shapes: HashMap<(bool, String), Arc<Shape>>,
    /// Shoulders with their thrusters on, by which arms they belong to and their name.
    puffed: HashMap<(&'static str, String), Puffed>,
    /// The files whose meshes have been prepared, and whether the pictures have.
    prepared: Vec<AssetId<Gltf>>,
    pictures: bool,
    ready: bool,
    /// The mechs of this fight, worked out before they are needed.
    foreseen: Vec<(Worn, Arc<Plan>)>,
}

/// A shoulder with its side thrusters, before anything else is fixed to it.
#[derive(Clone)]
struct Puffed {
    made: Vec<(Handle<Mesh>, String)>,
    shape: Arc<Shape>,
    puffers: Vec<Puffer>,
}

/// All that a mech is made of and wears.
pub type Worn = (Kit, [Livery; ZONES], Marks, Extras);

/// Whether the only difference is how many wins are painted on. From the first one on that is only another picture.
fn only_won_more(one: &Worn, other: &Worn) -> bool {
    let bare = |marks: &Marks| Marks { wins: marks.wins.min(1), ..marks.clone() };
    (&one.0, &one.1, &one.3, bare(&one.2)) == (&other.0, &other.1, &other.3, bare(&other.2))
}

/// A mech that only has to be put up: everything that takes long about it is done, and its meshes and paints are on
/// their way to the graphics card.
struct Plan {
    /// In its stance and with its cloak hanging, but made of nothing yet.
    mech: Mech,
    parts: Vec<Planned>,
}

/// What one part of it is made of.
struct Planned {
    name: String,
    /// Whether it gets a list of scars.
    scarred: bool,
    /// Its color from afar, unless it hangs from another part.
    far: Option<Vec3>,
    /// What is drawn of it, and whether that is only painted on.
    drawn: Vec<(Handle<Mesh>, Handle<BattleMaterial>, bool)>,
}

/// Slow preparation, done beside the game rather than in the middle of a frame.
struct Work {
    /// Whose meshes these are.
    files: Vec<AssetId<Gltf>>,
    meshes: Vec<(AssetId<Mesh>, Task<Mesh>)>,
    /// Those that nobody has begun on yet, and the others.
    plain: Vec<Handle<Image>>,
    images: Vec<(AssetId<Image>, Task<Image>)>,
}

/// How many bytes one frame may send to the graphics card while something is being watched. The first thing always goes.
const GENTLE: usize = 24 << 20;

/// How long one frame works on the same thing then, or on one piece of it if that takes longer.
pub(crate) const BETWEEN_FRAMES: Duration = Duration::from_millis(4);

impl Models {
    /// Small pictures of all the emblems, each where [`marks::Emblem::icon`] says.
    pub fn emblems(&self) -> Option<&Handle<Image>> {
        self.emblems.as_ref()
    }

    pub fn is_ready(&self) -> bool {
        self.ready
    }

    /// Whether everything that was put up is there to be drawn, too.
    pub fn is_made(&self) -> bool {
        self.making.is_empty() && !self.shaping
    }

    pub(crate) fn is_making(&self, mesh: AssetId<Mesh>) -> bool {
        self.making.iter().any(|(making, _)| *making == mesh)
    }

    /// Whether a mech of this kit can be put together. If not, what it takes is loaded beside the game, so ask
    /// again. Ask early for a mech that comes in the middle of a fight.
    pub fn fetch(&mut self, assets: &AssetServer, kit: &Kit) -> bool {
        let mut here = true;
        for index in kit.apart() {
            let file = self.apart[index].get_or_insert_with(|| assets.load(format!("{ROOT}/models/{}.glb", kit::APART[index].0)));
            // What has begun to be prepared is only done once all of that work is.
            let busy = self.work.as_ref().is_some_and(|work| work.files.contains(&file.id()));
            here &= !busy && self.prepared.contains(&file.id());
        }
        here
    }

    /// The files that pieces of mechs are in, and the default mech's first.
    fn of_mechs(&self) -> impl Iterator<Item = &Handle<Gltf>> {
        [&self.mech, &self.parts, &self.great, &self.trestle, &self.blade].into_iter().chain(self.apart.iter().flatten())
    }

    /// Whether there is nothing to prepare, and nothing being prepared.
    fn is_idle(&self) -> bool {
        self.ready && self.work.is_none() && self.apart.iter().flatten().all(|file| self.prepared.contains(&file.id()))
    }

    /// Goes to another place: lets go of what only the last one needed.
    pub fn go_to(&mut self, own: Own) {
        // Two places can be built from the same file. What was made of that can't be made of it a second time.
        for last in self.place.iter().filter(|last| !own.models.contains(last)) {
            self.prepared.retain(|file| *file != last.id());
            self.built.retain(|_, (file, _)| *file != last.id());
        }
        self.repainted.clear();
        self.making.clear();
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
        trestle: assets.load(format!("{ROOT}/models/trestle.glb")),
        apart: default(),
        blade: assets.load(format!("{ROOT}/models/blade.glb")),
        bolt_ons: assets.load(format!("{ROOT}/models/bolt_ons.glb")),
        light: ["light", "land", "flyers"].map(|file| assets.load(format!("{ROOT}/models/{file}.glb"))),
        colony: assets.load(format!("{ROOT}/models/colony.glb")),
        arena: assets.load(format!("{ROOT}/models/arena.glb")),
        props: assets.load(format!("{ROOT}/models/props.glb")),
        stakes: assets.load(format!("{ROOT}/models/stakes.glb")),
        place: own.models,
        textures: Textures::new(assets, own.pictures),
        stencils: None,
        emblems: None,
        work: None,
        making: Vec::new(),
        shaping: false,
        gently: false,
        paints: HashMap::default(),
        built: HashMap::default(),
        painted: HashMap::default(),
        made_of: default(),
        repainted: default(),
        prepared: Vec::new(),
        pictures: false,
        shapes: HashMap::default(),
        puffed: HashMap::default(),
        ready: false,
        foreseen: Vec::new(),
    });
}

/// Gives the meshes the tangents that normal maps need, and the pictures their smaller copies.
/// The files leave both out to stay small.
pub fn prepare(
    models: Option<ResMut<Models>>,
    sky: Option<ResMut<SkyImages>>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    gmeshes: Res<Assets<GltfMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
) {
    let (Some(mut models), Some(mut sky)) = (models, sky) else { return };
    let most = if models.gently { GENTLE } else { usize::MAX };
    if !models.making.is_empty() {
        take_finished(&mut models.making, &mut meshes, most, size_of_mesh);
    }
    if models.is_idle() {
        return;
    }
    let models = &mut *models;
    let Some(work) = &mut models.work else {
        let textures = if models.pictures { Vec::new() } else { models.textures.all() };
        let shared = [&models.bolt_ons, &models.colony, &models.arena, &models.props, &models.stakes];
        let files = models.of_mechs().chain(&models.light).chain(shared).chain(&models.place);
        let ids: Vec<_> = files.map(|h| h.id()).filter(|id| !models.prepared.contains(id)).collect();
        let files: Vec<_> = ids.iter().map(|id| gltfs.get(*id)).collect();
        if files.iter().any(Option::is_none) || textures.iter().any(|h| images.get(h).is_none()) || !sky.finish(&mut images) {
            return;
        }
        if models.stencils.is_none() {
            // Before the smaller copies are added.
            let (plain, sheet) = (images.get(&models.textures.decals), images.get(&models.textures.marks));
            let Some((plain, sheet)) = plain.zip(sheet) else { return };
            models.stencils = Stencils::new(plain, sheet);
            images.remove(&models.textures.marks);
            models.emblems = models.stencils.as_ref().map(|stencils| images.add(stencils.icons()));
        }
        let pool = AsyncComputeTaskPool::get();
        let finish = |mut mesh: Mesh| {
            pool.spawn(async move {
                drop_slivers(&mut mesh);
                if let Err(why) = mesh.generate_tangents() {
                    warn!("a model is left without a normal map: {why}");
                }
                mesh
            })
        };
        let mut work = Vec::new();
        for (id, file) in ids.iter().zip(files.into_iter().flatten()) {
            let known = names(file);
            let mech = models.of_mechs().chain([&models.bolt_ons]).chain(&models.light).any(|mech| mech.id() == *id);
            let pivots = if mech { pivots(file, &nodes) } else { HashMap::default() };
            for thing in &file.meshes {
                let Some(primitives) = gmeshes.get(thing).map(|mesh| &mesh.primitives) else { continue };
                let mut pieces: Vec<_> = primitives.iter().map(|p| (p.mesh.clone(), slot(&known, p).to_string())).collect();
                let alike = if mech { alike_on_a_mech(&pieces) } else { alike(&pieces, &models.textures, &mut models.painted) };
                for (mesh, mut joined, of) in join(&mut pieces, alike, &mut meshes) {
                    models.made_of.insert(mesh, of);
                    if let Some(pivot) = pivots.get(&thing.id()) {
                        joined::place_on_mech(&mut joined, *pivot);
                    }
                    work.push((mesh, finish(joined)));
                }
                work.extend(pieces.iter().filter_map(|(mesh, _)| Some((mesh.id(), finish(meshes.get(mesh)?.clone())))));
                models.built.insert(thing.id(), (*id, pieces));
            }
        }
        let meshes = work;
        // Most of them have theirs since another place.
        let plain = textures.into_iter().filter(|h| images.get(h).is_some_and(sky::needs_mips)).collect();
        models.prepared.extend(&ids);
        models.work = Some(Work { files: ids, meshes, plain, images: Vec::new() });
        models.pictures = true;
        return;
    };
    // Even copying one takes a moment.
    let some = if models.gently { work.plain.len().min(1) } else { work.plain.len() };
    work.images.extend(work.plain.drain(..some).filter_map(|h| {
        let mut image = images.get(&h)?.clone();
        let task = AsyncComputeTaskPool::get().spawn(async move {
            sky::add_mips(&mut image);
            image
        });
        Some((h.id(), task))
    }));
    take_finished(&mut work.meshes, &mut meshes, most, size_of_mesh);
    take_finished(&mut work.images, &mut images, most, |image| image.data.as_ref().map_or(0, Vec::len));
    if work.meshes.is_empty() && work.plain.is_empty() && work.images.is_empty() {
        models.work = None;
        // The fight may have gone to another place meanwhile, whose own models are then next.
        models.ready = models.pictures && models.place.iter().all(|own| models.prepared.contains(&own.id()));
    }
}

/// Pieces to join, by their places in a list, with the paint of each and the name of the material that
/// they share from then on.
type Alike = Vec<(String, Vec<(usize, Paint)>)>;

/// Which pieces of a building or a prop differ only in how they are painted.
fn alike(pieces: &[(Handle<Mesh>, String)], textures: &Textures, painted: &mut HashMap<Pictures, String>) -> Alike {
    let mut all: HashMap<Pictures, Vec<(usize, Paint)>> = HashMap::default();
    for (index, (_, slot)) in pieces.iter().enumerate() {
        if let Some((pictures, paint)) = joined::paint_of(&surfaces::plain_colony(slot, textures)) {
            all.entry(pictures).or_default().push((index, paint));
        }
    }
    let named = all.into_iter().filter(|(_, all)| all.len() > 1).map(|(pictures, all)| {
        let name = painted.entry(pictures).or_insert_with(|| format!("{}{}", surfaces::PAINTED, pieces[all[0].0].1));
        (name.clone(), all)
    });
    named.collect()
}

/// The same for a part of a mech. Its paints depend on whose it is, so it only gets their numbers.
/// Even one piece alone does, so that all parts of a mech share a material.
fn alike_on_a_mech(pieces: &[(Handle<Mesh>, String)]) -> Alike {
    let numbered = pieces.iter().enumerate().filter_map(|(index, (_, slot))| {
        let number = surfaces::MECH_PAINTS.iter().position(|name| name == slot)?;
        Some((index, Paint { color: Vec3::ONE, more: [number as f32, 0.0] }))
    });
    let numbered: Vec<_> = numbered.collect();
    if numbered.is_empty() { Vec::new() } else { vec![(surfaces::MECH_PAINTED.to_string(), numbered)] }
}

/// Where the joint of each part is on a mech that stands unposed, by the part's mesh.
fn pivots(file: &Gltf, nodes: &Assets<GltfNode>) -> HashMap<AssetId<GltfMesh>, Vec3> {
    let mut found: HashMap<_, (Vec3, u32)> = HashMap::default();
    // Every node under every other, so the longest way down to it is the one from the top.
    for top in &file.nodes {
        let mut next = vec![(top.id(), Vec3::ZERO, 0)];
        while let Some((id, from, deep)) = next.pop() {
            let Some(node) = nodes.get(id) else { continue };
            let at = from + node.transform.translation;
            if let Some(mesh) = &node.mesh {
                let known = found.entry(mesh.id()).or_insert((at, deep));
                if known.1 < deep {
                    *known = (at, deep);
                }
            }
            next.extend(node.children.iter().map(|child| (child.id(), at, deep + 1)));
        }
    }
    found.into_iter().map(|(mesh, (at, _))| (mesh, at)).collect()
}

/// A new mesh, and the names of the materials that its pieces had, with how many corners each has.
type Joined = (AssetId<Mesh>, Mesh, Vec<(String, usize)>);

/// Joins pieces of one thing. In the list the joined piece takes their place.
fn join(pieces: &mut Vec<(Handle<Mesh>, String)>, alike: Alike, meshes: &mut Assets<Mesh>) -> Vec<Joined> {
    let (mut made, mut gone) = (Vec::new(), Vec::new());
    for (name, all) in alike {
        let whole: Option<Vec<_>> =
            all.iter().map(|(index, paint)| Some((meshes.get(&pieces[*index].0)?.clone(), *paint))).collect();
        let Some(whole) = whole else { continue };
        let Some(mesh) = joined::join(&whole) else { continue };
        let corners = whole.iter().map(|(mesh, _)| mesh.count_vertices());
        let of = all.iter().map(|(index, _)| pieces[*index].1.clone()).zip(corners).collect();
        let handle = meshes.reserve_handle();
        made.push((handle.id(), mesh, of));
        gone.extend(all.iter().map(|(index, _)| *index));
        pieces.push((handle, name));
    }
    let mut index = 0;
    pieces.retain(|(mesh, _)| {
        index += 1;
        let stays = !gone.contains(&(index - 1));
        if !stays {
            meshes.remove(mesh);
        }
        stays
    });
    made
}

fn size_of_mesh(mesh: &Mesh) -> usize {
    mesh.get_vertex_buffer_size() + mesh.get_index_buffer_bytes().map_or(0, <[u8]>::len)
}

/// Takes what is done, but no more once it has taken `most` bytes.
fn take_finished<A: Asset>(
    waiting: &mut Vec<(AssetId<A>, Task<A>)>,
    assets: &mut Assets<A>,
    most: usize,
    size: impl Fn(&A) -> usize,
) {
    let mut taken = 0;
    waiting.retain_mut(|(id, task)| {
        if taken >= most {
            return true;
        }
        let Some(done) = block_on(poll_once(task)) else { return true };
        taken += size(&done);
        let _ = assets.insert(*id, done);
        false
    });
}

/// Builds things out of the loaded models. Only once [`Models::is_ready`].
#[derive(SystemParam)]
pub struct Workshop<'w> {
    pub models: ResMut<'w, Models>,
    assets: Res<'w, AssetServer>,
    gltfs: Res<'w, Assets<Gltf>>,
    nodes: Res<'w, Assets<GltfNode>>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
    colony: ResMut<'w, Assets<ColonyMaterial>>,
    cloth: ResMut<'w, Assets<ClothMaterial>>,
    pub(crate) battle: ResMut<'w, Assets<BattleMaterial>>,
    pub scars: ResMut<'w, Scars>,
    pub(crate) shadows: ResMut<'w, Shapes>,
}

impl Workshop<'_> {
    /// Lays what there is in this place on everything in it, as it is when a fight begins. To be called before it is built.
    pub fn lay(&mut self, mantle: &mut Mantle, place: Place, half: f32) {
        let lays = Mantle::of(place);
        mantle.go_to(lays, half);
        let mantled = lays.returns > 0.0;
        if std::mem::replace(&mut self.scars.mantled, mantled) != mantled {
            // Paints that were made for the last place would know nothing of it.
            self.models.paints.clear();
        }
    }

    /// A mesh that takes long to work out. That is done beside the game, and [`Models::is_made`] says when all of these
    /// are there.
    pub fn later(&mut self, make: impl FnOnce() -> Mesh + Send + 'static) -> Handle<Mesh> {
        let mesh = self.meshes.reserve_handle();
        self.models.making.push((mesh.id(), AsyncComputeTaskPool::get().spawn(async move { make() })));
        mesh
    }
}

/// A piece of a mech, and about what color it is from afar.
#[derive(Component)]
pub struct MechPart(pub Vec3);

/// Leaves out triangles with two corners in one place. They show nothing, but to give them tangents each is compared with
/// all the others, which took seconds for the largest models.
fn drop_slivers(mesh: &mut Mesh) {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { return };
    let shows = |[a, b, c]: [usize; 3]| at[a] != at[b] && at[b] != at[c] && at[c] != at[a];
    let kept = match mesh.indices() {
        Some(Indices::U16(all)) => {
            let shown = all.as_chunks::<3>().0.iter().filter(|corners| shows(corners.map(usize::from)));
            Indices::U16(shown.flatten().copied().collect())
        }
        Some(Indices::U32(all)) => {
            let shown = all.as_chunks::<3>().0.iter().filter(|corners| shows(corners.map(|corner| corner as usize)));
            Indices::U32(shown.flatten().copied().collect())
        }
        None => return,
    };
    // A mesh without any triangles can't be drawn.
    if !kept.is_empty() {
        mesh.insert_indices(kept);
    }
}

/// The names of a file's materials, which is all it says about them.
fn names(file: &Gltf) -> HashMap<AssetId<bevy::gltf::GltfMaterial>, String> {
    file.named_materials.iter().map(|(name, h)| (h.id(), name.to_string())).collect()
}

/// The names of the things in a file.
fn things(file: &Gltf) -> impl Iterator<Item = &str> + Clone {
    file.named_nodes.keys().map(|name| &**name)
}

fn slot<'a>(known: &'a HashMap<AssetId<bevy::gltf::GltfMaterial>, String>, primitive: &bevy::gltf::GltfPrimitive) -> &'a str {
    &known[&primitive.material.as_ref().expect("every material in our files has a name").id()]
}

/// `millstone/gun_L` as `gun_L`.
pub(crate) fn plain(name: &str) -> &str {
    name.split_once('/').map_or(name, |(_, name)| name)
}

/// Whether this is one of the scales that [`Coat`] sews together.
fn is_a_scale(name: &str) -> bool {
    name.strip_prefix("scale").is_some_and(|number| number.parse::<u32>().is_ok())
}

/// `parent`, but on the side that `name` is on.
pub(crate) fn on_the_side_of(name: &str, parent: &str) -> String {
    let base = parent.strip_suffix("_L").or(parent.strip_suffix("_R"));
    let side = name.get(name.len().saturating_sub(2)..);
    match (base, side) {
        (Some(base), Some(side @ ("_L" | "_R"))) => format!("{base}{side}"),
        _ => parent.to_string(),
    }
}

/// Where a piece can be hit, which is worked out once for each model.
fn shape(
    known: &mut HashMap<(bool, String), Arc<Shape>>,
    meshes: &Assets<Mesh>,
    model: (bool, String),
    name: &str,
    made: &[(Handle<Mesh>, String)],
) -> Arc<Shape> {
    let work_out = || {
        // What spins or flutters is too small to be worth a list of its own.
        let still = !["fan", "petal", "vane", moving::SPINE].iter().any(|small| name.starts_with(small));
        let solid = made.iter().filter(|(_, slot)| still && !matches!(slot.as_str(), "decal" | "heat"));
        Arc::new(Shape::new(solid.filter_map(|(mesh, _)| meshes.get(mesh))))
    };
    known.entry(model).or_insert_with(work_out).clone()
}

/// Where something made of these can be hit.
fn solid(made: &[(Handle<Mesh>, String)], meshes: &Assets<Mesh>) -> Arc<Shape> {
    let solid = made.iter().filter(|(_, slot)| !matches!(slot.as_str(), "decal" | "heat"));
    Arc::new(Shape::new(solid.filter_map(|(mesh, _)| meshes.get(mesh))))
}

/// Joins the pieces that were fixed to a part with its own, each to what is made of the same material.
fn add_to(made: &mut Vec<(Handle<Mesh>, String)>, new: Vec<(Mesh, String)>, meshes: &mut Assets<Mesh>) {
    let mut whole: Vec<(Mesh, String)> = Vec::new();
    for (mesh, slot) in new {
        match whole.iter_mut().find(|(_, its)| *its == slot) {
            Some((all, _)) => all.merge(&mesh).expect("all pieces that can be fixed to something have the same attributes"),
            None => whole.push((mesh, slot)),
        }
    }
    for (mesh, slot) in whole {
        let own = made.iter_mut().find(|(_, its)| *its == slot);
        let both = own.and_then(|(own, _)| {
            let mut both = meshes.get(&*own)?.clone();
            both.merge(&mesh).ok()?;
            Some((own, both))
        });
        match both {
            // The part's own mesh stays as it is, for other mechs.
            Some((own, both)) => *own = meshes.add(both),
            None => made.push((meshes.add(mesh), slot)),
        }
    }
}

/// What [`Workshop::rehearse`] puts up. It can go when the game is ready.
#[derive(Component)]
pub struct Rehearsal;

impl Workshop<'_> {
    /// [`Models::fetch`], which has to say yes before [`Workshop::mech`] is called.
    pub fn fetch(&mut self, kit: &Kit) -> bool {
        self.models.fetch(&self.assets, kit)
    }

    /// A mech, under `parent`, made of these parts, each painted in its own way, and with these markings and
    /// whatever else it wears. Its [`Mech`] is on the entity that comes back.
    pub fn mech(
        &mut self,
        commands: &mut Commands,
        parent: Entity,
        liveries: &[Livery; ZONES],
        kit: &Kit,
        marks: &Marks,
        extras: &Extras,
    ) -> Entity {
        let worn = (*kit, *liveries, marks.clone(), *extras);
        let known = self.models.foreseen.iter().find(|(known, _)| *known == worn).map(|(_, plan)| plan.clone());
        let plan = known.unwrap_or_else(|| {
            // Somebody else may be the same.
            let plan = Arc::new(self.plan(&worn));
            self.models.foreseen.push((worn, plan.clone()));
            plan
        });
        let owner = commands.spawn((Transform::default(), Visibility::default(), ChildOf(parent))).id();
        let mut mech = plan.mech.clone();
        for part in &plan.parts {
            let entity = commands.spawn((Transform::default(), Visibility::default(), ChildOf(owner))).id();
            if let Some(far) = part.far {
                commands.entity(entity).insert(MechPart(far));
            }
            for (mesh, paint, is_marking) in &part.drawn {
                // Scales move by themselves, so each mech has its own.
                let own = mech.scales.as_mut().filter(|_| part.name == SCALES);
                let own = own.and_then(|scales| Some((scales, self.meshes.get(mesh)?.clone())));
                if let Some((scales, whole)) = own {
                    let bounds = moving::bounds(&whole);
                    let mesh = self.meshes.add(whole);
                    scales.make_of(mesh.clone());
                    let drawn = (Mesh3d(mesh), MeshMaterial3d(paint.clone()), MeshTag::new(0), ChildOf(entity));
                    commands.spawn((drawn, bounds));
                    continue;
                }
                let mesh = (Mesh3d(mesh.clone()), MeshMaterial3d(paint.clone()), MeshTag::new(0), ChildOf(entity));
                let mut drawn = commands.spawn(mesh);
                if *is_marking {
                    drawn.insert(NotShadowCaster);
                }
            }
            mech.make_of(&part.name, entity, if part.scarred { self.scars.new_part() } else { 0 });
        }
        if let Some(cloak) = &mut mech.cloak {
            let livery = &liveries[Zone::Torso as usize];
            let mesh = self.meshes.add(cloak.empty());
            let paint = self.cloth.add(cloak::material(extras.cloth_color(livery.accent), livery.bone * 0.8));
            let drawn = (Mesh3d(mesh.clone()), MeshMaterial3d(paint), cloak::bounds(), ChildOf(owner));
            cloak.make_of(commands.spawn(drawn).id(), mesh);
        }
        commands.entity(owner).insert(mech);
        owner
    }

    /// The pieces of light mechs: the name of each, its mesh, and the name of its material.
    pub(crate) fn light_pieces(&self) -> Vec<(String, Handle<Mesh>, String)> {
        let files = self.models.light.iter().map(|file| self.gltfs.get(file).expect("loaded"));
        let pieces = files.flat_map(|file| &file.named_nodes).filter_map(|(name, node)| {
            let (_, made) = self.models.built.get(&self.nodes.get(node)?.mesh.as_ref()?.id())?;
            let (mesh, slot) = made.first()?;
            Some((name.to_string(), mesh.clone(), slot.clone()))
        });
        pieces.collect()
    }

    /// Works out all mechs that a fight may need, so that [`Workshop::mech`] only has to put them up then. That is most
    /// of the work, too much for the middle of a fight. Forgets all others. Says no as long as the models of some are
    /// still being loaded, and then wants to be asked again.
    pub fn foresee(&mut self, wanted: &[Worn]) -> bool {
        // Counted, so that all of them are asked for and load at once.
        let late = wanted.iter().filter(|(kit, ..)| !self.fetch(kit)).count();
        let mut before = std::mem::take(&mut self.models.foreseen);
        let mut foreseen: Vec<(Worn, Arc<Plan>)> = Vec::with_capacity(wanted.len());
        for worn in wanted {
            if foreseen.iter().any(|(known, _)| known == worn) || !self.fetch(&worn.0) {
                continue;
            }
            let known = before.iter().position(|(known, _)| known == worn);
            let known = known.or_else(|| before.iter().position(|(known, _)| only_won_more(known, worn)));
            let plan = match known.map(|at| before.swap_remove(at)) {
                Some((known, plan)) => {
                    if known != *worn {
                        self.repaint(&plan, &worn.2);
                    }
                    plan
                }
                None => Arc::new(self.plan(worn)),
            };
            plan.parts.iter().for_each(|part| self.simplify(part));
            foreseen.push((worn.clone(), plan));
        }
        self.models.foreseen = foreseen;
        late == 0
    }

    /// Works that out and says whether that was all of it. While something is being watched it only does a little, about
    /// as much as fits between two frames. Those whose models are still being loaded don't count.
    pub fn foresee_some(&mut self, wanted: &[Worn]) -> bool {
        let (since, gently) = (severed::stopwatch(), self.models.gently);
        for worn in wanted {
            if !self.fetch(&worn.0) {
                continue;
            }
            let known = |(known, _): &&(Worn, Arc<Plan>)| known == worn || only_won_more(known, worn);
            let plan = match self.models.foreseen.iter().find(known) {
                Some((_, plan)) => plan.clone(),
                None => {
                    let plan = Arc::new(self.plan(worn));
                    self.models.foreseen.push((worn.clone(), plan.clone()));
                    if gently {
                        return false;
                    }
                    plan
                }
            };
            for part in &plan.parts {
                self.simplify(part);
                if gently && since.elapsed() > BETWEEN_FRAMES {
                    return false;
                }
            }
        }
        true
    }

    /// Works out what casts the shadow of a part, unless that is known.
    fn simplify(&mut self, part: &Planned) {
        let casts = part.drawn.iter().filter(|(_, _, is_marking)| !is_marking);
        let mut casts: Vec<_> = casts.map(|(mesh, ..)| mesh.id()).collect();
        casts.sort_unstable();
        self.shadows.of(&casts, &mut self.meshes);
    }

    /// Puts other markings on a mech that has the same ones otherwise. Whoever wears it shows them a few frames later.
    fn repaint(&mut self, plan: &Plan, marks: &Marks) {
        let picture = self.models.stencils.as_mut().and_then(|stencils| stencils.picture_later(marks, &self.assets));
        let markings = plan.parts.iter().flat_map(|part| &part.drawn).filter(|(_, _, is_marking)| *is_marking);
        for paint in markings.map(|(_, paint, _)| paint).collect::<HashSet<_>>() {
            if let Some(mut paint) = self.battle.get_mut(paint) {
                paint.base.base_color_texture.clone_from(&picture);
            }
        }
    }

    fn plan(&mut self, (kit, liveries, marks, extras): &Worn) -> Plan {
        let markings = self.models.stencils.as_mut().and_then(|stencils| stencils.picture(marks, &self.assets));
        let models = &self.models;
        // What has been asked for and isn't there yet is for another mech.
        let files: Vec<_> = models.of_mechs().filter_map(|file| self.gltfs.get(file)).collect();
        // Parts that are painted alike share their materials.
        let mut paints: HashMap<(String, usize), Handle<BattleMaterial>> = HashMap::default();
        // What each piece hangs from, by the names they have on a mech.
        let mut parents: Vec<HashMap<String, String>> = vec![default(); files.len()];
        for (file, parents) in files.iter().zip(&mut parents) {
            for (name, h) in &file.named_nodes {
                for child in &self.nodes.get(h).expect("loaded").children {
                    parents.insert(self.nodes.get(child).expect("loaded").name.clone(), plain(name).to_string());
                }
            }
        }
        let (mut pieces, mut planned) = (Vec::new(), Vec::new());
        let bolt_ons = self.gltfs.get(&models.bolt_ons).expect("loaded");
        let wanted = kit.pieces(things(files[0]), files[1..].iter().flat_map(|file| things(file)));
        let names: HashSet<String> = wanted.iter().map(|wanted| wanted.name.clone()).collect();
        let joints: Vec<_> = files.iter().map(|file| pivots(file, &self.nodes)).collect();
        let mut cuts = Vec::new();
        // Scales come one by one, and are worn as one piece.
        let (scales, wanted): (Vec<_>, Vec<_>) = wanted.into_iter().partition(|wanted| is_a_scale(&wanted.name));
        let mut coat = None;
        for Wanted { own, model, name, build, zone } in wanted {
            let has = |file: &&Gltf| file.named_nodes.contains_key(model.as_str());
            let from = if own { 1 + files[1..].iter().position(has).expect("it was named in one of them") } else { 0 };
            let node = self.nodes.get(&files[from].named_nodes[model.as_str()]).expect("loaded");
            let livery = &liveries[zone as usize];
            let made = node.mesh.as_ref().and_then(|mesh| self.models.built.get(&mesh.id()));
            let made = made.map(|(_, pieces)| pieces.clone()).unwrap_or_default();
            let mut shape = shape(&mut self.models.shapes, &self.meshes, (own, model.clone()), &name, &made);
            let joint = node.mesh.as_ref().and_then(|mesh| joints[from].get(&mesh.id()).copied()).unwrap_or_default();
            let bolted = |models: &Models, piece: &Fixed, meshes: &Assets<Mesh>| {
                let node = self.nodes.get(bolt_ons.named_nodes.get(piece.model)?)?;
                let (_, pieces) = models.built.get(&node.mesh.as_ref()?.id())?;
                let placed =
                    |(mesh, slot): &(Handle<Mesh>, String)| Some((extras::placed(meshes.get(mesh)?, piece, joint), slot.clone()));
                Some(pieces.iter().filter_map(placed).collect::<Vec<_>>())
            };
            let (mut made, mut puffers) = (made, Vec::new());
            if name.starts_with("shoulder") {
                let known = (kit.arms, name.clone());
                let puffed = self.models.puffed.get(&known).cloned().unwrap_or_else(|| {
                    let (fixed, puffers) = puffers::on(kit.arms, &name, &shape);
                    let new = fixed.iter().filter_map(|piece| bolted(&self.models, piece, &self.meshes)).flatten().collect();
                    let mut made = std::mem::take(&mut made);
                    add_to(&mut made, new, &mut self.meshes);
                    let shape = solid(&made, &self.meshes);
                    let puffed = Puffed { made, shape, puffers };
                    self.models.puffed.insert(known, puffed.clone());
                    puffed
                });
                (made, shape, puffers) = (puffed.made, puffed.shape, puffed.puffers);
            }
            let alike = liveries.iter().position(|other| other == livery).expect("it is one of them");
            let larger = |(mesh, slot): (Handle<Mesh>, String)| {
                let chest = (zone == Zone::Torso && slot == "decal").then(|| self.meshes.get(&mesh)).flatten();
                let chest = chest.and_then(|chest| marks::chest(chest, marks));
                (chest.map_or(mesh, |chest| self.meshes.add(chest)), slot)
            };
            let mut made: Vec<_> = made.into_iter().map(larger).collect();
            let more = marks::Added::to(&model, marks);
            let like = self.models.built.values().flat_map(|(_, pieces)| pieces).find(|(_, slot)| slot == "decal");
            let more = more.zip(like).and_then(|(more, (like, _))| more.mesh(&shape, self.meshes.get(like)?));
            made.extend(more.map(|more| (self.meshes.add(more), "decal".into())));

            // What is fixed to this part becomes a part of it.
            let mut fixed = extras.on(&name, &shape, |name| names.contains(name));
            let mut new: Vec<_> = fixed.iter().filter_map(|piece| bolted(&self.models, piece, &self.meshes)).flatten().collect();
            if name.starts_with("shoulder") {
                // A cloak hangs over whatever else is on the shoulder.
                let over =
                    Shape::new(made.iter().filter_map(|(mesh, _)| self.meshes.get(mesh)).chain(new.iter().map(|(mesh, _)| mesh)));
                if let Some(cut) = Cut::of(extras.cloak, name.ends_with("_L"), &over) {
                    let clasps: Vec<_> = cut.clasps().collect();
                    new.extend(clasps.iter().filter_map(|clasp| bolted(&self.models, clasp, &self.meshes)).flatten());
                    cuts.push(cut);
                }
            }
            if matches!(extras.plates, extras::Plates::Slabs | extras::Plates::Door) && name.starts_with("shoulder") {
                // What was painted on the shoulder is painted on the plate that covers it.
                let over = Shape::new(new.iter().map(|(mesh, _)| mesh));
                for (mesh, _) in made.iter_mut().filter(|(_, slot)| slot == "decal") {
                    if let Some(raised) = self.meshes.get(&*mesh).and_then(|mesh| marks::onto(mesh, &over)) {
                        *mesh = self.meshes.add(raised);
                    }
                }
            }
            if !new.is_empty() {
                add_to(&mut made, new, &mut self.meshes);
                shape = solid(&made, &self.meshes);
            }
            let mut hung = Vec::new();
            for piece in fixed.drain(..) {
                let side = if piece.mirrored { "_L" } else { "_R" };
                let (mut next, mut on, mut at) = (piece.hangs, name.clone(), piece.at);
                while let Some(hangs) = next {
                    let own = format!("{}{side}", hangs.name);
                    let here = Fixed { model: hangs.model, at: Vec3::ZERO, hangs: None, ..piece };
                    let made: Vec<_> = bolted(&self.models, &here, &self.meshes).into_iter().flatten().collect();
                    let made: Vec<_> = made.into_iter().map(|(mesh, slot)| (self.meshes.add(mesh), slot)).collect();
                    hung.push((own.clone(), on, at + extras::sided(hangs.at, piece.mirrored), (hangs.swing)(), made));
                    (on, at, next) = (own, Vec3::ZERO, hangs.next.copied());
                }
            }
            let mut painted = |made: Vec<(Handle<Mesh>, String)>| -> Vec<_> {
                let paint = |(mesh, slot): (Handle<Mesh>, String)| {
                    let is_marking = slot == "decal";
                    let paint = paints.entry((slot, alike)).or_insert_with_key(|(slot, _)| {
                        let mut paint = surfaces::mech(slot, livery, &self.models.textures, &self.scars);
                        if let Some(own) = markings.as_ref().filter(|_| is_marking) {
                            paint.base.base_color_texture = Some(own.clone());
                        }
                        self.battle.add(paint)
                    });
                    (mesh, paint.clone(), is_marking)
                };
                made.into_iter().map(paint).collect()
            };
            let glows = made.iter().any(|(_, slot)| slot == "glow");
            let drawn = painted(made);
            for (name, parent, rest, swing, made) in hung {
                // Too thin to be worth scars of its own.
                planned.push(Planned { name: name.clone(), scarred: false, far: None, drawn: painted(made) });
                pieces.push(Piece {
                    name,
                    parent: Some(parent),
                    rest,
                    bulk: Vec3::ONE,
                    entity: Entity::PLACEHOLDER,
                    shape: Arc::default(),
                    scars: 0,
                    swing: Some(swing),
                    puffers: Vec::new(),
                    glows: false,
                });
            }
            planned.push(Planned {
                name: name.clone(),
                // There is only room for so many lists, and nobody sees a scar on what is hardly ever out, or as thin as
                // a cable.
                scarred: !shape.is_empty()
                    && from != BLADE
                    && !["cable", "sting", "whip"].iter().any(|thin| name.starts_with(thin)),
                far: Some(livery.armor.lerp(livery.accent, 0.3)),
                drawn,
            });
            pieces.push(Piece {
                shape,
                // A model made for one hand hangs from the other when it is held there.
                parent: parents[from].get(&model).map(|parent| on_the_side_of(&name, parent)),
                name,
                rest: node.transform.translation,
                bulk: build.bulk,
                entity: Entity::PLACEHOLDER,
                scars: 0,
                swing: None,
                puffers,
                glows,
            });
        }
        if let Some(first) = scales.first() {
            let own = |wanted: &Wanted| {
                let node = files[1..].iter().find_map(|file| self.nodes.get(file.named_nodes.get(wanted.model.as_str())?))?;
                let (_, made) = self.models.built.get(&node.mesh.as_ref()?.id())?;
                Some((node.transform.translation, self.meshes.get(&made.first()?.0)?.clone()))
            };
            let all: Vec<_> = scales.iter().filter_map(own).collect();
            let livery = &liveries[first.zone as usize];
            let alike = liveries.iter().position(|other| other == livery).expect("it is one of them");
            if let Some((sewn, mesh)) = Coat::sew(&all) {
                let paint = paints.entry((surfaces::MECH_PAINTED.into(), alike));
                let paint = paint.or_insert_with_key(|(slot, _)| {
                    self.battle.add(surfaces::mech(slot, livery, &self.models.textures, &self.scars))
                });
                let shape = self
                    .models
                    .shapes
                    .entry((true, SCALES.into()))
                    .or_insert_with(|| Arc::new(Shape::new(std::iter::once(&mesh))));
                let drawn = vec![(self.meshes.add(mesh), paint.clone(), false)];
                planned.push(Planned { name: SCALES.into(), scarred: true, far: Some(livery.armor), drawn });
                pieces.push(Piece {
                    name: SCALES.into(),
                    parent: Some("torso".into()),
                    rest: Vec3::ZERO,
                    bulk: Vec3::ONE,
                    entity: Entity::PLACEHOLDER,
                    shape: shape.clone(),
                    scars: 0,
                    swing: None,
                    puffers: Vec::new(),
                    glows: false,
                });
                coat = Some(Arc::new(sewn));
            }
        }
        let mut mech = Mech::new(pieces);
        mech.grips = kit.grips();
        mech.scales = coat.map(moving::Worn::new);
        mech.cloak = (!cuts.is_empty()).then(|| mech.hang_cloak(&cuts));
        Plan { mech, parts: planned }
    }

    /// Something too small to see in the paint that has a shader of its own. Drawn while the game loads, it has that
    /// shader made ready, or a mech would be black for a moment when somebody first picks such a paint.
    pub fn rehearse(&mut self, commands: &mut Commands, parent: Entity) {
        let pieces = self.models.built.values().flat_map(|(_, pieces)| pieces);
        let Some((mesh, slot)) = pieces.into_iter().find(|(_, slot)| slot == surfaces::MECH_PAINTED) else { return };
        let livery = Livery { pattern: Pattern::Bands, ..surfaces::LIONFISH };
        let paint = self.battle.add(surfaces::mech(slot, &livery, &self.models.textures, &self.scars));
        let tiny = Transform::from_scale(Vec3::splat(1e-4));
        commands.spawn((
            Rehearsal,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(paint),
            MeshTag::new(0),
            NoFrustumCulling,
            tiny,
            ChildOf(parent),
        ));
        let (mesh, paint) = (self.meshes.add(cloak::mesh(1)), self.cloth.add(cloak::material(Vec3::ONE, Vec3::ONE)));
        commands.spawn((Rehearsal, Mesh3d(mesh), MeshMaterial3d(paint), NoFrustumCulling, tiny, ChildOf(parent)));
    }

    /// A mech that never moves again, for scenery: one mesh for each of its materials, by name. It faces -z.
    /// Pieces whose names begin with one of `lost` are gone.
    pub fn still(&self, kit: &Kit, drive: Drive, lost: &[&str]) -> Vec<(String, Mesh)> {
        let files = [&self.models.mech, &self.models.parts].map(|file| self.gltfs.get(file).expect("loaded"));
        let node = |h: &Handle<GltfNode>| self.nodes.get(h).expect("loaded");
        let hangs_from = |own: usize, name: &str, model: &str| {
            let parent = files[own].named_nodes.iter().find(|(_, h)| node(h).children.iter().any(|c| node(c).name == model));
            parent.map(|(parent, _)| on_the_side_of(name, plain(parent)))
        };
        let [default, own] = files.map(|file| file.named_nodes.keys().map(|name| &**name));
        let wanted = kit.pieces(default, own);
        let pieces = wanted.iter().map(|Wanted { own, model, name, build, .. }| Piece {
            name: name.clone(),
            parent: hangs_from(usize::from(*own), name, model),
            rest: node(&files[usize::from(*own)].named_nodes[model.as_str()]).transform.translation,
            bulk: build.bulk,
            entity: Entity::PLACEHOLDER,
            shape: Arc::default(),
            scars: 0,
            swing: None,
            puffers: Vec::new(),
            glows: false,
        });
        let mut mech = Mech::new(pieces.collect());
        mech.drive = drive;
        (0..300).for_each(|_| mech.step(1.0 / 60.0));
        let mut whole: Vec<(String, Mesh)> = Vec::new();
        for (name, _, place) in mech.placed().filter(|(name, ..)| !lost.iter().any(|lost| name.starts_with(lost))) {
            let Some(Wanted { own, model, .. }) = wanted.iter().find(|wanted| wanted.name == name) else { continue };
            let from = usize::from(*own);
            let mesh = node(&files[from].named_nodes[model.as_str()]).mesh.as_ref();
            let Some((_, parts)) = mesh.and_then(|mesh| self.models.built.get(&mesh.id())) else { continue };
            let parts = parts.iter().filter_map(|(mesh, slot)| Some((self.meshes.get(mesh)?, slot.as_str())));
            let parts = parts.flat_map(|(mesh, slot)| match slot {
                surfaces::MECH_PAINTED => {
                    joined::apart(mesh).into_iter().map(|(paint, mesh)| (surfaces::MECH_PAINTS[paint], mesh)).collect()
                }
                _ => vec![(slot, mesh.clone())],
            });
            for (slot, mesh) in parts {
                let mesh = mesh.transformed_by(place);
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
        let files = self.models.place.iter().map(|file| self.gltfs.get(file).expect("loaded"));
        let mesh = files.into_iter().find_map(|file| file.named_meshes.get(name))?.id();
        self.models.built.get(&mesh).map(|(_, pieces)| pieces.clone())
    }

    /// The same for a piece of the colony or one of its blocks, where `now` says what each of its paints has become.
    pub fn repainted(&mut self, name: &str, now: impl Fn(&str) -> &str) -> Option<Vec<(Handle<Mesh>, String)>> {
        let files = [&self.models.colony, &self.models.arena].map(|file| self.gltfs.get(file).expect("loaded"));
        let mesh = files.into_iter().find_map(|file| file.named_meshes.get(name))?.id();
        let models = &mut *self.models;
        let (_, pieces) = models.built.get(&mesh)?;
        let pieces = pieces.iter().map(|(mesh, slot)| {
            let Some(of) = models.made_of.get(&mesh.id()) else { return (mesh.clone(), now(slot).to_string()) };
            let new = models.repainted.entry(mesh.id()).or_insert_with(|| {
                let paint = |slot| joined::paint_of(&surfaces::plain_colony(slot, &models.textures)).map(|(_, paint)| paint);
                let paints = of.iter().map(|(slot, corners)| Some((*corners, paint(slot)?, paint(now(slot))?)));
                let paints: Vec<_> = paints.collect::<Option<_>>().expect("only plain paints are joined, and become plain ones");
                let mut new = self.meshes.get(mesh).expect("loaded").clone();
                joined::repaint(&mut new, &paints);
                self.meshes.add(new)
            });
            (new.clone(), slot.clone())
        });
        Some(pieces.collect())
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

    /// A paint of its own that looks the same now, for what is to change without the rest that has it. `whose` says whose it is.
    pub fn own_paint(&mut self, slot: &str, whose: &str) -> Handle<ColonyMaterial> {
        let name = format!("{slot} of {whose}");
        if let Some(made) = self.models.paints.get(&name) {
            return made.clone();
        }
        let paint = self.paint(slot);
        let twin = self.colony.get(&paint).expect("a paint of ours").clone();
        let made = self.colony.add(twin);
        self.models.paints.insert(name, made.clone());
        made
    }

    /// The light that a paint gives off.
    pub fn shines(&self, paint: &Handle<ColonyMaterial>) -> LinearRgba {
        self.colony.get(paint).map_or(LinearRgba::BLACK, |paint| paint.base.emissive)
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

    /// The same paint of a lamp or a window once there is no power. The day still shines on it.
    pub fn unlit(&mut self, paint: &Handle<ColonyMaterial>) -> Handle<ColonyMaterial> {
        let mut material = self.colony.get(paint).expect("a paint of ours").clone();
        material.base.emissive = LinearRgba::rgb(0.02, 0.02, 0.022);
        material.base.base_color = Color::linear_rgb(0.85, 0.9, 0.95);
        self.colony.add(material)
    }

    /// The meshes of something that a big battle is fought over, each with the name of its material.
    pub fn stake(&self, name: &str) -> Vec<(Handle<Mesh>, String)> {
        let file = self.gltfs.get(&self.models.stakes).expect("loaded");
        let made = file.named_meshes.get(name).and_then(|mesh| self.models.built.get(&mesh.id()));
        made.map(|(_, pieces)| pieces.clone()).unwrap_or_else(|| {
            warn!("no model for {name}. art/blender/stakes.py makes them.");
            Vec::new()
        })
    }

    /// The meshes and materials of something breakable, or of a scrap of it.
    pub fn prop(&mut self, name: &str) -> Vec<(Handle<Mesh>, Handle<ColonyMaterial>)> {
        let file = self.gltfs.get(&self.models.props).expect("loaded");
        let made = file.named_meshes.get(name).and_then(|mesh| self.models.built.get(&mesh.id()));
        let Some((_, slots)) = made.cloned() else {
            warn!("no model for {name}. art/blender/props.py makes them.");
            return Vec::new();
        };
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
        let made = file.named_meshes.get(name).and_then(|mesh| self.models.built.get(&mesh.id()));
        let Some((_, slots)) = made.cloned() else { return false };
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology};

    /// The first win brings a marking that the arm didn't have, and only later ones are just another picture.
    #[test]
    fn only_a_later_win_is_just_another_picture() {
        let worn = |wins, number| -> Worn {
            (Kit::default(), [surfaces::LIONFISH; ZONES], Marks { wins, number, ..default() }, Extras::default())
        };
        assert!(only_won_more(&worn(1, None), &worn(2, None)));
        assert!(!only_won_more(&worn(0, None), &worn(1, None)));
        assert!(!only_won_more(&worn(1, None), &worn(2, Some(7))));
    }

    #[test]
    fn slivers_go_and_all_that_shows_stays() {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        // The last corner is where the first one is.
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0; 3]]);
        for all in [Indices::U16(vec![0, 1, 2, 0, 1, 3, 1, 1, 2]), Indices::U32(vec![0, 1, 2, 0, 1, 3, 1, 1, 2])] {
            mesh.insert_indices(all);
            drop_slivers(&mut mesh);
            assert_eq!(mesh.indices().unwrap().iter().collect::<Vec<_>>(), [0, 1, 2]);
            assert_eq!(mesh.count_vertices(), 4);
        }
        mesh.insert_indices(Indices::U16(vec![0, 1, 3]));
        drop_slivers(&mut mesh);
        assert_eq!(mesh.indices().unwrap().len(), 3);
    }
}
