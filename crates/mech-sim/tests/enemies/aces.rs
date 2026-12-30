//! Named rivals: that each of them fights in their own way, can be beaten in each of their mechs and on every
//! level, and gets away and comes back when they are.
#![allow(clippy::float_arithmetic)]

use crate::common::forms;
use mech_sim::{
    Ace, Bot, Buttons, EventKind, Fp, Input, Level, Loadout, MissionKind, Outcome, Pilot, Place, Slot, Tuning, Vec3Fp, World,
    fp_int,
};
use std::f64::consts::{PI, TAU};

/// What a fight against somebody looks like, all in all.
#[derive(Default, Clone, Copy, Debug)]
struct Look {
    seconds: f64,
    /// How often the player beat the ace, and the other way round.
    won: f64,
    lost: f64,
    /// Seconds that the ace was in the fight, and the sums over them of how far away and how high up they were.
    there: f64,
    away: f64,
    high: f64,
    /// Radians that the ace went round the player, one way or the other, and the same with the ways set against
    /// each other, ten seconds at a time.
    round: f64,
    round_one_way: f64,
    burns: f64,
    /// Seconds that nothing stood between the two, and seconds that the ace stood on the ground.
    seen: f64,
    down: f64,
    /// And seconds that the ace was nearer the middle of the arena than the player.
    inside: f64,
}

impl Look {
    fn and(self, other: Self) -> Self {
        Self {
            seconds: self.seconds + other.seconds,
            won: self.won + other.won,
            lost: self.lost + other.lost,
            there: self.there + other.there,
            away: self.away + other.away,
            high: self.high + other.high,
            round: self.round + other.round,
            round_one_way: self.round_one_way + other.round_one_way,
            burns: self.burns + other.burns,
            seen: self.seen + other.seen,
            down: self.down + other.down,
            inside: self.inside + other.inside,
        }
    }

    fn share_won(&self) -> f64 {
        self.won / (self.won + self.lost).max(1.0)
    }

    /// Metres between the two.
    fn distance(&self) -> f64 {
        self.away / self.there
    }

    /// How much of the way round the player was all one way.
    fn circles(&self) -> f64 {
        self.round_one_way / self.round
    }

    /// How much of the time the player could see them, and how high up they were.
    fn in_sight(&self) -> f64 {
        self.seen / self.there
    }

    fn height(&self) -> f64 {
        self.high / self.there
    }

    fn grounded(&self) -> f64 {
        self.down / self.there
    }

    fn between(&self) -> f64 {
        self.inside / self.there
    }

    /// Launches a minute.
    fn charges(&self) -> f64 {
        self.burns * 60.0 / self.seconds
    }
}

/// Somebody who plays about as well as a person who forgets one of the weapons, against a bot in this mech, or
/// against this ace, who stays in this one however often they are beaten.
fn fight(ace: Option<Ace>, made: Loadout, level: Level, place: Place, seed: u32, seconds: u32) -> Look {
    watch(ace, made, level, place, seed, seconds, |_| {})
}

/// The same, with a look at every tick of it.
fn watch(
    ace: Option<Ace>,
    made: Loadout,
    level: Level,
    place: Place,
    seed: u32,
    seconds: u32,
    mut each: impl FnMut(&World),
) -> Look {
    let mut world = World::with_loadouts(place.arena(), tuning(), &[Loadout::default(), made]);
    if let Some(ace) = ace {
        world.cast(1, ace, &[made], 0);
    }
    world.set_level(1, level);
    let mut bots = [Bot::new(seed, world.mechs[0].aim_yaw), Bot::new(seed + 77, world.mechs[1].aim_yaw)];
    let mut look = Look { seconds: f64::from(seconds), ..Look::default() };
    // Where the ace was seen last, and how far round they went one way in these ten seconds.
    let (mut seen, mut turn) = (None, 0.0);
    for tick in 0..seconds * 60 {
        let mut inputs = [0, 1].map(|index| bots[index].think(&world, index));
        inputs[0].buttons = inputs[0].buttons.without(Buttons::LEFT_HAND);
        world.step(&inputs);
        each(&world);
        for event in world.events.iter().filter(|event| event.mech == 1) {
            look.burns += f64::from(u8::from(matches!(event.kind, EventKind::Afterburner { .. })));
        }
        let [me, other] = [&world.mechs[0], &world.mechs[1]];
        if !(me.alive() && other.alive()) {
            seen = None;
            continue;
        }
        let gap = other.position - me.position;
        let (x, z) = (gap.x.to_num::<f64>(), gap.z.to_num::<f64>());
        look.there += 1.0 / 60.0;
        look.away += gap.length().to_num::<f64>() / 60.0;
        let hidden = world.solids().any(|solid| solid.first_touch(me.middle(), gap).is_some());
        look.seen += f64::from(u8::from(!hidden)) / 60.0;
        look.down += f64::from(u8::from(other.grounded)) / 60.0;
        let [mine, theirs] = [me, other].map(|mech| mech.position.flat().length());
        look.inside += f64::from(u8::from(theirs < mine)) / 60.0;
        look.high += other.position.y.to_num::<f64>() / 60.0;
        // By the quarter of a second, or a dodge would count as going round.
        if tick % 15 == 0 {
            let now = z.atan2(x);
            if let Some(last) = seen.replace(now) {
                let turned: f64 = now - last;
                let turned = (turned + PI).rem_euclid(TAU) - PI;
                look.round += turned.abs();
                turn += turned;
            }
        }
        if tick % 600 == 0 {
            look.round_one_way += std::mem::take(&mut turn).abs();
        }
    }
    (look.won, look.lost) = (f64::from(world.mechs[0].kills), f64::from(world.mechs[1].kills));
    look
}

fn fights(ace: Option<Ace>, made: Loadout, level: Level, count: u32, seconds: u32) -> Look {
    std::thread::scope(|scope| {
        let running: Vec<_> =
            (0..count).map(|seed| scope.spawn(move || fight(ace, made, level, Place::Colony, seed * 13 + 1, seconds))).collect();
        running.into_iter().map(|one| one.join().unwrap()).fold(Look::default(), Look::and)
    })
}

/// Only what they are doing and not whose, so that a table isn't needed to see that they differ.
#[test]
fn each_ace_fights_in_a_way_of_their_own() {
    // With half as many, one lucky fight more or less is enough to blur who is who.
    let of = |ace: Option<Ace>, made: Loadout| fights(ace, made, Level::Normal, 24, 90);
    let bot = of(None, Loadout::default());
    let all = Ace::ALL.map(|ace| of(Some(ace), Loadout::default()));
    let [marrow, odile, hush, _, merrin, patience, volans, penitent, verdict, vigil, cinder, _] = all;
    let told = format!(
        "bot {bot:?}\nmarrow {marrow:?}\nodile {odile:?}\nhush {hush:?}\nmerrin {merrin:?}\npatience {patience:?}\nvolans {volans:?}\npenitent {penitent:?}\nverdict {verdict:?}\nvigil {vigil:?}\ncinder {cinder:?}"
    );
    // Made of the same parts, so that it is all in how they fight.
    assert!(marrow.charges() > bot.charges() * 1.6 && marrow.charges() > odile.charges() * 2.0, "{told}");
    assert!(marrow.distance() < bot.distance() && bot.distance() * 1.2 < odile.distance(), "{told}");
    assert!(odile.circles() > bot.circles() * 1.2 && odile.circles() > marrow.circles() * 1.2, "{told}");
    assert!(hush.in_sight() < bot.in_sight() * 0.92, "{told}");
    assert!(merrin.height() > bot.height() * 1.5 && merrin.height() > 60.0, "{told}");
    // They walk up to whoever it is, over the ground.
    assert!(patience.charges() == 0.0 && patience.height() < bot.height() * 0.85, "{told}");
    assert!(patience.distance() < bot.distance() * 0.9, "{told}");
    // Whoever it is has their back to the edge.
    assert!(volans.between() > 0.72 && bot.between() < 0.6 && volans.grounded() > bot.grounded() * 1.08, "{told}");
    // Straight at them, on its feet unless they are up in the air.
    assert!(penitent.distance() < bot.distance() && penitent.grounded() > bot.grounded() * 1.1, "{told}");
    // On its feet as well, but a long way off, and never in a hurry.
    assert!(verdict.distance() > penitent.distance() * 1.1 && verdict.grounded() > bot.grounded() * 1.1, "{told}");
    assert!(verdict.charges() == 0.0, "{told}");
    // On the ground for all of it, and never in a hurry. That it only ever comes on has a test of its own.
    assert!(vigil.grounded() > bot.grounded() * 1.1 && vigil.charges() == 0.0, "{told}");
    // Right at whoever it is.
    assert!(cinder.distance() < bot.distance() * 0.93, "{told}");
}

/// A duel in which the player does this and nothing else, and what the ace's side fired at which tick.
fn against(ace: Ace, level: Level, seconds: u32, does: impl Fn(u32) -> Input) -> (World, Vec<u32>) {
    let mut world = World::new(Place::Colony.arena(), Tuning::default(), 2);
    world.cast(1, ace, &[Loadout::default()], 0);
    world.set_level(1, level);
    let mut bot = Bot::new(3, 0x8000);
    let mut shots = Vec::new();
    for tick in 0..seconds * 60 {
        let input = bot.think(&world, 1);
        world.step(&[does(tick), input]);
        if world.events.iter().any(|event| event.mech == 1 && matches!(event.kind, EventKind::Launched { .. })) {
            shots.push(tick);
        }
    }
    (world, shots)
}

#[test]
fn old_patience_never_shoots_first() {
    let (_, shots) = against(Ace::Patience, Level::Hard, 11, |_| Input::default());
    assert!(shots.is_empty(), "{shots:?}");
    let shoot = |_| Input { buttons: Buttons::RIGHT_HAND, ..Input::default() };
    let (world, shots) = against(Ace::Patience, Level::Hard, 11, shoot);
    assert!(!shots.is_empty(), "{:?}", world.mechs[1].position);
}

#[test]
fn old_patience_winds_the_coil_and_waits_with_it() {
    let last = *forms(Ace::Patience).last().unwrap();
    let meets = |shoots: bool| {
        let mut world = World::new(Place::Colony.arena(), Tuning::default(), 2);
        world.cast(1, Ace::Patience, &[last], 0);
        let mut bot = Bot::new(3, 0x8000);
        let (mut wound, mut fired) = (false, false);
        for tick in 0..14 * 60 {
            let buttons = if shoots && tick > 10 * 60 { Buttons::RIGHT_HAND } else { Buttons(0) };
            let input = bot.think(&world, 1);
            world.step(&[Input { buttons, ..Input::default() }, input]);
            wound |= tick < 10 * 60 && world.mechs[1].is_wound_up();
            fired |= world.events.iter().any(|event| event.mech == 1 && matches!(event.kind, EventKind::BeamFired));
        }
        (wound, fired)
    };
    assert_eq!([false, true].map(meets), [(true, false), (true, true)]);
}

#[test]
fn anneke_fires_when_the_other_one_has() {
    for (level, late) in [(Level::Easy, 64), (Level::Normal, 50), (Level::Hard, 40)] {
        let pressed = 420;
        let shoot = |tick| Input { buttons: if tick == pressed { Buttons::RIGHT_HAND } else { Buttons(0) }, ..Input::default() };
        let (_, shots) = against(Ace::Anneke, level, 9, shoot);
        let after = shots.iter().find(|tick| **tick >= pressed);
        assert!(after.is_some_and(|tick| (late..late + 20).contains(&(tick - pressed))), "{}: {shots:?}", level.name());
    }
}

#[test]
fn merrin_comes_down_when_the_tank_is_empty_and_holds_their_fire_there() {
    let mut landed = 0;
    let look = watch(Some(Ace::Merrin), Loadout::default(), Level::Normal, Place::Colony, 5, 90, |world| {
        landed += u32::from(world.mechs[1].grounded && world.mechs[1].alive());
    });
    assert!(landed > 300 && f64::from(landed) / 60.0 < look.there / 2.0, "{landed} {look:?}");
}

#[test]
fn verdict_braces_before_every_shot_and_fires_two_from_one_stance_once_half_of_it_is_gone() {
    // Shots in each of its stances, and the ticks at which it fired.
    let fires = |hurt: bool| {
        let tuning = Tuning { acts_on: Fp::ONE, ..Tuning::default() };
        let mut world = World::new(Place::Colony.arena(), tuning, 2);
        world.cast(1, Ace::Verdict, &forms(Ace::Verdict), 0);
        let mut bot = Bot::new(3, 0x8000);
        let (mut stances, mut shots) = (Vec::new(), Vec::new());
        for tick in 0..40 * 60 {
            let input = bot.think(&world, 1);
            world.mechs[0].armor = fp_int(2_000);
            if hurt && world.rival(1).unwrap().arrives == 0 {
                world.mechs[1].armor = world.tuning_of(1).armor_max / 3;
            }
            let was = world.mechs[1].steadied(&world.rig(1));
            world.step(&[Input::default(), input]);
            let is = world.mechs[1].steadied(&world.rig(1));
            if was == 0 && is > 0 {
                stances.push(0);
            }
            if world.events.iter().any(|event| event.mech == 1 && matches!(event.kind, EventKind::Pierced { .. })) {
                assert_eq!(was, 1, "it fires without its collar up at {tick}");
                *stances.last_mut().unwrap() += 1;
                shots.push(tick);
            }
        }
        (stances, shots)
    };
    let (stances, shots) = fires(false);
    assert!(shots.len() >= 4 && stances.iter().all(|shots| *shots <= 1), "{stances:?} {shots:?}");
    let (stances, shots) = fires(true);
    assert!(shots.len() >= 4 && stances.iter().filter(|shots| **shots == 2).count() >= 2, "{stances:?} {shots:?}");
}

#[test]
fn vigil_is_shut_but_for_its_shots_and_whoever_goes_round_it_finds_it_open() {
    let mut world = World::new(Place::Colony.arena(), Tuning::default(), 2);
    world.cast(1, Ace::Vigil, &forms(Ace::Vigil), 0);
    let mut bot = Bot::new(3, 0x8000);
    let (mut shut, mut apart, mut shots) = (0, 0, 0);
    for _ in 0..30 * 60 {
        let input = bot.think(&world, 1);
        world.mechs[0].armor = fp_int(2_000);
        let was = world.mechs[1].position;
        world.step(&[Input::default(), input]);
        let mech = &world.mechs[1];
        assert!(!(mech.guarding().is_some() && mech.is_apart()));
        (shut, apart) = (shut + u32::from(mech.guarding().is_some()), apart + u32::from(mech.is_apart()));
        let fires = |kind| matches!(kind, EventKind::Launched { weapon: mech_sim::Weapon::Shell, .. });
        if world.events.iter().any(|event| event.mech == 1 && fires(event.kind)) {
            assert!(mech.is_apart(), "through its own shield");
            shots += 1;
        }
        // Never back.
        let to_them = (world.mechs[0].position - was).flat().normalized();
        assert!((mech.position - was).flat().dot(to_them) > Fp::lit("-0.1"), "it steps back");
    }
    assert!(shots >= 4 && apart > shots * 40 && shut * 2 > apart * 3, "{shots} shots, {shut} shut, {apart} apart");
    // From ahead, and then from beside it.
    while world.mechs[1].guarding().is_none() {
        let input = bot.think(&world, 1);
        world.step(&[Input::default(), input]);
    }
    let ahead = mech_sim::mech::forward(world.mechs[1].aim_yaw).scaled(fp_int(20));
    let covered = |flat| world.has_a_shield_up(1, world.mechs[1].position + Vec3Fp::up(fp_int(9)).with_flat(flat));
    assert!(covered(ahead) && !covered(mech_sim::math::Vec2Fp::new(-ahead.z, ahead.x)));
}

#[test]
fn a_wall_is_no_way_out_once_verdict_has_made_up_its_mind() {
    let mut world = World::new(Place::Colony.arena(), Tuning::default(), 2);
    world.cast(1, Ace::Verdict, &forms(Ace::Verdict), 0);
    let mut bot = Bot::new(3, 0x8000);
    while world.mechs[1].beam.is_none() {
        let input = bot.think(&world, 1);
        world.step(&[Input::default(), input]);
        assert!(world.tick < 20 * 60, "it never aims");
    }
    let between = (world.mechs[0].position + world.mechs[1].position).scaled(Fp::ONE / 2);
    let half = Vec3Fp::ints(15, 0, 15);
    std::sync::Arc::make_mut(&mut world.arena)
        .solids
        .push(mech_sim::Solid { min: between - half, max: between + half + Vec3Fp::ints(0, 60, 0) });
    let whole = world.mechs[0].armor;
    for _ in 0..120 {
        let input = bot.think(&world, 1);
        world.step(&[Input::default(), input]);
    }
    assert!(world.mechs[0].armor < whole, "it changed its mind");
}

#[test]
fn every_ace_can_be_beaten_in_every_mech_and_wins_some() {
    for ace in Ace::ALL {
        for (index, made) in forms(ace).into_iter().enumerate() {
            let [easy, normal, hard] = Level::ALL.map(|level| fights(Some(ace), made, level, 12, 120));
            let shares = [easy, normal, hard].map(|look| look.share_won());
            let told = format!("{} {}: the player wins {shares:.2?}", ace.id(), index + 1);
            assert!(shares[0] > 0.4 && shares[1] > 0.27 && shares[2] > 0.15, "{told}");
            // Anneke is as good as whoever they fight.
            let copies = ace == Ace::Anneke;
            // Twelve fights can come out the wrong way round. Many more don't.
            let easier = |count: u32| {
                let [easy, hard] = [Level::Easy, Level::Hard].map(|level| fights(Some(ace), made, level, count, 120).share_won());
                easy > hard
            };
            assert!((copies || shares[0] > shares[2] || easier(60)) && shares[2] < 0.85, "{told}");
            assert!(normal.lost > 0.0, "{told}");
        }
    }
}

fn duel(ace: Ace, beaten: u32) -> World {
    let mut world = World::new(Place::Colony.arena(), Tuning::default(), 2);
    world.cast(1, ace, &forms(ace), beaten);
    world
}

/// Steps with nobody doing anything until something happens to the ace, and says what and after how long.
fn until(world: &mut World, wanted: impl Fn(&EventKind) -> bool) -> u32 {
    for tick in 1..2_000 {
        world.step(&[Input::default(); 2]);
        if world.events.iter().any(|event| event.mech == 1 && wanted(&event.kind)) {
            return tick;
        }
    }
    panic!("it never happened")
}

#[test]
fn an_ace_drops_in_gets_away_when_beaten_and_comes_back_in_another_mech() {
    let mut world = duel(Ace::Marrow, 0);
    let mechs = forms(Ace::Marrow);
    assert_eq!(world.mechs[1].loadout, mechs[0]);
    assert!(world.mechs[1].position.y > 100);
    let falls = until(&mut world, |event| matches!(event, EventKind::Landed { .. }));
    assert!((60..150).contains(&falls), "{falls}");
    assert_eq!(world.mechs[1].position.y, 0);
    assert_eq!(world.mechs[1].armor, world.tuning_of(1).armor_max, "landing doesn't hurt");

    for round in 1..=4 {
        world.mechs[1].armor = Fp::DELTA;
        world.mechs[0].armor = fp_int(2_000);
        // Something of the player's hits them.
        world.projectiles.clear();
        let at = world.mechs[1].position;
        world.mechs[0].position = at + Vec3Fp::ints(0, 0, 60);
        (world.mechs[0].aim_yaw, world.mechs[0].body_yaw) = (0, 0);
        let kills = world.mechs[0].kills;
        for _ in 0..240 {
            world.step(&[Input { buttons: Buttons::RIGHT_HAND, ..Input::default() }, Input::default()]);
            if !world.mechs[1].alive() {
                break;
            }
        }
        assert!(world.events.iter().any(|event| event.kind == EventKind::Withdrew { by: 0 }), "{:?}", world.events);
        assert_eq!((world.mechs[0].kills, world.rival(1).unwrap().beaten), (kills + 1, round));
        assert!(world.is_leaving(1));
        let mut seen = 0;
        while world.is_leaving(1) {
            world.step(&[Input::default(); 2]);
            seen += 1;
        }
        assert!(seen > 100 && world.mechs[1].position.y > 150, "{seen} {:?}", world.mechs[1].position);
        until(&mut world, |event| matches!(event, EventKind::Respawned));
        assert!(!world.is_leaving(1) && world.mechs[1].alive());
        assert_eq!(world.mechs[1].loadout, mechs[round as usize % mechs.len()]);
        assert_eq!(world.mechs[1].armor, world.tuning_of(1).armor_max);
    }
}

#[test]
fn an_ace_starts_in_the_mech_after_the_last_one_they_were_beaten_in() {
    let mechs = forms(Ace::Odile);
    for beaten in 0..7 {
        assert_eq!(duel(Ace::Odile, beaten).mechs[1].loadout, mechs[beaten as usize % mechs.len()]);
    }
}

#[test]
fn an_ace_holds_their_fire_until_they_have_arrived() {
    for ace in Ace::ALL {
        let mut world = duel(ace, 0);
        let mut bot = Bot::new(3, 0x8000);
        while world.rival(1).unwrap().arrives > 0 {
            let input = bot.think(&world, 1);
            world.step(&[Input::default(), input]);
            assert!(world.projectiles.is_empty() && world.beams.is_empty(), "{} fires, {:?} before", ace.id(), world.comes_in(1));
        }
        assert!(world.mechs[1].grounded || world.mechs[1].position.y < 60, "{}: {}", ace.id(), world.mechs[1].position.y);
    }
}

/// Everywhere that a duel can be fought, there and back several times.
#[test]
fn aces_fight_everywhere() {
    std::thread::scope(|scope| {
        for place in Place::ALL {
            for ace in Ace::ALL {
                scope.spawn(move || {
                    let mut world = World::new(place.arena(), Tuning::default(), 2);
                    world.cast(1, ace, &forms(ace), 0);
                    let mut bots = [0, 1].map(|index| Bot::new(index as u32 + 5, world.mechs[index].aim_yaw));
                    for _ in 0..180 * 60 {
                        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
                        world.step(&inputs);
                    }
                    let kills = [0, 1].map(|index| world.mechs[index].kills);
                    assert!(kills[0] + kills[1] > 0, "{} at {}: nothing came of it", ace.id(), place.name());
                    assert!(world.rival(1).unwrap().beaten >= u32::from(kills[0]));
                });
            }
        }
    });
}

#[test]
fn a_duel_with_an_ace_plays_the_same_twice_and_reaches_the_known_checksum() {
    let play = |ace: Ace, beaten: u32| {
        let mut world = duel(ace, beaten);
        let mut bots = [Bot::new(1, 0), Bot::new(2, 0x8000)];
        for _ in 0..3_600 {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
        }
        format!("{:016x}", world.checksum())
    };
    assert_eq!(play(Ace::Marrow, 0), play(Ace::Marrow, 0));
    assert_ne!(duel(Ace::Marrow, 0).checksum(), duel(Ace::Marrow, 3).checksum(), "how often counts");
    // On every machine. A new number is fine once it is known why it moved.
    let known = [
        "8a11b92aa3185d02",
        "3720dd5f34238a9c",
        "4e565f485d1bf572",
        "99a3bf9ea40708fb",
        "c247add4de78ba09",
        "2a8b0a09a1f66e21",
        "bcef0238b968d539",
        "d813d5f3f44d3d27",
        "808d29289b21c955",
        "f4e1dbe33df858e6",
        "c8db8a96dc064024",
        "bc9f2794d64c1cc9",
    ];
    assert_eq!(Ace::ALL.map(|ace| play(ace, 0)), known);
}

/// `cargo test --release -p mech-sim --test enemies aces:: -- --ignored --nocapture`, with ONLY=marrow for one, and
/// PLAIN=1 to see what the bot would make of the same mechs.
#[test]
#[ignore = "prints how a player fares against each ace in each mech, to tune by"]
fn aces_table() {
    println!(
        "            level   player wins   a minute: beats, is beaten   metres away   high   one way round   charges   in sight   on the ground"
    );
    let only = std::env::var("ONLY").unwrap_or_default();
    let count = std::env::var("COUNT").map_or(16, |count| count.parse().unwrap());
    let standard = [("the bot".to_string(), None, Loadout::default())];
    let aces = Ace::ALL.into_iter().filter(|ace| only.is_empty() || only == ace.id()).flat_map(|ace| {
        let forms = forms(ace).into_iter().enumerate();
        forms.flat_map(move |(index, made)| {
            let name = format!("{} {}", ace.id(), index + 1);
            let plain = std::env::var("PLAIN").is_ok().then(|| ("  as a bot".into(), None, made));
            std::iter::once((name, Some(ace), made)).chain(plain)
        })
    });
    for (name, ace, made) in standard.into_iter().chain(aces) {
        for level in Level::ALL {
            let look = fights(ace, made, level, count, 180);
            let minutes = look.seconds / 60.0;
            println!(
                "{name:11} {:7} {:5.0}% {:16.2} {:5.2} {:20.0} {:7.0} {:9.0}% {:13.1} {:9.0}% {:14.0}%",
                level.name(),
                look.share_won() * 100.0,
                look.won / minutes,
                look.lost / minutes,
                look.distance(),
                look.height(),
                100.0 * look.circles(),
                look.charges(),
                100.0 * look.in_sight(),
                100.0 * look.grounded(),
            );
        }
    }
}

/// The same for what the damage of each side comes from.
#[test]
#[ignore = "prints which weapons do the damage, to tune by"]
fn damage_table() {
    let only = std::env::var("ONLY").unwrap_or_default();
    for ace in Ace::ALL.into_iter().filter(|ace| only.is_empty() || only == ace.id()) {
        for (index, made) in forms(ace).into_iter().enumerate() {
            let mut dealt = [const { std::collections::BTreeMap::<String, f64>::new() }; 2];
            for seed in 0..6 {
                watch(Some(ace), made, Level::Normal, Place::Colony, seed * 13 + 1, 180, |world| {
                    for event in &world.events {
                        let (by, what, damage) = match event.kind {
                            EventKind::Hit { weapon, damage, by, .. } => (by, format!("{weapon:?}"), damage),
                            EventKind::Blasted { damage, by } => (by, "blast".into(), damage),
                            _ => continue,
                        };
                        *dealt[by].entry(what).or_default() += damage.to_num::<f64>() / 18.0;
                    }
                });
            }
            println!("{} {}: dealt a minute {:.0?}, taken {:.0?}", ace.id(), index + 1, dealt[1], dealt[0]);
        }
    }
}

/// Bots on both sides, for so long, with an ace who is to come on the other side.
fn battle(ace: Ace, seconds: u32, mut each: impl FnMut(&World)) -> World {
    let standard = [Loadout::default(); 3];
    let mut world = World::for_battle(Place::Colony.arena(), Tuning::default(), [&standard, &standard], 15);
    world.expect(4..5, ace, &forms(ace), 1, 20 * 60);
    let mut bots: Vec<_> = (0..6).map(|index| Bot::new(index as u32 + 9, world.mechs[index].aim_yaw)).collect();
    for _ in 0..seconds * 60 {
        let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
        world.step(&inputs);
        each(&world);
    }
    world
}

#[test]
fn an_ace_turns_up_once_in_a_battle_and_somebody_else_has_the_mech_before_and_after() {
    let story = |ace: Ace| {
        let mut story = vec!["nobody"];
        let mut last = 0;
        battle(ace, 300, |world| {
            let now = match (world.rival(4), world.is_leaving(4)) {
                (None, _) if world.mechs[4].alive() => "nobody",
                (Some(rival), false) if world.mechs[4].alive() => {
                    assert!(world.tick >= 20 * 60 && rival.ace == ace);
                    assert_eq!(world.mechs[4].loadout, forms(ace)[1]);
                    "them"
                }
                (Some(_), true) => "leaving",
                _ => return,
            };
            if now == "nobody" {
                assert_eq!(world.mechs[4].loadout, Loadout::default());
            }
            if story.last() != Some(&now) {
                story.push(now);
                last = world.tick;
            }
        });
        let whole = ["nobody", "them", "leaving", "nobody"];
        assert!(story.len() > 1 && whole.starts_with(&story), "{}: {story:?} at {last}", ace.id());
    };
    std::thread::scope(|scope| {
        for ace in Ace::ALL {
            scope.spawn(move || story(ace));
        }
    });
}

/// `cargo test --release -p mech-sim --test enemies aces::battle_table -- --ignored --nocapture`, with ONLY, COUNT and SET.
#[test]
#[ignore = "prints how a player does in battles with each ace in them, and with none"]
fn battle_table() {
    let only = std::env::var("ONLY").unwrap_or_default();
    let count: u32 = std::env::var("COUNT").map_or(60, |count| count.parse().unwrap());
    // Whether it was won, how long it took, and how often the player was destroyed, by the ace and by anybody.
    let play = |ace: Option<Ace>, seed: u32| {
        let side = [Loadout::default(); 3];
        let mut world = World::for_battle(Place::Colony.arena(), tuning(), [&side, &side], 15);
        if let Some(ace) = ace {
            world.expect(4..6, ace, &brings(ace), seed, 30 * 60);
        }
        (1..6).for_each(|mech| world.set_rewards(mech, Level::Normal));
        let mut bots: Vec<_> = (0..6).map(|index| Bot::new(seed * 100 + index as u32, world.mechs[index].aim_yaw)).collect();
        let (mut by_them, mut by_all) = (0, 0);
        while world.battle.as_ref().unwrap().winner.is_none() && world.tick < 60 * 600 {
            let mut inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
            inputs[0].buttons = inputs[0].buttons.without(Buttons::LEFT_HAND);
            world.step(&inputs);
            for event in world.events.iter().filter(|event| event.mech == 0) {
                if let EventKind::Destroyed { by } = event.kind {
                    by_all += 1;
                    by_them += u32::from(world.rival(by).is_some());
                }
            }
        }
        (world.battle.unwrap().winner == Some(0), f64::from(world.tick) / 3600.0, by_them, by_all)
    };
    for ace in [None].into_iter().chain(Ace::ALL.map(Some)) {
        let id = ace.map_or("nobody", Ace::id);
        if !id.contains(&only) {
            continue;
        }
        let ends: Vec<_> = std::thread::scope(|scope| {
            let part = |part: u32| {
                scope.spawn(move || (0..count).filter(|seed| seed % 4 == part).map(|seed| play(ace, seed)).collect::<Vec<_>>())
            };
            let running: Vec<_> = (0..4).map(part).collect();
            running.into_iter().flat_map(|one| one.join().unwrap()).collect()
        });
        let minutes: f64 = ends.iter().map(|end| end.1).sum();
        let lost = |of: fn(&(bool, f64, u32, u32)) -> u32| f64::from(ends.iter().map(of).sum::<u32>()) / minutes;
        println!(
            "{id}: won {} of {count}, the player destroyed {:.2} times a minute, {:.2} of it by them, {:.1} minutes each",
            ends.iter().filter(|end| end.0).count(),
            lost(|end| end.3),
            lost(|end| end.2),
            minutes / f64::from(count),
        );
    }
}

/// What an ace may come in for a table: with LAST=1 only the last of their mechs, which is the hardest.
fn brings(ace: Ace) -> Vec<Loadout> {
    let mut all = forms(ace);
    if std::env::var("LAST").is_ok() {
        all.drain(..all.len() - 1);
    }
    all
}

/// Numbers to try in a table, as in `SET=nerve_on=1`. Whoever plays has that one switched on.
fn tuning() -> Tuning {
    let mut tuning = Tuning::default();
    for pair in std::env::var("SET").unwrap_or_default().split(',').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').expect("NAME=VALUE");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// How many of so many tries at a mission a simple pilot wins, against an ace or whoever else is there.
fn missions_won(kind: MissionKind, ace: Option<Ace>, tries: u32) -> usize {
    let won = |seed: u32| {
        let mut world = World::for_mission(kind, tuning(), Loadout::default(), Loadout::default());
        if let Some(ace) = ace {
            world.expect(1..2, ace, &brings(ace), seed, 0);
        }
        world.set_rewards(1, Level::Normal);
        if let Some(level) = std::env::var("LEVEL").ok().and_then(|name| Level::named(&name)) {
            world.set_level(1, level);
        }
        world.mechs[0].position.x += fp_int((seed % 9) as i32 * 11 - 44);
        let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
        while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 5 {
            let inputs = [pilot.think(&world), rival.think(&world, 1)];
            world.step(&inputs);
        }
        world.mission.unwrap().outcome == Some(Outcome::Won)
    };
    std::thread::scope(|scope| {
        let running: Vec<_> =
            (0..4).map(|part| scope.spawn(move || (0..tries).filter(|seed| seed % 4 == part && won(*seed)).count())).collect();
        running.into_iter().map(|one| one.join().unwrap()).sum()
    })
}

/// `cargo test --release -p mech-sim --test enemies aces::mission_table -- --ignored --nocapture`
#[test]
#[ignore = "prints how a mission goes with each ace in it"]
fn mission_table() {
    let only = std::env::var("ONLY").unwrap_or_default();
    for kind in MissionKind::ALL {
        println!("{} with nobody known: {} of 128", kind.name(), missions_won(kind, None, 128));
        for ace in Ace::ALL.into_iter().filter(|ace| ace.id().contains(&only)) {
            println!("{} with {}: {} of 128", kind.name(), ace.id(), missions_won(kind, Some(ace), 128));
        }
    }
}

/// One of the ready-made mechs.
fn ready_made(name: &str) -> Loadout {
    let mut made = Loadout::default();
    for (slot, part) in [
        (Slot::Head, "head"),
        (Slot::Torso, "torso"),
        (Slot::Arms, "arms"),
        (Slot::Legs, "legs"),
        (Slot::Engines, "engines"),
        (Slot::RightHand, "gun"),
    ] {
        made.set(slot, &format!("{name}_{part}")).unwrap_or_else(|why| panic!("{name}_{part}: {why:?}"));
    }
    made.set(Slot::Shoulders, mech_sim::parts::BARE).unwrap();
    made
}

/// One go at a mission by the simple pilot, as the game has it: with its own rival, near misses and grabs on.
fn go_at(kind: MissionKind, level: Level, seed: u32) -> World {
    let on = Tuning { nerve_on: Fp::ONE, grab_on: Fp::ONE, topple_on: Fp::ONE, joust_on: Fp::ONE, ..tuning() };
    let mech = std::env::var("MECH").map_or(Loadout::default(), |name| ready_made(&name));
    let mut world = World::for_mission(kind, on, mech, Loadout::default());
    let ace = kind.ace();
    world.set_rewards(1, Level::Normal);
    world.set_mission_level(level);
    world.set_level(1, if kind.is_a_duel() { level } else { ace.in_a_mission(level) });
    if kind.brings_a_friend() {
        world.set_level(1, level.next());
        (2..world.mechs.len()).for_each(|heavy| world.set_level(heavy, level));
    }
    if kind.is_a_duel() {
        world.cast(1, ace, &brings(ace)[..1], 0);
    } else {
        world.expect(1..2, ace, &brings(ace), kind.form().unwrap_or(seed % 3), 0);
    }
    world.mechs[0].position.x += fp_int((seed % 9) as i32 * 11 - 44);
    let eager = if kind == MissionKind::Breakaway { 100 } else { 0 };
    let mut pilot = Pilot::new(seed);
    let bots = 1..world.mechs.len() as u32;
    let mut bots: Vec<Bot> = bots.map(|mech| Bot::new(seed + 50 * mech, 0x8000).with_blade(eager)).collect();
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 5 {
        let mut inputs = vec![pilot.think(&world)];
        inputs.extend(bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index + 1)));
        world.step(&inputs);
    }
    world
}

/// `cargo test --release -p mech-sim --test enemies aces::level_table -- --ignored --nocapture`, with `ONLY=landfall`, `COUNT=120`,
/// `LEVEL=normal`, `MECH=marlin` or `SET=gun_holds=0.6` in front.
#[test]
#[ignore = "prints how often a simple pilot wins each mission on each level"]
fn level_table() {
    let only = std::env::var("ONLY").unwrap_or_default();
    let count: u32 = std::env::var("COUNT").ok().and_then(|count| count.parse().ok()).unwrap_or(60);
    for kind in MissionKind::ALL.into_iter().filter(|kind| kind.name().contains(&only)) {
        let wanted = std::env::var("LEVEL").unwrap_or_default();
        for level in Level::ALL.into_iter().filter(|level| wanted.is_empty() || wanted == level.name()) {
            let part = |part: u32| (0..count).filter(move |seed| seed % 4 == part).map(move |seed| go_at(kind, level, seed));
            let runs: Vec<World> = std::thread::scope(|scope| {
                let all: Vec<_> = (0..4).map(|at| scope.spawn(move || part(at).collect::<Vec<_>>())).collect();
                all.into_iter().flat_map(|one| one.join().unwrap()).collect()
            });
            let missions: Vec<_> = runs.into_iter().map(|world| world.mission.unwrap()).collect();
            let mut won: Vec<u32> =
                missions.iter().filter(|run| run.outcome == Some(Outcome::Won)).map(|run| run.ended / 60).collect();
            won.sort_unstable();
            let mut lost_in = vec![0; kind.goals().len()];
            missions.iter().filter(|run| run.outcome != Some(Outcome::Won)).for_each(|run| lost_in[run.goal] += 1);
            let middle = won.get(won.len() / 2).copied().unwrap_or(0);
            println!(
                "{} on {}: won {} of {count}, {middle} s in the middle, lost in {lost_in:?}",
                kind.name(),
                level.name(),
                won.len()
            );
        }
    }
}

#[test]
fn an_easier_mission_hurts_less() {
    let lost = |kind: MissionKind, level: Level| {
        let mut world = World::for_mission(kind, Tuning::default(), Loadout::default(), Loadout::default());
        world.set_mission_level(level);
        let (whole, mut pilot) = (world.mechs[0].armor, Pilot::new(5));
        pilot.stubborn = true;
        let mut lost = Fp::ZERO;
        // Whole again after every hit, so that it goes the same way on every level.
        for _ in 0..60 * 25 {
            let inputs = [pilot.think(&world), Input::default()];
            world.step(&inputs);
            lost += whole - std::mem::replace(&mut world.mechs[0].armor, whole);
        }
        lost
    };
    let [easy, normal, hard] = Level::ALL.map(|level| lost(MissionKind::Landfall, level));
    assert!(easy > 100 && easy < normal && normal < hard, "{easy} {normal} {hard}");
}
