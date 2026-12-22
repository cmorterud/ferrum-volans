//! Energy, charge, speed and height near the middle; frame times and the keys at the edges.

use crate::Draw;
use crate::Options;
use crate::controls::Controls;
use crate::frame_stats::FrameStats;
use crate::look::{Look, Style};
use crate::sim::{Shown, Sim};
use bevy::prelude::*;

const HELP: &str = "\
WASD / left stick      move
Mouse / right stick    look and aim
Space / LB or A        jump, hold to climb
Shift / LT             quick boost
E / RB (hold)          charge the afterburner, let go to launch
                       it goes where you look: up too
                       quick boost or pull back to break off
C / B                  hover on and off, in the air
X / L3                 boost on and off
R restart   Esc pause   F11 full screen   V vsync
F1 hide this   F2 tuning   F4 plain look";

#[derive(Component, Clone, Copy, PartialEq)]
enum Piece {
    Energy,
    Charge,
    Speed,
    Height,
    State,
    Frames,
    Help,
    Waiting,
    Loading,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, (bars, words, shown_or_not).in_set(Draw::Hud));
}

pub fn small(size: f32) -> TextFont {
    TextFont { font_size: FontSize::Px(size), ..default() }
}

fn build(mut commands: Commands, options: Res<Options>) {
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
        middle.clone(),
        children![(Node { width: px(5), height: px(5), ..default() }, BackgroundColor(Color::srgba(0.6, 1.0, 0.9, 0.9)))],
    ));
    let bar = |piece: Piece, height: f32, color: Color| {
        let frame = Node { width: px(360), height: px(height), ..default() };
        let fill = Node { width: percent(100), height: percent(100), ..default() };
        (frame, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)), children![(piece, fill, BackgroundColor(color))])
    };
    // Speed, the two bars, height, in one row along the bottom.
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
    commands.spawn(row).with_children(|row| {
        row.spawn(reading(Piece::Speed, Justify::Right));
        row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(5), ..default() }).with_children(|bars| {
            bars.spawn(bar(Piece::Charge, 8.0, Color::srgb(1.0, 0.55, 0.15)));
            bars.spawn(bar(Piece::Energy, 12.0, Color::WHITE));
        });
        row.spawn(reading(Piece::Height, Justify::Left));
    });
    // What it is doing, above the middle, where the mech never covers it.
    commands
        .spawn((above_middle(), children![(Piece::State, Text::default(), small(22.0), TextColor(Color::srgb(1.0, 0.7, 0.35)))]));
    let corner = |top: Val, bottom: Val| Node { position_type: PositionType::Absolute, left: px(14), top, bottom, ..default() };
    commands.spawn((Piece::Frames, Text::default(), small(15.0), grey, corner(px(12), auto())));
    // Nobody is at the keys in a scripted run, and they would cover its pictures.
    let keys = if options.autotest.is_some() { Visibility::Hidden } else { Visibility::Inherited };
    commands.spawn((keys, Piece::Help, Text::new(HELP), small(14.0), grey, corner(auto(), px(14))));
    commands.spawn((
        Piece::Waiting,
        middle,
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
        children![(Text::new("Click to play, or press A on a pad"), small(34.0))],
    ));
    let bottom = Node { bottom: px(80), top: auto(), ..above_middle() };
    commands.spawn((bottom, children![(Piece::Loading, Text::default(), small(22.0), grey)]));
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
    let full: f32 = sim.world.tuning.energy_max.to_num();
    for (piece, mut node, mut color) in &mut bars {
        match piece {
            Piece::Energy => {
                node.width = percent(mech.energy.to_num::<f32>() / full * 100.0);
                color.0 = if mech.burnout { Color::srgb(1.0, 0.2, 0.12) } else { Color::srgb(0.35, 0.85, 1.0) };
            }
            Piece::Charge => {
                let charge: f32 = if mech.charging { mech.charge.to_num() } else { 0.0 };
                node.width = percent(charge * 100.0);
                color.0 = if charge >= 1.0 { Color::WHITE } else { Color::srgb(1.0, 0.55, 0.15) };
            }
            _ => {}
        }
    }
}

fn words(
    time: Res<Time<Real>>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    stats: Res<FrameStats>,
    look: Res<Look>,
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
            Piece::Height => format!("{:.0} m up", shown.player().position.y),
            Piece::State => {
                let state = if mech.burnout {
                    "BURNOUT"
                } else if mech.burn_ticks > 0 {
                    "AFTERBURNER"
                } else if mech.charging && mech.charge == 1 {
                    "CHARGED: LET GO"
                } else if mech.charging {
                    "CHARGING"
                } else if mech.hovering {
                    "HOVER"
                } else if !mech.boosting {
                    "BOOST OFF"
                } else {
                    ""
                };
                state.to_string()
            }
            Piece::Loading if look.is_loading || look.wanted != look.shown => "Loading the detailed look".to_string(),
            Piece::Loading => String::new(),
            Piece::Frames if stats.recent.frames > 0 && look.shown == Style::Plain => format!("{}   plain look", stats.recent),
            Piece::Frames if stats.recent.frames > 0 => stats.recent.to_string(),
            _ => continue,
        };
        if text.0 != words {
            text.0 = words;
        }
    }
}

fn shown_or_not(
    keys: Res<ButtonInput<KeyCode>>,
    controls: Res<Controls>,
    look: Res<Look>,
    mut pieces: Query<(&Piece, &mut Visibility)>,
) {
    for (piece, mut visibility) in &mut pieces {
        if *piece == Piece::Help && keys.just_pressed(KeyCode::F1) {
            *visibility = if *visibility == Visibility::Hidden { Visibility::Inherited } else { Visibility::Hidden };
        }
        if *piece == Piece::Waiting {
            let wanted = if controls.playing || look.is_loading { Visibility::Hidden } else { Visibility::Inherited };
            visibility.set_if_neq(wanted);
        }
    }
}
