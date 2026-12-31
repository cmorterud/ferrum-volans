//! What is at the foot of the screen while a fight is watched again: how far it is, with a mark where somebody went down, how
//! fast it goes, what the camera is about, and the keys. It goes away with the key that hides every other readout.

use super::booth::{Booth, Seat, work};
use super::tape::Tape;
use super::{Plays, is_on};
use crate::Draw;
use crate::aces::billing;
use crate::bindings::{Act, Bindings};
use crate::controls::Controls;
use crate::design::Designs;
use crate::hud::small;
use crate::interface::{Bare, Cover};
use crate::letters::{BONE, DARK, FAINT, ORANGE, typed};
use crate::pads::Names;
use crate::sim::{PLAYER, Sim, Team};
use bevy::prelude::*;
use mech_sim::TICKS_PER_SECOND;
use std::sync::Arc;

/// How wide the line is, as a share of the screen, and how high.
const WIDE: f32 = 64.0;
const HIGH: f32 = 6.0;
/// Our side went down, or the other.
const OURS: Color = Color::srgb(0.95, 0.25, 0.16);
const THEIRS: Color = Color::srgb(0.98, 0.72, 0.3);

/// The whole of it.
#[derive(Component)]
struct Bar;

/// How far it is.
#[derive(Component)]
struct Fill;

/// Where the marks are.
#[derive(Component)]
struct Track;

#[derive(Component)]
struct Mark;

/// Words on it.
#[derive(Component, Clone, Copy)]
enum Says {
    Time,
    What,
    Pace,
    Keys,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build)
        .add_systems(Update, (come_and_go, (mark, fill, tell).run_if(is_on)).chain().after(work).in_set(Draw::Hud));
}

fn build(mut commands: Commands) {
    let whole = Node {
        position_type: PositionType::Absolute,
        bottom: px(0),
        width: percent(100),
        padding: UiRect::new(px(0), px(0), px(34), px(16)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(7),
        ..default()
    };
    let stops = vec![ColorStop::percent(DARK.with_alpha(0.82), 0.0), ColorStop::percent(DARK.with_alpha(0.0), 100.0)];
    let shade = BackgroundGradient(vec![Gradient::from(LinearGradient::to_top(stops))]);
    let row =
        Node { width: percent(WIDE), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::End, ..default() };
    commands.spawn((Bar, Cover, whole, shade, Visibility::Hidden)).with_children(|bar| {
        bar.spawn(row).with_children(|row| {
            row.spawn((Says::Time, Text::default(), typed(17.0), TextColor(BONE), Node { width: px(170), ..default() }));
            row.spawn((Says::What, Text::default(), small(16.0), TextColor(BONE)));
            let right = Node { width: px(170), ..default() };
            row.spawn((Says::Pace, Text::default(), small(16.0), TextColor(ORANGE), TextLayout::justify(Justify::Right), right));
        });
        let track = Node { width: percent(WIDE), height: px(HIGH), ..default() };
        bar.spawn((Track, track, BackgroundColor(BONE.with_alpha(0.22)))).with_child((
            Fill,
            Node { width: percent(0), height: percent(100), ..default() },
            BackgroundColor(ORANGE),
        ));
        bar.spawn((Says::Keys, Text::default(), small(12.5), TextColor(FAINT), TextLayout::justify(Justify::Center)));
    });
}

fn come_and_go(sim: Res<Sim>, controls: Res<Controls>, bare: Res<Bare>, mut bar: Single<&mut Visibility, With<Bar>>) {
    let there = sim.is_replay() && sim.is_read() && controls.playing && !bare.0;
    bar.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
}

/// A mark for each time that somebody went down.
fn mark(
    mut commands: Commands,
    sim: Res<Sim>,
    track: Single<Entity, With<Track>>,
    old: Query<Entity, With<Mark>>,
    mut of: Local<Option<Arc<Tape>>>,
) {
    let Some(plays) = sim.plays.as_ref().filter(|plays| plays.is_read()) else { return };
    if of.as_ref().is_some_and(|of| Arc::ptr_eq(of, &plays.tape)) {
        return;
    }
    *of = Some(plays.tape.clone());
    old.iter().for_each(|old| commands.entity(old).despawn());
    commands.entity(*track).with_children(|track| {
        for (at, mech) in &plays.downs {
            let node = Node {
                position_type: PositionType::Absolute,
                left: percent(share(plays, *at) * 100.0),
                top: px(-4),
                width: px(3),
                height: px(HIGH + 8.0),
                ..default()
            };
            let color = if sim.team(*mech) == Team::Foe { THEIRS } else { OURS };
            track.spawn((Mark, node, BackgroundColor(color)));
        }
    });
}

fn share(plays: &Plays, tick: u32) -> f32 {
    tick as f32 / plays.until.max(1) as f32
}

fn fill(sim: Res<Sim>, mut fill: Single<&mut Node, With<Fill>>) {
    let Some(plays) = &sim.plays else { return };
    let wide = percent(share(plays, sim.world.tick) * 100.0);
    if fill.width != wide {
        fill.width = wide;
    }
}

fn tell(
    sim: Res<Sim>,
    booth: Res<Booth>,
    designs: Res<Designs>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    mut texts: Query<(&Says, &mut Text)>,
) {
    let Some(plays) = &sim.plays else { return };
    let over = sim.world.tick >= plays.until;
    for (says, mut text) in &mut texts {
        let now = match says {
            Says::Time => format!("{} / {}", clock(sim.world.tick), clock(plays.until)),
            Says::What if booth.says.1 > 0.0 => booth.says.0.clone(),
            Says::What if over && !plays.whole => "The rest is lost: another version of the game made this replay".into(),
            Says::What => match booth.seat {
                Seat::Around => format!("Camera around {}", whose(&sim, &designs, booth.on)),
                Seat::AsFlown => "Camera as you saw it".into(),
                Seat::Free => "Free camera".into(),
            },
            Says::Pace if over => "The end".into(),
            Says::Pace if plays.stands => "Paused".into(),
            Says::Pace => pace(plays.pace()),
            Says::Keys => keys(controls.names(&bindings), booth.seat),
        };
        text.set_if_neq(Text(now));
    }
}

/// Minutes and seconds.
pub fn clock(tick: u32) -> String {
    let seconds = tick / TICKS_PER_SECOND as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn pace(pace: f32) -> String {
    match pace {
        1.0 => "Full speed".into(),
        _ if pace < 1.0 => format!("1/{} speed", (1.0 / pace).round()),
        _ => format!("{pace} times as fast"),
    }
}

/// Whose mech it is, for the middle of a sentence.
fn whose(sim: &Sim, designs: &Designs, mech: usize) -> String {
    if mech == PLAYER {
        return "your mech".into();
    }
    if let Some(rival) = sim.world.rival(mech) {
        return billing(rival.ace).name.into();
    }
    let role = sim.fight().role(mech);
    match (sim.fight().crew(), sim.team(mech)) {
        (2, _) => format!("the {}", designs.shown(role.side).name),
        (_, Team::Foe) => format!("enemy {}", role.place + 1),
        _ => format!("friend {}", role.place),
    }
}

/// What does what. The camera has other keys once it flies.
fn keys(names: Names, seat: Seat) -> String {
    use GamepadButton::*;
    let pairs =
        |all: &[(String, &str)]| all.iter().map(|(key, does)| format!("{key}  {does}")).collect::<Vec<_>>().join("        ");
    let of = |key: &'static str, button| names.or(key, button).to_string();
    let act = |act, button| match names {
        Names::Keys(bindings) => bindings.label(act).unwrap_or("NO KEY").to_string(),
        Names::Pad(make) => make.sign(button).to_string(),
    };
    let both = |keys: &str, less, more| match names {
        Names::Keys(_) => keys.to_string(),
        Names::Pad(make) => format!("{}{}", make.sign(less), make.sign(more)),
    };
    let jump = match names {
        Names::Keys(_) => "Shift + Left / Right".to_string(),
        Names::Pad(make) => format!("{} + {}{}", make.sign(LeftTrigger), make.sign(DPadLeft), make.sign(DPadRight)),
    };
    let first = [
        (of("Space", South), "pause"),
        (both("Left / Right", DPadLeft, DPadRight), "5 seconds"),
        (jump, "next one down"),
        (both("Down / Up", DPadDown, DPadUp), "speed"),
        (of("K", RightThumb), "keep it"),
        (names.pauses().to_string(), "menu"),
    ];
    let camera = (of("Tab", North), "other camera");
    let mech = (act(Act::Target, West), "next mech");
    let hide = (act(Act::Hide, Select), "hide this");
    let looks = if names.on_pad() { "RIGHT STICK" } else { "MOUSE" }.to_string();
    let rises = match names {
        Names::Keys(_) => format!("{} / {}", act(Act::Afterburner, RightTrigger2), act(Act::Hover, LeftTrigger2)),
        Names::Pad(make) => format!("{} / {}", make.sign(RightTrigger2), make.sign(LeftTrigger2)),
    };
    let second = match seat {
        Seat::Around => {
            vec![camera, mech, (looks, "look around"), (rises, "farther and nearer"), (names.moves(), "fly off"), hide]
        }
        Seat::AsFlown => vec![camera, mech, (names.moves(), "fly off"), hide],
        Seat::Free => {
            vec![camera, mech, (names.moves(), "fly"), (rises, "up and down"), (act(Act::Dash, RightTrigger), "faster"), hide]
        }
    };
    format!("{}\n{}", pairs(&first), pairs(&second))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pads::Make;

    #[test]
    fn the_foot_of_the_screen_names_what_the_viewer_has_in_hand() {
        assert_eq!((clock(0), clock(3_599), clock(3_600)), ("0:00".into(), "0:59".into(), "1:00".into()));
        assert_eq!((pace(0.125), pace(2.0)), ("1/8 speed".into(), "2 times as fast".into()));
        let bindings = Bindings::default();
        for seat in [Seat::Around, Seat::AsFlown, Seat::Free] {
            let [board, pad] = [Names::Keys(&bindings), Names::Pad(Make::PlayStation)].map(|names| keys(names, seat));
            assert!(board.contains("Space") && !pad.contains("Space") && !board.contains("NO KEY"), "{board} {pad}");
            assert!(!pad.contains('?'));
        }
    }
}
