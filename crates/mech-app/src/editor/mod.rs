//! The editor: puts a mech together from parts, weapons and paint while looking at it.
//!
//! On the left is what the mech has in each place, and on the right what could go there. Pointing at
//! a choice tries it on the mech and shows what it would change; picking it keeps it. It works the
//! same with a mouse, the keys or a gamepad. The fight stands still meanwhile, and starts over if
//! one of the mechs is made of something else afterwards.

mod figures;
mod palette;
mod screen;
mod stage;

use crate::Options;
use crate::controls::Controls;
use crate::design::{self, Design, Designs, Garage};
use crate::loading::Loading;
use crate::look::{Look, Style};
use crate::sim::Sim;
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::{ScheduleSystem, SystemParam};
use bevy::input::InputSystems;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use mech_sim::Slot;
use palette::Paintable;
pub use stage::Stage;

/// Radians per pixel the mouse is dragged, and per second at full stick.
const DRAG: f32 = 0.007;
const STICK_TURN: f32 = 2.6;
/// How far a stick has to go to count as an arrow.
const STICK_ARROW: f32 = 0.6;
/// Seconds an arrow is held before it repeats, and then between repeats.
const REPEAT_AFTER: f32 = 0.35;
const REPEAT_EVERY: f32 = 0.09;

/// One line of the list on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    /// A whole design to start from.
    Design,
    Part(Slot),
    Paint(Paintable),
    Wear,
    Keep,
    Fight,
}

const ROWS: &[Row] = &[
    Row::Design,
    Row::Part(Slot::Head),
    Row::Part(Slot::Torso),
    Row::Part(Slot::Arms),
    Row::Part(Slot::Legs),
    Row::Part(Slot::Engines),
    Row::Part(Slot::RightHand),
    Row::Part(Slot::LeftHand),
    Row::Part(Slot::Shoulders),
    Row::Paint(Paintable::Armor),
    Row::Paint(Paintable::Accent),
    Row::Paint(Paintable::Bone),
    Row::Paint(Paintable::Sensor),
    Row::Wear,
    Row::Keep,
    Row::Fight,
];

/// One line of the list on the right.
#[derive(Clone, Debug)]
struct Choice {
    name: String,
    about: String,
    color: Option<Color>,
    gives: Gives,
    /// The mech has it already.
    chosen: bool,
}

#[derive(Clone, Debug)]
enum Gives {
    /// The mech as it would be. Every choice of a part or a paint is one of these.
    Design(Box<Design>),
    /// This mech is kept in that place of the garage.
    Kept(usize),
}

#[derive(Resource)]
pub struct Editor {
    open: bool,
    /// Which mech is on show: the player's, or the bot's.
    who: usize,
    row: usize,
    /// The choice that is being tried, while the list on the right is the one in use.
    trying: Option<usize>,
    /// It was pointed at with the mouse, so it ends when the mouse goes elsewhere.
    pointed: bool,
    garage: Garage,
    /// What happened last, in words.
    note: String,
    /// How far the view was turned by hand from where it goes by itself, and how close it was brought.
    orbit: Vec2,
    zoom: f32,
    dragging: bool,
    /// Where the mouse is, and how far it went since the last frame, in the window's own pixels.
    cursor: Option<Vec2>,
    slid: Vec2,
    /// The mouse moved or clicked while what it could be on had no place yet.
    owed: Pointing,
    held: f32,
    /// It was closed in this frame, by a key that would open it again.
    left: bool,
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
    Row(usize),
    Choice(usize),
}

/// The mouse turns the view only from outside of these.
#[derive(Component)]
struct Pane;

pub fn plugin(app: &mut App) {
    app.insert_resource(Editor::new())
        .add_systems(PreUpdate, systems().after(InputSystems))
        .add_plugins((screen::plugin, stage::plugin));
}

/// All that happens between somebody's hands and the mech.
fn systems() -> ScheduleConfigs<ScheduleSystem> {
    // What opens it closes it too, so it opens last.
    ((point, steer, look_around).chain().run_if(open), enter.run_if(not(open)), try_on).chain()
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
            row: 0,
            trying: None,
            pointed: false,
            garage: std::array::from_fn(|_| Ok(None)),
            note: String::new(),
            orbit: Vec2::ZERO,
            zoom: 1.0,
            dragging: false,
            cursor: None,
            slid: Vec2::ZERO,
            owed: Pointing::default(),
            held: 0.0,
            left: false,
            waiting: false,
            was: Style::Art,
        }
    }

    /// The mech on show.
    pub fn who(&self) -> usize {
        self.who
    }

    /// The slot that is being looked at, if it is one.
    pub fn slot(&self) -> Option<Slot> {
        match ROWS[self.row] {
            Row::Part(slot) => Some(slot),
            _ => None,
        }
    }

    fn go_to(&mut self, row: usize) {
        if self.row != row {
            (self.orbit, self.zoom) = (Vec2::ZERO, 1.0);
        }
        self.row = row;
        self.trying = None;
        self.note.clear();
    }

    fn turn_to(&mut self, who: usize) {
        self.who = who;
        self.trying = None;
        self.note.clear();
    }

    /// What could go where the list on the left is.
    fn choices(&self, designs: &Designs) -> Vec<Choice> {
        let now = &designs.chosen[self.who];
        let same = |other: &Design| other.loadout == now.loadout && other.paint == now.paint;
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
        match ROWS[self.row] {
            Row::Design => {
                let kept = self.garage.iter().flatten().flatten().cloned();
                let all = design::built_in().map(|design| (design, "comes with the game")).chain(kept.map(|own| (own, "yours")));
                all.map(|(design, whose)| {
                    let (name, weight) = (design.name.clone(), design.loadout.weight());
                    let (chosen, gives) = gives(design);
                    Choice { name, about: format!("{weight} t, {whose}"), color: None, gives, chosen }
                })
                .collect()
            }
            Row::Part(slot) => slot
                .choices()
                .map(|item| {
                    let (chosen, gives) = but(&|design| design.loadout.set(slot, item.id).expect("a choice for this slot"));
                    Choice { name: item.name.into(), about: item.about.into(), color: None, gives, chosen }
                })
                .collect(),
            Row::Paint(place) => {
                let own = place.of(&now.paint).filter(|color| !place.colors().any(|(_, known)| known == *color));
                let own = own.map(|color| ("Its own", Some(color)));
                let named = place.colors().map(|(name, color)| (name, Some(color)));
                own.into_iter()
                    .chain([("As it comes", None)])
                    .chain(named)
                    .map(|(name, color)| {
                        let (chosen, gives) = but(&|design| *place.place(&mut design.paint) = color);
                        let color = color.map(|color| Color::from(color.with_alpha(1.0)));
                        Choice { name: name.into(), about: String::new(), color, gives, chosen }
                    })
                    .collect()
            }
            Row::Wear => {
                let worn = now.paint.wear;
                let known = palette::WEAR.iter().any(|(.., wear)| *wear == worn);
                let own = (!known).then_some(("Its own", "", worn));
                let all = own.into_iter().chain(palette::WEAR.iter().copied());
                all.map(|(name, about, wear)| {
                    let (chosen, gives) = but(&|design| design.paint.wear = wear);
                    Choice { name: name.into(), about: about.into(), color: None, gives, chosen }
                })
                .collect()
            }
            Row::Keep => self
                .garage
                .iter()
                .enumerate()
                .map(|(place, kept)| {
                    let (about, chosen) = match kept {
                        Ok(None) => ("empty".into(), false),
                        Ok(Some(design)) => {
                            (format!("{} t: picking it replaces what is there", design.loadout.weight()), same(design))
                        }
                        Err(why) => (why.clone(), false),
                    };
                    Choice { name: place_name(place), about, color: None, gives: Gives::Kept(place), chosen }
                })
                .collect(),
            Row::Fight => Vec::new(),
        }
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
        match choice.gives {
            Gives::Design(design) => {
                self.note = if choice.chosen { String::new() } else { format!("{} it is.", choice.name) };
                designs.chosen[self.who] = *design;
            }
            Gives::Kept(place) => {
                designs.chosen[self.who].name = place_name(place);
                let own = &designs.chosen[self.who];
                self.note = match designs.keep_in_garage(place, own) {
                    Ok(()) => format!("Saved as {}. You find it under Design.", own.name),
                    Err(why) => why,
                };
                self.garage = designs.garage();
            }
        }
    }
}

fn place_name(place: usize) -> String {
    format!("Garage {}", place + 1)
}

/// Everything that can be pressed, held or pushed.
#[derive(SystemParam)]
struct Hands<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    pads: Query<'w, 's, &'static Gamepad>,
}

impl Hands<'_, '_> {
    fn tapped(&self, keys: &[KeyCode], buttons: &[GamepadButton]) -> bool {
        self.keys.any_just_pressed(keys.iter().copied())
            || self.pads.iter().any(|pad| pad.any_just_pressed(buttons.iter().copied()))
    }

    /// -1 up and 1 down, as long as it is held.
    fn down(&self) -> i32 {
        let held = |keys: [KeyCode; 2], button| self.keys.any_pressed(keys) || self.pads.iter().any(|pad| pad.pressed(button));
        let stick =
            self.pads.iter().map(|pad| pad.left_stick().y).fold(0.0, |most: f32, y| if y.abs() > most.abs() { y } else { most });
        let down = held([KeyCode::ArrowDown, KeyCode::KeyS], GamepadButton::DPadDown) || stick < -STICK_ARROW;
        let up = held([KeyCode::ArrowUp, KeyCode::KeyW], GamepadButton::DPadUp) || stick > STICK_ARROW;
        i32::from(down) - i32::from(up)
    }
}

/// Opens from the pause screen.
fn enter(
    hands: Hands,
    options: Res<Options>,
    controls: Res<Controls>,
    designs: Res<Designs>,
    mut editor: ResMut<Editor>,
    mut look: ResMut<Look>,
) {
    if std::mem::take(&mut editor.bypass_change_detection().left) {
        return;
    }
    if controls.playing || options.autotest.is_some() || !hands.tapped(&[KeyCode::Tab], &[GamepadButton::North]) {
        return;
    }
    *editor =
        Editor { open: true, garage: designs.garage(), was: look.wanted, row: editor.row, who: editor.who, ..Editor::new() };
    // There is nothing to see of a paint, and little of a part, on grey blocks.
    look.wanted = Style::Art;
}

/// Back to the pause screen, or right into the fight.
fn leave(editor: &mut Editor, designs: &mut Designs, sim: &mut Sim, controls: &mut Controls, look: &mut Look, fight: bool) {
    (editor.open, editor.left, editor.trying, designs.tried) = (false, true, None, None);
    look.wanted = editor.was;
    designs.keep_for_next_time();
    if sim.refit(&designs.loadouts()) {
        (controls.yaw, controls.pitch) = (0.0, 0.0);
    }
    controls.begin |= fight;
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
        Some(Press::Mech(who)) if owed.clicked => editor.turn_to(who),
        Some(Press::Row(row)) if owed.clicked => {
            editor.go_to(row);
            if ROWS[row] == Row::Fight {
                leave(editor, &mut designs, &mut sim, &mut controls, &mut look, true);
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
    mut was_down: Local<i32>,
) {
    let editor = editor.bypass_change_detection();
    if !editor.open {
        return;
    }
    let designs = designs.bypass_change_detection();
    let down = hands.down();
    // A quick tap can be down and up again within one frame, so a tap counts as well as a hold.
    let tapped = i32::from(hands.tapped(&[KeyCode::ArrowDown, KeyCode::KeyS], &[GamepadButton::DPadDown]))
        - i32::from(hands.tapped(&[KeyCode::ArrowUp, KeyCode::KeyW], &[GamepadButton::DPadUp]));
    let mut step = tapped;
    if tapped != 0 || down != *was_down {
        editor.held = 0.0;
        step = if tapped != 0 { tapped } else { down };
    } else if down != 0 {
        editor.held += time.delta_secs();
        if editor.held > REPEAT_AFTER {
            editor.held -= REPEAT_EVERY;
            step = down;
        }
    }
    *was_down = down;
    let around = |at: usize, count: usize| (at as i32 + step).rem_euclid(count.max(1) as i32) as usize;
    if step != 0 {
        match editor.trying {
            Some(at) => {
                let count = editor.choices(designs).len();
                (editor.trying, editor.pointed) = (Some(around(at, count)), false);
            }
            None => editor.go_to(around(editor.row, ROWS.len())),
        }
    }

    let picks = hands.tapped(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space], &[GamepadButton::South]);
    let right = hands.tapped(&[KeyCode::ArrowRight, KeyCode::KeyD], &[GamepadButton::DPadRight]);
    let left = hands.tapped(&[KeyCode::ArrowLeft, KeyCode::KeyA], &[GamepadButton::DPadLeft]);
    let back = hands.tapped(&[KeyCode::Escape, KeyCode::Backspace], &[GamepadButton::East]);
    if hands.tapped(&[KeyCode::KeyQ, KeyCode::KeyE], &[GamepadButton::LeftTrigger, GamepadButton::RightTrigger]) {
        editor.turn_to(1 - editor.who);
    } else if hands.tapped(&[], &[GamepadButton::Start]) || (picks && ROWS[editor.row] == Row::Fight) {
        leave(editor, designs, &mut sim, &mut controls, &mut look, true);
    } else if hands.tapped(&[KeyCode::Tab], &[]) || (back && editor.trying.is_none()) {
        leave(editor, designs, &mut sim, &mut controls, &mut look, false);
    } else if let Some(choice) = editor.trying {
        if picks {
            editor.pick(choice, designs);
        }
        if picks || left || back {
            (editor.trying, editor.pointed) = (None, false);
        }
    } else if picks || right {
        editor.start_trying(designs);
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
    mut editor: ResMut<Editor>,
    mut designs: ResMut<Designs>,
    mut before: Local<Option<Shows>>,
) {
    let waiting = look.shown != Style::Art || !loading.ready;
    editor.bypass_change_detection().waiting = waiting;
    let choice = editor.trying.and_then(|choice| editor.choices(&designs).into_iter().nth(choice));
    let tried = choice.and_then(|choice| match choice.gives {
        Gives::Design(design) if !choice.chosen => Some((editor.who, *design)),
        _ => None,
    });
    if designs.tried != tried {
        designs.tried = tried;
    }
    let now = Shows {
        open: editor.open,
        who: editor.who,
        row: editor.row,
        trying: editor.trying,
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
    who: usize,
    row: usize,
    trying: Option<usize>,
    waiting: bool,
    note: String,
    chosen: [Design; 2],
}

#[cfg(test)]
mod tests {
    use super::*;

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
                .insert_resource(Sim::new(default(), default(), &[default(); 2]))
                .insert_resource(Look { wanted: Style::Plain, shown: Style::Plain })
                .init_resource::<Options>()
                .init_resource::<Loading>()
                .init_resource::<Controls>()
                .init_resource::<Time<Real>>()
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<ButtonInput<MouseButton>>()
                .init_resource::<AccumulatedMouseScroll>()
                .add_systems(Update, systems());
            let pad = app.world_mut().spawn(Gamepad::default()).id();
            Self { app, pad, folder }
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
            while ROWS[self.editor().row] != row {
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
        use GamepadButton::{DPadDown, DPadRight, East, North, South, Start};
        let mut play = Play::new("part");
        play.tap(North);
        assert!(play.editor().open);
        play.go(Row::Part(Slot::Torso));
        play.tap(DPadRight);
        play.tap(DPadDown);
        assert_eq!(play.part(Slot::Torso), ["rampart", "cuirass"]);
        play.tap(East);
        assert_eq!(play.part(Slot::Torso), ["cuirass", "cuirass"]);
        play.tap(DPadRight);
        play.tap(DPadDown);
        play.tap(South);
        assert_eq!(play.part(Slot::Torso), ["rampart", "rampart"]);
        assert_eq!(play.designs().chosen[0].name, "Your own");

        // Nothing reaches the fight before the editor is left.
        let armor = |play: &Play| play.app.world().resource::<Sim>().world.rig(0).body.armor_max;
        let before = armor(&play);
        play.tap(Start);
        assert!(!play.editor().open && play.app.world().resource::<Controls>().begin);
        assert!(armor(&play) > before);
    }

    #[test]
    fn the_key_that_leaves_does_not_open_it_again() {
        let mut play = Play::new("leave");
        let mut tab = || {
            let mut keys = play.app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.clear();
            keys.press(KeyCode::Tab);
            keys.release(KeyCode::Tab);
            play.app.update();
            play.app.world().resource::<Editor>().open
        };
        assert_eq!([tab(), tab()], [true, false]);
    }

    #[test]
    fn what_is_saved_can_be_put_on_the_other_mech_and_is_there_the_next_time() {
        use GamepadButton::{DPadRight, DPadUp, LeftTrigger, North, South, Start};
        let mut play = Play::new("save");
        play.tap(North);
        play.go(Row::Paint(Paintable::Accent));
        play.tap(DPadRight);
        play.tap(DPadUp);
        play.tap(South);
        play.go(Row::Keep);
        play.tap(South);
        play.tap(South);
        assert!(play.editor().note.contains("Garage 1"), "{}", play.editor().note);
        let painted = play.designs().chosen[0].clone();
        assert!(painted.paint.accent.is_some());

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
    fn every_row_has_the_choice_the_mech_already_has() {
        let designs = Designs::named(&[None, Some(Design::find("kestrel").unwrap())]);
        for who in 0..2 {
            for row in (0..ROWS.len()).filter(|row| !matches!(ROWS[*row], Row::Keep | Row::Fight)) {
                let choices = Editor { who, row, ..Editor::new() }.choices(&designs);
                assert_eq!(choices.iter().filter(|choice| choice.chosen).count(), 1, "{:?} of mech {who}", ROWS[row]);
            }
        }
    }
}
