//! `--no-window WIDTHxHEIGHT`: draws to an image, for machines with a graphics card and no screen.

use crate::Options;
use crate::report;
use bevy::app::{PluginGroupBuilder, ScheduleRunnerPlugin, TaskPoolThreadAssignmentPolicy};
use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::render_resource::{PollType, TextureFormat};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::tasks::available_parallelism;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use web_time::Instant;
use std::time::Duration;

/// What the camera draws to when there is no window.
#[derive(Resource)]
pub struct Offscreen {
    pub image: Handle<Image>,
    pub size: UVec2,
    /// There is no mouse either, so this is where somebody would have it, in pixels.
    pub mouse: Option<Vec2>,
}

/// Microseconds the last frame waited for the graphics card. Near none means that the processor is
/// what holds the frames back.
#[derive(Resource, Clone, Default)]
pub struct Waited {
    ms: Arc<AtomicU64>,
    /// Whether nothing else is done while the card draws.
    whole: bool,
}

impl Waited {
    pub fn ms(&self) -> f64 {
        self.ms.load(Ordering::Relaxed) as f64 / 1000.0
    }
}

/// Bevy's usual plugins, with a window or without one.
pub fn engine(options: &Options, window: Window) -> PluginGroupBuilder {
    let plugins = DefaultPlugins
        .set(TaskPoolPlugin { task_pool_options: threads(available_parallelism()) })
        .set(LogPlugin { custom_layer: report::keep_log, ..default() });
    // Or a browser asks for a second file with each, which isn't there.
    #[cfg(target_arch = "wasm32")]
    let plugins = plugins.set(AssetPlugin { meta_check: bevy::asset::AssetMetaCheck::Never, ..default() });
    if options.no_window.is_none() {
        return plugins.set(WindowPlugin { primary_window: Some(window), ..default() });
    }
    // winit stops the program where there is no screen, so a plain loop turns the frames instead.
    let none = WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() };
    plugins.set(none).disable::<WinitPlugin>().add(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
}

/// Bevy keeps three quarters of the processor free for the frames being drawn while it loads. There is nothing
/// to play until that is done, so here loading may use nearly all of it. Two cores are left for the flight that is
/// shown meanwhile, where there are enough. In a fight these threads sleep.
fn threads(cores: usize) -> TaskPoolOptions {
    let most = if cores >= 6 { cores - 2 } else { cores };
    let all =
        |usual: TaskPoolThreadAssignmentPolicy| TaskPoolThreadAssignmentPolicy { min_threads: most, max_threads: most, ..usual };
    let usual = TaskPoolOptions::default();
    // As many as Bevy would leave for the frames themselves.
    let quarter = (cores as f32 * 0.25).round().clamp(1.0, 4.0) as usize;
    let frames = cores.saturating_sub(2 * quarter).max(1);
    let compute = TaskPoolThreadAssignmentPolicy { min_threads: frames, max_threads: frames, ..usual.compute };
    TaskPoolOptions { io: all(usual.io), async_compute: all(usual.async_compute), compute, ..usual }
}

/// Has the steps of a frame run one after the other on the thread they start on. Bevy hands each to whichever thread is free,
/// and there are some 1,400 of them, most over in a few millionths of a second: waking a thread for one takes longer than
/// the step itself. The large ones still split their own work among all threads, and the picture is still drawn beside the
/// next step of the game. On four cores this took a quarter off a battle's frames. What only happens at the start stays as
/// it was: that is long work.
///
/// Steps that must run on the main thread do so only where that is the thread they start on: in the game's own world, and in
/// `ExtractSchedule`. The rest of drawing starts on a thread of its own. On a Mac one step of it, `create_surfaces`, has to be
/// handed to the main thread, or the game ends as soon as it opens its window. So there Bevy goes on handing those out.
pub fn one_after_another(app: &mut App) {
    let in_line = |world: &mut World, which: &dyn Fn(&str) -> bool| {
        for (label, schedule) in world.resource_mut::<Schedules>().iter_mut() {
            if which(&format!("{label:?}")) {
                schedule.set_executor(SingleThreadedExecutor::new());
            }
        }
    };
    in_line(app.world_mut(), &|label| !label.contains("Startup"));
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        in_line(render.world_mut(), &|label| draws_in_line(label, cfg!(target_os = "macos")));
    }
}

/// Whether the steps of this schedule of the drawing run one after the other.
fn draws_in_line(schedule: &str, mac: bool) -> bool {
    schedule == "ExtractSchedule" || !mac && !schedule.contains("Startup")
}

pub fn plugin(app: &mut App) {
    let Some(size) = app.world().resource::<Options>().no_window else { return };
    let image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    app.insert_resource(Offscreen { image, size, mouse: None });
    let waited = Waited { whole: app.world().resource::<Options>().profile, ..default() };
    app.insert_resource(waited.clone());
    app.sub_app_mut(RenderApp).insert_resource(waited).add_systems(Render, wait_for_the_card.in_set(RenderSystems::Cleanup));
}

/// A window's next picture holds the program back until the card is ready for it. With no window nothing does: frames would
/// pile up, and a frame time would measure only the processor. So this waits, for the picture before the one that was just
/// handed over: as in a window, the card draws one while the processor gets the next ready. A profile waits for this very one,
/// so that what it calls waiting is the time that the card took for it.
fn wait_for_the_card(
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    waited: Res<Waited>,
    mut before: Local<Option<PollType>>,
) {
    let from = Instant::now();
    let this = PollType::Wait { submission_index: Some(queue.submit([])), timeout: None };
    let on = if waited.whole { Some(this) } else { before.replace(this) };
    if let Some(on) = on
        && let Err(why) = device.poll(on)
    {
        error!("could not wait for the graphics card: {why}");
    }
    waited.ms.store(from.elapsed().as_micros() as u64, Ordering::Relaxed);
}

/// `1920x1080` as a size.
pub fn read_size(text: &str) -> Option<UVec2> {
    let (width, height) = text.split_once('x')?;
    let size = UVec2::new(width.parse().ok()?, height.parse().ok()?);
    // 8192 is the most every desktop card can draw to.
    (size.min_element() > 0 && size.max_element() <= 8192).then_some(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mac_makes_its_window_on_the_main_thread() {
        // `create_surfaces` is in there.
        assert!(!draws_in_line("Render", true));
        assert!(draws_in_line("Render", false));
        // This one starts on the main thread everywhere.
        assert!(draws_in_line("ExtractSchedule", true));
        assert!(!draws_in_line("RenderStartup", true) && !draws_in_line("RenderStartup", false));
    }
}
