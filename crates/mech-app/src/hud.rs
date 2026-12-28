//! Armor, energy, charge and speed under the middle, and on F1 the keys and frame times at the edge. The weapons are in
//! `arms`, and what is said in words is decided in `words`.

use crate::Draw;
use crate::Options;
use crate::aces::billing;
use crate::arms::label;
use crate::bindings::{Act, Bindings};
use crate::controls::Controls;
use crate::frame_stats::FrameStats;
use crate::loading::Loading;
use crate::look::{Look, Style};
use crate::sim::{Fight, PLAYER, Shown, Sim};
use crate::words::{self, BOOST_OFF, Words};
use bevy::prelude::*;
use mech_sim::{Loadout, Slot, TICKS_PER_SECOND, Weapon};

/// Seconds into a fight for which it says how to see the keys.
const HINTS: u32 = 10;

#[derive(Component, Clone, Copy, PartialEq)]
enum Piece {
    Armor,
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
    /// That there is such a list.
    Hint,
    Loading,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, (bars, words, shown_or_not).after(words::decide).in_set(Draw::Hud));
}

/// Letters of this size, with a shadow that keeps them readable over snow and fire.
pub fn small(size: f32) -> (TextFont, TextShadow) {
    let shadow = TextShadow { offset: Vec2::splat(1.5), color: Color::linear_rgba(0.0, 0.0, 0.0, 0.8) };
    (TextFont { font_size: FontSize::Px(size), ..default() }, shadow)
}

fn build(mut commands: Commands, options: Res<Options>, sim: Res<Sim>, bindings: Res<Bindings>) {
    let loadout = &sim.player().loadout;
    let grey = TextColor(Color::srgba(0.85, 0.9, 0.95, 0.85));
    // Everything around the middle of the screen hangs from one centred column.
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
    let bar = |piece: Piece, height: f32, color: Color| {
        let frame = Node { width: px(360), height: px(height), ..default() };
        let fill = Node { width: percent(100), height: percent(100), ..default() };
        (frame, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)), children![(piece, fill, BackgroundColor(color))])
    };
    // Speed, the bars, armor, in one row along the bottom.
    let reading = |piece: Piece, justify: Justify| {
        (piece, Text::default(), small(24.0), grey, TextLayout::justify(justify), Node { width: px(130), ..default() })
    };
    let row = Node {
        position_type: PositionType::Absolute,
        bottom: px(26),
        width: percent(100),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: px(16),
        ..default()
    };
    let top = Node {
        position_type: PositionType::Absolute,
        top: px(34),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands.spawn((top, children![(Piece::Score, Text::default(), small(20.0), grey)]));
    commands.spawn(row).with_children(|row| {
        row.spawn(reading(Piece::Speed, Justify::Right));
        row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(5), ..default() }).with_children(|bars| {
            bars.spawn((Piece::ChargeFrame, bar(Piece::Charge, 8.0, Color::srgb(1.0, 0.55, 0.15))));
            bars.spawn(bar(Piece::Energy, 12.0, Color::WHITE));
            bars.spawn(bar(Piece::Armor, 12.0, Color::WHITE));
        });
        row.spawn(reading(Piece::ArmorNumber, Justify::Left));
    });
    // What has become of it, above the middle, where the mech never covers it.
    commands
        .spawn((above_middle(), children![(Piece::State, Text::default(), small(22.0), TextColor(Color::srgb(1.0, 0.7, 0.35)))]));
    let corner = |top: Val, bottom: Val| Node { position_type: PositionType::Absolute, left: px(14), top, bottom, ..default() };
    commands.spawn((Piece::Frames, Text::default(), small(15.0), grey, corner(px(12), auto()), Visibility::Hidden));
    // Nobody is at the keys in a scripted run.
    if !options.as_new() {
        commands.spawn((Piece::Hint, Text::default(), small(15.0), grey, corner(auto(), px(14))));
    }
    commands.spawn((
        Visibility::Hidden,
        Piece::Help,
        Text::new(help(loadout, sim.in_space(), sim.world.commits(), &bindings)),
        small(14.0),
        grey,
        corner(auto(), px(14)),
    ));
    let bottom = Node { bottom: px(80), top: auto(), ..above_middle() };
    commands.spawn((bottom, children![(Piece::Loading, Text::default(), small(22.0), grey)]));
}

/// The list of keys at the edge, for this mech and with the keys that the player picked.
fn help(loadout: &Loadout, in_space: bool, commits: bool, bindings: &Bindings) -> String {
    let (ahead, up, down) = if in_space {
        ("fly, and forward is where you look", "straight up", "straight down")
    } else {
        ("move", "burst up, hold to climb", "hover on and off, in the air")
    };
    let mut lines: Vec<String> = Vec::new();
    let mut line = |keys: &str, does: &str| lines.push(format!("{keys:<24} {does}"));
    let of = |act, more: &str| format!("{} / {more}", bindings.labels(act));
    line(&format!("{} / left stick", bindings.moves()), ahead);
    line("Mouse / right stick", "look and aim");
    let arms =
        [(Act::RightHand, Slot::RightHand, "RT"), (Act::LeftHand, Slot::LeftHand, "Y"), (Act::Shoulders, Slot::Shoulders, "X")];
    for (act, slot, pad) in arms.into_iter().filter(|(_, slot, _)| loadout.weapon(*slot) != Weapon::Bare) {
        line(&of(act, pad), label(loadout.weapon(slot)).1);
    }
    line(&of(Act::Follow, "R3"), "view follows the target");
    line(&of(Act::Target, "wheel / D-pad right"), "next target");
    if loadout.has_chest_guns() {
        line(&of(Act::Chest, "D-pad left"), "open the chest guns, or close them");
    }
    if loadout.core().is_some() {
        line(&of(Act::Core, "D-pad up"), "spend the core, once it is full");
    }
    line(&of(Act::Reprisal, "L3 and R3"), "reprisal, once near misses fill NERVE");
    if commits {
        line("", "hold it: time slows, aim a dash, then fire a weapon to go");
    }
    line(&of(Act::Jump, "LB or A"), up);
    line(&of(Act::Hover, "B"), down);
    line(&of(Act::Dash, "LT"), "dash where you look, hold to keep burning");
    line("", "it throws your aim off");
    line(&of(Act::Afterburner, "RB"), "hold to charge the afterburner, let go to launch");
    line("", "just as it is full: a burst. Also in a dash");
    line("", "it goes where you look: up too");
    line("", "press again in flight: cut the engines and glide");
    line("", "dash or pull back to break off");
    line(&of(Act::Boost, "L3"), "boost on and off");
    line(&of(Act::Blade, "D-pad down"), "firebrand: far faster and easier to hurt, no guns");
    line(&of(Act::RightHand, "RT"), "with it: lunge");
    line(&of(Act::LeftHand, "X"), "with it: sweep");
    line(&bindings.labels(Act::Hide), "hide everything but the picture");
    line(&of(Act::FreeCamera, "D-pad up"), "free camera, in free roam");
    let [restart, next, mute] = [Act::Restart, Act::NextPlace, Act::Mute].map(|act| bindings.labels(act));
    lines.push(format!("{restart} restart   {next} next arena   Esc menu, and keys in the settings"));
    lines.push(format!("{mute} sound on and off   - and = volume"));
    lines.push("F11 full screen   F7 vsync   F3 near misses and speed on and off".into());
    lines.push("F1 hide this and the frame times   F2 tuning   F4 plain look   F6 sharpness".into());
    lines.join("\n")
}

fn above_middle() -> Node {
    Node {
        position_type: PositionType::Absolute,
        top: percent(24),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn bars(sim: Res<Sim>, mut bars: Query<(&Piece, &mut Node, &mut BackgroundColor)>) {
    let mech = sim.player();
    let tuning = &sim.world.tuning_of(PLAYER);
    let full: f32 = tuning.energy_max.to_num();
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
                let left = mech.armor.to_num::<f32>() / tuning.armor_max.to_num::<f32>();
                node.width = percent(left * 100.0);
                color.0 = if left < 0.3 { Color::srgb(1.0, 0.25, 0.15) } else { Color::srgb(0.85, 0.9, 0.8) };
            }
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
    for (piece, mut text) in &mut texts {
        let words = match piece {
            Piece::Speed => format!("{:.0} m/s", shown.player().velocity.length()),
            Piece::State if said.state.words == BOOST_OFF => {
                let key = if controls.on_pad { "L3" } else { bindings.label(Act::Boost).unwrap_or("NO KEY") };
                format!("{BOOST_OFF}: PRESS {key}")
            }
            Piece::State => said.state.words.to_string(),
            // That hands out the keys one at a time, and its card is where the list would be.
            Piece::Hint | Piece::Help if sim.lesson().is_some() => String::new(),
            Piece::Hint if sim.world.tick < HINTS * TICKS_PER_SECOND as u32 => "F1  all the keys".into(),
            Piece::Hint => String::new(),
            Piece::Loading if look.wanted != look.shown && loading.played => "Loading the detailed look".to_string(),
            Piece::Loading => String::new(),
            Piece::Frames if stats.recent.frames > 0 && look.shown == Style::Plain => format!("{}   plain look", stats.recent),
            Piece::ArmorNumber => format!("{:.0} AP", mech.armor),
            Piece::Score if sim.alone() => "free roam".to_string(),
            Piece::Score if sim.fight() == Fight::Practice => format!("practice range: destroyed {}", mech.kills),
            // It has readouts of its own (mission.rs).
            Piece::Score if sim.world.mission.is_some() || sim.lesson().is_some() => String::new(),
            Piece::Score if sim.world.battle.is_some() => format!("you destroyed {}", mech.kills),
            Piece::Score => {
                let lost: u16 = sim.world.mechs[1..].iter().map(|mech| mech.kills).sum();
                let who = sim.ace().map_or("bot", |rival| billing(rival.ace).name);
                format!("you {} : {lost} {who}", mech.kills)
            }
            Piece::Help => help(&mech.loadout, sim.in_space(), sim.world.commits(), &bindings),
            Piece::Frames if stats.recent.frames > 0 => stats.recent.to_string(),
            _ => continue,
        };
        if text.0 != words {
            text.0 = words;
        }
    }
}

fn shown_or_not(keys: Res<ButtonInput<KeyCode>>, sim: Res<Sim>, mut pieces: Query<(&Piece, &mut Visibility)>) {
    let turned = keys.just_pressed(KeyCode::F1);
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

    #[test]
    fn f1_brings_the_keys_and_the_frame_times_and_puts_them_away() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(Sim::new(default(), Fight::Duel, default(), &[default(); 2]))
            .add_systems(Update, shown_or_not);
        let hidden = [Piece::Help, Piece::Frames].map(|piece| app.world_mut().spawn((piece, Visibility::Hidden)).id());
        let hint = app.world_mut().spawn((Piece::Hint, Visibility::Inherited)).id();
        let mut after = |press: bool| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            if press {
                keys.press(KeyCode::F1);
            }
            app.update();
            [hidden[0], hidden[1], hint].map(|piece| *app.world().get::<Visibility>(piece).unwrap() != Visibility::Hidden)
        };
        assert_eq!(after(false), [false, false, true]);
        assert_eq!(after(true), [true, true, false], "whoever has found them needs no hint");
        assert_eq!(after(false), [true, true, false]);
        assert_eq!(after(true), [false, false, false]);
        assert_eq!(after(false), [false, false, false]);
    }

    #[test]
    fn the_keys_on_the_screen_say_what_they_do_with_and_without_gravity() {
        let mut keys = Bindings::default();
        let [ground, space] = [false, true].map(|in_space| help(&Loadout::default(), in_space, false, &keys));
        assert!(ground.contains("C / B                    hover on and off") && ground.contains("laser cannon"));
        assert!(space.contains("C / B                    straight down") && !space.contains("hover"));
        assert!(ground.contains("R-CLICK / Y              plasma, charged"), "{ground}");
        let mut own = Loadout::default();
        own.set(Slot::RightHand, "estoc").unwrap();
        own.set(Slot::Shoulders, "wolfpack").unwrap();
        let other = help(&own, false, false, &keys);
        assert!(other.contains("L-CLICK / RT             flying cuts, hold"), "{other}");
        assert!(other.contains("Q / SIDE 1 / X           pack of drones") && !other.contains("missile"));
        keys.put(Act::LeftHand, 0, Key::Board(KeyCode::KeyJ));
        assert!(help(&Loadout::default(), false, false, &keys).contains("J / Y                    plasma, charged"));
    }
}
