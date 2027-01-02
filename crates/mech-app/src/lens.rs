//! What a fight does to the air between it and the camera, all of it in the one step that every dot goes through anyway,
//! where Bevy turns the light of the picture into colors (`tonemapping`):
//!
//! - **Bent air.** A ring of pressed air runs out of every blast, and the air over hot engines shakes.
//! - **Speed.** What rushes past at the edge of the picture smears along the way it goes, and what is ahead stays sharp.
//! - **Rays.** Light streams out of blasts and off the sun, and whatever stands in front throws a shadow into it.
//!   That is worked out on a sixteenth of the dots.
//!
//! None of it needs to know how far away a dot is, because Apple's cards would have to be made to keep that. `bent_air`,
//! `speed_blur` and `light_rays` in the F2 panel say how much there is of each, and at 0 it isn't worked out at all. While frames run late all of it goes away (`Resolution::spare`).

use crate::Options;
use crate::art::{Exhausts, art_of, floor_under};
use crate::camera::ChaseCamera;
use crate::commit::Plan;
use crate::controls::Controls;
use crate::look::{Look, Style};
use crate::rearguard;
use crate::resolution::Resolution;
use crate::sim::{Shown, Sim};
use crate::umbra;
use crate::view_tuning::ViewTuning;
use bevy::anti_alias::fxaa::fxaa;
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping, tonemapping};
use bevy::ecs::schedule::ScheduleCleanupPolicy;
use bevy::post_process::bloom::bloom;
use bevy::prelude::*;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::{
    ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin,
};
use bevy::render::render_resource::binding_types::{sampler, texture_2d, uniform_buffer};
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::texture::{CachedTexture, TextureCache};
use bevy::render::view::{ExtractedView, ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use mech_art::fx::Fx;
use mech_art::impacts::{Blast, Impacts};
use mech_art::places::hearthside::Storm;
use mech_art::places::karman::Fall;
use mech_art::places::umbra::Gloom;

const SHOCKS: usize = 2;
const HEATS: usize = 4;
const RAYS: usize = 2;
/// How many times smaller the picture of the rays is, on each side.
const SMALLER: u32 = 4;
const RAYS_FORMAT: TextureFormat = TextureFormat::Rg11b10Ufloat;

/// Matches `Lens` in lens.wesl. Places on the picture go from 0 to 1, across and down, and sizes are in heights of it.
#[derive(Component, Clone, Copy, Default, ShaderType, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct Lens {
    /// Where a ring of pressed air is, how large it is, and how far it bends what is behind it.
    shocks: [Vec4; SHOCKS],
    /// Where hot air is, how large it is, and how far it bends.
    heats: [Vec4; HEATS],
    /// Where light streams from, how strongly, and how far.
    rays: [Vec4; RAYS],
    /// Its color, and how bright something has to be to give any.
    colors: [Vec4; RAYS],
    /// How far the camera goes while the shutter is open, as it sees that itself, and how high it is above the ground.
    going: Vec4,
    /// Which way is up for it.
    up: Vec4,
    /// What stays sharp: the middle of the player's mech, and how large that is.
    keep: Vec4,
    /// How much of the picture's half width and half height a ray ahead covers, how wide it is for its height, and the time.
    view: Vec4,
    /// How many shocks, heats and rays there are.
    count: UVec4,
}

pub fn plugin(app: &mut App) {
    app.add_plugins((ExtractComponentPlugin::<Lens>::default(), UniformComponentPlugin::<Lens>::default()))
        .add_systems(PostStartup, set)
        .add_systems(PostUpdate, look_through.after(TransformSystems::Propagate));
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    // Bevy's own step stays for every other camera, and until ours is ready.
    render
        .remove_systems_in_set(Core3d, tonemapping, ScheduleCleanupPolicy::RemoveSystemsOnly)
        .expect("Bevy turns light into colors in this step");
    render
        .init_resource::<SpecializedRenderPipelines<Steps>>()
        .add_systems(RenderStartup, prepare_steps)
        .add_systems(Render, (pick_steps.in_set(RenderSystems::Prepare), make_room.in_set(RenderSystems::PrepareResources)))
        .add_systems(
            Core3d,
            (tonemapping.run_if(not(ready)), finish.run_if(ready))
                .chain()
                .after(bloom)
                .before(fxaa)
                .in_set(Core3dSystems::PostProcess),
        );
}

/// What the command line asked for goes over what was saved.
fn set(options: Res<Options>, mut tuning: ResMut<ViewTuning>) {
    for param in ViewTuning::PARAMS {
        options.set.iter().filter(|(name, _)| name == param.name).for_each(|(_, value)| param.set(&mut tuning, *value));
    }
}

/// How the camera sees the world.
struct Eye {
    from_world: Mat4,
    /// Half the height and half the width of the picture, a meter ahead.
    half: Vec2,
    at: Vec3,
}

impl Eye {
    /// Where something is on the picture, and how many heights of the picture a meter is there. Behind the camera it is
    /// nowhere.
    fn sees(&self, at: Vec3) -> Option<(Vec2, f32)> {
        let seen = self.from_world.transform_point3(at);
        let ahead = -seen.z;
        (ahead > 1.0).then(|| {
            let flat = seen.xy() / ahead / self.half;
            (Vec2::new(flat.x, -flat.y) * 0.5 + 0.5, 0.5 / (ahead * self.half.y))
        })
    }

    /// The same for something as far off as the sun.
    fn sees_far(&self, toward: Vec3) -> Option<Vec2> {
        self.sees(self.at + toward * 50_000.0).map(|(place, _)| place)
    }
}

/// Seconds that a ring of pressed air runs, and how far it gets for each root of a blast's power.
const RUNS: f32 = 0.5;
const REACHES: f32 = 62.0;

/// A blast's ring after `age` seconds: how large it is in meters, and how far it bends what is behind it.
fn ring(blast: &Blast, age: f32) -> Option<(f32, f32)> {
    let part = age / RUNS;
    let size = blast.power.clamp(0.5, 9.0).sqrt();
    // Out fast, then slowly.
    (0.0..1.0).contains(&part).then(|| (REACHES * size * (1.0 - (1.0 - part).powi(3)), 6.5 * size * (1.0 - part).powf(1.3)))
}

fn look_through(
    mut commands: Commands,
    time: Res<Time>,
    (set, look, resolution): (Res<ViewTuning>, Res<Look>, Res<Resolution>),
    (sim, shown, plan, gloom, fall, storm): (Res<Sim>, Res<Shown>, Res<Plan>, Res<Gloom>, Res<Fall>, Res<Storm>),
    controls: Res<Controls>,
    (fx, impacts, exhausts): (Res<Fx>, Res<Impacts>, Res<Exhausts>),
    camera: Single<(Entity, &GlobalTransform, &Projection, Option<&mut Lens>), With<ChaseCamera>>,
    mut before: Local<Option<(Vec3, Vec3)>>,
) {
    let (camera, at, projection, lens) = camera.into_inner();
    let mut now = Lens::default();
    let spare = resolution.spare();
    let size = resolution.size.as_vec2().max(Vec2::ONE);
    if let Projection::Perspective(shape) = projection
        && look.shown == Style::Art
    {
        let high = (shape.fov / 2.0).tan();
        let wide = size.x / size.y;
        let eye = Eye { from_world: at.affine().inverse().into(), half: Vec2::new(high * wide, high), at: at.translation() };
        now.view = Vec4::new(eye.half.x, eye.half.y, wide, time.elapsed_secs_wrapped() % 60.0);
        bend(&mut now, &eye, set.bent_air * spare, fx.now, impacts.blasts(), &exhausts);
        let lights = lights(sim.place(), &gloom, &fall, storm.open * storm.morning, eye.at, rearguard::leaves(&sim.world));
        stream(&mut now, &eye, set.light_rays * spare, fx.now, impacts.blasts(), &lights);
        // The camera's own way and not the mech's: the picture shows what that one passes.
        // While time stands still, it is as fast as it was.
        let gone = before.map_or(
            Vec3::ZERO,
            |(before, gone)| {
                if time.delta_secs() > 0.0 { (eye.at - before) / time.delta_secs() } else { gone }
            },
        );
        let player = shown.player();
        // Whoever looks round while time is slow wants to see what is there.
        // So does whoever watches a fight again, except at the pace and from the place that it was fought from.
        let much = if sim.is_replay() && !sim.feels_flown(controls.as_flown) { 0.0 } else { set.speed_blur };
        let much = much * spare * (1.0 - plan.slows());
        rush(&mut now, &eye, much, gone, player.position, floor_under(&sim, eye.at));
        *before = Some((eye.at, gone));
    } else {
        *before = None;
    }
    match lens {
        Some(mut lens) => *lens = now,
        None => {
            commands.entity(camera).insert(now);
        }
    }
}

fn bend(lens: &mut Lens, eye: &Eye, much: f32, now: f32, blasts: &[Blast], exhausts: &Exhausts) {
    if much <= 0.0 {
        return;
    }
    // None from guns, and only the two strongest: the ring that says when to dodge has to stand out among them.
    let mut shocks: Vec<Vec4> = blasts
        .iter()
        .filter(|blast| !blast.muzzle)
        .filter_map(|blast| {
            let (radius, strong) = ring(blast, now - blast.born)?;
            let (place, meter) = eye.sees(blast.at)?;
            // Right in front of the camera it would bend everything.
            Some(place.extend(radius * meter).extend((strong * meter * 0.5).min(0.032) * much))
        })
        .filter(|shock| shock.w > 0.0008 && shock.z < 3.0)
        .collect();
    shocks.sort_by(|a, b| b.w.total_cmp(&a.w));
    shocks.truncate(SHOCKS);
    lens.count.x = shocks.len() as u32;
    lens.shocks[..shocks.len()].copy_from_slice(&shocks);
    let heats = exhausts.0.iter().filter_map(|(at, strong)| {
        let (place, meter) = eye.sees(*at)?;
        Some(place.extend(13.0 * meter).extend(0.0035 * much * strong.min(1.0)))
    });
    for (to, heat) in lens.heats.iter_mut().zip(heats.filter(|heat| heat.w > 0.0003 && heat.z > 0.01)) {
        *to = heat;
        lens.count.y += 1;
    }
}

/// Which way the great lights of a place are, and how strongly they stream. There are none where there is no air for them to be
/// seen in, and `leaves` is how much of that is gone.
fn lights(place: mech_sim::Place, gloom: &Gloom, fall: &Fall, clears: f32, eye: Vec3, leaves: f32) -> Vec<(Vec3, f32)> {
    let sun = art_of(place).sun();
    if place != mech_sim::Place::Umbra {
        let (sun, shines) = fall.shines(sun);
        // None gets through the clouds before those tear open.
        let shines = if place == mech_sim::Place::Hearthside { 0.6 * clears } else { shines };
        // Nor does the sun get to the floor of a sea.
        let shines = if place == mech_sim::Place::Keelrest { 0.0 } else { shines };
        return vec![(sun, 1.6 * shines * (1.0 - leaves))];
    }
    // There it is behind the planet, and its light is little next to that of a shot.
    let glare = gloom.glare();
    vec![
        ((umbra::MOUTH - eye).normalize_or(sun), if eye.z < umbra::MOUTH.z { 0.5 } else { 1.35 } * glare),
        (sun, 0.22 * (1.0 - glare)),
    ]
}

fn stream(lens: &mut Lens, eye: &Eye, much: f32, now: f32, blasts: &[Blast], lights: &[(Vec3, f32)]) {
    if much <= 0.0 {
        return;
    }
    let mut add = |at: Vec2, strong: f32, far: f32, color: Vec3, bright: f32| {
        let index = lens.count.z as usize;
        // From too far outside there is nothing to stream from.
        let out = (at - 0.5).abs().max_element() - 0.5;
        let strong = strong * much * (1.0 - out.max(0.0) / 0.25);
        if index < RAYS && strong > 0.02 {
            lens.rays[index] = at.extend(strong).extend(far);
            lens.colors[index] = color.extend(bright);
            lens.count.z += 1;
        }
    };
    for (way, strong) in lights {
        if let Some(sun) = eye.sees_far(*way) {
            add(sun, *strong, 1.3, Vec3::new(1.0, 0.8, 0.52), 0.8);
        }
    }
    let brightest = blasts
        .iter()
        .filter(|blast| !blast.muzzle)
        .filter_map(|blast| {
            let left = 1.0 - (now - blast.born) / 0.55;
            let (place, meter) = eye.sees(blast.at)?;
            let far = (110.0 * blast.power.min(6.0).sqrt() * meter).min(0.8);
            (left > 0.0).then_some((place, left * left, far, blast.color))
        })
        .max_by(|a, b| (a.1 * a.2).total_cmp(&(b.1 * b.2)));
    if let Some((at, left, far, color)) = brightest {
        add(at, 0.9 * left, far, color, 1.6);
    }
}

fn rush(lens: &mut Lens, eye: &Eye, much: f32, going: Vec3, mech: Vec3, ground: f32) {
    /// Meters a second at which it begins, and at which there is all of it.
    const BEGINS: f32 = 85.0;
    const FULL: f32 = 190.0;
    /// Seconds that the shutter is open.
    const OPEN: f32 = 1.0 / 45.0;
    let speed = going.length();
    // Faster than anything goes, it is a cut to another place.
    let part = if speed > 1_500.0 { 0.0 } else { ((speed - BEGINS) / (FULL - BEGINS)).clamp(0.0, 1.0) };
    if part * much <= 0.0 {
        return;
    }
    let turn = Mat3::from_mat4(eye.from_world);
    lens.going = (turn * going * OPEN * part * much).extend((eye.at.y - ground).max(4.0));
    lens.up = (turn * Vec3::Y).extend(0.0);
    lens.keep = eye
        .sees(mech + Vec3::Y * 9.0)
        .map_or(Vec4::new(0.5, 0.5, 0.1, 0.1), |(place, meter)| Vec4::new(place.x, place.y, 11.0 * meter, 13.0 * meter));
    lens.count.w = 1;
}

#[derive(Resource)]
struct Steps {
    finish: BindGroupLayoutDescriptor,
    rays: BindGroupLayoutDescriptor,
    rays_step: CachedRenderPipelineId,
    sampler: Sampler,
    fullscreen: FullscreenShader,
    shader: Handle<Shader>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Kind {
    format: TextureFormat,
    dither: bool,
    fitted: bool,
}

/// The step that this camera is finished with.
#[derive(Component)]
struct Finish(CachedRenderPipelineId);

/// The picture of the rays, and how large the picture is that it was made for.
#[derive(Component)]
struct RaysPicture(CachedTexture);

fn prepare_steps(
    mut commands: Commands,
    device: Res<RenderDevice>,
    fullscreen: Res<FullscreenShader>,
    assets: Res<AssetServer>,
    pipelines: Res<PipelineCache>,
) {
    let picture = || texture_2d(TextureSampleType::Float { filterable: true });
    let finish = BindGroupLayoutDescriptor::new(
        "lens",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<ViewUniform>(true),
                picture(),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer::<Lens>(true),
                picture(),
            ),
        ),
    );
    let rays = BindGroupLayoutDescriptor::new(
        "lens rays",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<ViewUniform>(true),
                picture(),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer::<Lens>(true),
            ),
        ),
    );
    let sampler =
        device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() });
    let shader: Handle<Shader> = assets.load("embedded://mech_art/shaders/lens.wesl");
    let rays_step = pipelines.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("lens rays".into()),
        layout: vec![rays.clone()],
        vertex: fullscreen.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: shader.clone(),
            shader_defs: vec!["RAYS".into()],
            entry_point: Some("rays".into()),
            targets: vec![Some(ColorTargetState { format: RAYS_FORMAT, blend: None, write_mask: ColorWrites::ALL })],
            ..default()
        }),
        ..default()
    });
    commands.insert_resource(Steps { finish, rays, rays_step, sampler, fullscreen: fullscreen.clone(), shader });
}

impl SpecializedRenderPipeline for Steps {
    type Key = Kind;

    fn specialize(&self, kind: Kind) -> RenderPipelineDescriptor {
        let mut shader_defs: Vec<bevy::shader::ShaderDefVal> = vec![];
        if kind.dither {
            shader_defs.push("DEBAND_DITHER".into());
        }
        if kind.fitted {
            shader_defs.push("TONEMAP_METHOD_ACES_FITTED".into());
        }
        RenderPipelineDescriptor {
            label: Some("lens".into()),
            layout: vec![self.finish.clone()],
            vertex: self.fullscreen.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                shader_defs,
                entry_point: Some("finish".into()),
                targets: vec![Some(ColorTargetState { format: kind.format, blend: None, write_mask: ColorWrites::ALL })],
                ..default()
            }),
            ..default()
        }
    }
}

fn pick_steps(
    mut commands: Commands,
    steps: Res<Steps>,
    pipelines: Res<PipelineCache>,
    mut kinds: ResMut<SpecializedRenderPipelines<Steps>>,
    views: Query<(Entity, &ExtractedView, &Tonemapping, Option<&DebandDither>), (With<Lens>, With<ViewTarget>)>,
) {
    for (entity, view, tonemapping, dither) in &views {
        // The plain look keeps Bevy's own step.
        if *tonemapping != Tonemapping::AcesFitted {
            commands.entity(entity).remove::<Finish>();
            continue;
        }
        let kind = Kind { format: view.target_format, dither: dither == Some(&DebandDither::Enabled), fitted: true };
        commands.entity(entity).insert(Finish(kinds.specialize(&pipelines, &steps, kind)));
    }
}

fn make_room(
    mut commands: Commands,
    device: Res<RenderDevice>,
    mut cache: ResMut<TextureCache>,
    views: Query<(Entity, &ViewTarget), With<Lens>>,
) {
    for (entity, target) in &views {
        let whole = target.main_texture().size();
        let picture = cache.get(
            &device,
            TextureDescriptor {
                label: Some("lens rays"),
                size: Extent3d {
                    width: whole.width.div_ceil(SMALLER),
                    height: whole.height.div_ceil(SMALLER),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: RAYS_FORMAT,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
        );
        commands.entity(entity).insert(RaysPicture(picture));
    }
}

/// Whether this camera has a lens, and all that takes is prepared.
fn ready(view: ViewQuery<Option<(&Finish, &RaysPicture)>>, steps: Option<Res<Steps>>, pipelines: Res<PipelineCache>) -> bool {
    let (Some((finish, _)), Some(steps)) = (view.into_inner(), steps) else { return false };
    pipelines.get_render_pipeline(finish.0).is_some() && pipelines.get_render_pipeline(steps.rays_step).is_some()
}

fn finish(
    view: ViewQuery<(&ViewUniformOffset, &ViewTarget, &Finish, &RaysPicture, &Lens, &DynamicUniformIndex<Lens>)>,
    steps: Res<Steps>,
    pipelines: Res<PipelineCache>,
    views: Res<ViewUniforms>,
    lenses: Res<ComponentUniforms<Lens>>,
    mut context: RenderContext,
) {
    let (offset, target, finish, rays, lens, index) = view.into_inner();
    let (Some(step), Some(rays_step)) = (pipelines.get_render_pipeline(finish.0), pipelines.get_render_pipeline(steps.rays_step))
    else {
        return;
    };
    let (Some(views), Some(lenses)) = (views.uniforms.binding(), lenses.binding()) else { return };
    let diagnostics = context.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let offsets = [offset.offset, index.index()];
    let to = target.post_process_write();
    let onto = |view, load| {
        Some(RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations { load, store: StoreOp::Store },
        })
    };
    if lens.count.z > 0 {
        let bindings = context.render_device().create_bind_group(
            "lens rays",
            &pipelines.get_bind_group_layout(&steps.rays),
            &BindGroupEntries::sequential((views.clone(), to.source, &steps.sampler, lenses.clone())),
        );
        let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("lens rays"),
            color_attachments: &[onto(&rays.0.default_view, LoadOp::Clear(Default::default()))],
            ..default()
        });
        let span = diagnostics.pass_span(&mut pass, "lens rays");
        pass.set_render_pipeline(rays_step);
        pass.set_bind_group(0, &bindings, &offsets);
        pass.draw(0..3, 0..1);
        span.end(&mut pass);
    }
    let bindings = context.render_device().create_bind_group(
        "lens",
        &pipelines.get_bind_group_layout(&steps.finish),
        &BindGroupEntries::sequential((views, to.source, &steps.sampler, lenses, &rays.0.default_view)),
    );
    let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("lens"),
        color_attachments: &[onto(to.destination, LoadOp::Clear(Default::default()))],
        ..default()
    });
    let span = diagnostics.pass_span(&mut pass, "lens");
    pass.set_render_pipeline(step);
    pass.set_bind_group(0, &bindings, &offsets);
    pass.draw(0..3, 0..1);
    span.end(&mut pass);
}
