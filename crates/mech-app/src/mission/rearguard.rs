//! Rearguard: how much of the cable is left, when it answers, and what to break to let it in.

use super::{Bar, GOLD, LOST, Now, PALE, SHOWN, Said, Show, WON, guns, left};
use crate::background::{Drive, Scene, When};
use crate::radio::{self, call, script::rearguard as lines};
use crate::rearguard;
use crate::sim::Sim;
use crate::sim::vec3;
use crate::sound::Wish;
use bevy::prelude::*;
use mech_art::background::{Burns, Ends, Group, Lights, Path, Traffic, Up, War, models};
use mech_sim::{Ace, Fixture, FixtureKind, Objective, StandPart, TICKS_PER_SECOND, World};

pub(super) const SHOW: Show = Show {
    left: how,
    state: tide,
    par: 230,
    bar: |world| {
        let left = cable(world)?;
        Some(Bar { left, whose: "THE CABLE", color: if left > 0.35 { WON } else { LOST }, parted: false })
    },
    tally: |now| format!("Cable   {:.0}%\n{}", cable(&now.sim.world).unwrap_or(0.0) * 100.0, guns(now)),
    marks,
    moment: rearguard::shot,
    ends: rearguard::ends,
    is_outside: rearguard::is_outside,
    background: scenes,
    radio: &[
        call(|now| now.at(0, 0.4), lines::BEGINS),
        call(|now| now.at(1, 0.0), lines::SURGE),
        call(|now| now.at(2, 5.0), lines::FIRST_POINT_LOST),
        call(|now| now.at(3, 1.0), lines::TOWER),
        call(|now| now.at(4, 2.3), lines::LOSING),
        call(|now| now.at(4, 6.5), lines::MARSHAL_COMES).waits(6.0),
        call(|now| now.rival(1.0) && now.at(5, 3.0), lines::ONE_ARM).waits(12.0),
        call(|now| now.gets_away(Ace::Marshal), lines::MARSHAL_BEATEN).waits(12.0),
        call(|now| now.at(6, 0.0), lines::LAST_LIFT),
        // On the way up, and before the words about how it went.
        call(|now| now.won(1.0), lines::WON).waits(6.0),
        call(|now| now.won(9.6), lines::THE_LIFT).waits(6.0),
    ],
    music,
    ..SHOWN
};

/// Two armies run at each other, and each thing that comes for the cable goes down with a blow. When there is nobody else
/// it is as good as silent, until somebody falls out of the sky.
fn music(now: &radio::Scene) -> Wish {
    let (wish, world) = (Wish::NONE, now.world);
    let Some(stand) = world.last_stand() else { return wish };
    if let Some(since) = now.is_won() {
        return wish.strikes(rearguard::CUTS[1] - since);
    }
    let since = (world.tick - stand.since) as f32 / TICKS_PER_SECOND as f32;
    match stand.part {
        StandPart::Charge if since < MEET => wish.least(0.6).most(1.0).strikes(MEET - since),
        StandPart::Charge => wish.least(2.4).strikes(MEET - since),
        StandPart::Tide => {
            let next = world.arena.surge.map(|surge| i64::from(surge.next(world.tick)) - i64::from(world.tick));
            wish.least(1.8).strikes_in(next.filter(|left| *left < 60 * i64::from(TICKS_PER_SECOND)))
        }
        StandPart::Crawlers => {
            let blown = stand.crawlers.iter().filter_map(|crawler| crawler.blown).max();
            wish.least(2.0).strikes_at(world, blown)
        }
        StandPart::Guns => {
            let falls = world.ruins.toppling.iter().map(|falls| i64::from(falls.left)).min();
            wish.least(2.0).strikes_in(falls)
        }
        // Whoever leads them brings their own march, but it never gets to the song: the next one is Marrow's.
        StandPart::Line if world.aces().any(|rival| rival.arrives == 0) => wish.least(1.4).most(2.0),
        StandPart::Line => wish.least(0.6).most(1.0),
        StandPart::Friend => {
            let comes = world.arrivals().iter().find(|arrival| arrival.unit == rearguard::FRIEND);
            let wish = if stand.landed.is_none() { wish.most(0.6) } else { wish.least(2.8) };
            wish.strikes_at(world, comes.map(|comes| comes.began + u32::from(comes.takes))).strikes_at(world, stand.landed)
        }
        StandPart::Lift => wish.most(1.0),
    }
}

/// Seconds until the two armies are among each other.
const MEET: f32 = 6.2;

/// What it is all for, and what comes for it: people leave by the cable, boats bring more of them, and the front burns
/// on the horizon and comes nearer with every part of it.
fn scenes() -> Vec<Scene> {
    // Full ones go up on all sides but the player's own.
    let lifts = [Vec3::X, Vec3::NEG_X, Vec3::NEG_Z].map(|side| Traffic {
        model: models::lift,
        path: Path::new([side * 34.0 + Vec3::Y * 640.0, side * 34.0 + Vec3::Y * 9_000.0]).up(Up::Upright(side)),
        speed: 110.0,
        gap: 780.0,
        spread: Vec3::new(0.0, 0.0, 200.0),
        size: [2.2, 2.2],
        ..default()
    });
    // From both shores of the bay to the quay behind the foot, close together.
    let boats = [-1.0, 1.0].map(|side| Traffic {
        model: models::boat,
        path: Path::new([
            Vec3::new(5_200.0 * side, 0.0, 1_900.0),
            Vec3::new(2_300.0 * side, 0.0, 2_500.0),
            Vec3::new(700.0 * side, 0.0, 1_900.0),
            Vec3::new(260.0 * side, 0.0, 1_470.0),
        ]),
        speed: 30.0,
        gap: 330.0,
        spread: Vec3::new(60.0, 0.0, 120.0),
        size: [2.6, 3.6],
        ..default()
    });
    let away = Traffic {
        model: models::shuttle,
        path: Path::new([
            Vec3::new(120.0, 760.0, 120.0),
            Vec3::new(-1_400.0, 1_000.0, -900.0),
            Vec3::new(-2_600.0, 2_000.0, -4_000.0),
            Vec3::new(-1_800.0, 5_000.0, -9_000.0),
        ]),
        speed: 190.0,
        gap: 1_100.0,
        spread: Vec3::new(60.0, 40.0, 200.0),
        size: [2.2, 2.8],
        ..default()
    };
    // Where all of it is once they are through. Until then it is further off, see `nears`.
    let line = |x: f32, wide: f32| (Vec3::new(x, 30.0, 0.0), Vec3::new(wide, 24.0, 420.0));
    let front = War {
        sides: [line(-1_900.0, 1_300.0), line(1_900.0, 1_300.0)],
        bursts: 60,
        speed: 760.0,
        climb: 260.0,
        wide: 17.0,
        beams: 4,
        blasts: 22,
        blast: 270.0,
        glare: 5_200.0,
        smokes: 30,
        smoke: 2_000.0,
    };
    let fires = Lights {
        at: Lights::strewn(Vec3::new(-3_900.0, 6.0, -500.0), Vec3::new(3_900.0, 26.0, 300.0), 170, 5),
        color: Vec3::new(4.6, 1.7, 0.4),
        wide: 95.0,
        burns: Burns::Flickers,
        ..default()
    };
    // Those who haven't got here yet, many times as many as the ones who have.
    let columns = [-1_150.0, -420.0, 380.0, 1_120.0].map(|x: f32| Traffic {
        model: models::mech,
        path: Path::new([Vec3::new(x * 2.4, 0.0, -5_200.0), Vec3::new(x * 1.1, 0.0, -1_700.0)]),
        speed: 34.0,
        gap: 95.0,
        spread: Vec3::new(150.0, 0.0, 40.0),
        size: [2.0, 2.9],
        ..default()
    });
    let ships = Traffic {
        model: models::warship,
        path: Path::new([Vec3::new(6_500.0, 0.0, -3_900.0), Vec3::new(0.0, 0.0, -3_300.0), Vec3::new(-6_500.0, 0.0, -4_400.0)]),
        speed: 16.0,
        gap: 1_700.0,
        spread: Vec3::new(0.0, 0.0, 300.0),
        size: [1.7, 2.1],
        ..default()
    };
    vec![
        // None of them comes close by when the player goes up there.
        Scene::new(When::If(under_way), Group { traffic: lifts.into(), ends: Ends::Vanishes, ..default() }),
        Scene::new(When::Always, Group { traffic: boats.into_iter().chain([away]).collect(), ..default() }),
        Scene::new(When::Always, Group { wars: vec![front], lights: vec![fires], ..default() }).driven(nears),
        Scene::new(When::Between(1, 7), Group { traffic: columns.into_iter().chain([ships]).collect(), ..default() }),
    ]
}

fn under_way(sim: &Sim) -> bool {
    sim.world.mission.as_ref().is_some_and(|mission| mission.outcome.is_none())
}

/// How far off the front is, by how much of it is behind the player.
fn nears(sim: &Sim, part: f32) -> Drive {
    const PARTS: f32 = 6.0;
    const FAR: f32 = -5_000.0;
    const NEAR: f32 = -2_100.0;
    let Some(mission) = &sim.world.mission else { return Drive::default() };
    // It takes its time to get there, and is never seen to jump.
    let since = (sim.world.tick - mission.since) as f32 + part;
    let into = (since / (12.0 * TICKS_PER_SECOND as f32)).min(1.0);
    let gone = ((mission.goal as f32 - 1.0 + into) / PARTS).clamp(0.0, 1.0);
    Drive { at: Transform::from_xyz(0.0, 0.0, FAR + (NEAR - FAR) * gone), full: 0.5 + 0.5 * gone }
}

/// How much is left of it, from 0 to 1.
fn cable(world: &World) -> Option<f32> {
    world.last_stand().map(|stand| stand.cable.to_num::<f32>() / 100.0)
}

fn part(now: &Now) -> Option<StandPart> {
    match now.objective()? {
        Objective::Stand(part) => Some(part),
        _ => None,
    }
}

/// How to do it, in as few words as it takes.
fn how(now: &Now) -> Said {
    let world = &now.sim.world;
    let Some(stand) = world.last_stand() else { return left(now) };
    let standing = |kind| world.fixtures().iter().filter(|fixture| fixture.kind == kind && fixture.standing()).count();
    let said = match part(now) {
        Some(StandPart::Charge) => "stay in the front row".into(),
        Some(StandPart::Tide) => "the cable will do the rest".into(),
        Some(StandPart::Crawlers) => {
            let left = stand.crawlers.iter().filter(|crawler| crawler.blown.is_none()).count();
            format!("{left} left   without its mast the surge gets in")
        }
        Some(StandPart::Guns) => {
            format!("{} left   shoot what holds up the thing over it", standing(FixtureKind::Breaker))
        }
        Some(StandPart::Line) => "there is nobody else".into(),
        Some(StandPart::Friend) if stand.landed.is_none() => String::new(),
        Some(StandPart::Friend) => {
            let left = world.mechs[2..].iter().filter(|mech| mech.alive()).count();
            format!("{left} left")
        }
        _ => return left(now),
    };
    (said, PALE)
}

/// When the cable earths itself next.
fn tide(now: &Now) -> Said {
    let world = &now.sim.world;
    let Some(surge) = world.arena.surge.filter(|_| now.mission.outcome.is_none()) else { return default() };
    let next = surge.next(world.tick);
    // One that is so far off isn't meant to come.
    if next > world.tick + 60 * TICKS_PER_SECOND as u32 {
        return default();
    }
    let left = next.saturating_sub(world.tick).div_ceil(TICKS_PER_SECOND as u32);
    (format!("surge in {left}"), if left <= 5 { GOLD } else { PALE })
}

fn marks(now: &Now, _: Vec3) -> Vec<Vec3> {
    let world = &now.sim.world;
    let there = |fixture: &&Fixture| fixture.standing() && !fixture.shut;
    let of = |kind| world.fixtures().iter().filter(there).filter(move |fixture| fixture.kind == kind);
    match part(now) {
        Some(StandPart::Crawlers) => of(FixtureKind::Mast).map(|mast| vec3(mast.muzzle())).collect(),
        // What holds it up, and the breech for as long as that is open.
        Some(StandPart::Guns) => {
            of(FixtureKind::Stay).chain(of(FixtureKind::Breaker)).map(|fixture| vec3(fixture.muzzle())).collect()
        }
        Some(StandPart::Lift) => world.last_stand().map(|stand| vec3(stand.lift) + Vec3::Y * 12.0).into_iter().collect(),
        _ => Vec::new(),
    }
}
