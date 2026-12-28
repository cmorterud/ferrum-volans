//! The duel in the burning ship, played headless.
#![allow(clippy::float_arithmetic)]

mod common;

use common::forms;
use mech_sim::{
    Ace, Bot, Buttons, ENTERS, EventKind, Fp, GROANS, HALLS, Input, KICKS, Level, Loadout, MissionKind, Outcome, Pilot, Slot,
    Strike, Tuning, Vec3Fp, World, candlemas, fp_int,
};

fn flashover() -> World {
    made_of(&[])
}

/// With the player in the default mech, but for these items.
fn made_of(items: &[(Slot, &str)]) -> World {
    let mut mech = Loadout::default();
    items.iter().for_each(|(slot, id)| mech.set(*slot, id).unwrap());
    let rival = forms(Ace::Marrow)[0];
    let mut world = World::for_mission(MissionKind::Flashover, tuning(), mech, rival);
    world.cast(1, Ace::Marrow, &[rival], 0);
    // As in `LEVEL=Easy`.
    let named = |level: &Level| std::env::var("LEVEL").is_ok_and(|name| name == format!("{level:?}"));
    world.set_level(1, Level::ALL.into_iter().find(named).unwrap_or(Level::Hard));
    world
}

fn left(world: &World, mech: usize) -> f32 {
    (world.mechs[mech].armor / world.rig(mech).body.armor_max).to_num()
}

/// The game's numbers, but for those named in `SET`, as in `SET="duel_rival=30 hall_time=60"`.
fn tuning() -> Tuning {
    let mut tuning = Tuning::default();
    for pair in std::env::var("SET").unwrap_or_default().split_whitespace() {
        let (name, value) = pair.split_once('=').expect("name=value");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// What happened in one go.
#[derive(Debug, Default)]
struct Run {
    won: bool,
    seconds: f32,
    /// The second that each goal was reached in, and how many halls went by themselves.
    goals: Vec<f32>,
    timeouts: usize,
    /// Cuts by the player and by the rival, blades that met, girders that hit the player and falls into the well.
    cuts: [usize; 2],
    clashes: usize,
    /// Strikes of each that the other one caught, and guards that each broke.
    blocked: [usize; 2],
    broke: [usize; 2],
    crushed: usize,
    burned: f32,
    lunges: [usize; 2],
    left: f32,
    /// Seconds that the player was against a wall, and the damage that the fire did by hall.
    walls: f32,
    fire: [f32; 4],
}

/// `MASHES=1` has the player only click.
fn play(mut world: World, seed: u32) -> Run {
    let mashes = std::env::var("MASHES").is_ok();
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    let mut run = Run::default();
    let max: f32 = world.rig(0).body.armor_max.to_num();
    while world.mission.as_ref().unwrap().outcome.is_none() {
        let mut inputs = [pilot.think(&world), rival.think(&world, 1)];
        if mashes {
            // The same steps, and one click after the other.
            let click = if world.tick % 8 < 4 { Buttons::RIGHT_HAND } else { Buttons::default() };
            inputs[0].buttons = inputs[0].buttons.without(Buttons::RIGHT_HAND.with(Buttons::SHOULDERS)).with(click);
        }
        let left = world.blaze().unwrap().left;
        world.step(&inputs);
        let now = world.tick as f32 / 60.0;
        let at = world.mechs[0].position;
        let near = HALLS.iter().any(|hall| (hall.to..hall.to + 14).contains(&at.z.to_num::<i32>())) && at.x.abs() > 45;
        run.walls += f32::from(u8::from(at.x.abs() > 166 || near)) / 60.0;
        for event in &world.events {
            match event.kind {
                EventKind::GoalReached { goal } => {
                    run.goals.push(now);
                    run.timeouts += usize::from(goal % 2 == 0 && left <= 1);
                }
                EventKind::Hit { by, .. } => run.cuts[by] += 1,
                EventKind::Clash { .. } => run.clashes += 1,
                EventKind::Blocked { by, .. } => run.blocked[by] += 1,
                EventKind::GuardBroken { by } => run.broke[by] += 1,
                EventKind::Crushed { .. } if event.mech == 0 => run.crushed += 1,
                EventKind::Burned { damage } if event.mech == 0 => {
                    run.burned += damage.to_num::<f32>() * 0.55;
                    run.fire[world.blaze().unwrap().hall] += damage.to_num::<f32>() * 0.55;
                }
                EventKind::BladeSwung { strike: Strike::Lunge } => run.lunges[event.mech] += 1,
                _ => {}
            }
        }
        assert!(world.tick < 60 * 60 * 6, "it never ends");
    }
    run.won = world.mission.as_ref().unwrap().outcome == Some(Outcome::Won);
    run.seconds = world.tick as f32 / 60.0;
    run.left = world.mechs[0].armor.to_num::<f32>() / max;
    run
}

/// The stand-in is no great player, so it doesn't win every time. Whatever somebody has built has to be able to.
/// Each comes with guns, shields or drones on its triggers, and those are the blade's here.
#[test]
fn a_ready_made_mech_wins_with_nothing_but_its_blade() {
    const TYPES: [&str; 7] = ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"];
    const HAS: [(Slot, &str); 6] = [
        (Slot::Head, "head"),
        (Slot::Torso, "torso"),
        (Slot::Arms, "arms"),
        (Slot::Legs, "legs"),
        (Slot::Engines, "engines"),
        (Slot::RightHand, "gun"),
    ];
    let try_out = |name: &str| {
        let items = HAS.map(|(slot, part)| (slot, format!("{name}_{part}")));
        let items = items.each_ref().map(|(slot, id)| (*slot, id.as_str()));
        let mut world = made_of(&items);
        let mut rival = Bot::new(5, 0x8000);
        let all = Buttons::RIGHT_HAND.with(Buttons::LEFT_HAND).with(Buttons::SHOULDERS);
        while world.mission.as_ref().unwrap().outcome.is_none() {
            // Held for a while, and let go.
            let buttons = if world.tick % 120 < 80 { all } else { Buttons::default() };
            let inputs = [Input { buttons, yaw: world.mechs[0].aim_yaw, ..Input::default() }, rival.think(&world, 1)];
            world.step(&inputs);
            let me = &world.mechs[0];
            assert!(world.projectiles.is_empty() && world.drones.is_empty(), "{name} fires at tick {}", world.tick);
            assert!(me.beam.is_none() && me.guarding().is_none(), "{name} has more than a blade at tick {}", world.tick);
        }
        (1..=12).filter(|seed| play(made_of(&items), *seed).won).count()
    };
    let won = std::thread::scope(|scope| TYPES.map(|name| scope.spawn(move || try_out(name))).map(|mech| mech.join().unwrap()));
    assert!(won.iter().all(|won| *won >= 5), "won {won:?} of 12 each");
}

#[test]
fn it_can_be_won_with_any_mech_and_lost() {
    let heavy = [(Slot::Torso, "rampart"), (Slot::Arms, "stonemason"), (Slot::Legs, "buttress"), (Slot::Engines, "thunderhead")];
    let light = [(Slot::Torso, "crucible"), (Slot::Legs, "heron"), (Slot::Engines, "dragonfly")];
    let won: Vec<usize> = std::thread::scope(|scope| {
        let all = [&[][..], &heavy, &light, &[(Slot::RightHand, "daybreaker")]]
            .map(|items| scope.spawn(move || (1..=24).filter(|seed| play(made_of(items), *seed).won).count()));
        all.map(|mech| mech.join().unwrap()).into()
    });
    assert!(won.iter().all(|won| *won >= 4) && won.iter().sum::<usize>() < 4 * 24 - 2, "won {won:?} of 24 each");
}

/// By how often the rival gets through: what the stand-in loses to is mostly the fire, which is as hot on all levels.
#[test]
fn an_easier_rival_is_easier() {
    let cuts = |level| {
        let one = |seed: u32| {
            let mut world = flashover();
            world.set_level(1, level);
            play(world, seed).cuts[1]
        };
        (1..=60).map(one).sum::<usize>()
    };
    let (easy, hard) = std::thread::scope(|scope| {
        let (easy, hard) = (scope.spawn(|| cuts(Level::Easy)), scope.spawn(|| cuts(Level::Hard)));
        (easy.join().unwrap(), hard.join().unwrap())
    });
    assert!(easy * 5 < hard * 4, "cut {easy} times on easy and {hard} on hard");
}

/// Everything that could be pressed is, and still there is nothing but the blade, which never goes out.
#[test]
fn there_is_nothing_but_the_blade() {
    let mut world = flashover();
    for tick in 0..60 * 20 {
        let on = tick % 3 == 0;
        let mine = if on { Buttons(u16::MAX).without(Buttons::AFTERBURNER) } else { Buttons::default() };
        world.step(&[Input { buttons: mine, ..Input::default() }, Input::default()]);
        assert!(world.projectiles.is_empty() && world.beams.is_empty() && world.drones.is_empty());
        assert!(
            world.mechs.iter().all(|mech| mech.blade.lit() || !mech.alive()),
            "put away after {tick} ticks: {:?}",
            world.events
        );
    }
}

/// Whoever stands there and looks at the other catches what comes, until it is too much. Then there is an opening, and
/// the blade is back after it.
#[test]
fn a_guard_holds_and_breaks_and_comes_back() {
    let mut world = flashover();
    let mut rival = Bot::new(3, 0x8000);
    let (mut caught, mut broke, mut back) = (0, 0, false);
    for _ in 0..60 * 40 {
        let way = (world.mechs[1].position - world.mechs[0].position).flat();
        let turn = (-way.x.to_num::<f64>()).atan2(-way.z.to_num::<f64>()) / std::f64::consts::TAU;
        let mine = Input { yaw: (turn.rem_euclid(1.0) * 65_536.0) as u16, ..Input::default() };
        let theirs = rival.think(&world, 1);
        world.step(&[mine, theirs]);
        for event in world.events.iter().filter(|event| event.mech == 0) {
            caught += usize::from(matches!(event.kind, EventKind::Blocked { .. }));
            broke += usize::from(matches!(event.kind, EventKind::GuardBroken { .. }));
        }
        back |= broke > 0 && !world.mechs[0].blade.broken() && world.guards(0, 1);
    }
    assert!(caught >= 3 && broke >= 1 && back, "caught {caught}, broken {broke}, back {back}");
}

/// The rival can't be cut to pieces in the first hall.
#[test]
fn every_hall_has_its_share_of_the_fight() {
    let mut world = flashover();
    let (mut pilot, mut rival) = (Pilot::new(7), Bot::new(57, 0x8000));
    // Nothing hurts the player, and everything hurts the rival.
    Tuning::param("duel_player").unwrap().set(&mut world.tuning, Fp::ONE);
    Tuning::param("duel_rival").unwrap().set(&mut world.tuning, fp_int(500));
    let mut halls = Vec::new();
    while world.mission.as_ref().unwrap().outcome.is_none() {
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        for event in &world.events {
            match event.kind {
                EventKind::GoalReached { goal } if goal % 2 == 0 => halls.push(left(&world, 1)),
                _ => {}
            }
        }
        // A little of the next hall's can be had on the way there.
        let least = if world.blaze().unwrap().going > 0 {
            [0.66, 0.41, 0.16][halls.len() - 1]
        } else {
            [0.749, 0.499, 0.249, 0.0][halls.len().min(3)]
        };
        assert!(left(&world, 1) >= least, "{} in hall {}", left(&world, 1), halls.len());
    }
    assert_eq!(halls.len(), 4);
    assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Won));
}

/// Nobody fights: each hall goes by itself, and whoever runs gets through to the last one, where time runs out.
#[test]
fn the_halls_go_by_themselves() {
    let mut world = flashover();
    let mut gates = Vec::new();
    while world.mission.as_ref().unwrap().outcome.is_none() {
        // Straight down the middle, whatever lies there.
        if world.blaze().unwrap().going > 0 {
            let z = world.mechs[0].position.z - fp_int(12);
            world.mechs[0].position = Vec3Fp::new(Fp::ZERO, Fp::ZERO, z);
        }
        (0..2).for_each(|mech| world.mechs[mech].armor = world.rig(mech).body.armor_max);
        world.step(&[Input::default(); 2]);
        gates.extend(world.events.iter().filter_map(|event| match event.kind {
            EventKind::HallGoes { hall } => Some(hall),
            _ => None,
        }));
        assert!(world.tick < 60 * 60 * 8, "it never ends");
    }
    assert_eq!(gates, [0, 1, 2]);
    assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Lost));
}

/// They stand behind the gate, come through the hole in it and are not to be touched before that.
#[test]
fn the_rival_comes_in_through_the_gate() {
    let mut world = flashover();
    let (mut pilot, mut rival) = (Pilot::new(5), Bot::new(55, 0x8000));
    let (mut kicked, mut last) = (Vec::new(), None);
    let gate = HALLS[0].to;
    for tick in 0..ENTERS {
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        let at = world.mechs[1].position;
        kicked.extend(world.events.iter().filter(|event| event.kind == EventKind::KickedIn).map(|_| tick + 1));
        assert!(at.z < HALLS[1].from || !kicked.is_empty(), "through a gate that is shut");
        assert!(
            (at.x, at.y) == (Fp::ZERO, Fp::ZERO) && last.is_none_or(|last: Fp| (Fp::ZERO..Fp::ONE * 2).contains(&(at.z - last)))
        );
        last = Some(at.z);
        assert_eq!((left(&world, 1), world.blaze().unwrap().left), (1.0, world.blaze().unwrap().total));
    }
    assert_eq!(kicked, [KICKS]);
    assert!(world.mechs[1].position.z > gate && world.blaze().unwrap().enters == 0);
    world.step(&[Input::default(); 2]);
    assert_eq!(world.blaze().unwrap().left + 1, world.blaze().unwrap().total);
}

/// Once, in the last hall, and before the fight there is over.
#[test]
fn the_side_of_the_last_hall_goes_in_the_middle_of_the_duel() {
    let mut torn = 0;
    for seed in 1..=12 {
        let mut world = flashover();
        let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
        let mut seen = 0;
        while world.mission.as_ref().unwrap().outcome.is_none() {
            let inputs = [pilot.think(&world), rival.think(&world, 1)];
            world.step(&inputs);
            for _ in world.events.iter().filter(|event| event.kind == EventKind::SideGoes) {
                seen += 1;
                assert!(world.blaze().unwrap().is_last());
            }
        }
        let won = world.mission.as_ref().unwrap().outcome == Some(Outcome::Won);
        assert!(seen <= 1 && (seen == 1 || !won), "{seen} times with {seed}");
        torn += seen;
        // The last cut takes an arm as well, and the other one gets away with what is left.
        let mut arms = 0;
        for _ in 0..20 {
            world.step(&[Input::default(); 2]);
            arms += world.events.iter().filter(|event| matches!(event.kind, EventKind::LostArm { left: true, .. })).count();
        }
        assert_eq!((arms, world.mechs[1].lost.left, world.mechs[1].lost.right), (usize::from(won), won, false), "{seed}");
    }
    assert!(torn >= 9, "in only {torn} of 12");
}

#[test]
fn the_wall_of_fire_kills_whoever_stays() {
    let mut world = flashover();
    world.mechs[1].position.x += fp_int(150);
    while world.blaze().unwrap().going == 0 {
        world.mechs[0].armor = world.rig(0).body.armor_max;
        world.step(&[Input::default(); 2]);
    }
    let since = world.tick;
    while world.mission.as_ref().unwrap().outcome.is_none() {
        world.step(&[Input::default(); 2]);
        assert!(world.tick < since + 60 * 30, "it stands in the fire and lives");
    }
    assert_eq!(world.mission.as_ref().unwrap().outcome, Some(Outcome::Lost));
}

#[test]
fn a_girder_strikes_whoever_is_under_it_and_then_lies_there_to_be_cut() {
    let mut world = flashover();
    let mut under = None;
    for _ in 0..60 * 40 {
        for event in &world.events.clone() {
            if let EventKind::GivesWay { loose } = event.kind
                && under.is_none()
            {
                let solid = world.arena.props()[candlemas::prop_of(loose)].solid;
                world.mechs[0].position = Vec3Fp { y: Fp::ZERO, ..solid.middle() };
                world.mechs[0].velocity = Vec3Fp::ZERO;
                under = Some((loose, world.tick));
            }
        }
        let before = world.mechs[0].armor;
        world.step(&[Input::default(); 2]);
        if world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::Crushed { .. })) {
            let (loose, since) = under.unwrap();
            assert!(world.tick > since + u32::from(GROANS) + 60, "it came with no warning");
            assert!(world.mechs[0].armor < before && world.mechs[0].stagger_ticks > 0);
            (0..30).for_each(|_| world.step(&[Input::default(); 2]));
            assert!(!world.props[candlemas::prop_of(loose)].broken, "it isn't there");
            assert!(!world.arena.props()[candlemas::prop_of(loose)].solid.under(world.mechs[0].position.flat(), fp_int(1)));
            return;
        }
    }
    panic!("nothing ever came down on it: {under:?}");
}

/// The fire in the well throws whoever falls in back out, and up through what is left of the deck.
#[test]
fn nobody_stays_in_the_well() {
    let mut world = flashover();
    while world.blaze().unwrap().enters > 0 {
        world.step(&[Input::default(); 2]);
    }
    world.mechs[0].position = Vec3Fp::ints(110, candlemas::WELL + 4, -180);
    let before = world.mechs[0].armor;
    let mut highest = fp_int(candlemas::WELL);
    for _ in 0..60 * 5 {
        world.step(&[Input::default(); 2]);
        highest = highest.max(world.mechs[0].position.y);
    }
    assert!(highest > 4, "only up to {highest}");
    assert!(world.mechs[0].armor < before);
}

#[test]
fn the_same_duel_goes_the_same_way() {
    let run = || {
        let mut world = flashover();
        let (mut pilot, mut rival) = (Pilot::new(3), Bot::new(53, 0x8000));
        for _ in 0..60 * 40 {
            let inputs = [pilot.think(&world), rival.think(&world, 1)];
            world.step(&inputs);
        }
        world.checksum()
    };
    assert_eq!(run(), run());
}

/// A table to balance it by.
#[test]
#[ignore = "prints a table"]
fn how_it_goes() {
    let runs: Vec<Run> = std::thread::scope(|scope| {
        let all: Vec<_> = (0..4u32)
            .map(|part| scope.spawn(move || (0..20).map(|seed| play(flashover(), part * 20 + seed + 1)).collect::<Vec<_>>()))
            .collect();
        all.into_iter().flat_map(|part| part.join().unwrap()).collect()
    });
    for run in runs.iter().filter(|run| !run.won).chain(runs.iter().take(4)) {
        println!("{run:?}");
    }
    let mean = |of: &dyn Fn(&Run) -> f32| runs.iter().map(of).sum::<f32>() / runs.len() as f32;
    let won = runs.iter().filter(|run| run.won).count();
    println!("won {won} of {}, {:.0} s, armor left {:.2}", runs.len(), mean(&|run| run.seconds), mean(&|run| run.left));
    let reach = |goal: usize| runs.iter().filter(|run| run.goals.len() > goal).count();
    println!("goals reached {:?}, timeouts {:.2}", (0..7).map(reach).collect::<Vec<_>>(), mean(&|run| run.timeouts as f32));
    println!(
        "cuts {:.1} {:.1}, caught {:.1} {:.1}, guards broken {:.1} {:.1}, lunges {:.1} {:.1}, clashes {:.1}, crushed {:.2}, burned {:.0}",
        mean(&|run| run.cuts[0] as f32),
        mean(&|run| run.cuts[1] as f32),
        mean(&|run| run.blocked[0] as f32),
        mean(&|run| run.blocked[1] as f32),
        mean(&|run| run.broke[0] as f32),
        mean(&|run| run.broke[1] as f32),
        mean(&|run| run.lunges[0] as f32),
        mean(&|run| run.lunges[1] as f32),
        mean(&|run| run.clashes as f32),
        mean(&|run| run.crushed as f32),
        mean(&|run| run.burned),
    );
    println!("at a wall {:.0} s, fire {:?}", mean(&|run| run.walls), [0, 1, 2, 3].map(|hall| mean(&|run| run.fire[hall])));
}

#[test]
#[ignore = "prints what happens in one go"]
fn what_happens() {
    let seed = std::env::var("SEED").ok().and_then(|seed| seed.parse().ok()).unwrap_or(1);
    let mut world = flashover();
    let (mut pilot, mut rival) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    while world.mission.as_ref().unwrap().outcome.is_none() {
        let inputs = [pilot.think(&world), rival.think(&world, 1)];
        world.step(&inputs);
        for event in &world.events {
            let told = matches!(
                event.kind,
                EventKind::GoalReached { .. }
                    | EventKind::Hit { .. }
                    | EventKind::Clash { .. }
                    | EventKind::Crushed { .. }
                    | EventKind::Burned { .. }
                    | EventKind::CameDown { .. }
                    | EventKind::Staggered
                    | EventKind::BladeRaised { .. }
            );
            if told {
                let at = world.mechs[event.mech].position;
                println!(
                    "{:6.2} {} {:?} at {:.0} {:.0} {:.0}",
                    world.tick as f32 / 60.0,
                    event.mech,
                    event.kind,
                    at.x,
                    at.y,
                    at.z
                );
            }
        }
    }
}
