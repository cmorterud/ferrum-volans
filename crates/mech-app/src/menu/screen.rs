//! What the menu shows on top of the picture. A page is put together anew whenever something on it
//! changes. What lights up, fades in or slides is moved along in every frame.

mod run;

use super::strip::{self, CARD, GAP, Long};
use super::view::{self, Pictures, SHAPE};
use super::{FIRST_COLUMN, Menu, Page, Press, Row, settings};
use crate::Draw;
use crate::NAME;
use crate::aces::billing;
use crate::bindings::{Act, Bindings, Key};
use crate::campaign::{self, Best, Campaign, Mark, MissionWon};
use crate::controls::Controls;
use crate::design::Designs;
use crate::interface::Cover;
use crate::letters::{BONE, DARK, FAINT, Letters, ORANGE, PLATE, PLATE_LIT};
use crate::online::{Online, Told};
use crate::pads::{self, Make};
use crate::sim::Fight;
use crate::survival::words as told_of;
use GamepadButton::{East, LeftTrigger, North, RightTrigger2, South, West};
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::ui::UiTransform;
use mech_sim::{Ace, Army, Level, Place, Target};
use settings::{Knobs, Reading};

const NOTHING: Color = Color::srgba(0.0, 0.0, 0.0, 0.0);

/// From the edge of the screen to what is on it.
const MARGIN: f32 = 84.0;
/// How far a row moves aside when it lights up, and a page comes in from.
const ASIDE: f32 = 22.0;
const FROM: f32 = 30.0;
/// Seconds a part of a page takes to come in, and from one part to the next.
const COMES_IN: f32 = 0.38;
const NEXT: f32 = 0.035;
/// How quickly something lights up and goes out, per second.
const LIGHTS: f32 = 16.0;
/// How high a line of the settings is.
const LINE: f32 = 39.0;
/// And how wide: there are two columns of them.
const COLUMN: f32 = 600.0;
/// The same for a line of free play.
const PICK: f32 = 50.0;
const PICKS: f32 = 580.0;
/// Seconds the picture of a place takes to cover the last one, and to give way to the place itself.
const COVERS: f32 = 0.22;
const GIVES_WAY: f32 = 0.7;

/// The page that is shown.
#[derive(Component)]
pub(super) struct Shown;

/// The picture of a place, over the whole screen.
#[derive(Component)]
pub(super) struct Still(Place);

#[derive(Component)]
pub(super) struct Veil;

/// What makes a part of a page light up.
#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    Never,
    /// The row is the one in use.
    Row(usize),
    /// The row's choice is the chosen one, whichever row is in use.
    Choice(usize, usize),
}

/// A part of a page, with its colors at rest and lit.
#[derive(Component, Clone, Copy)]
struct Part {
    on: On,
    /// Seconds after the page, or the place, came up.
    after: f32,
    /// It comes in anew with every place that is picked.
    of_place: bool,
    /// Of its letters or its picture, of what is behind them, and of its edge.
    ink: Option<[Color; 2]>,
    fill: Option<[Color; 2]>,
    edge: Option<[Color; 2]>,
}

impl Part {
    const fn new(on: On, after: f32) -> Self {
        Self { on, after, of_place: false, ink: None, fill: None, edge: None }
    }

    const fn ink(self, rest: Color, lit: Color) -> Self {
        Self { ink: Some([rest, lit]), ..self }
    }

    const fn fill(self, rest: Color, lit: Color) -> Self {
        Self { fill: Some([rest, lit]), ..self }
    }

    const fn edge(self, rest: Color, lit: Color) -> Self {
        Self { edge: Some([rest, lit]), ..self }
    }

    const fn of_place(self) -> Self {
        Self { of_place: true, ..self }
    }
}

/// Moves to the right by this much when it is lit, and comes in from the left.
#[derive(Component)]
struct Slides(f32);

/// The mark next to the row in use, which grows from nothing.
#[derive(Component)]
struct Marker;

/// A line that is drawn from the left, so many seconds after the page came up.
#[derive(Component)]
struct Drawn(f32);

/// A light that runs along while something is being got ready.
#[derive(Component)]
struct Runner;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (draw, light, cross_out, strip::roll, cover).chain().in_set(Draw::Hud));
}

pub fn build(mut commands: Commands, pictures: Res<Pictures>) {
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    commands.spawn((Cover, GlobalZIndex(1), Node { overflow: Overflow::clip(), ..whole.clone() })).with_children(|stills| {
        for (place, [picture, _]) in view::SHOWN.into_iter().zip(&pictures.places) {
            let image = ImageNode {
                image: picture.clone(),
                image_mode: NodeImageMode::Stretch,
                color: Color::WHITE.with_alpha(0.0),
                ..default()
            };
            stills.spawn((Still(place), image, whole.clone(), Visibility::Hidden));
        }
    });
    commands.spawn((Cover, Veil, GlobalZIndex(100), whole, BackgroundColor(Color::BLACK), Visibility::Hidden));
}

/// All that a page depends on.
#[derive(Clone, PartialEq)]
struct Shows {
    page: Page,
    flown: bool,
    home: Page,
    /// The way to the fight is what there is to see, and whether it may be cut short.
    flight: Option<bool>,
    row: usize,
    place: Place,
    fight: Fight,
    level: Level,
    /// How far the player is with the campaign, on the pages that say so.
    board: Option<Board>,
    /// What was just won.
    won: Option<MissionWon>,
    target: Target,
    rival: Option<Ace>,
    army: Army,
    goals: bool,
    /// Whether a duel is one of nothing but blades, and whether those can parry.
    sabers: bool,
    parries: bool,
    /// Who is being fought, under a pause, and which of their mechs they have.
    against: Option<(Ace, u32)>,
    /// What is being fought, under a pause.
    now: Fight,
    designs: [String; 2],
    /// Whether it is about the campaign, and which of the mechs the player flies.
    campaign: bool,
    flies: usize,
    /// Whether the way to another mech is to change this one in the middle of the fight.
    rebuilds: bool,
    /// What is written on the player's mech, if anything is.
    own_name: Option<String>,
    settings: Vec<Reading>,
    /// The gamepad in the player's hands, and whether one has gone in the middle of the fight.
    pad: Option<Make>,
    lost_pad: bool,
    /// What came of what was picked last.
    said: String,
    /// The fights that there are to watch again: what each is called, how long it is, and what else there is to say.
    films: Vec<[String; 3]>,
    /// A fight waits for whoever is watching one.
    on_hold: bool,
    /// Whether the way leads to a fight with somebody at another copy, and what its pages show.
    online: bool,
    meeting: Option<Meeting>,
    /// How far a survival run is, on its pages.
    run: Option<run::Journey>,
    /// The keys, which of a row's two is in use, whether it waits for another, and what came of that.
    keys: Option<(Bindings, usize, bool, String)>,
}

/// All that is on show of the way to somebody at another copy of the game.
#[derive(Clone, Default, PartialEq)]
struct Meeting {
    told: Told,
    /// Somebody is being looked for.
    calls: bool,
    /// The row in use is being written in.
    typing: bool,
    address: String,
    /// What the other one is going to read of the player.
    pilot: String,
    said: String,
}

/// All that is on show of the campaign.
#[derive(Clone, PartialEq)]
struct Board {
    /// The best that was done at each stop.
    best: Vec<Option<Best>>,
    /// Which stops aren't open yet, and what has to be won for that.
    waits: Vec<Option<Fight>>,
    /// The same for the mechs.
    mechs: Vec<Option<Fight>>,
    /// In the order of [`campaign::LIST`].
    crossed_out: Vec<bool>,
    /// Those of [`campaign::UNTOLD`] who are known by now, and whether they are crossed out as well.
    untold: Vec<(Ace, bool)>,
    next: Option<Fight>,
    over: bool,
}

impl Board {
    fn new(campaign: &Campaign) -> Self {
        Self {
            best: campaign::route().map(|fight| campaign.best(fight)).collect(),
            waits: campaign::route().map(|fight| campaign.waits_for(fight)).collect(),
            mechs: (0..campaign::mechs().len()).map(|at| campaign.mech_waits_for(at)).collect(),
            crossed_out: campaign::LIST.iter().map(|(ace, _)| campaign.is_crossed_out(*ace)).collect(),
            untold: campaign.untold().map(|ace| (ace, campaign.is_crossed_out(ace))).collect(),
            next: campaign.next(),
            over: campaign.is_over(),
        }
    }

    fn best(&self, fight: Fight) -> Option<Best> {
        self.best[campaign::number(fight)?]
    }

    fn waits_for(&self, fight: Fight) -> Option<Fight> {
        self.waits[campaign::number(fight)?]
    }
}

impl Shows {
    /// A key, or the button that does the same.
    fn is(&self, key: &'static str, button: GamepadButton) -> &'static str {
        self.pad.map_or(key, |make| make.sign(button))
    }

    fn rows(&self) -> &'static [Row] {
        self.page.rows(self.fight, self.flown)
    }
}

/// What a level is called, and what it is like in this kind of fight.
fn level(level: Level, fight: Fight) -> (&'static str, &'static str, &'static str) {
    let battle = matches!(fight, Fight::Battle { .. } | Fight::Together { .. });
    let mission = matches!(fight, Fight::Mission(kind) if !kind.is_a_duel());
    let run = fight.run().is_some();
    match level {
        Level::Easy if run => ("Easy", "Run: easy", "Hits cost you less, and everybody you meet gives you time"),
        Level::Normal if run => ("Normal", "Run: normal", "You won't get through on armor alone, so pick well"),
        Level::Hard if run => ("Hard", "Run: hard", "Everybody aims well, and few get to the end"),
        Level::Easy if mission => ("Easy", "Mission: easy", "Hits cost you much less, so there is time to look round"),
        Level::Normal if mission => ("Normal", "Mission: normal", "You can take a few hits, but not all of them"),
        Level::Hard if mission => ("Hard", "Mission: hard", "Hits cost you a lot, so don't count on taking many"),
        Level::Easy if battle => ("Easy", "Bots: easy", "Few of them aim at you, and they often miss"),
        Level::Normal if battle => ("Normal", "Bots: normal", "Some of them aim at you, and more the deeper in you go"),
        Level::Hard if battle => ("Hard", "Bots: hard", "They aim well, and only at the edge are you spared the most of it"),
        Level::Easy => ("Easy", "Bot: easy", "It gives you time, and often misses"),
        Level::Normal => ("Normal", "Bot: normal", "A fair fight, with pauses to strike back in"),
        Level::Hard => ("Hard", "Bot: hard", "It aims well and never lets up"),
    }
}

/// The same for what there is to practice on.
fn target(target: Target) -> (&'static str, &'static str, &'static str) {
    match target {
        Target::Moves => {
            ("Target moves", "Target: moves", "It flies about and dodges. Your nerve and your core fill by themselves")
        }
        Target::Stands => ("Target stands", "Target: still", "It stays where it is. Your nerve and your core fill by themselves"),
    }
}

/// The same for the light mechs on the other side of a battle.
fn army(army: Army) -> (&'static str, &'static str) {
    match army {
        Army::Mixed => ("Mixed army", "A few kinds that nobody pilots"),
        Army::Rockets => ("Lances and rockets", "The same light mechs as on your side"),
    }
}

/// The same for what else there is to a battle.
fn goals(goals: bool) -> (&'static str, &'static str) {
    if goals {
        ("Relays and siege guns", "Take relays to call down your gun, and break theirs before it fires")
    } else {
        ("None", "It is only about wearing the other side down")
    }
}

/// The same for who a duel is against.
fn rival(shows: &Shows) -> (&'static str, String) {
    match shows.rival {
        None => ("The bot", format!("In the {}", shows.designs[1])),
        Some(ace) => (billing(ace).name, billing(ace).fights.into()),
    }
}

/// The same for the kind of fight.
fn kind(fight: Fight) -> (&'static str, String) {
    match fight {
        Fight::Duel => ("Duel", "One enemy in a full mech".into()),
        Fight::Battle { full, light } => ("Battle", format!("{full} full mechs and {light} light ones on each side")),
        Fight::Practice => ("Practice", "A target that never attacks".into()),
        Fight::Lesson => ("First flight", "Learn the moves".into()),
        Fight::Online => ("Duel", "You against your friend. It goes by what the host picked".into()),
        Fight::Together { full, light } => {
            let about =
                format!("Side by side, in a battle of {full} full mechs and {light} light ones on each side. The host picks");
            ("Battle together", about)
        }
        Fight::Roam => ("Free roam", "Nobody else is there, so take a look around".into()),
        Fight::Run(_) => ("Survival", "Fight after fight".into()),
        Fight::Mission(_) | Fight::Hunt(_) => ("Mission", view::briefing(fight).name.into()),
    }
}

/// What the player flies, for the middle of a sentence.
fn own(shows: &Shows) -> String {
    match campaign::mechs().get(shows.flies) {
        Some(mech) => format!("the {}", mech.design.name),
        None => "your own build".into(),
    }
}

/// What is written in a row, with a mark where the next letter goes.
fn written(meeting: &Meeting, text: &str, in_use: bool) -> String {
    if meeting.typing && in_use { format!("{text}_") } else { text.into() }
}

/// All that is picked on the page with the options, in one line.
fn picked(shows: &Shows) -> String {
    let level = level(shows.level, shows.fight).0.to_lowercase();
    match shows.fight {
        Fight::Duel => {
            let weapons = if shows.sabers { ", blades only" } else { "" };
            format!("{}, {level}{weapons}", rival(shows).0)
        }
        Fight::Battle { .. } => format!("{}, {level}", army(shows.army).0),
        Fight::Practice => target(shows.target).0.into(),
        _ => String::new(),
    }
}

/// The same for what a duel is fought with.
fn weapons(shows: &Shows) -> (&'static str, String) {
    let about = match (shows.sabers, shows.parries) {
        (false, _) => return ("All weapons", "Everything that both mechs carry".into()),
        (true, true) => {
            let parries = shows.is("right click", LeftTrigger);
            format!("No guns for either of you. Blades never go out, and {parries} parries")
        }
        (true, false) => "No guns for either of you, and blades never go out".into(),
    };
    ("Blades only", about)
}

fn draw(
    mut commands: Commands,
    menu: Res<Menu>,
    editor: Res<crate::editor::Editor>,
    designs: Res<Designs>,
    knobs: Knobs,
    controls: Res<Controls>,
    letters: Res<Letters>,
    (pictures, online): (Res<Pictures>, Option<Res<Online>>),
    old: Query<Entity, With<Shown>>,
    mut before: Local<Option<Shows>>,
) {
    let now = menu.page.filter(|_| !editor.is_open()).map(|page| Shows {
        page,
        flown: menu.flown,
        home: menu.home,
        flight: (page == Page::Starting && menu.flying).then(|| menu.is_live()),
        row: menu.row,
        place: menu.place,
        fight: menu.about(),
        level: menu.level,
        board: tells_of_the_campaign(page).then(|| Board::new(&knobs.campaign)),
        won: menu.won.clone().filter(|_| page == Page::Won),
        target: menu.target,
        rival: menu.rival,
        army: menu.army,
        goals: menu.goals,
        sabers: menu.sabers,
        parries: knobs.sim.world.tuning.parries(),
        against: knobs.sim.ace().map(|rival| (rival.ace, rival.beaten)),
        now: knobs.sim.fight(),
        designs: [designs.own(), &designs.chosen[1]].map(|design| design.name.clone()),
        campaign: menu.in_campaign(),
        flies: menu.flies(&knobs.campaign),
        rebuilds: menu.may_rebuild(),
        own_name: designs.chosen[0].marks.name.clone().filter(|name| !name.trim().is_empty()),
        settings: match page {
            Page::Settings => settings::ALL.iter().map(|(setting, _)| knobs.read(*setting)).collect(),
            _ => Vec::new(),
        },
        pad: menu.pad,
        lost_pad: controls.lost_pad,
        said: menu.said.clone(),
        films: match page {
            Page::Replays(_) => super::films(&knobs.recorder, &knobs.shelf).map(|(_, said)| said).collect(),
            _ => Vec::new(),
        },
        on_hold: menu.on_hold.is_some(),
        online: menu.online,
        meeting: matches!(page, Page::Online | Page::Host | Page::Join).then(|| Meeting {
            told: online.as_ref().map(|online| online.told()).unwrap_or_default(),
            calls: menu.calls.is_some(),
            typing: menu.typing,
            address: menu.joins.clone(),
            pilot: if menu.typing { menu.pilot.clone() } else { crate::online::called(&menu, &designs) },
            said: menu.said.clone(),
        }),
        run: matches!(page, Page::Run | Page::RunOn | Page::Offers(_) | Page::RunOver { .. }).then(|| {
            let level = menu.about().run().filter(|_| page != Page::Run).map_or(menu.level, |stage| stage.level);
            run::Journey::new(&knobs.run, level, knobs.sim.own_tuning().run_repair.to_num::<f32>() / 100.0)
        }),
        keys: (page == Page::Keys).then(|| (knobs.bindings.clone(), menu.slot, menu.is_asking(), menu.said.clone())),
    });
    if *before == now {
        return;
    }
    before.clone_from(&now);
    for old in &old {
        commands.entity(old).despawn();
    }
    let Some(shows) = now else { return };
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect::axes(px(MARGIN), px(58)),
        ..default()
    };
    commands.spawn((Shown, Cover, GlobalZIndex(3), whole, shade(&shows))).with_children(|page| {
        let letters = &*letters;
        match shows.page {
            Page::Title => title(page, letters, &shows),
            Page::FreePlay => free_play(page, letters, &shows),
            Page::Places => places(page, letters, &shows, &pictures),
            Page::Options => options(page, letters, &shows),
            Page::Online => online_fight(page, letters, &shows),
            Page::Host => host(page, letters, &shows),
            Page::Join => join(page, letters, &shows),
            Page::Mission => mission(page, letters, &shows, &pictures),
            Page::Settings => settings_page(page, letters, &shows),
            Page::Keys => keys_page(page, letters, &shows),
            Page::Pad(make) => buttons_page(page, letters, &shows, make),
            Page::Pause => pause(page, letters, &shows),
            Page::Flown => flown(page, letters, &shows),
            Page::Won => won(page, letters, &shows),
            Page::Run | Page::RunOn => run::run(page, letters, &shows),
            Page::Offers(_) => run::offers(page, letters, &shows),
            Page::RunOver { .. } => run::over(page, letters, &shows),
            Page::Mechs => mechs(page, letters, &shows),
            Page::Starting => starting(page, letters, &shows),
            Page::Replays(_) => replays(page, letters, &shows),
            Page::Replay => replay(page, letters, &shows),
        }
    });
}

/// Darkens the picture where the words are, and leaves the rest of it alone.
fn shade(shows: &Shows) -> BackgroundGradient {
    let dark = |alpha: f32| DARK.with_alpha(alpha);
    let left = |most: f32, until: f32| {
        let stops = vec![
            ColorStop::percent(dark(most), 0.0),
            ColorStop::percent(dark(most * 0.72), until * 0.5),
            ColorStop::percent(dark(0.0), until),
        ];
        Gradient::from(LinearGradient::to_right(stops))
    };
    // Under the list of names.
    let right = || {
        let stops = vec![ColorStop::percent(dark(0.8), 0.0), ColorStop::percent(dark(0.0), 40.0)];
        Gradient::from(LinearGradient::to_left(stops))
    };
    let up = |most: f32, until: f32| {
        let stops = vec![
            ColorStop::percent(dark(most), 0.0),
            ColorStop::percent(dark(most * 0.6), until * 0.5),
            ColorStop::percent(dark(0.0), until),
        ];
        Gradient::from(LinearGradient::to_top(stops))
    };
    BackgroundGradient(match shows.page {
        // That is to be seen, so no darker than the words need it.
        Page::Starting if shows.flight.is_some() => vec![up(0.62, 34.0)],
        Page::Title => vec![left(0.9, 62.0), up(0.7, 34.0)],
        Page::Settings => vec![left(0.95, 160.0)],
        Page::Keys | Page::Pad(_) => vec![left(0.95, 160.0)],
        Page::Pause | Page::Flown | Page::Replay | Page::Replays(_) => vec![left(0.94, 72.0)],
        Page::Mechs => vec![left(0.94, 62.0)],
        Page::Won => vec![left(0.94, 72.0), right()],
        Page::Run | Page::RunOn => vec![left(0.94, 74.0), up(0.7, 34.0)],
        Page::RunOver { .. } => vec![left(0.94, 72.0)],
        Page::FreePlay | Page::Options | Page::Online => vec![left(0.92, 66.0), up(0.7, 34.0)],
        // There is more to read on these.
        Page::Host | Page::Join => vec![left(0.94, 86.0), up(0.7, 34.0)],
        Page::Places | Page::Mission | Page::Offers(_) | Page::Starting => vec![left(0.86, 62.0), up(0.92, 62.0)],
    })
}

fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexStart, row_gap: px(gap), ..default() }
}

/// Words that only come in.
fn words(text: impl Into<String>, color: Color, after: f32) -> impl Bundle {
    (Text::new(text), TextColor(NOTHING), Part::new(On::Never, after).ink(color, color), Slides(0.0), UiTransform::default())
}

fn title(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    page.spawn(column(0.0)).with_children(|name| {
        for (line, word) in NAME.split_whitespace().enumerate() {
            name.spawn((words(word.to_uppercase(), BONE, line as f32 * 0.07), letters.name(118.0)));
        }
    });
    page.spawn(column(20.0)).with_children(|low| {
        rows(low, letters, shows, 0.16);
        foot(low, letters, shows);
    });
}

fn pause(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let name = match shows.now {
        Fight::Mission(_) | Fight::Hunt(_) => view::briefing(shows.now).name,
        _ => view::showing(shows.place).name,
    };
    let against = match shows.now {
        Fight::Duel => match shows.against {
            Some((ace, _)) => format!("Against {}", billing(ace).name),
            None => format!("Against the {}", shows.designs[1]),
        },
        Fight::Battle { full, light } => format!("{full} full mechs and {light} light ones on each side"),
        Fight::Practice => format!("Practice range, with the {} as the target", shows.designs[1]),
        Fight::Lesson => "First flight".into(),
        Fight::Online => "Online duel".into(),
        Fight::Together { full, light } => format!("A battle for two, {full} full mechs and {light} light ones on each side"),
        Fight::Roam => "Free roam".into(),
        Fight::Mission(_) => "Mission".into(),
        Fight::Hunt(_) => "Hunt".into(),
        Fight::Run(stage) => format!("{}: {}", told_of::number(stage), told_of::trial(stage.trial())[0]),
    };
    page.spawn(column(10.0)).with_children(|top| {
        top.spawn((words(name.to_uppercase(), BONE, 0.0), letters.name(84.0)));
        let still =
            if shows.now.is_online() { "The fight goes on, and your mech just stands there" } else { "Everything stands still" };
        top.spawn((words(format!("{against}. {still}."), FAINT, 0.05), letters.plain(24.0)));
        // Nobody has all of it in mind in the middle of a fight.
        if let Some(stage) = shows.now.run() {
            top.spawn(Node { height: px(10), ..default() });
            for upgrade in stage.carried.upgrades.iter() {
                let [name, about] = told_of::upgrade(upgrade);
                top.spawn(Node { column_gap: px(14), ..default() }).with_children(|line| {
                    line.spawn((words(name, ORANGE, 0.08), letters.strong(21.0), Node { width: px(150), ..default() }));
                    line.spawn((words(about, BONE.with_alpha(0.86), 0.08), letters.plain(21.0)));
                });
            }
        }
        if shows.lost_pad {
            let gone = "The controller has gone. Connect it again, or go on with the keys and the mouse.";
            top.spawn((words(gone, ORANGE, 0.05), letters.strong(24.0)));
        }
    });
    page.spawn(column(20.0)).with_children(|low| {
        rows(low, letters, shows, 0.08);
        foot(low, letters, shows);
    });
}

/// The fights that there are to watch again.
fn replays(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    page.spawn(column(10.0)).with_children(|top| {
        top.spawn((words("REPLAYS", BONE, 0.0), letters.name(84.0)));
        let about = "The last two fights are always here. The ones that you keep stay.";
        top.spawn((words(about, FAINT, 0.05), letters.plain(24.0)));
    });
    page.spawn(column(20.0)).with_children(|low| {
        low.spawn(column(5.0)).with_children(|list| {
            for (index, [name, long, _]) in shows.films.iter().enumerate() {
                film(list, letters, index, name, long, 0.08 + index as f32 * NEXT);
            }
            row_of_words(list, letters, shows.films.len(), "Back", 0.08 + shows.films.len() as f32 * NEXT);
        });
        foot(low, letters, shows);
    });
}

/// A line with a fight, and how long it is.
fn film(list: &mut ChildSpawnerCommands, letters: &Letters, index: usize, name: &str, long: &str, after: f32) {
    let part = Part::new(On::Row(index), after);
    let line = Node {
        width: px(PICKS),
        height: px(LINE + 4.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect::horizontal(px(19)),
        ..default()
    };
    let ink = || (TextColor(NOTHING), part.ink(FAINT, BONE), TextLayout::no_wrap());
    list.spawn((Press::Row(index), line, part.fill(PLATE.with_alpha(0.78), PLATE_LIT), BackgroundColor(NOTHING))).with_children(
        |line| {
            line.spawn((Text::new(name), letters.strong(25.0), ink()));
            line.spawn((Text::new(long), letters.plain(22.0), ink()));
        },
    );
}

/// Over a fight that is watched again and stands still.
fn replay(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    page.spawn(column(10.0)).with_children(|top| {
        top.spawn((words("REPLAY", BONE, 0.0), letters.name(84.0)));
        let waits = if shows.on_hold { ". Your fight waits for you" } else { "" };
        top.spawn((words(format!("{}{waits}.", view::showing(shows.place).name), FAINT, 0.05), letters.plain(24.0)));
    });
    page.spawn(column(20.0)).with_children(|low| {
        rows(low, letters, shows, 0.08);
        foot(low, letters, shows);
    });
}

/// Whether anything on this page depends on how far the campaign is.
fn tells_of_the_campaign(page: Page) -> bool {
    matches!(page, Page::Title | Page::Mission | Page::Mechs | Page::Won | Page::Flown)
}

/// What there is to do for whoever knows all the moves.
fn flown(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    page.spawn(column(10.0)).with_children(|top| {
        top.spawn((words("WELL FLOWN", BONE, 0.0), letters.name(118.0)));
        top.spawn((words("Those are the moves. Now for somebody who means it.", FAINT, 0.05), letters.plain(24.0)));
    });
    page.spawn(column(20.0)).with_children(|low| {
        rows(low, letters, shows, 0.08);
        foot(low, letters, shows);
    });
}

/// What a row is called on the pages that are plain lists, and what it is for.
fn called(row: Row, shows: &Shows) -> (&'static str, String) {
    match row {
        Row::FirstFlight if shows.flown => ("First flight", "Learn each move by flying it. About three minutes".into()),
        Row::FirstFlight => {
            ("First flight", "New here? Learn each move by flying it. About three minutes, and you can skip any".into())
        }
        Row::FirstDuel => ("First duel", "One enemy, at its easiest, right here".into()),
        Row::SkipMove => ("Skip this move", "On to the next one".into()),
        Row::FreePlay => {
            let what = match shows.fight {
                Fight::Battle { .. } => "a battle",
                Fight::Practice => "practice",
                Fight::Roam => "free roam",
                _ => "a duel",
            };
            ("Free play", format!("Right into {what}, or change the place, the fight and your mech first"))
        }
        Row::Campaign => ("Campaign", where_it_stands(shows)),
        Row::Survival => {
            ("Survival", "Fight after fight with what is left of your mech, and something to pick after each".into())
        }
        Row::NewRun if shows.page == Page::RunOn => ("New run", "Gives up the one that you are on".into()),
        Row::NewRun => ("New run", "From the first fight, in other places and against others".into()),
        Row::Go if matches!(shows.page, Page::RunOver { .. }) => {
            ("Fly on", "It doesn't have to end here. Everybody gets better from now on".into())
        }
        Row::Go if shows.page == Page::RunOn => ("Continue", "Right where you left it".into()),
        Row::Go if shows.page == Page::Run => {
            ("Launch", "You can leave at any time. It goes on from the fight that you left".into())
        }
        Row::Offer(_) => ("", String::new()),
        Row::Online => ("Online", "A duel against a friend at another computer, or a battle with them on your side".into()),
        Row::Host => ("Host", "Wait for your friend here. The game says what they have to type".into()),
        Row::Join => ("Join", "Go to your friend, who hosts".into()),
        Row::Pilot => {
            let typing = shows.meeting.as_ref().is_some_and(|meeting| meeting.typing);
            let how = if typing { "Type it, and then press Enter" } else { "What your friend reads over your mech" };
            ("Your name", how.into())
        }
        Row::Address if shows.pad.is_some() => ("Address", "What it says on your friend's screen. That takes a keyboard".into()),
        Row::Address => ("Address", format!("What it says on your friend's screen. {PASTE} pastes it")),
        Row::Knock if shows.meeting.as_ref().is_some_and(|meeting| meeting.calls) => {
            ("Stop looking", "Give up on this address".into())
        }
        Row::Knock => ("Join", "It keeps trying until they are there".into()),
        Row::Copy => ("Copy address", "To paste it into a message to your friend".into()),
        Row::Next
            if shows.page == Page::Flown
                && shows.board.as_ref().is_some_and(|board| board.next == Some(campaign::numbered(0))) =>
        {
            let next = campaign::numbered(0);
            ("First mission", format!("{}. {}", view::briefing(next).name, campaign::heading(next)))
        }
        Row::Next => match shows.board.as_ref().and_then(|board| board.next) {
            Some(next) if shows.board.as_ref().is_some_and(|board| board.over) => {
                ("Fly on", format!("{}, on hard. {}", view::briefing(next).name, campaign::heading(next)))
            }
            Some(next) => ("Next mission", format!("{}. {}", view::briefing(next).name, campaign::heading(next))),
            None => ("Campaign", "Every mission is won on hard. Fly any of them again".into()),
        },
        Row::YourMech if shows.rebuilds => ("Hangar", "Change what you fly, and go on with this fight".into()),
        Row::YourMech if shows.page == Page::Pause => {
            ("Other mech", format!("You fly {}. Leave this fight to pick another", own(shows)))
        }
        Row::YourMech if matches!(shows.page, Page::FreePlay | Page::Online | Page::Mission | Page::Run) => {
            let about = campaign::mechs().get(shows.flies).map_or("What you built in the hangar", |mech| mech.prize.about);
            ("Mech", about.into())
        }
        Row::YourMech => ("Other mech", format!("You fly {}. Pick another", own(shows))),
        Row::Hangar => ("Hangar", "Build one of your own, piece by piece, and paint it".into()),
        Row::Settings => ("Settings", "Sound, controls and picture".into()),
        Row::Quit => ("Quit", "Back to the desktop".into()),
        Row::Resume => ("Resume", "Go on where you stopped".into()),
        Row::Restart if shows.page == Page::Won => ("Fly it again", "From the beginning, for the marks that are missing".into()),
        Row::Restart => ("Restart", "From the beginning, in the same place".into()),
        Row::Leave if shows.now.run().is_some() && shows.page == Page::Pause => {
            ("Main menu", "The run waits for you, from the beginning of this fight".into())
        }
        Row::Leave => ("Main menu", "Leave this place".into()),
        Row::Keys if shows.pad.is_some() => ("", "What every button does in a fight".into()),
        Row::Keys => ("", "Pick your own key for everything in a fight".into()),
        Row::AsNew => ("Reset all", "Puts every key back to what it is in a new game".into()),
        Row::Back if shows.page == Page::Host => ("Stop waiting", "Nobody can join after that".into()),
        Row::Back if shows.page == Page::Join => ("Back", "The address is kept for the next time".into()),
        Row::Back if shows.page == Page::Options => ("Back", "All of it is kept for the next time".into()),
        Row::Back => ("Back", "Your settings are kept".into()),
        Row::Level => {
            let (_, name, about) = level(shows.level, if shows.page == Page::Pause { shows.now } else { shows.fight });
            (name, about.into())
        }
        Row::Weapons => ("Weapons", weapons(shows).1),
        Row::Rival => ("Enemy", rival(shows).1),
        Row::Army => ("Enemy army", army(shows.army).1.into()),
        Row::Goals => ("Goals", goals(shows.goals).1.into()),
        Row::Target => {
            let (_, name, about) = target(shows.target);
            (name, about.into())
        }
        Row::Place if shows.page == Page::FreePlay => {
            ("Place", format!("{} shows all {} of them", shows.is("Enter", South), Place::ALL.len()))
        }
        Row::Place if shows.page == Page::Online => ("Place", "Where the two of you fight, if you host".into()),
        Row::Fight => ("Fight", kind(shows.fight).1),
        Row::Options => {
            let about = match shows.fight {
                Fight::Duel => "Who the enemy is, how well they play, and what you both fight with",
                Fight::Battle { .. } => "Who the enemy army is, what you fight over, and how well everybody plays",
                _ => "What the target does, and the first flight, to learn the moves again",
            };
            ("More options", about.into())
        }
        Row::Replays => ("Replays", "Watch your last fights again from any side, and those that you kept".into()),
        Row::Watch => {
            ("Watch replay", "This fight from its beginning, with a free camera. You can go on with it after that".into())
        }
        Row::FromStart => ("From the start", "Once more from its beginning".into()),
        Row::KeepIt => ("Keep it", "Under Replays in the main menu, until you remove it".into()),
        Row::Out if shows.on_hold => ("Back to the fight", "Right where you left it".into()),
        Row::Out => ("Back", "To the other replays".into()),
        Row::Film(from_last) => {
            let which = shows.films.len().saturating_sub(from_last);
            ("", shows.films.get(which).map_or(String::new(), |[.., about]| about.clone()))
        }
        // What there is to say stands on the page already.
        Row::Go if shows.page == Page::FreePlay => ("Launch", "With everything as you had it the last time".into()),
        Row::Mech(_) | Row::Place | Row::Mission | Row::Go | Row::Setting(_) | Row::Key(_) => ("", String::new()),
    }
}

/// What a launch leads to.
fn go(shows: &Shows) -> String {
    let level = level(shows.level, shows.fight).0.to_lowercase();
    match shows.fight {
        Fight::Duel => {
            let (who, with) = (rival(shows).0, if shows.sabers { ", with nothing but blades" } else { "" });
            format!("A duel with {}, on {level}{with}", if shows.rival.is_none() { "the bot" } else { who })
        }
        Fight::Battle { .. } => format!("{}, on {level}", kind(shows.fight).1),
        _ => kind(shows.fight).1,
    }
}

/// How far the campaign is, in one line.
fn where_it_stands(shows: &Shows) -> String {
    let Some(board) = &shows.board else { return String::new() };
    match board.next {
        None => "Every mission is won on hard".into(),
        Some(next) if board.over => {
            format!("Every mission is won. Fly on, on hard: {} is next", view::briefing(next).name)
        }
        Some(next) if campaign::number(next) == Some(0) => {
            "The war is over. Eight pilots won't stop, and you have the list with their names".into()
        }
        Some(next) => format!("{}. {} is next", campaign::heading(next), view::briefing(next).name),
    }
}

/// A plain list of large words.
fn rows(under: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows, after: f32) {
    under.spawn(column(2.0)).with_children(|list| {
        for (index, row) in shows.rows().iter().enumerate() {
            row_of_words(list, letters, index, called(*row, shows).0, after + index as f32 * NEXT);
        }
    });
}

fn row_of_words(list: &mut ChildSpawnerCommands, letters: &Letters, index: usize, name: &str, after: f32) {
    let line = Node { width: px(430), height: px(58), align_items: AlignItems::Center, ..default() };
    list.spawn((Press::Row(index), line)).with_children(|line| {
        let mark =
            Node { position_type: PositionType::Absolute, left: px(0), top: px(8), bottom: px(8), width: px(7), ..default() };
        line.spawn((
            Marker,
            mark,
            UiTransform::default(),
            Part::new(On::Row(index), after).fill(NOTHING, ORANGE),
            BackgroundColor(NOTHING),
        ));
        line.spawn((
            Text::new(name.to_uppercase()),
            letters.strong(46.0),
            LetterSpacing::Px(1.0),
            TextColor(NOTHING),
            Part::new(On::Row(index), after).ink(FAINT, BONE),
            Slides(ASIDE),
            UiTransform::default(),
        ));
    });
}

/// What the row in use is for, and which keys there are.
fn foot(under: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let row = shows.rows().get(shows.row).map_or(String::new(), |row| called(*row, shows).1);
    let row = if shows.said.is_empty() { row } else { shows.said.clone() };
    let (pick, back) = (shows.is("Enter", South), shows.is("Esc", East));
    let keys = match shows.page {
        Page::Title => format!("{pick}  pick"),
        Page::Pause => format!("{pick}  pick        {back}  resume"),
        Page::Mechs => format!("{pick}  fly this one        {}  hangar        {back}  back", shows.is("Tab", North)),
        Page::Flown | Page::Won => format!("{pick}  pick        {back}  main menu"),
        Page::FreePlay | Page::Run => format!("{pick}  pick        Left and right  change        {back}  back"),
        Page::RunOn => format!("{pick}  pick        {back}  back"),
        Page::Offers(_) => format!("Left and right  look at them        {pick}  take it and go on        {back}  main menu"),
        Page::RunOver { .. } => format!("{pick}  pick        {back}  main menu"),
        Page::Places => format!("Left and right  look at them        {pick}  pick        {back}  back"),
        Page::Mission => format!("Left and right  other missions        {pick}  launch        {back}  back"),
        Page::Pad(_) => format!("{back}  back"),
        Page::Replays(_) => format!("{pick}  watch        {}  remove        {back}  back", shows.is("Delete", West)),
        Page::Replay => format!("{pick}  pick        {back}  go on"),
        Page::Host => format!("{pick}  pick        {back}  stop waiting"),
        Page::Join if shows.meeting.as_ref().is_some_and(|meeting| meeting.typing) => format!("{pick}  join        {back}  back"),
        Page::Join => format!("{pick}  pick        {back}  back"),
        Page::Online => format!("{pick}  pick        Left and right  change        {back}  back"),
        _ => format!("Left and right  change        {back}  back"),
    };
    under.spawn(column(6.0)).with_children(|foot| {
        // Where any row has something to say there is always room for it, so that nothing on the page moves.
        if !row.is_empty() || shows.rows().iter().any(|row| !called(*row, shows).1.is_empty()) {
            foot.spawn((words(if row.is_empty() { " ".into() } else { row }, BONE, 0.2), letters.plain(21.0)));
        }
        foot.spawn((words(keys, FAINT, 0.24), letters.plain(17.0)));
    });
}

/// The way into a fight, and under it one line for each thing that can be changed about it.
fn free_play(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let shown = view::showing(shows.place);
    page.spawn(column(12.0)).with_children(|top| name_of_place(top, letters, &shown));
    page.spawn(column(20.0)).with_children(|low| {
        low.spawn(column(5.0)).with_children(|list| {
            for (index, row) in shows.rows().iter().enumerate() {
                let after = 0.08 + index as f32 * NEXT;
                let own = campaign::mechs().get(shows.flies).map(|mech| mech.design.name.as_str());
                let (value, turns) = match row {
                    Row::Go => {
                        let part = Part::new(On::Row(index), after).fill(ORANGE.with_alpha(0.7), ORANGE);
                        let node = Node { width: px(PICKS), margin: UiRect::bottom(px(9)), ..plate_of(PICKS) };
                        plate_in(list, letters, Press::Row(index), part, ["Launch", &go(shows)], [BONE, Color::WHITE], node);
                        continue;
                    }
                    Row::Place => (shown.name.into(), true),
                    Row::Fight => (kind(shows.fight).0.into(), true),
                    Row::YourMech => (own.unwrap_or("Your own build").into(), false),
                    _ => (picked(shows), false),
                };
                line_to_pick(list, letters, index, called(*row, shows).0, &value, turns, after);
            }
        });
        foot(low, letters, shows);
    });
}

/// The keys that paste, as the system calls them.
const PASTE: &str = if cfg!(target_os = "macos") { "Cmd V" } else { "Ctrl V" };

/// What stands over the pages to meet somebody online.
fn over(
    page: &mut ChildSpawnerCommands,
    letters: &Letters,
    small: &str,
    name: &str,
    about: &str,
    more: impl FnOnce(&mut ChildSpawnerCommands),
) {
    page.spawn(column(10.0)).with_children(|top| {
        top.spawn((words(small, ORANGE, 0.0), letters.strong(26.0)));
        top.spawn((words(name, BONE, 0.0), letters.name(104.0)));
        let narrow = Node { max_width: px(700), ..default() };
        top.spawn((words(about, BONE.with_alpha(0.86), 0.05), letters.plain(24.0), narrow));
        more(top);
    });
}

/// How it stands with whoever is looked for: the first line says it, and the rest what to do about it.
fn how_it_stands(under: &mut ChildSpawnerCommands, letters: &Letters, told: &Told) {
    let node = |top: f32| Node { max_width: px(760), margin: UiRect::top(px(top)), ..default() };
    for (at, says) in told.says.iter().enumerate() {
        let ink = if told.alarm { ORANGE } else { BONE };
        if at == 0 {
            under.spawn((words(says, ink, 0.1), letters.strong(27.0), node(16.0)));
        } else {
            under.spawn((words(says, BONE.with_alpha(0.86), 0.14), letters.plain(21.0), node(0.0)));
        }
    }
}

fn which_build(under: &mut ChildSpawnerCommands, letters: &Letters, told: &Told) {
    let node = Node { margin: UiRect::top(px(12)), ..default() };
    under.spawn((words(format!("You have {}", told.build), FAINT, 0.16), letters.plain(21.0), node));
}

/// Who comes to whom, and what the player brings.
fn online_fight(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let Some(meeting) = &shows.meeting else { return };
    let about = "One of you hosts and the other joins. Both need the same build of the game.";
    over(page, letters, "With a friend at another computer", "ONLINE", about, |top| {
        let build = Node { margin: UiRect::top(px(4)), ..default() };
        top.spawn((words(format!("Yours is {}", meeting.told.build), FAINT, 0.1), letters.plain(21.0), build));
    });
    page.spawn(column(20.0)).with_children(|low| {
        low.spawn(column(5.0)).with_children(|list| {
            for (index, row) in shows.rows().iter().enumerate() {
                let after = 0.08 + index as f32 * NEXT;
                let own = campaign::mechs().get(shows.flies).map(|mech| mech.design.name.as_str());
                let (value, turns) = match row {
                    Row::Host | Row::Join => {
                        let part = Part::new(On::Row(index), after).fill(PLATE.with_alpha(0.78), ORANGE);
                        let about = if *row == Row::Host { "Your friend comes to you" } else { "You go to your friend" };
                        let node = Node { width: px(PICKS), ..plate_of(PICKS) };
                        plate_in(
                            list,
                            letters,
                            Press::Row(index),
                            part,
                            [called(*row, shows).0, about],
                            [BONE, Color::WHITE],
                            node,
                        );
                        continue;
                    }
                    Row::Pilot => (written(meeting, &meeting.pilot, true), false),
                    Row::Place => (view::showing(shows.place).name.into(), true),
                    Row::Fight => (kind(shows.fight).0.into(), true),
                    Row::Level => (level(shows.level, shows.fight).0.into(), true),
                    _ => (own.unwrap_or("Your own build").into(), false),
                };
                // What the row is called elsewhere already says which level.
                let name = if *row == Row::Level { "Bots" } else { called(*row, shows).0 };
                line_to_pick(list, letters, index, name, &value, turns, after);
            }
        });
        foot(low, letters, shows);
    });
}

/// Where the other one has to go, and whether they are there.
fn host(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let Some(meeting) = &shows.meeting else { return };
    let about = "Your friend picks Online, then Join, and types in what stands here:";
    over(page, letters, kind(shows.fight).0, "WAITING", about, |top| {
        for (address, whose) in &meeting.told.addresses {
            top.spawn(Node { column_gap: px(18), align_items: AlignItems::Baseline, ..default() }).with_children(|line| {
                line.spawn((words(address, ORANGE, 0.08), letters.strong(44.0)));
                line.spawn((words(*whose, FAINT, 0.1), letters.plain(21.0)));
            });
        }
        how_it_stands(top, letters, &meeting.told);
        which_build(top, letters, &meeting.told);
    });
    page.spawn(column(20.0)).with_children(|low| {
        if !meeting.said.is_empty() {
            low.spawn((words(&meeting.said, ORANGE, 0.0), letters.strong(22.0)));
        }
        rows(low, letters, shows, 0.12);
        foot(low, letters, shows);
    });
}

/// Where to go.
fn join(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let Some(meeting) = &shows.meeting else { return };
    let about = "Type in the address that your friend's game shows once they host.";
    over(page, letters, "Online", "JOIN", about, |top| {
        how_it_stands(top, letters, &meeting.told);
        which_build(top, letters, &meeting.told);
    });
    page.spawn(column(20.0)).with_children(|low| {
        low.spawn(column(5.0)).with_children(|list| {
            for (index, row) in shows.rows().iter().enumerate() {
                let after = 0.08 + index as f32 * NEXT;
                let name = called(*row, shows).0;
                if *row == Row::Address {
                    let address = written(meeting, &meeting.address, true);
                    line_to_pick(list, letters, index, name, &address, false, after);
                } else {
                    row_of_words(list, letters, index, name, after);
                }
            }
        });
        foot(low, letters, shows);
    });
}

/// What few want to change about a fight.
fn options(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    page.spawn(column(10.0)).with_children(|top| {
        top.spawn((words("More options", ORANGE, 0.0), letters.strong(26.0)));
        top.spawn((words(kind(shows.fight).0.to_uppercase(), BONE, 0.0), letters.name(104.0)));
        top.spawn((words(kind(shows.fight).1, BONE.with_alpha(0.86), 0.05), letters.plain(24.0)));
    });
    page.spawn(column(20.0)).with_children(|low| {
        low.spawn(column(5.0)).with_children(|list| {
            for (index, row) in shows.rows().iter().enumerate() {
                let after = 0.08 + index as f32 * NEXT;
                let (name, value, turns) = match row {
                    Row::Rival => ("Enemy", rival(shows).0, true),
                    Row::Army => ("Enemy army", army(shows.army).0, true),
                    Row::Goals => ("Goals", goals(shows.goals).0, true),
                    Row::Level => ("Difficulty", level(shows.level, shows.fight).0, true),
                    Row::Weapons => ("Weapons", weapons(shows).0, true),
                    Row::Target => ("Target", target(shows.target).0, true),
                    Row::FirstFlight => ("First flight", "Learn the moves again", false),
                    _ => {
                        row_of_words(list, letters, index, called(*row, shows).0, after);
                        continue;
                    }
                };
                line_to_pick(list, letters, index, name, value, turns, after);
            }
        });
        foot(low, letters, shows);
    });
}

/// Every place, with a picture of each.
fn places(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows, pictures: &Pictures) {
    page.spawn(column(12.0)).with_children(|top| name_of_place(top, letters, &view::showing(shows.place)));
    page.spawn(column(20.0)).with_children(|low| {
        Long::Places.spawn(low, Node { width: percent(100), ..default() }, |cards| {
            for (choice, place) in Place::ALL.into_iter().enumerate() {
                let card = &pictures.places[choice][1];
                let after = 0.08 + choice as f32 * NEXT;
                card_of(cards, letters, (0, choice), card, view::showing(place).name, End::Nothing, after);
            }
        });
        foot(low, letters, shows);
    });
}

/// A line with what it is about and what is picked for that. Either it `turns`, from one choice to the next, or it leads to a
/// page of its own.
fn line_to_pick(
    list: &mut ChildSpawnerCommands,
    letters: &Letters,
    index: usize,
    name: &str,
    value: &str,
    turns: bool,
    after: f32,
) {
    let part = Part::new(On::Row(index), after);
    let line = Node {
        width: px(PICKS),
        height: px(PICK),
        align_items: AlignItems::Center,
        padding: UiRect::new(px(19), px(8), px(0), px(0)),
        ..default()
    };
    let ink = || (TextColor(NOTHING), part.ink(FAINT, BONE));
    list.spawn((Press::Row(index), line, part.fill(PLATE.with_alpha(0.78), PLATE_LIT), BackgroundColor(NOTHING))).with_children(
        |line| {
            line.spawn((Text::new(name), letters.plain(22.0), ink(), Node { width: px(150), ..default() }));
            if turns {
                arrow(line, letters, part, index, -1);
            } else {
                line.spawn(Node { width: px(ARROW), ..default() });
            }
            let middle = Node { flex_grow: 1.0, justify_content: JustifyContent::Center, ..default() };
            line.spawn(middle).with_child((Text::new(value), letters.strong(25.0), ink(), TextLayout::no_wrap()));
            arrow(line, letters, part, index, 1);
        },
    );
}

/// How wide the arrows next to a choice are.
const ARROW: f32 = 36.0;

fn arrow(line: &mut ChildSpawnerCommands, letters: &Letters, part: Part, index: usize, steps: i32) {
    let node = Node { width: px(ARROW), justify_content: JustifyContent::Center, ..default() };
    line.spawn((Press::Turn(index, steps), node)).with_child((
        Text::new(if steps > 0 { "\u{203a}" } else { "\u{2039}" }),
        letters.strong(30.0),
        TextColor(NOTHING),
        part.ink(FAINT, ORANGE),
    ));
}

/// The campaign: what the mission is that is picked, how it went so far, whose name it is about, and the way into it.
fn mission(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows, pictures: &Pictures) {
    let (fight, Some(board)) = (shows.fight, &shows.board) else { return };
    let Some(place) = campaign::number(fight) else { return };
    let told = view::briefing(fight);
    page.spawn(column(10.0)).with_children(|top| {
        // Only those of the story are counted.
        let of = campaign::order().count();
        let which = if place < of { format!("   {} of {of}", place + 1) } else { String::new() };
        let act = if matches!(fight, Fight::Hunt(_)) { "Hunt" } else { campaign::heading(fight) };
        top.spawn((words(format!("{act}{which}"), ORANGE, 0.0), letters.strong(26.0)));
        top.spawn((words(told.name.to_uppercase(), BONE, 0.03), letters.name(104.0)));
        let narrow = Node { max_width: px(720), ..default() };
        top.spawn((words(told.about, BONE.with_alpha(0.86), 0.08), letters.plain(24.0), narrow));
        top.spawn(Node { height: px(4), ..default() });
        match board.waits_for(fight) {
            Some(first) => {
                let opens = format!("Opens once {} is won", view::briefing(first).name);
                top.spawn((words(opens, ORANGE, 0.12), letters.strong(24.0)));
            }
            None => marks(top, letters, fight, board.best(fight), &[], 0.12),
        }
    });
    page.spawn(column(18.0)).with_children(|low| {
        Long::Missions.spawn(low, Node { width: percent(100), ..default() }, |cards| {
            for (choice, stop) in campaign::route().enumerate() {
                let picture = view::SHOWN.iter().position(|place| Some(*place) == stop.place());
                let picture = &pictures.places[picture.expect("a test looks at all of them")][1];
                stop_of(cards, letters, choice, stop, picture, board);
            }
        });
        low.spawn(Node { column_gap: px(GAP), ..default() }).with_children(|plates| {
            let (go, about) = match board.waits_for(fight) {
                Some(_) => (Part::new(On::Row(1), 0.16).fill(PLATE, PLATE_LIT), "Not open yet"),
                None => (Part::new(On::Row(1), 0.16).fill(ORANGE.with_alpha(0.7), ORANGE), "From the beginning"),
            };
            plate(plates, letters, Press::Row(1), go, ["Launch", about], [BONE, Color::WHITE], 252.0);
            let mech = Part::new(On::Row(2), 0.2).fill(PLATE, PLATE_LIT);
            plate(plates, letters, Press::Row(2), mech, ["Mech", &shows.designs[0]], [FAINT, BONE], 252.0);
            how_well(plates, letters, shows);
        });
        foot(low, letters, shows);
    });
}

/// How a mission or a hunt went that was just won, and what comes after it.
fn won(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let (Some(won), Some(board)) = (&shows.won, &shows.board) else { return };
    let crossed: Vec<Ace> = campaign::crossed_out_by(won.fight).filter(|_| won.first).collect();
    page.spawn(beside()).with_children(|top| {
        top.spawn(column(12.0)).with_children(|top| {
            let what = if matches!(won.fight, Fight::Hunt(_)) { "Hunt complete" } else { "Mission complete" };
            top.spawn((words(what, ORANGE, 0.0), letters.strong(26.0)));
            top.spawn((words(view::briefing(won.fight).name.to_uppercase(), BONE, 0.03), letters.name(118.0)));
            let how = format!("On {} in {}", won.now.level.name(), clock(won.now.seconds));
            top.spawn((words(how, BONE.with_alpha(0.86), 0.1), letters.plain(24.0)));
            top.spawn(Node { height: px(14), ..default() });
            marks(top, letters, won.fight, board.best(won.fight), &won.earned, 0.25);
            if let Some(mech) = campaign::opened_by(won.fight).filter(|_| won.first) {
                top.spawn(Node { height: px(8), ..default() });
                let opens = format!("The {} is yours to fly", mech.design.name);
                top.spawn((words(opens, ORANGE, 0.7), letters.strong(30.0)));
            }
            if let Some(hunt) = campaign::HUNTS.iter().find(|hunt| won.first && hunt.opens_with(won.fight)) {
                top.spawn(Node { height: px(8), ..default() });
                let opens = format!("{} can be hunted now", hunt.name);
                top.spawn((words(opens, ORANGE, 0.8), letters.strong(24.0)));
            }
        });
        names(top, letters, shows, board, whose(won.fight), &crossed);
    });
    page.spawn(column(20.0)).with_children(|low| {
        rows(low, letters, shows, 0.5);
        foot(low, letters, shows);
    });
}

/// The mechs that there are for the campaign, with the one that is looked at standing beside them.
fn mechs(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let Some(board) = &shows.board else { return };
    let all = campaign::mechs();
    let mech = all.get(shows.row);
    let own = "Your own build";
    // Only the campaign has any to win.
    let waits =
        |at: usize| board.mechs.get(at).filter(|_| shows.campaign).copied().flatten().map(|first| view::briefing(first).name);
    page.spawn(column(8.0)).with_children(|top| {
        top.spawn((
            words(
                match (shows.campaign, shows.online) {
                    (true, _) => "Your mech for the campaign",
                    (_, true) => "Your mech for a fight online",
                    _ if shows.fight.run().is_some() => "Your mech for the run",
                    _ => "Your mech for free play",
                },
                ORANGE,
                0.0,
            ),
            letters.strong(26.0),
        ));
        let name = mech.map_or(own, |mech| &mech.design.name);
        top.spawn((words(name.to_uppercase(), BONE, 0.0), letters.name(if mech.is_some() { 104.0 } else { 78.0 })));
        let narrow = Node { max_width: px(620), ..default() };
        let about = mech.map_or("What you built in the hangar, with whatever you put on it.", |mech| mech.prize.about);
        top.spawn((words(about, BONE.with_alpha(0.86), 0.0), letters.plain(24.0), narrow));
        top.spawn(Node { height: px(6), ..default() });
        let does = mech.map_or([""; 3], |mech| mech.prize.does);
        for (key, does) in [shows.is("Left click", RightTrigger2), shows.is("Right click", LeftTrigger), "Speed"]
            .into_iter()
            .zip(does)
            .filter(|(_, does)| !does.is_empty())
        {
            top.spawn(Node { column_gap: px(14), ..default() }).with_children(|line| {
                line.spawn((words(key, FAINT, 0.0), letters.plain(21.0), Node { width: px(96), ..default() }));
                line.spawn((words(does, BONE, 0.0), letters.strong(21.0)));
            });
        }
        if let Some(first) = waits(shows.row) {
            top.spawn(Node { height: px(6), ..default() });
            top.spawn((words(format!("Opens once {first} is won"), ORANGE, 0.0), letters.strong(24.0)));
        }
    });
    page.spawn(column(16.0)).with_children(|low| {
        low.spawn(column(0.0)).with_children(|list| {
            for (at, row) in shows.rows().iter().enumerate() {
                let builds = *row == Row::Hangar;
                let name = all.get(at).map_or(if builds { "Hangar" } else { own }, |mech| &mech.design.name);
                let node = Node { width: px(430), height: px(41), align_items: AlignItems::Center, ..default() };
                list.spawn((Press::Row(at), node)).with_children(|line| {
                    let mark = Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        top: px(6),
                        bottom: px(6),
                        width: px(6),
                        ..default()
                    };
                    let part = Part::new(On::Row(at), 0.0).fill(NOTHING, ORANGE);
                    line.spawn((Marker, mark, UiTransform::default(), part, BackgroundColor(NOTHING)));
                    let rest = if waits(at).is_some() { FAINT.with_alpha(0.4) } else { FAINT };
                    line.spawn((
                        Text::new(name.to_uppercase()),
                        letters.strong(32.0),
                        LetterSpacing::Px(0.8),
                        TextColor(NOTHING),
                        Part::new(On::Row(at), 0.0).ink(rest, BONE),
                        Slides(ASIDE),
                        UiTransform::default(),
                    ));
                    let note = match waits(at) {
                        _ if shows.flies == at => Some(("You fly this one".into(), ORANGE)),
                        _ if builds => Some(("Build and paint your own".into(), FAINT.with_alpha(0.6))),
                        first => first.map(|first| (format!("After {first}"), FAINT.with_alpha(0.5))),
                    };
                    if let Some((note, ink)) = note {
                        let node = Node { margin: UiRect::left(px(34)), ..default() };
                        line.spawn((words(note, ink, 0.0), letters.plain(18.0), node));
                    }
                });
            }
        });
        foot(low, letters, shows);
    });
}

/// Something at the left of the screen, and something at the right.
fn beside() -> Node {
    Node { width: percent(100), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::FlexStart, ..default() }
}

/// Whose name a mission or a hunt is about.
fn whose(fight: Fight) -> Option<Ace> {
    match fight {
        Fight::Mission(kind) => Some(kind.ace()),
        Fight::Hunt(ace) => Some(ace),
        _ => None,
    }
}

/// Minutes and seconds.
fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The three marks there are to earn, and which of them the player has. Those in `new` are from just now.
fn marks(under: &mut ChildSpawnerCommands, letters: &Letters, fight: Fight, best: Option<Best>, new: &[Mark], after: f32) {
    under.spawn(Node { column_gap: px(38), ..default() }).with_children(|line| {
        for (at, mark) in Mark::ALL.into_iter().enumerate() {
            let (name, about) = said_of(mark, fight, best);
            let has = best.is_some_and(|best| best.has(mark, fight));
            let after = after + at as f32 * if new.is_empty() { NEXT } else { 0.18 };
            let node = Node { column_gap: px(12), align_items: AlignItems::FlexStart, ..default() };
            line.spawn(node).with_children(|line| {
                let color = if has { ORANGE } else { FAINT.with_alpha(0.5) };
                let square =
                    Node { width: px(16), height: px(16), margin: UiRect::top(px(8)), border: UiRect::all(px(2)), ..default() };
                let fill = if has { ORANGE } else { NOTHING };
                let part = Part::new(On::Never, after).fill(fill, fill).edge(color, color);
                line.spawn((square, part, BackgroundColor(NOTHING), BorderColor::all(NOTHING)));
                line.spawn(column(0.0)).with_children(|two| {
                    let color = if has { BONE } else { FAINT };
                    let name = if new.contains(&mark) { format!("{name}   new") } else { name.to_string() };
                    let ink = if new.contains(&mark) { ORANGE } else { color };
                    two.spawn((words(name.to_uppercase(), ink, after), letters.strong(24.0)));
                    two.spawn((words(about, FAINT, after), letters.plain(19.0)));
                });
            });
        }
    });
}

/// What a mark is called, and how it is earned or was.
fn said_of(mark: Mark, fight: Fight, best: Option<Best>) -> (&'static str, String) {
    let within = clock(campaign::par(fight));
    match (mark, best) {
        (Mark::Won, None) => match campaign::opened_by(fight) {
            Some(mech) => ("Win it", format!("Opens the {}", mech.design.name)),
            None => ("Win it", "On any level".into()),
        },
        (Mark::Won, Some(best)) => ("Won", format!("On {}", best.level.name())),
        (Mark::Fast, None) => ("Fast", format!("Within {within}")),
        (Mark::Fast, Some(best)) => ("Fast", format!("Within {within}. Your best is {}", clock(best.seconds))),
        (Mark::Unbeaten, _) => ("Unbeaten", "Without going down once".into()),
    }
}

/// The list: who hasn't stood down yet, and under it those whom nobody told to. `about` is whose name this page is about, and `new` are those who were crossed out just now.
fn names(beside: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows, board: &Board, about: Option<Ace>, new: &[Ace]) {
    let node =
        Node { width: px(270), flex_shrink: 0.0, padding: UiRect::left(px(20)), border: UiRect::left(px(2)), ..column(3.0) };
    let edge = ORANGE.with_alpha(0.7);
    let part = Part::new(On::Never, 0.1).edge(edge, edge);
    beside.spawn((node, part, BorderColor::all(NOTHING))).with_children(|list| {
        list.spawn((words("STAND DOWN", ORANGE, 0.1), letters.strong(21.0), LetterSpacing::Px(1.6)));
        // The last name only comes onto it once all of the others are off.
        let last = campaign::LIST.iter().zip(&board.crossed_out).any(|((ace, _), crossed)| *ace == Ace::Volans && *crossed);
        let own = last.then(|| (None, shows.own_name.as_deref().unwrap_or("You"), false));
        let all = campaign::LIST.iter().zip(&board.crossed_out).map(|((ace, _), crossed)| {
            let name = billing(*ace).name;
            (Some(*ace), name, *crossed)
        });
        let eight: Vec<_> = all.chain(own).collect();
        let untold = board.untold.iter().map(|(ace, crossed)| (Some(*ace), billing(*ace).name, *crossed));
        let under = eight.len();
        for (at, (ace, name, crossed)) in eight.into_iter().chain(untold).enumerate() {
            if at == under {
                let node = Node { margin: UiRect::top(px(10)), ..default() };
                list.spawn((
                    words("NEVER TOLD", ORANGE, 0.14 + at as f32 * NEXT),
                    letters.strong(21.0),
                    LetterSpacing::Px(1.6),
                    node,
                ));
            }
            let after = 0.14 + at as f32 * NEXT;
            let new = ace.is_some_and(|ace| new.contains(&ace));
            let lit = ace.is_none() || ace == about || new;
            let ink = match (lit, crossed) {
                (true, _) => BONE,
                (false, true) => FAINT.with_alpha(0.42),
                (false, false) => FAINT.with_alpha(0.7),
            };
            list.spawn(Node { align_items: AlignItems::Center, ..default() }).with_children(|line| {
                if lit {
                    let node = Node {
                        position_type: PositionType::Absolute,
                        left: px(-22),
                        top: percent(16),
                        width: px(6),
                        height: percent(74),
                        ..default()
                    };
                    let part = Part::new(On::Never, after).fill(ORANGE, ORANGE);
                    line.spawn((node, part, BackgroundColor(NOTHING)));
                }
                line.spawn((words(name.to_uppercase(), ink, after), letters.strong(27.0), LetterSpacing::Px(0.6)));
                if crossed {
                    let node = Node {
                        position_type: PositionType::Absolute,
                        left: px(-5),
                        top: percent(52),
                        width: px(0),
                        height: px(3),
                        ..default()
                    };
                    let color = if lit { ORANGE } else { ORANGE.with_alpha(0.62) };
                    line.spawn((Drawn(if new { 1.1 } else { after }), node, BackgroundColor(color)));
                }
            });
        }
    });
}

/// Draws the lines through the names.
fn cross_out(menu: Res<Menu>, mut lines: Query<(&Drawn, &mut Node)>) {
    for (Drawn(after), mut line) in &mut lines {
        // A little further than the name is long, at both ends.
        let width = percent(104.0 * come_in(menu.opened - after));
        if line.width != width {
            line.width = width;
        }
    }
}

/// One stop of the campaign, with its act over it.
fn stop_of(
    cards: &mut ChildSpawnerCommands,
    letters: &Letters,
    choice: usize,
    stop: Fight,
    picture: &Handle<Image>,
    board: &Board,
) {
    let after = 0.1 + choice as f32 * NEXT;
    let heading = campaign::heading(stop);
    let begins = choice == 0 || campaign::heading(campaign::numbered(choice - 1)) != heading;
    let node = Node { width: px(CARD), flex_shrink: 0.0, flex_direction: FlexDirection::Column, ..default() };
    cards.spawn(node).with_children(|stack| {
        stack.spawn(Node { height: px(27), ..default() }).with_children(|over| {
            if begins {
                let whole = TextLayout::no_wrap();
                over.spawn((words(heading, BONE.with_alpha(0.86), after), letters.strong(19.0), whole));
            }
        });
        let name = match stop {
            Fight::Mission(_) => format!("{}  {}", choice + 1, view::briefing(stop).name),
            _ => view::briefing(stop).name.into(),
        };
        let has = Mark::ALL.map(|mark| board.best(stop).is_some_and(|best| best.has(mark, stop)));
        let end = match board.waits_for(stop) {
            Some(_) => End::Shut,
            None => End::Marks(has),
        };
        card_of(stack, letters, (0, choice), picture, &name, end, after);
    });
}

/// What is at the end of the line with a card's name.
enum End {
    Nothing,
    /// A square for each mark, full for those that were earned.
    Marks([bool; Mark::ALL.len()]),
    /// It can't be picked yet.
    Shut,
}

fn name_of_place(top: &mut ChildSpawnerCommands, letters: &Letters, shown: &view::Showing) {
    let part = |after: f32, color: Color| Part::new(On::Never, after).of_place().ink(color, color);
    let moves = || (Slides(0.0), UiTransform::default(), TextColor(NOTHING));
    top.spawn((Text::new(shown.name.to_uppercase()), letters.name(118.0), part(0.0, BONE), moves()));
    let narrow = Node { max_width: px(560), ..default() };
    top.spawn((Text::new(shown.about), letters.plain(24.0), part(0.06, BONE.with_alpha(0.86)), moves(), narrow));
}

/// A place to pick, as a small picture with its name.
fn card_of(
    cards: &mut ChildSpawnerCommands,
    letters: &Letters,
    (row, choice): (usize, usize),
    picture: &Handle<Image>,
    name: &str,
    end: End,
    after: f32,
) {
    let part = Part::new(On::Choice(row, choice), after);
    let frame = Node {
        width: px(CARD),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        border: UiRect::all(px(3)),
        ..default()
    };
    let edge = part.fill(PLATE, PLATE_LIT).edge(NOTHING, BONE);
    cards.spawn((Press::Choice(row, choice), frame, edge, BackgroundColor(NOTHING), BorderColor::all(NOTHING))).with_children(
        |card| {
            let image = ImageNode { image: picture.clone(), image_mode: NodeImageMode::Stretch, color: NOTHING, ..default() };
            let grey = Color::srgb(0.42, 0.42, 0.44);
            let lit = if matches!(end, End::Shut) { grey } else { Color::WHITE };
            card.spawn((
                image,
                Node { width: px(CARD - 6.0), height: px(138), ..default() },
                part.ink(if matches!(end, End::Shut) { Color::srgb(0.16, 0.16, 0.18) } else { grey }, lit),
            ));
            let line = Node {
                margin: UiRect::axes(px(12), px(6)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            };
            card.spawn(line).with_children(|line| {
                let ink = || (TextColor(NOTHING), part.ink(FAINT, BONE));
                line.spawn((Text::new(name.to_uppercase()), letters.strong(23.0), LetterSpacing::Px(0.6), ink()));
                match end {
                    End::Nothing => {}
                    End::Shut => {
                        line.spawn((Text::new("Not open yet"), letters.plain(17.0), ink()));
                    }
                    End::Marks(marks) => {
                        line.spawn(Node { column_gap: px(5), ..default() }).with_children(|line| {
                            for has in marks {
                                let square = Node { width: px(10), height: px(10), border: UiRect::all(px(1.5)), ..default() };
                                let (edge, fill) = if has { (ORANGE, ORANGE) } else { (FAINT.with_alpha(0.4), NOTHING) };
                                let part = Part::new(On::Never, after).fill(fill, fill).edge(edge, edge);
                                line.spawn((square, part, BackgroundColor(NOTHING), BorderColor::all(NOTHING)));
                            }
                        });
                    }
                }
            });
        },
    );
}

/// A plate with a word on it and a smaller line under that.
fn plate(
    plates: &mut ChildSpawnerCommands,
    letters: &Letters,
    press: Press,
    part: Part,
    [name, about]: [&str; 2],
    [rest, lit]: [Color; 2],
    width: f32,
) {
    plate_in(plates, letters, press, part, [name, about], [rest, lit], plate_of(width));
}

fn plate_of(width: f32) -> Node {
    Node {
        width: px(width),
        flex_shrink: 0.0,
        height: px(78),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        padding: UiRect::horizontal(px(16)),
        border: UiRect::all(px(3)),
        ..default()
    }
}

fn plate_in(
    plates: &mut ChildSpawnerCommands,
    letters: &Letters,
    press: Press,
    part: Part,
    [name, about]: [&str; 2],
    [rest, lit]: [Color; 2],
    node: Node,
) {
    let ink = Part { fill: None, edge: None, ..part }.ink(rest, lit);
    let part = part.edge(NOTHING, BONE);
    plates.spawn((press, node, part, BackgroundColor(NOTHING), BorderColor::all(NOTHING))).with_children(|plate| {
        plate.spawn((Text::new(name.to_uppercase()), letters.strong(26.0), LetterSpacing::Px(0.6), TextColor(NOTHING), ink));
        plate.spawn((Text::new(about), letters.plain(17.0), TextColor(NOTHING), ink));
    });
}

fn how_well(plates: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let row = shows.rows().iter().position(|row| *row == Row::Level).expect("it has levels");
    let part = Part::new(On::Row(row), 0.3).fill(PLATE, PLATE_LIT);
    let name = level(shows.level, shows.fight).0;
    plate(plates, letters, Press::Row(row), part, [name, "Difficulty"], [FAINT, BONE], 176.0);
}

fn settings_page(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    page.spawn((words("SETTINGS", BONE, 0.0), letters.name(84.0)));
    page.spawn(column(22.0)).with_children(|low| {
        low.spawn(column(3.0)).with_children(|list| {
            list.spawn(Node { column_gap: px(24), align_items: AlignItems::FlexStart, ..default() }).with_children(|columns| {
                let lines: Vec<_> = settings::ALL.iter().zip(&shows.settings).enumerate().collect();
                let (first, second) = lines.split_at(settings::PICTURE.min(lines.len()));
                for (at, part) in [first, second].into_iter().enumerate() {
                    columns.spawn(column(3.0)).with_children(|list| {
                        for (line, (index, ((_, name), reading))) in part.iter().enumerate() {
                            setting(list, letters, *index, name, reading, 0.05 + (at * 3 + line) as f32 * 0.02);
                        }
                    });
                }
            });
            way_to_keys(list, letters, settings::ALL.len(), shows.pad.is_some(), 0.28);
            list.spawn(Node { height: px(6), ..default() });
            row_of_words(list, letters, settings::ALL.len() + 1, "Back", 0.3);
        });
        foot(low, letters, shows);
    });
}

/// The line that leads to the page with the keys.
fn way_to_keys(list: &mut ChildSpawnerCommands, letters: &Letters, index: usize, on_pad: bool, after: f32) {
    let part = Part::new(On::Row(index), after);
    let line = Node {
        width: px(COLUMN),
        height: px(LINE),
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(16)),
        ..default()
    };
    let ink = || (letters.plain(22.0), TextColor(NOTHING), part.ink(FAINT, BONE));
    list.spawn((Press::Row(index), line, part.fill(PLATE.with_alpha(0.68), PLATE_LIT), BackgroundColor(NOTHING))).with_children(
        |line| {
            line.spawn((Text::new("Keys and buttons"), ink(), Node { width: px(216), ..default() }));
            let middle = (TextLayout::justify(Justify::Center), Node { width: px(220), ..default() });
            line.spawn((Text::new(if on_pad { "Show them" } else { "Change them" }), ink(), middle));
        },
    );
}

/// Which key does what, in two columns, and what to do about it.
fn keys_page(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let Some((bindings, slot, asking, said)) = &shows.keys else { return };
    page.spawn((words("KEYS", BONE, 0.0), letters.name(84.0)));
    page.spawn(column(16.0)).with_children(|low| {
        low.spawn(Node { column_gap: px(24), ..default() }).with_children(|columns| {
            let acts: Vec<_> = Act::all().enumerate().collect();
            for (at, part) in acts.chunks(FIRST_COLUMN).enumerate() {
                columns.spawn(column(3.0)).with_children(|list| {
                    for (line, (index, act)) in part.iter().enumerate() {
                        let waits = (*asking && shows.row == *index).then_some(*slot);
                        let after = 0.05 + (at * 3 + line) as f32 * 0.02;
                        line_of_keys(list, letters, *index, act.name(), bindings.keys(*act), waits, after);
                    }
                });
            }
        });
        low.spawn(Node { column_gap: px(24), ..default() }).with_children(|line| {
            for (at, row) in [Row::AsNew, Row::Back].into_iter().enumerate() {
                row_of_words(line, letters, Act::COUNT + at, called(row, shows).0, 0.3);
            }
        });
        let row = shows.rows().get(shows.row).map_or(String::new(), |row| called(*row, shows).1);
        let (about, keys) = if *asking {
            ("Press the key or the mouse button for it", "Esc  leave it as it is")
        } else {
            (if said.is_empty() { row.as_str() } else { said }, "Enter or click  change        Delete  no key        Esc  back")
        };
        // Always as high, so that nothing on the page moves.
        low.spawn(Node { height: px(54), ..column(6.0) }).with_children(|foot| {
            let color = if *asking { ORANGE } else { BONE };
            foot.spawn((words(if about.is_empty() { " " } else { about }, color, 0.0), letters.plain(21.0)));
            foot.spawn((words(keys, FAINT, 0.24), letters.plain(17.0)));
        });
    });
}

/// What each button does, in two columns of short groups.
fn buttons_page(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows, make: Make) {
    page.spawn((words("CONTROLLER", BONE, 0.0), letters.name(84.0)));
    page.spawn(column(16.0)).with_children(|low| {
        low.spawn(Node { column_gap: px(24), ..default() }).with_children(|columns| {
            for (at, groups) in pads::layout(make).chunks(2).enumerate() {
                columns.spawn(column(3.0)).with_children(|list| {
                    let mut after = 0.05 + at as f32 * 0.06;
                    for (group, name) in groups.iter().enumerate() {
                        if group > 0 {
                            list.spawn(Node { height: px(12), ..default() });
                        }
                        for (sign, does) in name {
                            after += 0.02;
                            line_of_buttons(list, letters, sign, does, after);
                        }
                    }
                });
            }
        });
        rows(low, letters, shows, 0.3);
        foot(low, letters, shows);
    });
}

fn line_of_buttons(list: &mut ChildSpawnerCommands, letters: &Letters, sign: &str, does: &str, after: f32) {
    let line = Node { width: px(COLUMN), height: px(LINE), align_items: AlignItems::Center, column_gap: px(16), ..default() };
    let fill = Part::new(On::Never, after).fill(PLATE.with_alpha(0.94), PLATE.with_alpha(0.94));
    list.spawn((line, fill, BackgroundColor(NOTHING))).with_children(|line| {
        let chip = Node {
            width: px(132),
            height: px(LINE - 8.0),
            margin: UiRect::left(px(4)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        };
        let fill = Part::new(On::Never, after).fill(BONE.with_alpha(0.1), BONE.with_alpha(0.1));
        line.spawn((chip, fill, BackgroundColor(NOTHING))).with_child((words(sign, BONE, after), letters.strong(22.0)));
        line.spawn((words(does, BONE.with_alpha(0.86), after), letters.plain(21.0)));
    });
}

/// What something is done with. `waits` is which of the two keys the next one that is pressed goes to.
fn line_of_keys(
    list: &mut ChildSpawnerCommands,
    letters: &Letters,
    index: usize,
    name: &str,
    keys: [Option<Key>; 2],
    waits: Option<usize>,
    after: f32,
) {
    let part = Part::new(On::Row(index), after);
    let line = Node {
        width: px(COLUMN),
        height: px(LINE),
        align_items: AlignItems::Center,
        column_gap: px(10),
        padding: UiRect::horizontal(px(16)),
        ..default()
    };
    list.spawn((Press::Row(index), line, part.fill(PLATE.with_alpha(0.94), PLATE_LIT), BackgroundColor(NOTHING))).with_children(
        |line| {
            let ink = (TextColor(NOTHING), part.ink(FAINT, BONE));
            line.spawn((Text::new(name), letters.plain(22.0), ink, Node { width: px(240), ..default() }));
            for (slot, key) in keys.into_iter().enumerate() {
                let on = Part::new(On::Choice(index, slot), after);
                let chip = Node {
                    width: px(150),
                    height: px(LINE - 8.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(2)),
                    ..default()
                };
                let (words, ink) = match key.and_then(Key::name) {
                    _ if waits == Some(slot) => ("PRESS A KEY", on.ink(ORANGE, ORANGE)),
                    Some(name) => (name, on.ink(BONE.with_alpha(0.86), BONE)),
                    // The first is missed, and the second is only a place for one.
                    None if slot == 0 => ("NO KEY", on.ink(ORANGE, ORANGE)),
                    None => ("", on),
                };
                let fill = on.fill(BONE.with_alpha(0.07), BONE.with_alpha(0.16)).edge(NOTHING, BONE);
                line.spawn((Press::Choice(index, slot), chip, fill, BackgroundColor(NOTHING), BorderColor::all(NOTHING)))
                    .with_child((Text::new(words), letters.strong(20.0), TextColor(NOTHING), ink));
            }
        },
    );
}

fn setting(list: &mut ChildSpawnerCommands, letters: &Letters, index: usize, name: &str, reading: &Reading, after: f32) {
    let part = Part::new(On::Row(index), after);
    let line = Node {
        width: px(COLUMN),
        height: px(LINE),
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(16)),
        ..default()
    };
    let ink = || (TextColor(NOTHING), part.ink(FAINT, BONE));
    list.spawn((Press::Row(index), line, part.fill(PLATE.with_alpha(0.68), PLATE_LIT), BackgroundColor(NOTHING))).with_children(
        |line| {
            line.spawn((Text::new(name), letters.plain(22.0), ink(), Node { width: px(180), ..default() }));
            arrow(line, letters, part, index, -1);
            match reading.share {
                Some(share) => {
                    // Taller than it looks, so that it is easy to hit.
                    let hit = Node { width: px(220), height: px(26), align_items: AlignItems::Center, ..default() };
                    line.spawn((Press::Bar(index), hit)).with_children(|bar| {
                        let track = Node { width: percent(100), height: px(6), ..default() };
                        let faint = BONE.with_alpha(0.2);
                        bar.spawn((track, BackgroundColor(NOTHING), part.fill(faint, faint))).with_child((
                            Node { width: percent(share * 100.0), height: percent(100), ..default() },
                            BackgroundColor(NOTHING),
                            part.fill(FAINT, ORANGE),
                        ));
                    });
                    arrow(line, letters, part, index, 1);
                    let right = (TextLayout::justify(Justify::Right), Node { width: px(76), ..default() });
                    line.spawn((Text::new(&reading.words), letters.plain(22.0), ink(), right));
                }
                None => {
                    let middle = (TextLayout::justify(Justify::Center), Node { width: px(220), ..default() });
                    line.spawn((Text::new(&reading.words), letters.plain(22.0), ink(), middle));
                    arrow(line, letters, part, index, 1);
                }
            }
        },
    );
}

fn starting(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let shown = view::showing(shows.place);
    let (name, about) = match shows.fight {
        Fight::Mission(_) | Fight::Hunt(_) => {
            let told = view::briefing(shows.fight);
            (told.name, told.about)
        }
        _ => (shown.name, shown.about),
    };
    page.spawn(Node::default());
    if let Some(ready) = shows.flight {
        page.spawn(column(10.0)).with_children(|low| {
            low.spawn((words(name.to_uppercase(), BONE, 0.0), letters.name(76.0)));
            low.spawn((words(about, BONE.with_alpha(0.86), 0.05), letters.plain(22.0)));
            let hint = if ready { ("Press any key to go in now", BONE.with_alpha(0.7)) } else { ("On the way", FAINT) };
            low.spawn((words(hint.0, hint.1, 0.1), letters.plain(18.0)));
        });
        return;
    }
    page.spawn(column(12.0)).with_children(|low| {
        low.spawn((words(name.to_uppercase(), BONE, 0.0), letters.name(118.0)));
        let narrow = Node { max_width: px(620), ..default() };
        low.spawn((words(about, BONE.with_alpha(0.86), 0.05), letters.plain(24.0), narrow));
        let track = Node { width: px(620), height: px(4), margin: UiRect::top(px(16)), overflow: Overflow::clip(), ..default() };
        let faint = BONE.with_alpha(0.18);
        low.spawn((track, BackgroundColor(NOTHING), Part::new(On::Never, 0.1).fill(faint, faint))).with_child((
            Runner,
            Node { position_type: PositionType::Absolute, width: percent(28), height: percent(100), ..default() },
            BackgroundColor(ORANGE),
        ));
        low.spawn((words("Getting everything ready", FAINT, 0.1), letters.plain(19.0)));
    });
}

/// How far something is through coming in, from 0 to 1: quickly at first, and then settling.
pub(super) fn come_in(since: f32) -> f32 {
    let left = 1.0 - (since / COMES_IN).clamp(0.0, 1.0);
    1.0 - left * left * left
}

/// Lights up what is in use, fades in what is new, and moves what slides.
fn light(
    time: Res<Time<Real>>,
    menu: Res<Menu>,
    mut parts: Query<(
        &Part,
        Option<&mut TextColor>,
        Option<&mut ImageNode>,
        Option<&mut BackgroundColor>,
        Option<&mut BorderColor>,
        Option<&mut UiTransform>,
        Option<&Slides>,
        Has<Marker>,
    )>,
    mut runners: Query<&mut Node, With<Runner>>,
    mut glows: Local<Vec<(On, f32)>>,
    mut page: Local<Option<Page>>,
) {
    if menu.page.is_none() {
        *page = None;
        return;
    }
    // The rows of another page have nothing to do with these.
    if *page != menu.page {
        *page = menu.page;
        glows.clear();
    }
    let ease = 1.0 - (-LIGHTS * time.delta_secs()).exp();
    let lit = |on: On| match on {
        On::Never => false,
        On::Row(row) => menu.row == row,
        On::Choice(row, choice) => match menu.rows().get(row) {
            Some(Row::Place) => menu.place.index() == choice,
            Some(Row::Mission) => menu.fight == campaign::numbered(choice),
            Some(Row::Key(_)) => menu.row == row && menu.slot == choice,
            // What was there a moment ago, on another page.
            _ => false,
        },
    };
    for (on, glow) in &mut *glows {
        *glow += (f32::from(u8::from(lit(*on))) - *glow) * ease;
    }
    let mut glow_of = |on: On| match glows.iter().find(|(known, _)| *known == on) {
        Some((_, glow)) => *glow,
        None => {
            let glow = f32::from(u8::from(lit(on)));
            glows.push((on, glow));
            glow
        }
    };
    for (part, ink, image, fill, edge, moves, slides, marker) in &mut parts {
        let glow = glow_of(part.on);
        // The edge of what is chosen turns orange in the row that is in use.
        let used = if let On::Choice(row, _) = part.on { glow_of(On::Row(row)) } else { glow };
        let since = if part.of_place { menu.picked.min(menu.opened) } else { menu.opened };
        let here = come_in(since - part.after);
        let shown = |[rest, bright]: [Color; 2]| {
            let color = rest.mix(&bright, glow);
            color.with_alpha(color.alpha() * here)
        };
        if let Some(colors) = part.ink {
            if let Some(mut ink) = ink {
                ink.set_if_neq(TextColor(shown(colors)));
            }
            if let Some(mut image) = image {
                image.color = shown(colors);
            }
        }
        if let (Some(colors), Some(mut fill)) = (part.fill, fill) {
            fill.set_if_neq(BackgroundColor(shown(colors)));
        }
        if let (Some([rest, bright]), Some(mut edge)) = (part.edge, edge) {
            edge.set_if_neq(BorderColor::all(shown([rest, bright.mix(&ORANGE, used)])));
        }
        if let Some(mut moves) = moves {
            let aside = slides.map_or(0.0, |slides| slides.0 * glow - FROM * (1.0 - here));
            let now = UiTransform {
                translation: Val2::px(aside, 0.0),
                scale: Vec2::new(1.0, if marker { glow } else { 1.0 }),
                ..default()
            };
            moves.set_if_neq(now);
        }
    }
    for mut runner in &mut runners {
        runner.left = percent((menu.opened * 0.75).fract() * 128.0 - 28.0);
    }
}

/// Lays the picture of a place over everything while the place itself isn't there, and darkens the
/// screen between one thing and the next.
fn cover(
    time: Res<Time<Real>>,
    menu: Res<Menu>,
    editor: Res<crate::editor::Editor>,
    mut stills: Query<(&Still, &mut ImageNode, &mut Node, &mut ZIndex, &mut Visibility), Without<Veil>>,
    veil: Single<(&mut BackgroundColor, &mut Visibility, &ComputedNode), With<Veil>>,
) {
    let seconds = time.delta_secs().min(0.1);
    let (mut dark, mut veiled, node) = veil.into_inner();
    dark.0 = Color::BLACK.with_alpha(menu.veil.clamp(0.0, 1.0));
    veiled.set_if_neq(if menu.veil > 0.0 { Visibility::Inherited } else { Visibility::Hidden });

    // A fight that stands still is what there is to see behind its own menu.
    let wanted = !editor.is_open() && menu.is_waiting();
    let covered = stills.iter().any(|(still, image, ..)| still.0 == menu.place && image.color.alpha() >= 1.0);
    let screen = node.size().max(Vec2::ONE);
    let wider = SHAPE * screen.y / screen.x;
    for (still, mut image, mut node, mut order, mut visibility) in &mut stills {
        order.set_if_neq(ZIndex(i32::from(still.0 == menu.place)));
        let alpha = image.color.alpha();
        let to = if still.0 == menu.place && wanted {
            alpha + seconds / COVERS
        } else if wanted && !covered {
            // It stays until the new one covers it, or what is behind them would flash through.
            alpha
        } else if wanted || menu.page.is_none() {
            0.0
        } else {
            alpha - seconds / GIVES_WAY
        };
        let to = to.clamp(0.0, 1.0);
        // At the very start there is nothing else to see.
        let to = if !menu.seen && still.0 == menu.place && wanted { 1.0 } else { to };
        if to != alpha {
            image.color = Color::WHITE.with_alpha(to);
        }
        visibility.set_if_neq(if to > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
        // As high as the screen, and as wide as it has to be for that. On a very wide screen the other way round.
        let (width, height) = (wider.max(1.0) * 100.0, wider.recip().max(1.0) * 100.0);
        let (left, top) = (percent((100.0 - width) / 2.0), percent((100.0 - height) / 2.0));
        if node.left != left || node.top != top || node.width != percent(width) {
            (node.width, node.height, node.left, node.top) = (percent(width), percent(height), left, top);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::MissionKind;

    #[test]
    fn what_comes_in_starts_from_nothing_and_ends_whole() {
        assert_eq!((come_in(-1.0), come_in(0.0), come_in(COMES_IN), come_in(9.0)), (0.0, 0.0, 1.0, 1.0));
        assert!(come_in(COMES_IN / 2.0) > 0.8);
    }

    #[test]
    fn every_row_of_a_plain_list_has_a_name() {
        let shows = |page| Shows {
            run: None,
            page,
            flown: true,
            home: Page::Title,
            flight: None,
            row: 0,
            place: Place::Colony,
            fight: Fight::Duel,
            level: Level::Normal,
            board: tells_of_the_campaign(page).then(|| Board::new(&Campaign::default())),
            won: None,
            target: Target::Moves,
            sabers: false,
            parries: false,
            rival: None,
            against: None,
            now: Fight::Duel,
            designs: ["Kestrel".into(), "Juggernaut".into()],
            own_name: None,
            campaign: false,
            flies: 0,
            rebuilds: false,
            army: Army::Mixed,
            goals: true,
            settings: Vec::new(),
            pad: None,
            lost_pad: false,
            said: String::new(),
            films: vec![["Practice".into(), "1:00".into(), "Not kept yet".into()]],
            on_hold: false,
            online: false,
            meeting: None,
            keys: None,
        };
        let mission = Fight::Mission(MissionKind::Landfall);
        let paused = [Fight::Duel, Fight::Practice, Fight::Lesson, Fight::Online, Fight::TOGETHER, mission]
            .map(|fight| (Page::Pause, fight));
        for (page, fight) in paused.into_iter().chain([
            (Page::Title, Fight::Duel),
            (Page::Flown, Fight::Lesson),
            (Page::Won, mission),
            (Page::Replay, Fight::Duel),
            (Page::FreePlay, Fight::Duel),
            (Page::FreePlay, Fight::Roam),
            (Page::Online, Fight::Online),
            (Page::Online, Fight::TOGETHER),
            (Page::Host, Fight::Duel),
            (Page::Join, Fight::Duel),
            (Page::Options, Fight::Duel),
            (Page::Options, Fight::BATTLE),
            (Page::Options, Fight::Practice),
            (Page::Run, Fight::Duel),
            (Page::RunOn, Fight::Duel),
            (Page::RunOver { whole: true }, Fight::Duel),
            (Page::RunOver { whole: false }, Fight::Duel),
        ]) {
            for row in page.rows(fight, true) {
                let (name, about) = called(*row, &shows(page));
                assert!(!name.is_empty() && !about.is_empty(), "{row:?}");
            }
        }
        let (name, about) = called(Row::Next, &shows(Page::Flown));
        assert_eq!((name, about.starts_with("Freefall")), ("First mission", true), "{about}");
    }
}
