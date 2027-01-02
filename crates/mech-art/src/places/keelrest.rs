//! Keelrest: a harbour for submarines on the floor of a sea, in water that swallows all light but what its lamps, its mines and the
//! player's own lamp give, and the last of its submarines, which still hunts over it. The game says in [`Deep`] what goes on, and
//! everything here follows from that.
//!
//! What was built comes from art/blender/keelrest.py. The ground, the cliffs and the rocks are made when the place is built, and never
//! come further in than what the simulation has there. What changes from one moment to the next and is seen on every surface, such as
//! the rings of the sonar, goes into the picture that mantle.rs keeps, where undersea.wesl finds it.

use super::{Backdrop, Block, Picture, Scenery};
use crate::{
    fx::Dice,
    heavens, shadows,
    surfaces::{self, Kind, Textures, lit, works},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::{primitives::Aabb, visibility::NoFrustumCulling},
    light::{GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    pbr::ExtendedMaterial,
    platform::collections::HashMap,
    prelude::*,
};
pub use mech_paints::keelrest::{
    FathomsMaterial, Motes, MotesMaterial, Pens, PensMaterial, Seabed, SeabedMaterial, SeabedSettings, ShaftMaterial,
};
use std::f32::consts::{PI, TAU};

pub(super) const PICTURES: [Picture; 1] = [("clouds.png", Kind::Numbers)];

/// As crates/mech-sim/src/places/keelrest.rs has them: the middle of the basin, where the ground ends and the trench begins, how deep
/// that is, and how high the cliffs are and the surface is.
pub const BASIN: Vec3 = Vec3::new(0.0, 0.0, -640.0);
const TRENCH: f32 = -1_330.0;
const DEEP: f32 = -260.0;
const CLIFF: f32 = 150.0;
pub const SURFACE: f32 = 1_140.0;
/// The color of water with nothing in it. undersea.wesl has the same.
pub const WATER: Vec3 = Vec3::new(0.0085, 0.041, 0.051);
/// What is left of a light after a metre of water goes down by this much: red first. The effects, which the haze doesn't know of, go by
/// the same.
pub const SWALLOWS: Vec3 = Vec3::new(0.0098, 0.0042, 0.0036);
/// The lamps of the road: how many, where the first is and how far apart they are. seabed.wesl has the same.
const LAMPS: usize = 16;
const FIRST: f32 = 1_420.0;
const APART: f32 = 78.0;
/// How high the light of one is.
const LAMP_UP: f32 = 13.0;
/// How many of them light more than the ground.
const LIT: usize = 3;
/// How many of each there can be at a time.
pub const RISERS: usize = 6;
pub const TORPEDOES: usize = 8;
pub const CHARGES: usize = 12;
/// Where the submarine's lengths are joined, from its middle toward its stern.
const JOINTS: [f32; 3] = [-72.0, 4.0, 86.0];
/// Its two great lamps and the ones in its belly, as its model has them.
pub const EYES: [Vec3; 2] = [Vec3::new(-11.6, 3.0, -168.0), Vec3::new(11.6, 3.0, -168.0)];
pub const BELLY: [Vec3; 3] = [Vec3::new(0.0, -19.0, -20.0), Vec3::new(0.0, -19.0, -52.0), Vec3::new(0.0, -19.0, 40.0)];
/// Seconds after the last hit at which each of its lengths gives in, from the bow on. Its lamps go out with it.
pub const GIVES_IN: [f32; 4] = [6.4, 4.7, 3.3, 7.6];

pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    Some(match name {
        "abyss" => works(t, Vec3::new(0.06, 0.082, 0.088), 0.62, 0.35),
        "abyss_dark" => works(t, Vec3::new(0.024, 0.029, 0.031), 0.66, 0.4),
        "abyss_belly" => works(t, Vec3::new(0.2, 0.042, 0.026), 0.72, 0.15),
        "abyss_trim" => works(t, Vec3::new(0.27, 0.22, 0.125), 0.55, 0.3),
        "wreck" => works(t, Vec3::new(0.12, 0.092, 0.07), 0.85, 0.1),
        "rest" => works(t, Vec3::new(0.16, 0.175, 0.165), 0.85, 0.05),
        "rest_dark" => works(t, Vec3::new(0.06, 0.066, 0.064), 0.8, 0.2),
        "rest_trim" => works(t, Vec3::new(0.36, 0.235, 0.05), 0.75, 0.1),
        "mine" => works(t, Vec3::new(0.072, 0.078, 0.082), 0.6, 0.5),
        "mine_trim" => works(t, Vec3::new(0.11, 0.1, 0.09), 0.6, 0.5),
        "abyss_lit" => lit(Vec3::new(1.5, 2.6, 2.1)),
        "abyss_eye" => lit(Vec3::new(9.0, 10.5, 9.0)),
        "abyss_sonar" => lit(Vec3::new(0.8, 6.0, 5.0)),
        "rest_lamp" => lit(Vec3::new(6.5, 4.1, 1.9)),
        "mine_lit" => lit(Vec3::new(8.0, 0.7, 0.12)),
        _ => return None,
    })
}

/// A ring of sound on its way out.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub at: Vec3,
    pub far: f32,
    /// Whether torpedoes come after it, and how much of it is left, from 0 to 1.
    pub armed: bool,
    pub left: f32,
}

/// The submarine.
#[derive(Clone, Copy, Debug)]
pub struct Hull {
    pub at: Transform,
    pub speed: f32,
    /// How bright its lamps are, and how much of what lives in the water lights up round it, from 0 to 1.
    pub lamps: f32,
    pub glows: f32,
    /// How far its screw has turned.
    pub turned: f32,
    /// Seconds since it was hit for the last time.
    pub sinks: Option<f32>,
}

/// What goes on down there. The game says so in every frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Deep {
    /// Seconds.
    pub now: f32,
    /// How bright the lamps along the road are, how bright the day far above is, and how bright the submarine's mouth.
    pub lamps: f32,
    pub day: f32,
    pub calls: f32,
    /// How far from the middle of the basin everything that lives there has lit up.
    pub alive: f32,
    pub rings: Vec<Ring>,
    pub hull: Option<Hull>,
    /// The player's own lamp: where, which way, and how bright.
    pub lamp: Option<(Vec3, Vec3, f32)>,
    /// How far the water has carried what is in it, and how the eye moves against that.
    pub drift: Vec3,
    pub passes: Vec3,
    /// Where something stirs the water, and how far round. The player is the first.
    pub stirs: [Vec4; 6],
    /// The mines on their chains, and whether each is still there. Then the cradles, and whether there is one in each.
    pub mines: Vec<(Vec3, bool)>,
    pub cradles: Vec<(Vec3, bool)>,
    pub risers: Vec<Vec3>,
    /// Torpedoes, and which way each goes.
    pub torpedoes: Vec<(Vec3, Vec3)>,
    pub charges: Vec<Vec3>,
    /// Where the lamps of the road are. The place says so itself.
    pub road: Vec<Vec3>,
}

/// What moves or goes.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) enum Part {
    /// One of the submarine's lengths, from the bow on, and its screw.
    Length(usize),
    Screw,
    /// The light and the cone of one of its eyes, and the cones under its belly.
    Eye(usize),
    EyeShaft(usize),
    BellyShaft(usize),
    Headlamp,
    HeadShaft,
    Mine(usize),
    Chain(usize),
    Cradled(usize),
    Riser(usize),
    Torpedo(usize),
    Charge(usize),
    Motes,
    /// One of the few lamps of the road that light more than the ground.
    Lamp(usize),
    /// Light from the surface, which is only there on the way down.
    Day,
}

/// The paints that change.
#[derive(Resource)]
struct Paints {
    motes: Handle<MotesMaterial>,
    water: Handle<FathomsMaterial>,
    pens: Handle<PensMaterial>,
    eyes: Handle<ShaftMaterial>,
    belly: Handle<ShaftMaterial>,
    head: Handle<ShaftMaterial>,
    day: Handle<ShaftMaterial>,
    /// Where the lamps of the road are, and the corners of the rocks in the basin, which a ring of sound doesn't get through.
    lamps: Vec<Vec4>,
    rocks: Vec<Vec4>,
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Deep>().add_systems(Update, (pour, go).run_if(resource_exists::<Paints>));
}

/// Toward the day, which is straight up and a long way off.
pub fn sun() -> Vec3 {
    Vec3::new(0.12, 0.98, 0.16).normalize()
}

fn haze() -> DistanceFog {
    DistanceFog {
        color: Color::linear_rgb(WATER.x, WATER.y, WATER.z),
        directional_light_color: Color::NONE,
        directional_light_exponent: 8.0,
        falloff: FogFalloff::Atmospheric { extinction: SWALLOWS, inscattering: SWALLOWS },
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

/// A mesh of these corners, with normals that go by the triangles round each.
fn mesh(positions: Vec<[f32; 3]>, indices: Vec<u32>) -> Mesh {
    let corners = vec![[0.0, 0.0]; positions.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
        .with_inserted_indices(Indices::U32(indices))
        .with_computed_smooth_normals()
}

/// Rows of corners, each as long as the others, with a skin over them.
fn skin(rows: &[Vec<Vec3>], turned: bool) -> Mesh {
    let wide = rows[0].len() as u32;
    let positions = rows.iter().flatten().map(Vec3::to_array).collect();
    let cells = (0..rows.len() as u32 - 1).flat_map(|row| (0..wide - 1).map(move |column| row * wide + column));
    let of = |i: u32| {
        if turned {
            [i, i + 1, i + wide, i + 1, i + wide + 1, i + wide]
        } else {
            [i, i + wide, i + 1, i + 1, i + wide, i + wide + 1]
        }
    };
    mesh(positions, cells.flat_map(of).collect())
}

/// The edge of the open ground on one side, from +z on, as the simulation has it: in steps.
fn edge(blocks: &[Block], left: bool) -> Vec<Vec2> {
    let cliffs = blocks.iter().filter(|block| block.max.y == CLIFF && block.min.y == 0.0);
    let mut steps: Vec<(f32, f32, f32)> = cliffs
        .filter(|block| (block.min.x < -1_000.0) == left)
        .map(|block| (block.max.z, block.min.z, if left { block.max.x } else { block.min.x }))
        .collect();
    steps.sort_by(|a, b| b.0.total_cmp(&a.0));
    steps.iter().flat_map(|(from, to, x)| [Vec2::new(*x, *from), Vec2::new(*x, *to)]).collect()
}

/// The same with a corner at least every few metres.
fn finer(line: &[Vec2]) -> Vec<Vec2> {
    const MOST: f32 = 6.5;
    let mut all = Vec::new();
    for pair in line.windows(2) {
        let long = pair[0].distance(pair[1]);
        let many = (long / MOST).ceil().max(1.0) as usize;
        if long > 0.01 {
            all.extend((0..many).map(|part| pair[0].lerp(pair[1], part as f32 / many as f32)));
        }
    }
    all.extend(line.last());
    all
}

/// The cliff along a side. It stands where the simulation has it, or behind that, and goes on over its top for a bit.
fn cliff(line: &[Vec2], left: bool) -> Mesh {
    const ROWS: [f32; 14] = [-3.0, 3.0, 9.0, 17.0, 27.0, 39.0, 52.0, 66.0, 81.0, 96.0, 111.0, 125.0, 138.0, 149.0];
    /// Out over the top: how far, and how high.
    const OVER: [(f32, f32); 4] = [(7.0, 153.0), (17.0, 154.0), (30.0, 152.0), (46.0, 147.0)];
    let along: Vec<f32> = line
        .iter()
        .scan((0.0, line[0]), |(gone, last), at| {
            *gone += last.distance(*at);
            *last = *at;
            Some(*gone)
        })
        .collect();
    // Into the rock, round every corner.
    let into = |index: usize| {
        let (from, to) = (line[index.saturating_sub(2)], line[(index + 2).min(line.len() - 1)]);
        let way = (to - from).normalize_or(Vec2::NEG_Y);
        let out = Vec2::new(way.y, -way.x);
        if left { out } else { -out }
    };
    let side = if left { 0.0 } else { 500.0 };
    let deep = |at: f32, y: f32| {
        let broad = chance(Vec2::new(at / 31.0 + side, y / 47.0));
        let pillars = chance(Vec2::new(at / 9.0 + side, y / 80.0 + 7.0));
        let fine = chance(Vec2::new(at / 4.2, y / 6.0 + side));
        // Ledges where a softer layer has gone.
        let ledge = smooth(0.35, 0.5, (y / 37.0 + broad * 0.6).fract()) * smooth(1.0, 0.85, (y / 37.0 + broad * 0.6).fract());
        let foot = smooth(-3.0, 16.0, y);
        0.4 + foot * (broad * 6.0 + pillars * 5.5 + fine * 1.6 + ledge * 3.0) + smooth(110.0, 150.0, y) * 5.0
    };
    let mut rows: Vec<Vec<Vec3>> = ROWS
        .iter()
        .map(|y| {
            let place = |index: usize| {
                let at = line[index] + into(index) * deep(along[index], *y);
                Vec3::new(at.x, *y, at.y)
            };
            (0..line.len()).map(place).collect()
        })
        .collect();
    for (far, high) in OVER {
        let place = |index: usize| {
            let at = line[index] + into(index) * (deep(along[index], 150.0) + far);
            let bumps = chance(at / 23.0) * 9.0 + chance(at / 8.0) * 3.0;
            Vec3::new(at.x, high + bumps * smooth(0.0, 20.0, far) * smooth(50.0, 30.0, far), at.y)
        };
        rows.push((0..line.len()).map(place).collect());
    }
    skin(&rows, left)
}

/// How far the open ground reaches to the left and to the right here.
fn sides(z: f32, edges: &[Vec<Vec2>; 2]) -> (f32, f32) {
    let at = |line: &[Vec2]| {
        let index = line.partition_point(|corner| corner.y > z).min(line.len() - 1);
        line[index].x
    };
    (at(&edges[0]), at(&edges[1]))
}

/// How high the silt lies. Whoever stands on it stands at 0, so out in the open it is never far from that.
fn silt(at: Vec2, edges: &[Vec<Vec2>; 2], stands: &[(Vec2, Vec2)]) -> f32 {
    let waves = chance(at / 21.0) * 0.5 + chance(at / 7.3 + 9.0) * 0.22 - 0.42;
    let (left, right) = sides(at.y, edges);
    let near = (at.x - left).min(right - at.x);
    // It has slid down from the rock, and lies against whatever stands in it.
    let mut high = waves + 4.5 * smooth(13.0, -3.0, near) * (0.5 + chance(at / 13.0));
    for (middle, half) in stands {
        let out = ((at - *middle).abs() - *half).max(Vec2::ZERO).length();
        high += 2.2 * (1.0 - out / 9.0).max(0.0).powi(2) * (0.4 + chance(at / 6.0));
    }
    // The edge over the trench is broken.
    high - 3.5 * smooth(TRENCH + 9.0, TRENCH, at.y) * chance(Vec2::new(at.x / 8.0, 2.0))
}

/// A boulder that fills this much room.
fn boulder(size: Vec3, seed: f32) -> Mesh {
    let ball = Sphere::new(1.0).mesh().ico(14).expect("few enough triangles");
    let ways = ball.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|at| at.as_float3()).unwrap_or_default();
    let indices = ball.indices().map(|all| all.iter().map(|i| i as u32).collect()).unwrap_or_default();
    let place = |way: &[f32; 3]| {
        let way = Vec3::from(*way).normalize();
        let boxed = way.abs().powf(6.0).element_sum().powf(-1.0 / 6.0);
        let half = Vec3::new(size.x / 2.0, size.y * 0.62, size.z / 2.0);
        let p = way * boxed * half;
        let n = chance(Vec2::new(p.x + p.y * 0.7 + seed * 31.0, p.z - p.y * 0.4) / 13.0) * 0.6
            + chance(Vec2::new(p.x - p.y + seed * 17.0, p.z + p.y) / 5.0) * 0.28
            + chance(Vec2::new(p.x * 0.4 + p.y * 2.0, p.z * 0.4 + seed * 5.0) / 6.0) * 0.3;
        let p = p * (1.02 - 0.22 * n) + Vec3::Y * size.y * 0.38;
        [p.x, p.y, p.z]
    };
    mesh(ways.iter().map(place).collect(), indices)
}

/// A cone with its tip at the origin, toward -z, one metre long and with a radius of one at its end.
fn cone() -> Mesh {
    const ROUND: u32 = 28;
    const ROWS: [f32; 6] = [0.0, 0.04, 0.15, 0.35, 0.65, 1.0];
    let (mut positions, mut normals, mut corners) = (Vec::new(), Vec::new(), Vec::new());
    for along in ROWS {
        for side in 0..=ROUND {
            let turn = side as f32 / ROUND as f32 * TAU;
            positions.push([turn.cos() * along, turn.sin() * along, -along]);
            // Straight out, whatever its shape: it is stretched later.
            normals.push([turn.cos(), turn.sin(), 0.0]);
            corners.push([side as f32 / ROUND as f32, along]);
        }
    }
    let wide = ROUND + 1;
    let cells = (0..ROWS.len() as u32 - 1).flat_map(|row| (0..ROUND).map(move |side| row * wide + side));
    let indices = cells.flat_map(|i| [i, i + 1, i + wide, i + 1, i + wide + 1, i + wide]).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
        .with_inserted_indices(Indices::U32(indices))
}

/// What drifts in the water, as squares that motes.wesl puts somewhere. Their corners hold dice, and which kind each of them is.
fn specks() -> Mesh {
    let mut dice = Dice(7_411);
    let (mut positions, mut corners, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for (kind, many) in [(0.0, 5_200), (1.0, 260), (2.0, 5_000)] {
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
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
        .with_inserted_indices(Indices::U32(indices))
}

/// Sea pens at these places. See pens.wesl for what its corners hold.
fn pens(feet: &[Vec2], seed: u32) -> Mesh {
    /// How far up each ring of corners is, and how wide.
    const RINGS: [(f32, f32); 6] = [(0.0, 0.11), (0.35, 0.085), (0.7, 0.06), (0.86, 0.06), (0.93, 0.27), (1.0, 0.02)];
    let mut dice = Dice(seed);
    let (mut positions, mut normals, mut corners, mut indices) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for foot in feet {
        let (own, high, turn) = (dice.unit(), 2.4 + 5.2 * dice.unit() * dice.unit(), dice.range(0.0, TAU));
        let begins = positions.len() as u32;
        for (up, wide) in RINGS {
            for side in 0..3 {
                let turn = turn + side as f32 / 3.0 * TAU;
                let wide = wide * (0.7 + high * 0.12);
                positions.push([turn.cos() * wide, up * high, turn.sin() * wide]);
                normals.push([foot.x / 1_000.0, 0.0, foot.y / 1_000.0]);
                corners.push([up, own]);
            }
        }
        for ring in 0..RINGS.len() as u32 - 1 {
            for side in 0..3 {
                let (a, b) = (begins + ring * 3 + side, begins + ring * 3 + (side + 1) % 3);
                indices.extend([a, a + 3, b, b, a + 3, b + 3]);
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
        .with_inserted_indices(Indices::U32(indices))
}

/// What stands on the ground, by what its block looks like.
enum Stands {
    Post,
    Pier,
    Wreck,
    Rock,
}

fn what(block: &Block) -> Option<Stands> {
    let size = block.size().round().as_ivec3();
    Some(match size.to_array() {
        [12, 92, 12] => Stands::Post,
        [44, 12, 380] => Stands::Pier,
        [_, 18..=24, _] => Stands::Wreck,
        [_, 28..=38, _] => Stands::Rock,
        _ => return None,
    })
}

/// The lamps of the road: to its left and right by turns, a little way off its middle and not in anything.
fn road_lamps(edges: &[Vec<Vec2>; 2], stands: &[(Vec2, Vec2)]) -> Vec<(Vec3, f32)> {
    let free = |at: Vec2| !stands.iter().any(|(middle, half)| ((at - *middle).abs() - *half).max_element() < 4.0);
    (0..LAMPS)
        .map(|index| {
            let z = FIRST - APART * index as f32;
            let (left, right) = sides(z, edges);
            let side = if index % 2 == 0 { -1.0 } else { 1.0 };
            let middle = ((left + right) / 2.0).clamp(-60.0, 60.0);
            let out = ((right - left) / 2.0 - 12.0).min(30.0);
            let tries = [0.0, -6.0, -12.0, 6.0, 12.0, -18.0];
            let place = tries.iter().map(|more| Vec2::new(middle + side * (out + more), z)).find(|at| free(*at));
            let at = place.unwrap_or(Vec2::new(middle + side * out, z));
            (Vec3::new(at.x, 0.0, z), side)
        })
        .collect()
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &super::Arena) -> Backdrop {
    let (swept, frame) = arena.swept.clone();
    let clouds = scenery.workshop.models.textures.own("clouds.png");
    let edges = [true, false].map(|left| edge(&arena.blocks, left));
    let stands: Vec<(Vec2, Vec2)> = arena
        .blocks
        .iter()
        .filter(|block| what(block).is_some())
        .map(|block| (((block.min + block.max) / 2.0).xz(), block.size().xz() / 2.0))
        .collect();
    let mut paints = Coats { made: HashMap::default(), frame, swept: swept.clone() };

    let water = scenery.fathoms.add(FathomsMaterial { fathoms: Vec4::ZERO, clouds: clouds.clone() });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, water.clone());

    ground(scenery, commands, parent, &mut paints, &edges, &stands);
    let lamps = road_lamps(&edges, &stands);
    for (at, side) in &lamps {
        let turn = Quat::from_rotation_y(if *side > 0.0 { PI } else { 0.0 });
        put(scenery, commands, parent, &mut paints, "road_lamp", Transform::from_translation(*at).with_rotation(turn), None, 1.0);
    }
    built(scenery, commands, parent, &mut paints, &arena.blocks);
    let light_of = |(at, side): &(Vec3, f32)| *at + Vec3::new(-side * 6.4, LAMP_UP, 0.0);
    let lamps: Vec<Vec4> = lamps.iter().map(|lamp| light_of(lamp).extend(1.0)).collect();
    let rocks = arena.blocks.iter().filter(|block| matches!(what(block), Some(Stands::Rock)));
    let rocks = rocks.flat_map(|block| [block.min.extend(0.0), block.max.extend(0.0)]).collect();

    // The submarine.
    for (index, name) in ["hunter_bow", "hunter_fore", "hunter_aft", "hunter_stern"].into_iter().enumerate() {
        put(scenery, commands, parent, &mut paints, name, Transform::default(), Some(Part::Length(index)), 0.5);
    }
    put(scenery, commands, parent, &mut paints, "hunter_screw", Transform::default(), Some(Part::Screw), 0.3);

    let cone = scenery.workshop.meshes.add(cone());
    let mut shaft = |color: Vec3, long: f32, smoky: f32, near: f32| {
        let shaft = [color.extend(0.0), Vec4::new(long, smoky, near, 0.0)];
        scenery.shafts.add(ShaftMaterial { shaft, clouds: clouds.clone() })
    };
    let eyes = shaft(Vec3::new(0.62, 1.0, 0.86), 300.0, 0.7, 40.0);
    let belly = shaft(Vec3::new(0.62, 1.0, 0.86), 130.0, 0.7, 40.0);
    let head = shaft(Vec3::new(0.66, 0.9, 1.0), 170.0, 0.6, 34.0);
    let day = shaft(Vec3::new(0.2, 0.9, 0.95), 640.0, 1.0, 60.0);
    let mut shine = |part: Part, paint: &Handle<ShaftMaterial>, at: Transform| {
        commands.spawn((
            part,
            Mesh3d(cone.clone()),
            MeshMaterial3d(paint.clone()),
            at,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    };
    (0..EYES.len()).for_each(|index| shine(Part::EyeShaft(index), &eyes, Transform::default()));
    (0..BELLY.len()).for_each(|index| shine(Part::BellyShaft(index), &belly, Transform::default()));
    shine(Part::HeadShaft, &head, Transform::default());
    // The day comes down in a few places over where the player starts.
    for (x, z, wide, lean) in
        [(-60.0, 1_360.0, 46.0, 0.08), (70.0, 1_250.0, 34.0, -0.03), (-10.0, 1_120.0, 52.0, 0.05), (44.0, 1_430.0, 26.0, 0.1)]
    {
        let from = Vec3::new(x - lean * 500.0, 560.0, z + 40.0);
        let way = (Vec3::new(x, -80.0, z) - from).normalize();
        shine(
            Part::Day,
            &day,
            Transform::from_translation(from).looking_to(way, Vec3::X).with_scale(Vec3::new(wide, wide, 640.0)),
        );
    }
    lights(commands, parent);

    // Mines, and everything else that somebody lets go of.
    for index in 0..ON_CHAINS {
        put(scenery, commands, parent, &mut paints, "mine", Transform::default(), Some(Part::Mine(index)), 0.7);
        put(scenery, commands, parent, &mut paints, "mine_chain", Transform::default(), Some(Part::Chain(index)), 0.2);
    }
    for index in 0..CRADLES {
        put(scenery, commands, parent, &mut paints, "mine", Transform::default(), Some(Part::Cradled(index)), 0.5);
    }
    (0..RISERS).for_each(|index| {
        put(scenery, commands, parent, &mut paints, "mine", Transform::default(), Some(Part::Riser(index)), 0.0);
    });
    (0..TORPEDOES).for_each(|index| {
        put(scenery, commands, parent, &mut paints, "torpedo", Transform::default(), Some(Part::Torpedo(index)), 0.0);
    });
    (0..CHARGES).for_each(|index| {
        put(scenery, commands, parent, &mut paints, "charge", Transform::default(), Some(Part::Charge(index)), 0.0);
    });

    let motes = scenery.motes.add(MotesMaterial { motes: Motes::default() });
    let all = scenery.workshop.later(specks);
    commands.spawn((
        Part::Motes,
        Mesh3d(all),
        MeshMaterial3d(motes.clone()),
        Transform::default(),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(parent),
    ));
    let pens = scenery.pens.add(PensMaterial { pens: Pens::default(), sea: swept });
    plant(scenery, commands, parent, &pens, &edges, &stands);

    commands.insert_resource(Deep { road: lamps.iter().map(|lamp| lamp.truncate()).collect(), ..default() });
    commands.insert_resource(Paints { motes, water, pens, eyes, belly, head, day, lamps, rocks });

    let probe = heavens::probe(|way| {
        let up = way.y.clamp(0.0, 1.0);
        Vec3::new(0.05, 0.13, 0.155).lerp(Vec3::new(0.13, 0.42, 0.47), up * up)
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 2_300.0, ..default() },
        haze: Some(haze()),
    }
}

/// As many mines and cradles as the simulation has.
const ON_CHAINS: usize = 15;
const CRADLES: usize = 12;

/// What everything down here is painted with, by the name of its color and by how much silt lies on it.
struct Coats {
    made: HashMap<(String, u32, usize), Handle<SeabedMaterial>>,
    frame: Vec4,
    swept: Handle<Image>,
}

impl Coats {
    fn of(&mut self, scenery: &mut Scenery, slot: &str, silted: f32, length: Option<usize>) -> Handle<SeabedMaterial> {
        let key = (slot.to_string(), (silted * 10.0) as u32, length.map_or(0, |length| length + 1));
        let (frame, swept) = (self.frame, &self.swept);
        let make = || {
            let t = &scenery.workshop.models.textures;
            let shines = slot.starts_with("abyss_") && matches!(slot, "abyss_lit" | "abyss_eye" | "abyss_sonar");
            let (kind, base) = match slot {
                "ground" => (0.0, StandardMaterial { perceptual_roughness: 0.9, ..default() }),
                _ if shines => (3.0, surfaces::plain_colony(slot, t)),
                _ if length.is_some() => (2.0, surfaces::plain_colony(slot, t)),
                _ => (1.0, surfaces::plain_colony(slot, t)),
            };
            let mouth = if slot == "abyss_sonar" { 1.0 } else { 0.0 };
            let what = Vec4::new(kind, silted, length.unwrap_or(0).min(3) as f32, mouth);
            scenery.seabed.add(ExtendedMaterial {
                base,
                extension: Seabed {
                    settings: SeabedSettings { what, frame },
                    maps: t.ice[0].clone(),
                    bumps: t.ice[1].clone(),
                    swept: swept.clone(),
                },
            })
        };
        self.made.entry(key).or_insert_with(make).clone()
    }
}

/// One of the models, with so much silt on it.
#[allow(clippy::too_many_arguments)]
fn put(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    paints: &mut Coats,
    name: &str,
    at: Transform,
    part: Option<Part>,
    silted: f32,
) {
    let Some(pieces) = scenery.workshop.pieces(name) else {
        warn!("no model for {name}. art/blender/keelrest.py makes it.");
        return;
    };
    let length = match part {
        Some(Part::Length(index)) => Some(index),
        Some(Part::Screw) => Some(3),
        _ => None,
    };
    for (mesh, slot) in pieces {
        let mut piece = commands.spawn((Mesh3d(mesh), at, ChildOf(parent)));
        if matches!(slot.as_str(), "rest_lamp" | "mine_lit" | "decal") {
            piece.insert((MeshMaterial3d(scenery.workshop.paint(&slot)), NotShadowCaster));
        } else {
            piece.insert(MeshMaterial3d(paints.of(scenery, &slot, silted, length)));
            if slot.ends_with("_lit") || slot.ends_with("_eye") || slot.ends_with("_sonar") || slot.ends_with("_chain") {
                piece.insert(NotShadowCaster);
            }
        }
        if let Some(part) = part {
            piece.insert(part);
        }
    }
}

/// The ground, the rock to both sides of it, and the trench behind it.
fn ground(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    paints: &mut Coats,
    edges: &[Vec<Vec2>; 2],
    stands: &[(Vec2, Vec2)],
) {
    let paint = paints.of(scenery, "ground", 1.0, None);
    let mut lay = |mesh: Handle<Mesh>| {
        commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint.clone()), Transform::default(), NotShadowCaster, ChildOf(parent)));
    };
    for (side, left) in [(0, true), (1, false)] {
        // In pieces, so that what is behind isn't drawn.
        let line = finer(&edges[side]);
        const LONG: usize = 60;
        for from in (0..line.len() - 1).step_by(LONG) {
            // A little of the next one as well, so that the corners where they meet turn the same way.
            let part = line[from..(from + LONG + 1).min(line.len())].to_vec();
            lay(scenery.workshop.later(move || cliff(&part, left)));
        }
    }
    const TILE: f32 = 160.0;
    const CELL: f32 = 5.0;
    let inside = |from: Vec2, edges: &[Vec<Vec2>; 2]| {
        let rows = (0..=8).map(|row| from.y + TILE * row as f32 / 8.0);
        rows.into_iter().any(|z| {
            let (left, right) = sides(z, edges);
            from.x < right + 14.0 && from.x + TILE > left - 14.0
        })
    };
    let (mut low, mut high) = (Vec::new(), Vec::new());
    for column in -10..10 {
        for row in 0..19 {
            let from = Vec2::new(column as f32 * TILE, TRENCH + row as f32 * TILE);
            if inside(from, edges) {
                low.push(from);
            }
            high.push(from);
        }
    }
    for from in low {
        let edges = edges.clone();
        let near = |stand: &&(Vec2, Vec2)| (stand.0 - from - TILE / 2.0).abs().cmplt(stand.1 + TILE / 2.0 + 12.0).all();
        let stands: Vec<_> = stands.iter().filter(near).copied().collect();
        lay(scenery.workshop.later(move || {
            let many = (TILE / CELL) as usize;
            let place = |row: usize, column: usize| {
                let at = from + Vec2::new(column as f32, row as f32) * CELL;
                Vec3::new(at.x, silt(at, &edges, &stands), at.y)
            };
            skin(&(0..=many).map(|row| (0..=many).map(|column| place(row, column)).collect()).collect::<Vec<_>>(), false)
        }));
    }
    // What is on top of the rock, for whoever gets up there. It goes under where the open ground is.
    for from in high {
        let edges = edges.clone();
        lay(scenery.workshop.later(move || {
            const COARSE: usize = 10;
            let place = |row: usize, column: usize| {
                let at = from + Vec2::new(column as f32, row as f32) * (TILE / COARSE as f32);
                let (left, right) = sides(at.y, &edges);
                let over = (left - at.x).max(at.x - right);
                let bumps = chance(at / 61.0) * 34.0 + chance(at / 19.0) * 8.0;
                let y = (CLIFF - 1.0 + bumps * smooth(40.0, 120.0, over)).min(if over < 34.0 { -40.0 } else { 1_000.0 });
                Vec3::new(at.x, y, at.y)
            };
            skin(&(0..=COARSE).map(|row| (0..=COARSE).map(|column| place(row, column)).collect()).collect::<Vec<_>>(), false)
        }));
    }
    // Down into the trench, and its floor.
    for part in 0..10 {
        let from = -1_600.0 + 320.0 * part as f32;
        lay(scenery.workshop.later(move || {
            let rows = [0.0, -6.0, -14.0, -26.0, -42.0, -62.0, -86.0, -114.0, -146.0, -182.0, -220.0, -262.0];
            let place = |y: f32, column: usize| {
                let x = from + column as f32 * 8.0;
                let n = chance(Vec2::new(x / 41.0, y / 37.0)) * 9.0 + chance(Vec2::new(x / 11.0, y / 60.0)) * 6.0;
                Vec3::new(x, y, TRENCH + 0.5 + n * smooth(0.0, -14.0, y) - 30.0 * smooth(-150.0, -262.0, y))
            };
            skin(&rows.iter().map(|y| (0..=40).map(|column| place(*y, column)).collect()).collect::<Vec<_>>(), true)
        }));
    }
    let rows = |row: usize, column: usize| {
        let at = Vec2::new(-1_600.0 + 80.0 * column as f32, TRENCH - 800.0 + 60.0 * row as f32);
        Vec3::new(at.x, DEEP + chance(at / 90.0) * 6.0 - 3.0, at.y)
    };
    let floor = scenery
        .workshop
        .later(move || skin(&(0..=14).map(|row| (0..=40).map(|column| rows(row, column)).collect()).collect::<Vec<_>>(), false));
    lay(floor);
}

/// What was built, and what lies about, for each of the blocks that the simulation has.
fn built(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, paints: &mut Coats, blocks: &[Block]) {
    let mut dice = Dice(812);
    for (index, block) in blocks.iter().enumerate() {
        let (middle, size) = ((block.min + block.max) / 2.0, block.size());
        let foot = middle.with_y(0.0);
        match what(block) {
            Some(Stands::Post) => {
                // What is left of the arch reaches over the water.
                let turn = Quat::from_rotation_y(if middle.x > 0.0 { PI } else { 0.0 });
                put(scenery, commands, parent, paints, "post", Transform::from_translation(foot).with_rotation(turn), None, 1.0);
            }
            Some(Stands::Pier) => {
                let turn = Quat::from_rotation_y(if middle.x > 0.0 { PI } else { 0.0 });
                for part in 0..10 {
                    let at = foot + Vec3::Z * (38.0 * part as f32 - 171.0);
                    put(
                        scenery,
                        commands,
                        parent,
                        paints,
                        "dock",
                        Transform::from_translation(at).with_rotation(turn),
                        None,
                        1.0,
                    );
                }
            }
            Some(Stands::Wreck) => {
                let long = size.x.max(size.z);
                let across = size.x > size.z;
                let (name, own) = if index % 2 == 0 {
                    ("wreck_0", Vec3::new(27.0, 21.0, 68.0))
                } else {
                    ("wreck_1", Vec3::new(25.0, 20.0, 60.0))
                };
                let turn = if across { PI / 2.0 } else { 0.0 } + if index % 3 == 0 { PI } else { 0.0 };
                let scale = Vec3::new(size.x.min(size.z), size.y, long) / own;
                let at = Transform::from_translation(foot).with_rotation(Quat::from_rotation_y(turn)).with_scale(scale);
                put(scenery, commands, parent, paints, name, at, None, 1.1);
                for _ in 0..3 {
                    let turn = dice.range(0.0, TAU);
                    let out = Vec3::new(turn.cos(), 0.0, turn.sin()) * (size.length() * 0.5 + dice.range(2.0, 12.0));
                    let at = Transform::from_translation(foot + out).with_rotation(Quat::from_rotation_y(dice.range(0.0, TAU)));
                    put(scenery, commands, parent, paints, &format!("scrap_{}", dice.0 % 3), at, None, 1.1);
                }
            }
            Some(Stands::Rock) => {
                let seed = index as f32 * 1.7;
                let mesh = scenery.workshop.later(move || boulder(size, seed));
                let paint = paints.of(scenery, "ground", 1.0, None);
                commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), Transform::from_translation(foot), ChildOf(parent)));
            }
            None => {}
        }
    }
    for index in 0..CRADLES {
        // As the simulation has them: most under the way that the submarine takes, and a few further in.
        let (out, turn) =
            if index < 8 { (330.0, index as f32 / 8.0 * TAU) } else { (135.0, (index - 8) as f32 / 4.0 * TAU + TAU / 16.0) };
        let at = BASIN + Vec3::new(turn.cos(), 0.0, turn.sin()) * out;
        put(scenery, commands, parent, paints, "cradle", Transform::from_translation(at), None, 0.9);
    }
}

/// Sea pens all over the basin and along the road, in clumps.
fn plant(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    paint: &Handle<PensMaterial>,
    edges: &[Vec<Vec2>; 2],
    stands: &[(Vec2, Vec2)],
) {
    const TILE: f32 = 160.0;
    let mut dice = Dice(40_961);
    let mut tiles: HashMap<(i32, i32), Vec<Vec2>> = HashMap::default();
    for _ in 0..26_000 {
        let at = Vec2::new(dice.spread(640.0), dice.range(TRENCH + 12.0, 1_560.0));
        let (left, right) = sides(at.y, edges);
        let near = (at.x - left).min(right - at.x);
        // Along the road they keep to the sides.
        let on_the_road = at.y > 0.0 && near > 26.0;
        let clump = chance(at / 47.0) * 0.7 + chance(at / 13.0 + 5.0) * 0.5;
        let under = stands.iter().any(|(middle, half)| ((at - *middle).abs() - *half).max_element() < 1.5);
        if near > 3.0 && !on_the_road && clump > 0.62 && !under {
            tiles.entry(((at.x / TILE).floor() as i32, (at.y / TILE).floor() as i32)).or_default().push(at);
        }
    }
    for ((column, row), feet) in tiles {
        let seed = (column * 71 + row * 13) as u32 | 1;
        let mesh = scenery.workshop.later(move || pens(&feet, seed));
        let from = Vec3::new(column as f32, 0.0, row as f32) * TILE;
        let room = Aabb::from_min_max(from - Vec3::new(8.0, 1.0, 8.0), from + Vec3::new(TILE + 8.0, 10.0, TILE + 8.0));
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(paint.clone()),
            Transform::default(),
            room,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    // The day from far above, and a little of it back from the ground.
    let from = |way: Vec3| Transform::default().looking_to(-way.normalize(), Vec3::X);
    let over = DirectionalLight { color: Color::linear_rgb(0.3, 0.86, 1.0), illuminance: 1_500.0, ..default() };
    commands.spawn((over, from(sun()), ChildOf(parent)));
    // The one lamp that casts shadows is the player's own, so they move whenever the player does.
    let head = SpotLight {
        color: Color::linear_rgb(0.9, 0.97, 1.0),
        range: 340.0,
        radius: 0.4,
        inner_angle: 0.2,
        outer_angle: 0.5,
        shadow_maps_enabled: true,
        ..default()
    };
    let test = std::env::var("LAMPTEST").unwrap_or_default();
    let head = if test.contains('s') { SpotLight { shadow_maps_enabled: false, ..head } } else { head };
    if test.contains('p') {
        for z in 0..14 {
            let at = Vec3::new(0.0, 40.0, 400.0 - 100.0 * z as f32);
            let spot = SpotLight { intensity: 1.5e9, range: 340.0, outer_angle: 0.5, inner_angle: 0.2, ..default() };
            commands.spawn((spot, Transform::from_translation(at).looking_to(Vec3::NEG_Y, Vec3::X), ChildOf(parent)));
        }
    }
    commands.spawn((Part::Headlamp, head, shadows::layers(), Transform::default(), ChildOf(parent)));
    for index in 0..EYES.len() {
        let eye = SpotLight {
            color: Color::linear_rgb(0.72, 1.0, 0.9),
            range: 420.0,
            radius: 3.0,
            inner_angle: 0.16,
            outer_angle: 0.3,
            intensity: 0.0,
            ..default()
        };
        commands.spawn((Part::Eye(index), eye, Transform::default(), ChildOf(parent)));
    }
    for index in 0..LIT {
        let light =
            PointLight { color: Color::linear_rgb(1.0, 0.68, 0.36), range: 90.0, radius: 1.0, intensity: 0.0, ..default() };
        commands.spawn((Part::Lamp(index), light, Transform::default(), ChildOf(parent)));
    }
}

/// How each length of the submarine has moved against the whole, from the bow on, so many seconds after the last hit.
fn bent(since: Option<f32>) -> [Transform; 4] {
    let Some(since) = since else { return [Transform::IDENTITY; 4] };
    // Each gives in all at once, and the joints beside it with it.
    let gives = GIVES_IN.map(|when| smooth(when, when + 0.35, since));
    let sags = smooth(1.0, 9.0, since);
    let about = |joint: f32, turn: Quat| {
        let pivot = Vec3::new(0.0, -6.0, joint);
        Transform { translation: pivot - turn * pivot, rotation: turn, scale: Vec3::ONE }
    };
    let bow = about(JOINTS[0], Quat::from_euler(EulerRot::XYZ, -0.08 * sags - 0.2 * gives[0], 0.05 * gives[1], 0.12 * gives[0]));
    let aft = about(JOINTS[1], Quat::from_euler(EulerRot::XYZ, 0.07 * sags + 0.12 * gives[2], -0.04 * gives[2], -0.1 * gives[2]));
    let stern =
        aft * about(JOINTS[2], Quat::from_euler(EulerRot::XYZ, 0.1 * sags + 0.24 * gives[3], 0.06 * gives[3], 0.2 * gives[3]));
    let crushed = |part: Transform, index: usize| {
        let give = gives[index];
        part * Transform::from_scale(Vec3::new(1.0 - 0.3 * give, 1.0 - 0.24 * give, 1.0 - 0.03 * give))
    };
    [crushed(bow, 0), crushed(Transform::IDENTITY, 1), crushed(aft, 2), crushed(stern, 3)]
}

/// How bright the lamps in each of its lengths are: they flicker before they go out.
pub fn lamps_of(hull: &Hull) -> [f32; 4] {
    let Some(since) = hull.sinks else { return [hull.lamps; 4] };
    GIVES_IN.map(|when| {
        let left = when + 0.25 - since;
        let flickers = if left < 1.6 && (since * 23.0).sin() * (since * 9.1).sin() > 0.1 { 0.15 } else { 1.0 };
        if left > 0.0 { flickers } else { 0.0 }
    })
}

/// Everything that the shaders have to know.
fn pour(
    deep: Res<Deep>,
    paints: Res<Paints>,
    mut mantle: ResMut<crate::mantle::Mantle>,
    (mut motes, mut waters): (ResMut<Assets<MotesMaterial>>, ResMut<Assets<FathomsMaterial>>),
    (mut pens, mut shafts): (ResMut<Assets<PensMaterial>>, ResMut<Assets<ShaftMaterial>>),
) {
    let mut told = [Vec4::ZERO; 7];
    told[0] = Vec4::new(deep.now, deep.alive, deep.lamps, deep.calls);
    for (index, ring) in deep.rings.iter().rev().take(2).enumerate() {
        told[1 + index] = ring.at.extend(ring.far);
        let state = [if ring.armed { 1.0 } else { 0.0 }, ring.left];
        (told[3][index * 2], told[3][index * 2 + 1]) = (state[0], state[1]);
    }
    if let Some(hull) = &deep.hull {
        told[4] = hull.at.translation.extend(hull.glows);
        told[5] = (hull.at.rotation * Vec3::NEG_Z).extend(hull.speed);
        told[6] = Vec4::from_array(lamps_of(hull));
    }
    mantle.tell(0, &told);
    // These stay as they are, and are only sent once.
    mantle.tell(1, &paints.rocks);
    mantle.tell(2, &paints.lamps);

    let eyes = deep.hull.as_ref().map_or(0.0, |hull| lamps_of(hull)[0]);
    let belly = deep.hull.as_ref().map_or(0.0, |hull| lamps_of(hull)[1]);
    let head = deep.lamp.map_or(0.0, |lamp| lamp.2);
    for (paint, bright) in
        [(&paints.eyes, eyes * 0.42), (&paints.belly, belly * 0.16), (&paints.head, head * 0.1), (&paints.day, deep.day * 0.034)]
    {
        if let Some(mut paint) = shafts.get_mut(paint) {
            paint.shaft[0].w = bright;
        }
    }
    if let Some(mut paint) = waters.get_mut(&paints.water) {
        paint.fathoms = Vec4::new(deep.day, deep.alive, 0.0, 0.0);
    }
    if let Some(mut paint) = motes.get_mut(&paints.motes) {
        let mut all = Motes {
            drift: deep.drift.extend(deep.now),
            passes: deep.passes.extend(0.035 + 0.1 * deep.day),
            stirs: deep.stirs,
            ..default()
        };
        if let Some((at, way, bright)) = deep.lamp.filter(|lamp| lamp.2 > 0.0) {
            (all.lamps[0], all.ways[0]) = (at.extend(150.0 * bright), way.extend(0.87));
        }
        if let Some(hull) = deep.hull.as_ref().filter(|_| eyes > 0.0) {
            for (index, eye) in EYES.iter().enumerate() {
                all.lamps[1 + index] = hull.at.transform_point(*eye).extend(300.0);
                all.ways[1 + index] = (hull.at.rotation * eye_way(index, hull)).extend(0.955);
            }
        }
        paint.motes = all;
    }
    if let Some(mut paint) = pens.get_mut(&paints.pens) {
        let (lamp, way) = deep.lamp.map_or((Vec4::ZERO, Vec4::ZERO), |(at, way, bright)| (at.extend(bright), way.extend(0.0)));
        paint.pens = Pens { stirs: deep.stirs, lamp, way };
    }
}

/// Which way one of its eyes looks, as seen from the submarine: down and to the sides, back and forth.
fn eye_way(index: usize, hull: &Hull) -> Vec3 {
    let side = if index == 0 { -1.0 } else { 1.0 };
    let sweeps = (hull.turned * 0.031 + index as f32 * 1.9).sin();
    Vec3::new(side * (0.13 + 0.16 * sweeps), -0.34, -1.0).normalize()
}

/// Everything that moves, and is gone.
#[expect(clippy::type_complexity)]
fn go(
    deep: Res<Deep>,
    paints: Res<Paints>,
    eye: Single<&GlobalTransform, crate::voyage::Main>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility, Option<&mut SpotLight>, Option<&mut PointLight>)>,
) {
    let eye = eye.translation();
    let hull = deep.hull;
    let lengths = bent(hull.and_then(|hull| hull.sinks));
    let bright = hull.map_or([0.0; 4], |hull| lamps_of(&hull));
    // A cone so long and so wide at its end.
    let cone = |at: Vec3, way: Vec3, long: f32, wide: f32| {
        Transform::from_translation(at).looking_to(way, way.any_orthonormal_vector()).with_scale(Vec3::new(wide, wide, long))
    };
    for (part, mut place, mut visibility, spot, point) in &mut parts {
        let mut intensity = 0.0;
        let hidden = (*place, false);
        let here = |at: Option<Vec3>| at.map_or(hidden, |at| (Transform::from_translation(at), true));
        let (at, shows) = match *part {
            Part::Length(index) => hull.map_or(hidden, |hull| (hull.at * lengths[index], true)),
            Part::Screw => hull.map_or(hidden, |hull| {
                let turned = Transform::from_xyz(0.0, 0.0, 164.0).with_rotation(Quat::from_rotation_z(hull.turned));
                (hull.at * lengths[3] * turned, true)
            }),
            Part::Eye(index) | Part::EyeShaft(index) => hull.map_or(hidden, |hull| {
                intensity = 3.6e9 * bright[0];
                let whole = hull.at * lengths[0];
                let (from, way) = (whole.transform_point(EYES[index]), whole.rotation * eye_way(index, &hull));
                let light = matches!(part, Part::Eye(_));
                (if light { cone(from, way, 1.0, 1.0) } else { cone(from, way, 300.0, 78.0) }, bright[0] > 0.0)
            }),
            Part::BellyShaft(index) => hull.map_or(hidden, |hull| {
                let length = if index == 2 { 2 } else { 1 };
                let whole = hull.at * lengths[length];
                let sways = Vec3::new(0.22 * (hull.turned * 0.023 + index as f32 * 2.1).sin(), -1.0, -0.12);
                (cone(whole.transform_point(BELLY[index]), whole.rotation * sways.normalize(), 130.0, 30.0), bright[length] > 0.0)
            }),
            Part::Headlamp | Part::HeadShaft => deep.lamp.map_or(hidden, |(from, way, strong)| {
                intensity = 1.5e9 * strong;
                let light = matches!(part, Part::Headlamp);
                (if light { cone(from, way, 1.0, 1.0) } else { cone(from, way, 170.0, 68.0) }, strong > 0.0)
            }),
            Part::Mine(index) | Part::Chain(index) => match deep.mines.get(index) {
                // They sway on their chains.
                Some((at, true)) => {
                    let sways = Quat::from_euler(
                        EulerRot::XZY,
                        0.05 * (deep.now * 0.6 + index as f32).sin(),
                        0.05 * (deep.now * 0.5 + index as f32 * 2.0).cos(),
                        index as f32,
                    );
                    let foot = at.with_y(0.0);
                    (Transform::from_translation(foot + sways * Vec3::Y * (at.y + 4.0)).with_rotation(sways), true)
                }
                _ => hidden,
            },
            Part::Cradled(index) => match deep.cradles.get(index) {
                Some((at, true)) => {
                    (Transform::from_translation(*at + Vec3::Y * 11.0).with_rotation(Quat::from_rotation_y(index as f32)), true)
                }
                _ => hidden,
            },
            Part::Riser(index) => here(deep.risers.get(index).copied()),
            Part::Charge(index) => here(deep.charges.get(index).copied()),
            Part::Torpedo(index) => deep.torpedoes.get(index).map_or(hidden, |(at, way)| {
                (
                    Transform::from_translation(*at).looking_to(*way, Vec3::Y)
                        * Transform::from_rotation(Quat::from_rotation_z(deep.now * 7.0)),
                    true,
                )
            }),
            Part::Motes => (*place, true),
            Part::Day => (*place, deep.day > 0.01),
            Part::Lamp(index) => {
                // The one of every few that is its own, and nearest.
                let nearest = ((FIRST - eye.z + 30.0) / APART).round() as i32;
                let (many, own) = (LIT as i32, index as i32);
                let which = nearest + (own - nearest).rem_euclid(many) - i32::from((own - nearest).rem_euclid(many) == 2) * many;
                let at = usize::try_from(which).ok().and_then(|which| paints.lamps.get(which));
                at.map_or(hidden, |at| {
                    let at = at.truncate();
                    intensity = 9.0e7 * deep.lamps * smooth(170.0, 90.0, (at.z - eye.z).abs());
                    (Transform::from_translation(at), true)
                })
            }
        };
        if let Some(mut light) = spot.filter(|light| light.intensity != intensity) {
            light.intensity = intensity;
        }
        if let Some(mut light) = point.filter(|light| light.intensity != intensity) {
            light.intensity = intensity;
        }
        visibility.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
        place.set_if_neq(at);
    }
}
