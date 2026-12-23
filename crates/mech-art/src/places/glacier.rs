//! The glacier: ice in layers under a sun that never quite sets, split by blue crevasses, with mountains round
//! it and an aurora over the dark half of the sky.

use super::{Arena, Backdrop, Scenery};
use crate::{
    fx::Dice,
    glacier as shapes, heavens, ice,
    kit::Kit,
    mech::Drive,
    shadows,
    surfaces::{self, FrostMaterial},
};
use bevy::{
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use std::f32::consts::PI;

/// Low, to the left and ahead of the start: it rakes across the snow and shines through edges of ice.
pub fn sun() -> Vec3 {
    Vec3::new(-0.86, 0.3, -0.42).normalize()
}

/// The sky, worked out in dusk.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DuskMaterial {
    #[uniform(0)]
    sun: Vec4,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    billows: Handle<Image>,
}

impl Material for DuskMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/dusk.wesl".into()
    }
    /// As in `heavens.rs`: after everything solid, and behind everything else that can be seen through.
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

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &Arena) -> Backdrop {
    let sky = scenery.dusk.add(DuskMaterial {
        sun: sun().extend(0.0),
        stars: scenery.sky.stars(),
        billows: scenery.workshop.models.textures.steam.clone(),
    });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky);
    lights(commands, parent);

    let (textures, scars) = (&scenery.workshop.models.textures, &scenery.workshop.scars);
    let ice = scenery.frost.add(surfaces::glacier(textures, scars));
    let rock = scenery.frost.add(surfaces::rock(textures, scars));
    let floor = arena.blocks.iter().map(|block| block.min.y).fold(0.0, f32::min);
    let mut firm = Vec::new();
    for block in &arena.blocks {
        if block.max.y == 0.0 && block.min.y == floor {
            firm.push((block.min, block.max));
            continue;
        }
        let (size, stand) = (block.size(), block.stand());
        let seed = (size.x * 7.0 + size.z * 131.0 + size.y * 1_709.0) as u32;
        let mesh = ice::tower(size, seed, 5.0);
        let face = ice::Face::new(&mesh);
        let mesh = scenery.workshop.meshes.add(mesh);
        commands.spawn((Mesh3d(mesh), MeshMaterial3d(ice.clone()), face, stand, ChildOf(parent)));
        let foot = if block.min.y == 0.0 { ice::drift(size, seed) } else { shapes::vault(size, seed) };
        let foot = scenery.workshop.meshes.add(foot);
        commands.spawn((Mesh3d(foot), MeshMaterial3d(ice.clone()), stand, NotShadowCaster, ChildOf(parent)));
    }
    let ground = scenery.workshop.meshes.add(shapes::surface(arena.half, floor, &firm));
    commands.spawn((Mesh3d(ground), MeshMaterial3d(ice.clone()), Transform::default(), ChildOf(parent)));
    let around = scenery.workshop.meshes.add(ice::surroundings(arena.half, 30_000.0));
    commands.spawn((Mesh3d(around), MeshMaterial3d(ice.clone()), NotShadowCaster, ChildOf(parent)));
    let mountains = scenery.workshop.meshes.add(shapes::mountains(2_300.0, 17_000.0));
    commands.spawn((Mesh3d(mountains), MeshMaterial3d(rock), NotShadowCaster, NotShadowReceiver, ChildOf(parent)));
    front(scenery, commands, parent, &ice, arena.half);
    giant(scenery, commands, parent);

    let probe = heavens::probe(|way| {
        let up = way.y.max(0.0);
        let toward = way.with_y(0.0).normalize_or(Vec3::X).dot(sun().with_y(0.0).normalize()) * 0.5 + 0.5;
        let low = Vec3::new(0.12, 0.14, 0.22).lerp(Vec3::new(0.82, 0.42, 0.24), toward.powi(4));
        let high = Vec3::new(0.05, 0.1, 0.2);
        let sky = low.lerp(high, (up * 2.6).min(1.0)) + Vec3::new(0.9, 0.55, 0.3) * way.dot(sun()).max(0.0).powi(24);
        let ground = Vec3::new(0.17, 0.23, 0.33);
        sky.lerp(ground, (-way.y * 6.0).clamp(0.0, 1.0))
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 2_600.0, ..default() },
        haze: Some(DistanceFog {
            color: Color::linear_rgb(0.1, 0.125, 0.2),
            directional_light_color: Color::linear_rgb(0.55, 0.25, 0.1),
            directional_light_exponent: 9.0,
            falloff: FogFalloff::Exponential { density: 0.00013 },
        }),
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.8, 0.6), illuminance: 11_500.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    // The dark half of the sky, with the aurora in it. It reaches down into the crevasses.
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.56, 0.78, 1.0), illuminance: 2_400.0, ..default() },
        Transform::default().looking_to(-Vec3::new(0.45, 1.0, 0.35), Vec3::Y),
        ChildOf(parent),
    ));
}

/// A war machine six hundred metres tall that the ice closed on long ago. It stands in the cliffs behind the
/// enemy's side, against the sunset, and out of reach.
fn giant(scenery: &mut Scenery, commands: &mut Commands, parent: Entity) {
    let kit = Kit { head: "lookout", torso: "rampart", legs: "buttress", arms: "stonemason", ..default() };
    let stance = Drive { lean: Vec2::new(13.0, 5.0), look: -24.0, aim: 1.0, ..default() };
    let stand = Transform::from_xyz(-850.0, -75.0, -1400.0)
        .with_rotation(Quat::from_rotation_y(PI + 0.42) * Quat::from_rotation_z(-0.07))
        .with_scale(Vec3::splat(38.0));
    let (textures, scars) = (&scenery.workshop.models.textures, &scenery.workshop.scars);
    let paints = |name: &str| surfaces::long_dead(name, textures, scars);
    // Small things, and what used to glow, can't be told from here.
    let parts = scenery
        .workshop
        .still(&kit, stance, &["rack"])
        .into_iter()
        .filter(|(name, _)| !matches!(name.as_str(), "decal" | "heat"));
    let parts: Vec<_> = parts.map(|(name, mesh)| (scenery.frost.add(paints(&name)), mesh)).collect();
    for (paint, mesh) in parts {
        let mesh = Mesh3d(scenery.workshop.meshes.add(mesh));
        commands.spawn((mesh, MeshMaterial3d(paint), stand, NotShadowCaster, NotShadowReceiver, ChildOf(parent)));
    }
}

/// Where play ends, the glacier stands on higher ground: cliffs of ice, one row behind another.
fn front(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, ice: &Handle<FrostMaterial>, half: f32) {
    let mut dice = Dice(47);
    let sizes = [
        (Vec3::new(190.0, 120.0, 110.0), 0.95),
        (Vec3::new(150.0, 170.0, 120.0), 0.8),
        (Vec3::new(230.0, 95.0, 130.0), 1.0),
        (Vec3::new(120.0, 230.0, 110.0), 0.35),
        (Vec3::new(170.0, 145.0, 120.0), 0.7),
    ];
    let kinds: Vec<_> = sizes
        .iter()
        .enumerate()
        .map(|(index, (size, flat))| (scenery.workshop.meshes.add(ice::berg(*size, 1_300 + index as u32, *flat)), *size))
        .collect();
    for (row, (off, larger)) in [(0.0, 1.0), (170.0, 1.55), (430.0, 2.2)].into_iter().enumerate() {
        for side in 0..4 {
            let turn = Quat::from_rotation_y(side as f32 * PI / 2.0);
            let reach = half + off + 90.0;
            let mut along = -reach;
            while along < reach {
                let (mesh, size) = &kinds[(dice.unit() * 4.99) as usize];
                let size = *size * larger;
                let lean = dice.spread(0.12);
                // Far enough out that no corner of it reaches into play.
                let out = half + off + 4.0 + size.z / 2.0 + size.x / 2.0 * lean.abs().sin() + dice.unit() * 16.0;
                let place = turn * Vec3::new(along + size.x / 2.0, -dice.unit() * 10.0, out);
                let turned = turn * Quat::from_rotation_y(lean + if dice.unit() < 0.5 { PI } else { 0.0 });
                let stand = Transform::from_translation(place).with_rotation(turned).with_scale(Vec3::splat(larger));
                let mut cliff = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(ice.clone()), stand, ChildOf(parent)));
                if row > 0 {
                    cliff.insert((NotShadowCaster, NotShadowReceiver));
                }
                along += size.x * dice.range(0.5, 0.8);
            }
        }
    }
}
