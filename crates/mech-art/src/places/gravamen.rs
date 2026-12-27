//! A fortress ship on its way down to Earth. The simulation says which of its sections still hold and how
//! high it is, and everything here follows from that: how large Earth is, how much the air burns, what
//! drifts away astern.
//!
//! The ship stands still, and Earth comes nearer. It flies toward -z.

use super::{
    Backdrop, Picture, Scenery,
    fireball::{self, Blast, Shape, swells},
    firestorm,
    headlong::{Ribbons, StreakMaterial},
    reentry::{self, ScorchMaterial, WakeMaterial},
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
    mesh::{Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues},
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
    /// Its blocks, two corners each, as its model has them.
    pub blocks: Vec<(Vec3, Vec3)>,
}

/// The fire of a drive, from the mouth of its nozzle toward +z.
#[derive(Clone, Copy, Debug)]
pub struct Plume {
    pub from: Vec3,
    pub long: f32,
    pub radius: f32,
}

/// Seconds after which all of the ship's head is inside the fire. From then on it isn't drawn.
pub(super) const SWALLOWED: f32 = 1.75;

/// The end of its head: first out of the shaft in its face, which is toward -z, then out of its sides, and then
/// all of it.
pub(super) const BLAST: Shape = Shape {
    balls: &[
        swells([0.0, 40.0, -667.0], [0.0, 27.0, -147.0], 0.05, 1800.0),
        swells([-933.0, 173.0, 120.0], [-120.0, 40.0, -40.0], 0.3, 1920.0),
        swells([1000.0, -120.0, 280.0], [133.0, -16.0, -53.0], 0.42, 1840.0),
        swells([173.0, 853.0, 360.0], [20.0, 133.0, -20.0], 0.52, 1800.0),
        swells([-240.0, -800.0, 520.0], [-27.0, -100.0, -27.0], 0.6, 1730.0),
        swells([-667.0, -267.0, -1280.0], [-80.0, -40.0, -160.0], 0.7, 1280.0),
        swells([720.0, 347.0, -1320.0], [88.0, 60.0, -152.0], 0.78, 1320.0),
        swells([0.0, 0.0, 2000.0], [0.0, 20.0, 60.0], 0.5, 2500.0),
        swells([0.0, 80.0, 3867.0], [0.0, 40.0, 120.0], 0.6, 2700.0),
        swells([-80.0, 0.0, 5733.0], [0.0, 40.0, 160.0], 0.75, 2500.0),
        swells([-1240.0, 1240.0, 1000.0], [-140.0, 180.0, 0.0], 1.3, 1640.0),
        swells([1360.0, 1040.0, 1400.0], [168.0, 152.0, 20.0], 1.5, 1760.0),
    ],
    cools: 0.1,
    grows: 60.0,
    front_tears: (2.75, 1.5),
    tears: (6.0, 17.0),
};

/// How the fall is going. The game says so in every frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Descent {
    /// Kilometres over the ground.
    pub height: f32,
    /// Seconds since each of the sections broke away.
    pub gone: Vec<Option<f32>>,
    /// How strongly each of the engines burns, from 0 to 1.
    pub burns: Vec<f32>,
    /// How far along the ship the fire is that rolls through it from the stern, and where it began.
    pub front: Option<(f32, f32)>,
    /// How far the fall has been stopped, from 0 to 1.
    pub saved: f32,
    /// Burning pieces: their middles and half their sizes, and which way each is thrown if it is. One without a size
    /// isn't there.
    pub chunks: Vec<(Vec3, f32, Option<Vec3>)>,
    /// The end of the ship's head.
    pub blast: Option<Blast>,
    /// The middle of the player's mech, and which way the air streams past it.
    pub flyer: Option<(Vec3, Vec3)>,
}

impl Descent {
    /// How much of the air round the ship burns, from 0 to 1. None does where no ship falls.
    pub fn burn(&self) -> f32 {
        if self.gone.is_empty() {
            return 0.0;
        }
        smooth((385.0 - self.height) / 255.0) * (1.0 - smooth(self.saved))
    }

    /// Nothing of the ship's head is left to see.
    fn swallowed(&self) -> bool {
        self.blast.is_some_and(|blast| blast.seconds > SWALLOWED)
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
        "grave_pale" => works(t, Vec3::new(0.25, 0.268, 0.305), 0.6, 0.35),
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
    pub(super) plasma: [Vec4; 3],
    #[texture(1)]
    #[sampler(2)]
    pub(super) threads: Handle<Image>,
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
#[derive(Component, Clone, Copy)]
pub(crate) struct Piece {
    section: usize,
    home: Transform,
    /// Which side of the ship it is on, -1 or 1, or 0 for what lies across it.
    side: f32,
    /// How much further than others it is thrown to that side.
    wide: f32,
    /// It is part of what falls on to the end, and goes in the last blast.
    head: bool,
    /// It is a fire round more than this section.
    whole: bool,
}

/// The great cannon that ends the mission, and what brings it. The game says where they are.
#[derive(Component)]
pub struct GreatCannon;
#[derive(Component)]
pub struct Sled;

/// What a fire goes by.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum Fire {
    /// The air round a section, and how much of it burns before that has broken away.
    Air {
        section: usize,
        share: f32,
    },
    /// The hull of a section itself, that glows from the air. `front` is where the wind meets it.
    Hull {
        section: usize,
        share: f32,
        front: f32,
    },
    /// A drive's plume.
    Drive {
        drive: usize,
    },
    Chunk(usize),
}

/// A burning piece of the ship, by its place in the list.
#[derive(Component)]
pub(crate) struct Chunk(usize);

/// The sparks right ahead of the ship. Further back they would be inside it.
#[derive(Component)]
pub(crate) struct Before;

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
/// How high the ship's axis is, and how far ahead its face, as in crates/mech-sim/src/places/gravamen.rs.
pub const LEVEL: f32 = 2_200.0;
const FACE: f32 = -7_800.0;

pub(crate) fn materials(app: &mut App) {
    app.add_plugins((MaterialPlugin::<DescentMaterial>::default(), MaterialPlugin::<PlasmaMaterial>::default()))
        .init_resource::<Descent>()
        .add_plugins((reentry::materials, firestorm::plugin))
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
    let sparks = scenery.streaks.add(StreakMaterial { rush: Vec4::new(SPEED, 1.0, 0.0, LEVEL) });
    for before in [false, true] {
        let mut some = commands.spawn((
            Mesh3d(scenery.workshop.meshes.add(embers(before))),
            MeshMaterial3d(sparks.clone()),
            // Where they are is up to the shader.
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            Transform::default(),
            ChildOf(parent),
        ));
        if before {
            some.insert((Before, Visibility::Hidden));
        }
    }
    commands.insert_resource(Falling { sky, sparks });

    let mut plasma = |hot: Vec3, thin: Vec3, near: f32, grain: [f32; 4]| {
        let plasma = [hot.extend(0.0), thin.extend(near), Vec4::from(grain)];
        scenery.plasma.add(PlasmaMaterial { plasma, threads: clouds.clone() })
    };
    let wide = plasma(Vec3::new(1.7, 1.25, 1.7), Vec3::new(0.35, 0.3, 1.1), 90.0, [2.0, 0.6, 2.2, 1.5]);
    let core = plasma(Vec3::new(7.0, 6.2, 6.0), Vec3::new(1.6, 1.3, 2.6), 90.0, [1.0, 0.4, 3.1, 1.2]);
    let trail = plasma(Vec3::new(6.0, 3.0, 1.2), Vec3::new(2.0, 0.42, 0.07), 120.0, [2.0, 0.5, 1.8, 1.3]);

    let air = scenery.wakes.add(WakeMaterial {
        wake: [
            Vec4::new(2.7, 1.05, 0.3, 0.9),
            Vec4::new(1.0, 0.13, 0.03, 420.0),
            Vec4::new(3.0, 0.5, 0.9, 0.62),
            Vec4::new(0.4, 0.0, 0.0, 0.0),
        ],
        threads: clouds.clone(),
    });
    // It goes round what falls on, and has to be seen from far ahead of that.
    let bow = scenery.wakes.add(WakeMaterial {
        wake: [
            Vec4::new(3.7, 1.45, 0.42, 1.2),
            Vec4::new(1.5, 0.22, 0.045, 700.0),
            Vec4::new(4.0, 0.5, 0.8, 0.5),
            Vec4::new(0.9, 0.0, 0.0, 0.0),
        ],
        threads: clouds.clone(),
    });
    let mut scorch =
        |middle: Vec2, half: Vec2, reach: f32| scenery.scorches.add(ScorchMaterial::new(middle, half, reach, clouds.clone()));
    let ship = scorch(Vec2::new(0.0, LEVEL), Vec2::new(760.0, 620.0), 900.0);
    // What falls on is larger, and all of it is hot.
    let head = scorch(Vec2::new(0.0, LEVEL), Vec2::new(1_520.0, 1_240.0), 3_400.0);

    let mut hoses: HashMap<(&'static str, bool), Vec<Handle<Mesh>>> = HashMap::default();
    for (index, section) in arena.sections.iter().enumerate() {
        let middles = section.blocks.iter().map(|(min, max)| section.at.transform_point((min + max) / 2.0).x);
        let middle = middles.sum::<f32>() / section.blocks.len().max(1) as f32;
        let side = if middle.abs() < 60.0 { 0.0 } else { middle.signum() };
        let home = Piece {
            section: index,
            home: section.at,
            side,
            wide: thrown_wide(section.name),
            head: in_the_head(section.name),
            whole: false,
        };
        let hull = put(scenery, commands, parent, section.name, section.at, |piece| {
            piece.insert(home);
        });
        let share = in_the_wind(section.name);
        if share > 0.0 {
            let corners = section.blocks.iter().flat_map(|&(min, max)| [min, max]);
            let front = corners.map(|corner| section.at.transform_point(corner).z).fold(f32::MAX, f32::min);
            for mesh in hull {
                commands.spawn((
                    home,
                    Fire::Hull { section: index, share, front },
                    Mesh3d(mesh),
                    MeshMaterial3d(if home.head { head.clone() } else { ship.clone() }),
                    MeshTag::new(0),
                    section.at,
                    Visibility::Hidden,
                    NotShadowCaster,
                    NotShadowReceiver,
                    ChildOf(parent),
                ));
            }
        }
        // One fire goes round all of the head, and begins at the first part of its middle.
        let same = |other: &Section| other.name == "shank" && other.at.translation.z < section.at.translation.z;
        if section.name == "shank" && arena.sections.iter().any(same) {
            continue;
        }
        // The air always streams the same way, whichever way round the section stands.
        let turned = section.at.rotation.angle_between(Quat::IDENTITY) > 1.0;
        let made = hoses.entry((section.name, turned)).or_insert_with(|| {
            let hoses = burning(section.name, turned, &section.blocks).into_iter().map(|(min, max, open)| {
                let middle = section.at.rotation * ((min + max) / 2.0);
                scenery.workshop.meshes.add(hose((max - min) / 2.0, open).translated_by(middle))
            });
            hoses.collect()
        });
        for mesh in made.iter() {
            commands.spawn((
                Piece { whole: matches!(section.name, "brow" | "shank"), ..home },
                Fire::Air { section: index, share },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(if home.head { bow.clone() } else { air.clone() }),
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
                Transform::from_translation(plume.from - Vec3::Z * 52.0).with_scale(reach * size),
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
    for index in 0..CHUNKS {
        flame(Fire::Chunk(index), Vec3::ONE);
    }
    for index in 0..CHUNKS {
        put(scenery, commands, parent, ["chunk_a", "chunk_b"][index % 2], Transform::default(), |piece| {
            piece.insert((Chunk(index), Visibility::Hidden));
        });
    }
    let made = fireball::raise(scenery, commands, parent, sun(), &BLAST);
    firestorm::raise(commands, parent, &made);
    reentry::raise(scenery, commands, parent, &clouds);
    put(scenery, commands, parent, "great_cannon", Transform::default(), |piece| {
        piece.insert((GreatCannon, Visibility::Hidden));
    });
    put(scenery, commands, parent, "sled", Transform::default(), |piece| {
        piece.insert((Sled, Visibility::Hidden));
    });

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
const CHUNKS: usize = 44;

/// The air, by how much of it burns.
fn haze(burn: f32) -> DistanceFog {
    let color = Vec3::new(0.03, 0.05, 0.09).lerp(Vec3::new(0.42, 0.15, 0.045), burn);
    let ahead = Vec3::new(0.05, 0.045, 0.035);
    DistanceFog {
        color: Color::linear_rgb(color.x, color.y, color.z),
        directional_light_color: Color::linear_rgb(ahead.x, ahead.y, ahead.z),
        directional_light_exponent: 10.0,
        falloff: FogFalloff::Exponential { density: 0.000_02 + 0.000_09 * burn * burn },
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.95, 0.88), illuminance: 19_000.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 2_400.0, ..default() }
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

/// Puts up one of the models. `with` adds to each of its pieces. Gives the meshes of its hull.
pub(super) fn put(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    name: &str,
    at: Transform,
    with: impl Fn(&mut EntityCommands),
) -> Vec<Handle<Mesh>> {
    let mut hull = Vec::new();
    // What is the same in a mirror is only in the file once.
    let mirrored = name.strip_suffix("_left");
    let Some(pieces) = scenery.workshop.pieces(mirrored.unwrap_or(name)) else {
        warn!("there is no model of {name}. The place's script in art/blender makes them.");
        return hull;
    };
    for (mesh, slot) in pieces {
        let mesh = match mirrored {
            Some(_) => {
                let other = in_a_mirror(scenery.workshop.meshes.get(&mesh).expect("loaded"));
                scenery.workshop.meshes.add(other)
            }
            None => mesh,
        };
        let paint = scenery.workshop.paint(&slot);
        let mut piece = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(paint), at, ChildOf(parent)));
        if matches!(
            slot.as_str(),
            "decal"
                | "lamp"
                | "warning"
                | "grave_lit"
                | "grave_hot"
                | "rocket_lit"
                | "site_lit"
                | "warden_lit"
                | "yard_lit"
                | "yard_glow"
                | "yard_hot"
                | "yard_ember"
        ) {
            piece.insert(NotShadowCaster);
        } else {
            hull.push(mesh);
        }
        with(&mut piece);
    }
    hull
}

// Fire -------------------------------------------------------------------------------------------

/// The same mesh, with left and right the other way round.
fn in_a_mirror(mesh: &Mesh) -> Mesh {
    let mut mesh = mesh.clone();
    for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
        if let Some(VertexAttributeValues::Float32x3(all)) = mesh.attribute_mut(attribute) {
            all.iter_mut().for_each(|[x, _, _]| *x = -*x);
        }
    }
    if let Some(VertexAttributeValues::Float32x4(all)) = mesh.attribute_mut(Mesh::ATTRIBUTE_TANGENT) {
        all.iter_mut().for_each(|[x, _, _, hand]| (*x, *hand) = (-*x, -*hand));
    }
    // Or every triangle would show its back.
    match mesh.indices_mut() {
        Some(Indices::U16(all)) => all.as_chunks_mut::<3>().0.iter_mut().for_each(|corners| corners.swap(1, 2)),
        Some(Indices::U32(all)) => all.as_chunks_mut::<3>().0.iter_mut().for_each(|corners| corners.swap(1, 2)),
        None => {}
    }
    mesh
}

/// Whether it is part of what falls on when the rest has broken away.
fn in_the_head(name: &str) -> bool {
    matches!(name, "hilt" | "shank" | "brow" | "tusk")
}

/// How much further than others a section is thrown to its side. The hulls go while somebody flies in between them, who has
/// to see it.
fn thrown_wide(name: &str) -> f32 {
    match name {
        _ if in_the_head(name) => 2.0,
        "stern" | "stern_left" | "rampart" | "gallery" | "prow" | "prow_left" => 3.6,
        _ => 1.0,
    }
}

/// The boxes of a section that the air burns round, and whether that leaves the middle of their front open.
/// `turned` is for one that lies the other way.
fn burning(name: &str, turned: bool, blocks: &[(Vec3, Vec3)]) -> Vec<(Vec3, Vec3, bool)> {
    let whole = |wide: f32, high: f32, long: f32| {
        let half = Vec3::new(wide, high, long / 2.0);
        vec![(-half, half, true)]
    };
    match name {
        // One fire goes round both halves of the head.
        "brow" | "shank" | "hilt" if turned => Vec::new(),
        "brow" => whole(630.0, 520.0, 800.0),
        "shank" => whole(800.0, 660.0, 800.0),
        "hilt" => Vec::new(),
        "tusk" => blocks[..1].iter().map(|&(min, max)| (min, max, false)).collect(),
        "picket" | "neck" | "lock_a" | "lock_b" | "lock_c" => Vec::new(),
        // Only what is large enough for a fire of its own.
        _ => {
            let large = |(min, max): &&(Vec3, Vec3)| (max.x - min.x) * (max.y - min.y) > 90_000.0;
            blocks.iter().filter(large).map(|&(min, max)| (min, max, false)).collect()
        }
    }
}

/// How much of the air burns round a section that is still in its place: only what meets it first.
fn in_the_wind(name: &str) -> f32 {
    match name {
        "brow" | "tusk" => 1.0,
        "wing_in" | "wing_out" | "arch" => 0.85,
        "shank" | "hilt" => 0.8,
        "engine" => 0.6,
        "prow" | "prow_left" => 0.4,
        _ => 0.0,
    }
}

/// A hose of `rings`: how far along each is and how wide, and what it is at each angle round it.
pub(super) fn tube(rings: &[(f32, f32)], around: usize, at: impl Fn(f32, f32) -> Vec3) -> Mesh {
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

/// The air round a block, which meets its front and streams along it and past its end. `open` is for a front with
/// something in its middle that has to be seen.
fn hose(half: Vec3, open: bool) -> Mesh {
    let long = half.z * 2.0 + if open { 2_300.0 } else { 520.0 };
    let (first, stands_off, flares) = if open { (0.86, 90.0, 0.95) } else { (0.3, 40.0, 0.45) };
    let rings: Vec<(f32, f32)> = (0..=14)
        .map(|ring| {
            let share = ring as f32 / 14.0;
            // Round at its front, and wider all the way to its end.
            let wide = if ring == 0 { first } else { 1.0 + flares * share * share };
            (share * share * long - half.z - if ring == 0 { stands_off } else { stands_off * 0.55 }, wide)
        })
        .collect();
    tube(&rings, 28, |turn, along| {
        let (sin, cos) = turn.sin_cos();
        // Between an oval and the block's own corners. What pierces the air has none.
        let sharp = if open { 6.0 } else { 3.0 };
        let corner = (cos.abs().powf(sharp) + sin.abs().powf(sharp)).powf(-1.0 / sharp);
        Vec3::new(cos * corner * (half.x + 9.0), sin * corner * (half.y + 9.0), along)
    })
}

/// A jet one metre long and one to each side, from the origin toward +z.
pub(super) fn jet() -> Mesh {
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
pub(super) fn comet() -> Mesh {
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

/// Sparks that go by, once the air burns: round where the ship is, or right ahead of it. They are seen from the
/// ship's axis.
fn embers(before: bool) -> Mesh {
    let (count, near, far) = if before { (2_000, 60.0, 2_100.0) } else { (5_000, 960.0, 8_600.0_f32) };
    let mut dice = Dice(83);
    let mut ribbons = Ribbons::default();
    let mut made = 0;
    while made < count {
        let off = near * (dice.unit() * (far / near).ln()).exp();
        let (sin, cos) = (dice.unit() * TAU).sin_cos();
        let at = Vec3::new(cos * off, sin * off, dice.spread(12.0 * off));
        let inside = at.x.abs() < 1_800.0 && (-1_280.0..1_680.0).contains(&at.y);
        if inside != before {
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
    mut views: Query<(&Transform, &mut DistanceFog), crate::voyage::Main>,
    mut before: Query<&mut Visibility, With<Before>>,
) {
    if ahead.is_empty() {
        return;
    }
    let burn = descent.burn();
    if let Some(mut sky) = skies.get_mut(&falling.sky) {
        sky.air.earth.w = descent.width();
        // It falls on into the evening.
        sky.air.air = Vec4::new(burn, descent.low(), 0.62 * smooth(descent.low() * 1.15), 0.0);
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
        for mut visibility in &mut before {
            let ahead = burn > 0.01 && view.translation.z < FACE + 200.0;
            visibility.set_if_neq(if ahead { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
}

/// Where a section has got to, so many seconds after it broke away.
fn adrift(piece: &Piece, seconds: f32) -> Transform {
    let Piece { section, home, side, wide, .. } = piece;
    let mut dice = Dice(*section as u32 * 37 + 5);
    let t = seconds;
    let side = if *side == 0.0 { dice.spread(0.5) } else { *side };
    // The air takes hold of it, and what falls on leaves it behind.
    let pull = Vec3::new(side * 2.4, dice.range(1.5, 5.5), dice.range(15.0, 23.0));
    let push = Vec3::new(side * dice.range(13.0, 24.0) * wide, dice.spread(9.0) * wide, dice.range(2.0, 9.0));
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
                let swallowed = piece.head && descent.swallowed();
                visibility.set_if_neq(if seconds < LOST && !swallowed { Visibility::Inherited } else { Visibility::Hidden });
                *place = adrift(piece, seconds);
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
        if let Fire::Hull { section, share, front } = *fire {
            let piece = piece.expect("it is one of a section");
            let gone = descent.gone.get(section).copied().flatten();
            let strong = match gone {
                _ if piece.head && descent.swallowed() => 0.0,
                Some(seconds) if seconds > LOST => 0.0,
                _ => share * burn,
            };
            *place = gone.map_or(piece.home, |seconds| adrift(piece, seconds));
            tag.set_if_neq(reentry::scorched(strong, front + place.translation.z - piece.home.translation.z));
            visibility.set_if_neq(if strong > 0.03 { Visibility::Inherited } else { Visibility::Hidden });
            continue;
        }
        let strong = match *fire {
            Fire::Hull { .. } => 0.0,
            Fire::Air { section, share } => {
                let gone = descent.gone.get(section).copied().flatten();
                if let Some(piece) = piece {
                    place.translation = adrift(piece, gone.unwrap_or_default()).translation;
                }
                match gone {
                    _ if piece.is_some_and(|piece| piece.head) && descent.swallowed() => 0.0,
                    None => share * burn,
                    // The one round all of the head goes out as that comes apart.
                    Some(seconds) if piece.is_some_and(|piece| piece.whole) => share * burn * (1.0 - seconds),
                    Some(seconds) if seconds < LOST => (seconds / 2.5).min(1.0) * (0.3 + 0.4 * burn) * (1.0 - seconds / LOST),
                    _ => 0.0,
                }
            }
            Fire::Drive { drive } => {
                let flicker = 0.93 + 0.07 * (time.elapsed_secs() * 23.0 + drive as f32 * 2.0).sin();
                descent.burns.get(drive).copied().unwrap_or_default() * flicker
            }
            Fire::Chunk(index) => match descent.chunks.get(index) {
                Some(&(at, radius, thrown)) if radius > 0.0 => {
                    place.translation = at;
                    // The fire is behind it, whichever way it goes.
                    place.rotation = thrown.map_or(Quat::IDENTITY, |way| Quat::from_rotation_arc(Vec3::NEG_Z, way));
                    place.scale = Vec3::new(radius, radius, radius * 1.3);
                    0.85
                }
                _ => 0.0,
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
        let Some(&(at, radius, _)) = descent.chunks.get(chunk.0).filter(|(_, radius, _)| *radius > 0.0) else {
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
    use fireball::tests::drawn;

    /// From the moment that the ship is no longer drawn, there is fire round all of its head.
    #[test]
    fn the_fire_has_swallowed_all_of_the_head_by_the_time_it_is_gone() {
        let balls = drawn(&BLAST, &Blast { middle: Vec3::ZERO, seconds: SWALLOWED, front: 0.0 });
        // As far as it reaches from its heart, as the simulation has it: its body, and then its tusks.
        for (x, y, z) in [
            (1_300.0, 800.0, -790.0),
            (1_500.0, 1_200.0, 800.0),
            (1_500.0, 1_200.0, 4_000.0),
            (1_100.0, 900.0, 5_500.0),
            (940.0, 740.0, -2_000.0),
        ] {
            for (one, other) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let corner = Vec3::new(x * one, y * other, z);
                assert!(balls.iter().any(|(at, radius)| at.distance(corner) < *radius), "{corner}");
            }
        }
    }

    #[test]
    fn the_fire_goes_in_the_end() {
        let left = |seconds| drawn(&BLAST, &Blast { middle: Vec3::ZERO, seconds, front: 3_000.0 }).len();
        assert_eq!((left(2.5), left(5.0), left(23.0)), (13, 12, 0));
    }

    #[test]
    fn the_air_only_burns_round_a_ship_that_falls() {
        assert_eq!(Descent::default().burn(), 0.0, "the view would shake in every other place");
        let falls = |height| Descent { height, gone: vec![None], ..default() }.burn();
        assert_eq!((falls(400.0), falls(60.0)), (0.0, 1.0));
    }

    #[test]
    fn earth_only_ever_grows() {
        let width = |height| Descent { height, ..default() }.width();
        let widths: Vec<f32> = (0..=42).rev().map(|step| width(step as f32 * 10.0)).collect();
        assert!(widths.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(widths[0] < 0.6 && widths[42] < 1.0);
    }

    #[test]
    fn the_air_burns_only_where_a_ship_falls() {
        assert_eq!(Descent::default().burn(), 0.0);
        let falls = |height| Descent { height, gone: vec![None], ..default() }.burn();
        assert!(falls(400.0) == 0.0 && falls(80.0) == 1.0);
    }

    #[test]
    fn what_breaks_away_falls_behind() {
        for section in 0..60 {
            let home = Transform::from_xyz(220.0, 400.0, 0.0);
            let piece = Piece { section, home, side: 1.0, wide: 1.0, head: false, whole: false };
            let late = adrift(&piece, 10.0);
            assert!(late.translation.z > 700.0 && late.translation.x > home.translation.x);
            assert_eq!(adrift(&piece, 0.0).translation, home.translation);
        }
    }

    #[test]
    fn a_mirror_turns_everything_round_but_the_way_it_faces() {
        let mesh = Cuboid::new(1.0, 2.0, 3.0).mesh().build().translated_by(Vec3::X * 5.0);
        let corners = |mesh: &Mesh| {
            let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
            let Some(VertexAttributeValues::Float32x3(out)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else { panic!() };
            let index: Vec<usize> = mesh.indices().unwrap().iter().collect();
            let at = |corner: usize| Vec3::from(at[index[corner]]);
            let front = (at(1) - at(0)).cross(at(2) - at(0)).dot(Vec3::from(out[index[0]]));
            (at(0).x, front)
        };
        let (one, other) = (corners(&mesh), corners(&in_a_mirror(&mesh)));
        assert!(one.0 == -other.0 && one.1 > 0.0 && other.1 > 0.0, "{one:?} {other:?}");
    }
}
