//! The cape: a fortress in a bay between cliffs, and open sea in front of it under a storm at sunrise.
//!
//! The sea is one shader, cape.wesl. Each frame it is told what stands nearest, which beams burn and where
//! the player has just gone by, so that it can mirror and mark them.

use super::{Backdrop, Block, Picture, Scenery};
use crate::{
    fx::Dice,
    glacier::ridges,
    heavens,
    ice::Facets,
    shadows,
    surfaces::{self, ColonyMaterial, Kind, Textures, lit, works},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

pub(crate) const PICTURES: [Picture; 2] = [("storm.jpg", Kind::Color), ("waves.png", Kind::Numbers)];

/// Where the clouds have torn open: low, to the left of the fortress for whoever comes from the sea.
pub fn sun() -> Vec3 {
    Vec3::new(-0.88, 0.075, -0.47).normalize()
}

/// Where its light comes from. From as low as the sun is seen, nothing but shadow would reach the ground.
fn light() -> Vec3 {
    Vec3::new(-0.86, 0.4, 0.2).normalize()
}

/// What art/blender/cape.py calls the model for a block of this size.
pub fn part_name(size: Vec3) -> String {
    format!("cape_{}x{}x{}", size.x.round(), size.z.round(), size.y.round())
}

/// Whether a block is a part of the fortress or something else that was built, and not rock or the ground.
pub fn is_built(block: &Block) -> bool {
    let size = block.size();
    let cliff = size.y > 200.0 && size.x > 200.0;
    let rock = size.x < 100.0 && (size.z - size.x * 0.8).abs() < 0.5;
    let ground = size.x > 700.0 || (size.z == 60.0 && size.y < 28.0);
    !(cliff || rock || ground || is_road(size))
}

/// Whether a block of this size is a length of the cliff roads or one of the piers under them.
fn is_road(size: Vec3) -> bool {
    size.y == 8.0 || (size.x, size.z) == (14.0, 20.0)
}

/// The fortress's own paints.
pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    Some(match name {
        "keep" => works(t, Vec3::new(0.27, 0.285, 0.28), 0.82, 0.2),
        "keep_dark" => works(t, Vec3::new(0.1, 0.112, 0.118), 0.78, 0.45),
        "keep_pale" => works(t, Vec3::new(0.46, 0.45, 0.4), 0.86, 0.08),
        "keep_trim" => works(t, Vec3::new(0.4, 0.1, 0.045), 0.8, 0.15),
        "keep_lit" => StandardMaterial {
            emissive: LinearRgba::rgb(4.4, 3.3, 1.9),
            emissive_texture: Some(t.windows.clone()),
            emissive_exposure_weight: 0.0,
            ..works(t, Vec3::new(0.12, 0.13, 0.135), 0.7, 0.4)
        },
        "beacon" => lit(Vec3::new(11.0, 9.0, 6.0)),
        "beacon_hot" => lit(Vec3::new(9.0, 2.6, 0.7)),
        _ => return None,
    })
}

// These match cape.wesl.
const BOXES: usize = 24;
const BEAMS: usize = 12;
const WAKE: usize = 20;
const MECHS: usize = 4;

/// Matches `Cape` in cape.wesl.
#[derive(ShaderType, Debug, Clone)]
struct Settings {
    sun: Vec4,
    light: Vec4,
    counts: Vec4,
    mechs: [Vec4; MECHS],
    low: [Vec4; BOXES],
    high: [Vec4; BOXES],
    from_gun: [Vec4; BEAMS],
    to_end: [Vec4; BEAMS],
    wake: [Vec4; WAKE],
}

/// Which of the shaders in cape.wesl a thing gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Sky,
    Sea,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(Part)]
pub struct CapeMaterial {
    #[uniform(0)]
    settings: Settings,
    #[texture(1)]
    #[sampler(2)]
    storm: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    waves: Handle<Image>,
    part: Part,
}

impl From<&CapeMaterial> for Part {
    fn from(material: &CapeMaterial) -> Self {
        material.part
    }
}

impl Material for CapeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/cape.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.part == Part::Sky { AlphaMode::Blend } else { AlphaMode::Opaque }
    }
    /// The sky moves with the camera, so it has to be told to be behind everything.
    fn depth_bias(&self) -> f32 {
        if self.part == Part::Sky { -1.0e7 } else { 0.0 }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        pipeline: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let part = if key.bind_group_data == Part::Sky { "SKY" } else { "SEA" };
        if let Some(fragment) = &mut pipeline.fragment {
            fragment.shader_defs.push(part.into());
        }
        Ok(())
    }
}

/// A beam as the sea shows it.
#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub from: Vec3,
    pub to: Vec3,
    /// From 0 to 1.
    pub bright: f32,
    /// The lighthouse's, which is another color.
    pub lamp: bool,
}

/// What goes on over the sea. The game says so in every frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Weather {
    pub beams: Vec<Beam>,
    /// The mech whose wake is drawn.
    pub player: Vec3,
}

/// How many parts of the fortress go dark on their own: what each of the three dynamos feeds, and the lighthouse.
pub const QUARTERS: usize = 4;
/// Which of them is the lighthouse.
pub const LIGHT: usize = 3;

/// How bright the windows and lamps of each part of the fortress are, from 0 to 1. The game says so.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Fed(pub [f32; QUARTERS]);

impl Default for Fed {
    fn default() -> Self {
        Self([1.0; QUARTERS])
    }
}

/// The paints of each part that shine, with how bright they are while they are fed.
#[derive(Resource)]
pub(crate) struct Lit {
    paints: Vec<(usize, Handle<ColonyMaterial>, LinearRgba)>,
    last: Fed,
}

/// Which part of the fortress something belongs to that stands here. Like `quarter` in the simulation's beacon.rs.
fn part_of(at: Vec3) -> usize {
    match (is_of_the_light(at), at.z > -5_990.0, at.x < 0.0) {
        (true, ..) => LIGHT,
        (_, true, true) => 0,
        (_, true, false) => 1,
        _ => 2,
    }
}

/// Whether something that stands here is a part of the lighthouse.
fn is_of_the_light(at: Vec3) -> bool {
    at.x.abs() < 1.0 && (at.z + 6_680.0).abs() < 1.0 || is_the_girder(at)
}

fn is_the_girder(at: Vec3) -> bool {
    at.x.abs() < 1.0 && at.y > 300.0 && at.z > -6_890.0
}

/// A model that goes over with the lighthouse, by which piece of it that is.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tower {
    /// Its lower part, all the way up to its neck.
    Shaft,
    /// The neck, which carries the lamp.
    Neck,
    /// What it hangs on from behind.
    Girder,
}

impl Tower {
    /// Which piece a block is, by its size and where it stands.
    fn of(block: &Block) -> Option<Self> {
        let at = block.stand().translation;
        if is_the_girder(at) {
            return Some(Self::Girder);
        }
        match block.size().x {
            110.0 if is_of_the_light(at) => Some(Self::Shaft),
            60.0 if is_of_the_light(at) => Some(Self::Neck),
            _ => None,
        }
    }
}

/// Lets the windows and lamps of the fortress be as bright as they are fed.
pub(crate) fn feed(fed: Option<Res<Fed>>, lit: Option<ResMut<Lit>>, mut materials: ResMut<Assets<ColonyMaterial>>) {
    let (Some(fed), Some(mut lit)) = (fed, lit) else { return };
    if lit.last == *fed {
        return;
    }
    let last = std::mem::replace(&mut lit.last, *fed);
    for (part, paint, full) in &lit.paints {
        let bright = fed.0[*part];
        if bright != last.0[*part]
            && let Some(mut material) = materials.get_mut(paint)
        {
            material.base.emissive = LinearRgba::rgb(full.red * bright, full.green * bright, full.blue * bright);
        }
    }
}

/// The sea, what of the arena it can mirror, and the wake: where, when and how strong.
#[derive(Component)]
pub(crate) struct Sea {
    blocks: Vec<(Vec3, Vec3)>,
    wake: Vec<(Vec2, f32, f32)>,
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, blocks: &[Block]) -> Backdrop {
    commands.init_resource::<Weather>();
    commands.insert_resource(Fed::default());
    let textures = &scenery.workshop.models.textures;
    let (storm, waves) = (textures.own("storm.jpg"), textures.own("waves.png"));
    let settings = Settings {
        sun: sun().extend(0.0),
        light: light().extend(0.0),
        counts: Vec4::ZERO,
        mechs: [Vec4::splat(-1_000.0); MECHS],
        low: [Vec4::ZERO; BOXES],
        high: [Vec4::ZERO; BOXES],
        from_gun: [Vec4::ZERO; BEAMS],
        to_end: [Vec4::ZERO; BEAMS],
        wake: [Vec4::ZERO; WAKE],
    };
    let mut material = |part| {
        let settings = settings.clone();
        scenery.cape.add(CapeMaterial { settings, storm: storm.clone(), waves: waves.clone(), part })
    };
    let (sky, sea) = (material(Part::Sky), material(Part::Sea));
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky);
    lights(commands, parent);
    let wet = blocks.iter().filter(|block| block.min.y <= 0.0).map(|block| (block.min, block.max)).collect();
    commands.spawn((
        Sea { blocks: wet, wake: Vec::new() },
        Mesh3d(scenery.workshop.meshes.add(super::tether::sheet())),
        MeshMaterial3d(sea),
        Transform::default(),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(parent),
    ));

    let rock = scenery.frost.add(surfaces::sea_rock(&scenery.workshop.models.textures, &scenery.workshop.scars));
    let [slab, foot]: [Handle<ColonyMaterial>; 2] = ["keep", "keep_dark"].map(|name| scenery.workshop.paint(name));
    let mut paints = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        let size = block.size();
        if stand_fed(scenery, commands, parent, block, &mut paints) {
            continue;
        }
        let at = Transform::from_translation(((block.min + block.max) / 2.0).with_y(block.min.y));
        let cliff = size.y > 200.0 && size.x > 200.0;
        if !is_road(size) && (cliff || size.x < 100.0) {
            let seed = index as u32 + 1;
            let place = at.translation.xz();
            let mesh = scenery.workshop.later(move || if cliff { headland(size, place, seed) } else { crag(size, seed) });
            let mut piece = commands.spawn((Mesh3d(mesh), MeshMaterial3d(rock.clone()), at, ChildOf(parent)));
            if cliff && at.translation.x.abs() > 3_000.0 {
                piece.insert(NotShadowCaster);
            }
            continue;
        }
        let paint = if size.y > 20.0 { foot.clone() } else { slab.clone() };
        let mesh = scenery.workshop.meshes.add(ground(size));
        commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), at, ChildOf(parent)));
        if is_road(size) {
            continue;
        }
        edges(scenery, commands, parent, block);
    }
    commands.insert_resource(Lit { paints, last: Fed::default() });
    let range = scenery.workshop.later(range);
    commands.spawn((Mesh3d(range), MeshMaterial3d(rock), NoFrustumCulling, NotShadowCaster, NotShadowReceiver, ChildOf(parent)));

    let sun = sun();
    let probe = heavens::probe(move |way| {
        let up = way.with_y(way.y.abs());
        let glow = up.dot(sun).max(0.0).powi(4);
        let sky = Vec3::new(0.13, 0.17, 0.2) * (1.0 - 0.35 * up.y) + Vec3::new(0.8, 0.52, 0.26) * glow;
        // The sea is dark.
        sky * if way.y < 0.0 { 0.4 } else { 1.0 }
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 3_400.0, ..default() },
        haze: Some(DistanceFog {
            color: Color::linear_rgb(0.17, 0.225, 0.245),
            directional_light_color: Color::linear_rgb(0.09, 0.06, 0.028),
            directional_light_exponent: 6.0,
            // As cape.wesl has it.
            falloff: FogFalloff::Exponential { density: 0.000105 },
        }),
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.8, 0.56), illuminance: 7_500.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1_500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-light(), Vec3::Y),
        ChildOf(parent),
    ));
    // The open sky over the sea, on all that faces it.
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.66, 0.82, 1.0), illuminance: 2_600.0, ..default() },
        Transform::default().looking_to(-Vec3::new(0.3, 0.5, 0.85), Vec3::Y),
        ChildOf(parent),
    ));
}

/// Puts up a block of the fortress with lamps and windows that go dark with its part of it, and says whether there is a model
/// for it.
fn stand_fed(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    block: &Block,
    paints: &mut Vec<(usize, Handle<ColonyMaterial>, LinearRgba)>,
) -> bool {
    let at = block.stand();
    // What stands out at sea has power of its own.
    if at.translation.z > -4_800.0 {
        return stand(scenery, commands, parent, &part_name(block.size()), at);
    }
    let Some(pieces) = scenery.workshop.pieces(&part_name(block.size())) else { return false };
    let (part, tower) = (part_of(at.translation), Tower::of(block));
    for (mesh, slot) in pieces {
        let shines = matches!(slot.as_str(), "keep_lit" | "lamp");
        let paint = if shines {
            let paint = scenery.workshop.own_paint(&slot, &format!("part {part} of the fortress"));
            if !paints.iter().any(|(_, known, _)| *known == paint) {
                let full = scenery.workshop.shines(&paint);
                paints.push((part, paint.clone(), full));
            }
            paint
        } else {
            scenery.workshop.paint(&slot)
        };
        let mut piece = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), at, ChildOf(parent)));
        if matches!(slot.as_str(), "decal" | "lamp") {
            piece.insert(NotShadowCaster);
        }
        if let Some(tower) = tower {
            piece.insert(tower);
        }
    }
    true
}

/// Puts up one of the place's own models, and says whether there is one by that name.
pub(super) fn stand(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, name: &str, at: Transform) -> bool {
    let Some(pieces) = scenery.workshop.pieces(name) else { return false };
    for (mesh, slot) in pieces {
        let paint = scenery.workshop.paint(&slot);
        let mut piece = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), at, ChildOf(parent)));
        if matches!(slot.as_str(), "decal" | "lamp") {
            piece.insert(NotShadowCaster);
        }
    }
    true
}

/// A step of the ground: its top and its sides, with the plates of the picture as large everywhere.
fn ground(size: Vec3) -> Mesh {
    const REPEAT: f32 = 48.0;
    let half = size / 2.0;
    let sides = [
        (Vec3::Y, Vec3::X, Vec3::NEG_Z, size.y, half.x, half.z),
        (Vec3::Z, Vec3::X, Vec3::Y, half.z, half.x, half.y),
        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y, half.z, half.x, half.y),
        (Vec3::X, Vec3::NEG_Z, Vec3::Y, half.x, half.z, half.y),
        (Vec3::NEG_X, Vec3::Z, Vec3::Y, half.x, half.z, half.y),
    ];
    let (mut at, mut normals, mut uvs, mut index) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (side, (out, across, up, far, wide, high)) in sides.into_iter().enumerate() {
        let middle = if side == 0 { Vec3::ZERO } else { Vec3::Y * half.y };
        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            at.push(middle + out * far + across * wide * u + up * high * v);
            normals.push(out);
            uvs.push(Vec2::new(wide * u, -high * v) / REPEAT);
        }
        index.extend([0, 1, 2, 0, 2, 3].map(|corner| side as u32 * 4 + corner));
    }
    let count = at.len();
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.62_f32, 0.62, 0.62, 1.0]; count])
        .with_inserted_indices(Indices::U32(index));
    mesh.with_generated_tangents().expect("it has all that takes")
}

/// Dresses the side of a step that looks out to sea, and those of the yards that look at the basin.
fn edges(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, block: &Block) {
    let size = block.size();
    if size.x < 400.0 {
        return;
    }
    let mut row = |from: Vec3, along: Vec3, long: f32, turn: f32| {
        let count = (long / 100.0).round().max(1.0);
        for step in 0..count as u32 {
            let at = from + along * long * (step as f32 + 0.5) / count;
            let stretch = Vec3::new(long / count / 100.0, 1.0, 1.0);
            let place = Transform { translation: at, rotation: Quat::from_rotation_y(turn), scale: stretch };
            stand(scenery, commands, parent, "rim", place);
        }
    };
    if size.x > 2_000.0 {
        // Its middle is open where the stairs go up.
        row(Vec3::new(block.min.x, block.max.y, block.max.z), Vec3::X, size.x, std::f32::consts::PI);
    } else if block.min.x > 0.0 {
        row(block.max.with_x(block.min.x), Vec3::NEG_Z, size.z, std::f32::consts::FRAC_PI_2);
    } else {
        row(block.max, Vec3::NEG_Z, size.z, -std::f32::consts::FRAC_PI_2);
    }
}

/// Rock that fills a block of this size: cliffs broken into buttresses and gullies, level on top.
fn crag(size: Vec3, seed: u32) -> Mesh {
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9) | 1);
    let mut out = Facets::default();
    let half = size / 2.0;
    let thin = size.x.min(size.z);
    // How far in it is broken away at the most, and how long its edges are.
    let (deep, fine) = ((thin * 0.17).min(58.0), (thin * 0.09).clamp(7.0, 30.0));
    let shift = Vec2::new(dice.unit(), dice.unit()) * 900.0;
    let mut round = Vec::new();
    for (from, to) in [
        (Vec2::new(-1.0, 1.0), Vec2::ONE),
        (Vec2::ONE, Vec2::new(1.0, -1.0)),
        (Vec2::new(1.0, -1.0), Vec2::NEG_ONE),
        (Vec2::NEG_ONE, Vec2::new(-1.0, 1.0)),
    ] {
        let (from, to) = (from * half.xz(), to * half.xz());
        let count = (from.distance(to) / fine).ceil().max(3.0) as usize;
        round.extend((0..count).map(|step| from.lerp(to, step as f32 / count as f32)));
    }
    let rows = (size.y / (fine * 1.5)).ceil().max(4.0) as usize;
    let at = |column: usize, row: usize| {
        let edge = round[column % round.len()];
        let high = row as f32 / rows as f32;
        // Gullies run down it, so what is above another is much like it.
        let along = edge + shift;
        let place = |scale: f32| ridges(Vec2::new(along.x + along.y * 0.37, along.y - along.x * 0.37) / scale + high * 0.18);
        let gully = 1.0 - (place(deep * 9.0) * 1.1 + place(deep * 3.0) * 0.45).min(1.0);
        let ledge = ((high * 5.0 + gully * 2.0).fract() * 0.16).min(0.16);
        let back = deep * ((0.1 + 0.62 * gully) * (0.35 + 0.65 * high) + ledge + 0.24 * high.powi(4));
        let limit = half.xz() - back;
        let on = edge.clamp(-limit, limit);
        // Darker where it is wet, in its gullies, and in bands.
        let bands = ridges(Vec2::new((along.x + along.y) * 0.4, high * size.y * 1.8) / 34.0);
        let wet = 0.35 + 0.65 * (high * size.y / 26.0).min(1.0);
        let shade = wet * (1.0 - 0.45 * gully * (1.0 - 0.5 * high)) * (0.5 + 0.75 * bands.min(0.8));
        (Vec3::new(on.x, size.y * high.min(1.0) - if row == 0 { 4.0 } else { 0.0 }, on.y), shade)
    };
    for row in 0..rows {
        for column in 0..round.len() {
            let corners = [at(column, row), at(column + 1, row), at(column + 1, row + 1), at(column, row + 1)];
            out.quad(corners.map(|c| c.0), corners.map(|c| c.1));
        }
    }
    // Level inside its edge, in rings.
    let rings = [1.0, 0.9, 0.72, 0.45, 0.0];
    let top = |column: usize, ring: usize| {
        let edge = at(column, rows).0;
        let low = if ring == 0 || ring == 4 { 0.0 } else { ridges((edge.xz() * rings[ring] + shift) / 160.0) * 2.0 };
        Vec3::new(edge.x * rings[ring], size.y - low, edge.z * rings[ring])
    };
    for ring in 0..rings.len() - 1 {
        for column in 0..round.len() {
            out.quad([top(column, ring), top(column + 1, ring), top(column + 1, ring + 1), top(column, ring + 1)], [1.0; 4]);
        }
    }
    out.mesh()
}

/// A cliff of the coast, worn down from its block: round at the corners, cut by gullies and uneven along its top.
/// Where the fortress and its guns stand on it, it keeps to the block.
fn headland(size: Vec3, at: Vec2, seed: u32) -> Mesh {
    let mut out = Facets::default();
    let half = size.xz() / 2.0;
    let thin = size.x.min(size.z);
    let corner = |turn: usize, columns: usize| {
        let (sin, cos) = (turn as f32 / columns as f32 * std::f32::consts::TAU).sin_cos();
        // Between a circle and a square.
        let long = (sin.abs().powi(5) + cos.abs().powi(5)).powf(-0.2);
        (Vec2::new(-cos, sin) * long, Vec2::new(-cos * cos.abs().powi(2), sin * sin.abs().powi(2)).normalize())
    };
    let columns = ((half.x + half.y) * 4.0 / 15.0) as usize;
    let rows = (size.y / 21.0).ceil() as usize;
    let shift = Vec2::splat(seed as f32 * 61.7);
    let smooth = |low: f32, high: f32, at: f32| {
        let share = ((at - low) / (high - low)).clamp(0.0, 1.0);
        share * share * (3.0 - 2.0 * share)
    };
    let from_gun = |there: Vec2| there.distance(Vec2::new(1_480.0 * there.x.signum(), -4_900.0));
    // How high it comes at a place, which is lowest along its edge.
    let peak = (thin * 0.9).min(330.0);
    let top_at = |place: Vec2, inside: f32| {
        let there = at + place;
        let crests = (ridges((there + shift) / peak) * 1.25).min(1.0) * 0.75 + ridges((there + shift) / 90.0) * 0.25;
        let low = 0.4 * (1.0 - smooth(0.0, 0.62, inside)) + 0.4 * (1.0 - crests);
        size.y * (1.0 - low * smooth(70.0, 320.0, from_gun(there)))
    };
    // Each column's foot, the way in from there, how far it may go in, and how much of that it does.
    let round: Vec<(Vec2, Vec2, f32, f32)> = (0..columns)
        .map(|turn| {
            let (edge, out_of) = corner(turn, columns);
            let edge = edge * half;
            let there = at + edge;
            let free = smooth(1_330.0, 1_750.0, there.x.abs()).max(0.12);
            let bays = 1.0 - (ridges((there + shift) / 620.0) * 1.3).min(1.0);
            (edge, out_of, free, bays)
        })
        .collect();
    let on = |column: usize, row: usize| {
        let (edge, out_of, free, bays) = round[column % columns];
        let high = row as f32 / rows as f32;
        // Slanted, so that no gully goes straight up and down.
        let there = at + edge + shift + Vec2::new(0.5, -0.35) * high * size.y;
        let gully = 1.0 - (ridges(there / 170.0) * 1.35).min(1.0);
        let rough = ridges(Vec2::new(edge.x + edge.y, high * size.y * 1.4 + edge.x * 0.3) / 95.0 + shift);
        let deep = free * (thin * 0.3).min(170.0) * bays + (6.0 + 40.0 * free.max(0.3)) * gully;
        // Scree at its foot, steep over that, and leaning back near its top.
        let lean = 0.45 + 0.3 * high + 0.25 * high.powi(5);
        let taper = free * thin * 0.16 * high;
        let back = deep * lean + taper + 16.0 * (1.0 - rough) * (0.3 + high) - if row == 0 { 5.0 } else { 0.0 };
        let place = edge - out_of * back.clamp(0.0, thin * 0.44);
        let y = top_at(place, 0.0) * high;
        let shade = (0.5 + 0.5 * (y / 40.0).min(1.0)) * (1.0 - 0.42 * gully * (1.0 - 0.6 * high)) * (0.66 + 0.5 * rough.min(0.7));
        (Vec3::new(place.x, if row == 0 { -4.0 } else { y }, place.y), shade)
    };
    for row in 0..rows {
        for column in 0..columns {
            let corners = [on(column, row), on(column + 1, row), on(column + 1, row + 1), on(column, row + 1)];
            out.quad(corners.map(|c| c.0), corners.map(|c| c.1));
        }
    }
    // Over its top, from its rim to the middle.
    let rings = [1.0, 0.92, 0.83, 0.73, 0.62, 0.5, 0.37, 0.22, 0.0];
    let top = |column: usize, ring: usize| {
        let (edge, _) = on(column, rows);
        let place = edge.xz() * rings[ring];
        let y = if ring == 0 { edge.y } else { top_at(place, 1.0 - rings[ring]) };
        Vec3::new(place.x, y, place.y)
    };
    for ring in 0..rings.len() - 1 {
        for column in 0..columns {
            let corners = [top(column, ring), top(column + 1, ring), top(column + 1, ring + 1), top(column, ring + 1)];
            let shade = corners.map(|at| 0.7 + 0.4 * ridges((at.xz() + shift) / 70.0).min(0.8));
            out.quad(corners, shade);
        }
    }
    out.mesh()
}

/// The land behind the coast: it goes on to both sides out of sight, and up into snow.
fn range() -> Mesh {
    const WIDE: usize = 260;
    const DEEP: usize = 56;
    let at = |column: usize, row: usize| {
        let side = column as f32 / (WIDE - 1) as f32 * 2.0 - 1.0;
        // Closer together in the middle.
        let x = side * (0.35 + 0.65 * side * side) * 42_000.0;
        let back = (row as f32 / (DEEP - 1) as f32).powf(1.9) * 21_000.0;
        let bays = ridges(Vec2::new(x / 5_200.0, 3.0)) * 2_600.0;
        // Past the arena the coast falls away from whoever looks, so that the bay stands out before it.
        let shore = -6_850.0 - (x.abs() - 6_600.0).max(0.0) * 0.32 - bays * ((x.abs() - 6_600.0) / 6_000.0).clamp(0.0, 1.0);
        let place = Vec2::new(x, shore - back);
        let rise = ((back - 250.0) / 8_500.0).clamp(0.0, 1.0);
        let cliffs = (back / 260.0).min(1.0) * (230.0 + 260.0 * ridges(place / 900.0));
        // Lower behind the lighthouse, so that it has the sky to itself.
        let pass = 1.0 - 0.8 * (-(x / 1_700.0).powi(2)).exp();
        let peaks = ridges(place / 4_300.0) * 4_300.0 * rise.powf(0.8) * (1.0 - 0.4 * (back / 21_000.0)) * pass;
        Vec3::new(x, cliffs + peaks - 25.0 - place.length_squared() / 13_000_000.0, place.y)
    };
    let (mut points, mut normals, mut index) = (Vec::new(), Vec::new(), Vec::new());
    for row in 0..DEEP {
        for column in 0..WIDE {
            points.push(at(column, row));
            let across = at((column + 1).min(WIDE - 1), row) - at(column.saturating_sub(1), row);
            let away = at(column, (row + 1).min(DEEP - 1)) - at(column, row.saturating_sub(1));
            normals.push(across.cross(away).normalize_or(Vec3::Y));
            if row + 1 < DEEP && column + 1 < WIDE {
                let [a, b, c, d] =
                    [row * WIDE + column, row * WIDE + column + 1, (row + 1) * WIDE + column + 1, (row + 1) * WIDE + column];
                index.extend([a, b, c, a, c, d].map(|corner| corner as u32));
            }
        }
    }
    let count = points.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0_f32; 4]; count])
        .with_inserted_indices(Indices::U32(index))
}

/// Seconds that a wake lasts, and from this high up none is left.
const LASTS: f32 = 5.0;
const LOW: f32 = 42.0;

/// Tells the sea what is near it now, and keeps it under the camera.
pub(crate) fn flow(
    time: Res<Time>,
    weather: Option<Res<Weather>>,
    mechs: Query<&crate::mech::Mech>,
    camera: Single<&Transform, (crate::voyage::Main, Without<Sea>)>,
    sea: Option<Single<(&mut Sea, &MeshMaterial3d<CapeMaterial>, &mut Transform)>>,
    mut materials: ResMut<Assets<CapeMaterial>>,
) {
    let (Some(weather), Some(sea)) = (weather, sea) else { return };
    let (mut sea, material, mut place) = sea.into_inner();
    let eye = camera.translation;
    // In steps, so that nothing about it swims.
    let under = (eye / 200.0).round() * 200.0;
    place.set_if_neq(Transform::from_xyz(under.x, 0.0, under.z));

    let now = time.elapsed_secs_wrapped();
    let at = weather.player.xz();
    let strong = (1.0 - weather.player.y / LOW).clamp(0.0, 1.0);
    let last = sea.wake.first().copied();
    if last.is_none_or(|(there, when, _)| there.distance(at) > 400.0 || when > now) {
        // Started anew, somewhere else.
        sea.wake.clear();
        sea.wake.extend([(at, now, strong), (at, now, strong)]);
    }
    sea.wake[0] = (at, now, strong);
    // Points further apart the faster it goes, to last as long.
    if sea.wake[1].1 < now - LASTS / (WAKE - 2) as f32 {
        sea.wake.insert(1, (at, now, strong));
    }
    sea.wake.truncate(WAKE);

    let Some(mut material) = materials.get_mut(&material.0) else { return };
    let settings = &mut material.settings;
    let ahead = eye + camera.forward() * 260.0;
    let far = |low: &Vec3, high: &Vec3| ahead.with_y(0.0).distance(ahead.with_y(0.0).clamp(low.with_y(0.0), high.with_y(0.0)));
    sea.blocks.sort_by(|a, b| far(&a.0, &a.1).total_cmp(&far(&b.0, &b.1)));
    for (index, (low, high)) in sea.blocks.iter().take(BOXES).enumerate() {
        let shade = 0.75 + 0.5 * ((high.x - low.x) * 0.37).fract();
        (settings.low[index], settings.high[index]) = (low.extend(shade), high.extend(0.0));
    }
    let mut near: Vec<Vec4> = mechs.iter().map(|mech| mech.at.extend(mech.drive.thrust.max(mech.drive.charge * 0.7))).collect();
    near.sort_by(|a, b| a.xyz().distance_squared(eye).total_cmp(&b.xyz().distance_squared(eye)));
    near.resize(MECHS, Vec4::splat(-1_000.0));
    settings.mechs.copy_from_slice(&near);
    for (index, beam) in weather.beams.iter().take(BEAMS).enumerate() {
        settings.from_gun[index] = beam.from.extend(beam.bright);
        settings.to_end[index] = beam.to.extend(f32::from(beam.lamp));
    }
    for (slot, (at, when, strong)) in settings.wake.iter_mut().zip(&sea.wake) {
        *slot = Vec4::new(at.x, at.y, now - when, *strong);
    }
    settings.counts =
        Vec4::new(sea.blocks.len().min(BOXES) as f32, weather.beams.len().min(BEAMS) as f32, sea.wake.len() as f32, 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let values = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).expect("it has positions");
        values.iter().copied().map(Vec3::from).collect()
    }

    #[test]
    fn rock_stays_inside_its_block() {
        let rocks = [Vec3::new(60.0, 90.0, 48.0), Vec3::new(90.0, 60.0, 72.0)].map(|size| (size, crag(size, 1)));
        let coast = [(680.0, 330.0, 1_240.0, 1_620.0), (2_600.0, 330.0, 110.0, 0.0), (900.0, 470.0, 900.0, -6_300.0)];
        let coast = coast.map(|(x, y, z, side)| (Vec3::new(x, y, z), headland(Vec3::new(x, y, z), Vec2::new(side, -5_480.0), 3)));
        for (size, mesh) in rocks.into_iter().chain(coast) {
            let points = points(&mesh);
            for at in &points {
                assert!(at.x.abs() <= size.x / 2.0 + 5.1 && at.z.abs() <= size.z / 2.0 + 5.1 && at.y <= size.y + 0.01, "{at}");
            }
            let highest = points.iter().map(|at| at.y).fold(0.0, f32::max);
            assert!(highest > size.y * 0.72, "{highest} of {}", size.y);
        }
        // Round the gun on it a headland is level. What is lower than this belongs to the cliff beside it.
        let points = points(&headland(Vec3::new(680.0, 330.0, 1_240.0), Vec2::new(1_620.0, -5_480.0), 3));
        let gun = Vec2::new(1_480.0 - 1_620.0, -4_900.0 + 5_480.0);
        let near = points.iter().filter(|at| at.xz().distance(gun) < 60.0 && at.y > 312.0);
        assert!(near.clone().count() > 8 && near.clone().all(|at| at.y > 329.0));
    }

    #[test]
    fn the_land_is_out_of_reach_and_lower_behind_the_lighthouse() {
        let points = points(&range());
        assert!(points.iter().all(|at| at.z < -6_800.0));
        let highest =
            |near: f32, far: f32| points.iter().filter(|at| (near..far).contains(&at.x.abs())).map(|at| at.y).fold(0.0, f32::max);
        assert!(highest(0.0, 600.0) < highest(3_000.0, 9_000.0) * 0.6);
    }
}
