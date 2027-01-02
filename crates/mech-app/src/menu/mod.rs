//! The menu: what the game opens with, and what a pause shows. It picks the place and whether an
//! enemy is there, leads to the mech editor and the settings, and is the only thing that starts and
//! ends play. A scripted run never sees it.
//!
//! Every page is one list of rows, worked the same way with the mouse, the keys or a gamepad. What
//! is on the screen is in `screen`, what is behind it in `view`, and the rows that are longer than the screen in `strip`.

#[cfg(test)]
mod played;
mod screen;
pub mod settings;
mod strip;
pub mod view;

use crate::Options;
use crate::bindings::{Act, Bindings, Key};
use crate::campaign::{self, Campaign, MissionWon};
use crate::controls::Controls;
use crate::design::{Design, Designs, GARAGE};
use crate::editor::{self, Editor};
use crate::hands::{Hands, Held};
use crate::lesson::Lesson;
use crate::loading::Loading;
use crate::look::{Look, Style};
use crate::mission;
use crate::pads::Make;
use crate::record::Record;
use crate::replay::bar::clock;
use crate::replay::shelf::{self, PLACES, Shelf};
use crate::replay::tape::{Recorder, Tape, can_be_kept};
use crate::replay::{self, Leapt};
use crate::sim::{Fight, Sim};
use crate::survival::{self, Run};
use bevy::clipboard::Clipboard;
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::ScheduleSystem;
use bevy::input::InputSystems;
use bevy::input::keyboard::{Key as Typed, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::CalculatedClip;
use mech_sim::{Ace, Army, Input, Level, Place, RunStage, Target, World as SimWorld};
use mech_sound::Sound;
use settings::{Kept, Knobs};
use std::sync::{Arc, LazyLock};

/// Seconds the screen takes to go dark before something else is shown, and to come back.
const DARKEN: f32 = 0.16;
const LIGHTEN: f32 = 0.4;
/// A place is only put up once it has been the chosen one for this long, so that going through all of them is quick.
const SETTLE: f32 = 0.45;
/// Frames in a row that a new place has to be ready before it is shown.
const SURE: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// What the game opens with.
    Title,
    /// A fight anywhere, against anybody: the way into it, with what was picked the last time.
    FreePlay,
    /// Every place there is, with a picture of each.
    Places,
    /// What few want to change about the kind of fight that is picked.
    Options,
    /// A fight with somebody at another copy of the game: who comes to whom, what each brings, and what they fight.
    Online,
    /// Waits for them, and says where they have to go.
    Host,
    /// Where to go, for whoever comes.
    Join,
    /// The campaign: what each mission is, what was done of it, and the way into it.
    Mission,
    /// A survival run that is about to begin: what it is, and in which mech.
    Run,
    /// The same for one that goes on from where it was left.
    RunOn,
    /// What to take along to its next fight, one of so many things.
    Offers(u8),
    /// After a run, or after the last fight of a whole one.
    RunOver {
        whole: bool,
    },
    /// Which mech to fly, in the campaign, in free play or on a survival run.
    Mechs,
    Settings,
    /// Which key does what in a fight.
    Keys,
    /// The same for whoever has this gamepad in hand: what each of its buttons does.
    Pad(Make),
    /// Over a fight that stands still.
    Pause,
    /// After a first flight.
    Flown,
    /// After a mission or a hunt that was won.
    Won,
    /// The fights that there are to watch again, so many of them.
    Replays(u8),
    /// Over one of those that stands still.
    Replay,
    /// The place is being put up.
    Starting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// Learning the moves one at a time (`lesson.rs`).
    FirstFlight,
    FreePlay,
    Campaign,
    /// The way to [`Page::Run`] or [`Page::RunOn`].
    Survival,
    /// Another run. One that still goes on is given up for that.
    NewRun,
    /// One of the things to take along.
    Offer(usize),
    /// Which of the missions, or of the hunts.
    Mission,
    /// One of [`campaign::mechs`], or after them what the player built.
    Mech(usize),
    /// The way to those.
    YourMech,
    /// To where the player builds one.
    Hangar,
    Settings,
    Quit,
    Place,
    /// Which kind of fight, or none.
    Fight,
    /// The way to [`Page::Options`].
    Options,
    /// The way to [`Page::Online`], and from there to the two that follow it.
    Online,
    Host,
    Join,
    /// What the other one reads of the player. It is typed in, as the address is.
    Pilot,
    Address,
    /// Goes to that address, or gives up on it.
    Knock,
    /// Puts the address of this computer where it can be pasted from.
    Copy,
    /// Who it is, for a duel: the bot, or one of the aces.
    Rival,
    /// Who the light mechs of the other side are, for a battle.
    Army,
    /// Whether a battle has more to it than wearing the other side down.
    Goals,
    /// How well the bots play, and in a mission how much hurts.
    Level,
    /// Whether a duel is fought with everything there is, or with nothing but blades.
    Weapons,
    /// What there is to practice on does, on a practice range.
    Target,
    Go,
    Resume,
    /// Past the move that is being learned.
    SkipMove,
    Restart,
    Leave,
    /// On to what comes next in the campaign.
    Next,
    /// Against somebody who fights back, for whoever has just learned how to.
    FirstDuel,
    /// One of [`settings::ALL`].
    Setting(usize),
    /// The way to the keys.
    Keys,
    /// What one of [`Act::all`] is done with.
    Key(usize),
    /// Every key as it is in a new game.
    AsNew,
    Back,
    /// The way to the fights that can be watched again.
    Replays,
    /// One of those.
    Film(usize),
    /// The fight that is paused, or was just won, from its beginning.
    Watch,
    /// Once more from the beginning, while it is watched.
    FromStart,
    /// For another day.
    KeepIt,
    /// Out of it, to where it was watched from.
    Out,
}

const SETTINGS: [Row; settings::ALL.len() + 2] = {
    let mut rows = [Row::Back; settings::ALL.len() + 2];
    let mut at = 0;
    while at < settings::ALL.len() {
        rows[at] = Row::Setting(at);
        at += 1;
    }
    rows[at] = Row::Keys;
    rows
};

const KEYS: [Row; Act::COUNT + 2] = {
    let mut rows = [Row::Back; Act::COUNT + 2];
    let mut at = 0;
    while at < Act::COUNT {
        rows[at] = Row::Key(at);
        at += 1;
    }
    rows[at] = Row::AsNew;
    rows
};

/// The most fights there are to watch: the last two, and those that are kept.
const FILMS: usize = 2 + PLACES;

/// So many rows from the end are a list of so many of them, and the way back.
const FILM_ROWS: [Row; FILMS + 1] = {
    let mut rows = [Row::Back; FILMS + 1];
    let mut at = 0;
    while at < FILMS {
        // Which of them it is, counted from the last, so that every list ends with the same.
        rows[at] = Row::Film(FILMS - at);
        at += 1;
    }
    rows
};

/// The most things to take along that there are to pick from.
const OFFERS: [Row; 4] = [Row::Offer(0), Row::Offer(1), Row::Offer(2), Row::Offer(3)];

/// The page with the keys has two columns, and so many of them are in the first.
const FIRST_COLUMN: usize = Act::COUNT.div_ceil(2);

impl Page {
    /// `fight` is the one that is picked, or being fought. `flown` is whether the player has ever been in one, or through a first
    /// flight: until then
    /// learning to fly comes first.
    pub fn rows(self, fight: Fight, flown: bool) -> &'static [Row] {
        match self {
            // A page in a browser is closed like any other.
            Self::Title if cfg!(target_arch = "wasm32") && flown => {
                &[Row::Campaign, Row::Survival, Row::FreePlay, Row::Replays, Row::Settings]
            }
            Self::Title if cfg!(target_arch = "wasm32") => &[Row::FirstFlight, Row::Campaign, Row::FreePlay, Row::Settings],
            Self::Title if flown => {
                &[Row::Campaign, Row::Survival, Row::FreePlay, Row::Online, Row::Replays, Row::Settings, Row::Quit]
            }
            Self::Title => &[Row::FirstFlight, Row::Campaign, Row::FreePlay, Row::Online, Row::Settings, Row::Quit],
            Self::FreePlay if fight == Fight::Roam => &[Row::Go, Row::Place, Row::Fight, Row::YourMech],
            Self::FreePlay => &[Row::Go, Row::Place, Row::Fight, Row::YourMech, Row::Options],
            Self::Places => &[Row::Place],
            Self::Online if matches!(fight, Fight::Together { .. }) => {
                &[Row::Host, Row::Join, Row::Pilot, Row::YourMech, Row::Fight, Row::Level, Row::Place]
            }
            Self::Online => &[Row::Host, Row::Join, Row::Pilot, Row::YourMech, Row::Fight, Row::Place],
            Self::Host => &[Row::Copy, Row::Back],
            Self::Join => &[Row::Address, Row::Knock, Row::Back],
            Self::Options => match fight {
                Fight::Duel => &[Row::Rival, Row::Level, Row::Weapons, Row::Back],
                Fight::Battle { .. } => &[Row::Army, Row::Goals, Row::Level, Row::Back],
                Fight::Practice => &[Row::Target, Row::FirstFlight, Row::Back],
                _ => &[Row::Back],
            },
            Self::Mission => &[Row::Mission, Row::Go, Row::YourMech, Row::Level],
            Self::Run => &[Row::Go, Row::YourMech, Row::Level],
            Self::RunOn => &[Row::Go, Row::NewRun],
            Self::Offers(count) => &OFFERS[..usize::from(count).min(OFFERS.len())],
            Self::RunOver { whole: true } => &[Row::Go, Row::NewRun, Row::Leave],
            Self::RunOver { whole: false } => &[Row::NewRun, Row::Leave],
            Self::Mechs => &MECHS,
            Self::Settings => &SETTINGS,
            Self::Keys => &KEYS,
            Self::Pad(_) => &[Row::Back],
            // It begins again at this fight, whenever that is.
            Self::Pause if fight.run().is_some() => &[Row::Resume, Row::Settings, Row::Leave],
            Self::Pause if fight.has_levels() && can_be_kept(fight) => {
                &[Row::Resume, Row::Level, Row::Restart, Row::YourMech, Row::Watch, Row::Settings, Row::Leave]
            }
            Self::Pause if fight.has_levels() => {
                &[Row::Resume, Row::Level, Row::Restart, Row::YourMech, Row::Settings, Row::Leave]
            }
            Self::Pause if fight == Fight::Practice => {
                &[Row::Resume, Row::Target, Row::Restart, Row::YourMech, Row::Watch, Row::Settings, Row::Leave]
            }
            // Another mech would have to begin again.
            Self::Pause if fight == Fight::Lesson => &[Row::Resume, Row::SkipMove, Row::Restart, Row::Settings, Row::Leave],
            // Neither is for one of two people to decide.
            Self::Pause if fight.is_online() => &[Row::Resume, Row::Settings, Row::Leave],
            Self::Pause => &[Row::Resume, Row::Restart, Row::YourMech, Row::Settings, Row::Leave],
            Self::Flown => &[Row::Next, Row::FirstDuel, Row::Leave],
            Self::Won if can_be_kept(fight) => &[Row::Next, Row::Watch, Row::Restart, Row::YourMech, Row::Leave],
            Self::Won => &[Row::Next, Row::Restart, Row::YourMech, Row::Leave],
            Self::Replays(count) => {
                let count = usize::from(count).min(FILMS);
                &FILM_ROWS[FILMS - count..]
            }
            Self::Replay => &[Row::Resume, Row::FromStart, Row::KeepIt, Row::Settings, Row::Out],
            Self::Starting => &[],
        }
    }
}

/// Who there is to fight: the bot, in the mech that was picked for it, and the aces.
pub const RIVALS: [Option<Ace>; Ace::ALL.len() + 1] = {
    let mut all = [None; Ace::ALL.len() + 1];
    let mut at = 0;
    while at < Ace::ALL.len() {
        all[at + 1] = Some(Ace::ALL[at]);
        at += 1;
    }
    all
};

/// The one so many places on, round and round.
fn after<T: Copy + PartialEq>(all: &[T], now: T, steps: i32) -> T {
    let at = all.iter().position(|one| *one == now).unwrap_or(0) as i32;
    all[(at + steps).rem_euclid(all.len() as i32) as usize]
}

/// What happens once the screen is dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Then {
    /// Goes to the chosen place, with or without an enemy.
    Launch,
    /// Lets the player at it.
    Play,
    Restart,
    Hangar,
    /// Out of the fight, to pick another mech for it.
    Mechs,
    /// Out of the fight and back to the title.
    Title,
    /// Out of the fight and on to what comes next in the campaign.
    Next,
    /// Out of a fight of a survival run that is over, and on to what comes of it.
    RunOn,
    Quit,
    /// To the fight that is to be watched again.
    Watch,
    /// And out of that.
    Out,
}

/// A fight that waits until the viewer of it has seen enough, and the page that they left it at.
struct OnHold {
    sim: Sim,
    home: Page,
}

/// Somebody at another copy of the game whom the player wants to fight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    /// Whoever comes.
    Host,
    /// Whoever waits at this address, as it was typed.
    Guest(String),
}

/// Letters of an address. The longest that anybody has to type is a name in a private network.
const MOST_ADDRESS: usize = 80;

#[derive(Resource)]
pub struct Menu {
    /// None while somebody plays.
    page: Option<Page>,
    /// Whether the player has ever been in a fight, or at least on the way to one.
    pub flown: bool,
    /// The page that Back ends at: the title, or the pause of a fight.
    home: Page,
    row: usize,
    /// The row that each of the two home pages was left at.
    left_at: usize,
    pub place: Place,
    pub fight: Fight,
    pub level: Level,
    pub target: Target,
    /// What the other side of a battle is made of, besides its full mechs.
    pub army: Army,
    /// Whether there are relays and siege guns to fight over in a battle.
    pub goals: bool,
    /// The ace in the bot's place, for a duel.
    pub rival: Option<Ace>,
    /// Whether a duel is one of nothing but blades.
    pub sabers: bool,
    /// Which of [`campaign::mechs`] the player flies in free play. The one after the last is what they built themselves.
    pub mech: usize,
    /// The same for the survival run that goes on, or is about to begin.
    run_mech: usize,
    /// What they had built when they went to the hangar.
    built: Option<Design>,
    /// What was picked before the page with all of the places was opened. Not every fight fits every place.
    was: (Place, Fight),
    /// What was picked on the other page, while a mission is.
    aside: Option<(Place, Fight)>,
    /// What the page after a win is about.
    won: Option<MissionWon>,
    /// How a fight over a network looks before it begins.
    met: Option<SimWorld>,
    /// The fight to watch next.
    film: Option<Arc<Tape>>,
    on_hold: Option<Box<OnHold>>,
    /// Whether one more press removes the replay that is in use.
    sure: bool,
    /// Whether the way leads to such a fight, and not to one of free play.
    online: bool,
    /// Whether whoever hosts one wants a battle with the other on their side, and not a duel against them.
    pub together: bool,
    /// Who is looked for. `online.rs` does the looking.
    pub calls: Option<Call>,
    /// They are gone, and the player may want to meet them again.
    again: bool,
    /// Where the player went the last time, and what they are called there. Empty for what their mech is called.
    pub joins: String,
    pub pilot: String,
    /// What is typed goes into the row in use.
    typing: bool,
    /// Somebody wants the address to be copied.
    pub copies: bool,
    /// Whether it is the first or the second key of a row that is in use, on the page with the keys.
    slot: usize,
    /// The next key that is pressed goes there, and does nothing else in this frame.
    asking: bool,
    busy: bool,
    /// What came of it, or of whatever else was picked.
    pub said: String,
    /// The gamepad that the player has in hand, if it isn't the keys or the mouse, for what the pages call the buttons.
    pad: Option<Make>,
    /// Seconds since the page was opened, and since the place was picked.
    opened: f32,
    picked: f32,
    /// How dark the screen is, from 0 to 1, and what waits for it to be dark.
    veil: f32,
    then: Option<Then>,
    /// How many frames in a row the chosen place has been there to look at, and whether any has been yet.
    there: u32,
    seen: bool,
    /// Whether the way to a fight is shown. That flight takes over the page that says what is being put up, and
    /// `voyage` says when it can be seen and when it is over.
    flies: bool,
    pub flying: bool,
    pub landed: bool,
    editing: bool,
    held: [Held; 2],
    cursor: Option<Vec2>,
    /// The arrows were used last, and not the mouse.
    by_keys: bool,
    /// The mouse only counts again at the sides of the screen once it has moved away from where it is.
    mouse_sleeps: bool,
    /// The mouse moved or clicked while what it could be on had no place yet.
    owed: Pointing,
    /// What is to be heard of all this.
    pub cues: Vec<Sound>,
}

#[derive(Clone, Copy, Default)]
struct Pointing {
    moved: bool,
    clicked: bool,
}

impl Default for Menu {
    fn default() -> Self {
        Self {
            page: None,
            flown: true,
            home: Page::Pause,
            row: 0,
            left_at: 0,
            together: false,
            place: Place::default(),
            fight: Fight::default(),
            level: Level::Normal,
            target: Target::default(),
            army: Army::default(),
            goals: true,
            rival: None,
            sabers: false,
            mech: 0,
            run_mech: 0,
            built: None,
            was: default(),
            aside: None,
            won: None,
            met: None,
            film: None,
            on_hold: None,
            sure: false,
            online: false,
            calls: None,
            again: false,
            joins: String::new(),
            pilot: String::new(),
            typing: false,
            copies: false,
            slot: 0,
            asking: false,
            busy: false,
            said: String::new(),
            pad: None,
            opened: 0.0,
            picked: 0.0,
            veil: 0.0,
            then: None,
            there: 0,
            seen: false,
            flies: false,
            flying: false,
            landed: false,
            editing: false,
            held: default(),
            cursor: None,
            by_keys: false,
            mouse_sleeps: false,
            owed: default(),
            cues: Vec::new(),
        }
    }
}

/// A fight that can be watched again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Film {
    /// The one that was fought last, or the one before.
    Recent(usize),
    /// In this place on the shelf.
    Kept(usize),
}

/// All that there are, with what each is called and what there is to say of it.
fn films<'a>(recorder: &'a Recorder, shelf: &'a Shelf) -> impl Iterator<Item = (Film, [String; 3])> + 'a {
    // Not both as one of the last and as one that is kept.
    let kept = |tape: &Tape| shelf.has(tape);
    let recent = recorder.all().enumerate().filter(move |(_, tape)| !kept(tape));
    let recent = recent.map(|(at, tape)| {
        let (name, about) = shelf::label(tape);
        (Film::Recent(at), [name, clock(tape.ticks), format!("Not kept yet. {about}")])
    });
    recent.chain(shelf.all().map(|(place, tape)| {
        let said = match tape {
            Ok(tape) => {
                let (name, about) = shelf::label(tape);
                [name, clock(tape.ticks), about]
            }
            Err(why) => [format!("Replay {}", place + 1), "Can't be read".into(), format!("This one can't be watched: {why}")],
        };
        (Film::Kept(place), said)
    }))
}

impl Film {
    fn take(self, recorder: &Recorder, shelf: &Shelf) -> Result<Arc<Tape>, String> {
        match self {
            Self::Recent(at) => recorder.all().nth(at).map(|tape| Arc::new(tape.clone())).ok_or("It is gone".into()),
            Self::Kept(place) => shelf.open(place).map(Arc::new).map_err(|why| format!("This one can't be watched: {why}")),
        }
    }
}

/// Something that can be clicked.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    Row(usize),
    /// One of a row's choices.
    Choice(usize, usize),
    /// The arrows next to a setting.
    Turn(usize, i32),
    /// The bar of an amount.
    Bar(usize),
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Menu>();
    let options = app.world().resource::<Options>();
    if options.scripted() {
        app.init_resource::<Kept>();
        return;
    }
    let (mut place, mut fight, level, target, ace) = (options.arena, options.fight, options.level, options.target, options.ace);
    // That goes to the run by its own row.
    let tours_a_run = options.tour.is_some() && fight.run().is_some();
    if tours_a_run {
        (place, fight) = default();
    }
    let army = options.army;
    let sabers = options.blades_only;
    let named = options.designs[0].is_some();
    let call = options.online.as_ref().map(crate::online::Wanted::call);
    let together = call.is_some() && matches!(fight, Fight::Battle { .. });
    let (straight, as_new, flies) = (options.straight(), options.as_new(), !options.plain);
    // Whoever has something to watch has been in a fight.
    let tours_replays = options.tour.is_some() && options.watch.is_some();
    let mut menu = app.world_mut().resource_mut::<Menu>();
    (menu.place, menu.fight, menu.together, menu.veil) = (place, fight, together, 1.0);
    (menu.level, menu.target, menu.army) = (level.unwrap_or(menu.level), target, army.unwrap_or(menu.army));
    if named {
        menu.mech = campaign::mechs().len();
    }
    // Until the settings say otherwise.
    (menu.rival, menu.sabers, menu.flies, menu.flown) = (ace, sabers, flies, tours_replays || tours_a_run);
    if straight {
        menu.open(Page::Starting);
    } else {
        menu.open(Page::Title);
        menu.home = Page::Title;
        if let Some(call) = call {
            menu.online = true;
            if let Call::Guest(address) = &call {
                menu.joins.clone_from(address);
            }
            menu.meet_somebody(call);
        }
    }
    let kept = if as_new { Kept::default() } else { Kept::in_folder(GARAGE.as_ref()) };
    app.insert_resource(kept)
        .add_systems(PostStartup, (settings::load, first_place).chain())
        .add_systems(PreUpdate, systems().in_set(Working).after(InputSystems).before(editor::Working))
        .add_systems(Update, settings::keep)
        .add_systems(Startup, (view::develop, screen::build).chain())
        .add_plugins((view::plugin, screen::plugin));
}

/// A row for each mech there is, one for what the player built, and one to where that is done.
static MECHS: LazyLock<Vec<Row>> = LazyLock::new(|| (0..=campaign::mechs().len()).map(Row::Mech).chain([Row::Hangar]).collect());

/// Everything that the hands do in the menu.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Working;

fn systems() -> ScheduleConfigs<ScheduleSystem> {
    let free = |menu: Res<Menu>, editor: Res<Editor>| menu.then.is_none() && !editor.is_open();
    (watch, (ask, type_in, point, steer).chain().run_if(free), lend, pass).chain()
}

/// Puts the player into the mech that they picked, unless that is what they built themselves.
fn lend(
    menu: Res<Menu>,
    editor: Res<Editor>,
    campaign: Res<Campaign>,
    mut designs: ResMut<Designs>,
    mut sim: ResMut<Sim>,
    mut due: Local<bool>,
) {
    let lent = match menu.page {
        Some(Page::Mechs) => campaign::mechs().get(menu.row).map(|mech| &mech.design),
        _ => menu.lent(&campaign),
    };
    if designs.lent.as_ref() != lent {
        designs.lent = lent.cloned();
        *due = true;
    }
    // Not for each of them that is only looked at, and never in a fight.
    if *due && menu.home == Page::Title && menu.page.is_some_and(|page| page != Page::Mechs) && !editor.is_open() {
        *due = false;
        sim.refit(&designs.loadouts());
    }
}

/// Whether the player's mech is on show behind the menu or the editor, rather than in a fight.
pub fn on_stage(menu: Res<Menu>, editor: Res<Editor>) -> bool {
    editor.is_open() || (menu.home == Page::Title && menu.page.is_some())
}

/// Behind the title there is only the player's mech, and what was picked the last time.
fn first_place(
    menu: Res<Menu>,
    campaign: Res<Campaign>,
    record: Res<Record>,
    mut designs: ResMut<Designs>,
    mut sim: ResMut<Sim>,
) {
    designs.lent = menu.lent(&campaign).cloned();
    let fight = if menu.home == Page::Title { Fight::Roam } else { menu.fight };
    *sim = menu.begins(fight, &sim, &designs, &record);
}

impl Menu {
    /// This kind of fight at the chosen place, against whoever was picked.
    fn begins(&self, fight: Fight, last: &Sim, designs: &Designs, record: &Record) -> Sim {
        if let (true, Some(world)) = (fight.is_online(), &self.met) {
            return Sim::online(world.clone(), last.own_tuning());
        }
        let ace = match fight {
            Fight::Duel => self.rival,
            // Not every time, so that it stays something to see them come.
            Fight::Battle { .. } => record.surprises().then(|| record.next()),
            Fight::Mission(kind) => Some(kind.ace()),
            Fight::Hunt(ace) => Some(ace),
            Fight::Practice | Fight::Lesson | Fight::Online | Fight::Together { .. } => None,
            Fight::Roam => Some(record.next()),
            // It says so itself.
            Fight::Run(_) => None,
        };
        let beaten = ace.map_or(0, |ace| record.beaten(ace));
        Sim::new(self.place, fight, last.own_tuning(), &designs.loadouts())
            // They were asked for with one fight, and that isn't the next one that is picked.
            .facing(if last.fight() == fight { last.enemies() } else { &[] })
            .fielding(self.army)
            .with_goals(self.goals)
            .at(self.level)
            .on(self.target)
            .against(ace, beaten)
            .with_only_sabers(self.sabers)
    }

    /// The ready-made mech that the player flies, or none if it is the one they built.
    fn lent(&self, campaign: &Campaign) -> Option<&'static Design> {
        campaign::mechs().get(self.flies(campaign)).map(|mech| &mech.design)
    }

    /// Which of the mechs that is.
    pub fn flies(&self, campaign: &Campaign) -> usize {
        match () {
            () if self.in_campaign() => campaign.flies(),
            () if self.on_a_run() => self.run_mech,
            () => self.mech,
        }
    }

    fn fly(&mut self, mech: usize, campaign: &mut Campaign) {
        match () {
            () if self.in_campaign() => campaign.fly(mech),
            () if self.on_a_run() => self.run_mech = mech,
            () => self.mech = mech,
        }
    }

    /// Lets the player at it.
    fn play(&mut self, controls: &mut Controls) {
        (self.page, self.home, controls.begin) = (None, Page::Pause, true);
        // Whoever leaves a first flight early finds it where it was.
        self.flown |= self.fight != Fight::Lesson;
    }

    pub fn is_open(&self) -> bool {
        self.page.is_some()
    }

    /// Whether there is a fight, and nothing on the way to another.
    pub fn is_away(&self) -> bool {
        !self.is_open() && self.then.is_none()
    }

    /// Goes to this fight from wherever it is.
    pub fn launch(&mut self, place: Place, fight: Fight) {
        (self.place, self.fight) = (place, fight);
        self.darken(Then::Launch);
    }

    /// Leaves the fight for the title.
    pub fn leave(&mut self) {
        self.darken(Then::Title);
    }

    /// The same for a fight that the other one has left: to where the two met, to do that again.
    pub fn leave_to_meet_again(&mut self) {
        if self.then != Some(Then::Title) {
            self.again = true;
            self.leave();
        }
    }

    /// Waits for them, or goes to them.
    fn meet_somebody(&mut self, call: Call) {
        self.open(if call == Call::Host { Page::Host } else { Page::Join });
        self.row = usize::from(self.page == Some(Page::Join));
        self.calls = Some(call);
    }

    /// Whether it is in the middle of a first flight, or right after one, or in a fight with somebody at another copy of the
    /// game. Another mech would have to begin again.
    fn keeps_its_mech(&self) -> bool {
        // The one of a survival run is picked before it, or won on it.
        let on_a_run = self.on_a_run() && !matches!(self.page, Some(Page::Run | Page::Mechs));
        on_a_run || (self.fight == Fight::Lesson || self.fight.is_online()) && self.home != Page::Title
    }

    /// To a fight with somebody at another copy of the game, which looks like this before it begins.
    pub fn meet(&mut self, world: SimWorld) {
        self.aside = Some(self.picked());
        self.launch(world.arena.place, Fight::online_in(&world));
        self.met = Some(world);
    }

    /// Whether the title or a page behind it is open, and nothing is on its way.
    pub fn is_at_home(&self) -> bool {
        self.home == Page::Title && self.page.is_some_and(|page| page != Page::Starting) && self.then.is_none()
    }

    /// Whether it is on its way to a fight or in one, or getting it ready.
    pub fn is_out(&self) -> bool {
        self.home != Page::Title || self.page == Some(Page::Starting) || self.then == Some(Then::Launch)
    }

    pub fn page(&self) -> Option<Page> {
        self.page
    }

    /// Whether the chosen place is there to look at.
    pub fn is_live(&self) -> bool {
        self.there >= SURE
    }

    /// Whether somebody is on the way to a fight that a flight to it can be shown for. Until something has been up once,
    /// nothing is ready for that either.
    pub fn is_bound(&self) -> bool {
        self.takes_off() && self.page == Some(Page::Starting) && self.seen && !self.landed
    }

    /// Nobody flies to a fight that is over.
    fn takes_off(&self) -> bool {
        self.flies && self.film.is_none()
    }

    /// Whether a picture stands in for what isn't there yet.
    pub fn is_waiting(&self) -> bool {
        self.is_open() && !self.flying && !self.is_live() && (self.home == Page::Title || self.page == Some(Page::Starting))
    }

    pub fn in_settings(&self) -> bool {
        self.page == Some(Page::Settings)
    }

    /// Whether a key that is pressed now is to be picked, and does nothing else.
    pub fn is_asking(&self) -> bool {
        self.asking || self.typing || self.busy
    }

    fn rows(&self) -> &'static [Row] {
        self.page.map_or(&[], |page| page.rows(self.about(), self.flown))
    }

    /// The fight that the page is about.
    fn about(&self) -> Fight {
        match self.page {
            Some(Page::Online | Page::Host | Page::Join) if self.together => Fight::TOGETHER,
            Some(Page::Online | Page::Host | Page::Join) => Fight::Online,
            _ => self.fight,
        }
    }

    fn open(&mut self, page: Page) {
        if self.page == Some(self.home) {
            self.left_at = self.row;
        }
        self.row = if page == self.home { self.left_at } else { 0 };
        (self.page, self.opened) = (Some(page), 0.0);
        (self.slot, self.asking, self.typing, self.mouse_sleeps) = (0, false, false, true);
        self.said.clear();
        self.sure = false;
    }

    fn go_to(&mut self, row: usize) {
        if self.row != row {
            self.row = row;
            self.said.clear();
            self.sure = false;
            self.cues.push(Sound::Nudge);
        }
    }

    fn pick_place(&mut self, place: Place) {
        if self.place != place {
            (self.place, self.picked, self.there) = (place, 0.0, 0);
            if !self.fight.fits(place) {
                self.fight = Fight::default();
            }
            self.together &= Fight::TOGETHER.fits(place);
            self.cues.push(Sound::Nudge);
        }
    }

    /// A mission and a hunt bring their own place, and the one that was picked is kept for later.
    fn brief(&mut self, fight: Fight) {
        self.aside = Some((self.place, self.fight));
        self.pick_mission(fight);
        self.turn_page(Page::Mission);
    }

    fn pick_mission(&mut self, fight: Fight) {
        if self.fight != fight {
            let place = fight.place().unwrap_or(self.place);
            (self.place, self.fight, self.picked, self.there) = (place, fight, 0.0, 0);
            self.cues.push(Sound::Nudge);
        }
    }

    /// Into what is picked, unless it is a hunt that isn't open yet.
    fn go(&mut self, campaign: &Campaign) {
        if campaign.waits_for(self.fight).is_some() {
            self.cues.push(Sound::Back);
        } else {
            self.darken(Then::Launch);
        }
    }

    /// To where the moves are learned. What was picked for the next fight stays picked, as with a mission.
    fn first_flight(&mut self) {
        self.aside = Some(self.picked());
        self.launch(Place::Colony, Fight::Lesson);
    }

    /// The place and the kind of fight for the next time, which a mission's never are.
    pub fn picked(&self) -> (Place, Fight) {
        let lasts = self.fight.place().is_none() && self.fight != Fight::Lesson && !self.fight.is_online();
        let own = lasts.then_some((self.place, self.fight));
        self.aside.or(own).unwrap_or_default()
    }

    /// Back to what was picked before the mission.
    fn put_back(&mut self) {
        let picked = self.picked();
        self.aside = None;
        if self.place != picked.0 {
            (self.picked, self.there) = (0.0, 0);
        }
        (self.place, self.fight) = picked;
    }

    /// Goes round, as there are only a few.
    fn next_level(&mut self, steps: i32) {
        self.level = after(&Level::ALL, self.level, steps);
        self.cues.push(Sound::Nudge);
    }

    fn next_rival(&mut self, steps: i32) {
        self.rival = after(&RIVALS, self.rival, steps);
        self.cues.push(Sound::Nudge);
    }

    fn next_army(&mut self, steps: i32) {
        self.army = after(&Army::ALL, self.army, steps);
        self.cues.push(Sound::Nudge);
    }

    /// On to the next kind of fight that there is room for in the place.
    fn next_fight(&mut self, steps: i32) {
        if self.page == Some(Page::Online) {
            self.together = !self.together && Fight::TOGETHER.fits(self.place);
            self.cues.push(Sound::Nudge);
            return;
        }
        let fights: Vec<Fight> = Fight::ALL.into_iter().filter(|fight| fight.fits(self.place)).collect();
        self.fight = after(&fights, self.fight, steps);
        self.cues.push(Sound::Nudge);
    }

    fn next_weapons(&mut self) {
        self.sabers = !self.sabers;
        self.cues.push(Sound::Nudge);
    }

    fn next_target(&mut self) {
        self.target = if self.target == Target::Moves { Target::Stands } else { Target::Moves };
        self.cues.push(Sound::Nudge);
    }

    fn darken(&mut self, then: Then) {
        self.then = Some(then);
        self.cues.push(if matches!(then, Then::Launch | Then::Play | Then::Restart | Then::Watch) {
            Sound::Go
        } else {
            Sound::Pick
        });
    }

    /// A step down the page, or up.
    fn step(&mut self, down: i32) {
        let rows = self.rows();
        self.go_to(match self.page {
            // Two lines.
            Some(Page::Mission) => usize::from(rows[self.row] == Row::Mission),
            // From the end of either column to what is under both.
            Some(Page::Keys) => match self.row as i32 + down {
                at if down > 0 && at == FIRST_COLUMN as i32 => Act::COUNT,
                at if down < 0 && at == FIRST_COLUMN as i32 - 1 => Act::COUNT + 1,
                at => at.rem_euclid(rows.len() as i32) as usize,
            },
            _ => (self.row as i32 + down).rem_euclid(rows.len() as i32) as usize,
        });
    }

    /// A step to the side in the row that is in use.
    fn turn(&mut self, row: usize, steps: i32, knobs: &mut Knobs) {
        match self.rows().get(row) {
            Some(Row::Place) => {
                let next = (self.place.index() as i32 + steps).rem_euclid(Place::ALL.len() as i32);
                self.pick_place(Place::ALL[next as usize]);
            }
            Some(Row::Fight) => self.next_fight(steps),
            Some(Row::Mission) => {
                let now = campaign::number(self.fight).unwrap_or(0);
                let next = (now as i32 + steps).rem_euclid(campaign::STOPS as i32);
                self.pick_mission(campaign::numbered(next as usize));
            }
            // The three stand side by side.
            Some(Row::Offer(_)) => {
                let last = self.rows().len() as i32 - 1;
                self.go_to((row as i32 + steps.signum()).clamp(0, last) as usize);
            }
            Some(Row::Go | Row::YourMech | Row::Level) if self.page == Some(Page::Mission) => {
                self.go_to((row as i32 + steps.signum()).clamp(1, 3) as usize);
            }
            Some(Row::Rival) => self.next_rival(steps),
            Some(Row::Army) => self.next_army(steps),
            Some(Row::Goals) => {
                self.goals = !self.goals;
                self.cues.push(Sound::Nudge);
            }
            Some(Row::Level) => self.next_level(steps),
            Some(Row::Weapons) => self.next_weapons(),
            Some(Row::Target) => self.next_target(),
            // These lead to a page of their own.
            Some(Row::YourMech | Row::Options)
                if steps > 0 && matches!(self.page, Some(Page::FreePlay | Page::Online | Page::Run)) =>
            {
                self.pick(row, knobs);
            }
            Some(Row::Setting(which)) => {
                knobs.turn(settings::ALL[*which].0, steps);
                self.cues.push(Sound::Nudge);
            }
            Some(Row::Key(which)) => self.across(*which, steps),
            Some(Row::AsNew) if steps > 0 => self.go_to(row + 1),
            Some(Row::Back) if steps < 0 && self.page == Some(Page::Keys) => self.go_to(row - 1),
            _ => {}
        }
    }

    /// To the side on the page with the keys: from the first key to the second, and on to the other column.
    fn across(&mut self, which: usize, steps: i32) {
        let at = i32::from(which >= FIRST_COLUMN) * 2 + self.slot as i32 + steps.signum();
        if (0..4).contains(&at) {
            let line = which % FIRST_COLUMN;
            self.go_to(if at < 2 { line } else { (line + FIRST_COLUMN).min(Act::COUNT - 1) });
            self.slot = at as usize % 2;
            self.said.clear();
            self.cues.push(Sound::Nudge);
        }
    }

    /// Gives what is in use this key.
    fn take_key(&mut self, key: Key, bindings: &mut Bindings) {
        let Some(Row::Key(which)) = self.rows().get(self.row).copied() else { return };
        let Some(act) = Act::all().nth(which) else { return };
        let Some(name) = key.name() else {
            self.said = "That key can't be used".into();
            return;
        };
        self.said = match bindings.put(act, self.slot, key) {
            Some(other) if bindings.label(other).is_none() => format!("{} has no key now. It was {name}", other.name()),
            Some(other) => format!("{name} was {}, which has {} now", other.name(), bindings.labels(other)),
            None => String::new(),
        };
        self.slot = usize::from(bindings.keys(act)[1] == Some(key));
        self.cues.push(Sound::Pick);
    }

    fn pick(&mut self, row: usize, knobs: &mut Knobs) {
        let Some(picked) = self.rows().get(row) else { return };
        match picked {
            Row::FirstFlight => self.first_flight(),
            Row::FirstDuel => self.first_duel(),
            Row::FreePlay => self.turn_page(Page::FreePlay),
            Row::Campaign => self.brief(knobs.campaign.next().unwrap_or(campaign::numbered(0))),
            Row::Survival => self.survive(&mut knobs.run),
            Row::NewRun if self.page == Some(Page::RunOn) && !self.sure => {
                (self.said, self.sure) = ("Press that once more to give up the run that you are on".into(), true);
                self.cues.push(Sound::Nudge);
            }
            Row::NewRun => {
                knobs.run.give_up();
                self.run_mech = knobs.run.mech;
                self.set_out(Run::fresh(self.level));
                self.turn_page(Page::Run);
            }
            Row::Offer(which) => {
                let tuning = knobs.sim.own_tuning();
                if let Some(stage) = knobs.run.pick(*which, &tuning) {
                    self.run_mech = knobs.run.on.map_or(self.run_mech, |on| on.mech);
                    self.set_out(stage);
                    self.darken(Then::Launch);
                }
            }
            Row::Go if matches!(self.page, Some(Page::Run | Page::RunOn | Page::RunOver { .. })) => self.run(&mut knobs.run),
            Row::Next => self.darken(Then::Next),
            Row::Settings => self.turn_page(Page::Settings),
            Row::Back => self.back(),
            Row::YourMech | Row::Hangar => self.other_mech(&knobs.campaign),
            Row::Mech(at) if !self.in_campaign() || knobs.campaign.may_fly(*at) => {
                self.fly(*at, &mut knobs.campaign);
                self.picked_for_launch();
            }
            Row::Mech(_) => self.cues.push(Sound::Back),
            Row::Quit => self.darken(Then::Quit),
            Row::Place if self.page == Some(Page::Places) => self.picked_for_launch(),
            Row::Place if self.page == Some(Page::Online) => self.turn(row, 1, knobs),
            Row::Place => {
                self.was = (self.place, self.fight);
                self.turn_page(Page::Places);
            }
            Row::Fight | Row::Rival | Row::Army | Row::Goals => self.turn(row, 1, knobs),
            Row::Options => self.turn_page(Page::Options),
            Row::Online => {
                self.online = true;
                self.turn_page(Page::Online);
            }
            Row::Host => {
                self.meet_somebody(Call::Host);
                self.cues.push(Sound::Pick);
            }
            Row::Join => {
                self.turn_page(Page::Join);
                // Whoever was somewhere before most likely goes there again.
                (self.row, self.typing) = (usize::from(!self.joins.is_empty()), self.joins.is_empty());
            }
            Row::Pilot | Row::Address => {
                self.typing = true;
                self.cues.push(Sound::Pick);
            }
            Row::Knock => self.knock(),
            Row::Copy => {
                self.copies = true;
                self.cues.push(Sound::Pick);
            }
            Row::Mission => self.go(&knobs.campaign),
            Row::Level => self.next_level(1),
            Row::Weapons => self.next_weapons(),
            Row::Target => self.next_target(),
            Row::Go => self.go(&knobs.campaign),
            Row::Resume => self.darken(Then::Play),
            Row::SkipMove => {
                knobs.sim.skip_move();
                self.darken(Then::Play);
            }
            Row::Restart => self.darken(Then::Restart),
            Row::Replays => {
                knobs.shelf.look();
                let count = films(&knobs.recorder, &knobs.shelf).count();
                self.turn_page(Page::Replays(count as u8));
                if count == 0 {
                    self.said =
                        "There is nothing to watch yet. Every duel, hunt, battle and practice can be watched after it".into();
                }
            }
            Row::Film(from_last) => {
                let which = self.which_film(*from_last);
                let film = films(&knobs.recorder, &knobs.shelf).nth(which).map(|(film, _)| film);
                match film.ok_or("It is gone".into()).and_then(|film| film.take(&knobs.recorder, &knobs.shelf)) {
                    Ok(tape) => self.show(tape),
                    Err(why) => self.refuse(why),
                }
            }
            Row::Watch => {
                let (now, fight) = (knobs.sim.world.tick, knobs.sim.fight());
                // It may have been fought for longer than anybody wants to see.
                match knobs.recorder.last().filter(|tape| tape.start.fight == fight && tape.ticks <= now) {
                    Some(tape) => self.show(tape),
                    None => self.refuse("There is nothing of it to see yet".into()),
                }
            }
            Row::FromStart => {
                knobs.booth.wants = Some(0);
                self.darken(Then::Play);
            }
            Row::KeepIt => {
                if let Some(plays) = &knobs.sim.plays {
                    self.said = knobs.shelf.keep(&plays.tape);
                    self.cues.push(Sound::Pick);
                }
            }
            Row::Out => self.darken(Then::Out),
            Row::Leave => self.darken(Then::Title),
            Row::Setting(_) => self.turn(row, 1, knobs),
            Row::Keys => self.turn_page(self.pad.map_or(Page::Keys, Page::Pad)),
            Row::Key(_) => {
                self.asking = true;
                self.said.clear();
                self.cues.push(Sound::Pick);
            }
            Row::AsNew => {
                *knobs.bindings = Bindings::default();
                self.said = "Every key is as in a new game".into();
                self.cues.push(Sound::Pick);
            }
        }
    }

    /// Which of the list that is, from the top of it.
    fn which_film(&self, from_last: usize) -> usize {
        (self.rows().len() - 1).saturating_sub(from_last)
    }

    fn show(&mut self, tape: Arc<Tape>) {
        self.film = Some(tape);
        self.darken(Then::Watch);
    }

    fn refuse(&mut self, why: String) {
        self.said = why;
        self.cues.push(Sound::Back);
    }

    /// Takes a kept replay away, if that is asked for twice.
    fn remove_film(&mut self, knobs: &mut Knobs) {
        let Some(Row::Film(from_last)) = self.rows().get(self.row) else { return };
        let which = self.which_film(*from_last);
        let film = films(&knobs.recorder, &knobs.shelf).nth(which).map(|(film, _)| film);
        match film {
            Some(Film::Kept(place)) if self.sure => {
                let gone = knobs.shelf.remove(place);
                let count = films(&knobs.recorder, &knobs.shelf).count();
                let row = self.row;
                self.open(Page::Replays(count as u8));
                self.row = row.min(count);
                self.said = gone.err().unwrap_or("It is removed".into());
                self.cues.push(Sound::Pick);
            }
            Some(Film::Kept(_)) => {
                (self.said, self.sure) = ("Press that once more to remove it for good".into(), true);
                self.cues.push(Sound::Nudge);
            }
            _ => self.refuse("This one goes by itself, once two others were fought".into()),
        }
    }

    /// To the address that was typed, or no longer.
    fn knock(&mut self) {
        if self.calls.take().is_some() {
            self.cues.push(Sound::Back);
        } else if self.joins.is_empty() {
            (self.row, self.typing) = (0, true);
            self.cues.push(Sound::Back);
        } else {
            self.calls = Some(Call::Guest(self.joins.clone()));
            self.row = 1;
            self.cues.push(Sound::Go);
        }
    }

    /// The text that the row in use has, which letters go into it, and how many.
    fn text(&mut self) -> (&mut String, fn(char) -> bool, usize) {
        if self.rows().get(self.row) == Some(&Row::Pilot) {
            (&mut self.pilot, mech_net::fits_a_name, mech_net::MOST_NAME)
        } else {
            let fits = |letter: char| letter.is_ascii_alphanumeric() || ".:-".contains(letter);
            (&mut self.joins, fits, MOST_ADDRESS)
        }
    }

    fn type_text(&mut self, typed: &str) {
        let (text, fits, most) = self.text();
        let before = text.len();
        text.extend(typed.chars().filter(|letter| fits(*letter)));
        text.truncate(most);
        if text.len() != before {
            // Whoever changes the address no longer wants the last one.
            self.calls = None;
        }
    }

    /// In place of what is there. An address may come with a whole sentence around it.
    fn paste(&mut self, all: &str) {
        let is_address = |word: &&str| word.contains('.') && word.chars().any(|letter| letter.is_ascii_digit());
        let words = || all.split(|letter: char| letter.is_whitespace() || ",;()\"'".contains(letter));
        let on_address = self.rows().get(self.row) == Some(&Row::Address);
        let found = words().find(is_address).or_else(|| words().find(|word| !word.is_empty())).filter(|_| on_address);
        self.text().0.clear();
        self.type_text(found.unwrap_or(all).trim().trim_end_matches('.'));
    }

    /// Where they are already, against the bot at its easiest.
    fn first_duel(&mut self) {
        (self.aside, self.level, self.rival, self.sabers) = (None, Level::Easy, None, false);
        self.launch(Place::Colony, Fight::Duel);
    }

    /// Whether it is about the campaign, which has mechs of its own. It has nothing to do with a mission that was started right away.
    pub fn in_campaign(&self) -> bool {
        self.aside.is_some() && self.fight.is_of_campaign()
    }

    /// The same for a survival run.
    pub fn on_a_run(&self) -> bool {
        self.fight.run().is_some()
    }

    /// Whether another mech means a change to the one the player built, in the middle of the fight.
    pub fn may_rebuild(&self) -> bool {
        self.home == Page::Pause && !self.in_campaign() && !self.on_a_run() && self.mech >= campaign::mechs().len()
    }

    /// To where the player's mech is picked, and from there to where one is built.
    fn other_mech(&mut self, campaign: &Campaign) {
        match self.page {
            Some(Page::Mechs) => {
                self.row = self.rows().len() - 1;
                self.darken(Then::Hangar);
            }
            Some(Page::Title | Page::FreePlay | Page::Online | Page::Mission | Page::Run) => self.show_mechs(campaign),
            Some(Page::Pause) if self.may_rebuild() => self.darken(Then::Hangar),
            Some(Page::Pause | Page::Won) => self.darken(Then::Mechs),
            _ => {}
        }
    }

    fn show_mechs(&mut self, campaign: &Campaign) {
        self.turn_page(Page::Mechs);
        self.row = self.flies(campaign);
    }

    /// The page that the way into the fight is on, with this in use.
    fn before_launch(&mut self, row: Row) {
        self.open(match () {
            () if self.in_campaign() => Page::Mission,
            () if self.on_a_run() => Page::Run,
            () if self.online => Page::Online,
            () => Page::FreePlay,
        });
        self.row = self.rows().iter().position(|other| *other == row).unwrap_or(0);
    }

    /// One's mind is made up, and nothing is left but to launch.
    fn picked_for_launch(&mut self) {
        self.before_launch(Row::Go);
        self.cues.push(Sound::Pick);
    }

    /// To the survival run: the one that goes on, or a new one.
    fn survive(&mut self, run: &mut Run) {
        self.aside = Some(self.picked());
        self.show_run(run);
        self.cues.push(Sound::Pick);
    }

    /// The page for how it stands with the run, unless what is to be picked is asked for.
    fn show_run(&mut self, run: &mut Run) {
        // Whoever comes back to it has read how the last one ended.
        run.ended = None;
        self.run_mech = run.on.map_or(run.mech, |on| on.mech);
        self.set_out(run.on.map_or_else(|| Run::fresh(self.level), |on| on.next()));
        self.open(if run.on.is_some() { Page::RunOn } else { Page::Run });
    }

    /// Straight from a fight of a run to what comes of it.
    fn after_a_fight(&mut self, run: &mut Run) {
        let Some(ended) = run.ended else {
            self.show_run(run);
            self.offer(run);
            return;
        };
        self.run_mech = ended.mech;
        self.set_out(run.on.map_or(ended.stage, |on| on.next()));
        self.open(Page::RunOver { whole: ended.won });
    }

    /// The page with what there is to take along, if anything is to be picked.
    fn offer(&mut self, run: &Run) {
        let count = run.offers().len();
        if count > 0 {
            self.open(Page::Offers(count as u8));
        }
    }

    /// This fight of a run is the one that the way leads to.
    fn set_out(&mut self, stage: RunStage) {
        let place = stage.place();
        if self.place != place {
            (self.place, self.picked, self.there) = (place, 0.0, 0);
        }
        self.fight = Fight::Run(stage);
    }

    /// On with the run from any of its pages: to what is to be picked, or right into the next fight.
    fn run(&mut self, run: &mut Run) {
        if run.on.is_none()
            && let Some(stage) = self.fight.run()
        {
            let stage = RunStage { level: self.level, ..stage };
            run.begin(stage, self.run_mech);
            self.set_out(stage);
        }
        if run.offers().is_empty() {
            self.darken(Then::Launch);
        } else {
            self.offer(run);
            self.cues.push(Sound::Pick);
        }
    }

    fn turn_page(&mut self, page: Page) {
        self.open(page);
        self.cues.push(Sound::Pick);
    }

    fn back(&mut self) {
        match self.page {
            Some(Page::Host | Page::Join) => {
                let row = if self.page == Some(Page::Host) { Row::Host } else { Row::Join };
                self.calls = None;
                self.before_launch(row);
                self.cues.push(Sound::Back);
            }
            Some(
                Page::FreePlay
                | Page::Online
                | Page::Mission
                | Page::Settings
                | Page::Replays(_)
                | Page::Run
                | Page::RunOn
                | Page::Offers(_)
                | Page::RunOver { .. },
            ) => {
                self.online = false;
                // What is picked in the middle of a fight is that fight.
                if self.home == Page::Title {
                    self.put_back();
                }
                self.open(self.home);
                self.cues.push(Sound::Back);
            }
            Some(Page::Mechs) => {
                self.before_launch(Row::YourMech);
                self.cues.push(Sound::Back);
            }
            Some(Page::Places) => {
                let (place, fight) = self.was;
                self.pick_place(place);
                self.fight = fight;
                self.before_launch(Row::Place);
                self.cues.push(Sound::Back);
            }
            Some(Page::Options) => {
                self.before_launch(Row::Options);
                self.cues.push(Sound::Back);
            }
            Some(Page::Keys | Page::Pad(_)) => {
                self.open(Page::Settings);
                self.row = settings::ALL.len();
                self.cues.push(Sound::Back);
            }
            Some(Page::Pause | Page::Replay) => self.darken(Then::Play),
            Some(Page::Flown | Page::Won) => self.darken(Then::Title),
            _ => {}
        }
    }
}

/// Notices what happens around the menu: a pause, the editor closing, a place being ready.
fn watch(
    time: Res<Time<Real>>,
    hands: Hands,
    bindings: Res<Bindings>,
    look: Res<Look>,
    loading: Res<Loading>,
    designs: Res<Designs>,
    record: Res<Record>,
    mut campaign: ResMut<Campaign>,
    mut editor: ResMut<Editor>,
    mut controls: ResMut<Controls>,
    mut sim: ResMut<Sim>,
    mut menu: ResMut<Menu>,
) {
    let menu = menu.bypass_change_detection();
    menu.pad = controls.pad;
    let seconds = time.delta_secs().min(0.1);
    menu.opened += seconds;
    menu.picked += seconds;
    let there = loading.ready && look.shown == look.wanted && sim.place() == menu.place && sim.is_read();
    menu.there = if there { menu.there.saturating_add(1) } else { 0 };
    menu.seen |= menu.is_live();
    controls.idle = menu.home == Page::Title && menu.page.is_some_and(|page| page != Page::Starting);

    if editor.is_open() {
        menu.editing = true;
        return;
    }
    if std::mem::take(&mut menu.editing) {
        // The view is somewhere else at once.
        (menu.veil, menu.opened) = (1.0, 0.0);
        let fights = editor.bypass_change_detection().take_fight();
        // Whoever has built something wants to fly it.
        if menu.built.take().is_some_and(|built| fights || built != designs.chosen[0]) && !menu.may_rebuild() {
            menu.fly(campaign::mechs().len(), &mut campaign);
            menu.picked_for_launch();
        }
        if fights {
            // A duel with somebody else begins when they are there.
            if menu.home == Page::Title && !menu.online {
                menu.go(&campaign);
            } else if menu.home == Page::Title {
                menu.cues.push(Sound::Pick);
            } else {
                menu.darken(Then::Play);
            }
        }
    }
    if menu.then.is_some() {
        return;
    }
    match menu.page {
        // What came of a fight of a run is on a page of its own.
        None if !controls.playing && survival::is_seen(&sim) => menu.then = Some(Then::RunOn),
        None if survival::is_seen(&sim) => controls.end = true,
        None if !controls.playing && sim.is_replay() => {
            (menu.home, menu.left_at) = (Page::Replay, 0);
            menu.open(Page::Replay);
            menu.cues.push(Sound::Back);
        }
        None if sim.is_replay() => {}
        Some(Page::Starting) if sim.is_read() && sim.plays.as_ref().is_some_and(|plays| !plays.is_worth_it()) => {
            menu.then = Some(Then::Out);
        }
        None if !controls.playing => {
            let flown = sim.lesson().is_some_and(Lesson::is_over);
            menu.flown |= flown;
            // Not before there was time to see how it ended.
            let seen = sim.world.mission.is_none() || mission::told(&sim);
            menu.won = campaign.just_won().filter(|won| seen && won.fight == sim.fight()).cloned();
            let won_all =
                campaign.is_over() && menu.won.as_ref().is_some_and(|won| won.first && matches!(won.fight, Fight::Mission(_)));
            if won_all {
                menu.level = Level::Hard;
            }
            menu.home = match &menu.won {
                _ if flown => Page::Flown,
                Some(_) => Page::Won,
                None => Page::Pause,
            };
            // Whoever has just won the last of them is through, and flies on only if they want to.
            menu.left_at = if won_all { menu.home.rows(menu.fight, menu.flown).len() - 1 } else { 0 };
            menu.open(menu.home);
            menu.cues.push(if menu.home == Page::Pause { Sound::Back } else { Sound::Go });
        }
        // `controls` lets go of the mouse first.
        None if sim.lesson().is_some_and(Lesson::is_over) => controls.end = true,
        // A mission says how it ended first.
        None if sim.world.mission.is_none() && campaign.just_won().is_some_and(|won| won.fight == sim.fight()) => {
            controls.end = true;
        }
        None if hands.does(&bindings, Act::NextPlace) && sim.lesson().is_some() => {
            sim.skip_move();
            menu.cues.push(Sound::Nudge);
        }
        None if hands.does(&bindings, Act::NextPlace) && sim.fight().place().is_none() && sim.far.is_none() => {
            // On to the next that the same fight fits.
            let mut places = Place::ALL.into_iter().cycle().skip(sim.place().index() + 1).take(Place::ALL.len());
            let next = places.find(|place| sim.fight().fits(*place)).unwrap_or(sim.place());
            menu.launch(next, sim.fight());
        }
        Some(Page::Starting) if menu.landed => {
            // Straight into it: whatever is still bright covers the change.
            (menu.landed, menu.flying, menu.veil) = (false, false, 0.0);
            sim.set_level(menu.level);
            sim.set_target(menu.target);
            sim.fly_in();
            menu.play(&mut controls);
        }
        Some(Page::Starting) if menu.is_live() && !(menu.takes_off() && look.wanted == Style::Art) => {
            menu.then = Some(Then::Play);
        }
        Some(page) if page != Page::Starting && menu.home == Page::Title && menu.picked > SETTLE && sim.place() != menu.place => {
            // The guns of a mission are a part of what there is to see. Whoever is hunted is not.
            let fight = if let Fight::Mission(_) = menu.fight { menu.fight } else { Fight::Roam };
            *sim = menu.begins(fight, &sim, &designs, &record);
        }
        _ => {}
    }
}

/// The screen goes dark, something changes, and it comes back.
fn pass(
    time: Res<Time<Real>>,
    mut designs: ResMut<Designs>,
    record: Res<Record>,
    campaign: Res<Campaign>,
    (recorder, shelf, mut run): (Res<Recorder>, Res<Shelf>, ResMut<Run>),
    mut menu: ResMut<Menu>,
    mut editor: ResMut<Editor>,
    mut sim: ResMut<Sim>,
    mut controls: ResMut<Controls>,
    mut leapt: MessageWriter<Leapt>,
    mut exit: MessageWriter<AppExit>,
) {
    let menu = menu.bypass_change_detection();
    let seconds = time.delta_secs().min(0.1);
    let Some(then) = menu.then else {
        // It stays dark until the flight can be seen, unless that takes too long.
        if menu.is_bound() && !menu.flying && menu.opened < 1.0 && menu.veil == 1.0 {
            return;
        }
        menu.veil = (menu.veil - seconds / LIGHTEN).max(0.0);
        return;
    };
    menu.veil += seconds / DARKEN;
    if menu.veil < 1.0 {
        return;
    }
    (menu.veil, menu.then) = (1.0, None);
    match then {
        Then::Launch => {
            let there = menu.is_live();
            *sim = menu.begins(menu.fight, &sim, &designs, &record);
            (controls.yaw, controls.pitch, controls.away) = (0.0, 0.0, false);
            if there && !menu.flies {
                menu.play(&mut controls);
            } else {
                let there = if there { menu.there } else { 0 };
                (menu.page, menu.opened, menu.there) = (Some(Page::Starting), 0.0, there);
                (menu.flying, menu.landed) = (false, false);
            }
        }
        Then::Play => {
            sim.set_level(menu.level);
            sim.set_target(menu.target);
            menu.play(&mut controls);
        }
        Then::Restart => {
            sim.set_level(menu.level);
            sim.set_target(menu.target);
            sim.restart();
            (controls.yaw, controls.pitch, controls.away) = (0.0, 0.0, false);
            menu.play(&mut controls);
        }
        Then::Hangar => {
            menu.built = Some(designs.chosen[0].clone());
            editor.bypass_change_detection().ask();
        }
        Then::Mechs => {
            // A mission that was started right away.
            if menu.fight.place().is_some() && menu.aside.is_none() {
                menu.aside = Some(menu.picked());
            }
            controls.away = false;
            (menu.home, menu.page, menu.left_at) = (Page::Title, None, 0);
            menu.show_mechs(&campaign);
            *sim =
                menu.begins(if let Fight::Mission(_) = menu.fight { menu.fight } else { Fight::Roam }, &sim, &designs, &record);
        }
        Then::RunOn => {
            // One that was started right away.
            menu.aside = menu.aside.or_else(|| Some(menu.picked()));
            controls.away = false;
            (menu.home, menu.page, menu.left_at) = (Page::Title, None, 0);
            menu.after_a_fight(&mut run);
            *sim = menu.begins(Fight::Roam, &sim, &designs, &record);
        }
        Then::Title | Then::Next => {
            menu.place = sim.place();
            menu.put_back();
            controls.away = false;
            (menu.home, menu.page, menu.left_at) = (Page::Title, None, 0);
            menu.open(Page::Title);
            menu.online = std::mem::take(&mut menu.again);
            if menu.online {
                menu.row = menu.rows().iter().position(|row| *row == Row::Online).unwrap_or(0);
                let call = menu.calls.take().unwrap_or(Call::Host);
                // A guest has to say so, or the host could never do anything else.
                let stays = call == Call::Host || controls.watched;
                menu.meet_somebody(call);
                menu.calls = menu.calls.take().filter(|_| stays);
            } else {
                menu.calls = None;
            }
            let fight = match (then, campaign.next().or(menu.won.as_ref().map(|won| won.fight))) {
                (Then::Next, Some(next)) => {
                    menu.brief(next);
                    if let Fight::Mission(_) = next { next } else { Fight::Roam }
                }
                _ => Fight::Roam,
            };
            *sim = menu.begins(fight, &sim, &designs, &record);
        }
        Then::Watch => {
            let Some(tape) = &menu.film else { return };
            let Some(replay) = Sim::watching_again(tape.clone(), sim.own_tuning()) else {
                menu.film = None;
                menu.refuse(replay::OTHER.into());
                return;
            };
            let (place, fight) = (tape.start.place, tape.start.fight);
            designs.film = Some(tape.looks.clone());
            let sim = std::mem::replace(&mut *sim, replay);
            if menu.home == Page::Title {
                menu.aside = Some(menu.picked());
            } else {
                menu.on_hold = Some(Box::new(OnHold { sim, home: menu.home }));
            }
            (menu.place, menu.fight) = (place, fight);
            (menu.page, menu.opened, menu.there) = (Some(Page::Starting), 0.0, 0);
            (menu.flying, menu.landed) = (false, false);
        }
        Then::Out => {
            let bad = sim.plays.as_ref().is_some_and(|plays| plays.is_read() && !plays.is_worth_it());
            let own = sim.own_tuning();
            (designs.film, menu.film, menu.page) = (None, None, None);
            controls.away = false;
            match menu.on_hold.take() {
                Some(held) => {
                    // What was broken in it by now is broken in the replay as well, or will be.
                    let now = held.sim.world.tick;
                    leapt.write(sim.plays.as_ref().map(|plays| plays.past(now)).unwrap_or_default());
                    *sim = held.sim;
                    sim.take_rules(own);
                    let (yaw, pitch) = (sim.player().aim_yaw, sim.player().aim_pitch);
                    controls.flown(Input { yaw, pitch, ..default() });
                    menu.home = held.home;
                    menu.open(held.home);
                }
                None => {
                    menu.put_back();
                    (menu.home, menu.left_at) = (Page::Title, 0);
                    let count = films(&recorder, &shelf).count();
                    menu.open(Page::Replays(count as u8));
                    *sim = menu.begins(Fight::Roam, &sim, &designs, &record);
                }
            }
            if bad {
                menu.said = replay::OTHER.into();
            }
        }
        Then::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

/// Waits for the key that is to do something from now on.
fn ask(hands: Hands, time: Res<Time<Real>>, mut menu: ResMut<Menu>, mut knobs: Knobs) {
    let menu = menu.bypass_change_detection();
    menu.busy = menu.asking || menu.typing;
    if !menu.asking {
        return;
    }
    // An arrow that is picked doesn't move on as well while it is still down.
    let seconds = time.delta_secs();
    hands.down(&mut menu.held[0], seconds);
    hands.across(&mut menu.held[1], seconds);
    if hands.tapped(&[KeyCode::Escape], &[GamepadButton::East, GamepadButton::Start]) {
        menu.asking = false;
        menu.cues.push(Sound::Back);
        return;
    }
    let mut pressed =
        hands.keys.get_just_pressed().map(|key| Key::Board(*key)).chain(hands.mouse.get_just_pressed().map(|on| Key::Mouse(*on)));
    if let Some(key) = pressed.next() {
        menu.asking = false;
        menu.take_key(key, &mut knobs.bindings);
    }
}

/// Takes what is typed into a row, letter by letter, or out of the clipboard.
fn type_in(
    hands: Hands,
    time: Res<Time<Real>>,
    mut typed: MessageReader<KeyboardInput>,
    clipboard: Option<ResMut<Clipboard>>,
    mut menu: ResMut<Menu>,
) {
    let menu = menu.bypass_change_detection();
    if !menu.typing {
        typed.clear();
        return;
    }
    // What is held down by now has done what it does.
    let seconds = time.delta_secs();
    hands.down(&mut menu.held[0], seconds);
    hands.across(&mut menu.held[1], seconds);
    if hands.mouse.get_just_pressed().len() > 0 {
        // It is for whatever is under the mouse.
        (menu.typing, menu.busy) = (false, false);
        typed.clear();
        return;
    }
    let command = [KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::SuperLeft, KeyCode::SuperRight];
    let command = hands.keys.any_pressed(command);
    let mut pastes = false;
    for key in typed.read().filter(|key| key.state.is_pressed()) {
        match (&key.logical_key, &key.text) {
            (Typed::Backspace, _) => {
                menu.calls = None;
                menu.text().0.pop();
            }
            (Typed::Character(letter), _) if command => pastes |= letter.eq_ignore_ascii_case("v"),
            (_, Some(text)) if !command => menu.type_text(text),
            _ => {}
        }
    }
    if pastes && let Some(Ok(text)) = clipboard.and_then(|mut clipboard| clipboard.fetch_text().poll_result()) {
        menu.paste(&text);
    }
    let on_join = menu.page == Some(Page::Join);
    let step = i32::from(hands.tapped(&[KeyCode::ArrowDown, KeyCode::Tab], &[GamepadButton::DPadDown]))
        - i32::from(hands.tapped(&[KeyCode::ArrowUp], &[GamepadButton::DPadUp]));
    if hands.tapped(&[KeyCode::Enter, KeyCode::NumpadEnter], &[GamepadButton::South]) {
        menu.typing = false;
        if on_join && menu.calls.is_none() && !menu.joins.is_empty() {
            menu.knock();
        } else {
            menu.cues.push(Sound::Pick);
        }
    } else if hands.tapped(&[KeyCode::Escape], &[GamepadButton::East]) {
        menu.typing = false;
        if on_join {
            menu.back();
        } else {
            menu.cues.push(Sound::Back);
        }
    } else if step != 0 {
        menu.typing = false;
        menu.step(step);
    }
}

/// The mouse on the rows.
fn point(
    hands: Hands,
    presses: Query<(&Press, &ComputedNode, &UiGlobalTransform, Option<&CalculatedClip>)>,
    mut menu: ResMut<Menu>,
    mut knobs: Knobs,
) {
    let menu = menu.bypass_change_detection();
    let at = knobs.cursor();
    let moved = at != menu.cursor && menu.cursor.is_some();
    menu.cursor = at;
    if menu.busy {
        return;
    }
    let clicked = hands.mouse.just_pressed(MouseButton::Left);
    menu.by_keys &= !(moved || clicked);
    menu.mouse_sleeps |= clicked;
    let owed = Pointing { moved: menu.owed.moved || moved, clicked: menu.owed.clicked || clicked };
    if !(owed.moved || owed.clicked) {
        return;
    }
    // What was just put on the screen only has its place in the next frame.
    if presses.iter().any(|(_, node, ..)| node.is_empty()) {
        menu.owed = owed;
        return;
    }
    menu.owed = Pointing::default();
    let Some(at) = at else { return };
    // An arrow or a bar lies on top of its row.
    let under = presses
        .iter()
        .filter(|(_, node, place, clip)| node.contains_point(**place, at) && clip.is_none_or(|clip| clip.contains_point(at)));
    let on = under.max_by_key(|(press, ..)| !matches!(press, Press::Row(_)));
    let Some((press, node, place, _)) = on else { return };
    match *press {
        Press::Row(row) => {
            menu.go_to(row);
            if owed.clicked {
                menu.pick(row, &mut knobs);
            }
        }
        Press::Choice(row, choice) => {
            menu.go_to(row);
            if owed.clicked {
                match menu.rows().get(row) {
                    Some(Row::Key(_)) => {
                        menu.slot = choice;
                        menu.pick(row, &mut knobs);
                    }
                    Some(Row::Place) => {
                        menu.pick_place(Place::ALL[choice]);
                        menu.pick(row, &mut knobs);
                    }
                    Some(Row::Mission) => menu.pick_mission(campaign::numbered(choice)),
                    _ => {}
                }
            }
        }
        Press::Turn(row, steps) => {
            menu.go_to(row);
            if owed.clicked {
                menu.turn(row, steps, &mut knobs);
            }
        }
        Press::Bar(row) => {
            menu.go_to(row);
            if let (true, Some(Row::Setting(which)), Some(spot)) =
                (owed.clicked, menu.rows().get(row), node.normalize_point(*place, at))
            {
                knobs.set(settings::ALL[*which].0, spot.x + 0.5);
                menu.cues.push(Sound::Nudge);
            }
        }
    }
}

/// The keys and the pad.
fn steer(hands: Hands, time: Res<Time<Real>>, mut menu: ResMut<Menu>, mut knobs: Knobs) {
    let menu = menu.bypass_change_detection();
    if menu.then.is_some() || menu.rows().is_empty() || menu.is_asking() {
        return;
    }
    let seconds = time.delta_secs();
    let down = hands.down(&mut menu.held[0], seconds);
    if down != 0 {
        menu.step(down);
    }
    let across = hands.across(&mut menu.held[1], seconds);
    if across != 0 {
        menu.turn(menu.row, across, &mut knobs);
    }
    if down != 0 || across != 0 {
        (menu.by_keys, menu.mouse_sleeps) = (true, true);
    }
    if hands.tapped(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space], &[GamepadButton::South]) {
        menu.pick(menu.row, &mut knobs);
    } else if hands.tapped(&[KeyCode::Escape, KeyCode::Backspace], &[GamepadButton::East]) {
        menu.back();
    } else if menu.page == Some(Page::Keys) {
        if let (Some(Row::Key(which)), true) = (menu.rows().get(menu.row), hands.tapped(&[KeyCode::Delete], &[])) {
            knobs.bindings.clear(Act::all().nth(*which).expect("a row for each"), menu.slot);
            menu.cues.push(Sound::Nudge);
        }
    } else if matches!(menu.page, Some(Page::Replays(_))) && hands.tapped(&[KeyCode::Delete], &[GamepadButton::West]) {
        menu.remove_film(&mut knobs);
    } else if hands.tapped(&[KeyCode::Tab], &[GamepadButton::North]) && !menu.keeps_its_mech() {
        menu.other_mech(&knobs.campaign);
    } else if hands.tapped(&[], &[GamepadButton::Start]) {
        match menu.page {
            Some(Page::Title) => menu.turn_page(Page::FreePlay),
            Some(Page::FreePlay | Page::Places | Page::Options | Page::Mission) => menu.go(&knobs.campaign),
            Some(Page::Run | Page::RunOn) => menu.run(&mut knobs.run),
            Some(Page::Flown | Page::Won) => menu.darken(Then::Next),
            _ if matches!(menu.home, Page::Pause | Page::Replay) => menu.darken(Then::Play),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Style;
    use crate::resolution::Resolution;
    use crate::view_tuning::ViewTuning;
    use GamepadButton::{DPadDown, DPadLeft, DPadRight, DPadUp, East, North, South, Start};
    use bevy::ecs::system::RunSystemOnce;
    use bevy::time::TimeUpdateStrategy;
    use mech_sim::{MissionKind, Offer, Outcome};
    use std::time::Duration;

    /// The menu without a window or anything drawn, played with a pad.
    struct Play {
        app: App,
        pad: Entity,
    }

    impl Play {
        fn new() -> Self {
            let mut app = App::new();
            app.add_plugins(bevy::time::TimePlugin)
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)))
                .insert_resource(Menu { page: Some(Page::Title), home: Page::Title, ..default() })
                .insert_resource(Designs::named(&[None, None]))
                .insert_resource(Sim::new(default(), Fight::Roam, default(), &[default()]))
                .insert_resource(Look { wanted: Style::Plain, shown: Style::Plain })
                .init_resource::<Loading>()
                .init_resource::<Record>()
                .init_resource::<Campaign>()
                .init_resource::<Run>()
                .init_resource::<Editor>()
                .init_resource::<Controls>()
                .init_resource::<ViewTuning>()
                .init_resource::<Bindings>()
                .init_resource::<Resolution>()
                .init_resource::<crate::graphics::Graphics>()
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<ButtonInput<MouseButton>>()
                .init_resource::<Recorder>()
                .init_resource::<Shelf>()
                .init_resource::<replay::booth::Booth>()
                .add_message::<replay::Leapt>()
                .add_message::<KeyboardInput>()
                .add_systems(Update, (systems(), begin).chain());
            let pad = app.world_mut().spawn(Gamepad::default()).id();
            app.world_mut().resource_mut::<Loading>().ready = true;
            let mut play = Self { app, pad };
            play.wait(5);
            play
        }

        fn wait(&mut self, frames: u32) {
            (0..frames).for_each(|_| self.app.update());
        }

        /// Presses a button, lets go of it, and waits for the screen to have been dark and come back.
        fn tap(&mut self, button: GamepadButton) {
            for press in [true, false] {
                let mut pad = self.app.world_mut().get_mut::<Gamepad>(self.pad).unwrap();
                let buttons = pad.digital_mut();
                buttons.clear();
                if press {
                    buttons.press(button)
                } else {
                    buttons.release(button)
                }
                self.app.update();
            }
            self.app.world_mut().get_mut::<Gamepad>(self.pad).unwrap().digital_mut().clear();
            self.wait(12);
        }

        fn taps<const N: usize>(&mut self, buttons: [GamepadButton; N]) {
            buttons.into_iter().for_each(|button| self.tap(button));
        }

        fn menu(&self) -> &Menu {
            self.app.world().resource()
        }

        fn row(&self) -> Row {
            self.menu().rows()[self.menu().row]
        }

        /// From the way into a fight to the page with its options.
        fn open_options(&mut self) {
            self.taps([DPadUp, South]);
            assert_eq!(self.menu().page, Some(Page::Options));
        }

        fn sim(&self) -> &Sim {
            self.app.world().resource()
        }

        fn controls(&mut self) -> Mut<'_, Controls> {
            self.app.world_mut().resource_mut()
        }

        fn is_on(&mut self) -> bool {
            self.controls().playing && !self.menu().is_open()
        }
    }

    /// Ends this fight of a run, and waits until the player has seen that.
    fn end_the_fight(play: &mut Play, outcome: Outcome) {
        let mut sim = play.app.world_mut().resource_mut::<Sim>();
        let still = vec![Input::default(); sim.world.mechs.len()];
        sim.world.step(&still);
        sim.world.end_the_fight(outcome);
        (0..survival::SEEN + 10).for_each(|_| sim.world.step(&still));
        play.app.world_mut().run_system_once(survival::judge).unwrap();
        play.wait(12);
    }

    fn run_of(play: &Play) -> &Run {
        play.app.world().resource()
    }

    #[test]
    fn a_run_leads_from_fight_to_fight_with_a_pick_in_between_until_somebody_goes_down() {
        let mut play = Play::new();
        play.app.world_mut().resource_mut::<Menu>().place = Place::Shipfall;
        play.taps([DPadDown, South]);
        assert_eq!((play.menu().page, play.row()), (Some(Page::Run), Row::Go));
        // In another mech and on another level than free play.
        play.taps([DPadDown, South, DPadDown, South]);
        assert_eq!((play.menu().page, play.row(), play.menu().run_mech, play.menu().mech), (Some(Page::Run), Row::Go, 1, 0));
        play.taps([DPadUp, DPadRight, DPadUp, DPadUp]);
        let first = play.menu().fight.run().unwrap();
        assert!(play.sim().place() == first.place() && run_of(&play).on.is_none(), "it is there to look at");
        play.tap(South);
        assert!(play.is_on() && play.sim().level() == Level::Hard);
        let stage = play.sim().fight().run().unwrap();
        assert_eq!((stage.seed, stage.number, stage.level, stage.place()), (first.seed, 0, Level::Hard, first.place()));
        assert_eq!(play.sim().player().loadout, campaign::mechs()[1].design.loadout);

        // A pause keeps it, and there is no way to begin the same fight again.
        play.controls().playing = false;
        play.wait(2);
        assert_eq!(play.menu().page, Some(Page::Pause));
        assert_eq!(play.menu().rows(), [Row::Resume, Row::Settings, Row::Leave]);
        play.tap(South);
        assert!(play.is_on());

        end_the_fight(&mut play, Outcome::Won);
        assert!(matches!(play.menu().page, Some(Page::Offers(4))), "{:?}", play.menu().page);
        let next = play.menu().fight.run().unwrap();
        assert_eq!((next.number, play.sim().place(), play.sim().alone()), (1, next.place(), true));
        play.taps([DPadRight, DPadRight, DPadLeft]);
        assert_eq!(play.row(), Row::Offer(1));
        let offer = run_of(&play).offers()[1];
        play.tap(South);
        assert!(play.is_on());
        let stage = play.sim().fight().run().unwrap();
        assert!(stage.number == 1 && matches!(offer, Offer::Upgrade(new) if stage.carried.upgrades.has(new)), "{offer:?}");

        // Out of the next one, and back into it from the title.
        play.controls().playing = false;
        play.wait(2);
        play.taps([DPadUp, South]);
        assert_eq!((play.menu().page, play.menu().picked()), (Some(Page::Title), (Place::Shipfall, Fight::Duel)));
        play.taps([DPadDown, South]);
        assert_eq!((play.menu().page, play.row()), (Some(Page::RunOn), Row::Go));
        play.tap(South);
        assert!(play.is_on() && play.sim().fight() == Fight::Run(stage));

        end_the_fight(&mut play, Outcome::Lost);
        assert_eq!((play.menu().page, play.row()), (Some(Page::RunOver { whole: false }), Row::NewRun));
        assert!(run_of(&play).on.is_none() && run_of(&play).best(Level::Hard) == 1);
        play.tap(South);
        assert_eq!((play.menu().page, play.menu().run_mech), (Some(Page::Run), 1));
        play.tap(East);
        assert_eq!((play.menu().page, play.menu().picked()), (Some(Page::Title), (Place::Shipfall, Fight::Duel)));
    }

    #[test]
    fn a_run_is_only_given_up_if_that_is_asked_for_twice_and_goes_on_after_its_end() {
        let mut play = Play::new();
        let last = RunStage { number: mech_sim::LAP - 1, ..RunStage::first(3, Level::Easy) };
        play.app.world_mut().resource_mut::<Run>().begin(last, 2);
        play.taps([DPadDown, South, South]);
        assert!(play.is_on() && play.sim().ace().is_some());
        end_the_fight(&mut play, Outcome::Won);
        assert_eq!((play.menu().page, play.row()), (Some(Page::RunOver { whole: true }), Row::Go));
        assert_eq!(run_of(&play).best(Level::Easy), mech_sim::LAP);
        // Right after a rival there is another mech to be had.
        play.tap(South);
        assert!(matches!(play.menu().page, Some(Page::Offers(4))));
        play.taps([DPadLeft, DPadRight, DPadRight, DPadRight, South]);
        assert!(play.is_on() && play.menu().run_mech != 2);
        assert_eq!(play.sim().player().loadout, campaign::mechs()[play.menu().run_mech].design.loadout);

        play.controls().playing = false;
        play.wait(2);
        play.taps([DPadUp, South, DPadDown, South, DPadDown, South]);
        assert!(play.menu().page == Some(Page::RunOn) && run_of(&play).on.is_some() && !play.menu().said.is_empty());
        play.tap(South);
        assert!(play.menu().page == Some(Page::Run) && run_of(&play).on.is_none());
    }

    /// What `controls` does once the menu has let go.
    fn begin(mut controls: ResMut<Controls>) {
        if std::mem::take(&mut controls.begin) {
            controls.playing = true;
        }
        if std::mem::take(&mut controls.end) {
            controls.playing = false;
        }
    }

    #[test]
    fn two_presses_lead_into_a_fight() {
        let mut play = Play::new();
        play.app.world_mut().resource_mut::<Menu>().go_to(2);
        play.tap(South);
        assert_eq!((play.menu().page, play.row()), (Some(Page::FreePlay), Row::Go));
        play.tap(South);
        assert!(play.is_on() && play.sim().fight() == Fight::Duel);

        let mut play = Play::new();
        play.taps([South, South]);
        assert!(play.is_on() && play.sim().fight() == campaign::numbered(0));
    }

    #[test]
    fn a_place_and_no_enemy_are_picked_and_started() {
        let mut play = Play::new();
        assert!(play.controls().idle && play.sim().alone());
        play.taps([Start, DPadDown, DPadRight]);
        assert_eq!((play.menu().page, play.menu().place), (Some(Page::FreePlay), Place::Shipfall));
        assert_eq!(play.sim().place(), Place::Shipfall, "it is there to look at");
        // Down to the fight, and past the battle and the practice range to none.
        play.taps([DPadDown, DPadRight]);
        assert_eq!((play.row(), play.menu().fight), (Row::Fight, Fight::BATTLE));
        play.taps([DPadRight, DPadRight]);
        assert_eq!((play.row(), play.menu().fight), (Row::Fight, Fight::Roam));
        assert!(!play.menu().rows().contains(&Row::Options), "with nobody there is nothing else to pick");
        play.taps([DPadUp, DPadUp]);
        assert_eq!(play.row(), Row::Go);
        // Nothing starts before there is something to see.
        play.app.world_mut().resource_mut::<Loading>().ready = false;
        play.wait(2);
        play.tap(South);
        assert_eq!(play.menu().page, Some(Page::Starting));
        assert!(!play.controls().playing && !play.controls().idle);
        play.app.world_mut().resource_mut::<Loading>().ready = true;
        play.wait(12);
        assert!(play.is_on() && play.sim().alone() && play.sim().place() == Place::Shipfall);
    }

    #[test]
    fn a_place_is_picked_among_the_pictures_of_all_or_left_as_it_was() {
        let mut play = Play::new();
        // Not every place holds a battle.
        play.taps([Start, DPadDown, DPadDown, DPadRight, DPadUp, South]);
        assert_eq!((play.menu().page, play.menu().fight), (Some(Page::Places), Fight::BATTLE));
        play.taps([DPadLeft; Place::ALL.len() - 1]);
        assert_ne!(play.menu().place, Place::default());
        play.tap(East);
        assert_eq!((play.menu().page, play.row()), (Some(Page::FreePlay), Row::Place));
        assert_eq!((play.menu().place, play.menu().fight), (Place::default(), Fight::BATTLE), "only looked at");
        play.taps([South, DPadRight, South]);
        assert_eq!((play.menu().page, play.row(), play.menu().place), (Some(Page::FreePlay), Row::Go, Place::ALL[1]));
    }

    #[test]
    fn a_flight_shows_the_way_there_and_ends_in_the_fight_but_a_restart_has_none() {
        let mut play = Play::new();
        play.app.world_mut().resource_mut::<Look>().wanted = Style::Art;
        play.app.world_mut().resource_mut::<Look>().shown = Style::Art;
        play.app.world_mut().resource_mut::<Menu>().flies = true;
        play.taps([Start, Start]);
        // The place was behind the menu all along, and still there is a way to it.
        assert!(play.menu().is_live() && play.menu().is_bound() && !play.is_on());
        assert_eq!(play.menu().page, Some(Page::Starting));
        assert!(!play.controls().playing && !play.controls().idle, "nothing happens there yet");
        play.app.world_mut().resource_mut::<Menu>().flying = true;
        play.wait(30);
        assert!(play.menu().is_bound() && !play.menu().is_waiting());
        play.app.world_mut().resource_mut::<Menu>().landed = true;
        play.wait(1);
        assert!(play.is_on() && !play.menu().is_bound() && play.menu().veil == 0.0);
        assert!(!play.sim().player().grounded, "the player comes down into it");

        play.controls().playing = false;
        play.wait(1);
        play.app.world_mut().resource_mut::<Menu>().darken(Then::Restart);
        play.wait(12);
        assert!(play.is_on() && play.sim().player().grounded, "it begins at once, on its feet");
    }

    #[test]
    fn the_arrows_go_through_every_place_in_order() {
        let mut play = Play::new();
        play.taps([Start, DPadDown]);
        for place in Place::ALL.into_iter().skip(1).chain([Place::ALL[0]]) {
            play.tap(DPadRight);
            assert_eq!(play.menu().place, place);
        }
        play.tap(DPadLeft);
        assert_eq!(Some(&play.menu().place), Place::ALL.last());
    }

    #[test]
    fn n_goes_on_to_every_place_that_the_fight_fits() {
        for fight in Fight::ALL {
            let mut play = Play::new();
            play.app.world_mut().resource_mut::<Menu>().fight = fight;
            play.taps([Start, Start]);
            let fitting: Vec<Place> = Place::ALL.into_iter().filter(|place| fight.fits(*place)).collect();
            assert_eq!((play.sim().place(), play.is_on()), (fitting[0], true));
            for place in fitting.iter().skip(1).chain([&fitting[0]]) {
                let keys = |play: &mut Play, down: bool| {
                    let mut keys = play.app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                    keys.clear();
                    if down { keys.press(KeyCode::KeyN) } else { keys.release(KeyCode::KeyN) }
                };
                keys(&mut play, true);
                play.wait(1);
                keys(&mut play, false);
                play.wait(15);
                assert_eq!((play.sim().place(), play.sim().fight(), play.is_on()), (*place, fight, true));
            }
        }
    }

    #[test]
    fn a_fight_has_two_mechs_and_a_pause_leads_back_to_it_and_out_of_it() {
        let mut play = Play::new();
        play.taps([Start, Start]);
        assert!(play.is_on() && !play.sim().alone());

        play.controls().playing = false;
        play.wait(1);
        assert_eq!((play.menu().page, play.row()), (Some(Page::Pause), Row::Resume));
        assert!(!play.controls().idle, "the fight stands still");
        play.tap(East);
        assert!(play.is_on());

        play.controls().playing = false;
        play.wait(1);
        play.tap(DPadUp);
        assert_eq!(play.row(), Row::Leave);
        play.tap(South);
        assert_eq!(play.menu().page, Some(Page::Title));
        assert!(play.sim().alone() && play.controls().idle);
    }

    #[test]
    fn the_bots_level_is_picked_before_a_duel_and_changed_in_the_middle_of_it() {
        let mut play = Play::new();
        play.tap(Start);
        play.open_options();
        assert_eq!((play.row(), play.menu().rival), (Row::Rival, None));
        play.tap(DPadLeft);
        assert_eq!(play.menu().rival, RIVALS[RIVALS.len() - 1]);
        play.taps([DPadRight, DPadDown]);
        assert_eq!((play.row(), play.menu().rival, play.menu().level), (Row::Level, None, Level::Normal));
        play.taps([South, South]);
        assert_eq!(play.menu().level, Level::Easy, "round from hard");
        play.tap(East);
        assert_eq!((play.menu().page, play.row()), (Some(Page::FreePlay), Row::Options), "back where it was opened");
        play.tap(Start);
        assert!(play.is_on() && play.sim().world.level(1) == Level::Easy);

        play.controls().playing = false;
        play.wait(1);
        play.app.world_mut().resource_mut::<Sim>().world.mechs[1].kills = 3;
        play.taps([DPadDown, DPadRight, DPadRight, East]);
        assert!(play.is_on() && play.sim().world.level(1) == Level::Hard);
        assert_eq!(play.sim().world.mechs[1].kills, 3, "the same fight goes on");
        assert_eq!(play.sim().world.level(0), Level::Hard);
    }

    #[test]
    fn a_battle_has_a_level_too() {
        let mut play = Play::new();
        play.taps([Start, DPadDown, DPadDown, DPadRight, DPadUp, DPadUp]);
        assert_eq!((play.row(), play.menu().fight), (Row::Go, Fight::BATTLE));
        play.open_options();
        play.taps([DPadDown, DPadDown]);
        assert_eq!((play.row(), play.menu().level), (Row::Level, Level::Normal));
        play.taps([South, South]);
        assert_eq!((play.row(), play.menu().level), (Row::Level, Level::Easy));
        play.tap(Start);
        let foe = play.sim().fight().lead(1);
        assert!(play.is_on() && play.sim().world.level(foe) == Level::Easy);
        play.controls().playing = false;
        play.wait(1);
        play.taps([DPadDown, DPadRight, East]);
        assert!(play.is_on() && play.sim().world.level(foe) == Level::Normal);
    }

    #[test]
    fn a_battle_is_over_relays_and_siege_guns_unless_somebody_picks_none() {
        let mut play = Play::new();
        play.taps([Start, DPadDown, DPadDown, DPadRight, DPadUp, DPadUp, Start]);
        assert!(play.is_on() && play.sim().world.contest.is_some());

        let mut play = Play::new();
        play.taps([Start, DPadDown, DPadDown, DPadRight, DPadUp, DPadUp]);
        play.open_options();
        play.tap(DPadDown);
        assert_eq!((play.row(), play.menu().goals), (Row::Goals, true));
        play.tap(South);
        assert_eq!((play.row(), play.menu().goals), (Row::Goals, false));
        play.tap(Start);
        assert!(play.is_on() && play.sim().world.battle.is_some() && play.sim().world.contest.is_none());
    }

    #[test]
    fn a_practice_range_has_a_target_that_can_be_told_to_stand_and_works_with_everything_switched_off() {
        let mut play = Play::new();
        play.taps([Start, DPadDown, DPadDown, DPadRight, DPadRight, DPadUp, DPadUp]);
        assert_eq!((play.row(), play.menu().fight), (Row::Go, Fight::Practice));
        play.open_options();
        assert_eq!((play.row(), play.menu().target), (Row::Target, Target::Moves));
        play.tap(DPadRight);
        assert_eq!((play.row(), play.menu().target), (Row::Target, Target::Stands));
        play.taps([East, Start]);
        assert!(play.is_on() && play.sim().ace().is_none());
        let world = &play.sim().world;
        assert_eq!((world.practice, world.mechs.len()), (Some(Target::Stands), 2));
        assert!(!world.tuning.rewards_nerve() && !world.tuning.commits() && world.rewards_nerve() && world.commits());

        // In the middle of it, and over a restart.
        play.controls().playing = false;
        play.wait(1);
        play.taps([DPadDown, South]);
        assert_eq!((play.row(), play.menu().target), (Row::Target, Target::Moves));
        play.tap(East);
        assert!(play.is_on() && play.sim().world.practice == Some(Target::Moves));
        play.app.world_mut().resource_mut::<Sim>().set_target(Target::Stands);
        play.app.world_mut().resource_mut::<Sim>().restart();
        assert_eq!(play.sim().world.practice, Some(Target::Stands));

        // And nothing of it is left in the next fight.
        play.controls().playing = false;
        play.wait(1);
        play.taps([DPadUp, South]);
        play.app.world_mut().resource_mut::<Menu>().launch(Place::default(), Fight::Duel);
        play.wait(15);
        let world = &play.sim().world;
        assert!(play.sim().fight() == Fight::Duel && world.practice.is_none());
        assert!(!world.rewards_nerve() && !world.commits() && world.level(1) == Level::Normal);
    }

    #[test]
    fn a_duel_of_nothing_but_blades_is_picked_stays_one_and_is_gone_with_the_next_fight() {
        let only_blades = |play: &Play| {
            let world = &play.sim().world;
            world.blades_only() && world.mechs.iter().all(|mech| mech.blade.lit())
        };
        let mut play = Play::new();
        play.tap(Start);
        play.open_options();
        play.taps([DPadDown, DPadDown]);
        assert_eq!((play.row(), play.menu().sabers), (Row::Weapons, false));
        play.tap(South);
        assert_eq!((play.row(), play.menu().sabers), (Row::Weapons, true));
        assert!(!play.sim().world.blades_only(), "not behind the menu");
        play.tap(Start);
        assert!(play.is_on() && only_blades(&play));
        // The key that puts the blade away does nothing.
        play.controls().tap(mech_sim::Buttons::BLADE);
        play.wait(60);
        assert!(only_blades(&play));
        play.app.world_mut().resource_mut::<Sim>().restart();
        assert!(only_blades(&play));

        play.controls().playing = false;
        play.wait(1);
        play.app.world_mut().resource_mut::<Menu>().launch(Place::default(), Fight::BATTLE);
        play.wait(15);
        assert!(!play.sim().world.blades_only() && !play.sim().player().blade.open(), "a battle has all weapons");
        play.controls().playing = false;
        play.wait(1);
        play.app.world_mut().resource_mut::<Menu>().sabers = false;
        play.app.world_mut().resource_mut::<Menu>().launch(Place::default(), Fight::Duel);
        play.wait(15);
        assert!(!play.sim().world.blades_only() && !play.sim().player().blade.open());
    }

    #[test]
    fn an_ace_is_picked_and_fought_and_is_gone_with_the_duel() {
        let mut play = Play::new();
        play.tap(Start);
        play.open_options();
        play.tap(South);
        assert_eq!((play.row(), play.menu().rival), (Row::Rival, Some(Ace::Marrow)));
        assert!(play.sim().ace().is_none(), "only their name so far");
        play.taps([East, DPadDown]);
        assert_eq!(play.row(), Row::Go);
        play.tap(South);
        assert!(play.is_on() && play.sim().ace().is_some_and(|rival| (rival.ace, rival.beaten) == (Ace::Marrow, 0)));
        assert_eq!(play.sim().world.level(1), Level::Normal, "an ace has the level that was picked");
        // Changing one's own mech doesn't send them away.
        let kestrel = crate::design::Design::find("kestrel").unwrap().loadout;
        let refit = |play: &mut Play| play.app.world_mut().resource_mut::<Sim>().refit(&[kestrel, kestrel]);
        assert!(refit(&mut play) && play.sim().ace().is_some() && !refit(&mut play));

        play.controls().playing = false;
        play.wait(1);
        play.taps([DPadUp, South, Start, DPadDown, DPadDown]);
        assert!(play.sim().ace().is_none() && play.menu().rival == Some(Ace::Marrow), "picked for the next time");
        play.taps([DPadRight, Start]);
        assert!(play.is_on() && play.sim().fight() == Fight::BATTLE && play.sim().ace().is_none());
    }

    #[test]
    fn a_battle_is_picked_and_started_and_left_for_free_roam() {
        let mut play = Play::new();
        play.taps([Start, DPadDown, DPadDown, DPadRight, Start]);
        assert!(play.is_on() && play.sim().fight() == Fight::BATTLE);
        assert_eq!((play.sim().world.mechs.len(), play.sim().light().len()), (6, 30));
        play.controls().playing = false;
        play.wait(1);
        play.taps([DPadUp, South]);
        assert!(play.sim().alone() && play.sim().light().is_empty());
    }

    #[test]
    fn a_battle_is_against_a_mixed_army_unless_the_other_is_picked() {
        use mech_sim::TroopKind::{Lancer, Rocketeer, Skate};
        let foes = |play: &Play| play.sim().light()[15..].iter().map(|troop| troop.kind).collect::<Vec<_>>();
        let mut play = Play::new();
        play.taps([Start, DPadDown, DPadDown, DPadRight, DPadUp, DPadUp]);
        play.open_options();
        assert_eq!((play.row(), play.menu().army), (Row::Army, Army::Mixed));
        play.tap(Start);
        assert!(play.is_on() && foes(&play).contains(&Skate) && !foes(&play).contains(&Rocketeer));
        play.controls().playing = false;
        play.wait(1);
        // To the title and back.
        play.taps([DPadUp, South, Start]);
        play.open_options();
        play.tap(DPadRight);
        assert_eq!((play.row(), play.menu().army), (Row::Army, Army::Rockets));
        play.tap(Start);
        assert!(play.is_on() && foes(&play).iter().all(|kind| [Lancer, Rocketeer].contains(kind)));
    }

    #[test]
    fn a_battle_is_against_the_light_mechs_that_were_asked_for_until_another_is_picked() {
        use mech_sim::TroopKind::{Garfish, Skate, Stoker};
        let foes = |play: &Play| play.sim().light()[15..].iter().map(|troop| troop.kind).collect::<Vec<_>>();
        let mut play = Play::new();
        let asked = Sim::new(default(), Fight::BATTLE, default(), &[default(), default()]).facing(&[Stoker, Garfish]);
        play.app.insert_resource(asked);
        let menu = Menu { page: Some(Page::Starting), fight: Fight::BATTLE, veil: 1.0, ..default() };
        play.app.insert_resource(menu);
        play.app.world_mut().run_system_once(first_place).unwrap();
        play.wait(20);
        assert!(play.is_on() && play.sim().fight() == Fight::BATTLE);
        assert!(foes(&play).iter().zip([Stoker, Garfish].iter().cycle()).all(|(is, asked)| is == asked), "{:?}", foes(&play));
        assert!(play.sim().light()[..15].iter().all(|troop| ![Stoker, Garfish].contains(&troop.kind)));
        play.app.world_mut().resource_mut::<Sim>().restart();
        assert!(foes(&play).contains(&Garfish), "the same again");
        play.controls().playing = false;
        play.wait(1);
        play.taps([DPadUp, South, Start, Start]);
        assert!(play.is_on() && foes(&play).contains(&Skate) && !foes(&play).contains(&Garfish), "{:?}", foes(&play));
    }

    #[test]
    fn a_mission_is_started_and_left_and_what_was_picked_before_it_is_still_picked() {
        let mut play = Play::new();
        play.taps([Start, DPadDown, DPadRight, East]);
        assert_eq!(play.row(), Row::Campaign);
        play.tap(South);
        assert_eq!((play.menu().page, play.row()), (Some(Page::Mission), Row::Mission));
        let first = campaign::ACTS[0][0];
        assert_eq!(play.sim().place(), first.place(), "it is there to look at");
        // Each of them has rules of its own, and to look at one must not bring them along into the next.
        let rules = play.sim().world.tuning;
        for _ in 0..campaign::STOPS {
            play.tap(DPadRight);
            assert!(play.sim().world.tuning == rules, "{:?}", play.menu().fight);
        }
        // The arrows go through them at once, and what was picked before stays what it was.
        play.tap(DPadRight);
        let next = campaign::numbered(1);
        assert_eq!((play.menu().place, play.menu().fight), (next.place().unwrap(), next));
        play.tap(East);
        assert_eq!((play.menu().page, play.menu().place), (Some(Page::Title), Place::Shipfall));
        assert_eq!(play.menu().picked().0, Place::Shipfall);

        play.taps([South, DPadDown]);
        assert_eq!(play.row(), Row::Go);
        // How hard it is stands beside that, and a step to the side doesn't change it by accident.
        assert_eq!(play.menu().level, Level::Normal);
        play.taps([DPadRight, DPadRight]);
        assert_eq!((play.row(), play.menu().level), (Row::Level, Level::Normal));
        play.taps([South, South]);
        assert_eq!((play.row(), play.menu().level), (Row::Level, Level::Easy), "round from hard");
        play.taps([DPadLeft, DPadLeft, South]);
        assert!(play.is_on() && play.sim().fight() == Fight::Mission(first));
        assert_eq!(play.sim().world.mission.as_ref().unwrap().level, Level::Easy);
        assert_eq!(play.sim().world.expected().next().unwrap().ace, first.ace(), "always the same one");
        play.controls().playing = false;
        play.wait(1);
        play.taps([DPadUp, South]);
        assert_eq!((play.menu().page, play.menu().place), (Some(Page::Title), Place::Shipfall));
        assert!(play.sim().alone() && play.sim().place() == Place::Shipfall);

        // Once that is won, the page opens on the one after it.
        play.app.insert_resource(Campaign::with(campaign::ACTS[0][0]));
        play.tap(South);
        assert_eq!((play.menu().page, play.menu().fight), (Some(Page::Mission), next));
    }

    #[test]
    fn a_win_leads_on_through_the_campaign() {
        let mut play = Play::new();
        let first = campaign::numbered(0);
        play.taps([South, Start]);
        assert!(play.is_on() && play.sim().fight() == first);
        // It is over, and nothing is said about it yet: that is only a pause.
        play.app.insert_resource(Campaign::with(campaign::ACTS[0][0]));
        play.app.world_mut().resource_mut::<Campaign>().tell(first);
        let end = |play: &mut Play, seconds: u32| {
            let world = &mut play.app.world_mut().resource_mut::<Sim>().world;
            let mission = world.mission.as_mut().unwrap();
            (mission.outcome, mission.ended) = (Some(mech_sim::Outcome::Won), world.tick);
            world.tick += seconds * 60;
        };
        end(&mut play, 0);
        play.controls().playing = false;
        play.wait(1);
        assert_eq!(play.menu().page, Some(Page::Pause));
        play.tap(East);
        end(&mut play, 60);
        play.controls().playing = false;
        play.wait(1);
        assert_eq!((play.menu().page, play.row()), (Some(Page::Won), Row::Next));
        play.tap(South);
        let next = campaign::numbered(1);
        assert_eq!((play.menu().page, play.menu().fight), (Some(Page::Mission), next));
        assert_eq!((play.sim().fight(), play.controls().idle), (next, true));
        play.tap(East);
        assert_eq!((play.menu().page, play.menu().picked()), (Some(Page::Title), (Place::default(), Fight::Duel)));

        // The one that wins all of it: the way out is picked, and whoever flies on does it on hard.
        play.app.insert_resource(Campaign::all_won());
        play.app.world_mut().resource_mut::<Menu>().launch(first.place().unwrap(), first);
        play.wait(30);
        assert!(play.is_on());
        play.app.world_mut().resource_mut::<Campaign>().tell(first);
        end(&mut play, 60);
        play.controls().playing = false;
        play.wait(1);
        assert_eq!((play.menu().page, play.row(), play.menu().level), (Some(Page::Won), Row::Leave, Level::Hard));
        play.tap(South);
        assert_eq!(play.menu().page, Some(Page::Title));
    }

    #[test]
    fn the_campaign_has_a_mech_of_its_own_and_free_play_another() {
        let mut play = Play::new();
        let own = play.app.world().resource::<Designs>().chosen[0].clone();
        let mechs = campaign::mechs();
        let first = &mechs[0].design;
        assert_ne!(own.loadout, first.loadout);
        let flown = |play: &Play| play.app.world().resource::<Designs>().own().name.clone();
        play.tap(South);
        assert_eq!((play.menu().page, flown(&play)), (Some(Page::Mission), first.name.clone()));
        play.taps([DPadDown, DPadRight, South]);
        assert_eq!((play.menu().page, play.row()), (Some(Page::Mechs), Row::Mech(0)));
        // Their own is the last, and as good as any. After that there is only the way to the hangar.
        play.taps([DPadUp, DPadUp]);
        assert_eq!((play.row(), flown(&play)), (Row::Mech(mechs.len()), own.name.clone()));
        play.tap(South);
        assert_eq!((play.menu().page, play.row(), flown(&play)), (Some(Page::Mission), Row::Go, own.name.clone()));
        play.taps([North, DPadDown, DPadDown, East]);
        let back = (play.menu().page, play.row(), flown(&play));
        assert_eq!(back, (Some(Page::Mission), Row::YourMech, own.name.clone()), "only looked at the other");
        play.taps([North, DPadDown, DPadDown, South, South]);
        play.wait(30);
        assert!(play.is_on());
        assert_eq!(play.sim().world.mechs[0].loadout, first.loadout);

        // Out of the mission to pick another, and then right back to it.
        let fight = play.sim().fight();
        play.controls().playing = false;
        play.wait(12);
        play.tap(North);
        assert_eq!((play.menu().page, play.menu().fight), (Some(Page::Mechs), fight));
        play.taps([DPadDown, South]);
        assert_eq!((play.menu().page, play.row()), (Some(Page::Mechs), Row::Mech(1)), "that one has to be won first");
        play.taps([East, East]);
        play.wait(12);
        assert_eq!(play.menu().page, Some(Page::Title));

        // Free play has all of them from the start, and keeps what was picked there to itself.
        play.taps([Start, North, DPadDown, DPadDown]);
        assert_eq!(play.row(), Row::Mech(2));
        play.tap(South);
        assert_eq!((play.menu().page, play.row(), play.menu().mech), (Some(Page::FreePlay), Row::Go, 2));
        play.tap(South);
        assert!(play.is_on() && play.sim().world.mechs[0].loadout == mechs[2].design.loadout);
        assert_eq!(play.app.world().resource::<Campaign>().flies(), 0);
        play.controls().playing = false;
        play.wait(12);
        play.taps([North, East]);
        assert_eq!((play.menu().page, play.menu().fight), (Some(Page::FreePlay), Fight::Duel), "the same way out of a duel");
    }

    #[test]
    fn whoever_builds_a_mech_flies_it_and_whoever_only_looks_round_the_hangar_does_not() {
        let mut play = Play::new();
        play.taps([Start, North]);
        assert_eq!((play.menu().page, play.row()), (Some(Page::Mechs), Row::Mech(0)));
        // The hangar opens and shuts again in the next frame.
        let visit = |play: &mut Play, builds: Option<&str>| {
            play.tap(North);
            assert!(play.app.world().resource::<Editor>().was_asked() && play.row() == Row::Hangar);
            if let Some(name) = builds {
                play.app.world_mut().resource_mut::<Designs>().chosen[0] = crate::design::Design::find(name).unwrap();
            }
            play.app.insert_resource(Editor::default());
            play.app.world_mut().resource_mut::<Menu>().editing = true;
            play.wait(12);
        };
        visit(&mut play, None);
        assert_eq!((play.menu().page, play.menu().mech), (Some(Page::Mechs), 0));
        visit(&mut play, Some("kestrel"));
        let built = campaign::mechs().len();
        assert_eq!((play.menu().page, play.row(), play.menu().mech), (Some(Page::FreePlay), Row::Go, built));
        play.tap(South);
        let kestrel = crate::design::Design::find("kestrel").unwrap().loadout;
        assert!(play.is_on() && play.sim().world.mechs[0].loadout == kestrel);
        // What they built they can change in the middle of a fight.
        play.controls().playing = false;
        play.wait(12);
        play.tap(North);
        assert!(play.app.world().resource::<Editor>().was_asked() && play.menu().page == Some(Page::Pause));
    }

    #[test]
    fn a_hunt_opens_with_its_mission_and_is_fought_and_ends_by_itself() {
        let mut play = Play::new();
        // To the left of the first there is the last.
        play.taps([South, DPadLeft]);
        let hunt = play.menu().fight;
        assert_eq!(hunt, Fight::Hunt(campaign::HUNTS.last().unwrap().ace));
        assert!(play.sim().alone() && Some(play.sim().place()) == hunt.place(), "nobody is there to be seen");
        play.tap(Start);
        assert_eq!(play.menu().page, Some(Page::Mission), "not open yet");
        play.app.insert_resource(Campaign::with(MissionKind::Perigee));
        play.tap(Start);
        assert!(play.is_on() && play.sim().fight() == hunt && play.sim().ace().is_some());
        play.app.world_mut().resource_mut::<Campaign>().tell(hunt);
        play.wait(3);
        assert_eq!(play.menu().page, Some(Page::Won));
        play.tap(East);
        assert_eq!((play.menu().page, play.menu().fight), (Some(Page::Title), Fight::Duel));
    }

    #[test]
    fn a_first_flight_is_offered_until_there_was_a_fight_and_ends_with_a_way_into_one() {
        let mut play = Play::new();
        assert_eq!(play.row(), Row::Campaign, "whoever has flown finds it with the practice range");
        assert!(Page::Options.rows(Fight::Practice, true).contains(&Row::FirstFlight));
        (play.app.world_mut().resource_mut::<Menu>().flown, play.app.world_mut().resource_mut::<Menu>().row) = (false, 0);
        play.app.world_mut().resource_mut::<Menu>().place = Place::Shipfall;
        play.wait(10);
        assert_eq!(play.row(), Row::FirstFlight);
        play.tap(South);
        play.wait(12);
        assert!(play.is_on() && !play.menu().flown && play.sim().lesson().is_some());
        assert_eq!((play.sim().place(), play.menu().picked()), (Place::Colony, (Place::Shipfall, Fight::Duel)));

        // One move is skipped with a key and the next in the pause, where nothing leads to the hangar.
        let now = |play: &Play| play.sim().lesson().unwrap().now();
        play.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyN);
        play.wait(1);
        play.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        assert_eq!((now(&play), play.is_on()), (Some(crate::lesson::Move::Dash), true));
        play.controls().playing = false;
        play.wait(1);
        play.taps([North, DPadDown]);
        assert_eq!((play.menu().page, play.row()), (Some(Page::Pause), Row::SkipMove));
        play.tap(South);
        assert_eq!((now(&play), play.is_on()), (Some(crate::lesson::Move::Climb), true));

        // One that is left early is offered again.
        play.app.world_mut().resource_mut::<Menu>().leave();
        play.wait(15);
        assert_eq!((play.menu().page, play.row()), (Some(Page::Title), Row::FirstFlight));
        play.tap(South);
        play.wait(15);
        assert!(play.is_on() && play.sim().lesson().is_some());

        // The end of it opens a page by itself, and that leads to the first mission, to an easy duel, or back to what was picked
        // before.
        let first = Fight::Mission(MissionKind::Freefall);
        for (buttons, fight) in [(&[South][..], first), (&[DPadDown, South], Fight::Duel), (&[East], Fight::Roam)] {
            play.app.world_mut().resource_mut::<Menu>().aside = Some((Place::Shipfall, Fight::Duel));
            let mut sim = play.app.world_mut().resource_mut::<Sim>();
            (0..8).for_each(|_| sim.skip_move());
            sim.learn();
            play.wait(3);
            assert_eq!((play.menu().page, play.row(), play.menu().flown), (Some(Page::Flown), Row::Next, true));
            buttons.iter().for_each(|button| play.tap(*button));
            play.wait(12);
            assert_eq!(play.sim().fight(), fight);
            if fight == first {
                assert_eq!((play.menu().page, play.row(), play.menu().fight), (Some(Page::Mission), Row::Mission, first));
                play.app.world_mut().resource_mut::<Menu>().first_flight();
                play.wait(15);
                assert!(play.is_on() && play.sim().lesson().is_some());
                continue;
            }
            if fight == Fight::Duel {
                assert!(play.is_on() && play.menu().level == Level::Easy && play.sim().world.level(1) == Level::Easy);
                play.app.world_mut().resource_mut::<Menu>().first_flight();
                play.wait(15);
                assert!(play.is_on() && play.sim().lesson().is_some());
            } else {
                assert_eq!((play.menu().page, play.menu().place), (Some(Page::Title), Place::Shipfall));
            }
        }
    }

    #[test]
    fn the_settings_open_from_the_menu() {
        let mut play = Play::new();
        play.taps([DPadDown, DPadDown, DPadDown, DPadDown, DPadDown]);
        assert_eq!(play.row(), Row::Settings);
        play.tap(South);
        assert!(play.menu().in_settings());
        let volume = |play: &Play| play.app.world().resource::<ViewTuning>().volume;
        let before = volume(&play);
        play.tap(DPadLeft);
        assert!(volume(&play) < before);
        play.tap(East);
        assert_eq!((play.menu().page, play.row()), (Some(Page::Title), Row::Settings), "back where it was left");
    }

    /// Draws the blade, clicks right as a player does on a mouse, and says whether that was a parry and nothing else.
    fn right_click_parries(play: &mut Play) -> bool {
        let world = play.app.world_mut();
        let mut mouse = |button: Option<MouseButton>, blade: bool| {
            let mut buttons = world.resource_mut::<ButtonInput<MouseButton>>();
            buttons.reset_all();
            button.into_iter().for_each(|button| buttons.press(button));
            world.run_system_once(crate::controls::read).unwrap();
            world.resource_scope(|world, mut sim: Mut<Sim>| {
                let mut mine = world.resource_mut::<Controls>().take(&sim.world);
                if blade {
                    mine.buttons = mech_sim::Buttons::BLADE;
                }
                let mut inputs = vec![default(); sim.world.mechs.len()];
                inputs[0] = mine;
                sim.world.step(&inputs);
                let own = |event: &&mech_sim::Event| event.mech == 0;
                let kinds: Vec<_> = sim.world.events.iter().filter(own).map(|event| event.kind).collect();
                (sim.player().blade.lit(), kinds)
            })
        };
        // Some fights begin with an entrance.
        let lit = (0..1200).any(|tick| mouse(None, tick % 60 == 0).0);
        assert!(lit, "it has a blade");
        (0..10).for_each(|_| _ = mouse(None, false));
        let all: Vec<_> = (0..40).flat_map(|tick| mouse((tick < 5).then_some(MouseButton::Right), false).1).collect();
        let strikes = |kind: &mech_sim::EventKind| {
            matches!(kind, mech_sim::EventKind::BladeRaised { .. } | mech_sim::EventKind::BladeSwung { .. })
        };
        all.contains(&mech_sim::EventKind::ParryRaised) && !all.iter().any(strikes)
    }

    #[test]
    fn right_click_parries_in_every_fight() {
        let mut play = Play::new();
        play.app
            .init_resource::<bevy::input::mouse::AccumulatedMouseMotion>()
            .init_resource::<bevy::input::mouse::AccumulatedMouseScroll>();
        // As the game starts with it for whoever plays.
        play.app.world_mut().resource_mut::<Sim>().world.set_strikes(mech_sim::Strikes::Parry);
        let stop = |play: &mut Play| {
            play.controls().playing = false;
            play.wait(1);
        };

        // By the settings into free play.
        play.taps([DPadDown, DPadDown, DPadDown, DPadDown, DPadDown, South]);
        assert!(play.menu().in_settings());
        play.taps([East, DPadUp, DPadUp, DPadUp, South, Start]);
        assert!(play.is_on() && play.sim().fight() == Fight::Duel);
        assert!(right_click_parries(&mut play), "a duel");
        play.app.world_mut().resource_mut::<Sim>().restart();
        assert!(right_click_parries(&mut play), "the same from the start");

        // Every other kind of fight, one after the other.
        stop(&mut play);
        play.app.world_mut().resource_mut::<Menu>().sabers = true;
        let missions = [MissionKind::Flashover, MissionKind::Landfall, MissionKind::Breakaway].map(Fight::Mission);
        for fight in [Fight::Duel, Fight::BATTLE, Fight::Practice].into_iter().chain(missions) {
            let place = fight.place().unwrap_or_default();
            play.app.world_mut().resource_mut::<Menu>().launch(place, fight);
            play.wait(15);
            assert!(play.is_on() && play.sim().fight() == fight, "{fight:?}");
            assert_eq!(play.sim().world.sabers, fight == Fight::Duel);
            assert!(right_click_parries(&mut play), "{fight:?}");
            stop(&mut play);
        }

        // Every mech, whatever its right button does with the guns out.
        for design in crate::design::built_in() {
            let tuning = play.sim().world.tuning;
            play.app.insert_resource(Sim::new(default(), Fight::Duel, tuning, &[design.loadout; 2]));
            play.controls().playing = true;
            assert!(right_click_parries(&mut play), "{}", design.name);
        }
    }

    #[test]
    fn a_key_is_picked_for_something_else_and_does_nothing_else_meanwhile() {
        let mut play = Play::new();
        play.taps([DPadDown, DPadDown, DPadDown, DPadDown, DPadDown, South, DPadUp, DPadUp]);
        assert_eq!(play.row(), Row::Keys);
        play.tap(South);
        assert_eq!((play.menu().page, play.row()), (Some(Page::Keys), Row::Key(0)));
        // Over to the second column and down to the left hand's weapon.
        play.taps([DPadRight, DPadRight, DPadDown]);
        assert_eq!((play.row(), play.menu().slot), (Row::Key(Act::LeftHand as usize), 0));
        let press = |play: &mut Play, key: KeyCode| {
            play.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
            play.wait(1);
            play.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
            play.wait(1);
            play.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(key);
            play.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
            play.wait(1);
        };
        let label = |play: &Play, act| play.app.world().resource::<Bindings>().labels(act);
        // S would go down, and Enter would pick: neither does while a key is asked for.
        press(&mut play, KeyCode::Enter);
        assert!(play.menu().is_asking());
        press(&mut play, KeyCode::KeyS);
        assert!(!play.menu().is_asking() && play.row() == Row::Key(Act::LeftHand as usize));
        assert_eq!((label(&play, Act::LeftHand), label(&play, Act::Back)), ("S".into(), "R-CLICK".into()));
        assert!(play.menu().said.contains("R-CLICK"), "{}", play.menu().said);
        press(&mut play, KeyCode::Enter);
        press(&mut play, KeyCode::Enter);
        assert_eq!(label(&play, Act::LeftHand), "ENTER");
        // Escape leaves it as it is, and one that always does the same can't be picked.
        press(&mut play, KeyCode::Enter);
        press(&mut play, KeyCode::Escape);
        assert_eq!((label(&play, Act::LeftHand), play.menu().page), ("ENTER".into(), Some(Page::Keys)));
        press(&mut play, KeyCode::Enter);
        press(&mut play, KeyCode::F2);
        assert_eq!((label(&play, Act::LeftHand), play.menu().said.is_empty()), ("ENTER".into(), false));
        press(&mut play, KeyCode::Delete);
        assert_eq!(label(&play, Act::LeftHand), "no key");
        play.app.world_mut().resource_mut::<Menu>().go_to(Act::COUNT);
        play.tap(South);
        assert_eq!(*play.app.world().resource::<Bindings>(), Bindings::default());
        play.tap(East);
        assert_eq!(play.row(), Row::Keys);
        play.tap(East);
        assert_eq!(play.menu().page, Some(Page::Title));
    }

    #[test]
    fn the_arrows_reach_every_line_of_the_keys_from_both_columns() {
        let mut menu = Menu { page: Some(Page::Keys), ..default() };
        let mut seen = vec![menu.row];
        for _ in 0..FIRST_COLUMN + 1 {
            menu.step(1);
            seen.push(menu.row);
        }
        assert_eq!(seen[FIRST_COLUMN..], [Act::COUNT, Act::COUNT + 1]);
        (menu.row, menu.slot) = (3, 1);
        menu.across(3, 1);
        assert_eq!((menu.row, menu.slot), (FIRST_COLUMN + 3, 0));
        menu.across(FIRST_COLUMN + 3, -1);
        assert_eq!((menu.row, menu.slot), (3, 1));
        menu.across(FIRST_COLUMN - 1, 1);
        assert_eq!(menu.row, Act::COUNT - 1, "the second column is shorter");
        menu.step(1);
        assert_eq!(menu.row, Act::COUNT);
        menu.go_to(FIRST_COLUMN);
        menu.step(-1);
        assert_eq!(menu.rows()[menu.row], Row::Back);
    }
}
