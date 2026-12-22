//! Holds the game back until the graphics card has everything it draws with. Otherwise the first
//! moment is the readouts over a black screen, and in a scripted run whole seconds of it.

use crate::Options;
use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::{ExtractSchedule, MainWorld, RenderApp};

/// Frames in a row with nothing left to prepare. One isn't enough: what a frame shows is only
/// asked for once it is drawn, and it may ask for more.
const QUIET: u32 = 10;
/// Seconds after which it starts regardless. A black patch is better than no game.
const LONGEST: f32 = 30.0;

#[derive(Resource, Default)]
pub struct Loading {
    pub ready: bool,
    waiting: usize,
    quiet: u32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Loading>().add_systems(Startup, hold).add_systems(First, judge);
    app.sub_app_mut(RenderApp).add_systems(ExtractSchedule, count);
}

fn count(mut main: ResMut<MainWorld>, pipelines: Res<PipelineCache>) {
    main.resource_mut::<Loading>().waiting = pipelines.waiting_pipelines().count();
}

fn hold(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

fn judge(mut loading: ResMut<Loading>, time: Res<Time<Real>>, options: Res<Options>, mut game: ResMut<Time<Virtual>>) {
    if loading.ready {
        return;
    }
    loading.quiet = if loading.waiting == 0 { loading.quiet + 1 } else { 0 };
    let late = time.elapsed_secs() > LONGEST;
    if late {
        warn!("the graphics card still has {} things to prepare after {LONGEST} s, starting anyway", loading.waiting);
    }
    loading.ready = late || loading.quiet > QUIET;
    // Otherwise it goes on waiting, for a click.
    if loading.ready && options.autotest.is_some() {
        info!("ready to draw after {:.1} s", time.elapsed_secs());
        game.unpause();
    }
}
