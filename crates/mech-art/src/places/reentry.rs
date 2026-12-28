//! What rubs on the air as it falls through it, and glows and burns with that: metal that is hot where it meets the
//! wind, tongues of flame torn off it, and the fire that streams round a mech and past the eye.
//!
//! The air comes from -z here, as the ship's bow is the first thing that falls into it.

use super::gravamen::{Descent, PlasmaMaterial, jet, tube};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{MeshTag, MeshVertexBufferLayoutRef};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError};
use bevy::shader::ShaderRef;

/// Metal that glows from the air that rubs on it. It is put on the same mesh as the paint under it. Its
/// [`scorched`] tag says how hot it is.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ScorchMaterial {
    #[uniform(0)]
    scorch: [Vec4; 2],
    #[texture(1)]
    #[sampler(2)]
    threads: Handle<Image>,
}

impl ScorchMaterial {
    /// For what has this middle and is this large to each side, across the wind, and stays hot for `reach` meters.
    pub(super) fn new(middle: Vec2, half: Vec2, reach: f32, threads: Handle<Image>) -> Self {
        Self { scorch: [Vec4::new(middle.x, middle.y, half.x, half.y), Vec4::new(reach, 260.0, 0.0, 0.0)], threads }
    }
}

/// How hot something is, from 0 to 1, and where along z its front is.
pub(super) fn scorched(hot: f32, front: f32) -> MeshTag {
    let front = (front + 16_384.0).clamp(0.0, 32_767.0) as u32;
    MeshTag::new((hot.clamp(0.0, 1.0) * 1_023.0) as u32 | front << 10)
}

impl Material for ScorchMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/scorch.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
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
        // It lies exactly where the paint does, so it has to win against that.
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.bias.constant = 24;
            depth.bias.slope_scale = 1.0;
        }
        Ok(())
    }
}

/// Flames that are torn off something. How strong they are comes from the [`MeshTag`], from 0 to 1023.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct WakeMaterial {
    #[uniform(0)]
    pub(super) wake: [Vec4; 4],
    #[texture(1)]
    #[sampler(2)]
    pub(super) threads: Handle<Image>,
}

impl Material for WakeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/wake.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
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

/// The engines of a mech that burn astern, right into the fire: where each blows from, which way and how wide it
/// is, and how strongly. The game says so in every frame.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Retros {
    pub jets: [(Vec3, Vec3, f32); 2],
    pub strong: f32,
}

/// What that fire throws on the mech, from where the air meets it.
#[derive(Component)]
struct Lights;

/// The fire round the player's mech, the one that streams past the eye, and its engines when they burn astern.
#[derive(Component, Clone, Copy, PartialEq)]
enum Near {
    Mech { strong: f32 },
    Eye,
    Jet { side: usize, core: bool },
}

pub(super) fn materials(app: &mut App) {
    app.add_plugins((MaterialPlugin::<ScorchMaterial>::default(), MaterialPlugin::<WakeMaterial>::default()))
        .init_resource::<Retros>()
        // After the mech and the camera have moved, or it would trail behind them.
        .add_systems(PostUpdate, (stream, shine_on).before(TransformSystems::Propagate));
}

/// What a mech tears open: a blunt front, and flames along it and far behind. One meter to each side, toward +z.
pub(super) fn cowl(long: f32) -> Mesh {
    let rings: Vec<(f32, f32)> = (0..=18)
        .map(|ring| {
            let share = ring as f32 / 18.0;
            let along = share * share * long - 1.0;
            let wide = if along < 0.0 { (1.0 - along * along).max(0.0).sqrt() } else { 1.0 + 0.35 * along / long };
            (along, wide.max(0.04))
        })
        .collect();
    tube(&rings, 24, |turn, along| Vec3::new(turn.cos(), turn.sin(), along))
}

/// A pipe round the eye that the fire streams through: one meter wide, and so long before it and behind it.
pub(super) fn pipe(before: f32, behind: f32) -> Mesh {
    let rings: Vec<(f32, f32)> = (0..=20).map(|ring| (ring as f32 / 20.0 * (before + behind) - before, 1.0)).collect();
    tube(&rings, 24, |turn, along| Vec3::new(turn.cos(), turn.sin(), along))
}

pub(super) fn raise(scenery: &mut super::Scenery, commands: &mut Commands, parent: Entity, threads: &Handle<Image>) {
    let mut put = |near: Near, mesh: Mesh, wake: [Vec4; 4]| {
        commands.spawn((
            near,
            Mesh3d(scenery.workshop.meshes.add(mesh)),
            MeshMaterial3d(scenery.wakes.add(WakeMaterial { wake, threads: threads.clone() })),
            MeshTag::new(0),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    };
    let hot = |rim: f32| Vec3::new(5.4, 2.3, 0.75).extend(rim);
    let thin = |near: f32| Vec3::new(1.9, 0.3, 0.06).extend(near);
    let close = [hot(2.6), thin(12.0), Vec4::new(1.0, 0.35, 2.2, 0.5), Vec4::new(0.35, 1.0, 0.0, 0.0)];
    let wide = [hot(1.4), thin(16.0), Vec4::new(1.0, 0.45, 1.8, 0.66), Vec4::new(0.12, 1.0, 0.0, 0.0)];
    put(Near::Mech { strong: 1.0 }, cowl(9.0), close);
    put(Near::Mech { strong: 0.55 }, cowl(17.0), wide);
    // Fainter than the rest, or nothing else could be seen through it.
    let past = [
        hot(0.0) * 0.32,
        (Vec3::new(1.9, 0.3, 0.06) * 0.32).extend(3.0),
        Vec4::new(2.0, 0.4, 2.6, 0.72),
        Vec4::new(0.0, 0.0, 0.3, 0.0),
    ];
    put(Near::Eye, pipe(9.0, 15.0), past);
    commands.spawn((
        Lights,
        PointLight { color: Color::srgb(1.0, 0.42, 0.13), intensity: 0.0, range: 70.0, ..default() },
        Transform::default(),
        ChildOf(parent),
    ));
    let hoses = [
        (true, [Vec3::new(9.0, 10.0, 12.0), Vec3::new(1.4, 2.6, 6.5)]),
        (false, [Vec3::new(1.8, 2.4, 4.6), Vec3::new(0.35, 0.6, 1.9)]),
    ];
    for (core, [hot, thin]) in hoses {
        let plasma = [hot.extend(0.0), thin.extend(9.0), Vec4::new(1.0, 0.35, 4.6, 1.3)];
        let paint = scenery.plasma.add(PlasmaMaterial { plasma, threads: threads.clone() });
        let mesh = scenery.workshop.meshes.add(jet());
        for side in 0..2 {
            commands.spawn((
                Near::Jet { side, core },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                MeshTag::new(0),
                Transform::default(),
                Visibility::Hidden,
                NoFrustumCulling,
                NotShadowCaster,
                NotShadowReceiver,
                ChildOf(parent),
            ));
        }
    }
}

/// The side of the mech that meets the air glows with it.
fn shine_on(time: Res<Time>, descent: Res<Descent>, mut lights: Query<(&mut PointLight, &mut Transform), With<Lights>>) {
    let burn = descent.burn() * descent.blast.map_or(1.0, |blast| (1.0 - blast.seconds * 1.6).max(0.0));
    let t = time.elapsed_secs();
    let flicker = 0.8 + 0.12 * (t * 31.0).sin() + 0.08 * (t * 53.0).sin();
    for (mut light, mut place) in &mut lights {
        light.intensity = descent.flyer.map_or(0.0, |_| 6.0e7 * burn * flicker);
        if let Some((at, wind)) = descent.flyer {
            place.translation = at - wind * 13.0;
        }
    }
}

/// Keeps the fire on the mech and on the eye.
fn stream(
    time: Res<Time>,
    descent: Res<Descent>,
    retros: Res<Retros>,
    views: Query<&Transform, (crate::voyage::Main, Without<Near>)>,
    mut fires: Query<(&Near, &mut Transform, &mut MeshTag, &mut Visibility)>,
) {
    // The last blast blows all of it away.
    let burn = descent.burn() * descent.blast.map_or(1.0, |blast| (1.0 - blast.seconds * 1.6).max(0.0));
    for (near, mut place, mut tag, mut visibility) in &mut fires {
        let strong = match *near {
            Near::Mech { strong } => match descent.flyer {
                Some((at, wind)) => {
                    place.translation = at;
                    place.rotation = Quat::from_rotation_arc(Vec3::Z, wind);
                    // The wide one goes round the close one.
                    place.scale = if strong > 0.7 { Vec3::new(8.0, 10.5, 9.0) } else { Vec3::new(12.0, 14.0, 12.0) };
                    strong * burn
                }
                None => 0.0,
            },
            Near::Jet { side, core } => {
                let (at, way, bore) = retros.jets[side];
                let flicker = 0.94 + 0.06 * (time.elapsed_secs() * 61.0 + side as f32 * 2.0).sin();
                let (wide, long) = if core { (1.5, 34.0) } else { (3.1, 52.0) };
                place.translation = at;
                place.rotation = Quat::from_rotation_arc(Vec3::Z, way.normalize_or(Vec3::Z));
                place.scale = Vec3::new(wide, wide, long * flicker) * bore * (0.4 + 0.6 * retros.strong);
                retros.strong * flicker
            }
            Near::Eye => {
                let Some(view) = views.iter().next() else { continue };
                place.translation = view.translation;
                place.scale = Vec3::splat(13.0);
                0.6 * burn * burn
            }
        };
        tag.set_if_neq(MeshTag::new((strong.clamp(0.0, 1.0) * 1_023.0) as u32));
        visibility.set_if_neq(if strong > 0.02 { Visibility::Inherited } else { Visibility::Hidden });
    }
}
