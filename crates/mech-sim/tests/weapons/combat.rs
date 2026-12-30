//! Locking on, shooting and dodging, checked by playing it headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Bot, Buttons, EventKind, Fp, Input, Loadout, Mech, Mount, Place, Projectile, Slot, Solid, Tuning, Vec3Fp, Weapon,
    World, fp_int,
};

/// Two mechs facing each other over open ground, `apart` metres.
fn duel(apart: i32) -> World {
    let mut world = World::new(Arena::flat(4_000), Tuning::default(), 2);
    world.mechs[0] = Mech::new(Vec3Fp::ints(0, 0, apart / 2), 0, &world.tuning);
    world.mechs[1] = Mech::new(Vec3Fp::ints(0, 0, -apart / 2), 0x8000, &world.tuning);
    world
}

const fn hold(buttons: Buttons) -> Input {
    Input { move_right: 0, move_forward: 0, yaw: 0, pitch: 0, buttons }
}

/// The shooter keeps its aim on the other mech, as a player tracking it would.
fn tracking(world: &World, buttons: Buttons) -> Input {
    let gap = world.mechs[1].position - world.mechs[0].position;
    Input { yaw: mech_sim::math::yaw_of(gap.flat()), ..hold(buttons) }
}

fn facing_back(right: i8, buttons: Buttons) -> Input {
    Input { move_right: right, yaw: 0x8000, buttons, ..Input::default() }
}

/// Locks on, then fires once with `weapon`, while the target does what `target` says of ticks
/// since the trigger. The share of what was fired that struck.
fn volley(apart: i32, weapon: Buttons, target: impl FnMut(&World, u32) -> Input) -> f64 {
    volley_with(apart, weapon, |_| (), target)
}

fn volley_with(apart: i32, weapon: Buttons, set: impl Fn(&mut World), mut target: impl FnMut(&World, u32) -> Input) -> f64 {
    let mut world = duel(apart);
    set(&mut world);
    // Tough enough to take it all, and not staggered, so that each part of it is counted.
    world.tuning.armor_max = fp_int(20_000);
    world.tuning.stagger_limit = fp_int(2_000);
    world.mechs[1].armor = fp_int(20_000);
    for _ in 0..60 {
        let input = tracking(&world, Buttons::default());
        // Whatever it does, it is already doing it.
        let other = Input { buttons: Buttons::default(), ..target(&world, 0) };
        world.step(&[input, other]);
    }
    assert!(world.mechs[0].locked, "a lock takes less than a second");
    let (mut fired, mut struck) = (0, 0);
    for since in 0..600 {
        let trigger = if since == 0 { weapon } else { Buttons::default() };
        let inputs = [tracking(&world, trigger), target(&world, since)];
        world.step(&inputs);
        for event in &world.events {
            match event.kind {
                EventKind::Launched { .. } => fired += 1,
                EventKind::Hit { .. } => struck += 1,
                _ => {}
            }
        }
    }
    assert!(world.projectiles.is_empty(), "everything lands or burns out");
    f64::from(struck) / f64::from(fired)
}

/// Ticks until the nearest missile arrives, at the speed it is closing.
fn arrival(world: &World) -> Option<f64> {
    let target = &world.mechs[1];
    let missiles = world.projectiles.iter().filter(|shot| shot.weapon == Weapon::Missile && shot.age > 20);
    let times = missiles.map(|shot| {
        let gap = (target.middle() - shot.position).length().to_num::<f64>();
        gap / shot.velocity.length().to_num::<f64>() * 60.0
    });
    times.min_by(f64::total_cmp)
}

/// Strafes, and quick boosts once when the first missile is this many ticks away.
fn dodging_at(ticks_out: f64) -> impl FnMut(&World, u32) -> Input {
    let mut done = 0;
    move |world, _| {
        if done == 0 && arrival(world).is_some_and(|ticks| ticks <= ticks_out) {
            done = 1;
        }
        let press = (1..4).contains(&done);
        done += i32::from(press);
        facing_back(127, if press { Buttons::QUICK_BOOST } else { Buttons::default() })
    }
}

/// The same with a burst straight up.
fn rising_at(ticks_out: f64) -> impl FnMut(&World, u32) -> Input {
    let mut dodge = dodging_at(ticks_out);
    move |world, since| {
        let input = dodge(world, since);
        let up = input.buttons.has(Buttons::QUICK_BOOST);
        Input { buttons: if up { Buttons::JUMP } else { Buttons::default() }, ..input }
    }
}

/// Dashes when the first missile is this many ticks away and holds it: straight on, or pushed another way after
/// `turns` more ticks.
fn dash_from(ticks_out: f64, turns: u32, then: (i8, i8)) -> impl FnMut(&World, u32) -> Input {
    let mut held = 0;
    move |world, _| {
        if held == 0 && arrival(world).is_some_and(|ticks| ticks <= ticks_out) {
            held = 1;
        }
        held += u32::from(held > 0);
        let (move_right, move_forward) = if held > turns { then } else { (127, 0) };
        let buttons = if (1..150).contains(&held) { Buttons::QUICK_BOOST } else { Buttons::default() };
        Input { move_forward, ..facing_back(move_right, buttons) }
    }
}

fn stand(_: &World, _: u32) -> Input {
    facing_back(0, Buttons::default())
}

fn strafe(_: &World, _: u32) -> Input {
    facing_back(127, Buttons::default())
}

#[test]
fn a_barrage_finds_a_mech_that_only_runs_in_a_straight_line() {
    for apart in [200, 300, 450, 700] {
        // Up close a few have no room to come round.
        let least = if apart < 250 { 0.6 } else { 0.9 };
        for (name, target) in [("standing", stand as fn(&World, u32) -> Input), ("strafing", strafe)] {
            let hit = volley(apart, Buttons::SHOULDERS, target);
            assert!(hit > least, "{hit} hit, {name} at {apart} m");
        }
    }
}

/// The milestone's promise. Not too easy either: too early, and the missiles still have time to turn.
#[test]
fn a_well_timed_quick_boost_dodges_a_barrage_and_an_early_one_does_not() {
    for apart in [250, 350, 500, 700] {
        for ticks_out in [7, 9, 11, 13] {
            let hit = volley(apart, Buttons::SHOULDERS, dodging_at(f64::from(ticks_out)));
            assert!(hit <= 0.35, "{hit} of a barrage from {apart} m hit through a dodge {ticks_out} ticks out");
        }
        let hit = volley(apart, Buttons::SHOULDERS, dodging_at(60.0));
        assert!(hit > 0.7, "only {hit} of a barrage from {apart} m hit after a dodge that was much too early");
    }
}

#[test]
fn the_cannon_leads_a_runner_and_a_quick_boost_throws_it_off() {
    for apart in [300, 600] {
        assert_eq!(volley(apart, Buttons::RIGHT_HAND, strafe), 1.0);
        let dodge = |_: &World, since| {
            facing_back(127, if (18..22).contains(&since) { Buttons::QUICK_BOOST } else { Buttons::default() })
        };
        assert_eq!(volley(apart, Buttons::RIGHT_HAND, dodge), 0.0, "from {apart} m");
    }
}

/// Dashes so many ticks after the plasma has left, or before it does.
fn dash_after_release(late: i32) -> impl FnMut(&World, u32) -> Input {
    move |world, since| {
        let release = mech_sim::math::ticks(world.tuning.plasma_windup) as i32;
        let press = (release + late..release + late + 4).contains(&(since as i32));
        facing_back(127, if press { Buttons::QUICK_BOOST } else { Buttons::default() })
    }
}

#[test]
fn plasma_gathers_and_a_dash_on_the_release_beats_it() {
    for (apart, times) in [(150, 0..4), (250, 0..10), (400, 0..19)] {
        assert_eq!(volley(apart, Buttons::LEFT_HAND, stand), 1.0, "standing at {apart} m");
        assert_eq!(volley(apart, Buttons::LEFT_HAND, strafe), 1.0, "it leads a runner at {apart} m");
        for late in times {
            assert_eq!(volley(apart, Buttons::LEFT_HAND, dash_after_release(late)), 0.0, "{late} ticks after, at {apart} m");
        }
        // On the first glow is too early: it takes aim just before it leaves.
        assert_eq!(volley(apart, Buttons::LEFT_HAND, dash_after_release(-35)), 1.0, "a dash on the glow at {apart} m");
    }
}

#[test]
fn plasma_bursts_where_it_lands_and_the_great_one_reaches_further() {
    let hurt = |item: &str, beside: i32| {
        let mut own = Loadout::default();
        own.set(Slot::LeftHand, item).unwrap();
        let mut world = World::with_loadouts(Arena::flat(2_000), Tuning::default(), &[own, Loadout::default()]);
        let (target, armor) = (world.mechs[1].position, world.mechs[1].armor);
        world.projectiles.push(Projectile {
            id: 9_000,
            weapon: Weapon::Plasma,
            mount: Slot::LeftHand.mount() as u8,
            owner: 0,
            target: None,
            decoy: None,
            committed: false,
            position: target + Vec3Fp::ints(beside, 60, 0),
            velocity: Vec3Fp::ints(0, -700, 0),
            age: 5,
            fuse: 0,
            passed: 0,
            upright: false,
            off: Vec3Fp::ZERO,
            power: Fp::ZERO,
        });
        for _ in 0..20 {
            world.step(&[Input::default(); 2]);
        }
        assert!(world.projectiles.is_empty());
        (armor - world.mechs[1].armor).to_num::<f64>()
    };
    let (near, far) = (hurt("breakwater", 12), hurt("breakwater", 30));
    assert!((20.0..300.0).contains(&near) && far == 0.0, "{near} and {far}");
    assert!((20.0..600.0).contains(&hurt("landslide", 30)));
}

#[test]
fn somebody_whom_plasma_is_meant_for_is_warned_and_told_when_to_dodge() {
    let mut world = duel(300);
    let (mut gathers, mut now) = (0, 0);
    for tick in 0..180 {
        let trigger = if tick == 60 { Buttons::LEFT_HAND } else { Buttons::default() };
        world.step(&[tracking(&world, trigger), facing_back(0, Buttons::default())]);
        match world.alarm(1) {
            Some(alarm) if alarm.now => now += 1,
            Some(alarm) => {
                assert!(alarm.weapon == Weapon::Plasma && now == 0);
                gathers += 1;
            }
            None => {}
        }
        assert_eq!(world.alarm(0), None);
    }
    assert!((30..36).contains(&gathers) && (15..36).contains(&now), "{gathers} ticks of glow, {now} to dodge in");
}

#[test]
fn a_lock_needs_time_a_clear_view_and_the_target_near_the_middle() {
    let locks = |world: &mut World, yaw: u16, ticks: u32| {
        for _ in 0..ticks {
            world.step(&[Input { yaw, ..Input::default() }, facing_back(0, Buttons::default())]);
        }
        world.mechs[0].locked
    };
    assert!(!locks(&mut duel(400), 0, 20), "too soon");
    assert!(locks(&mut duel(400), 0, 40));
    assert!(!locks(&mut duel(400), 0x1000, 120), "22 degrees off is outside the cone");
    assert!(!locks(&mut duel(1_000), 0, 120), "out of range");

    let wall = Solid { min: Vec3Fp::ints(-40, 0, -10), max: Vec3Fp::ints(40, 60, 10) };
    let mut world = duel(400);
    let open = world.clone();
    world.arena = Arena::new(fp_int(1_000), fp_int(1_000), vec![wall], open.arena.spawns).into();
    assert!(!locks(&mut world, 0, 120), "through a wall");

    // It outlasts a moment out of view, and then it is gone.
    let mut world = duel(400);
    assert!(locks(&mut world, 0, 60));
    assert!(locks(&mut world, 0x4000, 15));
    assert!(locks(&mut world, 0, 1));
    assert!(!locks(&mut world, 0x4000, 60));
}

/// With no lock, a shot goes to what is in the middle of the view, though it leaves from the hand.
#[test]
fn a_shot_with_no_lock_goes_where_the_view_points() {
    let mut world = duel(400);
    world.tuning.lock_range = fp_int(50);
    let gap = world.mechs[1].middle() - (world.mechs[0].position + Vec3Fp::up(fp_int(20)));
    let pitch = mech_sim::math::angle_of(gap.flat().length(), gap.y) as i16;
    world.step(&[Input { pitch, ..hold(Buttons::RIGHT_HAND) }, Input::default()]);
    let hit = (0..60).any(|_| {
        world.step(&[Input { pitch, ..Input::default() }, Input::default()]);
        world.events.iter().any(|event| matches!(event.kind, EventKind::Hit { by: 0, .. }))
    });
    assert!(hit);
}

#[test]
fn enough_damage_destroys_a_mech_and_it_comes_back_whole() {
    let mut world = duel(300);
    // Off to one side, out of the line of fire.
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(700, 0, 0), 0)];
    world.arena = Arena::new(fp_int(1_000), fp_int(1_000), Vec::new(), spawns).into();
    let (mut destroyed, mut respawned) = (None, None);
    for tick in 0..3_000 {
        world.step(&[tracking(&world, Buttons::RIGHT_HAND), facing_back(0, Buttons::default())]);
        for event in &world.events {
            match event.kind {
                EventKind::Destroyed { by } => {
                    assert_eq!((event.mech, by), (1, 0));
                    destroyed = Some(tick);
                }
                EventKind::Respawned => respawned = Some(tick),
                _ => {}
            }
        }
        if respawned.is_some() {
            break;
        }
        assert_eq!(world.mechs[1].alive(), destroyed.is_none());
    }
    let (destroyed, respawned) = (destroyed.expect("destroyed"), respawned.expect("came back"));
    // 9 hits of 270, 1.5 s apart.
    assert!((700..820).contains(&destroyed), "took {destroyed} ticks");
    assert_eq!(respawned - destroyed, 210);
    let mech = &world.mechs[1];
    assert_eq!((mech.armor, mech.kills, world.mechs[0].kills), (world.tuning.armor_max, 0, 1));
}

#[test]
fn a_whole_barrage_staggers_and_a_quick_boost_still_works() {
    let mut world = duel(300);
    let mut staggered = false;
    for tick in 0..400 {
        let trigger = if tick == 60 { Buttons::SHOULDERS } else { Buttons::default() };
        world.step(&[tracking(&world, trigger), facing_back(0, Buttons::default())]);
        staggered = world.events.iter().any(|event| event.mech == 1 && event.kind == EventKind::Staggered);
        if staggered {
            break;
        }
    }
    assert!(staggered);
    // Reeling, it can't fire.
    world.step(&[Input::default(), facing_back(0, Buttons::RIGHT_HAND)]);
    assert!(!world.events.iter().any(|event| matches!(event.kind, EventKind::Launched { .. })));
    let mut boosted = false;
    for _ in 0..10 {
        world.step(&[Input::default(), facing_back(127, Buttons::QUICK_BOOST)]);
        boosted |= world.events.iter().any(|event| matches!(event.kind, EventKind::QuickBoost { .. }));
    }
    assert!(boosted && world.mechs[1].velocity.x < -100, "facing the other way, right is -x");
}

#[test]
fn walls_stop_shots_and_a_blast_reaches_round_them() {
    let mut world = duel(60);
    let shot = |x, y, z, vx, vz| Projectile {
        id: 9_000,
        weapon: Weapon::Missile,
        mount: 1,
        owner: 0,
        target: None,
        decoy: None,
        fuse: 0,
        committed: false,
        position: Vec3Fp::ints(x, y, z),
        velocity: Vec3Fp::ints(vx, 0, vz),
        age: 100,
        power: Fp::ZERO,
        passed: 0,
        upright: false,
        off: Vec3Fp::ZERO,
    };
    let wall = Solid { min: Vec3Fp::ints(-40, 0, -10), max: Vec3Fp::ints(40, 60, 10) };
    world.arena = Arena::new(fp_int(1_000), fp_int(1_000), vec![wall], world.arena.spawns).into();
    world.projectiles = vec![shot(0, 9, 14, 0, -250)];
    world.step(&[Input::default(), facing_back(0, Buttons::default())]);
    assert!(world.projectiles.is_empty());
    assert!(world.events.iter().any(|event| matches!(event.kind, EventKind::Burst { id: 9_000, .. })));
    assert_eq!(world.mechs[1].armor, world.tuning.armor_max, "the wall is between them");

    // The target stands at z -30 and is 4 m across its half, so this lands 5 m from it.
    let mut world = duel(60);
    world.projectiles = vec![shot(9, 1, -30, 0, 0)];
    world.projectiles[0].velocity = Vec3Fp::ints(0, -200, 0);
    world.step(&[Input::default(), facing_back(0, Buttons::default())]);
    let taken = world.tuning.armor_max - world.mechs[1].armor;
    assert!(taken > 0 && taken < world.tuning.missile_damage, "took {taken}");
}

/// What the app relies on to draw: every shot is announced once and ends once.
#[test]
fn every_launch_ends_in_one_hit_or_one_burst() {
    let mut world = World::new(Arena::colony(), Tuning::default(), 2);
    let mut bots = [Bot::new(3, 0), Bot::new(4, 0x8000)];
    let mut flying = std::collections::BTreeSet::new();
    let mut most = 0;
    for _ in 0..60 * 120 {
        step_bots(&mut world, &mut bots);
        for event in &world.events {
            match event.kind {
                EventKind::Launched { id, .. } => assert!(flying.insert(id)),
                EventKind::Hit { id, .. } | EventKind::Burst { id, .. } => assert!(flying.remove(&id)),
                _ => {}
            }
        }
        assert!(world.projectiles.iter().map(|shot| shot.id).eq(flying.iter().copied()));
        most = most.max(flying.len());
    }
    assert!(most > 30, "never more than {most} in the air");
}

fn step_bots(world: &mut World, bots: &mut [Bot; 2]) {
    let inputs = [0, 1].map(|index| bots[index].think(world, index));
    world.step(&inputs);
}

#[derive(Default, Debug)]
struct Fight {
    launched: [u32; 3],
    hit: [u32; 3],
    kills: u32,
    quick: u32,
    burns: u32,
    staggers: u32,
    /// Metres covered by both.
    travelled: f64,
    /// Seconds one or the other spent hardly moving.
    idle: f64,
    most_in_flight: usize,
}

fn fight(seed: u32, seconds: u32) -> (Fight, World) {
    let mut world = World::new(Arena::colony(), Tuning::default(), 2);
    let mut bots = [Bot::new(seed, 0), Bot::new(seed + 77, 0x8000)];
    let mut fight = Fight::default();
    for _ in 0..seconds * 60 {
        step_bots(&mut world, &mut bots);
        for event in &world.events {
            match event.kind {
                EventKind::Launched { weapon, .. } => fight.launched[weapon as usize] += 1,
                EventKind::Hit { weapon, .. } => fight.hit[weapon as usize] += 1,
                EventKind::Destroyed { .. } => fight.kills += 1,
                EventKind::QuickBoost { .. } => fight.quick += 1,
                EventKind::Afterburner { .. } => fight.burns += 1,
                EventKind::Staggered => fight.staggers += 1,
                _ => {}
            }
        }
        for mech in &world.mechs {
            let speed = mech.velocity.flat().length().to_num::<f64>();
            fight.travelled += speed / 60.0;
            fight.idle += if mech.alive() && speed < 10.0 { 1.0 / 60.0 } else { 0.0 };
        }
        fight.most_in_flight = fight.most_in_flight.max(world.projectiles.len());
    }
    (fight, world)
}

#[test]
fn two_bots_give_each_other_a_real_fight() {
    for seed in 1..5 {
        let (fight, _) = fight(seed, 180);
        for weapon in 0..3 {
            assert!(fight.launched[weapon] > 20 && fight.hit[weapon] > 0, "seed {seed}: {fight:?}");
        }
        assert!(fight.kills >= 2 && fight.quick > 20 && fight.burns > 0, "seed {seed}: {fight:?}");
        assert!(fight.idle < 60.0 && fight.travelled > 10_000.0, "seed {seed}: {fight:?}");
    }
}

#[test]
fn a_bot_plays_the_same_game_twice() {
    assert_eq!(fight(9, 60).1.checksum(), fight(9, 60).1.checksum());
    assert_ne!(fight(9, 60).1.checksum(), fight(10, 60).1.checksum());
}

#[test]
fn a_bot_can_be_told_to_hold_its_fire_and_to_stand_still() {
    let mut world = duel(300);
    world.tuning.bot_fights = Fp::ZERO;
    world.tuning.bot_moves = Fp::ZERO;
    let mut bot = Bot::new(1, 0x8000);
    for _ in 0..600 {
        let input = bot.think(&world, 1);
        world.step(&[Input::default(), input]);
    }
    assert!(world.projectiles.is_empty() && world.mechs[1].velocity == Vec3Fp::ZERO);
    assert_eq!(world.mechs[1].weapons, [Mount::default(); 3]);
}

#[test]
#[ignore = "prints how bots fare, to tune by"]
fn bot_table() {
    for seed in 1..7 {
        println!("bots {seed}: {:?}", fight(seed, 180).0);
    }
}

#[test]
#[ignore = "prints a table to tune by"]
fn dodge_table() {
    let env = |name: &str| std::env::var(name).ok();
    for turn in env("TURNS").unwrap_or("50".into()).split(',') {
        for speed in env("SPEEDS").unwrap_or("250".into()).split(',') {
            for gap in env("GAPS").unwrap_or("0.0334".into()).split(',') {
                for apart in [150, 200, 250, 350, 500, 700] {
                    let set = |world: &mut World| {
                        for (name, value) in [("missile_last_turn", turn), ("missile_speed", speed), ("missile_gap", gap)] {
                            Tuning::param(name).unwrap().set(&mut world.tuning, value.parse().unwrap());
                        }
                    };
                    let stood = volley_with(apart, Buttons::SHOULDERS, set, stand);
                    let run = volley_with(apart, Buttons::SHOULDERS, set, |_, _| facing_back(127, Buttons::default()));
                    print!("turn {turn} speed {speed} gap {gap} {apart} m: standing {stood:.2}, strafing {run:.2}, dodge at");
                    for out in [4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 25, 30, 35, 40, 50, 70] {
                        print!(" {out}:{:.2}", volley_with(apart, Buttons::SHOULDERS, set, dodging_at(f64::from(out))));
                    }
                    print!("\n{:>60}", "burst up at");
                    for out in [4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 25, 30, 35, 40, 50, 70] {
                        print!(" {out}:{:.2}", volley_with(apart, Buttons::SHOULDERS, set, rising_at(f64::from(out))));
                    }
                    println!();
                }
            }
        }
    }
}

/// Bots against bots with the old dash and the new: `SET=dash_sway=50` tries other numbers.
#[test]
#[ignore = "prints how the dash changes a fight, to tune by"]
fn dash_table() {
    println!(
        "place  dash  a minute each: damage, kills, staggers, dashes, launches, bursts, glides, bursts up; share of time dashing, burnt out, locked, gliding, hot"
    );
    let set = std::env::var("SET").unwrap_or_default();
    for place in [Place::Colony, Place::Drift] {
        for holds in [0, 1] {
            let fight = |seed: u32| {
                let mut world = World::new(place.arena(), Tuning::default(), 2);
                world.tuning.dash_holds = fp_int(holds);
                for (name, value) in set.split(',').filter_map(|pair| pair.split_once('=')) {
                    Tuning::param(name).unwrap().set(&mut world.tuning, value.parse().unwrap());
                }
                let mut bots = [Bot::new(seed, 0), Bot::new(seed + 77, 0x8000)];
                let mut sums = [0.0_f64; 13];
                for _ in 0..180 * 60 {
                    step_bots(&mut world, &mut bots);
                    for event in &world.events {
                        match event.kind {
                            EventKind::Hit { damage, .. }
                            | EventKind::Blasted { damage, .. }
                            | EventKind::Singed { damage, .. } => sums[0] += damage.to_num::<f64>(),
                            EventKind::Destroyed { .. } => sums[1] += 1.0,
                            EventKind::Staggered => sums[2] += 1.0,
                            EventKind::QuickBoost { .. } => sums[3] += 1.0,
                            EventKind::Afterburner { .. } => sums[8] += 1.0,
                            EventKind::WellTimed => sums[9] += 1.0,
                            EventKind::EnginesCut => sums[10] += 1.0,
                            EventKind::Vaulted => sums[12] += 1.0,
                            _ => {}
                        }
                    }
                    for (index, mech) in world.mechs.iter().enumerate() {
                        sums[11] += f64::from(u8::from(mech.runs_hot(&world.tuning_of(index)))) / 60.0;
                        for (sum, on) in sums[4..].iter_mut().zip([mech.dashing(), mech.burnout, mech.locked, mech.gliding]) {
                            *sum += f64::from(u8::from(on)) / 60.0;
                        }
                    }
                }
                sums
            };
            let count = 24;
            let sums = std::thread::scope(|scope| {
                let all: Vec<_> = (0..count).map(|seed| scope.spawn(move || fight(seed * 7 + 1))).collect();
                let all = all.into_iter().map(|one| one.join().unwrap());
                all.fold([0.0; 13], |sums, one| std::array::from_fn(|index| sums[index] + one[index]))
            });
            let minutes = f64::from(count) * 3.0 * 2.0;
            let [damage, kills, staggers, dashes, dashing, burnt, locked, gliding, launches, bursts, glides, hot, vaults] =
                sums.map(|sum| sum / minutes);
            println!(
                "{:7} {holds}  {damage:5.0} {kills:5.2} {staggers:5.2} {dashes:5.1} {launches:4.1} {bursts:4.1} {glides:4.1} {vaults:4.1}  {:.2} {:.2} {:.2} {:.2} {:.2}",
                place.name(),
                dashing / 60.0,
                burnt / 60.0,
                locked / 60.0,
                gliding / 60.0,
                hot / 60.0
            );
        }
    }
}

#[test]
#[ignore = "prints what a held dash gets away from, to tune by"]
fn held_dash_table() {
    let ways = [("straight", (127, 0)), ("curving away", (0, -127)), ("curving in", (0, 127)), ("thrown back", (-127, 0))];
    for apart in [200, 350, 500, 700] {
        for (name, then) in ways {
            print!("missiles from {apart} m, {name:<12} dash at");
            for out in [9, 13, 20, 30, 45, 60, 80] {
                print!(" {out}: {:.2}", volley(apart, Buttons::SHOULDERS, dash_from(f64::from(out), 22, then)));
            }
            println!();
        }
        let always = |then: (i8, i8), every: u32| {
            move |_: &World, since: u32| {
                let (move_right, move_forward) = if since % every < every / 2 { (127, 0) } else { then };
                Input { move_forward, ..facing_back(move_right, Buttons::QUICK_BOOST) }
            }
        };
        for (name, weapon) in [("missiles", Buttons::SHOULDERS), ("cannon", Buttons::RIGHT_HAND), ("plasma", Buttons::LEFT_HAND)]
        {
            let straight = volley(apart, weapon, always((127, 0), 60));
            let weaving = volley(apart, weapon, always((0, 127), 40));
            let back = volley(apart, weapon, always((-127, 0), 60));
            println!(
                "{name} from {apart} m at one that dashes all along: straight {straight:.2}, weaving {weaving:.2}, back and forth {back:.2}"
            );
        }
    }
}

/// Far more than two mechs can fire, for the big battles that may come. Also what one step costs:
/// `cargo test --release -p mech-sim --test weapons -- --ignored --nocapture combat::thousands_of_projectiles_stay_cheap`
#[test]
#[ignore = "times a step, which means little on a busy machine"]
#[allow(clippy::disallowed_types)]
fn thousands_of_projectiles_stay_cheap() {
    let mut world = World::new(Arena::colony(), Tuning::default(), 2);
    world.tuning.missile_life = fp_int(20);
    world.tuning.armor_max = fp_int(20_000);
    let mut bots = [Bot::new(3, 0), Bot::new(4, 0x8000)];
    let (mut steps, mut spent, mut slowest, mut flown) = (0, 0.0_f64, 0.0_f64, 0);
    for tick in 0..1_200_u32 {
        // Kept at 5,000 whatever lands.
        while world.projectiles.len() < 5_000 {
            let id: u32 = 1_000_000 + flown;
            flown += 1;
            let spot = |salt: u32, most: i32| (id.wrapping_mul(salt) >> 12) as i32 % (most * 2) - most;
            world.projectiles.push(Projectile {
                id,
                weapon: if id.is_multiple_of(3) { Weapon::Plasma } else { Weapon::Missile },
                mount: if id.is_multiple_of(3) { 2 } else { 1 },
                owner: (id % 2) as u8,
                target: Some(((id + 1) % 2) as u8),
                decoy: None,
                fuse: 0,
                committed: false,
                position: Vec3Fp::ints(spot(2_654_435_769, 900), 60 + spot(1_664_525, 50), spot(3_935_559_000, 900)),
                velocity: Vec3Fp::ints(spot(1_103_515_245, 150), 20, spot(69_069, 150)),
                age: 0,
                power: Fp::ZERO,
                passed: 0,
                upright: false,
                off: Vec3Fp::ZERO,
            });
        }
        let start = std::time::Instant::now();
        step_bots(&mut world, &mut bots);
        let took = start.elapsed().as_secs_f64() * 1_000.0;
        if tick > 60 {
            (steps, spent, slowest) = (steps + 1, spent + took, slowest.max(took));
        }
    }
    let average = spent / f64::from(steps);
    println!("5,000 in flight: {average:.2} ms a step, {slowest:.2} ms at worst, {flown} flown");
    assert!(average < 8.0, "half of a frame goes on projectiles");
}
