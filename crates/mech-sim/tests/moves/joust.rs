//! Two that launch at each other, lock, and what the one press that each has makes of it.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Bot, Buttons, EventKind, Fp, Hold, Input, Level, Loadout, MissionKind, Place, Prop, PropKind, Solid, Tuning, Vec3Fp,
    World, fp_int,
};

fn on() -> Tuning {
    Tuning { joust_on: Fp::ONE, grab_on: Fp::ONE, nerve_on: Fp::ONE, ..Tuning::default() }
}

/// The first looks down -z at the second, which looks back.
fn facing(tuning: Tuning, far: i32, props: Vec<Prop>) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    World::new(Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns).with_props(props), tuning, 2)
}

const AHEAD: [Input; 2] = [
    Input { yaw: 0, pitch: 0, move_right: 0, move_forward: 0, buttons: Buttons(0) },
    Input { yaw: 0x8000, pitch: 0, move_right: 0, move_forward: 0, buttons: Buttons(0) },
];

fn press(buttons: [bool; 2], button: Buttons) -> [Input; 2] {
    let mut inputs = AHEAD;
    for (input, pressed) in inputs.iter_mut().zip(buttons) {
        input.buttons = if pressed { button } else { Buttons::default() };
    }
    inputs
}

/// Both launch, wound up for so many ticks, so that both let go in the same one. Gives the world in which they have just
/// locked, if they do.
fn meet(mut world: World, wound: [u32; 2]) -> Option<World> {
    let most = wound[0].max(wound[1]);
    for tick in 0..most + 120 {
        world.step(&press(wound.map(|wound| tick < most && tick >= most - wound), Buttons::AFTERBURNER));
        if world.mechs[0].grab.hold == Hold::Locks(1) {
            assert_eq!(world.mechs[1].grab.hold, Hold::Locks(0));
            assert!(world.events.iter().any(|event| matches!(event.kind, EventKind::HeadOn { with: 1, .. })));
            return Some(world);
        }
    }
    None
}

const FULL: u32 = 56;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Ends {
    Wins(usize),
    Apart,
}

/// Each presses when so many ticks are left on the ring, or never. Gives how it ended and after how many ticks.
fn strive(world: &mut World, presses: [Option<i32>; 2]) -> (Ends, u32) {
    for tick in 0..200 {
        let now = [0, 1].map(|index| {
            let hangs = world.mechs[index].grab.still > 0;
            // What is pressed now counts in the tick to come.
            world.bind(index).is_some_and(|bind| !hangs && Some(bind.left - 1) == presses[index])
        });
        world.step(&press(now, Buttons::QUICK_BOOST));
        for event in &world.events {
            match event.kind {
                EventKind::SmashedThrough { other, .. } => {
                    assert_eq!(other, 1 - event.mech);
                    return (Ends::Wins(event.mech), tick);
                }
                EventKind::BlownApart { .. } => return (Ends::Apart, tick),
                _ => {}
            }
        }
    }
    panic!("they still strive");
}

fn full(tuning: Tuning) -> World {
    meet(facing(tuning, 420, vec![]), [FULL, FULL]).expect("they lock")
}

#[test]
fn two_launches_lock_and_the_nearer_press_wins() {
    let mut world = full(on());
    let [a, b] = [0, 1].map(|index| world.mechs[index].position);
    let apart = (a - b).length().to_num::<f32>();
    assert!((11.0..15.0).contains(&apart), "{apart}");
    let (ends, took) = strive(&mut world, [Some(1), Some(6)]);
    assert_eq!(ends, Ends::Wins(0));
    assert!((50..75).contains(&took), "{took}");
    assert_eq!(world.mechs[0].armor, fp_int(2_400), "the winner pays nothing");
    assert!(world.mechs[1].armor < 2_000 && world.mechs[1].grab.hold == Hold::Thrown(0), "{:?}", world.mechs[1].grab);
    // One flies off, and the other goes on after them.
    assert!(world.mechs[1].velocity.z < -300 && world.mechs[0].velocity.z < -200);
    // As good from the other side, and just as good too late as too early.
    assert_eq!(strive(&mut full(on()), [Some(9), Some(-3)]).0, Ends::Wins(1));
    assert_eq!(strive(&mut full(on()), [Some(-2), None]).0, Ends::Wins(0));
}

#[test]
fn two_as_good_as_each_other_are_blown_apart_and_nobody_is_destroyed() {
    for presses in [[Some(3), Some(3)], [Some(3), Some(-2)], [None, None]] {
        let mut world = full(on());
        world.mechs[0].armor = fp_int(40);
        assert_eq!(strive(&mut world, presses).0, Ends::Apart, "{presses:?}");
        let [a, b] = &world.mechs[..] else { unreachable!() };
        assert!(a.alive() && a.armor < 40 && b.armor < 2_400, "{:?} {:?}", a.armor, b.armor);
        assert!(a.velocity.z > 200 && b.velocity.z < -200 && a.velocity.y > 0 && b.velocity.y > 0);
    }
}

#[test]
fn hammering_on_the_button_is_no_better_than_nothing() {
    let mut world = full(on());
    let mut ends = None;
    for tick in 0..200 {
        // One hammers from the first moment on, and the other presses once and is a quarter of a second off.
        let once = world.bind(1).is_some_and(|bind| bind.left == 16);
        world.step(&press([tick % 4 < 2, once], Buttons::QUICK_BOOST));
        ends = ends.or(world.events.iter().find_map(|event| match event.kind {
            EventKind::SmashedThrough { .. } => Some(event.mech),
            _ => None,
        }));
    }
    assert_eq!(ends, Some(1));
}

#[test]
fn the_longer_wound_launch_decides_what_the_presses_do_not() {
    let start = || meet(facing(on(), 420, vec![]), [FULL, 24]).expect("they lock");
    assert_eq!(strive(&mut start(), [None, None]).0, Ends::Wins(0));
    assert_eq!(strive(&mut start(), [Some(4), Some(3)]).0, Ends::Wins(0), "it forgives a little");
    assert_eq!(strive(&mut start(), [Some(9), Some(1)]).0, Ends::Wins(1), "but not much");
}

#[test]
fn a_dash_at_the_last_moment_lets_the_other_one_fly_by() {
    let mut world = facing(on(), 420, vec![]);
    let mut slipped = 0;
    for tick in 0..200 {
        let mut inputs = press([tick < FULL; 2], Buttons::AFTERBURNER);
        if tick > FULL && world.grab_comes(0).is_some_and(|(_, left)| left < Fp::lit("0.2")) {
            inputs[0].buttons = Buttons::QUICK_BOOST;
            inputs[0].move_right = 127;
        }
        world.step(&inputs);
        assert!(!world.mechs[0].grab.busy() && !world.mechs[1].grab.busy());
        slipped += world.events.iter().filter(|event| matches!(event.kind, EventKind::Slipped { by: 1 })).count();
    }
    assert_eq!(slipped, 1);
}

/// However they hit each other, and from wherever they come: they are much faster than they are wide.
#[test]
fn they_never_fly_through_each_other() {
    for far in 380..420 {
        assert!(meet(facing(on(), far, vec![]), [FULL, FULL]).is_some(), "{far}");
    }
    for aside in [-9, -5, 4, 8] {
        let mut world = facing(on(), 420, vec![]);
        world.mechs[1].position.x = fp_int(aside);
        assert!(meet(world, [FULL, FULL]).is_some(), "{aside}");
    }
}

#[test]
fn only_two_who_charge_lock_and_only_with_the_switch_on() {
    let without = |change: fn(&mut Tuning)| {
        let mut tuning = on();
        change(&mut tuning);
        meet(facing(tuning, 420, vec![]), [FULL, FULL]).is_some()
    };
    assert!(without(|_| {}));
    assert!(!without(|tuning| tuning.joust_on = Fp::ZERO));
    assert!(!without(|tuning| tuning.grab_on = Fp::ZERO));
    // One who stands there is grabbed.
    let mut world = facing(on(), 300, vec![]);
    let mut grabbed = false;
    for tick in 0..200 {
        world.step(&press([tick < FULL, false], Buttons::AFTERBURNER));
        grabbed |= world.mechs[0].grab.holds().is_some();
        assert!(world.mechs[0].grab.locked_with().is_none());
    }
    assert!(grabbed);
}

/// With their blades out they lock as well, whichever way strikes are counted.
#[test]
fn blades_lock_too_with_and_without_heavy_strikes() {
    for heavy in [Fp::ZERO, Fp::ONE] {
        let mut world = facing(Tuning { heavy_on: heavy, ..on() }, 460, vec![]);
        for tick in 0..60 {
            world.step(&press([tick == 1; 2], Buttons::BLADE));
        }
        assert!(world.mechs.iter().all(|mech| mech.blade.lit()), "{:?}", world.mechs[0].blade);
        let mut world = meet(world, [FULL, FULL]).expect("they lock");
        // Whoever holds down a strike all through it gets nothing for that.
        for _ in 0..20 {
            world.step(&press([true, false], Buttons::RIGHT_HAND));
            assert!(world.mechs[0].blade.strike.is_none());
        }
        assert_eq!(strive(&mut world, [Some(8), Some(0)]).0, Ends::Wins(1));
        assert!(world.mechs.iter().all(|mech| mech.blade.open()));
        // And both can fight on.
        for _ in 0..150 {
            world.step(&AHEAD);
        }
        assert!(world.mechs.iter().all(|mech| !mech.grab.busy() && mech.blade.strike.is_none() && mech.stagger_ticks == 0));
    }
}

#[test]
fn nothing_hurts_them_meanwhile_and_the_shock_breaks_what_is_near() {
    let boxes = [-30, 30].map(|x| Prop {
        kind: PropKind::Cargo,
        solid: Solid { min: Vec3Fp::ints(x - 3, 0, -216), max: Vec3Fp::ints(x + 3, 6, -204) },
    });
    let mut world = meet(facing(on(), 420, boxes.to_vec()), [FULL, FULL]).expect("they lock");
    assert!(world.props.iter().all(|prop| !prop.broken));
    strive(&mut world, [Some(0), Some(5)]);
    assert!(world.props.iter().all(|prop| prop.broken), "{:?}", world.props);
}

#[test]
fn it_plays_the_same_way_twice() {
    let run = || {
        let mut world = facing(on(), 500, vec![]);
        let mut bots = [Bot::new(3, 0), Bot::new(8, 0x8000)];
        for _ in 0..1_800 {
            let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
            world.step(&inputs);
        }
        world.checksum()
    };
    assert_eq!(run(), run());
}

/// Somebody who launches at a bot of this level whenever they can, straight and with a full charge, and whose press is off by
/// up to so many ticks. Gives how often they launched, and how often they locked, won, lost and were blown apart.
fn dares(level: Level, off: i32, seed: u32, tuning: Tuning) -> [u32; 5] {
    let mut world = World::new(Place::Colony.arena(), tuning, 2);
    world.set_level(1, level);
    let mut rival = Bot::new(seed, 0x8000);
    let mut own = Bot::new(seed ^ 0x55, 0);
    let mut dice = seed.wrapping_mul(2_654_435_769) | 1;
    let mut said = [0; 5];
    let (mut charges, mut at) = (false, 0);
    for tick in 0..60 * 120 {
        let mut input = own.think(&world, 0);
        let (me, them) = (&world.mechs[0], &world.mechs[1]);
        let gap = them.middle() - me.middle();
        let far = gap.length();
        if me.burn_ticks == 0
            && !charges
            && !me.grab.busy()
            && me.locked
            && far > 180
            && far < 400
            && me.energy > 80
            && tick % 240 == 0
        {
            charges = true;
        }
        if charges {
            let held = me.charge < Fp::ONE;
            let buttons = if held { Buttons::AFTERBURNER } else { Buttons::default() };
            input = Input { buttons, move_right: 0, move_forward: 0, ..input };
            charges = held && me.stagger_ticks == 0;
            said[0] += u32::from(!held);
        } else if me.burn_ticks > 0 {
            input = Input { buttons: Buttons::default(), move_right: 0, move_forward: 127, ..input };
        }
        if let Some(bind) = world.bind(0) {
            if world.mechs[0].grab.age == 0 {
                dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                at = (dice >> 16) as i32 % (2 * off + 1) - off;
            }
            input.buttons = if bind.left - 1 == at { Buttons::QUICK_BOOST } else { Buttons::default() };
        }
        let inputs = [input, rival.think(&world, 1)];
        world.step(&inputs);
        for event in &world.events {
            match event.kind {
                EventKind::HeadOn { .. } => said[1] += 1,
                EventKind::SmashedThrough { .. } => said[2 + event.mech] += 1,
                EventKind::BlownApart { .. } => said[4] += 1,
                _ => {}
            }
        }
    }
    said
}

#[test]
fn bots_take_the_dare_and_lose_to_a_good_eye_on_easy() {
    let mut said = [0; 5];
    for seed in 0..6 {
        let one = dares(Level::Easy, 4, seed, Tuning { easy_jousts: fp_int(100), ..on() });
        said.iter_mut().zip(one).for_each(|(sum, one)| *sum += one);
    }
    let [launches, locks, won, lost, _] = said;
    assert!(launches > 20 && locks * 6 > launches, "{said:?}");
    assert!(won > lost * 2, "{said:?}");
}

/// SET="joust_off=0.1,joust_ring=1" tries other numbers.
fn asked() -> Tuning {
    let mut tuning = on();
    for set in std::env::var("SET").unwrap_or_default().split(',').filter(|set| !set.is_empty()) {
        let (name, value) = set.split_once('=').expect("name=value");
        Tuning::param(name).expect("a number of that name").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// LEVEL=hard leaves out the others.
fn levels() -> impl Iterator<Item = Level> {
    let only = std::env::var("LEVEL").ok();
    Level::ALL.into_iter().filter(move |level| only.as_ref().is_none_or(|only| level.name().eq_ignore_ascii_case(only)))
}

/// `cargo test --release -p mech-sim --test moves joust::table -- --ignored --nocapture`
#[test]
#[ignore = "a tool that prints a table"]
fn table_of_dares() {
    let tuning = asked();
    println!("level   off by  launches  locks   won  lost  apart");
    for level in levels() {
        for off in [3, 6, 12] {
            let runs: Vec<_> = std::thread::scope(|all| {
                let runs: Vec<_> = (0..24).map(|seed| all.spawn(move || dares(level, off, seed, tuning))).collect();
                runs.into_iter().map(|run| run.join().unwrap()).collect()
            });
            let sum = |what: usize| runs.iter().map(|run| run[what]).sum::<u32>();
            let [launches, locks, won, lost, apart] = [0, 1, 2, 3, 4].map(sum);
            println!("{:<7} {off:>6} {launches:>9} {locks:>6} {won:>5} {lost:>5} {apart:>6}", level.name());
        }
    }
}

/// How often two bots end up in one, and what it does to how often whoever plays is destroyed.
#[test]
#[ignore = "a tool that prints a table"]
fn table_of_fights() {
    println!("level   jousts  locks a minute  player destroyed a minute  rival");
    for level in levels() {
        for with in [Fp::ZERO, Fp::ONE] {
            let one = |seed: u32| {
                let mut world = World::new(Place::Colony.arena(), Tuning { joust_on: with, ..asked() }, 2);
                world.set_level(1, level);
                let mut bots = [Bot::new(seed, 0), Bot::new(seed + 1_000, 0x8000)];
                let mut locks = 0;
                for _ in 0..60 * 180 {
                    let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
                    world.step(&inputs);
                    locks += world.events.iter().filter(|event| matches!(event.kind, EventKind::HeadOn { .. })).count();
                }
                [locks as f64, f64::from(world.mechs[1].kills), f64::from(world.mechs[0].kills)]
            };
            let runs: Vec<_> = std::thread::scope(|all| {
                let runs: Vec<_> = (0..96).map(|seed| all.spawn(move || one(seed))).collect();
                runs.into_iter().map(|run| run.join().unwrap()).collect()
            });
            let rate = |what: usize| runs.iter().map(|run| run[what]).sum::<f64>() / (96.0 * 3.0);
            println!("{:<7} {:>6} {:>15.2} {:>26.2} {:>6.2}", level.name(), with > 0, rate(0), rate(1), rate(2));
        }
    }
}

#[test]
fn it_stays_out_of_where_nobody_grabs() {
    for kind in [MissionKind::Flashover, MissionKind::Breakaway] {
        let world = World::for_mission(kind, on(), Loadout::default(), Loadout::default());
        assert!(!world.jousts(), "{kind:?}");
    }
}
