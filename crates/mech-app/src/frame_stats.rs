//! Frame times: the slowest one in a hundred, not only the average. An average of 60 can hide a
//! freeze every second, and freezes are what a player feels.

use crate::look::{Look, Style};
use crate::{controls::Controls, loading::Loading, offscreen::Offscreen, sim::Sim};
use bevy::prelude::*;
use bevy::window::{PresentMode, PrimaryWindow};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Loading and the first shaders are not play.
const SETTLE: Duration = Duration::from_secs(3);
/// How much play each logged line covers.
const LINE: Duration = Duration::from_secs(10);
/// A frame this long is felt as a freeze, and is logged on its own.
const FREEZE: Duration = Duration::from_millis(50);
/// How many of the slowest frames a run names at its end.
const WORST: usize = 5;
pub const FILE: &str = "logs/frame-times.csv";

/// A run of frames boiled down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Summary {
    pub frames: usize,
    pub seconds: f64,
    pub average_fps: f64,
    pub p50: f64,
    pub p99: f64,
    pub max: f64,
}

impl Summary {
    pub fn of(times: &[Duration]) -> Self {
        if times.is_empty() {
            return Self::default();
        }
        let mut sorted = times.to_vec();
        sorted.sort_unstable();
        let ms = |time: Duration| time.as_secs_f64() * 1000.0;
        // The smallest time that at least this share of frames were no slower than.
        let at = |percent: usize| ms(sorted[(sorted.len() * percent).div_ceil(100).max(1) - 1]);
        let seconds = times.iter().sum::<Duration>().as_secs_f64();
        Self { frames: times.len(), seconds, average_fps: times.len() as f64 / seconds, p50: at(50), p99: at(99), max: at(100) }
    }
}

impl std::fmt::Display for Summary {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:.0} fps average, p50 {:.1} ms, p99 {:.1} ms, max {:.1} ms", self.average_fps, self.p50, self.p99, self.max)
    }
}

#[derive(Resource, Default)]
pub struct FrameStats {
    settled: Duration,
    line: Vec<Duration>,
    line_length: Duration,
    all: Vec<Duration>,
    /// The slowest frames, slowest first, and the tick near which each was.
    worst: Vec<(Duration, u32)>,
    /// The last few seconds, for the screen.
    pub recent: Summary,
    since_shown: Duration,
    was_playing: bool,
    measured: Option<Style>,
    file: Option<File>,
}

impl FrameStats {
    pub fn whole_run(&self) -> Summary {
        Summary::of(&self.all)
    }
}

pub fn plugin(app: &mut App) {
    app.insert_resource(FrameStats { file: open(), ..default() }).add_systems(First, measure).add_systems(Last, finish);
}

/// Appends, so that runs can be compared. A run without a log is still worth playing.
fn open() -> Option<File> {
    let opened = fs::create_dir_all("logs").and_then(|()| OpenOptions::new().create(true).append(true).open(FILE));
    match opened {
        Ok(mut file) => {
            if file.metadata().is_ok_and(|data| data.len() == 0) {
                let _ =
                    writeln!(file, "unix_time,version,part,seconds,frames,average_fps,p50_ms,p99_ms,max_ms,width,height,vsync");
            }
            Some(file)
        }
        Err(why) => {
            eprintln!("frame times will not be saved to {FILE}: {why}");
            None
        }
    }
}

fn write_line(file: &mut Option<File>, part: &str, summary: Summary, window: Option<&Window>, offscreen: Option<&Offscreen>) {
    let Some(file) = file else { return };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs());
    let (width, height, vsync) = match (window, offscreen) {
        (Some(window), _) => (window.physical_width(), window.physical_height(), window.present_mode == PresentMode::AutoVsync),
        (None, Some(offscreen)) => (offscreen.size.x, offscreen.size.y, false),
        (None, None) => (0, 0, false),
    };
    let Summary { frames, seconds, average_fps, p50, p99, max } = summary;
    let version = env!("CARGO_PKG_VERSION");
    let _ = writeln!(
        file,
        "{now},{version},{part},{seconds:.2},{frames},{average_fps:.1},{p50:.2},{p99:.2},{max:.2},{width},{height},{vsync}"
    );
}

fn measure(
    time: Res<Time<Real>>,
    controls: Res<Controls>,
    loading: Res<Loading>,
    sim: Res<Sim>,
    look: Res<Look>,
    window: Query<&Window, With<PrimaryWindow>>,
    offscreen: Option<Res<Offscreen>>,
    mut stats: ResMut<FrameStats>,
) {
    let stats = &mut *stats;
    let frame = time.delta();
    // The frame that pausing or resuming fell in says nothing about play.
    let playing = controls.playing && loading.ready;
    let counts = playing && stats.was_playing;
    stats.was_playing = playing;
    // Each look is measured by itself.
    if stats.measured != Some(look.shown) {
        stats.measured = Some(look.shown);
        stats.settled = Duration::ZERO;
        stats.all.clear();
        stats.worst.clear();
        stats.line.clear();
        stats.line_length = Duration::ZERO;
    }
    if !counts || frame.is_zero() {
        return;
    }
    if stats.settled < SETTLE {
        stats.settled += frame;
        return;
    }
    // On a machine where every frame is slow, only the ones that stand out.
    if frame > FREEZE && frame.as_secs_f64() * 1000.0 > stats.recent.p50 * 2.5 {
        warn!("a frame took {:.0} ms, near tick {}", frame.as_secs_f64() * 1000.0, sim.world.tick);
    }
    keep_worst(&mut stats.worst, frame, sim.world.tick);
    stats.all.push(frame);
    stats.line.push(frame);
    stats.line_length += frame;
    stats.since_shown += frame;
    if stats.since_shown > Duration::from_millis(500) {
        stats.since_shown = Duration::ZERO;
        // Sorting a few seconds of frames is quick; sorting the whole run would not be.
        let from = stats.all.len().saturating_sub(600);
        stats.recent = Summary::of(&stats.all[from..]);
    }
    if stats.line_length >= LINE {
        let summary = Summary::of(&stats.line);
        info!("last {:.0} s: {summary}", summary.seconds);
        write_line(&mut stats.file, "10s", summary, window.single().ok(), offscreen.as_deref());
        stats.line.clear();
        stats.line_length = Duration::ZERO;
    }
}

fn keep_worst(worst: &mut Vec<(Duration, u32)>, frame: Duration, tick: u32) {
    let slower = worst.partition_point(|(other, _)| *other >= frame);
    if slower < WORST {
        worst.insert(slower, (frame, tick));
        worst.truncate(WORST);
    }
}

/// The whole run, once, on the way out.
fn finish(
    mut exits: MessageReader<AppExit>,
    window: Query<&Window, With<PrimaryWindow>>,
    offscreen: Option<Res<Offscreen>>,
    mut stats: ResMut<FrameStats>,
) {
    if exits.read().next().is_none() || stats.all.is_empty() {
        return;
    }
    let summary = stats.whole_run();
    info!("whole run, {:.0} s of play: {summary}", summary.seconds);
    let worst = stats.worst.iter().map(|(frame, tick)| format!("{:.1} ms near tick {tick}", frame.as_secs_f64() * 1000.0));
    info!("slowest frames: {}", worst.collect::<Vec<_>>().join(", "));
    write_line(&mut stats.file, "run", summary, window.single().ok(), offscreen.as_deref());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p99_finds_the_freeze_an_average_hides() {
        let mut times = vec![Duration::from_millis(10); 98];
        times.extend([Duration::from_millis(100); 2]);
        let summary = Summary::of(&times);
        assert!(summary.average_fps > 80.0);
        assert_eq!((summary.p50, summary.p99, summary.max), (10.0, 100.0, 100.0));
        assert_eq!(Summary::of(&[]), Summary::default());
        assert_eq!(Summary::of(&[Duration::from_millis(5)]).p99, 5.0);
    }

    #[test]
    fn the_slowest_frames_are_kept_with_where_they_were() {
        let mut worst = Vec::new();
        for (tick, ms) in [9, 30, 10, 12, 11, 33, 8, 13].into_iter().enumerate() {
            keep_worst(&mut worst, Duration::from_millis(ms), tick as u32);
        }
        let ms: Vec<_> = worst.iter().map(|(frame, tick)| (frame.as_millis(), *tick)).collect();
        assert_eq!(ms, [(33, 5), (30, 1), (13, 7), (12, 3), (11, 4)]);
    }
}
