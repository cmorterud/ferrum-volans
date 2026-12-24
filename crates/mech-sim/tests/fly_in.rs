//! Coming into a fight in flight: everywhere it ends where the mech would have stood, unharmed.

use mech_sim::{Arena, EventKind, Fp, Input, Loadout, MissionKind, Place, Tuning, World, fp_int};

fn world(place: Place) -> World {
    World::new(place.arena(), Tuning::default(), 2)
}

fn still(world: &World) -> Vec<Input> {
    world.mechs.iter().map(|mech| Input { yaw: mech.aim_yaw, ..Input::default() }).collect()
}

#[test]
fn it_comes_to_a_halt_where_it_would_have_stood() {
    for place in Place::ALL {
        let arena: Arena = place.arena();
        let mut world = world(place);
        world.fly_in(&[0]);
        if arena.space.is_some() {
            assert!(world.checksum() == self::world(place).checksum(), "nobody lands in the {}", place.name());
            continue;
        }
        let (start, whole) = (arena.spawns[0].0, world.mechs[0].armor);
        let flies = world.mechs[0].burn_ticks > 0;
        assert!(!world.mechs[0].grounded, "in the {} it stands", place.name());
        let mut landed = None;
        for tick in 0..240 {
            let inputs = still(&world);
            world.step(&inputs);
            if world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::Landed { .. })) {
                landed.get_or_insert(tick);
            }
        }
        let mech = &world.mechs[0];
        println!("{:12} flies {flies}, lands after {landed:?}, {} off", place.name(), (mech.position - start).length());
        assert!(mech.grounded && mech.armor == whole, "in the {}", place.name());
        assert!((mech.position - start).length() < fp_int(30), "in the {}", place.name());
        assert!(landed.is_some_and(|tick| (30..110).contains(&tick)), "in the {}: {landed:?}", place.name());
    }
}

/// A mission that begins in flight or indoors stays as it is, and in the others nobody is hurt on the way in.
#[test]
fn a_mission_can_be_flown_into_too() {
    for kind in MissionKind::ALL {
        let new = || World::for_mission(kind, Tuning::default(), Loadout::default(), Loadout::default());
        let mut world = new();
        let whole = world.mechs[0].armor;
        world.fly_in(&[0]);
        let flies = world.checksum() != new().checksum();
        println!("{:12} flies in {flies}, burns {}", kind.name(), world.mechs[0].burn_ticks);
        let begins_in_flight = matches!(kind, MissionKind::Landfall | MissionKind::Perigee);
        assert!(!(begins_in_flight && flies), "{}", kind.name());
        for _ in 0..100 {
            let inputs = still(&world);
            world.step(&inputs);
        }
        assert!(!flies || world.mechs[0].grounded, "{}", kind.name());
        assert!(!flies || world.mechs[0].armor >= whole / 2, "{}", kind.name());
    }
}

/// Once the fight is on, and for whoever isn't there, nothing happens.
#[test]
fn only_a_fight_that_has_not_begun_can_be_flown_into() {
    let mut world = world(Place::Colony);
    let inputs = still(&world);
    world.step(&inputs);
    let before = world.checksum();
    world.fly_in(&[0]);
    world.fly_in(&[]);
    assert_eq!(world.checksum(), before);
    assert!(world.mechs[0].velocity.length() < Fp::ONE);
}
