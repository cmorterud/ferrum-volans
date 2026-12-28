//! Umbra: when the cannon fires, whether anything is in its way, and then the ships that the player turns it on.

use super::perigee::key;
use super::{GOLD, LOST, Now, PALE, SHOWN, Said, Show, WON, clock, on_edge, rival};
use crate::Draw;
use crate::background::{Scene, When};
use crate::bindings::Act;
use crate::camera::ChaseCamera;
use crate::radio::{self, call, script::umbra as lines};
use crate::sim::{Sim, vec3};
use crate::sound::Wish;
use crate::umbra;
use bevy::prelude::*;
use mech_art::background::{Burns, Group, Lights, Path, Traffic, War, models};
use mech_sim::{BREECH, GnomonPhase, MUZZLE, Objective, Outcome, SHIPS, TICKS_PER_SECOND, UMBRA_LEVEL, World};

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
    background: scenes,
    par: 200,
    radio: &[
        call(|now| now.at(0, 0.0), lines::BEGINS),
        call(|now| now.at(0, 9.0), lines::FIRST_SHOT),
        call(|now| now.at(1, 3.0), lines::CROSSFIRE),
        call(|now| now.rival(1.0), lines::ODILE_COMES),
        call(|now| now.rival(0.5), lines::ODILE_HURT),
        call(|now| now.beaten, lines::ODILE_BEATEN),
        call(|now| now.at(3, 4.0), lines::BARREL).waits(12.0),
        call(|now| now.at(4, 2.0), lines::THE_SEAT),
        call(|now| now.won(3.0), lines::WON).waits(15.0),
    ],
    music,
    ..SHOWN
};

/// The cannon is heard coming the first time that it fires, and once more by whoever is in its barrel. In between it fires
/// too often for that. Then it is the player's own.
fn music(now: &radio::Scene) -> Wish {
    /// Seconds in the barrel within which it fires once. By the next time whoever is quick is out of there.
    const ONCE: f32 = 14.0;
    let (wish, world) = (Wish::NONE, now.world);
    let Some(gnomon) = world.gnomon().filter(|_| now.is_won().is_none()) else { return wish };
    let fires = gnomon.fires_in(&world.tuning).map(i64::from);
    let first = fires.filter(|left| now.goes_on() + *left as f32 / TICKS_PER_SECOND as f32 <= ONCE);
    let burns = umbra::burns(world).map(|(since, _)| -i64::from(since));
    match now.mission.goal {
        0 if gnomon.shots == 0 => wish.most(1.0).strikes_in(fires),
        0 | 1 => wish.least(2.0),
        3 => wish.least(2.6).strikes_in(first),
        // Alone in the dark behind it, with five ships ahead.
        4 => wish.most(1.0),
        5 if burns.is_none() => wish.most(1.0),
        5 => wish.least(3.0).strikes_in(burns),
        _ => wish,
    }
}

/// Two fleets fight over what is left of a third. Everybody down here is too small for them, until the end.
fn scenes() -> Vec<Scene> {
    let ship = |model: fn() -> models::Shape, at: Vec3, facing: Vec3, size: f32| Traffic {
        model,
        path: Path::new([at, at + facing.normalize() * 1_500.0]),
        speed: 6.0,
        count: 1,
        size: [size; 2],
        ..default()
    };
    let (ours, theirs) = (Vec3::new(-4_500.0, 2_300.0, -3_300.0), Vec3::new(3_300.0, 2_900.0, -5_600.0));
    let line = |middle: Vec3, facing: Vec3| {
        vec![
            ship(models::battleship, middle, facing, 1.7),
            ship(models::cruiser, middle + Vec3::new(500.0, 420.0, 900.0), facing, 1.7),
            ship(models::cruiser, middle + Vec3::new(-700.0, -260.0, -800.0), facing, 1.7),
            ship(models::frigate, middle + Vec3::new(300.0, -420.0, 1_600.0), facing, 1.9),
            ship(models::frigate, middle + Vec3::new(-200.0, 560.0, -1_500.0), facing, 1.9),
        ]
    };
    let mut fleets = line(ours, Vec3::new(0.8, 0.0, -1.0));
    fleets.extend(line(theirs, Vec3::new(-0.7, 0.0, 1.0)));
    let side = |middle: Vec3| (middle, Vec3::new(750.0, 420.0, 1_500.0));
    let war = War {
        sides: [side(ours), side(theirs)],
        bursts: 48,
        speed: 1_700.0,
        wide: 17.0,
        beams: 4,
        blasts: 12,
        blast: 260.0,
        ..default()
    };
    // The next of the dead, too far out for anybody to hide behind. They turn as they go.
    let drifts = |at: Vec3, way: Vec3, size: f32| Traffic {
        model: models::wreck,
        path: Path::new([at, at + way]),
        speed: 5.0,
        count: 1,
        size: [size; 2],
        roll: 0.035,
        ..default()
    };
    let dead = vec![
        drifts(Vec3::new(-5_900.0, 1_500.0, 1_200.0), Vec3::new(300.0, 160.0, -1_900.0), 3.0),
        drifts(Vec3::new(5_700.0, 300.0, -900.0), Vec3::new(-100.0, 260.0, 2_000.0), 3.4),
        drifts(Vec3::new(-1_900.0, 2_150.0, -6_300.0), Vec3::new(1_700.0, 100.0, -300.0), 2.6),
        drifts(Vec3::new(2_600.0, 100.0, -6_100.0), Vec3::new(-1_500.0, 260.0, 200.0), 2.8),
    ];
    // Somebody takes them apart by lamplight, war or no war.
    let camp = |middle: Vec3, count: usize, seed: u32| {
        let half = Vec3::new(260.0, 90.0, 380.0);
        Lights::strewn(middle - half, middle + half, count, seed)
    };
    let [west, east] = [Vec3::new(-5_700.0, 700.0, 300.0), Vec3::new(5_650.0, 1_250.0, 700.0)];
    let lamps = |burns: Burns, count: usize, seed: u32| Lights {
        at: [camp(west, count, seed), camp(east, count, seed + 1)].concat(),
        wide: 17.0,
        burns,
        ..default()
    };
    let torches = Lights { color: Vec3::new(1.5, 2.0, 2.6), ..lamps(Burns::Flickers, 5, 31) };
    let tugs = Traffic {
        model: models::tug,
        path: Path {
            round: true,
            ..Path::new([west, west + Vec3::new(-500.0, 260.0, -900.0), west + Vec3::new(-900.0, 60.0, 300.0)])
        },
        speed: 45.0,
        gap: 700.0,
        size: [3.0, 4.0],
        ..default()
    };
    let lights = vec![lamps(Burns::Steady, 26, 11), lamps(Burns::Flashes(2.4, 0.2), 5, 23), torches];
    let over = |sim: &Sim| !sim.world.mission.as_ref().is_some_and(|mission| mission.outcome == Some(Outcome::Won));
    vec![
        Scene::new(When::Always, Group { traffic: fleets, ..default() }),
        // Once their flagship is gone they have had enough.
        Scene::new(When::If(over), Group { wars: vec![war], ..default() }),
        Scene::new(When::Always, Group { traffic: [dead, vec![tugs]].concat(), lights, ..default() }),
    ]
}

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
