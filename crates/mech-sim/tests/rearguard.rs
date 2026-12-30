//! The last stand under the cable, played headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Ace, Bot, EventKind, FIRST_GUN, FRIEND, FixtureKind, Fp, HEAVIES, Input, Level, Loadout, Lost, MissionKind, Outcome, Pilot,
    Slot, StandPart as Part, TroopKind, Tuning, Vec3Fp, World, fp_int,
};

mod common;

const KIND: MissionKind = MissionKind::Rearguard;

fn stand(mech: Loadout) -> World {
    World::for_mission(KIND, Tuning::default(), mech, Loadout::default())
}

/// How one run went: the tick that each goal was reached in, with what the player and the cable had left by then.
struct Run {
    seed: u32,
    goals: Vec<(u32, i32, i32)>,
    world: World,
}

fn play(seed: u32, mech: Loadout) -> Run {
    play_at(seed, mech, Level::Hard)
}

/// Has both of them come whom the game has in it: the friend, and whoever leads the other side.
fn cast(world: &mut World, level: Level) {
    world.expect(1..2, Ace::Marrow, &[marrow()], 0, 0);
    let (ace, mech) = KIND.led_by().expect("somebody does");
    world.expect(mech..mech + 1, ace, &common::forms(ace)[..1], 0, 0);
    world.set_level(mech, ace.in_a_mission(level));
}

/// As the game has it: with who comes back, near misses and grabs on, and at one of its levels.
fn play_at(seed: u32, mech: Loadout, level: Level) -> Run {
    let tuning = Tuning { nerve_on: Fp::ONE, grab_on: Fp::ONE, acts_on: Fp::ONE, ..Tuning::default() };
    let mut world = World::for_mission(KIND, tuning, mech, Loadout::default());
    world.set_mission_level(level);
    world.set_level(FRIEND, level.next());
    HEAVIES.iter().for_each(|heavy| world.set_level(*heavy, level));
    cast(&mut world, level);
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 5 - 20);
    let mut pilot = Pilot::new(seed);
    let mut bots: Vec<Bot> = (1..4).map(|mech| Bot::new(seed + 50 * mech, world.mechs[mech as usize].aim_yaw)).collect();
    let mut goals = Vec::new();
    while outcome(&world).is_none() && world.tick < 60 * 60 * 8 {
        let mut inputs = vec![pilot.think(&world)];
        inputs.extend(bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index + 1)));
        world.step(&inputs);
        if world.events.iter().any(|event| matches!(event.kind, EventKind::GoalReached { .. })) {
            goals.push((world.tick, world.mechs[0].armor.to_num(), world.last_stand().unwrap().cable.to_num()));
        }
    }
    Run { seed, goals, world }
}

fn outcome(world: &World) -> Option<Outcome> {
    world.mission.as_ref().unwrap().outcome
}

fn made_of(items: &[(Slot, &str)]) -> Loadout {
    let mut made = Loadout::default();
    items.iter().for_each(|&(slot, id)| made.set(slot, id).unwrap());
    made
}

/// The mechs that are picked as they are, most of them with one gun and nothing on their shoulders.
const READY_MADE: [&str; 7] = ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"];

fn ready_made(name: &str) -> Loadout {
    let mut made = Loadout::default();
    let slots = [
        (Slot::Head, "head"),
        (Slot::Torso, "torso"),
        (Slot::Arms, "arms"),
        (Slot::Legs, "legs"),
        (Slot::Engines, "engines"),
        (Slot::RightHand, "gun"),
    ];
    slots.into_iter().for_each(|(slot, part)| made.set(slot, &format!("{name}_{part}")).unwrap());
    made.set(Slot::Shoulders, "bare").unwrap();
    made
}

fn won(run: &Run) -> bool {
    outcome(&run.world) == Some(Outcome::Won)
}

/// What Marrow comes back in.
fn marrow() -> Loadout {
    made_of(&[
        (Slot::Head, "gimlet"),
        (Slot::Torso, "hogback"),
        (Slot::Arms, "pugilist"),
        (Slot::Legs, "hobnail"),
        (Slot::Engines, "catapult"),
        (Slot::RightHand, "haymaker"),
        (Slot::Shoulders, "hammerfall"),
    ])
}

/// Goes on until a goal is reached, or anything else is so, with nothing done by anybody. Says how many ticks that took.
fn idle(world: &mut World, until: impl Fn(&World) -> bool) -> u32 {
    let from = world.tick;
    while !until(world) {
        world.step(&[Input::default(); 4]);
        assert!(world.tick < from + 60 * 60 * 5, "it never comes to that");
    }
    world.tick - from
}

fn part(world: &World) -> Part {
    world.last_stand().unwrap().part
}

/// One that is at this part of it, with a player whom nothing can hurt.
fn at(wanted: Part) -> World {
    let mut world = stand(Loadout::default());
    let mut bots: Vec<Bot> = (1..4).map(|mech| Bot::new(50 * mech, 0)).collect();
    let mut pilot = Pilot::new(1);
    while part(&world) != wanted {
        world.mechs[0].armor = fp_int(30_000);
        let mut inputs = vec![pilot.think(&world)];
        inputs.extend(bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index + 1)));
        world.step(&inputs);
        assert!(world.tick < 60 * 60 * 8 && outcome(&world).is_none(), "it doesn't get to {wanted:?}");
    }
    world
}

/// Breaks everything of a kind that can be broken now.
fn shatter(world: &mut World, kind: FixtureKind, index: usize) {
    let fixtures = &mut world.mission.as_mut().unwrap().fixtures;
    let one = fixtures.iter_mut().filter(|fixture| fixture.kind == kind).nth(index).unwrap();
    one.armor = Fp::ZERO;
}

#[test]
fn it_can_be_won_with_any_mech() {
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
    let mechs = [
        ("default", Loadout::default()),
        ("heavy", made_of(&heavy)),
        ("light", made_of(&light)),
        ("guns", made_of(&[(Slot::RightHand, "bellringer"), (Slot::LeftHand, "millstone")])),
        ("both hands", made_of(&[(Slot::RightHand, "daybreaker")])),
    ];
    let mechs = mechs.into_iter().chain(READY_MADE.map(|name| (name, ready_made(name))));
    std::thread::scope(|scope| {
        for (name, mech) in mechs {
            scope.spawn(move || {
                let run = (1..=8).map(|seed| play(seed, mech)).find(won).unwrap_or_else(|| panic!("{name} never wins"));
                assert_eq!(run.goals.len(), KIND.goals().len(), "{name}");
                assert!(run.world.last_stand().unwrap().cable > 0, "{name}");
            });
        }
    });
}

#[test]
fn it_goes_the_same_way_every_time() {
    let [a, b] = [(); 2].map(|()| play(5, Loadout::default()));
    assert_eq!((a.world.tick, a.world.checksum()), (b.world.tick, b.world.checksum()));
}

#[test]
fn a_cable_that_nobody_defends_is_cut() {
    let mut world = stand(Loadout::default());
    let far = Vec3Fp::ints(0, 0, 900);
    let whole = world.mechs[0].armor;
    while outcome(&world).is_none() {
        // It is about the cable, so whoever stands there idle mustn't be what ends it.
        (world.mechs[0].position, world.mechs[0].armor) = (far, whole);
        world.step(&[Input::default(); 4]);
        assert!(world.tick < 60 * 60 * 5, "nothing ever comes of it");
    }
    assert_eq!((outcome(&world), world.last_stand().unwrap().cable), (Some(Outcome::Lost), Fp::ZERO));
}

/// Both armies are there from the start and meet, whether the player does anything or not.
#[test]
fn two_armies_run_at_each_other() {
    let mut world = stand(Loadout::default());
    let count =
        |world: &World, side: u8| world.units().filter(|(u, one)| world.is_troop(*u) && one.alive && one.side == side).count();
    let before = [0, 1].map(|side| count(&world, side));
    assert!(before[0] >= 20 && before[1] >= 25, "{before:?}");
    let from = world.mechs[0].position.z;
    idle(&mut world, |world| world.tick == 280);
    assert!(world.mechs[0].position.z < from - fp_int(60), "the charge carries the player along");
    idle(&mut world, |world| world.tick == 900);
    let after = [0, 1].map(|side| count(&world, side));
    assert!(before[0] + before[1] > after[0] + after[1] + 12, "{before:?} to {after:?}");
}

/// Those with a drum run with the front row, and those with the heavy guns stay behind it.
#[test]
fn stokers_come_behind_the_rest() {
    let mut world = stand(Loadout::default());
    let theirs = |world: &World, kind: TroopKind| -> Vec<i32> {
        let troops = world.battle.as_ref().unwrap().troops.iter();
        troops.filter(|one| one.side == 1 && one.kind == kind && one.alive()).map(|one| one.position.z.to_num()).collect()
    };
    assert_eq!([TroopKind::Drummer, TroopKind::Stoker].map(|kind| theirs(&world, kind).len()), [8, 4]);
    idle(&mut world, |world| world.tick == 240);
    let middle = |kind| {
        let all = theirs(&world, kind);
        all.iter().sum::<i32>() / all.len() as i32
    };
    // They run toward +z.
    let [lancers, drummers, stokers] = [TroopKind::Lancer, TroopKind::Drummer, TroopKind::Stoker].map(middle);
    assert!((lancers - drummers).abs() < 50 && stokers < lancers - 80, "{lancers} {drummers} {stokers}");
}

#[test]
fn a_surge_takes_what_wades_in_only_once_its_mast_is_broken() {
    let mut world = at(Part::Crawlers);
    world.mechs[0].position = Vec3Fp::ints(-300, 200, 300);
    let blown = |world: &World| world.last_stand().unwrap().crawlers.iter().filter(|crawler| crawler.blown.is_some()).count();
    let surges = |world: &World| world.arena.surge.unwrap().next(world.tick);
    let first = surges(&world);
    idle(&mut world, |world| surges(world) > first && world.tick > first + 240);
    assert_eq!(blown(&world), 0, "their masts lead it away");
    shatter(&mut world, FixtureKind::Mast, 0);
    let took = idle(&mut world, |world| blown(world) == 1);
    assert!(took < 12 * 60, "the cable takes {took} ticks to answer");
    assert!(world.last_stand().unwrap().crawlers[0].blown.is_some());
}

#[test]
fn what_stands_over_a_siege_gun_comes_down_on_it() {
    for gun in 0..2 {
        let mut world = at(Part::Guns);
        world.mechs[0].position = Vec3Fp::ints(-100, 200, 500);
        let stay = |world: &World| world.fixtures().iter().filter(|one| one.kind == FixtureKind::Stay).nth(gun).unwrap().clone();
        idle(&mut world, |world| !stay(world).shut);
        assert!(world.fixtures()[FIRST_GUN + gun].standing());
        shatter(&mut world, FixtureKind::Stay, gun);
        idle(&mut world, |world| !world.fixtures()[FIRST_GUN + gun].standing());
        assert!(!world.over_the_gun(gun).unwrap().1, "it fell");
    }
}

/// Whoever hits hard enough through the open breech needs no tower for it, and it goes on from there.
#[test]
fn a_siege_gun_can_be_shot_through_its_breech() {
    let mut world = at(Part::Guns);
    world.mechs[0].position = Vec3Fp::ints(-100, 200, 500);
    for gun in 0..2 {
        idle(&mut world, |world| world.fixtures()[FIRST_GUN + gun].is_open());
        shatter(&mut world, FixtureKind::Breaker, gun);
    }
    let took = idle(&mut world, |world| part(world) != Part::Guns);
    assert!(took < 5 * 60, "it takes {took} ticks to go on");
    assert!((0..2).all(|gun| world.over_the_gun(gun).unwrap().1), "nothing had to fall");
}

/// The one who comes back is whoever is expected, at the lowest moment, and nobody falls before that.
#[test]
fn a_friend_comes_back_when_it_is_at_its_worst() {
    let mut world = at(Part::Line);
    world.expect(1..2, Ace::Marrow, &[marrow()], 0, 0);
    idle(&mut world, |world| HEAVIES.iter().any(|heavy| world.mechs[*heavy].alive()));
    assert!(!world.mechs[FRIEND].alive() && HEAVIES.iter().all(|heavy| world.mechs[*heavy].alive()));
    let mut bots: Vec<Bot> = (1..4).map(|mech| Bot::new(50 * mech, 0)).collect();
    let mut landed = None;
    while landed.is_none() {
        let mut inputs = vec![Input::default()];
        inputs.extend(bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index + 1)));
        world.step(&inputs);
        assert!(world.mechs[0].alive(), "nobody dies before that");
        landed = world.events.iter().find(|event| matches!(event.kind, EventKind::Slams { .. })).map(|event| event.mech);
        assert!(world.tick < 60 * 60 * 5, "nobody comes");
    }
    assert_eq!((landed, world.mechs[FRIEND].loadout), (Some(FRIEND), marrow()));
    // One arm is gone, and it isn't the one with the hammer.
    assert_eq!(world.mechs[FRIEND].lost, Lost { right: false, left: true });
}

/// Whoever leads the other side comes as the first of the two who break the line, in their own way. Nothing that the last of
/// the line has gets to them before they are there, and once they are beaten they are seen off like anywhere else.
#[test]
fn somebody_leads_those_who_break_the_line() {
    let (ace, leads) = KIND.led_by().unwrap();
    assert_eq!(leads, HEAVIES[0]);
    let mut world = at(Part::Line);
    world.tuning.acts_on = Fp::ONE;
    cast(&mut world, Level::Normal);
    idle(&mut world, |world| world.mechs[leads].alive());
    assert_eq!(world.rival(leads).map(|rival| rival.ace), Some(ace));
    assert!(world.comes_in(leads).is_some_and(|left| left > 30), "they are seen on the way");
    world.beat_rival(leads);
    assert_eq!(world.mechs[leads].armor, world.tuning_of(leads).armor_max);
    idle(&mut world, |world| world.comes_in(leads).is_none());
    world.beat_rival(leads);
    assert!(world.mechs[leads].alive(), "not before somebody has come back");
    idle(&mut world, |world| part(world) == Part::Friend);
    world.mechs[0].armor = fp_int(500);
    world.beat_rival(leads);
    assert!(!world.mechs[leads].alive() && world.is_leaving(leads) && !world.is_leaving(HEAVIES[1]));
    idle(&mut world, |world| !world.is_leaving(leads));
    assert!(!world.mechs[leads].alive(), "they only come once");
}

#[test]
#[ignore = "prints how sixty runs go, to balance by"]
fn how_it_goes() {
    let count: u32 = std::env::var("COUNT").map_or(60, |count| count.parse().unwrap());
    let named = std::env::var("LEVEL").unwrap_or_default();
    let level = Level::ALL.into_iter().find(|level| level.name() == named).unwrap_or(Level::Normal);
    let mech = std::env::var("MECH").map_or(Loadout::default(), |name| ready_made(&name));
    let runs: Vec<Run> = std::thread::scope(|scope| {
        let parts: Vec<_> = (0..4)
            .map(|part| {
                scope.spawn(move || {
                    (1..=count).filter(|seed| seed % 4 == part).map(|seed| play_at(seed, mech, level)).collect::<Vec<_>>()
                })
            })
            .collect();
        parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
    });
    let won = runs.iter().filter(|run| outcome(&run.world) == Some(Outcome::Won)).count();
    println!("won {won} of {}", runs.len());
    for run in runs.iter().filter(|run| outcome(&run.world) != Some(Outcome::Won)) {
        let mission = run.world.mission.as_ref().unwrap();
        let cable = run.world.last_stand().unwrap().cable;
        for (index, fixture) in run.world.fixtures().iter().enumerate().skip(FIRST_GUN).filter(|_| mission.goal == 3) {
            println!("    {index} {:?} {} at {:?}", fixture.kind, fixture.armor, fixture.position);
        }
        println!("  {} lost in {} after {} s, cable {cable:.0}", run.seed, mission.goal, (run.world.tick - mission.since) / 60);
    }
    for goal in 0..KIND.goals().len() {
        let mut took: Vec<u32> = runs
            .iter()
            .filter_map(|run| Some((run.goals.get(goal)?.0 - if goal == 0 { 0 } else { run.goals.get(goal - 1)?.0 }) / 60))
            .collect();
        took.sort_unstable();
        let middle = |of: fn(&(u32, i32, i32)) -> i32| {
            let mut all: Vec<i32> = runs.iter().filter_map(|run| run.goals.get(goal).map(of)).collect();
            all.sort_unstable();
            (all[all.len() / 10], all[all.len() / 2])
        };
        if !took.is_empty() {
            let (armor, cable) = (middle(|goal| goal.1), middle(|goal| goal.2));
            println!(
                "  goal {goal}: {} runs, {} to {} to {} s, armor {armor:?}, cable {cable:?}",
                took.len(),
                took[0],
                took[took.len() / 2],
                took[took.len() - 1]
            );
        }
    }
    let mut all: Vec<u32> = runs.iter().map(|run| run.world.tick / 60).collect();
    all.sort_unstable();
    println!("  {} s in the middle", all[all.len() / 2]);
}
