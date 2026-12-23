//! What the editor shows on top of the picture: the two lists, and the numbers under the right one.
//! It is put together anew whenever something changes, which only happens when somebody moves.

use super::figures::{self, Figure};
use super::palette::{self, Paintable};
use super::photo::Photo;
use super::{Choice, Editor, PAGES, Pane, Press, Row, Worn};
use crate::Draw;
use crate::design::Designs;
use crate::hud::small;
use crate::interface::Cover;
use crate::sim::Sim;
use bevy::prelude::*;
use mech_art::marks::Emblem;
use mech_art::models::Models;
use mech_sim::Slot;

const PANE: Color = Color::srgba(0.01, 0.014, 0.02, 0.92);
const LINE: Color = Color::srgb(0.07, 0.09, 0.115);
const LIT: Color = Color::srgb(0.1, 0.33, 0.47);
const DIM_LIT: Color = Color::srgb(0.1, 0.2, 0.27);
const TEXT: Color = Color::srgb(0.88, 0.92, 0.96);
const FAINT: Color = Color::srgb(0.62, 0.68, 0.75);
const AMBER: Color = Color::srgb(1.0, 0.72, 0.3);
/// Told apart by how light they are as well as by hue, and there is always a sign next to them.
const GAIN: Color = Color::srgb(0.35, 0.95, 0.75);
const LOSS: Color = Color::srgb(1.0, 0.45, 0.25);
const NEITHER: Color = Color::srgb(0.65, 0.78, 1.0);

const HELP: &str = "\
Arrows, D-pad, mouse    choose
Enter, A, click         fit it
Esc, B                  back
Left, D-pad left        the next page
Drag, right stick       turn the view
Wheel, triggers         closer
Q, E, bumpers           the other mech";

#[derive(Component)]
struct Screen;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, draw.in_set(Draw::Hud).run_if(resource_changed::<Editor>));
}

fn draw(
    mut commands: Commands,
    editor: Res<Editor>,
    designs: Res<Designs>,
    sim: Res<Sim>,
    models: Option<Res<Models>>,
    old: Query<Entity, With<Screen>>,
) {
    for old in &old {
        commands.entity(old).despawn();
    }
    if !editor.open || editor.photo != Photo::None {
        return;
    }
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect::all(px(18)),
        ..default()
    };
    commands.spawn((Screen, Cover, whole)).with_children(|whole| {
        whole.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(10), ..default() }).with_children(|left| {
            left.spawn(pane(330.0)).with_children(|pane| rows(pane, &editor, &designs));
            left.spawn(pane(330.0)).with_child((Text::new(HELP), small(12.5), TextColor(FAINT)));
        });
        if editor.waiting {
            whole.spawn((Text::new("Getting the mechs ready"), small(20.0), TextColor(AMBER)));
        }
        let choices = editor.choices(&designs);
        let emblems = models.as_ref().and_then(|models| models.emblems());
        whole.spawn(pane(476.0)).with_children(|pane| {
            list(pane, &editor, &choices, emblems);
            numbers(pane, &editor, &designs, &sim);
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
        border_radius: BorderRadius::all(px(4)),
        ..default()
    };
    (Pane, node, BackgroundColor(PANE))
}

fn heading(words: impl Into<String>) -> impl Bundle {
    let node = Node { margin: UiRect { top: px(10), bottom: px(4), ..default() }, ..default() };
    (Text::new(words), small(13.0), TextColor(FAINT), node)
}

/// A line that can be picked. The one in use is lit, and the one a list was left on is lit a little.
fn line(press: Press, height: f32, lit: Option<Color>) -> impl Bundle {
    let node = Node {
        min_height: px(height),
        align_items: AlignItems::Center,
        column_gap: px(8),
        padding: UiRect::axes(px(8), px(4)),
        margin: UiRect::bottom(px(2)),
        border_radius: BorderRadius::all(px(3)),
        ..default()
    };
    (press, node, BackgroundColor(lit.unwrap_or(LINE)))
}

fn swatch(color: Color) -> impl Bundle {
    (Node { width: px(30), height: px(14), border_radius: BorderRadius::all(px(2)), ..default() }, BackgroundColor(color))
}

/// A small picture of an emblem, in a line that is no higher for it.
fn icon(emblem: Emblem, picture: &Handle<Image>) -> impl Bundle {
    let node = Node { width: px(26), height: px(26), margin: UiRect::vertical(px(-4)), ..default() };
    (node, ImageNode { image: picture.clone(), rect: Some(emblem.icon()), ..default() })
}

fn rows(pane: &mut ChildSpawnerCommands, editor: &Editor, designs: &Designs) {
    let design = &designs.chosen[editor.who];
    pane.spawn(Node { column_gap: px(6), margin: UiRect::bottom(px(6)), ..default() }).with_children(|tabs| {
        for (who, name) in ["Your mech", "The bot's mech"].into_iter().enumerate() {
            let on = who == editor.who;
            tabs.spawn(line(Press::Mech(who), 32.0, on.then_some(LIT))).with_child((
                Text::new(name),
                small(16.0),
                TextColor(if on { TEXT } else { FAINT }),
            ));
        }
    });
    pane.spawn(Node { column_gap: px(6), margin: UiRect::bottom(px(6)), ..default() }).with_children(|tabs| {
        for (page, (name, _)) in PAGES.iter().enumerate() {
            let on = page == editor.page;
            tabs.spawn(line(Press::Page(page), 28.0, on.then_some(DIM_LIT))).with_child((
                Text::new(*name),
                small(15.0),
                TextColor(if on { TEXT } else { FAINT }),
            ));
        }
    });
    for (index, row) in editor.rows().enumerate() {
        match row {
            Row::Part(Slot::Head) => drop(pane.spawn(heading("PARTS"))),
            Row::Part(Slot::RightHand) => drop(pane.spawn(heading("WEAPONS"))),
            Row::Part(Slot::Fitting1) => drop(pane.spawn(heading("FITTINGS AND CORE"))),
            Row::Pattern => drop(pane.spawn(heading("HOW IT IS PUT ON"))),
            Row::Name => drop(pane.spawn(heading("NAME AND EMBLEM"))),
            Row::Worn(Worn::Crest) => drop(pane.spawn(heading("BOLTED ON"))),
            Row::Worn(Worn::Cloak) => drop(pane.spawn(heading("CLOTH"))),
            Row::Tens => drop(pane.spawn(heading("NUMBER"))),
            Row::Paint(Paintable::Flame) => drop(pane.spawn(heading("WHAT IT BURNS"))),
            Row::Paint(Paintable::Shots) if editor.part.is_some() => drop(pane.spawn(heading("WHAT IT FIRES"))),
            Row::Keep => drop(pane.spawn(heading(""))),
            _ => {}
        }
        let here = index == editor.row;
        let lit = here.then_some(if editor.trying.is_some() { DIM_LIT } else { LIT });
        pane.spawn(line(Press::Row(index), 30.0, lit)).with_children(|line| {
            let (name, value, color) = described(row, editor, design);
            let wide = Node { width: px(112), ..default() };
            line.spawn((Text::new(name), small(14.0), TextColor(if here { TEXT } else { FAINT }), wide));
            if let Some(color) = color {
                line.spawn(swatch(color));
            }
            line.spawn((Text::new(value), small(16.0), TextColor(TEXT)));
        });
    }
}

/// What a row is called, and what the mech has there.
fn described(row: Row, editor: &Editor, design: &crate::design::Design) -> (&'static str, String, Option<Color>) {
    let coat = design.paint.at(editor.part);
    match row {
        Row::Design => ("Design", design.name.clone(), None),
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

fn list(pane: &mut ChildSpawnerCommands, editor: &Editor, choices: &[Choice], emblems: Option<&Handle<Image>>) {
    let about = match editor.row() {
        Row::Design => "Start from a whole design",
        Row::Where => "What the paint goes on",
        Row::Weather => "How much of it there is, the wear says",
        Row::Paint(Paintable::Shots) => "Beams and plasma. Bullets and shells burn powder, whoever fires them",
        Row::Keep => "Save this mech in one of these places",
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
        pane.spawn((Text::new(about), small(15.0), TextColor(TEXT), Node { margin: UiRect::bottom(px(8)), ..default() }));
    }
    if let Some(typed) = &editor.typing {
        let node = Node { margin: UiRect::vertical(px(8)), ..default() };
        pane.spawn((Text::new(format!("{typed}_")), small(30.0), TextColor(AMBER), node));
        return;
    }
    // Long lists have low lines, or they wouldn't fit.
    let low = choices.len() > 16 || choices.iter().any(|choice| choice.color.is_some());
    // There are many designs, and little to say about each: two columns, one read after the other.
    let beside = editor.row() == Row::Design;
    let rows = if beside { choices.len().div_ceil(2) } else { choices.len() };
    let columns = Node { column_gap: px(6), ..default() };
    pane.spawn(columns).with_children(|columns| {
        for (column, some) in choices.chunks(rows.max(1)).enumerate() {
            let node = Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() };
            columns.spawn(node).with_children(|pane| {
                for (index, choice) in some.iter().enumerate() {
                    let height = if low || beside { 26.0 } else { 42.0 };
                    one(pane, editor, column * rows + index, choice, height, emblems);
                }
            });
        }
    });
    if !editor.note.is_empty() {
        pane.spawn((Text::new(&editor.note), small(14.0), TextColor(AMBER), Node { margin: UiRect::top(px(6)), ..default() }));
    }
}

/// One line of a list.
fn one(
    pane: &mut ChildSpawnerCommands,
    editor: &Editor,
    index: usize,
    choice: &Choice,
    height: f32,
    emblems: Option<&Handle<Image>>,
) {
    let beside = editor.row() == Row::Design;
    let lit = (editor.trying == Some(index)).then_some(LIT);
    pane.spawn(line(Press::Choice(index), height, lit)).with_children(|line| {
        if let Some(color) = choice.color {
            line.spawn(swatch(color));
        }
        if let Some((emblem, picture)) = choice.emblem.zip(emblems) {
            line.spawn(icon(emblem, picture));
        }
        let words = Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() };
        let words =
            if beside { Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, ..words } } else { words };
        line.spawn(words).with_children(|words| {
            let wide = Node { flex_grow: if beside { 1.0 } else { 0.0 }, ..default() };
            words.spawn((Text::new(&choice.name), small(16.0), TextColor(if choice.chosen { AMBER } else { TEXT }), wide));
            if !choice.about.is_empty() {
                words.spawn((Text::new(&choice.about), small(12.0), TextColor(FAINT)));
            }
        });
        // Beside each other there is no room for it, and the color says it too.
        if choice.chosen && !beside {
            line.spawn((Text::new(if editor.row() == Row::Keep { "THIS ONE" } else { "FITTED" }), small(12.0), TextColor(AMBER)));
        }
    });
}

/// The mech as it is, and what the choice that is being tried would make of it.
fn numbers(pane: &mut ChildSpawnerCommands, editor: &Editor, designs: &Designs, sim: &Sim) {
    let (now, then) = (&designs.chosen[editor.who].loadout, &designs.shown(editor.who).loadout);
    let slot = match editor.row() {
        Row::Part(slot) => Some(slot),
        Row::Design | Row::Fight => None,
        _ => return,
    };
    let game = &sim.world.tuning;
    if let Some(slot) = slot.filter(|slot| Slot::MOUNTS.contains(slot)) {
        pane.spawn(heading(format!("THIS WEAPON: {}", then.get(slot).name.to_uppercase())));
        figures::weapon(slot, now, then, game).iter().for_each(|figure| bar(pane, figure));
    }
    pane.spawn(heading("THE WHOLE MECH"));
    figures::body(slot, now, then, game).iter().for_each(|figure| bar(pane, figure));
}

fn bar(pane: &mut ChildSpawnerCommands, figure: &Figure) {
    let change = figure.change();
    let color = match figure.gain() {
        _ if change.is_none() => FAINT,
        Some(true) => GAIN,
        Some(false) => LOSS,
        None => NEITHER,
    };
    let text = if change.is_some() { TEXT } else { FAINT };
    let row = Node { height: px(18), align_items: AlignItems::Center, column_gap: px(8), ..default() };
    pane.spawn(row).with_children(|row| {
        let column = |width: f32| Node { width: px(width), flex_shrink: 0.0, ..default() };
        let right = TextLayout::justify(Justify::Right);
        row.spawn((Text::new(figure.name), small(12.5), TextColor(text), column(184.0)));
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
        row.spawn((Text::new(value.trim_end()), small(12.5), TextColor(text), right, column(86.0)));
        row.spawn((Text::new(change.unwrap_or_default()), small(12.5), TextColor(color), right, column(58.0)));
    });
}
