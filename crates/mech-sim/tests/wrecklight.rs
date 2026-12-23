//! The harpoon and the false light: who is hauled where, what sets them free, and who is fooled by the lamp.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Bot, Buttons, EventKind, Fp, Input, Loadout, Place, Slot, Solid, Tuning, Vec3Fp, Weapon, World, fp_int};

fn hunter() -> Loadout {
    let mut hunter = Loadout::default();
    hunter.set(Slot::RightHand, "gaffer").unwrap();
    hunter.set(Slot::Shoulders, "falselight").unwrap();
    hunter
}

/// One with a harpoon and a lamp, and the standard mech over there, looking at it.
fn facing(other: Vec3Fp, solids: Vec<Solid>) -> World {
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), solids, [(Vec3Fp::ZERO, 0), (other, 0x8000)]);
    World::with_loadouts(arena, Tuning::default(), &[hunter(), Loadout::default()])
}

type Seen = Vec<(u32, usize, EventKind)>;

/// Presses these buttons for this long.
fn play(world: &mut World, ticks: u32, mine: Buttons, theirs: Buttons) -> Seen {
    let mut seen = Vec::new();
    for tick in 0..ticks {
        world.step(&[
            Input { buttons: mine, ..Input::default() },
            Input { yaw: 0x8000, buttons: theirs, move_right: 127, ..Input::default() },
        ]);
        seen.extend(world.events.iter().map(|event| (tick, event.mech, event.kind)));
    }
    seen
}

/// Presses until something is on the hook.
fn hook(world: &mut World) {
    for _ in 0..60 {
        world.mechs[0].lock = Fp::ZERO;
        let still = Input { yaw: 0x8000, ..Input::default() };
        world.step(&[Input { buttons: Buttons::RIGHT_HAND, ..Input::default() }, still]);
        if world.mechs[0].line.is_some() {
            return;
        }
    }
    panic!("nothing on the hook");
}

fn apart(world: &World) -> Fp {
    (world.mechs[1].position - world.mechs[0].position).length()
}

fn torn(seen: &Seen) -> Option<bool> {
    seen.iter().find_map(|(_, _, kind)| if let EventKind::LineGone { torn, .. } = kind { Some(*torn) } else { None })
}

const NONE: Buttons = Buttons(0);

#[test]
fn whoever_is_on_the_hook_is_hauled_in_and_then_it_tears_out() {
    let mut world = facing(Vec3Fp::ints(0, 0, -180), vec![]);
    hook(&mut world);
    assert!(world.is_hooked(1) && !world.is_hooked(0));
    let before = world.mechs[1].armor;
    let mine = world.mechs[0].position;
    let seen = play(&mut world, 70, Buttons::RIGHT_HAND, NONE);
    assert_eq!(torn(&seen), Some(true));
    assert!(apart(&world) < 70, "{}", apart(&world));
    assert!((world.mechs[0].position - mine).length() > 15, "it goes some of the way itself");
    assert!(before - world.mechs[1].armor > 300, "{}", before - world.mechs[1].armor);
    assert_eq!(world.mechs[0].line, None);
}

#[test]
fn let_go_early_it_does_less() {
    let lost = |held: u32| {
        let mut world = facing(Vec3Fp::ints(0, 0, -180), vec![]);
        hook(&mut world);
        let before = world.mechs[1].armor;
        play(&mut world, held, Buttons::RIGHT_HAND, NONE);
        play(&mut world, 70, NONE, NONE);
        (before - world.mechs[1].armor, apart(&world))
    };
    let (short, long) = (lost(1), lost(35));
    assert!(short.0 > 0 && short.0 * 2 < long.0, "{short:?} {long:?}");
    assert!(short.1 > long.1 + fp_int(50), "{short:?} {long:?}");
}

#[test]
fn a_dash_snaps_the_line() {
    let mut world = facing(Vec3Fp::ints(0, 0, -200), vec![]);
    hook(&mut world);
    let before = world.mechs[1].armor;
    play(&mut world, 24, Buttons::RIGHT_HAND, NONE);
    let seen = play(&mut world, 20, Buttons::RIGHT_HAND, Buttons::QUICK_BOOST);
    assert_eq!(torn(&seen), Some(false));
    assert_eq!(world.mechs[1].armor, before);
    // Too soon, the barbs still hold.
    let mut world = facing(Vec3Fp::ints(0, 0, -200), vec![]);
    hook(&mut world);
    let seen = play(&mut world, 15, Buttons::RIGHT_HAND, Buttons::QUICK_BOOST);
    assert_eq!(torn(&seen), None);
}

#[test]
fn stuck_in_a_wall_it_pulls_its_own_mech_there() {
    let wall = Solid { min: Vec3Fp::ints(-40, 0, -220), max: Vec3Fp::ints(40, 90, -200) };
    let mut world = facing(Vec3Fp::ints(900, 0, 900), vec![wall]);
    hook(&mut world);
    assert_eq!(world.mechs[0].line.unwrap().to, None);
    let seen = play(&mut world, 70, Buttons::RIGHT_HAND, NONE);
    assert_eq!(torn(&seen), Some(false));
    assert!(world.mechs[0].position.z < -100, "{}", world.mechs[0].position.z);
    // Ready again sooner than after somebody was on it.
    assert!(world.mechs[0].weapons[Slot::RightHand.mount()].wait < 100);
}

/// Both look at each other until they are locked.
fn locked() -> World {
    let mut world = facing(Vec3Fp::ints(0, 0, -300), vec![]);
    play(&mut world, 100, NONE, NONE);
    let still = world.mechs[1].position;
    assert!(world.mechs[1].locked, "{still:?}");
    world
}

#[test]
fn the_lamp_is_taken_for_its_mech() {
    let mut world = locked();
    assert_eq!(world.fooled(1), None);
    let seen = play(&mut world, 40, Buttons::SHOULDERS, NONE);
    assert!(seen.iter().any(|(_, mech, kind)| *mech == 0 && matches!(kind, EventKind::LampSent { .. })));
    let lamp = world.lamp_of(0).expect("it hangs there").position;
    let gap = (lamp - world.mechs[0].middle()).flat().length();
    assert!(gap > 45, "{gap}");
    assert_eq!(world.fooled(1), Some(lamp));
    assert_eq!(world.seems(1, 0).middle(), lamp);
    // Nobody is fooled by their own, nor anybody who is after somebody else.
    assert_eq!(world.fooled(0), None);
    // A shot goes to the lamp, and past the mech.
    let armor = world.mechs[0].armor;
    let seen = play(&mut world, 90, NONE, Buttons::RIGHT_HAND);
    assert!(seen.iter().any(|(_, mech, kind)| *mech == 1 && matches!(kind, EventKind::Launched { weapon: Weapon::Cannon, .. })));
    assert_eq!(world.mechs[0].armor, armor);
}

#[test]
fn missiles_go_for_the_lamp_too() {
    let hurt = |lamp: bool| {
        let mut world = locked();
        play(&mut world, 2, NONE, Buttons::SHOULDERS);
        play(&mut world, 28, NONE, NONE);
        let armor = world.mechs[0].armor;
        play(&mut world, 240, if lamp { Buttons::SHOULDERS } else { NONE }, NONE);
        armor - world.mechs[0].armor
    };
    let (without, with) = (hurt(false), hurt(true));
    assert!(without > 100 && with * 4 < without, "{with} with it, {without} without");
}

#[test]
fn it_bursts_and_breaks_the_locks_it_fooled() {
    let mut world = locked();
    let seen = play(&mut world, 320, Buttons::SHOULDERS, NONE);
    let burst = seen.iter().find(|(_, _, kind)| matches!(kind, EventKind::LampBurst { .. })).expect("it burns down").0;
    assert!((250..290).contains(&burst), "{burst}");
    assert!(world.lamp_of(0).is_none());
    let mut world = locked();
    play(&mut world, 30, Buttons::SHOULDERS, NONE);
    world.drones[0].armor = Fp::ZERO;
    play(&mut world, 1, NONE, NONE);
    assert!(world.lamp_of(0).is_none() && !world.mechs[1].locked);
    // Whoever stands beside it is hurt.
    let mut world = locked();
    play(&mut world, 30, Buttons::SHOULDERS, NONE);
    let armor = world.mechs[1].armor;
    world.drones[0].position = world.mechs[1].middle() + Vec3Fp::ints(12, 0, 0);
    world.drones[0].armor = Fp::ZERO;
    play(&mut world, 1, NONE, NONE);
    assert!(armor - world.mechs[1].armor > 100);
}

#[test]
fn bots_use_both_and_two_runs_agree() {
    let run = || {
        let mut world = World::with_loadouts(Place::Colony.arena(), Tuning::default(), &[hunter(), Loadout::default()]);
        let mut bots = [Bot::new(3, 0), Bot::new(4, 0x8000)];
        let (mut hooked, mut lit, mut sums) = (0, 0, Vec::new());
        for _ in 0..60 * 60 {
            let inputs: Vec<Input> = bots.iter_mut().enumerate().map(|(me, bot)| bot.think(&world, me)).collect();
            world.step(&inputs);
            hooked += world.events.iter().filter(|event| matches!(event.kind, EventKind::Hooked { foe: true, .. })).count();
            lit += world.events.iter().filter(|event| matches!(event.kind, EventKind::LampSent { .. })).count();
            sums.push(world.checksum());
        }
        (hooked, lit, sums)
    };
    let (one, two) = (run(), run());
    assert!(one.0 >= 2 && one.1 >= 2, "{} hooked, {} lamps", one.0, one.1);
    assert_eq!(one, two);
}
