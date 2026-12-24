//! Every gun that fires heavy shots says so first: it glows and follows its target, and then it flashes and its aim stands
//! still. One dash in the flash gets clear of what comes.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, Fp, Input, Loadout, Slot, Tuning, Vec3Fp, Weapon, World, fp_int};

/// What somebody does who is shot at from in front of them.
#[derive(Copy, Clone, PartialEq)]
enum Does {
    Stands,
    Runs,
    /// Runs, and dashes when a gun flashes, or a tenth of a second after a stream of rounds has found them.
    Dashes,
}

/// What one pull of the trigger costs a mech this far away, and what it was told: ticks of warning, and of the time to dodge.
fn one_pull(slot: Slot, item: &str, apart: i32, does: Does) -> (f64, Vec<(Weapon, bool)>) {
    let mut made = Loadout::default();
    made.set(slot, item).unwrap();
    let mut world = World::with_loadouts(Arena::flat(4_000), Tuning::default(), &[made, Loadout::default()]);
    world.mechs[0].position = Vec3Fp::ZERO;
    world.mechs[1].position = Vec3Fp::ints(0, 0, -apart);
    let trigger = match slot {
        Slot::Torso => Buttons::GATES,
        Slot::Shoulders => Buttons::SHOULDERS,
        Slot::LeftHand => Buttons::LEFT_HAND,
        _ => Buttons::RIGHT_HAND,
    };
    let (mut hurt, mut told) = (0.0, Vec::new());
    // Ticks since the last dash, and since a stream found them.
    let (mut dashed, mut found) = (100, None);
    for tick in 0..330 {
        let gap = (world.mechs[1].position - world.mechs[0].position).flat();
        // A drum's worth, or one shot of anything else.
        let held = if item == "millstone" { 90..220 } else { 90..94 };
        let mine = Input {
            yaw: mech_sim::math::yaw_of(gap),
            buttons: if held.contains(&tick) { trigger } else { Buttons::default() },
            ..Input::default()
        };
        found = found.map(|since: u32| since + 1);
        let flashes = Slot::MOUNTS.into_iter().any(|slot| world.flashes(0, slot));
        dashed = if does == Does::Dashes && dashed > 24 && (flashes || found == Some(6)) { 0 } else { dashed + 1 };
        let theirs = Input {
            yaw: mech_sim::math::yaw_of(Vec3Fp::ZERO.flat() - gap),
            move_right: if does == Does::Stands { 0 } else { 127 },
            buttons: if dashed < 4 { Buttons::QUICK_BOOST } else { Buttons::default() },
            ..Input::default()
        };
        let before = world.mechs[1].armor;
        world.step(&[mine, theirs]);
        let lost = (before - world.mechs[1].armor).to_num::<f64>();
        if lost > 0.0 && matches!(item, "millstone" | "portcullis") {
            found = found.or(Some(0));
        }
        hurt += lost;
        // It has to last for all of it, and on its feet.
        world.mechs[1].armor = fp_int(2_000);
        world.mechs[1].impact = Fp::ZERO;
        told.extend(world.alarm(1).map(|alarm| (alarm.weapon, alarm.now)));
        assert_eq!(world.alarm(0), None);
    }
    (hurt, told)
}

#[test]
fn a_dash_in_the_flash_beats_every_heavy_gun() {
    let guns = [
        (Slot::RightHand, "sunspear", [150, 300]),
        (Slot::RightHand, "daybreaker", [150, 300]),
        (Slot::RightHand, "bellringer", [150, 300]),
        (Slot::RightHand, "epitaph", [150, 300]),
        (Slot::RightHand, "thresher", [60, 90]),
        (Slot::Shoulders, "stampede", [150, 300]),
        (Slot::LeftHand, "breakwater", [150, 300]),
        (Slot::LeftHand, "landslide", [150, 300]),
    ];
    for (slot, item, aparts) in guns {
        for apart in aparts {
            let [stands, runs, dashes] = [Does::Stands, Does::Runs, Does::Dashes].map(|does| one_pull(slot, item, apart, does).0);
            println!("{item} at {apart} m: {stands:.0} standing, {runs:.0} running, {dashes:.0} with a dash in each flash");
            assert!(stands > 200.0 && runs > stands * 0.5, "{item} at {apart} m: {stands} standing, {runs} running");
            assert!(dashes < stands * 0.3, "{item} at {apart} m: {stands} standing, {dashes} with a dash");
        }
    }
}

#[test]
fn a_dash_across_a_stream_of_rounds_leaves_it_behind() {
    for (slot, item) in [(Slot::RightHand, "millstone"), (Slot::Torso, "portcullis")] {
        let [runs, dashes] = [Does::Runs, Does::Dashes].map(|does| one_pull(slot, item, 200, does).0);
        println!("{item}: {runs:.0} running, {dashes:.0} with a dash");
        assert!(runs > 500.0 && dashes < runs * 0.6, "{item}: {runs} running, {dashes} with a dash");
    }
}

#[test]
fn a_word_tells_of_the_heaviest_and_not_of_every_laser() {
    let told = |slot, item| one_pull(slot, item, 200, Does::Stands).1;
    for (slot, item, weapon) in [
        (Slot::RightHand, "bellringer", Weapon::Shell),
        (Slot::Shoulders, "stampede", Weapon::Rocket),
        (Slot::RightHand, "loom", Weapon::Fan),
    ] {
        let told = told(slot, item);
        assert!(told.iter().all(|(of, _)| *of == weapon), "{item}: {told:?}");
        let first = told.iter().take_while(|(_, now)| !now).count();
        assert!(first >= 12 && told[first..].iter().any(|(_, now)| *now), "{item}: {told:?}");
    }
    assert!(told(Slot::RightHand, "sunspear").is_empty() && told(Slot::RightHand, "thresher").is_empty());
}
