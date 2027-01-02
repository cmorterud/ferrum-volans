//! What the screen shows of a battle besides what a duel has: who is a friend and who isn't, what
//! each side has left to lose, and who won.

use crate::Draw;
use crate::aces::billing;
use crate::bindings::{Act, Bindings};
use crate::camera::ChaseCamera;
use crate::controls::Controls;
use crate::hud::{self, loud, small};
use crate::letters::BONE;
use crate::online::{self, Online};
use crate::sim::{PLAYER, Shown, Sim, Team};
use crate::survival;
use crate::targeting::on_screen;
use bevy::prelude::*;

pub const OURS: Color = Color::srgb(0.42, 0.82, 1.0);
pub const THEIRS: Color = Color::srgb(1.0, 0.33, 0.22);
/// Each side's bar, in pixels.
const BAR: Vec2 = Vec2::new(250.0, 8.0);
/// The mark over a full mech, and over a light one.
const MARKS: [f32; 2] = [11.0, 6.0];
/// The one over an ace, and how far over it their name is.
const ACE: f32 = 17.0;
const OVER: f32 = 38.0;
/// Light mechs further off than this have no mark, in metres. Full ones always do.
const FAR: f32 = 900.0;

/// The one parent of all of this.
#[derive(Component)]
struct Readouts;

#[derive(Component, Clone, Copy, PartialEq)]
enum Piece {
    /// What a side has left: a bar, and the number next to it.
    Strength(usize),
    Number(usize),
    Verdict,
    /// What to do about it.
    After,
}

/// Both bars.
#[derive(Component)]
struct Bars;

/// The mark over one unit.
#[derive(Component)]
struct Mark(usize);

/// The name of an ace, or of a friend at another copy of the game, over their mark.
#[derive(Component)]
struct Name;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, (tell, place_marks).in_set(Draw::Hud));
}

fn build(mut commands: Commands) {
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    // By itself, since a mission has nothing else of this.
    let over = Node { position_type: PositionType::Absolute, left: px(0), top: px(0), ..default() };
    let name = (Name, Text::default(), small(18.0), TextColor(THEIRS), TextLayout::no_wrap());
    commands.spawn((name, over, UiTransform::default(), Visibility::Hidden));
    commands.spawn((Readouts, whole, Visibility::Hidden)).with_children(|all| {
        let top = Node {
            position_type: PositionType::Absolute,
            top: px(hud::TOP + 30.0),
            width: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(10),
            ..default()
        };
        all.spawn((Bars, top, Visibility::Inherited)).with_children(|row| {
            let number = |side: usize, color: Color| {
                let justify = if side == 0 { Justify::Right } else { Justify::Left };
                let node = Node { width: px(54), ..default() };
                (Piece::Number(side), Text::default(), small(20.0), TextColor(color), TextLayout::justify(justify), node)
            };
            // Both shrink toward the middle.
            let bar = |side: usize, color: Color| {
                let justify_content = if side == 0 { JustifyContent::FlexEnd } else { JustifyContent::FlexStart };
                let frame = Node { width: px(BAR.x), height: px(BAR.y), justify_content, ..default() };
                let fill = Node { width: percent(100), height: percent(100), ..default() };
                let dark = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55));
                (frame, dark, children![(Piece::Strength(side), fill, BackgroundColor(color))])
            };
            row.spawn(number(0, OURS));
            row.spawn(bar(0, OURS));
            row.spawn(bar(1, THEIRS));
            row.spawn(number(1, THEIRS));
        });
        let middle = Node {
            position_type: PositionType::Absolute,
            top: percent(31),
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            ..default()
        };
        let pale = TextColor(BONE);
        let verdict = (Piece::Verdict, Text::default(), loud(92.0), TextColor(OURS));
        all.spawn((middle, children![verdict, (Piece::After, Text::default(), small(20.0), pale)]));
    });
}

fn tell(
    sim: Res<Sim>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    online: Option<Res<Online>>,
    mut all: Single<&mut Visibility, (With<Readouts>, Without<Bars>)>,
    mut row: Single<&mut Visibility, With<Bars>>,
    mut bars: Query<(&Piece, &mut Node)>,
    mut words: Query<(&Piece, &mut Text, &mut TextColor)>,
) {
    let battle = sim.world.battle.as_ref().filter(|_| sim.world.mission.is_none());
    all.set_if_neq(if battle.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some(battle) = battle else { return };
    // A fight of a survival run isn't about what either side has left, and says itself how it ended (`survival.rs`).
    let run = sim.fight().run().map(|_| survival::words::verdict(&sim.world));
    row.set_if_neq(if run.is_some() { Visibility::Hidden } else { Visibility::Inherited });
    for (piece, mut node) in &mut bars {
        if let Piece::Strength(side) = piece {
            let left = percent(f32::from(battle.strength[*side]) / f32::from(battle.full_strength[*side].max(1)) * 100.0);
            if node.width != left {
                node.width = left;
            }
        }
    }
    let won = battle.winner.map(|side| side == sim.world.side(PLAYER));
    for (piece, mut text, mut color) in &mut words {
        let said = match (piece, won) {
            (Piece::Verdict | Piece::After, _) if let Some(verdict) = &run => match verdict {
                Some((won, [loud, small])) if *piece == Piece::Verdict => {
                    color.set_if_neq(TextColor(if *won { OURS } else { THEIRS }));
                    loud.clone()
                }
                Some((_, [_, small])) => small.clone(),
                None => String::new(),
            },
            (Piece::Number(side), _) => battle.strength[*side].to_string(),
            (Piece::Verdict, Some(won)) => {
                color.set_if_neq(TextColor(if won { OURS } else { THEIRS }));
                if won { "VICTORY" } else { "DEFEAT" }.into()
            }
            (Piece::After, Some(_)) if sim.far.is_some() => online::next_battle(online.as_deref()).unwrap_or_default(),
            (Piece::After, Some(_)) => {
                let names = controls.names(&bindings);
                format!("{}  again        {}  menu", names.or(names.key(Act::Restart), GamepadButton::South), names.pauses())
            }
            _ => String::new(),
        };
        text.set_if_neq(Text(said));
    }
}

/// Keeps a mark over the head of everybody but the player: blue for friends, red for enemies.
fn place_marks(
    mut commands: Commands,
    sim: Res<Sim>,
    shown: Res<Shown>,
    camera: Single<(&Camera, &Transform), With<ChaseCamera>>,
    readouts: Single<Entity, With<Readouts>>,
    online: Option<Res<Online>>,
    mut marks: Query<(&Mark, &mut Node, &mut UiTransform, &mut BackgroundColor, &mut Visibility)>,
    name: Single<(&mut Text, &mut TextColor, &ComputedNode, &mut UiTransform, &mut Visibility), (With<Name>, Without<Mark>)>,
) {
    let count = if sim.world.battle.is_some() { sim.world.first_fixture() } else { 0 };
    // As many as were ever needed, so that going from match to match makes no more of them.
    for index in marks.iter().len()..count {
        let node = Node { position_type: PositionType::Absolute, left: px(0), top: px(0), ..default() };
        let mark = (Mark(index), node, UiTransform::default(), BackgroundColor(OURS), Visibility::Hidden);
        commands.entity(*readouts).with_child(mark);
    }
    let (camera, view) = *camera;
    // There is either an ace or a friend, as nobody of their own turns up in a battle for two.
    let ace = sim.ace().map(|rival| (rival.mech, billing(rival.ace).name.to_owned()));
    let friend = || online::against(online.as_deref()).filter(|_| sim.far.is_some()).map(|name| (PLAYER + 1, name));
    let ace = ace.or_else(friend).filter(|(mech, _)| count > 0 && sim.world.mechs[*mech].alive());
    let mut named = None;
    for (Mark(index), mut node, mut transform, mut color, mut visibility) in &mut marks {
        let unit = (*index < count && *index != PLAYER).then(|| sim.world.unit(*index)).filter(|unit| unit.alive);
        let spot = unit.zip(shown.0.get(*index)).and_then(|(unit, shown)| {
            let away = shown.position.distance(view.translation);
            let full = sim.world.is_mech(*index);
            let top = shown.position + Vec3::Y * (unit.size.height.to_num::<f32>() + 3.0 + away * 0.012);
            let at = on_screen(camera, view, top).filter(|_| full || away < FAR)?;
            Some((at, full, away))
        });
        let Some((at, full, away)) = spot else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let is_ace = ace.as_ref().is_some_and(|(mech, _)| mech == index);
        let size = if is_ace { ACE } else { MARKS[usize::from(!full)] };
        if is_ace {
            named = Some(at);
        }
        if node.width != px(size) {
            (node.width, node.height) = (px(size), px(size));
        }
        // Set on a corner. Moved this way and not by its place, so that nothing is laid out again.
        transform.translation = Val2::px(at.x - size / 2.0, at.y - size / 2.0);
        transform.rotation = Rot2::degrees(45.0);
        let near = 1.0 - (away / FAR).min(1.0);
        let friend = sim.team(*index) != Team::Foe;
        let solid = match (friend, full) {
            (_, true) => 0.95,
            (true, false) => 0.2 + 0.35 * near,
            (false, false) => 0.35 + 0.55 * near,
        };
        color.set_if_neq(BackgroundColor(if friend { OURS } else { THEIRS }.with_alpha(solid)));
    }
    let (mut text, mut color, size, mut transform, mut visibility) = name.into_inner();
    if let Some((at, (mech, who))) = named.zip(ace) {
        let wide = size.size.x * size.inverse_scale_factor;
        transform.translation = Val2::px(at.x - wide / 2.0, at.y - OVER);
        text.set_if_neq(Text(who));
        color.set_if_neq(TextColor(if sim.team(mech) == Team::Foe { THEIRS } else { OURS }));
    }
    visibility.set_if_neq(if named.is_some() { Visibility::Inherited } else { Visibility::Hidden });
}
