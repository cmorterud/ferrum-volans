//! What happens once somebody is inside the fortress of Landfall. How they get there is in `mission.rs`.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    BRACE_LANDS, Bot, Buttons, Dynamo, EventKind, Fixture, FixtureKind, Fp, Input, LIGHT_SPLASHES, Level, Loadout, MissionKind,
    Outcome, Pilot, Solid, Troop, TroopKind, Tuning, Vec3Fp, World, fp_int, quarter,
};

/// The numbers as somebody plays with them, with what is changed by hand: SET="brace_armor=800".
fn tuning() -> Tuning {
    let mut tuning = Tuning::default();
    let set = std::env::var("SET").unwrap_or_default();
    for pair in ["topple_on=1", "nerve_on=1", "grab_on=1"].into_iter().chain(set.split_whitespace()) {
        let (name, value) = pair.split_once('=').expect("name=value");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// The tick that each goal was reached in, and how it was then.
struct Run {
    world: World,
    goals: Vec<u32>,
    armor: Vec<f32>,
}

fn play(seed: u32) -> Run {
    let mech = Loadout::default();
    let mut world = World::for_mission(MissionKind::Landfall, tuning(), mech, mech);
    if let Ok(level) = std::env::var("LEVEL") {
        let level = Level::named(&level).expect("a level");
        world.set_mission_level(level);
        world.set_level(1, level);
    }
    world.mechs[0].position.x += fp_int(seed as i32 % 40 * 23 - 460);
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    let (mut goals, mut armor) = (Vec::new(), Vec::new());
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 400 {
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        if world.events.iter().any(|event| matches!(event.kind, EventKind::GoalReached { .. })) {
            goals.push(world.tick);
            armor.push(world.mechs[0].armor.to_num());
        }
    }
    Run { world, goals, armor }
}

/// How it goes over many runs. For balancing by hand.
#[test]
#[ignore = "prints, and takes a while"]
fn how_it_goes() {
    let runs = std::thread::scope(|scope| {
        let part = |part: u32| scope.spawn(move || (1..=15).map(|run| play(part * 15 + run)).collect::<Vec<_>>());
        let parts: Vec<_> = (0..4).map(part).collect();
        parts.into_iter().flat_map(|part| part.join().unwrap()).collect::<Vec<_>>()
    });
    let won: Vec<_> = runs.iter().filter(|run| run.goals.len() == 5).collect();
    let middle = |mut all: Vec<f32>| {
        all.sort_by(f32::total_cmp);
        all.get(all.len() / 2).copied().unwrap_or_default().round()
    };
    let lost: Vec<_> = (0..5).map(|goal| runs.iter().filter(|run| run.goals.len() == goal).count()).collect();
    for (index, run) in runs.iter().enumerate().filter(|(_, run)| run.world.mission.as_ref().unwrap().outcome.is_none()) {
        println!("run {} hangs at goal {}: {:?}", index + 1, goal(&run.world), run.world.mechs[0].position);
    }
    let stuck = runs.iter().filter(|run| run.world.mission.as_ref().unwrap().outcome.is_none()).count();
    let times: Vec<_> = (0..5).map(|goal| middle(won.iter().map(|run| run.goals[goal] as f32 / 60.0).collect())).collect();
    let armor: Vec<_> = (0..5).map(|goal| middle(won.iter().map(|run| run.armor[goal]).collect())).collect();
    println!(
        "won {} of {}, lost at each goal {lost:?}, {stuck} never ended. When won: goals at {times:?} s with armor {armor:?}",
        won.len(),
        runs.len()
    );
}

/// Inside the gate, at this place, with the first goal behind it. Nobody else gets in the way.
fn inside(at: Vec3Fp) -> World {
    let mech = Loadout::default();
    let mut world = World::for_mission(MissionKind::Landfall, tuning(), mech, mech);
    world.mechs[0].position = Vec3Fp::ints(0, 40, -5_200);
    world.step(&[Input::default(), Input::default()]);
    assert_eq!(goal(&world), 1);
    put(&mut world, at);
    world
}

fn goal(world: &World) -> usize {
    world.mission.as_ref().unwrap().goal
}

/// Stands the player here, whole, and nobody of the other side anywhere near.
fn put(world: &mut World, at: Vec3Fp) {
    let me = &mut world.mechs[0];
    (me.position, me.velocity, me.armor, me.energy) = (at, Vec3Fp::ZERO, fp_int(2_400), fp_int(100));
    world.battle.as_mut().unwrap().troops.iter_mut().for_each(|troop| troop.down_ticks = 600);
}

/// The places in the list of units of all fixtures of a kind.
fn all(world: &World, kind: FixtureKind) -> Vec<usize> {
    let first = world.first_fixture();
    let kinds = world.fixtures().iter().enumerate().filter(|(_, fixture)| fixture.kind == kind);
    kinds.map(|(index, _)| first + index).collect()
}

fn fixture(world: &World, unit: usize) -> &Fixture {
    &world.fixtures()[unit - world.first_fixture()]
}

fn told(world: &World, wanted: impl Fn(&EventKind) -> bool) -> bool {
    world.events.iter().any(|event| wanted(&event.kind))
}

/// The west dynamo, and a place beside it from where +90 degrees is straight at it.
const DYNAMO: Vec3Fp = Vec3Fp::ints(-890, 28, -5_560);
const WEST: u16 = 0x4000;

/// Brings the mast beside a dynamo down on it.
fn fell_on(world: &mut World, dynamo: usize) {
    let to = fixture(world, dynamo).position.flat();
    let near = |mark: &usize| {
        let at = world.arena.landmarks[*mark].blocks[0].middle().flat();
        (to - at).length() < fp_int(120)
    };
    let mast = (0..world.arena.landmarks.len()).find(near).expect("each has one beside it");
    let from = world.arena.landmarks[mast].blocks[0].middle().flat();
    world.fell(0, mast, (to - from).normalized());
}

#[test]
fn the_gate_comes_down_behind_whoever_got_in() {
    let mech = Loadout::default();
    let mut world = World::for_mission(MissionKind::Landfall, tuning(), mech, mech);
    let shut = |world: &World| {
        let way = |solid: &Solid| {
            solid.min.x < 0 && solid.max.x > 0 && solid.min.y < 30 && solid.max.z < -4_900 && solid.min.z > -5_100
        };
        world.arena.solids.iter().any(way)
    };
    world.step(&[Input::default(), Input::default()]);
    assert!(!shut(&world) && world.keep().unwrap().gate.is_none());
    world.mechs[0].position = Vec3Fp::ints(0, 40, -5_200);
    // It is told once they are through, and comes down a tick later.
    let falls = (0..2).any(|_| {
        world.step(&[Input::default(), Input::default()]);
        told(&world, |kind| matches!(kind, EventKind::GateFell))
    });
    assert!(falls && shut(&world));
    assert!(world.keep().unwrap().gate.is_some());
}

#[test]
fn a_dynamo_strikes_before_it_opens_and_only_who_is_close_by() {
    for (off, struck) in [(90, true), (220, false)] {
        let beside = DYNAMO + Vec3Fp::ints(off, -14, 0);
        let mut world = inside(beside);
        let (mut armor, mut waited) = (None, 0);
        while !told(&world, |kind| matches!(kind, EventKind::DynamoStrikes)) {
            assert!(!matches!(world.keep().unwrap().dynamos[0], Dynamo::Open(_)), "it opened without a strike");
            put(&mut world, beside);
            armor = Some(world.mechs[0].armor);
            world.step(&[Input::default(), Input::default()]);
            waited += 1;
            assert!(waited < 60 * 6, "it never struck");
        }
        assert!(waited > 60, "there has to be time to get away");
        assert!(matches!(world.keep().unwrap().dynamos[0], Dynamo::Open(_)));
        // The level keeps some of it back.
        assert_eq!(armor.unwrap() - world.mechs[0].armor > tuning().dynamo_damage / 2, struck, "{off} m off");
    }
}

#[test]
fn hardly_anything_gets_through_a_shut_shell_and_everything_into_an_open_one() {
    let beside = DYNAMO + Vec3Fp::ints(200, -14, 0);
    let mut world = inside(beside);
    let dynamo = all(&world, FixtureKind::Dynamo)[0];
    // What came of all hits while it was shut, and while it was open: what they were good for and what they did.
    let mut sums = [[0.0_f32; 2]; 2];
    for tick in 0..60 * 30 {
        put(&mut world, beside);
        let open = matches!(world.keep().unwrap().dynamos[0], Dynamo::Open(_));
        let before = fixture(&world, dynamo).armor;
        let buttons = if tick % 30 < 20 { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[Input { yaw: WEST, pitch: 0x0200, buttons, ..Input::default() }, Input::default()]);
        if !fixture(&world, dynamo).standing() {
            break;
        }
        let hits = world.events.iter().filter(|event| event.mech == dynamo);
        let good = hits
            .filter_map(|event| if let EventKind::Hit { damage, .. } = event.kind { Some(damage.to_num::<f32>()) } else { None });
        let sum = &mut sums[usize::from(open)];
        sum[0] += good.sum::<f32>();
        sum[1] += (before - fixture(&world, dynamo).armor).to_num::<f32>();
    }
    let [shut, open] = sums;
    assert!(shut[0] > 0.0 && shut[1] < shut[0] * 0.2, "{shut:?}");
    assert!(!fixture(&world, dynamo).standing() || open[1] > open[0] * 0.8 && open[0] > 0.0, "{open:?}");
}

#[test]
fn a_blade_goes_through_the_shell_at_any_time() {
    let mut world = inside(DYNAMO + Vec3Fp::ints(29, 0, 0));
    let dynamo = all(&world, FixtureKind::Dynamo)[0];
    for tick in 0..60 * 4 {
        let buttons = match tick {
            0 => Buttons::BLADE,
            tick if tick % 30 < 4 => Buttons::RIGHT_HAND,
            _ => Buttons::default(),
        };
        world.mechs[0].armor = fp_int(2_400);
        world.step(&[Input { yaw: WEST, buttons, ..Input::default() }, Input::default()]);
        assert!(!matches!(world.keep().unwrap().dynamos[0], Dynamo::Open(_)), "it was still shut");
        if !fixture(&world, dynamo).standing() {
            return;
        }
    }
    panic!("it still stands with {}", fixture(&world, dynamo).armor);
}

#[test]
fn a_mast_that_falls_on_a_dynamo_breaks_it_and_its_quarter_goes_dark() {
    let mut world = inside(Vec3Fp::ints(0, 40, -5_300));
    let dynamo = all(&world, FixtureKind::Dynamo)[0];
    fell_on(&mut world, dynamo);
    for _ in 0..60 * 5 {
        put(&mut world, Vec3Fp::ints(0, 40, -5_300));
        world.step(&[Input::default(), Input::default()]);
    }
    assert!(!fixture(&world, dynamo).standing());
    let guns =
        world.fixtures().iter().filter(|one| one.kind.is_gun() && one.kind != FixtureKind::Lamp && one.position.z < -4_800);
    let (its, others): (Vec<_>, Vec<_>) = guns.partition(|gun| quarter(gun.position) == 0);
    assert!(its.len() > 3 && its.iter().all(|gun| gun.shut), "what it fed doesn't shoot any more");
    assert!(others.iter().all(|gun| !gun.shut), "and the rest does");
}

#[test]
fn the_lights_own_beam_burns_a_brace_through() {
    let mut world = inside(Vec3Fp::ints(0, 40, -5_300));
    for dynamo in all(&world, FixtureKind::Dynamo) {
        fell_on(&mut world, dynamo);
    }
    let beside = fixture(&world, all(&world, FixtureKind::Brace)[0]).position + Vec3Fp::ints(0, 0, 22);
    for _ in 0..60 * 40 {
        // Nobody shoots. It is enough to stand there.
        let at = if goal(&world) < 2 { Vec3Fp::ints(0, 40, -5_300) } else { beside };
        put(&mut world, at);
        world.step(&[Input::default(), Input::default()]);
        if all(&world, FixtureKind::Brace).iter().any(|&brace| !fixture(&world, brace).standing()) {
            return;
        }
    }
    panic!("at goal {}", goal(&world));
}

#[test]
fn whoever_guards_the_lighthouse_is_driven_off_for_good_and_then_it_falls() {
    let won = (1..=12).map(play).find(|run| run.goals.len() == 5).expect("one of them wins");
    let mut world = won.world;
    assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Won));
    assert!(world.light_falls().is_some_and(|ticks| ticks < 2));
    for _ in 0..60 * 20 {
        world.step(&[Input::default(), Input::default()]);
        assert!(!world.mechs[1].alive(), "they come back at {:?}", world.light_falls());
    }
    assert!(world.light_falls().unwrap() > LIGHT_SPLASHES);
}

#[test]
fn nobody_sends_for_more_light_ones_once_the_base_is_dark() {
    let mut world = inside(Vec3Fp::ints(0, 60, -5_700));
    let there = |world: &World| world.battle.as_ref().unwrap().troops.iter().filter(|troop| troop.down_ticks == 0).count();
    let first = world.first_fixture();
    for goal in 1..=2 {
        assert_eq!(self::goal(&world), goal);
        world.battle.as_mut().unwrap().troops.iter_mut().for_each(|troop| troop.down_ticks = 2);
        (0..4).for_each(|_| world.step(&[Input::default(), Input::default()]));
        assert!(there(&world) > 0, "they come back during goal {goal}");
        let kind = if goal == 1 { FixtureKind::Dynamo } else { FixtureKind::Brace };
        for unit in all(&world, kind) {
            world.mission.as_mut().unwrap().fixtures[unit - first].armor = fp_int(0);
        }
        world.step(&[Input::default(), Input::default()]);
    }
    assert_eq!(goal(&world), 3);
    put(&mut world, Vec3Fp::ints(0, 60, -5_700));
    for _ in 0..700 {
        world.mechs[0].armor = fp_int(2_400);
        world.step(&[Input::default(), Input::default()]);
        assert_eq!(there(&world), 0);
    }
}

#[test]
fn inside_it_goes_the_same_way_from_any_moment_on() {
    let mut world = inside(DYNAMO + Vec3Fp::ints(150, -14, 0));
    let bots = || (Pilot::new(3), Bot::new(4, 0x8000));
    let fly = |world: &mut World, bots: &mut (Pilot, Bot), ticks: u32| {
        for _ in 0..ticks {
            let inputs = [bots.0.think(world), bots.1.think(world, 1)];
            world.step(&inputs);
        }
        world.checksum()
    };
    let mut first = bots();
    fly(&mut world, &mut first, 200);
    let (mut again, mut second) = (world.clone(), first.clone());
    assert_eq!(fly(&mut world, &mut first, 900), fly(&mut again, &mut second, 900));
}

/// The light mechs of the other side that are of this kind, by place in the battle's list.
fn of(world: &World, kind: TroopKind) -> Vec<usize> {
    let troops = world.battle.as_ref().unwrap().troops.iter().enumerate();
    troops.filter(|(_, troop)| troop.side == 1 && troop.kind == kind).map(|(index, _)| index).collect()
}

fn troop(world: &World, index: usize) -> &Troop {
    &world.battle.as_ref().unwrap().troops[index]
}

#[test]
fn skates_come_from_ahead_in_pairs_and_dive_before_they_are_passed() {
    let mech = Loadout::default();
    let mut world = World::for_mission(MissionKind::Landfall, tuning(), mech, mech);
    let (mut pilot, skates) = (Pilot::new(3), of(&world, TroopKind::Skate));
    let ahead = |world: &World, index: usize| (world.mechs[0].position.z - troop(world, index).position.z).to_num::<f32>();
    let (mut came, mut dived) = (0, 0);
    while goal(&world) == 0 {
        let before: Vec<_> = skates.iter().map(|index| (troop(&world, *index).alive(), troop(&world, *index).dives())).collect();
        world.step(&[pilot.think(&world), Input::default()]);
        for (index, (alive, dives)) in skates.iter().zip(before) {
            let now = troop(&world, *index);
            if now.alive() && !alive {
                came += 1;
                assert!(ahead(&world, *index) > 1_200.0 && world.arrives(world.mechs.len() + index));
            }
            if now.dives() && !dives {
                dived += 1;
                assert!(ahead(&world, *index) > 200.0, "it dives only {} ahead", ahead(&world, *index));
            }
        }
        assert!(world.tick < 60 * 60, "it never got across");
    }
    assert_eq!((came, dived), (8, 8));
}

#[test]
fn a_stoker_stirs_when_somebody_is_near_and_does_not_come_back() {
    let mut world = inside(Vec3Fp::ints(-890, 40, -5_300));
    let stokers = of(&world, TroopKind::Stoker);
    let wake = |world: &mut World| world.battle.as_mut().unwrap().troops.iter_mut().for_each(|troop| troop.down_ticks = 0);
    wake(&mut world);
    (0..120).for_each(|_| world.step(&[Input::default(), Input::default()]));
    assert!(stokers.iter().all(|index| troop(&world, *index).sleeps()));
    put(&mut world, Vec3Fp::ints(0, 60, -6_330));
    wake(&mut world);
    (0..120).for_each(|_| world.step(&[Input::default(), Input::default()]));
    assert!(stokers.iter().all(|index| troop(&world, *index).rises_in() == 0));
    // Longer than a wave takes.
    put(&mut world, Vec3Fp::ints(0, 60, -5_300));
    for _ in 0..900 {
        world.mechs[0].armor = fp_int(2_400);
        world.step(&[Input::default(), Input::default()]);
    }
    assert!(stokers.iter().all(|index| !troop(&world, *index).alive()));
    assert!(of(&world, TroopKind::Lancer).iter().any(|index| troop(&world, *index).alive()));
}

#[test]
fn a_brace_comes_down_on_the_stoker_beside_it() {
    let mut world = inside(Vec3Fp::ints(0, 40, -5_300));
    let stokers = of(&world, TroopKind::Stoker);
    world.battle.as_mut().unwrap().troops.iter_mut().for_each(|troop| troop.down_ticks = 0);
    let brace = all(&world, FixtureKind::Brace)[0];
    let first = world.first_fixture();
    world.mission.as_mut().unwrap().fixtures[brace - first].armor = Fp::ZERO;
    let alive = |world: &World| [0, 1].map(|at| troop(world, stokers[at]).alive());
    (1..BRACE_LANDS).for_each(|_| world.step(&[Input::default(), Input::default()]));
    assert_eq!(alive(&world), [true, true]);
    world.step(&[Input::default(), Input::default()]);
    assert_eq!(alive(&world), [false, true]);
}
