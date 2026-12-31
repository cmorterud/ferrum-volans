//! What is left behind when the game crashes: one text file that a player can send, `crashes/crash-DATE.txt`, with what
//! went wrong, the machine's processor and graphics card, and the last lines of the log.
//!
//! It stays on the player's machine, and nothing is ever sent. Nothing in it says who they are: every line goes through
//! [`Scrub`], which takes the name of the user out of paths and out of everything else.
//!
//! Two kinds of crash leave one:
//! - The game's own code gives up (a panic), or the graphics card does and Bevy quits. Then it is written on the spot.
//! - The program is gone from one moment to the next: a driver crashed, or somebody stopped it by force. The log is
//!   written to `logs/last-run.log` as it goes, and `logs/running` is locked for as long as the game runs. A game that
//!   finds that file unlocked and still marked knows that the last one never got to its end, and writes the report for it.

use crate::Options;
use crate::graphics::{Graphics, Preset};
use crate::offscreen::Offscreen;
use crate::resolution::Resolution;
use crate::sim::Sim;
use bevy::log::BoxedLayer;
use bevy::log::tracing::field::{Field, Visit};
use bevy::log::tracing::{Event, Subscriber};
use bevy::log::tracing_subscriber::Layer;
use bevy::log::tracing_subscriber::layer::Context;
use bevy::prelude::*;
use bevy::render::error_handler::{RenderError, RenderErrorHandler, RenderErrorPolicy};
use bevy::render::renderer::RenderAdapterInfo;
use std::backtrace::Backtrace;
use std::collections::VecDeque;
use std::fmt::{Debug, Write as _};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, TryLockError};
use std::time::Duration;
use web_time::Instant;
use web_time::{SystemTime, UNIX_EPOCH};

const LOG: &str = "logs/last-run.log";
const RUNNING: &str = "logs/running";
const REPORTS: &str = "crashes";
/// The most lines of the log that go into a report.
const LINES: usize = 250;
/// The log stops growing here. It only gets that long if something complains in every frame.
const LONGEST: u64 = 4 << 20;
/// How long to wait for another game to be gone.
const GOING: Duration = Duration::from_secs(1);
/// How long a game that is told to close may take to put everything away.
const CLOSING: Duration = Duration::from_secs(5);

/// All that is known about this run, for whoever has to write about its end.
struct Watch {
    started: Instant,
    scrub: Scrub,
    /// Locked as long as the program runs, even if nothing of it is left to unlock it.
    running: Option<File>,
    log: Option<File>,
    written: u64,
    last: VecDeque<String>,
    /// The machine, the graphics card once it is known, and what is being played.
    facts: Facts,
    /// Where this run's report is, once there is one.
    report: Option<PathBuf>,
    /// Shows the player where it is.
    reveals: bool,
}

#[derive(Clone, Default, PartialEq)]
struct Facts {
    card: String,
    playing: String,
}

static WATCH: OnceLock<Mutex<Watch>> = OnceLock::new();

/// Whatever happened to another thread, the report is still worth writing. But if it is this very thread that broke
/// while it had this, nobody will ever give it back, and hanging is worse than no report.
fn watch<T>(what: impl FnOnce(&mut Watch) -> T) -> Option<T> {
    let watch = WATCH.get()?;
    let from = Instant::now();
    loop {
        match watch.try_lock() {
            Ok(mut watch) => return Some(what(&mut watch)),
            Err(TryLockError::Poisoned(watch)) => return Some(what(&mut watch.into_inner())),
            Err(TryLockError::WouldBlock) if from.elapsed().as_secs() < 2 => std::thread::yield_now(),
            Err(TryLockError::WouldBlock) => return None,
        }
    }
}

/// First thing in the program, so that nothing that goes wrong later is missed. `reveals` opens the folder of a report.
pub fn begin(reveals: bool) {
    let scrub = Scrub::of_this_user();
    let _ = fs::create_dir_all("logs");
    let (running, before) = mark();
    if let Some(before) = before {
        let log = fs::read_to_string(LOG).unwrap_or_default();
        let lines: Vec<_> = log.lines().collect();
        let text = compose(
            "The game was gone without closing. A driver crashed, the power went, or somebody stopped it by force.",
            &before,
            lines[lines.len().saturating_sub(LINES)..].iter().copied(),
        );
        match save(&scrub.clean(&text)) {
            Ok(path) => eprintln!("The last game never got to its end. What is known about that is in {}", path.display()),
            Err(why) => eprintln!("could not write about the last game's end: {why}"),
        }
    }
    // With another game running it is that one's.
    let log = running.as_ref().and_then(|_| File::create(LOG).ok());
    let watch = Watch {
        started: Instant::now(),
        scrub,
        running,
        log,
        written: 0,
        last: VecDeque::new(),
        facts: Facts::default(),
        report: None,
        reveals,
    };
    if WATCH.set(Mutex::new(watch)).is_err() {
        return;
    }
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        usual(panic);
        let thread = std::thread::current().name().unwrap_or("without a name").to_string();
        let trace = Backtrace::force_capture();
        broke(&format!("{panic}\non the thread {thread}\n\n{trace}"));
    }));
    note();
}

/// Marks that a game is running. Says what the last one had noted down, if that is over and never took its mark away.
/// While another game runs, nothing can be told about the last one.
fn mark() -> (Option<File>, Option<String>) {
    let Ok(mut file) = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(RUNNING) else {
        return (None, None);
    };
    // One that was only just killed takes a moment to be gone.
    let from = Instant::now();
    while file.try_lock().is_err() {
        if from.elapsed() > GOING {
            return (None, None);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let mut before = String::new();
    let _ = file.read_to_string(&mut before);
    (Some(file), Some(before).filter(|before| !before.trim().is_empty()))
}

/// Notes down what a report would say about this run, for the case that this run can't.
fn note() {
    watch(|watch| {
        let about = about(&watch.facts);
        let Some(file) = &mut watch.running else { return };
        let written = file.set_len(0).and_then(|()| file.seek(SeekFrom::Start(0))).and_then(|_| file.write_all(about.as_bytes()));
        if let Err(why) = written {
            eprintln!("could not write to {RUNNING}: {why}");
        }
    });
}

/// The game got to its end, well or not. `fine` is whether it quit because somebody wanted it to.
pub fn end(fine: bool) {
    if !fine && watch(|watch| watch.report.is_none()) == Some(true) {
        broke("The game had to quit. The lines of the log below say why.");
    }
    unmark();
}

fn unmark() {
    watch(|watch| watch.running.as_mut().map(|file| file.set_len(0)));
}

/// Writes the report. If more goes wrong after that, which it often does, it is added to the same one.
fn broke(what: &str) {
    let done = watch(|watch| {
        if let Some(path) = &watch.report {
            let more = watch.scrub.clean(&format!("\n\n==== and then ====\n{what}\n"));
            // Something that goes wrong over and over is not worth a full disk.
            if fs::metadata(path).is_ok_and(|report| report.len() < LONGEST)
                && let Ok(mut file) = OpenOptions::new().append(true).open(path)
            {
                let _ = file.write_all(more.as_bytes());
            }
            return None;
        }
        let ran = format!("It ran for {:.0} seconds.\n{}", watch.started.elapsed().as_secs_f32(), about(&watch.facts));
        let text = watch.scrub.clean(&compose(what, &ran, watch.last.iter().map(String::as_str)));
        match save(&text) {
            Ok(path) => {
                watch.report = Some(path.clone());
                Some((path, watch.reveals))
            }
            Err(why) => {
                eprintln!("could not save a crash report: {why}");
                None
            }
        }
    });
    if let Some(Some((path, reveals))) = done {
        eprintln!("The game crashed. A report is in {}. It holds nothing that says who you are.", path.display());
        if reveals {
            reveal(&path);
        }
    }
    // It is told, so the next game has nothing to tell.
    unmark();
}

fn compose<'a>(what: &str, about: &str, log: impl Iterator<Item = &'a str>) -> String {
    let mut text = format!(
        "{} crash report\n\nThis file is only on this computer. Nothing was sent. If you want to help, send it to whoever\n\
         gave you the game, with a line about what you were doing. User names are taken out of it.\n\n\
         ==== what happened ====\n{what}\n\n==== the game and the machine ====\n{}\n\n==== the last lines of the log ====\n",
        crate::NAME,
        about.trim_end(),
    );
    for line in log {
        let _ = writeln!(text, "{line}");
    }
    text
}

fn about(facts: &Facts) -> String {
    let cores = std::thread::available_parallelism().map_or(0, usize::from);
    let or = |what: &str| if what.is_empty() { "not known yet".to_string() } else { what.to_string() };
    format!(
        "version: {}\nsystem: {} on {}, {cores} threads\ngraphics card: {}\nplaying: {}\n",
        version(),
        std::env::consts::OS,
        std::env::consts::ARCH,
        or(&facts.card),
        or(&facts.playing),
    )
}

/// The number of the version, and the commit it was built from where the build said so.
pub fn version() -> String {
    let commit = option_env!("FERRUM_COMMIT").map_or(String::new(), |commit| format!(" ({commit})"));
    format!("{}{commit}", env!("CARGO_PKG_VERSION"))
}

fn save(text: &str) -> std::io::Result<PathBuf> {
    fs::create_dir_all(REPORTS)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs());
    let path = Path::new(REPORTS).join(format!("crash-{}.txt", stamp(now)));
    fs::write(&path, text)?;
    Ok(path)
}

/// `2026-12-27-203015`, in universal time, which doesn't say where somebody lives.
fn stamp(unix: u64) -> String {
    let ((year, month, day), second) = (date(unix), unix % 86_400);
    format!("{year:04}-{month:02}-{day:02}-{:02}{:02}{:02}", second / 3_600, second / 60 % 60, second % 60)
}

/// The year, month and day of so many seconds after 1970 began, in universal time.
pub fn date(unix: u64) -> (i64, i64, i64) {
    // From the days since 1970 to a date, by Howard Hinnant's `civil_from_days`.
    let days = (unix / 86_400) as i64 + 719_468;
    let era = days.div_euclid(146_097);
    let day = days.rem_euclid(146_097);
    let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let (day, month) = (day - (153 * month + 2) / 5 + 1, if month < 10 { month + 3 } else { month - 9 });
    (year + era * 400 + i64::from(month <= 2), month, day)
}

/// Shows it in the folder that it is in.
fn reveal(path: &Path) {
    let Ok(path) = std::path::absolute(path) else { return };
    let mut how = if cfg!(target_os = "windows") {
        let mut how = std::process::Command::new("explorer");
        how.arg("/select,").arg(&path);
        how
    } else if cfg!(target_os = "macos") {
        let mut how = std::process::Command::new("open");
        how.arg("-R").arg(&path);
        how
    } else {
        let mut how = std::process::Command::new("xdg-open");
        how.arg(path.parent().unwrap_or(&path));
        how
    };
    let _ = how.spawn();
}

/// Takes out who the player is.
struct Scrub {
    /// In lower case: what the user and the computer are called.
    names: Vec<String>,
}

/// Folders whose own folders are named after people.
const HOMES: [&str; 4] = ["\\users\\", "/users/", "/home/", "\\documents and settings\\"];
const SOMEBODY: &str = "somebody";

impl Scrub {
    fn of_this_user() -> Self {
        let named = ["USER", "USERNAME", "LOGNAME", "COMPUTERNAME", "HOSTNAME", "USERDOMAIN"];
        let mut names: Vec<_> = named.into_iter().filter_map(|name| std::env::var(name).ok()).collect();
        // The folder isn't always called what the user is.
        for home in ["HOME", "USERPROFILE"] {
            let folder = std::env::var_os(home).map(PathBuf::from);
            names.extend(folder.and_then(|home| Some(home.file_name()?.to_string_lossy().into_owned())));
        }
        if let Ok(host) = fs::read_to_string("/etc/hostname") {
            names.push(host);
        }
        Self::of(names)
    }

    fn of(names: Vec<String>) -> Self {
        let mut names: Vec<_> = names.iter().map(|name| name.trim().to_lowercase()).filter(|name| name.len() > 1).collect();
        // The longest first: one may be a part of another.
        names.sort_by_key(|name| std::cmp::Reverse(name.len()));
        names.dedup();
        Self { names }
    }

    fn clean(&self, text: &str) -> String {
        text.split_inclusive('\n').map(|line| self.clean_line(line)).collect()
    }

    fn clean_line(&self, line: &str) -> String {
        let mut line = line.to_string();
        for home in HOMES {
            let mut from = 0;
            while let Some(at) = find(&line, home, from) {
                // In some lines every slash is there twice.
                let start = at + home.len();
                let start = start + line[start..].len() - line[start..].trim_start_matches(['/', '\\']).len();
                // Names may have spaces in them, and folders after them always follow a slash.
                let rest = &line[start..];
                let end = rest.find(['/', '\\', '"', '\'', '\n', '\r', ':', '`']).unwrap_or(rest.len());
                line.replace_range(start..start + end, SOMEBODY);
                from = start + SOMEBODY.len();
            }
        }
        for name in &self.names {
            let mut from = 0;
            while let Some(at) = find(&line, name, from) {
                let end = at + name.len();
                let letter = |next: Option<char>| next.is_some_and(char::is_alphanumeric);
                if letter(line[..at].chars().next_back()) || letter(line[end..].chars().next()) {
                    // Only a part of some other word.
                    from = end;
                } else {
                    line.replace_range(at..end, SOMEBODY);
                    from = at + SOMEBODY.len();
                }
            }
        }
        line
    }
}

/// Where that is in the line from there on, whatever its capitals. `what` is in lower case.
fn find(line: &str, what: &str, from: usize) -> Option<usize> {
    let starts = |at: &usize| {
        let mut rest = line[*at..].char_indices();
        let mut end = *at;
        for wanted in what.chars() {
            let Some((index, letter)) = rest.next() else { return false };
            if letter.to_lowercase().next() != Some(wanted) {
                return false;
            }
            end = *at + index + letter.len_utf8();
        }
        // Few letters are longer as capitals. Those are left alone.
        end - *at == what.len()
    };
    line.char_indices().map(|(at, _)| at).filter(|at| *at >= from).find(starts)
}

/// Keeps the log for a report. Goes with Bevy's own, which prints it.
pub fn keep_log(_: &mut App) -> Option<BoxedLayer> {
    WATCH.get().map(|_| Box::new(Keeps) as BoxedLayer)
}

struct Keeps;

impl<S: Subscriber> Layer<S> for Keeps {
    fn on_event(&self, event: &Event, _: Context<S>) {
        let mut words = Words::default();
        event.record(&mut words);
        let from = event.metadata();
        watch(|watch| {
            let after = watch.started.elapsed().as_secs_f32();
            let line = format!("{after:9.3} {:5} {}: {}{}", from.level(), from.target(), words.message, words.rest);
            // No name is ever written, also not to the log.
            let line = watch.scrub.clean(&line);
            if watch.written < LONGEST
                && let Some(log) = &mut watch.log
                && writeln!(log, "{line}").is_ok()
            {
                watch.written += line.len() as u64;
            }
            if watch.last.len() == LINES {
                watch.last.pop_front();
            }
            watch.last.push_back(line);
        });
    }
}

#[derive(Default)]
struct Words {
    message: String,
    rest: String,
}

impl Visit for Words {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        let _ = match field.name() {
            "message" => write!(self.message, "{value:?}"),
            // Where a line of another library's log comes from. The target says that already.
            name if name.starts_with("log.") => Ok(()),
            name => write!(self.rest, " {name}={value:?}"),
        };
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, look_around).add_systems(Last, close).insert_resource(RenderErrorHandler(give_up));
    if let Some(seconds) = app.world().resource::<Options>().crash {
        app.add_systems(Update, move |time: Res<Time<Real>>| {
            assert!(time.elapsed_secs() < seconds, "crashed on purpose, because --crash asked for it");
        });
    }
}

/// Notes down what is being played, and on what.
fn look_around(
    card: Option<Res<RenderAdapterInfo>>,
    (sim, graphics, resolution): (Res<Sim>, Res<Graphics>, Res<Resolution>),
    mut known: Local<Facts>,
) {
    if !(sim.is_changed() || graphics.is_changed() || known.card.is_empty()) {
        return;
    }
    let card = card.map_or(String::new(), |card| {
        format!("{} ({:?}, {:?}, {} {})", card.name, card.device_type, card.backend, card.driver, card.driver_info)
    });
    let picture =
        Preset::of(&graphics, resolution.chosen()).map_or("a mix".to_string(), |preset| Preset::NAMES[preset as usize].into());
    let playing = format!("{} in the {}, graphics: {picture}, {:?}", sim.fight().name(), sim.place().name(), *graphics);
    let now = Facts { card, playing };
    if *known != now {
        *known = now.clone();
        watch(|watch| watch.facts = now);
        note();
    }
}

/// Quitting may take the program down with it (some drivers do), and that is nothing to report.
fn close(mut exit: MessageReader<AppExit>, offscreen: Option<Res<Offscreen>>) {
    for exit in exit.read() {
        end(exit.is_success());
        if offscreen.is_none() {
            leave_anyway(exit);
        }
    }
}

/// Quits when the graphics card gives up, as Bevy does by itself. After that no system runs any more, [`close`] neither.
fn give_up(error: &RenderError, game: &mut World, _: &mut World) -> RenderErrorPolicy {
    error!("Quitting, the graphics card gave up: {:?} {} {:?}", error.ty, error.description, error.source);
    let exit = AppExit::error();
    end(false);
    if !game.contains_resource::<Offscreen>() {
        leave_anyway(&exit);
    }
    game.write_message(exit);
    RenderErrorPolicy::StopRendering
}

/// Ends the program if it is still there after [`CLOSING`]. On Windows, wgpu waits without limit for the last pictures to
/// be shown before it lets go of the window, and with some drivers that never comes: the game stood there for good.
/// Settings, garage and logs are saved by then, in the frame that said to quit.
fn leave_anyway(exit: &AppExit) {
    let code = match exit {
        AppExit::Success => 0,
        AppExit::Error(code) => code.get().into(),
    };
    // A page stays until somebody closes it.
    if cfg!(target_arch = "wasm32") {
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(CLOSING);
        std::process::exit(code);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_is_named_in_a_report() {
        let scrub = Scrub::of(vec!["Ada".into(), "ada-macbook.local".into(), "x".into()]);
        for (line, clean) in [
            (
                "no file /Users/ada/Library/ferrum volans/garage/mine.toml",
                "no file /Users/somebody/Library/ferrum volans/garage/mine.toml",
            ),
            // Another one's than the player's: whoever built the game.
            ("at /home/grace/.cargo/registry/src/x.rs:12:4", "at /home/somebody/.cargo/registry/src/x.rs:12:4"),
            ("C:\\Users\\Ada Lovelace\\AppData", "C:\\Users\\somebody\\AppData"),
            ("\"C:\\\\Users\\\\ADALOV~1\\\\AppData\"", "\"C:\\\\Users\\\\somebody\\\\AppData\""),
            ("could not play to Ada's headphones on ADA-MACBOOK.local", "could not play to somebody's headphones on somebody"),
            ("the adapter of canada", "the adapter of canada"),
            ("/Users/ada", "/Users/somebody"),
            ("\u{130}stanbul ada \u{1F600}", "\u{130}stanbul somebody \u{1F600}"),
        ] {
            assert_eq!(scrub.clean(line), clean);
        }
        assert_eq!(scrub.clean("one ada\ntwo\n"), "one somebody\ntwo\n");
    }

    #[test]
    fn a_report_is_named_after_its_day() {
        assert_eq!(stamp(0), "1970-01-01-000000");
        assert_eq!(stamp(1_798_403_415), "2026-12-27-203015");
        assert_eq!(stamp(1_709_164_800), "2024-02-29-000000");
    }

    #[test]
    fn a_report_says_what_happened_first() {
        let text = compose("it fell over", &about(&Facts::default()), ["one", "two"].into_iter());
        let order =
            ["it fell over", "version: ", "graphics card: not known yet", "one\ntwo\n"].map(|part| text.find(part).unwrap());
        assert!(order.is_sorted(), "{text}");
    }
}
