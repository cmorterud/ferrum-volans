//! Frame times: the slowest one in a hundred, not only the average. An average of 60 can hide a
//! freeze every second, and freezes are what a player feels.

use crate::look::{Look, Style};
use crate::{controls::Controls, loading::Loading, offscreen::Offscreen, resolution::Resolution, sim::Sim};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::{PresentMode, PrimaryWindow};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::time::Duration;
use web_time::{SystemTime, UNIX_EPOCH};

/// Loading and the first shaders are not play.
const SETTLE: Duration = Duration::from_secs(3);
/// How much play each logged line covers.
const LINE: Duration = Duration::from_secs(10);
/// A frame this long is felt as a freeze, and is logged on its own.
const FREEZE: Duration = Duration::from_millis(50);
/// A frame that takes longer than this is late at 60 a second. Screens are not that exact.
const LATE: Duration = Duration::from_micros(17_500);
/// How many of the slowest frames a run names at its end.
const WORST: usize = 5;
pub const FILE: &str = "logs/frame-times.csv";
/// Where a file goes whose lines say something else than today's.
const OLD: &str = "logs/frame-times-old.csv";
const HEADER: &str = "unix_time,version,part,seconds,frames,average_fps,p50_ms,p99_ms,max_ms,width,height,vsync,\
                      played,max_near_tick,late_percent,smaller_percent";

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

/// The frames that a line in the file is about.
#[derive(Default)]
struct Stretch {
    times: Vec<Duration>,
    length: Duration,
    /// The slowest, slowest first, and the tick near which each was.
    worst: Vec<(Duration, u32)>,
    /// How many were drawn smaller to keep up.
    smaller: usize,
}

impl Stretch {
    fn add(&mut self, frame: Duration, tick: u32, smaller: bool) {
        self.times.push(frame);
        self.length += frame;
        self.smaller += usize::from(smaller);
        let slower = self.worst.partition_point(|(other, _)| *other >= frame);
        if slower < WORST {
            self.worst.insert(slower, (frame, tick));
            self.worst.truncate(WORST);
        }
    }

    /// The end of its line: the tick near which the slowest frame was, and the shares of late and of smaller ones.
    fn rest(&self) -> String {
        let percent = |count: usize| count as f64 * 100.0 / self.times.len().max(1) as f64;
        let late = self.times.iter().filter(|frame| **frame > LATE).count();
        format!("{},{:.1},{:.1}", self.worst.first().map_or(0, |(_, tick)| *tick), percent(late), percent(self.smaller))
    }
}

#[derive(Resource, Default)]
pub struct FrameStats {
    settled: Duration,
    line: Stretch,
    all: Stretch,
    /// The last few seconds, for the screen.
    pub recent: Summary,
    since_shown: Duration,
    was_playing: bool,
    measured: Option<Style>,
    file: Option<File>,
}

impl FrameStats {
    pub fn whole_run(&self) -> Summary {
        Summary::of(&self.all.times)
    }
}

pub fn plugin(app: &mut App) {
    app.insert_resource(FrameStats { file: open(), ..default() }).add_systems(First, measure).add_systems(Last, finish);
}

/// Appends, so that runs can be compared. A run without a log is still worth playing.
fn open() -> Option<File> {
    if fs::read_to_string(FILE).is_ok_and(|text| !text.is_empty() && text.lines().next() != Some(HEADER)) {
        let _ = fs::rename(FILE, OLD);
    }
    let opened = fs::create_dir_all("logs").and_then(|()| OpenOptions::new().create(true).append(true).open(FILE));
    match opened {
        Ok(mut file) => {
            if file.metadata().is_ok_and(|data| data.len() == 0) {
                let _ = writeln!(file, "{HEADER}");
            }
            Some(file)
        }
        Err(why) => {
            eprintln!("frame times will not be saved to {FILE}: {why}");
            None
        }
    }
}

/// What is being played, in one word for each thing: `duel colony`, `battle drift hush`, `landfall cape`.
fn played(sim: &Sim) -> String {
    let ace = sim.ace().map(|rival| format!(" {}", rival.ace.id())).unwrap_or_default();
    format!("{} {}{ace}", sim.fight().name(), sim.place().name())
}

fn write_line(
    file: &mut Option<File>,
    part: &str,
    stretch: &Stretch,
    sim: &Sim,
    window: Option<&Window>,
    offscreen: Option<&Offscreen>,
) {
    let Some(file) = file else { return };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs());
    let (width, height, vsync) = match (window, offscreen) {
        (Some(window), _) => (window.physical_width(), window.physical_height(), window.present_mode == PresentMode::AutoVsync),
        (None, Some(offscreen)) => (offscreen.size.x, offscreen.size.y, false),
        (None, None) => (0, 0, false),
    };
    let Summary { frames, seconds, average_fps, p50, p99, max } = Summary::of(&stretch.times);
    let (played, rest) = (played(sim), stretch.rest());
    let version = env!("CARGO_PKG_VERSION");
    let _ = writeln!(
        file,
        "{now},{version},{part},{seconds:.2},{frames},{average_fps:.1},{p50:.2},{p99:.2},{max:.2},{width},{height},{vsync},{played},{rest}"
    );
}

fn measure(
    time: Res<Time<Real>>,
    controls: Res<Controls>,
    loading: Res<Loading>,
    sim: Res<Sim>,
    look: Res<Look>,
    resolution: Res<Resolution>,
    window: Query<&Window, With<PrimaryWindow>>,
    offscreen: Option<Res<Offscreen>>,
    clock: Res<TimeUpdateStrategy>,
    mut stats: ResMut<FrameStats>,
) {
    // With `--profile` and `--shots` every frame passes for a tick, however long it took.
    if !matches!(*clock, TimeUpdateStrategy::Automatic) {
        return;
    }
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
        stats.all = default();
        stats.line = default();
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
    for stretch in [&mut stats.all, &mut stats.line] {
        stretch.add(frame, sim.world.tick, resolution.is_smaller());
    }
    stats.since_shown += frame;
    if stats.since_shown > Duration::from_millis(500) {
        stats.since_shown = Duration::ZERO;
        // Sorting a few seconds of frames is quick; sorting the whole run would not be.
        let from = stats.all.times.len().saturating_sub(600);
        stats.recent = Summary::of(&stats.all.times[from..]);
    }
    if stats.line.length >= LINE {
        let summary = Summary::of(&stats.line.times);
        info!("last {:.0} s: {summary}", summary.seconds);
        write_line(&mut stats.file, "10s", &stats.line, &sim, window.single().ok(), offscreen.as_deref());
        stats.line = default();
    }
}

/// The whole run, once, on the way out.
fn finish(
    mut exits: MessageReader<AppExit>,
    sim: Res<Sim>,
    window: Query<&Window, With<PrimaryWindow>>,
    offscreen: Option<Res<Offscreen>>,
    mut stats: ResMut<FrameStats>,
) {
    if exits.read().next().is_none() || stats.all.times.is_empty() {
        return;
    }
    let stats = &mut *stats;
    let summary = stats.whole_run();
    info!("whole run, {:.0} s of play: {summary}", summary.seconds);
    let worst = stats.all.worst.iter().map(|(frame, tick)| format!("{:.1} ms near tick {tick}", frame.as_secs_f64() * 1000.0));
    info!("slowest frames: {}", worst.collect::<Vec<_>>().join(", "));
    write_line(&mut stats.file, "run", &stats.all, &sim, window.single().ok(), offscreen.as_deref());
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
        let mut stretch = Stretch::default();
        for (tick, ms) in [9, 30, 10, 12, 11, 33, 8, 13].into_iter().enumerate() {
            stretch.add(Duration::from_millis(ms), tick as u32, tick == 6);
        }
        assert_eq!(stretch.rest(), "5,25.0,12.5");
        let ms: Vec<_> = stretch.worst.iter().map(|(frame, tick)| (frame.as_millis(), *tick)).collect();
        assert_eq!(ms, [(33, 5), (30, 1), (13, 7), (12, 3), (11, 4)]);
    }
}
