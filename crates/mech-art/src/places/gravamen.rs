//! A fortress ship on its way down to Earth. The simulation says which of its sections still hold and how
//! high it is, and everything here follows from that: how large Earth is, how much the air burns, what
//! drifts away astern.
//!
//! The ship stands still, and Earth comes nearer. It flies toward -z.

use super::{
    Backdrop, Picture, Scenery,
    headlong::{Ribbons, StreakMaterial},
};
use crate::{
    fx::Dice,
    heavens, shadows,
    surfaces::{Kind, Textures, lit, works},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};
use std::f32::consts::{PI, TAU};

/// Clouds, and what fire is made of.
pub(super) const PICTURES: [Picture; 1] = [("descent.jpg", Kind::Numbers)];

/// To the left of whoever flies in, a little behind and above them.
pub fn sun() -> Vec3 {
    Vec3::new(-0.8, 0.46, 0.38).normalize()
}

/// Toward the middle of Earth: ahead of the ship, and below.
fn earth() -> Vec3 {
    Vec3::new(0.05, -0.46, -0.89).normalize()
}

/// A piece of the ship that breaks away as one.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// Its model.
    pub name: &'static str,
    pub at: Transform,
    /// Its blocks, two corners each, as seen from its own middle.
    pub blocks: Vec<(Vec3, Vec3)>,
}

/// The fire of a drive, from the mouth of its nozzle toward +z.
#[derive(Clone, Copy, Debug)]
pub struct Plume {
    pub from: Vec3,
    pub long: f32,
    pub radius: f32,
}

/// How the fall is going. The game says so in every frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Descent {
    /// Kilometres over the ground.
    pub height: f32,
    /// Seconds since each of the sections broke away.
    pub gone: Vec<Option<f32>>,
    /// Which of the drives still burn.
    pub burns: Vec<bool>,
    /// The foot of the heart, and how fast it falls by itself, from 0 to 1.
    pub heart: Vec3,
    pub falls: f32,
    pub heart_stands: bool,
    /// How far the fall has been stopped, from 0 to 1.
    pub saved: f32,
    /// Burning pieces: their middles and half their sizes.
    pub chunks: Vec<(Vec3, f32)>,
}

impl Descent {
    /// How much of the air round the ship burns, from 0 to 1.
    pub fn burn(&self) -> f32 {
        smooth((190.0 - self.height) / 150.0) * (1.0 - smooth(self.saved))
    }

    /// How far down it is, from 0 to 1.
    fn low(&self) -> f32 {
        1.0 - (self.height / 420.0).clamp(0.0, 1.0)
    }

    /// The sine of half the width of Earth.
    fn width(&self) -> f32 {
        (34.0 + 46.0 * self.low().powf(1.6)).to_radians().sin()
    }
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    Some(match name {
        "grave" => works(t, Vec3::new(0.175, 0.19, 0.222), 0.62, 0.45),
        "grave_dark" => works(t, Vec3::new(0.07, 0.077, 0.095), 0.64, 0.5),
        "grave_pale" => works(t, Vec3::new(0.33, 0.352, 0.395), 0.62, 0.3),
        "grave_trim" => works(t, Vec3::new(0.56, 0.33, 0.1), 0.6, 0.55),
        "grave_lit" => lit(Vec3::new(2.5, 1.55, 0.68)),
        "grave_hot" => lit(Vec3::new(9.0, 2.5, 0.55)),
        _ => return None,
    })
}

/// Matches `Descent` in descent.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
struct Air {
    sun: Vec4,
    earth: Vec4,
    air: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DescentMaterial {
    #[uniform(0)]
    air: Air,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    land: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    clouds: Handle<Image>,
}

impl Material for DescentMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/descent.wesl".into()
    }
    /// As for [`heavens::HeavensMaterial`]: after everything solid, and behind it.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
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

/// Fire that streams along something. How strong it is comes from the [`MeshTag`], from 0 to 1023.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct PlasmaMaterial {
    #[uniform(0)]
    plasma: [Vec4; 3],
    #[texture(1)]
    #[sampler(2)]
    threads: Handle<Image>,
}

impl Material for PlasmaMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/plasma.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// Everything of one section, which moves when that breaks away.
#[derive(Component)]
pub(crate) struct Piece {
    section: usize,
    home: Transform,
}

/// What a fire goes by.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum Fire {
    /// The air round a section, and how much of it burns before that has broken away.
    Air {
        section: usize,
        share: f32,
    },
    /// A drive's plume.
    Drive {
        drive: usize,
    },
    Heart,
    Chunk(usize),
}

/// A burning piece of the ship, by its place in the list.
#[derive(Component)]
pub(crate) struct Chunk(usize);

/// The light that comes from ahead: blue from Earth at first, and at the end from the fire at the bow.
#[derive(Component)]
pub(crate) struct Ahead;

/// The sky and the sparks, whose materials change as it falls.
#[derive(Resource)]
struct Falling {
    sky: Handle<DescentMaterial>,
    sparks: Handle<StreakMaterial>,
}

/// How fast sparks go by, in metres a second.
const SPEED: f32 = 1_900.0;

pub(crate) fn materials(app: &mut App) {
    app.add_plugins((MaterialPlugin::<DescentMaterial>::default(), MaterialPlugin::<PlasmaMaterial>::default()))
        .init_resource::<Descent>()
        .add_systems(Update, (fall, drift, burn, tumble).run_if(resource_exists::<Falling>));
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &super::Arena) -> Backdrop {
    let clouds = scenery.workshop.models.textures.own("descent.jpg");
    let sky = scenery.descent.add(DescentMaterial {
        air: Air { sun: sun().extend(0.0), earth: earth().extend(0.5), air: Vec4::ZERO },
        stars: scenery.sky.stars(),
        land: scenery.sky.globe(),
        clouds: clouds.clone(),
    });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky.clone());
    lights(commands, parent);
    let sparks = scenery.streaks.add(StreakMaterial { rush: Vec4::new(SPEED, 1.0, 0.0, 0.0) });
    commands.spawn((
        Mesh3d(scenery.workshop.meshes.add(embers())),
        MeshMaterial3d(sparks.clone()),
        // Where they are is up to the shader.
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        Transform::default(),
        ChildOf(parent),
    ));
    commands.insert_resource(Falling { sky, sparks });

    let mut plasma = |hot: Vec3, thin: Vec3, near: f32, grain: [f32; 4]| {
        let plasma = [hot.extend(0.0), thin.extend(near), Vec4::from(grain)];
        scenery.plasma.add(PlasmaMaterial { plasma, threads: clouds.clone() })
    };
    let air = plasma(Vec3::new(3.6, 1.7, 0.75), Vec3::new(1.5, 0.3, 0.05), 420.0, [3.0, 0.5, 1.5, 1.4]);
    let wide = plasma(Vec3::new(1.7, 1.25, 1.7), Vec3::new(0.35, 0.3, 1.1), 90.0, [2.0, 0.6, 2.2, 1.5]);
    let core = plasma(Vec3::new(7.0, 6.2, 6.0), Vec3::new(1.6, 1.3, 2.6), 90.0, [1.0, 0.4, 3.1, 1.2]);
    let trail = plasma(Vec3::new(6.0, 3.0, 1.2), Vec3::new(2.0, 0.42, 0.07), 120.0, [2.0, 0.5, 1.8, 1.3]);

    let mut hoses: HashMap<(&'static str, bool), Vec<Handle<Mesh>>> = HashMap::default();
    for (index, section) in arena.sections.iter().enumerate() {
        put(scenery, commands, parent, section.name, section.at, |piece| {
            piece.insert(Piece { section: index, home: section.at });
        });
        // The air always streams the same way, whichever way round the section stands.
        let turned = section.at.rotation.angle_between(Quat::IDENTITY) > 1.0;
        let made = hoses.entry((section.name, turned)).or_insert_with(|| {
            let burning = section.blocks.iter().filter(|(min, max)| burns_round(section.name) && burns(*max - *min));
            let hoses = burning.map(|&(min, max)| {
                let middle = section.at.rotation * ((min + max) / 2.0);
                scenery.workshop.meshes.add(hose((max - min) / 2.0).translated_by(middle))
            });
            hoses.collect()
        });
        for mesh in made.iter() {
            commands.spawn((
                Piece { section: index, home: section.at },
                Fire::Air { section: index, share: in_the_wind(section.name) },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(air.clone()),
                MeshTag::new(0),
                section.at.with_rotation(Quat::IDENTITY),
                Visibility::Hidden,
                NotShadowCaster,
                NotShadowReceiver,
                ChildOf(parent),
            ));
        }
    }
    for (drive, plume) in arena.plumes.iter().enumerate() {
        let reach = Vec3::new(plume.radius, plume.radius, plume.long);
        for (paint, size) in [(&core, Vec3::new(0.62, 0.62, 0.72)), (&wide, Vec3::new(1.15, 1.15, 1.25))] {
            let mesh = scenery.workshop.meshes.add(jet());
            commands.spawn((
                Fire::Drive { drive },
                Mesh3d(mesh),
                MeshMaterial3d(paint.clone()),
                MeshTag::new(1023),
                Transform::from_translation(plume.from - Vec3::Z * 26.0).with_scale(reach * size),
                NotShadowCaster,
                NotShadowReceiver,
                ChildOf(parent),
            ));
        }
    }
    let mut flame = |fire: Fire, scale: Vec3| {
        let mesh = scenery.workshop.meshes.add(comet());
        commands.spawn((
            fire,
            Mesh3d(mesh),
            MeshMaterial3d(trail.clone()),
            MeshTag::new(0),
            Transform::from_scale(scale),
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    };
    flame(Fire::Heart, Vec3::new(1.0, 1.0, 1.0));
    for index in 0..CHUNKS {
        flame(Fire::Chunk(index), Vec3::ONE);
    }
    for index in 0..CHUNKS {
        put(scenery, commands, parent, ["chunk_a", "chunk_b"][index % 2], Transform::default(), |piece| {
            piece.insert((Chunk(index), Visibility::Hidden));
        });
    }

    let probe = heavens::probe(|way| {
        let toward = way.dot(earth());
        let ground = Vec3::new(0.2, 0.32, 0.5) * ((toward - 0.1) / 0.7).clamp(0.0, 1.0) * (0.7 + 0.4 * way.dot(sun()));
        let sun = Vec3::new(1.0, 0.95, 0.86) * way.dot(sun()).max(0.0).powi(20);
        // A little of the fire that is still to come, so that steel has something warm in it.
        let fire = Vec3::new(0.3, 0.12, 0.04) * way.dot(Vec3::new(0.0, -0.2, -1.0).normalize()).max(0.0).powi(6);
        Vec3::splat(0.016) + ground + sun + fire
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 4_200.0, ..default() },
        haze: Some(haze(0.0)),
    }
}

/// As many as there are models for.
const CHUNKS: usize = 30;

/// The air, by how much of it burns.
fn haze(burn: f32) -> DistanceFog {
    let color = Vec3::new(0.03, 0.05, 0.09).lerp(Vec3::new(0.42, 0.15, 0.045), burn);
    let ahead = Vec3::new(0.05, 0.045, 0.035);
    DistanceFog {
        color: Color::linear_rgb(color.x, color.y, color.z),
        directional_light_color: Color::linear_rgb(ahead.x, ahead.y, ahead.z),
        directional_light_exponent: 10.0,
        falloff: FogFalloff::Exponential { density: 0.000_03 + 0.000_17 * burn * burn },
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.95, 0.88), illuminance: 19_000.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1_500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    commands.spawn((
        Ahead,
        DirectionalLight { illuminance: 0.0, ..default() },
        Transform::default().looking_to(-Vec3::new(0.3, -0.5, -0.75), Vec3::Y),
        ChildOf(parent),
    ));
}

/// Puts up one of the models. `with` adds to each of its pieces.
fn put(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    name: &str,
    at: Transform,
    with: impl Fn(&mut EntityCommands),
) {
    let Some(pieces) = scenery.workshop.pieces(name) else {
        warn!("there is no model of {name}. art/blender/gravamen.py makes them.");
        return;
    };
    for (mesh, slot) in pieces {
        let paint = scenery.workshop.paint(&slot);
        let mut piece = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), at, ChildOf(parent)));
        if matches!(slot.as_str(), "decal" | "lamp" | "warning" | "grave_lit" | "grave_hot") {
            piece.insert(NotShadowCaster);
        }
        with(&mut piece);
    }
}

// Fire -------------------------------------------------------------------------------------------

fn burns_round(name: &str) -> bool {
    !(name.starts_with("lock") || matches!(name, "picket" | "cradle" | "neck"))
}

/// Whether a block is large enough for a fire of its own.
fn burns(size: Vec3) -> bool {
    size.x * size.y > 14_000.0
}

/// How much of the air burns round a section that is still in its place: only what meets it first.
fn in_the_wind(name: &str) -> f32 {
    match name {
        "wing_in" | "wing_out" | "arch" => 0.85,
        "engine" => 0.6,
        "prow" | "prow_left" => 0.5,
        _ => 0.0,
    }
}

/// A hose of `rings`: how far along each is and how wide, and what it is at each angle round it.
fn tube(rings: &[(f32, f32)], around: usize, at: impl Fn(f32, f32) -> Vec3) -> Mesh {
    let (mut points, mut uvs, mut index) = (Vec::new(), Vec::new(), Vec::new());
    let across = around as u32 + 1;
    for (ring, &(along, wide)) in rings.iter().enumerate() {
        for step in 0..=around {
            let turn = step as f32 / around as f32;
            let point = at(turn * TAU, along) * Vec3::new(wide, wide, 1.0);
            points.push(point);
            uvs.push(Vec2::new(turn, ring as f32 / (rings.len() - 1) as f32));
            if ring > 0 && step > 0 {
                let here = ring as u32 * across + step as u32;
                index.extend([here, here - 1, here - across, here - 1, here - across - 1, here - across]);
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(index))
        .with_computed_smooth_normals()
}

/// The air round a block, which meets its front and streams along it and past its end.
fn hose(half: Vec3) -> Mesh {
    let long = half.z * 2.0 + 260.0;
    let rings: Vec<(f32, f32)> = (0..=9)
        .map(|ring| {
            let share = ring as f32 / 9.0;
            // Round at its front, and a little wider all the way to its end.
            let wide = if ring == 0 { 0.35 } else { 1.0 + 0.22 * share };
            (share * share * long - half.z - if ring == 0 { 26.0 } else { 14.0 }, wide)
        })
        .collect();
    tube(&rings, 28, |turn, along| {
        let (sin, cos) = turn.sin_cos();
        // Between an oval and the block's own corners.
        let corner = (cos.abs().powi(6) + sin.abs().powi(6)).powf(-1.0 / 6.0);
        Vec3::new(cos * corner * (half.x + 9.0), sin * corner * (half.y + 9.0), along)
    })
}

/// A jet one metre long and one to each side, from the origin toward +z.
fn jet() -> Mesh {
    let rings: Vec<(f32, f32)> = (0..=14)
        .map(|ring| {
            let share = ring as f32 / 14.0;
            // It swells once it is out of the nozzle, and then draws in to a point.
            (share, (0.72 + 1.5 * share).min(1.0) * (1.0 - share.powi(3) * 0.8))
        })
        .collect();
    tube(&rings, 24, |turn, along| Vec3::new(turn.cos(), turn.sin(), along))
}

/// What something round trails as it falls: a cap in front of it and a long tail. It is one metre to each side.
fn comet() -> Mesh {
    let rings: Vec<(f32, f32)> = (0..=16)
        .map(|ring| {
            let share = ring as f32 / 16.0;
            let along = share * share * 11.0 - 1.2;
            let wide = if along < 0.0 { (1.44 - along * along).max(0.02).sqrt() } else { 1.2 * (1.0 - share.powi(3) * 0.72) };
            (along, wide)
        })
        .collect();
    tube(&rings, 24, |turn, along| Vec3::new(turn.cos(), turn.sin(), along))
}

/// Sparks that go by, once the air burns. They keep clear of where the ship is.
fn embers() -> Mesh {
    const COUNT: usize = 5_000;
    let mut dice = Dice(83);
    let mut ribbons = Ribbons::default();
    let mut made = 0;
    while made < COUNT {
        let off = 330.0 * (dice.unit() * 14.0_f32.ln()).exp();
        let (sin, cos) = (dice.unit() * TAU).sin_cos();
        let at = Vec3::new(cos * off, 330.0 + sin * off, dice.spread(12.0 * off));
        if at.x.abs() < 400.0 && (160.0..720.0).contains(&at.y) {
            continue;
        }
        let bright = 0.12 + 0.75 * dice.unit().powi(4);
        let tint = Vec3::new(1.0, 0.34, 0.08).lerp(Vec3::new(1.0, 0.72, 0.4), dice.unit().powi(2));
        let size = Vec2::new(dice.range(50.0, 190.0), dice.range(0.35, 0.9));
        ribbons.add(at, size, (tint * bright).extend(1.0));
        made += 1;
    }
    ribbons.mesh()
}

// As it falls ------------------------------------------------------------------------------------

/// The sky, the light and the air.
fn fall(
    descent: Res<Descent>,
    falling: Res<Falling>,
    mut skies: ResMut<Assets<DescentMaterial>>,
    mut streaks: ResMut<Assets<StreakMaterial>>,
    mut ahead: Query<&mut DirectionalLight, With<Ahead>>,
    mut views: Query<(&Transform, &mut DistanceFog), With<Camera3d>>,
) {
    if ahead.is_empty() {
        return;
    }
    let burn = descent.burn();
    if let Some(mut sky) = skies.get_mut(&falling.sky) {
        sky.air.earth.w = descent.width();
        sky.air.air = Vec4::new(burn, descent.low(), 0.0, 0.0);
    }
    for mut light in &mut ahead {
        let color = Vec3::new(0.5, 0.74, 1.0).lerp(Vec3::new(1.0, 0.42, 0.14), burn);
        light.color = Color::linear_rgb(color.x, color.y, color.z);
        light.illuminance = 4_800.0 + 9_500.0 * burn * burn;
    }
    for (view, mut fog) in &mut views {
        *fog = haze(burn);
        if let Some(mut sparks) = streaks.get_mut(&falling.sparks) {
            sparks.rush.y = 1.0 - burn;
            sparks.rush.z = view.translation.z;
        }
    }
}

/// Where a section has got to, so many seconds after it broke away.
fn adrift(section: usize, home: &Transform, seconds: f32) -> Transform {
    let mut dice = Dice(section as u32 * 37 + 5);
    let t = seconds;
    let side = if home.translation.x.abs() < 60.0 { dice.spread(0.5) } else { home.translation.x.signum() };
    // The air takes hold of it, and what falls on leaves it behind.
    let pull = Vec3::new(side * 2.4, dice.range(1.5, 5.5), dice.range(15.0, 23.0));
    let push = Vec3::new(side * dice.range(9.0, 17.0), dice.spread(7.0), dice.range(2.0, 9.0));
    let spin = dice.ball() * 0.055 + Vec3::new(0.03, side * 0.02, side * -0.03);
    let turn = Quat::from_scaled_axis(spin * t * (t / (t + 3.0)));
    Transform { translation: home.translation + push * t + pull * t * t / 2.0, rotation: turn * home.rotation, ..*home }
}

/// Seconds after which a section is too far away to be drawn.
const LOST: f32 = 55.0;

fn drift(descent: Res<Descent>, mut pieces: Query<(&Piece, &mut Transform, &mut Visibility), Without<Fire>>) {
    for (piece, mut place, mut visibility) in &mut pieces {
        match descent.gone.get(piece.section).copied().flatten() {
            None => {
                if place.translation != piece.home.translation {
                    *place = place.with_translation(piece.home.translation).with_rotation(piece.home.rotation);
                }
                visibility.set_if_neq(Visibility::Inherited);
            }
            Some(seconds) => {
                visibility.set_if_neq(if seconds < LOST { Visibility::Inherited } else { Visibility::Hidden });
                *place = adrift(piece.section, &piece.home, seconds);
            }
        }
    }
}

/// Moves every fire to what burns, and says how strongly it does.
fn burn(
    time: Res<Time>,
    descent: Res<Descent>,
    mut fires: Query<(&Fire, Option<&Piece>, &mut Transform, &mut MeshTag, &mut Visibility)>,
) {
    let burn = descent.burn();
    for (fire, piece, mut place, mut tag, mut visibility) in &mut fires {
        let strong = match *fire {
            Fire::Air { section, share } => {
                let gone = descent.gone.get(section).copied().flatten();
                if let Some(piece) = piece {
                    place.translation = adrift(section, &piece.home, gone.unwrap_or_default()).translation;
                }
                match gone {
                    None => share * burn,
                    Some(seconds) if seconds < LOST => (seconds / 2.5).min(1.0) * (0.3 + 0.4 * burn) * (1.0 - seconds / LOST),
                    _ => 0.0,
                }
            }
            Fire::Drive { drive } => {
                let flicker = 0.93 + 0.07 * (time.elapsed_secs() * 23.0 + drive as f32 * 2.0).sin();
                if descent.burns.get(drive).copied().unwrap_or(false) { flicker } else { 0.0 }
            }
            Fire::Heart => {
                // It is 76 m from its foot to its middle.
                place.translation = descent.heart + Vec3::Y * 76.0;
                place.scale = Vec3::new(92.0, 92.0, 60.0 + 60.0 * descent.falls);
                if descent.heart_stands { (descent.falls * 1.5).min(1.0) * burn } else { 0.0 }
            }
            Fire::Chunk(index) => match descent.chunks.get(index) {
                Some(&(at, radius)) => {
                    place.translation = at;
                    place.scale = Vec3::new(radius, radius, radius * 1.3);
                    0.85
                }
                None => 0.0,
            },
        };
        tag.set_if_neq(MeshTag::new((strong.clamp(0.0, 1.0) * 1023.0) as u32));
        visibility.set_if_neq(if strong > 0.01 { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Turns the burning pieces over as they fall.
fn tumble(time: Res<Time>, descent: Res<Descent>, mut chunks: Query<(&Chunk, &mut Transform, &mut Visibility)>) {
    /// Half the size of the model.
    const MODEL: f32 = 17.0;
    for (chunk, mut place, mut visibility) in &mut chunks {
        let Some(&(at, radius)) = descent.chunks.get(chunk.0) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let mut dice = Dice(chunk.0 as u32 * 13 + 3);
        let turn = dice.ball() * (time.elapsed_secs() * 1.6 + chunk.0 as f32 * PI);
        *place = Transform { translation: at, rotation: Quat::from_scaled_axis(turn), scale: Vec3::splat(radius / MODEL) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earth_only_ever_grows() {
        let width = |height| Descent { height, ..default() }.width();
        let widths: Vec<f32> = (0..=42).rev().map(|step| width(step as f32 * 10.0)).collect();
        assert!(widths.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(widths[0] < 0.6 && widths[42] < 1.0);
    }

    #[test]
    fn what_breaks_away_falls_behind() {
        for section in 0..41 {
            let home = Transform::from_xyz(220.0, 400.0, 0.0);
            let late = adrift(section, &home, 10.0);
            assert!(late.translation.z > 700.0 && late.translation.x > home.translation.x);
            assert_eq!(adrift(section, &home, 0.0).translation, home.translation);
        }
    }
}
