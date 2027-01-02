//! Armor, energy, charge and speed at the foot of the screen, and on F1 or Create the keys and frame times at the edge. The weapons
//! stand round it and are in `arms`, and what is said in words is decided in `words`.
//!
//! All that a fight shows has the letters and the bone white of the menu, and three places for words: at the top who fights
//! and what the orders are, over the middle what has become of the mech, and under it what to do this moment.

use crate::Draw;
use crate::Options;
use crate::aces::billing;
use crate::arms::label;
use crate::bindings::{Act, Bindings};
use crate::controls::Controls;
use crate::frame_stats::FrameStats;
use crate::hands::Hands;
use crate::letters::{BONE, FAINT, PLATE, narrow, stencil, typed};
use crate::loading::Loading;
use crate::look::{Look, Style};
use crate::online::{self, Online};
use crate::pads::{self, Names};
use crate::sim::{Fight, PLAYER, Shown, Sim};
use crate::survival;
use crate::words::{self, BOOST_OFF, Words};
use bevy::prelude::*;
use mech_sim::{Loadout, Slot, TICKS_PER_SECOND, Weapon};

/// Seconds into a fight for which it says how to see the keys.
const HINTS: u32 = 10;
/// How wide the bars are, in pixels, and how far their lower edge is from that of the screen.
pub const WIDE: f32 = 372.0;
pub const FOOT: f32 = 30.0;
/// How tall what stands on that is.
pub const TALL: f32 = 52.0;
/// How far up from the edge of the screen it is darker behind them.
const SHADE: f32 = 190.0;
/// From the edge of the screen to what is at the top.
pub const TOP: f32 = 24.0;
/// Seconds that armor which was just lost still shows, and the share of all of it that then goes in a second.
const STANDS: f32 = 0.5;
const DRAINS: f32 = 0.6;
/// Below this share of its armor a mech is in danger.
const LOW: f32 = 0.3;

const BEHIND: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
const DANGER: Color = Color::srgb(1.0, 0.25, 0.15);
const LOST: Color = Color::srgb(1.0, 0.5, 0.16);

#[derive(Component, Clone, Copy, PartialEq)]
enum Piece {
    Armor,
    /// What was lost of it just now.
    Lost,
    ArmorNumber,
    Score,
    Energy,
    Charge,
    /// What the charge fills, which is only there while it does.
    ChargeFrame,
    Speed,
    State,
    Frames,
    Help,
    /// The keys in it, and what each does.
    Keys,
    Does,
    /// That there is such a list.
    Hint,
    Loading,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, (bars, words, shown_or_not).after(words::decide).in_set(Draw::Hud));
}

/// Keeps letters readable over snow and fire.
pub fn shadow() -> TextShadow {
    TextShadow { offset: Vec2::splat(1.5), color: Color::linear_rgba(0.0, 0.0, 0.0, 0.8) }
}

/// Letters of this size. The narrow face looks smaller than others of the same size do.
pub fn small(size: f32) -> (TextFont, TextShadow) {
    (narrow((size * 1.15).round()), shadow())
}

/// The same for what is called out, in the stencil.
pub fn loud(size: f32) -> (TextFont, TextShadow) {
    (stencil(size), shadow())
}

fn build(mut commands: Commands, options: Res<Options>) {
    let pale = TextColor(FAINT);
    let middle = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands.spawn((
        middle,
        children![(Node { width: px(5), height: px(5), ..default() }, BackgroundColor(Color::srgba(0.6, 1.0, 0.9, 0.9)))],
    ));
    // Dark enough behind the letters to read them over snow and white light, and too soft to be seen as a thing of its own.
    let ground =
        Node { position_type: PositionType::Absolute, bottom: px(0), width: percent(100), height: px(SHADE), ..default() };
    let from = ColorStop::percent(Color::srgba(0.0, 0.0, 0.0, 0.5), 0.0);
    let shade = LinearGradient::to_top(vec![from, ColorStop::percent(Color::NONE, 100.0)]);
    commands.spawn((ground, BackgroundGradient::from(shade), GlobalZIndex(-2)));
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    let fill = |piece: Piece, color: Color| (piece, whole.clone(), BackgroundColor(color));
    let track = |height: f32| (Node { width: percent(100), height: px(height), ..default() }, BackgroundColor(BEHIND));
    let foot = Node {
        position_type: PositionType::Absolute,
        bottom: px(FOOT),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let block = Node {
        width: px(WIDE),
        height: px(TALL),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::FlexEnd,
        row_gap: px(4),
        ..default()
    };
    commands.spawn(foot).with_children(|foot| {
        foot.spawn(block).with_children(|block| {
            // How much is left on the left, and how fast it goes on the right.
            let numbers = Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::End,
                ..default()
            };
            block.spawn(numbers).with_children(|row| {
                row.spawn((Piece::ArmorNumber, Text::default(), small(25.0), TextColor(BONE)));
                row.spawn((Piece::Speed, Text::default(), small(17.0), pale));
            });
            block.spawn((track(11.0), children![fill(Piece::Lost, LOST), fill(Piece::Armor, BONE)]));
            block.spawn((track(6.0), children![fill(Piece::Energy, Color::WHITE)]));
            // Under all of it, so that nothing moves when it comes.
            let under = Node { position_type: PositionType::Absolute, bottom: px(-11), ..track(6.0).0 };
            let charge = fill(Piece::Charge, Color::WHITE);
            block.spawn((Piece::ChargeFrame, under, BackgroundColor(BEHIND), Visibility::Hidden, children![charge]));
        });
    });
    let top = Node { bottom: auto(), top: px(TOP), ..row_across() };
    commands.spawn((top, children![(Piece::Score, Text::default(), small(20.0), TextColor(BONE))]));
    // What has become of it, above the middle, where the mech never covers it.
    commands
        .spawn((above_middle(), children![(Piece::State, Text::default(), small(24.0), TextColor(Color::srgb(1.0, 0.7, 0.35)))]));
    let corner = |top: Val, bottom: Val| Node { position_type: PositionType::Absolute, left: px(14), top, bottom, ..default() };
    commands.spawn((Piece::Frames, Text::default(), typed(15.0), shadow(), pale, corner(px(12), auto()), Visibility::Hidden));
    // Nobody is at the keys in a scripted run.
    if !options.as_new() {
        commands.spawn((Piece::Hint, Text::default(), small(16.0), pale, corner(auto(), px(14))));
    }
    let list = Node { padding: UiRect::axes(px(16), px(11)), column_gap: px(18), ..corner(auto(), px(FOOT + TALL + 14.0)) };
    commands.spawn((Piece::Help, list, BackgroundColor(PLATE), Visibility::Hidden)).with_children(|list| {
        list.spawn((Piece::Keys, Text::default(), small(14.0), TextColor(BONE), TextLayout::no_wrap()));
        list.spawn((Piece::Does, Text::default(), small(14.0), pale, TextLayout::no_wrap()));
    });
    let bottom = Node { bottom: px(FOOT + TALL + 45.0), top: auto(), ..above_middle() };
    commands.spawn((bottom, children![(Piece::Loading, Text::default(), small(20.0), pale)]));
}

fn row_across() -> Node {
    Node { position_type: PositionType::Absolute, width: percent(100), justify_content: JustifyContent::Center, ..default() }
}

/// The list at the edge, for this mech and with what the player has in hand: the keys they picked, or the buttons of their
/// gamepad, and beside each what it does.
fn help(loadout: &Loadout, in_space: bool, commits: bool, names: Names) -> [String; 2] {
    let (ahead, up, down) = if in_space {
        ("fly, and forward is where you look", "straight up", "straight down")
    } else {
        ("move", "burst up, hold to climb", "hover on and off, in the air")
    };
    let (mut keys, mut all) = (Vec::new(), Vec::new());
    let mut line = |key: &str, does: &str| {
        keys.push(key.to_string());
        all.push(does.to_string());
    };
    let of = |act| names.all(act);
    line(&names.moves(), ahead);
    line(if names.on_pad() { "RIGHT STICK" } else { "Mouse" }, "look and aim");
    let arms = [(Act::RightHand, Slot::RightHand), (Act::LeftHand, Slot::LeftHand), (Act::Shoulders, Slot::Shoulders)];
    for (act, slot) in arms.into_iter().filter(|(_, slot)| loadout.weapon(*slot) != Weapon::Bare) {
        line(&of(act), label(loadout.weapon(slot)).1);
    }
    line(&of(Act::Follow), "view follows the target");
    let wheel = if names.on_pad() { "" } else { " / wheel" };
    line(&format!("{}{wheel}", of(Act::Target)), "next target");
    if loadout.has_chest_guns() {
        line(&of(Act::Chest), "open the chest guns, or close them");
    }
    if loadout.core().is_some() {
        line(&of(Act::Core), "spend the core, once it is full");
    }
    line(&of(Act::Reprisal), "reprisal, once near misses fill NERVE");
    if commits {
        line("", "hold it: time slows, aim a dash, then fire a weapon to go");
    }
    line(&of(Act::Jump), up);
    line(&of(Act::Hover), down);
    line(&of(Act::Dash), "dash where you look, hold to keep burning");
    line("", "it throws your aim off");
    line(&of(Act::Afterburner), "hold to charge the afterburner, let go to launch");
    line("", "just as it is full: a burst. Also in a dash");
    line("", "it goes where you look: up too");
    line("", "press again in flight: cut the engines and glide");
    line("", "dash or pull back to break off");
    line(&of(Act::Boost), "boost on and off");
    line(&of(Act::Blade), "firebrand: far faster and easier to hurt, no guns");
    line(&of(Act::RightHand), "with it: lunge");
    line(&of(Act::LeftHand), "with it: parry, held: block");
    line(names.or(names.key(Act::FreeCamera), pads::FREE_CAMERA), "free camera, in free roam");
    if let Names::Pad(_) = names {
        line(names.pauses(), "menu");
        line(names.or("", GamepadButton::Select), "this list, on and off");
        return [keys, all].map(|lines| lines.join("\n"));
    }
    line(&of(Act::Hide), "hide everything but the picture");
    let [restart, next, mute] = [Act::Restart, Act::NextPlace, Act::Mute].map(of);
    line(&format!("{restart}    {next}    Esc"), "restart    next arena    menu, and keys in the settings");
    line(&format!("{mute}    -    ="), "sound on and off    quieter    louder");
    line("F1    F2    F3", "this and frame times    tuning    near misses and speed");
    line("F4    F6    F7    F11", "plain look    sharpness    vsync    full screen");
    [keys, all].map(|lines| lines.join("\n"))
}

fn above_middle() -> Node {
    Node { position_type: PositionType::Absolute, top: percent(24), ..row_across() }
}

/// Armor that was lost stays in another color for a moment, so that a blow is seen by its size.
#[derive(Default)]
struct Trail {
    shows: f32,
    stands: f32,
}

impl Trail {
    fn follow(&mut self, left: f32, before: f32, seconds: f32) {
        if left < before {
            self.stands = STANDS;
        }
        self.stands -= seconds;
        if self.stands <= 0.0 {
            self.shows -= DRAINS * seconds;
        }
        self.shows = self.shows.max(left);
    }
}

fn bars(
    time: Res<Time>,
    sim: Res<Sim>,
    mut bars: Query<(&Piece, &mut Node, &mut BackgroundColor)>,
    (mut trail, mut before): (Local<Trail>, Local<f32>),
) {
    let mech = sim.player();
    let tuning = &sim.world.tuning_of(PLAYER);
    let full: f32 = tuning.energy_max.to_num();
    let armor = mech.armor.to_num::<f32>() / tuning.armor_max.to_num::<f32>();
    trail.follow(armor, *before, time.delta_secs());
    *before = armor;
    for (piece, mut node, mut color) in &mut bars {
        match *piece {
            Piece::Energy => {
                node.width = percent(mech.energy.to_num::<f32>() / full * 100.0);
                color.0 = if mech.burnout { Color::srgb(1.0, 0.2, 0.12) } else { Color::srgb(0.35, 0.85, 1.0) };
            }
            Piece::Charge => {
                let charge: f32 = if mech.charging { mech.charge.to_num() } else { 0.0 };
                node.width = percent(charge * 100.0);
                // Brightest for as long as letting go gives a burst.
                color.0 = if mech.at_the_moment(tuning) {
                    Color::srgb(0.45, 1.0, 0.95)
                } else if charge >= 1.0 {
                    Color::WHITE
                } else {
                    Color::srgb(1.0, 0.55, 0.15)
                };
            }
            Piece::Armor => {
                node.width = percent(armor * 100.0);
                color.0 = if armor < LOW { DANGER } else { BONE };
            }
            // A lesson has a card in place of the list.
            Piece::Help => color.0 = if sim.lesson().is_some() { Color::NONE } else { PLATE },
            Piece::Lost => node.width = percent(trail.shows * 100.0),
            _ => {}
        }
    }
}

fn words(
    time: Res<Time<Real>>,
    (sim, shown): (Res<Sim>, Res<Shown>),
    said: Res<Words>,
    (stats, look, loading): (Res<FrameStats>, Res<Look>, Res<Loading>),
    (bindings, controls): (Res<Bindings>, Res<Controls>),
    online: Option<Res<Online>>,
    mut texts: Query<(&Piece, &mut Text)>,
    mut wait: Local<f32>,
) {
    // Numbers that change every frame can't be read, and each change costs a new layout.
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.08;
    let mech = sim.player();
    let names = controls.names(&bindings);
    let list = help(&mech.loadout, sim.in_space(), sim.world.commits(), names);
    for (piece, mut text) in &mut texts {
        let words = match piece {
            Piece::Speed => format!("{:.0} M/S", shown.player().velocity.length()),
            Piece::State if said.state.words == BOOST_OFF => {
                format!("{BOOST_OFF}: PRESS {}", names.key(Act::Boost))
            }
            Piece::State => said.state.words.to_string(),
            // That hands out the keys one at a time, and its card is where the list would be.
            Piece::Hint | Piece::Keys | Piece::Does if sim.lesson().is_some() => String::new(),
            Piece::Hint if sim.world.tick < HINTS * TICKS_PER_SECOND as u32 => {
                let all = if names.on_pad() { "BUTTONS" } else { "KEYS" };
                format!("{}  ALL THE {all}", names.or("F1", GamepadButton::Select))
            }
            Piece::Hint => String::new(),
            Piece::Loading if look.wanted != look.shown && loading.played => "Loading the detailed look".to_string(),
            Piece::Loading => String::new(),
            Piece::Frames if stats.recent.frames > 0 && look.shown == Style::Plain => format!("{}   plain look", stats.recent),
            Piece::ArmorNumber => format!("{:.0}", mech.armor),
            Piece::Score if sim.alone() => "FREE ROAM".to_string(),
            Piece::Score if sim.fight() == Fight::Practice => format!("PRACTICE RANGE    DESTROYED {}", mech.kills),
            Piece::Score if let Some(stage) = sim.fight().run() => survival::words::tally(&sim.world, stage),
            // It has readouts of its own (mission.rs).
            Piece::Score if sim.world.mission.is_some() || sim.lesson().is_some() => String::new(),
            Piece::Score if sim.world.battle.is_some() => format!("DESTROYED BY YOU    {}", mech.kills),
            Piece::Score => {
                let lost: u16 = sim.world.mechs[1..].iter().map(|mech| mech.kills).sum();
                let who = sim.ace().map_or("BOT", |rival| billing(rival.ace).name).to_uppercase();
                let who = online::against(online.as_deref()).filter(|_| sim.far.is_some()).unwrap_or(who);
                format!("YOU  {} : {lost}  {who}", mech.kills)
            }
            Piece::Keys => list[0].clone(),
            Piece::Does => list[1].clone(),
            Piece::Frames if stats.recent.frames > 0 => stats.recent.to_string(),
            _ => continue,
        };
        if text.0 != words {
            text.0 = words;
        }
    }
}

fn shown_or_not(
    hands: Hands,
    (sim, controls): (Res<Sim>, Res<Controls>),
    mut pieces: Query<(&Piece, &mut Visibility)>,
    mut scene: Local<bool>,
) {
    // The same button skips a scene, which is over by now if it just did.
    let was = std::mem::replace(&mut *scene, sim.stage.now().is_some());
    let on_pad = controls.playing && !was && !*scene && hands.tapped(&[], &[GamepadButton::Select]);
    let turned = on_pad || hands.tapped(&[KeyCode::F1], &[]);
    for (piece, mut visibility) in &mut pieces {
        let show = match piece {
            Piece::Help | Piece::Frames => (*visibility == Visibility::Hidden) == turned,
            // Whoever has found the list needs no hint.
            Piece::Hint => *visibility != Visibility::Hidden && !turned,
            Piece::ChargeFrame => sim.player().charging,
            _ => continue,
        };
        visibility.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::Key;
    use crate::pads::Make;

    #[test]
    fn f1_brings_the_keys_and_the_frame_times_and_puts_them_away() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Controls>()
            .insert_resource(Sim::new(default(), Fight::Duel, default(), &[default(); 2]))
            .add_systems(Update, shown_or_not);
        app.world_mut().resource_mut::<Controls>().playing = true;
        let hidden = [Piece::Help, Piece::Frames].map(|piece| app.world_mut().spawn((piece, Visibility::Hidden)).id());
        let hint = app.world_mut().spawn((Piece::Hint, Visibility::Inherited)).id();
        let pad = app.world_mut().spawn(Gamepad::default()).id();
        let mut on_pad = false;
        let mut after = |press: bool| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            if press && !on_pad {
                keys.press(KeyCode::F1);
            }
            let mut pad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
            pad.digital_mut().reset_all();
            if press && on_pad {
                pad.digital_mut().press(GamepadButton::Select);
            }
            on_pad |= press;
            app.update();
            [hidden[0], hidden[1], hint].map(|piece| *app.world().get::<Visibility>(piece).unwrap() != Visibility::Hidden)
        };
        assert_eq!(after(false), [false, false, true]);
        assert_eq!(after(true), [true, true, false], "whoever has found them needs no hint");
        assert_eq!(after(false), [true, true, false]);
        assert_eq!(after(true), [false, false, false]);
        assert_eq!(after(false), [false, false, false]);
    }

    /// Whether this stands beside this key.
    fn says([keys, all]: &[String; 2], key: &str, does: &str) -> bool {
        keys.lines().zip(all.lines()).any(|line| line == (key, does))
    }

    #[test]
    fn armor_that_is_lost_shows_for_a_moment() {
        let mut trail = Trail { shows: 1.0, stands: 0.0 };
        trail.follow(0.6, 1.0, 0.1);
        assert_eq!(trail.shows, 1.0);
        (0..100).for_each(|_| trail.follow(0.6, 0.6, 0.1));
        assert_eq!(trail.shows, 0.6);
        trail.follow(0.9, 0.6, 0.1);
        assert_eq!(trail.shows, 0.9, "what is mended has nothing to show");
    }

    #[test]
    fn with_a_gamepad_the_list_has_nothing_but_its_buttons() {
        let list = help(&Loadout::default(), false, true, Names::Pad(Make::PlayStation));
        assert!(says(&list, "R2", "laser cannon") && says(&list, "L1", "plasma, charged"), "{list:?}");
        assert!(says(&list, "\u{25cb}", "hover on and off, in the air") && says(&list, "OPTIONS", "menu"));
        assert!(!list[0].contains("NO KEY") && !list[0].contains("F1"), "{list:?}");
    }

    #[test]
    fn the_keys_on_the_screen_say_what_they_do_with_and_without_gravity() {
        let mut keys = Bindings::default();
        let [ground, space] = [false, true].map(|in_space| help(&Loadout::default(), in_space, false, Names::Keys(&keys)));
        assert!(says(&ground, "C", "hover on and off, in the air") && says(&ground, "L-CLICK", "laser cannon"));
        assert!(says(&space, "C", "straight down") && !space[1].contains("hover"));
        assert!(says(&ground, "R-CLICK", "plasma, charged"), "{ground:?}");
        let mut own = Loadout::default();
        own.set(Slot::RightHand, "estoc").unwrap();
        own.set(Slot::Shoulders, "wolfpack").unwrap();
        let other = help(&own, false, false, Names::Keys(&keys));
        assert!(says(&other, "L-CLICK", "flying cuts, hold"), "{other:?}");
        assert!(says(&other, "Q / SIDE 1", "pack of drones") && !other[1].contains("missile"));
        keys.put(Act::LeftHand, 0, Key::Board(KeyCode::KeyJ));
        assert!(says(&help(&Loadout::default(), false, false, Names::Keys(&keys)), "J", "plasma, charged"));
    }
}
