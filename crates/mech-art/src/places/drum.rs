//! The city in the drum. A lamp down the axis lights it, the land closes overhead, and the hole in
//! the middle of it looks out at space.

use super::evening::{Daylight, Window};
use super::{Backdrop, Block, Breach, Picture, Scenery};
use crate::{
    heavens::{self},
    shadows,
    surfaces::{ColonyMaterial, Kind, Textures, flat, lit, paint as color, surface},
};
use bevy::{
    asset::RenderAssetUsages,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshTag, PrimitiveTopology},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use std::f32::consts::PI;

/// The axis is this high over the arena. art/blender/drum_land.py has the drum's measures.
const AXIS: f32 = 3040.0;
/// The air's own color, and how much of it is in front of something a metre further off.
const AIR: Vec3 = Vec3::new(0.27, 0.36, 0.44);
const HAZE: f32 = 1.0 / 10_500.0;
/// The great hole overhead: its angle round the axis, z and radius.
const GREAT_HOLE: Vec3 = Vec3::new(1.72, -5200.0, 1100.0);
/// How far a shutter slides, and how high one piece of a spoke is.
const SLIDE: f32 = 104.0;
const PIECE: f32 = 504.0;

/// What art/blender/drum_textures.py painted for it.
pub(super) const PICTURES: [Picture; 13] = [
    ("stone_color.png", Kind::Color),
    ("stone_orm.png", Kind::Numbers),
    ("stone_normal.png", Kind::Numbers),
    ("glass_color.png", Kind::Color),
    ("glass_orm.png", Kind::Numbers),
    ("glass_normal.png", Kind::Numbers),
    ("glass_glow.png", Kind::Color),
    ("facade_color.png", Kind::Color),
    ("facade_orm.png", Kind::Numbers),
    ("road_color.png", Kind::Color),
    ("lawn_color.png", Kind::Color),
    ("land.jpg", Kind::Color),
    ("clouds.png", Kind::Numbers),
];

/// What the city is built of.
pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    let stone = |color: Vec3| surface(&t.own_set("stone"), color, 1.0, 0.0);
    let lawn = |color: Vec3, rough: f32| flat(&t.own("lawn_color.png"), color, rough);
    Some(match name {
        "stone" => stone(Vec3::new(0.78, 0.755, 0.7)),
        "clay" => stone(Vec3::new(0.66, 0.31, 0.18)),
        "asphalt" => stone(Vec3::new(0.115, 0.115, 0.12)),
        "glass" => StandardMaterial {
            emissive: LinearRgba::rgb(1.5, 1.5, 1.5),
            emissive_texture: Some(t.own("glass_glow.png")),
            emissive_exposure_weight: 0.0,
            ..surface(&t.own_set("glass"), Vec3::splat(1.7), 1.0, 1.0)
        },
        "facade" => StandardMaterial {
            base_color: color(Vec3::splat(1.1)),
            base_color_texture: Some(t.own("facade_color.png")),
            metallic_roughness_texture: Some(t.own("facade_orm.png")),
            perceptual_roughness: 1.0,
            metallic: 1.0,
            ..default()
        },
        "road" => flat(&t.own("road_color.png"), Vec3::ONE, 0.8),
        "lawn" => lawn(Vec3::new(0.62, 0.66, 0.55), 0.95),
        "leaf" => lawn(Vec3::new(0.34, 0.44, 0.26), 0.9),
        "warning" => lit(Vec3::new(0.5, 0.14, 0.02)),
        "burnt" => surface(&t.hull, Vec3::new(0.09, 0.075, 0.065), 0.8, 0.6),
        _ => return None,
    })
}

/// The lamp is overhead, and the light comes down it from behind the start and to the left.
pub fn sun() -> Vec3 {
    Vec3::new(-0.5, 0.66, 0.42).normalize()
}

/// What art/blender/drum.py calls the building for a block of this size.
pub fn building_name(size: Vec3) -> String {
    format!("city_{}x{}x{}", size.x.round(), size.z.round(), size.y.round())
}

/// Matches drum.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DrumMaterial {
    /// The air, the great hole overhead, and the z of a wall that ends the drum on this side, or 0.
    #[uniform(0)]
    drum: [Vec4; 3],
    #[texture(1)]
    #[sampler(2)]
    land: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    clouds: Handle<Image>,
    #[texture(5, dimension = "cube")]
    #[sampler(6)]
    stars: Handle<Image>,
    #[texture(7)]
    #[sampler(8)]
    globe: Handle<Image>,
}

impl Material for DrumMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/drum.wesl".into()
    }
    /// The sky is drawn after everything solid, and before anything else that can be seen through.
    /// What is under the hole is solid, or the sky would be drawn over it.
    fn alpha_mode(&self) -> AlphaMode {
        if self.drum[0].w > 0.5 { AlphaMode::Opaque } else { AlphaMode::Blend }
    }
    fn depth_bias(&self) -> f32 {
        -1.0e7
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Matches gale.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct GaleMaterial {
    #[uniform(0)]
    dust: Vec4,
    #[texture(1)]
    #[sampler(2)]
    maps: Handle<Image>,
}

impl Material for GaleMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/gale.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &bevy::pbr::MaterialPipeline,
        descriptor: &mut bevy::render::render_resource::RenderPipelineDescriptor,
        _: &bevy::mesh::MeshVertexBufferLayoutRef,
        _: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        // Seen from inside as well.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// What the hole in the ground is doing. The game says so every frame.
#[derive(Component, Default)]
pub struct Hole {
    /// How far the shutters under it are open, from 0 to 1.
    pub open: f32,
    /// How hard the air rushes out, from 0 to 1.
    pub force: f32,
    /// The lamps round it are flashing.
    pub warns: bool,
    lamps: Handle<ColonyMaterial>,
    lit: Option<bool>,
}

/// One half of the shutters: which way it slides.
#[derive(Component)]
pub struct Shutter(f32);

/// The funnel of dust.
#[derive(Component)]
pub struct Gale;

pub(super) fn raise(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    blocks: &[Block],
    breach: Option<&Breach>,
) -> Backdrop {
    let backdrop = city(scenery, commands, parent, blocks, breach, None);
    put(scenery, commands, parent, "streets", Transform::IDENTITY, Shadow::Receives);
    for part in 0..4 {
        put(scenery, commands, parent, &format!("trees_{part}"), Transform::IDENTITY, Shadow::Both);
    }
    backdrop
}

/// The drum with these buildings in it, but with no ground between them. With a `wall`, the drum ends at that z.
pub(super) fn city(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    blocks: &[Block],
    breach: Option<&Breach>,
    wall: Option<f32>,
) -> Backdrop {
    // Nothing of it stands behind the wall.
    let inside = |z: f32| wall.is_none_or(|wall| z > wall);
    let drum = DrumMaterial {
        drum: [AIR.extend(0.0), GREAT_HOLE.extend(HAZE), Vec4::new(wall.unwrap_or(0.0), 0.0, 0.0, 0.0)],
        land: scenery.workshop.models.textures.own("land.jpg"),
        clouds: scenery.workshop.models.textures.own("clouds.png"),
        stars: scenery.sky.stars(),
        globe: scenery.sky.globe(),
    };
    let space = scenery.drums.add(DrumMaterial { drum: [AIR.extend(1.0), Vec4::ZERO, Vec4::ZERO], ..drum.clone() });
    let sky = scenery.drums.add(drum);
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky);
    lights(commands, parent);

    for (index, block) in blocks.iter().enumerate() {
        let stand = block.stand();
        let name = building_name(block.size());
        if !put(scenery, commands, parent, &name, stand, Shadow::Both) {
            warn!("block {index} has no model, {name}. art/blender/drum.py makes them.");
        }
        // The spokes go on to the axis.
        if block.max.y > 500.0 {
            let mut foot = block.max.y;
            while foot < AXIS - 100.0 {
                let shadow = if foot < 1_000.0 { Shadow::Both } else { Shadow::None };
                put(scenery, commands, parent, "spoke", stand.with_translation(stand.translation.with_y(foot)), shadow);
                foot += PIECE;
            }
        }
    }
    let suburb = if wall.is_some() { "breach_suburb" } else { "suburb" };
    for part in 0..12 {
        put(scenery, commands, parent, &format!("{suburb}_{part}"), Transform::IDENTITY, Shadow::None);
    }
    // More spokes further down the drum.
    for (x, z) in
        [(375.0, -2_700.0), (-375.0, -2_700.0), (375.0, 2_700.0), (-375.0, 2_700.0)].into_iter().filter(|(_, z)| inside(*z))
    {
        for piece in 0..6 {
            let at = Transform::from_xyz(x, piece as f32 * PIECE, z);
            put(scenery, commands, parent, "spoke", at, Shadow::None);
        }
    }
    if let Some(breach) = breach {
        hole(scenery, commands, parent, breach, space);
    }

    let probe = heavens::probe(|way| {
        // Land all round, lit evenly, the lamp overhead, and the pale streets below.
        let land = Vec3::new(0.30, 0.34, 0.25);
        let lamp = Vec3::new(1.0, 0.92, 0.76) * (1.0 - way.x.abs() * 1.3).clamp(0.0, 1.0).powi(2) * way.y.clamp(0.0, 1.0);
        let ground = Vec3::new(0.27, 0.26, 0.24);
        let up = ((way.y + 0.06) * 8.0).clamp(0.0, 1.0);
        let low = AIR * 1.1 * (1.0 - way.y.abs() * 2.0).clamp(0.0, 1.0);
        ground * (1.0 - up) + (land + low + lamp) * up
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 2_600.0, ..default() },
        haze: Some(DistanceFog {
            color: Color::linear_rgb(AIR.x, AIR.y, AIR.z),
            directional_light_color: Color::BLACK,
            directional_light_exponent: 8.0,
            falloff: FogFalloff::Exponential { density: HAZE },
        }),
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        Daylight(10_500.0),
        DirectionalLight { color: Color::srgb(1.0, 0.91, 0.78), illuminance: 10_500.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    // What the land on the other side throws back.
    commands.spawn((
        Daylight(1_900.0),
        DirectionalLight { color: Color::srgb(0.84, 0.95, 1.0), illuminance: 1_900.0, ..default() },
        Transform::default().looking_to(Vec3::new(-0.6, -0.55, -0.3), Vec3::Y),
        ChildOf(parent),
    ));
}

#[derive(Clone, Copy, PartialEq)]
enum Shadow {
    Both,
    Receives,
    None,
}

/// One of the models in drum.glb, and whether it was found.
fn put(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, name: &str, at: Transform, shadow: Shadow) -> bool {
    let Some(pieces) = scenery.workshop.pieces(name) else { return false };
    for (mesh, slot) in pieces {
        let paint = scenery.workshop.paint(&slot);
        let mut piece = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), at, ChildOf(parent)));
        if matches!(slot.as_str(), "glass" | "lamp") {
            piece.insert(Window(at.translation));
        }
        if shadow != Shadow::Both || matches!(slot.as_str(), "lamp" | "heat" | "warning") {
            piece.insert(NotShadowCaster);
        }
        if shadow == Shadow::None {
            piece.insert(NotShadowReceiver);
        }
    }
    true
}

/// The hull's frame, the shutters under it, and space under those.
fn hole(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, breach: &Breach, space: Handle<DrumMaterial>) {
    let lamps = scenery.workshop.paint("warning");
    let at = Transform::from_translation(breach.at);
    commands.spawn((Hole { lamps, ..default() }, at, Visibility::default(), ChildOf(parent)));
    put(scenery, commands, parent, "hole", at, Shadow::Both);
    for side in [1.0, -1.0] {
        let pieces = scenery.workshop.pieces("shutter").unwrap_or_default();
        let turn = Quat::from_rotation_y(if side < 0.0 { PI } else { 0.0 });
        for (mesh, slot) in pieces {
            let paint = scenery.workshop.paint(&slot);
            let stand = at.with_rotation(turn);
            commands.spawn((Shutter(side), Mesh3d(mesh), MeshMaterial3d(paint), stand, NotShadowCaster, ChildOf(parent)));
        }
    }
    let meshes = &mut scenery.workshop.meshes;
    let below = meshes.add(Circle::new(breach.radius + 24.0).mesh().build().rotated_by(Quat::from_rotation_x(-PI / 2.0)));
    commands.spawn((
        Mesh3d(below),
        MeshMaterial3d(space),
        at.with_translation(breach.at - Vec3::Y * 15.8),
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(parent),
    ));
    for (index, (reach, high)) in [(330.0, 95.0), (240.0, 150.0)].into_iter().enumerate() {
        let dust = scenery.gales.add(GaleMaterial {
            dust: Vec4::new(0.72, 0.68, 0.6, index as f32 * 0.37),
            maps: scenery.workshop.models.textures.steam.clone(),
        });
        let funnel = scenery.workshop.meshes.add(funnel(breach.radius * 0.85, reach, high));
        commands.spawn((
            Gale,
            Mesh3d(funnel),
            MeshMaterial3d(dust),
            MeshTag::new(0),
            at,
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    }
}

/// A funnel that stands in the hole and opens out over the city.
fn funnel(foot: f32, reach: f32, high: f32) -> Mesh {
    const ROUND: u32 = 48;
    const UP: u32 = 8;
    let (mut at, mut uv, mut normal, mut index) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for row in 0..=UP {
        let v = row as f32 / UP as f32;
        let (r, y) = (foot + (reach - foot) * v.powf(1.4), -6.0 + (high + 6.0) * v.powf(0.7));
        for k in 0..=ROUND {
            let (sin, cos) = (k as f32 / ROUND as f32 * 2.0 * PI).sin_cos();
            at.push([r * cos, y, r * sin]);
            uv.push([k as f32 / ROUND as f32, v]);
            normal.push([0.0, 1.0, 0.0]);
        }
    }
    for row in 0..UP {
        for k in 0..ROUND {
            let a = row * (ROUND + 1) + k;
            let b = a + ROUND + 1;
            index.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(index))
}

/// Slides the shutters, flashes the lamps and lets the dust fly, as the hole says.
pub fn pull(
    time: Res<Time>,
    hole: Option<Single<&mut Hole>>,
    mut shutters: Query<(&Shutter, &mut Transform)>,
    mut gales: Query<(&mut MeshTag, &mut Visibility), With<Gale>>,
    mut paints: ResMut<Assets<ColonyMaterial>>,
) {
    let Some(mut hole) = hole else { return };
    for (Shutter(side), mut at) in &mut shutters {
        // Set only when it moves, or everything that watches for changes would wake every frame.
        let x = side * SLIDE * hole.open;
        if at.translation.x != x {
            at.translation.x = x;
        }
    }
    for (mut tag, mut visibility) in &mut gales {
        visibility.set_if_neq(if hole.force > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
        if hole.force > 0.0 {
            tag.value = (hole.force.min(1.0) * 1023.0) as u32;
        }
    }
    let lit = hole.warns && time.elapsed_secs() % 0.5 < 0.28;
    if hole.lit != Some(lit)
        && let Some(mut paint) = paints.get_mut(&hole.lamps)
    {
        paint.base.emissive = if lit { LinearRgba::rgb(9.0, 2.6, 0.25) } else { LinearRgba::rgb(0.5, 0.14, 0.02) };
        hole.lit = Some(lit);
    }
}
