//! How a mech moves, checked by driving it headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Fp, Input, Mech, Solid, Tuning, Vec3Fp, World, fp_int, mech};

fn flat() -> World {
    World::new(Arena::flat(16_000), Tuning::default(), 1)
}

/// Runs `ticks` steps with the same input, calling `look` after each.
fn hold(world: &mut World, input: Input, ticks: u32, mut look: impl FnMut(&World)) {
    for _ in 0..ticks {
        world.step(&[input]);
        look(world);
    }
}

fn stick(right: i8, forward: i8) -> Input {
    Input { move_right: right, move_forward: forward, ..Input::default() }
}

fn press(input: Input, buttons: Buttons) -> Input {
    Input { buttons: input.buttons.with(buttons), ..input }
}

fn speed(mech: &Mech) -> f64 {
    mech.velocity.flat().length().to_num()
}

#[test]
fn forward_on_the_stick_follows_the_aim() {
    // A quarter turn left of -z is -x.
    for (yaw, x, z) in [(0, 0.0, -1.0), (0x4000, -1.0, 0.0), (0x8000, 0.0, 1.0), (0xC000, 1.0, 0.0)] {
        let mut world = flat();
        hold(&mut world, Input { yaw, ..stick(0, 127) }, 60, |_| ());
        let at = world.mechs[0].position;
        let (east, south) = (at.x.to_num::<f64>(), at.z.to_num::<f64>());
        let length = east.hypot(south);
        assert!(length > 10.0);
        assert!((east / length - x).abs() < 0.01 && (south / length - z).abs() < 0.01, "yaw {yaw}: {at:?}");
    }
}

#[test]
fn right_on_the_stick_is_to_the_right_of_the_aim() {
    let mut world = flat();
    hold(&mut world, stick(127, 0), 60, |_| ());
    assert!(world.mechs[0].position.x > 10);
}

#[test]
fn diagonal_is_no_faster_than_straight() {
    let top = |input| {
        let mut world = flat();
        hold(&mut world, input, 180, |_| ());
        speed(&world.mechs[0])
    };
    assert!((top(stick(127, 127)) - top(stick(0, 127))).abs() < 0.05);
}

#[test]
fn boost_builds_up_instead_of_snapping_to_speed() {
    let mut world = flat();
    let mut speeds = Vec::new();
    hold(&mut world, stick(0, 127), 120, |world| speeds.push(speed(&world.mechs[0])));
    let gained = |from: usize, to: usize| speeds[to] - speeds[from];
    assert!(gained(18, 24) > gained(0, 6) * 1.4, "no build-up: {:?}", &speeds[..30]);
    let top = f64::from(world.tuning.boost_speed.to_num::<f32>());
    assert!((speeds[119] - top).abs() < 0.1);
    let to_top = speeds.iter().position(|speed| *speed > top * 0.95).unwrap();
    assert!((20..60).contains(&to_top), "reached boost speed after {to_top} ticks");
}

#[test]
fn letting_go_skids_to_a_stop() {
    let mut world = flat();
    hold(&mut world, stick(0, 127), 120, |_| ());
    let from = world.mechs[0].position.z;
    hold(&mut world, Input::default(), 90, |_| ());
    let slid = (from - world.mechs[0].position.z).to_num::<f64>();
    assert_eq!(speed(&world.mechs[0]), 0.0);
    assert!((10.0..30.0).contains(&slid), "slid {slid} m");
}

#[test]
fn a_quick_boost_clears_its_own_width_fast_and_bleeds_back_to_boost_speed() {
    let mut world = flat();
    hold(&mut world, press(stick(127, 0), Buttons::QUICK_BOOST), 1, |_| ());
    let mut clear = None;
    let mut peak = 0.0_f64;
    for tick in 1..60 {
        world.step(&[stick(127, 0)]);
        peak = peak.max(speed(&world.mechs[0]));
        // Out of the way of anything aimed at where it stood: a full width to the side.
        if clear.is_none() && world.mechs[0].position.x > mech::RADIUS * 2 {
            clear = Some(tick);
        }
    }
    assert!((peak - world.tuning.quick_speed.to_num::<f64>()).abs() < 0.1, "peaked at {peak}");
    let clear = clear.expect("never moved its own width");
    assert!(clear <= 9, "took {clear} ticks to clear its own width");
    assert!(speed(&world.mechs[0]) <= world.tuning.boost_speed.to_num::<f64>() + 0.01);
}

#[test]
fn a_quick_boost_fires_once_per_press_and_waits_for_its_cooldown() {
    let mut world = flat();
    let mut fired = Vec::new();
    let mut note = |world: &World| {
        if world.events.iter().any(|event| matches!(event.kind, EventKind::QuickBoost { .. })) {
            fired.push(world.tick);
        }
    };
    // Held down: one.
    hold(&mut world, press(stick(0, 127), Buttons::QUICK_BOOST), 120, &mut note);
    // Mashed: as often as the cooldown allows.
    for tick in 0..120 {
        let input = if tick % 4 < 2 { press(stick(0, 127), Buttons::QUICK_BOOST) } else { stick(0, 127) };
        hold(&mut world, input, 1, &mut note);
    }
    assert!(fired.len() >= 4, "{fired:?}");
    assert!(fired[1] > 120, "a held button fired twice: {fired:?}");
    for pair in fired.windows(2) {
        assert!(pair[1] - pair[0] >= 30, "{fired:?}");
    }
}

#[test]
fn a_press_just_before_the_cooldown_ends_still_counts() {
    let mut world = flat();
    let quick = press(Input::default(), Buttons::QUICK_BOOST);
    hold(&mut world, quick, 1, |_| ());
    while world.mechs[0].quick_cooldown > 5 {
        world.step(&[Input::default()]);
    }
    world.step(&[quick]);
    let mut fired = false;
    hold(&mut world, Input::default(), 15, |world| fired |= !world.events.is_empty());
    assert!(fired);
}

#[test]
fn a_quick_boost_stops_a_fall() {
    let mut world = flat();
    world.mechs[0].position.y = fp_int(300);
    hold(&mut world, Input::default(), 90, |_| ());
    assert!(world.mechs[0].velocity.y < -50);
    hold(&mut world, press(Input::default(), Buttons::QUICK_BOOST), 6, |_| ());
    assert_eq!(world.mechs[0].velocity.y, 0);
}

#[test]
fn a_jump_leaves_the_ground_once_and_comes_back() {
    let mut world = flat();
    let mut top = Fp::ZERO;
    let mut jumps = 0;
    hold(&mut world, press(Input::default(), Buttons::JUMP), 1, |world| {
        jumps += world.events.iter().filter(|event| event.kind == EventKind::Jumped).count();
    });
    hold(&mut world, Input::default(), 120, |world| {
        top = top.max(world.mechs[0].position.y);
        jumps += world.events.iter().filter(|event| event.kind == EventKind::Jumped).count();
    });
    assert_eq!(jumps, 1);
    assert!(world.mechs[0].grounded);
    assert!((25..36).contains(&top.to_num::<i32>()), "jumped {top} m");
}

#[test]
fn holding_jump_climbs_until_the_tank_runs_dry_then_it_falls() {
    let mut world = flat();
    let climb = press(Input::default(), Buttons::JUMP);
    let mut dry = None;
    hold(&mut world, climb, 900, |world| {
        if world.events.iter().any(|event| event.kind == EventKind::Burnout) && dry.is_none() {
            dry = Some((world.tick, world.mechs[0].position.y));
        }
    });
    let (tick, height) = dry.expect("never ran dry");
    assert!((200..300).contains(&tick), "dry after {tick} ticks");
    assert!(height > 150, "only climbed {height} m");
    hold(&mut world, Input::default(), 600, |_| ());
    assert!(world.mechs[0].grounded && !world.mechs[0].burnout, "it lands and recovers");
    assert_eq!(world.mechs[0].energy, world.tuning.energy_max);
}

/// How much energy a second does with this held, once the wait after the last spending is over. From 10 in the tank.
fn fills(height: i32, input: Input) -> f64 {
    let mut world = flat();
    let mech = &mut world.mechs[0];
    (mech.position.y, mech.grounded, mech.energy) = (fp_int(height), height == 0, fp_int(10));
    hold(&mut world, input, 30, |_| ());
    let before = world.mechs[0].energy;
    hold(&mut world, input, 60, |_| ());
    (world.mechs[0].energy - before).to_num()
}

/// It must not take a landing to get anything back.
#[test]
fn the_tank_fills_in_the_air_whichever_way_it_is_pushed() {
    let (falls, flies) = (fills(300, Input::default()), fills(300, stick(0, 127)));
    assert!(flies > 40.0, "a second of flying gives {flies}");
    assert!(falls > flies, "boosting takes a little off that: {falls} and {flies}");
    let (skates, stands) = (fills(0, stick(0, 127)), fills(0, Input::default()));
    assert!(flies < skates && falls * 1.5 < stands, "the ground is still better: {skates} and {stands}");
}

#[test]
fn nothing_gets_into_the_air_or_holds_itself_there_for_free() {
    let up = |buttons| {
        let mut world = flat();
        world.mechs[0].position.y = fp_int(300);
        world.mechs[0].grounded = false;
        let full = world.mechs[0].energy;
        hold(&mut world, press(stick(0, 127), buttons), 60, |_| ());
        (full - world.mechs[0].energy).to_num::<f64>()
    };
    assert!(up(Buttons::HOVER) > 5.0 && up(Buttons::JUMP) > 40.0, "{} {}", up(Buttons::HOVER), up(Buttons::JUMP));
}

#[test]
fn hover_holds_its_height_and_costs_energy() {
    let mut world = flat();
    hold(&mut world, press(Input::default(), Buttons::JUMP), 60, |_| ());
    hold(&mut world, press(Input::default(), Buttons::HOVER), 40, |_| ());
    let (height, energy) = (world.mechs[0].position.y, world.mechs[0].energy);
    hold(&mut world, stick(0, 127), 120, |_| ());
    assert!(world.mechs[0].hovering);
    assert_eq!(world.mechs[0].position.y, height);
    assert!(world.mechs[0].energy < energy);
    // Pressed again it lets go.
    hold(&mut world, press(Input::default(), Buttons::HOVER), 10, |_| ());
    assert!(world.mechs[0].position.y < height);
}

#[test]
fn nothing_that_costs_energy_works_in_burnout() {
    let mut world = flat();
    world.mechs[0].position.y = fp_int(300);
    world.mechs[0].grounded = false;
    world.mechs[0].energy = Fp::ONE;
    hold(&mut world, press(Input::default(), Buttons::QUICK_BOOST), 30, |_| ());
    assert!(world.mechs[0].burnout);
    let all = press(press(press(stick(0, 127), Buttons::QUICK_BOOST), Buttons::JUMP), Buttons::HOVER);
    world.step(&[stick(0, 127)]);
    hold(&mut world, all, 20, |world| {
        let mech = &world.mechs[0];
        assert!(!mech.climbing && !mech.hovering && mech.quick_ticks == 0);
    });
}

#[test]
fn a_heavy_landing_slows_the_next_move_and_a_light_one_does_not() {
    let start_from = |height| {
        let mut world = flat();
        world.mechs[0].position.y = fp_int(height);
        world.mechs[0].grounded = false;
        while !world.mechs[0].grounded {
            world.step(&[Input::default()]);
        }
        hold(&mut world, stick(0, 127), 15, |_| ());
        speed(&world.mechs[0])
    };
    let (light, heavy) = (start_from(5), start_from(200));
    assert!(heavy < light * 0.7, "light {light}, heavy {heavy}");
}

/// Holds the afterburner for `charge` ticks and lets go. Ends on the tick it launches.
fn launch(world: &mut World, aim: Input, charge: u32) {
    hold(world, press(aim, Buttons::AFTERBURNER), charge, |_| ());
    for _ in 0..60 {
        world.step(&[aim]);
        if world.events.iter().any(|event| matches!(event.kind, EventKind::Afterburner { .. })) {
            return;
        }
    }
    panic!("never launched");
}

#[test]
fn a_full_afterburner_is_far_beyond_a_boost_and_a_quick_boost() {
    let mut world = flat();
    launch(&mut world, Input::default(), 60);
    let start = world.mechs[0].position.z;
    let mut peak = 0.0_f64;
    hold(&mut world, Input::default(), 90, |world| peak = peak.max(speed(&world.mechs[0])));
    let went = (start - world.mechs[0].position.z).to_num::<f64>();
    assert!(peak > 4.0 * world.tuning.boost_speed.to_num::<f64>(), "peaked at {peak}");
    assert!(peak > 1.5 * world.tuning.quick_speed.to_num::<f64>(), "peaked at {peak}");
    assert!(went > 350.0, "went {went} m");
    // And it keeps some of that speed for a while after.
    assert!(world.mechs[0].burn_ticks == 0 && world.mechs[0].coasting);
}

#[test]
fn charging_digs_in_and_holds_height_in_the_air() {
    let mut world = flat();
    hold(&mut world, stick(0, 127), 90, |_| ());
    hold(&mut world, press(stick(0, 127), Buttons::AFTERBURNER), 45, |_| ());
    assert!(speed(&world.mechs[0]) <= world.tuning.burn_brace_speed.to_num::<f64>() + 0.01);
    let mut world = flat();
    world.mechs[0].position.y = fp_int(200);
    world.mechs[0].grounded = false;
    hold(&mut world, press(Input::default(), Buttons::AFTERBURNER), 90, |_| ());
    assert_eq!(world.mechs[0].position.y, 200);
}

#[test]
fn a_tap_launches_weaker_than_a_full_charge() {
    let peak = |charge| {
        let mut world = flat();
        launch(&mut world, Input::default(), charge);
        let mut peak = 0.0_f64;
        hold(&mut world, Input::default(), 60, |world| peak = peak.max(speed(&world.mechs[0])));
        peak
    };
    let (tap, full) = (peak(1), peak(60));
    assert!(tap > 200.0 && tap < full * 0.8, "tap {tap}, full {full}");
}

#[test]
fn an_afterburner_goes_up_where_it_is_aimed_and_steers() {
    let mut world = flat();
    // 45 degrees up, from standing.
    launch(&mut world, Input { pitch: 0x2000, ..Input::default() }, 60);
    hold(&mut world, Input { pitch: 0x2000, ..Input::default() }, 60, |_| ());
    let at = world.mechs[0].position;
    assert!(at.y > 150 && (at.y + at.z).abs() < 5, "{at:?}");
    let mut world = flat();
    launch(&mut world, Input::default(), 60);
    hold(&mut world, Input { yaw: 0xC000, ..Input::default() }, 60, |_| ());
    assert!(world.mechs[0].velocity.x > 200, "it turned right");
}

#[test]
fn a_quick_boost_or_pulling_back_breaks_off_an_afterburner() {
    let start = || {
        let mut world = flat();
        launch(&mut world, Input::default(), 60);
        hold(&mut world, Input::default(), 30, |_| ());
        assert!(world.mechs[0].burn_ticks > 0);
        world
    };
    let mut side = start();
    hold(&mut side, press(stick(127, 0), Buttons::QUICK_BOOST), 12, |_| ());
    assert_eq!(side.mechs[0].burn_ticks, 0);
    assert!(side.mechs[0].velocity.x > 200 && side.mechs[0].velocity.z.abs() < 1);
    let mut back = start();
    hold(&mut back, stick(0, -127), 45, |_| ());
    assert!(back.mechs[0].velocity.z > -65, "still going {}", back.mechs[0].velocity.z);
}

#[test]
fn hitting_a_wall_square_on_ends_an_afterburner() {
    let mut world = World::new(Arena::flat(300), Tuning::default(), 1);
    launch(&mut world, Input::default(), 60);
    let mut hits = 0;
    hold(&mut world, Input::default(), 90, |world| {
        hits += world.events.iter().filter(|event| matches!(event.kind, EventKind::HitWall { .. })).count();
    });
    assert_eq!(hits, 1);
    assert_eq!(world.mechs[0].burn_ticks, 0);
}

/// At the fastest a quick boost can be tuned to, where one tick covers more than a wall's thickness.
#[test]
fn nothing_gets_through_a_wall_at_any_speed_or_angle() {
    for angle in (0..=u16::MAX).step_by(1_021) {
        let mut world = World::new(Arena::colony(), Tuning::default(), 1);
        for param in ["quick_speed", "quick_accel", "quick_time", "burn_speed", "burn_accel", "burn_time"] {
            let param = Tuning::param(param).unwrap();
            param.set(&mut world.tuning, param.max);
        }
        let input = Input { yaw: angle, ..stick(0, 127) };
        hold(&mut world, press(input, Buttons::QUICK_BOOST), 60, check_clear_of_solids);
        hold(&mut world, press(input, Buttons::AFTERBURNER), 60, check_clear_of_solids);
        hold(&mut world, input, 120, check_clear_of_solids);
    }
}

#[test]
fn it_lands_on_a_roof_and_walks_up_low_steps() {
    let mut world = World::new(Arena::colony(), Tuning::default(), 1);
    // The 95 m tower, from above.
    world.mechs[0].position = mech_sim::Vec3Fp::ints(240, 130, 190);
    world.mechs[0].grounded = false;
    hold(&mut world, Input::default(), 180, |_| ());
    assert!(world.mechs[0].grounded);
    assert_eq!(world.mechs[0].position.y, 95);
    // The steps in the middle, from the ground.
    world.mechs[0] = Mech::new(mech_sim::Vec3Fp::ints(30, 0, 100), 0, &world.tuning);
    while world.mechs[0].position.z > 60 {
        world.step(&[stick(0, 127)]);
        assert!(world.mechs[0].grounded);
    }
    assert_eq!(world.mechs[0].position.y, 4);
}

/// No mech may ever be inside a block, below the floor or outside the arena.
fn check_clear_of_solids(world: &World) {
    // A corner between two blocks can leave it a few thousandths of a metre in.
    let slack = Fp::lit("0.01");
    for mech in &world.mechs {
        let at = mech.position;
        assert!(at.y >= 0 && at.y <= world.arena.ceiling, "{at:?}");
        assert!(at.x.abs() <= world.arena.half && at.z.abs() <= world.arena.half, "{at:?}");
        for solid in world.solids() {
            let inside = at.y + slack < solid.max.y && at.y + mech::HEIGHT > solid.min.y + slack;
            assert!(!(inside && solid.under(at.flat(), mech::RADIUS - slack)), "tick {}: {at:?} is in {solid:?}", world.tick);
        }
    }
}

/// Splitmix64, for made-up play.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Buttons and stick held for a while, then changed, the way a player does.
    fn play(&mut self, last: Input) -> Input {
        if !self.next().is_multiple_of(12) {
            return Input { yaw: last.yaw.wrapping_add((self.next() % 400) as u16), ..last };
        }
        let bits = self.next();
        Input {
            move_right: bits as i8,
            move_forward: (bits >> 8) as i8,
            yaw: last.yaw,
            pitch: (bits >> 16) as i16,
            buttons: Buttons(u16::from((bits >> 32) as u8)),
        }
    }
}

#[test]
fn random_play_never_gets_inside_anything() {
    for seed in 0..12 {
        let mut dice = Dice(seed);
        let mut world = World::new(Arena::colony(), Tuning::default(), 2);
        let mut inputs = [Input::default(); 2];
        for _ in 0..3_600 {
            inputs = inputs.map(|input| dice.play(input));
            world.step(&inputs);
            check_clear_of_solids(&world);
        }
    }
}

/// The game lets these be changed while it runs, so no setting may break the arithmetic. With
/// debug assertions on, as in a plain `cargo test`, an overflow panics.
#[test]
fn random_play_survives_any_tuning() {
    for seed in 0..60 {
        let mut dice = Dice(1_000 + seed);
        let mut world = World::new(Arena::colony(), Tuning::default(), 2);
        let mut inputs = [Input::default(); 2];
        for tick in 0..900 {
            if tick % 60 == 0 {
                let param = &Tuning::PARAMS[dice.next() as usize % Tuning::PARAMS.len()];
                let value = [param.min, param.max][dice.next() as usize % 2];
                param.set(&mut world.tuning, value);
            }
            inputs = inputs.map(|input| dice.play(input));
            world.step(&inputs);
            // Whoever a tower has just come down on is in the wreck, and out of it one tick later.
            if !world.events.iter().any(|event| matches!(event.kind, EventKind::LandmarkFell { .. })) {
                check_clear_of_solids(&world);
            }
        }
    }
}

/// Every setting at once at its lowest, then at its highest.
#[test]
fn the_extremes_of_every_setting_work_together() {
    for highest in [false, true] {
        let mut dice = Dice(7);
        let mut world = World::new(Arena::colony(), Tuning::default(), 2);
        for param in Tuning::PARAMS {
            param.set(&mut world.tuning, if highest { param.max } else { param.min });
        }
        let mut inputs = [Input::default(); 2];
        for _ in 0..3_600 {
            inputs = inputs.map(|input| dice.play(input));
            world.step(&inputs);
            check_clear_of_solids(&world);
        }
    }
}

/// Falling past the lip of a ledge puts the feet on it, and the head must not end up in the roof.
#[test]
fn a_ledge_under_a_low_roof_is_not_stepped_onto() {
    let ledge = Solid { min: Vec3Fp::ints(-100, 0, -100), max: Vec3Fp::ints(100, 14, -40) };
    let roof = Solid { min: Vec3Fp::ints(-100, 30, -100), max: Vec3Fp::ints(100, 38, -20) };
    let start = (Vec3Fp::ints(0, 13, -34), 0);
    let mut world = World::new(Arena::new(fp_int(500), fp_int(400), vec![ledge, roof], [start, start]), Tuning::default(), 1);
    world.mechs[0].velocity = Vec3Fp::ints(0, 0, -76);
    hold(&mut world, stick(0, 127), 60, |world| {
        let at = world.mechs[0].position;
        let inside = roof.under(at.flat(), fp_int(2)) && at.y + mech::HEIGHT > roof.min.y;
        assert!(!inside, "its head is in the roof at {at:?}");
    });
}

/// A pillar under a bridge, with a piece shot out of its corner and a ledge left beside that. From the ledge up to the bridge it
/// is less than a mech is tall, and the nearest way out from under the bridge leads into the rest of the pillar.
#[test]
fn nobody_steps_up_where_there_is_no_room_to_stand() {
    let block = |from: (i32, i32, i32), to: (i32, i32, i32)| Solid {
        min: Vec3Fp::ints(from.0, from.1, from.2),
        max: Vec3Fp::ints(to.0, to.1, to.2),
    };
    let pillar = [block((-8, 0, -18), (8, 20, 22)), block((-8, 20, -18), (-1, 44, 22)), block((-1, 20, 0), (8, 28, 22))];
    let bridge = [block((-160, 44, -13), (0, 54, 17)), block((0, 44, -13), (160, 54, 17))];
    let solids = [&pillar[..], &bridge].concat();
    for rises in [fp_int(0), fp_int(130)] {
        let spawns = [(Vec3Fp::ints(7, 27, -3), 0), (Vec3Fp::ints(0, 0, 200), 0)];
        let mut world = World::new(Arena::new(fp_int(3_000), fp_int(1_000), solids.clone(), spawns), Tuning::default(), 1);
        world.mechs[0].velocity = Vec3Fp::up(rises);
        let was = world.mechs[0].position;
        hold(&mut world, Input::default(), 30, |world| {
            let at = world.mechs[0].position;
            assert!((at - was).flat().length() < 3, "pushed from {was:?} to {at:?}");
        });
        assert!(world.mechs[0].position.y < 21, "it hangs in the air at {:?}", world.mechs[0].position);
    }
}
