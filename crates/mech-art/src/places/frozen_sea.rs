//! A sea that froze in the eye of a storm. A black hole stands over the horizon and pulls a star
//! apart, and the ice mirrors both. The star gives the light, cold and from the side, and the
//! hole's disk a warm glow from ahead.

use super::{Arena, Backdrop, Block, Picture, Scenery, black_hole, swell};
use crate::{
    fx::Dice,
    heavens, ice,
    models::MechPart,
    scars::Scars,
    shadows,
    surfaces::{self, FrostMaterial, Kind, Textures},
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::{
        batching::NoAutomaticBatching,
        render_resource::{AsBindGroup, ColorWrites, Face, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    },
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

/// The most things that the ground mirrors, apart from mechs.
const MIRRORED: usize = 16;

/// Matches `Sea` in ice_sea.wesl.
#[derive(ShaderType, Reflect, Debug, Clone)]
pub struct SeaSettings {
    /// Toward the star, and 0 for the ground or 1 for a wave.
    star: Vec4,
    /// Toward the hole, and how many things the ground mirrors.
    hole: Vec4,
    /// Two corners of a box, or the middle of a dome with 1 and how far it reaches each way.
    solids: [Vec4; MIRRORED * 2],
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

/// The ground if it is given what it mirrors, and otherwise a wave.
fn water(mirrors: Option<&[[Vec4; 2]]>, t: &Textures, scars: &Scars) -> SeaMaterial {
    let mut solids = [Vec4::ZERO; MIRRORED * 2];
    let seen = mirrors.unwrap_or_default();
    debug_assert!(seen.len() <= MIRRORED, "there is no room for all {} solids in the ice", seen.len());
    for (to, solid) in solids.chunks_mut(2).zip(seen) {
        to.copy_from_slice(solid);
    }
    let wave = if mirrors.is_some() { 0.0 } else { 1.0 };
    let settings = SeaSettings {
        star: black_hole::star().extend(wave),
        hole: black_hole::hole().extend(seen.len().min(MIRRORED) as f32),
        solids,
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

/// A mech as the ice mirrors it. The ice itself only works out how the sky and what stands still look
/// in it.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(OnlyDepth)]
pub struct MirrorMaterial {
    /// Toward the star, toward the hole, and the mech's color.
    #[uniform(0)]
    lights: [Vec4; 3],
    #[texture(1)]
    #[sampler(2)]
    maps: Handle<Image>,
    #[texture(3)]
    mirrored: Handle<Image>,
    /// Every shape is drawn twice. The first time only finds out what is in front, because all of
    /// them are see-through and one mustn't show through another.
    only_depth: bool,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct OnlyDepth(bool);

impl From<&MirrorMaterial> for OnlyDepth {
    fn from(material: &MirrorMaterial) -> Self {
        Self(material.only_depth)
    }
}

impl Material for MirrorMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/sea_mech.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/sea_mech.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    /// After the sky, and before smoke and fire.
    fn depth_bias(&self) -> f32 {
        if self.only_depth { -9.0e6 } else { -8.0e6 }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        pipeline: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Upside down, its faces turn the other way.
        pipeline.primitive.cull_mode = Some(Face::Front);
        if let Some(depth) = &mut pipeline.depth_stencil {
            depth.depth_write_enabled = key.bind_group_data.0.into();
        }
        if let (true, Some(fragment)) = (key.bind_group_data.0, &mut pipeline.fragment) {
            fragment.shader_defs.push("ONLY_DEPTH".into());
            for target in fragment.targets.iter_mut().flatten() {
                target.write_mask = ColorWrites::empty();
            }
        }
        Ok(())
    }
}

/// On the ice: what mechs of each color are drawn with in it, and the pictures that takes.
#[derive(Component)]
pub(crate) struct Mirrors {
    paints: Vec<(Vec3, [Handle<MirrorMaterial>; 2])>,
    maps: Handle<Image>,
    mirrored: Handle<Image>,
}

impl Mirrors {
    fn paint(&mut self, color: Vec3, materials: &mut Assets<MirrorMaterial>) -> [Handle<MirrorMaterial>; 2] {
        if let Some((_, paint)) = self.paints.iter().find(|(of, _)| *of == color) {
            return paint.clone();
        }
        let paint = [true, false].map(|only_depth| {
            materials.add(MirrorMaterial {
                lights: [black_hole::star(), black_hole::hole(), color].map(|part| part.extend(0.0)),
                maps: self.maps.clone(),
                mirrored: self.mirrored.clone(),
                only_depth,
            })
        });
        self.paints.push((color, paint.clone()));
        paint
    }
}

/// A shape that has been looked at, and a mech's shape in the ice.
#[derive(Component)]
pub(crate) struct Reflected;
#[derive(Component)]
pub(crate) struct Reflection;

/// Gives every piece of a mech that casts a shadow a reflection, for as long as there is ice.
pub(crate) fn reflect(
    mut commands: Commands,
    mut ice: Query<&mut Mirrors>,
    mut materials: ResMut<Assets<MirrorMaterial>>,
    shapes: Query<(Entity, &Mesh3d, &Transform, &ChildOf), (With<shadows::Caster>, Without<Reflected>)>,
    parts: Query<&MechPart>,
    old: Query<Entity, With<Reflection>>,
    seen: Query<Entity, With<Reflected>>,
) {
    let Some(mut mirrors) = ice.iter_mut().next() else {
        for shape in &old {
            commands.entity(shape).despawn();
        }
        for shape in &seen {
            commands.entity(shape).remove::<Reflected>();
        }
        return;
    };
    for (shape, mesh, place, parent) in &shapes {
        commands.entity(shape).insert(Reflected);
        let Ok(MechPart(color)) = parts.get(parent.0) else { continue };
        for material in mirrors.paint(*color, &mut materials) {
            commands.spawn((
                Reflection,
                Mesh3d(mesh.0.clone()),
                MeshMaterial3d(material),
                *place,
                NotShadowCaster,
                // It shows where the mech itself is out of sight.
                NoFrustumCulling,
                // Joined into one draw, most of a mech's pieces go missing in the game.
                NoAutomaticBatching,
                ChildOf(parent.0),
            ));
        }
    }
}

/// Sorts the blocks into waves, each a heap of blocks that touch with something hanging over, and
/// the rest.
fn sort(blocks: &[Block]) -> (Vec<Vec<&Block>>, Vec<&Block>) {
    let touch = |a: &Block, b: &Block| (a.max.min(b.max) - a.min.max(b.min)).xz().min_element() > -0.01;
    let mut left: Vec<&Block> = blocks.iter().collect();
    let (mut waves, mut rest) = (Vec::new(), Vec::new());
    while let Some(block) = left.pop() {
        let mut heap = vec![block];
        let mut next = 0;
        while let Some(block) = heap.get(next).copied() {
            heap.extend(left.extract_if(.., |other| touch(block, other)));
            next += 1;
        }
        if heap.iter().any(|block| block.min.y > 0.0) { waves.push(heap) } else { rest.extend(heap) }
    }
    (waves, rest)
}

/// Where a wave stands with its front turned to +x, and what each stretch of it is made of.
fn lie(wave: &[&Block]) -> Option<(Transform, Vec<(Vec2, swell::Parts)>)> {
    let middle = |block: &Block| ((block.min + block.max) / 2.0).with_y(0.0);
    // A lip hangs over the front of the wall that it lies on.
    let (lip, wall) = wave.iter().filter(|block| block.min.y > 0.0).find_map(|lip| {
        let under = |wall: &&&Block| wall.max.y == lip.min.y && (middle(wall) - middle(lip)).abs().min_element() < 0.01;
        Some((lip, wave.iter().find(under)?))
    })?;
    let front = (middle(lip) - middle(wall)).try_normalize()?;
    let stand = Transform::from_translation(middle(wall)).with_rotation(Quat::from_rotation_arc(Vec3::X, front));
    let back = stand.rotation.inverse();
    let turned: Vec<(Vec3, Vec3)> = wave
        .iter()
        .map(|block| {
            let (a, b) = (back * (block.min - stand.translation), back * (block.max - stand.translation));
            (a.min(b), a.max(b))
        })
        .collect();
    let mut cuts: Vec<f32> = turned.iter().flat_map(|(low, high)| [low.z, high.z]).collect();
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    let stretches = cuts.windows(2).filter_map(|reach| {
        let at = (reach[0] + reach[1]) / 2.0;
        let mut here: Vec<_> = turned.iter().filter(|(low, high)| low.z < at && at < high.z).collect();
        here.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
        let (hung, ground): (Vec<_>, Vec<_>) =
            here.into_iter().map(|(low, high)| [low.xy(), high.xy()]).partition(|[low, _]| low.y > 0.0);
        Some((Vec2::new(reach[0], reach[1]), swell::Parts::new(&ground, &hung)?))
    });
    Some((stand, stretches.collect()))
}

/// A wave as the ice mirrors it: a dome over all of it but its ends and its lowest terrace.
fn dome(wave: &[&Block]) -> [Vec4; 2] {
    let box_of = |low: f32| {
        let tall = wave.iter().filter(|block| block.min.y == 0.0 && block.max.y >= low);
        tall.fold((Vec3::MAX, Vec3::MIN), |(min, max), block| (min.min(block.min), max.max(block.max)))
    };
    let highest = wave.iter().map(|block| block.max.y).fold(0.0, f32::max);
    let (min, max) = box_of(highest * 0.3);
    let reach = ((max - min) / 2.0 * Vec3::new(1.12, 0.0, 1.12)).with_y(highest);
    [((min + max) / 2.0).with_y(0.0).extend(1.0), reach.extend(0.0)]
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &Arena) -> Backdrop {
    let sky = black_hole::sky(scenery);
    let sky = scenery.hole.add(sky);
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky);
    lights(commands, parent);

    let (textures, scars) = (&scenery.workshop.models.textures, &scenery.workshop.scars);
    let (waves, rest) = sort(&arena.blocks);
    let boxes = rest.iter().map(|block| [block.min.extend(0.0), block.max.extend(0.0)]);
    let mirrored: Vec<_> = waves.iter().map(|wave| dome(wave)).chain(boxes).collect();
    let ground = scenery.sea.add(water(Some(&mirrored), textures, scars));
    let water = scenery.sea.add(water(None, textures, scars));
    let ice = scenery.frost.add(surfaces::ice(textures, scars));
    // The fall of the horizon would be less than a pixel, and flat ice is a better mirror.
    let plain = Plane3d::default().mesh().size(36_000.0, 36_000.0).build();
    // The shader wants what the waves have as well.
    let plain = plain.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0_f32; 4]; 4]);
    let plain = scenery.workshop.meshes.add(plain);
    let mirrors = Mirrors { paints: Vec::new(), maps: textures.ice[0].clone(), mirrored: textures.own("sea_sky.jpg") };
    commands.spawn((Mesh3d(plain), MeshMaterial3d(ground), mirrors, NotShadowCaster, ChildOf(parent)));

    for (stand, stretches) in waves.iter().filter_map(|wave| lie(wave)) {
        // Twins are the same wave, turned.
        let mesh = swell::wave(&stretches, stand.translation.length() as u32);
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
    fn touching_blocks_make_a_wave_whichever_way_it_breaks() {
        // One that breaks toward -z, with an arm on one side, and a slab on its own.
        let blocks = [
            block([-50.0, 0.0, 10.0], [50.0, 20.0, 30.0]),
            block([-50.0, 0.0, -10.0], [50.0, 36.0, 10.0]),
            block([-50.0, 36.0, -28.0], [50.0, 56.0, 10.0]),
            block([50.0, 0.0, -4.0], [70.0, 12.0, 12.0]),
            block([200.0, 0.0, 0.0], [240.0, 14.0, 12.0]),
        ];
        let (waves, rest) = sort(&blocks);
        assert_eq!((waves.len(), rest.len()), (1, 1));
        let (stand, stretches) = lie(&waves[0]).unwrap();
        assert!((stand.rotation * Vec3::X).distance(Vec3::NEG_Z) < 1e-4);
        assert_eq!(stretches.len(), 2);
        let long: Vec<f32> = stretches.iter().map(|(reach, _)| (reach.y - reach.x).round()).collect();
        let (middle, arm) =
            if long[0] == 100.0 { (&stretches[0].1, &stretches[1].1) } else { (&stretches[1].1, &stretches[0].1) };
        assert!(middle.terraces[1].distance(Vec2::new(-30.0, 20.0)) < 1e-3, "{middle:?}");
        assert!(middle.lip.distance(Vec3::new(28.0, 36.0, 56.0)) < 1e-3, "{middle:?}");
        assert!(arm.wall.distance(Vec3::new(-12.0, 4.0, 12.0)) < 1e-3, "{arm:?}");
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
