//! Perigee: how high the ship still is, which of its engines can be hit, the way through it, what the camera shows by
//! itself, and the great shot at its end.

mod around;

use super::{GOLD, LOST, Now, PALE, Piece, SHOWN, Said, Show, WON, across, clock, goals, on_edge, show, words};
use crate::Draw;
use crate::bindings::Act;
use crate::camera::ChaseCamera;
use crate::cinema::{Frame, Plays, Scenery, Shot, smooth};
use crate::descent::BREAKS_UP;
use crate::radio::{self, call, script::perigee as lines};
use crate::sim::{Sim, vec3};
use crate::sound::Wish;
use bevy::prelude::*;
use mech_art::places::gravamen::LEVEL;
use mech_sim::{Breath, FixtureKind, NEAR_ENOUGH, Objective, Outcome, Slot, TICKS_PER_SECOND, World};
use std::f32::consts::PI;

/// Seconds from a great shot that hit to the words about it, which is worth a longer look.
const AFTER_GREAT_SHOT: f32 = 8.0;

pub(super) const SHOW: Show = Show {
    par: 150,
    state: height,
    shot,
    fills: |world| world.has_great_shot().then(|| world.mission.as_ref().map_or(0.0, |mission| mission.shot.charge.to_num())),
    marks: |now, me| {
        let world = &now.sim.world;
        match now.objective() {
            // Through a ship, that is through one opening after another.
            Some(Objective::Reach(_)) if let Some(at) = world.next_opening() => vec![vec3(at) + Vec3::Y * 9.0],
            // The one that is open, or both.
            Some(Objective::Destroy(FixtureKind::Drive)) => {
                let all: Vec<_> = engines(world).collect();
                let open = |breath: &Breath| *breath != Breath::Burns;
                let any = all.iter().any(|(_, breath)| open(breath));
                all.into_iter().filter(|(_, breath)| !any || open(breath)).map(|(at, _)| at).collect()
            }
            Some(Objective::Take(_)) => world.great_cannon().map(vec3).into_iter().collect(),
            // The sight is there.
            Some(Objective::Destroy(_)) if world.has_great_shot() && world.lined_up() => Vec::new(),
            _ => goals(now, me),
        }
    },
    warns: engine,
    moment,
    background: around::scenes,
    ends: |sim| {
        let won = sim.world.mission.as_ref().is_some_and(|mission| mission.outcome == Some(Outcome::Won));
        won.then_some(AFTER_GREAT_SHOT)
    },
    radio: &[
        call(|now| now.at(0, 0.0), lines::BEGINS),
        call(|now| now.at(1, 0.0), lines::DRIVES),
        call(|now| now.at(2, 4.6), lines::HALL),
        call(|now| now.rival(1.0), lines::VOLANS_COMES),
        call(|now| now.rival(0.8), lines::VOLANS_HURT),
        call(|now| now.beaten, lines::VOLANS_LEAVES).waits(15.0),
        call(|now| now.at(4, 11.0), lines::BREAKS_UP),
        call(|now| now.at(5, 0.5), lines::TURN_ROUND),
        call(|now| now.won(4.0), lines::WON).waits(15.0),
    ],
    music,
    ..SHOWN
};

/// It is loud as it begins, and as the ship comes apart. When the two are face to face nobody breathes.
fn music(now: &radio::Scene) -> Wish {
    let (wish, since) = (Wish::NONE, now.goes_on());
    match now.mission.goal {
        _ if now.is_won().is_some() => wish,
        // Until the camera is back with whoever flies.
        0 if since < 5.6 => wish.most(1.0).strikes(5.4 - since),
        BREAKS_UP => wish.least(2.9).strikes(-since),
        3 => wish,
        5 if since < 3.5 => wish.most(0.2).strikes(3.4 - since),
        5 => wish.least(2.9),
        _ => wish.least(2.0),
    }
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

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (gather, sight).in_set(Draw::Hud));
}

/// Puts what only this mission has on the screen, under all the rest.
pub(super) fn build(all: &mut ChildSpawnerCommands) {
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

/// The main engines that still stand: where to hit them, and how they are doing.
fn engines(world: &World) -> impl Iterator<Item = (Vec3, Breath)> {
    let drives = world.fixtures().iter().filter(|fixture| fixture.kind == FixtureKind::Drive);
    drives.enumerate().filter_map(|(index, drive)| Some((vec3(drive.muzzle()), world.breath(index)?)))
}

/// When to shoot at an engine.
fn engine(now: &Now) -> Said {
    if !matches!(now.objective(), Some(Objective::Destroy(FixtureKind::Drive))) || now.mission.outcome.is_some() {
        return default();
    }
    let all: Vec<Breath> = engines(&now.sim.world).map(|(_, breath)| breath).collect();
    if all.contains(&Breath::Open) {
        ("OPEN   hit it now".into(), GOLD)
    } else if all.iter().any(|breath| matches!(breath, Breath::Kindles(_))) {
        ("about to burn again".into(), LOST)
    } else {
        ("shut while it burns".into(), PALE)
    }
}

/// What the camera shows of it by itself.
fn moment(world: &World) -> Option<Shot> {
    let mission = world.mission.as_ref().filter(|mission| mission.outcome.is_none())?;
    let since = world.tick - mission.since;
    let me = &world.mechs[0];
    if since > 20 || !me.alive() {
        return None;
    }
    let from = vec3(me.position) + Vec3::Y * MIDDLE;
    match mission.goal {
        0 if world.tick < 20 => {
            let view = move |_: &Scenery, since: f32| comes_in(from, since);
            Some(Shot { name: "the fall", lasts: 6.0, blends: [0.0, 1.4], plays: Plays::HandsOff, view: Box::new(view) })
        }
        BREAKS_UP => {
            let view = move |_: &Scenery, since: f32| tears_open(from, since);
            Some(Shot { name: "it tears open", lasts: 4.6, blends: [0.0, 0.9], plays: Plays::HandsOff, view: Box::new(view) })
        }
        _ if world.has_great_shot() => {
            let heart = vec3(world.fixtures().iter().find(|fixture| fixture.kind == FixtureKind::Heart)?.muzzle());
            let view = move |scenery: &Scenery, since: f32| {
                let me = scenery.shown.player().position + Vec3::Y * MIDDLE;
                fills_the_sky(me, heart, since)
            };
            Some(Shot { name: "face to face", lasts: 5.4, blends: [0.35, 1.2], plays: Plays::HandsOff, view: Box::new(view) })
        }
        _ => None,
    }
}

/// How high the middle of a mech is over its feet.
const MIDDLE: f32 = 9.0;

/// All of the ship from high up on its side, and down along it to its engines and to whoever is about to fly in there.
fn comes_in(me: Vec3, since: f32) -> Frame {
    let down = smooth(since / 5.0);
    let eye = Vec3::new(3_600.0, LEVEL + 1_500.0, 3_600.0).lerp(me + Vec3::new(46.0, 12.0, 74.0), down);
    let at = Vec3::new(0.0, LEVEL - 400.0, -600.0).lerp(Vec3::new(0.0, LEVEL + 60.0, 5_600.0), smooth(since / 3.4));
    Frame { eye, at, lens: 58.0 - 8.0 * down, shakes: 0.1 + 0.15 * down }
}

/// From inside the hall, back at the stern: the second engine goes, a whole side of the ship is torn off, and blasts run
/// along the walls toward the eye.
fn tears_open(me: Vec3, since: f32) -> Frame {
    let along = smooth(since / 4.6);
    let eye = Vec3::new(-78.0, LEVEL - 120.0 + 60.0 * along, 4_075.0);
    let at = Vec3::new(150.0 * along, LEVEL - 40.0, 5_000.0).lerp(me, 0.2);
    Frame { eye, at, lens: 72.0, shakes: 0.4 + 0.45 * along }
}

/// Round the mech, until it stands small in front of the ship's head, which is all else there is to see. `heart` is the
/// middle of that.
fn fills_the_sky(me: Vec3, heart: Vec3, since: f32) -> Frame {
    let round = smooth(since / 3.4);
    let away = (me - heart).normalize_or(Vec3::NEG_Z);
    let turn = Quat::from_rotation_y(PI * 0.8 * (1.0 - round));
    // Far off and through a long lens, so that what is behind it looks as large as it is.
    let eye = me + turn * away * (44.0 + 56.0 * round) - Vec3::Y * 9.0 * round;
    // It only leaves the mech for what is behind that once the two are in one line.
    let at = me.lerp(me - away * 700.0, round.powi(5));
    Frame { eye, at, lens: 58.0 - 20.0 * round, shakes: 0.12 + 0.2 * round }
}

fn height(now: &Now) -> Said {
    let Some(fall) = now.mission.fall else { return default() };
    let (height, left) = (fall.height().to_num::<f32>(), fall.left.div_ceil(TICKS_PER_SECOND as u32));
    // The first goal can't take that long, so there the time would only mislead.
    let counts = now.mission.goal > 0;
    let time = if counts { format!("   impact in {}", clock(left)) } else { String::new() };
    (format!("{height:.0} km up{time}"), if counts && left <= 30 { LOST } else { PALE })
}

/// What this is called on the keys or the pad that the player holds.
pub(super) fn key(now: &Now, act: Act, pad: &'static str) -> &'static str {
    if now.controls.on_pad { pad } else { now.bindings.label(act).unwrap_or("?") }
}

/// What to do with the great shot.
fn shot(now: &Now) -> Said {
    let (sim, mission) = (now.sim, now.mission);
    if !sim.world.has_great_shot() {
        return default();
    }
    let shot = &mission.shot;
    let ready = shot.charge >= 1 && shot.sure > 0 && shot.burning == 0;
    let color = if ready { Color::WHITE } else { GOLD };
    let (fire, burn) = (key(now, Act::RightHand, "RT"), key(now, Act::Afterburner, "right bumper"));
    let said = if shot.burning > 0 {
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
    };
    (said, color)
}

/// The bar of the great shot.
fn gather(
    sim: Res<Sim>,
    mut whole: Single<&mut Visibility, With<Gathers>>,
    mut bar: Single<(&mut Node, &mut BackgroundColor), With<Bar>>,
) {
    let fills = sim.world.mission.as_ref().and_then(|mission| (show(mission.kind).fills)(&sim.world));
    whole.set_if_neq(if fills.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some(charge) = fills else { return };
    let (node, color) = &mut *bar;
    let width = percent(charge * 100.0);
    if node.width != width {
        node.width = width;
    }
    color.set_if_neq(BackgroundColor(if charge >= 1.0 { Color::WHITE } else { WON }));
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
