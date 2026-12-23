//! Holds the game back until the graphics card has everything it draws with. Otherwise the first
//! moment is the readouts over a black screen, and in a scripted run whole seconds of it. The
//! detailed look also has models to load, and each look has its own things to prepare.

use crate::look::Look;
use bevy::prelude::*;
use bevy::render::render_resource::{PipelineCache, PipelineDescriptor};
use bevy::render::{ExtractSchedule, MainWorld, RenderApp};

/// Frames in a row with nothing left to prepare. One isn't enough: what a frame shows is only
/// asked for once it is drawn, and it may ask for more.
const QUIET: u32 = 10;
/// Seconds without any headway after which it starts regardless, and seconds in all. A black patch is better
/// than no game. A slow machine that is still getting on with it is left to finish.
const STUCK: f32 = 30.0;
const LONGEST: f32 = 120.0;

#[derive(Resource, Default)]
pub struct Loading {
    pub ready: bool,
    /// It has been ready before: what it waits for now came up in the middle of a game.
    pub played: bool,
    /// The looks that have been waited for.
    prepared: [bool; 2],
    since: f32,
    /// When the number of things to prepare last changed, and what it was then.
    moved: (f32, usize),
    waiting: usize,
    quiet: u32,
}

impl Loading {
    /// Waits all over again: what there is to draw has changed.
    pub fn again(&mut self) {
        self.prepared = [false; 2];
    }

    /// How many things the graphics card still has to prepare.
    pub fn waiting(&self) -> usize {
        self.waiting
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Loading>().add_systems(First, judge);
    app.sub_app_mut(RenderApp).add_systems(ExtractSchedule, count);
}

fn count(mut main: ResMut<MainWorld>, pipelines: Res<PipelineCache>, mut known: Local<usize>) {
    let mut loading = main.resource_mut::<Loading>();
    loading.waiting = pipelines.waiting_pipelines().count();
    // On a Mac each of these stops the game for as long as it takes, which can be most of a second. Whatever
    // is named here should be among what `rehearse.rs` draws while the game loads.
    if loading.ready && loading.played {
        for late in pipelines.pipelines().skip(*known) {
            info!("prepared in the middle of a game: {}", described(&late.descriptor));
        }
    }
    *known = pipelines.pipelines().count();
}

/// Enough about a step of drawing to find out what it was for.
fn described(step: &PipelineDescriptor) -> String {
    let PipelineDescriptor::RenderPipelineDescriptor(step) = step else { return "a step that draws nothing".into() };
    let shader = step.fragment.as_ref().map_or(&step.vertex.shader, |fragment| &fragment.shader);
    let defs = step.fragment.as_ref().map_or(&step.vertex.shader_defs, |fragment| &fragment.shader_defs);
    let shader = shader.path().map_or_else(|| format!("{:?}", shader.id()), ToString::to_string);
    format!("{} with {shader}, {defs:?}", step.label.as_deref().unwrap_or("something"))
}

/// `controls::hold` keeps the clock stopped until this says it is ready.
fn judge(mut loading: ResMut<Loading>, time: Res<Time<Real>>, look: Res<Look>) {
    if loading.prepared[look.shown as usize] && (loading.played || look.shown == look.wanted) {
        return;
    }
    if loading.ready {
        // Another look for the first time.
        (loading.ready, loading.quiet, loading.since) = (false, 0, time.elapsed_secs());
        loading.moved = (loading.since, loading.waiting);
    }
    if loading.waiting != loading.moved.1 {
        loading.moved = (time.elapsed_secs(), loading.waiting);
    }
    let settled = loading.waiting == 0 && look.shown == look.wanted;
    loading.quiet = if settled { loading.quiet + 1 } else { 0 };
    let took = time.elapsed_secs() - loading.since;
    let late = took > LONGEST || time.elapsed_secs() - loading.moved.0 > STUCK;
    if late {
        warn!("the graphics card still has {} things to prepare after {took:.1} s, starting anyway", loading.waiting);
    }
    if late || loading.quiet > QUIET {
        info!("ready to draw after {took:.1} s");
        (loading.ready, loading.played) = (true, true);
        loading.prepared[look.shown as usize] = true;
    }
}
