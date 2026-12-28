//! The tuning panel: every number that shapes how the mechs move, fight and feel, changed while playing.
//! F5 saves the ones that were changed to `tuning.toml`, which is read at the start.

use crate::controls::Controls;
use crate::letters::typed;
use crate::sim::Sim;
use crate::view_tuning::{ViewParam, ViewTuning};
use bevy::prelude::*;
use mech_sim::{Fp, Param, Tuning};
use std::fmt::Write;

const FILE: &str = "tuning.toml";
/// Rows on screen at once.
const ROWS: usize = 17;

/// One line of the panel: a number of the simulation's or of the view's.
#[derive(Clone, Copy)]
enum Row {
    Sim(&'static Param),
    View(&'static ViewParam),
}

fn rows() -> impl Iterator<Item = Row> {
    Tuning::PARAMS.iter().map(Row::Sim).chain(ViewTuning::PARAMS.iter().map(Row::View))
}

impl Row {
    fn name(self) -> &'static str {
        match self {
            Self::Sim(param) => param.name,
            Self::View(param) => param.name,
        }
    }

    /// Its section in the panel and the saved file.
    fn section(self) -> &'static str {
        match self {
            Self::Sim(param) => param.group,
            Self::View(_) => "view",
        }
    }

    fn about(self) -> (&'static str, &'static str) {
        match self {
            Self::Sim(param) => (param.unit, param.help),
            Self::View(param) => (param.unit, param.help),
        }
    }

    fn get(self, movement: &Tuning, view: &ViewTuning) -> f64 {
        match self {
            Self::Sim(param) => param.get(movement).to_num(),
            Self::View(param) => f64::from(param.get(view)),
        }
    }

    fn change(self, steps: f32, movement: &mut Tuning, view: &mut ViewTuning) {
        match self {
            Self::Sim(param) => {
                param.set(movement, param.get(movement).saturating_add(param.step.saturating_mul(Fp::from_num(steps))))
            }
            Self::View(param) => param.set(view, param.get(view) + param.step * steps),
        }
    }

    fn reset(self, movement: &mut Tuning, view: &mut ViewTuning) {
        match self {
            Self::Sim(param) => param.set(movement, param.get(&Tuning::default())),
            Self::View(param) => param.set(view, param.get(&ViewTuning::default())),
        }
    }

    fn is_changed(self, movement: &Tuning, view: &ViewTuning) -> bool {
        self.get(movement, view) != self.get(&Tuning::default(), &ViewTuning::default())
    }
}

#[derive(Resource, Default)]
pub struct Panel {
    open: bool,
    row: usize,
    /// How long an arrow has been held, to repeat it.
    held: f32,
    repeats: u32,
    note: String,
}

#[derive(Component)]
struct PanelText;

pub fn plugin(app: &mut App) {
    app.init_resource::<Panel>()
        .init_resource::<ViewTuning>()
        .add_systems(Startup, (load, build))
        .add_systems(Update, (drive.run_if(|controls: Res<Controls>| controls.playing), draw).chain());
}

/// A run condition. The panel is worked with the arrows and the D-pad.
pub fn open(panel: Res<Panel>) -> bool {
    panel.open
}

fn build(mut commands: Commands) {
    commands.spawn((
        PanelText,
        Text::default(),
        typed(14.0),
        Node {
            position_type: PositionType::Absolute,
            right: px(12),
            top: px(12),
            width: px(470),
            padding: UiRect::all(px(10)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.72)),
        Visibility::Hidden,
    ));
}

fn drive(
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut panel: ResMut<Panel>,
    mut sim: ResMut<Sim>,
    mut view: ResMut<ViewTuning>,
) {
    let pad_pressed = |button| pads.iter().any(|pad| pad.pressed(button));
    let pad_tapped = |button| pads.iter().any(|pad| pad.just_pressed(button));
    if keys.just_pressed(KeyCode::F2) || pad_tapped(GamepadButton::Select) {
        panel.open = !panel.open;
    }
    if !panel.open {
        return;
    }
    let count = rows().count();
    let arrow = |key, button| (keys.just_pressed(key) || pad_tapped(button), keys.pressed(key) || pad_pressed(button));
    let (up, down) = (arrow(KeyCode::ArrowUp, GamepadButton::DPadUp), arrow(KeyCode::ArrowDown, GamepadButton::DPadDown));
    let (less, more) = (arrow(KeyCode::ArrowLeft, GamepadButton::DPadLeft), arrow(KeyCode::ArrowRight, GamepadButton::DPadRight));

    // Held, an arrow repeats, and speeds up after a while.
    let tapped = up.0 || down.0 || less.0 || more.0;
    let mut times = 0;
    if tapped {
        (panel.held, panel.repeats, times) = (0.0, 0, 1);
    } else if up.1 || down.1 || less.1 || more.1 {
        panel.held += time.delta_secs();
        let due = ((panel.held - 0.35).max(0.0) * if panel.held > 1.5 { 30.0 } else { 14.0 }) as u32;
        times = due.saturating_sub(panel.repeats);
        panel.repeats = panel.repeats.max(due);
    }
    // A quick tap can be down and up again within one frame, so a tap counts as well as a hold.
    let direction = |plus: (bool, bool), minus: (bool, bool)| i32::from(plus.0 || plus.1) - i32::from(minus.0 || minus.1);
    let rows_down = direction(down, up) * times as i32;
    panel.row = (panel.row as i32 + rows_down).rem_euclid(count as i32) as usize;
    // From one section to the next.
    if keys.just_pressed(KeyCode::PageDown) || keys.just_pressed(KeyCode::PageUp) {
        let down = keys.just_pressed(KeyCode::PageDown);
        panel.row = section_from(panel.row, down);
    }
    let steps = direction(more, less) * times as i32;
    let row = rows().nth(panel.row).expect("the row is in range");
    if steps != 0 {
        row.change(steps as f32, &mut sim.world.tuning, &mut view);
        panel.note.clear();
    }
    if keys.just_pressed(KeyCode::Backspace) {
        row.reset(&mut sim.world.tuning, &mut view);
    }
    if keys.just_pressed(KeyCode::F5) {
        panel.note = match std::fs::write(FILE, to_file(&sim.world.tuning, &view)) {
            Ok(()) => format!("saved to {FILE}"),
            Err(why) => format!("could not save {FILE}: {why}"),
        };
    }
}

fn draw(panel: Res<Panel>, sim: Res<Sim>, view: Res<ViewTuning>, text: Single<(&mut Text, &mut Visibility), With<PanelText>>) {
    let (mut text, mut visibility) = text.into_inner();
    visibility.set_if_neq(if panel.open { Visibility::Inherited } else { Visibility::Hidden });
    if !panel.open {
        return;
    }
    let all: Vec<Row> = rows().collect();
    let first = panel.row.saturating_sub(ROWS / 2).min(all.len() - ROWS);
    let mut words =
        String::from("up/down choose, left/right change, PgUp/PgDn section\nBackspace default, F5 save, F2 close\n\n");
    for (index, row) in all.iter().enumerate().skip(first).take(ROWS) {
        if index == first || all[index - 1].section() != row.section() {
            let _ = writeln!(words, "[{}]", row.section());
        }
        let chosen = if index == panel.row { ">" } else { " " };
        let changed = if row.is_changed(&sim.world.tuning, &view) { " *" } else { "" };
        let value = row.get(&sim.world.tuning, &view);
        let _ = writeln!(words, "{chosen} {}: {} {}{changed}", row.name(), short(value), row.about().0);
    }
    let _ = write!(words, "\n{}\n{}", all[panel.row].about().1, panel.note);
    if text.0 != words {
        text.0 = words;
    }
}

/// The first row of the section after or before the one this row is in.
fn section_from(row: usize, down: bool) -> usize {
    let sections: Vec<&str> = rows().map(Row::section).collect();
    let starts: Vec<usize> = (0..sections.len()).filter(|&at| at == 0 || sections[at] != sections[at - 1]).collect();
    let now = starts.iter().rposition(|&start| start <= row).unwrap_or(0);
    starts[(now + if down { 1 } else { starts.len() - 1 }) % starts.len()]
}

/// Up to three decimals, with no zeros left hanging.
fn short(value: f64) -> String {
    let text = format!("{value:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Only what differs from the defaults, so that a later change to a default still reaches a saved file.
fn to_file(movement: &Tuning, view: &ViewTuning) -> String {
    let mut out = String::from("# Saved by the tuning panel (F5). Only what differs from the defaults is here.\n");
    let mut section = "";
    for row in rows().filter(|row| row.is_changed(movement, view)) {
        let its = row.section();
        if its != section {
            let _ = write!(out, "\n[{its}]\n");
            section = its;
        }
        // Five decimals are finer than the simulation's own steps, so it reads back the same.
        let _ = writeln!(out, "{} = {:.5}", row.name(), row.get(movement, view));
    }
    out
}

/// Reads a saved file over the defaults, and says what it could not use.
fn from_file(text: &str, movement: &mut Tuning, view: &mut ViewTuning) -> Vec<String> {
    let table: toml::Table = match text.parse() {
        Ok(table) => table,
        Err(why) => return vec![format!("not read: {why}")],
    };
    let mut trouble = Vec::new();
    for (section, values) in &table {
        let Some(values) = values.as_table() else {
            trouble.push(format!("{section} is not a section"));
            continue;
        };
        for (name, value) in values {
            let number = value.as_float().or(value.as_integer().map(|whole| whole as f64)).filter(|number| number.is_finite());
            let row = rows().find(|row| row.name() == name && row.section() == section);
            match (row, number) {
                (Some(Row::Sim(param)), Some(number)) => param.set(movement, Fp::saturating_from_num(number)),
                (Some(Row::View(param)), Some(number)) => param.set(view, number as f32),
                (None, _) => trouble.push(format!("nothing is called {name} in [{section}]")),
                (_, None) => trouble.push(format!("{name} is not a number")),
            }
        }
    }
    trouble
}

fn load(mut sim: ResMut<Sim>, mut view: ResMut<ViewTuning>, options: Res<crate::Options>) {
    // A scripted run is for comparing, so it always uses the defaults.
    if options.scripted() {
        return;
    }
    let text = match std::fs::read_to_string(FILE) {
        Ok(text) => text,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return,
        Err(why) => return warn!("{FILE}: {why}"),
    };
    for trouble in from_file(&text, &mut sim.world.tuning, &mut view) {
        warn!("{FILE}: {trouble}");
    }
    sim.restart();
    info!("read {FILE}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_saved_reads_back_exactly() {
        let (mut movement, mut view) = (Tuning::default(), ViewTuning::default());
        for (index, row) in rows().enumerate() {
            row.change(if index % 2 == 0 { 3.0 } else { -1.0 }, &mut movement, &mut view);
        }
        let text = to_file(&movement, &view);
        let (mut back, mut view_back) = (Tuning::default(), ViewTuning::default());
        assert_eq!(from_file(&text, &mut back, &mut view_back), Vec::<String>::new());
        assert_eq!(back, movement);
        for param in ViewTuning::PARAMS {
            assert!((param.get(&view_back) - param.get(&view)).abs() < 1e-4, "{}", param.name);
        }
    }

    /// Down and up again within one frame, as happens to a quick tap when frames are slow.
    #[test]
    fn a_tap_shorter_than_a_frame_still_counts_once() {
        let mut app = App::new();
        app.insert_resource(Sim::new(default(), default(), Tuning::default(), &[default(); 2]))
            .init_resource::<ViewTuning>()
            .init_resource::<Time<Real>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(Panel { open: true, ..default() })
            .add_systems(Update, drive);
        let mut tap = |key| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.clear();
            keys.press(key);
            keys.release(key);
            app.update();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
            app.update();
            let tuning = app.world().resource::<Sim>().world.tuning;
            (app.world().resource::<Panel>().row, tuning.dash_speed)
        };
        let before = Tuning::default().dash_speed;
        assert_eq!(tap(KeyCode::ArrowDown), (1, before));
        assert_eq!(tap(KeyCode::ArrowRight), (1, before + Fp::from_num(5)));
        assert_eq!(tap(KeyCode::ArrowLeft), (1, before));
        assert_eq!(tap(KeyCode::ArrowUp), (0, before));
    }

    #[test]
    fn untouched_settings_are_not_saved() {
        let mut movement = Tuning::default();
        movement.gravity += Fp::ONE;
        let text = to_file(&movement, &ViewTuning::default());
        assert!(text.contains("gravity") && !text.contains("walk_speed") && !text.contains("[view]"));
    }

    #[test]
    fn a_bad_file_is_reported_and_the_rest_of_it_used() {
        let (mut movement, mut view) = (Tuning::default(), ViewTuning::default());
        let text = "[movement]\ngravity = 1e9\nwings = 2\nwalk_speed = \"fast\"\n[view]\nfov = 70\n";
        assert_eq!(from_file(text, &mut movement, &mut view).len(), 2);
        assert_eq!(movement.gravity, Tuning::param("gravity").unwrap().max);
        assert_eq!(view.fov, 70.0);
        assert_eq!(from_file("nonsense", &mut movement, &mut view).len(), 1);
    }
}
