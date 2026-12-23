//! The fortress that walks, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{EventKind, Input, Loadout, MissionKind, Pilot, Tuning, World};

fn aftershock() -> World {
    let mech = Loadout::default();
    World::for_mission(MissionKind::Aftershock, Tuning::default(), mech, mech)
}

#[test]
#[ignore = "prints"]
fn trace() {
    let mut world = aftershock();
    let mut pilot = Pilot::new(1);
    let start = std::time::Instant::now();
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 400 {
        let input = pilot.think(&world);
        world.step(&[input, Input::default()]);
        let giant = world.giant.as_ref().unwrap();
        for event in &world.events {
            if !matches!(
                event.kind,
                EventKind::Launched { .. }
                    | EventKind::Burst { .. }
                    | EventKind::BeamCharging
                    | EventKind::BeamFired
                    | EventKind::Footfall { .. }
                    | EventKind::SparLifts { .. }
                    | EventKind::Landed { .. }
                    | EventKind::Jumped
                    | EventKind::NearMiss { .. }
                    | EventKind::PropBroken { .. }
                    | EventKind::PropHit { .. }
            ) && (event.mech == 0 || !matches!(event.kind, EventKind::Hit { .. } | EventKind::Blasted { .. }))
            {
                println!("{:7.2} {} {:?}", world.tick as f32 / 60.0, event.mech, event.kind);
            }
        }
        if world.tick % 120 == 0 {
            let mech = &world.mechs[0];
            let own = giant.frame.own(mech.position);
            println!(
                "{:7.2} goal {} armor {} energy {} at {:.0} {:.0} {:.0} own {:.0} {:.0} {:.0} rides {} | {:?} z {:.0} y {:.1} v {:.1} left {:?}",
                world.tick as f32 / 60.0,
                world.mission.as_ref().unwrap().goal,
                mech.armor.to_num::<i32>(),
                mech.energy.to_num::<i32>(),
                mech.position.x,
                mech.position.y,
                mech.position.z,
                own.x,
                own.y,
                own.z,
                giant.carries(0),
                giant.gait,
                giant.frame.at.z,
                giant.frame.at.y,
                giant.speed,
                world.mission.as_ref().unwrap().left()
            );
        }
    }
    println!("{:?} after {} in {:?}", world.mission.as_ref().unwrap().outcome, world.tick / 60, start.elapsed());
}
