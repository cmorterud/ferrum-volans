//! The editor: puts a mech together from parts, weapons and paint while looking at it.
//!
//! It opens on the finished mechs. On the left is what the mech has in each place, and on the right what
//! could go there. Pointing at a choice tries it on the mech and shows what it would change; picking it keeps it. It works the
//! same with a mouse, the keys or a gamepad. The menu opens it and gets the screen back afterwards.
//! A fight that was going on stands still meanwhile, and starts over if
//! one of the mechs is made of something else afterwards.

mod figures;
mod palette;
mod photo;
mod screen;
mod stage;
mod sums;

use crate::aces;
use crate::controls::Controls;
use crate::design::{self, Coat, Design, Designs, Garage};
use crate::hands::{Hands, Held};
use crate::loading::Loading;
use crate::look::{Look, Style};
use crate::pads::Make;
use crate::record::Record;
use crate::sim::Sim;
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::ScheduleSystem;
use bevy::input::InputSystems;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use mech_art::marks::{Emblem, Marks};
use mech_sim::{Ace, Slot};
use palette::Paintable;
use photo::Photo;
pub use photo::Pose;
pub use stage::Stage;

/// Radians per pixel the mouse is dragged, and per second at full stick.
const DRAG: f32 = 0.007;
const STICK_TURN: f32 = 2.6;

/// One line of the list on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    /// A whole design to start from.
    Design,
    Part(Slot),
    /// What of the mech the rows after it paint.
    Where,
    Paint(Paintable),
    Pattern,
    Finish,
    Wear,
    Weather,
    /// The two digits of its number.
    Tens,
    Ones,
    Name,
    Emblem,
    Spot,
    Ink,
    Victories,
    /// What is bolted onto it.
    Worn(Worn),
    Cloth,
    Pose,
    Picture,
    Keep,
    Fight,
}

/// The things that a mech can wear, each in a place of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Worn {
    Crest,
    Antennas,
    Plates,
    Cables,
    Fins,
    Skirts,
    Cloak,
}

/// The slots that make up the body of a mech.
const BODY: [Slot; 5] = [Slot::Head, Slot::Torso, Slot::Arms, Slot::Legs, Slot::Engines];

/// The rows on the left, a page of them at a time.
const PAGES: &[(&str, &[Row])] = &[
    (
        "Build",
        &[
            Row::Design,
            Row::Part(Slot::Head),
            Row::Part(Slot::Torso),
            Row::Part(Slot::Arms),
            Row::Part(Slot::Legs),
            Row::Part(Slot::Engines),
            Row::Part(Slot::RightHand),
            Row::Part(Slot::LeftHand),
            Row::Part(Slot::Shoulders),
            Row::Part(Slot::Fitting1),
            Row::Part(Slot::Fitting2),
            Row::Part(Slot::Core),
            Row::Keep,
            Row::Fight,
        ],
    ),
    (
        "Paint",
        &[
            Row::Where,
            Row::Paint(Paintable::Armor),
            Row::Paint(Paintable::Accent),
            Row::Paint(Paintable::Bone),
            Row::Paint(Paintable::Sensor),
            Row::Pattern,
            Row::Paint(Paintable::Second),
            Row::Finish,
            Row::Wear,
            Row::Weather,
            Row::Paint(Paintable::Flame),
            Row::Paint(Paintable::Shots),
            Row::Keep,
            Row::Fight,
        ],
    ),
    ("Marks", &[Row::Tens, Row::Ones, Row::Name, Row::Emblem, Row::Spot, Row::Ink, Row::Victories, Row::Keep, Row::Fight]),
    (
        "Extras",
        &[
            Row::Worn(Worn::Crest),
            Row::Worn(Worn::Antennas),
            Row::Worn(Worn::Plates),
            Row::Worn(Worn::Cables),
            Row::Worn(Worn::Fins),
            Row::Worn(Worn::Skirts),
            Row::Worn(Worn::Cloak),
            Row::Cloth,
            Row::Keep,
            Row::Fight,
        ],
    ),
    ("Show", &[Row::Pose, Row::Picture, Row::Keep, Row::Fight]),
];

const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];

/// What the marks page is about, for the camera.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Number,
    Name,
    Emblem,
    Victories,
}

/// The groups of whole designs besides how heavy they are.
const SIGNATURE: &str = "Signature";
const YOURS: &str = "Yours";
const READY: &str = "Ready-made";

/// What a choice does to a design.
type Changed = Box<dyn Fn(&mut Design)>;

/// One line of the list on the right.
#[derive(Clone, Debug)]
struct Choice {
    name: String,
    about: String,
    /// What kind of thing it is, in a word or two.
    kind: &'static str,
    /// The groups it is in: the list can show one of them alone.
    groups: Vec<&'static str>,
    color: Option<Color>,
    emblem: Option<Emblem>,
    gives: Gives,
    /// The mech has it already.
    chosen: bool,
    /// It belongs to an ace whom nobody here has beaten. It can be looked at, and not kept.
    locked: Option<Ace>,
}

impl Choice {
    /// One without a color, a picture or a kind.
    fn new(name: impl Into<String>, about: impl Into<String>, gives: Gives, chosen: bool) -> Self {
        let (name, about) = (name.into(), about.into());
        Self { name, about, kind: "", groups: Vec::new(), color: None, emblem: None, gives, chosen, locked: None }
    }
}

#[derive(Clone, Debug)]
enum Gives {
    /// The mech as it would be. Every choice of a part or a paint is one of these.
    Design(Box<Design>),
    /// This mech is kept in that place of the garage.
    Kept(usize),
    /// What is painted from now on: a part, or all of it.
    Where(Option<Slot>),
    /// It stands like this.
    Pose(Pose),
    /// A name that is yet to be typed.
    Typed,
}

#[derive(Resource)]
pub struct Editor {
    open: bool,
    /// Which mech is on show: the player's, or the bot's.
    who: usize,
    page: usize,
    /// Its place on the page.
    row: usize,
    /// What the paint goes on, if not on the whole mech.
    part: Option<Slot>,
    /// The choice that is being tried, while the list on the right is the one in use.
    trying: Option<usize>,
    /// The one group of choices that is shown, if not all of them are.
    only: Option<&'static str>,
    /// Every number is shown, and not only what matters most.
    full: bool,
    /// It has been open before, so it opens again where it was left.
    known: bool,
    /// The name that is being typed.
    typing: Option<String>,
    pose: Pose,
    photo: Photo,
    /// It was pointed at with the mouse, so it ends when the mouse goes elsewhere.
    pointed: bool,
    garage: Garage,
    /// The aces who have been beaten.
    trophies: Vec<Ace>,
    /// What each mech had on in a slot until something else was fitted there, since the hangar was opened. It stays in the
    /// list, also if the hangar doesn't offer it otherwise.
    taken_off: Vec<(usize, Slot, &'static str)>,
    /// What happened last, in words.
    note: String,
    /// How far the view was turned by hand from where it goes by itself, and how close it was brought.
    orbit: Vec2,
    zoom: f32,
    dragging: bool,
    /// Where the mouse is, and how far it went since the last frame, in the window's own pixels.
    cursor: Option<Vec2>,
    slid: Vec2,
    /// The gamepad in the player's hands, for what the buttons are called.
    pad: Option<Make>,
    /// The mouse moved or clicked while what it could be on had no place yet.
    owed: Pointing,
    held: Held,
    /// The menu wants it open.
    asked: bool,
    /// It was left to fight, which is the menu's to start.
    fight: bool,
    /// The mechs aren't there to look at yet.
    waiting: bool,
    /// The look to go back to afterwards.
    was: Style,
}

#[derive(Clone, Copy, Default)]
struct Pointing {
    moved: bool,
    clicked: bool,
}

/// Something that can be clicked.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    Mech(usize),
    Page(usize),
    Row(usize),
    Choice(usize),
    /// A group of choices, or all of them.
    Group(Option<&'static str>),
    /// All the numbers, or only the few.
    Full,
}

/// The mouse turns the view only from outside of these.
#[derive(Component)]
struct Pane;

/// Everything that the hands do in the editor.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Working;

pub fn plugin(app: &mut App) {
    app.insert_resource(Editor::new()).add_systems(PreUpdate, systems().in_set(Working).after(InputSystems)).add_plugins((
        photo::plugin,
        screen::plugin,
        stage::plugin,
    ));
}

/// All that happens between somebody's hands and the mech.
fn systems() -> ScheduleConfigs<ScheduleSystem> {
    // What opens it closes it too, so it opens last.
    let busy = |editor: Res<Editor>| editor.typing.is_some() || editor.photo != Photo::None;
    let hands = (type_name, (point, steer, look_around).chain().run_if(not(busy)));
    (hands.chain().run_if(open), enter.run_if(not(open)), try_on).chain()
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

/// A run condition.
pub fn open(editor: Res<Editor>) -> bool {
    editor.open
}

impl Editor {
    fn new() -> Self {
        Self {
            open: false,
            who: 0,
            page: 0,
            row: 0,
            part: None,
            trying: None,
            only: None,
            full: false,
            known: false,
            typing: None,
            pose: Pose::default(),
            photo: Photo::default(),
            pointed: false,
            garage: std::array::from_fn(|_| Ok(None)),
            trophies: Vec::new(),
            taken_off: Vec::new(),
            note: String::new(),
            orbit: Vec2::ZERO,
            zoom: 1.0,
            dragging: false,
            cursor: None,
            slid: Vec2::ZERO,
            pad: None,
            owed: Pointing::default(),
            held: Held::default(),
            asked: false,
            fight: false,
            waiting: false,
            was: Style::Art,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn ask(&mut self) {
        self.asked = true;
    }

    #[cfg(test)]
    pub fn was_asked(&self) -> bool {
        self.asked
    }

    /// Whether it was just left to fight.
    pub fn take_fight(&mut self) -> bool {
        std::mem::take(&mut self.fight)
    }

    /// The mech on show.
    pub fn who(&self) -> usize {
        self.who
    }

    /// The slot that is being looked at, if it is one.
    pub fn slot(&self) -> Option<Slot> {
        match self.row() {
            Row::Part(slot) => Some(slot),
            Row::Design | Row::Keep | Row::Fight | Row::Pose | Row::Picture => None,
            Row::Paint(Paintable::Flame) => Some(Slot::Engines),
            Row::Paint(Paintable::Shots) => self.part.or(Some(Slot::RightHand)),
            _ if self.mark().is_some() || self.worn().is_some() => None,
            _ => self.part,
        }
    }

    /// Whether what is worked on is how the mech plays: a slot of it, or nothing for all of it at once.
    pub fn builds(&self) -> Option<Option<Slot>> {
        match self.row() {
            Row::Part(slot) => Some(Some(slot)),
            Row::Design | Row::Fight => Some(None),
            _ => None,
        }
    }

    /// Where to look for the marks: which of them, if any are being worked on.
    pub fn mark(&self) -> Option<Mark> {
        match self.row() {
            Row::Tens | Row::Ones => Some(Mark::Number),
            Row::Name | Row::Ink => Some(Mark::Name),
            Row::Emblem | Row::Spot => Some(Mark::Emblem),
            Row::Victories => Some(Mark::Victories),
            _ => None,
        }
    }

    /// The same for what it wears.
    pub fn worn(&self) -> Option<Worn> {
        match self.row() {
            Row::Worn(worn) => Some(worn),
            Row::Cloth => Some(Worn::Cloak),
            _ => None,
        }
    }

    /// How the mech stands: as was picked, or as is being tried.
    pub fn pose(&self) -> Pose {
        let tried = self.trying.filter(|_| self.row() == Row::Pose).and_then(|at| Pose::ALL.get(at));
        *tried.unwrap_or(&self.pose)
    }

    /// The weapon whose shots are being painted.
    pub fn shots(&self) -> Option<Slot> {
        self.slot().filter(|_| self.row() == Row::Paint(Paintable::Shots))
    }

    /// Those of this page, without what the part that is painted doesn't have.
    fn rows(&self) -> impl Iterator<Item = Row> {
        let has = |row: &Row| match row {
            Row::Paint(Paintable::Flame) => self.part.is_none_or(|part| part == Slot::Engines),
            Row::Paint(Paintable::Shots) => self.part.is_none_or(|part| part.other_hand().is_some()),
            _ => true,
        };
        PAGES[self.page].1.iter().copied().filter(has)
    }

    fn row(&self) -> Row {
        self.rows().nth(self.row).expect("a row of this page")
    }

    fn turn_page(&mut self, page: usize) {
        if self.page != page {
            self.go_to(0);
            (self.page, self.only) = (page, None);
        }
    }

    fn go_to(&mut self, row: usize) {
        if self.row != row {
            (self.orbit, self.zoom) = (Vec2::ZERO, 1.0);
            self.only = None;
        }
        self.row = row;
        (self.trying, self.typing) = (None, None);
        self.note.clear();
    }

    fn turn_to(&mut self, who: usize) {
        self.who = who;
        (self.trying, self.typing) = (None, None);
        self.note.clear();
    }

    /// What could go where the list on the left is, of the group that is picked.
    fn choices(&self, designs: &Designs) -> Vec<Choice> {
        let mut all = self.all_choices(designs);
        if let Some(only) = self.only {
            all.retain(|choice| choice.groups.contains(&only));
        }
        all
    }

    /// The groups that the list can be narrowed down to. None if it is short, or if they all are of one.
    fn groups(all: &[Choice]) -> Vec<&'static str> {
        const SHORT: usize = 6;
        const ORDER: [&str; 12] = [
            READY,
            "Light",
            "Balanced",
            "Heavy",
            "Guns",
            "Energy",
            "Both hands",
            "Missiles",
            "Barrage",
            "Helpers",
            SIGNATURE,
            YOURS,
        ];
        let there = |group: &&str| all.iter().any(|choice| choice.groups.contains(group));
        let groups: Vec<_> = ORDER.into_iter().filter(there).collect();
        if all.len() <= SHORT || groups.len() < 2 { Vec::new() } else { groups }
    }

    /// Shows one group alone, or all of them.
    fn narrow(&mut self, only: Option<&'static str>, designs: &Designs) {
        self.only = only;
        self.note.clear();
        if self.trying.is_some() {
            self.start_trying(designs);
        }
    }

    /// On to the next group, and after the last one back to all of them.
    fn next_group(&mut self, designs: &Designs) {
        let groups = Self::groups(&self.all_choices(designs));
        let next = match self.only {
            None => groups.first(),
            Some(only) => groups.iter().skip_while(|group| **group != only).nth(1),
        };
        self.narrow(next.copied(), designs);
    }

    fn all_choices(&self, designs: &Designs) -> Vec<Choice> {
        let mut all = self.whole_list(designs);
        let row = self.row();
        for choice in all.iter_mut().filter(|choice| !choice.chosen) {
            let Gives::Design(design) = &choice.gives else { continue };
            // Only what is changed here counts, so that whoever wears something of an ace's can still be painted.
            let owner = match row {
                Row::Design => aces::owner(&design.loadout),
                Row::Part(slot) => aces::owner_of(design.loadout.get(slot).id),
                _ => None,
            };
            choice.locked = owner.filter(|ace| !self.trophies.contains(ace));
        }
        if let Row::Part(slot) = row {
            all.retain(|choice| choice.chosen || self.offers(slot, choice));
        }
        all
    }

    /// Whether the hangar has this for a slot. It leaves out a part that is much like another one, and the body of an ace
    /// until that ace has been beaten. Their weapons are there before that, faint, and say how to get them.
    fn offers(&self, slot: Slot, choice: &Choice) -> bool {
        let Gives::Design(design) = &choice.gives else { return true };
        let item = design.loadout.get(slot);
        let hidden = item.put_away || (choice.locked.is_some() && BODY.contains(&slot));
        !hidden || self.taken_off.contains(&(self.who, slot, item.id))
    }

    /// All the choices, whoever they belong to.
    fn whole_list(&self, designs: &Designs) -> Vec<Choice> {
        let now = &designs.chosen[self.who];
        // All but the name of the design.
        let same = |other: &Design| Design { name: now.name.clone(), ..other.clone() } == *now;
        let gives = |design: Design| (same(&design), Gives::Design(Box::new(design)));
        // The mech with one thing changed. It isn't the design it started from any more.
        let but = |change: &dyn Fn(&mut Design)| {
            let mut other = now.clone();
            change(&mut other);
            if !same(&other) {
                other.name = "Your own".into();
            }
            gives(other)
        };
        // One of a few kinds of something, or leaving it as it is otherwise.
        let kinds = |own: Option<&'static str>, all: &mut dyn Iterator<Item = (&'static str, &'static str, Changed)>| {
            let own = own.map(|name| Choice::new(name, "", Gives::Design(Box::new(now.clone())), true));
            let all = all.map(|(name, about, change)| {
                let (chosen, gives) = but(&*change);
                Choice::new(self.or_the_rest(name), about, gives, chosen)
            });
            own.into_iter().chain(all).collect()
        };
        let part = self.part;
        match self.row() {
            Row::Design => {
                let kept = self.garage.iter().flatten().flatten().cloned();
                let whose = |design: &Design| match design {
                    _ if design.loadout.is_ready_made() => READY,
                    _ if design.is_signature() => SIGNATURE,
                    _ => "",
                };
                let all = design::built_in().map(|design| (whose(&design), design)).chain(kept.map(|own| (YOURS, own)));
                let mut all: Vec<_> = all
                    .map(|(whose, design)| {
                        let kind = sums::build(&design.loadout);
                        let name = design.name.clone();
                        let (chosen, gives) = gives(design);
                        Choice { kind, groups: vec![kind, whose], ..Choice::new(name, "", gives, chosen) }
                    })
                    .collect();
                // One that somebody has changed since is none of them, and must not be lost by looking at them.
                if all.iter().all(|choice| !choice.chosen) {
                    let kind = sums::build(&now.loadout);
                    let gives = Gives::Design(Box::new(now.clone()));
                    all.insert(0, Choice { kind, groups: vec![kind, YOURS], ..Choice::new(now.name.clone(), "", gives, true) });
                }
                all
            }
            // Nothing on it comes off, and nothing else goes on.
            Row::Part(slot) if now.loadout.is_ready_made() => {
                let item = now.loadout.get(slot);
                let (kind, gives) = (sums::kind(slot, item), Gives::Design(Box::new(now.clone())));
                vec![Choice { kind, ..Choice::new(item.name, "", gives, true) }]
            }
            Row::Part(slot) => slot
                .choices()
                .map(|item| {
                    let (chosen, gives) = but(&|design| design.loadout.set(slot, item.id).expect("a choice for this slot"));
                    let (kind, group) = (sums::kind(slot, item), sums::group(slot, item));
                    Choice { kind, groups: vec![group], ..Choice::new(item.name, "", gives, chosen) }
                })
                .collect(),
            Row::Where => {
                let about = |slot: Option<Slot>| match slot {
                    None => "but for the parts with paint of their own",
                    Some(_) if *now.paint.at(slot) != Coat::default() => "has paint of its own",
                    Some(slot) => now.loadout.get(slot).name,
                };
                let all = std::iter::once(None).chain(design::PAINTED.map(|(slot, _)| Some(slot)));
                let choice = |slot: Option<Slot>| {
                    Choice::new(
                        slot.map_or("The whole mech", screen::slot_name),
                        about(slot),
                        Gives::Where(slot),
                        slot == self.part,
                    )
                };
                all.map(choice).collect()
            }
            Row::Paint(place) => {
                let own = place.of(now.paint.at(part)).filter(|color| !place.colors().any(|(_, known)| known == *color));
                let own = own.map(|color| ("Its own", Some(color)));
                let named = place.colors().map(|(name, color)| (name, Some(color)));
                own.into_iter()
                    .chain([("As it comes", None)])
                    .chain(named)
                    .map(|(name, color)| {
                        let (chosen, gives) = but(&|design| *place.place(design.paint.at_mut(part)) = color);
                        let color = color.map(|color| Color::from(color.with_alpha(1.0)));
                        Choice { color, ..Choice::new(self.or_the_rest(name), "", gives, chosen) }
                    })
                    .collect()
            }
            Row::Pattern => kinds(
                None,
                &mut palette::PATTERNS.iter().map(|&(name, about, pattern)| {
                    (name, about, Box::new(move |design: &mut Design| design.paint.at_mut(part).pattern = pattern) as Changed)
                }),
            ),
            Row::Finish => kinds(
                None,
                &mut palette::FINISHES.iter().map(|&(name, about, finish)| {
                    (name, about, Box::new(move |design: &mut Design| design.paint.at_mut(part).finish = finish) as Changed)
                }),
            ),
            Row::Weather => kinds(
                None,
                &mut palette::WEATHERS.iter().map(|&(name, about, weather)| {
                    (name, about, Box::new(move |design: &mut Design| design.paint.at_mut(part).weather = weather) as Changed)
                }),
            ),
            Row::Wear => {
                let worn = now.paint.at(part).wear;
                let known = palette::WEAR.iter().any(|(.., wear)| *wear == worn);
                kinds(
                    (!known).then_some("Its own"),
                    &mut palette::WEAR.iter().map(|&(name, about, wear)| {
                        (name, about, Box::new(move |design: &mut Design| design.paint.at_mut(part).wear = wear) as Changed)
                    }),
                )
            }
            Row::Tens | Row::Ones => {
                let tens = self.row() == Row::Tens;
                let digits = (0..10).map(|digit| {
                    let [mut ten, mut one] = now.marks.number.map_or([0, 7], |number| [number / 10, number % 10]);
                    *(if tens { &mut ten } else { &mut one }) = digit;
                    (DIGITS[usize::from(digit)], Some(ten * 10 + one))
                });
                let all = std::iter::once(("As it comes", None)).chain(digits);
                all.map(|(name, number)| {
                    let (chosen, gives) = but(&|design| design.marks.number = number);
                    let about = number.map(|number| format!("{number:02}")).unwrap_or_default();
                    Choice::new(name, about, gives, chosen)
                })
                .collect()
            }
            Row::Name => {
                let known = palette::NAMES.iter().map(|name| (name.to_string(), Some(name.to_uppercase())));
                let all: Vec<_> =
                    [("As it comes".into(), None), ("No name".into(), Some(String::new()))].into_iter().chain(known).collect();
                let own = now.marks.name.clone().filter(|own| all.iter().all(|(_, name)| name.as_ref() != Some(own)));
                let own = own.map(|own| (own.clone(), Some(own)));
                let typed = Choice::new("Type your own", "", Gives::Typed, false);
                let named = all.into_iter().chain(own).map(|(name, painted)| {
                    let (chosen, gives) = but(&|design| design.marks.name.clone_from(&painted));
                    Choice::new(name, "", gives, chosen)
                });
                std::iter::once(typed).chain(named).collect()
            }
            Row::Emblem => palette::EMBLEMS
                .iter()
                .map(|&(name, _, emblem)| {
                    let (chosen, gives) = but(&|design| design.marks.emblem = emblem);
                    Choice { emblem, ..Choice::new(name, "", gives, chosen) }
                })
                .collect(),
            Row::Spot => kinds(
                None,
                &mut palette::SPOTS.iter().map(|&(name, about, spot)| {
                    (name, about, Box::new(move |design: &mut Design| design.marks.spot = spot) as Changed)
                }),
            ),
            Row::Ink | Row::Cloth => {
                let cloth = self.row() == Row::Cloth;
                let own = if cloth { now.extras.cloth } else { now.marks.ink };
                let own = own.filter(|own| palette::inks().all(|(_, ink)| ink != *own)).map(|own| ("Its own", Some(own)));
                let all = [("As it comes", None)].into_iter().chain(palette::inks().map(|(name, ink)| (name, Some(ink))));
                own.into_iter()
                    .chain(all)
                    .map(|(name, ink)| {
                        let (chosen, gives) =
                            but(&|design| *(if cloth { &mut design.extras.cloth } else { &mut design.marks.ink }) = ink);
                        let color = ink.map(|[r, g, b]| Color::srgb_u8(r, g, b));
                        Choice { color, ..Choice::new(name, "", gives, chosen) }
                    })
                    .collect()
            }
            Row::Victories => kinds(
                None,
                &mut [("Painted on", "one for every win, and a star for ten", true), ("Left off", "", false)].into_iter().map(
                    |(name, about, on)| (name, about, Box::new(move |design: &mut Design| design.victories = on) as Changed),
                ),
            ),
            Row::Worn(worn) => {
                macro_rules! all {
                    ($kinds:ident, $place:ident) => {
                        kinds(
                            None,
                            &mut palette::$kinds.iter().map(|&(name, about, kind)| {
                                (name, about, Box::new(move |design: &mut Design| design.extras.$place = kind) as Changed)
                            }),
                        )
                    };
                }
                match worn {
                    Worn::Crest => all!(CRESTS, crest),
                    Worn::Antennas => all!(ANTENNAS, antennas),
                    Worn::Plates => all!(PLATES, plates),
                    Worn::Cables => all!(CABLES, cables),
                    Worn::Fins => all!(FINS, fins),
                    Worn::Skirts => all!(SKIRTS, skirts),
                    Worn::Cloak => all!(CLOAKS, cloak),
                }
            }
            Row::Pose => {
                let choice = |pose: &Pose| Choice::new(pose.name(), "", Gives::Pose(*pose), *pose == self.pose);
                Pose::ALL.iter().map(choice).collect()
            }
            Row::Keep => self
                .garage
                .iter()
                .enumerate()
                .map(|(place, kept)| {
                    let (about, chosen) = match kept {
                        Ok(None) => ("empty".into(), false),
                        Ok(Some(design)) => {
                            let made = &design.loadout;
                            let size =
                                if made.is_ready_made() { sums::build(made).into() } else { format!("{} t", made.weight()) };
                            (format!("{size}: picking it replaces what is there"), same(design))
                        }
                        Err(why) => (why.clone(), false),
                    };
                    Choice::new(place_name(place), about, Gives::Kept(place), chosen)
                })
                .collect(),
            Row::Picture | Row::Fight => Vec::new(),
        }
    }

    /// What leaves a part's paint alone makes it like the rest of the mech.
    fn or_the_rest(&self, name: &str) -> String {
        if self.part.is_some() && name == "As it comes" { "As the rest" } else { name }.into()
    }

    /// Moves to the choices, on the one the mech has.
    fn start_trying(&mut self, designs: &Designs) {
        let choices = self.choices(designs);
        if !choices.is_empty() {
            self.trying = Some(choices.iter().position(|choice| choice.chosen).unwrap_or(0));
            self.pointed = false;
            self.note.clear();
        }
    }

    fn pick(&mut self, choice: usize, designs: &mut Designs) {
        let Some(choice) = self.choices(designs).into_iter().nth(choice) else { return };
        if let Some(ace) = choice.locked {
            self.note = format!("Beat {} to earn it.", aces::billing(ace).name);
            return;
        }
        match choice.gives {
            Gives::Design(design) => {
                self.note = if choice.chosen { String::new() } else { format!("{} it is.", choice.name) };
                match self.row() {
                    // Another mech, so nothing was taken off it yet.
                    Row::Design => self.taken_off.retain(|(who, ..)| *who != self.who),
                    Row::Part(slot) => self.taken_off.push((self.who, slot, designs.chosen[self.who].loadout.get(slot).id)),
                    _ => {}
                }
                designs.chosen[self.who] = *design;
            }
            Gives::Kept(place) => {
                designs.chosen[self.who].name = place_name(place);
                let own = &designs.chosen[self.who];
                self.note = match designs.keep_in_garage(place, own) {
                    Ok(()) => format!("Saved as {}. You find it among the finished mechs.", own.name),
                    Err(why) => why,
                };
                self.garage = designs.garage();
            }
            Gives::Where(part) => self.part = part,
            Gives::Pose(pose) => self.pose = pose,
            Gives::Typed => self.typing = Some(String::new()),
        }
    }
}

fn place_name(place: usize) -> String {
    format!("Garage {}", place + 1)
}

/// Opens when the menu has asked for it.
fn enter(designs: Res<Designs>, record: Res<Record>, mut editor: ResMut<Editor>, mut look: ResMut<Look>) {
    if !editor.asked {
        return;
    }
    let first = !editor.known;
    *editor = Editor {
        open: true,
        garage: designs.garage(),
        trophies: record.trophies(),
        was: look.wanted,
        page: editor.page,
        row: editor.row,
        who: editor.who,
        full: editor.full,
        known: true,
        ..Editor::new()
    };
    // The first time it starts from the finished mechs, which say more about themselves than any part does.
    if first {
        editor.start_trying(&designs);
    }
    // There is nothing to see of a paint, and little of a part, on grey blocks.
    look.wanted = Style::Art;
}

/// Back to the menu, or right into the fight.
fn leave(editor: &mut Editor, designs: &mut Designs, sim: &mut Sim, controls: &mut Controls, look: &mut Look, fight: bool) {
    (editor.open, editor.fight, editor.trying, designs.tried) = (false, fight, None, None);
    look.wanted = editor.was;
    designs.keep_for_next_time();
    if sim.refit(&designs.loadouts()) {
        (controls.yaw, controls.pitch) = (0.0, 0.0);
    }
}

/// The mouse on the lists.
fn point(
    hands: Hands,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    presses: Query<(&Press, &ComputedNode, &UiGlobalTransform)>,
    panes: Query<(&ComputedNode, &UiGlobalTransform), With<Pane>>,
    mut editor: ResMut<Editor>,
    mut designs: ResMut<Designs>,
    mut sim: ResMut<Sim>,
    mut controls: ResMut<Controls>,
    mut look: ResMut<Look>,
) {
    let editor = editor.bypass_change_detection();
    let at = window.and_then(|window| window.physical_cursor_position());
    editor.slid = at.zip(editor.cursor).map_or(Vec2::ZERO, |(at, before)| at - before);
    editor.cursor = at;
    let now = Pointing { moved: editor.slid != Vec2::ZERO, clicked: hands.mouse.just_pressed(MouseButton::Left) };
    let owed = Pointing { moved: editor.owed.moved || now.moved, clicked: editor.owed.clicked || now.clicked };
    if !(owed.moved || owed.clicked) {
        return;
    }
    // What was just put on the screen only has its place in the next frame.
    if presses.iter().any(|(_, node, _)| node.is_empty()) {
        editor.owed = owed;
        return;
    }
    editor.owed = Pointing::default();
    let Some(at) = at else { return };
    let on = presses.iter().find(|(_, node, place)| node.contains_point(**place, at)).map(|(press, ..)| *press);
    if owed.clicked && on.is_none() {
        editor.dragging = !panes.iter().any(|(node, place)| node.contains_point(*place, at));
    }
    match on {
        Some(Press::Choice(choice)) if owed.clicked => {
            (editor.trying, editor.pointed) = (Some(choice), true);
            editor.pick(choice, &mut designs);
        }
        Some(Press::Choice(choice)) if !editor.dragging => (editor.trying, editor.pointed) = (Some(choice), true),
        Some(Press::Group(only)) if owed.clicked => editor.narrow(only, &designs),
        Some(Press::Full) if owed.clicked => editor.full = !editor.full,
        Some(Press::Mech(who)) if owed.clicked => editor.turn_to(who),
        Some(Press::Page(page)) if owed.clicked => editor.turn_page(page),
        Some(Press::Row(row)) if owed.clicked => {
            editor.go_to(row);
            match editor.row() {
                Row::Fight => leave(editor, &mut designs, &mut sim, &mut controls, &mut look, true),
                Row::Picture => editor.photo = Photo::Asked,
                _ => {}
            }
        }
        _ if editor.pointed => (editor.trying, editor.pointed) = (None, false),
        _ => {}
    }
}

/// The keys and the pad.
fn steer(
    hands: Hands,
    time: Res<Time<Real>>,
    mut editor: ResMut<Editor>,
    mut designs: ResMut<Designs>,
    mut sim: ResMut<Sim>,
    mut controls: ResMut<Controls>,
    mut look: ResMut<Look>,
) {
    let editor = editor.bypass_change_detection();
    if !editor.open {
        return;
    }
    let designs = designs.bypass_change_detection();
    let step = hands.down(&mut editor.held, time.delta_secs());
    let around = |at: usize, count: usize| (at as i32 + step).rem_euclid(count.max(1) as i32) as usize;
    if step != 0 {
        match editor.trying {
            Some(at) => {
                let count = editor.choices(designs).len();
                (editor.trying, editor.pointed) = (Some(around(at, count)), false);
            }
            None => editor.go_to(around(editor.row, editor.rows().count())),
        }
    }

    let picks = hands.tapped(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space], &[GamepadButton::South]);
    let right = hands.tapped(&[KeyCode::ArrowRight, KeyCode::KeyD], &[GamepadButton::DPadRight]);
    let left = hands.tapped(&[KeyCode::ArrowLeft, KeyCode::KeyA], &[GamepadButton::DPadLeft]);
    let back = hands.tapped(&[KeyCode::Escape, KeyCode::Backspace], &[GamepadButton::East]);
    if hands.tapped(&[KeyCode::KeyQ, KeyCode::KeyE], &[GamepadButton::LeftTrigger, GamepadButton::RightTrigger]) {
        editor.turn_to(1 - editor.who);
    } else if hands.tapped(&[KeyCode::KeyF], &[GamepadButton::North]) {
        editor.full = !editor.full;
    } else if hands.tapped(&[KeyCode::KeyT], &[GamepadButton::West]) {
        editor.next_group(designs);
    } else if hands.tapped(&[], &[GamepadButton::Start]) || (picks && editor.row() == Row::Fight) {
        leave(editor, designs, &mut sim, &mut controls, &mut look, true);
    } else if hands.tapped(&[KeyCode::Tab], &[]) || (back && editor.trying.is_none()) {
        leave(editor, designs, &mut sim, &mut controls, &mut look, false);
    } else if picks && editor.row() == Row::Picture {
        editor.photo = Photo::Asked;
    } else if let Some(choice) = editor.trying {
        if picks {
            editor.pick(choice, designs);
        }
        if picks || left || back {
            (editor.trying, editor.pointed) = (None, false);
        }
    } else if picks || right {
        editor.start_trying(designs);
    } else if left {
        editor.turn_page((editor.page + 1) % PAGES.len());
    }
}

/// Takes a name from the keyboard, letter by letter. Until it is done nothing else hears the keys.
fn type_name(
    mut typed: MessageReader<KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    mut editor: ResMut<Editor>,
    mut designs: ResMut<Designs>,
) {
    let editor = editor.bypass_change_detection();
    let Some(mut name) = editor.typing.take() else {
        typed.clear();
        return;
    };
    let pressed = |button| pads.iter().any(|pad| pad.just_pressed(button));
    let mut done = mouse.just_pressed(MouseButton::Left) || pressed(GamepadButton::South);
    let mut dropped = pressed(GamepadButton::East);
    for key in typed.read().filter(|key| key.state.is_pressed()) {
        match key.key_code {
            KeyCode::Enter | KeyCode::NumpadEnter => done = true,
            KeyCode::Escape => dropped = true,
            KeyCode::Backspace => drop(name.pop()),
            _ => name = Marks::stenciled(&format!("{name}{}", key.text.as_deref().unwrap_or_default())),
        }
    }
    keys.reset_all();
    if dropped {
        return;
    }
    if !done {
        editor.typing = Some(name);
        return;
    }
    let name = name.trim_end();
    if !name.is_empty() {
        let own = &mut designs.bypass_change_detection().chosen[editor.who];
        (own.marks.name, own.name) = (Some(name.into()), "Your own".into());
        editor.note = format!("{name} it is.");
    }
}

/// Turns the view round the mech, and brings it closer.
fn look_around(hands: Hands, time: Res<Time<Real>>, wheel: Res<AccumulatedMouseScroll>, mut editor: ResMut<Editor>) {
    let editor = editor.bypass_change_detection();
    editor.dragging &= hands.mouse.pressed(MouseButton::Left);
    if editor.dragging || hands.mouse.pressed(MouseButton::Right) {
        editor.orbit += editor.slid * Vec2::new(-DRAG, DRAG);
    }
    let mut closer = wheel.delta.y.clamp(-3.0, 3.0) * 0.1;
    for pad in &hands.pads {
        let stick = pad.right_stick();
        if stick.length() > 0.15 {
            editor.orbit += stick * Vec2::new(-1.0, -0.6) * STICK_TURN * time.delta_secs();
        }
        let trigger = |button| pad.get(button).unwrap_or(0.0);
        closer += (trigger(GamepadButton::RightTrigger2) - trigger(GamepadButton::LeftTrigger2)) * time.delta_secs();
    }
    editor.zoom = (editor.zoom * (1.0 - closer)).clamp(0.45, 1.8);
}

/// Puts what is being tried on the mech, and tells the screen when there is something new to show.
fn try_on(
    look: Res<Look>,
    loading: Res<Loading>,
    controls: Res<Controls>,
    mut editor: ResMut<Editor>,
    mut designs: ResMut<Designs>,
    mut before: Local<Option<Shows>>,
) {
    let waiting = look.shown != Style::Art || !loading.ready;
    editor.bypass_change_detection().waiting = waiting;
    editor.bypass_change_detection().pad = controls.pad;
    let choice = editor.trying.and_then(|choice| editor.choices(&designs).into_iter().nth(choice));
    let tried = choice.and_then(|choice| match choice.gives {
        Gives::Design(design) if !choice.chosen => Some((editor.who, *design)),
        _ => None,
    });
    let typed = editor.typing.as_ref().map(|name| {
        let mut design = designs.chosen[editor.who].clone();
        design.marks.name = Some(name.clone());
        (editor.who, design)
    });
    let tried = typed.or(tried);
    if designs.tried != tried {
        designs.tried = tried;
    }
    let now = Shows {
        open: editor.open,
        pad: editor.pad,
        who: editor.who,
        at: (editor.page, editor.row, editor.part),
        trying: editor.trying,
        showing: (editor.only, editor.full),
        typing: editor.typing.clone(),
        shooting: editor.photo != Photo::None,
        waiting,
        note: editor.note.clone(),
        chosen: designs.chosen.clone(),
    };
    if before.as_ref() != Some(&now) {
        *before = Some(now);
        editor.set_changed();
        designs.set_changed();
    }
}

/// All that the screen depends on.
#[derive(Clone, PartialEq)]
struct Shows {
    open: bool,
    pad: Option<Make>,
    who: usize,
    at: (usize, usize, Option<Slot>),
    trying: Option<usize>,
    showing: (Option<&'static str>, bool),
    typing: Option<String>,
    shooting: bool,
    waiting: bool,
    note: String,
    chosen: [Design; 2],
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::{PLACES, Paint};
    use mech_art::coats::Pattern;
    use mech_sim::loadout::Loadout;

    /// The editor without a window or anything drawn, played with a pad.
    struct Play {
        app: App,
        pad: Entity,
        folder: std::path::PathBuf,
    }

    impl Play {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("ferrum-volans-{}-{name}", std::process::id()));
            let mut app = App::new();
            app.insert_resource(Editor::new())
                .insert_resource(Designs::kept_in(folder.clone(), &[None, None]))
                .insert_resource(Sim::new(default(), default(), default(), &[default(); 2]))
                .insert_resource(Look { wanted: Style::Plain, shown: Style::Plain })
                .init_resource::<Loading>()
                .init_resource::<Record>()
                .init_resource::<Controls>()
                .init_resource::<Time<Real>>()
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<ButtonInput<MouseButton>>()
                .init_resource::<AccumulatedMouseScroll>()
                .add_message::<KeyboardInput>()
                .add_systems(Update, systems());
            let pad = app.world_mut().spawn(Gamepad::default()).id();
            Self { app, pad, folder }
        }

        fn open(&mut self) {
            self.app.world_mut().resource_mut::<Editor>().ask();
            self.app.update();
        }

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
        }

        /// To a row, from wherever the list is.
        fn go(&mut self, row: Row) {
            // It opens on the finished mechs.
            if self.editor().trying.is_some() {
                self.tap(GamepadButton::East);
            }
            while !self.editor().rows().any(|other| other == row) {
                self.tap(GamepadButton::DPadLeft);
            }
            while self.editor().row() != row {
                self.tap(GamepadButton::DPadDown);
            }
        }

        fn editor(&self) -> &Editor {
            self.app.world().resource()
        }

        fn designs(&self) -> &Designs {
            self.app.world().resource()
        }

        /// What is shown in a slot, and what is fitted there.
        fn part(&self, slot: Slot) -> [&str; 2] {
            [self.designs().shown(0), &self.designs().chosen[0]].map(|design| design.loadout.get(slot).id)
        }
    }

    impl Drop for Play {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.folder);
        }
    }

    #[test]
    fn a_part_is_tried_first_and_then_fitted() {
        use GamepadButton::{DPadDown, DPadRight, East, South, Start};
        let mut play = Play::new("part");
        play.open();
        assert!(play.editor().open);
        play.go(Row::Part(Slot::Torso));
        play.tap(DPadRight);
        play.tap(DPadDown);
        assert_eq!(play.part(Slot::Torso), ["crucible", "cuirass"]);
        play.tap(East);
        assert_eq!(play.part(Slot::Torso), ["cuirass", "cuirass"]);
        play.tap(DPadRight);
        play.tap(DPadDown);
        play.tap(DPadDown);
        play.tap(South);
        assert_eq!(play.part(Slot::Torso), ["barbette", "barbette"]);
        assert_eq!(play.designs().chosen[0].name, "Your own");

        // Nothing reaches the fight before the editor is left.
        let armor = |play: &Play| play.app.world().resource::<Sim>().world.rig(0).body.armor_max;
        let before = armor(&play);
        play.tap(Start);
        assert!(!play.editor().open && play.editor().fight);
        assert!(armor(&play) > before);
    }

    #[test]
    fn a_ready_made_mech_is_what_it_is() {
        let mut play = Play::new("ready");
        play.app.world_mut().resource_mut::<Designs>().chosen[0] = Design::find("seawall").unwrap();
        play.open();
        let names = |play: &Play| {
            let choices = play.editor().choices(play.designs());
            choices.into_iter().map(|choice| choice.name).collect::<Vec<_>>()
        };
        for (slot, name) in [(Slot::Torso, "Seawall"), (Slot::LeftHand, "Seawall"), (Slot::Shoulders, "Bare")] {
            play.go(Row::Part(slot));
            assert_eq!(names(&play), [name], "{slot:?}");
        }
        // By weight they would all be light.
        play.go(Row::Design);
        let kinds = play.editor().choices(play.designs());
        for (name, kind) in [("Seawall", "Heavy"), ("Skipjack", "Light"), ("Cloudburst", "Balanced"), ("Standard", "Light")] {
            let choice = kinds.iter().find(|choice| choice.name == name).unwrap();
            assert!(choice.kind == kind && choice.groups.contains(&kind), "{name}: {}", choice.kind);
        }
        let made = Design::find("seawall").unwrap().loadout;
        let all = figures::body(None, &made, &made, &mech_sim::Tuning::default());
        assert!(all.iter().all(|figure| figure.name != "Weight") && all.iter().any(|figure| figure.name == "Armor"));
        // Another mech is a way out of it, and none of its parts are there then.
        play.app.world_mut().resource_mut::<Designs>().chosen[0] = Design::default();
        play.go(Row::Part(Slot::Torso));
        assert!(names(&play).len() > 5 && !names(&play).contains(&"Seawall".into()));
    }

    #[test]
    fn what_an_ace_wears_can_be_looked_at_and_is_earned_by_beating_them() {
        use GamepadButton::{DPadLeft, DPadRight, DPadUp, South, Start};
        let mut play = Play::new("earned");
        play.open();
        let locked = |play: &Play| {
            let choices = play.editor().choices(play.designs());
            choices.into_iter().filter(|choice| choice.locked.is_some()).map(|choice| choice.name).collect::<Vec<_>>()
        };
        assert_eq!(locked(&play), ["Volans", "Penitent", "Verdict", "Vigil", "Cinder", "Marshal"]);
        // Their weapons show before that, and their bodies don't.
        play.go(Row::Part(Slot::RightHand));
        assert!(locked(&play).contains(&"Entourage".into()));
        let heads = |play: &Play| {
            let theirs = ["Diadem", "Cowl", "Black cap", "Armet", "Cresset", "Sallet"];
            let choices = play.editor().choices(play.designs());
            choices.into_iter().map(|choice| choice.name).filter(|name| theirs.contains(&&**name)).collect::<Vec<_>>()
        };
        play.go(Row::Part(Slot::Head));
        assert!(heads(&play).is_empty());
        let to_it = |play: &mut Play| {
            play.tap(DPadRight);
            while play.part(Slot::Head)[0] != "diadem" {
                play.tap(DPadUp);
            }
        };
        play.go(Row::Design);
        play.tap(DPadRight);
        while play.designs().shown(0).name != "Volans" {
            play.tap(DPadUp);
        }
        play.tap(South);
        assert_eq!(play.part(Slot::Head)[1], "watchman");
        assert_eq!(play.editor().note, "Beat Volans to earn it.");
        play.tap(Start);

        // The win counts the next time that somebody comes to the hangar.
        play.app.insert_resource(Record::of_wins_over(Ace::Volans));
        play.open();
        play.go(Row::Part(Slot::Head));
        assert_eq!(heads(&play), ["Diadem"]);
        to_it(&mut play);
        play.tap(South);
        assert_eq!(play.part(Slot::Head), ["diadem", "diadem"]);

        // Whoever has it on already can paint it, whatever they have won.
        play.tap(Start);
        play.app.insert_resource(Record::default());
        play.open();
        assert_eq!(heads(&play), ["Diadem"]);
        play.tap(DPadLeft);
        play.go(Row::Paint(Paintable::Armor));
        assert!(locked(&play).is_empty());
    }

    #[test]
    fn what_is_put_away_is_only_there_for_whoever_wears_it() {
        use GamepadButton::{DPadDown, DPadRight, DPadUp, South, Start};
        let names = |play: &Play| {
            let choices = play.editor().choices(play.designs());
            choices.into_iter().map(|choice| choice.name).collect::<Vec<_>>()
        };
        let mut play = Play::new("put-away");
        play.open();
        for slot in BODY {
            play.go(Row::Part(slot));
            let (offered, away): (Vec<_>, Vec<_>) =
                slot.choices().filter(|item| aces::owner_of(item.id).is_none()).partition(|item| !item.put_away);
            assert_eq!(names(&play), offered.iter().map(|item| item.name).collect::<Vec<_>>());
            assert!(offered.len() >= 5 && offered[0].id == Loadout::default().get(slot).id);
            // Without somebody who wears it, it would be gone from the game.
            for item in away {
                let mut everyone = design::built_in().chain(Ace::ALL.into_iter().flat_map(aces::mechs).cloned());
                assert!(everyone.any(|design| design.loadout.get(slot).id == item.id), "nobody wears {}", item.id);
            }
        }
        play.tap(Start);

        // It can be changed for something else, and that can be taken back while the hangar is open.
        play.app.world_mut().resource_mut::<Designs>().chosen[0] = Design::find("kestrel").unwrap();
        play.open();
        play.go(Row::Part(Slot::Legs));
        assert!(names(&play).contains(&"Heron".into()));
        play.tap(DPadRight);
        play.tap(DPadDown);
        play.tap(South);
        assert_eq!(play.part(Slot::Legs), ["trestle", "trestle"]);
        assert!(names(&play).contains(&"Heron".into()));
        play.tap(DPadRight);
        play.tap(DPadUp);
        play.tap(South);
        assert_eq!(play.part(Slot::Legs), ["heron", "heron"]);

        // Once somebody has left without it, it is gone.
        play.tap(DPadRight);
        play.tap(DPadUp);
        play.tap(South);
        assert_eq!(play.part(Slot::Legs), ["buttress", "buttress"]);
        play.tap(Start);
        play.open();
        assert!(!names(&play).contains(&"Heron".into()));
    }

    #[test]
    fn it_opens_on_the_finished_mechs_and_none_is_lost_by_looking() {
        use GamepadButton::{DPadDown, East, North, South, West};
        let mut play = Play::new("finished");
        let mut own = Design::find("kestrel").unwrap();
        (own.name, own.paint.whole.wear) = ("Your own".into(), Some(0.33));
        play.app.world_mut().resource_mut::<Designs>().chosen[0] = own.clone();
        play.open();
        assert_eq!((play.editor().row(), play.editor().trying), (Row::Design, Some(0)));
        assert_eq!(play.designs().shown(0), &own);
        play.tap(DPadDown);
        assert_eq!(play.designs().shown(0).name, "Standard");
        play.tap(North);
        assert!(play.editor().full);

        // The ready-made ones come first.
        play.tap(West);
        assert_eq!(play.editor().only, Some("Ready-made"));
        assert!(!play.editor().choices(play.designs()).is_empty());

        // Only the light ones, and the mech is still what it was once the list is left.
        play.tap(West);
        let light = play.editor().choices(play.designs());
        assert_eq!(play.editor().only, Some("Light"));
        assert!(light.len() > 1 && light.iter().all(|choice| choice.kind == "Light"));
        play.tap(East);
        assert_eq!(play.designs().shown(0), &own);
        play.go(Row::Part(Slot::Legs));
        assert_eq!(play.editor().only, None);

        // Once it was open it stays where it was left.
        play.tap(South);
        play.tap(East);
        play.tap(East);
        assert!(!play.editor().open);
        play.open();
        assert_eq!((play.editor().row(), play.editor().trying), (Row::Part(Slot::Legs), None));
    }

    /// Whichever group is picked, nothing is out of reach, and the longest list still fits.
    #[test]
    fn every_choice_is_in_a_group() {
        let designs = Designs::named(&[None, None]);
        for row in 0..PAGES[0].1.len() {
            let all = Editor { row, ..Editor::new() }.all_choices(&designs);
            let groups = Editor::groups(&all);
            assert!(all.len() + PLACES <= 2 * 23, "{} choices are more than the screen has room for", all.len());
            if !groups.is_empty() {
                let lost = all.iter().find(|choice| !choice.groups.iter().any(|group| groups.contains(group)));
                assert!(lost.is_none(), "{lost:?}");
            }
        }
    }

    #[test]
    fn what_is_saved_can_be_put_on_the_other_mech_and_is_there_the_next_time() {
        use GamepadButton::{DPadRight, DPadUp, LeftTrigger, South, Start};
        let mut play = Play::new("save");
        play.open();
        play.go(Row::Paint(Paintable::Accent));
        play.tap(DPadRight);
        play.tap(DPadUp);
        play.tap(South);
        play.go(Row::Keep);
        play.tap(South);
        play.tap(South);
        assert!(play.editor().note.contains("Garage 1"), "{}", play.editor().note);
        let painted = play.designs().chosen[0].clone();
        assert!(painted.paint.whole.accent.is_some());

        play.tap(LeftTrigger);
        play.go(Row::Design);
        play.tap(DPadRight);
        play.tap(DPadUp);
        play.tap(South);
        assert_eq!(play.designs().chosen[1], painted);
        play.tap(Start);
        assert_eq!(Designs::kept_in(play.folder.clone(), &[None, None]).chosen, [painted.clone(), painted]);
    }

    #[test]
    fn a_part_gets_paint_of_its_own_and_loses_it_again() {
        use GamepadButton::{DPadDown, DPadRight, DPadUp, South};
        let mut play = Play::new("paint");
        play.open();
        play.go(Row::Where);
        play.tap(DPadRight);
        play.tap(DPadDown);
        play.tap(South);
        play.go(Row::Pattern);
        play.tap(DPadRight);
        [DPadDown, DPadDown, South].into_iter().for_each(|button| play.tap(button));
        let paint = &play.designs().chosen[0].paint;
        assert_eq!((paint.parts[0].pattern, &paint.whole), (Some(Pattern::Splinter), &Coat::default()));
        play.tap(DPadRight);
        [DPadUp, DPadUp, South].into_iter().for_each(|button| play.tap(button));
        assert_eq!(play.designs().chosen[0].paint, Paint::default());
    }

    #[test]
    fn a_name_is_typed_and_nothing_else_hears_the_keys() {
        use GamepadButton::{DPadRight, DPadUp, South};
        let mut play = Play::new("name");
        play.open();
        play.go(Row::Name);
        play.tap(DPadRight);
        play.tap(DPadUp);
        play.tap(South);
        assert!(play.editor().typing.is_some());
        let key = |code: KeyCode, text: &str| KeyboardInput {
            key_code: code,
            logical_key: bevy::input::keyboard::Key::Character(text.into()),
            state: bevy::input::ButtonState::Pressed,
            text: (!text.is_empty()).then(|| text.into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        };
        for (code, text) in [(KeyCode::KeyQ, "q"), (KeyCode::KeyE, "é"), (KeyCode::KeyX, "x"), (KeyCode::Backspace, "")] {
            play.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(code);
            play.app.world_mut().write_message(key(code, text));
            play.app.update();
        }
        assert_eq!(play.designs().shown(0).marks.name.as_deref(), Some("Q"));
        assert_eq!((play.designs().chosen[0].marks.name.as_ref(), play.editor().who), (None, 0));
        play.app.world_mut().write_message(key(KeyCode::Enter, "\r"));
        play.app.update();
        assert_eq!(play.designs().chosen[0].marks.name.as_deref(), Some("Q"));
        assert!(play.editor().open && play.editor().typing.is_none());
    }

    #[test]
    fn every_row_has_the_choice_the_mech_already_has() {
        let designs = Designs::named(&[None, Some(Design::find("kestrel").unwrap())]);
        for (page, (who, part)) in
            (0..PAGES.len()).flat_map(|page| [(0, None), (1, None), (1, Some(Slot::Legs))].map(|on| (page, on)))
        {
            let at = |row| Editor { who, page, row, part, ..Editor::new() };
            for (row, kind) in at(0).rows().enumerate().filter(|(_, kind)| !matches!(kind, Row::Keep | Row::Picture | Row::Fight))
            {
                let choices = at(row).choices(&designs);
                assert_eq!(choices.iter().filter(|choice| choice.chosen).count(), 1, "{kind:?} of {part:?} of mech {who}");
            }
        }
    }
}
