//! What the editor shows on top of the picture: the two lists, and the numbers under the right one.
//! It is put together anew whenever something changes, which only happens when somebody moves.

use super::figures::{self, Figure};
use super::{Choice, Editor, Pane, Press, ROWS, Row};
use crate::Draw;
use crate::design::Designs;
use crate::hud::small;
use crate::resolution::Backdrop;
use crate::sim::Sim;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use mech_sim::Slot;

/// The window the sizes here are meant for. In a larger or smaller one everything grows or shrinks.
const MEANT_FOR: Vec2 = Vec2::new(1440.0, 900.0);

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
Drag, right stick       turn the view
Wheel, triggers         closer
Q, E, bumpers           the other mech";

#[derive(Component)]
struct Screen;

/// How something else on the screen was laid out before the editor hid it.
#[derive(Component)]
struct PutAway(Display);

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (put_away, draw).in_set(Draw::Hud).run_if(resource_changed::<Editor>))
        .add_systems(Update, fit_window.in_set(Draw::Hud));
}

/// Hides everything else that lies over the picture, and brings it back.
fn put_away(
    mut commands: Commands,
    editor: Res<Editor>,
    mut others: Query<(Entity, &mut Node, Option<&PutAway>), (Without<ChildOf>, Without<Screen>, Without<Backdrop>)>,
) {
    for (entity, mut node, away) in &mut others {
        match away {
            None if editor.open => {
                commands.entity(entity).insert(PutAway(node.display));
                node.display = Display::None;
            }
            Some(PutAway(display)) if !editor.open => {
                node.display = *display;
                commands.entity(entity).remove::<PutAway>();
            }
            _ => {}
        }
    }
}

fn fit_window(editor: Res<Editor>, window: Option<Single<&Window, With<PrimaryWindow>>>, mut scale: ResMut<UiScale>) {
    let size = window.map_or(MEANT_FOR, |window| window.size());
    let wanted = if editor.open { (size / MEANT_FOR).min_element().max(0.4) } else { 1.0 };
    if scale.0 != wanted {
        scale.0 = wanted;
    }
}

fn draw(mut commands: Commands, editor: Res<Editor>, designs: Res<Designs>, sim: Res<Sim>, old: Query<Entity, With<Screen>>) {
    for old in &old {
        commands.entity(old).despawn();
    }
    if !editor.open {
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
    commands.spawn((Screen, whole)).with_children(|whole| {
        whole.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(10), ..default() }).with_children(|left| {
            left.spawn(pane(330.0)).with_children(|pane| rows(pane, &editor, &designs));
            left.spawn(pane(330.0)).with_child((Text::new(HELP), small(12.5), TextColor(FAINT)));
        });
        if editor.waiting {
            whole.spawn((Text::new("Getting the mechs ready"), small(20.0), TextColor(AMBER)));
        }
        let choices = editor.choices(&designs);
        whole.spawn(pane(476.0)).with_children(|pane| {
            list(pane, &editor, &choices);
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
    for (index, row) in ROWS.iter().enumerate() {
        match row {
            Row::Part(Slot::Head) => drop(pane.spawn(heading("PARTS"))),
            Row::Part(Slot::RightHand) => drop(pane.spawn(heading("WEAPONS"))),
            Row::Paint(super::Paintable::Armor) => drop(pane.spawn(heading("PAINT"))),
            Row::Keep => drop(pane.spawn(heading(""))),
            _ => {}
        }
        let here = index == editor.row;
        let lit = here.then_some(if editor.trying.is_some() { DIM_LIT } else { LIT });
        pane.spawn(line(Press::Row(index), 30.0, lit)).with_children(|line| {
            let (name, value, color) = described(*row, design);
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
fn described(row: Row, design: &crate::design::Design) -> (&'static str, String, Option<Color>) {
    match row {
        Row::Design => ("Design", design.name.clone(), None),
        Row::Part(slot) => (slot_name(slot), design.loadout.get(slot).name.into(), None),
        Row::Paint(place) => match place.of(&design.paint) {
            None => (place.name(), "As it comes".into(), None),
            Some(color) => {
                let known = place.colors().find(|(_, known)| *known == color);
                (place.name(), known.map_or("Its own", |(name, _)| name).into(), Some(color.into()))
            }
        },
        Row::Wear => {
            let known = super::palette::WEAR.iter().find(|(.., wear)| *wear == design.paint.wear);
            ("Wear", known.map_or("Its own", |(name, ..)| name).into(), None)
        }
        Row::Keep => ("Save", "in the garage".into(), None),
        Row::Fight => ("Fight", "with these mechs".into(), None),
    }
}

fn slot_name(slot: Slot) -> &'static str {
    match slot {
        Slot::Head => "Head",
        Slot::Torso => "Torso",
        Slot::Arms => "Arms",
        Slot::Legs => "Legs",
        Slot::Engines => "Engines",
        Slot::RightHand => "Right hand",
        Slot::Shoulders => "Shoulders",
        Slot::LeftHand => "Left hand",
    }
}

fn list(pane: &mut ChildSpawnerCommands, editor: &Editor, choices: &[Choice]) {
    let about = match ROWS[editor.row] {
        Row::Design => "Start from a whole design",
        Row::Keep => "Save this mech in one of these places",
        Row::Fight => "Starts the fight. It starts over if a mech was changed",
        _ => "",
    };
    if !about.is_empty() {
        pane.spawn((Text::new(about), small(15.0), TextColor(TEXT), Node { margin: UiRect::bottom(px(8)), ..default() }));
    }
    let colors = choices.iter().any(|choice| choice.color.is_some());
    for (index, choice) in choices.iter().enumerate() {
        let lit = (editor.trying == Some(index)).then_some(LIT);
        pane.spawn(line(Press::Choice(index), if colors { 26.0 } else { 42.0 }, lit)).with_children(|line| {
            if let Some(color) = choice.color {
                line.spawn(swatch(color));
            }
            let words = Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() };
            line.spawn(words).with_children(|words| {
                words.spawn((Text::new(&choice.name), small(16.0), TextColor(if choice.chosen { AMBER } else { TEXT })));
                if !choice.about.is_empty() {
                    words.spawn((Text::new(&choice.about), small(12.0), TextColor(FAINT)));
                }
            });
            if choice.chosen {
                line.spawn((
                    Text::new(if ROWS[editor.row] == Row::Keep { "THIS ONE" } else { "FITTED" }),
                    small(12.0),
                    TextColor(AMBER),
                ));
            }
        });
    }
    if !editor.note.is_empty() {
        pane.spawn((Text::new(&editor.note), small(14.0), TextColor(AMBER), Node { margin: UiRect::top(px(6)), ..default() }));
    }
}

/// The mech as it is, and what the choice that is being tried would make of it.
fn numbers(pane: &mut ChildSpawnerCommands, editor: &Editor, designs: &Designs, sim: &Sim) {
    let (now, then) = (&designs.chosen[editor.who].loadout, &designs.shown(editor.who).loadout);
    let slot = match ROWS[editor.row] {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The 3D picture is a node as well, and the mech on show is in it.
    #[test]
    fn the_editor_hides_the_readouts_but_not_the_picture() {
        let mut app = App::new();
        app.insert_resource(Editor { open: true, ..Editor::new() }).add_systems(Update, put_away);
        let picture = app.world_mut().spawn((Backdrop, Node::default())).id();
        let readout = app.world_mut().spawn(Node::default()).id();
        let display = |app: &App, node| app.world().get::<Node>(node).unwrap().display;
        app.update();
        assert_eq!((display(&app, picture), display(&app, readout)), (Display::Flex, Display::None));
        app.world_mut().resource_mut::<Editor>().open = false;
        app.update();
        assert_eq!((display(&app, picture), display(&app, readout)), (Display::Flex, Display::Flex));
    }
}
