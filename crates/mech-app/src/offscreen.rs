//! `--no-window WIDTHxHEIGHT`: draws to an image, for machines with a graphics card and no screen.

use crate::Options;
use bevy::app::{PluginGroupBuilder, ScheduleRunnerPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{PollType, TextureFormat};
use bevy::render::renderer::RenderDevice;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// What the camera draws to when there is no window.
#[derive(Resource)]
pub struct Offscreen {
    pub image: Handle<Image>,
    pub size: UVec2,
}

/// Microseconds the last frame waited for the graphics card. Near none means that the processor is
/// what holds the frames back.
#[derive(Resource, Clone, Default)]
pub struct Waited(Arc<AtomicU64>);

impl Waited {
    pub fn ms(&self) -> f64 {
        self.0.load(Ordering::Relaxed) as f64 / 1000.0
    }
}

/// Bevy's usual plugins, with a window or without one.
pub fn engine(options: &Options, window: Window) -> PluginGroupBuilder {
    if options.no_window.is_none() {
        return DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() });
    }
    // winit stops the program where there is no screen, so a plain loop turns the frames instead.
    let none = WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() };
    DefaultPlugins.set(none).disable::<WinitPlugin>().add(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
}

pub fn plugin(app: &mut App) {
    let Some(size) = app.world().resource::<Options>().no_window else { return };
    let image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    app.insert_resource(Offscreen { image, size });
    let waited = Waited::default();
    app.insert_resource(waited.clone());
    app.sub_app_mut(RenderApp).insert_resource(waited).add_systems(Render, wait_for_the_card.in_set(RenderSystems::Cleanup));
}

/// A window's next picture holds the program back until the card is ready for it. With no window
/// nothing does: frames would pile up, and a frame time would measure only the processor.
fn wait_for_the_card(device: Res<RenderDevice>, waited: Res<Waited>) {
    let from = Instant::now();
    if let Err(why) = device.poll(PollType::wait_indefinitely()) {
        error!("could not wait for the graphics card: {why}");
    }
    waited.0.store(from.elapsed().as_micros() as u64, Ordering::Relaxed);
}

/// `1920x1080` as a size.
pub fn read_size(text: &str) -> Option<UVec2> {
    let (width, height) = text.split_once('x')?;
    let size = UVec2::new(width.parse().ok()?, height.parse().ok()?);
    // 8192 is the most every desktop card can draw to.
    (size.min_element() > 0 && size.max_element() <= 8192).then_some(size)
}
