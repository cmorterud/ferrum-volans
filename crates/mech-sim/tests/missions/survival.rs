//! Survival runs: that they can be flown from end to end, that the same one is the same again, and that what a mech picks up
//! does what its card says, and nothing outside of a run.
#![allow(clippy::float_arithmetic)]

use crate::common::{design, forms};
use mech_sim::{
    Bot, Buttons, Carried, EventKind, Fp, Input, LAP, LEG, Level, Loadout, Offer, Outcome, Place, RunStage, Strikes, Trial, Tuning,
    Upgrade, Upgrades, Vec3Fp, World, fp_int,
};

const MECHS: [&str; 7] = ["seawall", "skipjack", "cloudburst", "crosscurrent", "marlin", "carapace", "groundswell"];

/// What the game has switched on, and whatever is to be tried, as in `SET=run_normal=50`.
fn tuning() -> Tuning {
    let on = Fp::ONE;
    let switched =
        Tuning { nerve_on: on, commit_on: on, grab_on: on, joust_on: on, topple_on: on, limb_on: on, acts_on: on, ..Tuning::default() };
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
    let all = (0..).flat_map(|seed| (0..LAP).map(move |number| RunStage { number, carried, ..RunStage::first(seed, Level::Normal) }));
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
            println!("  {}: {won:3} of {:3} won, {:.2} left, {:3.0} s", number + 1, here.len(), mean(|one| one.1), mean(|one| one.2));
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
