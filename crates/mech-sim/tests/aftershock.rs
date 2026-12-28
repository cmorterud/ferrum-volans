//! The fortress that walks, played headless.
#![allow(clippy::float_arithmetic)]

mod common;

use mech_sim::{
    Ace, Bot, Buttons, EventKind, FixtureKind, Fp, Gait, Giant, Input, Level, Loadout, MissionKind, Outcome, Pilot, PropKind,
    Slot, Solid, Stance, Tuning, Vec3Fp, Weapon, World, fp_int,
};

fn made_of(items: &[(Slot, &str)]) -> Loadout {
    let mut loadout = Loadout::default();
    items.iter().for_each(|(slot, id)| loadout.set(*slot, id).unwrap());
    loadout
}

/// The default mech, the heaviest, the lightest, one with guns that shoot straight and one with a cannon for
/// both hands.
fn mechs() -> [(&'static str, Loadout); 5] {
    let heavy = [
        (Slot::Torso, "rampart"),
        (Slot::Arms, "stonemason"),
        (Slot::Legs, "buttress"),
        (Slot::Engines, "thunderhead"),
        (Slot::RightHand, "daybreaker"),
        (Slot::Shoulders, "monsoon"),
        (Slot::LeftHand, "landslide"),
    ];
    let light = [(Slot::Torso, "crucible"), (Slot::Legs, "heron"), (Slot::Engines, "dragonfly")];
    [
        ("default", Loadout::default()),
        ("heavy", made_of(&heavy)),
        ("light", made_of(&light)),
        ("guns", made_of(&[(Slot::RightHand, "bellringer"), (Slot::LeftHand, "millstone")])),
        ("both hands", made_of(&[(Slot::RightHand, "daybreaker")])),
    ]
}

/// The seven that nobody builds. Most have one gun.
fn ready_made() -> [(&'static str, Loadout); 7] {
    ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"].map(|name| {
        let mut loadout = Loadout::default();
        let parts = [
            (Slot::Head, "head"),
            (Slot::Torso, "torso"),
            (Slot::Arms, "arms"),
            (Slot::Legs, "legs"),
            (Slot::Engines, "engines"),
            (Slot::RightHand, "gun"),
        ];
        parts.iter().for_each(|(slot, part)| loadout.set(*slot, &format!("{name}_{part}")).unwrap());
        loadout.set(Slot::Shoulders, "bare").unwrap();
        (name, loadout)
    })
}

/// What the tests that print play on: `LEVEL=hard` for another than normal.
fn asked() -> Level {
    std::env::var("LEVEL").ok().and_then(|name| Level::named(&name)).unwrap_or(Level::Normal)
}

/// As the game has it on this level, with whoever guards the hatch.
fn guarded(level: Level, tuning: Tuning, mech: Loadout) -> World {
    let mut world = World::for_mission(MissionKind::Aftershock, tuning, mech, Loadout::default());
    world.expect(1..2, Ace::Patience, &common::forms(Ace::Patience), 0, 0);
    world.set_mission_level(level);
    world.set_level(1, level);
    world
}

/// The tick that each goal was reached in, how much armor each cost, and how it all ended.
struct Run {
    goals: Vec<u32>,
    cost: [f32; 6],
    world: World,
}

fn play(level: Level, seed: u32, stubborn: bool, mech: Loadout, tuning: Tuning) -> Run {
    let mut world = guarded(level, tuning, mech);
    if std::env::var("STEADY").is_err() {
        world.mechs[0].position.x += fp_int(seed as i32 % 9 * 7 - 28);
    }
    let (mut pilot, mut guard) = (Pilot::new(seed), Bot::new(seed + 50, 0));
    pilot.stubborn = stubborn;
    let (mut goals, mut cost) = (Vec::new(), [0.0; 6]);
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 6 {
        // The simulation is the same every time, so each run looks about a little differently.
        let mut input = pilot.think(&world);
        input.yaw = input.yaw.wrapping_add((seed.wrapping_mul(world.tick / 20 + 7).wrapping_mul(2_654_435_761) >> 25) as u16 * 4);
        let (before, goal) = (world.mechs[0].armor, world.mission.as_ref().unwrap().goal);
        let other = guard.think(&world, 1);
        world.step(&[input, other]);
        cost[goal] += (before - world.mechs[0].armor).to_num::<f32>().max(0.0);
        goals.extend(world.events.iter().filter(|event| matches!(event.kind, EventKind::GoalReached { .. })).map(|_| world.tick));
    }
    Run { goals, cost, world }
}

/// Runs these seeds side by side, and gives how each ended.
fn ends(level: Level, seeds: std::ops::RangeInclusive<u32>, stubborn: bool, mech: Loadout) -> Vec<Run> {
    std::thread::scope(|scope| {
        let runs: Vec<_> = seeds.map(|seed| scope.spawn(move || play(level, seed, stubborn, mech, Tuning::default()))).collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    })
}

fn won(runs: &[Run]) -> usize {
    runs.iter().filter(|run| run.world.mission.as_ref().unwrap().outcome == Some(Outcome::Won)).count()
}

#[test]
fn it_can_be_won_with_any_mech() {
    for (name, mech) in mechs().into_iter().chain(ready_made()) {
        let runs = ends(Level::Normal, 1..=6, false, mech);
        assert!(won(&runs) >= 4, "{name}: won {}", won(&runs));
        // Nobody runs through it, and nobody has to take all evening.
        for run in runs.iter().filter(|run| run.goals.len() == 5) {
            assert!((70..240).contains(&(run.goals[4] / 60)), "{name}: {:?}", run.goals);
        }
    }
}

/// The one that `--mission aftershock --autotest` shows. If it no longer wins, controls.rs needs another seed.
#[test]
fn the_run_that_the_app_shows_is_won() {
    let mut world = aftershock();
    let (mut pilot, mut guard) = (Pilot::new(1), Bot::new(51, 0));
    while world.mission.as_ref().unwrap().outcome.is_none() {
        let inputs = [pilot.think(&world), guard.think(&world, 1)];
        world.step(&inputs);
    }
    println!("over at tick {}", world.tick);
    assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Won));
    // And it is seen from afar as it goes up.
    for _ in 0..60 * 9 {
        let inputs = [pilot.think(&world), guard.think(&world, 1)];
        world.step(&inputs);
    }
    let (middle, _, out) = world.giant_goes().unwrap();
    let far = (world.mechs[0].position - middle).length();
    assert!(world.mechs[0].alive() && far > 900 && far < 1_500 && out > far, "{far}");
}

#[test]
fn whoever_dodges_nothing_often_loses() {
    // In what a player has by then.
    let mechs = ready_made().into_iter().filter(|(name, _)| ["seawall", "skipjack", "cloudburst"].contains(name));
    let won = |level, stubborn| mechs.clone().map(|(_, mech)| won(&ends(level, 1..=20, stubborn, mech))).sum::<usize>();
    let (stubborn, careful) = (won(Level::Hard, true), won(Level::Hard, false));
    assert!(stubborn <= 48 && careful >= 50, "{stubborn} and {careful} of 60 on hard");
    // It is not meant to be hard on whoever didn't ask for that.
    let careful = won(Level::Normal, false);
    assert!(careful >= 54, "{careful} of 60 on normal");
}

#[test]
fn it_goes_the_same_way_every_time_and_from_any_moment_on() {
    let mut world = aftershock();
    let (mut pilot, mut guard) = (Pilot::new(1), Bot::new(51, 0));
    let mut goals = 0;
    for _ in 0..9 {
        let (mut copy, mut flown, mut other) = (world.clone(), pilot.clone(), guard.clone());
        for _ in 0..900 {
            let inputs = [pilot.think(&world), guard.think(&world, 1)];
            world.step(&inputs);
            let inputs = [flown.think(&copy), other.think(&copy, 1)];
            copy.step(&inputs);
            assert_eq!(world.checksum(), copy.checksum());
        }
        goals = world.mission.as_ref().unwrap().goal;
    }
    assert!(
        goals >= 3,
        "it got far enough to see something of it: {:?} {:?}",
        world.mechs[0],
        giant(&world).frame.own(world.mechs[0].position)
    );
}

fn aftershock() -> World {
    guarded(Level::Normal, Tuning::default(), Loadout::default())
}

fn giant(world: &World) -> &Giant {
    world.giant.as_ref().expect("it is there")
}

/// Breaks so many of those that still stand.
fn shatter(world: &mut World, kind: FixtureKind, count: usize) {
    let all = &mut world.mission.as_mut().unwrap().fixtures;
    all.iter_mut()
        .filter(|fixture| fixture.kind == kind && fixture.standing())
        .take(count)
        .for_each(|fixture| fixture.armor = Fp::ZERO);
}

/// One without its guns, so that only the fortress itself does anything.
fn unarmed() -> World {
    let mut world = aftershock();
    world.mission.as_mut().unwrap().fixtures.iter_mut().filter(|one| one.kind.is_gun()).for_each(|gun| gun.armor = Fp::ZERO);
    world
}

/// Steps with somebody who does this, and gives how much armor that cost. Looks at each tick.
fn wait(world: &mut World, ticks: u32, input: Input, mut look: impl FnMut(&World)) -> Fp {
    let mut cost = Fp::ZERO;
    for _ in 0..ticks {
        let whole = world.tuning_of(0).armor_max;
        world.mechs[0].armor = whole;
        world.step(&[input, Input::default()]);
        cost += whole - world.mechs[0].armor;
        look(world);
    }
    cost
}

/// Puts the player on it, at a place seen from its deck.
fn put(world: &mut World, own: Vec3Fp) {
    let at = giant(world).frame.place(own);
    let mech = &mut world.mechs[0];
    (mech.position, mech.velocity, mech.grounded) = (at, Vec3Fp::ZERO, false);
}

fn down(world: &mut World) {
    shatter(world, FixtureKind::Ankle, 3);
    wait(world, 60 * 12, Input::default(), |_| {});
    assert_eq!(giant(world).gait, Gait::Drags);
}

#[test]
fn whoever_stands_on_it_goes_along_and_stays_where_they_are() {
    let mut world = unarmed();
    put(&mut world, Vec3Fp::ints(60, 1, 120));
    wait(&mut world, 60, Input::default(), |_| {});
    let (own, z) = (giant(&world).frame.own(world.mechs[0].position), world.mechs[0].position.z);
    wait(&mut world, 60 * 10, Input::default(), |world| assert!(giant(world).carries(0) && world.mechs[0].grounded));
    let now = giant(&world).frame.own(world.mechs[0].position);
    assert!((now - own).length() < 1, "{own:?} {now:?}");
    assert!(world.mechs[0].position.z - z > 80, "it walks");
}

#[test]
fn moving_on_its_deck_is_like_moving_anywhere() {
    let far = |forward: i8| {
        let mut world = unarmed();
        put(&mut world, Vec3Fp::ints(-55, 1, 130));
        wait(&mut world, 60, Input::default(), |_| {});
        let from = giant(&world).frame.own(world.mechs[0].position);
        wait(&mut world, 50, Input { move_forward: forward, ..Input::default() }, |_| {});
        (giant(&world).frame.own(world.mechs[0].position) - from).z
    };
    let (ahead, back) = (far(127), far(-127));
    assert!(ahead < -8 && back > 8 && (ahead + back).abs() < 2, "{ahead} {back}");
}

#[test]
fn a_step_strikes_whoever_stands_near_it_and_not_whoever_is_in_the_air() {
    let lost = |high: i32| {
        let mut world = unarmed();
        let mut cost = Fp::ZERO;
        // Beside where it walks, so that the shoes themselves miss.
        for _ in 0..60 * 14 {
            let z = giant(&world).frame.at.z;
            let mech = &mut world.mechs[0];
            (mech.position, mech.velocity) = (Vec3Fp::new(fp_int(262), fp_int(high), z), Vec3Fp::ZERO);
            cost += wait(&mut world, 1, Input::default(), |_| {});
        }
        cost
    };
    assert!(lost(0) > 80, "{}", lost(0));
    assert_eq!(lost(30), 0);
}

#[test]
fn a_broken_spar_falls_outward_over_the_town_and_lies_there() {
    let mut world = unarmed();
    let houses = |world: &World| world.props.iter().filter(|prop| !prop.broken).count();
    let before = houses(&world);
    shatter(&mut world, FixtureKind::Ankle, 1);
    let mut fell = None;
    wait(&mut world, 60 * 12, Input::default(), |world| {
        fell = fell.or(world.events.iter().find_map(|event| match event.kind {
            EventKind::SparFell { from, to } => Some((from, to)),
            _ => None,
        }));
    });
    let (from, to) = fell.expect("it came down");
    // The first is on the left.
    assert!(to.x < from.x - fp_int(550), "{from:?} {to:?}");
    assert!(houses(&world) < before, "it fell on something");
    assert!(giant(&world).spars[0].fell && giant(&world).gait == Gait::Walks);
    // It stops whoever runs into it, and can be stood on.
    let middle = Vec3Fp::up(fp_int(60)).with_flat((from + (to - from).scaled(Fp::ONE / 2)).flat());
    let touched = giant(&world).first_touch(middle, Vec3Fp::ints(0, -60, 0)).expect("it is there");
    assert!(touched * 60 > 15 && touched * 60 < 45, "{touched}");
    world.mechs[0].position = middle;
    wait(&mut world, 60 * 4, Input::default(), |_| {});
    assert!(world.mechs[0].grounded && world.mechs[0].position.y > 20, "{:?}", world.mechs[0].position);
}

/// Somebody who comes down on one of its feet stands there, and gets their energy back.
#[test]
fn its_feet_can_be_stood_on() {
    let mut world = unarmed();
    let spar = |world: &World| giant(world).spars.iter().position(|spar| spar.swing == 0 && spar.foot.x > 0).unwrap();
    let foot = giant(&world).spars[spar(&world)].foot;
    world.mechs[0].position = foot + Vec3Fp::ints(26, 18, 0);
    world.mechs[0].energy = fp_int(20);
    wait(&mut world, 60 * 2, Input::default(), |_| {});
    let mech = &world.mechs[0];
    assert!(
        mech.grounded && mech.position.y > 8 && mech.position.y < 18 && mech.energy > 60,
        "{:?} {}",
        mech.position,
        mech.energy
    );
}

#[test]
fn it_goes_down_on_its_keel_and_then_heaves() {
    let mut world = unarmed();
    let mut told = Vec::new();
    shatter(&mut world, FixtureKind::Ankle, 3);
    wait(&mut world, 60 * 9, Input::default(), |world| told.extend(world.events.iter().map(|event| event.kind)));
    assert!(told.iter().any(|kind| matches!(kind, EventKind::GiantDown { .. })));
    assert!((giant(&world).frame.at.y - fp_int(158)).abs() < 8, "{}", giant(&world).frame.at.y);
    // Whoever stands there is thrown off, and whoever is in the air at that moment is not.
    let shaken = |jumps: bool| {
        let mut world = world.clone();
        put(&mut world, Vec3Fp::ints(60, 1, 120));
        let mut shaken = false;
        for _ in 0..60 * 12 {
            let close = giant(&world).heave.is_some_and(|left| left < 20);
            let buttons = if jumps && close { Buttons::JUMP } else { Buttons::default() };
            wait(&mut world, 1, Input { buttons, ..Input::default() }, |world| {
                shaken |= world.events.iter().any(|event| matches!(event.kind, EventKind::ShakenOff));
            });
        }
        shaken
    };
    assert!(shaken(false) && !shaken(true));
}

#[test]
fn whoever_guards_the_hatch_reels_when_it_heaves_and_can_not_shield_themselves() {
    let mut world = unarmed();
    down(&mut world);
    shatter(&mut world, FixtureKind::Lock, 3);
    let mut guard = Bot::new(3, 0);
    let (mut near, mut reels) = (0, 0);
    for _ in 0..60 * 60 {
        let whole = [0, 1].map(|index| world.tuning_of(index).armor_max);
        (world.mechs[0].armor, world.mechs[1].armor) = (whole[0], whole[1]);
        put(&mut world, Vec3Fp::ints(60, 40, 120));
        let input = guard.think(&world, 1);
        world.step(&[Input::default(), input]);
        let own = giant(&world).frame.own(world.mechs[1].position);
        // Not while they are still on the way down to it.
        if world.events.iter().any(|event| matches!(event.kind, EventKind::Heaves)) && own.z.abs() < 250 && own.y < 80 {
            near += 1;
            reels += usize::from(world.mechs[1].stagger_ticks > 90 && world.mechs[1].ward().is_none());
        }
    }
    assert!(near >= 4 && reels == near, "{reels} of {near}");
}

#[test]
fn the_hall_opens_and_lets_out_again_and_then_all_of_it_goes_up() {
    let mut world = unarmed();
    down(&mut world);
    let shaft =
        |world: &World| giant(world).first_touch(giant(world).frame.place(Vec3Fp::ints(0, 160, -90)), Vec3Fp::ints(0, -200, 0));
    assert!(shaft(&world).is_some() && !giant(&world).hatch);
    shatter(&mut world, FixtureKind::Lock, 3);
    // Somebody comes down on the deck to guard it.
    wait(&mut world, 60 * 9, Input::default(), |_| {});
    let guard = giant(&world).frame.own(world.mechs[1].position);
    assert!(world.mechs[1].alive() && guard.y > -5 && guard.flat().length() < 250, "{guard:?}");
    assert!(shaft(&world).is_some() && !giant(&world).hatch);
    world.mechs[1].armor = fp_int(300);
    wait(&mut world, 5, Input::default(), |_| {});
    assert!(!world.mechs[1].alive() && shaft(&world).is_none() && giant(&world).hatch);
    // Down the shaft, by falling.
    put(&mut world, Vec3Fp::ints(0, 140, -90));
    wait(&mut world, 60 * 9, Input::default(), |_| {});
    assert!(giant(&world).holds(world.mechs[0].position), "{:?}", giant(&world).frame.own(world.mechs[0].position));
    assert_eq!(world.mission.as_ref().unwrap().goal, 4);
    // Its fire goes round, low and high by turns, and burns whoever doesn't mind it.
    put(&mut world, Vec3Fp::ints(-70, -114, 30));
    let mut heights = [false; 2];
    let cost = wait(&mut world, 60 * 20, Input::default(), |world| {
        if giant(world).beams().is_some() {
            heights[usize::from(giant(world).high)] = true;
        }
    });
    assert!(cost > 200 && heights == [true; 2], "{cost} {heights:?}");
    shatter(&mut world, FixtureKind::Furnace, 1);
    wait(&mut world, 2, Input::default(), |_| {});
    assert!(giant(&world).gate && giant(&world).fuse.is_some());
    // Too slow.
    let mut late = world.clone();
    wait(&mut late, 60 * 17, Input::default(), |_| {});
    assert_eq!(late.mission.as_ref().unwrap().outcome, Some(Outcome::Lost));
    // And far enough away.
    world.mechs[0].position = giant(&world).frame.at + Vec3Fp::ints(0, 0, 1_000);
    wait(&mut world, 60 * 17, Input::default(), |_| {});
    assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Won));
    assert!(!giant(&world).stands() && world.mechs[0].alive());
}

/// The fortress with one leg gone and its main gun about to fire at whoever stands there.
fn provoked(at: Vec3Fp) -> World {
    let mut world = unarmed();
    shatter(&mut world, FixtureKind::Ankle, 1);
    while !giant(&world).maw.burns() {
        let mech = &mut world.mechs[0];
        (mech.position, mech.velocity) = (at, Vec3Fp::ZERO);
        wait(&mut world, 1, Input::default(), |_| {});
        assert!(world.tick < 60 * 30);
    }
    world
}

/// How much its main gun costs somebody who does this, and how many towers and houses it leaves.
fn burnt(mut world: World, input: impl Fn(&World) -> Input) -> (Fp, [usize; 2]) {
    let mut cost = Fp::ZERO;
    while giant(&world).maw.burns() {
        let input = input(&world);
        cost += wait(&mut world, 1, input, |_| {});
    }
    let gone =
        |kind| (world.arena.props().iter().zip(&world.props)).filter(|(prop, state)| prop.kind == kind && state.broken).count();
    (cost, [gone(PropKind::Tower), gone(PropKind::House)])
}

/// Somewhere in front of it with nothing between there and its gun, nor beside that.
fn open_ground(world: &World) -> Vec3Fp {
    let port = giant(world).port();
    let props = world.arena.props();
    let places =
        (0..400).map(|index| Vec3Fp::new(fp_int(index % 20 * 40 - 380), Fp::ZERO, port.z + fp_int(240 + index / 20 * 30)));
    let mut free = places.filter(|at| {
        let around = props.iter().all(|prop| prop.kind != PropKind::Tower || (prop.solid.middle() - *at).flat().length() > 120);
        let way = *at + Vec3Fp::up(fp_int(9)) - port;
        let line = (0..200).map(|step| port + way.scaled(Fp::from_num(step) / 200));
        let within = |at: Fp, min: Fp, max: Fp| at >= min && at <= max;
        let inside = |one: &Solid, at: Vec3Fp| {
            within(at.x, one.min.x, one.max.x) && within(at.y, one.min.y, one.max.y) && within(at.z, one.min.z, one.max.z)
        };
        around && { line }.all(|at| !props.iter().any(|prop| inside(&prop.solid, at)))
    });
    free.next().expect("there are streets")
}

#[test]
fn it_stops_for_whoever_breaks_a_leg_and_burns_a_trench_to_them() {
    let open = open_ground(&aftershock());
    let world = provoked(open);
    let stood = giant(&world).left_to_go();
    // Its joints are shut meanwhile.
    let ankles = || world.fixtures().iter().filter(|fixture| fixture.kind == FixtureKind::Ankle && fixture.standing());
    assert!(ankles().count() == 5 && ankles().all(|ankle| ankle.shut));
    let (cost, _) = burnt(world.clone(), |_| Input::default());
    assert!(cost >= world.tuning.maw_damage, "it finds whoever stands still: {cost}");
    let mut world = world;
    while giant(&world).maw.is_out() {
        wait(&mut world, 1, Input::default(), |_| {});
    }
    assert!((giant(&world).left_to_go() - stood).abs() < 6, "it stood still for that");
    wait(&mut world, 60 * 8, Input::default(), |_| {});
    assert!((giant(&world).left_to_go() - stood).abs() > 6, "and walks on");
}

#[test]
fn a_tower_holds_its_beam_up_and_then_falls() {
    let world = aftershock();
    let port = giant(&world).port();
    let props = world.arena.props();
    let hidden = props.iter().filter(|prop| prop.kind == PropKind::Tower).filter_map(|prop| {
        let middle = prop.solid.middle().flat();
        let wide = (prop.solid.max.x - prop.solid.min.x).max(prop.solid.max.z - prop.solid.min.z);
        let behind = Vec3Fp::ZERO.with_flat(middle + (middle - port.flat()).normalized().scaled(wide / 2 + fp_int(30)));
        let free = props.iter().all(|other| (other.solid.middle() - behind).flat().length() > 60 || std::ptr::eq(other, prop));
        (free && behind.z > port.z + fp_int(150)).then_some(behind)
    });
    let costs: Vec<_> = hidden.take(4).map(|at| burnt(provoked(at), |_| Input::default())).collect();
    assert!(!costs.is_empty());
    let safe = costs.iter().filter(|(cost, _)| *cost == 0).count();
    assert!(safe * 2 >= costs.len(), "{costs:?}");
    assert!(costs.iter().any(|(_, [towers, _])| *towers > 0), "{costs:?}");
}

#[test]
fn it_can_not_point_under_its_own_hull() {
    let world = aftershock();
    let at = giant(&world).frame.at;
    let (cost, _) = burnt(provoked(Vec3Fp::new(Fp::ZERO, Fp::ZERO, at.z)), |_| Input::default());
    assert_eq!(cost, 0);
}

#[test]
fn a_blade_breaks_a_joint_with_one_stroke() {
    let mut world = unarmed();
    let first = world.first_fixture();
    assert_eq!(world.fixtures()[0].kind, FixtureKind::Ankle);
    world.mechs[0].blade.stance = Stance::Drawn;
    let mut strokes = 0;
    for _ in 0..60 * 6 {
        let joint = world.fixtures()[0].clone();
        if !joint.standing() {
            break;
        }
        // In front of it, in the air, with the blade out.
        let at = joint.muzzle() + Vec3Fp::ints(0, -9, 27);
        let mech = &mut world.mechs[0];
        (mech.position, mech.velocity, mech.aim_yaw) = (at, Vec3Fp::ZERO, 0);
        let buttons = if world.tick % 40 < 4 { Buttons::RIGHT_HAND } else { Buttons::default() };
        wait(&mut world, 1, Input { buttons, ..Input::default() }, |world| {
            strokes +=
                world.events.iter().filter(|event| matches!(event.kind, EventKind::Hit { .. }) && event.mech == first).count();
        });
    }
    assert!(!world.fixtures()[0].standing() && strokes <= 1, "{strokes}");
}

#[test]
fn one_magazine_of_slugs_breaks_a_joint() {
    let rifle = ready_made().into_iter().find(|mech| mech.0 == "skipjack").unwrap().1;
    let mut world = guarded(Level::Normal, Tuning::default(), rifle);
    let mut pilot = Pilot::new(1);
    // How many hit each of what stands there, until the first joint gives way.
    let mut hits = std::collections::BTreeMap::new();
    let broken = loop {
        let input = pilot.think(&world);
        let mut fell = None;
        wait(&mut world, 1, input, |world| {
            for event in &world.events {
                match event.kind {
                    EventKind::Hit { weapon: Weapon::Slug, .. } => *hits.entry(event.mech).or_insert(0) += 1,
                    EventKind::Destroyed { by: 0 } => fell = Some(event.mech),
                    _ => {}
                }
            }
        });
        if world.mission.as_ref().unwrap().left() == Some((3, 2)) {
            break fell.expect("it has just gone");
        }
        assert!(world.tick < 60 * 60);
    };
    assert_eq!(hits[&broken], 6);
}

#[test]
fn it_is_lost_when_the_fortress_gets_to_the_city() {
    let mut world = unarmed();
    let mut seconds = 0;
    while world.mission.as_ref().unwrap().outcome.is_none() {
        wait(&mut world, 60, Input::default(), |_| {});
        seconds += 1;
        assert!(seconds < 400, "{}", giant(&world).left_to_go());
    }
    assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Lost));
    assert!(seconds > 120 && giant(&world).arrived(), "{seconds}");
}

/// A gun that hangs in the air looks like a mistake.
#[test]
fn every_gun_and_lock_is_on_something() {
    let world = aftershock();
    let giant = giant(&world);
    let near = |at: Vec3Fp, down: i32| giant.first_touch(at + Vec3Fp::ints(0, 4, 0), Vec3Fp::ints(0, down, 0)).is_some();
    for fixture in &world.mission.as_ref().unwrap().fixtures {
        if fixture.kind.is_gun() || fixture.kind == FixtureKind::Lock {
            // Those under it hang from it.
            let own = giant.frame.own(fixture.position);
            assert!(near(fixture.position, -8) || near(fixture.position, 26), "{:?} at {own:?}", fixture.kind);
        }
    }
}

/// How it goes over many runs with each of them. For balancing by hand, with SET="ankle_armor=3000 heave_damage=200".
#[test]
#[ignore = "prints, and takes a while"]
fn how_it_goes() {
    let mut tuning = Tuning::default();
    for pair in std::env::var("SET").unwrap_or_default().split_whitespace() {
        let (name, value) = pair.split_once('=').expect("name=value");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    // One that dodges nothing, and then all of them with a pilot who does.
    let stubborn = [("default, stubborn", Loadout::default(), true)];
    for (name, mech, stubborn) in
        stubborn.into_iter().chain(mechs().into_iter().chain(ready_made()).map(|(name, mech)| (name, mech, false)))
    {
        if std::env::var("ONLY").is_ok_and(|only| !only.split(',').any(|one| one == name)) {
            continue;
        }
        let runs = std::thread::scope(|scope| {
            let part = |part: u32| {
                scope
                    .spawn(move || (1..=15).map(|run| play(asked(), part * 15 + run, stubborn, mech, tuning)).collect::<Vec<_>>())
            };
            let parts: Vec<_> = (0..4).map(part).collect();
            parts.into_iter().flat_map(|part| part.join().unwrap()).collect::<Vec<_>>()
        });
        let mission = |run: &Run| run.world.mission.clone().unwrap();
        let won: Vec<_> = runs.iter().filter(|run| mission(run).outcome == Some(Outcome::Won)).collect();
        let mean = |of: &dyn Fn(&Run) -> f32| won.iter().map(|run| of(run)).sum::<f32>() / won.len().max(1) as f32;
        let lost_at: Vec<_> = (0..6).map(|goal| runs.iter().filter(|run| run.goals.len() == goal).count()).collect();
        let times: Vec<_> = (0..6).map(|goal| (mean(&|run| run.goals[goal] as f32 / 60.0)).round()).collect();
        let cost: Vec<_> = (0..6).map(|goal| mean(&|run| run.cost[goal]).round()).collect();
        println!(
            "{name}: won {} of {}, lost at each goal {lost_at:?} ({} of them in the city or too late out). When won: goals at {times:?} s, armor lost {cost:?}, {:.0} m to the city",
            won.len(),
            runs.len(),
            runs.iter().filter(|run| mission(run).outcome == Some(Outcome::Lost) && run.world.mechs[0].armor > 0).count(),
            mean(&|run| run.world.giant.as_ref().unwrap().left_to_go().to_num()),
        );
    }
}

#[test]
#[ignore = "prints"]
fn trace() {
    let seed = std::env::var("SEED").map_or(1, |seed| seed.parse().expect("a number"));
    let name = std::env::var("MECH").unwrap_or("default".into());
    let mech = mechs().into_iter().chain(ready_made()).find(|mech| mech.0 == name).expect("one of them").1;
    let mut world = guarded(asked(), Tuning::default(), mech);
    if std::env::var("STEADY").is_err() {
        world.mechs[0].position.x += fp_int(seed as i32 % 9 * 7 - 28);
    }
    let (mut pilot, mut guard) = (Pilot::new(seed), Bot::new(seed + 50, 0));
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 400 {
        let mut input = pilot.think(&world);
        if std::env::var("STEADY").is_err() {
            input.yaw =
                input.yaw.wrapping_add((seed.wrapping_mul(world.tick / 20 + 7).wrapping_mul(2_654_435_761) >> 25) as u16 * 4);
        }
        let other = guard.think(&world, 1);
        world.step(&[input, other]);
        let giant = world.giant.as_ref().unwrap();
        for event in &world.events {
            if !matches!(
                event.kind,
                EventKind::Launched { .. }
                    | EventKind::Burst { .. }
                    | EventKind::Footfall { .. }
                    | EventKind::SparLifts { .. }
                    | EventKind::Landed { .. }
                    | EventKind::Jumped
                    | EventKind::NearMiss { .. }
                    | EventKind::PropBroken { .. }
                    | EventKind::PropHit { .. }
                    | EventKind::MawCarves { .. }
            ) && (event.mech == 0 || !matches!(event.kind, EventKind::Hit { .. } | EventKind::Blasted { .. }))
            {
                println!("{:7.2} {} {:?}", world.tick as f32 / 60.0, event.mech, event.kind);
            }
        }
        if world.tick.is_multiple_of(120) {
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
    println!("{:?} after {}", world.mission.as_ref().unwrap().outcome, world.tick / 60);
}

#[test]
#[ignore = "prints"]
fn lost() {
    let name = std::env::var("MECH").unwrap_or("default".into());
    let mech = mechs().into_iter().chain(ready_made()).find(|mech| mech.0 == name).expect("one of them").1;
    for seed in 1..=60 {
        let run = play(asked(), seed, false, mech, Tuning::default());
        if run.goals.len() < 6 {
            let (giant, mech) = (run.world.giant.as_ref().unwrap(), &run.world.mechs[0]);
            let armor = mech.armor;
            println!(
                "{seed}: armor {armor} {:?} own {:?} at {:?} {:?} {:?}",
                run.goals,
                giant.frame.own(mech.position),
                mech.position,
                giant.gait,
                giant.frame.at
            );
        }
    }
}
