//! A garrison on a plain in winter, before sunrise, and all of the way down to it from orbit: the edge of Earth, the
//! clouds, and the hundreds of burning shells that fall beside the player's. The simulation says how high the player is
//! and what has happened, and everything here follows from that.
//!
//! Heights are as the simulation has them up to the clouds. Over those a metre stands for more and more, so that ten
//! of its kilometres begin in space.

use super::{
    Backdrop, Block, Picture, Scenery,
    cape::stand,
    fireball::{self, Shape, swells},
    gravamen::{self, PlasmaMaterial, comet, jet, put, tube},
    reentry::{self, WakeMaterial},
};
use crate::{
    fx::Dice,
    glacier::ridges,
    heavens, shadows,
    surfaces::{self, Kind, Textures, lit, surface, works},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshTag, PrimitiveTopology},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// What fire is made of, softer clouds, and what the ground is paved with.
pub(super) const PICTURES: [Picture; 5] = [
    ("descent.jpg", Kind::Numbers),
    ("clouds.png", Kind::Numbers),
    ("stone_color.png", Kind::Color),
    ("stone_orm.png", Kind::Numbers),
    ("stone_normal.png", Kind::Numbers),
];

/// How high the clouds are, in metres, as in plunge.wesl.
pub const CLOUDS: f32 = 3_200.0;
/// How far up and down from there they are thick.
const THICK: f32 = 620.0;
/// The wall round the base, as in crates/mech-sim/src/places/cantonment.rs: how far its long sides are from the
/// middle, and where its front and its back are.
const WALL: (f32, f32, f32) = (760.0, -860.0, 800.0);
/// Where the carrier stands.
const PAD: Vec3 = Vec3::new(0.0, 0.0, -520.0);

/// Where the day will come from: behind the carrier and the gate, a little to the right.
const DAWN: f32 = 0.42;

/// Toward the sun as it is seen, for so much of the day. It is still under the edge of Earth from down here.
fn seen_sun(day: f32) -> Vec3 {
    let high = (-5.2 + 5.6 * day).to_radians();
    Vec3::new(DAWN.sin() * high.cos(), high.sin(), -DAWN.cos() * high.cos())
}

/// Where the light comes from down there, which is the brightest part of the sky.
pub fn sun() -> Vec3 {
    (seen_sun(0.0).with_y(0.0).normalize() + Vec3::Y * 0.55).normalize()
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How many kilometres up the sky looks from here.
fn kilometres(height: f32) -> f32 {
    let over = ((height - CLOUDS) / 1_000.0).max(0.0);
    height.clamp(0.0, CLOUDS) / 1_000.0 + over + 172.0 * (over / 6.4).powf(2.4)
}

/// How thick the cloud is at this height, from 0 to 1.
fn cloud(height: f32) -> f32 {
    let off = (height - CLOUDS).abs() / THICK;
    (1.0 - off * off).max(0.0).powf(0.7)
}

/// What is left of a shell once whoever was in it is out.
#[derive(Clone, Copy, Debug)]
pub struct Burst {
    /// Seconds since then.
    pub seconds: f32,
    /// Where the shell was, how it was turned, and where its nose is now, if that hasn't struck the ground yet.
    pub from: Transform,
    pub nose: Option<Vec3>,
}

/// How the drop is going. The game says so in every frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Plunge {
    /// Metres over the ground.
    pub height: f32,
    /// Seconds since it began.
    pub clock: f32,
    /// The shell that the player is still in.
    pub shell: Option<Transform>,
    pub burst: Option<Burst>,
    /// How hard the air burns round it, from 0 to 1.
    pub burn: f32,
    /// How far the carrier is from where it stood, and how hard its engines burn.
    pub carrier: Transform,
    pub engines: f32,
    /// Which of its engines still work: front right, front left, back right, back left.
    pub lifters: [bool; 4],
    /// Seconds since it came down.
    pub crashed: Option<f32>,
    /// Seconds since the alarm went on.
    pub alarm: Option<f32>,
    /// How much of the day has come, from 0 to 1.
    pub day: f32,
    /// Pieces of other shells on their way past, and shells that friends come down in.
    pub wrecks: Vec<Transform>,
    pub friends: Vec<Vec3>,
    /// Shells that go off in the clouds, as the shader takes them.
    pub flashes: [Vec4; 4],
}

pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    Some(match name {
        "camp" => works(t, Vec3::new(0.3, 0.315, 0.3), 0.82, 0.1),
        "camp_dark" => works(t, Vec3::new(0.105, 0.115, 0.125), 0.78, 0.25),
        "camp_trim" => works(t, Vec3::new(0.52, 0.29, 0.055), 0.7, 0.2),
        "camp_lit" => lit(Vec3::new(8.0, 4.7, 1.9)),
        "camp_floor" => surface(&t.own_set("stone"), Vec3::new(0.17, 0.18, 0.2), 0.8, 0.0),
        "camp_line" => works(t, Vec3::new(0.62, 0.6, 0.52), 0.8, 0.0),
        "haul" => works(t, Vec3::new(0.17, 0.225, 0.29), 0.55, 0.4),
        "haul_dark" => works(t, Vec3::new(0.055, 0.066, 0.084), 0.62, 0.5),
        "haul_band" => works(t, Vec3::new(0.58, 0.55, 0.47), 0.6, 0.15),
        "shell" => works(t, Vec3::new(0.2, 0.17, 0.155), 0.8, 0.25),
        "shell_dark" => works(t, Vec3::new(0.05, 0.05, 0.056), 0.7, 0.4),
        "shell_hot" => lit(Vec3::new(9.0, 2.3, 0.4)),
        _ => return gravamen::paint(name, t),
    })
}

/// Matches `Plunge` in plunge.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
struct Air {
    sun: Vec4,
    air: Vec4,
    flashes: [Vec4; 4],
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct PlungeMaterial {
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

impl Material for PlungeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/plunge.wesl".into()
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

/// What moves here.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(crate) enum Part {
    /// All that is on the ground, which can't be seen through the clouds.
    Ground,
    Carrier,
    /// One of its engines, whole or not.
    Lifter {
        which: usize,
        whole: bool,
    },
    /// The fire under one.
    Thrust {
        which: usize,
        core: bool,
    },
    Dish,
    /// The player's shell, and then its three sides, its stern and its nose.
    Petal(usize),
    Cap,
    Nose,
    /// The air that burns round it.
    Cowl {
        wide: bool,
    },
    Wreck(usize),
    Friend(usize),
    FriendFire(usize),
    /// One of the many that fall everywhere, and its tail.
    Far(usize),
    Tail(usize),
    Ship(usize),
}

#[derive(Component, Clone, Copy)]
pub(crate) enum Light {
    Dawn,
    Sky,
    /// Turns once the alarm is on.
    Alarm(usize),
}

/// How many others fall, how long each takes to come round again, in seconds, and how fast they are.
pub const FALLERS: usize = 400;
const ROUND: f32 = 64.0;
const FASTER: f32 = 205.0;
/// Ships that fight over where it begins: where each is, how it is turned, and how many times as large as the carrier.
/// The shells come out of the first of them.
pub const SHIPS: [(Vec3, f32, f32); 7] = [
    (Vec3::new(-150.0, 9_780.0, -330.0), 0.5, 1.3),
    (Vec3::new(-1_500.0, 9_300.0, -1_900.0), 0.6, 1.8),
    (Vec3::new(2_300.0, 9_700.0, -2_600.0), 2.5, 1.5),
    (Vec3::new(-3_400.0, 8_700.0, 400.0), 0.2, 2.0),
    (Vec3::new(3_900.0, 9_000.0, 900.0), 3.4, 1.7),
    (Vec3::new(600.0, 8_300.0, -4_600.0), 1.9, 2.4),
    (Vec3::new(-1_200.0, 8_900.0, 3_400.0), 5.0, 1.8),
];
/// Shells of friends, and pieces of others.
const FRIENDS: usize = 6;
const WRECKS: usize = 4;

/// Where one of the many others is after so many seconds, over the ground, and how long ago it struck that, or less
/// than nothing. Each comes round again at another place.
pub fn faller(index: usize, clock: f32) -> (Vec3, f32) {
    /// Seconds that it is on the ground before it begins over again from high up.
    const LIES: f32 = 4.0;
    let round = clock / ROUND + index as f32 / FALLERS as f32;
    let since = round.fract() * ROUND;
    let lies = since < LIES;
    let count = round as u32 + 1 - u32::from(lies);
    let mut dice = Dice((index as u32 * 7_919).wrapping_add(count.wrapping_mul(104_729)).wrapping_add(17));
    let turn = dice.unit() * TAU;
    // Thick near the player, but never so near as to be in the way, and none of them comes down in the base.
    let far = 1_350.0 + 11_500.0 * dice.unit().powf(2.0);
    let at = Vec3::new(turn.sin() * far, 0.0, turn.cos() * far);
    if lies { (at, since) } else { (at + Vec3::Y * (ROUND - since) * FASTER, -1.0) }
}

/// How much of something at this height is seen from that one: nothing through the clouds.
fn seen_from(eye: f32, at: f32) -> f32 {
    let side = |height: f32| ((height - CLOUDS) / 500.0).clamp(-1.0, 1.0);
    let (eye, at) = (side(eye), side(at));
    if eye.abs() < 1.0 {
        (1.0 - (eye - at).abs()).max(0.0)
    } else {
        (1.0 + eye * at).clamp(0.0, 1.0) * at.abs().powi(2) * f32::from(u8::from(eye * at > 0.0))
    }
}

#[derive(Resource)]
struct Falling {
    sky: Handle<PlungeMaterial>,
}

pub(crate) fn materials(app: &mut App) {
    app.add_plugins(MaterialPlugin::<PlungeMaterial>::default())
        .init_resource::<Plunge>()
        .add_systems(Update, (weather, shine, go).run_if(resource_exists::<Falling>));
}

/// The carrier as it comes down: first where its nose digs in, then along it, and then a cloud that goes on up.
const CRASH: Shape = Shape {
    balls: &[
        swells([150.0, 20.0, 0.0], [10.0, 6.0, 4.0], 0.0, 150.0),
        swells([30.0, 40.0, 20.0], [2.0, 12.0, 6.0], 0.16, 210.0),
        swells([-110.0, 40.0, -10.0], [-8.0, 10.0, 0.0], 0.3, 200.0),
        swells([-40.0, 150.0, 0.0], [-2.0, 34.0, -2.0], 0.42, 200.0),
        swells([90.0, 170.0, -30.0], [8.0, 40.0, -6.0], 0.62, 190.0),
        swells([-190.0, 60.0, 30.0], [-16.0, 12.0, 4.0], 0.55, 160.0),
        swells([20.0, 330.0, -20.0], [2.0, 52.0, -4.0], 0.9, 210.0),
        swells([-70.0, 430.0, -40.0], [-5.0, 58.0, -6.0], 1.3, 180.0),
        swells([70.0, 500.0, 0.0], [6.0, 62.0, -2.0], 1.6, 190.0),
    ],
    cools: 0.2,
    grows: 5.0,
    front_tears: (0.5, 0.9),
    tears: (4.0, 10.5),
};

/// What art/blender/cantonment.py calls the model for a block of this size.
pub fn part_name(size: Vec3) -> String {
    format!("camp_{}x{}x{}", size.x.round(), size.z.round(), size.y.round())
}

/// Whether it is drawn with something else: the walls of an open hangar are with its roof, and what lies along the
/// edge is made of pieces of wall.
pub fn has_no_model(size: Vec3) -> bool {
    (size.x.min(size.z) == 12.0 && size.y == 46.0) || is_wall(size) || is_small(size)
}

fn is_wall(size: Vec3) -> bool {
    size.y == 34.0 && size.x.min(size.z) == 24.0
}

/// Lamps, tanks and low walls are put up with everything else that breaks.
fn is_small(size: Vec3) -> bool {
    size.x.max(size.z) <= 42.0 && size.y <= 45.0 && size.y != 24.0
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &super::Arena) -> Backdrop {
    let clouds = scenery.workshop.models.textures.own("descent.jpg");
    let sky = scenery.plunge.add(PlungeMaterial {
        air: Air::default(),
        stars: scenery.sky.stars(),
        land: scenery.sky.globe(),
        clouds: clouds.clone(),
    });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky.clone());
    commands.insert_resource(Falling { sky });
    lights(commands, parent);

    let ground = commands.spawn((Part::Ground, Transform::default(), Visibility::default(), ChildOf(parent))).id();
    base(scenery, commands, ground, &arena.blocks);
    plain(scenery, commands, ground, arena.half);
    let part = |commands: &mut Commands, on: Entity, part: Part, at: Transform| {
        commands.spawn((part, at, Visibility::default(), ChildOf(on))).id()
    };
    let whole = |scenery: &mut Scenery, commands: &mut Commands, on: Entity, name: &str| {
        put(scenery, commands, on, name, Transform::IDENTITY, |_| {});
    };
    for section in &arena.sections {
        if section.name == "carrier" {
            let hull = part(commands, ground, Part::Carrier, Transform::default());
            put(scenery, commands, hull, "carrier", Transform::from_translation(section.at.translation), |_| {});
            for which in 0..4 {
                let at = Transform::from_translation(section.at.translation + lifter(which));
                for (is, name) in [(true, "lifter"), (false, "lifter_broken")] {
                    let engine = part(commands, hull, Part::Lifter { which, whole: is }, at);
                    whole(scenery, commands, engine, name);
                }
                thrust(scenery, commands, hull, which, at.translation, &clouds);
            }
        } else {
            let gate = commands.spawn((Gate, Visibility::default(), Transform::default(), ChildOf(ground))).id();
            put(scenery, commands, gate, section.name, section.at, |_| {});
        }
    }

    for third in 0..3 {
        let petal = part(commands, parent, Part::Petal(third), Transform::default());
        whole(scenery, commands, petal, "shell_petal");
    }
    for (kind, name) in [(Part::Cap, "shell_cap"), (Part::Nose, "shell_nose")] {
        let piece = part(commands, parent, kind, Transform::default());
        whole(scenery, commands, piece, name);
    }
    for index in 0..WRECKS {
        let wreck = part(commands, parent, Part::Wreck(index), Transform::default());
        whole(scenery, commands, wreck, if index % 2 == 0 { "shell_petal" } else { "shell_cap" });
    }
    for index in 0..FRIENDS {
        let friend = part(commands, parent, Part::Friend(index), Transform::default());
        whole(scenery, commands, friend, "shell_far");
    }
    for (index, (at, turn, scale)) in SHIPS.into_iter().enumerate() {
        let place = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(turn)).with_scale(Vec3::splat(scale));
        let ship = part(commands, parent, Part::Ship(index), place);
        put(scenery, commands, ship, "carrier", Transform::from_xyz(0.0, -40.0, 0.0), |piece| {
            piece.insert(NotShadowCaster);
        });
    }
    fallers(scenery, commands, parent, &clouds);
    cowls(scenery, commands, parent, &clouds);
    reentry::raise(scenery, commands, parent, &clouds);
    fireball::raise(scenery, commands, parent, sun(), &CRASH);

    let toward = seen_sun(0.0).with_y(0.0).normalize();
    let probe = heavens::probe(move |way| {
        let glow = way.with_y(0.0).normalize_or_zero().dot(toward).max(0.0).powi(3) * (-way.y.abs() * 4.0).exp();
        let sky = Vec3::new(0.095, 0.14, 0.25) * (1.0 - 0.35 * way.y.max(0.0)) + Vec3::new(0.85, 0.32, 0.16) * glow;
        if way.y < 0.0 { Vec3::new(0.11, 0.13, 0.19) + Vec3::new(0.26, 0.11, 0.06) * glow } else { sky }
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 2_000.0, ..default() },
        haze: Some(haze(&Plunge { height: 20_000.0, ..default() })),
    }
}

/// Where its engines are, from the middle of its pad: as FIXTURES has them in the simulation.
fn lifter(which: usize) -> Vec3 {
    Vec3::new(if which < 2 { 118.0 } else { -104.0 }, 16.0, if which.is_multiple_of(2) { 88.0 } else { -88.0 })
}

/// A leaf of the gate, which is broken by what comes down on it.
#[derive(Component)]
pub(crate) struct Gate;

fn base(scenery: &mut Scenery, commands: &mut Commands, ground: Entity, blocks: &[Block]) {
    for block in blocks {
        let size = block.size();
        if is_wall(size) {
            // Pieces of the same length, as many as it takes.
            let (long, across) = if size.x > size.z { (size.x, 0.0) } else { (size.z, FRAC_PI_2) };
            let count = (long / 83.0).round().max(1.0);
            let middle = ((block.min + block.max) / 2.0).with_y(block.min.y);
            let turn = Quat::from_rotation_y(across);
            for step in 0..count as usize {
                let along = ((step as f32 + 0.5) / count - 0.5) * long;
                let at = Transform::from_translation(middle + turn * Vec3::X * along).with_rotation(turn);
                stand(scenery, commands, ground, "wall", at.with_scale(Vec3::new(long / count / 83.0, 1.0, 1.0)));
            }
            continue;
        }
        if has_no_model(size) {
            continue;
        }
        let mut at = block.stand();
        // What has a front turns it to the middle.
        if size.x == 120.0 {
            at.rotation = Quat::from_rotation_y(if at.translation.x > 0.0 { PI } else { 0.0 });
        }
        if !stand(scenery, commands, ground, &part_name(size), at) {
            warn!("no model for {}. art/blender/cantonment.py makes them.", part_name(size));
        }
        if size.x == 18.0 {
            let dish = commands
                .spawn((
                    Part::Dish,
                    at.with_translation(at.translation.with_y(block.max.y)),
                    Visibility::default(),
                    ChildOf(ground),
                ))
                .id();
            put(scenery, commands, dish, "dish", Transform::IDENTITY, |_| {});
        }
    }
    // What everybody stands on inside the wall, with lines painted on it.
    let floor = scenery.workshop.paint("camp_floor");
    let line = scenery.workshop.paint("camp_line");
    let (wide, front, back) = WALL;
    let slab = scenery.workshop.meshes.add(floor_mesh(&[(Vec2::new(-wide, front), Vec2::new(wide, back))], 0.0));
    let lines = scenery.workshop.meshes.add(floor_mesh(&lines(), 0.06));
    commands.spawn((Mesh3d(slab), MeshMaterial3d(floor), Transform::default(), NotShadowCaster, ChildOf(ground)));
    commands.spawn((Mesh3d(lines), MeshMaterial3d(line), Transform::default(), NotShadowCaster, ChildOf(ground)));
}

/// The lines on the ground: a box for each that is parked, an avenue, and rings round the pad.
fn lines() -> Vec<(Vec2, Vec2)> {
    let mut all = Vec::new();
    let mut line = |a: Vec2, b: Vec2, wide: f32| {
        let half = Vec2::splat(wide / 2.0);
        all.push((a.min(b) - half, a.max(b) + half));
    };
    for z in [236.0, 151.0, 66.0, -60.0] {
        for side in [-1.0, 1.0] {
            for step in 0..6 {
                let x = side * (39.0 + 26.0 * step as f32);
                line(Vec2::new(x, z - 13.0), Vec2::new(x, z + 13.0), 0.9);
            }
            line(Vec2::new(side * 39.0, z + 13.0), Vec2::new(side * 169.0, z + 13.0), 0.9);
        }
    }
    for step in 0..46 {
        let z = 700.0 - 24.0 * step as f32;
        if z > -300.0 {
            line(Vec2::new(0.0, z), Vec2::new(0.0, z - 11.0), 1.3);
        }
    }
    for x in [-23.0, 23.0] {
        line(Vec2::new(x, 760.0), Vec2::new(x, -330.0), 1.0);
    }
    for (x, z, far) in [(0.0, PAD.z, 290.0), (0.0, PAD.z, 284.0)] {
        for side in [-1.0, 1.0] {
            line(Vec2::new(x - far, z + side * far * 0.62), Vec2::new(x + far, z + side * far * 0.62), 1.6);
            line(Vec2::new(x + side * far, z - far * 0.62), Vec2::new(x + side * far, z + far * 0.62), 1.6);
        }
    }
    all
}

/// Flat pieces of ground, whose picture is as large everywhere.
fn floor_mesh(pieces: &[(Vec2, Vec2)], high: f32) -> Mesh {
    /// How many metres its picture covers, and how long the edges are that the light of lamps is worked out between.
    const REPEAT: f32 = 30.0;
    let (mut at, mut uvs, mut index) = (Vec::new(), Vec::new(), Vec::new());
    for (min, max) in pieces {
        let first = at.len() as u32;
        for corner in [Vec2::new(min.x, max.y), *max, Vec2::new(max.x, min.y), *min] {
            at.push(Vec3::new(corner.x, high, corner.y));
            uvs.push(corner / REPEAT);
        }
        index.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
    let count = at.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(index))
        .with_generated_tangents()
        .expect("it has all that this takes")
}

/// Snow to where it meets the sky: level round the wall, then low hills, and mountains far off.
fn plain(scenery: &mut Scenery, commands: &mut Commands, ground: Entity, half: f32) {
    let snow = scenery.frost.add(surfaces::rock(&scenery.workshop.models.textures, &scenery.workshop.scars));
    let mesh = scenery.workshop.later(move || hills(half));
    commands.spawn((Mesh3d(mesh), MeshMaterial3d(snow), NoFrustumCulling, NotShadowCaster, ChildOf(ground)));
}

fn hills(half: f32) -> Mesh {
    const ROUND: usize = 220;
    const OUT: usize = 60;
    let height = |place: Vec2| {
        let away = place.length();
        let outside = smooth((away - half * 1.15) / 1_500.0);
        let low = ridges(place / 1_700.0 + 4.0) * 46.0 + ridges(place / 520.0 + 9.0) * 11.0;
        let peaks = smooth((away - 9_000.0) / 9_000.0) * (260.0 + 1_500.0 * ridges(place / 7_800.0 + 2.0));
        (low + peaks) * outside - (away / 1_000.0).powi(2) * 0.078 - 0.12
    };
    let at = |step: usize, ring: usize| {
        let (sin, cos) = (step as f32 / ROUND as f32 * TAU).sin_cos();
        let square = 1.0 / sin.abs().max(cos.abs());
        let share = ring as f32 / (OUT - 1) as f32;
        // Close under the slab first, and then further and further apart.
        let far = if ring < 4 { 700.0 * ring as f32 / 3.0 } else { 700.0 * 46.0_f32.powf((ring - 3) as f32 / (OUT - 4) as f32) };
        let place = Vec2::new(sin, cos) * (far * square).lerp(far, smooth(share * 3.0));
        Vec3::new(place.x, height(place), place.y)
    };
    let (mut points, mut normals, mut index) = (Vec::new(), Vec::new(), Vec::new());
    for ring in 0..OUT {
        for step in 0..ROUND {
            points.push(at(step, ring));
            let (a, b) = (at(step, ring.saturating_sub(1)), at(step, (ring + 1).min(OUT - 1)));
            let (c, d) = (at((step + ROUND - 1) % ROUND, ring), at((step + 1) % ROUND, ring));
            normals.push(if ring < 4 { Vec3::Y } else { (d - c).cross(a - b).normalize_or(Vec3::Y) });
        }
    }
    for (ring, step) in (0..OUT - 1).flat_map(|ring| (0..ROUND).map(move |step| (ring, step))) {
        let next = (step + 1) % ROUND;
        let [a, b, c, d] = [ring * ROUND + step, ring * ROUND + next, (ring + 1) * ROUND + next, (ring + 1) * ROUND + step];
        index.extend([a, d, c, a, c, b].map(|corner| corner as u32));
    }
    let count = points.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0_f32; 4]; count])
        .with_inserted_indices(Indices::U32(index))
}

/// The lamps of the base. All of them are on, and once the alarm is, the red ones turn.
const LAMPS: [(Vec3, Vec3); 10] = [
    (Vec3::new(-262.0, 44.0, 170.0), Vec3::new(-300.0, 0.0, 170.0)),
    (Vec3::new(262.0, 44.0, 170.0), Vec3::new(300.0, 0.0, 170.0)),
    (Vec3::new(-120.0, 62.0, 320.0), Vec3::new(-90.0, 0.0, 236.0)),
    (Vec3::new(120.0, 62.0, 320.0), Vec3::new(90.0, 0.0, 236.0)),
    (Vec3::new(-150.0, 62.0, 20.0), Vec3::new(-100.0, 0.0, 66.0)),
    (Vec3::new(150.0, 62.0, 20.0), Vec3::new(100.0, 0.0, 66.0)),
    (Vec3::new(-230.0, 90.0, -330.0), Vec3::new(-110.0, 20.0, -480.0)),
    (Vec3::new(230.0, 90.0, -330.0), Vec3::new(130.0, 20.0, -480.0)),
    (Vec3::new(0.0, 70.0, -760.0), Vec3::new(0.0, 0.0, -860.0)),
    (Vec3::new(0.0, 80.0, -300.0), Vec3::new(20.0, 40.0, -480.0)),
];
const ALARMS: [Vec3; 4] = [
    Vec3::new(-215.0, 176.0, -330.0),
    Vec3::new(262.0, 64.0, 170.0),
    Vec3::new(-262.0, 64.0, 170.0),
    Vec3::new(225.0, 132.0, -330.0),
];

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        Light::Dawn,
        DirectionalLight { shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1_500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default(),
        ChildOf(parent),
    ));
    commands.spawn((Light::Sky, DirectionalLight::default(), Transform::default(), ChildOf(parent)));
    for (at, to) in LAMPS {
        commands.spawn((
            SpotLight {
                color: Color::srgb(1.0, 0.74, 0.42),
                intensity: 9.0e8,
                range: 360.0,
                outer_angle: 1.05,
                inner_angle: 0.3,
                ..default()
            },
            Transform::from_translation(at).looking_at(to, Vec3::Z),
            ChildOf(parent),
        ));
    }
    for (index, at) in ALARMS.into_iter().enumerate() {
        commands.spawn((
            Light::Alarm(index),
            SpotLight {
                color: Color::srgb(1.0, 0.09, 0.03),
                intensity: 0.0,
                range: 620.0,
                outer_angle: 0.5,
                inner_angle: 0.12,
                ..default()
            },
            Transform::from_translation(at),
            ChildOf(parent),
        ));
    }
}

/// The air, by how high it is: frost over the plain, then cloud, then none.
fn haze(plunge: &Plunge) -> DistanceFog {
    let cloud = cloud(plunge.height);
    let air = (-kilometres(plunge.height) / 7.0).exp();
    let color = Vec3::new(0.058, 0.076, 0.13).lerp(Vec3::new(0.075, 0.095, 0.15), cloud);
    let sun = Vec3::new(0.42, 0.14, 0.055) * air * (0.8 + plunge.day);
    DistanceFog {
        color: Color::linear_rgb(color.x, color.y, color.z),
        directional_light_color: Color::linear_rgb(sun.x, sun.y, sun.z),
        directional_light_exponent: 7.0,
        falloff: FogFalloff::Exponential { density: 0.000_1 * air + 0.0034 * cloud * cloud },
    }
}

// Fire --------------------------------------------------------------------------------------------

fn flame<M: Material>(commands: &mut Commands, on: Entity, part: Part, mesh: &Handle<Mesh>, paint: &Handle<M>, at: Transform) {
    commands.spawn((
        part,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(paint.clone()),
        MeshTag::new(0),
        at,
        Visibility::Hidden,
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(on),
    ));
}

/// The fire under one of the carrier's engines.
fn thrust(scenery: &mut Scenery, commands: &mut Commands, hull: Entity, which: usize, at: Vec3, clouds: &Handle<Image>) {
    let mesh = scenery.workshop.meshes.add(jet());
    let looks = [
        (true, [Vec3::new(9.0, 8.0, 6.6), Vec3::new(2.6, 1.6, 0.9)], Vec3::new(13.0, 13.0, 95.0)),
        (false, [Vec3::new(3.6, 1.9, 0.8), Vec3::new(1.2, 0.4, 0.1)], Vec3::new(21.0, 21.0, 150.0)),
    ];
    for (core, [hot, thin], size) in looks {
        let plasma = [hot.extend(0.0), thin.extend(40.0), Vec4::new(2.0, 0.5, 3.6, 1.1)];
        let paint = scenery.plasma.add(PlasmaMaterial { plasma, threads: clouds.clone() });
        let down =
            Transform::from_translation(at - Vec3::Y * 2.0).with_rotation(Quat::from_rotation_x(FRAC_PI_2)).with_scale(size);
        flame(commands, hull, Part::Thrust { which, core }, &mesh, &paint, down);
    }
}

/// All the others that fall, each with a tail of fire.
fn fallers(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, clouds: &Handle<Image>) {
    let plasma = [Vec3::new(9.0, 4.6, 1.7).extend(0.0), Vec3::new(2.6, 0.62, 0.12).extend(60.0), Vec4::new(1.0, 1.4, 1.6, 0.8)];
    let paint = scenery.plasma.add(PlasmaMaterial { plasma, threads: clouds.clone() });
    let mesh = scenery.workshop.meshes.add(comet());
    let pieces = scenery.workshop.pieces("shell_far").unwrap_or_default();
    let pieces: Vec<_> = pieces.into_iter().map(|(mesh, slot)| (mesh, scenery.workshop.paint(&slot))).collect();
    for index in 0..FALLERS {
        for (mesh, paint) in &pieces {
            let looks = (Mesh3d(mesh.clone()), MeshMaterial3d(paint.clone()));
            commands.spawn((Part::Far(index), looks, Transform::default(), Visibility::Hidden, NotShadowCaster, ChildOf(parent)));
        }
        flame(commands, parent, Part::Tail(index), &mesh, &paint, Transform::default());
    }
    for index in 0..FRIENDS {
        flame(commands, parent, Part::FriendFire(index), &mesh, &paint, Transform::default());
    }
}

/// The air that burns round the player's shell: a blunt front, and flames past it and far behind.
fn cowls(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, clouds: &Handle<Image>) {
    let rings: Vec<(f32, f32)> = (0..=20)
        .map(|ring| {
            let share = ring as f32 / 20.0;
            let along = share * share * 9.0 - 1.0;
            (along, if along < 0.0 { (1.0 - along * along).max(0.0).sqrt().max(0.03) } else { 1.0 + 0.045 * along })
        })
        .collect();
    let mesh = scenery.workshop.meshes.add(tube(&rings, 32, |turn, along| Vec3::new(turn.cos(), turn.sin(), along)));
    let hot = |rim: f32| Vec3::new(4.2, 1.7, 0.5).extend(rim);
    let thin = |near: f32| Vec3::new(1.3, 0.2, 0.04).extend(near);
    let looks = [
        (false, [hot(2.4), thin(14.0), Vec4::new(1.0, 0.4, 2.4, 0.5), Vec4::new(0.35, 1.0, 0.0, 0.0)]),
        (true, [hot(1.2), thin(20.0), Vec4::new(2.0, 0.5, 1.9, 0.68), Vec4::new(0.1, 1.0, 0.0, 0.0)]),
    ];
    for (wide, wake) in looks {
        let paint = scenery.wakes.add(WakeMaterial { wake, threads: clouds.clone() });
        flame(commands, parent, Part::Cowl { wide }, &mesh, &paint, Transform::default());
    }
}

// On the way down --------------------------------------------------------------------------------

/// The sky, the light and the air.
fn weather(
    plunge: Res<Plunge>,
    falling: Res<Falling>,
    mut skies: ResMut<Assets<PlungeMaterial>>,
    mut suns: Query<(&Light, &mut DirectionalLight, &mut Transform)>,
    mut views: Query<&mut DistanceFog, crate::voyage::Main>,
) {
    let up = smooth((plunge.height - CLOUDS) / 2_600.0);
    let cloud = cloud(plunge.height);
    if let Some(mut sky) = skies.get_mut(&falling.sky) {
        // Whoever stands on the ground isn't quite on it, or it would have no edge.
        sky.air.sun = seen_sun(plunge.day).extend(kilometres(plunge.height) + 0.1);
        let burns = plunge.crashed.map_or(0.0, |since| (since * 2.0).min(1.0) * (0.35 + 0.65 * (-since * 0.25).exp()));
        sky.air.air = Vec4::new(cloud, plunge.day, burns, 0.0);
        sky.air.flashes = plunge.flashes;
    }
    for mut fog in &mut views {
        *fog = haze(&plunge);
    }
    let shade = 1.0 - 0.7 * cloud;
    for (light, mut now, mut place) in &mut suns {
        let (color, strong, from) = match light {
            Light::Dawn => {
                let from = sun().lerp(seen_sun(0.0) + Vec3::Y * 0.12, up);
                let low = Vec3::new(1.0, 0.6, 0.46).lerp(Vec3::new(1.0, 0.56, 0.3), plunge.day);
                (low.lerp(Vec3::new(1.0, 0.9, 0.78), up), (2_300.0 + 4_200.0 * plunge.day + 11_000.0 * up) * shade, from)
            }
            // The night sky, from behind whoever looks at the day.
            Light::Sky => (Vec3::new(0.42, 0.6, 1.0), 1_250.0 + 900.0 * up, Vec3::new(-0.42, 0.75, 0.6)),
            Light::Alarm(_) => continue,
        };
        now.color = Color::linear_rgb(color.x, color.y, color.z);
        now.illuminance = strong;
        *place = Transform::default().looking_to(-from.normalize(), Vec3::Y);
    }
}

/// The red lamps turn as long as anybody has to be woken.
fn shine(plunge: Res<Plunge>, mut lamps: Query<(&Light, &mut SpotLight, &mut Transform)>) {
    let on = plunge.alarm.map_or(0.0, |since| smooth(since / 0.4) * (1.0 - 0.6 * smooth((since - 45.0) / 20.0)));
    for (light, mut lamp, mut place) in &mut lamps {
        let Light::Alarm(index) = light else { continue };
        lamp.intensity = 1.5e9 * on;
        place.rotation = Quat::from_rotation_y(plunge.clock * 3.1 + *index as f32 * 1.4) * Quat::from_rotation_x(-0.32);
    }
}

/// Everything that moves.
fn go(
    time: Res<Time>,
    plunge: Res<Plunge>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility, Option<&mut MeshTag>)>,
    mut gates: Query<&mut Visibility, (With<Gate>, Without<Part>)>,
) {
    let clock = plunge.clock;
    for mut gate in &mut gates {
        gate.set_if_neq(if plunge.crashed.is_some() { Visibility::Hidden } else { Visibility::Inherited });
    }
    for (part, mut place, mut visibility, tag) in &mut parts {
        let mut strong = None;
        let seen = match *part {
            Part::Ground => plunge.height < CLOUDS,
            Part::Carrier => {
                place.set_if_neq(plunge.carrier);
                plunge.crashed.is_none_or(|since| since < 1.0)
            }
            Part::Lifter { which, whole } => plunge.lifters[which] == whole,
            Part::Thrust { which, core } => {
                let works = if plunge.lifters[which] { 1.0 } else { 0.0 };
                let flicker = 0.93 + 0.07 * (time.elapsed_secs() * 47.0 + which as f32 * 2.0).sin();
                strong = Some(plunge.engines * works * flicker * if core { 1.0 } else { 0.7 });
                plunge.engines * works > 0.02
            }
            Part::Dish => {
                place.rotation = Quat::from_rotation_y(time.elapsed_secs() * 0.7);
                true
            }
            Part::Petal(third) => {
                let turn = Quat::from_rotation_y(third as f32 * TAU / 3.0 + 0.5);
                match (plunge.shell, plunge.burst) {
                    (Some(shell), _) => {
                        *place = shell * Transform::from_rotation(turn);
                        true
                    }
                    // It is thrown off to its own side, with its lower end first, and the air catches it.
                    (None, Some(burst)) if burst.seconds < 9.0 => {
                        let t = burst.seconds;
                        // As it stands, -z of the model's petal is out.
                        let out = turn * Vec3::NEG_Z;
                        let away = out * (46.0 * (1.0 - (-t * 1.1).exp()) + 9.0 * t) + Vec3::Y * (-64.0 * t - 5.0 * t * t);
                        let spin = Quat::from_axis_angle(out.cross(Vec3::Y).normalize_or(Vec3::X), 3.4 * t);
                        let middle = Vec3::Y * 11.0;
                        let at = burst.from.translation + middle + away;
                        place.rotation = spin * turn;
                        place.translation = at.with_y(at.y.max(2.0)) - place.rotation * middle;
                        true
                    }
                    _ => false,
                }
            }
            Part::Cap => match (plunge.shell, plunge.burst) {
                (Some(shell), _) => {
                    *place = shell;
                    true
                }
                (None, Some(burst)) if burst.seconds < 9.0 => {
                    let t = burst.seconds;
                    let at = burst.from.translation + Vec3::new(6.0 * t, 34.0 * t - 24.0 * t * t, 22.0 * t);
                    *place =
                        Transform::from_translation(at.with_y(at.y.max(-24.0))).with_rotation(Quat::from_rotation_x(2.1 * t));
                    true
                }
                _ => false,
            },
            Part::Nose => match (plunge.shell, plunge.burst.and_then(|burst| burst.nose)) {
                (Some(shell), _) => {
                    *place = shell;
                    true
                }
                (None, Some(nose)) => {
                    *place = Transform::from_translation(nose);
                    true
                }
                _ => false,
            },
            Part::Cowl { wide } => {
                let at = plunge.shell.map(|shell| shell.translation).or(plunge.burst.and_then(|burst| burst.nose));
                let (across, long) = if wide { (17.5, 21.0) } else { (12.6, 13.0) };
                strong = Some(plunge.burn * if wide { 0.6 } else { 0.95 });
                if let Some(at) = at {
                    // The wind comes from below, and past its nose.
                    *place = Transform::from_translation(at + Vec3::Y * (long - 14.5))
                        .with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
                        .with_scale(Vec3::new(across, across, long));
                }
                at.is_some() && plunge.burn > 0.02
            }
            Part::Wreck(index) => plunge.wrecks.get(index).is_some_and(|at| {
                *place = *at;
                true
            }),
            Part::Friend(index) => plunge.friends.get(index).is_some_and(|at| {
                *place = Transform::from_translation(*at);
                true
            }),
            Part::FriendFire(index) => plunge.friends.get(index).is_some_and(|at| {
                *place = tail(*at, 13.0, 9.0);
                strong = Some(0.9);
                true
            }),
            Part::Ship(_) => plunge.height > CLOUDS,
            Part::Far(index) | Part::Tail(index) => {
                let (at, struck) = faller(index, clock);
                let seen = seen_from(plunge.height, at.y);
                let far = at.distance(Vec3::new(0.0, plunge.height, 0.0));
                let is_tail = matches!(part, Part::Tail(_));
                if is_tail {
                    // Never thinner than can be seen from here.
                    *place = tail(at, (far * 0.0024).max(12.5), 13.0 + 9.0 * smooth(far / 6_000.0));
                    strong = Some(seen);
                } else {
                    *place = Transform::from_translation(at);
                }
                struck < 0.0 && seen > 0.02 && (is_tail || far < 5_000.0)
            }
        };
        visibility.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
        if let (Some(mut tag), Some(strong)) = (tag, strong) {
            tag.set_if_neq(MeshTag::new((strong.clamp(0.0, 1.0) * 1_023.0) as u32));
        }
    }
}

/// The fire that something trails which falls straight down, this wide and so many times as long.
fn tail(at: Vec3, wide: f32, long: f32) -> Transform {
    Transform::from_translation(at + Vec3::Y * wide * 0.4).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)).with_scale(Vec3::new(
        wide,
        wide,
        wide * long / 5.0,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_gets_lower_all_the_way_and_begins_in_space() {
        let all: Vec<f32> = (0..=96).map(|step| kilometres(step as f32 * 100.0)).collect();
        assert!(all.windows(2).all(|pair| pair[0] < pair[1]) && all[96] > 150.0 && (all[32] - 3.2).abs() < 0.01, "{all:?}");
    }

    /// They come down without a jump, never in the base, and many are in the air at any time.
    #[test]
    fn the_others_fall_all_the_time() {
        for step in 0..400 {
            let clock = step as f32 * 0.5;
            let mut falling = 0;
            for index in 0..FALLERS {
                let ((at, struck), (next, _)) = (faller(index, clock), faller(index, clock + 0.1));
                assert!(at.xz().length() > 1_300.0);
                assert!(at.xz() == next.xz() || struck >= 0.0, "{index} jumps from {at} to {next}");
                falling += usize::from(struck < 0.0);
            }
            assert!(falling > FALLERS * 8 / 10, "{falling}");
        }
    }

    #[test]
    fn nothing_is_seen_through_the_clouds() {
        assert_eq!((seen_from(9_000.0, 1_000.0), seen_from(500.0, 6_000.0)), (0.0, 0.0));
        assert_eq!((seen_from(9_000.0, 6_000.0), seen_from(500.0, 1_000.0)), (1.0, 1.0));
    }
}
