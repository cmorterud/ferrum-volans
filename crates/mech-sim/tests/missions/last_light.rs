//! The last duel, played headless.
#![allow(clippy::float_arithmetic)]

use crate::common::forms;
use mech_sim::{
    Ace, Act, Bot, Buttons, Choice, EventKind, FALL_TURNS, Fp, HOLDS, Input, Level, Loadout, MissionKind, OPENS, Outcome, Pilot,
    Plunge, Tuning, Vec3Fp, Weapon, World, fp_int,
};

/// The ready-made mech that `WITH` names, as in `WITH=seawall`, or the usual one.
fn flown() -> Loadout {
    use mech_sim::Slot;
    let mut made = Loadout::default();
    let Ok(name) = std::env::var("WITH") else { return made };
    let slots = [(Slot::Head, "head"), (Slot::Torso, "torso"), (Slot::Arms, "arms"), (Slot::Legs, "legs")];
    for (slot, part) in slots.into_iter().chain([(Slot::Engines, "engines"), (Slot::RightHand, "gun")]) {
        made.set(slot, &format!("{name}_{part}")).unwrap_or_else(|why| panic!("{name}_{part}: {why:?}"));
    }
    made.set(Slot::Shoulders, "bare").unwrap();
    made
}

/// With a rival who is this good.
fn last_light(level: Level) -> World {
    let rivals = forms(Ace::Volans);
    let mut world = World::for_mission(MissionKind::LastLight, tuning(), flown(), rivals[0]);
    world.cast(1, Ace::Volans, &rivals[..1], 0);
    world.set_level(1, level);
    world
}

/// The game's numbers, but for those named in `SET`, as in `SET="plunge_open=60 pass_window=0.4"`.
fn tuning() -> Tuning {
    let mut tuning = Tuning { nerve_on: Fp::ONE, grab_on: Fp::ONE, ..Tuning::default() };
    for pair in std::env::var("SET").unwrap_or_default().split_whitespace() {
        let (name, value) = pair.split_once('=').expect("name=value");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

fn plunge(world: &World) -> &Plunge {
    world.plunge().expect("it is that mission")
}

/// What happened in one go.
#[derive(Debug, Default)]
struct Run {
    won: bool,
    seconds: f32,
    /// The second that each act began in.
    acts: Vec<(Option<Act>, f32)>,
    /// How much armor was left at each of these, for both.
    armor: Vec<[f32; 2]>,
    /// How often each struck with the blade once there was nothing else, how often they were hit with one, how often that
    /// was caught, and how often both met.
    strikes: [usize; 2],
    hits: [usize; 2],
    blocked: [usize; 2],
    clashes: usize,
    /// How far apart the two were while they had their guns, and with only blades, and how far apart in height.
    far: [Vec<f32>; 2],
    high: [Vec<f32>; 2],
    burned: [usize; 2],
    missed: u32,
    /// What the rival's armor went to while there were guns, by weapon, before the fall's share of it.
    by: std::collections::BTreeMap<String, f32>,
    /// The share of that time in which it stood open.
    open: f32,
}

fn play(mut world: World, seed: u32) -> (Run, World) {
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000).with_blade(100));
    let mut run = Run::default();
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 6 {
        let left = [0, 1].map(|mech| (world.mechs[mech].armor / world.rig(mech).body.armor_max).to_num());
        let act = plunge(&world).act;
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        run.seconds = world.tick as f32 / 60.0;
        for event in &world.events {
            let who = event.mech.min(1);
            if act == Act::Guns && who == 1 {
                match event.kind {
                    EventKind::Hit { weapon, damage, .. } => {
                        *run.by.entry(format!("{weapon:?}")).or_default() += damage.to_num::<f32>()
                    }
                    EventKind::Blasted { damage, .. } => *run.by.entry("blast".into()).or_default() += damage.to_num::<f32>(),
                    EventKind::Grabbed { .. } => *run.by.entry("grabs".into()).or_default() += 1.0,
                    _ => {}
                }
            }
            match event.kind {
                EventKind::Hit { weapon: Weapon::Blade, .. } if act == Act::Blades => run.hits[who] += 1,
                EventKind::Blocked { .. } if act == Act::Blades => run.blocked[who] += 1,
                EventKind::BladeSwung { .. } if act == Act::Blades => run.strikes[who] += 1,
                EventKind::Clash { .. } => run.clashes += 1,
                EventKind::Burned { .. } => run.burned[who] += 1,
                _ => {}
            }
        }
        run.open += f32::from(u8::from(act == Act::Guns && world.stands_open(1)));
        let gap = world.mechs[0].position - world.mechs[1].position;
        if let Some(part) = [Act::Guns, Act::Blades].iter().position(|fought| *fought == act) {
            run.far[part].push(gap.length().to_num());
            run.high[part].push(gap.y.abs().to_num());
        }
        if plunge(&world).act != act {
            run.acts.push((Some(plunge(&world).act), run.seconds));
            run.armor.push(left);
        }
    }
    run.missed = plunge(&world).missed;
    run.won = world.mission.as_ref().unwrap().outcome == Some(Outcome::Won);
    (run, world)
}

fn middle(values: &mut [f32]) -> f32 {
    values.sort_by(f32::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or_default()
}

/// Steps with nobody doing anything until this act begins.
fn until(world: &mut World, act: Act) {
    let from = world.tick;
    while plunge(world).act < act {
        world.step(&[Input::default(); 2]);
        assert!(world.tick - from < 60 * 30, "it never comes to {act:?}, and is at {:?}", plunge(world).act);
    }
}

/// Brings the rival down to so many percent, and sees that through.
fn wear_down(world: &mut World, percent: i32) {
    world.mechs[1].armor = world.rig(1).body.armor_max / 100 * percent;
    world.step(&[Input::default(); 2]);
}

/// Right before they come at each other.
fn at_the_last_pass() -> World {
    let mut world = last_light(Level::Normal);
    until(&mut world, Act::Guns);
    wear_down(&mut world, 50);
    until(&mut world, Act::Blades);
    wear_down(&mut world, 8);
    until(&mut world, Act::Pass);
    world
}

const STRIKE: Input = Input { move_right: 0, move_forward: 0, yaw: 0, pitch: 0, buttons: Buttons::RIGHT_HAND };

#[test]
fn nobody_is_hurt_while_nobody_has_the_stick() {
    let mut world = last_light(Level::Hard);
    let trigger = |tick: u32| Input {
        buttons: if tick.is_multiple_of(20) { Buttons::default() } else { STRIKE.buttons.with(Buttons::LEFT_HAND) },
        ..STRIKE
    };
    let armor = |world: &World| [0, 1].map(|mech| world.mechs[mech].armor);
    let whole = armor(&world);
    while plunge(&world).act == Act::Opens {
        let input = trigger(world.tick);
        world.step(&[input; 2]);
    }
    assert_eq!((world.tick, armor(&world)), (OPENS, whole));
    assert!(world.projectiles.is_empty(), "nobody shoots yet");
    world.mechs[0].armor /= 2;
    // In the middle of an exchange, everything that is on its way is gone.
    for _ in 0..40 {
        let input = trigger(world.tick);
        world.step(&[input; 2]);
    }
    world.mechs[1].armor = world.rig(1).body.armor_max / 2;
    let input = trigger(world.tick);
    world.step(&[input; 2]);
    world.step(&[input; 2]);
    assert_eq!(plunge(&world).act, Act::Turns);
    let worn = armor(&world);
    let mut bare = 0;
    while plunge(&world).act == Act::Turns {
        let input = trigger(world.tick);
        world.step(&[input; 2]);
        bare += u32::from(world.blades_only());
        assert!(armor(&world)[0] >= worn[0] && armor(&world)[1] == worn[1], "{:?} of {worn:?}", armor(&world));
    }
    assert!(bare > 120 && bare < FALL_TURNS, "the guns go in the middle of it: {bare}");
    assert!(armor(&world)[0] > worn[0], "the player gets some of it back");
    assert!(world.arena.hulks.is_empty(), "nothing is left but the two");
    assert!(world.mechs.iter().all(|mech| mech.blade.lit()));
}

#[test]
fn the_fire_comes_closer_with_every_blow_and_never_goes_back() {
    let mut world = last_light(Level::Normal);
    until(&mut world, Act::Guns);
    let (mut heat, mut room) = (plunge(&world).heat, plunge(&world).room);
    let mut seen = Vec::new();
    for percent in [100, 90, 75, 60, 50, 45, 30, 20, 9, 8] {
        world.mechs[1].armor = world.rig(1).body.armor_max / 100 * percent;
        for _ in 0..300 {
            world.mechs[0].armor = world.rig(0).body.armor_max;
            world.step(&[Input::default(); 2]);
            let now = plunge(&world);
            if now.act < Act::Falls {
                assert!(now.heat >= heat && now.room <= room, "it goes back at {percent}%: {} after {heat}", now.heat);
                (heat, room) = (now.heat, now.room);
            }
        }
        seen.push(heat);
    }
    println!("{seen:.2?}");
    assert!(seen[0] < Fp::lit("0.15") && heat == Fp::ONE, "{seen:?}");
    assert!(seen.windows(2).all(|two| two[1] > two[0]), "every blow counts: {seen:?}");
}

#[test]
fn a_strike_as_they_meet_ends_it() {
    let mut world = at_the_last_pass();
    let mut armor = world.mechs[0].armor;
    // Never too early, never too late, and it can't be lost here.
    for _ in 0..9 {
        let missed = plunge(&world).missed;
        while plunge(&world).missed == missed {
            // A press long before that is no strike.
            let early = plunge(&world).rushes().is_some_and(|on| on < Fp::lit("0.1"));
            world.step(&[if early { STRIKE } else { Input::default() }, Input::default()]);
        }
        assert!(world.mechs[0].armor <= armor && world.mechs[0].alive(), "it costs something, but not everything");
        armor = world.mechs[0].armor;
    }
    assert!(world.mechs[0].armor < world.rig(0).body.armor_max / 5);
    while !plunge(&world).is_the_moment(&world.tuning) {
        world.step(&[Input::default(); 2]);
    }
    world.step(&[STRIKE, Input::default()]);
    assert!(plunge(&world).struck);
    let mut cut = false;
    while plunge(&world).act == Act::Pass {
        world.step(&[Input::default(); 2]);
        let by_blade = |kind: &EventKind| matches!(kind, EventKind::Hit { weapon: Weapon::Blade, by: 0, .. });
        let end = |kind: &EventKind| matches!(kind, EventKind::Destroyed { by: 0 });
        cut |= world.events.iter().any(|event| end(&event.kind)) && world.events.iter().any(|event| by_blade(&event.kind));
    }
    assert!(cut && !world.mechs[1].alive());
}

/// Ends the duel, and waits for the last order.
fn at_the_last_order() -> World {
    let mut world = at_the_last_pass();
    while plunge(&world).act < Act::Order {
        let strikes = plunge(&world).is_the_moment(&world.tuning);
        world.step(&[if strikes { STRIKE } else { Input::default() }, Input::default()]);
    }
    world
}

#[test]
fn the_last_order_waits_for_an_answer() {
    let world = at_the_last_order();
    assert_eq!(plunge(&world).heat, 0, "the fire is over");
    for (button, choice) in [(Buttons::BLADE, Choice::PowerDown), (Buttons::AFTERBURNER, Choice::FlyOn)] {
        let mut world = world.clone();
        let held = Input { buttons: button, ..Input::default() };
        // A key that is only tapped is no answer, and nobody is in a hurry.
        for tick in 0..60 * 20 {
            world.step(&[if tick % 40 < 20 { held } else { Input::default() }, Input::default()]);
        }
        assert_eq!((plunge(&world).choice, world.mission.as_ref().unwrap().outcome), (None, None));
        assert!(!world.mechs[1].alive(), "whoever lost stays away");
        for _ in 0..u32::from(HOLDS) + 2 {
            world.step(&[held, Input::default()]);
        }
        assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Won));
        assert_eq!(world.answered().map(|(answer, _)| answer), Some(choice));
        for _ in 0..240 {
            world.step(&[Input::default(); 2]);
        }
        let speed = world.mechs[0].velocity.length();
        // Whoever stands down has nothing left that burns.
        assert_eq!(world.mechs[0].blade.open(), choice == Choice::FlyOn);
        assert!(if choice == Choice::FlyOn { speed > 150 } else { speed < 10 }, "{choice:?} at {speed} m/s");
    }
}

#[test]
fn the_fire_presses_whoever_gets_into_it_back_in() {
    let mut world = last_light(Level::Normal);
    until(&mut world, Act::Guns);
    world.tuning.bot_fights = Fp::ZERO;
    let room = plunge(&world).room;
    let middle = world.arena.ceiling / 2;
    world.mechs[0].position = Vec3Fp::new(room + fp_int(90), middle, Fp::ZERO);
    let armor = world.mechs[0].armor;
    let mut ticks = 0;
    while world.mechs[0].position.x > room {
        world.step(&[Input::default(); 2]);
        ticks += 1;
        assert!(ticks < 60 * 6, "it stays out there: {:?}", world.mechs[0].position);
    }
    let lost = armor - world.mechs[0].armor;
    println!("back in after {ticks} ticks, for {lost} armor");
    assert!(lost > 0 && lost < 150, "{lost}");
}

#[test]
fn somebody_who_plays_wins_most_of_them() {
    let runs: Vec<Run> = (0..12).map(|seed| play(last_light(Level::Normal), seed * 11 + 3).0).collect();
    let won = runs.iter().filter(|run| run.won).count();
    assert!(won >= 9, "won {won} of 12");
    assert!(runs.iter().all(|run| run.seconds < 240.0), "none of them drags on");
}

#[test]
#[ignore = "a tool: LEVEL=hard RUNS=60 cargo test -p mech-sim --release --test missions last_light::how_it_goes -- --ignored --nocapture"]
fn how_it_goes() {
    let level = match std::env::var("LEVEL").as_deref() {
        Ok("easy") => Level::Easy,
        Ok("normal") => Level::Normal,
        _ => Level::Hard,
    };
    let runs = std::env::var("RUNS").map_or(12, |runs| runs.parse::<u32>().expect("a number"));
    let next = std::sync::atomic::AtomicU32::new(0);
    let all = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if seed >= runs {
                        return;
                    }
                    let run = play(last_light(level), seed * 7 + 1).0;
                    all.lock().unwrap().push((seed, run));
                }
            });
        }
    });
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|(seed, _)| *seed);
    if std::env::var("QUIET").is_err() {
        for (seed, run) in &mut all {
            let [far, high] = [&mut run.far, &mut run.high].map(|both| both.each_mut().map(|values| middle(values)));
            println!(
                "{seed:2} {} {:5.1} s, acts {:.0?}, armor {:.2?}, strikes {:?} hits {:?} caught {:?} met {} burned {:?} missed {}, apart {far:.0?}, in height {high:.0?}",
                if run.won { "won " } else { "lost" },
                run.seconds,
                run.acts.iter().map(|(_, at)| *at).collect::<Vec<_>>(),
                run.armor,
                run.strikes,
                run.hits,
                run.blocked,
                run.clashes,
                run.burned,
                run.missed,
            );
        }
    }
    let all: Vec<Run> = all.into_iter().map(|(_, run)| run).collect();
    let won = all.iter().filter(|run| run.won).count();
    let lasts = |act: Act| {
        let mut all: Vec<f32> = all
            .iter()
            .filter_map(|run| {
                let at = run.acts.iter().position(|(begun, _)| *begun == Some(act))?;
                Some(run.acts.get(at + 1)?.1 - run.acts[at].1)
            })
            .collect();
        (all.len(), middle(&mut all))
    };
    let mut by = std::collections::BTreeMap::<&str, f32>::new();
    all.iter().flat_map(|run| &run.by).for_each(|(weapon, damage)| *by.entry(weapon).or_default() += damage / runs as f32);
    println!(
        "the rival was hit for {by:.0?}, open for {:.1} s",
        all.iter().map(|run| run.open).sum::<f32>() / 60.0 / runs as f32
    );
    println!("won {won} of {runs}; guns {:?}, blades {:?}", lasts(Act::Guns), lasts(Act::Blades));
}
