//! A lunge at a light mech is a quick cut that stops there, and one at a full mech the whole strike.
#![allow(clippy::float_arithmetic)]

use mech_sim::math::yaw_of;
use mech_sim::{
    Arena, Bot, Buttons, EventKind, Fp, Input, Loadout, Slot, Stance, Strikes, TroopKind, Tuning, Vec3Fp, Weapon, World, fp_int,
};

/// `SET="cut_on=0,cut_next=0.3"` tries other numbers.
fn tuning() -> Tuning {
    let mut tuning = Tuning::default();
    for pair in std::env::var("SET").unwrap_or_default().split(',').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').expect("name=value");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// The player in the open with the blade out, one full mech on the other side at `rival`, and light ones where `foes` says. Nobody
/// but the player ever does anything.
fn field(tuning: Tuning, rival: (i32, i32), foes: &[(TroopKind, i32, i32)]) -> World {
    let count = foes.len().max(1);
    let mut world = World::for_battle(Arena::flat(4_000), tuning, [&[Loadout::default()], &[Loadout::default()]], count);
    (world.mechs[0].position, world.mechs[0].aim_yaw) = (Vec3Fp::ZERO, 0);
    world.mechs[1].position = Vec3Fp::ints(rival.0, 0, rival.1);
    for (index, (kind, ..)) in foes.iter().enumerate() {
        world.enlist(count + index, *kind);
    }
    for (index, troop) in world.battle.as_mut().unwrap().troops.iter_mut().enumerate() {
        match index.checked_sub(count).and_then(|index| foes.get(index)) {
            Some((_, x, z)) => troop.position = Vec3Fp::ints(*x, 0, *z),
            None => troop.down_ticks = u16::MAX,
        }
    }
    world
}

fn draw(world: &mut World) {
    world.step(&[Input { buttons: Buttons::BLADE, ..Input::default() }, Input::default()]);
    while world.mechs[0].blade.stance != Stance::Drawn {
        world.step(&[Input::default(); 2]);
    }
    world.mechs[0].position = Vec3Fp::ZERO;
    world.mechs[0].velocity = Vec3Fp::ZERO;
}

/// What came of a lunge, in ticks from the press.
#[derive(Debug, Default)]
struct Lunge {
    flies: Option<u32>,
    /// Whom it went into, and when.
    hits: Vec<(usize, u32)>,
    /// How far past the first one it was at most before the next one, in metres.
    past: f64,
    /// When the strike was over, and when the next one began for somebody who only clicks.
    over: Option<u32>,
    next: Option<u32>,
}

/// Clicks for three seconds, with nobody else doing anything. `once` clicks only once.
fn lunge(world: &mut World, once: bool) -> Lunge {
    let mut lunge = Lunge::default();
    let mut struck: Option<Vec3Fp> = None;
    let places: Vec<Vec3Fp> = (0..world.crowd()).map(|unit| world.unit(unit).position).collect();
    for tick in 0..180 {
        let clicks = if once { tick < 2 } else { tick % 4 < 2 };
        let buttons = if clicks { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, Input::default()]);
        for event in &world.events {
            match event.kind {
                EventKind::BladeSwung { .. } if event.mech == 0 => _ = lunge.flies.get_or_insert(tick),
                EventKind::BladeRaised { .. } if event.mech == 0 && lunge.flies.is_some() => _ = lunge.next.get_or_insert(tick),
                EventKind::Hit { weapon: Weapon::Blade, by: 0, .. } => {
                    lunge.hits.push((event.mech, tick));
                    struck.get_or_insert(places[event.mech]);
                }
                _ => {}
            }
        }
        if lunge.flies.is_some() && world.mechs[0].blade.strike.is_none() {
            lunge.over.get_or_insert(tick);
        }
        if let Some(at) = struck.filter(|_| lunge.next.is_none()) {
            let way = at.flat().normalized();
            lunge.past = lunge.past.max((world.mechs[0].position.flat() - at.flat()).dot(way).to_num());
        }
    }
    lunge
}

#[test]
fn a_lunge_at_a_light_mech_stops_there() {
    for far in [30, 60, 100] {
        let mut world = field(tuning(), (0, 900), &[(TroopKind::Lancer, 0, -far)]);
        draw(&mut world);
        let light = lunge(&mut world, true);
        assert_eq!(light.hits.len(), 1, "{far}: {light:?}");
        assert!(light.past < 12.0, "{far}: {light:?}");
    }
}

#[test]
fn one_that_is_aimed_at_nobody_stops_at_the_first_light_mech_it_meets() {
    let mut world = field(tuning(), (0, 900), &[(TroopKind::Lancer, 0, -60), (TroopKind::Lancer, 0, -100)]);
    draw(&mut world);
    let mut hits = Vec::new();
    for tick in 0..60 {
        let buttons = if tick < 2 { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, Input::default()]);
        if world.mechs[0].blade.windup > 0 {
            world.mechs[0].blade.target = None;
        }
        hits.extend(world.events.iter().filter(|event| matches!(event.kind, EventKind::Hit { .. })).map(|event| event.mech));
    }
    assert_eq!(hits, [4], "it is at {:?}", world.mechs[0].position);
    assert!(world.mechs[0].position.z > -62, "it went on to {:?}", world.mechs[0].position);
}

#[test]
fn one_at_a_full_mech_goes_through_whoever_is_in_the_way() {
    let mut world = field(tuning(), (0, -75), &[(TroopKind::Lancer, 0, -42)]);
    draw(&mut world);
    let through = lunge(&mut world, true);
    let whom: Vec<usize> = through.hits.iter().map(|(unit, _)| *unit).collect();
    assert_eq!(whom, [3, 1], "{through:?}");
}

#[test]
fn the_next_one_can_be_cut_down_right_after_it() {
    let foes = [(0, -50), (45, -80), (0, -120), (-50, -90)].map(|(x, z)| (TroopKind::Lancer, x, z));
    let mut world = field(tuning(), (0, 900), &foes);
    draw(&mut world);
    let light = lunge(&mut world, false);
    let mut down: Vec<usize> = light.hits.iter().map(|(unit, _)| *unit).collect();
    down.sort_unstable();
    down.dedup();
    assert_eq!(down.len(), 4, "{light:?}");
}

#[test]
fn a_full_mech_gets_the_whole_lunge_with_light_ones_about_too() {
    let alone = {
        let mut world = field(tuning(), (0, -80), &[]);
        draw(&mut world);
        lunge(&mut world, false)
    };
    // The light one is a little nearer, but a full mech is worth going further for.
    let mut world = field(tuning(), (0, -80), &[(TroopKind::Lancer, 60, -30)]);
    draw(&mut world);
    let crowded = lunge(&mut world, false);
    assert!(!world.is_cut_lightly(1) && world.is_cut_lightly(3));
    assert_eq!((alone.hits[0], alone.flies, alone.next), (crowded.hits[0], crowded.flies, crowded.next));
    assert_eq!(alone.hits[0].0, 1);
}

/// Two with their blades out, as the game has it: with parries. The rival is so far ahead, and nobody else is there.
fn pair(far: i32, mech: Loadout) -> World {
    let mut world = World::with_loadouts(Arena::flat(4_000), tuning().with_strikes(Strikes::Parry), &[mech, Loadout::default()]);
    world.mechs[1].position = Vec3Fp::ints(0, 0, 900);
    draw(&mut world);
    world.mechs[1].position = Vec3Fp::ints(0, 0, -far);
    world.mechs[1].blade.stance = Stance::Drawn;
    world
}

/// The energy that the player has left, tick by tick, with these buttons.
fn spends(world: &mut World, ticks: u32, buttons: impl Fn(u32) -> Buttons) -> Vec<f64> {
    let step = |tick| {
        world.step(&[Input { buttons: buttons(tick), move_forward: 127, ..Input::default() }, Input::default()]);
        world.mechs[0].energy.to_num()
    };
    (0..ticks).map(step).collect()
}

fn clicks(button: Buttons) -> impl Fn(u32) -> Buttons {
    move |tick| if tick < 2 { button } else { Buttons::default() }
}

#[test]
fn a_lunge_at_a_full_mech_stops_there_and_the_next_one_comes_soon() {
    for far in [20, 60, 100] {
        let whole = lunge(&mut pair(far, Loadout::default()), false);
        let (_, hit) = whole.hits[0];
        assert!(whole.past < 6.0, "{far}: {whole:?}");
        assert!((10..=24).contains(&(whole.next.unwrap() - hit)), "{far}: {whole:?}");
    }
}

#[test]
fn only_one_that_ends_them_goes_on_through() {
    let mut world = pair(60, Loadout::default());
    world.mechs[1].armor = Fp::ONE;
    let whole = lunge(&mut world, true);
    assert!(!world.mechs[1].alive() && world.mechs[0].position.z < -75, "{whole:?} {:?}", world.mechs[0].position);
}

#[test]
fn one_that_they_got_out_of_the_way_of_does_not_fly_on() {
    let mut world = pair(60, Loadout::default());
    let mut flies = false;
    for tick in 0..90 {
        world.step(&[Input { buttons: clicks(Buttons::RIGHT_HAND)(tick), ..Input::default() }, Input::default()]);
        flies |= world.mechs[0].blade.lunging();
        if world.mechs[0].blade.lunging() && world.mechs[0].position.z < -30 {
            world.mechs[1].position.x = fp_int(45);
        }
    }
    let past = -60.0 - world.mechs[0].position.z.to_num::<f64>();
    assert!(flies && world.mechs[1].armor == world.tuning.armor_max && past < 30.0, "{past} past them");
}

#[test]
fn it_takes_as_much_energy_as_a_dash_of_that_length() {
    let mut costs = Vec::new();
    for part in [None, Some((Slot::Engines, "snuffer")), Some((Slot::Torso, "skipjack_torso"))] {
        let mut mech = Loadout::default();
        if let Some((slot, name)) = part {
            mech.set(slot, name).unwrap();
        }
        let mut world = pair(90, mech);
        let full = world.mechs[0].energy.to_num::<f64>();
        let mut dashes = world.clone();
        // From the first tick that costs something to where it hits.
        let lunge = spends(&mut world, 60, clicks(Buttons::RIGHT_HAND));
        let lunge = lunge.into_iter().fold(full, f64::min);
        let ticks = 14;
        let dash = spends(&mut dashes, ticks + 6, |_| Buttons::QUICK_BOOST);
        let starts = dash.iter().position(|left| *left < full).unwrap();
        let dash = dash[starts + ticks as usize - 1];
        println!("{part:?}: a lunge {:.1}, a dash {:.1}", full - lunge, full - dash);
        assert!((lunge - dash).abs() < 1.5 && full - lunge > 7.0, "{part:?}: {full} to {lunge}, a dash {dash}");
        costs.push(full - lunge);
    }
    assert!(costs[1] < costs[0] * 0.9 && costs[2] < costs[0] * 0.9, "{costs:?}");
}

#[test]
fn a_quick_cut_and_the_answer_to_a_parry_take_none() {
    let mut world = field(tuning(), (0, 900), &[(TroopKind::Lancer, 0, -60)]);
    draw(&mut world);
    let full = world.mechs[0].energy;
    let light = lunge(&mut world, true);
    assert!(light.hits.len() == 1 && world.mechs[0].energy == full);

    let mut world = pair(40, Loadout::default());
    let full = world.mechs[0].energy;
    let mut parried = false;
    for tick in 0..120 {
        let comes = world.mechs[1].blade.lunging() || world.mechs[1].blade.windup == 1;
        let own = match () {
            () if parried => Buttons::RIGHT_HAND,
            () if comes => Buttons::SHOULDERS,
            () => Buttons::default(),
        };
        let other = Input { yaw: 0x8000, buttons: clicks(Buttons::RIGHT_HAND)(tick), ..Input::default() };
        world.step(&[Input { buttons: own, ..Input::default() }, other]);
        parried |= world.mechs[1].blade.thrown();
        assert_eq!(world.mechs[0].energy, full);
        if world.events.iter().any(|event| event.mech == 1 && matches!(event.kind, EventKind::Hit { .. })) {
            return;
        }
    }
    panic!("nothing hit them, parried: {parried}");
}

#[test]
fn with_an_empty_tank_it_strikes_where_it_stands() {
    for (far, hits) in [(14, true), (60, false)] {
        for burnout in [false, true] {
            let mut world = pair(far, Loadout::default());
            let mut struck = (false, false);
            for tick in 0..50 {
                (world.mechs[0].energy, world.mechs[0].burnout) = (Fp::ONE, burnout);
                if tick == 0 {
                    assert_eq!(world.lunge_connects(0).is_some(), hits, "the brackets at {far} m");
                }
                let input = Input { buttons: clicks(Buttons::RIGHT_HAND)(tick), ..Input::default() };
                world.step(&[input, Input::default()]);
                assert!(!world.mechs[0].blade.lunging());
                struck.0 |= world.events.iter().any(|event| matches!(event.kind, EventKind::BladeSwung { .. }));
                struck.1 |= world.events.iter().any(|event| event.mech == 1 && matches!(event.kind, EventKind::Hit { .. }));
            }
            assert_eq!(struck, (true, hits), "at {far} m");
            assert!(world.mechs[0].position.length() < 6, "it went to {:?}", world.mechs[0].position);
        }
    }
}

#[test]
fn it_never_takes_the_last_of_the_energy() {
    let mut world = pair(100, Loadout::default());
    world.mechs[0].energy = world.tuning_of(0).quick_cost + Fp::ONE;
    let left = spends(&mut world, 40, clicks(Buttons::RIGHT_HAND));
    assert!(left.iter().all(|left| *left > 0.0) && !world.mechs[0].burnout, "{left:?}");
}

#[test]
fn a_bot_keeps_enough_to_get_away_with() {
    let lunges = |energy: i32| {
        let mut world = pair(70, Loadout::default());
        let mut bot = Bot::new(5, 0);
        let mut count = 0;
        for _ in 0..600 {
            world.mechs[0].energy = fp_int(energy);
            world.mechs[1].armor = world.tuning.armor_max;
            let input = bot.think(&world, 0);
            world.step(&[input, Input::default()]);
            let begins = |kind| matches!(kind, EventKind::BladeRaised { strike: mech_sim::Strike::Lunge });
            count += world.events.iter().filter(|event| event.mech == 0 && begins(event.kind)).count();
        }
        count
    };
    assert!(lunges(200) > 2, "{}", lunges(200));
    assert_eq!(lunges(20), 0);
}

/// `cargo test --release -p mech-sim --test blades cuts::one_lunge -- --ignored --nocapture`, with SET="cut_on=0" for the way it was.
#[test]
#[ignore = "prints a table"]
fn one_lunge() {
    for far in [30, 60, 100] {
        let mut world = field(tuning(), (0, 900), &[(TroopKind::Lancer, 0, -far)]);
        draw(&mut world);
        println!("light {far}: {:?}", lunge(&mut world, false));
        let mut world = field(tuning(), (0, -far), &[]);
        draw(&mut world);
        println!("full  {far}: {:?}", lunge(&mut world, false));
    }
}

/// `cargo test --release -p mech-sim --test blades cuts::whole_lunge -- --ignored --nocapture`, with SET. As the game has it: with parries.
#[test]
#[ignore = "prints a table"]
fn whole_lunge() {
    println!(
        "in ticks from the click: flies | hits | can lunge again | metres past them by then, and how fast it still goes 0.25 s after the hit"
    );
    for lit in [false, true] {
        for far in [20, 60, 100] {
            let mut world = field(tuning().with_strikes(Strikes::Parry), (0, -far), &[]);
            draw(&mut world);
            if lit {
                world.mechs[1].blade.stance = Stance::Drawn;
            }
            let mut copy = world.clone();
            let whole = lunge(&mut world, false);
            let hit = whole.hits[0].1;
            for tick in 0..hit + 15 {
                let buttons = if tick < 2 { Buttons::RIGHT_HAND } else { Buttons::default() };
                copy.step(&[Input { buttons, ..Input::default() }, Input::default()]);
            }
            println!(
                "{far:>3} m, {} | {:?} | {hit} | {:?} | {:.0} m, {:.0} m/s",
                if lit { "blade out" } else { "guns out " },
                whole.flies.unwrap(),
                whole.next.unwrap_or(999),
                whole.past,
                copy.mechs[0].velocity.length().to_num::<f64>()
            );
        }
    }
}

/// Somebody who does nothing but draw, go for the nearest one and click, among so many of a kind, for a minute. Whoever is cut
/// down comes back a little later somewhere else.
fn among(kind: TroopKind, count: usize) -> [f64; 3] {
    let ring = |index: usize| {
        let angle = index as f64 * 2.4;
        ((angle.sin() * 170.0) as i32, (angle.cos() * 170.0) as i32)
    };
    let foes: Vec<_> = (0..count).map(|index| (kind, ring(index).0, ring(index).1)).collect();
    let mut world = field(tuning(), (0, 1_900), &foes);
    world.mechs[1].armor = Fp::ZERO;
    // `GUNS=1` has a bot do it that never draws, to compare with.
    let mut guns = std::env::var("GUNS").is_ok().then(|| Bot::new(7, 0));
    let (mut downed, mut hurt, mut lit, mut next) = (0, 0.0, 0, count);
    for tick in 0..60 * 60_u32 {
        world.mechs[0].armor = world.tuning.armor_max;
        world.mechs[0].impact = Fp::ZERO;
        let here = world.mechs[0].position;
        let foes = world.units().filter(|(unit, foe)| world.is_troop(*unit) && foe.side != world.side(0) && foe.alive);
        let near = foes.map(|(_, foe)| foe.position - here).min_by_key(|gap| gap.length());
        let mech = &world.mechs[0];
        let mut input = Input::default();
        if let Some(gap) = near {
            (input.yaw, input.move_forward) = (yaw_of(gap.flat()), 127);
        }
        lit += u32::from(mech.blade.lit());
        input.buttons = match mech.blade.stance {
            Stance::Guns if mech.blade_ready(&world.tuning) && tick % 2 == 0 => Buttons::BLADE,
            Stance::Drawn if tick % 6 < 3 && world.lunge_connects(0).is_some() => Buttons::RIGHT_HAND,
            _ => Buttons::default(),
        };
        if let Some(bot) = &mut guns {
            input = bot.think(&world, 0);
        } else {
            world.mechs[0].boosting = true;
        }
        world.step(&[input, Input::default()]);
        for event in &world.events {
            match event.kind {
                EventKind::Destroyed { by: 0 } => downed += 1,
                EventKind::Hit { damage, .. } if event.mech == 0 => hurt += damage.to_num::<f64>(),
                _ => {}
            }
        }
        let here = world.mechs[0].position;
        for troop in &mut world.battle.as_mut().unwrap().troops[count..] {
            if troop.down_ticks > 0 && tick % 30 == 0 {
                let (x, z) = ring(next);
                next += 1;
                let armor = troop.armor.max(fp_int(130));
                (troop.down_ticks, troop.armor, troop.velocity) = (0, armor, Vec3Fp::ZERO);
                troop.position = Vec3Fp::ints(here.x.to_num::<i32>() + x, 0, here.z.to_num::<i32>() + z);
            }
        }
    }
    [f64::from(downed), hurt, f64::from(lit) / 36.0]
}

/// `cargo test --release -p mech-sim --test blades cuts::among_them -- --ignored --nocapture`, also with SET or GUNS=1. What a minute among light mechs is worth with nothing but clicks.
#[test]
#[ignore = "prints a table"]
fn among_them() {
    for kind in [TroopKind::Lancer, TroopKind::Drummer, TroopKind::Stoker] {
        for count in [3, 8, 15] {
            let [downed, hurt, lit] = among(kind, count);
            println!("{kind:?} x{count:<2} {downed:>4.0} cut down, {hurt:>6.0} damage taken, blade lit {lit:.0}%");
        }
    }
}
