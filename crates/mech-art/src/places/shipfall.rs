//! The ice moon. A low, pale sun, a banded giant that takes up a quarter of the sky, and a
//! warship whose bow stands out of the ice a kilometre behind the fight.

use super::{Backdrop, Block, Column, Scenery, SteamMaterial, Vent};
use crate::{
    fx::Dice,
    heavens::{self, Heavens, HeavensMaterial},
    ice, shadows,
    surfaces::{self, FrostMaterial},
};
use bevy::{
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::MeshTag,
    platform::collections::HashMap,
    prelude::*,
};
use std::f32::consts::PI;

/// Low and to the left, a little behind the start, so that what you look at is lit from its side.
pub fn sun() -> Vec3 {
    Vec3::new(-0.8, 0.36, 0.4).normalize()
}

fn giant() -> Vec3 {
    Vec3::new(0.38, 0.3, -1.0).normalize()
}

/// What art/blender/shipfall.py calls the part of the ship for a block of this size.
pub fn part_name(size: Vec3) -> String {
    format!("ship_{}x{}x{}", size.x.round(), size.z.round(), size.y.round())
}

/// The sine of half the giant's width: it is 50 degrees across.
const GIANT: f32 = 0.42;

pub(super) fn raise(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    half: f32,
    blocks: &[Block],
    vents: &[Vent],
) -> Backdrop {
    let sky = scenery.heavens.add(HeavensMaterial {
        sky: Heavens {
            sun: sun().extend(1.0),
            giant: giant().extend(GIANT),
            axis: Vec3::new(-0.36, 0.85, 0.5).normalize().extend(0.1),
        },
        stars: scenery.sky.stars(),
        giant: scenery.workshop.models.textures.giant.clone(),
        rings: scenery.workshop.models.textures.rings.clone(),
    });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky);
    lights(commands, parent);

    let ice = scenery.frost.add(surfaces::ice(&scenery.workshop.models.textures, &scenery.workshop.scars));
    let mut ship: HashMap<String, Handle<FrostMaterial>> = HashMap::default();
    for (index, block) in blocks.iter().enumerate() {
        let stand = block.stand();
        let size = block.size();
        if block.ice {
            // Twins are the same block, turned.
            let seed = (size.x * 7.0 + size.z * 131.0 + size.y * 1_709.0) as u32;
            let mesh = ice::block(size, seed, 5.0);
            let face = ice::Face::new(&mesh);
            let mesh = scenery.workshop.meshes.add(mesh);
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(ice.clone()), face, stand, ChildOf(parent)));
            if block.min.y == 0.0 {
                let mesh = scenery.workshop.meshes.add(ice::drift(size, seed));
                commands.spawn((Mesh3d(mesh), MeshMaterial3d(ice.clone()), stand, NotShadowCaster, ChildOf(parent)));
            }
            continue;
        }
        let name = part_name(size);
        if !wreck(scenery, commands, parent, &mut ship, &name, stand, false) {
            warn!("block {index} has no model, {name}. art/blender/shipfall.py makes them.");
        }
        if block.min.y == 0.0 && size.y > 15.0 && (size.x.min(size.z) > 6.0) {
            let mesh = scenery.workshop.meshes.add(ice::drift(size + Vec3::new(5.0, 0.0, 5.0), index as u32));
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(ice.clone()), stand, NotShadowCaster, ChildOf(parent)));
        }
    }

    // The rest of the ship. The bow leans up out of the ice, and the engines lie where they fell.
    let way = Vec3::new(0.55, 0.83, 0.1).normalize();
    let bow = Quat::from_rotation_arc(Vec3::Y, way) * Quat::from_rotation_y(-1.9);
    wreck(
        scenery,
        commands,
        parent,
        &mut ship,
        "bow",
        Transform::from_xyz(-1500.0, -230.0, -1850.0).with_rotation(bow).with_scale(Vec3::splat(1.8)),
        true,
    );
    let stern = Quat::from_euler(EulerRot::YXZ, -0.85, -0.12, 0.16);
    wreck(scenery, commands, parent, &mut ship, "stern", Transform::from_xyz(1330.0, 20.0, -520.0).with_rotation(stern), true);

    let ground = scenery.workshop.meshes.add(ice::plain(half + 20.0, 24_000.0));
    commands.spawn((Mesh3d(ground), MeshMaterial3d(ice.clone()), NotShadowCaster, ChildOf(parent)));
    edge(scenery, commands, parent, &ice, half);
    for (index, vent) in vents.iter().enumerate() {
        steam(scenery, commands, parent, &ice, index, vent);
    }

    let probe = heavens::probe(|way| {
        let toward = |to: Vec3, wide: f32| ((way.dot(to) - wide) / (1.0 - wide)).clamp(0.0, 1.0);
        let planet = Vec3::new(0.56, 0.56, 0.54) * toward(giant(), 0.86).sqrt();
        let ground = Vec3::new(0.24, 0.31, 0.37) * (-way.y * 5.0).clamp(0.0, 1.0);
        let low = Vec3::new(0.09, 0.13, 0.17) * (1.0 - way.y.abs() * 3.0).clamp(0.0, 1.0);
        Vec3::splat(0.014) + (planet + low) * (1.0 + way.y * 5.0).clamp(0.0, 1.0) + ground
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 2300.0, ..default() },
        haze: Some(DistanceFog {
            color: Color::linear_rgb(0.05, 0.085, 0.115),
            directional_light_color: Color::linear_rgb(0.16, 0.14, 0.12),
            directional_light_exponent: 14.0,
            falloff: FogFalloff::Exponential { density: 0.00016 },
        }),
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.93, 0.84), illuminance: 11_000.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    // What the giant throws back: enough to read a mech by on its dark side.
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.8, 0.92, 1.0), illuminance: 2_300.0, ..default() },
        Transform::default().looking_to(-(giant() + Vec3::Y * 0.35), Vec3::Y),
        ChildOf(parent),
    ));
}

/// A piece of the ship, and whether it was found in the file. `far` ones neither cast shadows nor
/// have any fall on them.
fn wreck(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    paints: &mut HashMap<String, Handle<FrostMaterial>>,
    name: &str,
    stand: Transform,
    far: bool,
) -> bool {
    let Some(pieces) = scenery.workshop.pieces(name) else { return false };
    for (mesh, slot) in pieces {
        let mut piece = commands.spawn((Mesh3d(mesh), stand, ChildOf(parent)));
        if matches!(slot.as_str(), "decal" | "lamp" | "heat") {
            piece.insert((MeshMaterial3d(scenery.workshop.paint(&slot)), NotShadowCaster));
        } else {
            let (textures, scars) = (&scenery.workshop.models.textures, &scenery.workshop.scars);
            let paint = paints.entry(slot).or_insert_with_key(|slot| scenery.frost.add(surfaces::frosted(slot, textures, scars)));
            piece.insert(MeshMaterial3d(paint.clone()));
        }
        if far {
            piece.insert((NotShadowCaster, NotShadowReceiver));
        }
    }
    true
}

/// A broken wall of ice all round, just outside where play ends, and bergs beyond it.
fn edge(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, ice: &Handle<FrostMaterial>, half: f32) {
    let mut dice = Dice(21);
    let sizes = [
        (Vec3::new(110.0, 58.0, 66.0), 0.9),
        (Vec3::new(150.0, 40.0, 80.0), 1.0),
        (Vec3::new(96.0, 104.0, 76.0), 0.15),
        (Vec3::new(170.0, 74.0, 90.0), 0.5),
        (Vec3::new(76.0, 150.0, 70.0), 0.0),
        (Vec3::new(130.0, 92.0, 84.0), 0.75),
    ];
    let kinds = sizes
        .iter()
        .enumerate()
        .map(|(i, (size, flat))| (scenery.workshop.meshes.add(ice::berg(*size, 900 + i as u32, *flat)), *size));
    let kinds: Vec<_> = kinds.collect();
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * PI / 2.0);
        let mut along = -half - 60.0;
        while along < half + 60.0 {
            let (mesh, size) = &kinds[(dice.unit() * 5.99) as usize];
            let lean = dice.spread(0.12);
            // Far enough out that no corner of it reaches into play.
            let out = half + 5.0 + size.z / 2.0 + size.x / 2.0 * lean.abs().sin() + dice.unit() * 14.0;
            let place = turn * Vec3::new(along + size.x / 2.0, -dice.unit() * 6.0, out);
            let turned = turn * Quat::from_rotation_y(lean + if dice.unit() < 0.5 { PI } else { 0.0 });
            let stand = Transform::from_translation(place).with_rotation(turned);
            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(ice.clone()), stand, ChildOf(parent)));
            along += size.x * dice.range(0.55, 0.85);
        }
    }
    for _ in 0..150 {
        let (sin, cos) = (dice.unit() * PI * 2.0).sin_cos();
        let far = 1_500.0 + dice.unit().powi(2) * 9_000.0;
        let (mesh, _) = &kinds[(dice.unit() * 5.99) as usize];
        let scale = dice.range(0.9, 2.2) * (0.7 + far / 4_500.0);
        // Not across the way out from the bow or the engines.
        let at = Vec3::new(cos * far, -8.0 * scale - far * far / 840_000.0, sin * far);
        if (at.xz() - Vec2::new(-1350.0, -1830.0)).length() < 620.0 || (at.xz() - Vec2::new(1350.0, -560.0)).length() < 480.0 {
            continue;
        }
        let turned = Quat::from_euler(EulerRot::YXZ, dice.unit() * PI * 2.0, dice.spread(0.16), dice.spread(0.16));
        let stand = Transform::from_translation(at).with_rotation(turned).with_scale(Vec3::new(
            scale,
            scale * dice.range(0.7, 1.7),
            scale,
        ));
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(ice.clone()),
            stand,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    }
}

/// A vent's low lip of ice, its glowing throat, and its column of steam.
fn steam(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, ice: &Handle<FrostMaterial>, index: usize, vent: &Vent) {
    let workshop = &mut scenery.workshop;
    let lip = workshop.meshes.add(ice::crater(vent.radius, 40 + index as u32));
    commands.spawn((Mesh3d(lip), MeshMaterial3d(ice.clone()), Transform::from_translation(vent.at), ChildOf(parent)));
    let throat = workshop
        .meshes
        .add(Rectangle::from_length(vent.radius * 3.4).mesh().build().rotated_by(Quat::from_rotation_x(-PI / 2.0)));
    let glow = workshop.paint("vent");
    commands.spawn((
        Mesh3d(throat),
        MeshMaterial3d(glow),
        Transform::from_translation(vent.at + Vec3::Y * 0.12),
        NotShadowCaster,
        ChildOf(parent),
    ));
    let material = scenery.steam.add(SteamMaterial {
        steam: [sun().extend(index as f32 * 0.173), Vec4::new(0.95, 0.9, 0.84, 0.0), Vec4::new(0.13, 0.2, 0.27, 0.0)],
        maps: workshop.models.textures.steam.clone(),
    });
    // Its foot is at the vent, and it reaches a little past where it stops lifting.
    let high = vent.height * 1.25;
    let card = workshop.meshes.add(Rectangle::new(vent.radius * 5.6, high).mesh().build().translated_by(Vec3::Y * high / 2.0));
    commands.spawn((
        Column { vent: index, force: 0.0 },
        Mesh3d(card),
        MeshMaterial3d(material),
        MeshTag::new(0),
        Transform::from_translation(vent.at),
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(parent),
    ));
}
