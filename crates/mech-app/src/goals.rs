//! What the screen says about what there is to fight over in a big battle: who holds which relay, how soon a siege gun comes, and
//! what to do about one that is there. In one row under what each side has left, and a mark on each of them in the picture.
//!
//! Most of the time there are no words. There is a line at the start, and one for as long as a gun stands, because then
//! something has to be done by a certain moment.

use crate::Draw;
use crate::battle::{OURS, THEIRS};
use crate::camera::ChaseCamera;
use crate::hud::{self, small};
use crate::mission::{distance, on_edge};
use crate::sim::{PLAYER, Shown, Sim, vec3};
use crate::targeting::on_screen;
use bevy::prelude::*;
use mech_sim::{CELLS, Contest, GUN_COOLS, GunPhase, Relay, SiegeGun, TICKS_PER_SECOND};

const PALE: Color = Color::srgb(0.92, 0.9, 0.84);
const DARK: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
/// How large a relay is in the row and in the picture, and each gun's bar, in pixels.
const PIP: f32 = 26.0;
const MARK: f32 = 22.0;
const BAR: Vec2 = Vec2::new(150.0, 5.0);
/// Seconds that it says at the start what the relays are for.
const OPENS: f32 = 14.0;
/// Seconds left from which on the line about a gun blinks.
const LATE: f32 = 10.0;
const LETTERS: [&str; 3] = ["A", "B", "C"];

/// The one parent of all of this.
#[derive(Component)]
struct Readouts;

#[derive(Component, Clone, Copy, PartialEq)]
enum Piece {
    /// What to do now, if that is something in particular.
    Order,
    /// How far a side's gun is from coming, and then how long it takes until it fires.
    Gun(usize),
    /// A relay in the row or in the picture: how far it is filled, and its frame.
    Fill(usize),
    Frame(usize),
}

/// The mark on something in the picture.
#[derive(Component, Clone, Copy, PartialEq)]
enum Mark {
    Relay(usize),
    Gun(usize),
}

/// How far off it is.
#[derive(Component)]
struct Away;

pub fn plugin(app: &mut App) {
    if crate::stakes::bare() {
        return;
    }
    app.add_systems(Startup, build).add_systems(Update, (tell, mark).in_set(Draw::Hud));
}

/// A round frame that fills up from below, with a letter on it.
fn pip(relay: usize, size: f32) -> impl Bundle {
    let round = BorderRadius::MAX;
    let frame = Node {
        width: px(size),
        height: px(size),
        border: UiRect::all(px(2)),
        border_radius: round,
        overflow: Overflow::clip(),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    let fill =
        Node { position_type: PositionType::Absolute, left: px(0), right: px(0), bottom: px(0), height: percent(0), ..default() };
    let letter = (Text::new(LETTERS[relay]), small(size * 0.58), TextColor(PALE));
    let fill = (Piece::Fill(relay), fill, BackgroundColor(OURS));
    (Piece::Frame(relay), frame, BackgroundColor(DARK), BorderColor::all(PALE), children![fill, letter])
}

fn build(mut commands: Commands) {
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    commands.spawn((Readouts, whole, Visibility::Hidden)).with_children(|all| {
        let row = |top: f32| Node {
            position_type: PositionType::Absolute,
            top: px(top),
            width: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(9),
            ..default()
        };
        let order = (Piece::Order, Text::default(), small(19.0), TextColor(PALE), TextLayout::no_wrap());
        // Over the bars it says how many the player has destroyed.
        all.spawn((row(hud::TOP + 96.0), children![order]));
        // Both bars fill toward the relays.
        let bar = |side: usize| {
            let justify_content = if side == 0 { JustifyContent::FlexStart } else { JustifyContent::FlexEnd };
            let frame = Node { width: px(BAR.x), height: px(BAR.y), justify_content, ..default() };
            let fill = Node { width: percent(0), height: percent(100), ..default() };
            (frame, BackgroundColor(DARK), children![(Piece::Gun(side), fill, BackgroundColor([OURS, THEIRS][side]))])
        };
        all.spawn(row(hud::TOP + 62.0)).with_children(|row| {
            row.spawn(bar(0));
            (0..3).for_each(|relay| {
                row.spawn(pip(relay, PIP));
            });
            row.spawn(bar(1));
        });
        let place = Node {
            position_type: PositionType::Absolute,
            left: px(-60),
            top: px(-MARK / 2.0),
            width: px(120),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(3),
            ..default()
        };
        let far = |color: Color| (Away, Text::default(), small(13.0), TextColor(color));
        for relay in 0..3 {
            let mark = (Mark::Relay(relay), place.clone(), UiTransform::default(), Visibility::Hidden);
            all.spawn((mark, children![pip(relay, MARK), far(PALE)]));
        }
        for (side, color) in [OURS, THEIRS].into_iter().enumerate() {
            let node = Node { width: px(20), height: px(20), border: UiRect::all(px(3)), ..default() };
            let turned = UiTransform { rotation: Rot2::degrees(45.0), ..default() };
            let diamond = (node, turned, BorderColor::all(color), BackgroundColor(color.with_alpha(0.3)));
            let mark = (Mark::Gun(side), place.clone(), UiTransform::default(), Visibility::Hidden);
            all.spawn((mark, children![diamond, far(color)]));
        }
    });
}

fn seconds(ticks: u16) -> f32 {
    f32::from(ticks) / TICKS_PER_SECOND as f32
}

/// What to do about it all at this moment, in whose color, and whether it is late for that.
fn order(contest: &Contest, side: usize, tick: u32) -> Option<(String, Option<usize>, bool)> {
    let other = 1 - side;
    let about = |whose: usize| {
        let gun: &SiegeGun = &contest.guns[whose];
        let ours = whose == side;
        Some(match gun.phase {
            GunPhase::Away => return None,
            GunPhase::Comes(_) if ours => ("YOUR SIEGE GUN COMES DOWN: GUARD IT".into(), false),
            GunPhase::Comes(_) => ("THEIR SIEGE GUN COMES DOWN: GET THERE".into(), false),
            GunPhase::Aims(left) => {
                let left = seconds(left);
                let cells = contest.cells(whose as u8).iter().filter(|cell| cell.standing()).count();
                let does = match (ours, cells) {
                    (true, CELLS) => "GUARD IT".into(),
                    (true, cells) => format!("GUARD IT, {cells} OF {CELLS} CELLS LEFT"),
                    (false, CELLS) => format!("GO IN AND BREAK ITS {CELLS} CELLS"),
                    (false, 1) => "ONE CELL LEFT".into(),
                    (false, cells) => format!("{cells} CELLS LEFT"),
                };
                let whose = if ours { "YOUR" } else { "THEIR" };
                (format!("{whose} SIEGE GUN FIRES IN {:.0} s: {does}", left.ceil()), !ours && left < LATE)
            }
            // What came of it, once that is seen.
            GunPhase::Fires(left) if left <= GUN_COOLS && ours => ("YOUR SIEGE GUN HIT THEM".into(), false),
            GunPhase::Fires(left) if left <= GUN_COOLS => ("THEIR SIEGE GUN HIT US".into(), false),
            GunPhase::Broken(_) if ours => ("YOUR SIEGE GUN IS LOST".into(), false),
            GunPhase::Broken(_) => ("THEIR SIEGE GUN IS DESTROYED".into(), false),
            GunPhase::Fires(_) => return None,
        })
    };
    // What can still be stopped comes first, and then what came of something.
    let stands = |whose: &usize| contest.guns[*whose].matters();
    let whose =
        [other, side].into_iter().find(stands).or_else(|| [other, side].into_iter().find(|whose| about(*whose).is_some()));
    if let Some((whose, (said, late))) = whose.and_then(|whose| Some((whose, about(whose)?))) {
        return Some((said, Some(whose), late));
    }
    let opens = (tick as f32) < OPENS * TICKS_PER_SECOND as f32;
    opens.then(|| ("TAKE THE RELAYS: THEY CALL DOWN YOUR SIEGE GUN".into(), None, false))
}

fn color_of(relay: &Relay) -> Color {
    match relay.owner {
        Some(side) => [OURS, THEIRS][usize::from(side)],
        None => PALE,
    }
}

fn tell(
    time: Res<Time>,
    sim: Res<Sim>,
    mut all: Single<&mut Visibility, With<Readouts>>,
    mut bars: Query<(&Piece, &mut Node, &mut BackgroundColor), Without<Text>>,
    mut frames: Query<(&Piece, &mut BorderColor)>,
    mut words: Query<(&Piece, &mut Text, &mut TextColor)>,
) {
    let over = sim.world.battle.as_ref().is_none_or(|battle| battle.winner.is_some());
    let contest = sim.world.contest.as_ref().filter(|_| !over);
    all.set_if_neq(if contest.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some(contest) = contest else { return };
    for (piece, mut node, mut color) in &mut bars {
        match *piece {
            Piece::Gun(side) => {
                let gun = &contest.guns[side];
                // It fills as the gun is called, and runs out while that takes aim.
                let share = match gun.phase {
                    GunPhase::Aims(left) => seconds(left) / sim.world.tuning.goal_aims.to_num::<f32>().max(0.1),
                    GunPhase::Comes(_) => 1.0,
                    _ => gun.charge.to_num(),
                };
                let width = percent((share * 200.0).round() / 2.0);
                if node.width != width {
                    node.width = width;
                }
                let burns = if gun.matters() { 0.65 + 0.35 * (time.elapsed_secs() * 7.0).sin() } else { 0.8 };
                color.set_if_neq(BackgroundColor([OURS, THEIRS][side].with_alpha(burns)));
            }
            Piece::Fill(relay) => {
                let relay = &contest.relays[relay];
                let pull = relay.pull.to_num::<f32>();
                let height = percent((pull.abs() * 50.0).round() * 2.0);
                if node.height != height {
                    node.height = height;
                }
                color.set_if_neq(BackgroundColor(if pull > 0.0 { OURS } else { THEIRS }.with_alpha(0.62)));
            }
            _ => {}
        }
    }
    for (piece, mut color) in &mut frames {
        if let Piece::Frame(relay) = *piece {
            color.set_if_neq(BorderColor::all(color_of(&contest.relays[relay])));
        }
    }
    for (_, mut text, mut color) in words.iter_mut().filter(|(piece, ..)| **piece == Piece::Order) {
        let (said, whose, late) = order(contest, usize::from(sim.world.side(PLAYER)), sim.world.tick).unwrap_or_default();
        let shade = whose.map_or(PALE, |side| [OURS, THEIRS][side]);
        let bright = if late { 0.6 + 0.4 * (time.elapsed_secs() * 9.0).sin() } else { 1.0 };
        color.set_if_neq(TextColor(shade.with_alpha(bright)));
        text.set_if_neq(Text(said));
    }
}

/// Puts a mark on each. A gun has one at the edge of the screen too, and a relay only where it is seen.
fn mark(
    sim: Res<Sim>,
    shown: Res<Shown>,
    camera: Single<(&Camera, &Transform, &Projection), With<ChaseCamera>>,
    mut marks: Query<(&Mark, &mut UiTransform, &mut Visibility, &Children)>,
    mut texts: Query<&mut Text, With<Away>>,
) {
    let Some(contest) = &sim.world.contest else { return };
    let (camera, view, projection) = *camera;
    let (Some(size), Projection::Perspective(lens)) = (camera.logical_viewport_size(), projection) else { return };
    let me = shown.player().position;
    let over = if sim.in_space() { 12.0 } else { 50.0 };
    for (mark, mut place, mut visibility, children) in &mut marks {
        let seen = match *mark {
            Mark::Relay(relay) => {
                let at = vec3(contest.relays[relay].at);
                // Whoever stands in its ring sees that.
                let far = at.distance(me) > sim.world.tuning.relay_ring.to_num::<f32>();
                let over = at + Vec3::Y * over;
                on_screen(camera, view, over).filter(|_| far).map(|on| (on, at))
            }
            Mark::Gun(side) => {
                let gun = &contest.guns[side];
                let at = vec3(gun.at);
                let inside = at.distance(me) < contest.field.to_num::<f32>() * 0.8;
                let on = || on_edge(view, at + Vec3::Y * 34.0, (lens.fov / 2.0).tan(), size);
                (gun.matters() && !inside).then(|| (on(), at))
            }
        };
        let Some((on, at)) = seen else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        place.translation = Val2::px(on.x.round(), on.y.round());
        if let Some(mut text) = children.get(1).and_then(|text| texts.get_mut(*text).ok()) {
            // In steps, since new words have to be laid out, and nobody reads them that fast.
            text.set_if_neq(Text(distance((at.distance(me) / 10.0).round() * 10.0)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;

    #[test]
    fn it_says_what_can_be_done_and_nothing_when_that_is_nothing_in_particular() {
        let mut sim = Sim::new(default(), Fight::BATTLE, default(), &[default(); 2]).with_goals(true);
        let contest = sim.world.contest.as_mut().unwrap();
        let said = |contest: &Contest, tick| order(contest, 0, tick).map_or(String::new(), |(said, ..)| said);
        assert!(said(contest, 10).starts_with("TAKE THE RELAYS"));
        assert_eq!(said(contest, 3_000), "");
        contest.guns[0].phase = GunPhase::Aims(600);
        assert_eq!(said(contest, 3_000), "YOUR SIEGE GUN FIRES IN 10 s: GUARD IT");
        contest.guns[1].phase = GunPhase::Aims(900);
        assert_eq!(said(contest, 3_000), "THEIR SIEGE GUN FIRES IN 15 s: GO IN AND BREAK ITS 3 CELLS", "that one first");
        contest.guns[1].phase = GunPhase::Broken(90);
        assert!(said(contest, 3_000).starts_with("YOUR SIEGE GUN FIRES"), "what came of the other can wait");
        contest.guns[0].phase = GunPhase::Away;
        assert_eq!(said(contest, 3_000), "THEIR SIEGE GUN IS DESTROYED");
    }
}
