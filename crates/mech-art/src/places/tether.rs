//! The tether. A sun that has almost set, water that mirrors all of it, and a cable that goes up out of the air.
//!
//! The water is one shader of its own, tether.wesl. It mirrors the sky from a picture, and what stands
//! in the arena as plain boxes, so it needs no second picture of the scene.

use super::{Backdrop, Block, Picture, Scenery};
use crate::{
    fx::Dice,
    heavens,
    models::block_name,
    shadows,
    surfaces::{ColonyMaterial, Kind},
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
use std::f32::consts::{PI, TAU};

pub const PICTURES: [Picture; 2] = [("dusk.jpg", Kind::Color), ("waves.png", Kind::Numbers)];

/// Where it is seen: near the horizon, to the left of the foot from where a fight starts.
pub fn sun() -> Vec3 {
    Vec3::new(-0.32, 0.085, -1.0).normalize()
}

/// Where its light comes from. From as low as the sun is seen, nothing but shadow would reach the ground.
fn light() -> Vec3 {
    Vec3::new(-0.42, 0.24, -1.0).normalize()
}

/// What art/blender/tether.py calls the model for a block of this size.
pub fn part_name(size: Vec3) -> String {
    format!("tether_{}x{}x{}", size.x.round(), size.z.round(), size.y.round())
}

/// Whether a block belongs to the foot of the cable, which is one model: what stands right in the
/// middle, and the four legs round it.
pub fn is_foot(block: &Block) -> bool {
    let reach = block.min.abs().max(block.max.abs()).xz();
    block.min.xz() == -block.max.xz() || (reach - Vec2::splat(92.0)).abs().max_element() < 0.1
}

/// What the surge is doing, for whoever draws it. The game says so in every frame.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Surging {
    /// How far it has gathered, from 0 to 1.
    pub gathers: f32,
    /// How far it has run from the middle, in meters.
    pub runs: Option<f32>,
    /// How far out of the air whoever looks at it is, from 0 to 1. The sky is black there.
    pub leaves: f32,
}

// These match tether.wesl.
const BOXES: usize = 48;
const MECHS: usize = 8;

/// Matches `Tether` in tether.wesl.
#[derive(ShaderType, Debug, Clone)]
struct Settings {
    sun: Vec4,
    light: Vec4,
    surge: Vec4,
    mechs: [Vec4; MECHS],
    low: [Vec4; BOXES],
    high: [Vec4; BOXES],
}

/// Which of the shaders in tether.wesl a thing gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Sky,
    Water,
    Curtain,
    Strand,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(Part)]
pub struct TetherMaterial {
    #[uniform(0)]
    settings: Settings,
    #[texture(1)]
    #[sampler(2)]
    dusk: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    waves: Handle<Image>,
    part: Part,
}

impl From<&TetherMaterial> for Part {
    fn from(material: &TetherMaterial) -> Self {
        material.part
    }
}

impl Material for TetherMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/tether.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        match self.part {
            Part::Sky | Part::Strand => AlphaMode::Blend,
            Part::Water => AlphaMode::Opaque,
            Part::Curtain => AlphaMode::Add,
        }
    }
    /// The sky moves with the camera, so it has to be told to be behind everything. The cable comes next.
    fn depth_bias(&self) -> f32 {
        match self.part {
            Part::Sky => -1.0e7,
            Part::Strand => -9.0e6,
            Part::Water | Part::Curtain => 0.0,
        }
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
        let part = match key.bind_group_data {
            Part::Sky => "SKY",
            Part::Water => "WATER",
            Part::Curtain => "CURTAIN",
            Part::Strand => "STRAND",
        };
        if let Some(fragment) = &mut pipeline.fragment {
            fragment.shader_defs.push(part.into());
        }
        if key.bind_group_data == Part::Curtain {
            pipeline.primitive.cull_mode = None;
        }
        Ok(())
    }
}

/// The sky of another place, out of a picture that is laid out like dusk.jpg. It has no squall in it.
pub(super) fn sky_of(dusk: Handle<Image>, waves: Handle<Image>, sun: Vec3) -> TetherMaterial {
    let settings = Settings {
        sun: sun.extend(0.0),
        light: sun.extend(1.0),
        surge: Vec4::ZERO,
        mechs: [Vec4::splat(-1_000.0); MECHS],
        low: [Vec4::ZERO; BOXES],
        high: [Vec4::ZERO; BOXES],
    };
    TetherMaterial { settings, dusk, waves, part: Part::Sky }
}

/// What the materials are told anew in every frame.
#[derive(Component)]
pub(crate) enum Tide {
    Sky,
    Water,
    /// The ring that runs out over the water.
    Ring,
    /// What leaps between the foot and the water while it gathers.
    Leap,
    Strand,
}

/// A car on the cable: which side of it, how far up it started, and how fast it goes.
#[derive(Component)]
pub(crate) struct Climber {
    side: Quat,
    from: f32,
    speed: f32,
}

/// How far up cars are seen, and where on the works they come out.
const CLIMB: [f32; 2] = [196.0, 5_200.0];
/// How high the ring stands. It hurts whoever is lower than 5 m.
const RING: f32 = 9.0;

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, half: f32, blocks: &[Block]) -> Backdrop {
    commands.init_resource::<Surging>();
    let textures = &scenery.workshop.models.textures;
    let (dusk, waves) = (textures.own("dusk.jpg"), textures.own("waves.png"));
    let mut material =
        |part, settings| scenery.tether.add(TetherMaterial { settings, dusk: dusk.clone(), waves: waves.clone(), part });
    let plain = Settings {
        sun: sun().extend(0.0),
        light: light().extend(0.0),
        surge: Vec4::ZERO,
        mechs: [Vec4::splat(-1_000.0); MECHS],
        low: [Vec4::ZERO; BOXES],
        high: [Vec4::ZERO; BOXES],
    };

    let sky = material(Part::Sky, plain.clone());
    let water = material(Part::Water, mirrored(blocks, plain.clone()));
    let ring = material(Part::Curtain, plain.clone());
    let leap = material(Part::Curtain, plain.clone());
    let strand = material(Part::Strand, plain);
    let sky = heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky);
    commands.entity(sky).insert(Tide::Sky);
    lights(commands, parent);

    let still = (NotShadowCaster, NotShadowReceiver, ChildOf(parent));
    let sheet = scenery.workshop.meshes.add(sheet());
    commands.spawn((Tide::Water, Mesh3d(sheet), MeshMaterial3d(water), NoFrustumCulling, still.clone()));
    let round = scenery.workshop.meshes.add(curtain(160));
    let hidden = (Transform::from_scale(Vec3::ZERO), NoFrustumCulling);
    commands.spawn((Tide::Ring, Mesh3d(round), MeshMaterial3d(ring), hidden.clone(), still.clone()));
    let round = scenery.workshop.meshes.add(curtain(16));
    commands.spawn((Tide::Leap, Mesh3d(round), MeshMaterial3d(leap), hidden, still.clone()));
    // Where the model of the cable ends, its four strands go on, and a mast between them.
    for (x, z, wide, from) in [
        (14.5, 14.5, 5.2, 500.0),
        (-14.5, 14.5, 5.2, 500.0),
        (14.5, -14.5, 5.2, 500.0),
        (-14.5, -14.5, 5.2, 500.0),
        (0.0, 0.0, 9.0, 505.0),
    ] {
        let high = 26_000.0;
        let pole = Cylinder::new(wide, high).mesh().resolution(12).segments(24).without_caps().build();
        let pole = scenery.workshop.meshes.add(pole.translated_by(Vec3::Y * high / 2.0));
        commands.spawn((
            Tide::Strand,
            Mesh3d(pole),
            MeshMaterial3d(strand.clone()),
            Transform::from_xyz(x, from, z),
            NoFrustumCulling,
            still.clone(),
        ));
    }

    // One model covers the whole foot. It stands a little lower than all that is drawn from the middle, so that whoever
    // cuts it finds it by itself.
    stand(scenery, commands, parent, "foot", Transform::from_xyz(0.0, -0.2, 0.0), Far::No);
    let mut colony = Vec::new();
    for block in blocks {
        if !is_foot(block) && !stand(scenery, commands, parent, &part_name(block.size()), block.stand(), Far::No) {
            colony.push((block.min, block.max));
        }
    }
    // The town is made of the colony's houses.
    scenery.workshop.arena(commands, parent, colony.into_iter());
    climbers(scenery, commands, parent, half);
    beyond(scenery, commands, parent, half);

    let sun = sun();
    let probe = heavens::probe(move |way| {
        // Water is below, and shows the same sky, darker.
        let up = way.with_y(way.y.abs());
        let glow = up.dot(sun).max(0.0).powi(3);
        let sky = Vec3::new(0.13, 0.12, 0.2) + Vec3::new(0.95, 0.38, 0.13) * glow * (1.0 - up.y * 0.8);
        sky * if way.y < 0.0 { 0.62 } else { 1.0 }
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 3_000.0, ..default() },
        haze: Some(DistanceFog {
            color: Color::linear_rgb(0.22, 0.14, 0.17),
            // The light's own color and strength come on top of this.
            directional_light_color: Color::linear_rgb(0.075, 0.11, 0.055),
            directional_light_exponent: 5.0,
            falloff: FogFalloff::Exponential { density: 0.00019 },
        }),
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.52, 0.26), illuminance: 9_500.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1_500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-light(), Vec3::Y),
        ChildOf(parent),
    ));
    // The sky behind the start, for what faces away from the sun.
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.6, 0.66, 1.0), illuminance: 2_700.0, ..default() },
        Transform::default().looking_to(-Vec3::new(0.35, 0.6, 0.8), Vec3::Y),
        ChildOf(parent),
    ));
}

/// Fills in what the water mirrors: the blocks that show the most.
fn mirrored(blocks: &[Block], mut settings: Settings) -> Settings {
    let shows = |block: &Block| {
        let size = block.size();
        // What stands high over the water without reaching it shows as well.
        size.x.max(size.z).min(90.0) * block.max.y.min(260.0) / (900.0 + block.min.xz().midpoint(block.max.xz()).length())
    };
    let mut order: Vec<&Block> = blocks.iter().collect();
    order.sort_by(|a, b| shows(b).total_cmp(&shows(a)));
    order.truncate(BOXES);
    settings.sun.w = order.len() as f32;
    for ((low, high), block) in settings.low.iter_mut().zip(&mut settings.high).zip(order) {
        // The cable goes on.
        let top = if block.max.y > 440.0 { 20_000.0 } else { block.max.y };
        let shade = 0.75 + 0.5 * (block.size().x * 0.37).fract();
        (*low, *high) = (block.min.extend(shade), block.max.with_y(top).extend(0.0));
    }
    settings
}

#[derive(Clone, Copy, PartialEq)]
enum Far {
    No,
    /// So far off that its shadow would not be seen.
    Yes,
}

/// Puts up one of the place's own models, and says whether there is one by that name.
fn stand(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, name: &str, at: Transform, far: Far) -> bool {
    let Some(pieces) = scenery.workshop.pieces(name) else { return false };
    for (mesh, slot) in pieces {
        let paint: Handle<ColonyMaterial> = scenery.workshop.paint(&slot);
        let mut piece = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), at, ChildOf(parent)));
        if far == Far::Yes {
            piece.insert((NotShadowCaster, NotShadowReceiver));
        } else if matches!(slot.as_str(), "decal" | "lamp") {
            piece.insert(NotShadowCaster);
        }
    }
    true
}

/// Cars on all four sides of the cable, some up and some down.
fn climbers(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, half: f32) {
    let Some(pieces) = scenery.workshop.pieces("climber") else { return };
    let mut dice = Dice(31);
    for index in 0..10 {
        // Where there is a lift that somebody can get on, that goes up on this side.
        if half > 1_000.0 && index % 4 == 0 {
            continue;
        }
        let side = Quat::from_rotation_y(index as f32 * PI / 2.0);
        // Two sides are for going up, and two for coming down.
        let speed = if index % 2 == 0 { 58.0 } else { -44.0 };
        let from = (index as f32 + dice.unit() * 0.6) / 10.0 * (CLIMB[1] - CLIMB[0]);
        let car =
            commands.spawn((Climber { side, from, speed }, Transform::default(), Visibility::default(), ChildOf(parent))).id();
        for (mesh, slot) in &pieces {
            let paint = scenery.workshop.paint(slot);
            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(paint), NotShadowCaster, NotShadowReceiver, ChildOf(car)));
        }
    }
}

/// The edge of play, and what can be seen past it: the railway to the coast, other harbours, and towers in the haze.
fn beyond(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, half: f32) {
    let mut dice = Dice(77);
    let quarter = |turns: f32| Quat::from_rotation_y(turns * PI / 2.0);
    // Breakwaters and lights all round. Nobody gets past them.
    let mut lights = Vec::new();
    for side in 0..4 {
        let turn = quarter(side as f32);
        let steps = (half / 150.0) as i32;
        for step in -steps..=steps {
            let along = step as f32 * 150.0;
            let at =
                |along: f32, y: f32, out: f32| Transform::from_translation(turn * Vec3::new(along, y, out)).with_rotation(turn);
            // The railway goes through.
            if along.abs() > 40.0 || side % 2 == 0 {
                stand(scenery, commands, parent, "tether_90x12x14", at(along, -2.0, half + 10.0), Far::Yes);
            }
            lights.push(("mast", at(along + 75.0, -3.0, half + 14.0)));
        }
    }
    scenery.workshop.colony(commands, parent, lights);
    for side in [-1.0_f32, 1.0] {
        for step in 0..34 {
            let x = side * (half + 80.0 + step as f32 * 160.0);
            stand(scenery, commands, parent, "tether_160x30x10", Transform::from_xyz(x, 44.0, 0.0), Far::Yes);
            stand(scenery, commands, parent, "tether_16x40x44", Transform::from_xyz(x - side * 80.0, 0.0, 0.0), Far::Yes);
            if step % 7 == 3 {
                stand(scenery, commands, parent, "tether_80x16x18", Transform::from_xyz(x + 20.0, 54.0, 0.0), Far::Yes);
            }
        }
    }
    // Cranes stand together, over quays.
    for (x, z, turns, count) in
        [(-700.0, -1_650.0_f32, 0.0, 4), (1_450.0_f32, -1_250.0, 1.0, 5), (-1_700.0, 700.0, 1.0, 4), (500.0, 1_750.0, 0.0, 5)]
    {
        // As far out as there is room for them.
        let out = (half - 1_000.0).max(0.0);
        let (x, z): (f32, f32) = if turns == 0.0 { (x, z + out * z.signum()) } else { (x + out * x.signum(), z) };
        for index in 0..count {
            let turn = quarter(turns);
            let scale = 1.5;
            let at = Vec3::new(x, 0.0, z) + turn * Vec3::X * (index as f32 * 270.0);
            for (name, off) in [
                ("tether_90x170x6", Vec3::ZERO),
                ("tether_14x40x80", Vec3::new(-62.0, 0.0, 0.0)),
                ("tether_14x40x80", Vec3::new(62.0, 0.0, 0.0)),
                ("tether_150x20x18", Vec3::new(0.0, 80.0, 0.0)),
            ] {
                let place =
                    Transform::from_translation(at + turn * off * scale).with_rotation(turn).with_scale(Vec3::splat(scale));
                stand(scenery, commands, parent, name, place, Far::Yes);
            }
        }
    }
    // The town goes on into the haze, higher and higher.
    let houses = [
        Vec3::new(90.0, 128.0, 90.0),
        Vec3::new(120.0, 210.0, 120.0),
        Vec3::new(80.0, 240.0, 80.0),
        Vec3::new(140.0, 150.0, 100.0),
        Vec3::new(90.0, 170.0, 90.0),
        Vec3::new(200.0, 64.0, 60.0),
    ];
    let mut town = Vec::new();
    for _ in 0..90 {
        let size = houses[(dice.unit() * 5.99) as usize];
        // In groups, with open water between them.
        let group = (dice.unit() * 7.0).floor();
        let bearing = group * TAU / 7.0 + 0.62 + dice.spread(0.24);
        let far = 1_500.0 + dice.unit().powf(1.6) * 6_000.0;
        let scale = dice.range(0.8, 1.3) * (0.75 + far / 4_200.0);
        let at = Vec3::new(bearing.sin() * far, -4.0, -bearing.cos() * far);
        // Not in front of the sun, and not on the railway.
        let toward = at.normalize().dot(sun().with_y(0.0).normalize());
        let inside = half > 1_000.0 && at.x.abs().max(at.z.abs()) < half + 160.0 * scale;
        if inside || toward > 0.985 || at.z.abs() < 110.0 * scale {
            continue;
        }
        let stretch = Vec3::new(scale, scale * dice.range(0.8, 1.7), scale);
        town.push((
            block_name(size),
            Transform::from_translation(at).with_rotation(quarter((dice.unit() * 4.0).floor())).with_scale(stretch),
        ));
    }
    scenery.workshop.skyline(commands, parent, town);
}

/// The water, all the way to the horizon. Its corners are close together near the middle, because
/// where a pixel lies is worked out from them.
pub(super) fn sheet() -> Mesh {
    const ROUND: u32 = 64;
    let rings: [f32; 12] = [60.0, 160.0, 320.0, 560.0, 900.0, 1_400.0, 2_400.0, 4_500.0, 9_000.0, 18_000.0, 36_000.0, 58_000.0];
    let (mut at, mut index) = (vec![[0.0, 0.0, 0.0]], Vec::new());
    for (ring, far) in rings.iter().enumerate() {
        for step in 0..ROUND {
            let (sin, cos) = (step as f32 / ROUND as f32 * TAU).sin_cos();
            at.push([cos * far, 0.0, sin * far]);
            let next = (step + 1) % ROUND;
            let corner = |ring: usize, step: u32| 1 + ring as u32 * ROUND + step;
            if ring == 0 {
                index.extend([0, corner(0, next), corner(0, step)]);
            } else {
                let [a, b, c, d] = [corner(ring - 1, step), corner(ring - 1, next), corner(ring, step), corner(ring, next)];
                index.extend([a, b, c, b, d, c]);
            }
        }
    }
    let up = vec![[0.0, 1.0, 0.0]; at.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
        .with_inserted_indices(Indices::U32(index))
}

/// A wall of one unit's height round a circle of one unit's radius.
fn curtain(steps: u32) -> Mesh {
    let (mut at, mut uv, mut index) = (Vec::new(), Vec::new(), Vec::new());
    for step in 0..=steps {
        let part = step as f32 / steps as f32;
        let (sin, cos) = (part * TAU).sin_cos();
        at.extend([[cos, 0.0, sin], [cos, 1.0, sin]]);
        uv.extend([[part, 1.0], [part, 0.0]]);
        if step < steps {
            index.extend([0, 1, 2, 1, 3, 2].map(|corner| step * 2 + corner));
        }
    }
    let out: Vec<_> = at.iter().map(|[x, _, z]| [*x, 0.0, *z]).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, out)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(index))
}

/// Tells the water where the surge and the mechs are, and moves the ring.
pub(crate) fn flow(
    surging: Option<Res<Surging>>,
    mechs: Query<&crate::mech::Mech>,
    camera: Single<&Transform, (crate::voyage::Main, Without<Tide>)>,
    mut parts: Query<(&Tide, &MeshMaterial3d<TetherMaterial>, &mut Transform)>,
    mut materials: ResMut<Assets<TetherMaterial>>,
) {
    if parts.is_empty() {
        return;
    }
    let surging = surging.map_or_else(default, |surging| *surging);
    // It wears itself out toward the edge.
    let left = |radius: f32| 1.0 - (radius / 1_450.0).clamp(0.0, 1.0).powi(4);
    let radius = surging.runs.unwrap_or(-1_000.0);
    let runs = surging.runs.map_or(0.0, left);
    let mut near: Vec<Vec4> = mechs.iter().map(|mech| mech.at.extend(mech.drive.thrust.max(mech.drive.charge * 0.7))).collect();
    near.sort_by(|a, b| {
        let far = |mech: &Vec4| mech.xyz().distance_squared(camera.translation);
        far(a).total_cmp(&far(b))
    });
    near.resize(MECHS, Vec4::splat(-1_000.0));
    for (tide, material, mut place) in &mut parts {
        let (surge, scale) = match tide {
            // It is as large as it is, and as dark as that is high.
            Tide::Sky => (Vec4::new(0.0, 0.0, 0.0, surging.leaves), place.scale),
            Tide::Water | Tide::Strand => (Vec4::new(radius, runs, surging.gathers, surging.leaves), Vec3::ONE),
            Tide::Ring => (Vec4::new(radius, runs, 0.0, 0.0), Vec3::new(radius, RING, radius).max(Vec3::ZERO) * runs.ceil()),
            Tide::Leap => {
                let strong = surging.gathers.max(1.0 - radius.abs() / 90.0);
                (Vec4::new(3.0, strong, 0.0, 0.0), Vec3::new(3.0, 34.0, 3.0) * strong.ceil())
            }
        };
        place.set_if_neq(place.with_scale(scale));
        let same = materials.get(&material.0).is_none_or(|material| material.settings.surge == surge);
        // The water changes in every frame, because the mechs do.
        if (!same || matches!(tide, Tide::Water))
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            material.settings.surge = surge;
            material.settings.mechs.copy_from_slice(&near);
        }
    }
}

/// Moves the cars along the cable.
pub(crate) fn climb(time: Res<Time>, mut cars: Query<(&Climber, &mut Transform)>) {
    for (car, mut place) in &mut cars {
        let up = (car.from + car.speed * time.elapsed_secs_wrapped()).rem_euclid(CLIMB[1] - CLIMB[0]);
        *place = Transform::from_translation(car.side * Vec3::new(0.0, CLIMB[0] + up, 26.0)).with_rotation(car.side);
    }
}
