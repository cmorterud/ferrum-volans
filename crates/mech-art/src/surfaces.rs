//! What every surface is made of. The models only name their materials, so all the colors are here.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

use crate::coats::{Finish, Pattern, Weather};
use crate::joined;
use crate::scars::Scars;

pub type BattleMaterial = ExtendedMaterial<StandardMaterial, Battle>;
pub type ColonyMaterial = ExtendedMaterial<StandardMaterial, Scarred>;

// The kinds below are "bindless": all materials of a kind sit in one table, so that the graphics card
// draws everything made of them in one go. That works on a Mac only with textures, not with buffers,
// which is why the scars come as a picture. scars.wesl has the other end of it. It reads one kind of
// row, so all of them have places 50 to 54, though only ice uses the last three.

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[data(50, BattleSettings, binding_array(101))]
#[bind_group_data(Coated)]
#[bindless(index_table(range(50..55), binding(100)))]
pub struct Battle {
    pub settings: BattleSettings,
    #[texture(51, visibility(fragment))]
    wounds: Handle<Image>,
}

impl From<&Battle> for BattleSettings {
    fn from(battle: &Battle) -> Self {
        battle.settings.clone()
    }
}

/// Whether there is more to its paint than colors, which has a shader of its own, so that a mech without it costs
/// nothing more.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coated(bool);

impl From<&Battle> for Coated {
    fn from(battle: &Battle) -> Self {
        let BattleSettings { pattern, second, more, .. } = &battle.settings;
        Self(*pattern != 0 || second.w != 0.0 || more.x != 0.0)
    }
}

/// Matches `Battle` in battle.wesl.
#[derive(ShaderType, Reflect, Debug, Clone, Default)]
pub struct BattleSettings {
    pub kind: u32,
    pub wear: f32,
    pub glow: f32,
    /// The pattern on armor and trim, by its place in [`Pattern::ALL`].
    pub pattern: u32,
    /// Its second color, and what the weather left, by its place in [`Weather::ALL`].
    pub second: Vec4,
    /// How pearly the paint is.
    pub more: Vec4,
    /// For joined pieces, two for each name in [`MECH_PAINTS`]: its color and how rough it is, and
    /// then its metal, kind and glow.
    pub paints: [Vec4; MECH_PAINTS.len() * 2],
}

/// The materials of a mech that differ only in paint. Pieces made of them are joined.
pub(crate) const MECH_PAINTS: [&str; 9] = ["armor", "accent", "bone", "dark", "hazard", "frame", "steel", "chrome", "burnt"];
/// The name of the material that joined pieces of a mech are made of.
pub(crate) const MECH_PAINTED: &str = "painted";

impl MaterialExtension for Battle {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/battle.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/battle.wesl".into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/battle.wesl".into()
    }
    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.0
            && let Some(fragment) = &mut descriptor.fragment
        {
            fragment.shader_defs.push("COATED".into());
        }
        Ok(())
    }
}

/// Ice, and metal with ice on it.
pub type FrostMaterial = ExtendedMaterial<StandardMaterial, Frost>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[data(50, FrostSettings, binding_array(101))]
#[bindless(index_table(range(50..55), binding(100)))]
pub struct Frost {
    pub settings: FrostSettings,
    #[texture(51, visibility(fragment))]
    scars: Handle<Image>,
    #[texture(52)]
    #[sampler(53)]
    maps: Handle<Image>,
    #[texture(54)]
    bumps: Handle<Image>,
}

impl Frost {
    fn new(settings: FrostSettings, t: &Textures, scars: &Scars) -> Self {
        Self { settings, scars: scars.colony.clone(), maps: t.ice[0].clone(), bumps: t.ice[1].clone() }
    }
}

impl From<&Frost> for FrostSettings {
    fn from(frost: &Frost) -> Self {
        frost.settings.clone()
    }
}

/// Matches `Frost` in frost.wesl.
#[derive(ShaderType, Reflect, Debug, Clone, Default)]
pub struct FrostSettings {
    /// Clear ice where it is deep. w is 1 for ice and 0 for metal.
    pub deep: Vec4,
    /// And where it is shallow. w is how much frost lies on what faces up. On rock, the color of what lies there if
    /// that isn't frost.
    pub shallow: Vec4,
    /// For a glacier: how plain its layers are, how much light comes through the walls of its crevasses, whether this
    /// is thin ice, and how worn that is.
    pub glacier: Vec4,
}

impl MaterialExtension for Frost {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/frost.wesl".into()
    }
}

/// Shows the scars of the fight on the colony.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[data(50, Surface, binding_array(101))]
#[bindless(index_table(range(50..55), binding(100)))]
pub struct Scarred {
    kind: u32,
    #[texture(51, visibility(fragment))]
    scars: Handle<Image>,
}

/// Matches `Surface` in colony.wesl.
#[derive(ShaderType)]
pub struct Surface {
    kind: UVec4,
}

impl From<&Scarred> for Surface {
    fn from(scarred: &Scarred) -> Self {
        Self { kind: UVec4::new(scarred.kind, 0, 0, 0) }
    }
}

impl MaterialExtension for Scarred {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/colony.wesl".into()
    }
}

/// The three paints a mech is recognized by, and how they are put on. Change these to recolor it, or a part of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Livery {
    pub armor: Vec3,
    pub accent: Vec3,
    pub bone: Vec3,
    pub sensor: Vec3,
    pub wear: f32,
    pub pattern: Pattern,
    /// The second color of the pattern.
    pub second: Vec3,
    pub finish: Finish,
    pub weather: Weather,
}

impl Livery {
    const PLAIN: Self = Self {
        armor: Vec3::ONE,
        accent: Vec3::ONE,
        bone: Vec3::ONE,
        sensor: Vec3::ONE,
        wear: 0.0,
        pattern: Pattern::Plain,
        second: Vec3::ZERO,
        finish: Finish::Satin,
        weather: Weather::Dry,
    };
}

pub const LIONFISH: Livery = Livery {
    armor: Vec3::new(0.19, 0.205, 0.225),
    accent: Vec3::new(0.36, 0.035, 0.016),
    bone: Vec3::new(0.62, 0.56, 0.45),
    sensor: Vec3::new(0.5, 4.5, 6.5),
    wear: 0.45,
    ..Livery::PLAIN
};

pub const RIVAL: Livery = Livery {
    armor: Vec3::new(0.05, 0.075, 0.07),
    accent: Vec3::new(0.55, 0.27, 0.02),
    bone: Vec3::new(0.2, 0.24, 0.22),
    sensor: Vec3::new(8.0, 1.1, 0.25),
    wear: 0.7,
    ..Livery::PLAIN
};

/// What the enemies that nobody pilots wear: dull ochre and charcoal.
pub const RABBLE: Livery = Livery {
    armor: Vec3::new(0.155, 0.087, 0.0155),
    accent: Vec3::new(0.044, 0.041, 0.037),
    bone: Vec3::new(0.39, 0.35, 0.26),
    sensor: Vec3::new(8.0, 1.1, 0.25),
    wear: 0.5,
    ..Livery::PLAIN
};

/// The brightness the exporter gives a clean plate; paint is divided by it to come out right.
const PLATE: f32 = 0.62;

pub struct Textures {
    armor: [Handle<Image>; 3],
    pub(crate) hull: [Handle<Image>; 3],
    inner: [Handle<Image>; 3],
    pub(crate) windows: Handle<Image>,
    pub(crate) decals: Handle<Image>,
    /// What a mech's own markings are put together from. Never drawn itself.
    pub(crate) marks: Handle<Image>,
    pub ice: [Handle<Image>; 2],
    pub giant: Handle<Image>,
    pub steam: Handle<Image>,
    /// The mouth of a vent, and what glows in it.
    pub vent: [Handle<Image>; 2],
    pub rings: Handle<Image>,
    /// What only the place being fought in needs, by the names of the files.
    pub(crate) owned: HashMap<&'static str, Handle<Image>>,
}

/// What is in a picture that a place brings along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Colors that repeat.
    Color,
    /// Colors that end at the edge.
    Sheet,
    /// Numbers that repeat: bumps, roughness, masks.
    Numbers,
}

impl Kind {
    pub(crate) fn load(self, assets: &AssetServer, name: &str) -> Handle<Image> {
        load(assets, name, self != Self::Numbers, self != Self::Sheet)
    }
}

fn load(assets: &AssetServer, name: &str, srgb: bool, repeat: bool) -> Handle<Image> {
    assets
        .load_builder()
        .with_settings(move |s: &mut ImageLoaderSettings| {
            s.is_srgb = srgb;
            let mode = if repeat { ImageAddressMode::Repeat } else { ImageAddressMode::ClampToEdge };
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: mode,
                address_mode_v: mode,
                anisotropy_clamp: 16,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(format!("{}/textures/{name}", crate::ROOT))
}

impl Textures {
    pub fn new(assets: &AssetServer, own: Vec<(&'static str, Handle<Image>)>) -> Self {
        let set = |n: &str| {
            [
                load(assets, &format!("{n}_color.png"), true, true),
                load(assets, &format!("{n}_orm.png"), false, true),
                load(assets, &format!("{n}_normal.png"), false, true),
            ]
        };
        Self {
            armor: set("armor"),
            hull: set("hull"),
            inner: set("inner"),
            windows: load(assets, "windows.png", true, true),
            decals: load(assets, "decals.png", true, false),
            marks: {
                let kept = |s: &mut ImageLoaderSettings| s.asset_usage = RenderAssetUsages::MAIN_WORLD;
                assets.load_builder().with_settings(kept).load(format!("{}/textures/marks.png", crate::ROOT))
            },
            ice: [load(assets, "ice_maps.png", false, true), load(assets, "ice_normal.png", false, true)],
            giant: load(assets, "giant.jpg", true, true),
            rings: load(assets, "rings.png", true, false),
            steam: load(assets, "steam.png", false, true),
            owned: own.into_iter().collect(),
            vent: [load(assets, "vent.png", true, false), load(assets, "vent_glow.png", true, false)],
        }
    }

    pub fn all(&self) -> Vec<Handle<Image>> {
        let mut v: Vec<_> = self.armor.iter().chain(&self.hull).chain(&self.inner).cloned().collect();
        v.extend([self.windows.clone(), self.decals.clone(), self.giant.clone()]);
        v.extend(self.ice.iter().cloned());
        v.extend([self.rings.clone(), self.steam.clone()]);
        v.extend(self.vent.iter().cloned());
        v.extend(self.owned.values().cloned());
        v
    }

    /// Whether these pictures came along, which says that the place they are for is being fought in.
    pub(crate) fn has(&self, pictures: &[crate::places::Picture]) -> bool {
        pictures.iter().all(|(name, _)| self.owned.contains_key(name))
    }

    /// One of the pictures that the place being fought in brought along.
    pub fn own(&self, name: &str) -> Handle<Image> {
        self.owned.get(name).unwrap_or_else(|| panic!("{name} is not in the place's list of pictures")).clone()
    }

    /// Its color, roughness and bumps, for [`surface`]: `NAME_color.png`, `NAME_orm.png` and `NAME_normal.png`.
    pub fn own_set(&self, name: &str) -> [Handle<Image>; 3] {
        ["color", "orm", "normal"].map(|part| self.own(&format!("{name}_{part}.png")))
    }
}

pub(crate) fn paint(c: Vec3) -> Color {
    let c = c / PLATE;
    Color::linear_rgb(c.x, c.y, c.z)
}

/// A surface with a picture of its color, its roughness and its bumps.
pub(crate) fn surface(maps: &[Handle<Image>; 3], color: Vec3, rough: f32, metal: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: paint(color),
        base_color_texture: Some(maps[0].clone()),
        perceptual_roughness: rough,
        metallic: metal,
        metallic_roughness_texture: Some(maps[1].clone()),
        normal_map_texture: Some(maps[2].clone()),
        ..default()
    }
}

/// Plates like the colony's in another color, for the works of a place.
pub(crate) fn works(t: &Textures, color: Vec3, rough: f32, metal: f32) -> StandardMaterial {
    surface(&t.hull, color, rough, metal)
}

/// Something with a picture on it and no bumps.
pub(crate) fn flat(map: &Handle<Image>, color: Vec3, rough: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: paint(color),
        base_color_texture: Some(map.clone()),
        perceptual_roughness: rough,
        reflectance: 0.3,
        ..default()
    }
}

/// Light that a surface gives off, set directly in screen brightness.
pub(crate) fn lit(color: Vec3) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(color.x, color.y, color.z),
        emissive_exposure_weight: 0.0,
        perceptual_roughness: 0.4,
        ..default()
    }
}

fn marking(t: &Textures) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(t.decals.clone()),
        alpha_mode: AlphaMode::Mask(0.5),
        depth_bias: 40.0,
        perceptual_roughness: 0.6,
        ..default()
    }
}

/// A mech's material for one of the names in the model.
pub fn mech(name: &str, l: &Livery, t: &Textures, scars: &Scars) -> BattleMaterial {
    let mut settings = BattleSettings { wear: l.wear, ..default() };
    let mut base = if name == MECH_PAINTED {
        settings.pattern = l.pattern as u32;
        settings.second = (l.second / PLATE).extend(l.weather as u32 as f32);
        settings.more.x = if l.finish == Finish::Pearl { 1.0 } else { 0.0 };
        for (name, two) in MECH_PAINTS.iter().zip(settings.paints.as_chunks_mut::<2>().0) {
            let (paint, kind, glow) = mech_paint(name, l, t);
            let color = paint.base_color.to_linear().to_vec3();
            *two = [color.extend(paint.perceptual_roughness), Vec4::new(paint.metallic, kind as f32, glow, 0.0)];
        }
        joined::unpainted(mech_paint(MECH_PAINTS[0], l, t).0)
    } else {
        let (base, kind, glow) = mech_paint(name, l, t);
        (settings.kind, settings.glow) = (kind, glow);
        base
    };
    base.emissive_exposure_weight = 0.0;
    ExtendedMaterial { base, extension: Battle { settings, wounds: scars.wounds.clone() } }
}

/// What a material is made of, its kind as battle.wesl has it, and how much it glows with heat.
fn mech_paint(name: &str, l: &Livery, t: &Textures) -> (StandardMaterial, u32, f32) {
    let grey = |g: f32| Vec3::splat(g);
    let finished = |color: Vec3, rough: f32, metal: f32| {
        let (color, rough, metal) = l.finish.over(color, rough, metal);
        surface(&t.armor, color, rough, metal)
    };
    match name {
        "armor" => (finished(l.armor, 0.6, 0.35), 0, 0.0),
        "accent" => (finished(l.accent, 0.58, 0.2), 0, 0.0),
        "bone" => (finished(l.bone, 0.6, 0.1), 0, 0.0),
        "dark" => (surface(&t.armor, Vec3::new(0.04, 0.045, 0.052), 0.62, 0.4), 0, 0.0),
        "recess" => (surface(&t.inner, grey(0.35), 0.8, 1.0), 1, 0.0),
        "frame" => (surface(&t.armor, Vec3::new(0.1, 0.105, 0.11), 0.62, 1.1), 3, 0.0),
        "steel" => (surface(&t.armor, grey(0.36), 0.46, 1.8), 3, 0.35),
        "chrome" => (surface(&t.armor, grey(0.6), 0.16, 1.8), 3, 0.0),
        "burnt" => (surface(&t.armor, Vec3::new(0.21, 0.14, 0.11), 0.5, 1.8), 3, 1.0),
        "hazard" => (surface(&t.armor, Vec3::new(0.7, 0.4, 0.03), 0.6, 0.1), 0, 0.0),
        "heat" => (lit(Vec3::ZERO), 2, 1.0),
        "decal" => (marking(t), 4, 0.0),
        "sensor" => (lit(l.sensor), 5, 0.0),
        // The same light, but only as bright as the part it is on is hot: what charges.
        "glow" => (lit(l.sensor), 6, 0.0),
        _ => (surface(&t.armor, grey(0.3), 0.6, 0.5), 0, 0.0),
    }
}

/// Bare ice, for the ground and for blocks of it.
pub fn ice(t: &Textures, scars: &Scars) -> FrostMaterial {
    let base = StandardMaterial { emissive_exposure_weight: 0.0, reflectance: 0.42, ..default() };
    let settings =
        FrostSettings { deep: Vec4::new(0.03, 0.105, 0.15, 1.0), shallow: Vec4::new(0.17, 0.36, 0.44, 0.34), ..default() };
    ExtendedMaterial { base, extension: Frost::new(settings, t, scars) }
}

/// The ice of a glacier: whiter on top, in layers at its sides, and blue down in its crevasses.
pub fn glacier(t: &Textures, scars: &Scars) -> FrostMaterial {
    let settings = FrostSettings {
        deep: Vec4::new(0.022, 0.1, 0.19, 1.0),
        shallow: Vec4::new(0.15, 0.36, 0.52, 0.66),
        glacier: Vec4::new(1.0, 1.0, 0.0, 0.0),
    };
    ExtendedMaterial { extension: Frost::new(settings, t, scars), ..ice(t, scars) }
}

/// Thin ice: dark and clear, so that it never looks like firm ground. `worn` is from 0 to 1.
pub fn thin_ice(t: &Textures, scars: &Scars, worn: f32) -> FrostMaterial {
    let settings = FrostSettings {
        deep: Vec4::new(0.008, 0.045, 0.075, 1.0),
        shallow: Vec4::new(0.045, 0.17, 0.23, 0.0),
        glacier: Vec4::new(0.0, 0.0, 1.0, worn),
    };
    ExtendedMaterial { extension: Frost::new(settings, t, scars), ..ice(t, scars) }
}

/// Bare rock with snow on whatever is not too steep.
pub fn rock(t: &Textures, scars: &Scars) -> FrostMaterial {
    let settings = FrostSettings { deep: Vec4::ZERO, shallow: Vec4::new(0.0, 0.0, 0.0, 1.1), ..default() };
    let base = StandardMaterial { base_color: Color::linear_rgb(0.05, 0.048, 0.055), perceptual_roughness: 0.95, ..default() };
    ExtendedMaterial { base, extension: Frost::new(settings, t, scars) }
}

/// Wet, dark rock by the sea, with old snow on what is level.
pub(crate) fn sea_rock(t: &Textures, scars: &Scars) -> FrostMaterial {
    let settings = FrostSettings { deep: Vec4::ZERO, shallow: Vec4::new(0.0, 0.0, 0.0, 0.72), ..default() };
    let base = StandardMaterial { base_color: Color::linear_rgb(0.062, 0.074, 0.086), perceptual_roughness: 0.85, ..default() };
    ExtendedMaterial { base, extension: Frost::new(settings, t, scars) }
}

/// The red rock of a desert, with sand on whatever is not too steep.
pub(crate) fn desert(t: &Textures, scars: &Scars) -> FrostMaterial {
    let settings = FrostSettings { deep: Vec4::ZERO, shallow: Vec4::new(0.25, 0.128, 0.062, 0.86), ..default() };
    let base = StandardMaterial { base_color: Color::linear_rgb(0.15, 0.062, 0.032), perceptual_roughness: 0.95, ..default() };
    ExtendedMaterial { base, extension: Frost::new(settings, t, scars) }
}

/// A material of the wreck for one of the names in its model, with frost settled on it.
pub fn frosted(name: &str, t: &Textures, scars: &Scars) -> FrostMaterial {
    let settings = FrostSettings { deep: Vec4::ZERO, shallow: Vec4::new(0.0, 0.0, 0.0, 0.62), ..default() };
    ExtendedMaterial { base: plain_colony(name, t), extension: Frost::new(settings, t, scars) }
}

/// What a mech of long ago is made of now, for one of the names in its model, deep in frost. Seen from far away.
pub fn long_dead(name: &str, t: &Textures, scars: &Scars) -> FrostMaterial {
    let color = match name {
        "armor" | "bone" => Vec3::new(0.3, 0.36, 0.43),
        "accent" | "hazard" => Vec3::new(0.2, 0.1, 0.095),
        _ => Vec3::new(0.08, 0.095, 0.12),
    };
    let settings = FrostSettings { deep: Vec4::ZERO, shallow: Vec4::new(0.0, 0.0, 0.0, 1.0), ..default() };
    let base = StandardMaterial { reflectance: 0.35, ..surface(&t.armor, color, 0.8, 0.3) };
    ExtendedMaterial { base, extension: Frost::new(settings, t, scars) }
}

/// A colony material for one of the names in the model.
pub fn colony(name: &str, t: &Textures, scars: &Scars) -> ColonyMaterial {
    // As colony.wesl has it.
    let kind = match name {
        "lit" | "lamp" | "sensor" | "glass" | "warning" => 1,
        "decal" => 2,
        _ => 0,
    };
    let extension = Scarred { kind, scars: scars.colony.clone() };
    ExtendedMaterial { base: plain_colony(name, t), extension }
}

/// The start of the names of materials that take their paint from the corners of a joined mesh. After it
/// comes the name of one of those that were joined.
pub(crate) const PAINTED: &str = "painted ";

pub(crate) fn plain_colony(name: &str, t: &Textures) -> StandardMaterial {
    if let Some(name) = name.strip_prefix(PAINTED) {
        return joined::unpainted(plain_colony(name, t));
    }
    if let Some(own) = crate::places::paint(name, t) {
        return own;
    }
    let grey = |g: f32| Vec3::splat(g);
    match name {
        "hull" => surface(&t.hull, Vec3::new(0.46, 0.465, 0.47), 0.8, 0.25),
        "hull_dark" => surface(&t.hull, Vec3::new(0.2, 0.21, 0.225), 0.75, 0.5),
        "trim" => surface(&t.hull, Vec3::new(0.62, 0.22, 0.05), 0.8, 0.15),
        "accent" => surface(&t.hull, Vec3::new(0.5, 0.06, 0.03), 0.8, 0.15),
        "bone" => surface(&t.hull, Vec3::new(0.7, 0.66, 0.56), 0.8, 0.1),
        "lit" => StandardMaterial {
            emissive: LinearRgba::rgb(3.2, 3.2, 3.2),
            emissive_texture: Some(t.windows.clone()),
            emissive_exposure_weight: 0.0,
            ..surface(&t.hull, Vec3::new(0.26, 0.275, 0.29), 0.7, 0.5)
        },
        "lamp" => lit(Vec3::new(4.5, 3.4, 2.1)),
        "heat" => lit(Vec3::new(6.0, 0.5, 0.12)),
        "sensor" => lit(Vec3::new(0.5, 3.0, 4.0)),
        "glass_day" => lit(Vec3::new(0.62, 0.8, 0.9)),
        "decal" => StandardMaterial { base_color: Color::linear_rgb(0.8, 0.8, 0.8), ..marking(t) },
        "ship" => surface(&t.hull, Vec3::new(0.2, 0.225, 0.26), 0.7, 0.5),
        "ship_dark" => surface(&t.hull, Vec3::new(0.075, 0.08, 0.09), 0.75, 0.6),
        "ship_trim" => surface(&t.hull, Vec3::new(0.42, 0.045, 0.03), 0.75, 0.2),
        "ship_lit" => StandardMaterial {
            emissive: LinearRgba::rgb(2.6, 2.6, 2.6),
            emissive_texture: Some(t.windows.clone()),
            emissive_exposure_weight: 0.0,
            ..surface(&t.hull, Vec3::new(0.12, 0.13, 0.145), 0.7, 0.5)
        },
        "ice" => StandardMaterial { reflectance: 0.42, ..surface(&t.inner, Vec3::new(0.34, 0.56, 0.66), 0.35, 0.4) },
        "vent" => StandardMaterial {
            base_color_texture: Some(t.vent[0].clone()),
            emissive: LinearRgba::rgb(2.4, 2.4, 2.4),
            emissive_texture: Some(t.vent[1].clone()),
            emissive_exposure_weight: 0.0,
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.35,
            depth_bias: 40.0,
            ..default()
        },
        "recess" => surface(&t.inner, grey(0.3), 0.8, 1.0),
        "steel" => surface(&t.hull, grey(0.5), 0.55, 1.5),
        _ => StandardMaterial { uv_transform: Affine2::IDENTITY, ..surface(&t.hull, grey(0.25), 0.7, 0.6) },
    }
}
