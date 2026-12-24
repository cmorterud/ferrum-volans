//! Quits when a Mac takes no more drawing from the game. After its graphics chip has hung, macOS ignores whatever else
//! the program sends it, for good, and wgpu says nothing of it: the window keeps its last picture, and the fight runs
//! on behind it.

use bevy::prelude::*;
use bevy::render::renderer::RenderQueue;
use bevy::render::{Render, RenderApp, RenderSystems};
use block2::RcBlock;
use objc2::runtime::ProtocolObject;
use objc2_metal::{MTLCommandBuffer, MTLCommandQueue};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// `MTLCommandBufferErrorBlacklisted`, which macOS calls "submissions ignored".
const IGNORED: isize = 4;
/// How often to ask.
const EVERY: Duration = Duration::from_millis(500);
/// How long it may take to quit in order. Now and then that waits for the chip, and never ends.
const PATIENCE: Duration = Duration::from_secs(5);

static SHUT_OUT: AtomicBool = AtomicBool::new(false);

pub fn plugin(app: &mut App) {
    app.add_systems(Last, quit);
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(Render, ask.in_set(RenderSystems::Cleanup));
    }
}

/// Sends the chip a piece of work with nothing in it. It comes back with an error once all is ignored.
fn ask(queue: Res<RenderQueue>, mut last: Local<Option<Instant>>) {
    if last.is_some_and(|last| last.elapsed() < EVERY) {
        return;
    }
    *last = Some(Instant::now());
    // SAFETY: the queue is neither destroyed nor kept, and what goes into it touches nothing of wgpu's.
    let Some(queue) = (unsafe { queue.as_hal::<wgpu::hal::api::Metal>() }) else { return };
    let Some(nothing) = queue.as_raw().commandBuffer() else { return };
    let done = RcBlock::new(|nothing: NonNull<ProtocolObject<dyn MTLCommandBuffer>>| {
        // SAFETY: Metal hands over the one it has just finished with.
        let error = unsafe { nothing.as_ref() }.error();
        if let Some(error) = error.filter(|error| error.code() == IGNORED)
            && !SHUT_OUT.swap(true, Ordering::Relaxed)
        {
            error!("The graphics chip hung, and macOS takes no more drawing from the game. Please start it again. ({error})");
            std::thread::spawn(|| {
                std::thread::sleep(PATIENCE);
                error!("Quitting took too long, so the game just stops.");
                std::process::exit(1);
            });
        }
    });
    // SAFETY: Metal keeps a copy of the block until it has called it.
    unsafe { nothing.addCompletedHandler(RcBlock::as_ptr(&done)) };
    nothing.commit();
}

fn quit(mut exit: MessageWriter<AppExit>) {
    if SHUT_OUT.load(Ordering::Relaxed) {
        exit.write(AppExit::error());
    }
}
