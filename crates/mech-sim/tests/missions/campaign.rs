//! The campaign as a whole: how much harder one mission is than the one before it, in the mechs that a player has by then.
//!
//! How often the simple pilot wins says little once it nearly always does. So this also asks how much harder everything could
//! have hit before half of its flights had been lost, which is what `margin` is: 1 is a coin toss, and 3 three times as easy
//! on the armor as that.
#![allow(clippy::float_arithmetic)]

use crate::common::{design, forms};
use mech_sim::{
    Bot, Buttons, EventKind, FixtureKind, Fp, Input, Level, Loadout, MissionKind, Moment, Objective, Outcome, Pilot, Stance,
    StandPart, Strikes, Tuning, Vec3Fp, World, fp_int, math::yaw_of,
};

/// The missions in the order they are flown in, and the mech that the first win of each opens. As in the app's campaign.rs. The
/// last two of them aren't a part of the campaign.
const ORDER: [(MissionKind, &str); 13] = [
    (MissionKind::Freefall, "skipjack"),
    (MissionKind::Landfall, "cloudburst"),
    (MissionKind::Aftershock, "crosscurrent"),
    (MissionKind::Liftoff, "marlin"),
    (MissionKind::Blowout, "carapace"),
    (MissionKind::Flashover, ""),
    (MissionKind::Breakaway, "groundswell"),
    (MissionKind::Umbra, ""),
    (MissionKind::Perigee, ""),
    (MissionKind::Rearguard, ""),
    (MissionKind::LastLight, ""),
    (MissionKind::Whiteout, ""),
    (MissionKind::Slackwater, ""),
];
const FIRST: &str = "seawall";

/// Ticks without anything near the player after which nothing is going on.
const QUIET: u32 = 4 * 60;
/// How near to the player something has to go by to be going on, in metres.
const NEAR: i32 = 260;

/// How one flight went.
#[derive(Default, Clone, Debug)]
struct Flight {
    won: bool,
    /// The goal that it ended in, and how many seconds each one took.
    goal: usize,
    seconds: Vec<f64>,
    /// Whether it was lost with the mech still in one piece: it was too late, or it never ended.
    late: bool,
    /// What the armor did, as shares of all of it: less is a hit, and more a repair. And what it can't go below by a hit at
    /// that moment, and the goal.
    armor: Vec<(f64, f64, usize)>,
    /// The most that one volley took of it.
    blow: f64,
    /// The longest time that nothing was going on for, with the goal it was in, and all of it together.
    quiet: (f64, usize),
    quiet_in_all: f64,
    /// The most volleys that one thing took which stands there to be broken, with the goal it broke in, and how many the rival
    /// took in all.
    most: (u32, usize),
    rival: u32,
}

impl Flight {
    /// How many times as hard all of it could have hit before this one had been lost. Nothing for one that was lost to the
    /// clock.
    fn margin(&self) -> f64 {
        let survives = |times: f64| {
            let mut left = 1.0_f64;
            self.armor.iter().all(|(change, floor, _)| {
                left = if *change < 0.0 { (left + change * times).max(floor.min(left)) } else { (left + change).min(1.0) };
                left > 0.0
            })
        };
        if self.late {
            return 0.0;
        }
        let (mut low, mut high) = (0.0, 20.0);
        for _ in 0..24 {
            let middle = (low + high) / 2.0;
            if survives(middle) { low = middle } else { high = middle }
        }
        low
    }

    /// All that hit it, in full suits of armor.
    fn taken(&self) -> f64 {
        -self.armor.iter().map(|(change, ..)| change.min(0.0)).sum::<f64>()
    }
}

/// One of the ready-made mechs, or with "default" the one that everybody could build.
fn mech(name: &str) -> Loadout {
    if name == "default" { Loadout::default() } else { design(name).unwrap_or_else(|| panic!("no mech is called {name}")) }
}

/// What the game has switched on, and whatever is to be tried, as in `SET=wake_gap=5`.
fn tuning() -> Tuning {
    let on = Fp::ONE;
    let mut tuning = Tuning {
        nerve_on: on,
        commit_on: on,
        grab_on: on,
        joust_on: on,
        topple_on: on,
        limb_on: on,
        acts_on: on,
        ..Tuning::default()
    }
    .with_strikes(Strikes::default());
    for pair in std::env::var("SET").unwrap_or_default().split(',').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').expect("NAME=VALUE");
        Tuning::param(name).expect("a parameter").set(&mut tuning, value.parse().expect("a number"));
    }
    tuning
}

/// The mission as the game sets it up for somebody who meets everybody in it for the first time.
fn begin(kind: MissionKind, level: Level, player: Loadout, seed: u32) -> World {
    let mut world = World::for_mission(kind, tuning(), player, Loadout::default());
    let (ace, mechs) = (kind.ace(), forms(kind.ace()));
    world.set_mission_level(level);
    if kind.brings_a_friend() {
        world.expect(1..2, ace, &mechs, mechs.len() as u32 - 1, 0);
        world.set_level(1, level.next());
        (2..world.mechs.len()).for_each(|heavy| world.set_level(heavy, level));
        if let Some((ace, mech)) = kind.led_by() {
            world.expect(mech..mech + 1, ace, &forms(ace)[..1], 0, 0);
            world.set_level(mech, ace.in_a_mission(level));
        }
    } else if kind.is_a_duel() {
        world.cast(1, ace, &mechs[..1], 0);
        world.set_level(1, level);
    } else {
        world.expect(1..2, ace, &mechs, kind.form().unwrap_or(0), 0);
        world.set_level(1, ace.in_a_mission(level));
    }
    world.set_rewards(1, Level::Normal);
    world.mechs[0].position.x += fp_int((seed % 9) as i32 * 11 - 44);
    world
}

/// Whether anything is going on around the player.
fn is_busy(world: &World) -> bool {
    let me = world.mechs[0].position;
    let near = |at: Vec3Fp| (at - me).length() < fp_int(NEAR);
    let shots = world.projectiles.iter().any(|shot| shot.owner != 0 && near(shot.position));
    let lines = world.mission.as_ref().is_some_and(|mission| {
        // The nearest point of the line to the player is near enough to the one that is as high up.
        mission.rays.iter().any(|ray| {
            let (way, to) = (ray.to - ray.from, me - ray.from);
            let long = way.length().to_num::<f64>().max(1.0);
            let part = |a: Fp, b: Fp| a.to_num::<f64>() / long * (b.to_num::<f64>() / long);
            let along = (part(way.x, to.x) + part(way.y, to.y) + part(way.z, to.z)).clamp(0.0, 1.0);
            let off = |from: Fp, way: Fp, me: Fp| from.to_num::<f64>() + way.to_num::<f64>() * along - me.to_num::<f64>();
            off(ray.from.x, way.x, me.x).hypot(off(ray.from.y, way.y, me.y)).hypot(off(ray.from.z, way.z, me.z)) < f64::from(NEAR)
        })
    });
    let told = world.events.iter().any(|event| match event.kind {
        EventKind::Hit { by, .. } | EventKind::Blasted { by, .. } => by == 0 || event.mech == 0,
        EventKind::Footfall { at, .. } | EventKind::MawCarves { at, .. } | EventKind::WreckBroke { at, .. } => near(at),
        EventKind::OnTheDrop(Moment::Went(flak)) => near(flak.at),
        EventKind::GoalReached { .. } | EventKind::Destroyed { .. } | EventKind::Withdrew { .. } | EventKind::Turned => true,
        EventKind::Clash { .. } | EventKind::Blocked { .. } | EventKind::NearMiss { .. } | EventKind::Singed { .. } => true,
        EventKind::GnomonFires | EventKind::GnomonRests | EventKind::BladeBites { .. } | EventKind::CutThrough { .. } => true,
        EventKind::BladeSwung { .. } | EventKind::Slammed { .. } | EventKind::CameDown { .. } | EventKind::Heaves => true,
        EventKind::ShipCut { .. } | EventKind::GreatShotFired | EventKind::TowerFalls | EventKind::WallBroke => true,
        _ => false,
    });
    shots || lines || told
}

/// How low a hit can bring the player just now, as a share of all their armor. Some moments aren't meant to end it.
fn floor(world: &World) -> f64 {
    let mission = world.mission.as_ref().unwrap();
    match mission.kind.goals()[mission.goal].objective {
        Objective::Fall if mission.level != Level::Hard => 0.25,
        Objective::Stand(StandPart::Line) => 0.3,
        Objective::Beat(0) if mission.kind == MissionKind::LastLight => 0.1,
        _ => 0.0,
    }
}

/// A volley is all that lands within this many ticks.
const VOLLEY: u32 = 12;

/// The hits on one thing.
#[derive(Default, Clone, Copy)]
struct Struck {
    armor: Fp,
    last: u32,
    volleys: u32,
}

impl Struck {
    fn see(&mut self, armor: Fp, tick: u32) {
        if armor < self.armor && (self.volleys == 0 || tick - self.last >= VOLLEY) {
            (self.volleys, self.last) = (self.volleys + 1, tick);
        }
        self.armor = armor;
    }
}

/// Gets the pilot off a wall. It flies straight at where it wants to go, and anybody else would have gone round by then.
#[derive(Default)]
struct Wriggle {
    from: Vec3Fp,
    since: u32,
}

impl Wriggle {
    fn out(&mut self, world: &World, input: &mut Input) {
        const PATIENCE: u32 = 6 * 60;
        let mission = world.mission.as_ref().unwrap();
        // There it stays where it is on purpose, or somebody is after it.
        let sits = matches!(
            mission.kind.goals()[mission.goal].objective,
            Objective::Fall
                | Objective::Seat
                | Objective::Fire
                | Objective::Choose
                | Objective::Beat(_)
                | Objective::Destroy(FixtureKind::Heart)
        );
        let waited = world.tick - self.since;
        if sits || waited > PATIENCE + 80 || waited <= PATIENCE && (world.mechs[0].position - self.from).length() > 14 {
            (self.from, self.since) = (world.mechs[0].position, world.tick);
        } else if waited > PATIENCE {
            let side = if self.since.is_multiple_of(2) { 127 } else { -127 };
            let up = if world.tick.is_multiple_of(4) { Buttons::default() } else { Buttons::JUMP };
            *input = Input { move_right: side, move_forward: -127, buttons: up, ..*input };
        }
    }
}

/// Has the pilot go for light mechs with its blade, whenever some are near.
fn with_blade(world: &World, input: &mut Input) {
    let (mech, here) = (&world.mechs[0], world.unit(0).middle());
    let foes = world.units().filter(|(unit, foe)| world.is_troop(*unit) && foe.side != world.side(0) && foe.alive);
    let near = foes.map(|(_, foe)| foe.middle() - here).min_by_key(|gap| gap.length()).filter(|gap| gap.length() < 200);
    let clicks = world.tick.is_multiple_of(8);
    match (mech.blade.stance, near) {
        (Stance::Guns, Some(gap)) if gap.length() < 130 && mech.blade_ready(&world.tuning) && clicks => {
            input.buttons = input.buttons.with(Buttons::BLADE);
        }
        (Stance::Drawn, Some(gap)) => {
            input.yaw = yaw_of(gap.flat());
            (input.move_right, input.move_forward) = (0, 127);
            input.buttons = input.buttons.without(Buttons::RIGHT_HAND.with(Buttons::SHOULDERS));
            if world.tick % 6 < 3 && world.lunge_connects(0).is_some() {
                input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
            }
        }
        (Stance::Drawn, None) if clicks => input.buttons = input.buttons.with(Buttons::BLADE),
        _ => {}
    }
}

fn fly(kind: MissionKind, level: Level, player: Loadout, seed: u32) -> Flight {
    let mut world = begin(kind, level, player, seed);
    let eager = if kind == MissionKind::Breakaway { 100 } else { 0 };
    let mut pilot = Pilot::new(seed);
    pilot.stubborn = std::env::var("STUBBORN").is_ok();
    let blade = std::env::var("BLADE").is_ok();
    let bots = 1..world.mechs.len() as u32;
    let mut bots: Vec<Bot> = bots.map(|mech| Bot::new(seed + 50 * mech, 0x8000).with_blade(eager)).collect();
    let mut flight = Flight { seconds: vec![0.0; kind.goals().len()], ..Flight::default() };
    let share = |armor: Fp, whole: Fp| armor.to_num::<f64>() / whole.to_num::<f64>();
    let whole = world.mechs[0].armor;
    let (mut armor, mut since) = (whole, 0);
    let mut struck: Vec<Struck> = Vec::new();
    let (mut blow, mut struck_at) = (0.0, 0);
    let (mut rival, mut wriggle) = (Struck::default(), Wriggle::default());
    while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 6 {
        let mut inputs = vec![pilot.think(&world)];
        if blade {
            with_blade(&world, &mut inputs[0]);
        }
        wriggle.out(&world, &mut inputs[0]);
        inputs.extend(bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index + 1)));
        let (goal, floor) = (world.mission.as_ref().unwrap().goal, floor(&world));
        world.step(&inputs);
        flight.seconds[goal] += 1.0 / 60.0;
        let now = world.mechs[0].armor.max(Fp::ZERO);
        let hurt = now < armor;
        if now != armor {
            if hurt {
                if world.tick - struck_at >= VOLLEY {
                    (blow, struck_at) = (0.0, world.tick);
                }
                blow += share(armor - now, whole);
                flight.blow = flight.blow.max(blow);
            }
            flight.armor.push((share(now - armor, whole), floor, goal));
            armor = now;
        }
        if is_busy(&world) || hurt {
            since = world.tick;
        } else if world.tick - since >= QUIET {
            let long = f64::from(world.tick - since) / 60.0;
            flight.quiet_in_all += if world.tick - since == QUIET { long } else { 1.0 / 60.0 };
            if long > flight.quiet.0 {
                flight.quiet = (long, goal);
            }
        }
        rival.see(world.mechs[1].armor, world.tick);
        let mission = world.mission.as_ref().unwrap();
        struck.resize(mission.fixtures.len(), Struck::default());
        for (fixture, struck) in mission.fixtures.iter().zip(&mut struck) {
            let stood = struck.armor > 0;
            struck.see(fixture.armor, world.tick);
            // What goes up with all the rest at the end was nobody's target.
            if stood && fixture.armor <= 0 && mission.outcome.is_none() && struck.volleys > flight.most.0 {
                flight.most = (struck.volleys, goal);
            }
        }
    }
    let mission = world.mission.unwrap();
    (flight.won, flight.goal, flight.rival) = (mission.outcome == Some(Outcome::Won), mission.goal, rival.volleys);
    flight.late = !flight.won && armor > 0;
    flight
}

fn middle(mut all: Vec<f64>) -> f64 {
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

/// Where strikes can be parried, everybody hits harder and less often. That may neither end the two duels of blades in no
/// time nor make them any harder.
#[test]
fn the_duels_of_blades_last_and_can_be_won_with_parries() {
    assert!(tuning().parries(), "it is the standard");
    for kind in [MissionKind::Flashover, MissionKind::LastLight] {
        let flights: Vec<Flight> = std::thread::scope(|scope| {
            let part = |part: u32| (0..24).skip(part as usize).step_by(4).map(|seed| fly(kind, Level::Normal, mech(FIRST), seed));
            let all: Vec<_> = (0..4).map(|at| scope.spawn(move || part(at).collect::<Vec<_>>())).collect();
            all.into_iter().flat_map(|one| one.join().unwrap()).collect()
        });
        let (won, margin) =
            (flights.iter().filter(|flight| flight.won).count(), middle(flights.iter().map(Flight::margin).collect()));
        let long: f64 = middle(flights.iter().map(|flight| flight.seconds.iter().sum()).collect());
        println!("{}: {won} won, margin {margin:.2}, {long:.0} s", kind.name());
        assert!(won >= 21 && (1.6..3.0).contains(&margin) && long > 48.0, "{}: {won}, {margin}, {long}", kind.name());
    }
}

/// `cargo test --release -p mech-sim --test missions campaign::table -- --ignored --nocapture`, with `ONLY=landfall,umbra`, `LEVEL=hard`,
/// `COUNT=48`, `MECH=marlin,default`, `ALL=1` for all seven mechs everywhere, or `SET=wake_gap=5` in front. With `GOALS=1` it
/// also prints how long each goal takes and what it costs, and with `BLADE=1` the pilot goes for light mechs with its blade.
#[test]
#[ignore = "prints how hard each mission of the campaign is, in the mechs that are there by then"]
fn table() {
    let given = |name: &str| std::env::var(name).unwrap_or_default();
    let listed = |name: &str| given(name).split(',').filter(|one| !one.is_empty()).map(String::from).collect::<Vec<_>>();
    let (only, wanted, chosen) = (listed("ONLY"), listed("LEVEL"), listed("MECH"));
    let count: u32 = given("COUNT").parse().unwrap_or(24);
    let everyone = !given("ALL").is_empty();
    println!(
        "mission | level | mech | won | margin, won if all of it hit half again as hard | seconds | armor lost, most in one blow | quiet: longest (goal), in all | most volleys on one target (goal), on the rival | lost in | of those too late"
    );
    for (at, (kind, _)) in
        ORDER.into_iter().enumerate().filter(|(_, (kind, _))| only.is_empty() || only.iter().any(|one| one == kind.name()))
    {
        let opened =
            ORDER[..if everyone { ORDER.len() } else { at }].iter().map(|(_, opens)| *opens).filter(|opens| !opens.is_empty());
        let mechs: Vec<String> =
            if chosen.is_empty() { std::iter::once(FIRST).chain(opened).map(String::from).collect() } else { chosen.clone() };
        for level in Level::ALL.into_iter().filter(|level| wanted.is_empty() || wanted.iter().any(|one| one == level.name())) {
            let mut everybody = Vec::new();
            for name in &mechs {
                let part = |part: u32| {
                    (0..count).filter(move |seed| seed % 4 == part).map(move |seed| fly(kind, level, mech(name), seed))
                };
                let flights: Vec<Flight> = std::thread::scope(|scope| {
                    let all: Vec<_> = (0..4).map(|at| scope.spawn(move || part(at).collect::<Vec<_>>())).collect();
                    all.into_iter().flat_map(|one| one.join().unwrap()).collect()
                });
                print(kind, level, name, &flights);
                everybody.extend(flights);
            }
            if mechs.len() > 1 {
                print(kind, level, "ALL", &everybody);
            }
        }
    }
}

fn print(kind: MissionKind, level: Level, mech: &str, flights: &[Flight]) {
    let won: Vec<&Flight> = flights.iter().filter(|flight| flight.won).collect();
    let of = |what: fn(&Flight) -> f64| middle(won.iter().map(|flight| what(flight)).collect());
    let mut lost_in = vec![0; kind.goals().len()];
    flights.iter().filter(|flight| !flight.won).for_each(|flight| lost_in[flight.goal] += 1);
    let late = flights.iter().filter(|flight| flight.late).count();
    // The goal that it was most often in.
    let mode = |what: fn(&Flight) -> usize| {
        (0..kind.goals().len()).max_by_key(|goal| won.iter().filter(|flight| what(flight) == *goal).count()).unwrap_or(0)
    };
    println!(
        "{} | {} | {mech} | {}/{} | {:.2}, {:.0}% | {:.0} | {:.2}, {:.2} | {:.0} ({}), {:.0} | {:.0} ({}), {:.0} | {lost_in:?} | {late}",
        kind.name(),
        level.name(),
        won.len(),
        flights.len(),
        middle(flights.iter().map(Flight::margin).collect()),
        100.0 * flights.iter().filter(|flight| flight.margin() > 1.5).count() as f64 / flights.len() as f64,
        of(|flight| flight.seconds.iter().sum()),
        of(Flight::taken),
        of(|flight| flight.blow),
        of(|flight| flight.quiet.0),
        mode(|flight| flight.quiet.1),
        of(|flight| flight.quiet_in_all),
        of(|flight| f64::from(flight.most.0)),
        mode(|flight| flight.most.1),
        of(|flight| f64::from(flight.rival)),
    );
    if std::env::var("GOALS").is_ok() {
        for goal in 0..kind.goals().len() {
            let long = middle(won.iter().map(|flight| flight.seconds[goal]).collect());
            let hits = flights.iter().flat_map(|flight| &flight.armor).filter(|(change, _, at)| *change < 0.0 && *at == goal);
            let lost = -hits.map(|(change, ..)| change).sum::<f64>() / flights.len() as f64;
            println!("    {goal} {}: {long:.0} s, {lost:.2} of the armor", kind.goals()[goal].order);
        }
    }
}
