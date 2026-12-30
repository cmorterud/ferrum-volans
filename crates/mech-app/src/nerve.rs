//! What a pilot sees of their nerve and their speed (`mech_sim::nerve`): two brackets round the middle, the right
//! one for what near misses have filled, the left one for what speed adds to every shot. That one is only there in a
//! launch, when it is much: every boost adds a little, and what is always there tells nobody anything. For the same reason
//! the right one steps back while nothing passes close by. And the switch for it all.

use crate::Draw;
use crate::bindings::{Act, Bindings};
use crate::controls::Controls;
use crate::hud::{shadow, small};
use crate::lesson::Lesson;
use crate::panel;
use crate::sim::{Happened, PLAYER, Sim};
use bevy::prelude::*;
use mech_sim::{EventKind, Fp, Tuning, World as SimWorld};
use std::f32::consts::PI;

/// How far from the middle the brackets are, in pixels. The marks for missiles and enemies are inside of that.
const RADIUS: f32 = 226.0;
/// Pieces of each, and how far it reaches up and down from level, in radians.
const PIECES: usize = 18;
const REACH: f32 = 0.62;
/// Seconds that a near miss flashes, and that what the switch did stays on the screen.
const FLASH: f32 = 0.35;
const SAYS: f32 = 2.2;
/// The share of the most that speed adds from which on it is shown, and from which on in full.
const MUCH: [f32; 2] = [0.45, 0.6];
/// Seconds that a full nerve calls for attention, and that it then takes to settle.
const CALLS: f32 = 2.5;
const SETTLES: f32 = 0.8;
/// Seconds that it is there in full after a near miss, and that it then takes to step back to how it rests.
const WAKES: f32 = 1.6;
const DOZES: f32 = 0.8;
const RESTS: f32 = 0.42;

/// No other readout has this color.
const NERVE: Color = Color::srgb(1.0, 0.38, 0.8);
const SPEED: Color = Color::srgb(1.0, 0.62, 0.22);
const EMPTY: Color = Color::srgba(0.75, 0.85, 0.95, 0.24);
/// Round every piece, so that it is seen over snow and fire too.
const EDGE: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);

#[derive(Component)]
struct Readouts;

#[derive(Component, Clone, Copy, PartialEq)]
enum Piece {
    /// Of the bracket on the right and on the left, counted from below.
    Nerve(usize),
    Speed(usize),
    /// What stands under each.
    NerveName,
    Bonus,
    /// The key to press, once there is reason to.
    Key,
}

/// What is written on the key.
#[derive(Component)]
struct KeyName;

/// And what it does.
#[derive(Component)]
struct KeyDoes;

/// What the switch did.
#[derive(Component)]
struct Said;

#[derive(Resource, Default)]
struct Feedback {
    /// Seconds left of the flash, and how near the shot that made it came, from 0 to 1.
    flash: f32,
    close: f32,
    /// Seconds left to say what the switch did.
    says: f32,
    /// Seconds since the last near miss.
    since: f32,
}

impl Feedback {
    /// How much of it there is to see, from [`RESTS`] to 1.
    fn wakes(&self, ready: bool) -> f32 {
        let awake = if ready { 1.0 } else { 1.0 - ((self.since - WAKES) / DOZES).clamp(0.0, 1.0) };
        RESTS + (1.0 - RESTS) * awake
    }
}

/// Turns the rewards for near misses and speed on or off, in the middle of a fight too.
pub fn switch(world: &mut SimWorld, on: bool) {
    world.tuning.nerve_on = if on { Fp::ONE } else { Fp::ZERO };
    for mech in &mut world.mechs {
        mech.nerve = default();
    }
}

/// What a fight starts with.
pub fn tuning(on: bool) -> Tuning {
    Tuning { nerve_on: if on { Fp::ONE } else { Fp::ZERO }, ..default() }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Feedback>()
        .add_systems(Startup, build)
        .add_systems(Update, (flip.run_if(not(panel::open)), listen, show, name_key, say).chain().in_set(Draw::Hud));
}

/// The place of a piece on its bracket. `side` is 1 for the right one.
fn on_bracket(piece: usize, side: f32, further: f32) -> UiTransform {
    let up = (piece as f32 + 0.5) / PIECES as f32 * 2.0 - 1.0;
    // From the top, clockwise.
    let angle = side * (PI / 2.0 - up * REACH);
    let radius = RADIUS + further;
    UiTransform {
        translation: Val2::px(angle.sin() * radius, -angle.cos() * radius),
        rotation: Rot2::radians(angle),
        ..UiTransform::IDENTITY
    }
}

fn build(mut commands: Commands) {
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    // Everything is laid out in the middle once, and moved from there.
    let centred = |wide: f32, high: f32| Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        top: percent(50),
        width: px(wide),
        height: px(high),
        margin: UiRect { left: px(-wide / 2.0), top: px(-high / 2.0), ..default() },
        ..default()
    };
    let below = (REACH + 0.11).sin() * RADIUS;
    let beside = (REACH + 0.11).cos() * RADIUS;
    commands.spawn((Readouts, whole, Visibility::Hidden)).with_children(|all| {
        for piece in 0..PIECES {
            for (kind, side) in [(Piece::Nerve(piece), 1.0), (Piece::Speed(piece), -1.0)] {
                let edge = Outline::new(px(1.5), px(0), EDGE);
                all.spawn((kind, centred(12.0, 7.0), on_bracket(piece, side, 0.0), BackgroundColor(EMPTY), edge));
            }
        }
        for (kind, side, color) in [(Piece::NerveName, 1.0, NERVE), (Piece::Bonus, -1.0, SPEED)] {
            let at = UiTransform::from_translation(Val2::px(side * beside, below));
            let middle = TextLayout::justify(Justify::Center);
            all.spawn((
                kind,
                Text::default(),
                small(17.0),
                TextColor(color.mix(&Color::WHITE, 0.4)),
                middle,
                centred(150.0, 22.0),
                at,
            ));
        }
        let key = Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(4),
            ..centred(210.0, 92.0)
        };
        let cap = Node {
            min_width: px(50),
            height: px(50),
            padding: UiRect::horizontal(px(10)),
            border: UiRect::all(px(3)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        };
        let at = UiTransform::from_translation(Val2::px(RADIUS + 88.0, 0.0));
        let dark = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6));
        all.spawn((Piece::Key, key, at, Visibility::Hidden)).with_children(|key| {
            let name = (KeyName, Text::default(), small(30.0), TextColor(Color::WHITE));
            key.spawn((cap, dark, BorderColor::all(NERVE))).with_child(name);
            let middle = TextLayout::justify(Justify::Center);
            key.spawn((KeyDoes, Text::new("REPRISAL"), small(18.0), TextColor(NERVE), middle));
        });
    });
    let row = Node {
        position_type: PositionType::Absolute,
        top: percent(29),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands.spawn((row, children![(Said, Text::default(), small(22.0), TextColor(NERVE))]));
}

/// F3, so that the game with and without can be told apart in one fight.
fn flip(keys: Res<ButtonInput<KeyCode>>, controls: Res<Controls>, mut sim: ResMut<Sim>, mut feedback: ResMut<Feedback>) {
    // A practice range always has it.
    if controls.playing && sim.world.practice.is_none() && keys.just_pressed(KeyCode::F3) {
        let on = !sim.world.tuning.rewards_nerve();
        switch(&mut sim.world, on);
        feedback.says = SAYS;
    }
}

fn listen(time: Res<Time>, mut happened: MessageReader<Happened>, mut feedback: ResMut<Feedback>) {
    feedback.flash = (feedback.flash - time.delta_secs()).max(0.0);
    feedback.says = (feedback.says - time.delta_secs()).max(0.0);
    feedback.since += time.delta_secs();
    for Happened(event) in happened.read().filter(|Happened(event)| event.mech == PLAYER) {
        if let EventKind::NearMiss { close, .. } = event.kind {
            // The nearest of those that come together counts.
            let close = close.to_num();
            feedback.close = if feedback.flash > FLASH / 2.0 { feedback.close.max(close) } else { close };
            (feedback.flash, feedback.since) = (FLASH, 0.0);
        }
    }
}

fn show(
    time: Res<Time>,
    sim: Res<Sim>,
    feedback: Res<Feedback>,
    mut all: Single<&mut Visibility, (With<Readouts>, Without<Piece>)>,
    mut pieces: Query<(
        &Piece,
        &mut UiTransform,
        Option<&mut BackgroundColor>,
        Option<&mut Outline>,
        Option<(&mut Text, &mut TextColor, &mut TextShadow)>,
        &mut Visibility,
    )>,
    mut full: Local<f32>,
) {
    let mech = sim.player();
    let tuning = &sim.world.tuning;
    // Once a mission or a battle is over its words stand there.
    let over = sim.world.mission.as_ref().is_some_and(|mission| mission.outcome.is_some())
        || sim.world.battle.as_ref().is_some_and(|battle| battle.winner.is_some());
    // Nor while a move is being decided on: that has a readout of its own.
    // Nor is there anything to say about it before a first flight gets to it.
    let known = sim.lesson().is_none_or(Lesson::has_nerve);
    let on = sim.world.rewards_nerve() && mech.alive() && !over && !mech.commit.poised && known;
    all.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    if !on {
        return;
    }
    let (charge, momentum) = (mech.nerve.charge.to_num::<f32>(), mech.nerve.momentum.to_num::<f32>());
    let ready = mech.nerve_ready();
    *full = if ready { *full + time.delta_secs() } else { 0.0 };
    // It may be kept for minutes, and then it only glows.
    let calls = 1.0 - ((*full - CALLS) / SETTLES).clamp(0.0, 1.0);
    let beat = 0.5 + 0.5 * calls * (time.elapsed_secs() * 9.0).sin();
    // A blade gets nothing for its speed.
    let much = if mech.blade.open() { 0.0 } else { ((momentum - MUCH[0]) / (MUCH[1] - MUCH[0])).clamp(0.0, 1.0) };
    let flash = feedback.flash / FLASH * (0.45 + 0.55 * feedback.close);
    let wakes = feedback.wakes(ready);
    let lit = |piece: usize, share: f32| ((share * PIECES as f32) - piece as f32).clamp(0.0, 1.0);
    for (piece, mut transform, color, edge, text, mut visibility) in &mut pieces {
        match *piece {
            Piece::Nerve(index) => {
                let part = lit(index, charge);
                let bright = if ready { NERVE.mix(&Color::WHITE, 0.75 * beat) } else { NERVE.with_alpha(0.85) };
                // All of it flashes, or a flash would be too small to see while it is nearly empty. What is filled
                // flashes more, so that it can be told even in a storm of them.
                let shown = EMPTY.mix(&bright, part).mix(&Color::WHITE, flash.min(1.0) * (0.3 + 0.6 * part));
                if let (Some(mut color), Some(mut edge)) = (color, edge) {
                    color.set_if_neq(BackgroundColor(shown.with_alpha(shown.alpha() * wakes)));
                    let faded = EDGE.with_alpha(EDGE.alpha() * wakes);
                    if edge.color != faded {
                        edge.color = faded;
                    }
                }
                transform.set_if_neq(on_bracket(index, 1.0, 14.0 * flash + if ready { 5.0 * beat } else { 0.0 }));
            }
            Piece::Speed(index) => {
                let bright = SPEED.mix(&Color::WHITE, 0.55 * momentum * momentum).with_alpha(0.6 + 0.4 * momentum);
                let shown = EMPTY.mix(&bright, lit(index, momentum));
                if let (Some(mut color), Some(mut edge)) = (color, edge) {
                    color.set_if_neq(BackgroundColor(shown.with_alpha(shown.alpha() * much)));
                    let faded = EDGE.with_alpha(EDGE.alpha() * much);
                    if edge.color != faded {
                        edge.color = faded;
                    }
                }
                visibility.set_if_neq(if much > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
            }
            Piece::NerveName | Piece::Bonus => {
                let words = match piece {
                    Piece::NerveName if mech.striking() => String::new(),
                    Piece::NerveName => "NERVE".into(),
                    _ if much == 0.0 => String::new(),
                    // In tens, so that it can be read and isn't laid out again each frame.
                    _ => format!("+{:.0}% DAMAGE", (momentum * tuning.momentum_most.to_num::<f32>() / 10.0).round() * 10.0),
                };
                if let Some((mut text, mut ink, mut under)) = text {
                    text.set_if_neq(Text(words));
                    // The name goes altogether: it is only there to be learned.
                    let solid = if *piece == Piece::NerveName { (wakes - RESTS) / (1.0 - RESTS) } else { 1.0 };
                    let faded = ink.0.with_alpha(solid);
                    ink.set_if_neq(TextColor(faded));
                    let own = shadow();
                    under.set_if_neq(TextShadow { color: own.color.with_alpha(own.color.alpha() * solid), ..own });
                }
            }
            Piece::Key => {
                visibility.set_if_neq(if ready { Visibility::Inherited } else { Visibility::Hidden });
                transform.scale = Vec2::splat(1.0 + 0.1 * beat);
            }
        }
    }
}

fn name_key(
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    sim: Res<Sim>,
    mut name: Single<&mut Text, With<KeyName>>,
    mut does: Single<&mut Text, (With<KeyDoes>, Without<KeyName>)>,
) {
    let words = controls.names(&bindings).key(Act::Reprisal);
    if name.0 != words {
        name.0 = words.into();
    }
    let words = match (sim.world.can_commit(PLAYER), sim.world.blades_only()) {
        (true, false) => "TAP: REPRISAL\nHOLD: COMMIT",
        // Nobody has anything there to let go of.
        (true, true) => "HOLD: COMMIT",
        (false, _) => "REPRISAL",
    };
    if does.0 != words {
        does.0 = words.into();
    }
}

fn say(sim: Res<Sim>, feedback: Res<Feedback>, mut said: Single<&mut Text, With<Said>>) {
    let words = match (feedback.says > 0.0, sim.world.tuning.rewards_nerve()) {
        (false, _) => "",
        (true, true) => "NEAR MISSES AND SPEED: ON",
        (true, false) => "NEAR MISSES AND SPEED: OFF",
    };
    if said.0 != words {
        said.0 = words.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brackets_stand_to_the_left_and_right_and_fill_from_below() {
        let place = |piece, side| match on_bracket(piece, side, 0.0).translation {
            Val2 { x: Val::Px(x), y: Val::Px(y) } => Vec2::new(x, y),
            other => panic!("{other:?}"),
        };
        let (low, high) = (place(0, 1.0), place(PIECES - 1, 1.0));
        assert!(low.x > 150.0 && low.y > 100.0 && high.y < -100.0, "{low} {high}");
        assert!((place(0, -1.0) - low * Vec2::new(-1.0, 1.0)).length() < 0.01);
        assert!((low.length() - RADIUS).abs() < 0.01);
    }

    #[test]
    fn the_switch_leaves_nothing_behind() {
        let mut sim = Sim::new(default(), default(), tuning(true), &[default(); 2]);
        assert!(sim.world.tuning.rewards_nerve());
        sim.world.mechs[0].nerve.charge = Fp::ONE;
        switch(&mut sim.world, false);
        assert!(!sim.world.tuning.rewards_nerve() && !sim.world.mechs[0].nerve_ready());
        sim.restart();
        assert!(!sim.world.tuning.rewards_nerve(), "it stays as it is from fight to fight");
    }
}
