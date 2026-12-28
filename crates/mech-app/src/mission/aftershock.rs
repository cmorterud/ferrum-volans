//! Aftershock: how far the fortress still is from the city, when to jump and when to hide, and the way into it.

use super::{LOST, PALE, SHOWN, Show, goals, rival};
use crate::background::{Drive, Scene, When};
use crate::ostinato;
use crate::radio::{self, call, script::aftershock as lines};
use crate::sim::{Sim, vec3};
use crate::sound::Wish;
use bevy::prelude::*;
use mech_art::background::{Burns, Group, Lights, Path, Traffic, War, models};
use mech_sim::{Gait, MawPhase, Objective, PropKind, TICKS_PER_SECOND, World};

/// How many towers to hide behind have a mark.
const SHELTERS: usize = 2;

pub(super) const SHOW: Show = Show {
    par: 200,
    state: |now| {
        let (said, soon) = ostinato::says(&now.sim.world);
        (said, if soon { LOST } else { PALE })
    },
    // What stands on the deck of a fortress when that heaves is thrown off, and whoever guards it reels.
    cries: |world| {
        let hides = matches!(gun(world), Some(MawPhase::Opens(_) | MawPhase::Warns(_)));
        let hides = hides.then_some("GET BEHIND A TOWER");
        let strikes = ostinato::guard_reels(world).then_some("STRIKE NOW");
        ostinato::jump_now(world).then_some("JUMP").or(strikes).or(hides)
    },
    bar: rival,
    marks: |now, me| {
        // Where it is open.
        let opening = match now.objective() {
            Some(Objective::Enter) => 0,
            Some(Objective::GetClear) => 1,
            // Its joints are shut as long as its gun is out.
            Some(Objective::Destroy(_)) if gun(&now.sim.world).is_some() => return shelters(&now.sim.world, me),
            _ => return goals(now, me),
        };
        now.sim.world.giant.iter().map(|giant| vec3(giant.openings()[opening])).collect()
    },
    moment: ostinato::shot,
    ends: |sim| {
        let (won, lost) = ostinato::ENDS;
        sim.world.giant_goes().map(|_| if sim.player().alive() { won } else { lost })
    },
    background: scenes,
    radio: &[
        call(|now| now.at(0, 0.0), lines::BEGINS),
        call(|now| now.left(0, 2), lines::FIRST_LEG),
        // The first time that its gun comes out.
        call(|now| now.at(0, 0.0) && gun(now.world).is_some(), lines::IT_TURNS),
        call(|now| now.left(0, 1), lines::LAST_LEG),
        call(|now| now.at(1, 0.0), lines::ON_TOP),
        call(|now| now.at(2, 0.0), lines::THE_HATCH),
        call(|now| now.at(3, 0.0), lines::PATIENCE_BEATEN),
        call(|now| now.at(4, 0.0), lines::FURNACE),
        call(|now| now.at(5, 0.0), lines::GET_OUT),
        call(|now| now.won(4.0), lines::WON).waits(20.0),
    ],
    music,
    ..SHOWN
};

/// It walks to it, and each of its legs that goes down goes down with it.
fn music(now: &radio::Scene) -> Wish {
    /// The tick that it puts down the first of its feet in. Nobody can keep it from that.
    const FIRST_FOOT: u32 = 258;
    let (wish, world) = (Wish::NONE, now.world);
    let Some(giant) = world.giant.as_ref() else { return wish };
    if now.mission.outcome.is_some() {
        let ticks = world.giant_goes().map(|(_, ticks, _)| ticks as f32 / TICKS_PER_SECOND as f32);
        return ticks.map_or(wish, |ticks| wish.strikes(ostinato::BREAKS - ticks));
    }
    // With the last of its legs the hull goes, which is there first.
    let after = if giant.gait == Gait::Walks { ostinato::LIES_AFTER } else { ostinato::HULL_LIES_AFTER };
    let broke = giant.spars.iter().filter_map(|spar| spar.broke).max();
    let wish = wish.strikes_at(world, broke.map(|broke| broke + after));
    match now.mission.goal {
        0 if world.tick <= FIRST_FOOT => wish.least(0.6).most(1.0).strikes_at(world, Some(FIRST_FOOT)),
        1 => wish.least(1.6),
        // Down into it, where it is dark.
        3 => wish.most(1.0),
        4 => wish.least(1.6),
        5 => wish.least(3.0),
        _ => wish,
    }
}

/// What its main gun is doing, while it does something.
fn gun(world: &World) -> Option<MawPhase> {
    world.giant.as_ref().map(|giant| &giant.maw).filter(|maw| maw.is_out()).map(|maw| maw.phase)
}

/// The nearest towers that still stand.
fn shelters(world: &World, me: Vec3) -> Vec<Vec3> {
    let towers =
        world.arena.props().iter().zip(&world.props).filter(|(prop, state)| prop.kind == PropKind::Tower && !state.broken);
    let mut towers: Vec<Vec3> = towers.map(|(prop, _)| vec3(prop.solid.middle())).collect();
    towers.sort_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
    towers.truncate(SHELTERS);
    towers
}

/// The town runs for the city and beyond it, the army shells what comes, and it is plain where that has been already.
fn scenes() -> Vec<Scene> {
    /// How far to each side of the way of the fortress the roads out of the town are, beyond the last houses.
    const ROAD: f32 = 610.0;
    // One lane of a road along the town, that goes round the city on its own side. The other way is toward the fight.
    let road = |side: f32, lane: f32, back: bool| {
        let mut through = vec![
            Vec3::new(side * (ROAD + lane), 0.0, -2_500.0),
            Vec3::new(side * (ROAD + lane), 0.0, -900.0),
            Vec3::new(side * (ROAD + lane), 0.0, 500.0),
            Vec3::new(side * (ROAD + 230.0 + lane), 0.0, 1_300.0),
            Vec3::new(side * (ROAD + 560.0 + lane), 0.0, 2_300.0),
            Vec3::new(side * (ROAD + 900.0 + lane), 0.0, 3_600.0),
        ];
        if back {
            through.reverse();
        }
        Path::new(through)
    };
    let drives = |model: fn() -> models::Shape, path: Path, speed: f32, gap: f32, size: f32| Traffic {
        model,
        path,
        speed,
        gap,
        spread: Vec3::new(2.0, 0.0, gap * 0.3),
        size: [size, size * 1.25],
        ..default()
    };
    let mut flight = Vec::new();
    let mut lamps = Vec::new();
    for side in [-1.0, 1.0] {
        flight.push(drives(models::truck, road(side, 0.0, false), 31.0, 74.0, 1.8));
        flight.push(drives(models::bus, road(side, 14.0, false), 38.0, 96.0, 1.8));
        flight.push(drives(models::car, road(side, 27.0, false), 47.0, 48.0, 2.2));
        // Against all of them, to where it is.
        flight.push(drives(models::siren_car, road(side, 44.0, true), 58.0, 520.0, 2.2));
        lamps.extend(Lights::row(
            Vec3::new(side * (ROAD - 12.0), 13.0, -2_400.0),
            Vec3::new(side * (ROAD - 12.0), 13.0, 700.0),
            45,
        ));
    }
    let lamps = Lights { at: lamps, color: Vec3::new(3.0, 2.2, 1.2), wide: 9.0, ..default() };
    // The army comes up beside the roads.
    let column = |side: f32| drives(models::tank, road(side, 78.0, true), 13.0, 60.0, 2.2);
    let marches = |side: f32| Traffic {
        model: models::mech,
        path: Path::new([Vec3::new(side * 1_250.0, 0.0, 2_580.0), Vec3::new(side * 900.0, 0.0, -400.0)]),
        speed: 14.0,
        gap: 130.0,
        spread: Vec3::new(45.0, 0.0, 30.0),
        size: [1.0, 1.2],
        ..default()
    };
    let army = vec![column(-1.0), column(1.0), marches(-1.0), marches(1.0)];
    // Its guns stand in front of the city, on both sides, and hit the fortress high over whoever fights on it. As seen from
    // the middle of its deck: they are so far off that nobody sees them move with it.
    let guns = |side: f32| War {
        sides: [
            (Vec3::new(side * 1_700.0, -120.0, 1_900.0), Vec3::new(420.0, 20.0, 300.0)),
            (Vec3::new(side * 90.0, 450.0, 0.0), Vec3::new(90.0, 110.0, 200.0)),
        ],
        bursts: 20,
        speed: 620.0,
        climb: 260.0,
        wide: 6.0,
        blasts: 18,
        blast: 135.0,
        ..default()
    };
    // Everybody who can leaves the city by air.
    let lifts = |side: f32, model: fn() -> models::Shape, size: f32, gap: f32| Traffic {
        model,
        path: Path::new([
            Vec3::new(side * 500.0, 60.0, 2_900.0),
            Vec3::new(side * 620.0, 420.0, 3_100.0),
            Vec3::new(side * 1_500.0, 1_100.0, 3_900.0),
            Vec3::new(side * 4_200.0, 2_300.0, 5_800.0),
        ]),
        speed: 105.0,
        gap,
        spread: Vec3::new(60.0, 30.0, gap * 0.2),
        size: [size, size * 1.3],
        ..default()
    };
    let bombers = |x: f32, start: f32| Traffic {
        model: models::bomber,
        path: Path::new([
            Vec3::new(x + 900.0, 1_250.0, 6_500.0),
            Vec3::new(x, 1_120.0, 0.0),
            Vec3::new(x - 700.0, 1_400.0, -7_500.0),
        ]),
        speed: 210.0,
        gap: 3_600.0 + start,
        train: (4, 95.0),
        spread: Vec3::new(110.0, 40.0, 300.0),
        size: [2.0, 2.0],
        ..default()
    };
    let rounds = Traffic {
        model: models::copter,
        path: Path::circle(Vec3::new(0.0, 540.0, 2_050.0), 640.0),
        speed: 62.0,
        count: 7,
        gap: 560.0,
        spread: Vec3::new(60.0, 50.0, 160.0),
        size: [1.8, 2.2],
        ..default()
    };
    let sky = vec![
        lifts(-1.0, models::shuttle, 1.8, 760.0),
        lifts(1.0, models::shuttle, 1.8, 900.0),
        lifts(1.0, models::lifeboat, 2.4, 1_500.0),
        bombers(-500.0, 0.0),
        bombers(620.0, 700.0),
        rounds,
    ];
    // Where it has come from, all along the horizon behind it.
    let front = War {
        sides: [
            (Vec3::new(-3_400.0, 30.0, -6_200.0), Vec3::new(1_900.0, 20.0, 500.0)),
            (Vec3::new(3_000.0, 30.0, -6_600.0), Vec3::new(1_900.0, 20.0, 500.0)),
        ],
        bursts: 26,
        speed: 900.0,
        climb: 420.0,
        wide: 11.0,
        blasts: 16,
        blast: 210.0,
        glare: 1_300.0,
        smokes: 18,
        smoke: 2_300.0,
        ..default()
    };
    // And what it has walked over burns on.
    let burning = Lights {
        at: Lights::strewn(Vec3::new(-700.0, 6.0, -4_600.0), Vec3::new(700.0, 10.0, -2_700.0), 60, 9),
        color: Vec3::new(3.0, 1.3, 0.4),
        wide: 46.0,
        burns: Burns::Flickers,
        ..default()
    };
    vec![
        Scene::new(When::Always, Group { traffic: flight, lights: vec![lamps], ..default() }).nearby(),
        Scene::new(When::Always, Group { traffic: army, ..default() }).nearby(),
        Scene::new(When::If(stands), Group { wars: vec![guns(-1.0), guns(1.0)], ..default() }).driven(with_it),
        Scene::new(When::Always, Group { traffic: sky, ..default() }).nearby(),
        Scene::new(When::Always, Group { wars: vec![front], lights: vec![burning], ..default() }),
    ]
}

/// Whether the fortress is still there to shoot at.
fn stands(sim: &Sim) -> bool {
    sim.world.giant.as_ref().is_some_and(|giant| giant.stands())
}

/// The army aims at the fortress wherever that is, and has less to throw at it the longer this goes on.
fn with_it(sim: &Sim, _: f32) -> Drive {
    let at = sim.world.giant.as_ref().map_or(Vec3::ZERO, |giant| vec3(giant.frame.at));
    let goal = sim.world.mission.as_ref().map_or(0, |mission| mission.goal);
    Drive { at: Transform::from_translation(at), full: if goal == 0 { 1.0 } else { 0.6 } }
}
