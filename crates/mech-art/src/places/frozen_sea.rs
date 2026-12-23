//! A sea that froze in the eye of a storm. A black hole stands over the horizon and pulls a star
//! apart, and the ice mirrors both. The star gives the light, cold and from the side, and the
//! hole's disk a warm glow from ahead.

use super::{Arena, Backdrop, Block, Picture, Scenery, black_hole, swell};
use crate::{
    fx::Dice,
    heavens, ice,
    scars::Scars,
    shadows,
    surfaces::{self, FrostMaterial, Kind, Textures},
};
use bevy::{
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
use std::f32::consts::PI;

/// The gas of the disk, and the sky as the ice mirrors it. art/blender/frozen_sea.py paints both.
pub(super) const PICTURES: &[Picture] = &[("sea_gas.jpg", Kind::Numbers), ("sea_sky.jpg", Kind::Numbers)];

pub fn sun() -> Vec3 {
    black_hole::star()
}

/// The ice of the sea: the ground, and the waves on it.
pub type SeaMaterial = ExtendedMaterial<StandardMaterial, Sea>;

/// The most blocks that the ground mirrors.
const MIRRORED: usize = 24;

/// Matches `Sea` in ice_sea.wesl.
#[derive(ShaderType, Reflect, Debug, Clone)]
pub struct SeaSettings {
    /// Toward the star, and 0 for the ground or 1 for a wave.
    star: Vec4,
    /// Toward the hole, and how many blocks the ground mirrors.
    hole: Vec4,
    /// Two corners of each.
    boxes: [Vec4; MIRRORED * 2],
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Sea {
    #[uniform(50)]
    settings: SeaSettings,
    #[texture(51, visibility(fragment))]
    scars: Handle<Image>,
    #[texture(52)]
    #[sampler(53)]
    maps: Handle<Image>,
    #[texture(54)]
    bumps: Handle<Image>,
    #[texture(55)]
    mirrored: Handle<Image>,
}

impl MaterialExtension for Sea {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/ice_sea.wesl".into()
    }
}

/// The ground if it is given what stands on it, and otherwise a wave.
fn water(mirrors: Option<&[Block]>, t: &Textures, scars: &Scars) -> SeaMaterial {
    let mut boxes = [Vec4::ZERO; MIRRORED * 2];
    let blocks = mirrors.unwrap_or_default();
    debug_assert!(blocks.len() <= MIRRORED, "there is no room for all {} blocks in the ice", blocks.len());
    for (corners, block) in boxes.chunks_mut(2).zip(blocks) {
        (corners[0], corners[1]) = (block.min.extend(0.0), block.max.extend(0.0));
    }
    let wave = if mirrors.is_some() { 0.0 } else { 1.0 };
    let settings = SeaSettings {
        star: black_hole::star().extend(wave),
        hole: black_hole::hole().extend(blocks.len().min(MIRRORED) as f32),
        boxes,
    };
    ExtendedMaterial {
        // The ground works out its own reflections, and so has none here.
        base: StandardMaterial { emissive_exposure_weight: 0.0, reflectance: 0.36 * wave, ..default() },
        extension: Sea {
            settings,
            scars: scars.colony.clone(),
            maps: t.ice[0].clone(),
            bumps: t.ice[1].clone(),
            mirrored: t.own("sea_sky.jpg"),
        },
    }
}

/// The blocks that make up a wave to fight round.
struct Wave<'a> {
    step: &'a Block,
    wall: &'a Block,
    lip: &'a Block,
}

/// Sorts the blocks into waves and the rest. A lip is a block off the ground, its wall is what it
/// lies on, and the step is what stands against the wall.
fn sort(blocks: &[Block]) -> (Vec<Wave<'_>>, Vec<&Block>) {
    let meet = |a: &Block, b: &Block| {
        let room = (a.max.min(b.max) - a.min.max(b.min)).xz();
        // They share a side, or one lies over the other.
        room.min_element() > -0.01 && room.max_element() > 1.0
    };
    let mut waves = Vec::new();
    let mut rest: Vec<&Block> = blocks.iter().filter(|block| block.min.y == 0.0).collect();
    for lip in blocks.iter().filter(|block| block.min.y > 0.0) {
        let mut take = |found: &dyn Fn(&Block) -> bool| {
            let at = rest.iter().position(|block| found(block))?;
            Some(rest.swap_remove(at))
        };
        let Some(wall) = take(&|block| meet(block, lip) && block.max.y == lip.min.y) else { continue };
        let Some(step) = take(&|block| meet(block, wall)) else { continue };
        waves.push(Wave { step, wall, lip });
    }
    (waves, rest)
}

impl Wave<'_> {
    /// Where it stands with its front turned to +x, its parts seen from the side, and its length.
    fn lie(&self) -> (Transform, swell::Parts, f32) {
        let middle = |block: &Block| ((block.min + block.max) / 2.0).with_y(0.0);
        let front = (middle(self.lip) - middle(self.step)).normalize_or(Vec3::X);
        let stand = Transform::from_translation(middle(self.wall)).with_rotation(Quat::from_rotation_arc(Vec3::X, front));
        let part = |block: &Block| {
            let (far, half) = ((middle(block) - stand.translation).dot(front), (block.size() / 2.0).dot(front.abs()));
            Vec3::new(far - half, far + half, block.max.y)
        };
        let parts = swell::Parts { step: part(self.step), wall: part(self.wall), lip: part(self.lip), under: self.lip.min.y };
        (stand, parts, self.wall.size().dot(front.cross(Vec3::Y).abs()))
    }
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &Arena) -> Backdrop {
    let sky = black_hole::sky(scenery);
    let sky = scenery.hole.add(sky);
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky);
    lights(commands, parent);

    let (textures, scars) = (&scenery.workshop.models.textures, &scenery.workshop.scars);
    let ground = scenery.sea.add(water(Some(&arena.blocks), textures, scars));
    let water = scenery.sea.add(water(None, textures, scars));
    let ice = scenery.frost.add(surfaces::ice(textures, scars));
    // The fall of the horizon would be less than a pixel, and flat ice is a better mirror.
    let plain = Plane3d::default().mesh().size(36_000.0, 36_000.0).build();
    // The shader wants what the waves have as well.
    let plain = plain.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0_f32; 4]; 4]);
    let plain = scenery.workshop.meshes.add(plain);
    commands.spawn((Mesh3d(plain), MeshMaterial3d(ground), NotShadowCaster, ChildOf(parent)));

    let (waves, rest) = sort(&arena.blocks);
    for wave in &waves {
        let (stand, parts, long) = wave.lie();
        // Twins are the same wave, turned.
        let mesh = swell::wave(&parts, long, long as u32 * 31 + 5);
        let face = ice::Face::new(&mesh);
        let mesh = scenery.workshop.meshes.add(mesh);
        commands.spawn((Mesh3d(mesh), MeshMaterial3d(water.clone()), face, stand, ChildOf(parent)));
    }
    for block in rest {
        let size = block.size();
        let mesh = ice::block(size, (size.x * 7.0 + size.z * 131.0) as u32, 5.0);
        let face = ice::Face::new(&mesh);
        let mesh = scenery.workshop.meshes.add(mesh);
        commands.spawn((Mesh3d(mesh), MeshMaterial3d(ice.clone()), face, block.stand(), ChildOf(parent)));
    }
    edge(scenery, commands, parent, &ice, arena.half);
    storm(scenery, commands, parent, &water);

    let probe = heavens::probe(|way| {
        let toward = |to: Vec3, wide: f32| ((way.dot(to) - wide) / (1.0 - wide)).clamp(0.0, 1.0);
        let disk = Vec3::new(1.0, 0.58, 0.3) * toward(black_hole::hole(), 0.86).powi(2) * 0.95;
        let star = Vec3::new(0.5, 0.72, 1.0) * toward(sun(), 0.8).powi(3) * 0.9;
        // A veil of stars overhead and behind, so that no side of a mech is lost in the dark.
        let veil = Vec3::new(0.05, 0.075, 0.115) * (0.5 + 0.5 * way.z + 0.35 * way.y).clamp(0.15, 1.0);
        let ice = Vec3::new(0.035, 0.07, 0.095) * (-way.y * 4.0).clamp(0.0, 1.0);
        (disk + star + veil) * (1.0 + way.y * 5.0).clamp(0.0, 1.0) + ice
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 3000.0, ..default() },
        haze: None,
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.78, 0.89, 1.0), illuminance: 10_500.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    // The glow of the disk.
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.68, 0.42), illuminance: 5_200.0, ..default() },
        Transform::default().looking_to(-black_hole::hole(), Vec3::Y),
        ChildOf(parent),
    ));
    // Starlight from behind, to read a mech by against the glow.
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.7, 0.8, 1.0), illuminance: 1_900.0, ..default() },
        Transform::default().looking_to(Vec3::new(-0.35, -0.55, -0.75), Vec3::Y),
        ChildOf(parent),
    ));
}

/// Plates of ice that the storm pushed up all round, just outside where play ends. They are low, so
/// that the horizon stays open.
fn edge(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, ice: &Handle<FrostMaterial>, half: f32) {
    let mut dice = Dice(33);
    let sizes = [
        (Vec3::new(52.0, 11.0, 16.0), 0.9),
        (Vec3::new(34.0, 17.0, 13.0), 0.4),
        (Vec3::new(44.0, 8.0, 22.0), 1.0),
        (Vec3::new(26.0, 23.0, 12.0), 0.15),
    ];
    let kinds = sizes
        .iter()
        .enumerate()
        .map(|(i, (size, flat))| (scenery.workshop.meshes.add(ice::berg(*size, 60 + i as u32, *flat)), *size));
    let kinds: Vec<_> = kinds.collect();
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * PI / 2.0);
        let mut along = -half - 20.0;
        while along < half + 20.0 {
            let (mesh, size) = &kinds[(dice.unit() * 3.99) as usize];
            let lean = dice.spread(0.35);
            let out = half + 5.0 + size.z / 2.0 + size.x / 2.0 * lean.abs().sin() + dice.unit() * 12.0;
            let place = turn * Vec3::new(along + size.x / 2.0, -dice.unit() * 3.0, out);
            let tipped = turn * Quat::from_euler(EulerRot::YXZ, lean, dice.range(-0.1, 0.35), dice.spread(0.16));
            let stand = Transform::from_translation(place).with_rotation(tipped);
            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(ice.clone()), stand, NotShadowCaster, ChildOf(parent)));
            along += size.x * dice.range(0.75, 1.9);
        }
    }
}

/// The great waves round about: which way they are, in degrees to the right of straight ahead, how
/// far off, how long and how high. Under the hole and the star the horizon stays low.
const STORM: &[[f32; 4]] = &[
    [-104.0, 1480.0, 1200.0, 280.0],
    [-141.0, 1720.0, 1300.0, 340.0],
    [178.0, 1500.0, 1100.0, 250.0],
    [139.0, 1740.0, 1350.0, 370.0],
    [99.0, 1500.0, 1100.0, 300.0],
    [66.0, 1900.0, 1000.0, 170.0],
    [-72.0, 1950.0, 1200.0, 140.0],
    [-122.0, 2700.0, 2000.0, 640.0],
    [159.0, 2750.0, 2200.0, 720.0],
    [118.0, 2800.0, 1900.0, 600.0],
    [-163.0, 3000.0, 1800.0, 560.0],
    [84.0, 3000.0, 1600.0, 380.0],
    [-88.0, 3300.0, 1700.0, 330.0],
    [47.0, 3600.0, 1500.0, 150.0],
    [-41.0, 3700.0, 1700.0, 130.0],
    [-12.0, 4600.0, 1900.0, 105.0],
    [21.0, 5200.0, 2300.0, 120.0],
];

fn storm(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, water: &Handle<SeaMaterial>) {
    const LONG: f32 = 1000.0;
    const HIGH: f32 = 200.0;
    let mut dice = Dice(5);
    let kinds: Vec<_> = (0..4).map(|seed| scenery.workshop.meshes.add(swell::great_wave(LONG, HIGH, 11 + seed))).collect();
    for (index, [yaw, far, long, high]) in STORM.iter().enumerate() {
        let (sin, cos) = yaw.to_radians().sin_cos();
        let at = Vec3::new(sin, 0.0, -cos) * *far;
        // It comes toward the middle, more or less.
        let turn = Quat::from_rotation_arc(Vec3::X, -at.normalize()) * Quat::from_rotation_y(dice.spread(0.4));
        let scale = Vec3::new(high / HIGH, high / HIGH, long / LONG);
        commands.spawn((
            Mesh3d(kinds[index % kinds.len()].clone()),
            MeshMaterial3d(water.clone()),
            Transform::from_translation(at).with_rotation(turn).with_scale(scale),
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(min: [f32; 3], max: [f32; 3]) -> Block {
        Block { min: min.into(), max: max.into(), ice: true }
    }

    #[test]
    fn three_blocks_make_a_wave_whichever_way_it_breaks() {
        // One that breaks toward -z, and a slab on its own.
        let blocks = [
            block([-50.0, 0.0, 10.0], [50.0, 20.0, 30.0]),
            block([-50.0, 0.0, -10.0], [50.0, 36.0, 10.0]),
            block([-50.0, 36.0, -28.0], [50.0, 56.0, 10.0]),
            block([200.0, 0.0, 0.0], [240.0, 14.0, 12.0]),
        ];
        let (waves, rest) = sort(&blocks);
        assert_eq!((waves.len(), rest.len()), (1, 1));
        let (stand, parts, long) = waves[0].lie();
        assert!((stand.rotation * Vec3::X).distance(Vec3::NEG_Z) < 1e-4);
        assert!((long - 100.0).abs() < 1e-3);
        assert!(parts.step.distance(Vec3::new(-30.0, -10.0, 20.0)) < 1e-3, "{parts:?}");
        assert!(parts.lip.distance(Vec3::new(-10.0, 28.0, 56.0)) < 1e-3 && parts.under == 36.0, "{parts:?}");
    }

    #[test]
    fn great_waves_stay_out_of_the_fight() {
        for [yaw, far, long, high] in STORM {
            // The nearest its foot can come, against the farthest corner of play that way.
            let (sin, cos) = yaw.to_radians().sin_cos();
            let corner = 800.0 / sin.abs().max(cos.abs());
            assert!(far - high * 0.9 > corner, "the wave at {yaw} reaches into play");
            assert!(*long > *high);
        }
    }
}
