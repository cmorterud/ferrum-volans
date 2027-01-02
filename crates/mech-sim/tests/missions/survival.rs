//! Survival runs: that they can be flown from end to end, that the same one is the same again, and that what a mech picks up
//! does what its card says, and nothing outside of a run.
#![allow(clippy::float_arithmetic)]

use crate::common::{design, forms};
use mech_sim::{
    Bot, Buttons, Carried, EventKind, Fp, Input, LAP, LEG, Level, Loadout, Offer, Outcome, Place, RunStage, Strikes, Trial,
    Tuning, Upgrade, Vec3Fp, World, fp_int,
};

const MECHS: [&str; 7] = ["seawall", "skipjack", "cloudburst", "crosscurrent", "marlin", "carapace", "groundswell"];

/// What the game has switched on, and whatever is to be tried, as in `SET=run_normal=50`.
fn tuning() -> Tuning {
    let on = Fp::ONE;
    let switched = Tuning {
        nerve_on: on,
        commit_on: on,
        grab_on: on,
        joust_on: on,
        topple_on: on,
        limb_on: on,
        acts_on: on,
        ..Tuning::default()
    };
    let mut tuning = switched.with_strikes(Strikes::default());
    for pair in std::env::var("SET").unwrap_or_default().split(',').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').expect("NAME=VALUE");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

fn mech(name: &str) -> Loadout {
    design(name).unwrap_or_else(|| panic!("no mech is called {name}"))
}

/// A fight as the game sets it up: whoever is against the player is in one of the ready-made mechs.
fn begin(stage: RunStage, player: Loadout) -> World {
    let foes: Vec<Loadout> =
        (0..stage.trial().foes()).map(|foe| mech(MECHS[stage.chance(10 + foe as u32) as usize % MECHS.len()])).collect();
    let mut world = World::for_survival(stage, tuning(), player, &foes);
    if let Trial::Rival(ace) = stage.trial() {
        world.wait_at_the_end(ace, &forms(ace));
    }
    world
}

/// The first fight of some run that asks for this, `number` fights into it.
fn stage(wanted: impl Fn(Trial) -> bool, upgrades: &[Upgrade]) -> RunStage {
    let carried = Carried { upgrades: upgrades.iter().copied().collect(), ..Carried::default() };
    let all =
        (0..).flat_map(|seed| (0..LAP).map(move |number| RunStage { number, carried, ..RunStage::first(seed, Level::Normal) }));
    all.into_iter().find(|stage| wanted(stage.trial())).expect("there are many")
}

/// A bot for everybody, the player included, until it is over. Says how it ended and how many seconds it took.
fn play(world: &mut World, seed: u32) -> (Option<Outcome>, f64) {
    let mut bots: Vec<Bot> = (0..world.mechs.len())
        .map(|mech| Bot::new(seed.wrapping_mul(31) + mech as u32, world.mechs[mech].aim_yaw).with_blade(40))
        .collect();
    while world.survival.as_ref().unwrap().outcome.is_none() && world.tick < 5 * 3_600 {
        let inputs: Vec<Input> = bots.iter_mut().enumerate().map(|(mech, bot)| bot.think(world, mech)).collect();
        world.step(&inputs);
    }
    (world.survival.as_ref().unwrap().outcome, f64::from(world.tick) / 60.0)
}

/// How a run went: for each of its fights what it was, what was left of the armor, and how long it took.
struct Run {
    fights: Vec<(Trial, f64, f64)>,
    lost: bool,
}

/// What a sensible player would pick: armor when there is little of it, and else something new.
fn pick(stage: RunStage, left: Carried) -> Offer {
    let offers = stage.offers();
    if left.armor < Fp::lit("0.5") { offers[0] } else { offers[1 + stage.chance(7) as usize % (offers.len() - 1)] }
}

fn run(seed: u32, level: Level, most: u16, mut player: Loadout) -> Run {
    let (mut stage, mut fights) = (RunStage::first(seed, level), Vec::new());
    loop {
        let mut world = begin(stage, player);
        let (outcome, seconds) = play(&mut world, seed);
        let left = world.carried().unwrap();
        let won = outcome == Some(Outcome::Won);
        fights.push((stage.trial(), if won { left.armor.to_num() } else { 0.0 }, seconds));
        if !won || stage.number + 1 == most {
            return Run { fights, lost: !won };
        }
        let offer = pick(stage, left);
        if let Offer::Mech(which) = offer {
            player = mech(MECHS[which as usize % MECHS.len()]);
        }
        stage = stage.next(RunStage::picked(left, offer, &tuning()));
    }
}

/// The same for many seeds at once, each in another mech.
fn runs(seeds: std::ops::Range<u32>, level: Level, most: u16) -> Vec<Run> {
    let hands = std::thread::available_parallelism().map_or(2, |count| count.get() as u32);
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..hands)
            .map(|hand| {
                let seeds = seeds.clone().filter(move |seed| seed % hands == hand);
                scope.spawn(move || {
                    let fly = |seed: u32| run(seed, level, most, mech(MECHS[seed as usize % MECHS.len()]));
                    seeds.map(fly).collect::<Vec<_>>()
                })
            })
            .collect();
        workers.into_iter().flat_map(|worker| worker.join().unwrap()).collect()
    })
}

/// `cargo test --profile ci -p mech-sim --test missions survival_table -- --ignored --nocapture`, with COUNT, LEVEL, MOST and SET.
#[test]
#[ignore = "prints how far bots get"]
fn survival_table() {
    let set = |name: &str| std::env::var(name).ok();
    let count: u32 = set("COUNT").map_or(40, |count| count.parse().unwrap());
    let most: u16 = set("MOST").map_or(LAP, |most| most.parse().unwrap());
    for level in Level::ALL.into_iter().filter(|level| set("LEVEL").is_none_or(|only| only == level.name())) {
        let all = runs(0..count, level, most);
        let whole = all.iter().filter(|run| !run.lost).count();
        println!("{}: {whole} of {count} get through", level.name());
        for number in 0..usize::from(most) {
            let here: Vec<_> = all.iter().filter_map(|run| run.fights.get(number)).collect();
            let won = here.iter().filter(|(_, left, _)| *left > 0.0).count();
            let mean = |of: fn(&(Trial, f64, f64)) -> f64| here.iter().map(|one| of(one)).sum::<f64>() / here.len().max(1) as f64;
            println!(
                "  {}: {won:3} of {:3} won, {:.2} left, {:3.0} s",
                number + 1,
                here.len(),
                mean(|one| one.1),
                mean(|one| one.2)
            );
        }
        let kind = |trial: &Trial| match trial {
            Trial::Rival(ace) => ace.id().to_string(),
            other => format!("{other:?}"),
        };
        let mut kinds: Vec<String> = all.iter().flat_map(|run| run.fights.iter().map(|(trial, ..)| kind(trial))).collect();
        kinds.sort();
        kinds.dedup();
        for name in kinds {
            let here: Vec<_> = all.iter().flat_map(|run| run.fights.iter().filter(|(trial, ..)| kind(trial) == name)).collect();
            let won = here.iter().filter(|(_, left, _)| *left > 0.0).count();
            let seconds = here.iter().map(|(.., seconds)| seconds).sum::<f64>() / here.len() as f64;
            println!("  {name:10} {won:3} of {:3} won, {seconds:3.0} s", here.len());
        }
    }
}

/// Flies this fight with a bot for everybody for so many seconds, or until it is over, and looks at each tick: how it was, and
/// how it is after it.
fn watch(mut world: World, seed: u32, seconds: u32, mut look: impl FnMut(&World, &World)) {
    let mut bots: Vec<Bot> = (0..world.mechs.len())
        .map(|mech| Bot::new(seed.wrapping_mul(31) + mech as u32, world.mechs[mech].aim_yaw).with_blade(40))
        .collect();
    while world.survival.as_ref().unwrap().outcome.is_none() && world.tick < seconds * 60 {
        let inputs: Vec<Input> = bots.iter_mut().enumerate().map(|(mech, bot)| bot.think(&world, mech)).collect();
        let before = world.clone();
        world.step(&inputs);
        look(&before, &world);
    }
}

/// How often something happens in a few fights like this, with that picked up and without it.
fn count(wanted: impl Fn(Trial) -> bool + Copy, upgrade: Upgrade, happens: impl Fn(&World, &World) -> bool) -> [u32; 2] {
    [&[upgrade][..], &[]].map(|upgrades| {
        let mut count = 0;
        for seed in 0..4 {
            let world = begin(stage(wanted, upgrades), mech("skipjack"));
            watch(world, seed, 40, |before, after| count += u32::from(happens(before, after)));
        }
        count
    })
}

fn events(world: &World, kind: impl Fn(&EventKind) -> bool) -> bool {
    world.events.iter().any(|event| event.mech == 0 && kind(&event.kind))
}

/// A duel that has only just begun, with the two of them so far apart in the open and nobody doing anything.
fn face_to_face(player: &str, upgrades: &[Upgrade], apart: i32) -> World {
    let stage = stage(|trial| trial == Trial::Duel, upgrades);
    let mut world = World::for_survival(stage, tuning(), mech(player), &[mech("skipjack")]);
    // High up, where nothing stands between them.
    let at = Vec3Fp { x: Fp::ZERO, y: fp_int(400), z: Fp::ZERO };
    world.mechs[0].position = at;
    world.mechs[1].position = Vec3Fp { z: fp_int(-apart), ..at };
    (world.mechs[0].aim_yaw, world.mechs[0].aim_pitch) = (0, 0);
    world
}

#[test]
fn the_same_run_is_the_same_again_and_every_lap_has_all_there_is() {
    for seed in 0..300 {
        let first = RunStage::first(seed, Level::Normal);
        let all: Vec<RunStage> = (0..3 * LAP).map(|number| RunStage { number, ..first }).collect();
        assert!(
            all.iter()
                .all(|stage| (stage.place(), stage.trial(), stage.offers()) == (stage.place(), stage.trial(), stage.offers()))
        );
        for lap in all.chunks(usize::from(LAP)) {
            let mut places: Vec<Place> = lap.iter().map(|stage| stage.place()).collect();
            places.sort_by_key(|place| place.index());
            places.dedup();
            assert_eq!(places.len(), usize::from(LAP), "no place comes twice in a lap");
            let rivals: Vec<_> = lap.iter().filter(|stage| matches!(stage.trial(), Trial::Rival(_))).collect();
            assert!(rivals.iter().all(|stage| stage.number % LEG == LEG - 1) && rivals.len() == 3);
            assert!(rivals.iter().enumerate().all(|(at, one)| rivals[..at].iter().all(|other| other.trial() != one.trial())));
            for trial in [Trial::Duel, Trial::Swarm, Trial::Escort, Trial::Holdout, Trial::Blades, Trial::Pair] {
                assert_eq!(lap.iter().filter(|stage| stage.trial() == trial).count(), 1, "{trial:?}");
            }
            assert!(lap.last().unwrap().is_last());
        }
    }
    let plans =
        |seed: u32| (0..LAP).map(|number| RunStage { number, ..RunStage::first(seed, Level::Easy) }.place()).collect::<Vec<_>>();
    assert!((1..20).all(|seed| plans(seed) != plans(0)), "another run goes elsewhere");
}

#[test]
fn nothing_is_offered_that_somebody_has_or_that_does_not_go_with_it() {
    for seed in 0..40 {
        let mut stage = RunStage::first(seed, Level::Hard);
        for _ in 0..3 * LAP {
            let (offers, has) = (stage.offers(), stage.carried.upgrades);
            assert_eq!(offers[0], Offer::Mend);
            for (at, offer) in offers.iter().enumerate() {
                assert!(!offers[..at].contains(offer), "{offers:?}");
                assert!(!matches!(offer, Offer::Upgrade(new) if !has.takes(*new)), "{offer:?} with {has:?}");
            }
            assert_eq!(offers.iter().any(|offer| matches!(offer, Offer::Mech(_))), stage.number % LEG == LEG - 1);
            let worn = Carried { armor: Fp::lit("0.2"), ..stage.carried };
            let pick = *offers.last().unwrap();
            stage = stage.next(RunStage::picked(worn, pick, &tuning()));
            assert!(stage.carried.armor >= worn.armor && stage.carried.armor <= Fp::ONE);
        }
        let has = stage.carried.upgrades;
        assert!(!(has.has(Upgrade::Moray) && has.has(Upgrade::Archerfish)));
    }
    assert!(Upgrade::ALL.into_iter().all(|upgrade| Upgrade::named(upgrade.id()) == Some(upgrade)));
}

#[test]
fn a_fight_with_everything_picked_up_goes_the_same_way_twice() {
    for trial in [Trial::Swarm, Trial::Pair, Trial::Holdout] {
        let all: Vec<Upgrade> = Upgrade::ALL.into_iter().filter(|new| *new != Upgrade::Archerfish).take(15).collect();
        let world = begin(stage(|other| other == trial, &all), mech("skipjack"));
        let sums = [(); 2].map(|()| {
            let mut sums = Vec::new();
            watch(world.clone(), 5, 20, |_, after| sums.push(after.checksum()));
            sums
        });
        assert!(sums[0] == sums[1] && sums[0].len() > 200, "{trial:?}");
    }
}

#[test]
fn what_is_shot_off_stays_off_and_going_down_is_the_end() {
    let hurt = Carried { armor: Fp::lit("0.3"), ..Carried::default() };
    let duel = RunStage { carried: hurt, ..stage(|trial| trial == Trial::Duel, &[]) };
    let mut world = begin(duel, mech("seawall"));
    let whole = world.tuning_of(0).armor_max;
    assert!((world.mechs[0].armor / whole - hurt.armor).abs() < Fp::lit("0.01"));
    // The other one is gone, and some of the armor comes back before the next fight.
    world.mechs[1].armor = Fp::ONE;
    let (outcome, _) = play(&mut world, 1);
    assert_eq!(outcome, Some(Outcome::Won));
    let left = world.mechs[0].armor / whole;
    assert!((world.carried().unwrap().armor - left - tuning().run_mends / 100).abs() < Fp::lit("0.01"));
    // What was still in the air hurts nobody, and nobody is there any more.
    let armor = world.mechs[0].armor;
    for _ in 0..600 {
        world.step(&[Input::default(); 2]);
    }
    assert!(world.mechs[0].armor >= armor && !world.mechs[1].alive());

    let mut lost = begin(duel, mech("seawall"));
    lost.mechs[0].armor = Fp::ONE;
    let mut bot = Bot::new(3, lost.mechs[1].aim_yaw);
    while lost.survival.as_ref().unwrap().outcome.is_none() {
        assert!(lost.tick < 3_600);
        let input = bot.think(&lost, 1);
        lost.step(&[Input::default(), input]);
    }
    assert_eq!(lost.survival.as_ref().unwrap().outcome, Some(Outcome::Lost));
    for _ in 0..900 {
        lost.step(&[Input::default(); 2]);
    }
    assert!(!lost.mechs[0].alive(), "nobody comes back");
}

#[test]
fn a_second_wind_comes_once() {
    let mut world = begin(stage(|trial| trial == Trial::Duel, &[Upgrade::SecondWind]), mech("seawall"));
    let mut bot = Bot::new(3, world.mechs[1].aim_yaw);
    let mut rose = 0;
    world.mechs[0].armor = Fp::ONE;
    while world.survival.as_ref().unwrap().outcome.is_none() && world.tick < 7_200 {
        let input = bot.think(&world, 1);
        world.step(&[Input::default(), input]);
        if events(&world, |kind| matches!(kind, EventKind::Rises)) {
            rose += 1;
            let share = world.mechs[0].armor / world.tuning_of(0).armor_max;
            assert!((share - tuning().wind_armor / 100).abs() < Fp::lit("0.01"));
            world.mechs[0].armor = Fp::ONE;
        }
    }
    assert_eq!((rose, world.survival.as_ref().unwrap().outcome), (1, Some(Outcome::Lost)));
    assert!(world.carried().unwrap().winded, "and it is known in the next fight");
}

#[test]
fn a_fight_that_is_ended_for_a_look_ends_whatever_was_picked_up() {
    for upgrade in Upgrade::ALL {
        for outcome in [Outcome::Lost, Outcome::Won] {
            let mut world = begin(stage(|trial| trial == Trial::Duel, &[upgrade]), mech("seawall"));
            world.step(&[Input::default(); 2]);
            world.end_the_fight(outcome);
            world.step(&[Input::default(); 2]);
            assert_eq!(world.survival.as_ref().unwrap().outcome, Some(outcome), "{upgrade:?}");
        }
    }
}

/// What the first shot costs the other one, fired right away over this distance.
fn first_shot(upgrades: &[Upgrade], apart: i32, buttons: Buttons) -> Fp {
    let mut world = face_to_face("seawall", upgrades, apart);
    let armor = world.mechs[1].armor;
    for tick in 0..300 {
        let dash = if tick == 0 { buttons } else { Buttons::default() };
        let fire = if (6..40).contains(&tick) { Buttons::RIGHT_HAND } else { Buttons::default() };
        // Held where they are, so that both shots fly the same way.
        let (at, other) = (world.mechs[0].position, world.mechs[1].position);
        world.step(&[Input { buttons: dash.with(fire), ..Input::default() }, Input::default()]);
        (world.mechs[0].position, world.mechs[1].position) = (at, other);
        (world.mechs[0].velocity, world.mechs[1].velocity) = Default::default();
        if world.mechs[1].armor < armor {
            return armor - world.mechs[1].armor;
        }
    }
    panic!("it never hit");
}

#[test]
fn where_a_shot_comes_from_counts_for_moray_and_archerfish() {
    let share = |upgrade: Upgrade, apart: i32| {
        let [with, without] = [&[upgrade][..], &[]].map(|upgrades| first_shot(upgrades, apart, Buttons::default()));
        (with / without).to_num::<f64>()
    };
    for (near, far) in [
        (share(Upgrade::Moray, 60), share(Upgrade::Moray, 320)),
        (share(Upgrade::Archerfish, 320), share(Upgrade::Archerfish, 60)),
    ] {
        assert!((near - 1.4).abs() < 0.03 && (far - 0.75).abs() < 0.03, "{near} {far}");
    }
    assert!((share(Upgrade::Moray, 180) - 1.0).abs() < 0.01, "and in between nothing");
}

#[test]
fn a_dash_lends_its_speed_to_a_shot_for_a_moment() {
    let [with, without] = [&[Upgrade::Slipstream][..], &[]].map(|upgrades| first_shot(upgrades, 100, Buttons::QUICK_BOOST));
    assert!(with > without * Fp::lit("1.3"), "{with} and {without}");
    let [with, without] = [&[Upgrade::Slipstream][..], &[]].map(|upgrades| first_shot(upgrades, 100, Buttons::default()));
    assert_eq!(with, without, "only then");
}

#[test]
fn a_cornered_mech_loads_faster() {
    // Ticks that every gun takes that was just fired.
    let loads = |upgrades: &[Upgrade], armor: &str| {
        let mut world = face_to_face("marlin", upgrades, 200);
        world.mechs[0].armor = world.tuning_of(0).armor_max * Fp::lit(armor);
        world.mechs[0].weapons.iter_mut().for_each(|mount| mount.wait = 120);
        let waits = |world: &World| world.mechs[0].weapons.iter().any(|mount| mount.wait > 0);
        (0..).find(|_| {
            world.step(&[Input::default(); 2]);
            !waits(&world)
        })
    };
    let (usual, hurt) = (loads(&[], "0.2").unwrap(), loads(&[Upgrade::Cornered], "0.2").unwrap());
    assert_eq!((usual, hurt), (119, 59));
    assert_eq!(loads(&[Upgrade::Cornered], "0.9"), Some(usual), "with enough armor it is like any other");
}

#[test]
fn jumping_off_bursts_the_air_and_coming_down_hard_slams_the_ground() {
    // Close enough to feel both.
    let fall = |upgrades: &[Upgrade]| {
        let mut world = face_to_face("seawall", upgrades, 30);
        let ground = world.arena.spawns[0].0;
        world.mechs[0].position = Vec3Fp { y: ground.y + fp_int(60), ..ground };
        world.mechs[0].velocity.y = fp_int(-70);
        world.mechs[1].position = Vec3Fp { x: ground.x + fp_int(25), ..ground };
        world.mechs[1].velocity = Vec3Fp::default();
        let armor = world.mechs[1].armor;
        let mut slams = 0;
        for _ in 0..90 {
            world.step(&[Input::default(); 2]);
            slams += u32::from(events(&world, |kind| matches!(kind, EventKind::Slams { .. })));
        }
        (slams, armor - world.mechs[1].armor)
    };
    assert_eq!(fall(&[]), (0, Fp::ZERO));
    let (slams, lost) = fall(&[Upgrade::Breaker]);
    assert!(slams == 1 && lost > fp_int(100), "{slams} {lost}");

    let bursts = |world: &World| events(world, |kind| matches!(kind, EventKind::WreckBurst { .. }));
    let [with, without] = count(|trial| trial == Trial::Duel, Upgrade::PistolShrimp, |_, after| bursts(after));
    assert!(with > 3 && without == 0, "{with} {without}");
}

#[test]
fn what_the_blade_cuts_is_fed_on() {
    let more = |before: &World, after: &World| after.mechs[0].armor > before.mechs[0].armor;
    let [with, without] = count(|trial| trial == Trial::Blades, Upgrade::Remora, more);
    assert!(with > 3 && without == 0, "{with} {without}");
}

#[test]
fn whatever_is_destroyed_goes_up_and_loads_the_guns_of_who_did_it() {
    let bursts = |_: &World, after: &World| events(after, |kind| matches!(kind, EventKind::WreckBurst { .. }));
    let [with, without] = count(|trial| trial == Trial::Swarm, Upgrade::DepthCharge, bursts);
    assert!(with > 10 && without == 0, "{with} {without}");

    let kills = |before: &World, after: &World| after.mechs[0].kills > before.mechs[0].kills;
    let loaded = |before: &World, after: &World| {
        let waited = before.mechs[0].weapons.iter().any(|mount| mount.wait > 20);
        kills(before, after) && waited && after.mechs[0].weapons.iter().all(|mount| mount.wait <= 1)
    };
    let [with, without] = count(|trial| trial == Trial::Swarm, Upgrade::Frenzy, loaded);
    assert!(with > 5 && without == 0, "{with} {without}");
}

#[test]
fn a_near_miss_loads_the_guns_of_cold_blood() {
    let sooner = |before: &World, after: &World| {
        let waits = |world: &World| world.mechs[0].weapons.iter().map(|mount| u32::from(mount.wait)).max().unwrap();
        events(after, |kind| matches!(kind, EventKind::NearMiss { .. }))
            && waits(before) > 30
            && waits(after) + 15 < waits(before)
    };
    let [with, without] = count(|trial| trial == Trial::Swarm, Upgrade::ColdBlood, sooner);
    assert!(with > 3 && without == 0, "{with} {without}");
}

#[test]
fn a_husk_takes_the_first_hit_after_a_while() {
    let mut shed = Vec::new();
    for seed in 0..3 {
        let world = begin(stage(|trial| trial == Trial::Swarm, &[Upgrade::Husk]), mech("seawall"));
        let mut last = 0;
        watch(world, seed, 60, |before, after| {
            if events(after, |kind| matches!(kind, EventKind::Shed { .. })) {
                assert!(before.has_a_husk() && !after.has_a_husk());
                shed.push(after.tick - last);
                last = after.tick;
            }
        });
    }
    let least = (tuning().husk_time * 60).to_num::<u32>();
    assert!(shed.len() > 2 && shed.iter().all(|ticks| *ticks >= least), "{shed:?}");
}

#[test]
fn a_parried_shot_flies_back() {
    // Whoever holds the blade up is shot at from straight ahead.
    let hurt = |upgrades: &[Upgrade]| {
        let mut world = face_to_face("skipjack", upgrades, 120);
        let (at, other) = (world.mechs[0].position, world.mechs[1].position);
        let mut bot = Bot::new(9, 32_768).with_blade(0);
        let (armor, mut parried) = (world.mechs[1].armor, 0);
        for tick in 0..2_400 {
            let guard = if tick > 60 && tick % 24 < 3 { Buttons::SHOULDERS } else { Buttons::default() };
            let guard = if tick == 0 { Buttons::BLADE } else { guard };
            let shoots = bot.think(&world, 1);
            world.step(&[Input { buttons: guard, ..Input::default() }, shoots]);
            (world.mechs[0].position, world.mechs[1].position) = (at, other);
            (world.mechs[0].velocity, world.mechs[1].velocity) = Default::default();
            world.mechs[0].armor = world.tuning_of(0).armor_max;
            parried += u32::from(events(&world, |kind| matches!(kind, EventKind::ShotParried { .. })));
        }
        (parried, armor - world.mechs[1].armor)
    };
    let (parried, lost) = hurt(&[]);
    assert!(parried > 0 && lost == Fp::ZERO, "{parried} {lost}");
    let (parried, lost) = hurt(&[Upgrade::MirrorScales]);
    assert!(parried > 0 && lost > fp_int(50), "{parried} {lost}");
}

#[test]
fn a_mech_brings_its_engines_its_core_and_its_weight() {
    let of = |upgrades: &[Upgrade]| begin(stage(|trial| trial == Trial::Duel, upgrades), mech("seawall"));
    let (usual, hot) = (of(&[]), of(&[Upgrade::Firetail]));
    assert!(
        hot.rig(0).body.blast_reach > usual.rig(0).body.blast_reach && hot.rig(1).body.blast_burn == usual.rig(1).body.blast_burn
    );
    for (upgrade, core) in [(Upgrade::Floodtide, "floodtide"), (Upgrade::Broadside, "broadside"), (Upgrade::Molt, "molt")] {
        assert_eq!(of(&[upgrade]).mechs[0].loadout.get(mech_sim::Slot::Core).id, core);
    }
    // As fast as it gets, straight into somebody who stays where they are.
    let ram = |upgrades: &[Upgrade]| {
        let mut world = face_to_face("seawall", upgrades, 300);
        let (armor, other) = ([0, 1].map(|mech| world.mechs[mech].armor), world.mechs[1].position);
        for _ in 0..360 {
            (world.mechs[0].velocity, world.mechs[0].nerve.momentum) = (Vec3Fp { z: fp_int(-150), ..Vec3Fp::default() }, Fp::ONE);
            world.step(&[Input { move_forward: 127, ..Input::default() }, Input::default()]);
            if events(&world, |kind| matches!(kind, EventKind::Rammed { .. })) {
                return [0, 1].map(|mech: usize| armor[mech] - world.mechs[mech].armor);
            }
            world.mechs[0].position.y = other.y;
            (world.mechs[1].position, world.mechs[1].velocity) = (other, Vec3Fp::default());
        }
        panic!("they never met");
    };
    let ([own, theirs], [less, more]) = (ram(&[]), ram(&[Upgrade::Hammerhead]));
    assert!(more > theirs && less <= own && less == Fp::ZERO, "{own} {theirs}, {less} {more}");
}

#[test]
fn a_whole_run_can_be_flown_and_so_can_the_one_after_it() {
    let runs = runs(0..12, Level::Easy, LAP + LEG);
    let most = runs.iter().map(|run| run.fights.len()).max().unwrap();
    assert!(most > usize::from(LAP), "the best got through {most}");
    assert!(runs.iter().any(|run| run.lost), "and not everybody does");
}
