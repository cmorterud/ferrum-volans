//! Freefall: how far down it still is, how many of them are awake, and how much the rival can take before they leave.

use super::{Bar, GOLD, LOST, Now, PALE, SHOWN, Said, Show, goals};
use crate::background::{Scene, When};
use crate::bindings::Act;
use crate::freefall;
use crate::radio::{self, call, script::freefall as lines};
use crate::sound::Wish;
use bevy::prelude::*;
use mech_art::background::{Group, Path, Traffic, models};
use mech_sim::{FLIES, Objective, TICKS_PER_SECOND, World};

/// Seconds into the mission until which it says how a shell is steered.
const TEACHES: i32 = 17;

pub(super) const SHOW: Show = Show {
    par: 200,
    left,
    state,
    warns: teaches,
    bar: patience,
    tally: |now| {
        let troops = now.sim.world.battle.iter().flat_map(|battle| &battle.troops);
        let gone: Vec<bool> = troops.filter(|troop| troop.side == 1).map(|troop| !troop.alive()).collect();
        format!("Mechs wrecked   {} of {}", gone.iter().filter(|gone| **gone).count(), gone.len())
    },
    marks: |now, me| match now.objective() {
        Some(Objective::Wreck(_)) => freefall::marks(&now.sim.world, me),
        _ => goals(now, me),
    },
    background: scenes,
    radio: &[
        call(|now| now.at(0, 0.6), lines::FALLING),
        call(|now| now.at(0, 14.0), lines::FLAK).waits(12.0),
        call(|now| now.at(2, 0.0), lines::DOWN),
        call(|now| now.world.drop().is_some_and(|drop| drop.alarm.is_some()), lines::ALARM).waits(14.0),
        call(|now| now.at(3, 0.5), lines::CARRIER).waits(8.0),
        call(|now| now.rival(1.0), lines::MARROW_LANDS),
        call(|now| now.rival(0.5), lines::MARROW_TURNS),
        call(|now| now.beaten, lines::MARROW_LEAVES).waits(15.0),
        call(|now| now.won(2.0), lines::WON).waits(20.0),
    ],
    moment: freefall::shot,
    ends: |sim| freefall::ends(&sim.world),
    music,
    ..SHOWN
};

/// The fall begins with a blow and the garrison sleeps in silence. It is over for both at once when somebody wakes.
fn music(now: &radio::Scene) -> Wish {
    /// Seconds until whoever falls has the shell in their own hands.
    const DROPS: f32 = 5.4;
    let (wish, since) = (Wish::NONE, now.goes_on());
    let Some(drop) = now.world.drop().filter(|_| now.is_won().is_none()) else { return wish };
    match now.mission.goal {
        0 if since < DROPS => wish.most(0.6).strikes(DROPS - since),
        0 => wish.least(2.0),
        1 => wish.least(2.4).strikes_at(now.world, drop.struck),
        2 | 3 if drop.alarm.is_none() => wish.least(0.6).most(1.0).strikes_at(now.world, drop.struck),
        2 | 3 => wish.least(2.0).strikes_at(now.world, drop.alarm),
        _ => {
            // Marrow leaves long before they are beaten, and their song wants to be heard until then.
            let tires = patience(now.world).is_some_and(|bar| bar.left < 0.5);
            let wish = if tires { wish.least(2.4) } else { wish };
            wish.strikes_at(now.world, drop.lifts.map(|lifts| lifts + FLIES))
        }
    }
}

/// How much the rival's armor can still lose before they have seen enough, once they are there.
fn patience(world: &World) -> Option<Bar> {
    let Objective::Beat(until) = world.mission.as_ref()?.goal()?.objective else { return None };
    let rival = world.mechs.get(1).filter(|rival| rival.alive())?;
    let share = rival.armor.to_num::<f32>() / world.tuning_of(1).armor_max.to_num::<f32>();
    let until = until as f32 / 100.0;
    Some(Bar { left: ((share - until) / (1.0 - until)).clamp(0.0, 1.0), whose: "", color: LOST, parted: false })
}

/// How far it is, and of what how many are left: a bare number says neither that parked mechs count nor that a carrier has engines.
fn left(now: &Now) -> Said {
    match (now.sim.world.parked_left(), now.mission.left()) {
        (Some((_, left)), _) => (format!("{left} more to wreck"), PALE),
        (_, Some((_, 1))) => ("1 more engine to shoot out".into(), PALE),
        (_, Some((_, left))) => (format!("{left} more engines to shoot out"), PALE),
        _ => super::left(now),
    }
}

/// What the rings are and what the keys do in the shell, since nothing of it is as in a fight. It stands below the order, as large
/// as a warning: for whoever has just begun to play this is the first thing they have to do by themselves.
fn teaches(now: &Now) -> Said {
    let world = &now.sim.world;
    if now.sim.stage.has_the_screen() || !world.in_the_shell() || world.tick > (TEACHES * TICKS_PER_SECOND) as u32 {
        return default();
    }
    let names = now.controls.names(now.bindings);
    let keys = format!("{}   steer        {}   jerk it aside", names.moves(), names.key(Act::Dash));
    (format!("Stay out of the rings        {keys}"), PALE)
}

/// How high it still is once the shell can be left, and later how many are awake.
fn state(now: &Now) -> Said {
    let world = &now.sim.world;
    let names = now.controls.names(now.bindings);
    if world.can_break_out() {
        let height = world.mechs[0].position.y.to_num::<f32>();
        return (format!("{height:.0} m        {}   break out", names.key(Act::Jump)), GOLD);
    }
    let awake = freefall::awake(world);
    (if awake > 0 { format!("{awake} awake") } else { default() }, if awake > 5 { GOLD } else { PALE })
}

/// What goes on in the sky over the plain. The war on the ground, the flak and the shells are in `freefall.rs`, as they
/// move with the fall.
fn scenes() -> Vec<Scene> {
    // Other garrisons try to get their carriers away as well.
    let flees = |from: Vec3, to: Vec3, size: f32| Traffic {
        model: models::freighter,
        path: Path::new([
            from,
            from.lerp(to, 0.3) + Vec3::Y * 110.0,
            from.lerp(to, 0.65) + Vec3::Y * 420.0,
            to + Vec3::Y * 1_100.0,
        ]),
        speed: 75.0,
        count: 1,
        once: true,
        size: [size; 2],
        ..default()
    };
    let carriers = vec![
        flees(Vec3::new(-2_600.0, 20.0, -2_300.0), Vec3::new(-600.0, 0.0, -4_200.0), 2.2),
        flees(Vec3::new(2_100.0, 20.0, -2_900.0), Vec3::new(4_400.0, 0.0, -3_600.0), 2.0),
        flees(Vec3::new(2_700.0, 20.0, 900.0), Vec3::new(3_600.0, 0.0, -2_400.0), 2.0),
    ];
    // Small ones hunt each other over the snow.
    let hunt = |middle: Vec3, wide: f32| Traffic {
        model: models::fighter,
        path: Path {
            round: true,
            ..Path::new([
                middle + Vec3::new(-wide, 60.0, -300.0),
                middle + Vec3::new(-0.2 * wide, 330.0, -560.0),
                middle + Vec3::new(wide, 160.0, -200.0),
                middle + Vec3::new(0.3 * wide, 0.0, 420.0),
            ])
        },
        speed: 240.0,
        gap: 520.0,
        spread: Vec3::new(60.0, 40.0, 160.0),
        size: [2.0, 2.8],
        ..default()
    };
    let fighters = vec![hunt(Vec3::new(-500.0, 480.0, -2_300.0), 1_100.0), hunt(Vec3::new(2_500.0, 420.0, -300.0), 700.0)];
    vec![
        Scene::new(When::From(2), Group { traffic: fighters, ..default() }),
        Scene::new(When::From(3), Group { traffic: carriers, ..default() }),
    ]
}
