//! Near misses, reprisals, speed as a weapon and ramming, and that none of it is there with the switch off.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Bot, Buttons, EventKind, Fp, Input, Level, Loadout, MissionKind, Pilot, Place, Slot, Solid, Stance, Tuning, Vec3Fp,
    Weapon, World, fp_int,
};

fn on() -> Tuning {
    Tuning { nerve_on: Fp::ONE, ..Tuning::default() }
}

/// The first mech in the middle looking down -z, and the second `far` in front of it, looking back.
fn facing(far: i32) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    World::new(Arena::new(fp_int(3_000), fp_int(1_000), Vec::new(), spawns), on(), 2)
}

const AHEAD: Input = Input { move_right: 0, move_forward: 127, yaw: 0, pitch: 0, buttons: Buttons(0) };

fn still(yaw: u16) -> Input {
    Input { yaw, ..Input::default() }
}

fn press(buttons: Buttons) -> Input {
    Input { buttons, ..Input::default() }
}

/// The second shoots down +z with its cannon while the first runs across `beside` its line, `aside` from it. Gives
/// how close each miss was, and what the first has at the end.
fn run_past(aside: i32, moves: bool, change: impl Fn(&mut World)) -> (Vec<f32>, f32) {
    let mut world = facing(300);
    world.tuning.lock_range = fp_int(50);
    // Toward the shooter, beside the line that its bolts take.
    let muzzle = world.mechs[1].muzzle(Slot::RightHand).x;
    world.mechs[0].position.x = muzzle + fp_int(aside);
    world.mechs[0].velocity = if moves { Vec3Fp::ints(0, 0, -78) } else { Vec3Fp::ZERO };
    change(&mut world);
    let mut close = Vec::new();
    for tick in 0..60 {
        let mine = if moves { AHEAD } else { still(0) };
        let fire = if tick == 0 { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[mine, Input { buttons: fire, ..still(0x8000) }]);
        close.extend(world.events.iter().filter_map(|event| match event.kind {
            EventKind::NearMiss { close, .. } if event.mech == 0 => Some(close.to_num::<f32>()),
            _ => None,
        }));
    }
    (close, world.mechs[0].nerve.charge.to_num())
}

#[test]
fn a_shot_that_just_misses_counts_once_and_more_the_closer_it_was() {
    let runs = [7, 12, 17, 40].map(|aside| run_past(aside, true, |_| {}));
    assert_eq!(runs.each_ref().map(|(close, _)| close.len()), [1, 1, 1, 0], "{runs:?}");
    assert!(runs[0].1 > runs[1].1 && runs[1].1 > runs[2].1 && runs[2].1 > 0.0 && runs[3].1 == 0.0, "{runs:?}");
}

#[test]
fn nothing_is_earned_by_standing_by_or_behind_a_wall_or_from_friends() {
    assert_eq!(run_past(9, false, |_| {}), (vec![], 0.0));
    let off = |world: &mut World| world.tuning.nerve_on = Fp::ZERO;
    assert_eq!(run_past(9, true, off), (vec![], 0.0));
    // A wall as long as the whole run, in between.
    let wall = |world: &mut World| {
        let x = world.mechs[1].muzzle(Slot::RightHand).x;
        let wall = Solid { min: Vec3Fp::ints(2, 0, -290).beside(x), max: Vec3Fp::ints(4, 40, 60).beside(x) };
        let spawns = world.arena.spawns;
        world.arena = std::sync::Arc::new(Arena::new(fp_int(3_000), fp_int(1_000), vec![wall], spawns));
    };
    assert_eq!(run_past(10, true, wall), (vec![], 0.0));

    let side = [Loadout::default(); 2];
    let mut world = World::for_battle(Arena::flat(4_000), on(), [&side, &side[..1]], 0);
    for (index, z) in [(0, 0), (1, -300), (2, -2_000)] {
        world.mechs[index].position = Vec3Fp::ints(if index == 0 { 14 } else { 0 }, 0, z);
    }
    let mut shots = 0;
    for tick in 0..120 {
        let fire = if tick % 100 == 0 { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[AHEAD, Input { buttons: fire, ..still(0x8000) }, still(0)]);
        shots += world.events.iter().filter(|event| matches!(event.kind, EventKind::Launched { .. })).count();
    }
    assert!(shots > 0 && world.mechs[0].nerve.charge == 0);
}

trait Beside {
    fn beside(self, x: Fp) -> Self;
}

impl Beside for Vec3Fp {
    fn beside(self, x: Fp) -> Self {
        Self { x: self.x + x, ..self }
    }
}

/// Everything the first does to the second with one press of a full nerve.
fn reprise(far: i32, theirs: Input) -> (World, Vec<EventKind>) {
    let mut world = facing(far);
    world.mechs[0].nerve.charge = Fp::ONE;
    let mut seen = Vec::new();
    for tick in 0..240 {
        let mine = if tick == 40 { press(Buttons::REPRISAL) } else { still(0) };
        world.step(&[mine, theirs]);
        seen.extend(world.events.iter().map(|event| event.kind));
    }
    (world, seen)
}

#[test]
fn a_press_spends_a_full_nerve_on_a_storm_that_staggers() {
    let (world, seen) = reprise(200, still(0x8000));
    let count = |wanted: fn(&EventKind) -> bool| seen.iter().filter(|kind| wanted(kind)).count();
    assert_eq!(count(|kind| matches!(kind, EventKind::Launched { weapon: Weapon::Spear, .. })), 24);
    assert!(count(|kind| matches!(kind, EventKind::Hit { weapon: Weapon::Spear, .. })) >= 22, "one who stands there takes it");
    assert_eq!((count(|kind| *kind == EventKind::Reprisal), world.mechs[0].nerve.charge), (1, Fp::ZERO));
    assert!(count(|kind| *kind == EventKind::Staggered) >= 1);
    assert!(world.mechs[1].alive(), "but it doesn't end a fight by itself");

    let mut world = facing(200);
    world.mechs[0].nerve.charge = Fp::lit("0.99");
    world.step(&[press(Buttons::REPRISAL), still(0x8000)]);
    assert!(!world.mechs[0].striking(), "not before it is full");
}

#[test]
fn a_shot_hits_harder_at_speed_and_a_dodge_spoils_that() {
    // What one bolt does that leaves after going at this speed for a while.
    let damage = |speed: i32, dodges: bool| {
        let mut world = facing(500);
        world.tuning.bot_fights = Fp::ZERO;
        let mut hit = 0.0;
        for tick in 0..150 {
            if tick < 80 {
                world.mechs[0].velocity.z = fp_int(-speed);
                world.mechs[0].position = Vec3Fp::ZERO;
            }
            let mut mine = if speed > 0 { AHEAD } else { still(0) };
            if tick == 45 {
                mine.buttons = Buttons::RIGHT_HAND;
            }
            if dodges && tick >= 40 {
                mine.buttons = mine.buttons.with(Buttons::QUICK_BOOST);
            }
            world.step(&[mine, still(0x8000)]);
            for event in &world.events {
                if let EventKind::Hit { damage, weapon: Weapon::Cannon, .. } = event.kind {
                    hit = damage.to_num();
                }
            }
        }
        hit
    };
    let [standing, boosting, burning] = [0, 78, 330].map(|speed| damage(speed, false));
    let share = |hit: f32| (hit / standing * 100.0).round();
    assert_eq!(standing, 270.0);
    assert!((118.0..123.0).contains(&share(boosting)) && (155.0..161.0).contains(&share(burning)), "{boosting} {burning}");
    assert!(damage(78, true) < boosting);
}

#[test]
fn a_dash_lends_a_shot_no_more_than_boosting_does() {
    let mut world = facing(3_000);
    let mut most = [0.0_f32; 2];
    for tick in 0..240 {
        let held = tick < 90;
        let buttons = if held { Buttons::QUICK_BOOST } else { Buttons::default() };
        world.step(&[Input { buttons, ..AHEAD }, still(0x8000)]);
        let mech = &world.mechs[0];
        // While it dashes, once it has had time to lose what it had, and while it coasts after that.
        if mech.dashing() && tick > 45 || !held {
            let most = &mut most[usize::from(!held)];
            *most = most.max(mech.nerve.momentum.to_num());
        }
    }
    assert!(most[0] == 0.0 && (0.3..0.35).contains(&most[1]), "{most:?}");
}

#[test]
fn the_lesser_bots_get_less_out_of_it_than_a_player() {
    // What speed adds to a shot, and what is taken off a spear.
    let extra = |level: Level, rewards: Option<Level>| {
        let mut world = facing(300);
        world.set_level(0, level);
        if let Some(rewards) = rewards {
            world.set_rewards(0, rewards);
        }
        world.mechs[0].nerve.charge = Fp::ONE;
        let mut extra = [0.0_f32; 2];
        for tick in 0..60 {
            world.mechs[0].nerve.momentum = Fp::ONE;
            let fire = Buttons::RIGHT_HAND.with(Buttons::REPRISAL);
            let mine = Input { buttons: if tick == 0 { fire } else { Buttons::default() }, ..AHEAD };
            world.step(&[mine, still(0x8000)]);
            for shot in &world.projectiles {
                extra[usize::from(shot.weapon == Weapon::Spear)] = shot.power.to_num();
            }
        }
        extra
    };
    let [easy, normal, hard] = Level::ALL.map(|level| extra(level, None));
    assert_eq!(extra(Level::Hard, Some(Level::Normal)), normal, "one that plays as well as it can");
    assert!(hard[0] > 0.0 && hard[1] > 0.0 && normal[0] == 0.0 && easy[0] == 0.0, "{easy:?} {normal:?} {hard:?}");
    assert!(easy[1] < normal[1] && normal[1] < 0.0, "{easy:?} {normal:?}");
}

#[test]
fn a_near_miss_cools_a_blade_even_with_a_full_nerve_and_a_reprisal_waits_until_it_is_away() {
    let heat = |aside: i32, charge: Fp| {
        let mut world = facing(500);
        world.tuning.lock_range = fp_int(50);
        world.step(&[press(Buttons::BLADE), still(0x8000)]);
        while world.mechs[0].blade.stance != Stance::Drawn {
            world.step(&[AHEAD, still(0x8000)]);
        }
        world.mechs[0].position = Vec3Fp::ZERO.beside(world.mechs[1].muzzle(Slot::RightHand).x + fp_int(aside));
        world.mechs[0].velocity = Vec3Fp::ints(0, 0, -78);
        world.mechs[1].position = Vec3Fp::ints(0, 0, -300);
        world.mechs[0].nerve.charge = charge;
        let mut fills = 0;
        for tick in 0..60 {
            let fire = if tick == 0 { Buttons::RIGHT_HAND } else { Buttons::default() };
            world.step(&[Input { buttons: Buttons::REPRISAL, ..AHEAD }, Input { buttons: fire, ..still(0x8000) }]);
            fills += world.events.iter().filter(|event| event.kind == EventKind::NerveFull).count();
        }
        assert!(!world.mechs[0].striking() && world.mechs[0].nerve.charge >= charge && fills == 0);
        world.mechs[0].blade.heat
    };
    for charge in [Fp::ZERO, Fp::ONE] {
        assert!(heat(9, charge) < heat(60, charge) - Fp::lit("0.005"), "{} {}", heat(9, charge), heat(60, charge));
    }
}

/// A lunge ends at its enemy, faster than anybody rams.
#[test]
fn a_lunge_is_not_a_ram_as_well() {
    let mut world = facing(300);
    world.step(&[press(Buttons::BLADE), still(0x8000)]);
    let (mut cut, mut rams) = (0, 0);
    for tick in 0..240 {
        // Once it is up to speed.
        let lunge = if tick > 60 { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.mechs[0].nerve.momentum = Fp::ONE;
        world.step(&[press(lunge), still(0x8000)]);
        cut += world.events.iter().filter(|event| matches!(event.kind, EventKind::Hit { weapon: Weapon::Blade, .. })).count();
        rams += world.events.iter().filter(|event| matches!(event.kind, EventKind::Rammed { .. })).count();
        if cut > 0 {
            break;
        }
    }
    assert_eq!((cut, rams), (1, 0));
}

#[test]
fn two_mechs_that_meet_at_speed_are_both_staggered_and_the_other_one_worse_off() {
    let meet = |tuning: Tuning, friends: bool| {
        let mut world = facing(400);
        world.tuning = tuning;
        if friends {
            world = World::for_battle(Arena::flat(4_000), tuning, [&[Loadout::default(); 2], &[]], 0);
            world.mechs[0].position = Vec3Fp::ZERO;
            world.mechs[1].position = Vec3Fp::ints(0, 0, -400);
        }
        let mut rams = 0;
        for tick in 0..200 {
            let mine = if tick < 60 { press(Buttons::AFTERBURNER) } else { AHEAD };
            let inputs = [mine, still(0x8000)];
            world.step(&inputs);
            rams += world.events.iter().filter(|event| matches!(event.kind, EventKind::Rammed { other: 1, .. })).count();
            if rams > 0 {
                break;
            }
        }
        let left = [0, 1].map(|index| world.mechs[index].armor.to_num::<f32>());
        let staggered = [0, 1].map(|index| world.mechs[index].stagger_ticks > 0);
        (rams, left, staggered)
    };
    let (rams, left, staggered) = meet(on(), false);
    assert_eq!((rams, staggered), (1, [true; 2]));
    assert!(left[1] < left[0] - 100.0 && left[0] < 2_400.0, "{left:?}");
    for (tuning, friends) in [(Tuning::default(), false), (on(), true)] {
        assert_eq!(meet(tuning, friends), (0, [2_400.0; 2], [false; 2]));
    }
}

/// Two bots, and what became of it. Kills of each, the ticks they took, near misses, reprisals, what they hit for, rams.
#[derive(Default, Debug)]
struct Tally {
    kills: u32,
    misses: u32,
    full: u32,
    reprisals: u32,
    spears: u32,
    damage: f32,
    by_spears: f32,
    rams: u32,
    momentum: f32,
    ticks: u32,
}

fn duel(tuning: Tuning, seed: u32, seconds: u32) -> Tally {
    let mut world = World::new(Arena::colony(), tuning, 2);
    let mut bots = [Bot::new(seed, 0), Bot::new(seed + 1, 0x8000)];
    let mut tally = Tally { ticks: seconds * 60, ..Tally::default() };
    for _ in 0..tally.ticks {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
        count(&world, &mut tally);
    }
    tally
}

fn count(world: &World, tally: &mut Tally) {
    tally.momentum += world.mechs.iter().map(|mech| mech.nerve.momentum.to_num::<f32>()).sum::<f32>();
    for event in &world.events {
        match event.kind {
            EventKind::Destroyed { .. } if world.is_mech(event.mech) => tally.kills += 1,
            EventKind::NearMiss { .. } => tally.misses += 1,
            EventKind::NerveFull => tally.full += 1,
            EventKind::Reprisal => tally.reprisals += 1,
            EventKind::Rammed { .. } => tally.rams += 1,
            EventKind::Hit { damage, weapon, .. } => {
                tally.damage += damage.to_num::<f32>();
                if weapon == Weapon::Spear {
                    tally.spears += 1;
                    tally.by_spears += damage.to_num::<f32>();
                }
            }
            _ => {}
        }
    }
}

#[test]
fn bots_use_it_and_the_same_fight_ends_the_same() {
    let [one, two] = [0, 1].map(|_| {
        let mut world = World::new(Arena::colony(), on(), 2);
        let mut bots = [Bot::new(1, 0), Bot::new(2, 0x8000)];
        let mut tally = Tally::default();
        for tick in 0..7_200 {
            if tick == 3_000 {
                world = world.clone();
            }
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
            count(&world, &mut tally);
        }
        (world.checksum(), tally.reprisals)
    });
    assert_eq!(one, two);
    assert!(one.1 >= 2, "{}", one.1);
}

#[test]
fn beams_that_just_miss_fill_it_on_the_way_to_the_fortress() {
    let mut world = World::for_mission(MissionKind::Landfall, on(), Loadout::default(), Loadout::default());
    let mut pilot = Pilot::new(3);
    let (mut misses, mut most) = (0, Fp::ZERO);
    for _ in 0..1_800 {
        let input = pilot.think(&world);
        world.step(&[input, Input::default()]);
        misses += world.events.iter().filter(|event| matches!(event.kind, EventKind::NearMiss { .. })).count();
        most = most.max(world.mechs[0].nerve.charge);
    }
    assert!(misses >= 2 && most > 0, "{misses} {most}");
}

#[test]
#[ignore = "prints how fights go with the switch off and on, to tune by"]
fn fights_with_and_without() {
    println!(
        "            kills/min  between kills  damage/min  near misses/min  fills/min  spears that hit  their damage  rams/min  momentum"
    );
    for (name, tuning) in [("off", Tuning::default()), ("on", on())] {
        let tallies: Vec<_> = std::thread::scope(|scope| {
            let running: Vec<_> = (0..24).map(|seed| scope.spawn(move || duel(tuning, seed * 13 + 1, 180))).collect();
            running.into_iter().map(|one| one.join().unwrap()).collect()
        });
        report(name, &tallies);
    }
    for (name, tuning) in [("battle off", Tuning::default()), ("battle on", on())] {
        let tallies: Vec<_> = std::thread::scope(|scope| {
            let running: Vec<_> = (0..4)
                .map(|seed| {
                    scope.spawn(move || {
                        let side = [Loadout::default(); 3];
                        let mut world = World::for_battle(Place::Colony.arena(), tuning, [&side, &side], 15);
                        let mut bots: Vec<_> =
                            (0..6).map(|index| Bot::new(seed * 100 + index, world.mechs[index as usize].aim_yaw)).collect();
                        let mut tally = Tally::default();
                        while world.battle.as_ref().unwrap().winner.is_none() && tally.ticks < 60 * 600 {
                            let inputs: Vec<_> =
                                bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
                            world.step(&inputs);
                            count(&world, &mut tally);
                            tally.ticks += 1;
                        }
                        // For each mech of two.
                        tally.momentum /= 3.0;
                        tally
                    })
                })
                .collect();
            running.into_iter().map(|one| one.join().unwrap()).collect()
        });
        report(name, &tallies);
    }
}

/// How somebody in the first mech gets on in battles and in the missions, where everybody else plays as well as
/// they can. `cargo test -p mech-sim --test moves -- --ignored --nocapture nerve::larger_fights_for_a_player`, with ONLY=on for one of them
#[test]
#[ignore = "prints how a player does in battles and in the mission, to tune by"]
fn larger_fights_for_a_player() {
    let side = [Loadout::default(); 3];
    // Kills and deaths a minute, and how many were won.
    let all = |make: &(dyn Fn(u32) -> World + Sync), forgets: Buttons, rewards: Level| {
        let seeds: Vec<u32> = (1..=60).collect();
        let ends: Vec<_> = std::thread::scope(|scope| {
            let of = |some: Vec<u32>| {
                scope.spawn(move || some.into_iter().map(|seed| play(make(seed), seed, forgets, rewards)).collect())
            };
            let running: Vec<std::thread::ScopedJoinHandle<Vec<_>>> = seeds.chunks(8).map(|some| of(some.to_vec())).collect();
            running.into_iter().flat_map(|one| one.join().unwrap()).collect()
        });
        let sum = |of: fn(&(f32, f32, f32, bool)) -> f32| ends.iter().map(of).sum::<f32>();
        let (minutes, won) = (sum(|end| end.0), ends.iter().filter(|end| end.3).count());
        format!(
            "{:.2} / {:.2} a minute, won {won} of 60, {:.0} s",
            sum(|end| end.1) / minutes,
            sum(|end| end.2) / minutes,
            minutes
        )
    };
    let nothing = Buttons::default();
    for (name, tuning, forgets, rewards) in [
        ("off", Tuning::default(), nothing, Level::Normal),
        ("on, others get all of it", on(), nothing, Level::Hard),
        ("on", on(), nothing, Level::Normal),
        ("on, player forgets the reprisal", on(), Buttons::REPRISAL, Level::Normal),
        ("on, and they grab each other", Tuning { grab_on: Fp::ONE, ..on() }, nothing, Level::Normal),
    ] {
        if std::env::var("ONLY").is_ok_and(|only| only != name) {
            continue;
        }
        let battle = |_| World::for_battle(Place::Colony.arena(), tuning, [&side, &side], 15);
        println!("battle, {name}: {}", all(&battle, forgets, rewards));
        for kind in MissionKind::ALL {
            let mission = |seed| {
                let mut world = World::for_mission(kind, tuning, side[0], side[0]);
                world.mechs[0].position.x += fp_int(seed as i32 * 5);
                world
            };
            println!("{}, {name}: {}", kind.name(), all(&mission, forgets, rewards));
        }
    }
}

/// Minutes, what the first mech destroyed and how often it was destroyed itself, and whether its side won. It
/// forgets the weapon in its left hand.
fn play(mut world: World, seed: u32, forgets: Buttons, rewards: Level) -> (f32, f32, f32, bool) {
    (1..world.mechs.len()).for_each(|mech| world.set_rewards(mech, rewards));
    let mut bots: Vec<_> =
        world.mechs.iter().enumerate().map(|(index, mech)| Bot::new(seed * 100 + index as u32, mech.aim_yaw)).collect();
    let mut pilot = Pilot::new(seed);
    let (mut kills, mut deaths) = (0.0, 0.0);
    while world.battle.as_ref().unwrap().winner.is_none() && world.tick < 60 * 600 {
        let mut inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
        if world.mission.is_some() {
            inputs[0] = pilot.think(&world);
        }
        inputs[0].buttons = inputs[0].buttons.without(Buttons::LEFT_HAND).without(forgets);
        world.step(&inputs);
        for event in &world.events {
            if let EventKind::Destroyed { by } = event.kind {
                kills += f32::from(by == 0 && event.mech < bots.len());
                deaths += f32::from(event.mech == 0);
            }
        }
    }
    (world.tick as f32 / 3_600.0, kills, deaths, world.battle.unwrap().winner == Some(0))
}

fn report(name: &str, tallies: &[Tally]) {
    let sum = |of: fn(&Tally) -> f32| tallies.iter().map(of).sum::<f32>();
    let minutes = sum(|tally| tally.ticks as f32) / 3_600.0;
    let kills = sum(|tally| tally.kills as f32);
    println!(
        "{name:10}  {:8.2}  {:12.1}s  {:10.0}  {:15.1}  {:9.2}  {:14.0}%  {:11.0}%  {:8.2}  {:8.2}   {:.0}s long",
        kills / minutes,
        minutes * 60.0 / kills,
        sum(|tally| tally.damage) / minutes,
        sum(|tally| tally.misses as f32) / minutes,
        sum(|tally| tally.full as f32) / minutes,
        sum(|tally| tally.spears as f32) / (sum(|tally| tally.reprisals as f32) * 24.0).max(1.0) * 100.0,
        sum(|tally| tally.by_spears) / sum(|tally| tally.damage) * 100.0,
        sum(|tally| tally.rams as f32) / minutes,
        sum(|tally| tally.momentum) / 2.0 / sum(|tally| tally.ticks as f32),
        minutes * 60.0 / tallies.len() as f32,
    );
}
