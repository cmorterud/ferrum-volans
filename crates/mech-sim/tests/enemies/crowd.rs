//! What it is like to be the player in a large battle: how much fire has to be dodged, and where.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Army, Bot, Buttons, EventKind, Fp, Input, Level, Loadout, Place, TroopKind, Tuning, Vec2Fp, Vec3Fp, Weapon, World,
    fp_int,
};
use std::collections::BTreeMap;

/// Where the stand-in for the player keeps itself.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stays {
    /// Out of the thick of it, on its own side.
    Edge,
    /// Where a bot would be: near its target, with friends about.
    Front,
    /// Alone among the enemy's.
    Middle,
}

#[derive(Default, Clone, Copy, Debug)]
struct Tally {
    /// Seconds alive, and in all.
    alive: f64,
    seconds: f64,
    deaths: f64,
    kills: f64,
    /// Damage taken from full mechs and from light ones.
    taken: [f64; 2],
    /// Times that somebody's fire came to be on course for it.
    attacks: f64,
    /// Seconds in which that of three or more was at once.
    crowded: f64,
    /// Shots of the enemy's that were within 150 m of it, summed over ticks, and those on course.
    near: f64,
    on_course: f64,
    /// Times a near miss filled the nerve, all of it.
    nerve: f64,
    won: f64,
    fights: f64,
    /// How deep in it it was, summed over seconds.
    deep: f64,
    /// How much more its side had left at the end than the other.
    ahead: f64,
    /// What each side lost: full mechs and light ones.
    lost: [[f64; 2]; 2],
}

impl Tally {
    fn and(self, other: Self) -> Self {
        Self {
            alive: self.alive + other.alive,
            seconds: self.seconds + other.seconds,
            deaths: self.deaths + other.deaths,
            kills: self.kills + other.kills,
            taken: [self.taken[0] + other.taken[0], self.taken[1] + other.taken[1]],
            attacks: self.attacks + other.attacks,
            crowded: self.crowded + other.crowded,
            near: self.near + other.near,
            on_course: self.on_course + other.on_course,
            nerve: self.nerve + other.nerve,
            won: self.won + other.won,
            fights: self.fights + other.fights,
            deep: self.deep + other.deep,
            ahead: self.ahead + other.ahead,
            lost: [0, 1].map(|side| [0, 1].map(|light| self.lost[side][light] + other.lost[side][light])),
        }
    }
}

/// Numbers to try, as in `SET=troop_gap=1`. Near misses and speed count, as for whoever plays.
fn tuning() -> Tuning {
    let mut tuning = Tuning { nerve_on: Fp::ONE, ..Tuning::default() };
    for pair in std::env::var("SET").unwrap_or_default().split(',').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').expect("NAME=VALUE");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// Pushes a mech toward a place, and round it once it is there.
fn steer(world: &World, mech: usize, input: &mut Input, stays: Stays) {
    let me = world.mechs[mech].position.flat();
    let mut foes: Vec<Vec2Fp> =
        world.units().filter(|(_, unit)| unit.alive && unit.side == 1).map(|(_, unit)| unit.position.flat()).collect();
    if foes.is_empty() {
        return;
    }
    foes.sort_by_key(|foe| (*foe - me).length());
    let near = &foes[..foes.len().min(8)];
    let middle = near.iter().fold(Vec2Fp::ZERO, |sum, foe| sum + foe.scaled(Fp::ONE / near.len() as i32));
    let away = (me - middle).length();
    let wants: Fp = if stays == Stays::Edge { Fp::from_num(330) } else { Fp::from_num(45) };
    let way = (middle - me).normalized();
    let round = Vec2Fp::new(-way.z, way.x).scaled(if (world.tick / 420).is_multiple_of(2) { Fp::ONE } else { -Fp::ONE });
    let gap = ((away - wants) / 60).clamp(-Fp::ONE, Fp::ONE);
    let go = (way.scaled(gap) + round.scaled(Fp::lit("0.8"))).normalized();
    let turn = f64::from(input.yaw) / 65_536.0 * std::f64::consts::TAU;
    let ahead = (-turn.sin(), -turn.cos());
    let (x, z): (f64, f64) = (go.x.to_num(), go.z.to_num());
    input.move_forward = ((x * ahead.0 + z * ahead.1) * 127.0) as i8;
    input.move_right = ((x * -ahead.1 + z * ahead.0) * 127.0) as i8;
}

/// `level` is None for a battle that spares nobody and is on hard, as they all were at first. Of `people` who stay there, one or
/// two, it is about the first.
fn play(stays: Stays, level: Option<Level>, people: usize, seed: u32, seconds: u32) -> Tally {
    let side = [Loadout::default(); 3];
    let place = std::env::var("PLACE").map_or(Place::Colony, |name| Place::named(&name).expect("a place"));
    let mut world = World::for_battle(place.arena(), tuning(), [&side, &side], 15);
    let foes = std::env::var("ARMY").unwrap_or(Army::Rockets.name().into());
    match Army::named(&foes) {
        Some(army) => world.field(army),
        None => (15..30).zip(foes.split(',').cycle()).for_each(|(index, name)| {
            world.enlist(index, TroopKind::named(name).expect("an army, or kinds of light mechs"));
        }),
    }
    if std::env::var_os("GOALS").is_some() {
        world.stake_out();
    }
    // A person: neither as quick nor as sure as a bot at its best.
    let good = if std::env::var_os("GOOD").is_some() { Level::Hard } else { Level::Normal };
    (people..6).for_each(|mech| world.set_rewards(mech, Level::Normal));
    if let Some(level) = level {
        if people == 2 {
            world.cover_two(level)
        } else {
            world.cover(0, level)
        };
        // As in the game: of the friends that are left the first is a level better.
        (people..6).for_each(|mech| world.set_level(mech, if mech == people { level.next() } else { level }));
    }
    (0..people).for_each(|mech| world.set_level(mech, good));
    let mut bots: Vec<_> = (0..6).map(|index| Bot::new(seed * 100 + index, world.mechs[index as usize].aim_yaw)).collect();
    let mut tally = Tally { fights: 1.0, ..Tally::default() };
    let mut since: BTreeMap<u8, u32> = BTreeMap::new();
    let mut nerve = Fp::ZERO;
    while world.battle.as_ref().unwrap().winner.is_none() && world.tick < 60 * seconds {
        let mut inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
        for (mech, input) in inputs.iter_mut().enumerate().take(people) {
            // It forgets a weapon, as somebody new does.
            input.buttons = input.buttons.without(Buttons::LEFT_HAND);
            if stays != Stays::Front && world.mechs[mech].alive() && !input.buttons.has(Buttons::QUICK_BOOST) {
                steer(&world, mech, input, stays);
                input.buttons = input.buttons.without(Buttons::AFTERBURNER);
            }
        }
        world.step(&inputs);
        tally.seconds += 1.0 / 60.0;
        for event in &world.events {
            match event.kind {
                EventKind::Destroyed { by } => {
                    tally.deaths += f64::from(event.mech == 0);
                    let side = usize::from(world.side(event.mech));
                    tally.lost[side][usize::from(!world.is_mech(event.mech))] += 1.0;
                    tally.kills += f64::from(u8::from(by == 0));
                }
                EventKind::Hit { damage, by, .. } | EventKind::Blasted { damage, by } if event.mech == 0 && by != 0 => {
                    tally.taken[usize::from(!world.is_mech(by))] += damage.to_num::<f64>();
                }
                _ => {}
            }
        }
        let charge = world.mechs[0].nerve.charge;
        tally.nerve += (charge - nerve).max(Fp::ZERO).to_num::<f64>();
        nerve = charge;
        if !world.mechs[0].alive() {
            continue;
        }
        tally.alive += 1.0 / 60.0;
        tally.deep += world.depth(0).map_or(0.0, |deep| deep.to_num::<f64>()) / 60.0;
        let mut now = Vec::new();
        for shot in world.projectiles.iter().filter(|shot| world.side(usize::from(shot.owner)) == 1) {
            let close: Vec3Fp = shot.position - world.mechs[0].middle();
            tally.near += f64::from(u8::from(close.length() < 150));
            if world.on_course(shot, 0).is_some_and(|seconds| seconds < Fp::lit("0.7")) {
                tally.on_course += 1.0;
                now.push(shot.owner);
            }
        }
        now.sort_unstable();
        now.dedup();
        tally.crowded += if now.len() >= 3 { 1.0 / 60.0 } else { 0.0 };
        for owner in now {
            let last = since.insert(owner, world.tick);
            tally.attacks += f64::from(u8::from(last.is_none_or(|last| world.tick - last > 30)));
        }
    }
    let battle = world.battle.unwrap();
    tally.won = f64::from(u8::from(battle.winner == Some(0)));
    tally.ahead = f64::from(battle.strength[0]) - f64::from(battle.strength[1]);
    tally
}

fn fights(stays: Stays, level: Option<Level>, people: usize, count: u32, seconds: u32) -> Tally {
    let seeds: Vec<u32> = (1..=count).collect();
    std::thread::scope(|scope| {
        let of = |some: Vec<u32>| {
            scope.spawn(move || {
                some.into_iter().map(|seed| play(stays, level, people, seed, seconds)).fold(Tally::default(), Tally::and)
            })
        };
        let running: Vec<_> = seeds.chunks(count.div_ceil(4) as usize).map(|some| of(some.to_vec())).collect();
        running.into_iter().map(|one| one.join().unwrap()).fold(Tally::default(), Tally::and)
    })
}

/// `cargo test --release -p mech-sim --test enemies crowd:: -- --ignored --nocapture`, with SET, and with ONLY="Front normal" for some of it.
/// PEOPLE=2 has two of them side by side. FIGHTS=48 is surer. ARMY=mixed is the other army, ARMY=lancer,stoker is of those, PLACE=drift is elsewhere, and GOALS=1 is over relays and siege guns.
#[test]
#[ignore = "prints what a player has to dodge in a battle, by where they are, to tune by"]
fn crowd_table() {
    let many = std::env::var("FIGHTS").map_or(16, |many| many.parse().expect("a number"));
    println!(
        "stays   level     deaths, kills a minute; damage a minute by full, light; attacks a second, share of time with 3 at once; enemy shots near, on course; nerve filled a minute; won"
    );
    let people = std::env::var("PEOPLE").map_or(1, |people| people.parse().expect("1 or 2"));
    let only = std::env::var("ONLY").unwrap_or_default();
    for level in [None].into_iter().chain(Level::ALL.map(Some)) {
        let name = level.map_or("as it was", Level::name);
        for stays in [Stays::Edge, Stays::Front, Stays::Middle] {
            if !format!("{stays:?} {}", name).contains(&only) {
                continue;
            }
            let all = fights(stays, level, people, many, 400);
            let (minutes, alive) = (all.seconds / 60.0, all.alive);
            println!(
                "{:7} {:9} {:5.2} {:5.2}  {:5.0} {:5.0}  {:5.2} {:4.0}%  {:5.1} {:5.2}  {:5.2}  {:3.0}% of {:.0}, {:.0} s each, {:.2} deep, ahead by {:.0}, lost full and light {:.0} {:.0}, they {:.0} {:.0}",
                format!("{stays:?}"),
                name,
                all.deaths / (alive / 60.0),
                all.kills / minutes,
                all.taken[0] / (alive / 60.0),
                all.taken[1] / (alive / 60.0),
                all.attacks / alive,
                all.crowded / alive * 100.0,
                all.near / alive / 60.0,
                all.on_course / alive / 60.0,
                all.nerve / minutes,
                all.won / all.fights * 100.0,
                all.fights,
                all.seconds / all.fights,
                all.deep / alive,
                all.ahead / all.fights,
                all.lost[0][0] / all.fights,
                all.lost[0][1] / all.fights,
                all.lost[1][0] / all.fights,
                all.lost[1][1] / all.fights,
            );
        }
    }
}

/// Damage a minute that it takes while it is alive.
fn hurt(tally: &Tally) -> f64 {
    (tally.taken[0] + tally.taken[1]) / tally.alive * 60.0
}

#[test]
fn a_battle_hurts_less_at_the_edge_and_on_a_lower_level_and_the_sky_stays_full() {
    let some = |stays, level| fights(stays, level, 1, 8, 90);
    let was = some(Stays::Front, None);
    let [easy, normal, hard] = Level::ALL.map(|level| some(Stays::Front, Some(level)));
    let [edge, middle] = [Stays::Edge, Stays::Middle].map(|stays| some(stays, Some(Level::Normal)));
    let told = [was, easy, normal, hard, edge, middle].map(|tally| format!("{:.0}", hurt(&tally))).join(" ");
    assert!(hurt(&edge) < hurt(&normal) * 0.8 && hurt(&normal) < hurt(&middle) * 0.8, "{told}");
    assert!(hurt(&easy) < hurt(&normal) && hurt(&normal) < hurt(&hard) && hurt(&hard) < hurt(&was), "{told}");
    assert!(hurt(&normal) < hurt(&was) * 0.7 && hurt(&easy) > hurt(&was) * 0.1, "{told}");
    assert!(normal.near / normal.alive > was.near / was.alive * 0.65, "{} of {}", normal.near, was.near);
}

/// The first mech alone in the open with `count` lancers this far off, all round one side of it. It can't be destroyed.
fn before_lancers(count: i32, far: f64) -> World {
    let mut world = World::for_battle(Arena::flat(4_000), Tuning::default(), [&[Loadout::default()], &[]], count as usize);
    world.mechs[0].position = Vec3Fp::ZERO;
    world.tuning.troop_speed = Fp::ZERO;
    world.tuning.armor_max = fp_int(20_000);
    let troops = &mut world.battle.as_mut().unwrap().troops;
    let (own, theirs) = troops.split_at_mut(count as usize);
    own.iter_mut().enumerate().for_each(|(index, troop)| troop.position = Vec3Fp::ints(index as i32 * 30, 0, 3_000));
    for (index, troop) in theirs.iter_mut().enumerate() {
        let angle = (index as f64 / f64::from(count) - 0.5) * 2.4;
        troop.position = Vec3Fp::ints((angle.sin() * far) as i32, 0, (-angle.cos() * far) as i32);
        troop.kind = mech_sim::TroopKind::Lancer;
    }
    world
}

/// Bolts fired, those on course for the first mech as they leave, and those that hit it, in half a minute.
fn bolts(mut world: World, input: impl Fn(u32) -> Input) -> [u32; 3] {
    let mut counted = [0; 3];
    for tick in 0..1_800 {
        world.mechs[0].armor = world.tuning.armor_max;
        world.mechs[0].impact = Fp::ZERO;
        world.step(&[input(tick)]);
        for event in &world.events {
            match event.kind {
                EventKind::Launched { id, .. } => {
                    counted[0] += 1;
                    let shot = world.projectiles.iter().find(|shot| shot.id == id);
                    counted[1] += u32::from(shot.is_some_and(|shot| world.on_course(shot, 0).is_some()));
                }
                EventKind::Hit { weapon: Weapon::Cannon, .. } if event.mech == 0 => counted[2] += 1,
                _ => {}
            }
        }
    }
    counted
}

#[test]
fn few_aim_at_a_player_from_afar_and_many_in_the_thick_of_it() {
    let stands = |far: f64, level: Option<Level>| {
        let mut world = before_lancers(15, far);
        level.into_iter().for_each(|level| world.cover(0, level));
        bolts(world, |_| Input::default())
    };
    let [fired, aimed, hit] = stands(240.0, Some(Level::Normal));
    assert!(fired > 40 && aimed * 2 < fired && hit > 8, "of {fired} from afar {aimed} were aimed and {hit} hit");
    let near = stands(110.0, Some(Level::Normal));
    assert!(near[1] > aimed * 2, "{near:?} from close by, {aimed} from afar");
    let [easy, hard] = [Level::Easy, Level::Hard].map(|level| stands(150.0, Some(level))[1]);
    assert!(easy < hard, "{easy} {hard}");
    let all = stands(240.0, None);
    assert!(all[1] * 10 > all[0] * 9, "without cover everybody aims: {all:?}");
}

#[test]
fn light_mechs_miss_who_is_fast_and_hit_who_stands() {
    let hits = |moves: i8| {
        let mut world = before_lancers(15, 150.0);
        world.cover(0, Level::Normal);
        let to_and_fro = move |tick: u32| if (tick / 100).is_multiple_of(2) { moves } else { -moves };
        let [_, _, hit] = bolts(world, |tick| Input { move_right: to_and_fro(tick), ..Input::default() });
        hit
    };
    let (stood, boosted) = (hits(0), hits(127));
    assert!(boosted * 5 < stood * 2, "{boosted} hits at boost speed, {stood} standing");
}

#[test]
fn a_heavy_shot_is_told_from_one_that_goes_by() {
    let mut world = before_lancers(1, 200.0);
    world.tuning.bot_fights = Fp::ONE;
    let (mut wound_up, mut flew) = (0, 0);
    for _ in 0..600 {
        world.step(&[Input::default()]);
        for heavy in world.heavy_at(0) {
            assert_eq!(heavy.by, 2, "the enemy's one");
            assert!(heavy.way.z < 0, "it comes from ahead");
            (wound_up, flew) = (wound_up + u32::from(!heavy.flies), flew + u32::from(heavy.flies));
        }
        // Far to the side of it nothing would hit.
        let mut aside = world.clone();
        aside.mechs[0].position.x += fp_int(60);
        assert!(aside.projectiles.iter().all(|shot| aside.on_course(shot, 0).is_none()));
    }
    assert!(wound_up > 30 && flew > 5, "{wound_up} {flew}");
}

#[test]
fn full_mechs_take_turns_at_a_player() {
    let side = [Loadout::default(); 3];
    let mut world = World::for_battle(Arena::flat(4_000), Tuning::default(), [&side, &side], 0);
    world.cover(0, Level::Normal);
    let mut bots: Vec<_> = (0..6).map(|index| Bot::new(index, world.mechs[index as usize].aim_yaw)).collect();
    let (mut most, mut after) = (0, 0);
    for tick in 0..3_600 {
        let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
        world.step(&inputs);
        // Nobody is destroyed, so that it goes on as it is.
        world.mechs.iter_mut().for_each(|mech| mech.armor = Fp::from_num(2_000));
        if tick > 600 && world.depth(0).is_some_and(|deep| deep < Fp::lit("0.4")) {
            let count = (3..6).filter(|foe| world.mechs[*foe].locked && world.mechs[*foe].lock_target == Some(0)).count();
            (most, after) = (most.max(count), after + u32::from(count > 1));
        }
    }
    assert!(most >= 1, "nobody ever went for it");
    assert!(after < 700, "more than one was after it for {after} of 3,000 ticks");
}

#[test]
fn cover_counts_in_the_checksum_and_is_the_same_from_a_copy() {
    let side = [Loadout::default(); 2];
    let make = |level: Option<Level>| {
        let mut world = World::for_battle(Arena::colony(), Tuning::default(), [&side, &side], 10);
        level.into_iter().for_each(|level| world.cover(0, level));
        world
    };
    let run = |world: &mut World, bots: &mut Vec<Bot>, ticks: u32| {
        for _ in 0..ticks {
            let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(world, index)).collect();
            world.step(&inputs);
        }
    };
    let starts = [None, Some(Level::Easy), Some(Level::Normal)].map(|level| make(level).checksum());
    assert!(starts[0] != starts[1] && starts[1] != starts[2] && starts[0] != starts[2]);
    let mut world = make(Some(Level::Normal));
    let mut bots: Vec<_> = (0..4).map(|index| Bot::new(index, world.mechs[index as usize].aim_yaw)).collect();
    run(&mut world, &mut bots, 900);
    let (mut copy, mut its_bots) = (world.clone(), bots.clone());
    run(&mut world, &mut bots, 900);
    run(&mut copy, &mut its_bots, 900);
    assert_eq!(world.checksum(), copy.checksum());
    let mut waits = copy.clone();
    waits.cover(0, Level::Hard);
    assert_ne!(waits.checksum(), copy.checksum());
}
