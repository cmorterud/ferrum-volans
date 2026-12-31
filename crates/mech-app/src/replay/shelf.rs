//! The replays that are kept: [`PLACES`] of them, each in a file of its own under `garage/replays`. Which there are is only
//! looked at when somebody asks.

use super::bar::clock;
use super::tape::Tape;
use crate::Options;
use crate::aces::billing;
use crate::design::GARAGE;
use crate::kept;
use crate::menu::view;
use crate::sim::Fight;
use bevy::prelude::*;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use web_time::{SystemTime, UNIX_EPOCH};

/// How many there is room for.
pub const PLACES: usize = 8;

#[derive(Resource, Default)]
pub struct Shelf {
    /// Where they are. Without one they are gone when the game is closed, as for a scripted run.
    folder: Option<PathBuf>,
    /// What would be in the files then.
    loose: BTreeMap<usize, String>,
    /// What is in each place, without what everybody did in it, or why it can't be read.
    known: Option<[Option<Result<Tape, String>>; PLACES]>,
}

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    let mut shelf = if options.as_new() { Shelf::default() } else { Shelf::in_folder(GARAGE.as_ref()) };
    // For a tour, which picks it from the list.
    if options.tour.is_some()
        && let Some(file) = &options.watch
    {
        match kept::read(file) {
            Ok(text) => _ = shelf.loose.insert(0, text),
            Err(why) => eprintln!("could not read {}: {why}", file.display()),
        }
    }
    app.insert_resource(shelf);
}

impl Shelf {
    pub fn in_folder(garage: &Path) -> Self {
        Self { folder: Some(garage.join("replays")), ..default() }
    }

    fn text(&self, place: usize) -> std::io::Result<String> {
        match &self.folder {
            Some(folder) => kept::read(file(folder, place)),
            None => self.loose.get(&place).cloned().ok_or_else(|| ErrorKind::NotFound.into()),
        }
    }

    /// Looks at what is in each place, again if somebody could have put something else there meanwhile.
    pub fn look(&mut self) {
        self.known = Some(std::array::from_fn(|place| match self.text(place) {
            Ok(text) => Some(Tape::read_head(&text)),
            Err(why) if why.kind() == ErrorKind::NotFound => None,
            Err(why) => Some(Err(why.to_string())),
        }));
    }

    /// Every one that there is, with its place.
    pub fn all(&self) -> impl Iterator<Item = (usize, &Result<Tape, String>)> {
        self.known.iter().flatten().enumerate().filter_map(|(place, tape)| Some((place, tape.as_ref()?)))
    }

    /// Whether this one is there already. A fight that went on since then is still another one than it was.
    pub fn has(&self, tape: &Tape) -> bool {
        let same = |other: &Tape| (other.when, other.ticks, &other.start) == (tape.when, tape.ticks, &tape.start);
        self.all().filter_map(|(_, other)| other.as_ref().ok()).any(same)
    }

    /// Keeps this one, and says so, or why not.
    pub fn keep(&mut self, tape: &Tape) -> String {
        if self.known.is_none() {
            self.look();
        }
        if self.has(tape) {
            return "This one is kept already".into();
        }
        let Some(place) = self.known.iter().flatten().position(Option::is_none) else {
            return format!("All {PLACES} places are taken. Remove one first, under Replays in the main menu");
        };
        let text = tape.write();
        let written = match &self.folder {
            Some(folder) => kept::write_whole(file(folder, place), &text),
            None => {
                self.loose.insert(place, text);
                Ok(())
            }
        };
        self.look();
        match written {
            Ok(()) => "Kept. It is under Replays in the main menu".into(),
            Err(why) => format!("It could not be kept: {why}"),
        }
    }

    /// All of the one in this place.
    pub fn open(&self, place: usize) -> Result<Tape, String> {
        Tape::read(&self.text(place).map_err(|why| why.to_string())?)
    }

    /// Takes the one in this place away for good. Says what went wrong, if anything did.
    pub fn remove(&mut self, place: usize) -> Result<(), String> {
        let gone = match &self.folder {
            Some(folder) => kept::remove(file(folder, place)),
            None => {
                self.loose.remove(&place);
                Ok(())
            }
        };
        self.look();
        gone.map_err(|why| format!("It could not be removed: {why}"))
    }
}

fn file(folder: &Path, place: usize) -> PathBuf {
    folder.join((place + 1).to_string()).with_extension("toml")
}

/// What it is called in a list, and what else there is to say of it.
pub fn label(tape: &Tape) -> (String, String) {
    let start = &tape.start;
    let place = view::showing(start.place).name;
    let name = match (start.fight, start.guest) {
        (Fight::Hunt(ace), _) | (Fight::Duel, Some((ace, _))) => format!("Against {}", billing(ace).name),
        (Fight::Battle { full, light }, _) => format!("Battle, {full} and {light} a side"),
        (Fight::Practice, _) => "Practice".into(),
        _ => format!("Against the {}", tape.looks[1].name),
    };
    let blades = if start.sabers { ", blades only" } else { "" };
    let [own, theirs] = tape.downs;
    let downs = match start.fight {
        Fight::Practice => String::new(),
        _ if tape.downs == [0, 0] => " Nobody went down.".into(),
        _ => format!(" You went down {}, and the other side {}.", times(own), times(theirs)),
    };
    let about = format!(
        "{place}{blades}, in the {}, {}. {} long.{downs}",
        tape.looks[0].name,
        ago(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs()).saturating_sub(tape.when)),
        clock(tape.ticks),
    );
    (name, about)
}

fn times(count: u32) -> String {
    match count {
        0 => "never".into(),
        1 => "once".into(),
        2 => "twice".into(),
        _ => format!("{count} times"),
    }
}

/// How long ago that is, roughly.
fn ago(seconds: u64) -> String {
    let some = |count: u64, what: &str| format!("{count} {what}{} ago", if count == 1 { "" } else { "s" });
    match seconds {
        0..120 => "just now".into(),
        120..7_200 => some(seconds / 60, "minute"),
        7_200..172_800 => some(seconds / 3_600, "hour"),
        _ => some(seconds / 86_400, "day"),
    }
}
