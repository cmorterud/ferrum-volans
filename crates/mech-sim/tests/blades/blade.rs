//! The blade: the change into it and back, its strikes, its heat, and what bots make of it.
#![allow(clippy::float_arithmetic)]

use mech_sim::math::yaw_of;
use mech_sim::{
    Arena, Bot, Buttons, Event, EventKind, Fp, Input, Level, Loadout, Mech, MissionKind, Pilot, Projectile, Stance, Strike,
    Tuning, Vec3Fp, Weapon, World, fp_int,
};

/// Two mechs facing each other over open ground, `apart` metres.
fn duel(apart: i32) -> World {
    let mut world = World::new(Arena::flat(4_000), Tuning::default(), 2);
    world.mechs[0] = Mech::new(Vec3Fp::ints(0, 0, apart / 2), 0, &world.tuning);
    world.mechs[1] = Mech::new(Vec3Fp::ints(0, 0, -apart / 2), 0x8000, &world.tuning);
    world
}

fn hold(buttons: Buttons) -> Input {
    Input { buttons, ..Input::default() }
}

/// The other mech, which looks back and does this.
fn other(right: i8, buttons: Buttons) -> Input {
    Input { move_right: right, yaw: 0x8000, buttons, ..Input::default() }
}

/// Steps until the first mech's blade burns.
fn draw(world: &mut World) {
    world.step(&[hold(Buttons::BLADE), other(0, Buttons::default())]);
    for _ in 0..60 {
        if world.mechs[0].blade.stance == Stance::Drawn {
            return;
        }
        world.step(&[Input::default(), other(0, Buttons::default())]);
    }
    panic!("it never lit up");
}

/// Goes on for `ticks` with the same orders, and collects what happened.
fn run(world: &mut World, ticks: u32, orders: impl Fn(u32) -> [Input; 2]) -> Vec<Event> {
    let mut all = Vec::new();
    for tick in 0..ticks {
        world.step(&orders(tick));
        all.extend(world.events.iter().copied());
    }
    all
}

fn cuts(events: &[Event]) -> Vec<(usize, f64)> {
    let hit = |event: &Event| match event.kind {
        EventKind::Hit { weapon: Weapon::Blade, damage, .. } => Some((event.mech, damage.to_num())),
        _ => None,
    };
    events.iter().filter_map(hit).collect()
}

#[test]
fn drawing_takes_the_guns_away_until_it_is_put_back() {
    let mut world = duel(300);
    for _ in 0..60 {
        world.step(&[Input::default(), other(0, Buttons::default())]);
    }
    // In the middle of a barrage.
    world.step(&[hold(Buttons::SHOULDERS), other(0, Buttons::default())]);
    let guns = Buttons::SHOULDERS.with(Buttons::LEFT_HAND).with(Buttons::RIGHT_HAND);
    world.step(&[hold(Buttons::BLADE), other(0, Buttons::default())]);
    assert_eq!(world.mechs[0].blade.stance, Stance::Drawing);
    let fired = |events: &[Event]| events.iter().any(|event| matches!(event.kind, EventKind::Launched { .. }));
    let changed = run(&mut world, 240, |_| [hold(guns), other(0, Buttons::default())]);
    assert!(!fired(&changed), "no gun fires while the blade is out");
    assert!(changed.iter().any(|event| event.kind == EventKind::BladeLit));
    assert!(world.mechs[0].blade.lit());
    // Let the strike that was going end, and put it away.
    run(&mut world, 40, |_| [Input::default(), other(0, Buttons::default())]);
    let away = run(&mut world, 60, |tick| {
        [hold(if tick == 0 { Buttons::BLADE } else { Buttons::default() }), other(0, Buttons::default())]
    });
    assert!(away.iter().any(|event| event.kind == EventKind::BladeStowed));
    assert_eq!(world.mechs[0].blade.stance, Stance::Guns);
    // What was reloading went on doing so.
    assert!(fired(&run(&mut world, 60, |_| [hold(guns), other(0, Buttons::default())])));
}

#[test]
fn it_can_be_put_away_while_somebody_keeps_striking() {
    // Whenever in a strike, or between two of them, the press comes.
    for strike in [Buttons::RIGHT_HAND, Buttons::SHOULDERS] {
        for press in 20..60 {
            let mut world = duel(300);
            draw(&mut world);
            let orders = |tick| {
                let away = if tick == press { Buttons::BLADE } else { Buttons::default() };
                [hold(strike.with(away)), other(0, Buttons::default())]
            };
            let events = run(&mut world, 130, orders);
            assert!(events.iter().any(|event| matches!(event.kind, EventKind::BladeSwung { .. })));
            assert_eq!(world.mechs[0].blade.stance, Stance::Guns, "{strike:?}, pressed at tick {press}");
        }
    }
}

/// The blade never goes out there, and that once came along into every fight after it.
#[test]
fn a_blade_that_lasts_on_the_station_goes_out_in_the_next_fight() {
    let (mech, first) = (Loadout::default(), Tuning::default());
    let station = World::for_mission(MissionKind::Breakaway, first, mech, mech);
    assert!(station.tuning == first);
    for (kind, stays) in [(MissionKind::Breakaway, true), (MissionKind::Liftoff, false), (MissionKind::Landfall, false)] {
        let mut world = World::for_mission(kind, station.tuning, mech, mech);
        for tick in 0..90 {
            let press = tick == 60 || !stays && tick == 0;
            let mut inputs = vec![Input::default(); world.mechs.len()];
            inputs[0] = hold(if press { Buttons::BLADE } else { Buttons::default() });
            world.step(&inputs);
            assert!(tick != 59 || world.mechs[0].blade.lit(), "{kind:?}");
        }
        assert_eq!(world.mechs[0].blade.lit(), stays, "{kind:?}");
    }
}

#[test]
fn it_is_faster_with_the_blade_out_and_easier_to_hurt() {
    let speed = |blade: bool| {
        let mut world = duel(3_000);
        if blade {
            draw(&mut world);
        }
        let ahead = Input { move_right: 127, ..Input::default() };
        run(&mut world, 120, |_| [ahead, other(0, Buttons::default())]);
        world.mechs[0].velocity.flat().length().to_num::<f64>()
    };
    assert!(speed(true) > speed(false) * 1.4, "{} against {}", speed(true), speed(false));

    let taken = |blade: bool| {
        let mut world = duel(400);
        if blade {
            draw(&mut world);
        }
        let before = world.mechs[0].armor;
        run(&mut world, 200, |_| [Input::default(), other(0, Buttons::RIGHT_HAND)]);
        (before - world.mechs[0].armor).to_num::<f64>()
    };
    let weak = Tuning::default().blade_weak.to_num::<f64>() / 100.0;
    assert!((taken(true) / taken(false) - weak).abs() < 0.05, "{} against {}", taken(true), taken(false));
}

#[test]
fn a_lunge_goes_after_its_enemy_whatever_way_the_mech_looks() {
    for yaw in [0_u16, 0x3000, 0x8000] {
        let mut world = duel(110);
        draw(&mut world);
        let events = run(&mut world, 60, |tick| {
            let buttons = if tick < 3 { Buttons::RIGHT_HAND } else { Buttons::default() };
            [Input { yaw, ..hold(buttons) }, other(0, Buttons::default())]
        });
        let cuts = cuts(&events);
        assert_eq!(cuts.len(), 1, "looking along {yaw:#x}");
        assert_eq!(cuts[0].0, 1);
        assert!(world.mechs[0].blade.cutting() || world.mechs[0].blade.strike.is_none());
    }
}

#[test]
fn it_connects_however_fast_they_pass_each_other() {
    // One comes past to the side at the speed of an afterburner, and the sweep still finds it.
    for speed in [60, 200, 340, 420] {
        let mut world = duel(200);
        draw(&mut world);
        world.mechs[0].blade.wait = 0;
        let mut hits = 0;
        for start in 0..20 {
            let mut world = world.clone();
            world.mechs[1].position = Vec3Fp::ints(12, 0, 100 - speed * 3 / 10 - start);
            let mut all = Vec::new();
            for tick in 0..30 {
                world.mechs[1].velocity = Vec3Fp::ints(0, 0, speed);
                world.step(&[hold(if tick < 2 { Buttons::SHOULDERS } else { Buttons::default() }), other(0, Buttons::default())]);
                all.extend(world.events.iter().copied());
            }
            hits += usize::from(!cuts(&all).is_empty());
        }
        assert!(hits >= 12, "{hits} of 20 at {speed} m/s");
    }
}

#[test]
fn a_dash_to_the_side_in_time_gets_away_from_a_lunge() {
    let struck = |dash: Option<u32>| {
        let mut world = duel(120);
        draw(&mut world);
        let events = run(&mut world, 60, |tick| {
            let lunge = if tick < 3 { Buttons::RIGHT_HAND } else { Buttons::default() };
            let dodge = if dash.is_some_and(|at| tick == at) { Buttons::QUICK_BOOST } else { Buttons::default() };
            [hold(lunge), other(127, dodge)]
        });
        !cuts(&events).is_empty()
    };
    assert!(struck(None), "boosting to the side is not enough");
    let window = (0..30).filter(|at| !struck(Some(*at))).count();
    println!("a dash gets away in {window} of the 30 ticks after the press");
    assert!((5..=20).contains(&window), "{window} ticks");
}

#[test]
fn a_strike_out_of_a_dash_does_more() {
    let damage = |dash: bool| {
        let mut world = duel(if dash { 180 } else { 130 });
        draw(&mut world);
        let events = run(&mut world, 60, |tick| {
            let quick = if dash && tick == 0 { Buttons::QUICK_BOOST } else { Buttons::default() };
            let lunge = if (10..14).contains(&tick) { Buttons::RIGHT_HAND } else { Buttons::default() };
            [Input { move_forward: 127, ..hold(quick.with(lunge)) }, other(0, Buttons::default())]
        });
        cuts(&events)[0].1
    };
    assert!(damage(true) > damage(false) * 1.25, "{} against {}", damage(true), damage(false));
}

#[test]
fn it_overheats_unless_it_cuts() {
    let mut world = duel(3_000);
    draw(&mut world);
    let events = run(&mut world, 60 * 12, |_| [Input::default(), other(0, Buttons::default())]);
    assert!(events.iter().any(|event| event.kind == EventKind::BladeOut { overheated: true }));
    // Too hot to draw at once.
    world.step(&[hold(Buttons::BLADE), other(0, Buttons::default())]);
    assert_ne!(world.mechs[0].blade.stance, Stance::Drawing);

    let mut world = duel(100);
    draw(&mut world);
    world.mechs[0].blade.heat = Fp::lit("0.8");
    let events = run(&mut world, 40, |tick| {
        [hold(if tick < 3 { Buttons::RIGHT_HAND } else { Buttons::default() }), other(0, Buttons::default())]
    });
    assert_eq!(cuts(&events).len(), 1);
    assert!(world.mechs[0].blade.heat < Fp::lit("0.7"));
}

#[test]
fn blades_that_meet_cut_nobody_and_throw_both_back() {
    let mut world = duel(100);
    world.step(&[hold(Buttons::BLADE), other(0, Buttons::BLADE)]);
    run(&mut world, 50, |_| [Input::default(), other(0, Buttons::default())]);
    let events = run(&mut world, 30, |tick| {
        let lunge = if tick < 3 { Buttons::RIGHT_HAND } else { Buttons::default() };
        [hold(lunge), other(0, lunge)]
    });
    assert!(events.iter().any(|event| matches!(event.kind, EventKind::Clash { .. })));
    assert!(cuts(&events).is_empty());
    let [a, b] = [0, 1].map(|index| world.mechs[index].armor);
    assert_eq!((a, b), (world.tuning.armor_max, world.tuning.armor_max));
    assert!(world.mechs[0].velocity.z > 50 && world.mechs[1].velocity.z < -50);
}

/// Both have their blades out, `apart` metres from each other, and the second one looks this way.
fn fence(apart: i32) -> World {
    let mut world = duel(apart);
    world.step(&[hold(Buttons::BLADE), other(0, Buttons::BLADE)]);
    run(&mut world, 50, |_| [Input::default(), other(0, Buttons::default())]);
    assert!(world.mechs.iter().all(|mech| mech.blade.lit()));
    world
}

fn blocks(events: &[Event]) -> usize {
    events.iter().filter(|event| matches!(event.kind, EventKind::Blocked { .. })).count()
}

fn breaks(events: &[Event]) -> usize {
    events.iter().filter(|event| matches!(event.kind, EventKind::GuardBroken { .. })).count()
}

/// The first one strikes once, while the other only looks that way.
fn struck(world: &mut World, strike: Buttons, yaw: u16) -> Vec<Event> {
    run(world, 40, |tick| {
        let buttons = if tick < 3 { strike } else { Buttons::default() };
        [hold(buttons), Input { yaw, ..Input::default() }]
    })
}

#[test]
fn a_blade_catches_what_comes_from_the_front_by_itself() {
    for (strike, apart) in [(Buttons::RIGHT_HAND, 100), (Buttons::SHOULDERS, 24)] {
        let mut world = fence(apart);
        assert!(world.guards(1, 0));
        let heat = world.mechs[1].blade.heat;
        let events = struck(&mut world, strike, 0x8000);
        assert_eq!((blocks(&events), cuts(&events).len()), (1, 0), "{strike:?}");
        assert!(world.mechs[1].blade.heat > heat + Fp::lit("0.2"), "it heats up");
        assert_eq!(world.mechs[1].armor, world.tuning.armor_max);
    }
    // They slide apart.
    let mut world = fence(100);
    struck(&mut world, Buttons::RIGHT_HAND, 0x8000);
    let gap = world.mechs[0].position.z - world.mechs[1].position.z;
    assert!(gap > 30, "{gap} m");
}

#[test]
fn nothing_catches_a_strike_from_the_side_or_against_guns() {
    for yaw in [0, 0x4000, 0xC000] {
        let mut world = fence(100);
        run(&mut world, 20, |_| [Input::default(), Input { yaw, ..Input::default() }]);
        assert!(!world.guards(1, 0));
        let events = struck(&mut world, Buttons::RIGHT_HAND, yaw);
        assert_eq!((blocks(&events), cuts(&events).len()), (0, 1), "looking along {yaw:#x}");
    }
    let mut world = duel(100);
    draw(&mut world);
    let events = struck(&mut world, Buttons::RIGHT_HAND, 0x8000);
    assert_eq!((blocks(&events), cuts(&events).len()), (0, 1), "guns catch nothing");
}

#[test]
fn a_guard_breaks_and_the_next_strike_goes_in() {
    for endless in [false, true] {
        let mut world = fence(60);
        world.tuning.blade_endless = Fp::from_num(u8::from(endless));
        // It burns away by itself too, and shouldn't go out before it breaks.
        world.mechs[1].blade.heat = if endless { Fp::ZERO } else { Fp::lit("0.3") };
        let mut all = Vec::new();
        let mut strikes = 0;
        while cuts(&all).is_empty() {
            strikes += 1;
            assert!(strikes < 10, "a guard doesn't hold forever");
            // As soon as it can.
            all.extend(run(&mut world, 50, |_| [hold(Buttons::RIGHT_HAND), other(0, Buttons::default())]));
        }
        assert_eq!(breaks(&all), 1, "endless: {endless}");
        assert!((2..=5).contains(&blocks(&all)), "{} blocks", blocks(&all));
        run(&mut world, 60, |_| [Input::default(), other(0, Buttons::default())]);
        // One that never goes out is as good as new after that, and any other one went out.
        assert_eq!(world.mechs[1].blade.lit(), endless);
        assert!(!endless || world.mechs[1].blade.heat < Fp::lit("0.3") && world.guards(1, 0));
    }
}

#[test]
fn an_endless_blade_only_heats_up_from_what_it_catches() {
    let mut world = fence(100);
    world.tuning.blade_endless = Fp::ONE;
    let events = struck(&mut world, Buttons::RIGHT_HAND, 0x8000);
    assert_eq!(blocks(&events), 1);
    let hot = world.mechs[1].blade.heat;
    let away = run(&mut world, 60 * 20, |tick| {
        [Input::default(), other(0, if tick == 9 { Buttons::BLADE } else { Buttons::default() })]
    });
    assert!(!away.iter().any(|event| matches!(event.kind, EventKind::BladeOut { .. })));
    assert!(hot > 0 && world.mechs[1].blade.heat == 0);
}

#[test]
fn a_sweep_steps_in_toward_an_enemy_just_out_of_reach() {
    // How far the first mech has come when its sweep is over, how near it got, and whether it cut the other one.
    let sweep = |apart: i32, yaw: u16, step: Fp| {
        let mut world = duel(apart);
        draw(&mut world);
        world.tuning.sweep_step = step;
        let start = world.mechs[0].position;
        let events = run(&mut world, 24, |tick| {
            let buttons = if tick < 2 { Buttons::SHOULDERS } else { Buttons::default() };
            [Input { yaw, ..hold(buttons) }, other(0, Buttons::default())]
        });
        let gap = (world.mechs[0].position - world.mechs[1].position).length();
        ((world.mechs[0].position - start).length().to_num::<f64>(), gap.to_num::<f64>(), !cuts(&events).is_empty())
    };
    let (step, never) = (Tuning::default().sweep_step, Fp::ZERO);
    let (come, gap, cut) = sweep(40, 0, step);
    assert!(cut && (12.0..30.0).contains(&come) && gap > 12.0, "came {come} m, up to {gap} m from it, cut: {cut}");
    assert!(!sweep(40, 0, never).2, "it takes the step to reach that far");
    // It isn't a second lunge, and with nobody in front it stays where it is.
    for (apart, yaw) in [(60, 0), (40, 0x8000)] {
        let (come, _, cut) = sweep(apart, yaw, step);
        assert!(!cut && come < 1.0, "came {come} m toward one {apart} m off, cut: {cut}");
    }
}

#[test]
fn a_sweep_toward_somebody_who_is_suddenly_far_away_keeps_its_speed() {
    let mut world = duel(40);
    draw(&mut world);
    let swings =
        |world: &World| world.events.iter().any(|event| matches!(event.kind, EventKind::BladeSwung { strike: Strike::Sweep }));
    for _ in 0..60 {
        world.step(&[hold(Buttons::SHOULDERS), other(0, Buttons::default())]);
        if swings(&world) {
            break;
        }
    }
    assert!(swings(&world));
    // As when a mission puts somebody somewhere else.
    world.mechs[1].position = Vec3Fp::ints(0, 0, -3_500);
    for _ in 0..3 {
        world.step(&[Input::default(), other(0, Buttons::default())]);
    }
    let ahead = -world.mechs[0].velocity.z;
    assert!(ahead > world.tuning.sweep_speed / 2, "it goes at {ahead} m/s");
}

#[test]
fn a_sweep_cuts_missiles_out_of_the_air_and_not_light() {
    let left = |weapon: Weapon| {
        let mut world = duel(600);
        draw(&mut world);
        let at = world.mechs[0].middle() - Vec3Fp::ints(0, 0, 70);
        world.projectiles.push(Projectile {
            id: 9_000,
            weapon,
            mount: 1,
            owner: 1,
            target: None,
            decoy: None,
            committed: false,
            position: at,
            velocity: Vec3Fp::ints(0, 0, 250),
            age: 60,
            fuse: 0,
            passed: 0,
            upright: false,
            off: Vec3Fp::ZERO,
            power: Fp::ZERO,
        });
        let before = world.mechs[0].armor;
        run(&mut world, 60, |tick| {
            [hold(if tick < 2 { Buttons::SHOULDERS } else { Buttons::default() }), other(0, Buttons::default())]
        });
        assert!(world.projectiles.is_empty());
        world.mechs[0].armor == before
    };
    assert!(left(Weapon::Missile));
    assert!(!left(Weapon::Cannon));
}

#[test]
fn a_sweep_goes_through_a_whole_squad() {
    let mut world = World::for_battle(Arena::flat(2_000), Tuning::default(), [&[Loadout::default()], &[Loadout::default()]], 20);
    let first = world.mechs.len();
    let side = world.side(0);
    let foes: Vec<usize> = (first..world.crowd()).filter(|unit| world.side(*unit) != side).take(4).collect();
    world.step(&[hold(Buttons::BLADE), Input::default()]);
    for _ in 0..40 {
        world.step(&[Input::default(); 2]);
    }
    let here = world.mechs[0].position;
    let battle = world.battle.as_mut().unwrap();
    for (place, unit) in foes.iter().enumerate() {
        battle.troops[unit - first].position = here + Vec3Fp::ints(place as i32 * 8 - 12, 0, -14);
    }
    let mut events = Vec::new();
    for tick in 0..30 {
        world.step(&[hold(if tick < 2 { Buttons::SHOULDERS } else { Buttons::default() }), Input::default()]);
        events.extend(world.events.iter().copied());
    }
    assert!(cuts(&events).len() >= 3, "{:?}", cuts(&events));
}

#[test]
fn two_blades_in_a_duel_come_to_an_end() {
    // Bots that never put them away. Nobody may be able to hold out forever, and nobody dies at once.
    let ends = |seed: u32| {
        let mut world = fence(120);
        world.tuning = Tuning { blade_endless: Fp::ONE, ..tuning() };
        let mut bots = [0, 1].map(|index| Bot::new(seed * 2 + index as u32 + 1, world.mechs[index].aim_yaw).with_blade(100));
        let mut all = Vec::new();
        for tick in 0..60 * 480 {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
            all.extend(world.events.iter().copied());
            if world.mechs.iter().any(|mech| mech.kills > 0) {
                return (Some(tick), all);
            }
        }
        (None, all)
    };
    let mut times: Vec<u32> = Vec::new();
    let (mut blocked, mut broken, mut clashes, mut landed) = (0, 0, 0, 0);
    let mut held_out = 0;
    // A few long ones are down to luck, so it takes many to say anything.
    for seed in 0..80 {
        let (end, all) = ends(seed);
        held_out += usize::from(end.is_none());
        times.push(end.map_or(480, |tick| tick / 60));
        (blocked, broken, landed) = (blocked + blocks(&all), broken + breaks(&all), landed + cuts(&all).len());
        clashes += all.iter().filter(|event| matches!(event.kind, EventKind::Clash { .. })).count();
    }
    times.sort();
    println!("{times:?} s, {blocked} blocks, {broken} broken guards, {clashes} clashes, {landed} strikes that landed");
    assert_eq!(held_out, 0, "fights without an end");
    assert!(times[0] >= 3 && times[40] < 90 && times[70] < 180 && blocked > landed / 2 && broken > 0 && clashes > 0);
}

#[test]
fn an_unused_blade_leaves_no_trace() {
    let mut world = duel(400);
    let sum = world.checksum();
    world.tuning.blade_speed = fp_int(200);
    assert_eq!(world.checksum(), sum);
    world.mechs[0].blade.heat = Fp::DELTA;
    assert_ne!(world.checksum(), sum);
}

/// A minute of two mechs that do nothing but draw, strike and dash, twice, and from a copy.
#[test]
fn a_fight_with_blades_is_the_same_every_time() {
    let play = |world: &mut World, bots: &mut [Bot; 2], ticks: u32| {
        for _ in 0..ticks {
            let inputs = [0, 1].map(|index| bots[index].think(world, index));
            world.step(&inputs);
        }
    };
    let bots = || [Bot::new(1, 0).with_blade(100), Bot::new(2, 0x8000).with_blade(100)];
    let (mut world, mut ours) = (World::new(Arena::colony(), Tuning::default(), 2), bots());
    play(&mut world, &mut ours, 1_800);
    let (mut copy, mut theirs) = (world.clone(), ours.clone());
    play(&mut world, &mut ours, 1_800);
    play(&mut copy, &mut theirs, 1_800);
    assert_eq!(world.checksum(), copy.checksum());
}

/// How often a bot of one kind destroys one of another, over many duels.
fn score(fights: u32, eager: [u8; 2]) -> [f64; 5] {
    let (mut kills, mut lit, mut drawn, mut landed, mut swung) = ([0_u32; 2], 0_u32, 0_u32, 0_u32, 0_u32);
    let mut steps = 0_u32;
    for seed in 0..fights {
        let mut world = World::new(Arena::colony(), tuning(), 2);
        let mut bots =
            [0, 1].map(|index| Bot::new(seed * 2 + index as u32 + 1, world.mechs[index].aim_yaw).with_blade(eager[index]));
        for _ in 0..60 * 180 {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
            steps += 1;
            lit += u32::from(world.mechs[0].blade.lit());
            for event in &world.events {
                match event.kind {
                    EventKind::BladeLit if event.mech == 0 => drawn += 1,
                    EventKind::Hit { weapon: Weapon::Blade, by: 0, .. } => landed += 1,
                    EventKind::BladeSwung { .. } if event.mech == 0 => swung += 1,
                    _ => {}
                }
            }
        }
        for (count, mech) in kills.iter_mut().zip(&world.mechs) {
            *count += u32::from(mech.kills);
        }
    }
    let share = f64::from(kills[0]) / f64::from(kills[0] + kills[1]).max(1.0);
    let minutes = f64::from(steps) / 3_600.0;
    [
        share,
        f64::from(lit) / f64::from(steps),
        f64::from(drawn) / minutes,
        f64::from(landed) / f64::from(swung.max(1)),
        f64::from(kills[0] + kills[1]) / minutes,
    ]
}

/// How bots fare that use the blade against ones that never do.
#[test]
#[ignore = "takes a minute; run it with --nocapture"]
fn balance_of_the_blade() {
    println!("eager   share of kills   time in it   drawn a minute   strikes that land   kills a minute");
    let rows = [[0, 0], [10, 0], [30, 0], [60, 0], [100, 0], [60, 60]];
    let runs = rows.map(|eager| std::thread::spawn(move || (eager, score(24, eager))));
    for run in runs {
        let (eager, [share, lit, drawn, landed, kills]) = run.join().unwrap();
        println!("{eager:?}   {:.0}%   {:.0}%   {drawn:.1}   {:.0}%   {kills:.2}", share * 100.0, lit * 100.0, landed * 100.0);
    }
}

#[test]
fn a_bot_draws_and_its_strikes_land() {
    let [_, lit, _, landed, _] = score(3, [60, 0]);
    assert!(lit > 0.03 && landed > 0.25, "in it {lit:.2} of the time, {landed:.2} of its strikes land");
}

#[test]
fn a_lunge_starts_toward_the_lock() {
    // Two enemies would need a battle, so here it only has to pick the one there is, and say so.
    let mut world = duel(100);
    draw(&mut world);
    let events = run(&mut world, 2, |_| [hold(Buttons::RIGHT_HAND), other(0, Buttons::default())]);
    assert!(events.iter().any(|event| event.kind == EventKind::BladeRaised { strike: Strike::Lunge }));
    assert_eq!(world.mechs[0].blade.target, Some(1));
    let gap = world.mechs[1].position - world.mechs[0].position;
    assert_eq!(yaw_of(gap.flat()), 0);
}

/// Numbers to try, as in `SET=blade_weak=150,blade_rest=5`.
fn tuning() -> Tuning {
    let mut tuning = Tuning::default();
    for pair in std::env::var("SET").unwrap_or_default().split(',').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').expect("NAME=VALUE");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// How often a minute a player without a blade is destroyed, and destroys a full mech, when every bot draws this readily.
/// The player is a bot that forgets the weapon in its left hand.
fn player_against(eager: u8, set_up: &(impl Fn() -> World + Sync)) -> [f64; 2] {
    let fight = |seed: u32| {
        let mut world = set_up();
        let mut bots: Vec<Bot> = (0..world.mechs.len())
            .map(|index| {
                Bot::new(seed * 31 + index as u32, world.mechs[index].aim_yaw).with_blade(if index == 0 { 0 } else { eager })
            })
            .collect();
        let mut pilot = world.mission.is_some().then(|| Pilot::new(seed));
        let (mut sums, mut ticks) = ([0_u32; 2], 0_u32);
        let ended = |world: &World| {
            world.battle.as_ref().is_some_and(|battle| battle.winner.is_some())
                || world.mission.as_ref().is_some_and(|mission| mission.outcome.is_some())
        };
        while ticks < 60 * 180 && !ended(&world) {
            let mut inputs: Vec<Input> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
            if let Some(pilot) = &mut pilot {
                inputs[0] = pilot.think(&world);
            }
            inputs[0].buttons = inputs[0].buttons.without(Buttons::LEFT_HAND);
            world.step(&inputs);
            ticks += 1;
            for event in &world.events {
                if let EventKind::Destroyed { by } = event.kind {
                    sums[0] += u32::from(event.mech == 0);
                    sums[1] += u32::from(by == 0 && event.mech != 0 && event.mech < world.mechs.len());
                }
            }
        }
        (sums, ticks)
    };
    let all: Vec<_> = std::thread::scope(|scope| {
        let running: Vec<_> = (1..=96).map(|seed| scope.spawn(move || fight(seed))).collect();
        running.into_iter().map(|one| one.join().unwrap()).collect()
    });
    let minutes = f64::from(all.iter().map(|(_, ticks)| ticks).sum::<u32>()) / 3_600.0;
    [0, 1].map(|which| f64::from(all.iter().map(|(sums, _)| sums[which]).sum::<u32>()) / minutes)
}

/// `cargo test --release -p mech-sim --test blades blade::player_table -- --ignored --nocapture`, with ONLY=easy,battle for some, and SET.
#[test]
#[ignore = "prints whether bots with a blade are harder on a player, to tune by"]
fn player_table() {
    let mech = Loadout::default();
    let only = std::env::var("ONLY").unwrap_or_default();
    let row = |name: &str, set_up: &(dyn Fn() -> World + Sync)| {
        if !only.is_empty() && !only.split(',').any(|one| one == name) {
            return;
        }
        let [without, with] = [0, 30].map(|eager| player_against(eager, &set_up));
        println!("{name:8} without {:.2} {:.2}   with {:.2} {:.2}", without[0], without[1], with[0], with[1]);
    };
    println!("a minute: the player is destroyed, and destroys");
    for level in Level::ALL {
        row(level.name(), &|| {
            let mut world = World::with_loadouts(Arena::colony(), tuning(), &[mech; 2]);
            world.set_level(1, level);
            world
        });
    }
    row("battle", &|| World::for_battle(Arena::colony(), tuning(), [&[mech; 3], &[mech; 3]], 15));
    for kind in MissionKind::ALL {
        row(kind.name(), &|| World::for_mission(kind, tuning(), mech, mech));
    }
}

/// Whether a lunge that is asked for now gets there, if both go on as they are told here.
fn gets_there(world: &World, orders: [Input; 2]) -> bool {
    let mut world = world.clone();
    let meets = |event: &Event| match event.kind {
        EventKind::Hit { weapon: Weapon::Blade, by, .. } | EventKind::Blocked { by, .. } => by == 0,
        kind => matches!(kind, EventKind::Clash { .. }),
    };
    run(&mut world, 45, |tick| {
        let buttons = if tick == 0 { Buttons::RIGHT_HAND } else { Buttons::default() };
        [Input { buttons, ..orders[0] }, orders[1]]
    })
    .iter()
    .any(meets)
}

#[test]
fn it_says_beforehand_whether_a_lunge_gets_there() {
    // Asked for again and again in the middle of fights: how many did not get there, and how many did.
    let (mut said, mut near) = ([0_u32; 2], [0_u32; 2]);
    for seed in 0..24 {
        let mut world = World::new(Arena::colony(), tuning(), 2);
        let mut bots = [100, 0].map(|eager| Bot::new(seed * 2 + 1 + u32::from(eager), 0).with_blade(eager));
        for tick in 0..60 * 60 {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            let blade = &world.mechs[0].blade;
            let free = blade.lit() && blade.strike.is_none() && blade.wait == 0 && world.mechs[0].stagger_ticks == 0;
            if tick % 11 == 0 && free && world.nearest_foe(0).is_some_and(|far| far <= world.tuning.lunge_reach) {
                // A dash out of its way is another matter: here the other one goes on as it did.
                let on = Buttons(inputs[1].buttons.0 & (Buttons::JUMP.0 | Buttons::BOOST.0));
                let lands = usize::from(gets_there(&world, [inputs[0], Input { buttons: on, ..inputs[1] }]));
                near[lands] += 1;
                said[lands] += u32::from(world.lunge_connects(0).is_some());
            }
            world.step(&inputs);
        }
    }
    println!("of all that were near enough {near:?}, and of those that it said would {said:?}");
    assert!(said[1] > 100 && said[0] * 15 < said[1], "{said:?} of {near:?}");
    assert!(near[0] > 20 && said[1] * 4 > near[1] * 3, "{said:?} of {near:?}");
}

#[test]
fn a_lunge_does_not_get_to_whoever_flees_fast() {
    // Well within its reach all the same.
    let mut world = duel(100);
    draw(&mut world);
    assert_eq!(world.lunge_connects(0), Some(1));
    world.mechs[1].velocity = Vec3Fp::ints(0, 0, -200);
    assert_eq!(world.lunge_connects(0), None);
    // Across its way is no trouble, and neither is a slower one.
    world.mechs[1].velocity = Vec3Fp::ints(150, 0, 0);
    assert_eq!(world.lunge_connects(0), Some(1));
    world.mechs[1].velocity = Vec3Fp::ints(0, 0, -60);
    assert_eq!(world.lunge_connects(0), Some(1));
}
