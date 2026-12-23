//! Measures what the mixer makes. Nothing here can tell whether it sounds good.

use mech_sim::{Arena, Bot, Buttons, Fp, Input, Loadout, Place, Slot, TICKS_PER_SECOND, Tuning, World};
use mech_sound::{Bank, Director, Ears, EngineLevel, Levels, MOST_VOICES, Mixer, Offset, Play, RayLevel, ShipLevel, Sound};
use std::sync::{Arc, LazyLock};

const RATE: f32 = 48_000.0;
static BANK: LazyLock<Arc<Bank>> = LazyLock::new(|| Arc::new(Bank::new()));
const EARS: Ears = Ears { at: [0.0, 20.0, 46.0], right: [1.0, 0.0, 0.0], up: [0.0, 1.0, 0.0], back: [0.0, 0.0, 1.0] };

/// A mixer whose volume has settled.
fn ready() -> Mixer {
    let mut mixer = Mixer::new(RATE);
    mixer.fill(BANK.clone());
    mixer.set(Levels::default());
    run(&mut mixer, 0.5);
    mixer
}

fn run(mixer: &mut Mixer, seconds: f32) -> Vec<[f32; 2]> {
    (0..(seconds * RATE) as usize).map(|_| mixer.next_frame()).collect()
}

fn loudness(samples: &[[f32; 2]]) -> f32 {
    (samples.iter().flatten().map(|sample| sample * sample).sum::<f32>() / samples.len().max(1) as f32 / 2.0).sqrt()
}

fn peak(samples: &[[f32; 2]]) -> f32 {
    samples.iter().flatten().fold(0.0, |most, sample| most.max(sample.abs()))
}

fn heard(play: Play, seconds: f32) -> Vec<[f32; 2]> {
    let mut mixer = ready();
    assert!(mixer.play(play));
    run(&mut mixer, seconds)
}

fn with_engine(engine: EngineLevel) -> Levels {
    let mut levels = Levels::default();
    levels.engines[0].0 = engine;
    levels
}

#[test]
fn every_sound_is_heard_and_ends_in_silence() {
    for (index, sound) in Sound::ALL.iter().copied().enumerate() {
        assert_eq!(sound as usize, index, "the list is in order");
        for clip in BANK.versions(sound) {
            let peak = clip.iter().fold(0.0_f32, |most, sample| most.max(sample.abs()));
            assert!(clip.iter().all(|sample| sample.is_finite()) && (0.1..=1.0).contains(&peak), "{sound:?}: {peak}");
            // A clip that starts or stops anywhere but at zero clicks.
            assert!(clip[0].abs() < 0.01 && clip[clip.len() - 1].abs() < 0.01, "{sound:?}");
        }
        let mut mixer = ready();
        assert!(mixer.play(Play::here(sound)), "{sound:?}");
        assert!(loudness(&run(&mut mixer, 0.4)) > 0.004, "{sound:?}");
        run(&mut mixer, 7.0);
        assert_eq!(mixer.voices(), 0, "{sound:?} never ends");
        assert!(peak(&run(&mut mixer, 0.2)) < 0.001, "{sound:?} leaves something behind");
    }
}

#[test]
fn heavy_things_are_heavier_than_light_ones() {
    let loud = |sound| loudness(&heard(Play::here(sound), 1.0));
    assert!(loud(Sound::Launch) > 1.5 * loud(Sound::QuickBoost));
    assert!(loud(Sound::Cannon) > 1.5 * loud(Sound::Plasma));
    assert!(loud(Sound::Shell) > 1.5 * loud(Sound::Gun));
    assert!(loud(Sound::BigBlast) > 1.3 * loud(Sound::Blast));
    assert!(loud(Sound::Destroyed) > 1.3 * loud(Sound::BigBlast));
    assert!(loud(Sound::Blast) > 3.0 * loud(Sound::Incoming));
}

#[test]
fn what_is_on_the_right_is_louder_there_and_what_is_far_is_soft_and_late() {
    let sides = |at: Offset| {
        let samples = heard(Play::at(Sound::Blast, at), 1.5);
        let side = |ear: usize| samples.iter().map(|frame| frame[ear] * frame[ear]).sum::<f32>().sqrt();
        (side(0), side(1))
    };
    let (left, right) = sides([200.0, 0.0, -20.0]);
    assert!(right > 1.5 * left && left > 0.05 * right, "{left} {right}");
    let (left, right) = sides([0.0, 0.0, -200.0]);
    assert!((left / right - 1.0).abs() < 0.2, "{left} {right}");

    let near = heard(Play::at(Sound::Blast, [0.0, 0.0, -50.0]), 1.5);
    let far = heard(Play::at(Sound::Blast, [0.0, 0.0, -500.0]), 1.5);
    assert!(loudness(&near) > 2.5 * loudness(&far));
    let starts = |samples: &[[f32; 2]]| samples.iter().position(|frame| frame[0].abs() > 0.002).expect("heard") as f32 / RATE;
    assert!(starts(&near) < 0.01 && (0.2..0.45).contains(&starts(&far)), "{} {}", starts(&near), starts(&far));
}

#[test]
fn a_storm_of_sounds_stays_within_limits() {
    let mut mixer = ready();
    mixer.set(with_engine(EngineLevel { idle: 1.0, burn: 1.0, lift: 1.0, charge: 1.0, after: 1.0, air: 1.0 }));
    let mut samples = Vec::new();
    for turn in 0..60 {
        for &sound in Sound::ALL {
            mixer.play(Play::here(sound));
            mixer.play(Play::at(sound, [turn as f32 * 7.0 - 200.0, 10.0, -90.0]));
        }
        assert!(mixer.voices() <= MOST_VOICES, "{}", mixer.voices());
        samples.extend(run(&mut mixer, 0.05));
    }
    let most = peak(&samples);
    assert!(samples.iter().flatten().all(|sample| sample.is_finite()) && (0.3..=1.0).contains(&most), "{most}");
    // Denser than one explosion, but not louder than an ear can take.
    assert!(loudness(&samples) < 2.5 * loudness(&heard(Play::here(Sound::BigBlast), 0.5)), "{}", loudness(&samples));
}

#[test]
fn the_players_own_sounds_are_never_lost_in_a_crowd() {
    let mut mixer = ready();
    for turn in 0..200 {
        for &sound in Sound::ALL {
            mixer.play(Play::at(sound, [30.0, 0.0, -(turn as f32)]));
        }
        run(&mut mixer, 0.01);
    }
    for sound in [Sound::Launch, Sound::Cannon, Sound::QuickBoost, Sound::Dodge, Sound::Step] {
        assert!(mixer.play(Play::here(sound)), "{sound:?}");
    }
}

#[test]
fn a_launch_turns_everything_else_down_for_a_moment() {
    // The same launch with and without engines under it: what differs is the engines. A quiet one,
    // because the limit on the whole mix would mix the two up.
    let launch = |burn: f32| {
        let mut mixer = ready();
        mixer.set(with_engine(EngineLevel { idle: burn, burn, ..Default::default() }));
        run(&mut mixer, 1.0);
        mixer.play(Play::here(Sound::Launch).level(0.3));
        run(&mut mixer, 3.5)
    };
    let engines: Vec<_> =
        launch(1.0).iter().zip(launch(0.0)).map(|(with, without)| [with[0] - without[0], with[1] - without[1]]).collect();
    let share = loudness(&engines[2_400..12_000]) / loudness(&engines[144_000..]);
    assert!((0.7..0.93).contains(&share), "{share}");
}

#[test]
fn engines_grow_with_what_they_do_and_never_click() {
    let mut mixer = ready();
    let mut level = |engine: EngineLevel| {
        mixer.set(with_engine(engine));
        let samples = run(&mut mixer, 1.5);
        (loudness(&samples[36_000..]), samples)
    };
    let still = EngineLevel { idle: 1.0, ..Default::default() };
    let (idle, _) = level(still);
    let (boost, start) = level(EngineLevel { burn: 1.0, ..still });
    let (half, _) = level(EngineLevel { charge: 0.5, ..still });
    let (full, _) = level(EngineLevel { charge: 1.0, ..still });
    let (after, _) = level(EngineLevel { burn: 1.0, after: 1.0, ..still });
    level(EngineLevel::default());
    let (gone, _) = level(EngineLevel::default());
    assert!(
        idle > 0.003 && boost > 4.0 * idle && full > 1.8 * half && full > boost && after > 1.5 * full,
        "{idle} {boost} {half} {full} {after}"
    );
    assert!(gone < 0.001, "{gone}");
    let step = start.windows(2).map(|pair| (pair[1][0] - pair[0][0]).abs()).fold(0.0, f32::max);
    assert!(step < 0.15, "{step}");
}

#[test]
fn mute_and_pause_are_silent_and_a_pause_picks_up_where_it_was() {
    let mut mixer = ready();
    let engine = with_engine(EngineLevel { idle: 1.0, burn: 1.0, ..Default::default() });
    mixer.set(engine);
    mixer.play(Play::here(Sound::Destroyed));
    run(&mut mixer, 0.3);
    mixer.set(Levels { volume: 0.0, ..engine });
    run(&mut mixer, 0.5);
    assert!(peak(&run(&mut mixer, 0.2)) < 1e-4);
    mixer.set(Levels { running: false, ..engine });
    run(&mut mixer, 1.0);
    assert_eq!(peak(&run(&mut mixer, 30.0)), 0.0);
    assert_eq!(mixer.voices(), 1, "it waits");
    mixer.set(engine);
    assert!(peak(&run(&mut mixer, 0.5)) > 0.1);
}

#[test]
fn half_the_volume_is_half_as_loud_and_sounds_the_same() {
    let at = |volume: f32| {
        let mut mixer = ready();
        mixer.set(Levels { volume, ..Levels::default() });
        run(&mut mixer, 0.5);
        mixer.play(Play::here(Sound::Destroyed));
        run(&mut mixer, 1.0)
    };
    for (full, half) in at(1.0).iter().zip(at(0.5)) {
        assert!((full[0] * 0.5 - half[0]).abs() < 1e-3);
    }
}

#[test]
fn nothing_breaks_before_the_sounds_are_ready() {
    let mut mixer = Mixer::new(44_100.0);
    mixer.set(with_engine(EngineLevel { idle: 1.0, burn: 1.0, ..Default::default() }));
    assert!(!mixer.play(Play::here(Sound::Cannon)));
    assert!(peak(&run(&mut mixer, 1.0)) > 0.02, "engines need no clips");
}

#[test]
fn a_fight_asks_for_every_kind_of_sound_it_should() {
    // Between them they carry every kind of weapon.
    let mut guns = Loadout::default();
    guns.set(Slot::RightHand, "millstone").unwrap();
    guns.set(Slot::LeftHand, "bellringer").unwrap();
    let mut great = Loadout::default();
    great.set(Slot::RightHand, "solstice").unwrap();
    let mut counts = [0; Sound::ALL.len()];
    for pair in [[Loadout::default(), guns], [great, Loadout::default()]] {
        let mut world = World::with_loadouts(Arena::colony(), Tuning::default(), &pair);
        let mut bots = [0, 1].map(|index| Bot::new(900 + index as u32, world.mechs[index].aim_yaw));
        let mut director = Director::new(0);
        for _ in 0..90 * TICKS_PER_SECOND {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
            let heard: Vec<_> = world.events.iter().flat_map(|event| director.hear(&world, event, &EARS)).collect();
            for play in heard.into_iter().chain(director.pass(&world, &EARS, 1.0 / TICKS_PER_SECOND as f32)) {
                counts[play.sound as usize] += 1;
            }
        }
    }
    for sound in [
        Sound::Step,
        Sound::Jump,
        Sound::Landing,
        Sound::QuickBoost,
        Sound::Launch,
        Sound::LockedOn,
        Sound::LockedBy,
        Sound::Incoming,
        Sound::Dodge,
        Sound::CannonCharge,
        Sound::Cannon,
        Sound::Missile,
        Sound::Plasma,
        Sound::Gun,
        Sound::Round,
        Sound::SpinUp,
        Sound::Shell,
        Sound::Ray,
        Sound::Sear,
        Sound::Vent,
        Sound::Armor,
        Sound::Blast,
        Sound::BigBlast,
        Sound::PlasmaBlast,
        Sound::Stagger,
        Sound::Destroyed,
        Sound::PowerUp,
    ] {
        assert!(counts[sound as usize] > 0, "{sound:?}");
    }
}

#[test]
fn the_engines_follow_a_charge_and_a_launch() {
    let mut world = World::new(Arena::flat(1_000), Tuning::default(), 1);
    let director = Director::new(0);
    let (mut charge, mut launched) = (0.0, false);
    for tick in 0..120 {
        let buttons = if tick < 70 { Buttons::AFTERBURNER } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }]);
        let engine = director.levels(&world, &EARS).engines[0].0;
        if tick < 60 {
            assert!(engine.charge >= charge && engine.after == 0.0, "tick {tick}");
            charge = engine.charge;
        }
        launched |= engine.after > 0.9 && engine.charge == 0.0;
    }
    assert!(charge > 0.9 && launched, "{charge} {launched}");
}

/// A ship under way is heard all the time, so it has to stay well under the fight.
#[test]
fn a_ship_under_way_is_felt_and_stays_under_the_fight() {
    let heard = |ship: ShipLevel| {
        let mut mixer = ready();
        mixer.set(Levels { ship, ..Levels::default() });
        run(&mut mixer, 1.5);
        loudness(&run(&mut mixer, 3.0))
    };
    let (still, under_way) = (heard(ShipLevel::default()), heard(ShipLevel { drive: 1.0, track: 0.0 }));
    let riding = heard(ShipLevel { drive: 1.0, track: 1.0 });
    assert_eq!(still, 0.0);
    assert!(under_way > 0.008 && riding > under_way * 1.2, "{under_way} {riding}");
    let mut mixer = ready();
    mixer.set(with_engine(EngineLevel { idle: 1.0, burn: 1.0, ..Default::default() }));
    run(&mut mixer, 1.0);
    let boost = loudness(&run(&mut mixer, 3.0));
    assert!(riding < boost * 0.8, "{riding} against {boost}");
}

#[test]
fn a_track_is_heard_from_on_it_and_not_from_far_off() {
    let track = |place: Place, x: i32, y: i32| {
        let mut world = World::new(place.arena(), Tuning::default(), 2);
        world.mechs[0].position = mech_sim::Vec3Fp::ints(x, y, 0);
        Director::new(0).levels(&world, &EARS).ship
    };
    assert_eq!(track(Place::Headlong, 170, 0), ShipLevel { drive: 1.0, track: 1.0 });
    let beside = track(Place::Headlong, 200, 0).track;
    assert!(beside > 0.3 && beside < 0.9, "{beside}");
    assert_eq!(track(Place::Headlong, 0, 0).track, 0.0);
    assert_eq!(track(Place::Headlong, 170, 60).track, 0.0);
    assert_eq!(track(Place::Colony, 170, 0), ShipLevel::default());
}

#[test]
fn a_beam_cannon_hums_louder_until_it_roars_and_then_stops() {
    let mut loadout = Loadout::default();
    loadout.set(Slot::RightHand, "solstice").unwrap();
    let mut world = World::with_loadouts(Arena::flat(1_000), Tuning::default(), &[loadout]);
    let director = Director::new(0);
    let (mut charge, mut burnt) = (0.0, 0);
    for _ in 0..5 * TICKS_PER_SECOND {
        world.step(&[Input { buttons: Buttons::RIGHT_HAND, ..Input::default() }]);
        let ray = director.levels(&world, &EARS).rays[0];
        if burnt == 0 && ray.burn == 0.0 {
            assert!(ray.charge >= charge);
            charge = ray.charge;
        }
        burnt += u32::from(ray.burn > 0.0);
    }
    assert!(charge > 0.9 && (100..150).contains(&burnt), "{charge} {burnt}");

    let ray = |charge, burn| Levels { rays: [RayLevel { charge, burn }, RayLevel::default()], ..Levels::default() };
    let mut mixer = ready();
    mixer.set(ray(0.3, 0.0));
    run(&mut mixer, 0.3);
    let hum = loudness(&run(&mut mixer, 0.4));
    mixer.set(ray(0.0, 1.0));
    run(&mut mixer, 0.1);
    let roar = loudness(&run(&mut mixer, 0.5));
    mixer.set(Levels::default());
    run(&mut mixer, 1.5);
    let after = loudness(&run(&mut mixer, 0.3));
    assert!(hum > 0.01 && roar > 2.0 * hum && after < 0.002, "{hum} {roar} {after}");
}

#[test]
fn a_hole_and_a_vent_are_heard_from_their_side_before_they_let_go() {
    let ears = |x: f32, z: f32| Ears { at: [x, 20.0, z], right: [1.0, 0.0, 0.0], up: [0.0, 1.0, 0.0], back: [0.0, 0.0, 1.0] };
    for (place, reach) in [(Place::Drum, 900.0), (Place::Shipfall, 340.0)] {
        let mut arena = place.arena();
        arena.vents.truncate(1);
        let mut world = World::new(arena, Tuning::default(), 1);
        let at = world.arena.breach.map_or_else(|| world.arena.vents[0].at, |breach| breach.at);
        world.mechs[0].position.x = at.x - Fp::from_num(100);
        world.mechs[0].position.z = at.z;
        let director = Director::new(0);
        let here = ears(at.x.to_num::<f32>() - 100.0, at.z.to_num());
        let mut loudest = [0.0_f32; 2];
        for tick in 0..1_400 {
            world.tick = tick;
            let (level, offset) = director.levels(&world, &here).roar;
            assert!((0.0..=1.0).contains(&level));
            if level > 0.0 {
                assert!(offset[0] > 90.0, "it is on the right");
            }
            loudest[usize::from(level > 0.4)] = level.max(loudest[usize::from(level > 0.4)]);
        }
        let expected = 1.0 - 100.0 / reach;
        assert!((loudest[1] - expected).abs() < 0.01 && loudest[0] > 0.15, "{place:?}: {loudest:?}");
    }
    let blowing = |level: f32| {
        let mut mixer = ready();
        mixer.set(Levels { roar: (level, [100.0, 0.0, 0.0]), ..Levels::default() });
        run(&mut mixer, 0.6);
        run(&mut mixer, 1.0)
    };
    let (soft, full) = (blowing(0.25), blowing(1.0));
    println!("soft {:.4}, full {:.4}, peak {:.3}", loudness(&soft), loudness(&full), peak(&full));
    assert!(loudness(&full) > 3.0 * loudness(&soft) && loudness(&soft) > 0.001);
    assert!(peak(&full) <= 1.0);
    let side = |samples: &[[f32; 2]], ear: usize| samples.iter().map(|sample| sample[ear].powi(2)).sum::<f32>();
    assert!(side(&full, 1) > 1.3 * side(&full, 0));
}

#[test]
fn a_battle_is_heard_from_light_mechs_too_and_has_the_nearest_engines() {
    let side = [Loadout::default(); 3];
    let mut world = World::for_battle(Arena::colony(), Tuning::default(), [&side, &side], 15);
    let mut bots: Vec<_> = (0..6).map(|index| Bot::new(900 + index as u32, world.mechs[index].aim_yaw)).collect();
    let mut director = Director::new(0);
    let mut from_light = [0; Sound::ALL.len()];
    for _ in 0..40 * TICKS_PER_SECOND {
        let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
        world.step(&inputs);
        for event in &world.events {
            let plays = director.hear(&world, event, &EARS);
            if !world.is_mech(event.mech) {
                plays.iter().for_each(|play| from_light[play.sound as usize] += 1);
            }
        }
        director.pass(&world, &EARS, 1.0 / TICKS_PER_SECOND as f32);
        let engines = director.levels(&world, &EARS).engines;
        let far = engines[1..].iter().map(|(_, offset)| offset.expect("five others").iter().map(|part| part * part).sum::<f32>());
        assert!(far.is_sorted());
    }
    for sound in [Sound::CannonCharge, Sound::Cannon, Sound::Missile, Sound::Armor, Sound::BigBlast] {
        assert!(from_light[sound as usize] > 0, "{sound:?}");
    }
}

/// The bell comes well before the metal does, and both only once for each pour.
#[test]
fn the_forge_rings_a_bell_before_it_pours() {
    let mut world = World::new(mech_sim::Place::Forge.arena(), Tuning::default(), 1);
    let mut director = Director::new(0);
    let mut heard = Vec::new();
    for tick in 0..1_600 {
        world.step(&[Input::default()]);
        let plays = director.pass(&world, &EARS, 1.0 / TICKS_PER_SECOND as f32);
        heard.extend(plays.iter().filter(|play| matches!(play.sound, Sound::Bell | Sound::Pour)).map(|play| (play.sound, tick)));
    }
    let [(Sound::Bell, bell), (Sound::Pour, pour)] = heard[..] else { panic!("{heard:?}") };
    assert!(pour - bell >= 2 * TICKS_PER_SECOND, "{bell} {pour}");
}
