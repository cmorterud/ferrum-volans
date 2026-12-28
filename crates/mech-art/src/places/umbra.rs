//! The dead fleet by night, and the cannon at the end of it. The planet stands between it and the sun, so all of this is
//! dark but for a ring of light along the planet's edge, and it takes a shot of the cannon to see how large it is: that
//! lights everything at once, from where the shot comes.
//!
//! The simulation says what the cannon does, which wrecks have burned away and which ships are cut. All that is seen here
//! follows from [`Gloom`], which the game fills in for every frame.

use super::{
    Backdrop, Scenery,
    drift::{Hulk, Shade, Yard, any_turn},
};
use crate::{
    fx::Dice,
    heavens, shadows,
    surfaces::{ColonyMaterial, Textures, lit, works},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{AsBindGroup, Face, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};
use std::f32::consts::{FRAC_PI_2, TAU};

/// The height of the barrel's axis, and where the light comes out of it, as in crates/mech-sim/src/places/umbra.rs.
const LEVEL: f32 = 900.0;
const MOUTH: Vec3 = Vec3::new(0.0, LEVEL, -2_370.0);
/// How wide the light is there, and how much wider for each metre from there, as in crates/mech-sim/src/gnomon.rs.
const WIDE: f32 = 110.0;
const WIDER: f32 = 0.062;
/// How far it is drawn.
const LONG: f32 = 17_000.0;

/// Toward the middle of the planet, which is behind the cannon, and the sine of half its width.
fn planet() -> Vec3 {
    Vec3::new(0.12, -0.36, -1.0).normalize()
}
const PLANET: f32 = 0.6;

/// The sun is right behind the edge of the planet, where that is highest.
pub fn sun() -> Vec3 {
    let up = (Vec3::new(-0.34, 1.0, 0.0) - planet() * planet().dot(Vec3::new(-0.34, 1.0, 0.0))).normalize();
    let far = PLANET.asin() - 0.012;
    planet() * far.cos() + up * far.sin()
}

/// How bright the ring along the planet's edge is, what comes from the other side, and the cannon.
const RING: f32 = 5_200.0;
const STARS: f32 = 2_600.0;
const SHOT: f32 = 78_000.0;
/// Seconds in which a shot fades from what it lit.
const FADES: f32 = 0.55;

/// What the cannon and all that it strikes is doing. The game says so in every frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Gloom {
    /// How near it is to firing, from 0 to 1.
    pub gathered: f32,
    /// Seconds since it last fired, and how long that lasts.
    pub fired: Option<(f32, f32)>,
    /// That was the shot from the seat, after which it is still.
    pub ends: bool,
    /// The way its light goes.
    pub way: Vec3,
    /// What keeps that from whoever looks: the middle of it, and how large it is.
    pub shade: Option<(Vec3, f32)>,
    /// Seconds since each of the wrecks came apart.
    pub gone: Vec<Option<f32>>,
    /// The ships that come, once they do.
    pub ships: Vec<Ship>,
    /// Seconds since the first shot struck the ship that leads the way in. Less than 0 before that.
    pub escort: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Ship {
    pub at: Vec3,
    /// How large it is, where 1 is 660 m long.
    pub size: f32,
    /// Seconds since it was cut in two.
    pub cut: Option<f32>,
}

impl Gloom {
    /// How strong the light of a shot is now, from 0 to 1.
    pub fn glare(&self) -> f32 {
        let Some((since, lasts)) = self.fired else { return 0.0 };
        let flicker = 0.93 + 0.07 * (since * 71.0).sin() * (since * 43.0).cos();
        let begins = (since / 0.05).clamp(0.0, 1.0);
        begins * flicker * (1.0 - ((since - lasts) / FADES).clamp(0.0, 1.0)).powi(2)
    }
}

pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    Some(match name {
        "gnomon" => works(t, Vec3::new(0.66, 0.62, 0.55), 0.58, 0.08),
        "gnomon_dark" => works(t, Vec3::new(0.055, 0.06, 0.072), 0.62, 0.5),
        "gnomon_brass" => works(t, Vec3::new(0.52, 0.31, 0.12), 0.4, 0.85),
        "gnomon_glow" => lit(glow(0.0)),
        _ => return None,
    })
}

/// How bright the coils are.
fn glow(gathered: f32) -> Vec3 {
    let g = gathered.clamp(0.0, 1.0);
    Vec3::new(0.35, 0.15, 0.05) * (1.0 - g) + Vec3::new(16.0, 8.2, 3.2) * g * g
}

/// Matches `Dark` in umbra.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
struct Dark {
    sun: Vec4,
    planet: Vec4,
    /// Where the light of a shot comes from, and how strong that is.
    shot: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DarkMaterial {
    #[uniform(0)]
    dark: Dark,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    land: Handle<Image>,
}

impl Material for DarkMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/umbra.wesl".into()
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

/// Matches `Flood` in flood.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
struct Flood {
    /// Where it comes out, and how wide it is there.
    from: Vec4,
    /// The way it goes, and how much wider it gets.
    way: Vec4,
    /// What is in its way, and how large that is. 0 for nothing.
    shade: Vec4,
    /// How strong it is, how far it has come, and its seconds.
    now: Vec4,
}

/// The light of a shot, seen from the side or from inside.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FloodMaterial {
    #[uniform(0)]
    flood: Flood,
}

impl Material for FloodMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/flood.wesl".into()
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
    /// Its far side is what is drawn, so that it is there for whoever is inside too.
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = Some(Face::Front);
        Ok(())
    }
}

/// One of the wrecks that burn away.
#[derive(Component)]
pub(crate) struct Wreck(usize);

/// A piece of one that did. There are enough of them for a few at a time.
#[derive(Component)]
pub(crate) struct Chunk {
    set: usize,
    index: usize,
}

/// Half of one of the ships that come: which, and whether it is the front.
#[derive(Component)]
pub(crate) struct Living(usize, bool);

/// Half of one of the three small ships that lead the way in.
#[derive(Component)]
pub(crate) struct Leads(usize, bool);

/// The one light that casts shadows.
#[derive(Component)]
pub(crate) struct Key;

#[derive(Component)]
pub(crate) struct Flooded;

/// What changes while the cannon does something, and where the wrecks are.
#[derive(Resource)]
struct Lit {
    sky: Handle<DarkMaterial>,
    flood: Handle<FloodMaterial>,
    coils: Handle<ColonyMaterial>,
    wrecks: Vec<Transform>,
}

/// How many wrecks can fly apart at a time, how many pieces each has, and for how many seconds they are seen.
const SETS: usize = 3;
const PIECES: usize = 9;
const FLY: f32 = 16.0;

pub(crate) fn materials(app: &mut App) {
    app.add_plugins((MaterialPlugin::<DarkMaterial>::default(), MaterialPlugin::<FloodMaterial>::default()))
        .init_resource::<Gloom>()
        .add_systems(Update, (light_up, burn_away, sail, lead).run_if(resource_exists::<Lit>));
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, hulks: &[Hulk]) -> Backdrop {
    let sky = scenery.dark.add(DarkMaterial {
        dark: Dark { sun: sun().extend(0.0), planet: planet().extend(PLANET), shot: Vec4::ZERO },
        stars: scenery.sky.stars(),
        land: scenery.workshop.models.textures.own("verdant.jpg"),
    });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky.clone());
    let flood = scenery.flood.add(FloodMaterial { flood: Flood::default() });
    commands.spawn((
        Flooded,
        Mesh3d(scenery.workshop.meshes.add(flood_mesh())),
        MeshMaterial3d(flood.clone()),
        Transform::from_translation(MOUTH),
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(parent),
    ));
    lights(commands, parent);
    let coils = scenery.workshop.paint("gnomon_glow");
    let mut yard = Yard { scenery, commands, parent, paints: HashMap::default(), models: HashMap::default() };
    let mut wrecks = Vec::new();
    for (index, hulk) in hulks.iter().enumerate() {
        // Each length of the barrel is there twice, one turned in the other, and they are one model.
        if hulk.name == "barrel" && hulk.at.rotation.angle_between(Quat::IDENTITY) > 0.1 {
            continue;
        }
        wrecks.push(hulk.at);
        for piece in yard.put(hulk.name, hulk.at, Shade::Both, Vec3::ZERO) {
            yard.commands.entity(piece).insert(Wreck(index));
        }
    }
    yard.put("muzzle", Transform::from_xyz(0.0, LEVEL, MOUTH.z - 30.0), Shade::Both, Vec3::ZERO);
    for set in 0..SETS {
        for index in 0..PIECES {
            let name = ["chunk_a", "chunk_b", "chunk_c", "chunk_d", "chunk_e", "chunk_f"][index % 6];
            for piece in yard.put(name, Transform::IDENTITY, Shade::Both, Vec3::ZERO) {
                yard.commands.entity(piece).insert((Chunk { set, index }, Visibility::Hidden));
            }
        }
    }
    for front in [true, false] {
        let name = if front { "living_bow" } else { "living_stern" };
        for ship in 0..5 {
            for piece in yard.put(name, Transform::IDENTITY, Shade::None, Vec3::ZERO) {
                yard.commands.entity(piece).insert((Living(ship, front), Visibility::Hidden));
            }
        }
        for ship in 0..3 {
            for piece in yard.put(name, Transform::IDENTITY, Shade::Both, Vec3::ZERO) {
                yard.commands.entity(piece).insert((Leads(ship, front), Visibility::Hidden));
            }
        }
    }
    field(&mut yard);
    let probe = heavens::probe(|way| {
        // The ring round the planet, on the side of the sun, and a little of the stars from everywhere.
        let edge = (1.0 - (way.dot(planet()) - 0.8).abs() * 6.0).max(0.0) * way.dot(sun()).max(0.0).powi(3);
        let band = (1.0 - (way.y * 3.0).abs()).max(0.0) * 0.022;
        Vec3::new(0.014, 0.019, 0.028) + Vec3::new(1.0, 0.62, 0.34) * edge + Vec3::new(0.7, 0.9, 1.0) * band
    });
    let environment_map = yard.scenery.images.add(probe);
    commands.insert_resource(Lit { sky, flood, coils, wrecks });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map, intensity: 4_800.0, ..default() },
        haze: Some(DistanceFog {
            color: Color::linear_rgb(0.006, 0.013, 0.018),
            // A shot is so much brighter than the sun here that this would hide everything.
            directional_light_color: Color::linear_rgb(0.018, 0.011, 0.006),
            directional_light_exponent: 9.0,
            falloff: FogFalloff::Exponential { density: 0.000_09 },
        }),
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        Key,
        DirectionalLight { color: Color::srgb(1.0, 0.8, 0.6), illuminance: RING, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1_500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    // The stars behind whoever flies in, so that what is ahead has a face.
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.58, 0.78, 1.0), illuminance: STARS, ..default() },
        Transform::default().looking_to(-Vec3::new(0.45, 0.5, 0.9).normalize(), Vec3::Y),
        ChildOf(parent),
    ));
}

/// Everything that nobody gets to, and what is small enough to fly through.
fn field(yard: &mut Yard) {
    let mut dice = Dice(171);
    for index in 0..56 {
        let at = Vec3::new(dice.spread(620.0), LEVEL + dice.spread(320.0), 4_000.0 - index as f32 * 106.0);
        let stand =
            Transform::from_translation(at).with_rotation(any_turn(&mut dice)).with_scale(Vec3::splat(dice.range(0.8, 1.3)));
        let spin = dice.ball() * 0.022;
        yard.put(["litter_a", "litter_b"][index % 2], stand, Shade::None, spin);
    }
    let turned = |yaw: f32, pitch: f32, roll: f32| {
        Quat::from_euler(EulerRot::YXZ, yaw.to_radians(), pitch.to_radians(), roll.to_radians())
    };
    // The two largest of them, cut through the middle by the same shot. The way in goes between their halves.
    for (name, at, way) in [
        ("titan_bow", Vec3::new(-1_750.0, 340.0, 900.0), turned(66.0, 0.0, 80.0)),
        ("titan_stern", Vec3::new(1_650.0, -420.0, 200.0), turned(58.0, 10.0, 96.0)),
        ("titan_stern", Vec3::new(-3_300.0, -700.0, -1_900.0), turned(130.0, -8.0, 70.0)),
        ("titan_bow", Vec3::new(3_500.0, 800.0, 2_600.0), turned(-20.0, 24.0, 110.0)),
    ] {
        yard.put(name, Transform::from_translation(Vec3::Y * LEVEL + at).with_rotation(way), Shade::None, Vec3::ZERO);
    }
    for index in 0..14 {
        let bearing = (index as f32 + dice.spread(0.35)) / 14.0 * TAU;
        let far = dice.range(1_900.0, 5_000.0);
        let at = Vec3::new(bearing.sin() * far, LEVEL + dice.spread(0.16) * far - 160.0, 900.0 + bearing.cos() * far);
        let way = Quat::from_rotation_y(bearing + dice.spread(0.3)) * Quat::from_rotation_z(dice.spread(0.14));
        let stand = Transform::from_translation(at).with_rotation(way).with_scale(Vec3::splat(far / 2_600.0));
        yard.put(["belt_a", "belt_b"][index % 2], stand, Shade::None, Vec3::ZERO);
    }
    // Row behind row on both sides of the way in. By the light of a shot one sees how many there are.
    let kinds = ["bow", "drive", "ribs", "bow", "spoke", "carrier", "slab", "turret"];
    for index in 0..40 {
        let side = if index % 2 == 0 { 1.0 } else { -1.0 };
        let off = 1_050.0 + 3_400.0 * (index as f32 / 40.0).powf(1.4) + dice.spread(200.0);
        let at = Vec3::new(side * off, LEVEL + dice.spread(0.3) * off, 4_600.0 - dice.unit() * 7_800.0);
        let stand =
            Transform::from_translation(at).with_rotation(any_turn(&mut dice)).with_scale(Vec3::splat(dice.range(1.1, 2.1)));
        yard.put(kinds[index % kinds.len()], stand, Shade::None, dice.ball() * 0.01);
    }
}

/// A cone along -z from its mouth, closed at both ends.
fn flood_mesh() -> Mesh {
    const SIDES: u32 = 40;
    let mut points = Vec::new();
    for far in [0.0, LONG] {
        // The corners stand out as much as the sides lie in.
        let wide = (WIDE + far * WIDER) * 1.02;
        points.extend((0..SIDES).map(|side| {
            let turn = side as f32 / SIDES as f32 * TAU;
            Vec3::new(turn.cos() * wide, turn.sin() * wide, -far)
        }));
    }
    points.extend([Vec3::ZERO, Vec3::NEG_Z * LONG]);
    let mut index = Vec::new();
    for side in 0..SIDES {
        let next = (side + 1) % SIDES;
        index.extend([side, side + SIDES, next, next, side + SIDES, next + SIDES]);
        index.extend([SIDES * 2, side, next, SIDES * 2 + 1, next + SIDES, side + SIDES]);
    }
    let normals: Vec<Vec3> = points.iter().map(|point| point.with_z(0.0).normalize_or(Vec3::Z)).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![Vec2::ZERO; points.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_indices(Indices::U32(index))
}

/// The coils light up before a shot, and while it burns all the light there is comes from there.
fn light_up(
    gloom: Res<Gloom>,
    lit: Res<Lit>,
    mut skies: ResMut<Assets<DarkMaterial>>,
    mut floods: ResMut<Assets<FloodMaterial>>,
    mut paints: ResMut<Assets<ColonyMaterial>>,
    mut key: Query<(&mut DirectionalLight, &mut Transform), (With<Key>, Without<Flooded>)>,
    mut flooded: Query<(&mut Transform, &mut Visibility), (With<Flooded>, Without<Key>)>,
) {
    let glare = gloom.glare();
    let way = gloom.way.normalize_or(Vec3::Z);
    for (mut light, mut place) in &mut key {
        // The ring's light goes out in the glare: there is only one that casts shadows.
        let shot = glare > 0.03;
        let (to, color, strong) = if shot {
            (way, Color::linear_rgb(1.0, 0.86, 0.66), RING * 0.3 + SHOT * glare)
        } else {
            // It comes back slowly, as eyes do.
            let back = gloom.fired.map_or(1.0, |(since, lasts)| ((since - lasts - FADES * 0.8) / 1.2).clamp(0.3, 1.0));
            (-sun(), Color::srgb(1.0, 0.8, 0.6), RING * back)
        };
        place.set_if_neq(Transform::default().looking_to(to, Vec3::Y));
        if light.illuminance != strong {
            (light.illuminance, light.color) = (strong, color);
        }
    }
    let shot = MOUTH.extend(glare);
    if skies.get(&lit.sky).is_some_and(|sky| sky.dark.shot != shot)
        && let Some(mut sky) = skies.get_mut(&lit.sky)
    {
        sky.dark.shot = shot;
    }
    let coils = glow(gloom.gathered.max(glare * 1.0)).extend(1.0);
    let emissive = LinearRgba::from_vec4(coils);
    if paints.get(&lit.coils).is_some_and(|paint| paint.base.emissive != emissive)
        && let Some(mut paint) = paints.get_mut(&lit.coils)
    {
        paint.base.emissive = emissive;
    }
    // Right before it fires, the dust in its way begins to shine. After its last shot that goes on for a while.
    let aims = match gloom.fired {
        Some((since, lasts)) if since <= lasts => 0.0,
        Some((since, lasts)) if gloom.ends => 0.3 * (-(since - lasts) / 5.0).exp(),
        _ => ((gloom.gathered - 0.72) / 0.28).max(0.0) * 0.035,
    };
    let strong = glare.max(aims);
    for (mut place, mut visibility) in &mut flooded {
        visibility.set_if_neq(if strong > 0.002 { Visibility::Inherited } else { Visibility::Hidden });
        if strong > 0.002 {
            place.set_if_neq(Transform::from_translation(MOUTH).looking_to(way, Vec3::Y));
            if let Some(mut paint) = floods.get_mut(&lit.flood) {
                let since = gloom.fired.map_or(0.0, |(since, _)| since);
                let reach = if aims > 0.0 { LONG } else { since * 42_000.0 };
                let (at, large) = gloom.shade.unwrap_or_default();
                paint.flood = Flood {
                    from: MOUTH.extend(WIDE),
                    way: way.extend(WIDER),
                    shade: at.extend(large),
                    now: Vec4::new(strong, reach, since, if aims > 0.0 { 0.0 } else { 1.0 }),
                };
            }
        }
    }
}

/// Where a piece of a wreck has got to: away from the cannon, and out to all sides.
fn thrown(wreck: usize, index: usize, from: &Transform, t: f32) -> Transform {
    let mut dice = Dice((wreck * 31 + index * 7 + 5) as u32);
    let own = Vec3::new(dice.spread(1.0), dice.spread(0.35), dice.spread(0.6)) * 78.0;
    let from_there = (from.translation - MOUTH).normalize_or(Vec3::Z);
    let out = (from.rotation * own).normalize_or(Vec3::Y);
    let push = from_there * dice.range(16.0, 46.0) + out * dice.range(10.0, 34.0);
    // It goes with a jolt, and then slower.
    let gone = push * (t * 0.75 + 1.5 * (1.0 - (-t * 1.6).exp()));
    let spin = Quat::from_scaled_axis(dice.ball() * dice.range(0.12, 0.5) * t);
    // It gets smaller at the end, when nobody looks any more.
    let size = dice.range(0.7, 1.25) * ((FLY - t) / 3.0).clamp(0.0, 1.0);
    Transform {
        translation: from.translation + from.rotation * own + gone,
        rotation: spin * from.rotation * any_turn(&mut dice),
        scale: Vec3::splat(size),
    }
}

fn burn_away(
    gloom: Res<Gloom>,
    lit: Res<Lit>,
    mut wrecks: Query<(&Wreck, &mut Visibility), Without<Chunk>>,
    mut chunks: Query<(&Chunk, &mut Transform, &mut Visibility), Without<Wreck>>,
) {
    let gone = |wreck: usize| gloom.gone.get(wreck).copied().flatten();
    for (wreck, mut visibility) in &mut wrecks {
        visibility.set_if_neq(if gone(wreck.0).is_some() { Visibility::Hidden } else { Visibility::Inherited });
    }
    // The first that went has the first set of pieces, and so on round.
    let mut order: Vec<(f32, usize)> = (0..gloom.gone.len()).filter_map(|wreck| Some((gone(wreck)?, wreck))).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (chunk, mut place, mut visibility) in &mut chunks {
        let last = (0..order.len()).rev().find(|turn| turn % SETS == chunk.set).map(|turn| order[turn]);
        let flies = last.filter(|(since, wreck)| *since < FLY && *wreck < lit.wrecks.len());
        visibility.set_if_neq(if flies.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((since, wreck)) = flies {
            *place = thrown(wreck, chunk.index, &lit.wrecks[wreck], since);
        }
    }
}

/// Where half of a ship has got to, so many seconds after it was cut, as seen from its middle. Its bow points to +x.
fn parted(front: bool, size: f32, cut: Option<f32>) -> Transform {
    let Some(t) = cut else { return Transform::IDENTITY };
    let way = if front { 1.0 } else { -1.0 };
    let slow = t * t / (t + 1.6);
    let turn = Quat::from_scaled_axis(Vec3::new(0.02 * way, 0.012, -0.075 * way) * slow);
    Transform::from_translation(Vec3::new(way * 13.0, -4.0, way * 3.0) * slow * size.sqrt()).with_rotation(turn)
}

fn sail(gloom: Res<Gloom>, mut halves: Query<(&Living, &mut Transform, &mut Visibility)>) {
    for (Living(ship, front), mut place, mut visibility) in &mut halves {
        let ship = gloom.ships.get(*ship);
        visibility.set_if_neq(if ship.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(ship) = ship {
            let stand = Transform::from_translation(ship.at).with_scale(Vec3::splat(ship.size));
            place.set_if_neq(stand * scaled(parted(*front, ship.size, ship.cut), ship.size));
        }
    }
}

/// What is moved in metres, for what is made larger afterwards.
fn scaled(at: Transform, size: f32) -> Transform {
    Transform { translation: at.translation / size, ..at }
}

/// How large the three are that lead the way in, how fast they are, and for how long after the shot they are seen.
const SMALL: f32 = 0.2;
const FAST: f32 = 62.0;
const LEAD: f32 = 40.0;

/// Three small ships go ahead of the player until the first shot. The one in front is cut apart by it, and the others turn
/// away.
fn lead(gloom: Res<Gloom>, mut halves: Query<(&Leads, &mut Transform, &mut Visibility)>) {
    let t = gloom.escort;
    for (Leads(ship, front), mut place, mut visibility) in &mut halves {
        let seen = t < LEAD && !gloom.gone.is_empty();
        visibility.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
        if !seen {
            continue;
        }
        let home = Vec3::new(330.0, LEVEL + 250.0, 3_300.0);
        let off = [Vec3::ZERO, Vec3::new(210.0, 40.0, 190.0), Vec3::new(-190.0, 90.0, 240.0)][*ship];
        // They fly toward -z.
        let ahead = Quat::from_rotation_y(FRAC_PI_2);
        let stand = if *ship == 0 {
            let on = if t < 0.0 { t * FAST } else { FAST * 0.35 * (1.0 - (-t * 0.6).exp()) };
            let half = parted(*front, 0.5, (t > 0.0).then_some(t * 4.0));
            Transform::from_translation(home + Vec3::NEG_Z * on).with_rotation(ahead).with_scale(Vec3::splat(SMALL))
                * scaled(half, SMALL)
        } else {
            // Up and away, with all they have.
            let side = if *ship == 1 { 1.0 } else { -1.0 };
            let late = (t - 0.5 * *ship as f32).max(0.0);
            let bank = (late / 5.0).min(1.0);
            let turn = Quat::from_rotation_y(-side * 1.9 * bank)
                * ahead
                * Quat::from_rotation_x(side * 0.9 * (bank * 3.1).sin().max(0.0));
            let on = Vec3::NEG_Z * FAST * t.min(3.0);
            let away = Vec3::new(side * 26.0, 7.0, 10.0) * late * late * 0.32;
            Transform::from_translation(home + off + on + away).with_rotation(turn).with_scale(Vec3::splat(SMALL))
        };
        *place = stand;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shot_flares_up_and_fades() {
        let at = |since| Gloom { fired: Some((since, 1.2)), ..default() }.glare();
        assert_eq!(Gloom::default().glare(), 0.0);
        assert!(at(0.5) > 0.8 && at(1.5) < 0.6 && at(2.0) == 0.0);
    }

    #[test]
    fn the_sun_is_behind_the_planet() {
        let off = sun().angle_between(planet());
        assert!(off < PLANET.asin() && off > PLANET.asin() - 0.03 && sun().y > 0.0);
    }

    #[test]
    fn halves_leave_each_other() {
        let gap = |t| parted(true, 1.0, Some(t)).translation.x - parted(false, 1.0, Some(t)).translation.x;
        assert!(gap(0.1) < 1.0 && gap(4.0) > 60.0);
    }
}
