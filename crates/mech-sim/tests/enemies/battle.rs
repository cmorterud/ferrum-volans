//! Battles: two sides of a few full mechs and many light ones, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Army, Bot, Buttons, EventKind, Fp, Input, Loadout, Place, Slot, Solid, Troop, TroopKind, Tuning, Vec2Fp, Vec3Fp,
    Weapon, World, fp_int,
};

fn battle(full: usize, light: usize) -> World {
    let side = vec![Loadout::default(); full];
    World::for_battle(Arena::colony(), Tuning::default(), [&side, &side], light)
}

/// Every full mech in the hands of a bot.
struct Bots(Vec<Bot>);

impl Bots {
    fn new(world: &World, seed: u32) -> Self {
        Self(world.mechs.iter().enumerate().map(|(index, mech)| Bot::new(seed * 100 + index as u32, mech.aim_yaw)).collect())
    }

    fn step(&mut self, world: &mut World) {
        let inputs: Vec<Input> = self.0.iter_mut().enumerate().map(|(index, bot)| bot.think(world, index)).collect();
        world.step(&inputs);
    }
}

fn troops(world: &World) -> &[Troop] {
    &world.battle.as_ref().unwrap().troops
}

fn troop(world: &mut World, index: usize) -> &mut Troop {
    &mut world.battle.as_mut().unwrap().troops[index]
}

/// One full mech in the middle looking down -z, and its enemies' light mechs where they are put. Its
/// own light ones, as many, are far behind it.
fn range(places: &[(i32, i32)]) -> World {
    let arena = Arena::flat(4_000);
    let mut world = World::for_battle(arena, Tuning::default(), [&[Loadout::default()], &[]], places.len());
    world.mechs[0].position = Vec3Fp::ZERO;
    world.mechs[0].aim_yaw = 0;
    let count = places.len();
    for (index, &(x, z)) in places.iter().enumerate() {
        troop(&mut world, index).position = Vec3Fp::ints(index as i32 * 30, 0, 3_000);
        troop(&mut world, count + index).position = Vec3Fp::ints(x, 0, z);
    }
    // They stand where they are put.
    world.tuning.troop_speed = Fp::ZERO;
    world.tuning.bot_fights = Fp::ZERO;
    world
}

fn hold(buttons: Buttons) -> [Input; 1] {
    [Input { buttons, ..Input::default() }]
}

#[test]
fn a_beam_burns_every_enemy_on_its_line_and_no_friend() {
    let mut world = range(&[(0, -200), (0, -300)]);
    world.mechs[0].loadout.set(Slot::RightHand, "solstice").unwrap();
    troop(&mut world, 0).position = Vec3Fp::ints(0, 0, -100);
    let mut burnt = [0; 5];
    for _ in 0..200 {
        world.step(&hold(Buttons::RIGHT_HAND));
        for event in &world.events {
            if let EventKind::Hit { weapon: Weapon::Beam, .. } = event.kind {
                burnt[event.mech] += 1;
            }
        }
    }
    assert!(burnt[..3] == [0; 3] && burnt[3] > 0 && burnt[4] > 0, "{burnt:?}");
}

/// Pins the result, as `determinism.rs` does for a duel.
#[test]
fn a_battle_is_the_same_every_time_and_from_a_copy() {
    let mut world = battle(3, 15);
    let mut bots = Bots::new(&world, 1);
    for _ in 0..1_800 {
        bots.step(&mut world);
    }
    let (mut copy, mut its_bots) = (world.clone(), Bots(bots.0.clone()));
    for _ in 0..1_800 {
        bots.step(&mut world);
    }
    for _ in 0..1_800 {
        its_bots.step(&mut copy);
    }
    assert_eq!(world.checksum(), copy.checksum());
    assert_eq!(format!("{:016x}", world.checksum()), "a92e4d0c0008381f");
}

#[test]
fn the_mixed_army_is_on_one_side_brings_more_and_is_the_same_from_a_copy() {
    let kinds = |world: &World, side: usize| {
        let mut kinds: Vec<_> = troops(world)[side * 15..][..15].iter().map(|troop| troop.kind.name()).collect();
        kinds.sort_unstable();
        kinds.dedup();
        kinds
    };
    let side = [Loadout::default(); 3];
    let mut drift = World::for_battle(Place::Drift.arena(), Tuning::default(), [&side, &side], 15);
    drift.field(Army::Mixed);
    assert_eq!(kinds(&drift, 1), ["garfish", "grouper"]);
    assert_eq!(drift.battle.as_ref().unwrap().strength, [200, 180]);

    let (plain, mut world) = (battle(3, 15), battle(3, 15));
    world.field(Army::Rockets);
    assert_eq!(world.checksum(), plain.checksum(), "that is what a battle has by itself");
    world.field(Army::Mixed);
    assert_eq!(kinds(&world, 0), ["lancer", "rocketeer"]);
    assert_eq!(kinds(&world, 1), ["drummer", "lancer", "skate", "stoker"]);
    let its = world.battle.as_ref().unwrap();
    assert_eq!((its.strength, its.full_strength), ([200, 230], [200, 230]));

    let mut bots = Bots::new(&world, 2);
    (0..1_800).for_each(|_| bots.step(&mut world));
    let (mut copy, mut its_bots) = (world.clone(), Bots(bots.0.clone()));
    (0..1_800).for_each(|_| bots.step(&mut world));
    (0..1_800).for_each(|_| its_bots.step(&mut copy));
    assert_eq!(world.checksum(), copy.checksum());
    copy.battle.as_mut().unwrap().full_strength[1] -= 1;
    assert_ne!(world.checksum(), copy.checksum());
}

#[test]
fn the_checksum_sees_what_only_a_battle_has() {
    let world = battle(2, 6);
    let changes: [fn(&mut World); 12] = [
        |world| troop(world, 3).position.x += Fp::DELTA,
        |world| troop(world, 3).velocity.z += Fp::DELTA,
        |world| troop(world, 3).yaw ^= 1,
        |world| troop(world, 3).armor -= Fp::DELTA,
        |world| troop(world, 3).down_ticks = 1,
        |world| troop(world, 3).gun.windup = 1,
        |world| troop(world, 3).grounded = false,
        |world| troop(world, 3).target = Some(1),
        |world| troop(world, 3).side = 1,
        |world| troop(world, 3).kind = TroopKind::Rocketeer,
        |world| world.battle.as_mut().unwrap().strength[1] -= 1,
        |world| world.battle.as_mut().unwrap().winner = Some(0),
    ];
    let mut seen = vec![world.checksum()];
    for change in changes {
        let mut changed = world.clone();
        change(&mut changed);
        seen.push(changed.checksum());
    }
    let count = seen.len();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), count, "two different states share a checksum");
}

#[test]
fn everyone_starts_on_clear_ground_with_room_around_them() {
    for (full, light) in [(1, 0), (3, 15), (6, 60)] {
        let world = battle(full, light);
        let places: Vec<_> = world.units().map(|(_, unit)| unit).collect();
        assert_eq!(places.len(), (full + light) * 2);
        assert_eq!(world.mechs[0].position, world.arena.spawns[0].0, "the player starts where a duel does");
        for (index, unit) in places.iter().enumerate() {
            let stuck = world.solids().find(|solid| solid.under(unit.position.flat(), unit.size.radius));
            assert!(stuck.is_none(), "{full} and {light}: unit {index} stands in {stuck:?}");
            for other in &places[..index] {
                let gap: f64 = (other.position - unit.position).length().to_num();
                assert!(gap > 12.0, "{full} and {light}: unit {index} is {gap} m from another");
            }
        }
    }
}

#[test]
fn a_battle_can_be_fought_in_every_place() {
    fight_everywhere(Army::Rockets);
}

#[test]
fn the_mixed_army_can_be_fought_in_every_place() {
    fight_everywhere(Army::Mixed);
}

fn fight_everywhere(army: Army) {
    for place in Place::ALL.into_iter().filter(|place| place.holds_battles()) {
        let side = [Loadout::default(); 3];
        let mut world = World::for_battle(place.arena(), Tuning::default(), [&side, &side], 15);
        world.field(army);
        let mut bots = Bots::new(&world, 3);
        for _ in 0..3_600 {
            bots.step(&mut world);
            for (index, unit) in world.units().filter(|(_, unit)| unit.alive) {
                let inside = |solid: &Solid| {
                    let above = solid.max.y - unit.position.y > 1 && unit.position.y + unit.size.height > solid.min.y;
                    above && solid.under(unit.position.flat(), unit.size.radius / 2)
                };
                assert!(!world.solids().any(inside), "{index} is in a wall of the {} at {:?}", place.name(), unit.position);
            }
        }
        let battle = world.battle.as_ref().unwrap();
        assert!(
            battle.strength.iter().zip(battle.full_strength).all(|(left, full)| left + 5 < full),
            "{}: {:?}",
            place.name(),
            battle.strength
        );
    }
}

/// Light mechs wade through molten metal, and walk out of the way of the wave more often than not.
#[test]
fn light_mechs_mind_the_wave() {
    let side = [Loadout::default(); 3];
    let mut world = World::for_battle(Place::Forge.arena(), Tuning::default(), [&side, &side], 15);
    let mut bots = Bots::new(&world, 5);
    let (mut lost, mut burnt) = (0, 0);
    for _ in 0..7_200 {
        bots.step(&mut world);
        for event in world.events.iter().filter(|event| !world.is_mech(event.mech)) {
            if let EventKind::Destroyed { by } = event.kind {
                lost += 1;
                burnt += u32::from(by == event.mech);
            }
        }
    }
    println!("{burnt} of {lost} light mechs were lost to the fire");
    assert!(lost > 40 && burnt * 4 < lost, "{burnt} of {lost} light mechs were lost to the fire");
}

#[test]
fn steam_lifts_a_light_mech() {
    let mut world = World::for_battle(Place::Shipfall.arena(), Tuning::default(), [&[], &[]], 1);
    let vent = world.arena.vents[0];
    let highest = (0..1_000).map(|_| {
        world.tuning.troop_speed = Fp::ZERO;
        let troop = troop(&mut world, 0);
        troop.position = troop.position.with_flat(vent.at);
        world.step(&[]);
        troops(&world)[0].position.y
    });
    assert!(highest.max().unwrap() > 40);
}

#[test]
fn a_track_carries_a_light_mech_and_lets_it_go() {
    let mut world = World::for_battle(Place::Headlong.arena(), Tuning::default(), [&[], &[]], 1);
    world.tuning.troop_speed = Fp::ZERO;
    let lane = world.arena.lanes[0];
    let start = Vec3Fp::ints(170, 0, 500);
    troop(&mut world, 0).position = start;
    (0..300).for_each(|_| world.step(&[]));
    assert!(start.z - troops(&world)[0].position.z > 400);
    (0..600).for_each(|_| world.step(&[]));
    let left = &troops(&world)[0];
    assert!(!lane.carries(left.position) && left.velocity == Vec3Fp::ZERO, "{:?}", left.position);
}

#[test]
fn the_hole_in_the_drum_pulls_a_light_mech_along() {
    let mut world = World::for_battle(Place::Drum.arena(), Tuning::default(), [&[], &[]], 1);
    let breach = world.arena.breach.unwrap();
    world.tuning.troop_speed = Fp::ZERO;
    let away = |world: &World| (troops(world)[0].position.flat() - breach.at).length();
    let start = Vec2Fp::new(breach.at.x, breach.at.z + fp_int(130));
    let troop = troop(&mut world, 0);
    troop.position = Vec3Fp::ZERO.with_flat(start);
    for _ in 0..600 {
        world.step(&[]);
    }
    assert!((away(&world) - fp_int(130)).abs() < 1, "nothing pulls before it opens");
    for _ in 0..420 {
        world.step(&[]);
    }
    assert!(away(&world) < 90, "{}", away(&world));
}

#[test]
fn light_mechs_go_to_the_enemy_spread_out_and_never_dash() {
    let mut nearest = f64::MAX;
    let (mut crowded, mut counted) = (0, 0);
    // How crowded it gets differs a lot from one battle to the next.
    let battles = (1..=4).map(|seed| (battle(3, 15), seed));
    for (mut world, seed) in battles {
        let mut bots = Bots::new(&world, seed);
        for tick in 0..60 * 60 {
            let speed = world.tuning.troop_speed + Fp::ONE;
            bots.step(&mut world);
            let all = troops(&world);
            for (index, one) in all.iter().enumerate().filter(|(_, one)| one.alive() && one.grounded) {
                // Hits and full mechs shove it, but nothing it does itself is faster than that.
                let shoved = world.events.iter().any(|event| event.mech == world.mechs.len() + index);
                let going = one.velocity.flat().length();
                assert!(going < speed || shoved || going < fp_int(130), "tick {tick}: {going} m/s by itself");
                if tick > 600 && tick % 60 == 0 {
                    counted += 1;
                    let near = |other: &&Troop| (other.position - one.position).length() < 9;
                    crowded += all.iter().filter(|other| other.alive()).filter(near).count() - 1;
                }
                for other in all.iter().filter(|other| other.alive() && other.side != one.side) {
                    nearest = nearest.min((other.position - one.position).length().to_num());
                }
            }
        }
    }
    assert!(nearest < 260.0, "they never got nearer than {nearest} m");
    assert!(f64::from(crowded as u32) < f64::from(counted) * 0.12, "{crowded} of {counted} stood on top of each other");
}

/// However many are after a full mech, they open fire on it one at a time.
#[test]
fn light_mechs_take_turns_at_a_full_mech() {
    let places: Vec<(i32, i32)> = (0..20).map(|index| (index * 14 - 133, -150)).collect();
    let mut world = range(&places);
    world.tuning.bot_fights = Fp::ONE;
    world.tuning.armor_max = fp_int(20_000);
    let gap: f64 = world.tuning.troop_gap.to_num();
    let mut shots: Vec<u32> = Vec::new();
    for tick in 0..1_200 {
        world.step(&hold(Buttons::default()));
        world.mechs[0].armor = fp_int(20_000);
        let fired = |kind: &EventKind| matches!(kind, EventKind::CannonWindup);
        shots.extend(world.events.iter().filter(|event| event.mech > 0 && fired(&event.kind)).map(|_| tick));
    }
    assert!(shots.len() > 15, "only {} shots", shots.len());
    for pair in shots.windows(2) {
        assert!(f64::from(pair[1] - pair[0]) / 60.0 > gap - 0.02, "shots at {} and {}", pair[0], pair[1]);
    }
}

#[test]
fn shots_pass_through_friends_and_blasts_spare_them() {
    let mut world = battle(3, 15);
    let mut bots = Bots::new(&world, 3);
    let mut hits = 0;
    for _ in 0..3_600 {
        bots.step(&mut world);
        for event in &world.events {
            match event.kind {
                EventKind::Hit { by, .. } => {
                    hits += 1;
                    assert_ne!(world.side(by), world.side(event.mech));
                }
                EventKind::LockedOn { target } => assert_ne!(world.side(target), world.side(event.mech)),
                _ => {}
            }
        }
    }
    assert!(hits > 200, "only {hits} hits in a minute");
}

/// A side that has lost what it had to lose has lost, and nobody comes back after that.
#[test]
fn a_battle_ends_when_a_side_has_nothing_left_to_lose() {
    let mut world = battle(3, 15);
    let start = world.battle.as_ref().unwrap().strength;
    let mut bots = Bots::new(&world, 4);
    let (mut lost, mut ticks) = ([0_u16; 2], 0);
    while world.battle.as_ref().unwrap().winner.is_none() {
        bots.step(&mut world);
        for event in &world.events {
            if matches!(event.kind, EventKind::Destroyed { .. }) {
                lost[usize::from(world.side(event.mech))] += if world.is_mech(event.mech) { 4 } else { 1 };
            }
        }
        ticks += 1;
        assert!(ticks < 60 * 60 * 15, "still going after a quarter of an hour");
    }
    let battle = world.battle.as_ref().unwrap();
    let loser = usize::from(1 - battle.winner.unwrap());
    assert_eq!(battle.strength[loser], 0);
    assert_eq!(battle.strength[1 - loser], start[1 - loser] - lost[1 - loser]);
    let mut back = 0;
    for _ in 0..1_200 {
        bots.step(&mut world);
        back += world.events.iter().filter(|event| event.kind == EventKind::Respawned).count();
    }
    assert_eq!(back, 0);
}

#[test]
fn one_press_goes_on_to_the_next_target_and_round_to_the_first() {
    // All within the view. Unit 1 is one of the mech's own.
    let mut world = range(&[(-60, -300), (-20, -300), (30, -300), (70, -300)]);
    for _ in 0..60 {
        world.step(&hold(Buttons::default()));
    }
    let first = world.mechs[0].lock_target.expect("somebody is in front of it");
    assert_eq!(world.unit(usize::from(first)).position.x, -20, "the nearest to the middle comes first");
    let mut seen = Vec::new();
    for _ in 0..5 {
        world.step(&hold(Buttons::SWITCH));
        for _ in 0..40 {
            // Holding it does nothing more.
            world.step(&hold(Buttons::SWITCH));
        }
        assert!(world.mechs[0].locked);
        seen.push(world.unit(usize::from(world.mechs[0].lock_target.unwrap())).position.x.to_num::<i32>());
        world.step(&hold(Buttons::default()));
    }
    assert_eq!(seen, [30, 70, -60, -20, 30]);
}

/// Locks on to whoever is in front of it, fires one thing, and waits for what comes of it.
fn fire(world: &mut World, weapon: Buttons) -> usize {
    for _ in 0..60 {
        world.step(&hold(Buttons::default()));
    }
    assert!(world.mechs[0].locked);
    let mut destroyed = 0;
    for tick in 0..420 {
        world.step(&hold(if tick == 0 { weapon } else { Buttons::default() }));
        destroyed += world.events.iter().filter(|event| matches!(event.kind, EventKind::Destroyed { by: 0 })).count();
    }
    destroyed
}

#[test]
fn a_full_mech_cuts_through_light_ones() {
    let crowd: Vec<(i32, i32)> = (0..8).map(|index| (index * 20 - 70, -300 - index % 2 * 30)).collect();
    let barrage = fire(&mut range(&crowd), Buttons::SHOULDERS);
    assert!((3..=5).contains(&barrage), "a barrage brought down {barrage}");
    // One behind the other.
    let bolt = fire(&mut range(&[(0, -200), (0, -230), (0, -260), (0, -290)]), Buttons::RIGHT_HAND);
    assert!(bolt >= 3, "a bolt went through {bolt}");
}

#[test]
fn an_afterburner_goes_straight_through_a_light_mech_and_a_walk_does_not() {
    for (launches, goes) in [(true, true), (false, false)] {
        let mut world = range(&[(0, -120), (400, -900)]);
        world.mechs[0].boosting = launches;
        for tick in 0..240 {
            let charge = if launches && tick < 60 { Buttons::AFTERBURNER } else { Buttons::default() };
            let forward = if tick >= 60 { 127 } else { 0 };
            world.step(&[Input { move_forward: forward, buttons: charge, ..Input::default() }]);
        }
        let past = world.mechs[0].position.z < -200;
        assert!(past || !launches, "it got to {}", world.mechs[0].position.z);
        assert_eq!(!troops(&world)[2].alive(), goes);
        assert_eq!(world.mechs[0].kills, u16::from(goes));
    }
}

#[test]
fn a_light_mechs_shot_is_a_threat_and_a_quick_boost_beats_it() {
    let hurt = |dodges: bool| {
        let mut world = range(&[(0, -170)]);
        (world.tuning.bot_fights, world.tuning.troop_spread) = (Fp::ONE, Fp::ZERO);
        let mut taken = 0.0;
        let mut since = 0;
        for _ in 0..600 {
            let coming = world.projectiles.iter().any(|shot| shot.weapon == Weapon::Cannon && shot.age > 6);
            since = if coming { since + 1 } else { 0 };
            let quick = if dodges && since == 1 { Buttons::QUICK_BOOST } else { Buttons::default() };
            world.step(&[Input { move_right: if dodges { 127 } else { 0 }, buttons: quick, ..Input::default() }]);
            for event in &world.events {
                if let (0, EventKind::Hit { damage, .. }) = (event.mech, event.kind) {
                    taken += damage.to_num::<f64>();
                }
            }
        }
        taken / world.tuning.armor_max.to_num::<f64>()
    };
    let stood = hurt(false);
    assert!(stood > 0.09, "standing still for ten seconds in front of one cost {stood}");
    assert!(hurt(true) < stood / 3.0, "dodging cost {}", hurt(true));
}

/// Numbers to try, as in `SET=nerve_on=1,near_reach=20`.
fn try_numbers(world: &mut World) {
    for pair in std::env::var("SET").unwrap_or_default().split(',').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').unwrap();
        Tuning::param(name).unwrap().set(&mut world.tuning, value.parse().unwrap());
    }
}

/// `cargo test --release -p mech-sim --test enemies -- --ignored --nocapture battle::battle_table`, with SET.
#[test]
#[ignore = "prints how battles between bots go, to tune by"]
fn battle_table() {
    let sizes = std::env::var("SIZES").unwrap_or("3x15".into());
    for size in sizes.split(',') {
        let (full, light) = size.split_once('x').unwrap();
        let (full, light): (usize, usize) = (full.parse().unwrap(), light.parse().unwrap());
        for seed in 1..5 {
            let mut world = battle(full, light);
            try_numbers(&mut world);
            let mut bots = Bots::new(&world, seed);
            let (mut ticks, mut flying, mut most) = (0, 0, 0);
            let mechs = world.mechs.len();
            // Destroyed: full by full, full by light, light by full, light by light.
            let mut fell = [0; 4];
            // Shots by light mechs at anybody, and hits on full ones by light and by full.
            let (mut shots, mut hits) = (0, [0.0_f64; 2]);
            while ticks < 60 * 900 && world.battle.as_ref().unwrap().winner.is_none() {
                bots.step(&mut world);
                ticks += 1;
                flying += world.projectiles.len();
                most = most.max(world.projectiles.len());
                for event in &world.events {
                    match event.kind {
                        EventKind::Destroyed { by } => {
                            fell[usize::from(event.mech >= mechs) * 2 + usize::from(by >= mechs)] += 1;
                        }
                        EventKind::Launched { .. } if event.mech >= mechs => shots += 1,
                        EventKind::Hit { by, damage, .. } if event.mech < mechs => {
                            hits[usize::from(by >= mechs)] += damage.to_num::<f64>();
                        }
                        _ => {}
                    }
                }
            }
            let minutes = f64::from(ticks) / 3_600.0;
            let per_mech = hits.map(|hit| hit / minutes / mechs as f64);
            let battle = world.battle.as_ref().unwrap();
            println!(
                "{size} seed {seed}: {minutes:.1} min, won by {:?}, left {:?}; full lost to full {}, to light {}; light lost to full {}, to light {}; {:.0} shots a minute by light; damage a minute on a full mech {:.0} by full, {:.0} by light; {:.0} in flight, at most {most}",
                battle.winner,
                battle.strength,
                fell[0],
                fell[1],
                fell[2],
                fell[3],
                f64::from(shots) / minutes,
                per_mech[0],
                per_mech[1],
                flying as f64 / f64::from(ticks),
            );
        }
    }
}

/// What rollback would pay: it steps several times in a frame, and keeps a copy of every step.
/// `cargo test --release -p mech-sim --test enemies -- --ignored --nocapture battle::what_a_battle_costs`
#[test]
#[ignore = "times steps and copies, which means little on a busy machine"]
#[allow(clippy::disallowed_types)]
fn what_a_battle_costs() {
    for (full, light) in [(1, 0), (3, 15), (4, 30), (4, 60), (4, 120)] {
        let mut world = battle(full, light);
        try_numbers(&mut world);
        world.tuning.battle_strength = fp_int(2_000);
        world.battle.as_mut().unwrap().strength = [2_000; 2];
        let mut bots = Bots::new(&world, 9);
        let (mut steps, mut thinking, mut copies) = (Vec::new(), 0.0, 0.0);
        let mut flying = 0;
        let mut copy = world.clone();
        for tick in 0..3_600 {
            let start = std::time::Instant::now();
            let inputs: Vec<Input> = bots.0.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
            let thought = std::time::Instant::now();
            world.step(&inputs);
            let stepped = std::time::Instant::now();
            copy.clone_from(&world);
            if tick >= 900 {
                copies += stepped.elapsed().as_secs_f64();
                steps.push((stepped - thought).as_secs_f64() * 1e6);
                thinking += (thought - start).as_secs_f64();
                flying += world.projectiles.len();
            }
        }
        let count = steps.len() as f64;
        steps.sort_by(f64::total_cmp);
        println!(
            "{full} full and {light} light a side: a step {:.0} us, p99 {:.0}, slowest {:.0}; a copy {:.1} us; bots {:.0} us; {:.0} in flight; {} bytes of light mech, {} of full",
            steps.iter().sum::<f64>() / count,
            steps[steps.len() * 99 / 100],
            steps[steps.len() - 1],
            copies / count * 1e6,
            thinking / count * 1e6,
            flying as f64 / count,
            size_of::<Troop>(),
            size_of::<mech_sim::Mech>(),
        );
        assert_eq!(copy.checksum(), world.checksum());
    }
}

#[test]
fn light_mechs_keep_to_the_decks_and_cross_the_bridges() {
    let side = [Loadout::default(); 3];
    let mut world = World::for_battle(Place::Refinery.arena(), Tuning::default(), [&side, &side], 15);
    let start = world.arena.spawns[0].0;
    assert!(troops(&world).iter().all(|troop| troop.position.y == start.y && troop.grounded));
    let mut bots = Bots::new(&world, 5);
    let (mut fell, mut lost, mut crossed) = (0, 0, 0);
    for tick in 0..60 * 120 {
        bots.step(&mut world);
        for event in world.events.iter().filter(|event| !world.is_mech(event.mech)) {
            fell += usize::from(matches!(event.kind, EventKind::Struck { .. }));
            lost += usize::from(matches!(event.kind, EventKind::Destroyed { .. }));
        }
        // They begin more than 300 m from the middle.
        if tick % 60 == 0 {
            crossed += troops(&world).iter().filter(|one| one.alive() && one.position.z.abs() < 150).count();
        }
    }
    println!("{lost} lost, {fell} of them over an edge, {crossed} seconds spent near the middle");
    assert!(crossed > 200, "they don't get to the middle: {crossed}");
    assert!(fell * 3 < lost, "{fell} of {lost} fell");
}

/// Everybody starts on firm ice, and nobody stays down in a crevasse without somebody to fight there.
#[test]
fn a_battle_on_the_glacier_goes_on_above_and_below() {
    let side = [Loadout::default(); 3];
    let mut world = World::for_battle(Place::Glacier.arena(), Tuning::default(), [&side, &side], 15);
    for (unit, body) in world.units() {
        assert_eq!(world.arena.ground_at(body.position.flat()), Fp::ZERO, "unit {unit} starts over a crevasse");
        let on_ice = world
            .arena
            .props()
            .iter()
            .any(|prop| prop.solid.max.y == 0 && prop.solid.nearest(body.position.flat()) == body.position.flat());
        assert!(!on_ice, "unit {unit} starts on thin ice");
    }
    let whole = world.props.iter().filter(|prop| !prop.broken).count();
    let mut bots = Bots::new(&world, 3);
    let (mut below, mut longest, mut climbed) = (vec![0; 30], 0, 0);
    for _ in 0..7_200 {
        bots.step(&mut world);
        let first = world.mechs.len();
        for (down, troop) in below.iter_mut().zip(troops(&world)) {
            let follows = troop.target.is_some_and(|target| world.unit(usize::from(target)).position.y < 0);
            if troop.alive() && troop.position.y < 0 && !follows {
                *down += 1;
            } else {
                climbed += usize::from(*down > 60 && troop.alive());
                *down = 0;
            }
            longest = longest.max(*down);
        }
        assert_eq!(first, 6);
    }
    let battle = world.battle.as_ref().unwrap();
    let broken = whole - world.props.iter().filter(|prop| !prop.broken).count();
    println!("strength {:?}, {broken} props gone, {climbed} climbs, longest {longest} ticks", battle.strength);
    assert!(climbed > 0, "no light mech ever climbed out");
    assert!(longest < 600, "a light mech stayed down for {longest} ticks");
    assert!(battle.strength.iter().all(|left| *left < battle.full_strength[0] - 20), "they hardly fought: {:?}", battle.strength);
}
