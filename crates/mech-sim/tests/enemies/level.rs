//! How well a bot plays: that each level is easier than the next, and by how much.
#![allow(clippy::float_arithmetic)]

use mech_sim::parts::ITEMS;
use mech_sim::{Arena, Bot, Buttons, EventKind, Fp, Level, Loadout, Slot, Tuning, World};

/// What came of some fights, all in all. The first of each two is the player's.
#[derive(Default, Clone, Copy, Debug)]
struct Tally {
    minutes: f64,
    kills: [f64; 2],
    damage: [f64; 2],
    /// Shots the bot fired.
    shots: f64,
}

impl Tally {
    fn and(self, other: Self) -> Self {
        let both = |a: [f64; 2], b: [f64; 2]| [a[0] + b[0], a[1] + b[1]];
        Self {
            minutes: self.minutes + other.minutes,
            kills: both(self.kills, other.kills),
            damage: both(self.damage, other.damage),
            shots: self.shots + other.shots,
        }
    }
}

/// Numbers to try, as in `SET=normal_miss=4,normal_lull=3`.
fn tuning() -> Tuning {
    let mut tuning = Tuning::default();
    for pair in std::env::var("SET").unwrap_or_default().split(',').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').expect("NAME=VALUE");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// A stand-in for a player who forgets the weapon in the left hand, against a bot of this level.
fn fight(level: Level, bots_mech: Loadout, seed: u32, seconds: u32) -> Tally {
    let mut world = World::with_loadouts(Arena::colony(), tuning(), &[Loadout::default(), bots_mech]);
    world.set_level(1, level);
    let mut bots = [Bot::new(seed, 0), Bot::new(seed + 77, 0x8000)];
    let mut tally = Tally { minutes: f64::from(seconds) / 60.0, ..Tally::default() };
    for _ in 0..seconds * 60 {
        let mut inputs = [0, 1].map(|index| bots[index].think(&world, index));
        inputs[0].buttons = inputs[0].buttons.without(Buttons::LEFT_HAND);
        if std::env::var_os("FORGETS").is_some() {
            inputs[0].buttons = inputs[0].buttons.without(Buttons::REPRISAL);
        }
        world.step(&inputs);
        for event in &world.events {
            match event.kind {
                EventKind::Hit { damage, by, .. } | EventKind::Blasted { damage, by } if by != event.mech => {
                    tally.damage[by] += damage.to_num::<f64>();
                }
                EventKind::Launched { .. } if event.mech == 1 => tally.shots += 1.0,
                _ => {}
            }
        }
    }
    tally.kills = [0, 1].map(|index| f64::from(world.mechs[index].kills));
    tally
}

fn fights(level: Level, bots_mech: Loadout, count: u32, seconds: u32) -> Tally {
    std::thread::scope(|scope| {
        let running: Vec<_> =
            (0..count).map(|seed| scope.spawn(move || fight(level, bots_mech, seed * 13 + 1, seconds))).collect();
        running.into_iter().map(|one| one.join().unwrap()).fold(Tally::default(), Tally::and)
    })
}

#[test]
fn each_level_hurts_less_than_the_next_and_still_fills_the_sky() {
    let [easy, normal, hard] = Level::ALL.map(|level| fights(level, Loadout::default(), 12, 90));
    let told = format!("{easy:?}\n{normal:?}\n{hard:?}");
    assert!(easy.damage[1] < normal.damage[1] * 0.8 && normal.damage[1] < hard.damage[1] * 0.8, "{told}");
    assert!(easy.damage[1] > hard.damage[1] * 0.15, "it is still a fight: {told}");
    assert!(normal.shots > hard.shots * 0.7 && easy.shots > hard.shots * 0.5, "{told}");
}

#[test]
fn hard_is_the_bot_as_it_always_was_and_the_others_count_in_the_checksum() {
    let play = |level: Option<Level>| {
        let mut world = World::new(Arena::colony(), Tuning::default(), 2);
        if let Some(level) = level {
            world.set_level(1, level);
        }
        let mut bots = [Bot::new(1, 0), Bot::new(2, 0x8000)];
        let at_the_start = world.checksum();
        for _ in 0..1_800 {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
        }
        (at_the_start, world.checksum())
    };
    assert_eq!(play(Some(Level::Hard)), play(None));
    assert_eq!(play(Some(Level::Easy)), play(Some(Level::Easy)));
    assert!(play(Some(Level::Normal)).0 != play(None).0 && play(Some(Level::Normal)).0 != play(Some(Level::Easy)).0);
}

/// Shots go wide of who moves and never of who stands.
#[test]
fn an_easy_bot_misses_who_keeps_moving() {
    let hits = |level: Level, moves: i8| {
        let mut world = World::new(Arena::flat(4_000), Tuning::default(), 2);
        world.set_level(1, level);
        world.tuning.bot_moves = Fp::ZERO;
        world.tuning.armor_max = mech_sim::fp_int(20_000);
        world.mechs.iter_mut().for_each(|mech| mech.armor = world.tuning.armor_max);
        world.mechs[0].position = mech_sim::Vec3Fp::ints(-150, 0, 120);
        world.mechs[1].position = mech_sim::Vec3Fp::ints(0, 0, -120);
        let mut bot = Bot::new(5, 0x8000);
        let (mut fired, mut hit) = (0, 0);
        for tick in 0..3_600 {
            // To and fro, so that it stays near.
            let way = if tick / 200 % 2 == 0 { moves } else { -moves };
            let input = mech_sim::Input { move_right: way, ..Default::default() };
            let mut aimed = bot.think(&world, 1);
            aimed.buttons = aimed.buttons.without(Buttons::SHOULDERS).without(Buttons::LEFT_HAND);
            world.step(&[input, aimed]);
            for event in &world.events {
                fired += u32::from(matches!(event.kind, EventKind::Launched { .. }));
                hit += u32::from(matches!(event.kind, EventKind::Hit { .. }));
            }
        }
        assert!(fired > 10, "{fired}");
        f64::from(hit) / f64::from(fired)
    };
    assert!(hits(Level::Easy, 0) > 0.95 && hits(Level::Hard, 127) > 0.7);
    let [easy, normal] = [Level::Easy, Level::Normal].map(|level| hits(level, 127));
    assert!(easy < normal && normal < 0.75, "{easy} {normal}");
}

/// `cargo test --release -p mech-sim --test enemies level:: -- --ignored --nocapture`, with ONLY=sunspear,loom for some, and
/// SET. With FORGETS=1 the player never uses a reprisal either. FIGHTS=96 is surer.
#[test]
#[ignore = "prints how a player with two weapons fares against each level, to tune by"]
fn level_table() {
    println!("the bot's   level   a minute: destroys it, is destroyed, damage dealt, taken, shots at it");
    let only = std::env::var("ONLY").unwrap_or_default();
    let many = std::env::var("FIGHTS").map_or(32, |many| many.parse().expect("a number"));
    let mechs = ITEMS.iter().filter(|item| item.fires.is_some()).filter_map(|item| {
        let mut loadout = Loadout::default();
        let slot = Slot::MOUNTS.into_iter().find(|slot| slot.choices().any(|choice| choice.id == item.id))?;
        loadout.set(slot, item.id).ok().map(|()| (item.id, loadout))
    });
    for (name, mech) in std::iter::once(("standard", Loadout::default())).chain(mechs) {
        if !only.is_empty() && !only.split(',').any(|one| one == name) {
            continue;
        }
        for level in Level::ALL {
            let all = fights(level, mech, if name == "standard" { many } else { 12 }, 180);
            let [won, lost, dealt, taken, shots] =
                [all.kills[0], all.kills[1], all.damage[0], all.damage[1], all.shots].map(|sum| sum / all.minutes);
            println!("{name:11} {:7} {won:5.2} {lost:5.2} {dealt:6.0} {taken:6.0} {shots:5.0}", level.name());
        }
    }
}
