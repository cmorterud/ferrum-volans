//! Puts the 3D picture, the readouts and the menus on the screen in one go.
//!
//! Bevy has a camera for flat things clear a picture as large as the screen, with depth, then draw the
//! readouts to it, and then copy it to the screen. On a MacBook that goes over some six million pixels
//! four times, and nothing here needs any of it: the readouts can be drawn to the screen itself.

use bevy::core_pipeline::schedule::Core2d;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;
use bevy::render::camera::{CameraMainPassTextureFormats, CameraRenderGraph, extract_cameras};
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::render_phase::ViewSortedRenderPhases;
use bevy::render::render_resource::RenderPassDescriptor;
use bevy::render::renderer::{RenderContext, ViewQuery};
use bevy::render::sync_world::RenderEntity;
use bevy::render::view::{ExtractedView, ExtractedWindow, ViewTarget};
use bevy::render::{Extract, ExtractSchedule, RenderApp};
use bevy::ui_render::{TransparentUi, UiCameraView, extract_ui_camera_view};

/// All that is done for the camera of the readouts.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Screen;

/// For the camera of the readouts. `false` is Bevy's own way, which `--profile` compares it to.
pub fn in_one_go(yes: bool) -> CameraRenderGraph {
    if yes { CameraRenderGraph::new(Screen) } else { CameraRenderGraph::new(Core2d) }
}

pub fn plugin(app: &mut App) {
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render
        .add_systems(ExtractSchedule, as_the_window_is.after(extract_cameras).before(extract_ui_camera_view))
        .add_systems(Screen, draw);
}

/// Readouts are made for the order that colors have in Bevy's own picture. A window may have another.
fn as_the_window_is(
    cameras: Extract<Query<(RenderEntity, &CameraRenderGraph), With<Camera2d>>>,
    windows: Query<&ExtractedWindow>,
    mut formats: ResMut<CameraMainPassTextureFormats>,
) {
    let Some(format) = windows.iter().find_map(|window| window.swap_chain_texture_view_format) else { return };
    for (camera, steps) in &cameras {
        if **steps == Screen.intern()
            && let Some(known) = formats.get_mut(&camera)
        {
            *known = format;
        }
    }
}

fn draw(
    world: &World,
    view: ViewQuery<(&ViewTarget, &UiCameraView)>,
    readouts: Query<&ExtractedView>,
    all: Res<ViewSortedRenderPhases<TransparentUi>>,
    nothing: Res<ClearColor>,
    mut context: RenderContext,
) {
    let (target, readouts_view) = view.into_inner();
    let Some(screen) = target.out_texture_color_attachment(Some(nothing.0.to_linear())) else { return };
    let diagnostics = context.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("screen"),
        color_attachments: &[Some(screen)],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    let span = diagnostics.pass_span(&mut pass, "screen");
    // What kind of picture a new window has is only known a frame later. Until then it stays empty.
    if let Ok(readouts) = readouts.get(readouts_view.0)
        && target.out_texture_view_format() == Some(readouts.target_format)
        && let Some(all) = all.get(&readouts.retained_view_entity)
        && let Err(why) = all.render(&mut pass, world, readouts_view.0)
    {
        error!("could not draw the readouts: {why:?}");
    }
    span.end(&mut pass);
}
