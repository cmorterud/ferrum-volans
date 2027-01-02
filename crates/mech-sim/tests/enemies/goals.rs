//! Battles with something to fight over: relays to take, and siege guns to guard and to break.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Army, Bot, Buttons, CELLS, Contest, EventKind, Fp, GunPhase, Input, Level, Loadout, News, Place, Tuning, Vec3Fp,
    World, fp_int, math,
};

/// A battle as the game starts one: the other side brings every kind of light mech.
fn battle(place: Place, army: Army) -> World {
    let side = [Loadout::default(); 3];
    let mut world = World::for_battle(place.arena(), tuning(), [&side, &side], 15);
    world.field(army);
    if std::env::var_os("PLAIN").is_none() {
        world.stake_out();
    }
    if let Some(level) = std::env::var("LEVEL").ok().and_then(|name| Level::named(&name)) {
        (0..world.mechs.len()).for_each(|mech| world.set_level(mech, level));
    }
    world
}

/// Numbers to try, as in `SET=goal_worth=30`.
fn tuning() -> Tuning {
    let mut tuning = Tuning::default();
    for pair in std::env::var("SET").unwrap_or_default().split(',').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').expect("NAME=VALUE");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

fn bots(world: &World, seed: u32) -> Vec<Bot> {
    world.mechs.iter().enumerate().map(|(index, mech)| Bot::new(seed * 100 + index as u32, mech.aim_yaw)).collect()
}

fn step(world: &mut World, bots: &mut [Bot]) {
    let inputs: Vec<Input> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(world, index)).collect();
    world.step(&inputs);
}

#[derive(Default, Clone, Copy, Debug)]
struct Tally {
    minutes: f64,
    won: [f64; 2],
    left: f64,
    taken: f64,
    called: f64,
    broke: f64,
    fired: f64,
    /// Seconds from landing until it broke, summed.
    took: f64,
    /// Cells that full and light ones broke.
    cells: [f64; 2],
    /// Share of the time in which nobody holds each relay, and the first and the second side do.
    held: [[f64; 3]; 3],
    fell: [f64; 2],
}

fn play(place: Place, army: Army, seed: u32) -> Tally {
    let mut world = battle(place, army);
    let mut bots = bots(&world, seed);
    let mut tally = Tally::default();
    let mut landed = [0; 2];
    while world.battle.as_ref().unwrap().winner.is_none() && world.tick < 60 * 900 {
        step(&mut world, &mut bots);
        for event in &world.events {
            match event.kind {
                EventKind::Goals(News::Taken { .. }) => tally.taken += 1.0,
                EventKind::Goals(News::GunComes { .. }) => tally.called += 1.0,
                EventKind::Goals(News::GunLands { side }) => landed[usize::from(side)] = world.tick,
                EventKind::Goals(News::GunStrikes { .. }) => tally.fired += 1.0,
                EventKind::Goals(News::GunBreaks { side }) => {
                    tally.broke += 1.0;
                    tally.took += f64::from(world.tick - landed[usize::from(side)]) / 60.0;
                }
                EventKind::Destroyed { by } if event.mech >= world.first_fixture() => {
                    tally.cells[usize::from(!world.is_mech(by))] += 1.0;
                }
                EventKind::Destroyed { .. } => tally.fell[usize::from(!world.is_mech(event.mech))] += 1.0,
                _ => {}
            }
        }
        for (relay, held) in world.contest.iter().flat_map(|contest| &contest.relays).zip(&mut tally.held) {
            held[relay.owner.map_or(0, |owner| usize::from(owner) + 1)] += 1.0;
        }
    }
    let battle = world.battle.as_ref().unwrap();
    tally.minutes = f64::from(world.tick) / 3_600.0;
    if let Some(winner) = battle.winner {
        tally.won[usize::from(winner)] = 1.0;
        tally.left = f64::from(battle.strength[usize::from(winner)]);
    }
    tally.held = tally.held.map(|held| held.map(|ticks| ticks / f64::from(world.tick)));
    tally
}

/// `cargo test --release -p mech-sim --test enemies -- --ignored --nocapture goals::goals_table`, with FIGHTS, ARMY, PLACE and SET.
#[test]
#[ignore = "prints how battles over relays and guns go, to tune by"]
fn goals_table() {
    let count: u32 = std::env::var("FIGHTS").map_or(8, |count| count.parse().unwrap());
    let army = std::env::var("ARMY").map_or(Army::Mixed, |name| Army::named(&name).unwrap());
    let only = std::env::var("PLACE").ok().map(|name| Place::named(&name).expect("a place"));
    let places = Place::ALL.into_iter().filter(|place| place.holds_battles() && only.is_none_or(|only| only == *place));
    for place in places {
        let seeds: Vec<u32> = (1..=count).collect();
        let all: Vec<Tally> = std::thread::scope(|scope| {
            let of = |some: &[u32]| {
                let some = some.to_vec();
                scope.spawn(move || some.into_iter().map(|seed| play(place, army, seed)).collect::<Vec<_>>())
            };
            let running: Vec<_> = seeds.chunks(seeds.len().div_ceil(4)).map(of).collect();
            running.into_iter().flat_map(|one| one.join().unwrap()).collect()
        });
        let fights = all.len() as f64;
        let mean = |of: fn(&Tally) -> f64| all.iter().map(of).sum::<f64>() / fights;
        let lengths: Vec<f64> = all.iter().map(|tally| tally.minutes).collect();
        let (least, most) = (lengths.iter().copied().fold(99.0, f64::min), lengths.iter().copied().fold(0.0, f64::max));
        println!(
            "{:>10}: {:.1} min ({least:.1} to {most:.1}), won {:.0}:{:.0} with {:.0} left; {:.1} relays taken; guns {:.1} called, {:.1} broken after {:.0} s, {:.1} fired; cells by full {:.1}, by light {:.1}; lost {:.0} full, {:.0} light; held {}",
            place.name(),
            mean(|tally| tally.minutes),
            mean(|tally| tally.won[0]) * fights,
            mean(|tally| tally.won[1]) * fights,
            mean(|tally| tally.left),
            mean(|tally| tally.taken),
            mean(|tally| tally.called),
            mean(|tally| tally.broke),
            mean(|tally| tally.took) / mean(|tally| tally.broke).max(0.01),
            mean(|tally| tally.fired),
            mean(|tally| tally.cells[0]),
            mean(|tally| tally.cells[1]),
            mean(|tally| tally.fell[0]),
            mean(|tally| tally.fell[1]),
            [0, 1, 2]
                .map(|relay| {
                    let share = |side: usize| all.iter().map(|tally| tally.held[relay][side]).sum::<f64>() / fights * 100.0;
                    format!("{:.0}/{:.0}", share(1), share(2))
                })
                .join(" "),
        );
    }
}

/// Every place has room for all of it, with the same ground for both sides.
#[test]
fn relays_and_guns_stand_on_clear_ground_everywhere() {
    for place in Place::ALL.into_iter().filter(|place| place.holds_battles()) {
        let world = battle(place, Army::Rockets);
        let contest = world.contest.as_ref().unwrap();
        let all: Vec<Vec3Fp> = contest.relays.iter().map(|relay| relay.at).chain(contest.guns.iter().map(|gun| gun.at)).collect();
        let whole = |at: &Vec3Fp| (at.x.to_num::<i32>(), at.y.to_num::<i32>(), at.z.to_num::<i32>());
        println!("{}: {:?}", place.name(), all.iter().map(whole).collect::<Vec<_>>());
        for (index, at) in all.iter().enumerate() {
            // Nothing in the way of whoever walks up to it.
            let blocks = world
                .arena
                .solids
                .iter()
                .map(|solid| (solid, 20))
                .chain(world.arena.props().iter().map(|prop| (&prop.solid, 20)));
            let near = blocks.filter(|(solid, _)| solid.max.y > at.y + Fp::ONE && solid.min.y < at.y + fp_int(30));
            let room = if (3..5).contains(&index) { 25 } else { 14 };
            let taken = near.filter(|(solid, _)| (solid.nearest(at.flat()) - at.flat()).length() < room).count();
            assert_eq!(taken, 0, "{} has something at {at:?}", place.name());
            assert!(all[..index].iter().all(|other| (*other - *at).length() > 150), "{}: {all:?}", place.name());
        }
        for (own, others) in [(all[0], all[2]), (all[3], all[4])] {
            assert_eq!((own + others).flat().length(), Fp::ZERO, "{}: one side has the better ground", place.name());
        }
        // As far from one start as from the other, or nearly.
        let far = [0, 1].map(|side| (world.arena.spawns[side].0 - all[1]).length());
        assert!((far[0] - far[1]).abs() < 160, "{}: {far:?}", place.name());
    }
}

/// One full mech a side, which stays where it is put, and nobody to shoot at it.
fn alone() -> World {
    let mut world = World::for_battle(Arena::colony(), Tuning::default(), [&[Loadout::default()], &[Loadout::default()]], 0);
    world.stake_out();
    world.mechs[1].position = Vec3Fp::ints(-900, 0, -900);
    world
}

fn contest(world: &World) -> &Contest {
    world.contest.as_ref().unwrap()
}

/// Steps until that many seconds are over, with these buttons held, and gives what was told of.
fn wait(world: &mut World, seconds: i32, buttons: Buttons) -> Vec<News> {
    let mut news = Vec::new();
    for _ in 0..seconds * 60 {
        let own = &world.mechs[0];
        let input = Input { buttons, yaw: own.aim_yaw, pitch: own.aim_pitch, ..Input::default() };
        world.step(&[input, Input::default()]);
        news.extend(world.events.iter().filter_map(|event| match event.kind {
            EventKind::Goals(news) => Some(news),
            _ => None,
        }));
    }
    news
}

const NOTHING: Buttons = Buttons(0);

#[test]
fn whoever_stays_at_a_relay_takes_it_and_it_stays_theirs_until_somebody_else_comes() {
    let mut world = alone();
    world.mechs[0].position = contest(&world).relays[2].at;
    assert_eq!(wait(&mut world, 4, NOTHING), []);
    assert_eq!(wait(&mut world, 2, NOTHING), [News::Taken { relay: 2, side: 0 }]);
    world.mechs[0].position = Vec3Fp::ints(0, 0, 440);
    assert_eq!(wait(&mut world, 20, NOTHING), [], "it needs nobody there");
    world.mechs[1].position = contest(&world).relays[2].at;
    assert_eq!(wait(&mut world, 6, NOTHING), [News::Lost { relay: 2 }]);
    assert_eq!(wait(&mut world, 6, NOTHING), [News::Taken { relay: 2, side: 1 }]);
    // While both are there nothing moves.
    world.mechs[0].position = contest(&world).relays[2].at + Vec3Fp::ints(30, 0, 0);
    assert_eq!(wait(&mut world, 10, NOTHING), []);
}

/// As if the first side had held one relay for long enough.
fn with_a_gun() -> World {
    let mut world = alone();
    world.mechs[0].position = contest(&world).relays[0].at;
    world.contest.as_mut().unwrap().guns[0].charge = Fp::lit("0.99");
    world.contest.as_mut().unwrap().guns[1].charge = Fp::lit("0.5");
    wait(&mut world, 10, NOTHING);
    wait(&mut world, 2, NOTHING);
    assert!(contest(&world).guns[0].stands(), "{:?}", contest(&world).guns[0]);
    world
}

#[test]
fn a_gun_that_nobody_breaks_fires_and_takes_the_relays_with_it() {
    let mut world = with_a_gun();
    let before = world.battle.as_ref().unwrap().strength;
    let news = wait(&mut world, 36, NOTHING);
    assert_eq!(news[..2], [News::GunFires { side: 0 }, News::Lost { relay: 0 }]);
    // Whoever still stands there has it again soon.
    assert!(news.contains(&News::GunStrikes { side: 0 }), "{news:?}");
    let battle = world.battle.as_ref().unwrap();
    assert_eq!(battle.strength, [before[0], before[1] - world.tuning.goal_worth.to_num::<u16>()]);
    assert_eq!(contest(&world).guns[1].charge, Fp::lit("0.5"), "the other side's goes on from where it was");
}

/// Puts the second side's mech this far from the first one's gun, looking at one of its cells, and has it fire all it has.
fn shoot_from(world: &mut World, out: i32, seconds: i32) -> Vec<News> {
    let gun = contest(world).guns[0].clone();
    let way = (gun.cell(0) - gun.at).flat().normalized();
    let mut news = Vec::new();
    for tick in 0..seconds * 60 {
        // Whichever is left, with nothing in between.
        let cells = contest(world).cells(0);
        let Some(index) = (0..CELLS).find(|index| cells[*index].standing()) else { break };
        let way = if index == 0 { way } else { (gun.cell(index) - gun.at).flat().normalized() };
        let mech = &mut world.mechs[1];
        mech.position = gun.at.with_flat(gun.at.flat() + way.scaled(fp_int(out)));
        mech.velocity = Vec3Fp::ZERO;
        let yaw = math::yaw_of(-way);
        let buttons =
            if tick % 20 < 10 { Buttons::RIGHT_HAND.with(Buttons::LEFT_HAND).with(Buttons::SHOULDERS) } else { NOTHING };
        world.step(&[Input::default(), Input { buttons, yaw, ..Input::default() }]);
        news.extend(world.events.iter().filter_map(|event| match event.kind {
            EventKind::Goals(news) => Some(news),
            _ => None,
        }));
    }
    news
}

#[test]
fn a_gun_breaks_from_within_its_field_and_not_from_outside() {
    let mut world = with_a_gun();
    shoot_from(&mut world, 70, 12);
    assert!(contest(&world).cells(0).iter().all(|cell| cell.armor == world.tuning.goal_cell), "nothing gets in");
    let before = world.battle.as_ref().unwrap().strength;
    let news = shoot_from(&mut world, 32, 15);
    assert!(contest(&world).cells(0).iter().all(|cell| !cell.standing()), "{:?}", contest(&world).cells(0));
    assert!(news.contains(&News::GunBreaks { side: 0 }) || wait(&mut world, 1, NOTHING).contains(&News::GunBreaks { side: 0 }));
    let after = world.battle.as_ref().unwrap().strength;
    assert_eq!(after, [before[0] - world.tuning.goal_lost.to_num::<u16>(), before[1]]);
    assert_eq!(contest(&world).guns[0].charge, Fp::ZERO);
}

/// Like `a_battle_is_the_same_every_time_and_from_a_copy`, and with what else there is to fight over counted in.
#[test]
fn a_battle_over_relays_is_the_same_from_a_copy_and_its_checksum_sees_all_of_it() {
    let mut world = battle(Place::Colony, Army::Mixed);
    let mut its = bots(&world, 3);
    (0..5_400).for_each(|_| step(&mut world, &mut its));
    let (mut copy, mut others) = (world.clone(), its.clone());
    (0..1_800).for_each(|_| step(&mut world, &mut its));
    (0..1_800).for_each(|_| step(&mut copy, &mut others));
    assert_eq!(world.checksum(), copy.checksum());
    let changes: [fn(&mut Contest); 6] = [
        |contest| contest.relays[1].pull += Fp::DELTA,
        |contest| contest.relays[1].owner = if contest.relays[1].owner.is_some() { None } else { Some(1) },
        |contest| contest.guns[1].charge += Fp::DELTA,
        |contest| contest.guns[0].phase = GunPhase::Aims(77),
        |contest| contest.guns[0].at.x += Fp::DELTA,
        |contest| contest.field += Fp::DELTA,
    ];
    for (index, change) in changes.iter().enumerate() {
        let mut other = world.clone();
        change(other.contest.as_mut().unwrap());
        assert_ne!(other.checksum(), world.checksum(), "change {index}");
    }
    let mut plain = world.clone();
    plain.contest = None;
    assert_ne!(plain.checksum(), world.checksum());
}

/// Bots and light mechs go for all of it, on both sides: relays change hands, and guns are called down.
#[test]
fn bots_fight_over_all_of_it() {
    let tally = play(Place::Colony, Army::Mixed, 1);
    assert!(tally.taken >= 8.0 && tally.called >= 2.0 && tally.cells[0] + tally.cells[1] >= 1.0, "{tally:?}");
    assert!(tally.won != [0.0; 2] && (3.0..9.0).contains(&tally.minutes), "{tally:?}");
}
