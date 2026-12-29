//! What the editor shows on top of the picture: the two lists, the mech in five bars
//! between them, and what a choice changes under the right one.
//! It is put together anew whenever something changes, which only happens when somebody moves.

use super::figures::{self, Figure};
use super::palette::{self, Paintable};
use super::photo::Photo;
use super::sums::{self, Grade, Scale};
use super::{Choice, Editor, Gives, PAGES, Pane, Press, Row, Worn};
use crate::Draw;
use crate::aces::billing;
use crate::design::Designs;
use crate::interface::Cover;
use crate::letters::{BONE, FAINT, Letters, ORANGE};
use crate::sim::Sim;
use GamepadButton::{East, LeftTrigger, LeftTrigger2, North, RightTrigger, RightTrigger2, South, Start, West};
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use mech_art::marks::Emblem;
use mech_art::models::Models;
use mech_sim::{Loadout, Slot, Tuning};

/// How wide the lists are.
const LEFT: f32 = 318.0;
const RIGHT: f32 = 516.0;
/// From the edge of the screen, and from one list to what is between them.
const MARGIN: f32 = 18.0;
/// The most that a list may be high, with all that is above and below it.
const ROOM: f32 = 584.0;
/// How many choices that is room for one under the other. More stand side by side.
const LONGEST: usize = 32;
/// The plates under all of it. Darker than the menu's, because there is more to read on them.
const PANE: Color = Color::srgba(0.022, 0.027, 0.036, 0.95);
const LINE: Color = Color::srgba(0.94, 0.915, 0.86, 0.035);
const LIT: Color = Color::srgba(0.94, 0.915, 0.86, 0.17);
const DIM_LIT: Color = Color::srgba(0.94, 0.915, 0.86, 0.09);
const NOTHING: Color = Color::srgba(0.0, 0.0, 0.0, 0.0);
/// Told apart by how light they are as well as by hue, and there is always a sign or a word next to them.
const GAIN: Color = Color::srgb(0.35, 0.95, 0.75);
const LOSS: Color = Color::srgb(1.0, 0.4, 0.38);
const NEITHER: Color = Color::srgb(0.65, 0.78, 1.0);

/// The two lines under all of it that say what the keys do, or the buttons.
fn helps(editor: &Editor) -> [String; 2] {
    let parts = editor.builds().is_some();
    let Some(make) = editor.pad else {
        let more = if parts { "        F  full stats        T  type" } else { "" };
        return [
            format!("Enter or click  pick        Esc  back{more}        Left  next page"),
            "Q and E  the other mech        Drag  turn the view        Wheel  closer        Tab  done".into(),
        ];
    };
    let [pick, back, full, kind] = [South, East, North, West].map(|button| make.sign(button));
    let [left, right, closer, further, fight] =
        [LeftTrigger, RightTrigger, RightTrigger2, LeftTrigger2, Start].map(|button| make.sign(button));
    let more = if parts { format!("        {full}  full stats        {kind}  type") } else { String::new() };
    [
        format!("{pick}  pick        {back}  back{more}        Left  next page"),
        format!(
            "{left} and {right}  the other mech        Right stick  turn the view        {closer} and {further}  closer, further        {fight}  fight"
        ),
    ]
}

#[derive(Component)]
struct Screen;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, draw.in_set(Draw::Hud).run_if(resource_changed::<Editor>));
}

/// All that the screen is made from.
struct Shown<'a> {
    editor: &'a Editor,
    designs: &'a Designs,
    letters: &'a Letters,
    game: &'a Tuning,
    scale: &'a Scale,
}

impl Shown<'_> {
    /// The mech as it is, and as what is being tried would make it.
    fn both(&self) -> [&Loadout; 2] {
        let who = self.editor.who;
        [&self.designs.chosen[who].loadout, &self.designs.shown(who).loadout]
    }
}

fn draw(
    mut commands: Commands,
    editor: Res<Editor>,
    designs: Res<Designs>,
    sim: Res<Sim>,
    letters: Res<Letters>,
    models: Option<Res<Models>>,
    old: Query<Entity, With<Screen>>,
    mut scale: Local<Option<Scale>>,
) {
    for old in &old {
        commands.entity(old).despawn();
    }
    if !editor.open || editor.photo != Photo::None {
        return;
    }
    let game = &sim.world.tuning;
    let scale = match &mut *scale {
        Some(scale) if scale.fits(game) => scale,
        other => other.insert(Scale::new(game)),
    };
    let shown = Shown { editor: &editor, designs: &designs, letters: &letters, game, scale };
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(MARGIN),
        padding: UiRect::all(px(MARGIN)),
        ..default()
    };
    commands.spawn((Screen, Cover, whole)).with_children(|whole| {
        whole.spawn(pane(LEFT)).with_children(|pane| rows(pane, &shown));
        let middle = Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            flex_basis: px(0),
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        };
        whole.spawn(middle).with_children(|middle| {
            title(middle, &shown);
            let node = Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(px(16), px(12)), ..default() };
            middle.spawn((Pane, node, BackgroundColor(PANE))).with_children(|low| {
                if shown.editor.builds().is_some() {
                    bars(low, &shown);
                    low.spawn(Node { height: px(10), ..default() });
                }
                for help in helps(shown.editor) {
                    low.spawn((Text::new(help), letters.plain(14.5), TextColor(FAINT)));
                }
            });
        });
        let all = editor.all_choices(&designs);
        let choices = editor.choices(&designs);
        let emblems = models.as_ref().and_then(|models| models.emblems());
        whole.spawn(pane(RIGHT)).with_children(|pane| {
            groups(pane, &shown, &Editor::groups(&all));
            list(pane, &shown, &choices, emblems);
            if let Some(slot) = shown.editor.builds() {
                if editor.full { numbers(pane, &shown, slot) } else { about(pane, &shown, slot) }
            }
        });
    });
}

fn pane(width: f32) -> impl Bundle {
    let node = Node {
        width: px(width),
        flex_shrink: 0.0,
        align_self: AlignSelf::FlexStart,
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(12)),
        ..default()
    };
    (Pane, node, BackgroundColor(PANE))
}

/// Keeps what has no plate behind it readable over anything.
fn shadow() -> TextShadow {
    TextShadow { offset: Vec2::splat(1.5), color: Color::linear_rgba(0.0, 0.0, 0.0, 0.85) }
}

fn heading(letters: &Letters, words: impl Into<String>) -> impl Bundle {
    let node = Node { margin: UiRect { top: px(9), bottom: px(3), ..default() }, ..default() };
    (Text::new(words), letters.strong(14.0), LetterSpacing::Px(1.0), TextColor(FAINT), node)
}

/// A line that can be picked. The one in use is lit and has a mark, and the one a list was left on is lit a little.
fn line(press: Press, height: f32, lit: Option<Color>) -> impl Bundle {
    let node = Node {
        height: px(height),
        align_items: AlignItems::Center,
        column_gap: px(8),
        padding: UiRect::horizontal(px(9)),
        margin: UiRect::bottom(px(1)),
        border: UiRect::left(px(4)),
        ..default()
    };
    let mark = if lit == Some(LIT) { ORANGE } else { NOTHING };
    (press, node, BackgroundColor(lit.unwrap_or(LINE)), BorderColor::all(mark))
}

/// One of a few that stand side by side.
fn tab(tabs: &mut ChildSpawnerCommands, letters: &Letters, press: Press, name: &str, size: f32, on: bool) {
    let node = Node { padding: UiRect::axes(px(size * 0.55), px(size * 0.2)), border: UiRect::bottom(px(3)), ..default() };
    let edge = BorderColor::all(if on { ORANGE } else { NOTHING });
    let ink = TextColor(if on { BONE } else { FAINT });
    tabs.spawn((press, node, edge, BackgroundColor(if on { LIT } else { LINE }))).with_child((
        Text::new(name),
        letters.strong(size),
        ink,
    ));
}

/// The name of the mech that is worked on, and what it is like.
fn title(middle: &mut ChildSpawnerCommands, shown: &Shown) {
    let design = shown.designs.shown(shown.editor.who);
    let node = Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() };
    middle.spawn(node).with_children(|top| {
        top.spawn((Text::new(design.name.to_uppercase()), shown.letters.name(50.0), shadow(), TextColor(BONE)));
        let like = format!("{}. {}", sums::build(&design.loadout), shown.scale.style(&design.loadout));
        top.spawn((Text::new(like), shown.letters.strong(21.0), shadow(), TextColor(BONE)));
        if shown.editor.waiting {
            top.spawn((Text::new("Getting the mechs ready"), shown.letters.strong(20.0), shadow(), TextColor(ORANGE)));
        }
    });
}

/// The whole mech in five bars, and what the choice that is being tried would make of them.
fn bars(low: &mut ChildSpawnerCommands, shown: &Shown) {
    /// Less than this can't be felt, and isn't shown.
    const LEAST: f32 = 0.04;
    let node = Node { flex_direction: FlexDirection::Column, row_gap: px(5), ..default() };
    let [now, then] = shown.both().map(|loadout| shown.scale.bars(loadout));
    low.spawn(node).with_children(|plate| {
        for ((grade, now), then) in Grade::ALL.into_iter().zip(now).zip(then) {
            let by = if (then - now).abs() < LEAST { 0.0 } else { then - now };
            let color = if by > 0.0 { GAIN } else { LOSS };
            let row = Node { height: px(22), align_items: AlignItems::Center, column_gap: px(12), ..default() };
            plate.spawn(row).with_children(|row| {
                let name = Node { width: px(92), flex_shrink: 0.0, ..default() };
                row.spawn((Text::new(grade.name().to_uppercase()), shown.letters.strong(19.0), TextColor(BONE), name));
                let track = Node { height: px(14), flex_grow: 1.0, ..default() };
                row.spawn((track, BackgroundColor(BONE.with_alpha(0.1)))).with_children(|track| {
                    let part = |share: f32| Node { width: percent(share * 100.0), height: percent(100), ..default() };
                    let kept = if by == 0.0 { now } else { now.min(then) };
                    track.spawn((part(kept), BackgroundColor(BONE.with_alpha(0.82))));
                    if by != 0.0 {
                        track.spawn((part(by.abs()), BackgroundColor(color)));
                    }
                });
                // More signs for more of a difference.
                let signs = if by == 0.0 { 0 } else { 1 + usize::from(by.abs() > 0.1) + usize::from(by.abs() > 0.25) };
                let sign = if by > 0.0 { "+" } else { "-" }.repeat(signs);
                let node = Node { width: px(34), flex_shrink: 0.0, ..default() };
                row.spawn((Text::new(sign), shown.letters.strong(22.0), TextColor(color), node));
            });
        }
    });
}

fn swatch(color: Color) -> impl Bundle {
    (Node { width: px(30), height: px(14), border_radius: BorderRadius::all(px(2)), ..default() }, BackgroundColor(color))
}

/// A small picture of an emblem, in a line that is no higher for it.
fn icon(emblem: Emblem, picture: &Handle<Image>) -> impl Bundle {
    let node = Node { width: px(26), height: px(26), margin: UiRect::vertical(px(-4)), ..default() };
    (node, ImageNode { image: picture.clone(), rect: Some(emblem.icon()), ..default() })
}

fn rows(pane: &mut ChildSpawnerCommands, shown: &Shown) {
    let Shown { editor, designs, letters, .. } = shown;
    let design = &designs.chosen[editor.who];
    let across = |gap: f32| Node { column_gap: px(gap), margin: UiRect::bottom(px(7)), ..default() };
    pane.spawn(across(6.0)).with_children(|tabs| {
        for (who, name) in ["Your mech", "The bot's mech"].into_iter().enumerate() {
            tab(tabs, letters, Press::Mech(who), name, 20.0, who == editor.who);
        }
    });
    pane.spawn(across(4.0)).with_children(|tabs| {
        for (page, (name, _)) in PAGES.iter().enumerate() {
            tab(tabs, letters, Press::Page(page), name, 16.0, page == editor.page);
        }
    });
    for (index, row) in editor.rows().enumerate() {
        let above = match row {
            Row::Part(Slot::Head) => Some("PARTS"),
            Row::Part(Slot::RightHand) => Some("WEAPONS"),
            Row::Part(Slot::Fitting1) => Some("FITTINGS AND CORE"),
            Row::Pattern => Some("HOW IT IS PUT ON"),
            Row::Name => Some("NAME AND EMBLEM"),
            Row::Worn(Worn::Crest) => Some("BOLTED ON"),
            Row::Worn(Worn::Cloak) => Some("CLOTH"),
            Row::Tens => Some("NUMBER"),
            Row::Paint(Paintable::Flame) => Some("WHAT IT BURNS"),
            Row::Paint(Paintable::Shots) if editor.part.is_some() => Some("WHAT IT FIRES"),
            Row::Keep => Some(""),
            _ => None,
        };
        if let Some(words) = above {
            pane.spawn(heading(letters, words));
        }
        let here = index == editor.row;
        let lit = here.then_some(if editor.trying.is_some() { DIM_LIT } else { LIT });
        pane.spawn(line(Press::Row(index), 31.0, lit)).with_children(|line| {
            let (name, value, color) = described(row, editor, design);
            let wide = Node { width: px(96), flex_shrink: 0.0, ..default() };
            line.spawn((Text::new(name), letters.plain(16.0), TextColor(if here { BONE } else { FAINT }), wide));
            if let Some(color) = color {
                line.spawn(swatch(color));
            }
            line.spawn((Text::new(value), letters.strong(19.0), TextColor(BONE)));
        });
    }
}

/// What the list is of, and the groups it can be narrowed down to.
fn groups(pane: &mut ChildSpawnerCommands, shown: &Shown, groups: &[&'static str]) {
    let Shown { editor, letters, .. } = shown;
    let name = match editor.row() {
        Row::Design => "Finished mechs",
        Row::Part(slot) => slot_name(slot),
        _ => return,
    };
    let across = Node { align_items: AlignItems::Center, column_gap: px(4), margin: UiRect::bottom(px(8)), ..default() };
    pane.spawn(across).with_children(|tabs| {
        let wide = Node { flex_grow: 1.0, ..default() };
        tabs.spawn((Text::new(name.to_uppercase()), letters.strong(22.0), TextColor(BONE), wide));
        if !groups.is_empty() {
            for only in std::iter::once(None).chain(groups.iter().copied().map(Some)) {
                tab(tabs, letters, Press::Group(only), only.unwrap_or("All"), 15.0, only == editor.only);
            }
        }
    });
}

/// What a row is called, and what the mech has there.
fn described(row: Row, editor: &Editor, design: &crate::design::Design) -> (&'static str, String, Option<Color>) {
    let coat = design.paint.at(editor.part);
    match row {
        Row::Design => ("Mech", design.name.clone(), None),
        Row::Part(slot) => (slot_name(slot), design.loadout.get(slot).name.into(), None),
        Row::Where => ("Paint", editor.part.map_or("The whole mech", slot_name).into(), None),
        Row::Paint(place) => match place.of(coat) {
            None => (place.name(), editor.or_the_rest("As it comes"), None),
            Some(color) => {
                let known = place.colors().find(|(_, known)| *known == color);
                (place.name(), known.map_or("Its own", |(name, _)| name).into(), Some(color.into()))
            }
        },
        Row::Pattern => ("Pattern", known(editor, palette::PATTERNS, coat.pattern), None),
        Row::Finish => ("Finish", known(editor, palette::FINISHES, coat.finish), None),
        Row::Wear => ("Wear", known(editor, palette::WEAR, coat.wear), None),
        Row::Weather => ("Weather", known(editor, palette::WEATHERS, coat.weather), None),
        Row::Tens | Row::Ones => {
            let place = usize::from(row == Row::Ones);
            let digit = design.marks.number.map(|number| [number / 10, number % 10][place].to_string());
            (["Tens", "Ones"][place], digit.unwrap_or("As it comes".into()), None)
        }
        Row::Name => match &design.marks.name {
            None => ("Name", "As it comes".into(), None),
            Some(name) if name.is_empty() => ("Name", "No name".into(), None),
            Some(name) => ("Name", name.clone(), None),
        },
        Row::Emblem => {
            let emblem = palette::EMBLEMS.iter().find(|(.., emblem)| *emblem == design.marks.emblem);
            ("Emblem", emblem.map_or("", |(name, ..)| name).into(), None)
        }
        Row::Spot => {
            let spot = palette::SPOTS.iter().find(|(.., spot)| *spot == design.marks.spot);
            ("Emblem on", spot.map_or("", |(name, ..)| name).into(), None)
        }
        Row::Ink => inked("Color", design.marks.ink),
        Row::Cloth => inked("Cloth", design.extras.cloth),
        Row::Worn(place) => {
            let worn = &design.extras;
            let (name, value) = match place {
                Worn::Crest => ("Crest", named(palette::CRESTS, worn.crest)),
                Worn::Antennas => ("Antennas", named(palette::ANTENNAS, worn.antennas)),
                Worn::Plates => ("Shoulder plates", named(palette::PLATES, worn.plates)),
                Worn::Cables => ("Cables", named(palette::CABLES, worn.cables)),
                Worn::Fins => ("Fins", named(palette::FINS, worn.fins)),
                Worn::Skirts => ("Skirt plates", named(palette::SKIRTS, worn.skirts)),
                Worn::Cloak => ("Cloak", named(palette::CLOAKS, worn.cloak)),
            };
            (name, value.into(), None)
        }
        Row::Victories => ("Victory marks", if design.victories { "Painted on" } else { "Left off" }.into(), None),
        Row::Pose => ("Pose", editor.pose.name().into(), None),
        Row::Picture => ("Picture", "save it now".into(), None),
        Row::Keep => ("Save", "in the garage".into(), None),
        Row::Fight => ("Fight", "with these mechs".into(), None),
    }
}

/// A color that is as the rest of the mech has it unless one was picked.
fn inked(what: &'static str, picked: Option<[u8; 3]>) -> (&'static str, String, Option<Color>) {
    let Some(own) = picked else { return (what, "As it comes".into(), None) };
    let known = palette::inks().find(|(_, ink)| *ink == own).map_or("Its own", |(name, _)| name);
    (what, known.into(), Some(Color::srgb_u8(own[0], own[1], own[2])))
}

fn named<T: PartialEq>(all: &[(&'static str, &str, T)], picked: T) -> &'static str {
    all.iter().find(|(.., kind)| *kind == picked).map_or("", |(name, ..)| name)
}

/// The name of what is picked from a few kinds.
fn known<T: PartialEq>(editor: &Editor, all: &[(&str, &str, Option<T>)], picked: Option<T>) -> String {
    all.iter().find(|(.., kind)| *kind == picked).map_or("Its own".into(), |(name, ..)| editor.or_the_rest(name))
}

pub(super) fn slot_name(slot: Slot) -> &'static str {
    match slot {
        Slot::Head => "Head",
        Slot::Torso => "Torso",
        Slot::Arms => "Arms",
        Slot::Legs => "Legs",
        Slot::Engines => "Engines",
        Slot::RightHand => "Right hand",
        Slot::Shoulders => "Shoulders",
        Slot::LeftHand => "Left hand",
        Slot::Fitting1 => "Fitting 1",
        Slot::Fitting2 => "Fitting 2",
        Slot::Core => "Core",
    }
}

fn list(pane: &mut ChildSpawnerCommands, shown: &Shown, choices: &[Choice], emblems: Option<&Handle<Image>>) {
    let Shown { editor, letters, .. } = shown;
    let about = match editor.row() {
        Row::Where => "What the paint goes on",
        Row::Weather => "How much of it there is, the wear says",
        Row::Paint(Paintable::Shots) => "Beams and plasma. Bullets and shells burn powder, whoever fires them",
        Row::Keep => "Save this mech in one of these places",
        // A gamepad has no letters.
        Row::Name if editor.typing.is_some() && editor.pad.is_some() => "Type it on a keyboard",
        Row::Name if editor.typing.is_some() => "Letters, digits and - . ' & / +   Enter when it is done, Esc to leave it",
        Row::Name => "On the chest, and shown when the mech arrives",
        Row::Ink => "What the marks are painted in",
        Row::Victories => "On the right arm of your mech, however it was built",
        Row::Worn(Worn::Cloak) => "It burns away in a fight",
        Row::Worn(_) => "For its looks alone. It weighs nothing and stops nothing",
        Row::Cloth => "Left as it comes, it goes with the paint",
        Row::Picture => "Turn the view as you like it first. The picture goes to garage/pictures",
        Row::Fight => "Starts the fight. It starts over if a mech was changed",
        _ => "",
    };
    if !about.is_empty() {
        let node = Node { margin: UiRect::bottom(px(8)), ..default() };
        pane.spawn((Text::new(about), letters.plain(17.0), TextColor(BONE), node));
    }
    if let Some(typed) = &editor.typing {
        let node = Node { margin: UiRect::vertical(px(8)), ..default() };
        pane.spawn((Text::new(format!("{typed}_")), letters.name(34.0), TextColor(ORANGE), node));
        return;
    }
    // With all the numbers under it there is only room for the names, side by side and read column by column.
    let numbers = shown.editor.builds().is_some() && editor.full;
    let many = choices.len() > LONGEST;
    let names = numbers || many;
    let columns = if numbers {
        3
    } else if many {
        2
    } else {
        1
    };
    let rows = choices.len().div_ceil(columns).max(1);
    // However many there are, they fit.
    let height = if names { 24.0 } else { (ROOM / rows as f32 - 1.0).clamp(17.0, 32.0) };
    pane.spawn(Node { column_gap: px(6), ..default() }).with_children(|across| {
        for (column, some) in choices.chunks(rows).enumerate() {
            let node = Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() };
            across.spawn(node).with_children(|pane| {
                for (index, choice) in some.iter().enumerate() {
                    one(pane, shown, column * rows + index, choice, height, names, emblems);
                }
            });
        }
    });
    if !editor.note.is_empty() {
        let node = Node { margin: UiRect::top(px(6)), ..default() };
        pane.spawn((Text::new(&editor.note), letters.plain(17.0), TextColor(ORANGE), node));
    }
}

/// One line of a list.
fn one(
    pane: &mut ChildSpawnerCommands,
    shown: &Shown,
    index: usize,
    choice: &Choice,
    height: f32,
    name_only: bool,
    emblems: Option<&Handle<Image>>,
) {
    let Shown { editor, letters, .. } = shown;
    let lit = (editor.trying == Some(index)).then_some(LIT);
    let size = (height * 0.66).min(19.0);
    pane.spawn(line(Press::Choice(index), height, lit)).with_children(|line| {
        if let Some(color) = choice.color {
            line.spawn(swatch(color));
        }
        if let Some((emblem, picture)) = choice.emblem.zip(emblems) {
            line.spawn(icon(emblem, picture));
        }
        let column = |width: f32| Node { width: px(width), flex_shrink: 0.0, ..default() };
        let wide = if name_only { default() } else { column(116.0) };
        let ink = if choice.chosen { ORANGE } else { BONE };
        let ink = TextColor(if choice.locked.is_some() { FAINT } else { ink });
        line.spawn((Text::new(&choice.name), letters.strong(size), ink, wide));
        if name_only {
            return;
        }
        let about = match (&choice.gives, shown.editor.builds()) {
            _ if let Some(ace) = choice.locked => format!("Beat {} to earn it", billing(ace).name),
            (Gives::Design(design), Some(Some(slot))) => sums::line(slot, design.loadout.get(slot), shown.game),
            (Gives::Design(design), Some(None)) => shown.scale.style(&design.loadout),
            _ => choice.about.clone(),
        };
        let small = |width: Node| (letters.plain(size * 0.82), TextColor(FAINT), width);
        if !choice.kind.is_empty() {
            line.spawn((Text::new(choice.kind), small(column(78.0))));
        }
        line.spawn((Text::new(about), small(Node { flex_grow: 1.0, flex_basis: px(0), ..default() })));
        if choice.locked.is_some() {
            line.spawn((Text::new("LOCKED"), letters.strong(12.5), TextColor(FAINT), Node { flex_shrink: 0.0, ..default() }));
        }
        if choice.chosen {
            let word = match editor.row() {
                Row::Keep => "THIS ONE",
                Row::Design => "CHOSEN",
                _ => "FITTED",
            };
            line.spawn((Text::new(word), letters.strong(12.5), TextColor(ORANGE), Node { flex_shrink: 0.0, ..default() }));
        }
    });
}

/// More about what is being tried, or what is fitted, and what anybody would notice about the change.
fn about(pane: &mut ChildSpawnerCommands, shown: &Shown, slot: Option<Slot>) {
    let letters = shown.letters;
    let [now, then] = shown.both();
    let text = |words: String, top: f32| {
        (Text::new(words), letters.plain(17.0), TextColor(BONE), Node { margin: UiRect::top(px(top)), ..default() })
    };
    match slot {
        Some(slot) => {
            pane.spawn(heading(letters, then.get(slot).name.to_uppercase()));
            pane.spawn(text(then.get(slot).about.into(), 0.0));
        }
        None => {
            let design = shown.designs.shown(shown.editor.who);
            pane.spawn(heading(letters, design.name.to_uppercase()));
            let hands = if then.two_handed() { &[Slot::RightHand][..] } else { &[Slot::RightHand, Slot::LeftHand] };
            let arms = hands.iter().chain(&[Slot::Shoulders]).map(|slot| {
                let item = then.get(*slot);
                format!("{} ({})", item.name, sums::kind(*slot, item).to_lowercase())
            });
            pane.spawn(text(format!("Armed with {}", arms.collect::<Vec<_>>().join(", ")), 0.0));
        }
    }
    if now == then {
        return;
    }
    let sides = sums::noticed(slot, now, then, shown.game);
    if sides.iter().all(Vec::is_empty) {
        pane.spawn(text("You would hardly notice the difference.".into(), 8.0));
        return;
    }
    let across = Node { column_gap: px(18), margin: UiRect::top(px(4)), ..default() };
    pane.spawn(across).with_children(|across| {
        for (side, (name, color)) in sides.iter().zip([("BETTER", GAIN), ("WORSE", LOSS)]) {
            let node = Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() };
            across.spawn(node).with_children(|column| {
                column.spawn(heading(letters, name));
                if side.is_empty() {
                    column.spawn((Text::new("Nothing to speak of"), letters.plain(17.0), TextColor(FAINT)));
                }
                for figure in side {
                    let row = Node { justify_content: JustifyContent::SpaceBetween, height: px(23), ..default() };
                    column.spawn(row).with_children(|row| {
                        row.spawn((Text::new(figure.name), letters.plain(18.0), TextColor(BONE)));
                        row.spawn((Text::new(figure.share()), letters.strong(19.0), TextColor(color)));
                    });
                }
            });
        }
    });
    other_numbers(pane, shown, "all the numbers");
}

/// To more numbers, or fewer.
fn other_numbers(pane: &mut ChildSpawnerCommands, shown: &Shown, to: &str) {
    let key = shown.editor.pad.map_or("F", |make| make.sign(North));
    let node = Node { margin: UiRect::top(px(8)), ..default() };
    let words = (Text::new(format!("{key}  {to}")), shown.letters.plain(15.0), TextColor(FAINT));
    pane.spawn((Press::Full, node)).with_child(words);
}

/// Every number of the mech as it is, and what the choice that is being tried would make of it.
fn numbers(pane: &mut ChildSpawnerCommands, shown: &Shown, slot: Option<Slot>) {
    let letters = shown.letters;
    let [now, then] = shown.both();
    if let Some(slot) = slot.filter(|slot| Slot::MOUNTS.contains(slot)) {
        pane.spawn(heading(letters, format!("THIS WEAPON: {}", then.get(slot).name.to_uppercase())));
        figures::weapon(slot, now, then, shown.game).iter().for_each(|figure| bar(pane, letters, figure));
    }
    pane.spawn(heading(letters, "THE WHOLE MECH"));
    figures::body(slot, now, then, shown.game).iter().for_each(|figure| bar(pane, letters, figure));
    other_numbers(pane, shown, "only what matters most");
}

fn bar(pane: &mut ChildSpawnerCommands, letters: &Letters, figure: &Figure) {
    let change = figure.change();
    let color = match figure.gain() {
        _ if change.is_none() => FAINT,
        Some(true) => GAIN,
        Some(false) => LOSS,
        None => NEITHER,
    };
    let text = if change.is_some() { BONE } else { FAINT };
    let row = Node { height: px(18), align_items: AlignItems::Center, column_gap: px(8), ..default() };
    pane.spawn(row).with_children(|row| {
        let column = |width: f32| Node { width: px(width), flex_shrink: 0.0, ..default() };
        let right = TextLayout::justify(Justify::Right);
        row.spawn((Text::new(figure.name), letters.plain(15.0), TextColor(text), column(184.0)));
        let track = Node { height: px(6), flex_grow: 1.0, ..default() };
        row.spawn((track, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.07)))).with_children(|track| {
            let share = |value: f32| if figure.top > 0.0 { (value / figure.top).clamp(0.0, 1.0) * 100.0 } else { 0.0 };
            let (less, more) = (share(figure.now.min(figure.then)), share(figure.now.max(figure.then)));
            track.spawn((Node { width: percent(less), height: percent(100), ..default() }, BackgroundColor(FAINT)));
            if change.is_some() {
                let node = Node { width: percent(more - less), min_width: px(2), height: percent(100), ..default() };
                track.spawn((node, BackgroundColor(color)));
            }
        });
        let value = format!("{} {}", figure.words(figure.then), figure.unit);
        row.spawn((Text::new(value.trim_end()), letters.plain(15.0), TextColor(text), right, column(86.0)));
        row.spawn((Text::new(change.unwrap_or_default()), letters.plain(15.0), TextColor(color), right, column(58.0)));
    });
}
