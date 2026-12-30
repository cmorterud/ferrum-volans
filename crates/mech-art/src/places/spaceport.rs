//! A rocket on its launch site in a desert, and everything that goes by on its way up: the site that falls away, the
//! clouds, Earth's thin air, and the ship that waits over it. The simulation says how long it has been under way and
//! what it has thrown off, and everything here follows from that.
//!
//! The rocket stands still, and the ground goes. Nothing is loaded or built on the way, it is all there from the start.

use super::{
    Backdrop, Block, Picture, Scenery,
    cape::stand,
    fireball,
    gravamen::{self, PlasmaMaterial, jet, put, tube},
    gravamen::{BLAST, SWALLOWED},
};
use crate::{
    fx::Dice,
    glacier::ridges,
    heavens,
    ice::Facets,
    shadows,
    surfaces::{self, Kind, Textures, lit, works},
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
use std::f32::consts::TAU;

/// Clouds and what fire is made of, and softer clouds.
pub(super) const PICTURES: [Picture; 2] = [("descent.jpg", Kind::Numbers), ("clouds.png", Kind::Numbers)];

/// How high the clouds are, in kilometres, as in ascent.wesl.
const CLOUDS: f32 = 3.2;
/// How high the pad is, in metres, as in crates/mech-sim/src/places/spaceport.rs.
const PAD: f32 = 34.0;

/// Where the sun is by the time the rocket is in space: low, behind whoever looks at the ship in its way.
pub fn sun() -> Vec3 {
    sun_at(200.0)
}

/// Toward the sun, from so many kilometres up. It is still under the horizon at first, ahead and to the left.
fn sun_at(height: f32) -> Vec3 {
    let high = (-5.0 + 21.0 * smooth(height / 190.0)).to_radians();
    let round = SUNRISE - turned(height);
    Vec3::new(round.sin() * high.cos(), high.sin(), -round.cos() * high.cos())
}

/// Where it comes up, to the right of straight ahead.
const SUNRISE: f32 = -0.62;

/// How far round the rocket has turned on its way, which every rocket does early on. Not while somebody on the ground could
/// see it go round with that.
fn turned(height: f32) -> f32 {
    2.05 * smooth((height - CLOUDS) / 34.0)
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How the way up is going. The game says so in every frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Ascent {
    /// Kilometres from the ground.
    pub height: f32,
    /// How hard the engines under it burn, and those that take over once its boosters are gone, from 0 to 1.
    pub engines: f32,
    pub upper: f32,
    /// Seconds since its engines were lit.
    pub lit: Option<f32>,
    /// Seconds since it lifted off.
    pub lifted: Option<f32>,
    /// Seconds since each of the sections went.
    pub gone: Vec<Option<f32>>,
    /// How many metres off the ship in its way still is. It isn't seen at all from the ground.
    pub ship: Option<f32>,
    /// Seconds since that blew up.
    pub wrecked: Option<f32>,
    /// Seconds since the rocket did, if it was lost.
    pub lost: Option<f32>,
}

impl Ascent {
    /// How thick the cloud round it is, from 0 to 1.
    fn cloud(&self) -> f32 {
        let off = (self.height - CLOUDS).abs() / 0.75;
        (1.0 - off * off).max(0.0).powf(0.7)
    }

    /// How far the ship in its way is from where it will be, or how far behind its wreck is. Nothing if it isn't there.
    pub fn ship_off(&self) -> Option<Vec3> {
        /// Seconds after which the rocket's own engines burn again, and it leaves the wreck behind.
        const GOES_ON: f32 = 3.4;
        let behind = (self.wrecked.unwrap_or_default() - GOES_ON).max(0.0);
        // It comes down out of the dark, from ahead.
        self.ship.map(|off| Vec3::new(0.0, 0.5, -0.86) * off - Vec3::Y * 110.0 * behind * behind)
    }
}

pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    Some(match name {
        "rocket" => works(t, Vec3::new(0.62, 0.62, 0.6), 0.55, 0.12),
        "rocket_dark" => works(t, Vec3::new(0.1, 0.108, 0.125), 0.62, 0.4),
        "rocket_band" => works(t, Vec3::new(0.6, 0.17, 0.045), 0.55, 0.12),
        "rocket_lit" => lit(Vec3::new(4.2, 3.3, 2.1)),
        "site" => works(t, Vec3::new(0.33, 0.3, 0.27), 0.88, 0.08),
        "site_dark" => works(t, Vec3::new(0.115, 0.11, 0.108), 0.82, 0.25),
        "site_trim" => works(t, Vec3::new(0.42, 0.115, 0.05), 0.75, 0.2),
        "site_lit" => lit(Vec3::new(8.5, 7.0, 4.6)),
        "warden" => works(t, Vec3::new(0.16, 0.185, 0.175), 0.62, 0.45),
        "warden_dark" => works(t, Vec3::new(0.055, 0.065, 0.066), 0.64, 0.5),
        "warden_band" => works(t, Vec3::new(0.52, 0.42, 0.1), 0.6, 0.4),
        "warden_lit" => lit(Vec3::new(1.4, 2.6, 2.3)),
        _ => return gravamen::paint(name, t),
    })
}

/// Matches `Ascent` in ascent.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
struct Air {
    sun: Vec4,
    turn: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct AscentMaterial {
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

impl Material for AscentMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/ascent.wesl".into()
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

/// What stays behind on the ground.
#[derive(Component)]
pub(crate) struct Left;

/// A low wall in front of the pad, so far from the rocket. The blast throws it over when that lifts off.
#[derive(Component)]
pub(crate) struct Wall(f32);

/// Everything of one section, which moves when that goes.
#[derive(Component, Clone, Copy)]
pub(crate) struct Piece {
    section: usize,
    home: Transform,
    of: Of,
}

/// What a section is of, and so when and where it goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of {
    /// It swings away before the rocket lifts off.
    Arm,
    /// It is thrown off to its own side.
    Booster,
    /// It falls away under what goes on.
    Under,
    Rocket,
    Ship,
}

impl Of {
    fn named(name: &str) -> Self {
        match name {
            "arm" => Self::Arm,
            "booster" => Self::Booster,
            "skirt" | "core" => Self::Under,
            "upper" => Self::Rocket,
            _ => Self::Ship,
        }
    }
}

/// The fire of an engine, by which of them it is.
#[derive(Component, Clone, Copy)]
pub(crate) enum Fire {
    /// Of one of the first stages, and the section that it goes with.
    First {
        section: usize,
    },
    Upper,
    /// What goes out through the trench while the rocket is on its pad.
    Trench,
    /// The air that is pushed aside as it goes up through the thick of it.
    Bow,
}

/// One of the clouds that its engines blow over the site: out of both ends of the trench at first, and then all over it.
#[derive(Component, Clone, Copy)]
pub(crate) struct Billow(usize);

const BILLOWS: usize = 26;
/// The first of them come out of the trench as soon as the engines burn.
const OF_TRENCH: usize = 10;

impl Billow {
    /// Where it is on the ground, and what its shader has to know. Nothing if there is nothing to see of it.
    fn at(self, ascent: &Ascent) -> Option<(Transform, u32)> {
        let mut dice = Dice(self.0 as u32 * 97 + 5);
        let slow = |since: f32, takes: f32| 1.0 - (-since.max(0.0) / takes).exp();
        // It is torn apart by the time that the rocket is in the clouds.
        let torn = (ascent.height - 1.2) / 1.7;
        let gone = ascent.lifted.map_or(-1.0, |since| since - dice.range(0.0, 1.3));
        let (place, radius, heat) = if self.0 < OF_TRENCH {
            let since = ascent.lit? - 0.25 - 0.45 * (self.0 / 2) as f32;
            let side = if self.0.is_multiple_of(2) { 1.0 } else { -1.0 };
            // Low and to both ends of the pad, so that whoever still has to get on sees the way.
            let far = 215.0 + 42.0 * (self.0 / 2) as f32 * slow(since, 1.8) + dice.range(210.0, 330.0) * slow(gone, 2.4);
            let radius = dice.range(24.0, 36.0) * slow(since, 1.5) + dice.range(110.0, 170.0) * slow(gone, 2.0);
            let across = dice.spread(16.0) + dice.spread(190.0) * slow(gone, 2.4);
            if since <= 0.0 {
                return None;
            }
            (Vec3::new(across, radius * 0.3, side * far), radius, 0.2 + 0.4 * (-since * 0.5).exp())
        } else {
            if gone <= 0.0 {
                return None;
            }
            let turn = (self.0 - OF_TRENCH) as f32 / (BILLOWS - OF_TRENCH) as f32 * TAU + dice.spread(0.2);
            let near = 150.0 + 60.0 * (self.0 % 3) as f32;
            let far = near + dice.range(330.0, 620.0) * slow(gone, 2.8);
            let radius = dice.range(130.0, 215.0) * slow(gone, 1.7);
            (Vec3::new(turn.sin() * far, radius * 0.22, turn.cos() * far), radius, 0.12)
        };
        if torn >= 1.0 || radius < 1.0 {
            return None;
        }
        // Everything flares up as it leaves, and the clouds stay lit from above as long as the rocket is near.
        let heat = heat + if gone > 0.0 { 0.5 * (-gone * 0.55).exp() } else { 0.0 };
        let age = ascent.lit.unwrap_or_default();
        let turn = Quat::from_axis_angle(dice.ball().normalize_or(Vec3::Y), self.0 as f32 * 1.7 + age * 0.07);
        let place = Transform { translation: place, rotation: turn, scale: Vec3::splat(radius) };
        Some((place, fireball::looks(heat, torn, self.0 + 20)))
    }
}

/// The lights that change on the way.
#[derive(Component, Clone, Copy)]
pub(crate) enum Light {
    Sun,
    /// The open sky at first, and then Earth.
    Sky,
    /// From the engines, below.
    Fire,
    Flood,
}

#[derive(Resource)]
struct Rising {
    sky: Handle<AscentMaterial>,
}

pub(crate) fn materials(app: &mut App) {
    app.add_plugins(MaterialPlugin::<AscentMaterial>::default())
        .init_resource::<Ascent>()
        .add_systems(Update, (rise, part, burn, billow, throw_over).run_if(resource_exists::<Rising>));
}

/// Whether it is a table of rock at the edge of the basin, which is made when it is put up. What is built has a model.
pub fn is_rock(block: &Block) -> bool {
    let middle = (block.min + block.max) / 2.0;
    middle.x.abs().max(middle.z.abs()) > 1_250.0
}

/// Whether it is a part of what the rocket stands on, which has one model for all of it.
pub fn is_clamp(block: &Block) -> bool {
    block.min.abs().max(block.max.abs()).xz().max_element() < 140.0
}

/// What art/blender/spaceport.py calls the model for a block of this size.
pub fn part_name(size: Vec3) -> String {
    format!("site_{}x{}x{}", size.x.round(), size.z.round(), size.y.round())
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &super::Arena) -> Backdrop {
    let clouds = scenery.workshop.models.textures.own("descent.jpg");
    let sky = scenery.ascent.add(AscentMaterial {
        air: Air::default(),
        stars: scenery.sky.stars(),
        land: scenery.sky.globe(),
        clouds: clouds.clone(),
    });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky.clone());
    commands.insert_resource(Rising { sky });
    lights(commands, parent);

    let site = commands.spawn((Left, Transform::default(), Visibility::default(), ChildOf(parent))).id();
    ground(scenery, commands, site, arena.half, &arena.blocks);
    for (index, section) in arena.sections.iter().enumerate() {
        let piece = Piece { section: index, home: section.at, of: Of::named(section.name) };
        put(scenery, commands, parent, section.name, section.at, |part| {
            part.insert(piece);
        });
    }
    fires(scenery, commands, parent, arena, &clouds);
    let (paint, shapes) = fireball::balls(scenery, sun_at(0.0));
    for index in 0..BILLOWS {
        let place = (Transform::default(), Visibility::Hidden, NoFrustumCulling);
        let looks = (Mesh3d(shapes[index % 2].clone()), MeshMaterial3d(paint.clone()), MeshTag::new(0));
        commands.spawn((Billow(index), looks, place, NotShadowCaster, NotShadowReceiver, ChildOf(site)));
    }
    // The ship in its way ends as large ones do.
    fireball::raise(scenery, commands, parent, sun(), &BLAST);

    let probe = heavens::probe(|way| {
        // As it is on the ground: dusk over a desert, with the lamps of the site in it.
        let toward = Vec3::new(SUNRISE.sin(), 0.0, -SUNRISE.cos());
        let glow = way.with_y(0.0).normalize_or_zero().dot(toward).max(0.0).powi(3) * (-way.y.abs() * 4.0).exp();
        let sky = Vec3::new(0.1, 0.14, 0.24) * (1.0 - 0.4 * way.y.max(0.0)) + Vec3::new(0.9, 0.36, 0.14) * glow;
        if way.y < 0.0 { Vec3::new(0.09, 0.075, 0.07) + Vec3::new(0.3, 0.12, 0.05) * glow } else { sky }
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 2_600.0, ..default() },
        haze: Some(haze(&Ascent::default())),
    }
}

/// The site, the edge of its basin, and the desert behind that.
fn ground(scenery: &mut Scenery, commands: &mut Commands, site: Entity, half: f32, blocks: &[Block]) {
    let rock = scenery.frost.add(surfaces::desert(&scenery.workshop.models.textures, &scenery.workshop.scars));
    for (index, block) in blocks.iter().enumerate().filter(|(_, block)| !is_clamp(block)) {
        let size = block.size();
        let away = ((block.min + block.max) / 2.0).with_y(0.0).length();
        if size.y < 24.0 && away > 500.0 {
            // A wall against a blast, but not against this one.
            let wall = commands.spawn((Wall(away), Transform::default(), Visibility::default(), ChildOf(site))).id();
            if stand(scenery, commands, wall, &part_name(size), block.stand()) {
                continue;
            }
        }
        if stand(scenery, commands, site, &part_name(size), block.stand()) {
            continue;
        }
        // Of the steps that a table of rock is of, it is drawn once: as large as the lowest and as high as the last.
        let middle = |block: &Block| ((block.min + block.max) / 2.0).with_y(0.0);
        let same: Vec<&Block> =
            blocks.iter().filter(|other| is_rock(other) && middle(other).distance(middle(block)) < 1.0).collect();
        if same.iter().any(|other| other.min.y < block.min.y) {
            continue;
        }
        let size = size.with_y(same.iter().map(|other| other.max.y).fold(size.y, f32::max) - block.min.y);
        let at = Transform::from_translation(((block.min + block.max) / 2.0).with_y(block.min.y));
        let mesh = scenery.workshop.later(move || mesa(size, index as u32 * 7 + 3));
        commands.spawn((Mesh3d(mesh), MeshMaterial3d(rock.clone()), at, ChildOf(site)));
    }
    let desert = scenery.workshop.later(move || desert(half));
    commands.spawn((Mesh3d(desert), MeshMaterial3d(rock), NoFrustumCulling, NotShadowCaster, ChildOf(site)));
    let still = Transform::default();
    put(scenery, commands, site, "clamps", still, |_| {});
    put(scenery, commands, site, "crane", still.with_translation(Vec3::new(-190.0, 850.0, 0.0)), |_| {});
}

/// Level where the fight is, and further out hills, dry valleys and tables of rock, to where it meets the sky.
fn desert(half: f32) -> Mesh {
    const ROUND: usize = 200;
    const OUT: usize = 64;
    let at = |step: usize, ring: usize| {
        let (sin, cos) = (step as f32 / ROUND as f32 * TAU).sin_cos();
        // Square where it is level, and round far out.
        let square = 1.0 / sin.abs().max(cos.abs());
        let share = ring as f32 / (OUT - 1) as f32;
        let far =
            if ring < 12 { half * 1.12 * ring as f32 / 11.0 } else { half * 1.12 * (30.0_f32).powf((share - 0.1746) / 0.8254) };
        let away = far * square + (far - far * square) * smooth((far / half - 1.0) / 3.0);
        let place = Vec2::new(sin, cos) * away;
        let outside = smooth((place.abs().max_element() - half * 1.02) / 900.0);
        // Tables of rock: flat on top, with steep sides.
        let table = ridges(place / 5_200.0 + 11.0);
        let table =
            smooth((table - 0.42) / 0.09) * (240.0 + 420.0 * ridges(place / 14_000.0 + 3.0)) * smooth((away - 2_600.0) / 2_600.0);
        let dunes = ridges(place / 900.0 + 5.0) * 34.0 + ridges(place / 330.0) * 9.0;
        let y = (table + dunes) * outside - (away / 1_000.0).powi(2) * 0.078 - 0.05;
        Vec3::new(place.x, y, place.y)
    };
    let mut points = Vec::with_capacity(ROUND * OUT);
    let mut normals = Vec::with_capacity(ROUND * OUT);
    for ring in 0..OUT {
        for step in 0..ROUND {
            points.push(at(step, ring));
            let (a, b) = (at(step, ring.saturating_sub(1)), at(step, (ring + 1).min(OUT - 1)));
            let (c, d) = (at((step + ROUND - 1) % ROUND, ring), at((step + 1) % ROUND, ring));
            normals.push(if ring < 10 { Vec3::Y } else { (d - c).cross(a - b).normalize_or(Vec3::Y) });
        }
    }
    let mut index = Vec::new();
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

/// A table of rock that fills a block of this size: cliffs in layers with gullies down them, on a slope of what has
/// fallen off them.
fn mesa(size: Vec3, seed: u32) -> Mesh {
    /// How much of its height is that slope, and how far in the cliffs stand over it.
    const SLOPE: f32 = 0.3;
    const LEDGE: f32 = 26.0;
    let mut out = Facets::default();
    let half = size.xz() / 2.0;
    let columns = ((half.x + half.y) * 4.0 / 11.0) as usize;
    let shift = Vec2::splat(seed as f32 * 53.1);
    let round: Vec<(Vec2, Vec2)> = (0..columns)
        .map(|turn| {
            let (sin, cos) = (turn as f32 / columns as f32 * TAU).sin_cos();
            // Between a circle and a square.
            let long = (sin.abs().powi(9) + cos.abs().powi(9)).powf(-1.0 / 9.0);
            let edge = Vec2::new(-cos, sin) * long * half;
            (edge, Vec2::new(-cos * cos.abs().powi(3), sin * sin.abs().powi(3)).normalize())
        })
        .collect();
    // How high each layer begins, and how far it is worn back.
    let layers = [
        (0.0, 0.0),
        (SLOPE, LEDGE),
        (0.42, 27.0),
        (0.44, 34.0),
        (0.6, 35.0),
        (0.63, 40.0),
        (0.8, 41.0),
        (0.82, 45.0),
        (1.0, 46.0),
    ];
    let rows: Vec<(f32, f32, usize)> = layers
        .windows(2)
        .enumerate()
        .flat_map(|(layer, pair)| {
            let count = (((pair[1].0 - pair[0].0) * size.y / 9.0).ceil() as usize).max(1);
            (0..count).map(move |step| {
                let share = step as f32 / count as f32;
                (pair[0].0 + (pair[1].0 - pair[0].0) * share, pair[0].1 + (pair[1].1 - pair[0].1) * share, layer)
            })
        })
        .chain([(1.0, 46.0, 7)])
        .collect();
    let at = |column: usize, row: usize| {
        let (edge, out_of) = round[column % columns];
        let (high, worn, layer) = rows[row];
        let along = edge + shift;
        let bays = 1.0 - (ridges(along / 260.0) * 1.3).min(1.0);
        let gully = 1.0 - (ridges(along / 74.0 + high * 0.25) * 1.35).min(1.0);
        let crack = 1.0 - (ridges(along / 21.0 + layer as f32 * 3.0) * 1.5).min(1.0);
        let cliff = smooth(high / SLOPE);
        let back = worn + cliff * (26.0 * bays + 17.0 * gully + 5.0 * crack) + (1.0 - cliff) * 7.0 * gully;
        let place = edge - out_of * back;
        // Its layers are of different colors, and it is dark in its gullies.
        let band = [0.9, 1.0, 0.62, 1.05, 0.72, 1.15, 0.6, 0.95][layer.min(7)];
        let shade =
            band * (1.0 - 0.5 * gully * cliff) * (1.0 - 0.3 * crack * cliff) * (0.85 + 0.3 * ridges(along / 33.0 + high * 7.0));
        let top = size.y * high - if row + 1 == rows.len() { 7.0 * bays } else { 0.0 };
        (Vec3::new(place.x, if row == 0 { -3.0 } else { top }, place.y), shade)
    };
    for row in 0..rows.len() - 1 {
        for column in 0..columns {
            let corners = [at(column, row), at(column + 1, row), at(column + 1, row + 1), at(column, row + 1)];
            out.quad(corners.map(|c| c.0), corners.map(|c| c.1));
        }
    }
    let rim: Vec<Vec3> = (0..columns).map(|column| at(column, rows.len() - 1).0).collect();
    let middle = Vec3::Y * size.y;
    for (index, corner) in rim.iter().enumerate() {
        out.triangle([*corner, rim[(index + 1) % columns], middle], 1.0);
    }
    out.mesh()
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        Light::Sun,
        DirectionalLight { shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1_700.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default(),
        ChildOf(parent),
    ));
    for light in [Light::Sky, Light::Fire] {
        commands.spawn((light, DirectionalLight { illuminance: 0.0, ..default() }, Transform::default(), ChildOf(parent)));
    }
    // Four great lamps on the rocket, from the ground.
    for (x, z) in [(300.0, 420.0), (-300.0, 420.0), (300.0, -440.0), (-300.0, -440.0)] {
        commands.spawn((
            Light::Flood,
            SpotLight {
                color: Color::srgb(1.0, 0.9, 0.74),
                intensity: 1.0,
                range: 1_250.0,
                outer_angle: 0.62,
                inner_angle: 0.3,
                ..default()
            },
            Transform::from_xyz(x, 60.0, z).looking_at(Vec3::new(0.0, 470.0, 0.0), Vec3::Y),
            ChildOf(parent),
        ));
    }
}

/// The air, by how high it is: dust over the desert, then cloud, then none.
fn haze(ascent: &Ascent) -> DistanceFog {
    let cloud = ascent.cloud();
    let air = (-ascent.height / 9.0).exp();
    let color = Vec3::new(0.16, 0.098, 0.088).lerp(Vec3::new(0.42, 0.33, 0.33), cloud);
    let sun = Vec3::new(0.34, 0.13, 0.045) * air;
    DistanceFog {
        color: Color::linear_rgb(color.x, color.y, color.z),
        directional_light_color: Color::linear_rgb(sun.x, sun.y, sun.z),
        directional_light_exponent: 7.0,
        falloff: FogFalloff::Exponential { density: 0.000_11 * air + 0.0032 * cloud * cloud },
    }
}

// Fire --------------------------------------------------------------------------------------------

fn fires(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &super::Arena, clouds: &Handle<Image>) {
    let mut plasma = |hot: Vec3, thin: Vec3, near: f32, grain: [f32; 4]| {
        let plasma = [hot.extend(0.0), thin.extend(near), Vec4::from(grain)];
        scenery.plasma.add(PlasmaMaterial { plasma, threads: clouds.clone() })
    };
    let wide = plasma(Vec3::new(5.5, 2.5, 0.8), Vec3::new(1.9, 0.5, 0.09), 60.0, [3.0, 0.7, 3.1, 1.1]);
    let core = plasma(Vec3::new(11.0, 8.6, 6.2), Vec3::new(3.6, 1.7, 0.6), 60.0, [2.0, 0.5, 4.3, 1.0]);
    let blue = plasma(Vec3::new(5.0, 6.6, 9.0), Vec3::new(0.5, 0.9, 2.4), 60.0, [2.0, 0.5, 3.9, 1.2]);
    let air = plasma(Vec3::new(0.9, 0.95, 1.1), Vec3::new(0.26, 0.3, 0.4), 200.0, [5.0, 0.6, 2.6, 2.2]);
    let mesh = scenery.workshop.meshes.add(jet());
    // A jet goes along +z. These go down.
    let down = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let mut flame = |fire: Fire, paint: &Handle<PlasmaMaterial>, mesh: &Handle<Mesh>, at: Transform| {
        commands.spawn((
            fire,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(paint.clone()),
            MeshTag::new(0),
            at,
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    };
    for (section, piece) in arena.sections.iter().enumerate() {
        let (foot, radius, long) = match piece.name {
            "booster" => (piece.at.translation + Vec3::Y * 30.0, 27.0, 620.0),
            "core" => (piece.at.translation + Vec3::Y * 24.0, 42.0, 760.0),
            _ => continue,
        };
        for (paint, size) in [(&core, Vec3::new(0.72, 0.72, 0.62)), (&wide, Vec3::new(1.25, 1.25, 1.1))] {
            let at = Transform::from_translation(foot).with_rotation(down).with_scale(Vec3::new(radius, radius, long) * size);
            flame(Fire::First { section }, paint, &mesh, at);
        }
    }
    for (paint, size) in [(&blue, Vec3::new(26.0, 26.0, 330.0)), (&blue, Vec3::new(52.0, 52.0, 560.0))] {
        flame(Fire::Upper, paint, &mesh, Transform::from_xyz(0.0, 546.0, 0.0).with_rotation(down).with_scale(size));
    }
    for turn in [0.0, std::f32::consts::PI] {
        let round = Quat::from_rotation_y(turn);
        for (paint, size) in [(&core, Vec3::new(36.0, 15.0, 520.0)), (&wide, Vec3::new(62.0, 34.0, 900.0))] {
            let at = Transform::from_translation(Vec3::Y * PAD * 0.5 + round * Vec3::Z * 40.0);
            flame(Fire::Trench, paint, &mesh, at.with_rotation(round).with_scale(size));
        }
    }
    let bow = scenery.workshop.meshes.add(bow_wave());
    flame(Fire::Bow, &air, &bow, Transform::from_xyz(0.0, 1_120.0, 0.0).with_rotation(down));
}

/// The air that the rocket's nose pushes aside: a bell round it, open at its lower end. It starts at the origin and
/// goes along +z.
fn bow_wave() -> Mesh {
    let rings: Vec<(f32, f32)> = (0..=16)
        .map(|ring| {
            let share = ring as f32 / 16.0;
            (share * share * 620.0, 6.0 + 150.0 * share.powf(0.8))
        })
        .collect();
    tube(&rings, 36, |turn, along| Vec3::new(turn.cos(), turn.sin(), along))
}

// On the way up ----------------------------------------------------------------------------------

/// The sky, the light, the air and the ground.
fn rise(
    ascent: Res<Ascent>,
    rising: Res<Rising>,
    mut skies: ResMut<Assets<AscentMaterial>>,
    mut suns: Query<(&Light, &mut DirectionalLight, &mut Transform), Without<Left>>,
    mut lamps: Query<&mut SpotLight, With<Light>>,
    mut site: Query<(&mut Transform, &mut Visibility), With<Left>>,
    mut views: Query<&mut DistanceFog, crate::voyage::Main>,
) {
    let Ok((mut ground, mut seen)) = site.single_mut() else { return };
    let height = ascent.height;
    let (sin, cos) = turned(height).sin_cos();
    // It is hidden inside the clouds, where nobody sees it go.
    seen.set_if_neq(if height < CLOUDS { Visibility::Inherited } else { Visibility::Hidden });
    let place = Transform::from_xyz(0.0, -height * 1_000.0, 0.0).with_rotation(Quat::from_rotation_y(turned(height)));
    ground.set_if_neq(place);
    if let Some(mut sky) = skies.get_mut(&rising.sky) {
        // Whoever stands on the ground isn't quite on it, or it would have no edge.
        sky.air.sun = sun_at(height).extend(height + 0.12);
        sky.air.turn = Vec4::new(cos, sin, ascent.cloud(), 0.0);
    }
    for mut fog in &mut views {
        *fog = haze(&ascent);
    }
    let up = smooth((height - CLOUDS) / 40.0);
    let shade = 1.0 - 0.75 * ascent.cloud();
    for (light, mut now, mut place) in &mut suns {
        let (color, strong, from) = match light {
            Light::Sun => {
                // On the ground it is the brightest part of the sky, which is higher than the sun itself.
                let from = sun_at(height).with_y(0.0).normalize() + Vec3::Y * (0.52 - 0.3 * up);
                (Vec3::new(1.0, 0.6, 0.4).lerp(Vec3::new(1.0, 0.94, 0.86), up), (2_600.0 + 16_500.0 * up) * shade, from)
            }
            Light::Sky => {
                let from = Vec3::new(0.35, 1.0, 0.55).lerp(Vec3::new(0.2, -1.0, 0.35), up);
                (Vec3::new(0.44, 0.6, 1.0).lerp(Vec3::new(0.5, 0.68, 1.0), up), 1_500.0 + 1_500.0 * up, from)
            }
            Light::Fire => {
                let hot = ascent.engines.max(ascent.upper * 0.35);
                (Vec3::new(1.0, 0.5, 0.18), 5_200.0 * hot * (1.0 - 0.45 * up), Vec3::new(0.1, -1.0, 0.16))
            }
            Light::Flood => continue,
        };
        now.color = Color::linear_rgb(color.x, color.y, color.z);
        now.illuminance = strong;
        *place = Transform::default().looking_to(-from.normalize(), Vec3::Y);
    }
    let lit = (1.0 - height / 0.5).max(0.0);
    for mut lamp in &mut lamps {
        lamp.intensity = 2.3e10 * lit;
    }
}

/// Seconds after which what was thrown off is too far away to be drawn.
const LOST: f32 = 40.0;

/// Where a section has got to so many seconds after it went, and whether it can still be seen.
fn adrift(piece: &Piece, seconds: f32) -> (Transform, bool) {
    let Piece { section, home, of } = *piece;
    let t = seconds;
    let mut dice = Dice(section as u32 * 41 + 7);
    match of {
        // It hangs from the tower and turns back to it. Then it is as far away as the rest of the ground.
        Of::Arm => {
            let hinge = Vec3::new(-162.0, home.translation.y, 0.0);
            let turn = Quat::from_rotation_y(1.35 * smooth(t / 3.0));
            (Transform { translation: hinge + turn * (home.translation - hinge), rotation: turn * home.rotation, ..home }, true)
        }
        Of::Booster => {
            let out = home.translation.with_y(0.0).normalize_or(Vec3::X);
            let away = out * (16.0 * t + 5.0 * t * t) - Vec3::Y * (4.0 * t + 21.0 * t * t);
            // Its nose goes out first.
            let turn = Quat::from_axis_angle(Vec3::Y.cross(out), 0.06 * t + 0.05 * t * t / (1.0 + t * 0.2));
            (Transform { translation: home.translation + away, rotation: turn * home.rotation, ..home }, t < LOST)
        }
        Of::Under => {
            let away = Vec3::new(dice.spread(3.0) * t, -9.0 * t - 15.0 * t * t, dice.spread(3.0) * t);
            let turn = Quat::from_scaled_axis(Vec3::new(dice.spread(0.02), 0.0, dice.spread(0.02)) * t);
            (Transform { translation: home.translation + away, rotation: turn * home.rotation, ..home }, t < LOST)
        }
        Of::Rocket => (home, true),
        Of::Ship => {
            let push = Vec3::new(dice.spread(26.0) + (home.translation.x / 40.0), dice.spread(14.0), dice.spread(14.0));
            let turn = Quat::from_scaled_axis(dice.ball() * 0.09 * t);
            (Transform { translation: home.translation + push * t, rotation: turn * home.rotation, ..home }, t < LOST)
        }
    }
}

fn part(ascent: Res<Ascent>, mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>) {
    for (piece, mut place, mut visibility) in &mut pieces {
        let gone = ascent.gone.get(piece.section).copied().flatten();
        let (now, seen) = match (piece.of, ascent.ship_off()) {
            (Of::Ship, None) => (piece.home, false),
            (Of::Ship, Some(off)) => {
                let (at, seen) = ascent.wrecked.map_or((piece.home, true), |seconds| adrift(piece, seconds));
                // The fire swallows it, as in fireball.rs.
                let seen = seen && ascent.wrecked.is_none_or(|seconds| seconds < SWALLOWED);
                (at.with_translation(at.translation + off), seen)
            }
            // The tower stays where it is, and the rocket goes.
            (Of::Arm, _) => {
                let (at, _) = adrift(piece, gone.unwrap_or_default());
                let turn = Quat::from_rotation_y(turned(ascent.height));
                let fallen = Transform { translation: turn * at.translation, rotation: turn * at.rotation, ..at };
                (fallen.with_translation(fallen.translation - Vec3::Y * ascent.height * 1_000.0), ascent.height < CLOUDS)
            }
            _ if gone.is_none() => (piece.home, ascent.lost.is_none_or(|seconds| seconds < SWALLOWED)),
            _ => gone.map_or((piece.home, true), |seconds| adrift(piece, seconds)),
        };
        place.set_if_neq(now);
        visibility.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The front of the blast goes over the desert, and takes the walls along.
fn throw_over(ascent: Res<Ascent>, mut walls: Query<(&Wall, &mut Visibility)>) {
    /// How fast that is, as in crates/mech-sim/src/launch.rs.
    const FRONT: f32 = 330.0;
    for (Wall(away), mut seen) in &mut walls {
        let stands = ascent.lifted.is_none_or(|since| since * FRONT < *away);
        seen.set_if_neq(if stands { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// A cloud as somebody who looks from `eye` sees it. It draws back from them, or they would see it from the inside, where it
/// is an empty shell.
fn parted(cloud: Transform, eye: Vec3) -> Transform {
    const CLEAR: f32 = 0.5;
    let radius = cloud.scale.x.min(cloud.translation.distance(eye) * CLEAR).max(0.01);
    cloud.with_scale(Vec3::splat(radius))
}

fn billow(
    ascent: Res<Ascent>,
    camera: Query<&GlobalTransform, crate::voyage::Main>,
    mut clouds: Query<(&Billow, &mut Transform, &mut MeshTag, &mut Visibility)>,
) {
    let eye = camera.single().map_or(Vec3::MAX, GlobalTransform::translation);
    let ground = Quat::from_rotation_y(-turned(ascent.height)) * (eye + Vec3::Y * ascent.height * 1_000.0);
    for (cloud, mut place, mut tag, mut visibility) in &mut clouds {
        let seen = cloud.at(&ascent);
        visibility.set_if_neq(if seen.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((to, looks)) = seen {
            *place = parted(to, ground);
            tag.set_if_neq(MeshTag::new(looks));
        }
    }
}

/// How strongly everything burns.
fn burn(time: Res<Time>, ascent: Res<Ascent>, mut fires: Query<(&Fire, &mut Transform, &mut MeshTag, &mut Visibility)>) {
    let flicker = 0.94 + 0.06 * (time.elapsed_secs() * 31.0).sin();
    for (fire, mut place, mut tag, mut visibility) in &mut fires {
        let strong = match *fire {
            Fire::First { section } => {
                let going = ascent.gone.get(section).copied().flatten().is_none();
                if going { ascent.engines * flicker } else { 0.0 }
            }
            Fire::Upper => ascent.upper * flicker,
            Fire::Trench => {
                // It stays with the pad.
                place.translation.y = PAD * 0.5 - ascent.height * 1_000.0;
                ascent.engines * flicker * (1.0 - ascent.height * 1_000.0 / 420.0)
            }
            // Fastest where there is still enough air: some kilometres up.
            Fire::Bow => {
                ascent.engines * smooth((ascent.height - 1.5) / 5.0) * (1.0 - smooth((ascent.height - 16.0) / 14.0)) * 0.8
            }
        };
        tag.set_if_neq(MeshTag::new((strong.clamp(0.0, 1.0) * 1023.0) as u32));
        visibility.set_if_neq(if strong > 0.01 { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sun_comes_up_on_the_way() {
        // How far under level the edge of Earth is, by how high up it is seen from.
        let over = |height: f32| sun_at(height).y.asin() + (6_371.0_f32 / (6_371.0 + height)).acos();
        assert!(over(0.0) < -0.05 && over(60.0) > 0.05 && over(200.0) > 0.4);
        let all: Vec<f32> = (0..=40).map(|step| over(step as f32 * 5.0)).collect();
        assert!(all.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn the_desert_is_level_where_the_fight_is() {
        let mesh = desert(1_500.0);
        let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).expect("it has positions");
        for [x, y, z] in points {
            if x.abs() <= 1_500.0 && z.abs() <= 1_500.0 {
                assert!((-0.5..=0.0).contains(y), "{x} {y} {z}");
            }
        }
    }

    #[test]
    fn a_mesa_stays_inside_its_block() {
        for size in [Vec3::new(240.0, 250.0, 520.0), Vec3::new(980.0, 300.0, 200.0)] {
            let mesh = mesa(size, 5);
            let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).expect("it has positions");
            for [x, y, z] in points {
                assert!(x.abs() <= size.x / 2.0 + 0.1 && z.abs() <= size.z / 2.0 + 0.1 && *y <= size.y + 0.1, "{x} {y} {z}");
            }
        }
    }

    #[test]
    fn the_clouds_come_out_of_the_trench_and_are_gone_with_the_ground() {
        let seen = |ascent: &Ascent| (0..BILLOWS).filter(|index| Billow(*index).at(ascent).is_some()).count();
        assert_eq!(seen(&Ascent::default()), 0);
        assert_eq!(seen(&Ascent { lit: Some(4.0), ..default() }), OF_TRENCH);
        let away = Ascent { lit: Some(14.0), lifted: Some(6.0), height: 0.09, ..default() };
        assert_eq!(seen(&away), BILLOWS);
        assert_eq!(seen(&Ascent { height: CLOUDS, ..away }), 0);
    }

    #[test]
    fn what_is_thrown_off_goes_down_and_out() {
        let home = Transform::from_xyz(78.0, 0.0, -78.0);
        let piece = Piece { section: 3, home, of: Of::Booster };
        assert_eq!(adrift(&piece, 0.0).0, home);
        let (late, seen) = adrift(&piece, 6.0);
        assert!(seen && late.translation.y < -600.0 && late.translation.x > 200.0 && late.translation.z < -200.0);
    }
}
