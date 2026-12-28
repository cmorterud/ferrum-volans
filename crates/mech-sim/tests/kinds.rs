//! The enemies that nobody pilots: how each warns, how it is beaten, and what ten of them do.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Bot, Buttons, EventKind, Fp, Input, Level, Loadout, Place, TICKS_PER_SECOND, Troop, TroopKind, Tuning, Vec3Fp, World,
    fp_int,
};

const NEW: [TroopKind; 5] = [TroopKind::Drummer, TroopKind::Stoker, TroopKind::Skate, TroopKind::Garfish, TroopKind::Grouper];

/// One full mech in the open, or in open space, and `count` of a kind in an arc before it. They have nobody on the other side but it.
fn before(kind: TroopKind, count: usize) -> World {
    let in_space = matches!(kind, TroopKind::Garfish | TroopKind::Grouper);
    let arena = if in_space { Place::Drift.arena() } else { Arena::flat(2_000) };
    let mut world = World::for_battle(arena, Tuning::default(), [&[Loadout::default()], &[]], count);
    let start = if in_space { world.mechs[0].position } else { Vec3Fp::ZERO };
    world.mechs[0].position = start;
    world.mechs[0].aim_yaw = 0;
    (0..count * 2).for_each(|index| world.enlist(index, kind));
    let far = if kind == TroopKind::Grouper { 320.0 } else { 180.0 };
    let troops = &mut world.battle.as_mut().unwrap().troops;
    // Its own side sits this out.
    troops[..count].iter_mut().for_each(|troop| troop.down_ticks = u16::MAX);
    for (index, troop) in troops[count..].iter_mut().enumerate() {
        let angle = (index as f64 - (count as f64 - 1.0) / 2.0) * 0.28;
        let up = if in_space { index as i32 % 3 * 30 - 30 } else { troop.position.y.to_num() };
        let off = Vec3Fp::ints((angle.sin() * far) as i32, up, (-angle.cos() * far) as i32);
        troop.position = Vec3Fp::new(start.x + off.x, if in_space { start.y + off.y } else { off.y }, start.z + off.z);
    }
    world
}

fn troops(world: &World) -> &[Troop] {
    &world.battle.as_ref().unwrap().troops
}

/// What somebody in the first mech does about them.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Does {
    Stands,
    /// Skates from side to side and does nothing else.
    Moves,
    /// Skates on to one side.
    Runs,
    /// Dashes aside, a while after a gun begins to glow for it, and else moves.
    Dodges,
}

/// Half a minute of that: opened fire, shots, hits, damage per second.
fn half_a_minute(mut world: World, does: Does) -> [f64; 4] {
    const LATE: u32 = 24;
    let seconds = 30;
    let mut counted = [0.0; 4];
    let mut seen: Vec<u32> = Vec::new();
    for tick in 0..seconds * TICKS_PER_SECOND as u32 {
        world.mechs[0].armor = world.tuning.armor_max;
        world.mechs[0].impact = Fp::ZERO;
        let mut input = Input::default();
        world.mechs[0].boosting = does != Does::Stands;
        if does != Does::Stands {
            input.move_right = if tick / 150 % 2 == 0 || does == Does::Runs { 127 } else { -127 };
        }
        if does == Does::Dodges && seen.iter().any(|glow| (LATE..LATE + 4).contains(&(tick - glow))) {
            input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
        }
        world.step(&[input]);
        for event in &world.events {
            match event.kind {
                EventKind::CannonWindup => {
                    counted[0] += 1.0;
                    seen.push(tick);
                }
                EventKind::Launched { .. } => counted[1] += 1.0,
                EventKind::Hit { damage, .. } | EventKind::Blasted { damage, .. } if event.mech == 0 => {
                    counted[2] += 1.0;
                    counted[3] += damage.to_num::<f64>() / f64::from(seconds);
                }
                _ => {}
            }
        }
    }
    counted
}

/// Damage per second in half a minute.
fn damage(kind: TroopKind, count: usize, does: Does) -> f64 {
    let mut world = before(kind, count);
    world.cover(0, Level::Normal);
    half_a_minute(world, does)[3]
}

#[test]
fn each_kind_hurts_who_stands_still_and_not_who_heeds_the_warning() {
    for kind in NEW {
        for count in [1, 10] {
            let [stands, moves, dodges] = [Does::Stands, Does::Moves, Does::Dodges].map(|does| damage(kind, count, does));
            assert!(stands > if count == 1 { 9.0 } else { 80.0 }, "{count} {kind:?} did {stands} per second");
            // Enough to have to do something about ten, and never so much that nothing helps.
            assert!(stands < 480.0 && moves.min(dodges) < stands * 0.45, "{count} {kind:?}: {stands} {moves} {dodges}");
        }
    }
}

#[test]
fn a_skate_never_touches_the_ground_and_dives_in_a_straight_line() {
    let mut world = before(TroopKind::Skate, 5);
    let (mut dives, mut lowest, mut highest) = (0, f64::MAX, 0.0_f64);
    let mut before: Vec<Option<Vec3Fp>> = vec![None; 10];
    for _ in 0..1_800 {
        world.mechs[0].armor = world.tuning.armor_max;
        world.step(&[Input::default()]);
        for (troop, before) in troops(&world).iter().zip(&mut before).skip(5) {
            assert!(!troop.grounded);
            (lowest, highest) = (lowest.min(troop.position.y.to_num()), highest.max(troop.position.y.to_num()));
            let way = troop.dives().then(|| troop.velocity.normalized());
            if let Some((before, way)) = before.zip(way)
                && troop.velocity.length() > fp_int(85)
            {
                assert!(before.dot(way) > 0.99, "it turned from {before:?} to {way:?}");
            }
            dives += u32::from(before.is_none() && way.is_some());
            *before = way;
        }
    }
    assert!(dives >= 15 && lowest > 5.0 && highest > 50.0, "{dives} dives between {lowest} and {highest} m");
}

#[test]
fn a_garfish_darts_about_and_stands_still_to_aim() {
    let mut world = before(TroopKind::Garfish, 3);
    let (mut fired, mut fast, mut all) = (0, 0, 0);
    for _ in 0..1_200 {
        world.mechs[0].armor = world.tuning.armor_max;
        let about_to: Vec<bool> = troops(&world).iter().map(|troop| troop.gun.windup == 1).collect();
        world.step(&[Input::default()]);
        for (troop, _) in troops(&world).iter().zip(about_to).filter(|(_, about_to)| *about_to) {
            fired += 1;
            assert!(troop.velocity.length() < 5, "it fired at {} m/s", troop.velocity.length());
        }
        for troop in troops(&world).iter().skip(3).filter(|troop| troop.gun.windup == 0) {
            (all, fast) = (all + 1, fast + u32::from(troop.velocity.length() > 60));
        }
    }
    assert!(fired > 10 && fast * 3 > all * 2, "{fired} shots, and fast in {fast} of {all} ticks");
}

/// Every kind at once, in a place with things in the way and in open space.
fn mixed(place: Place) -> World {
    let side = [Loadout::default(); 2];
    let mut world = World::for_battle(place.arena(), Tuning::default(), [&side, &side], 21);
    (0..42).for_each(|index| world.enlist(index, TroopKind::ALL[index % 7]));
    world
}

#[test]
fn a_battle_of_every_kind_is_the_same_from_a_copy_and_nobody_gets_lost() {
    for place in [Place::Colony, Place::Drift, Place::Glacier, Place::Refinery] {
        let mut world = mixed(place);
        let mut bots: Vec<Bot> = (0..4).map(|index| Bot::new(index + 7, world.mechs[index as usize].aim_yaw)).collect();
        let (half, ceiling) = (world.arena.half + fp_int(60), world.arena.ceiling + fp_int(20));
        let mut copy = None;
        let mut burst = 0;
        for tick in 0..3_600 {
            if tick == 1_800 {
                copy = Some((world.clone(), bots.clone()));
            }
            let inputs: Vec<Input> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
            world.step(&inputs);
            burst += world.events.iter().filter(|event| matches!(event.kind, EventKind::WreckBurst { .. })).count();
            for troop in troops(&world).iter().filter(|troop| troop.alive()) {
                let at = troop.position;
                assert!(at.x.abs() < half && at.z.abs() < half && at.y < ceiling, "{place:?}: {:?} at {at:?}", troop.kind);
            }
        }
        let (mut copy, mut bots) = copy.unwrap();
        for _ in 0..1_800 {
            let inputs: Vec<Input> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&copy, index)).collect();
            copy.step(&inputs);
        }
        assert_eq!(world.checksum(), copy.checksum(), "{place:?}");
        assert!(burst > 5, "{place:?}: {burst} wrecks went up");
        for kind in TroopKind::ALL {
            let used = |troop: &&Troop| troop.kind == kind;
            assert_eq!(troops(&world).iter().filter(used).count(), 6);
        }
    }
}

#[test]
#[ignore = "prints what each kind does to somebody, to tune by"]
fn kinds_table() {
    println!(
        "kind, how many, what the mech does: opened fire, shots, hits, damage per second (it has {})",
        Tuning::default().armor_max
    );
    for kind in [TroopKind::Lancer].into_iter().chain(NEW) {
        for count in [1, 3, 10] {
            for does in [Does::Stands, Does::Moves, Does::Runs, Does::Dodges] {
                let mut world = before(kind, count);
                world.cover(0, Level::Normal);
                let [fires, shots, hits, damage] = half_a_minute(world, does);
                println!(
                    "{:>9} {count:>3} {:>7} {fires:>5} {shots:>5} {hits:>5} {damage:>7.1}",
                    format!("{kind:?}"),
                    format!("{does:?}")
                );
            }
        }
    }
}
