//! The greatsword: what its two blows reach and how to get out of their way, and the ace who has sworn not to draw it.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Ace, Alarm, Arena, Bot, Buttons, EventKind, Fp, Input, Loadout, Reaping, Slot, Solid, Stage, Stroke, Tuning, Vec3Fp, Vow,
    Weapon, World, fp_int,
};

fn swordsman() -> Loadout {
    let mut made = Loadout::default();
    made.set(Slot::RightHand, "vow").unwrap();
    made
}

/// One with a sword, and the standard mech so far in front of it, looking at it.
fn facing(far: i32, solids: Vec<Solid>) -> World {
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), solids, [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)]);
    World::with_loadouts(arena, Tuning::default(), &[swordsman(), Loadout::default()])
}

/// What came of one blow.
#[derive(Default, Debug)]
struct Seen {
    /// How often the other one was hit, and what they lost.
    hits: usize,
    lost: f64,
    /// Ticks between the first warning and the flash, and between that and the blow.
    raised: u32,
    flashed: u32,
    struck: usize,
    /// Splits in the ground.
    rifts: usize,
}

/// Locks, strikes once, and sees what comes of it. The other one does what `does` says, given how many ticks ago the
/// sword flashed.
fn once(world: &mut World, button: Buttons, does: impl Fn(Option<u32>) -> Input) -> Seen {
    let mut seen = Seen::default();
    let whole = world.mechs[1].armor;
    let mut flash = None;
    for tick in 0..230 {
        let pulled = (60..63).contains(&tick);
        let mine = Input { buttons: if pulled { button } else { Buttons::default() }, ..Input::default() };
        let theirs = does(flash);
        world.step(&[mine, Input { yaw: 0x8000_u16.wrapping_add(theirs.yaw), ..theirs }]);
        match world.reaping(0).map(|reaping| reaping.stage) {
            Some(Stage::Rises(_)) => seen.raised += 1,
            Some(Stage::Flashes(_)) => {
                assert_eq!(world.alarm(1), Some(Alarm { weapon: Weapon::Greatsword, now: true }));
                assert_eq!(world.alarm(0), None);
                seen.flashed += 1;
                flash = flash.or(Some(0));
            }
            _ => {}
        }
        flash = flash.map(|ticks| ticks + 1);
        for event in &world.events {
            match event.kind {
                EventKind::Hit { weapon: Weapon::Greatsword, .. } if event.mech == 1 => seen.hits += 1,
                EventKind::Launched { weapon: Weapon::Greatsword, .. } => seen.rifts += 1,
                EventKind::Reaped { .. } => seen.struck += 1,
                _ => {}
            }
        }
    }
    assert!(world.projectiles.is_empty(), "nothing runs on for ever");
    seen.lost = (whole - world.mechs[1].armor).to_num();
    seen
}

fn stands(_: Option<u32>) -> Input {
    Input::default()
}

/// Does this from so many ticks after the flash on.
fn then(after: u32, does: Input) -> impl Fn(Option<u32>) -> Input {
    move |flash| if flash.is_some_and(|ticks| ticks >= after) { does } else { Input::default() }
}

fn jumps() -> Input {
    Input { buttons: Buttons::JUMP, ..Input::default() }
}

fn dashes(right: i8, forward: i8) -> Input {
    Input { buttons: Buttons::QUICK_BOOST, move_right: right, move_forward: forward, ..Input::default() }
}

#[test]
fn both_blows_are_seen_coming_and_hit_whoever_stands_there() {
    for (button, far) in [(Buttons::RIGHT_HAND, 80), (Buttons::LEFT_HAND, 50)] {
        let seen = once(&mut facing(far, vec![]), button, stands);
        assert!(seen.raised > 20 && (11..=13).contains(&seen.flashed), "{seen:?}");
        assert!(seen.struck == 1 && seen.hits >= 1 && seen.lost > 450.0, "{seen:?}");
    }
}

#[test]
fn a_sweep_is_jumped_over_and_not_sidestepped() {
    let sweep = |does: Input| once(&mut facing(60, vec![]), Buttons::RIGHT_HAND, then(5, does));
    let jumped = sweep(jumps());
    assert!(jumped.struck == 1 && jumped.hits == 0, "{jumped:?}");
    let walked = sweep(Input { move_right: 127, ..Input::default() });
    assert_eq!(walked.hits, 1, "{walked:?}");
    // Too late is too late.
    let late = once(&mut facing(60, vec![]), Buttons::RIGHT_HAND, then(21, jumps()));
    assert_eq!(late.hits, 1, "{late:?}");
}

#[test]
fn a_cleave_is_stepped_out_of() {
    for far in [40, 90, 160] {
        let cleave = |does: Input| once(&mut facing(far, vec![]), Buttons::LEFT_HAND, then(5, does));
        assert!(cleave(Input::default()).hits > 0, "it reaches {far} m");
        for side in [127, -127] {
            let seen = cleave(dashes(side, 0));
            assert!(seen.rifts == 1 && seen.hits == 0, "from {far} m: {seen:?}");
        }
        // Straight back is still on its way.
        assert!(far > 40 || cleave(dashes(0, -127)).hits > 0, "from {far} m");
    }
}

/// The same with a long knife in each hand.
fn knives(far: i32) -> World {
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)]);
    let mut made = Loadout::default();
    made.set(Slot::RightHand, "misericords").unwrap();
    World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()])
}

#[test]
fn a_stab_is_stepped_out_of_and_crossed_knives_are_jumped_over() {
    let blow = |far, button, does: Input| once(&mut knives(far), button, then(7, does));
    for (button, far) in [(Buttons::RIGHT_HAND, 90), (Buttons::LEFT_HAND, 60)] {
        let seen = blow(far, button, Input::default());
        assert!(seen.struck == 1 && seen.hits == 1 && seen.rifts == 0, "{seen:?}");
        assert!(seen.raised > 10 && seen.flashed >= 12, "{seen:?}");
    }
    for side in [127, -127] {
        let seen = blow(90, Buttons::RIGHT_HAND, dashes(side, 0));
        assert!(seen.struck == 1 && seen.hits == 0, "a dash to the side: {seen:?}");
    }
    let seen = blow(60, Buttons::LEFT_HAND, jumps());
    assert!(seen.struck == 1 && seen.hits == 0, "a jump: {seen:?}");
}

/// Both blows of a lance go straight, and so far that nobody gets out of them backwards.
#[test]
fn a_lance_is_stepped_out_of_however_far_it_runs() {
    let lancer = |far: i32| {
        let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
        let mut made = Loadout::default();
        made.set(Slot::RightHand, "precedence").unwrap();
        World::with_loadouts(
            Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns),
            Tuning::default(),
            &[made, Loadout::default()],
        )
    };
    for (button, far, late, stroke) in
        [(Buttons::RIGHT_HAND, 80, 7, Stroke::Thrust), (Buttons::LEFT_HAND, 170, 14, Stroke::Charge)]
    {
        let blow = |does: Input| once(&mut lancer(far), button, then(late, does));
        let seen = blow(Input::default());
        assert!(seen.struck == 1 && seen.hits == 1 && seen.rifts == 0, "{stroke:?}: {seen:?}");
        for side in [127, -127] {
            let seen = blow(dashes(side, 0));
            assert!(seen.struck == 1 && seen.hits == 0, "{stroke:?}, a dash to the side: {seen:?}");
        }
        assert!(!stroke.is_jumped());
    }
}

#[test]
fn a_furnace_runs_faster_the_less_is_left_round_it() {
    let mut made = Loadout::default();
    made.set(Slot::Torso, "athanor").unwrap();
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -900), 0x8000)]);
    let mut world = World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()]);
    let whole = world.mechs[0].armor;
    let mut last = Fp::ZERO;
    for left in [1, 2, 6] {
        world.mechs[0].armor = whole / left;
        world.step(&[Input::default(), Input::default()]);
        let (kindled, fast) = (world.mechs[0].kindled(&world.rig(0).body), world.rig(0).body.boost_speed);
        assert!(fast > last && (kindled - (Fp::ONE - Fp::ONE / left)).abs() < Fp::lit("0.02"), "{left}: {kindled} {fast}");
        last = fast;
    }
    assert_eq!(world.mechs[1].kindled(&world.rig(1).body), 0);
}

#[test]
fn the_split_follows_the_ground_and_ends_at_a_wall() {
    // Over a low step it goes on, and through a wall it doesn't.
    for (high, hits) in [(2, true), (25, false)] {
        let step = Solid { min: Vec3Fp::ints(-60, 0, -100), max: Vec3Fp::ints(60, high, -70) };
        let mut world = facing(140, vec![step]);
        // It would never lock on through the wall.
        let seen = once(&mut world, Buttons::LEFT_HAND, stands);
        assert_eq!(seen.hits > 0, hits, "{high} m high: {seen:?}");
    }
}

#[test]
fn from_the_air_there_is_no_ground_to_split() {
    let mut world = facing(60, vec![]);
    let mut rifts = 0;
    for tick in 0..260 {
        let up = Input { buttons: Buttons::JUMP, ..Input::default() };
        let buttons = if (100..103).contains(&tick) { up.buttons.with(Buttons::LEFT_HAND) } else { up.buttons };
        world.step(&[Input { buttons, ..up }, Input { yaw: 0x8000, ..Input::default() }]);
        rifts += world.events.iter().filter(|event| matches!(event.kind, EventKind::Launched { .. })).count();
    }
    assert!(world.mechs[0].position.y > 20 && rifts == 0);
}

#[test]
fn there_is_one_blow_at_a_time_and_a_rest_after_it() {
    let mut world = facing(400, vec![]);
    let both = Buttons::RIGHT_HAND.with(Buttons::LEFT_HAND);
    let mut struck = Vec::new();
    for tick in 0..600 {
        world.step(&[Input { buttons: both, ..Input::default() }, Input::default()]);
        let busy = [Slot::RightHand, Slot::LeftHand].map(|slot| world.mechs[0].weapons[slot.mount()].windup > 0);
        assert!(!(busy[0] && busy[1]));
        struck.extend(world.events.iter().filter(|event| matches!(event.kind, EventKind::Reaped { .. })).map(|_| tick));
    }
    assert!(struck.len() >= 3 && struck.windows(2).all(|two| two[1] - two[0] > 110), "{struck:?}");
}

#[test]
fn a_sweep_knocks_missiles_out_of_the_air() {
    // It has to be done in time, or it goes out between them.
    let hits = |near_by: i32| {
        let mut world = facing(330, vec![]);
        let (mut hits, mut pulled) = (0, 0);
        for tick in 0..300 {
            let near =
                |shot: &mech_sim::Projectile| shot.owner == 1 && (shot.position - world.mechs[0].middle()).length() < near_by;
            let now = pulled < 3 && world.projectiles.iter().any(near);
            pulled += u32::from(now);
            let buttons = if now { Buttons::RIGHT_HAND } else { Buttons::default() };
            let launch = if (100..104).contains(&tick) { Buttons::SHOULDERS } else { Buttons::default() };
            // It looks away, so that it doesn't go anywhere but forward.
            world.step(&[Input { buttons, ..Input::default() }, Input { buttons: launch, yaw: 0x8000, ..Input::default() }]);
            let hit = |kind: &EventKind| matches!(kind, EventKind::Hit { weapon: Weapon::Missile, .. });
            hits += world.events.iter().filter(|event| event.mech == 0 && hit(&event.kind)).count();
        }
        hits
    };
    let (stood, swept) = (hits(0), (180..340).step_by(20).map(hits).min().unwrap());
    assert!(stood > 12 && swept * 3 < stood * 2, "{stood} hit whoever stood there, and {swept} whoever swept them away");
}

#[test]
fn whoever_is_staggered_loses_the_blow() {
    let mut world = facing(60, vec![]);
    let mut struck = 0;
    for tick in 0..160 {
        if tick == 80 {
            world.mechs[0].stagger_ticks = 20;
        }
        let buttons = if (60..63).contains(&tick) { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, Input { yaw: 0x8000, ..Input::default() }]);
        struck += world.events.iter().filter(|event| matches!(event.kind, EventKind::Reaped { .. })).count();
    }
    assert_eq!(struck, 0);
}

/// Penitent, arrived, and the standard mech so far in front of it.
fn sworn(far: i32) -> World {
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)]);
    let mut world = World::with_loadouts(arena, Tuning::default(), &[Loadout::default(), Loadout::default()]);
    world.cast(0, Ace::Penitent, &crate::common::forms(Ace::Penitent), 0);
    while world.rival(0).unwrap().arrives > 0 {
        world.step(&[Input::default(), Input { yaw: 0x8000, ..Input::default() }]);
    }
    world
}

#[test]
fn sealed_it_has_only_its_fists() {
    for (button, stroke, far) in [(Buttons::RIGHT_HAND, Stroke::Hook, 90), (Buttons::LEFT_HAND, Stroke::Slam, 40)] {
        let blow = |does: fn(Option<u32>) -> Input| {
            let mut world = sworn(far);
            assert_eq!(world.vow(0), Some(Vow::Sealed));
            let seen = once(&mut world, button, does);
            assert_eq!(seen.rifts, 0);
            seen
        };
        let stood = blow(stands);
        assert!(stood.hits == 1 && stood.lost > 100.0 && stood.lost < 400.0, "{stroke:?}: {stood:?}");
        let dodged = blow(if stroke.is_jumped() {
            |flash| if flash.is_some_and(|ticks| ticks >= 3) { jumps() } else { Input::default() }
        } else {
            |flash| if flash.is_some_and(|ticks| ticks >= 5) { dashes(127, 0) } else { Input::default() }
        });
        assert_eq!(dodged.hits, 0, "{stroke:?}: {dodged:?}");
    }
}

/// What one cannon bolt takes off it, from ahead or from behind.
fn bolt(world: &mut World, behind: bool) -> f64 {
    let whole = world.mechs[0].armor;
    let yaw = if behind { 0x8000 } else { 0 };
    for tick in 0..120 {
        let buttons = if (40..43).contains(&tick) { Buttons::LEFT_HAND } else { Buttons::default() };
        world.step(&[Input { yaw, ..Input::default() }, Input { buttons, yaw: 0x8000, ..Input::default() }]);
        // Only the one.
        if world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::Hit { .. })) {
            break;
        }
    }
    (whole - world.mechs[0].armor).to_num()
}

#[test]
fn folded_arms_take_half_of_what_comes_from_ahead() {
    let (ahead, behind) = (bolt(&mut sworn(150), false), bolt(&mut sworn(150), true));
    assert!(ahead > 0.0 && (ahead * 2.0 - behind).abs() < 2.0, "{ahead} from ahead and {behind} from behind");
}

#[test]
fn at_half_armor_the_seals_burst_and_it_draws() {
    let mut world = sworn(50);
    let before = world.mechs[1].armor;
    world.mechs[0].armor = world.tuning_of(0).armor_max / 2 - Fp::ONE;
    let (mut broke, mut drawn) = (None, None);
    for tick in 0..120 {
        // It can't strike meanwhile, whatever it does.
        world.step(&[Input { buttons: Buttons::RIGHT_HAND, ..Input::default() }, Input { yaw: 0x8000, ..Input::default() }]);
        for event in world.events.iter().filter(|event| event.mech == 0) {
            match event.kind {
                EventKind::SealsBroke => broke = Some(tick),
                EventKind::SwordDrawn => drawn = Some(tick),
                EventKind::Reaped { .. } => assert!(drawn.is_some()),
                _ => {}
            }
        }
        if broke.is_some() && drawn.is_none() {
            assert!(matches!(world.vow(0), Some(Vow::Breaks(_))) && world.reaping(0).is_none());
        }
    }
    let (broke, drawn) = (broke.unwrap(), drawn.unwrap());
    assert!((70..100).contains(&(drawn - broke)), "{broke} to {drawn}");
    // Whoever was near was thrown back.
    assert!(world.mechs[1].position.z < -75 && world.mechs[1].armor < before);
    assert_eq!(world.vow(0), Some(Vow::Broken));
    let sweeps = |reaping: Reaping| reaping.stroke == Stroke::Sweep;
    assert!(world.reaping(0).is_some_and(sweeps) || world.mechs[0].weapons[0].wait > 0);
}

#[test]
fn the_vow_is_its_own_and_not_the_swords() {
    // Whoever has earned the sword has it in their hands.
    assert_eq!(facing(100, vec![]).vow(0), None);
}

#[test]
fn beaten_it_comes_back_sealed() {
    let mut world = sworn(300);
    let mut bots = [Bot::new(3, 0), Bot::new(5, 0x8000)];
    let (mut broke, mut back) = (0, 0);
    for _ in 0..60 * 120 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
        for event in world.events.iter().filter(|event| event.mech == 0) {
            match event.kind {
                EventKind::SealsBroke => broke += 1,
                EventKind::Respawned => {
                    back += 1;
                    assert_eq!(world.vow(0), Some(Vow::Sealed));
                }
                _ => {}
            }
        }
    }
    assert!(broke > 0 && back > 0 && broke >= back, "the seals broke {broke} times, and it came back {back} times");
}

#[test]
#[ignore = "prints how often each blow is struck and lands, to tune by"]
fn blows_table() {
    let whom = |ace: bool| {
        let mut count = std::collections::BTreeMap::<String, u32>::new();
        for seed in 0..6 {
            let made = if ace { crate::common::forms(Ace::Penitent)[0] } else { swordsman() };
            let mut world = World::with_loadouts(mech_sim::Place::Colony.arena(), Tuning::default(), &[made, Loadout::default()]);
            if std::env::var("CALM").is_ok() {
                world.tuning.bot_dodge = Fp::ZERO;
            }
            if ace {
                world.cast(0, Ace::Penitent, &[made], 0);
            }
            let mut bots = [Bot::new(seed * 7 + 1, 0), Bot::new(seed * 5 + 3, 0x8000)];
            let mut last = String::new();
            let mut away = [0.0; 2];
            for _ in 0..60 * 180 {
                let inputs = [0, 1].map(|index| bots[index].think(&world, index));
                world.step(&inputs);
                away[0] += (world.mechs[0].position - world.mechs[1].position).length().to_num::<f64>() / 60.0 / 180.0;
                for event in &world.events {
                    match event.kind {
                        EventKind::Reaped { stroke, .. } => {
                            last = format!("{stroke:?}");
                            let to = world.mechs[1].position - world.mechs[0].position;
                            println!(
                                "{stroke:?} gap {:.0} up {:.0} mine {:.0} dash {} hit {}",
                                to.flat().length().to_num::<f64>(),
                                to.y.to_num::<f64>(),
                                world.mechs[0].position.y.to_num::<f64>(),
                                world.mechs[1].dash_ticks,
                                world.events.iter().any(|e| matches!(e.kind, EventKind::Hit { weapon: Weapon::Greatsword, .. }))
                            );
                            *count.entry(last.clone()).or_default() += 1;
                        }
                        EventKind::Hit { weapon: Weapon::Greatsword, .. } => {
                            *count.entry(last.clone() + " hit").or_default() += 1
                        }
                        EventKind::Destroyed { .. } | EventKind::Withdrew { .. } => {
                            *count.entry(format!("beaten {}", event.mech)).or_default() += 1;
                        }
                        _ => {}
                    }
                }
            }
            *count.entry("metres".into()).or_default() += away[0] as u32 / 6;
        }
        count
    };
    println!("in 18 minutes, the ace {:?}\nand a bot with the sword {:?}", whom(true), whom(false));
}
