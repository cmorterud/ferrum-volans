//! The refinery over the storms of a giant planet. Low sun, towers of cloud all round, the planet's
//! rings over them, and a sea of cloud below that everything stands in.

use super::{Backdrop, Block, Scenery};
use crate::{
    fx::{Dice, Fx, Kind, Puff},
    heavens,
    models::Workshop,
    shadows,
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
use std::f32::consts::{PI, TAU};

/// The light on the clouds is painted for this sun, by art/blender/cloud_textures.py.
pub fn sun() -> Vec3 {
    Vec3::new(-0.75, 0.32, -0.7).normalize()
}

/// What art/blender/refinery.py calls the part for a block of this size.
pub fn part_name(block: &Block) -> String {
    if is_leg(block) {
        return "leg".to_string();
    }
    let size = block.size();
    format!("refinery_{}x{}x{}", size.x.round(), size.z.round(), size.y.round())
}

/// Legs come in all lengths but share one model, which hangs down from the deck they carry.
fn is_leg(block: &Block) -> bool {
    let size = block.size();
    block.min.y == 0.0 && size.x == 36.0 && size.z == 36.0
}

/// Matches `Clouds` in clouds.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
struct Clouds {
    /// Toward the sun, and what this is: the sky, the sea or mist.
    sun: Vec4,
    /// How high the clouds reach where the fight is.
    top: Vec4,
}

const SKY: f32 = 0.0;
const SEA: f32 = 1.0;
const MIST: f32 = 2.0;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CloudMaterial {
    #[uniform(0, visibility(vertex, fragment))]
    clouds: Clouds,
    #[texture(1)]
    #[sampler(2)]
    sky: Handle<Image>,
    #[texture(3, visibility(vertex, fragment))]
    #[sampler(4, visibility(vertex, fragment))]
    sea: Handle<Image>,
}

impl Material for CloudMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/clouds.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/clouds.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.clouds.sun.w == SEA { AlphaMode::Opaque } else { AlphaMode::Blend }
    }
    /// The sky is drawn after everything solid and before anything else that can be seen through,
    /// as in heavens.rs.
    fn depth_bias(&self) -> f32 {
        if self.clouds.sun.w == SKY { -1.0e7 } else { 0.0 }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// The sea of clouds, and how high it reaches.
#[derive(Component)]
pub struct Sea {
    top: f32,
}

/// The mouth of a stack that burns off gas.
#[derive(Component)]
pub struct Flare {
    dice: Dice,
    next: f32,
}

/// How far one sees through clear air there, and what the distance looks like.
fn haze() -> DistanceFog {
    DistanceFog {
        color: Color::linear_rgb(0.47, 0.38, 0.36),
        directional_light_color: Color::linear_rgb(0.1, 0.065, 0.028),
        directional_light_exponent: 9.0,
        falloff: FogFalloff::Exponential { density: 0.00011 },
    }
}

pub(super) fn raise(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    half: f32,
    blocks: &[Block],
    top: f32,
) -> Backdrop {
    let textures = &scenery.workshop.models.textures;
    let (sky, sea) = (textures.own("cloud_sky.jpg"), textures.own("cloud_sea.png"));
    let mut material = |kind: f32| {
        scenery.clouds.add(CloudMaterial {
            clouds: Clouds { sun: sun().extend(kind), top: Vec4::new(top, 0.0, 0.0, 0.0) },
            sky: sky.clone(),
            sea: sea.clone(),
        })
    };
    let [sky, sea, mist] = [SKY, SEA, MIST].map(&mut material);
    let workshop = &mut scenery.workshop;
    heavens::spawn(commands, parent, &mut workshop.meshes, sky);
    lights(commands, parent);
    let still = (NoFrustumCulling, NotShadowCaster, NotShadowReceiver, Transform::default(), ChildOf(parent));
    commands.spawn((Sea { top }, Mesh3d(workshop.meshes.add(plain())), MeshMaterial3d(sea), still.clone()));
    let standing = blocks.iter().filter(|block| block.min.y == 0.0);
    commands.spawn((Mesh3d(workshop.meshes.add(skirts(standing))), MeshMaterial3d(mist), still));

    for (index, block) in blocks.iter().enumerate() {
        let name = part_name(block);
        let mut stand = block.stand();
        if is_leg(block) {
            stand.translation.y = block.max.y;
        }
        if !part(workshop, commands, parent, &name, stand, false) {
            warn!("block {index} has no model, {name}. art/blender/refinery.py makes them.");
        }
        if block.size().x == 14.0 {
            let mouth = Transform::from_translation(stand.translation.with_y(block.max.y - 1.0));
            commands.spawn((Flare { dice: Dice(31 + index as u32), next: 0.0 }, mouth, ChildOf(parent)));
        }
    }
    balloons(workshop, commands, parent, half);
    edge(workshop, commands, parent, half, blocks);

    let probe = heavens::probe(|way| {
        let near = (way.with_y(0.0).normalize_or_zero().dot(sun().with_y(0.0).normalize()) * 0.5 + 0.5).clamp(0.0, 1.0);
        let low = Vec3::new(0.27, 0.23, 0.27).lerp(Vec3::new(0.72, 0.5, 0.31), near * near);
        let high = Vec3::new(0.05, 0.15, 0.26);
        let below = Vec3::new(0.34, 0.29, 0.3).lerp(Vec3::new(0.46, 0.36, 0.28), near);
        let up = (way.y * 1.7).clamp(0.0, 1.0).sqrt();
        let down = (-way.y * 6.0).clamp(0.0, 1.0);
        low.lerp(high, up).lerp(below, down) + Vec3::new(0.3, 0.2, 0.1) * way.dot(sun()).max(0.0).powi(12)
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 1500.0, ..default() },
        haze: Some(haze()),
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.8, 0.58), illuminance: 13_000.0, shadow_maps_enabled: true, ..default() },
        // Three maps and not the colony's four: from 1.1 km on the mist hides what a shadow would show.
        CascadeShadowConfigBuilder { num_cascades: 3, first_cascade_far_bound: 45.0, maximum_distance: 1100.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    // The open sky on the other side, so that what faces away from the sun still has a shape.
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.6, 0.72, 1.0), illuminance: 1_500.0, ..default() },
        Transform::default().looking_to(Vec3::new(-0.6, -0.55, -0.45), Vec3::Y),
        ChildOf(parent),
    ));
}

/// One of the refinery's own models, and whether it was found. `far` ones cast no shadows.
fn part(workshop: &mut Workshop, commands: &mut Commands, parent: Entity, name: &str, stand: Transform, far: bool) -> bool {
    let Some(pieces) = workshop.pieces(name) else { return false };
    for (mesh, slot) in pieces {
        let paint = workshop.paint(&slot);
        let mut piece = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), stand, ChildOf(parent)));
        if far || matches!(slot.as_str(), "decal" | "lamp" | "heat") {
            piece.insert(NotShadowCaster);
        }
        if far {
            piece.insert(NotShadowReceiver);
        }
    }
    true
}

/// Gasbags that hold up part of the weight, on cables. They float outside of where play ends.
fn balloons(workshop: &mut Workshop, commands: &mut Commands, parent: Entity, half: f32) {
    let steel = workshop.paint("steel");
    let cable = workshop.meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(8).without_caps());
    // Where it floats, which way it points, how big it is, and what it is tied to.
    let near = [
        (Vec3::new(half + 330.0, 430.0, -260.0), 0.9, 1.0, [Vec3::new(905.0, 150.0, -60.0), Vec3::new(905.0, 150.0, -300.0)]),
        (
            Vec3::new(-half - 150.0, 520.0, -760.0),
            2.3,
            1.15,
            [Vec3::new(-870.0, 240.0, -900.0), Vec3::new(-870.0, 240.0, -760.0)],
        ),
        (Vec3::new(430.0, 610.0, -half - 420.0), 0.25, 1.3, [Vec3::new(320.0, 140.0, -905.0), Vec3::new(500.0, 140.0, -905.0)]),
    ];
    for (at, turn, size, ties) in near {
        // Both sides see the same.
        for side in [Quat::IDENTITY, Quat::from_rotation_y(PI)] {
            let at = side * at;
            let turned = side * Quat::from_rotation_y(turn);
            part(
                workshop,
                commands,
                parent,
                "balloon",
                Transform::from_translation(at).with_rotation(turned).with_scale(Vec3::splat(size)),
                true,
            );
            for (tie, along) in ties.into_iter().zip([130.0, -130.0]) {
                let (from, to) = (side * tie, at + turned * Vec3::new(along, -84.0, 0.0) * size);
                let way = to - from;
                let line = Transform::from_translation((from + to) / 2.0)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, way.normalize()))
                    .with_scale(Vec3::new(1.0, way.length(), 1.0));
                commands.spawn((Mesh3d(cable.clone()), MeshMaterial3d(steel.clone()), line, NotShadowCaster, ChildOf(parent)));
            }
        }
    }
    // And others on their way, far off.
    for (at, turn, size) in [
        (Vec3::new(-1900.0, 760.0, -3100.0), 0.5, 1.5),
        (Vec3::new(900.0, 1150.0, -4300.0), 2.7, 1.8),
        (Vec3::new(3300.0, 520.0, -1300.0), 1.3, 1.3),
        (Vec3::new(2500.0, 980.0, 2900.0), 0.2, 1.7),
        (Vec3::new(-3400.0, 640.0, 1500.0), 1.9, 1.5),
        (Vec3::new(-900.0, 1300.0, 4100.0), 2.4, 1.8),
    ] {
        let stand = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(turn)).with_scale(Vec3::splat(size));
        part(workshop, commands, parent, "balloon", stand, true);
    }
}

/// A line of lights where play ends, at the height of the decks. None float where a deck is.
fn edge(workshop: &mut Workshop, commands: &mut Commands, parent: Entity, half: f32, blocks: &[Block]) {
    let mut dice = Dice(77);
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * PI / 2.0);
        for i in -8..8 {
            let along = (i as f32 + 0.5) * half / 8.0;
            let at = turn * Vec3::new(along, 158.0 + dice.spread(9.0), half + 14.0);
            let clear = |block: &Block| at.cmplt(block.min - 24.0).any() || at.cmpgt(block.max + 24.0).any();
            if blocks.iter().all(clear) {
                let stand = Transform::from_translation(at).with_rotation(turn).with_scale(Vec3::splat(1.25));
                part(workshop, commands, parent, "buoy", stand, true);
            }
        }
    }
}

/// The flat sea, which clouds.wesl raises into heaps: close rings of points under the fight, and
/// ever wider ones out to where the haze hides it.
fn plain() -> Mesh {
    const SPOKES: u32 = 224;
    let mut rings: Vec<f32> = (1..=48).map(|i| i as f32 * 30.0).collect();
    while rings[rings.len() - 1] < 27_000.0 {
        rings.push(rings[rings.len() - 1] * 1.045);
    }
    let mut positions = vec![Vec3::ZERO];
    for r in &rings {
        positions.extend((0..SPOKES).map(|i| {
            let (sin, cos) = (i as f32 / SPOKES as f32 * TAU).sin_cos();
            Vec3::new(cos * r, 0.0, sin * r)
        }));
    }
    let at = |ring: u32, spoke: u32| 1 + ring * SPOKES + spoke % SPOKES;
    let mut indices = Vec::new();
    for i in 0..SPOKES {
        indices.extend([0, at(0, i + 1), at(0, i)]);
        for ring in 1..rings.len() as u32 {
            let [a, b, c, d] = [at(ring - 1, i), at(ring - 1, i + 1), at(ring, i), at(ring, i + 1)];
            indices.extend([a, b, c, c, b, d]);
        }
    }
    let uvs = vec![Vec2::ONE; positions.len()];
    mesh(positions, uvs, indices)
}

/// Mist round the foot of everything that stands in the clouds, so that it fades into them. It lies
/// close, because what can be seen through is dear to draw.
fn skirts<'a>(standing: impl Iterator<Item = &'a Block>) -> Mesh {
    const SIDES: u32 = 14;
    // How far out, how high over the clouds, and how thick.
    const RINGS: [(f32, f32, f32); 4] = [(0.8, 40.0, 0.0), (0.86, 20.0, 0.45), (1.05, 6.0, 0.85), (2.0, -9.0, 1.0)];
    let (mut positions, mut uvs, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for block in standing {
        let middle = ((block.min + block.max) / 2.0).with_y(0.0);
        let first = positions.len() as u32;
        for (out, up, thick) in RINGS {
            for i in 0..SIDES {
                let (sin, cos) = (i as f32 / SIDES as f32 * TAU).sin_cos();
                positions.push(middle + Vec3::new(cos, 0.0, sin) * out * block.size().x + Vec3::Y * up);
                uvs.push(Vec2::new(0.0, thick));
            }
        }
        for ring in 1..RINGS.len() as u32 {
            for i in 0..SIDES {
                let at = |ring: u32, i: u32| first + ring * SIDES + i % SIDES;
                let [a, b, c, d] = [at(ring - 1, i), at(ring - 1, i + 1), at(ring, i), at(ring, i + 1)];
                indices.extend([a, b, c, c, b, d]);
            }
        }
    }
    mesh(positions, uvs, indices)
}

fn mesh(positions: Vec<Vec3>, uvs: Vec<Vec2>, indices: Vec<u32>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; positions.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices))
}

/// Closes in round a camera that sinks into the clouds. The sky and the sea do it for themselves.
pub fn close_in(sea: Query<&Sea>, mut cameras: Query<(&Transform, &mut DistanceFog), crate::voyage::Main>) {
    let Some(sea) = sea.iter().next() else { return };
    let clear = haze();
    for (camera, mut fog) in &mut cameras {
        // As `within` in clouds.wesl.
        let deep = ((sea.top + 4.0 - camera.translation.y) / 16.0).clamp(0.0, 1.0);
        let FogFalloff::Exponential { density } = &mut fog.bypass_change_detection().falloff else { continue };
        let wanted = 0.00011 + deep * deep * 0.026;
        if *density != wanted {
            *density = wanted;
            fog.color = clear.color.mix(&Color::linear_rgb(0.3, 0.27, 0.32), deep);
            fog.directional_light_color = clear.directional_light_color.mix(&Color::BLACK, deep);
        }
    }
}

/// Keeps the flares burning.
pub fn burn(mut flares: Query<(&mut Flare, &Transform)>, mut fx: ResMut<Fx>) {
    let now = fx.now;
    for (mut flare, mouth) in &mut flares {
        // Once the clock has started anew, or stood still for long.
        if (flare.next - now).abs() > 1.0 {
            flare.next = now;
        }
        while flare.next <= now {
            let dice = &mut flare.dice;
            let up = Vec3::new(dice.spread(3.0) + 5.0, dice.range(32.0, 46.0), dice.spread(3.0) + 3.0);
            fx.puff(Puff {
                kind: Kind::Fire,
                born: now,
                life: dice.range(0.7, 1.1),
                at: mouth.translation + Vec3::new(dice.spread(1.6), 0.0, dice.spread(1.6)),
                velocity: up,
                drag: 0.5,
                size: Vec2::new(7.0, 19.0),
                color: Vec3::new(1.0, 0.75, 0.5) * 1.5,
                hide: 0.35,
                seed: dice.unit(),
                weight: 0.0,
            });
            flare.next += 0.09;
        }
    }
}

/// Lightning that strikes a mech in the clouds: a crooked bolt from above, others from it into the
/// cloud, and the flash.
pub fn strike(fx: &mut Fx, feet: Vec3, dice: &mut Dice) {
    let (now, chest) = (fx.now, feet + Vec3::Y * 10.0);
    let bolt = |from: Vec3, to: Vec3, size: f32, life: f32, seed: f32| Puff {
        kind: Kind::Arc,
        born: now,
        life,
        at: from,
        velocity: to - from,
        drag: 0.0,
        size: Vec2::splat(size),
        color: Vec3::new(2.6, 3.0, 6.0),
        hide: 0.0,
        seed,
        weight: 0.0,
    };
    let mut from = chest + Vec3::new(dice.spread(60.0), 230.0, dice.spread(60.0));
    for step in (0..4).rev() {
        let to = chest
            + (from - chest) * (step as f32 / (step + 1) as f32)
            + Vec3::new(dice.spread(15.0), 0.0, dice.spread(15.0)) * step as f32 / 3.0;
        fx.puff(bolt(from, to, 5.0, 0.42, dice.unit()));
        from = to;
    }
    for _ in 0..7 {
        let away = dice.ball() * Vec3::new(75.0, 40.0, 75.0);
        fx.puff(bolt(chest, chest + away, 2.4, dice.range(0.2, 0.55), dice.unit()));
    }
    let glow = Puff {
        kind: Kind::Glow,
        velocity: Vec3::ZERO,
        size: Vec2::new(70.0, 120.0),
        color: Vec3::new(1.2, 1.4, 2.8),
        ..bolt(chest, chest, 0.0, 0.4, 0.0)
    };
    fx.puff(glow);
}
