//! What is there at once: the rail gun's slug, lightning, and the fan of beams.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Fp, Input, Loadout, Mech, Slot, Solid, Tuning, Vec3Fp, Weapon, World, fp_int};

/// One with this in its right hand, and another that stands `far` in front of it.
fn facing(id: &str, far: i32, solids: Vec<Solid>) -> World {
    let mut made = Loadout::default();
    made.set(Slot::RightHand, id).unwrap();
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let arena = Arena::new(fp_int(1_000), fp_int(1_000), solids, spawns);
    World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()])
}

/// The first one holds its trigger from `from` until `to` and looks at the other, who does as it is told.
fn fire(world: &mut World, (from, to): (u32, u32), ticks: u32, other: impl Fn(u32) -> Input) -> Vec<(u32, EventKind)> {
    let mut seen = Vec::new();
    for tick in 0..ticks {
        let buttons = if (from..to).contains(&tick) { Buttons::RIGHT_HAND } else { Buttons::default() };
        let gap = world.mechs[1].position - world.mechs[0].position;
        let up = gap.y.to_num::<f64>().atan2(gap.flat().length().to_num());
        let pitch = (up / std::f64::consts::TAU * 65_536.0) as i16;
        let yaw = mech_sim::math::yaw_of(gap.flat());
        world.step(&[Input { yaw, pitch, buttons, ..Input::default() }, other(tick)]);
        seen.extend(world.events.iter().map(|event| (tick, event.kind)));
    }
    seen
}

fn stands(_: u32) -> Input {
    Input { yaw: 0x8000, ..Input::default() }
}

fn first(seen: &[(u32, EventKind)], what: impl Fn(&EventKind) -> bool) -> Option<u32> {
    seen.iter().find(|(_, kind)| what(kind)).map(|(tick, _)| *tick)
}

fn count(seen: &[(u32, EventKind)], what: impl Fn(&EventKind) -> bool) -> usize {
    seen.iter().filter(|(_, kind)| what(kind)).count()
}

fn hurt(world: &World) -> f64 {
    (world.tuning.armor_max - world.mechs[1].armor).to_num()
}

const PIERCED: fn(&EventKind) -> bool = |kind| matches!(kind, EventKind::Pierced { .. });

#[test]
fn a_rail_gun_goes_through_walls_and_whoever_is_behind_them() {
    let wall = |z| Solid { min: Vec3Fp::ints(-40, 0, z - 10), max: Vec3Fp::ints(40, 60, z) };
    let mut world = facing("plumbline", 300, vec![wall(-60), wall(-150)]);
    let seen = fire(&mut world, (60, 200), 200, stands);
    let own = &world.rig(0).weapons[0];
    let charged = first(&seen, PIERCED).expect("it fired") - 60;
    assert_eq!(charged + 1, own.rail_charge.to_num::<f64>() as u32 * 60 + 12, "it charges for 1.2 s");
    assert!((hurt(&world) - own.rail_damage.to_num::<f64>()).abs() < 1.0, "through both: {}", hurt(&world));
    // A hole on the near side of each wall, and one where it went into the ground.
    let holes = count(&seen, |kind| matches!(kind, EventKind::Burst { weapon: Weapon::Rail, .. }));
    assert!((2..=3).contains(&holes), "{holes}");
}

#[test]
fn letting_go_of_a_rail_gun_puts_it_out() {
    let mut world = facing("plumbline", 300, Vec::new());
    let seen = fire(&mut world, (60, 120), 300, stands);
    assert!(first(&seen, |kind| matches!(kind, EventKind::BeamCharging)).is_some());
    assert_eq!((first(&seen, PIERCED), hurt(&world)), (None, 0.0));
    assert!(world.mechs[0].beam.is_none() && world.charge(0).is_none());
}

#[test]
fn whoever_moves_at_the_last_moment_is_off_the_line() {
    let mut world = facing("plumbline", 300, Vec::new());
    // It fires at tick 131, and the line stands still for the last 11.
    let dodge = |tick| Input {
        yaw: 0x8000,
        move_right: if tick >= 121 { 127 } else { 0 },
        buttons: if tick == 121 { Buttons::QUICK_BOOST } else { Buttons::default() },
        ..Input::default()
    };
    let seen = fire(&mut world, (60, 200), 200, dodge);
    assert_eq!(first(&seen, PIERCED), Some(131));
    assert_eq!(hurt(&world), 0.0);
}

#[test]
fn one_with_two_rounds_fires_both_and_then_loads_for_long() {
    let mut world = facing("foregone", 300, Vec::new());
    let seen = fire(&mut world, (60, 900), 900, stands);
    let shots: Vec<u32> = seen.iter().filter(|(_, kind)| PIERCED(kind)).map(|(tick, _)| *tick).collect();
    let own = &world.rig(0).weapons[0];
    let ticks = |seconds: Fp| (seconds.to_num::<f64>() * 60.0).round() as u32;
    assert!(shots.len() >= 3, "{shots:?}");
    let (soon, late) = (shots[1] - shots[0], shots[2] - shots[1]);
    let charge = ticks(own.rail_charge);
    assert!(soon.abs_diff(charge + ticks(own.rail_next)) < 3 && late.abs_diff(charge + ticks(own.rail_reload)) < 3, "{shots:?}");
    assert!(late > soon * 2, "{shots:?}");
}

#[test]
fn a_braced_mech_charges_sooner_and_the_line_stands_still_as_long() {
    let after = |braces: bool| {
        let mut world = facing("foregone", 300, Vec::new());
        let (mut began, mut last, mut still) = (None, Vec3Fp::ZERO, 0);
        for tick in 0..400 {
            let mut buttons = if braces { Buttons::LEFT_HAND } else { Buttons::default() };
            if tick >= 120 {
                buttons = buttons.with(Buttons::RIGHT_HAND);
            }
            // Its target never stops moving.
            let yaw = mech_sim::math::yaw_of((world.mechs[1].position - world.mechs[0].position).flat());
            world.step(&[Input { yaw, buttons, ..Input::default() }, Input { yaw: 0x8000, move_right: 127, ..Input::default() }]);
            if let Some(way) = world.mechs[0].beam {
                began = began.or(Some(tick));
                still = if way == last { still + 1 } else { 0 };
                last = way;
            }
            if world.events.iter().any(|event| PIERCED(&event.kind)) {
                return (tick - began.unwrap(), still, hurt(&world) > 0.0);
            }
        }
        panic!("it never fired")
    };
    let (standing, braced) = (after(false), after(true));
    assert!(braced.0 * 10 < standing.0 * 7, "{standing:?} {braced:?}");
    assert!(standing.1 >= 9 && standing.1 == braced.1, "{standing:?} {braced:?}");
    // It pointed at where that one would be by then.
    assert!(standing.2 && braced.2, "{standing:?} {braced:?}");
}

#[test]
fn lightning_strikes_what_is_locked_and_drains_it() {
    let mut world = facing("stormglass", 200, Vec::new());
    let full = world.mechs[1].energy;
    let seen = fire(&mut world, (60, 61), 90, stands);
    let own = world.rig(0).weapons[0];
    let (glows, leaps) = (
        first(&seen, |kind| matches!(kind, EventKind::Primed { mount: 0 })).unwrap(),
        first(&seen, |kind| matches!(kind, EventKind::Arced { lands: true, .. })).unwrap(),
    );
    assert_eq!((glows, leaps), (60, 60 + 27), "0.45 s of warning");
    assert!((hurt(&world) - own.arc_damage.to_num::<f64>()).abs() < 1.0);
    assert!(world.mechs[1].energy < full);
}

#[test]
fn a_quick_boost_as_it_leaps_breaks_lightning_and_so_does_a_wall() {
    let mut world = facing("stormglass", 200, Vec::new());
    let boosts = |tick| Input {
        yaw: 0x8000,
        move_right: 127,
        buttons: if tick == 82 { Buttons::QUICK_BOOST } else { Buttons::default() },
        ..Input::default()
    };
    let seen = fire(&mut world, (60, 61), 120, boosts);
    assert_eq!(count(&seen, |kind| matches!(kind, EventKind::Arced { lands: false, .. })), 1);
    assert_eq!(hurt(&world), 0.0);

    let wall = Solid { min: Vec3Fp::ints(-40, 0, -110), max: Vec3Fp::ints(40, 60, -100) };
    let mut world = facing("stormglass", 200, vec![wall]);
    fire(&mut world, (60, 61), 120, stands);
    assert_eq!(hurt(&world), 0.0);
}

#[test]
fn lightning_goes_on_from_one_light_mech_to_the_next() {
    let mut made = Loadout::default();
    made.set(Slot::RightHand, "stormglass").unwrap();
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -900), 0x8000)];
    let arena = Arena::new(fp_int(1_000), fp_int(1_000), Vec::new(), spawns);
    let mut world = World::for_battle(arena, Tuning::default(), [&[made], &[]], 8);
    let mut most = 0;
    // They hold their places in front of it, 40 m from each other.
    for tick in 0..150 {
        let battle = world.battle.as_mut().unwrap();
        for (place, troop) in battle.troops.iter_mut().filter(|troop| troop.side == 1).enumerate() {
            troop.position = Vec3Fp::ints(place as i32 * 40 - 20, 0, -150);
        }
        let buttons = if tick == 100 { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }]);
        let leaps = |event: &&mech_sim::Event| matches!(event.kind, EventKind::Arced { lands: true, .. });
        most = most.max(world.events.iter().filter(leaps).count());
    }
    assert_eq!(most, 7, "the first, and six more");
}

#[test]
fn a_comb_of_beams_sweeps_across_once_and_a_jump_gets_over_it() {
    // How much it hurts one that jumps this many ticks after the pull, and which way the middle of it pointed, tick by tick.
    let swept = |jump: Option<u32>| {
        let mut world = facing("loom", 200, Vec::new());
        let mut ways = Vec::new();
        for tick in 0..260 {
            let buttons = if tick == 60 { Buttons::RIGHT_HAND } else { Buttons::default() };
            let up = jump.is_some_and(|jump| (jump..jump + 30).contains(&tick));
            let theirs = Input { buttons: if up { Buttons::JUMP } else { Buttons::default() }, ..stands(tick) };
            world.step(&[Input { buttons, ..Input::default() }, theirs]);
            if !world.beams.is_empty() {
                assert_eq!(world.beams.len(), 8);
                ways.push(world.beams.iter().map(|beam| (beam.to - beam.from).normalized().x.to_num::<f64>()).sum::<f64>() / 8.0);
            }
        }
        assert!(world.mechs[0].sights == [Vec3Fp::ZERO; 4], "nothing is left of it");
        (hurt(&world), ways, world)
    };
    let (struck, ways, world) = swept(None);
    let burn = mech_sim::math::ticks(world.tuning.fan_burn);
    assert_eq!(ways.len(), usize::from(burn));
    assert!((ways[0] - ways[ways.len() - 1]).abs() > 0.7, "{ways:?}");
    let way = (ways[ways.len() - 1] - ways[0]).signum();
    assert!(ways.windows(2).all(|two| (two[1] - two[0]) * way > -0.01), "only once: {ways:?}");
    assert!((250.0..1_600.0).contains(&struck), "{struck} on one that stands still");
    // As it comes.
    let best = (100..150).step_by(5).map(|jump| swept(Some(jump)).0).fold(f64::MAX, f64::min);
    assert_eq!(best, 0.0, "against {struck}");
}

#[test]
fn a_mech_without_them_has_nothing_of_theirs_in_its_checksum() {
    let mut worlds = [facing("sunspear", 200, Vec::new()), facing("sunspear", 200, Vec::new())];
    worlds[1].tuning.rail_damage += fp_int(5);
    worlds[1].tuning.fan_damage += fp_int(5);
    worlds[1].tuning.arc_damage += Fp::ONE;
    assert_eq!(worlds[0].checksum(), worlds[1].checksum());
    let none: fn(&Mech) -> bool = |mech| mech.sights == [Vec3Fp::ZERO; 4];
    assert!(worlds[0].mechs.iter().all(none));
}
