//! Draws the solid things and the see-through ones in one go.
//!
//! Bevy does it in two, and between them writes out every sample of the picture and its depth and
//! reads them in again: about 220 MB a frame at 1920x1200. Apple's chips draw a small tile at a
//! time in memory of their own, and never need to write any of that out when it is one go. Other
//! cards lose nothing by it.

use bevy::core_pipeline::core_3d::{AlphaMask3d, Opaque3d, Transparent3d, main_opaque_pass_3d, main_transparent_pass_3d};
use bevy::core_pipeline::skybox::{SkyboxBindGroup, SkyboxPipelineId};
use bevy::core_pipeline::{Core3d, Core3dSystems};
use bevy::ecs::schedule::ScheduleCleanupPolicy;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::camera::ExtractedCamera;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_phase::{ViewBinnedRenderPhases, ViewSortedRenderPhases};
use bevy::render::render_resource::{PipelineCache, RenderPassDescriptor, StoreOp};
use bevy::render::renderer::{RenderContext, ViewQuery};
use bevy::render::view::{ExtractedView, ViewDepthStencilTexture, ViewTarget, ViewUniformOffset};

/// Whether it is one go. `--profile` switches it off to see what it saves.
#[derive(Resource, Clone, Copy, PartialEq, ExtractResource)]
#[extract_app(RenderApp)]
pub struct OnePass(pub bool);

pub fn plugin(app: &mut App) {
    app.insert_resource(OnePass(true)).add_plugins(ExtractResourcePlugin::<OnePass>::default());
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    // Bevy's own two steps stay, for when it is off. Only the systems go and come back, so what
    // else is ordered around them stays in order.
    for removed in [
        render.remove_systems_in_set(Core3d, main_opaque_pass_3d, ScheduleCleanupPolicy::RemoveSystemsOnly),
        render.remove_systems_in_set(Core3d, main_transparent_pass_3d, ScheduleCleanupPolicy::RemoveSystemsOnly),
    ] {
        removed.expect("Bevy draws in these two steps");
    }
    let steps = (
        both.run_if(resource_equals(OnePass(true))),
        (main_opaque_pass_3d, main_transparent_pass_3d).chain().run_if(resource_equals(OnePass(false))),
    );
    render.insert_resource(OnePass(true)).add_systems(Core3d, steps.chain().in_set(Core3dSystems::MainPass));
}

/// Bevy's `main_opaque_pass_3d` and `main_transparent_pass_3d`, one after the other in one pass.
/// Left out is what this game has no use for: glass that bends light, order-independent see-through.
fn both(
    world: &World,
    view: ViewQuery<(
        &ExtractedCamera,
        &ExtractedView,
        &ViewTarget,
        &ViewDepthStencilTexture,
        Option<&SkyboxPipelineId>,
        Option<&SkyboxBindGroup>,
        &ViewUniformOffset,
    )>,
    solid: Res<ViewBinnedRenderPhases<Opaque3d>>,
    masked: Res<ViewBinnedRenderPhases<AlphaMask3d>>,
    see_through: Res<ViewSortedRenderPhases<Transparent3d>>,
    pipelines: Res<PipelineCache>,
    mut context: RenderContext,
) {
    let entity = view.entity();
    let (camera, extracted, target, depth, sky, sky_bindings, offset) = view.into_inner();
    let id = &extracted.retained_view_entity;
    let (Some(solid), Some(masked), Some(see_through)) = (solid.get(id), masked.get(id), see_through.get(id)) else {
        return;
    };
    let diagnostics = context.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();

    let mut color = target.get_color_attachment();
    if color.resolve_target.is_some() {
        // The finished picture is the resolved one. The samples it came from are done with.
        color.ops.store = StoreOp::Discard;
    }
    let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("main_pass_3d"),
        color_attachments: &[Some(color)],
        depth_stencil_attachment: Some(depth.get_attachment(StoreOp::Discard)),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    let span = diagnostics.pass_span(&mut pass, "main_pass_3d");
    if let Some(viewport) = &camera.viewport {
        pass.set_camera_viewport(viewport);
    }
    if !solid.is_empty()
        && let Err(why) = solid.render(&mut pass, world, entity)
    {
        error!("could not draw what is solid: {why:?}");
    }
    if !masked.is_empty()
        && let Err(why) = masked.render(&mut pass, world, entity)
    {
        error!("could not draw what has holes: {why:?}");
    }
    if let (Some(sky), Some(SkyboxBindGroup((bindings, uniform)))) = (sky, sky_bindings)
        && let Some(pipeline) = pipelines.get_render_pipeline(sky.0)
    {
        pass.set_render_pipeline(pipeline);
        pass.set_bind_group(0, bindings, &[offset.offset, *uniform]);
        pass.draw(0..3, 0..1);
    }
    if !see_through.items.is_empty()
        && let Err(why) = see_through.render(&mut pass, world, entity)
    {
        error!("could not draw what is see-through: {why:?}");
    }
    span.end(&mut pass);
}
