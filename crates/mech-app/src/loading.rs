//! Holds the game back until the graphics card has everything it draws with. Otherwise the first
//! moment is the readouts over a black screen, and in a scripted run whole seconds of it. The
//! detailed look also has models to load, and each look has its own things to prepare.

use crate::Options;
use crate::look::Look;
use bevy::prelude::*;
use bevy::render::render_resource::{PipelineCache, PipelineDescriptor};
#[cfg(target_arch = "wasm32")]
use bevy::render::renderer::RenderQueue;
use bevy::render::{ExtractSchedule, MainWorld, RenderApp};
#[cfg(target_arch = "wasm32")]
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

/// Frames in a row with nothing left to prepare. One isn't enough: what a frame shows is only
/// asked for once it is drawn, and it may ask for more.
const QUIET: u32 = 10;
/// Seconds without any headway after which it starts regardless, and seconds in all. A black patch is better
/// than no game. A slow machine that is still getting on with it is left to finish.
const STUCK: f32 = 30.0;
const LONGEST: f32 = 120.0;
/// The most that one frame counts for in these. While one takes long the machine is at work, and only the next one
/// can say what came of it.
const COUNTED: f32 = 0.25;

#[derive(Resource, Default)]
pub struct Loading {
    pub ready: bool,
    /// It has been ready before: what it waits for now came up in the middle of a game.
    pub played: bool,
    /// The looks that have been waited for.
    prepared: [bool; 2],
    since: f32,
    /// When the look that is wanted was put together.
    built: Option<f32>,
    /// The time that counts since then, and since the number of things to prepare last changed.
    counted: f32,
    stuck: f32,
    before: usize,
    waiting: usize,
    quiet: u32,
    /// How often everything has had to be prepared anew for the same place.
    pub rounds: u32,
}

impl Loading {
    /// Waits all over again: what there is to draw has changed.
    pub fn again(&mut self) {
        self.prepared = [false; 2];
    }

    /// The same place is drawn in another way from now on, which takes other steps for everything there.
    pub fn rehearse_again(&mut self) {
        self.rounds += 1;
        self.again();
    }

    /// Nothing has been left to prepare for a few frames, so all models are there.
    pub fn nearly(&self) -> bool {
        !self.ready && self.quiet > 2
    }

    /// How many things the graphics card still has to prepare.
    pub fn waiting(&self) -> usize {
        self.waiting
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Loading>().add_systems(First, judge);
    app.sub_app_mut(RenderApp).add_systems(ExtractSchedule, count);
    #[cfg(target_arch = "wasm32")]
    app.sub_app_mut(RenderApp).add_systems(ExtractSchedule, behind.after(count));
}

/// A browser says that a step is prepared as soon as it is asked for, and prepares it in another process. The first frame of
/// the game would then stand still until that is done, for whole seconds. So once nothing new has been asked for in a few
/// frames, this has the card say when it has come this far, and until then one thing is left to prepare.
#[cfg(target_arch = "wasm32")]
fn behind(
    mut main: ResMut<MainWorld>,
    pipelines: Res<PipelineCache>,
    queue: Res<RenderQueue>,
    mut asked: Local<(usize, u32)>,
    mut reached: Local<Option<Arc<AtomicBool>>>,
) {
    /// Frames in which what was asked for is also drawn with.
    const DRAWN: u32 = 3;
    let mut loading = main.resource_mut::<Loading>();
    if loading.ready {
        *asked = default();
        return;
    }
    let steps = pipelines.pipelines().count();
    let (known, frames) = &mut *asked;
    if *known != steps {
        (*known, *frames, *reached) = (steps, 0, None);
    }
    *frames += 1;
    if *frames == DRAWN {
        let flag = Arc::new(AtomicBool::new(false));
        *reached = Some(flag.clone());
        queue.on_submitted_work_done(move || flag.store(true, Ordering::Relaxed));
    }
    if !reached.as_ref().is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        loading.waiting += 1;
    }
}

fn count(mut main: ResMut<MainWorld>, pipelines: Res<PipelineCache>, mut known: Local<usize>) {
    // A profile leaves things out on purpose, and what is left then needs steps that play never does.
    let profile = main.resource::<Options>().profile;
    let mut loading = main.resource_mut::<Loading>();
    loading.waiting = pipelines.waiting_pipelines().count();
    // Each of these is missing from the picture for as long as it takes, which can be most of a second. Whatever
    // is named here should be among what `rehearse.rs` draws while the game loads.
    if loading.ready && loading.played && !profile {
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
        (loading.ready, loading.quiet, loading.since, loading.built) = (false, 0, time.elapsed_secs(), None);
        (loading.counted, loading.stuck) = (0.0, 0.0);
    }
    let frame = time.delta_secs().min(COUNTED);
    loading.counted += frame;
    loading.stuck = if loading.waiting == loading.before { loading.stuck + frame } else { 0.0 };
    loading.before = loading.waiting;
    let settled = loading.waiting == 0 && look.shown == look.wanted;
    loading.quiet = if settled { loading.quiet + 1 } else { 0 };
    let took = time.elapsed_secs() - loading.since;
    if look.shown == look.wanted && loading.built.is_none() {
        loading.built = Some(took);
    }
    let late = loading.counted > LONGEST || loading.stuck > STUCK;
    if late {
        warn!("the graphics card still has {} things to prepare after {took:.1} s, starting anyway", loading.waiting);
    }
    if late || loading.quiet > QUIET {
        let built = loading.built.unwrap_or(took);
        info!("ready to draw after {took:.1} s, {built:.1} of them for models and pictures");
        (loading.ready, loading.played) = (true, true);
        loading.prepared[look.shown as usize] = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Plays frames of this many seconds each, with this many things left to prepare, and says whether it is ready.
    fn after(frames: &[(f32, usize)]) -> bool {
        let mut world = World::new();
        world.init_resource::<Loading>();
        world.init_resource::<Time<Real>>();
        world.insert_resource(Look { wanted: crate::look::Style::Art, shown: crate::look::Style::Art });
        for (seconds, waiting) in frames {
            world.resource_mut::<Time<Real>>().update_with_duration(Duration::from_secs_f32(*seconds));
            world.resource_mut::<Loading>().waiting = *waiting;
            world.run_system_cached(judge).unwrap();
        }
        world.resource::<Loading>().ready
    }

    #[test]
    fn it_waits_as_long_as_there_is_headway() {
        assert!(after(&[(0.1, 0); 12]));
        assert!(!after(&[(0.1, 5); 200]));
        // Something that never gets ready.
        assert!(after(&[(0.1, 5); 320]));
        // Slow, but getting on with it.
        assert!(!after(&(0..320).map(|i| (0.1, 100 - i / 10)).collect::<Vec<_>>()));
        // One frame that takes half a minute, after which the next has something new to ask for.
        assert!(!after(&[(0.1, 3), (40.0, 3), (0.1, 3)]));
    }
}
