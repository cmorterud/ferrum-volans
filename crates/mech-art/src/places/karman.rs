//! The edge of space over a planet at night, and two mechs that fall through it among the wreckage of a fortress. The
//! simulation says how much of the air burns by now, and everything here follows from that: the sky and the light, the
//! fire round the two, and the wreckage that comes apart and is left behind.
//!
//! It is the last of the sunlight at first. Later there is no light but that of the fire, and after it the day begins.

use super::{
    Backdrop, Picture, Scenery,
    drift::Hulk,
    gravamen::{PlasmaMaterial, comet, put},
    reentry::{WakeMaterial, cowl, pipe},
};
use crate::{fx::Dice, heavens, shadows};
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::MeshTag,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

/// The planet by night, and clouds with a grain for the fire.
pub(super) const PICTURES: [Picture; 2] = super::halyard::PICTURES;

/// Where the sun is as it begins, low over the edge of the planet.
pub fn sun() -> Vec3 {
    let up = Fall::default().sun_is_up();
    toward_the_edge(EVENING, up, 0.0)
}

/// Which way the evening is, and the morning: seen from above, straight over the edge of the planet.
const EVENING: Vec3 = Vec3::new(-0.86, 0.0, -0.51);
const MORNING: Vec3 = Vec3::new(0.42, 0.0, -0.91);

/// The way the air streams past whoever only falls: from ahead and below. It is the same for the fire on the sky.
pub const WIND: Vec3 = Vec3::new(0.15, 0.62, 0.77);

/// Toward the middle of the planet: below, and a little ahead.
fn planet() -> Vec3 {
    Vec3::new(0.03, -0.985, -0.13).normalize()
}

/// The way to a place this many degrees over the edge of the planet, as wide as that looks from so far down.
fn toward_the_edge(side: Vec3, over: f32, low: f32) -> Vec3 {
    let c = planet();
    let out = (side - c * side.dot(c)).normalize();
    let from_middle = wide(low).asin() + over.to_radians();
    c * from_middle.cos() + out * from_middle.sin()
}

/// The sine of half the planet's width, at first and at the end.
const WIDTH: (f32, f32) = (0.98, 0.994);

fn wide(low: f32) -> f32 {
    WIDTH.0 + (WIDTH.1 - WIDTH.0) * low
}

/// How bright the sun is before it goes down, and as the day begins.
const EVENING_SUN: f32 = 22_000.0;
const MORNING_SUN: f32 = 12_000.0;

/// How the fall is going. The game says so in every frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Fall {
    /// Whether anybody falls here.
    pub there: bool,
    /// How much of the air burns, from 0 to 1.
    pub heat: f32,
    /// How much of the fire is over, from 0 to 1, and how much of the morning has come.
    pub over: f32,
    pub morning: f32,
    /// How far down it is, from 0 to 1.
    pub low: f32,
    pub seconds: f32,
    /// Seconds since each of the wrecks broke away, in the order that they are in the arena.
    pub gone: Vec<Option<f32>>,
    /// The middle of each mech, the way the air streams past it, and how much of its fire there is to see.
    pub flyers: [(Vec3, Vec3, f32); 2],
}

impl Fall {
    /// How many degrees over the edge of the planet the sun is. It goes down while the first half lasts.
    fn sun_is_up(&self) -> f32 {
        if self.over > 0.0 { -5.0 + 9.0 * smooth(self.morning) } else { 6.5 - 11.0 * (self.heat / 0.5).min(1.0) }
    }

    /// The way to the sun and how much of its light still comes round the edge, or all of it from where it `stands` if
    /// nobody falls.
    pub fn shines(&self, stands: Vec3) -> (Vec3, f32) {
        if self.there { (self.sun(), 0.6 * smooth((self.sun_is_up() + 1.0) / 3.0)) } else { (stands, 1.0) }
    }

    fn sun(&self) -> Vec3 {
        toward_the_edge(if self.over > 0.0 { MORNING } else { EVENING }, self.sun_is_up(), self.low)
    }
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The color of the fire, as in karman.wesl.
pub fn flame(heat: f32) -> Vec3 {
    let part = |from: f32, to: f32| smooth((heat - from) / (to - from));
    let first = Vec3::new(0.2, 0.22, 1.0).lerp(Vec3::new(0.9, 0.2, 0.75), part(0.16, 0.46));
    let then = first.lerp(Vec3::new(1.0, 0.33, 0.08), part(0.44, 0.72));
    then.lerp(Vec3::new(1.0, 0.41, 0.09), part(0.78, 1.0))
}

/// Matches `Fall` in karman.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
struct Falling {
    sun: Vec4,
    planet: Vec4,
    wind: Vec4,
    air: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FallMaterial {
    #[uniform(0)]
    fall: Falling,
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

impl Material for FallMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/karman.wesl".into()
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

/// A wreck among the two, or one far off that nobody gets to, and the fire round it. `home` is where it is until it
/// breaks away.
#[derive(Component, Clone, Copy)]
pub(crate) struct Wreck {
    index: Option<usize>,
    home: Transform,
    /// How far it turns in a second, and how far it is left behind.
    spin: Vec3,
    drifts: Vec3,
    /// How much of the air burns round it, and how far it reaches from its middle.
    share: f32,
    reach: f32,
}

/// The fire of a wreck, which streams with the wind however that turns.
#[derive(Component)]
pub(crate) struct Burns;

/// Something small that burns up far off: where it was at first, how fast it goes by, and how large it is.
#[derive(Component, Clone, Copy)]
pub(crate) struct Spark {
    at: Vec3,
    fast: f32,
    wide: f32,
    /// How much of the air burns when it is first seen.
    from: f32,
}

/// The fire round each mech, a close and a wide one, and the one that streams past the eye.
#[derive(Component, Clone, Copy)]
pub(crate) enum Near {
    Mech { which: usize, wide: bool },
    Eye,
}

/// What comes from the sun, and what from the fire below.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum Light {
    Sun,
    Fire,
    /// So little that nothing is ever quite black: the moon at first.
    Moon,
}

/// What changes as they fall: the sky, and the paints of the fire near by.
#[derive(Resource)]
struct Paints {
    sky: Handle<FallMaterial>,
    close: [Handle<WakeMaterial>; 3],
    wrecks: Handle<WakeMaterial>,
    /// The heat that those have the color of.
    dyed: f32,
}

pub(crate) fn materials(app: &mut App) {
    app.add_plugins(MaterialPlugin::<FallMaterial>::default())
        .init_resource::<Fall>()
        .add_systems(Update, (fall, light, leave, burn_up).run_if(resource_exists::<Paints>))
        // After the mechs and the camera have moved, or it would trail behind them.
        .add_systems(PostUpdate, stream.before(TransformSystems::Propagate).run_if(resource_exists::<Paints>));
}

/// Large pieces of the fortress that fall far off: how far away and how large they look, and how much burns round them.
const FAR: [(&str, Vec3, Vec3, f32); 5] = [
    ("shank", Vec3::new(-2_700.0, 520.0, -3_900.0), Vec3::new(0.7, 2.1, 0.5), 1.0),
    ("arch", Vec3::new(2_500.0, -240.0, -3_100.0), Vec3::new(0.5, 0.4, -0.7), 0.9),
    ("rampart", Vec3::new(1_500.0, 1_350.0, 3_500.0), Vec3::new(1.2, 0.3, 0.9), 0.9),
    ("wing_out", Vec3::new(-3_100.0, -500.0, 1_900.0), Vec3::new(-0.4, 1.2, 0.6), 0.8),
    ("brow", Vec3::new(4_300.0, 1_100.0, -900.0), Vec3::new(0.2, 2.6, 1.4), 1.0),
];
/// How many small ones there are.
const SPARKS: usize = 54;
/// Seconds after which a wreck that broke away isn't drawn any more.
const LOST: f32 = 20.0;

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &super::Arena) -> Backdrop {
    let clouds = scenery.workshop.models.textures.own("descent.jpg");
    let wind = WIND.normalize();
    let sky = scenery.fall.add(FallMaterial {
        fall: Falling { sun: sun().extend(1.0), planet: planet().extend(WIDTH.0), wind: wind.extend(0.0), air: Vec4::ZERO },
        stars: scenery.sky.stars(),
        land: scenery.workshop.models.textures.own("night.jpg"),
        clouds: clouds.clone(),
    });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky.clone());
    lights(commands, parent);

    let mut wake = |wake: [Vec4; 4]| scenery.wakes.add(WakeMaterial { wake, threads: clouds.clone() });
    let dark = Vec3::ZERO;
    let close = [
        wake([dark.extend(2.8), dark.extend(16.0), Vec4::new(1.0, 0.35, 2.2, 0.52), Vec4::new(0.3, 1.0, 0.0, 0.14)]),
        wake([dark.extend(1.5), dark.extend(22.0), Vec4::new(1.0, 0.45, 1.8, 0.68), Vec4::new(0.1, 1.0, 0.0, 0.14)]),
        wake([dark.extend(0.0), dark.extend(3.0), Vec4::new(2.0, 0.4, 2.6, 0.78), Vec4::new(0.0, 0.0, 0.3, 0.0)]),
    ];
    let wrecks = wake([dark.extend(0.2), dark.extend(170.0), Vec4::new(2.0, 0.6, 1.1, 0.6), Vec4::new(0.35, 0.6, 0.0, 0.3)]);
    let mut spawn = |commands: &mut Commands, mesh: Mesh, paint: &Handle<WakeMaterial>, at: Transform, more: (Near,)| {
        commands.spawn((
            more,
            Mesh3d(scenery.workshop.meshes.add(mesh)),
            MeshMaterial3d(paint.clone()),
            MeshTag::new(0),
            at,
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    };
    for which in 0..2 {
        spawn(commands, cowl(9.0), &close[0], Transform::default(), (Near::Mech { which, wide: false },));
        spawn(commands, cowl(17.0), &close[1], Transform::default(), (Near::Mech { which, wide: true },));
    }
    spawn(commands, pipe(9.0, 15.0), &close[2], Transform::default(), (Near::Eye,));

    let fire = scenery.workshop.meshes.add(cowl(5.0));
    let mut dice = Dice(71);
    let wreck = |scenery: &mut Scenery, commands: &mut Commands, name: &str, wreck: Wreck| {
        put(scenery, commands, parent, name, wreck.home, |piece| {
            piece.insert(wreck);
        });
        // What streams off it is as wide as it is across the wind, more or less.
        let at = wreck.home.translation;
        commands.spawn((
            wreck,
            Burns,
            Mesh3d(fire.clone()),
            MeshMaterial3d(wrecks.clone()),
            MeshTag::new(0),
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, wind))
                .with_scale(Vec3::splat(wreck.reach)),
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    };
    for (index, Hulk { name, at }) in arena.hulks.iter().enumerate() {
        let drifts = wind * dice.range(26.0, 44.0) + dice.ball() * 26.0;
        let one = Wreck { index: Some(index), home: *at, spin: dice.ball() * 0.5, drifts, share: 0.75, reach: across(name) };
        wreck(scenery, commands, name, one);
    }
    for (name, at, turn, share) in FAR {
        let turn = Quat::from_euler(EulerRot::YXZ, turn.y, turn.x, turn.z);
        let home = Transform::from_translation(MIDDLE + at).with_rotation(turn);
        let one = Wreck {
            index: None,
            home,
            spin: dice.ball() * 0.018,
            drifts: wind * dice.range(2.0, 7.0),
            share,
            reach: across(name),
        };
        wreck(scenery, commands, name, one);
    }

    let trail = scenery.plasma.add(PlasmaMaterial {
        plasma: [Vec4::new(5.0, 3.2, 2.0, 0.0), Vec4::new(1.5, 0.4, 0.2, 60.0), Vec4::new(2.0, 0.5, 1.8, 1.3)],
        threads: clouds.clone(),
    });
    let tail = scenery.workshop.meshes.add(comet());
    for index in 0..SPARKS {
        // All round, none of them in the way of anybody.
        let way = dice.ball().normalize_or(Vec3::X);
        let off = way * dice.range(1_500.0, 6_500.0);
        let from = if index % 5 == 0 { 0.0 } else { 0.05 + 0.6 * dice.unit() };
        let spark = Spark { at: off, fast: dice.range(25.0, 190.0), wide: 4.0 + 17.0 * dice.unit().powi(4), from };
        commands.spawn((
            spark,
            Mesh3d(tail.clone()),
            MeshMaterial3d(trail.clone()),
            MeshTag::new(0),
            Transform::from_translation(MIDDLE + off).with_rotation(Quat::from_rotation_arc(Vec3::Z, wind)),
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    }
    commands.insert_resource(Paints { sky, close, wrecks, dyed: -1.0 });

    let probe = heavens::probe(|way| {
        let down = way.dot(planet());
        let edge = (1.0 - (down - 0.3).abs() * 5.0).max(0.0) * (0.3 + 0.7 * way.dot(sun())).max(0.0);
        let dusk = Vec3::new(0.5, 0.42, 0.52) * edge;
        let ground = Vec3::new(0.03, 0.042, 0.07) * ((down - 0.3) / 0.5).clamp(0.0, 1.0);
        // Where the fire will come from, so that steel has something in it to throw back.
        let fire = Vec3::new(0.34, 0.15, 0.1) * way.dot(-WIND.normalize()).max(0.0).powi(3);
        Vec3::splat(0.018) + ground + dusk + fire
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 6_500.0, ..default() },
        haze: Some(haze(0.0)),
    }
}

/// The middle of play, as in crates/mech-sim/src/places/karman.rs.
const MIDDLE: Vec3 = Vec3::new(0.0, 1_200.0, 0.0);

/// Half as wide as a section is across the wind, about.
fn across(name: &str) -> f32 {
    match name {
        "tusk" => 150.0,
        "lock_a" | "lock_b" | "lock_c" => 170.0,
        "picket" => 26.0,
        "collar" => 210.0,
        "rampart" => 520.0,
        "wing_out" => 420.0,
        _ => 640.0,
    }
}

/// The air, by how much of it burns. What is far off goes into it.
fn haze(heat: f32) -> DistanceFog {
    let color = Vec3::new(0.012, 0.02, 0.04).lerp(flame((heat - 0.1).max(0.0)) * 0.34, heat);
    DistanceFog {
        color: Color::linear_rgb(color.x, color.y, color.z),
        directional_light_color: Color::linear_rgb(0.1, 0.06, 0.04),
        directional_light_exponent: 7.0,
        falloff: FogFalloff::Exponential { density: 0.000_03 + 0.000_22 * heat * heat },
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        Light::Sun,
        DirectionalLight { illuminance: EVENING_SUN, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1_500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    for (light, from) in [(Light::Fire, -WIND), (Light::Moon, Vec3::new(0.55, 0.5, 0.67))] {
        commands.spawn((
            light,
            DirectionalLight { illuminance: 0.0, ..default() },
            Transform::default().looking_to(-from.normalize(), Vec3::Y),
            ChildOf(parent),
        ));
    }
}

// As they fall -----------------------------------------------------------------------------------

/// The sky and the air.
fn fall(
    fall: Res<Fall>,
    mut paints: ResMut<Paints>,
    mut skies: ResMut<Assets<FallMaterial>>,
    mut wakes: ResMut<Assets<WakeMaterial>>,
    mut views: Query<&mut DistanceFog, crate::voyage::Main>,
) {
    if !fall.there {
        return;
    }
    if let Some(mut sky) = skies.get_mut(&paints.sky) {
        // No light comes round the edge once it is well down.
        let there = smooth((fall.sun_is_up() + 9.0) / 5.0);
        sky.fall = Falling {
            sun: fall.sun().extend(there),
            planet: planet().extend(wide(fall.low)),
            wind: WIND.normalize().extend(fall.heat),
            air: Vec4::new(fall.low, fall.over, fall.seconds, 0.0),
        };
    }
    for mut fog in &mut views {
        *fog = haze(fall.heat);
    }
    // The fires near by have the color of the one on the sky. No need for that in every frame.
    if (paints.dyed - fall.heat).abs() < 0.006 {
        return;
    }
    paints.dyed = fall.heat;
    let (hot, thin) = (flame((fall.heat + 0.24).min(1.0)) + Vec3::splat(0.14), flame(fall.heat));
    let handles = paints.close.iter().chain([&paints.wrecks]);
    for (handle, (inner, outer)) in handles.zip([(2.7, 0.9), (2.3, 0.75), (2.4, 0.7), (2.4, 0.85)]) {
        if let Some(mut paint) = wakes.get_mut(handle) {
            paint.wake[0] = (hot * inner).extend(paint.wake[0].w);
            paint.wake[1] = (thin * outer).extend(paint.wake[1].w);
        }
    }
}

/// The sun goes down, and what light there is comes from the fire, until the next day.
fn light(fall: Res<Fall>, time: Res<Time>, mut lights: Query<(&Light, &mut DirectionalLight, &mut Transform)>) {
    if !fall.there {
        return;
    }
    let up = fall.sun_is_up();
    for (light, mut shine, mut place) in &mut lights {
        match light {
            Light::Sun => {
                let most = if fall.over > 0.0 { MORNING_SUN } else { EVENING_SUN };
                let high = smooth((up + 1.0) / 5.0);
                shine.illuminance = most * high;
                let color = Vec3::new(1.0, 0.46, 0.2).lerp(Vec3::new(1.0, 0.9, 0.78), high);
                shine.color = Color::linear_rgb(color.x, color.y, color.z);
                // A light that gives none is left out, shadows and all.
                shine.shadow_maps_enabled = high > 0.0;
                place.set_if_neq(Transform::default().looking_to(-fall.sun(), Vec3::Y));
            }
            Light::Fire => {
                let t = time.elapsed_secs();
                let flicker = 0.9 + 0.06 * (t * 13.0).sin() + 0.05 * (t * 31.0 + 1.0).sin();
                let color = flame(fall.heat) + Vec3::splat(0.12);
                shine.color = Color::linear_rgb(color.x, color.y, color.z);
                shine.illuminance = 15_000.0 * fall.heat.powf(1.4) * flicker;
            }
            Light::Moon => {
                shine.color = Color::srgb(0.56, 0.7, 1.0);
                // It gives way to the fire, which has more to show.
                shine.illuminance = 4_600.0 - 2_600.0 * smooth(fall.heat / 0.6);
            }
        }
    }
}

/// Where a wreck is, so many seconds after it broke away, or while it only turns.
fn left_behind(wreck: &Wreck, gone: Option<f32>, seconds: f32) -> Transform {
    let (t, turned) = match (wreck.index, gone) {
        (None, _) => (seconds, seconds),
        (Some(_), Some(t)) => (t, t),
        (Some(_), None) => return wreck.home,
    };
    let fast = if wreck.index.is_some() { t * (t / (t + 0.8)) * (1.0 + 0.55 * t) } else { t };
    let turn = Quat::from_scaled_axis(wreck.spin * turned * if wreck.index.is_some() { t / (t + 1.0) } else { 1.0 });
    Transform { translation: wreck.home.translation + wreck.drifts * fast, rotation: turn * wreck.home.rotation, ..wreck.home }
}

/// Moves the wreckage, and says how much burns round it.
fn leave(
    fall: Res<Fall>,
    views: Query<&Transform, (crate::voyage::Main, Without<Wreck>)>,
    mut wrecks: Query<(&Wreck, Has<Burns>, Option<&mut MeshTag>, &mut Transform, &mut Visibility)>,
) {
    if !fall.there {
        return;
    }
    let eye = views.iter().next().map(|view| view.translation);
    for (wreck, burns, tag, mut place, mut visibility) in &mut wrecks {
        let gone = wreck.index.and_then(|index| fall.gone.get(index).copied().flatten());
        let lost = gone.is_some_and(|gone| gone > LOST) || fall.over > 0.6;
        let at = left_behind(wreck, gone, fall.seconds);
        // What is swept past the eye would be all that there is to see, or be seen from the inside.
        let in_the_way =
            gone.is_some_and(|gone| gone > 0.4) && eye.is_some_and(|eye| eye.distance(at.translation) < wreck.reach + 30.0);
        let mut shows = !lost && !in_the_way;
        if burns {
            place.set_if_neq(place.with_translation(at.translation));
            // It flares up as it goes, and then burns away.
            let flares = gone.map_or(0.0, |gone| (gone * 1.6).min(1.0) * (1.0 - gone / LOST).max(0.0));
            let strong = (wreck.share * smooth((fall.heat - 0.12) / 0.55)).max(flares * 0.9) * (1.0 - fall.over);
            shows &= strong > 0.05;
            if let Some(mut tag) = tag {
                tag.set_if_neq(MeshTag::new((strong.clamp(0.0, 1.0) * 1_023.0) as u32));
            }
        } else {
            place.set_if_neq(at);
        }
        visibility.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// All that burns up far off. Each goes by, and comes again from below.
fn burn_up(fall: Res<Fall>, mut sparks: Query<(&Spark, &mut Transform, &mut MeshTag, &mut Visibility)>) {
    /// So far it goes from one end to the other.
    const LONG: f32 = 9_000.0;
    if !fall.there {
        return;
    }
    let wind = WIND.normalize();
    for (spark, mut place, mut tag, mut visibility) in &mut sparks {
        let along = spark.at.dot(wind) + fall.seconds * spark.fast;
        let turn = ((along + LONG / 2.0) / LONG).rem_euclid(1.0);
        let at = spark.at - wind * spark.at.dot(wind) + wind * (turn - 0.5) * LONG;
        // Not through where the two are, and gone at both ends.
        let near = smooth((at.length() - 700.0) / 500.0);
        let ends = smooth(turn * 7.0) * smooth((1.0 - turn) * 7.0);
        let strong = near * ends * smooth((fall.heat - spark.from + 0.04) / 0.08) * (1.0 - smooth(fall.over * 2.0));
        place.translation = MIDDLE + at;
        place.scale = Vec3::new(spark.wide, spark.wide, spark.wide * (1.5 + 2.5 * fall.heat));
        tag.set_if_neq(MeshTag::new((strong * 0.8 * 1_023.0) as u32));
        visibility.set_if_neq(if strong > 0.01 { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Keeps the fire on the mechs and on the eye.
fn stream(
    fall: Res<Fall>,
    views: Query<&Transform, (crate::voyage::Main, Without<Near>)>,
    mut fires: Query<(&Near, &mut Transform, &mut MeshTag, &mut Visibility)>,
) {
    for (near, mut place, mut tag, mut visibility) in &mut fires {
        let heat = if fall.there { smooth((fall.heat - 0.08) / 0.85) } else { 0.0 };
        let strong = match *near {
            Near::Mech { which, wide } => {
                let (at, wind, share) = fall.flyers[which];
                place.translation = at;
                place.rotation = Quat::from_rotation_arc(Vec3::Z, wind.normalize_or(Vec3::Z));
                // It gets longer as well as brighter, and never so bright that an arm is lost in it.
                let long = 0.55 + 0.75 * fall.heat;
                place.scale = if wide { Vec3::new(12.0, 14.0, 12.0 * long) } else { Vec3::new(8.0, 10.5, 9.0 * long) };
                share * heat * if wide { 0.5 } else { 0.62 }
            }
            Near::Eye => {
                let Some(view) = views.iter().next() else { continue };
                place.translation = view.translation;
                place.rotation = Quat::from_rotation_arc(Vec3::Z, WIND.normalize());
                place.scale = Vec3::splat(13.0);
                0.34 * heat * heat
            }
        };
        tag.set_if_neq(MeshTag::new((strong.clamp(0.0, 1.0) * 1_023.0) as u32));
        visibility.set_if_neq(if strong > 0.02 { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sun_goes_down_while_there_are_guns_and_comes_up_when_it_is_over() {
        let up = |heat, over, morning| Fall { heat, over, morning, ..default() }.sun_is_up();
        assert!(up(0.0, 0.0, 0.0) > 5.0 && up(0.5, 0.0, 0.0) < -3.0 && up(1.0, 0.0, 0.0) < -3.0);
        assert!(up(0.0, 1.0, 0.0) < -3.0 && up(0.0, 1.0, 1.0) > 3.0);
        // It is over the edge of the planet, and so is what it lights.
        let evening = Fall::default();
        assert!(evening.sun().dot(planet()) < (1.0 - WIDTH.0 * WIDTH.0).sqrt());
    }

    #[test]
    fn a_wreck_only_leaves_when_it_is_told_to() {
        let home = Transform::from_xyz(100.0, 1_200.0, -40.0);
        let wreck = Wreck { index: Some(0), home, spin: Vec3::X, drifts: WIND * 30.0, share: 1.0, reach: 50.0 };
        assert_eq!(left_behind(&wreck, None, 80.0), home);
        assert_eq!(left_behind(&wreck, Some(0.0), 80.0).translation, home.translation);
        let far = |seconds| left_behind(&wreck, Some(seconds), 80.0).translation.distance(home.translation);
        assert!(far(1.0) > 10.0 && far(3.0) > 100.0 && far(10.0) > 1_500.0, "{} {} {}", far(1.0), far(3.0), far(10.0));
    }

    #[test]
    fn the_fire_goes_from_blue_to_gold() {
        let (first, last) = (flame(0.05), flame(1.0));
        assert!(first.z > first.x * 2.0 && last.x > last.z * 2.0);
        // Always at most as bright as this, or it would drown what is in front of it.
        assert!((0..=20).all(|step| flame(step as f32 / 20.0).max_element() <= 1.0));
    }
}
