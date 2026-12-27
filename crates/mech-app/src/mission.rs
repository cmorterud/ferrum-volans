//! What the screen shows of a mission: what to do, how far it is, where it stands, and how it ended.

use crate::Draw;
use crate::aces::billing;
use crate::bindings::{Act, Bindings};
use crate::camera::ChaseCamera;
use crate::candlemas;
use crate::controls::Controls;
use crate::halyard;
use crate::hands::Hands;
use crate::hud::small;
use crate::liftoff;
use crate::ostinato;
use crate::outrush;
use crate::plunge;
use crate::sim::{PLAYER, Shown, Sim, vec3};
use bevy::prelude::*;
use bevy::ui::UiTransform;
use mech_sim::{DECKS, Fixture, FixtureKind, Mission, NEAR_ENOUGH, Objective, Outcome, Slot, TICKS_PER_SECOND};

const PALE: Color = Color::srgba(0.85, 0.9, 0.95, 0.9);
const GOLD: Color = Color::srgb(1.0, 0.78, 0.36);
const WON: Color = Color::srgb(0.42, 0.82, 1.0);
const LOST: Color = Color::srgb(1.0, 0.33, 0.22);

/// Seconds that a new order stands large on the screen.
const NEW: f32 = 3.4;
/// Seconds from the end of it to the words about that, so that what ended it can be seen.
const AFTER: f32 = 1.8;
/// And from a great shot that hit, which is worth a longer look.
const AFTER_GREAT_SHOT: f32 = 8.0;
/// Marks on what has to be destroyed. No goal has more.
const MARKS: usize = 6;
/// How near the edge of the screen a mark goes, in pixels.
pub const EDGE: f32 = 46.0;

/// The one parent of all of this.
#[derive(Component)]
pub struct Readouts;

#[derive(Component, Clone, Copy, PartialEq)]
enum Piece {
    /// The order when it is new, and from then on.
    Fresh,
    Order,
    /// How far it is or how many are left.
    Left,
    /// How high a place that falls still is.
    Height,
    /// What the air is about to do to whoever is in it.
    Air,
    /// What to do with the great shot.
    Shot,
    Verdict,
    Tally,
    /// What to do about it.
    Next,
}

/// How full the great shot is: what holds the bar, and the bar.
#[derive(Component)]
struct Gathers;

#[derive(Component)]
struct Bar;

/// The sight of the great cannon: a ring round what it has to point at, one that closes in on that as it fills,
/// and a cross where it does point.
#[derive(Component, Clone, Copy, PartialEq)]
enum Sight {
    Ring,
    Closes,
    Cross,
}

/// How much armor the rival has left, where a mission is a duel with one: what holds the bar, and the bar.
#[derive(Component)]
struct Foe;

#[derive(Component)]
struct FoeBar;

/// Where on it they fall back to the next hall.
#[derive(Component)]
struct Part;

/// Whose armor that is, if it is not the rival's.
#[derive(Component)]
struct Whose;

/// The words at the end, and what darkens the picture behind them.
#[derive(Component)]
struct End;

/// The mark on one of the goals, and how far off that is.
#[derive(Component)]
struct Mark(usize);

#[derive(Component)]
struct Diamond;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build)
        .add_systems(PreUpdate, again.after(bevy::input::InputSystems))
        .add_systems(Update, (tell, gather, sight, weigh, mark).in_set(Draw::Hud));
}

fn build(mut commands: Commands) {
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    let across = |top: Val| Node {
        position_type: PositionType::Absolute,
        top,
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(4),
        ..default()
    };
    let words = |piece: Piece, size: f32, color: Color| (piece, Text::default(), small(size), TextColor(color));
    commands.spawn((Readouts, whole.clone(), Visibility::Hidden)).with_children(|all| {
        all.spawn(across(px(30))).with_children(|column| {
            column.spawn(words(Piece::Order, 22.0, GOLD));
            let track = Node { width: px(520), height: px(11), padding: UiRect::all(px(2)), display: Display::None, ..default() };
            column.spawn((Whose, Text::default(), small(14.0), TextColor(PALE)));
            column.spawn((Foe, track, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)))).with_children(|track| {
                let bar = Node { width: percent(100), height: percent(100), ..default() };
                track.spawn((FoeBar, bar, BackgroundColor(LOST)));
                // Where they fall back to the next hall.
                for part in [25, 50, 75] {
                    let node = Node { position_type: PositionType::Absolute, left: percent(part), top: px(0), ..default() };
                    track.spawn((Part, Node { width: px(2), height: px(11), ..node }, BackgroundColor(Color::BLACK)));
                }
            });
            column.spawn(words(Piece::Left, 18.0, PALE));
            column.spawn(words(Piece::Height, 18.0, PALE));
            column.spawn(words(Piece::Air, 26.0, GOLD));
        });
        all.spawn((across(percent(15)), children![words(Piece::Fresh, 50.0, GOLD)]));
        let track = Node { width: px(420), height: px(12), padding: UiRect::all(px(2)), ..default() };
        let bar = (Bar, Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(WON));
        let track = (track, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)), children![bar]);
        all.spawn((Gathers, across(percent(68)), Visibility::Hidden, children![track, words(Piece::Shot, 24.0, PALE)]));
        let ring = |width: f32| {
            let node = Node { position_type: PositionType::Absolute, border: UiRect::all(px(width)), ..default() };
            (Node { border_radius: BorderRadius::MAX, ..node }, BorderColor::all(GOLD), Visibility::Hidden)
        };
        all.spawn((Sight::Ring, ring(3.0)));
        all.spawn((Sight::Closes, ring(1.5)));
        all.spawn((Sight::Cross, ring(3.0), children![line(CROSS, 3.0), line(3.0, CROSS)]));
        for index in 0..MARKS {
            let place = Node {
                position_type: PositionType::Absolute,
                left: px(-60),
                top: px(-7),
                width: px(120),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(6),
                ..default()
            };
            let node = Node { width: px(14), height: px(14), border: UiRect::all(px(2)), ..default() };
            let turned = UiTransform { rotation: Rot2::degrees(45.0), ..default() };
            let diamond = (Diamond, node, turned, BorderColor::all(GOLD), BackgroundColor(GOLD.with_alpha(0.2)));
            let far = (Text::default(), small(14.0), TextColor(GOLD));
            all.spawn((Mark(index), place, UiTransform::default(), Visibility::Hidden, children![diamond, far]));
        }
        let dark = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5));
        let middle = Node { justify_content: JustifyContent::Center, ..across(px(0)) };
        let middle = Node { height: percent(100), row_gap: px(16), ..middle };
        let tally = (words(Piece::Tally, 24.0, PALE), TextLayout::justify(Justify::Center));
        let next = (words(Piece::Next, 20.0, PALE), TextLayout::justify(Justify::Center));
        all.spawn((End, middle, dark, Visibility::Hidden, children![words(Piece::Verdict, 68.0, WON), tally, next]));
    });
}

/// A line of the sight's cross, through its middle.
fn line(wide: f32, high: f32) -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        width: px(wide),
        height: px(high),
        left: px((CROSS - wide) / 2.0 - 3.0),
        top: px((CROSS - high) / 2.0 - 3.0),
        ..default()
    };
    (node, BackgroundColor(Color::WHITE))
}

/// Seconds since it ended.
fn ended(sim: &Sim, mission: &Mission) -> Option<f32> {
    mission.outcome.map(|_| (sim.world.tick - mission.ended) as f32 / TICKS_PER_SECOND as f32)
}

/// Whether it ended long enough ago for the words about it.
fn is_over(sim: &Sim, mission: &Mission) -> bool {
    let great = mission.outcome == Some(Outcome::Won) && mission.kind.goals().iter().any(|goal| goal.great_shot);
    let after = match sim.world.ship_goes() {
        _ if liftoff::ends(&sim.world).is_some() => liftoff::ends(&sim.world).unwrap_or_default(),
        _ if plunge::ends(&sim.world).is_some() => plunge::ends(&sim.world).unwrap_or_default(),
        Some(_) => candlemas::ENDS,
        None if sim.world.giant_goes().is_some() && sim.player().alive() => ostinato::ENDS.0,
        None if sim.world.giant_goes().is_some() => ostinato::ENDS.1,
        None if sim.world.arm_goes().is_some() => halyard::ENDS,
        None if great => AFTER_GREAT_SHOT,
        None if outrush::is_closing(sim) => outrush::ENDS,
        None => AFTER,
    };
    ended(sim, mission).is_some_and(|since| since > after)
}

/// Whether how it ends is seen from far off, by nobody.
pub fn is_outside(sim: &Sim) -> bool {
    candlemas::is_outside(sim) || liftoff::is_outside(sim) || halyard::is_outside(sim) || plunge::is_outside(sim)
}

/// The same as a run condition.
pub fn outside(sim: Res<Sim>) -> bool {
    is_outside(&sim)
}

/// Whether the words about how it ended are up.
pub fn told(sim: &Sim) -> bool {
    sim.world.mission.as_ref().is_some_and(|mission| is_over(sim, mission))
}

/// Once it is over: from the last goal, or all of it once more.
fn again(hands: Hands, mut sim: ResMut<Sim>, mut controls: ResMut<Controls>) {
    let over = sim.world.mission.as_ref().is_some_and(|mission| is_over(&sim, mission));
    if !over || !controls.playing || !hands.tapped(&[KeyCode::Space, KeyCode::Enter], &[GamepadButton::South]) {
        return;
    }
    if sim.can_go_on() {
        sim.go_on();
    } else {
        sim.restart();
    }
    let mech = sim.player();
    controls.look_along(mech.aim_yaw);
}

pub fn distance(metres: f32) -> String {
    if metres >= 1_000.0 { format!("{:.1} km", metres / 1_000.0) } else { format!("{metres:.0} m") }
}

fn tell(
    sim: Res<Sim>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    mut all: Single<&mut Visibility, (With<Readouts>, Without<End>)>,
    mut end: Single<&mut Visibility, With<End>>,
    mut words: Query<(&Piece, &mut Text, &mut TextColor)>,
    mut since: Local<(usize, u32)>,
) {
    let mission = sim.world.mission.as_ref();
    all.set_if_neq(if mission.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some(mission) = mission else { return };
    let tick = sim.world.tick;
    if since.0 != mission.goal || tick < since.1 {
        *since = (mission.goal, tick);
    }
    let new = 1.0 - (tick - since.1) as f32 / TICKS_PER_SECOND as f32 / NEW;
    let over = is_over(&sim, mission);
    end.set_if_neq(if over { Visibility::Inherited } else { Visibility::Hidden });
    let order = mission.kind.goals().get(mission.goal).map_or("", |goal| goal.order);
    let running = mission.outcome.is_none();
    let won = mission.outcome == Some(Outcome::Won);
    for (piece, mut text, mut color) in &mut words {
        let said = match piece {
            Piece::Fresh if running && new > 0.0 => {
                // It goes out over its last third.
                color.set_if_neq(TextColor(GOLD.with_alpha((new * 3.0).min(1.0))));
                order.to_string()
            }
            // What stands on the deck of a fortress when that heaves is thrown off.
            Piece::Fresh if running && ostinato::jump_now(&sim.world) => {
                color.set_if_neq(TextColor(LOST));
                "JUMP".into()
            }
            Piece::Order if running && new <= 0.0 => order.to_string(),
            Piece::Left if running && sim.world.rocket().is_some() => {
                let left = sim.world.time_to_go().map(|ticks| ticks.div_ceil(TICKS_PER_SECOND as u32));
                let goal = mission.goal().map(|goal| goal.objective);
                let clock = |left: u32| format!("{}:{:02}", left / 60, left % 60);
                let lifted = sim.world.rocket().is_some_and(|launch| launch.lifted.is_some());
                color.set_if_neq(TextColor(PALE));
                match (goal, left, sim.world.way_to_go()) {
                    (Some(Objective::Hold), Some(left), _) if !lifted => {
                        color.set_if_neq(TextColor(if left <= 10 { GOLD } else { PALE }));
                        format!("engines light in {}", clock(left))
                    }
                    (Some(Objective::Hold), Some(left), _) => format!("boosters burn for {}", clock(left)),
                    (Some(Objective::Board), Some(0), _) => "it only waits for you".into(),
                    (Some(Objective::Board), Some(left), _) => format!("full thrust in {}", clock(left)),
                    (Some(Objective::Climb(_)), Some(left), Some(way)) if way == 0 => {
                        format!("set down on the deck   {}", clock(left))
                    }
                    (Some(Objective::Climb(_)), Some(left), Some(way)) => {
                        color.set_if_neq(TextColor(if left <= 5 { LOST } else { PALE }));
                        format!("{} up   they fall away in {}", distance(way.to_num()), clock(left))
                    }
                    _ => match mission.left() {
                        Some((all, left)) if all > 1 => format!("{left} of {all} left"),
                        _ => String::new(),
                    },
                }
            }
            Piece::Left if running => {
                let tanks = sim.player().tanks.map(|left| format!("   tanks {} s", i32::from(left) / TICKS_PER_SECOND));
                match (sim.world.way_to_go(), mission.left()) {
                    (Some(way), _) => format!("{} to go{}", distance(way.to_num()), tanks.unwrap_or_default()),
                    (_, Some((all, left))) if all > 1 => format!("{left} of {all} left"),
                    _ => String::new(),
                }
            }
            Piece::Height if running && sim.world.rocket().is_some_and(|launch| launch.lifted.is_some()) => {
                let height = sim.world.rocket().map_or(0.0, |launch| launch.height(tick).to_num::<f32>());
                color.set_if_neq(TextColor(PALE));
                if height < 10.0 { format!("{height:.1} km up") } else { format!("{height:.0} km up") }
            }
            Piece::Height if running && sim.world.giant.is_some() => {
                let (said, soon) = ostinato::says(&sim.world);
                color.set_if_neq(TextColor(if soon { LOST } else { PALE }));
                said
            }
            Piece::Height if running && sim.world.rend().is_some() => {
                let (said, soon) = halyard::says(&sim.world).unwrap_or_default();
                color.set_if_neq(TextColor(if soon { LOST } else { PALE }));
                said
            }
            Piece::Height if running => match mission.fall {
                Some(fall) => {
                    let (height, left) = (fall.height().to_num::<f32>(), fall.left.div_ceil(TICKS_PER_SECOND as u32));
                    // The first goal can't take that long, so there the time would only mislead.
                    let counts = mission.goal > 0;
                    color.set_if_neq(TextColor(if counts && left <= 30 { LOST } else { PALE }));
                    let time = if counts { format!("   impact in {}:{:02}", left / 60, left % 60) } else { String::new() };
                    format!("{height:.0} km up{time}")
                }
                // How long the hall holds, whoever is winning.
                None => match sim.world.blaze().filter(|blaze| blaze.going == 0 && new <= 0.0) {
                    Some(blaze) => {
                        let left = blaze.left.div_ceil(TICKS_PER_SECOND as u32);
                        color.set_if_neq(TextColor(if left <= 10 { LOST } else { PALE }));
                        let what = if blaze.is_last() { "the ship goes" } else { "the hall goes" };
                        format!("{what} in {}:{:02}", left / 60, left % 60)
                    }
                    None => String::new(),
                },
            },
            Piece::Air if running => match outrush::warning(&sim.world) {
                Some((said, grave)) => {
                    color.set_if_neq(TextColor(if grave { LOST } else { GOLD }));
                    said
                }
                None => String::new(),
            },
            Piece::Shot if running && sim.world.has_great_shot() => {
                let shot = &mission.shot;
                let ready = shot.charge >= 1 && shot.sure > 0 && shot.burning == 0;
                color.set_if_neq(TextColor(if ready { Color::WHITE } else { GOLD }));
                let key = |act: Act, pad: &'static str| if controls.on_pad { pad } else { bindings.label(act).unwrap_or("?") };
                let (fire, burn) = (key(Act::RightHand, "RT"), key(Act::Afterburner, "right bumper"));
                if shot.burning > 0 {
                    if shot.hits { String::new() } else { format!("MISSED   hold {fire} again") }
                } else if !sim.world.stays_ahead() {
                    format!("hold {burn} to burn astern and stay ahead of it")
                } else if !sim.world.lined_up() {
                    "steer straight in front of its shaft".into()
                } else if shot.charge < 1 {
                    format!("hold {fire}, and hold the sight on its heart")
                } else if shot.sure > 0 {
                    format!("LET GO OF {fire}")
                } else {
                    "BRING THE SIGHT BACK TO ITS HEART".into()
                }
            }
            Piece::Verdict if over => {
                color.set_if_neq(TextColor(if won { WON } else { LOST }));
                if won { "MISSION COMPLETE" } else { "MISSION FAILED" }.into()
            }
            Piece::Tally if over => tally(&sim, mission),
            Piece::Next if over && !won && sim.can_go_on() => {
                let restart = bindings.labels(Act::Restart);
                format!("Space / A   go on from the last goal\n{restart}   from the beginning        Esc   menu")
            }
            Piece::Next if over => "Space / A   again        Esc   menu".into(),
            _ => String::new(),
        };
        text.set_if_neq(Text(said));
    }
}

/// The bar of the great shot.
fn gather(
    sim: Res<Sim>,
    mut whole: Single<&mut Visibility, With<Gathers>>,
    mut bar: Single<(&mut Node, &mut BackgroundColor), With<Bar>>,
) {
    whole.set_if_neq(if sim.world.has_great_shot() { Visibility::Inherited } else { Visibility::Hidden });
    let Some(shot) = sim.world.mission.as_ref().map(|mission| mission.shot) else { return };
    let (node, color) = &mut *bar;
    let width = percent(shot.charge.to_num::<f32>() * 100.0);
    if node.width != width {
        node.width = width;
    }
    color.set_if_neq(BackgroundColor(if shot.charge >= 1 { Color::WHITE } else { WON }));
}

/// How wide the cross of the sight is, in pixels.
const CROSS: f32 = 38.0;

/// The sight of the great cannon.
fn sight(
    sim: Res<Sim>,
    camera: Single<(&Camera, &Transform, &Projection), With<ChaseCamera>>,
    mut parts: Query<(&Sight, &mut Node, &mut BorderColor, &mut Visibility)>,
) {
    let mission = sim.world.mission.as_ref().filter(|mission| sim.world.has_great_shot() && mission.shot.burning == 0);
    let heart = mission.and_then(|mission| mission.fixtures.iter().find(|fixture| fixture.kind == FixtureKind::Heart));
    let (camera, view, projection) = *camera;
    let lens = if let Projection::Perspective(lens) = projection { Some((lens.fov / 2.0).tan()) } else { None };
    let all = mission.zip(heart).zip(camera.logical_viewport_size().zip(lens));
    let Some(((mission, heart), (size, slope))) = all else {
        parts.iter_mut().for_each(|(_, _, _, mut visibility)| _ = visibility.set_if_neq(Visibility::Hidden));
        return;
    };
    let shot = &mission.shot;
    let (heart, me) = (vec3(heart.muzzle()), vec3(sim.player().muzzle(Slot::RightHand)));
    let far = heart.distance(me);
    let points = me + vec3(shot.way) * far;
    // As wide as what it still hits.
    let near_enough = NEAR_ENOUGH.to_num::<f32>() * far / heart.distance(view.translation).max(1.0) / slope * size.y;
    let (full, sure) = (shot.charge.to_num::<f32>(), shot.sure > 0);
    let ready = full >= 1.0 && sure;
    for (part, mut node, mut border, mut visibility) in &mut parts {
        let (place, wide) = match part {
            Sight::Ring => (heart, near_enough),
            Sight::Closes => (heart, near_enough * (1.0 + 2.2 * (1.0 - full))),
            Sight::Cross => (points, CROSS),
        };
        let ahead = (place - view.translation).dot(*view.forward()) > 0.0;
        visibility.set_if_neq(if ahead { Visibility::Inherited } else { Visibility::Hidden });
        let at = on_edge(view, place, slope, size) - wide / 2.0;
        let to = Node { left: px(at.x), top: px(at.y), width: px(wide), height: px(wide), ..node.clone() };
        node.set_if_neq(to);
        let color = match part {
            _ if ready => Color::WHITE,
            Sight::Closes => WON.with_alpha(0.7),
            _ if sure => WON,
            _ => GOLD,
        };
        border.set_if_neq(BorderColor::all(color));
    }
}

/// The bar of the rival, or of the rocket that has to get through.
fn weigh(
    sim: Res<Sim>,
    mut track: Single<&mut Node, With<Foe>>,
    mut bar: Single<(&mut Node, &mut BackgroundColor), (With<FoeBar>, Without<Foe>)>,
    mut parts: Query<&mut Visibility, With<Part>>,
    mut name: Single<&mut Text, With<Whose>>,
) {
    let running = sim.world.mission.as_ref().is_some_and(|mission| mission.outcome.is_none());
    let rocket = sim.world.rocket().map(|launch| (launch.hull / launch.whole).to_num::<f32>());
    let duel = sim.world.duel_with().map(|(_, left)| left.to_num::<f32>());
    let left = rocket.or(duel).filter(|_| running);
    let (bar, color) = &mut *bar;
    // It is worth more to hit whoever stands open.
    let open = plunge::stands_open(&sim.world);
    color.set_if_neq(BackgroundColor(if open { GOLD } else if rocket.is_some_and(|left| left > 0.3) { WON } else { LOST }));
    let seen = if rocket.is_some() { Visibility::Hidden } else { Visibility::Inherited };
    parts.iter_mut().for_each(|mut part| {
        part.set_if_neq(seen);
    });
    let said = if rocket.is_some() && running { "THE ROCKET" } else { "" };
    name.set_if_neq(Text(said.into()));
    let shown = if left.is_some() { Display::Flex } else { Display::None };
    if track.display != shown {
        track.display = shown;
    }
    let width = percent(left.unwrap_or(0.0) * 100.0);
    if bar.width != width {
        bar.width = width;
    }
}

fn tally(sim: &Sim, mission: &Mission) -> String {
    let seconds = mission.ended / TICKS_PER_SECOND as u32;
    let mech = sim.player();
    let armor = mech.armor.to_num::<f32>() / sim.world.tuning_of(PLAYER).armor_max.to_num::<f32>() * 100.0;
    let rest = match (sim.world.duel_with(), mission.guns_down()) {
        (Some((rival, left)), _) => {
            let who = sim.world.rival(rival).map_or("Rival", |rival| billing(rival.ace).name);
            format!("{who}'s armor   {:.0}%", left.to_num::<f32>() * 100.0)
        }
        (_, (down, guns)) if sim.world.rocket().is_some() => {
            let hull = sim.world.rocket().map_or(0.0, |launch| (launch.hull / launch.whole).to_num::<f32>()) * 100.0;
            format!("Rocket's hull   {hull:.0}%\nGuns destroyed   {down} of {guns}")
        }
        (_, (down, guns)) => format!("Guns destroyed   {down} of {guns}"),
    };
    format!("Time   {}:{:02}\nArmor left   {armor:.0}%\n{rest}", seconds / 60, seconds % 60)
}

/// Puts a mark on everything that the goal is about. What is out of sight has its mark at the edge of the screen.
fn mark(
    sim: Res<Sim>,
    shown: Res<Shown>,
    camera: Single<(&Camera, &Transform, &Projection), (With<ChaseCamera>, Without<Mark>)>,
    mut marks: Query<(&Mark, &mut UiTransform, &mut Visibility, &Children)>,
    mut texts: Query<&mut Text>,
) {
    let Some(mission) = sim.world.mission.as_ref() else { return };
    let mut goals: Vec<Vec3> = Vec::new();
    if mission.outcome.is_none() {
        match mission.kind.goals().get(mission.goal).map(|goal| goal.objective) {
            // Through a ship, that is through one opening after another.
            Some(Objective::Reach(z)) => goals.push(match sim.world.next_door().or(sim.world.next_opening()) {
                Some(at) => vec3(at) + Vec3::Y * 9.0,
                None => Vec3::new(0.0, 60.0, z as f32),
            }),
            Some(Objective::Upwind(z)) => goals.push(Vec3::new(0.0, 40.0, z as f32)),
            Some(Objective::Take(_)) => goals.extend(sim.world.great_cannon().map(vec3)),
            // The sight is there.
            Some(Objective::Destroy(_)) if sim.world.has_great_shot() && sim.world.lined_up() => {}
            Some(Objective::Destroy(kind)) => {
                let left = mission.fixtures.iter().filter(|fixture| fixture.kind == kind && fixture.standing());
                goals.extend(left.map(|fixture| vec3(fixture.muzzle())));
                // Where some of them are enough, the nearest are.
                let me = shown.player().position;
                goals.sort_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
                goals.truncate(mission.left().map_or(MARKS, |(_, left)| left));
            }
            // Where it is open.
            Some(Objective::Enter | Objective::GetClear) => {
                let inside = mission.kind.goals()[mission.goal].objective == Objective::GetClear;
                goals.extend(sim.world.giant.iter().map(|giant| vec3(giant.openings()[usize::from(inside)])));
            }
            // The siege guns, for as long as there are any.
            Some(Objective::Hold) => {
                let there = |fixture: &&Fixture| fixture.kind == FixtureKind::Breaker && fixture.standing() && !fixture.shut;
                goals.extend(mission.fixtures.iter().filter(there).map(|fixture| vec3(fixture.muzzle())));
            }
            Some(Objective::Board) => goals.push(deck(DECKS[0], shown.player().position)),
            Some(Objective::Climb(height)) => goals.push(deck(height, shown.player().position)),
            Some(Objective::Sever(..)) => goals.extend(halyard::marks(&sim.world, shown.player().position)),
            // They are locked on already.
            Some(Objective::Beat(_) | Objective::Choose) | None => {}
        }
    }
    let (camera, view, projection) = *camera;
    let (Some(size), Projection::Perspective(lens)) = (camera.logical_viewport_size(), projection) else { return };
    for (Mark(index), mut place, mut visibility, children) in &mut marks {
        let Some(goal) = goals.get(*index) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let at = on_edge(view, *goal, (lens.fov / 2.0).tan(), size);
        place.translation = Val2::px(at.x, at.y);
        // How far the line to reach is stands at the top already.
        let far = if sim.world.way_to_go().is_some() { String::new() } else { distance(goal.distance(shown.player().position)) };
        if let Some(mut text) = children.get(1).and_then(|text| texts.get_mut(*text).ok()) {
            text.set_if_neq(Text(far));
        }
    }
}

/// Where to get onto a deck of the rocket at this height: the nearest side of it.
fn deck(height: i32, from: Vec3) -> Vec3 {
    from.with_y(0.0).normalize_or(Vec3::Z) * 118.0 + Vec3::Y * (height as f32 + 9.0)
}

/// Where on the screen a place is, or the nearest to that along its edge.
pub fn on_edge(view: &Transform, place: Vec3, slope: f32, size: Vec2) -> Vec2 {
    let way = view.rotation.inverse() * (place - view.translation);
    let half = size / 2.0;
    let ahead = -way.z;
    let mut off = Vec2::new(way.x, -way.y) / (ahead.abs().max(0.01) * slope) * half.y;
    let room = half - EDGE;
    if ahead <= 0.0 {
        // Behind is out at the side, whatever its height.
        off = Vec2::new(if way.x < 0.0 { -1.0 } else { 1.0 } * size.x, off.y);
    }
    let over = (off.abs() / room).max_element();
    half + if over > 1.0 { off / over } else { off }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_is_where_its_goal_is_seen_or_at_the_edge() {
        let (view, size) = (Transform::default(), Vec2::new(1_600.0, 900.0));
        let at = |place: Vec3| on_edge(&view, place, 0.5, size);
        assert_eq!(at(Vec3::new(0.0, 0.0, -100.0)), size / 2.0);
        assert!(at(Vec3::new(10.0, 10.0, -100.0)).distance(Vec2::new(890.0, 360.0)) < 0.1);
        for (place, side) in [(Vec3::new(-900.0, 0.0, -10.0), EDGE), (Vec3::new(3.0, 0.0, 100.0), size.x - EDGE)] {
            assert!((at(place).x - side).abs() < 0.1, "{place}");
        }
    }

    #[test]
    fn distances_read_well() {
        assert_eq!([distance(11_490.0), distance(640.4)], ["11.5 km", "640 m"]);
    }
}
