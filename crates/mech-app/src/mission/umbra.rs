//! Umbra: when the cannon fires, whether anything is in its way, and then the ships that the player turns it on.

use super::perigee::key;
use super::{GOLD, LOST, Now, PALE, SHOWN, Said, Show, WON, clock, on_edge, rival};
use crate::Draw;
use crate::bindings::Act;
use crate::camera::ChaseCamera;
use crate::sim::{Sim, vec3};
use crate::umbra;
use bevy::prelude::*;
use mech_sim::{BREECH, GnomonPhase, MUZZLE, Objective, SHIPS, TICKS_PER_SECOND, UMBRA_LEVEL, World};

/// How many ticks before a shot it says so in large letters, if nothing is in its way.
const LATE: u32 = 150;
/// How many places to hide are marked.
const PLACES: usize = 3;

pub(super) const SHOW: Show = Show {
    state,
    warns: |now| match umbra::covered(&now.sim.world) {
        Some(true) => ("IN SHADOW".into(), WON),
        _ => default(),
    },
    cries: |world| {
        let soon = world.gnomon()?.fires_in(&world.tuning)? <= LATE;
        (soon && umbra::covered(world) == Some(false)).then_some("TAKE COVER")
    },
    shot,
    fills: |world| Some(world.gnomon()?.seat.filter(|seat| seat.burning == 0 && seat.cut[0].is_none())?.charge.to_num()),
    bar: rival,
    tally: |now| {
        let seat = now.sim.world.gnomon().and_then(|gnomon| gnomon.seat);
        let cut = seat.map_or(0, |seat| seat.cut.iter().flatten().count());
        format!("Ships cut in two   {cut} of {}", SHIPS.len())
    },
    marks,
    moment: umbra::moment,
    ends: umbra::ends,
    ..SHOWN
};

/// Where the beam goes that the player steers.
#[derive(Component)]
struct Sight;

/// How wide that is, in pixels.
const WIDE: f32 = 46.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, sight.in_set(Draw::Hud));
}

pub(super) fn build(all: &mut ChildSpawnerCommands) {
    let node = Node {
        position_type: PositionType::Absolute,
        width: px(WIDE),
        height: px(WIDE),
        border: UiRect::all(px(3)),
        border_radius: BorderRadius::MAX,
        ..default()
    };
    let dot = Node {
        position_type: PositionType::Absolute,
        width: px(4),
        height: px(4),
        left: px(WIDE / 2.0 - 5.0),
        top: px(WIDE / 2.0 - 5.0),
        ..default()
    };
    let dot = (dot, BackgroundColor(Color::WHITE));
    all.spawn((Sight, node, BorderColor::all(GOLD), Visibility::Hidden, children![dot]));
}

/// When it fires, or when the ships do.
fn state(now: &Now) -> Said {
    let world = &now.sim.world;
    let Some(gnomon) = world.gnomon() else { return default() };
    let whole = |ticks: u32| ticks.div_ceil(TICKS_PER_SECOND as u32);
    if let Some(seat) = &gnomon.seat {
        if seat.burning > 0 || seat.cut[0].is_some() {
            return default();
        }
        let left = whole(seat.left);
        return (format!("they fire in {}", clock(left)), if left <= 10 { LOST } else { PALE });
    }
    let Some(left) = gnomon.fires_in(&world.tuning).map(whole) else { return default() };
    let color = if gnomon.phase == GnomonPhase::Gathers { LOST } else { PALE };
    (format!("it fires in {}", clock(left)), color)
}

/// What to do at the cannon.
fn shot(now: &Now) -> Said {
    let world = &now.sim.world;
    let Some(seat) = world.gnomon().and_then(|gnomon| gnomon.seat) else { return default() };
    let fire = key(now, Act::RightHand, "RT");
    match () {
        () if seat.burning > 0 || seat.cut[0].is_some() => default(),
        () if seat.charge < 1 => (format!("hold {fire}, and point it at the flagship"), GOLD),
        () => (format!("LET GO OF {fire}, and drag it across them"), Color::WHITE),
    }
}

fn marks(now: &Now, me: Vec3) -> Vec<Vec3> {
    let world = &now.sim.world;
    let axis = |z: i32| Vec3::new(0.0, UMBRA_LEVEL as f32, z as f32);
    let Some(gnomon) = world.gnomon() else { return Vec::new() };
    let hides = gnomon.phase == GnomonPhase::Gathers && umbra::covered(world) == Some(false);
    match now.objective() {
        // Where to go right now comes before where to go.
        Some(Objective::Reach(_) | Objective::Beat(_)) if hides => shelters(world, me),
        Some(Objective::Reach(z)) => vec![axis(z)],
        Some(Objective::Bore) => vec![axis(if me.z > MUZZLE as f32 { MUZZLE } else { BREECH - 150 })],
        Some(Objective::Seat) => vec![vec3(mech_sim::SEAT) + Vec3::Y * 12.0],
        Some(Objective::Fire) => {
            let seat = gnomon.seat.unwrap_or_default();
            let left = (0..SHIPS.len()).filter(|ship| seat.cut[*ship].is_none());
            left.filter_map(|ship| gnomon.ship_at(ship, world.tick)).map(vec3).collect()
        }
        _ => Vec::new(),
    }
}

/// The places to hide that are nearest.
fn shelters(world: &World, me: Vec3) -> Vec<Vec3> {
    let Some(gnomon) = world.gnomon() else { return Vec::new() };
    let mut all: Vec<Vec3> = gnomon.shelters().map(|(_, at)| vec3(at)).collect();
    all.sort_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
    all.truncate(PLACES);
    all
}

/// The ring stands where the beam goes, which is a little behind where the player looks.
fn sight(
    sim: Res<Sim>,
    camera: Single<(&Camera, &Transform, &Projection), With<ChaseCamera>>,
    ring: Single<(&mut Node, &mut BorderColor, &mut Visibility), With<Sight>>,
) {
    let (mut node, mut border, mut visibility) = ring.into_inner();
    let (camera, view, projection) = *camera;
    let running = sim.world.mission.as_ref().is_some_and(|mission| mission.outcome.is_none());
    let seat = sim.world.gnomon().and_then(|gnomon| gnomon.seat).filter(|_| running);
    let (Some(seat), Some(size), Projection::Perspective(lens)) = (seat, camera.logical_viewport_size(), projection) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    let at = on_edge(view, umbra::points_at(vec3(seat.way)), (lens.fov / 2.0).tan(), size) - WIDE / 2.0;
    let to = Node { left: px(at.x), top: px(at.y), ..node.clone() };
    node.set_if_neq(to);
    let full = seat.charge >= 1 || seat.burning > 0;
    border.set_if_neq(BorderColor::all(if full { Color::WHITE } else { GOLD }));
}
