//! The end of the drum city whose wall is broken open: the wall and space behind it, the machine that stands in the
//! hole with its cables, the doors that are to close it, and all that the air carries out.
//!
//! The city is the one in `drum.rs`. The game says what stands and what flies, in [`Outrush`].

use super::evening::{self, Window};
use super::{Arena, Backdrop, Block, Scenery, drum};
use crate::models::Workshop;
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    ecs::entity::hash_map::EntityHashMap,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
};
use std::f32::consts::PI;

/// The wall's inner face is at this z. art/blender/bulkhead.py has the wall's other measures.
pub(super) const WALL: f32 = -800.0;
/// The face of the doors, and how high they are.
const DOORS: f32 = -778.0;
const DOOR_HIGH: f32 = 676.0;
/// Where the cables come out of the crowbar, on its right side.
const CABLE: Vec3 = Vec3::new(40.0, 212.0, -790.0);
/// And where they end, over the foot of an anchor.
const DRUM_HIGH: f32 = 27.0;
/// How thick they are next to the model.
const THICK: f32 = 1.7;
/// The crowbar comes from so far outside, in so many seconds before it stands.
const COMES_FROM: f32 = 900.0;
const COMES_IN: f32 = 0.45;

/// What the game says of it. Everything in it is as of this frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Outrush {
    /// Seconds since the wall broke open. Less than 0 is before that.
    pub broke: Option<f32>,
    /// Seconds since the doors fell shut.
    pub shut: Option<f32>,
    /// And since the machine lost its hold, a moment before that.
    pub free: Option<f32>,
    /// How far the edge of either door is from the middle.
    pub gap: f32,
    /// How strong it blows, where 1 is the usual, and how far the air has come since it began.
    pub strength: f32,
    pub blown: f32,
    pub cables: Vec<Cable>,
    /// Whether each ram still holds.
    pub rams: Vec<bool>,
    /// Whether each building still has its top, and how far that leans over toward the hole, in radians.
    pub tops: Vec<Option<f32>>,
    pub flying: Vec<Flying>,
}

/// How one of the cables is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Cable {
    #[default]
    Holds,
    /// It was cut, and its loose end is here.
    Whips(Vec3),
    Gone,
}

/// Something on its way out.
#[derive(Clone, Copy, Debug)]
pub struct Flying {
    pub what: What,
    pub at: Transform,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    Crate,
    Truck,
    Slab,
    /// Another one of them.
    Slate,
    Tram,
    /// The top of a building, by its place among them.
    Top(usize),
}

/// The names of their models, and how many of each there can be at a time.
const FLYING: [(What, &str, usize); 5] = [
    (What::Crate, "cargo_a", 16),
    (What::Truck, "wreck_truck", 14),
    (What::Slab, "wreck_slab_a", 12),
    (What::Slate, "wreck_slab_b", 12),
    (What::Tram, "wreck_tram", 10),
];

/// Matches gust.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct GustMaterial {
    /// How far the air has come in metres, how strong it blows, the gap between the doors, and how far what it
    /// carried has fallen since it came to rest.
    #[uniform(0)]
    gust: [Vec4; 2],
}

impl Material for GustMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/gust.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/gust.wesl".into()
    }
    /// Scraps are solid and streaks only add light.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    /// Right after the sky, so that smoke and shots are drawn over them.
    fn depth_bias(&self) -> f32 {
        -5.0e6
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

/// What of all this one thing is, so that it can be put where it belongs.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Moves {
    Plug,
    Crowbar,
    /// 1 for the one on the right, and -1.
    Door(f32),
    /// The bar from a ram to a door, and its foot.
    Arm {
        ram: usize,
        from: Vec3,
    },
    Foot {
        ram: usize,
        from: Vec3,
    },
    Cable {
        index: usize,
        from: Vec3,
        to: Vec3,
    },
    /// The top of a building while it stands, and where its foot is.
    Top(usize, Vec3),
    /// What is left standing where a top was torn off.
    Stump(usize),
    /// One of those there is room for of a kind.
    Flying(What, usize),
}

/// The air itself.
#[derive(Component)]
pub struct Air;

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &Arena) -> Backdrop {
    let city: Vec<Block> = arena.blocks.iter().copied().filter(is_built).collect();
    let backdrop = drum::city(scenery, commands, parent, &city, None, Some(WALL));
    let still = Transform::IDENTITY;
    evening::raise(scenery, commands, |scenery, commands, name, goes| {
        put(scenery, commands, parent, name, still, Some(goes), true, None);
    });
    let mut put = |commands: &mut Commands, name: &str, at: Transform, moves: Option<Moves>, shadow: bool| {
        // Tops of buildings have windows, wherever they are.
        let window = match moves {
            Some(Moves::Top(_, foot)) => Some(foot),
            Some(Moves::Flying(What::Top(index), _)) => arena.tops.get(index).map(|top| (top.min + top.max) / 2.0),
            _ => None,
        };
        put(scenery, commands, parent, name, at, moves, shadow, window);
    };
    put(commands, "breach_wall", still, None, false);
    put(commands, "breach_streets", still, None, false);
    put(commands, "breach_trees_0", still, None, true);
    put(commands, "breach_trees_1", still, None, true);
    put(commands, "breach_plug", still, Some(Moves::Plug), false);
    put(commands, "crowbar", still, Some(Moves::Crowbar), true);
    for side in [1.0, -1.0] {
        put(commands, "breach_door", still, Some(Moves::Door(side)), true);
    }
    for (ram, foot) in arena.rams.iter().enumerate() {
        // The one in the middle pushes at both of them.
        let sides: &[f32] = if foot.x > 1.0 {
            &[1.0]
        } else if foot.x < -1.0 {
            &[-1.0]
        } else {
            &[1.0, -1.0]
        };
        for side in sides {
            let from = *foot + Vec3::new(side * 16.0, 22.0, 0.0);
            put(commands, "ram_arm", still, Some(Moves::Arm { ram, from }), true);
            put(commands, "ram_foot", still, Some(Moves::Foot { ram, from }), true);
        }
    }
    for (index, foot) in arena.anchors.iter().enumerate() {
        let from = CABLE * Vec3::new(foot.x.signum(), 1.0, 1.0);
        put(commands, "cable", still, Some(Moves::Cable { index, from, to: *foot + Vec3::Y * DRUM_HIGH }), true);
    }
    for (index, top) in arena.tops.iter().enumerate() {
        let name = drum::building_name(top.size());
        let at = Transform::from_translation(((top.min + top.max) / 2.0).with_y(top.min.y));
        put(commands, &name, at, Some(Moves::Top(index, at.translation)), true);
        // The same again for when it flies. Its middle is what it turns about.
        put(commands, &name, still, Some(Moves::Flying(What::Top(index), 0)), true);
        let torn = format!("torn_{}x{}", top.size().x, top.size().z);
        put(commands, &torn, still, Some(Moves::Flying(What::Top(index), 0)), true);
        // Low enough to stand in.
        let over = at.with_rotation(Quat::from_rotation_x(PI)).with_scale(Vec3::new(1.0, 0.4, 1.0));
        put(commands, &torn, over, Some(Moves::Stump(index)), true);
    }
    for (what, name, most) in FLYING {
        (0..most).for_each(|index| put(commands, name, still, Some(Moves::Flying(what, index)), true));
    }
    let air = scenery.gusts.add(GustMaterial { gust: [Vec4::ZERO; 2] });
    let mesh = scenery.workshop.meshes.add(air_mesh());
    commands.spawn((
        Air,
        Mesh3d(mesh),
        MeshMaterial3d(air),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(parent),
    ));
    commands.insert_resource(Tops(arena.tops.iter().map(|top| (top.size().y / 2.0, top.size().z / 2.0)).collect()));
    backdrop
}

/// Puts up one of the models. Nobody sees what `moves` until it is put somewhere. A `window` goes dark along with
/// the buildings where it is.
#[expect(clippy::too_many_arguments, reason = "only used in here")]
fn put(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    name: &str,
    at: Transform,
    moves: Option<impl Bundle>,
    shadow: bool,
    window: Option<Vec3>,
) {
    let Some(pieces) = find(&mut scenery.workshop, name) else {
        warn!("no model for {name}. art/blender/bulkhead.py makes them.");
        return;
    };
    let shows = if moves.is_some() { Visibility::Hidden } else { Visibility::Inherited };
    let whole = commands.spawn((at, shows, ChildOf(parent))).id();
    if let Some(moves) = moves {
        commands.entity(whole).insert(moves);
    }
    for (mesh, paint, glows) in pieces {
        let mut piece = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), ChildOf(whole)));
        if !shadow || glows {
            piece.insert(NotShadowCaster);
        }
        if let Some(window) = window {
            piece.insert(Window(window));
        }
    }
}

/// Whether it is a building. The wall and the ground are one model each.
pub fn is_built(block: &Block) -> bool {
    block.min.y >= 0.0 && block.min.z >= WALL
}

/// Half the height of each top, and half its depth along the wind.
#[derive(Resource)]
pub struct Tops(Vec<(f32, f32)>);

type Pieces = Vec<(Handle<Mesh>, Handle<crate::surfaces::ColonyMaterial>, bool)>;

/// A model of this place or one of the things that stand about everywhere, and which of its pieces are lamps.
fn find(workshop: &mut Workshop, name: &str) -> Option<Pieces> {
    if let Some(own) = workshop.pieces(name) {
        let painted = own.into_iter().map(|(mesh, slot)| {
            let glows = matches!(slot.as_str(), "lamp" | "heat" | "warning" | "lit");
            (mesh, workshop.paint(&slot), glows)
        });
        return Some(painted.collect());
    }
    let prop: Pieces = workshop.prop(name).into_iter().map(|(mesh, paint)| (mesh, paint, false)).collect();
    (!prop.is_empty()).then_some(prop)
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A bar that begins at one place and ends at the other. Its model is `long` metres, along x.
fn between(from: Vec3, to: Vec3, long: f32, thick: f32) -> Transform {
    let way = to - from;
    Transform {
        translation: from,
        rotation: Quat::from_rotation_arc(Vec3::X, way.normalize_or(Vec3::X)),
        scale: Vec3::new(way.length().max(0.1) / long, thick, thick),
    }
}

/// How far outside the crowbar still is, or is again, along z.
fn crowbar_off(now: &Outrush) -> f32 {
    let comes = now.broke.map_or(COMES_FROM, |since| COMES_FROM * (1.0 - (since / COMES_IN + 1.0)).clamp(0.0, 1.0));
    // With nothing to hold on to it is swept out, and the doors fall shut behind it.
    let goes = now.free.map_or(0.0, |since| 20.0 * since + 190.0 * since * since);
    comes + goes
}

/// Puts everything where the game says it is.
pub fn follow(
    now: Option<Res<Outrush>>,
    tops: Option<Res<Tops>>,
    mut things: Query<(Entity, &Moves, &mut Transform, &mut Visibility)>,
    air: Query<&MeshMaterial3d<GustMaterial>, With<Air>>,
    mut gusts: ResMut<Assets<GustMaterial>>,
    mut last: Local<EntityHashMap<Transform>>,
) {
    let (Some(now), Some(tops)) = (now, tops) else { return };
    if things.is_empty() {
        last.clear();
        return;
    }
    let open = now.broke.is_some_and(|since| since >= 0.0);
    // Behind the fire that takes it.
    let gone = now.broke.is_some_and(|since| since >= 0.1);
    let off = crowbar_off(&now);
    let there = now.broke.is_some_and(|since| since > -COMES_IN) && now.shut.is_none_or(|since| since < 9.0);
    let foot = |from: Vec3| {
        let side = from.x.signum();
        // In front of the doors it pushes at their faces, and beside them at their edges.
        let ahead = from.z > DOORS + 4.0;
        let x = side * (now.gap + if ahead { 24.0 } else { 0.0 });
        Vec3::new(x, from.y + if ahead { 40.0 } else { 0.0 }, if ahead { DOORS + 3.0 } else { from.z })
    };
    for (entity, moves, mut place, mut visibility) in &mut things {
        let to = match *moves {
            Moves::Plug => (!gone).then_some(Transform::IDENTITY),
            Moves::Crowbar => there.then(|| Transform::from_xyz(0.0, 0.0, -off)),
            Moves::Door(side) => open.then(|| {
                // The other one is the same upside down.
                let high = if side > 0.0 { 0.0 } else { DOOR_HIGH };
                let turn = Quat::from_rotation_z(if side > 0.0 { 0.0 } else { PI });
                Transform::from_xyz(side * now.gap, high, DOORS).with_rotation(turn)
            }),
            Moves::Arm { ram, from } => {
                let holds = open && off < 1.0 && now.rams.get(ram).is_some_and(|whole| *whole);
                holds.then(|| between(from, foot(from), 100.0, 1.0))
            }
            Moves::Foot { ram, from } => {
                let holds = open && off < 1.0 && now.rams.get(ram).is_some_and(|whole| *whole);
                holds.then(|| {
                    let at = foot(from);
                    between(at, at + (at - from), 1.0, 1.0).with_scale(Vec3::ONE)
                })
            }
            Moves::Cable { index, from, to } => {
                let shot = now.broke.map_or(0.0, |since| smooth(0.0, 0.35, since));
                match now.cables.get(index).copied().unwrap_or_default() {
                    _ if shot <= 0.0 || now.shut.is_some() => None,
                    Cable::Holds => Some(between(from, from.lerp(to, shot), 1.0, THICK)),
                    Cable::Whips(end) => Some(between(from, end, 1.0, THICK)),
                    Cable::Gone => None,
                }
            }
            Moves::Top(index, foot) => now.tops.get(index).copied().flatten().map(|leans| {
                // Over the edge of its foot, and that lifts off on the other side.
                let deep = tops.0.get(index).map_or(0.0, |(_, deep)| *deep);
                let edge = foot - Vec3::Z * deep;
                let turn = Quat::from_rotation_x(-leans);
                Transform::from_translation(edge + turn * (Vec3::Z * deep)).with_rotation(turn)
            }),
            Moves::Stump(index) => now.tops.get(index).is_some_and(Option::is_none).then_some(*place),
            Moves::Flying(what, index) => now.flying.iter().filter(|one| one.what == what).nth(index).map(|one| {
                let sinks = match what {
                    What::Top(top) => tops.0.get(top).map_or(0.0, |(half, _)| *half),
                    // It stands on its foot, 10 m high.
                    What::Crate => 5.0,
                    _ => 0.0,
                };
                one.at * Transform::from_xyz(0.0, -sinks, 0.0)
            }),
        };
        visibility.set_if_neq(if to.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(to) = to
            && last.insert(entity, to) != Some(to)
        {
            *place = to;
        }
    }
    for air in &air {
        if let Some(mut paint) = gusts.get_mut(&air.0) {
            let still = now.shut.unwrap_or(0.0);
            let begun = now.broke.map_or(0.0, |since| smooth(0.0, 0.8, since));
            paint.gust = [Vec4::new(now.blown, now.strength, now.gap, still), Vec4::new(begun, 0.0, 0.0, 0.0)];
        }
    }
}

/// Everything small that the air carries, as flat squares that gust.wesl moves and turns.
fn air_mesh() -> Mesh {
    /// Those round whoever looks, streaks as well, and those all the way down the avenue to the hole.
    const NEAR: u32 = 1_700;
    const STREAKS: u32 = 1_300;
    const FAR: u32 = 2_600;
    let mut dice = crate::fx::Dice(191);
    let (mut at, mut corners, mut sizes, mut colors) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let all = NEAR + STREAKS + FAR;
    for index in 0..all {
        let kind = if index < NEAR {
            0.0
        } else if index < NEAR + STREAKS {
            1.0
        } else {
            2.0
        };
        // All from 0 to 1. The shader makes metres of them.
        let place = Vec3::new(dice.unit(), dice.unit(), dice.unit());
        let size = match kind as u32 {
            0 => Vec2::new(dice.range(0.1, 0.45), dice.range(0.1, 0.32)),
            1 => Vec2::new(dice.range(12.0, 40.0), dice.range(0.05, 0.13)),
            _ => Vec2::new(dice.range(0.8, 4.4), dice.range(0.6, 2.8)) * dice.range(0.5, 1.3),
        };
        let color = match dice.unit() {
            // Paper, leaves, plaster, and what was metal.
            x if x < 0.4 => Vec3::new(0.62, 0.6, 0.55),
            x if x < 0.62 => Vec3::new(0.13, 0.2, 0.07),
            x if x < 0.85 => Vec3::new(0.3, 0.27, 0.23),
            _ => Vec3::new(0.05, 0.05, 0.055),
        };
        let color = color * dice.range(0.6, 1.1);
        for corner in [Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0)] {
            at.push(place);
            corners.push(corner);
            sizes.push(size);
            colors.push(color.extend(kind));
        }
    }
    let index = (0..all).flat_map(|quad| [0, 1, 2, 0, 2, 3].map(|corner| quad * 4 + corner));
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; at.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, sizes)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(index.collect()))
}
