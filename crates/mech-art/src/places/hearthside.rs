//! Hearthside in the storm: a city that is snowed in, at the blue end of a winter night, and the bunker at the end of its main
//! street that drinks the heat out of it. The game says how the storm is doing, in [`Storm`], and everything here follows
//! from that: what hangs and has come down, who still lies under the snow, the shield, the clouds, and the thaw in the end.
//!
//! Its houses are those of the other cities, under snow. What is only here comes from art/blender/hearthside.py. The snow
//! itself is made when the place is built, and is only to look at: for the simulation the ground is flat.

use super::{Backdrop, Block, Picture, Scenery, drum};
use crate::{
    fx::Dice,
    heavens, shadows,
    surfaces::{self, FrostMaterial, FrostSettings, Kind, Textures, lit, works},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    pbr::ExtendedMaterial,
    platform::collections::HashMap,
    prelude::*,
};
pub use mech_paints::hearthside::{FlurryMaterial, Shield, ShieldMaterial, Snow, SnowMaterial, SnowSettings, SquallMaterial};
use std::f32::consts::{PI, TAU};

/// The houses' paints, and what the shield and its heat are made of.
pub(super) const PICTURES: [Picture; 14] = {
    let mut all = [("", Kind::Color); 14];
    let mut index = 0;
    while index < drum::PICTURES.len() {
        all[index] = drum::PICTURES[index];
        index += 1;
    }
    all[13] = ("blaze.jpg", Kind::Numbers);
    all
};

/// As crates/mech-sim/src/places/hearthside.rs has them: the bunker and its shield, how far the fronts are from the middle of the
/// street and of the square, and from where to where along the street that square is.
pub const BUNKER: Vec3 = Vec3::new(0.0, 0.0, -940.0);
pub const SHIELD: f32 = 76.0;
const STREET: f32 = 56.0;
const SQUARE: f32 = 150.0;
const IN_THE_SQUARE: (f32, f32) = (-30.0, 258.0);
/// The last of the fronts, and from where on the ground is open.
const LAST: f32 = -606.0;
/// Lamps stand in the gaps between the fronts. snow.wesl has the same.
const FIRST_LAMP: f32 = 1_698.0;
const LAMPS: f32 = 96.0;
const ASIDE: f32 = 42.0;
const LAMP_UP: f32 = 22.0;
/// Where the city's heat goes along under the street, there are gratings this far apart.
const GRATINGS: f32 = 64.0;
/// How many pieces what hangs from one front breaks into, and the seconds until it is down.
pub const PIECES: usize = 5;
pub const FALLS: f32 = 0.63;
/// As many rings as there can be at a time.
const RINGS: usize = 3;
/// How many lamps light more than the snow under them.
const LIT: usize = 6;

pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    Some(match name {
        "hearth" => works(t, Vec3::new(0.075, 0.105, 0.12), 0.62, 0.45),
        "hearth_dark" => works(t, Vec3::new(0.035, 0.04, 0.046), 0.6, 0.5),
        "hearth_pale" => works(t, Vec3::new(0.3, 0.3, 0.295), 0.85, 0.05),
        "hearth_trim" => works(t, Vec3::new(0.5, 0.2, 0.085), 0.45, 0.75),
        "hearth_lit" => lit(Vec3::new(5.2, 3.1, 1.35)),
        "hearth_hot" => lit(Vec3::new(8.0, 1.9, 0.32)),
        _ => return drum::paint(name, t),
    })
}

/// How the storm is doing. The game says so in every frame.
#[derive(Resource, Clone, Debug)]
pub struct Storm {
    /// Metres that the wind has carried what is in it, and how hard it blows, from 0 to 1.
    pub blown: Vec3,
    pub hard: f32,
    /// How the eye moves against the wind, in metres a second.
    pub passes: Vec3,
    /// How far the warm ring has come from the bunker, if it is on its way.
    pub thaw: Option<f32>,
    /// How far the clouds have torn open, and how much of the morning is there, from 0 to 1.
    pub open: f32,
    pub morning: f32,
    /// How hot it glows over the bunker, and how bright the city's own lights are.
    pub hot: f32,
    pub lamps: f32,
    /// The shield, for as long as anything of it is left.
    pub shield: Option<Shield>,
    /// Seconds since each of what hangs broke off.
    pub shelves: Vec<Option<f32>>,
    /// Where somebody lies under the snow, and whether they still do. The player is the first.
    pub mounds: Vec<(Vec3, bool)>,
    /// Rings on their way over the ground: how far from the bunker, and how much of each is left.
    pub rings: Vec<(f32, f32)>,
}

impl Default for Storm {
    fn default() -> Self {
        Self {
            blown: Vec3::ZERO,
            hard: 0.7,
            passes: Vec3::ZERO,
            thaw: None,
            open: 0.0,
            morning: 0.0,
            hot: 0.6,
            lamps: 1.0,
            shield: None,
            shelves: Vec::new(),
            mounds: Vec::new(),
            rings: Vec::new(),
        }
    }
}

/// Which way the wind blows: up the street toward whoever comes, and across it.
pub fn wind() -> Vec3 {
    Vec3::new(0.42, 0.0, 0.907)
}

/// What moves or goes, and by what of the storm.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) enum Part {
    /// A piece of what hangs from a front, and what lies under that once it is down.
    Hangs(usize, usize),
    Lies(usize),
    Mound(usize),
    Ring(usize),
    Shield,
    Flurry,
    /// What is too far off to be seen before the clouds tear open.
    Beyond,
}

#[derive(Component)]
struct Lamp(usize);

#[derive(Component, Clone, Copy, PartialEq)]
enum Light {
    /// What comes through the clouds, and later the sun.
    Key,
    Fill,
}

/// The paints that the storm changes.
#[derive(Resource)]
struct Paints {
    lies: Handle<SnowMaterial>,
    hangs: Handle<SnowMaterial>,
    flurry: Handle<FlurryMaterial>,
    sky: Handle<SquallMaterial>,
    shield: Handle<ShieldMaterial>,
    /// What has windows in it, and how bright those are as they were made.
    windows: Vec<(Handle<FrostMaterial>, LinearRgba)>,
    /// Everything that snow lies on.
    roofs: Vec<Handle<FrostMaterial>>,
    /// How bright the windows and how white the roofs were last made.
    shown: (f32, f32),
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Storm>().add_systems(Update, (weather, go, shine, refine).run_if(resource_exists::<Paints>));
}

/// The morning that is behind the storm comes up past the bunker.
pub fn sun() -> Vec3 {
    Vec3::new(0.35, 0.3, -0.9).normalize()
}

/// The color of the air, without and with the morning in it.
fn air(storm: &Storm) -> Vec3 {
    let night = Vec3::new(0.088, 0.122, 0.172) * (1.0 + 0.16 * (storm.hard - 0.6));
    night.lerp(Vec3::new(0.2, 0.16, 0.19), storm.open * (0.3 + 0.7 * storm.morning))
}

fn haze(storm: &Storm) -> DistanceFog {
    let air = air(storm);
    // Harder gusts bring more of it. Whoever fights here is at most a few hundred metres off, and has to be seen.
    let far = 330.0 - 150.0 * storm.hard;
    let density = (1.0 / far).lerp(1.0 / 9_000.0, storm.open.powf(0.35));
    DistanceFog {
        color: Color::linear_rgb(air.x, air.y, air.z),
        directional_light_color: Color::linear_rgb(0.3 * storm.morning, 0.14 * storm.morning, 0.06 * storm.morning),
        directional_light_exponent: 10.0,
        falloff: FogFalloff::Exponential { density },
    }
}

/// Smooth chance: the same place always gives the same number, from 0 to 1.
fn chance(at: Vec2) -> f32 {
    let (cell, part) = (at.floor(), at - at.floor());
    let part = part * part * (Vec2::splat(3.0) - 2.0 * part);
    let dice = |x: f32, y: f32| {
        let (x, y) = ((cell.x + x) as i32 as u32, (cell.y + y) as i32 as u32);
        let mut n = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
        n = (n ^ (n >> 15)).wrapping_mul(0xC2B2_AE3D);
        ((n ^ (n >> 13)) & 0xFFFF) as f32 / 65_535.0
    };
    let low = dice(0.0, 0.0).lerp(dice(1.0, 0.0), part.x);
    low.lerp(dice(0.0, 1.0).lerp(dice(1.0, 1.0), part.x), part.y)
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How deep the snow is in metres, between what stands at these places.
fn depth(at: Vec2, stands: &[(Vec2, Vec2)]) -> f32 {
    let (x, z) = (at.x.abs(), at.y);
    let broad = chance(at / Vec2::new(34.0, 47.0));
    let fine = chance(at / Vec2::new(7.0, 11.0) + 40.0);
    // Waves that the wind has made, across the way it blows.
    let along = at.dot(wind().xz());
    let side = at.dot(wind().xz().perp());
    let waves = (along / 3.7 + 3.0 * chance(Vec2::new(along / 30.0, side / 19.0))).sin() * 0.5 + 0.5;
    let mut deep = 1.05 + 1.1 * broad + 0.3 * fine + 0.3 * waves * broad;
    let open = smooth(LAST + 40.0, LAST - 90.0, z);
    let in_the_square =
        smooth(IN_THE_SQUARE.0 - 20.0, IN_THE_SQUARE.0 + 10.0, z) * smooth(IN_THE_SQUARE.1 + 20.0, IN_THE_SQUARE.1 - 10.0, z);
    // It lies deep against the fronts, and deeper on the side that the wind blows to.
    let front = STREET.lerp(SQUARE, in_the_square);
    let lee = if at.x > 0.0 { 1.5 } else { 1.0 };
    deep += smooth(front - 22.0, front + 2.0, x)
        * (1.5 + 2.2 * chance(Vec2::new(at.y / 21.0, 3.0 + at.x.signum())))
        * lee
        * (1.0 - open);
    // Behind whatever stands in the wind there is a long drift, and in front of it a hollow.
    for (middle, half) in stands {
        let off = at - *middle;
        let out = (off.abs() - *half).max(Vec2::ZERO);
        let near = out.length();
        if near > 40.0 {
            continue;
        }
        let behind = smooth(-0.4, 0.7, off.normalize_or_zero().dot(wind().xz()));
        deep += (2.6 * behind * (-near / 13.0).exp()) - 0.5 * (1.0 - behind) * (-near / 5.0).exp();
    }
    // The pipes under the street keep a strip of it bare, widest over the gratings.
    if z > -860.0 {
        let to_grating = ((z / GRATINGS).round() * GRATINGS - z).abs();
        let over = smooth(26.0, 12.0, to_grating);
        let wide = 2.2 + 4.0 * over + 2.2 * chance(Vec2::new(z / 9.0, 8.0));
        deep *= smooth(wide * 0.75, wide + 5.0, x);
    }
    // And so does the shield.
    let to_shield = at.distance(BUNKER.xz()) - SHIELD;
    deep *= 0.1 + 0.9 * smooth(2.0, 34.0, to_shield);
    deep.max(0.0)
}

/// Whether the finer snow of the street, the square or the open ground is here. What lies round that stays well below it.
fn is_laid(at: Vec2) -> bool {
    const INSIDE: f32 = 8.0;
    let in_the_square = at.y <= IN_THE_SQUARE.1 && at.y > IN_THE_SQUARE.0;
    let half = if in_the_square { SQUARE } else { STREET };
    at.x.abs() < half - INSIDE || (at.y < LAST - 130.0 && at.y > LAST - 660.0 && at.x.abs() < 450.0 - INSIDE)
}

/// A sheet of snow from one corner on. Its height is how deep it is, and that is what goes when something sweeps it away.
fn sheet(from: Vec2, cells: UVec2, cell: Vec2, high: impl Fn(Vec2) -> f32) -> Mesh {
    sheet_round(from, cells, cell, high, |_| false)
}

/// The same with a hole in it, where all four corners of a cell are `covered` by another sheet. Snow is the dearest paint here, and
/// what lies under more of it would be painted all the same.
fn sheet_round(from: Vec2, cells: UVec2, cell: Vec2, high: impl Fn(Vec2) -> f32, covered: impl Fn(Vec2) -> bool) -> Mesh {
    let at = |x: u32, z: u32| from + Vec2::new(x as f32, z as f32) * cell;
    let (mut positions, mut normals, mut deep) = (Vec::new(), Vec::new(), Vec::new());
    for z in 0..=cells.y {
        for x in 0..=cells.x {
            let p = at(x, z);
            let y = high(p);
            let slope = |way: Vec2| (high(p + way * cell) - high(p - way * cell)) / (2.0 * (way * cell).length());
            positions.push([p.x, y, p.y]);
            normals.push(Vec3::new(-slope(Vec2::X), 1.0, -slope(Vec2::Y)).normalize().to_array());
            deep.push([y.max(0.0), 0.0]);
        }
    }
    let wide = cells.x + 1;
    let all = (0..cells.y).flat_map(|z| (0..cells.x).map(move |x| (x, z)));
    let open =
        all.filter(|(x, z)| ![(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|(right, down)| covered(at(x + right, z + down))));
    let corners = open.map(|(x, z)| z * wide + x);
    let indices = corners.flat_map(|i| [i, i + wide, i + 1, i + 1, i + wide, i + wide + 1]).collect();
    mesh(positions, normals, deep, indices)
}

fn mesh(positions: Vec<[f32; 3]>, normals: Vec<[f32; 3]>, deep: Vec<[f32; 2]>, indices: Vec<u32>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, deep)
        .with_inserted_indices(Indices::U32(indices))
}

/// A lump of packed snow of this size round its middle, and ice that hangs from the lower edge of it on the side toward +x.
fn lump(size: Vec3, seed: u32, icicles: usize) -> Mesh {
    let ball = Sphere::new(1.0).mesh().ico(9).expect("few enough triangles");
    let ways: Vec<Vec3> = ball
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|at| at.as_float3())
        .unwrap_or_default()
        .iter()
        .map(|at| Vec3::from(*at))
        .collect();
    let indices: Vec<u32> = ball.indices().map(|all| all.iter().map(|i| i as u32).collect()).unwrap_or_default();
    let off = seed as f32 * 7.3;
    let surface = |way: Vec3| {
        let way = way.normalize();
        // Nearly a box, with everything about it rounded.
        let box_like = (way.abs().powf(5.0).element_sum()).powf(-0.2);
        let p = way * box_like * size / 2.0;
        let bumps = chance(Vec2::new(p.x + p.y * 0.6 + off, p.z + p.y * 0.5) / 5.5) * 0.7
            + chance(Vec2::new(p.x - p.y, p.z + off) / 2.1) * 0.3;
        let mut p = p + way * (bumps - 0.5) * size.min_element() * 0.42;
        // What the wind has laid over the edge curls down.
        p.y -= smooth(0.0, size.x / 2.0, p.x).powi(2) * size.y * 0.26;
        p
    };
    let (mut positions, mut normals, mut deep) = (Vec::new(), Vec::new(), Vec::new());
    for way in &ways {
        let p = surface(*way);
        let across = way.any_orthonormal_vector() * 0.05;
        let other = way.cross(across);
        let normal = (surface(*way + across) - p).cross(surface(*way + other) - p).normalize_or(*way);
        positions.push(p.to_array());
        normals.push((if normal.dot(*way) < 0.0 { -normal } else { normal }).to_array());
        deep.push([size.y, 0.0]);
    }
    let mut all = indices;
    let mut dice = Dice(seed * 91 + 5);
    for _ in 0..icicles {
        let foot = surface(Vec3::new(dice.range(0.2, 1.0), -0.75, dice.spread(1.4)));
        let (long, thick) = (1.5 + 6.5 * dice.unit() * dice.unit(), dice.range(0.16, 0.42));
        let begins = positions.len() as u32;
        for side in 0..5 {
            let round = side as f32 / 5.0 * TAU;
            let out = Vec3::new(round.cos(), 0.0, round.sin());
            positions.push((foot + out * thick + Vec3::Y * 0.5).to_array());
            normals.push((out + Vec3::NEG_Y * 0.1).normalize().to_array());
            deep.push([1.0, 1.0]);
        }
        positions.push((foot - Vec3::Y * long).to_array());
        normals.push([0.0, -1.0, 0.0]);
        deep.push([1.0, 1.0]);
        (0..5).for_each(|side| all.extend([begins + side, begins + (side + 1) % 5, begins + 5]));
    }
    mesh(positions, normals, deep, all)
}

/// The drift that a mech stands in up to its neck. It is round on top, lies against the mech on the side that the wind comes
/// from, and has slid here and there.
fn buried_mech() -> Mesh {
    let half = Vec2::splat(27.0);
    sheet(-half, UVec2::splat(72), half / 36.0, move |p| {
        let out = (p / half).length().min(1.0);
        let bend = Vec2::new(chance(p / 9.0 + 3.0), chance(p / 9.0 + 21.0)) * 5.0 - 2.5;
        let dome = |middle: Vec2, wide: Vec2, high: f32| {
            high * (1.0 - ((p + bend - middle) / wide).abs().powf(2.5).element_sum().powf(1.0 / 2.5).min(1.0).powf(2.4))
                .powf(0.75)
        };
        let body = dome(Vec2::ZERO, Vec2::new(14.5, 12.0), 15.5).max(dome(Vec2::new(-2.0, 4.0), Vec2::new(20.0, 18.0), 9.0));
        let lumps = chance(p / 4.3 + 3.0) * 1.9 + chance(p / 1.9 + 8.0) * 0.7;
        let skirt = 6.0 * (1.0 - out).powf(1.3);
        body + skirt + lumps * smooth(1.0, 0.75, out) - 0.9 * smooth(0.9, 1.0, out)
    })
}

/// A heap this wide and high, for who lies under it or what came down.
fn heap(half: Vec2, high: f32, seed: f32) -> Mesh {
    let cells = UVec2::splat(20);
    let cell = half * 2.0 / cells.as_vec2();
    sheet(-half, cells, cell, move |p| {
        let out = (p / half).length();
        let lumps = chance(p / 4.3 + seed) * 0.5 + chance(p / 1.9 - seed) * 0.16;
        let round = (1.0 - out.min(1.0).powi(2)).max(0.0).powf(0.8);
        high * round * (0.66 + 0.6 * lumps) - 0.3 * smooth(0.86, 1.0, out)
    })
}

/// A ring of broken ice round the middle, one metre from it, and one metre high.
fn crest() -> Mesh {
    const MANY: usize = 220;
    let mut dice = Dice(77);
    let (mut positions, mut normals, mut deep, mut indices) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for index in 0..MANY {
        let round = (index as f32 + dice.spread(0.3)) / MANY as f32 * TAU;
        let (out, along) = (Vec3::new(round.cos(), 0.0, round.sin()), Vec3::new(-round.sin(), 0.0, round.cos()));
        // Widths are shares of the radius, which is hundreds of metres in the end.
        let (high, wide, thick) = (dice.range(0.55, 1.25), dice.range(0.012, 0.022), 0.012);
        let corners = [
            out * (1.0 - thick) - along * wide,
            out * (1.0 - thick) + along * wide,
            out * (1.0 + thick),
            out * (1.0 + dice.range(0.0, 0.02)) + along * dice.spread(0.01) + Vec3::Y * high,
        ];
        let begins = positions.len() as u32;
        for (corner, at) in corners.into_iter().enumerate() {
            positions.push(at.to_array());
            normals.push([-out + along * (corner as f32 - 0.5), -out + along, out, Vec3::Y][corner].normalize().to_array());
            deep.push([1.0, if corner == 3 { 1.2 } else { 2.2 }]);
        }
        indices.extend([[0, 1, 3], [1, 2, 3], [2, 0, 3], [1, 0, 3], [2, 1, 3], [0, 2, 3]].iter().flatten().map(|i| begins + i));
    }
    mesh(positions, normals, deep, indices)
}

/// Everything in the air, as squares that flurry.wesl puts somewhere. Their corners hold dice, and which kind each of them is.
fn flakes() -> Mesh {
    let mut dice = Dice(2_031);
    let (mut positions, mut corners, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for (kind, many) in [(0.0, 7_000), (1.0, 420), (2.0, 420)] {
        for _ in 0..many {
            let at = [dice.unit(), dice.unit(), dice.unit()];
            let begins = positions.len() as u32;
            for corner in [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]] {
                positions.push(at);
                corners.push([corner[0] + 2.0 * kind, corner[1]]);
            }
            indices.extend([0, 1, 2, 0, 2, 3].map(|corner| begins + corner));
        }
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    mesh(positions, normals, corners, indices)
}

/// Lanterns on a line from one front to the other, this wide, for a feast that nobody came to. The line and the lanterns.
fn garland(wide: f32, sags: f32) -> [Mesh; 2] {
    let at = |part: f32| Vec3::new((part - 0.5) * wide, -sags * (1.0 - (2.0 * part - 1.0).powi(2)), 0.0);
    let (mut line, mut lanterns) = (None::<Mesh>, None::<Mesh>);
    let add = |to: &mut Option<Mesh>, one: Mesh| match to {
        Some(all) => all.merge(&one).expect("the same kind"),
        None => *to = Some(one),
    };
    for part in 0..16 {
        let (a, b) = (at(part as f32 / 16.0), at((part + 1) as f32 / 16.0));
        let turn = Quat::from_rotation_arc(Vec3::X, (b - a).normalize());
        add(&mut line, Cuboid::new(a.distance(b) + 0.1, 0.16, 0.16).mesh().build().rotated_by(turn).translated_by((a + b) / 2.0));
    }
    for index in 0..9 {
        let foot = at((index as f32 + 0.75) / 9.5) - Vec3::Y * 1.5;
        let size = Vec3::new(0.95, 1.2, 0.95);
        add(&mut lanterns, Sphere::new(1.0).mesh().ico(1).expect("few").scaled_by(size).translated_by(foot));
        add(&mut line, Cuboid::new(0.9, 0.3, 0.9).mesh().build().translated_by(foot + Vec3::Y * 1.2));
    }
    [line.expect("made above"), lanterns.expect("made above")]
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &super::Arena) -> Backdrop {
    let storm = Storm::default();
    let (swept, frame) = arena.swept.clone();
    let (ice, threads, clouds) = {
        let textures = &scenery.workshop.models.textures;
        (textures.ice.clone(), textures.own("blaze.jpg"), textures.own("clouds.png"))
    };
    let snow = |hangs: bool| ExtendedMaterial {
        base: StandardMaterial { perceptual_roughness: 0.85, ..default() },
        extension: Snow {
            settings: SnowSettings { frame, ..snow_settings(&storm, hangs) },
            maps: ice[0].clone(),
            bumps: ice[1].clone(),
            swept: swept.clone(),
        },
    };
    let (lies, hangs) = (scenery.snow.add(snow(false)), scenery.snow.add(snow(true)));

    let sky = scenery.squall.add(SquallMaterial { squall: squall(&storm), clouds, stars: scenery.sky.stars() });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky.clone());
    lights(commands, parent);

    let mut roofs = HashMap::default();
    houses(scenery, commands, parent, &mut roofs, &arena.blocks);
    ground(scenery, commands, parent, &lies, &arena.blocks);
    feast(scenery, commands, parent);

    // What hangs from the fronts, and what of it lies under them later.
    for (index, (side, at)) in shelves().enumerate() {
        let turn = Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 });
        for piece in 0..PIECES {
            let size = Vec3::new(21.0, 7.5, 12.6);
            let mesh = scenery.workshop.later(move || lump(size, (index * PIECES + piece) as u32 % 11, 9));
            commands.spawn((
                Part::Hangs(index, piece),
                Mesh3d(mesh),
                MeshMaterial3d(hangs.clone()),
                hanging(index, piece),
                ChildOf(parent),
            ));
        }
        let mesh = scenery.workshop.later(move || heap(Vec2::new(27.0, 30.0), 4.6, index as f32 * 3.1));
        let below = Transform::from_xyz(at.x - side * 16.0, 0.0, at.z).with_rotation(turn);
        commands.spawn((Part::Lies(index), Mesh3d(mesh), MeshMaterial3d(lies.clone()), below, NotShadowCaster, ChildOf(parent)));
    }
    let heaps: Vec<_> =
        (0..5).map(|index| scenery.workshop.later(move || heap(Vec2::splat(9.5), 9.0, index as f32 * 5.7))).collect();
    for index in 0..MOUNDS {
        let mesh = if index == 0 { scenery.workshop.later(buried_mech) } else { heaps[index % heaps.len()].clone() };
        commands.spawn((Part::Mound(index), Mesh3d(mesh), MeshMaterial3d(lies.clone()), Transform::default(), ChildOf(parent)));
    }
    let ring = scenery.workshop.meshes.add(crest());
    for index in 0..RINGS {
        let at = Transform::from_translation(BUNKER);
        let paint = MeshMaterial3d(hangs.clone());
        commands.spawn((Part::Ring(index), Mesh3d(ring.clone()), paint, at, NotShadowCaster, NoFrustumCulling, ChildOf(parent)));
    }

    // The bunker, the shoes that its shield stands on, and the shield.
    put(scenery, commands, parent, &mut roofs, "icehouse", Transform::from_translation(BUNKER), None);
    for index in 0..12 {
        let turn = Quat::from_rotation_y((index as f32 + 0.5) / 12.0 * TAU);
        let at = Transform::from_translation(BUNKER + turn * Vec3::Z * (SHIELD - 1.0)).with_rotation(turn);
        put(scenery, commands, parent, &mut roofs, "shield_shoe", at, None);
    }
    let shield = scenery.shields.add(ShieldMaterial { shield: Shield::default(), threads, frost: ice[0].clone() });
    let ball = scenery.workshop.meshes.add(Sphere::new(SHIELD).mesh().uv(96, 48));
    commands.spawn((
        Part::Shield,
        Mesh3d(ball),
        MeshMaterial3d(shield.clone()),
        Transform::from_translation(BUNKER),
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(parent),
    ));

    let flurry = scenery.flurries.add(FlurryMaterial { flurry: flurry(&storm) });
    let all = scenery.workshop.later(flakes);
    commands.spawn((
        Part::Flurry,
        Mesh3d(all),
        MeshMaterial3d(flurry.clone()),
        Transform::default(),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(parent),
    ));

    let bright = |paint: &Handle<FrostMaterial>| scenery.frost.get(paint).map_or(LinearRgba::BLACK, |paint| paint.base.emissive);
    let windows = ["glass"].iter().filter_map(|slot| roofs.get(*slot)).map(|paint| (paint.clone(), bright(paint))).collect();
    commands.insert_resource(Paints {
        lies,
        hangs,
        flurry,
        sky,
        shield,
        windows,
        roofs: roofs.into_values().collect(),
        shown: (-1.0, -1.0),
    });
    commands.insert_resource(storm.clone());

    let probe = heavens::probe(|way| {
        let up = way.y.clamp(0.0, 1.0);
        let sky = Vec3::new(0.2, 0.27, 0.37).lerp(Vec3::new(0.3, 0.4, 0.53), up);
        // Snow throws back nearly all of it.
        let ground = Vec3::new(0.16, 0.2, 0.26);
        let warm = Vec3::new(0.4, 0.15, 0.05) * way.dot(Vec3::new(0.0, 0.25, -0.97)).max(0.0).powi(12);
        ground.lerp(sky, ((way.y + 0.1) * 5.0).clamp(0.0, 1.0)) + warm
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 2_400.0, ..default() },
        haze: Some(haze(&storm)),
    }
}

/// How many can lie under the snow: the player, and everybody who was left here.
const MOUNDS: usize = 31;

/// Where snow hangs: the side of the street, and the middle of it. As crates/mech-sim/src/places/hearthside.rs has them.
fn shelves() -> impl Iterator<Item = (f32, Vec3)> {
    let rows = |rows: std::ops::Range<i32>, out: f32| {
        rows.flat_map(move |row| [-1.0, 1.0].map(|side| (side, Vec3::new(side * (out - 9.0), 60.0, 1_746.0 - 96.0 * row as f32))))
    };
    rows(16..19, SQUARE).chain(rows(19..24, STREET))
}

/// Where a piece of it is before it breaks.
fn hanging(index: usize, piece: usize) -> Transform {
    let (side, at) = shelves().nth(index).unwrap_or_default();
    let off = piece as f32 - (PIECES - 1) as f32 / 2.0;
    let turn = Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 });
    let lower = ((index * 7 + piece * 3) % 5) as f32 * 0.5;
    Transform::from_translation(at + Vec3::new(0.0, 3.0 - lower, off * 10.6)).with_rotation(turn)
}

/// Every building that the simulation has put here, the piers, the trams and the fountain. What is under the shield it has as
/// blocks as well, and that has a model of its own.
fn houses(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, roofs: &mut Roofs, blocks: &[Block]) {
    for block in blocks {
        let middle = (block.min + block.max) / 2.0;
        let size = block.size();
        if middle.xz().distance(BUNKER.xz()) < SHIELD {
            continue;
        }
        let at = Transform::from_translation(middle.with_y(block.min.y));
        let quarter = at.with_rotation(Quat::from_rotation_y(PI / 2.0));
        let (name, at) = match size.round().as_ivec3().to_array() {
            [26, 40, 26] => ("pier".to_string(), at),
            [52, 13 | 12, 13 | 12] => ("tram".to_string(), at),
            [13 | 12, 13 | 12, 52] => ("tram".to_string(), quarter),
            [40, 5, 40] => ("fountain".to_string(), at),
            [10, 21, 10] => continue,
            _ => (drum::building_name(size), block.stand()),
        };
        if !put(scenery, commands, parent, roofs, &name, at, None) {
            warn!("no model for {name}. art/blender/outskirts.py and hearthside.py make them.");
        }
    }
    // The rest of the city, which nobody sees before the storm is over.
    for name in ["hills", "skyline_0", "skyline_1", "skyline_2", "skyline_3", "skyline_4"] {
        put(scenery, commands, parent, roofs, name, Transform::IDENTITY, Some(Part::Beyond));
    }
    for index in 0..(FIRST_LAMP / LAMPS * 1.4) as usize {
        let z = FIRST_LAMP - LAMPS * index as f32;
        if (z - 114.0).abs() < 60.0 || z < LAST {
            continue;
        }
        for side in [-1.0, 1.0] {
            let turn = Quat::from_rotation_y(if side > 0.0 { PI } else { 0.0 });
            let at = Transform::from_xyz(side * (ASIDE + 8.0), 0.0, z).with_rotation(turn);
            put(scenery, commands, parent, roofs, "street_lamp", at, None);
        }
    }
    let mut z = (LAST / GRATINGS).round() * GRATINGS - GRATINGS * 3.0;
    while z < 1_780.0 {
        let under_something = blocks.iter().any(|block| {
            block.min.y < 1.0 && block.min.x < 3.0 && block.max.x > -3.0 && block.min.z < z + 15.0 && block.max.z > z - 15.0
        });
        if !under_something {
            put(scenery, commands, parent, roofs, "grating", Transform::from_xyz(0.0, 0.03, z), None);
        }
        z += GRATINGS;
    }
}

type Roofs = HashMap<String, Handle<FrostMaterial>>;

/// One of the models, with snow on whatever of it faces up.
fn put(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    roofs: &mut Roofs,
    name: &str,
    at: Transform,
    part: Option<Part>,
) -> bool {
    let Some(pieces) = scenery.workshop.pieces(name) else { return false };
    for (mesh, slot) in pieces {
        let mut piece = commands.spawn((Mesh3d(mesh), at, ChildOf(parent)));
        if matches!(slot.as_str(), "decal" | "lamp" | "heat" | "warning" | "hearth_lit" | "hearth_hot") {
            piece.insert((MeshMaterial3d(scenery.workshop.paint(&slot)), NotShadowCaster));
        } else {
            let (textures, scars) = (&scenery.workshop.models.textures, &scenery.workshop.scars);
            let paint = roofs.entry(slot).or_insert_with_key(|slot| {
                let mut paint = surfaces::frosted(slot, textures, scars);
                paint.extension.settings = FrostSettings { shallow: Vec4::new(0.0, 0.0, 0.0, FROSTED), ..default() };
                scenery.frost.add(paint)
            });
            piece.insert(MeshMaterial3d(paint.clone()));
        }
        if let Some(part) = part {
            piece.insert((part, NotShadowCaster, NotShadowReceiver));
        }
    }
    true
}

/// How much snow lies on what faces up, at first and after the thaw.
const FROSTED: f32 = 0.96;
const THAWED: f32 = 0.3;

/// The snow on the ground, in sheets that are left out when they aren't in sight.
fn ground(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, lies: &Handle<SnowMaterial>, blocks: &[Block]) {
    // Only what is out in the open gathers a drift of its own.
    let low = blocks.iter().filter(|block| block.min.y < 1.0 && block.size().y < 45.0 && block.size().y > 4.0);
    let low = low.filter(|block| ((block.min + block.max) / 2.0).xz().distance(BUNKER.xz()) > SHIELD);
    let stands: Vec<_> = low.map(|block| (((block.min + block.max) / 2.0).xz(), block.size().xz() / 2.0)).collect();
    let near = move |from: Vec2, size: Vec2| -> Vec<_> {
        let middle = from + size / 2.0;
        let near = |stand: &&(Vec2, Vec2)| (stand.0 - middle).abs().cmplt(size / 2.0 + stand.1 + 45.0).all();
        stands.iter().filter(near).copied().collect()
    };
    let mut lay = |mesh: Handle<Mesh>, which: Option<Sheet>| {
        let sheet = (Mesh3d(mesh), MeshMaterial3d(lies.clone()), Transform::default(), NotShadowCaster, ChildOf(parent));
        let mut sheet = commands.spawn(sheet);
        if let Some(which) = which {
            sheet.insert(which);
        }
    };
    // The street, up to where the ground opens.
    let mut finely = Vec::new();
    let mut z = 1_890.0;
    while z > LAST - 20.0 {
        let in_the_square = z <= IN_THE_SQUARE.1 && z > IN_THE_SQUARE.0;
        let half = if in_the_square { SQUARE + 6.0 } else { STREET + 6.0 };
        finely.push((Vec2::new(-half, z - 96.0), Vec2::new(half * 2.0, 96.0), 2.0));
        z -= 96.0;
    }
    let end = z;
    // The open ground round the bunker.
    for column in 0..6 {
        for row in 0..5 {
            let size = Vec2::new(150.0, 132.0);
            finely.push((Vec2::new(-450.0 + size.x * column as f32, end - size.y * (row + 1) as f32), size, 3.0));
        }
    }
    for (from, size, cell) in finely {
        let (stands, same) = (near(from, size), near(from, size));
        let mesh = scenery.workshop.later(move || {
            let cells = (size / cell).round().as_uvec2();
            sheet(from, cells, size / cells.as_vec2(), |at| depth(at, &stands))
        });
        lay(mesh, Some(Sheet { from, size, fine: true }));
        // From far off, with a rim that goes down all round, so that no gap shows where it meets a fine one.
        let mesh = scenery.workshop.later(move || {
            let cells = (size / (cell * 3.0)).round().as_uvec2();
            let cell = size / cells.as_vec2();
            sheet(from - cell, cells + 2, cell, |at| {
                let inside = (at - from).cmpge(Vec2::splat(-0.1)).all() && (at - from - size).cmple(Vec2::splat(0.1)).all();
                depth(at, &same) - if inside { 0.0 } else { 1.5 }
            })
        });
        lay(mesh, Some(Sheet { from, size, fine: false }));
    }
    // And between and behind the houses, a little lower where it meets the rest.
    for column in 0..12 {
        for row in 0..18 {
            let size = Vec2::splat(216.0);
            let from = Vec2::new(-1_296.0 + size.x * column as f32, 2_000.0 - size.y * (row + 1) as f32);
            let stands = near(from, size);
            let mesh = scenery.workshop.later(move || {
                let high = |at| depth(at, &stands) - 0.9 - if is_laid(at) { 6.0 } else { 0.0 };
                sheet_round(from, UVec2::splat(18), Vec2::splat(12.0), high, is_laid)
            });
            lay(mesh, None);
        }
    }
    let mesh = scenery.workshop.later(|| {
        let covered = |at: Vec2| at.x.abs() < 1_296.0 && at.y < 2_000.0 && at.y > 2_000.0 - 18.0 * 216.0;
        sheet_round(Vec2::splat(-9_000.0), UVec2::splat(60), Vec2::splat(300.0), |at| depth(at, &[]) - 3.0, covered)
    });
    lay(mesh, None);
}

/// A piece of the street or the open ground. Each is there twice: finely for whoever is near, and coarsely.
#[derive(Component)]
struct Sheet {
    from: Vec2,
    size: Vec2,
    fine: bool,
}

/// How near somebody has to be to see every wave in the snow. From further off its triangles are thinner than a dot of the screen,
/// and each of them would be painted as if it were four times that.
const FINE: f32 = 160.0;

/// Shows each piece of ground finely or coarsely.
fn refine(eye: Single<&GlobalTransform, crate::voyage::Main>, mut sheets: Query<(&Sheet, &mut Visibility)>) {
    let eye = eye.translation();
    for (sheet, mut visibility) in &mut sheets {
        let nearest = eye.xz().clamp(sheet.from, sheet.from + sheet.size);
        let near = nearest.extend(0.0).distance(eye.xz().extend(eye.y)) < FINE;
        visibility.set_if_neq(if near == sheet.fine { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Lanterns from front to front, and the city's lamps.
fn feast(scenery: &mut Scenery, commands: &mut Commands, parent: Entity) {
    let [line, lanterns] = garland(112.0, 9.0).map(|mesh| scenery.workshop.meshes.add(mesh));
    let wire = scenery.workshop.paint("hearth_dark");
    let glow = scenery.workshop.paint("hearth_lit");
    for row in 1..24 {
        let z = 1_746.0 - 96.0 * row as f32;
        if (15..20).contains(&row) || row % 2 == 0 {
            continue;
        }
        let lean = ((row * 5) % 7) as f32 * 0.035 - 0.1;
        let at = Transform::from_xyz(0.0, 50.0 + (row % 3) as f32 * 4.0, z).with_rotation(Quat::from_rotation_y(lean));
        commands.spawn((Mesh3d(line.clone()), MeshMaterial3d(wire.clone()), at, NotShadowCaster, ChildOf(parent)));
        commands.spawn((Mesh3d(lanterns.clone()), MeshMaterial3d(glow.clone()), at, NotShadowCaster, ChildOf(parent)));
    }
    for index in 0..LIT {
        let light =
            PointLight { color: Color::linear_rgb(1.0, 0.56, 0.24), range: 80.0, radius: 0.8, intensity: 0.0, ..default() };
        commands.spawn((Lamp(index), light, Transform::default(), ChildOf(parent)));
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        Light::Key,
        DirectionalLight { shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 3, first_cascade_far_bound: 55.0, maximum_distance: 620.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default(),
        ChildOf(parent),
    ));
    commands.spawn((Light::Fill, DirectionalLight::default(), Transform::default(), ChildOf(parent)));
}

fn snow_settings(storm: &Storm, hangs: bool) -> SnowSettings {
    SnowSettings {
        wind: Vec4::new(storm.blown.dot(wind()), wind().x, wind().z, (storm.hard * 1.15).min(1.0) * (1.0 - storm.open)),
        melt: Vec4::new(storm.thaw.unwrap_or(-1.0e6), 0.12, if hangs { 1.0 } else { 0.0 }, storm.lamps),
        place: Vec4::new(BUNKER.x, BUNKER.z, LAST, FIRST_LAMP + 1.0),
        frame: Vec4::ZERO,
    }
}

fn squall(storm: &Storm) -> [Vec4; 3] {
    [
        air(storm).extend(storm.blown.length()),
        BUNKER.with_y(40.0).extend(storm.hot),
        Vec4::new(storm.open, storm.morning, 0.0, 0.0),
    ]
}

fn flurry(storm: &Storm) -> [Vec4; 3] {
    let color = Vec3::new(0.4, 0.47, 0.56).lerp(Vec3::new(0.8, 0.62, 0.52), storm.morning);
    let many = (0.45 + 0.55 * storm.hard).lerp(0.16, smooth(0.0, 0.25, storm.open));
    [storm.blown.extend(storm.hard * (1.0 - storm.open)), color.extend(many), storm.passes.extend(0.0)]
}

/// The air, the light and every paint that the storm changes.
fn weather(
    storm: Res<Storm>,
    mut paints: ResMut<Paints>,
    (mut snow, mut flurries): (ResMut<Assets<SnowMaterial>>, ResMut<Assets<FlurryMaterial>>),
    (mut skies, mut shields): (ResMut<Assets<SquallMaterial>>, ResMut<Assets<ShieldMaterial>>),
    mut frost: ResMut<Assets<FrostMaterial>>,
    mut suns: Query<(&Light, &mut DirectionalLight, &mut Transform)>,
    mut views: Query<&mut DistanceFog, crate::voyage::Main>,
) {
    // The air of wherever one is by now is none of its business.
    if suns.is_empty() {
        return;
    }
    for (paint, hangs) in [(&paints.lies, false), (&paints.hangs, true)] {
        if let Some(mut paint) = snow.get_mut(paint) {
            let frame = paint.extension.settings.frame;
            paint.extension.settings = SnowSettings { frame, ..snow_settings(&storm, hangs) };
        }
    }
    if let Some(mut paint) = flurries.get_mut(&paints.flurry) {
        paint.flurry = flurry(&storm);
    }
    if let Some(mut paint) = skies.get_mut(&paints.sky) {
        paint.squall = squall(&storm);
    }
    if let (Some(mut paint), Some(shield)) = (shields.get_mut(&paints.shield), storm.shield) {
        paint.shield = shield;
    }
    // The houses take long to paint anew, so that is done in steps.
    let step = |x: f32| (x * 24.0).round() / 24.0;
    let roofs = step(storm.thaw.map_or(0.0, |far| smooth(300.0, 2_200.0, far)));
    // With the heat back, more and more windows light up, and brighter than they have been all night.
    let back = storm.thaw.map_or(0.0, |far| smooth(200.0, 1_500.0, far));
    let shown = (step(storm.lamps * (1.0 + 2.6 * back)), roofs);
    if shown != paints.shown {
        if roofs != paints.shown.1 {
            for paint in &paints.roofs {
                if let Some(mut paint) = frost.get_mut(paint) {
                    paint.extension.settings.shallow.w = FROSTED.lerp(THAWED, roofs);
                }
            }
        }
        for (paint, bright) in &paints.windows {
            if let Some(mut paint) = frost.get_mut(paint) {
                paint.base.emissive = *bright * (0.55 * shown.0);
            }
        }
        paints.shown = shown;
    }
    for mut fog in &mut views {
        *fog = haze(&storm);
    }
    let day = storm.open * storm.morning;
    for (light, mut now, mut place) in &mut suns {
        let (color, strong, from) = match light {
            Light::Key => {
                let from = Vec3::new(-0.5, 0.95, 0.34).normalize().lerp(sun(), smooth(0.1, 0.9, storm.open)).normalize();
                (Vec3::new(0.62, 0.78, 1.0).lerp(Vec3::new(1.0, 0.6, 0.34), day), 2_600.0.lerp(17_000.0, day), from)
            }
            Light::Fill => (Vec3::new(0.5, 0.68, 1.0), 1_100.0.lerp(2_600.0, day), Vec3::new(0.55, 0.5, 0.65)),
        };
        now.color = Color::linear_rgb(color.x, color.y, color.z);
        now.illuminance = strong;
        let turned = Transform::default().looking_to(-from.normalize(), Vec3::Y);
        place.set_if_neq(turned);
    }
}

/// Everything that falls, bursts, or is gone.
fn go(storm: Res<Storm>, mut parts: Query<(&Part, &mut Transform, &mut Visibility)>) {
    for (part, mut place, mut visibility) in &mut parts {
        let (at, shows) = match *part {
            Part::Hangs(index, piece) => {
                let still = hanging(index, piece);
                match storm.shelves.get(index).copied().flatten() {
                    None => (still, true),
                    Some(since) => {
                        // It breaks in the middle first, and turns over as it comes.
                        let late = (piece as f32 - 2.0).abs() * 0.05;
                        let own = ((index * 5 + piece * 3) % 7) as f32 / 7.0;
                        let part = ((since - late) / (FALLS - late)).max(0.0);
                        let fall = still.translation.y * part * part;
                        let out = still.rotation * Vec3::X * 7.0 * part;
                        let turn = Quat::from_rotation_z(-(0.5 + 0.9 * own) * part) * Quat::from_rotation_x((own - 0.5) * part);
                        let at = still.translation + out - Vec3::Y * fall;
                        (Transform { translation: at, rotation: still.rotation * turn, ..still }, at.y > -2.0)
                    }
                }
            }
            Part::Lies(index) => {
                let since = storm.shelves.get(index).copied().flatten().map_or(0.0, |since| since - FALLS * 0.86);
                let risen = smooth(0.0, 0.22, since);
                // It settles once it is down.
                let settled = 1.0 - 0.22 * smooth(0.2, 5.0, since);
                (place.with_scale(Vec3::new(1.0, (risen * settled).max(0.01), 1.0)), since > 0.0)
            }
            Part::Mound(index) => match storm.mounds.get(index) {
                Some((at, true)) => {
                    (Transform::from_translation(*at).with_rotation(Quat::from_rotation_y(index as f32 * 2.1)), true)
                }
                _ => (*place, false),
            },
            Part::Ring(index) => match storm.rings.get(index) {
                Some((far, left)) => {
                    let high = 8.5 * smooth(0.0, 0.25, *left);
                    (place.with_scale(Vec3::new(*far, high.max(0.01), *far)), *left > 0.0)
                }
                None => (*place, false),
            },
            Part::Shield => (*place, storm.shield.is_some_and(|shield| shield.life.w < 1.0)),
            Part::Flurry => (*place, true),
            Part::Beyond => (*place, storm.open > 0.0),
        };
        visibility.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
        place.set_if_neq(at);
    }
}

/// A few of the lamps light whoever walks by. Those behind are put out and lit again further on.
fn shine(
    storm: Res<Storm>,
    eye: Single<&GlobalTransform, crate::voyage::Main>,
    mut lamps: Query<(&Lamp, &mut PointLight, &mut Transform)>,
) {
    let eye = eye.translation();
    let rows = LIT / 2;
    let nearest = ((FIRST_LAMP - eye.z + 30.0) / LAMPS).round() as i32;
    for (Lamp(index), mut light, mut place) in &mut lamps {
        let side = if index % 2 == 0 { -1.0 } else { 1.0 };
        let own = (index / 2) as i32;
        // The one of every three rows that is its own, and nearest.
        let row = nearest + (own - nearest).rem_euclid(rows as i32) - i32::from((own - nearest).rem_euclid(rows as i32) == 2) * 3;
        let z = FIRST_LAMP - LAMPS * row as f32;
        let stands = row >= 0 && z > LAST && (z - 114.0).abs() > 60.0;
        let far = (z - eye.z).abs();
        let strong = if stands { storm.lamps * smooth(150.0, 90.0, far) } else { 0.0 };
        let intensity = 3.4e7 * strong;
        if light.intensity != intensity {
            light.intensity = intensity;
        }
        place.set_if_neq(Transform::from_xyz(side * ASIDE, LAMP_UP - 1.5, z));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever walks up the street has the dark strip of the pipes before them, and deep snow to either side.
    #[test]
    fn the_street_is_bare_over_the_pipes_and_deep_at_the_fronts() {
        for z in (-500..1_700).step_by(37) {
            let z = z as f32;
            assert!(depth(Vec2::new(0.0, z), &[]) < 0.1, "{z}");
            if !(-60.0..290.0).contains(&z) {
                assert!(depth(Vec2::new(STREET, z), &[]) > 2.0, "{z}");
            }
        }
    }

    #[test]
    fn nothing_hangs_from_where_there_is_no_front() {
        assert_eq!(shelves().count(), 16);
        assert!(shelves().all(|(side, at)| at.x.signum() == side));
    }
}
