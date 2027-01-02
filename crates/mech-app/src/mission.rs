//! What the screen shows of a mission: what to do, how far it is, where it stands, and how it ended. What only one of
//! them shows is in a file of its own, as a [`Show`], and nothing here asks which of them it is.

mod aftershock;
mod blowout;
mod breakaway;
mod flashover;
mod freefall;
mod landfall;
mod last_light;
mod liftoff;
mod perigee;
mod rearguard;
mod slackwater;
mod umbra;
mod whiteout;

use crate::Draw;
use crate::aces::billing;
use crate::background::Scene;
use crate::bindings::{Act, Bindings};
use crate::camera::ChaseCamera;
use crate::cinema::Shot;
use crate::controls::Controls;
use crate::hands::Hands;
use crate::hud::{self, loud, small};
use crate::letters::BONE;
use crate::radio::{self, Call};
use crate::sim::{PLAYER, Shown, Sim, vec3};
use crate::sound::Wish;
use bevy::prelude::*;
use bevy::ui::UiTransform;
use mech_sim::{Mission, MissionKind, Objective, Outcome, TICKS_PER_SECOND, World};

const PALE: Color = BONE;
const GOLD: Color = Color::srgb(1.0, 0.78, 0.36);
const WON: Color = Color::srgb(0.42, 0.82, 1.0);
const LOST: Color = Color::srgb(1.0, 0.33, 0.22);

/// Seconds that a new order stands large on the screen.
const NEW: f32 = 3.4;
/// Seconds from the end of it to the words about that, so that what ended it can be seen.
const AFTER: f32 = 1.8;
/// Marks on what has to be destroyed. No goal has more.
const MARKS: usize = 6;
/// How near the edge of the screen a mark goes, in pixels.
pub const EDGE: f32 = 46.0;

/// What a line on the screen says, and in which color.
type Said = (String, Color);

/// All that the screen shows of one mission and not of every other.
struct Show {
    /// Seconds that a good flight takes. Whoever wins within them was fast.
    par: u32,
    /// How far it is or how many are left, under the order.
    left: fn(&Now) -> Said,
    /// How the place itself is doing: how high it is, how long it lasts.
    state: fn(&Now) -> Said,
    /// What is about to happen to the player, under all that.
    warns: fn(&Now) -> Said,
    /// What to do this very moment. It stands where every other word of that kind does: see [`crate::words`].
    cries: fn(&World) -> Option<&'static str>,
    /// What to do with the great shot.
    shot: fn(&Now) -> Said,
    /// How full that is, from 0 to 1, for whoever has it.
    fills: fn(&World) -> Option<f32>,
    /// Whose armor has a bar at the top.
    bar: fn(&World) -> Option<Bar>,
    /// What it says at the end, after the time and the player's armor.
    tally: fn(&Now) -> String,
    /// Where to put marks, for a player who is here.
    marks: fn(&Now, Vec3) -> Vec<Vec3>,
    /// What the camera shows by itself from now on, if this is when it begins.
    moment: fn(&World) -> Option<Shot>,
    /// Seconds from the end of it to the words about that, if there is more to see than usual.
    ends: fn(&Sim) -> Option<f32>,
    /// Whether how it ends is seen from far off, by nobody.
    is_outside: fn(&Sim) -> bool,
    /// What is said over the radio, and when.
    radio: &'static [Call],
    /// What it asks of the music.
    music: fn(&radio::Scene) -> Wish,
    /// What goes on far from the fight, and from which goal until which.
    background: fn() -> Vec<Scene>,
}

/// What it shows unless it says otherwise.
const SHOWN: Show = Show {
    par: 150,
    left,
    state: |_| default(),
    warns: |_| default(),
    cries: |_| None,
    shot: |_| default(),
    fills: |_| None,
    bar: |_| None,
    tally: |now| match now.sim.world.duel_with() {
        Some((rival, left)) => {
            let who = now.sim.world.rival(rival).map_or("Rival", |rival| billing(rival.ace).name);
            format!("{who}'s armor   {:.0}%", left.to_num::<f32>() * 100.0)
        }
        None => guns(now),
    },
    marks: goals,
    moment: |_| None,
    ends: |_| None,
    is_outside: |_| false,
    radio: &[],
    music: |_| Wish::NONE,
    background: Vec::new,
};

fn show(kind: MissionKind) -> &'static Show {
    match kind {
        MissionKind::Landfall => &landfall::SHOW,
        MissionKind::Perigee => &perigee::SHOW,
        MissionKind::Flashover => &flashover::SHOW,
        MissionKind::Blowout => &blowout::SHOW,
        MissionKind::Liftoff => &liftoff::SHOW,
        MissionKind::Aftershock => &aftershock::SHOW,
        MissionKind::Breakaway => &breakaway::SHOW,
        MissionKind::Rearguard => &rearguard::SHOW,
        MissionKind::Umbra => &umbra::SHOW,
        MissionKind::Freefall => &freefall::SHOW,
        MissionKind::LastLight => &last_light::SHOW,
        MissionKind::Whiteout => &whiteout::SHOW,
        MissionKind::Slackwater => &slackwater::SHOW,
    }
}

/// What goes on far from the fight in this mission.
pub fn background(kind: MissionKind) -> Vec<Scene> {
    (show(kind).background)()
}

/// The one that a mission has the camera show now, if it has one.
pub fn moment(world: &World) -> Option<Shot> {
    (show(world.mission.as_ref()?.kind).moment)(world)
}

/// All that is said over the radio in one.
pub fn calls(kind: MissionKind) -> &'static [Call] {
    show(kind).radio
}

/// What a mission asks of the music now.
pub fn music(now: &radio::Scene) -> Wish {
    (show(now.mission.kind).music)(now)
}

/// What a mission says to do this very moment, if it does.
pub fn cries(world: &World) -> Option<&'static str> {
    let mission = world.mission.as_ref().filter(|mission| mission.outcome.is_none())?;
    (show(mission.kind).cries)(world)
}

/// Seconds that a good flight takes. These are guesses, at half as long again as the scripted pilot's middle win takes:
/// nobody has flown against them yet.
pub fn par(kind: MissionKind) -> u32 {
    show(kind).par
}

/// What there is to go by.
struct Now<'a> {
    sim: &'a Sim,
    mission: &'a Mission,
    controls: &'a Controls,
    bindings: &'a Bindings,
    /// The order is still large on the screen.
    fresh: bool,
}

impl Now<'_> {
    fn objective(&self) -> Option<Objective> {
        self.mission.goal().map(|goal| goal.objective)
    }
}

/// A bar at the top.
struct Bar {
    /// How full it is, from 0 to 1.
    left: f32,
    /// What stands over it.
    whose: &'static str,
    color: Color,
    /// Whether it has a line at every quarter.
    parted: bool,
}

/// The one parent of all of this. All that is said while it goes on stands in one column at the top, where nothing can lie over
/// anything else.
#[derive(Component)]
pub struct Readouts;

#[derive(Component, Clone, Copy, PartialEq)]
enum Piece {
    /// The order when it is new, and from then on.
    Fresh,
    Order,
    /// How far it is or how many are left.
    Left,
    /// How the place itself is doing.
    State,
    /// What is about to happen to the player.
    Warns,
    /// What to do with the great shot.
    Shot,
    Verdict,
    Tally,
    /// What to do about it.
    Next,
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
    app.add_plugins((perigee::plugin, umbra::plugin))
        .add_systems(Startup, build)
        .add_systems(PreUpdate, again.after(bevy::input::InputSystems))
        .add_systems(Update, (tell, weigh, mark).in_set(Draw::Hud));
}

/// A column in the middle, from this far down.
fn across(top: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        top,
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(4),
        ..default()
    }
}

fn words(piece: Piece, size: f32, color: Color) -> impl Bundle {
    (piece, Text::default(), small(size), TextColor(color))
}

/// The same in the stencil.
fn called(piece: Piece, size: f32, color: Color) -> impl Bundle {
    (piece, Text::default(), loud(size), TextColor(color))
}

fn build(mut commands: Commands) {
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    commands.spawn((Readouts, whole.clone(), Visibility::Hidden)).with_children(|all| {
        all.spawn(across(px(hud::TOP))).with_children(|column| {
            column.spawn(called(Piece::Fresh, 46.0, GOLD));
            column.spawn(words(Piece::Order, 21.0, GOLD));
            let track = Node { width: px(520), height: px(9), padding: UiRect::all(px(1)), display: Display::None, ..default() };
            column.spawn((Whose, Text::default(), small(14.0), TextColor(PALE)));
            column.spawn((Foe, track, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)))).with_children(|track| {
                let bar = Node { width: percent(100), height: percent(100), ..default() };
                track.spawn((FoeBar, bar, BackgroundColor(LOST)));
                // Where they fall back to the next hall.
                for part in [25, 50, 75] {
                    let node = Node { position_type: PositionType::Absolute, left: percent(part), top: px(0), ..default() };
                    track.spawn((Part, Node { width: px(2), height: px(9), ..node }, BackgroundColor(Color::BLACK)));
                }
            });
            // Both on one line, or whichever of them there is.
            column.spawn(Node { column_gap: px(26), ..default() }).with_children(|line| {
                line.spawn(words(Piece::Left, 17.0, PALE));
                line.spawn(words(Piece::State, 17.0, PALE));
            });
            column.spawn(words(Piece::Warns, 24.0, GOLD));
        });
        perigee::build(all);
        umbra::build(all);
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
        all.spawn((End, middle, dark, Visibility::Hidden, children![called(Piece::Verdict, 76.0, WON), tally, next]));
    });
}

/// Seconds since it ended.
fn ended(sim: &Sim, mission: &Mission) -> Option<f32> {
    mission.outcome.map(|_| (sim.world.tick - mission.ended) as f32 / TICKS_PER_SECOND as f32)
}

/// Whether it ended long enough ago for the words about it.
fn is_over(sim: &Sim, mission: &Mission) -> bool {
    let after = (show(mission.kind).ends)(sim).unwrap_or(AFTER);
    ended(sim, mission).is_some_and(|since| since > after)
}

/// Whether how it ends is seen from far off, by nobody.
pub fn is_outside(sim: &Sim) -> bool {
    sim.world.mission.as_ref().is_some_and(|mission| (show(mission.kind).is_outside)(sim))
}

/// The same as a run condition.
pub fn outside(sim: Res<Sim>) -> bool {
    is_outside(&sim)
}

/// Whether the words about how it ended are up.
pub fn told(sim: &Sim) -> bool {
    sim.world.mission.as_ref().is_some_and(|mission| is_over(sim, mission))
}

/// Once it is over: on to the page about a win, or from the last goal, or all of it once more.
pub fn again(hands: Hands, mut sim: ResMut<Sim>, mut controls: ResMut<Controls>) {
    let over = sim.world.mission.as_ref().is_some_and(|mission| is_over(&sim, mission));
    if !over || !controls.playing || !hands.tapped(&[KeyCode::Space, KeyCode::Enter], &[GamepadButton::South]) {
        return;
    }
    if sim.world.mission.as_ref().is_some_and(|mission| mission.outcome == Some(Outcome::Won)) {
        controls.end = true;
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

/// Minutes and seconds.
fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn tell(
    sim: Res<Sim>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    mut all: Single<&mut Visibility, (With<Readouts>, Without<End>)>,
    mut end: Single<&mut Visibility, With<End>>,
    mut words: Query<(&Piece, &mut Text, &mut TextColor, &mut Node)>,
    mut since: Local<(usize, u32)>,
) {
    let mission = sim.world.mission.as_ref();
    all.set_if_neq(if mission.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some(mission) = mission else { return };
    let tick = sim.world.tick;
    // While the camera shows something by itself nobody sees it, so it is new once that is over.
    if since.0 != mission.goal || tick < since.1 || sim.stage.has_the_screen() {
        *since = (mission.goal, tick);
    }
    let new = 1.0 - (tick - since.1) as f32 / TICKS_PER_SECOND as f32 / NEW;
    let over = is_over(&sim, mission);
    end.set_if_neq(if over { Visibility::Inherited } else { Visibility::Hidden });
    let order = mission.kind.goals().get(mission.goal).map_or("", |goal| goal.order);
    let running = mission.outcome.is_none();
    let won = mission.outcome == Some(Outcome::Won);
    let show = show(mission.kind);
    let now = Now { sim: &sim, mission, controls: &controls, bindings: &bindings, fresh: new > 0.0 };
    let names = controls.names(&bindings);
    for (piece, mut text, mut color, mut node) in &mut words {
        let (said, shade) = match piece {
            // It goes out over its last third.
            Piece::Fresh if running && now.fresh => (order.into(), GOLD.with_alpha((new * 3.0).min(1.0))),
            Piece::Order if running && !now.fresh => (order.into(), GOLD),
            Piece::Left if running => (show.left)(&now),
            Piece::State if running => (show.state)(&now),
            Piece::Warns if running => (show.warns)(&now),
            Piece::Shot if running => (show.shot)(&now),
            Piece::Verdict if over && won => ("MISSION COMPLETE".into(), WON),
            Piece::Verdict if over => ("MISSION FAILED".into(), LOST),
            Piece::Tally if over => (tally(&now), PALE),
            Piece::Next if over && !won && sim.can_go_on() => {
                let (go, menu) = (names.or("Space", GamepadButton::South), names.pauses());
                // On a gamepad the menu has it.
                let restart = names.label(Act::Restart).map(|key| format!("{key}   from the beginning        "));
                (format!("{go}   go on from the last goal\n{}{menu}   menu", restart.unwrap_or_default()), PALE)
            }
            Piece::Next if over && won => (format!("{}   go on", names.or("Space", GamepadButton::South)), PALE),
            Piece::Next if over => {
                (format!("{}   again        {}   menu", names.or("Space", GamepadButton::South), names.pauses()), PALE)
            }
            _ => default(),
        };
        if !said.is_empty() {
            color.set_if_neq(TextColor(shade));
        }
        // What says nothing takes no room, or the rest would stand to one side.
        let display = if said.is_empty() { Display::None } else { Display::Flex };
        if node.display != display {
            node.display = display;
        }
        text.set_if_neq(Text(said));
    }
}

/// How far it is or how many are left.
fn left(now: &Now) -> Said {
    let world = &now.sim.world;
    let tanks = now.sim.player().tanks.map(|left| format!("   tanks {} s", i32::from(left) / TICKS_PER_SECOND));
    let said = match (world.way_to_go(), now.mission.left()) {
        (Some(way), _) => format!("{} to go{}", distance(way.to_num()), tanks.unwrap_or_default()),
        (_, Some((all, left))) if all > 1 => format!("{left} of {all} left"),
        _ => String::new(),
    };
    (said, PALE)
}

/// The rival's armor, once it is a duel.
fn rival(world: &World) -> Option<Bar> {
    world.duel_with().map(|(_, left)| Bar { left: left.to_num(), whose: "", color: LOST, parted: true })
}

/// Fills the bar at the top, if somebody has one.
fn weigh(
    sim: Res<Sim>,
    mut track: Single<&mut Node, With<Foe>>,
    mut bar: Single<(&mut Node, &mut BackgroundColor), (With<FoeBar>, Without<Foe>)>,
    mut parts: Query<&mut Visibility, With<Part>>,
    mut name: Single<&mut Text, With<Whose>>,
) {
    let running = sim.world.mission.as_ref().filter(|mission| mission.outcome.is_none());
    let Some(now) = running.and_then(|mission| (show(mission.kind).bar)(&sim.world)) else {
        name.set_if_neq(Text::default());
        if track.display != Display::None {
            track.display = Display::None;
        }
        return;
    };
    let (bar, color) = &mut *bar;
    color.set_if_neq(BackgroundColor(now.color));
    let seen = if now.parted { Visibility::Inherited } else { Visibility::Hidden };
    parts.iter_mut().for_each(|mut part| {
        part.set_if_neq(seen);
    });
    name.set_if_neq(Text(now.whose.into()));
    if track.display != Display::Flex {
        track.display = Display::Flex;
    }
    let width = percent(now.left * 100.0);
    if bar.width != width {
        bar.width = width;
    }
}

fn tally(now: &Now) -> String {
    let mech = now.sim.player();
    let armor = mech.armor.to_num::<f32>() / now.sim.world.tuning_of(PLAYER).armor_max.to_num::<f32>() * 100.0;
    let time = clock(now.mission.ended / TICKS_PER_SECOND as u32);
    format!("Time   {time}\nArmor left   {armor:.0}%\n{}", (show(now.mission.kind).tally)(now))
}

fn guns(now: &Now) -> String {
    let (down, guns) = now.mission.guns_down();
    format!("Guns destroyed   {down} of {guns}")
}

/// Where the goal is that every mission may have. The others have their marks where the mission is.
fn goals(now: &Now, me: Vec3) -> Vec<Vec3> {
    match now.objective() {
        Some(Objective::Reach(z)) => vec![Vec3::new(0.0, 60.0, z as f32)],
        Some(Objective::Destroy(kind)) => {
            let left = now.mission.fixtures.iter().filter(|fixture| fixture.kind == kind && fixture.standing());
            let mut goals: Vec<Vec3> = left.map(|fixture| vec3(fixture.muzzle())).collect();
            // Where some of them are enough, the nearest are.
            goals.sort_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
            goals.truncate(now.mission.left().map_or(MARKS, |(_, left)| left));
            goals
        }
        // A rival is locked on already.
        _ => Vec::new(),
    }
}

/// Puts a mark on everything that the goal is about. What is out of sight has its mark at the edge of the screen.
fn mark(
    sim: Res<Sim>,
    shown: Res<Shown>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    camera: Single<(&Camera, &Transform, &Projection), (With<ChaseCamera>, Without<Mark>)>,
    mut marks: Query<(&Mark, &mut UiTransform, &mut Visibility, &Children)>,
    mut texts: Query<&mut Text>,
) {
    let Some(mission) = sim.world.mission.as_ref() else { return };
    let now = Now { sim: &sim, mission, controls: &controls, bindings: &bindings, fresh: false };
    let me = shown.player().position;
    let goals = if mission.outcome.is_none() { (show(mission.kind).marks)(&now, me) } else { Vec::new() };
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
        let far = if sim.world.way_to_go().is_some() { String::new() } else { distance(goal.distance(me)) };
        if let Some(mut text) = children.get(1).and_then(|text| texts.get_mut(*text).ok()) {
            text.set_if_neq(Text(far));
        }
    }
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
