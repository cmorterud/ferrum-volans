//! Somebody who tries everything at once, in every kind of fight there is. The bots and the scripted pilot fly the way they
//! are meant to, so they never find what comes of pressing the wrong button at the wrong moment.
//!
//!     MINUTES=30 FIRST=1000 cargo test --profile ci -p mech-sim --test rules wild:: -- --ignored --nocapture
//!
//! plays one fight after another for so long, on all cores, beginning with the one of that number. Each number is always the
//! same fight. `COUNT=1` in place of `MINUTES` plays that one alone, and `TRACE=60` with it says every 60 ticks where the
//! player is. What it finds: a crash (the `ci` profile keeps checks for numbers that don't fit), a mech with more armor than it
//! has or less than none, one that is outside of the arena, inside a block, or somewhere it can't get away from, a weapon or a
//! blade that never does anything again, and a mission that doesn't end once a pilot who can't be hurt takes over.
#![allow(clippy::float_arithmetic)]

use crate::common::{design, forms};
use mech_sim::math::{angle_of, yaw_of};
use mech_sim::{
    Ace, Army, Bot, Buttons, EventKind, Fp, Input, Level, Loadout, MissionKind, Pilot, Place, Slot, Solid, Stance, Strikes,
    Target, TroopKind, Tuning, Vec3Fp, Weapon, World, fp_int,
};
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

const READY_MADE: [&str; 7] = ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"];
const HUNTS: [(Ace, Place); 4] = [
    (Ace::Hush, Place::Glacier),
    (Ace::Patience, Place::FrozenSea),
    (Ace::Merrin, Place::Refinery),
    (Ace::Penitent, Place::Forge),
];
const NOTHING: Buttons = Buttons(0);
/// For how many ticks a fight goes on, and a mission at most. From the middle one on nobody is wild in that any more.
const FIGHT: u32 = 100 * 60;
const CALMS: u32 = 100 * 60;
const MISSION: u32 = 480 * 60;

/// The same numbers for the same seed, on every machine.
struct Dice(u64);

impl Dice {
    fn to(&mut self, end: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (mixed ^ (mixed >> 31)) % end
    }

    fn one_in(&mut self, many: u64) -> bool {
        self.to(many) == 0
    }

    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.to(of.len() as u64) as usize]
    }
}

/// One of the ready-made mechs, or one put together from whatever there is.
fn mech(dice: &mut Dice, ready_made: bool) -> (String, Loadout) {
    if ready_made || dice.one_in(2) {
        let name = dice.pick(&READY_MADE);
        return (name.into(), design(name).expect("a design"));
    }
    let mut made = Loadout::default();
    for slot in Slot::ALL {
        let choices: Vec<&str> = slot.choices().map(|item| item.id).collect();
        // Something for both hands may be in the way, and then it stays what it was.
        let _ = made.set(slot, dice.pick(&choices));
    }
    (Slot::ALL.map(|slot| made.get(slot).id).join("+"), made)
}

/// Holds some buttons for a while and hits the others at random. Looks at its target or anywhere else.
struct Wild {
    yaw: i32,
    pitch: i32,
    turns: [i32; 2],
    stick: [i8; 2],
    held: Buttons,
    left: u64,
    aims: bool,
    /// One in so many ticks it hits a button.
    hits: u64,
}

impl Wild {
    fn think(&mut self, world: &World, dice: &mut Dice) -> Input {
        if self.left == 0 {
            let most = dice.pick(&[60, 60, 60, 240]);
            self.left = 5 + dice.to(most);
            self.stick = [dice.pick(&[0, 0, 127, -127, 90, -90]), dice.pick(&[0, 127, 127, 127, -127, 90])];
            self.aims = !dice.one_in(3);
            self.turns = [1_200, 400].map(|most| if dice.one_in(2) { 0 } else { dice.to(most * 2) as i32 - most as i32 });
            let often = [(Buttons::JUMP, 3), (Buttons::QUICK_BOOST, 5), (Buttons::AFTERBURNER, 5)];
            let guns = [(Buttons::RIGHT_HAND, 2), (Buttons::SHOULDERS, 3), (Buttons::LEFT_HAND, 3)];
            let held = often.into_iter().chain(guns).filter(|(_, odds)| dice.one_in(*odds));
            self.held = held.fold(NOTHING, |held, (button, _)| held.with(button));
            self.hits = dice.pick(&[4, 12, 30, 80]);
        }
        self.left -= 1;
        self.yaw += self.turns[0];
        self.pitch += self.turns[1];
        let me = &world.mechs[0];
        if self.aims
            && let Some(target) = me.lock_target
        {
            let way = world.unit(usize::from(target)).middle() - me.middle();
            self.yaw = yaw_of(way.flat()).into();
            self.pitch = i32::from(angle_of(way.flat().length(), way.y) as i16);
        }
        self.pitch = self.pitch.clamp(-16_000, 16_000);
        let mut buttons = self.held;
        for bit in (0..16).map(|bit| Buttons(1 << bit)).filter(|bit| Buttons::ALL.has(*bit)) {
            let rarer = match bit {
                Buttons::BLADE => 8,
                Buttons::BOOST | Buttons::HOVER => 6,
                Buttons::REPRISAL => 3,
                _ => 1,
            };
            if dice.one_in(self.hits * rarer) {
                buttons = if buttons.has(bit) { buttons.without(bit) } else { buttons.with(bit) };
            }
        }
        // It takes a while to decide on a move.
        let buttons = if self.left % 200 > 150 { buttons.with(Buttons::REPRISAL) } else { buttons };
        let [move_right, move_forward] = self.stick;
        Input { move_right, move_forward, yaw: self.yaw as u16, pitch: self.pitch as i16, buttons }
    }
}

struct Fight {
    what: String,
    world: World,
    bots: Vec<Bot>,
}

/// The game as it is played.
fn tuning(strikes: Strikes) -> Tuning {
    let on = Fp::ONE;
    let mut tuning = Tuning { nerve_on: on, commit_on: on, grab_on: on, joust_on: on, ..Tuning::default() };
    (tuning.topple_on, tuning.limb_on, tuning.acts_on) = (on, on, on);
    tuning.with_strikes(strikes)
}

fn begin(dice: &mut Dice) -> Fight {
    let sort = dice.pick(&["mission", "mission", "mission", "duel", "ace", "battle", "practice", "sabers", "hunt"]);
    // The scripted pilot can't win every mission in a mech with nothing but shields.
    let (own_name, own) = mech(dice, sort == "mission");
    let (their_name, theirs) = mech(dice, false);
    let level = dice.pick(&[Level::Easy, Level::Normal, Level::Hard]);
    let strikes = dice.pick(&[Strikes::Parry, Strikes::Parry, Strikes::Quick]);
    let (tuning, place, ace) = (tuning(strikes), dice.pick(&Place::ALL), dice.pick(&Ace::ALL));
    let mut name = format!("{sort} in {} against {their_name}", place.name());
    let duel = |place: Place| World::with_loadouts(place.arena(), tuning, &[own, theirs]);
    let mut world = match sort {
        "mission" => {
            let kind = dice.pick(&MissionKind::ALL);
            name = kind.name().into();
            let mut world = World::for_mission(kind, tuning, own, theirs);
            let (ace, mechs) = (kind.ace(), forms(kind.ace()));
            world.set_mission_level(level);
            if kind.brings_a_friend() {
                world.expect(1..2, ace, &mechs, mechs.len() as u32 - 1, 0);
                if let Some((ace, mech)) = kind.led_by() {
                    world.expect(mech..mech + 1, ace, &forms(ace)[..1], 0, 0);
                }
            } else if kind.is_a_duel() {
                world.cast(1, ace, &mechs[..1], 0);
            } else {
                world.expect(1..2, ace, &mechs, kind.form().unwrap_or(0), 0);
            }
            world
        }
        "battle" => {
            let place = if place.holds_battles() { place } else { Place::Colony };
            let (full, light) = (1 + dice.to(3) as usize, dice.pick(&[0, 5, 10, 15]));
            let mut crew: Vec<Loadout> = (0..full * 2).map(|_| mech(dice, false).1).collect();
            crew[0] = own;
            name = format!("battle of {full}x{light} in {}", place.name());
            let mut world = World::for_battle(place.arena(), tuning, [&crew[..full], &crew[full..]], light);
            match dice.to(3) {
                0 => world.field(Army::Mixed),
                1 => (light..light * 2).for_each(|index| world.enlist(index, dice.pick(&TroopKind::ALL))),
                _ => {}
            }
            if (full + light).is_multiple_of(2) {
                name += " over relays";
                world.stake_out();
            }
            world.cover(0, level);
            if dice.one_in(2) {
                world.expect(full + usize::from(full > 1)..full * 2, ace, &forms(ace), dice.to(3) as u32, 600);
            }
            world
        }
        "practice" => World::for_practice(place.arena(), tuning, &[own, theirs], dice.pick(&Target::ALL)),
        "hunt" => {
            let (ace, place) = dice.pick(&HUNTS);
            name = format!("hunt for {}", ace.id());
            let (mut world, mechs) = (duel(place), forms(ace));
            world.cast(1, ace, &mechs, mechs.len() as u32 - 1);
            world.hunt(1);
            world
        }
        "ace" => {
            name = format!("duel in {} against {}", place.name(), ace.id());
            let mut world = duel(place);
            world.cast(1, ace, &forms(ace), dice.to(4) as u32);
            world
        }
        "sabers" => {
            let mut world = duel(place);
            world.only_sabers(true);
            world
        }
        _ => duel(place),
    };
    (1..world.mechs.len()).for_each(|mech| world.set_level(mech, level));
    if world.mission.is_none() && dice.one_in(3) {
        world.fly_in(&[0]);
    }
    let mut bot = |index: usize| {
        let (seed, eager) = (index as u32 + dice.to(1_000) as u32, dice.pick(&[35, 100]));
        Bot::new(seed, world.mechs[index].aim_yaw).with_blade(eager)
    };
    let bots = (1..world.mechs.len()).map(&mut bot).collect();
    Fight { what: format!("{name}, {} level, {strikes:?} strikes, in {own_name}", level.name()), world, bots }
}

/// What everybody does in the next tick if the player does this.
fn with_bots(own: Input, bots: &mut [Bot], world: &World) -> Vec<Input> {
    std::iter::once(own).chain(bots.iter_mut().enumerate().map(|(index, bot)| bot.think(world, index + 1))).collect()
}

/// The same if everybody else does nothing.
fn alone(world: &World, buttons: Buttons) -> Vec<Input> {
    let mut inputs: Vec<Input> = world.mechs.iter().map(|mech| Input { yaw: mech.aim_yaw, ..Input::default() }).collect();
    inputs[0].buttons = buttons;
    inputs
}

/// The block that a place is well inside of, if it is in one.
fn block_around(world: &World, at: Vec3Fp) -> Option<Solid> {
    let by = fp_int(2);
    let within = |at: Fp, from: Fp, to: Fp| at > from + by && at < to - by;
    let props = world.arena.props().iter().zip(&world.props).filter(|(_, state)| !state.broken).map(|(prop, _)| prop.solid);
    world
        .arena
        .solids
        .iter()
        .copied()
        .chain(props)
        .find(|Solid { min, max }| within(at.x, min.x, max.x) && within(at.y, min.y, max.y) && within(at.z, min.z, max.z))
}

/// How far the player gets within 2.5 seconds of trying to leave, whichever way and however is best. 25 m is far enough.
fn gets_away(world: &World, bots: &[Bot]) -> Fp {
    let (from, mut most) = (world.mechs[0].position, Fp::ZERO);
    let ways: [fn(u32) -> Buttons; 3] = [
        |_| Buttons::JUMP,
        |tick| if tick % 40 < 20 { Buttons::QUICK_BOOST } else { NOTHING },
        |tick| match tick % 60 {
            0 => Buttons::BOOST,
            1..30 => Buttons::JUMP.with(Buttons::QUICK_BOOST),
            _ => NOTHING,
        },
    ];
    for (move_right, move_forward) in [(0, 127), (127, 0), (0, -127), (-127, 0), (90, 90), (-90, 90), (90, -90), (-90, -90)] {
        for way in ways {
            let (mut world, mut bots) = (world.clone(), bots.to_vec());
            for tick in 0..150 {
                let own = Input { move_right, move_forward, yaw: world.mechs[0].aim_yaw, pitch: 0, buttons: way(tick) };
                let inputs = with_bots(own, &mut bots, &world);
                world.step(&inputs);
                most = most.max((world.mechs[0].position - from).length());
                if most > 25 || !world.mechs[0].alive() {
                    return fp_int(25);
                }
            }
        }
    }
    most
}

/// Which weapons do nothing any more, and whether the blade does, each tried on a copy of the world with nobody in the way.
fn worn_out(world: &World) -> Vec<String> {
    /// It is too hot to be drawn for 14 seconds.
    const COOLS: u32 = 1_300;
    let mut calm = world.clone();
    calm.mechs.iter_mut().skip(1).for_each(|mech| mech.down_ticks = 6_000);
    for _ in 0..150 {
        calm.step(&alone(&calm, NOTHING));
    }
    let now_and_then = |tick: u32, button: Buttons| if tick.is_multiple_of(120) { button } else { NOTHING };
    let turns = |calm: &mut World, to: Stance| {
        (0..COOLS).any(|tick| {
            calm.step(&alone(calm, now_and_then(tick, Buttons::BLADE)));
            calm.mechs[0].blade.stance == to || !calm.mechs[0].alive() || calm.mechs[0].tanks.is_some()
        })
    };
    let mut found = Vec::new();
    for stance in [Stance::Drawn, Stance::Guns] {
        if !turns(&mut calm, stance) {
            found.push(format!("the blade is never {stance:?} again"));
        }
    }
    if calm.mechs[0].tanks.is_some() {
        // With nobody in the way a mission goes on by itself, to where its engines are all that it has.
        return found;
    }
    for slot in Slot::MOUNTS.into_iter().filter(|slot| calm.mechs[0].loadout.weapon(*slot) != Weapon::Bare) {
        let (mut world, mount) = (calm.clone(), slot.mount());
        let wards = world.mechs[0].wards;
        let works = (0..1_500).any(|tick| {
            let was = world.mechs[0].weapons[mount];
            let inputs = alone(&world, if tick % 300 < 240 { slot.button() } else { NOTHING });
            world.step(&inputs);
            let (me, is) = (&world.mechs[0], world.mechs[0].weapons[mount]);
            let runs = is.windup > was.windup || is.left > was.left || is.wait > was.wait;
            let shows = me.beam.is_some() || me.sights[mount] != Vec3Fp::ZERO || me.wards != wards || !world.beams.is_empty();
            runs || shows || !me.alive() || world.events.iter().any(|event| matches!(event.kind, EventKind::Launched { .. }))
        });
        if !works {
            found.push(format!("{} does nothing any more", calm.mechs[0].loadout.get(slot).id));
        }
    }
    found
}

/// Plays one fight. Gives what was wrong with it.
fn play(number: u64, trace: Option<u32>) -> Vec<String> {
    let mut dice = Dice(number.wrapping_mul(0x5851_F42D_4C95_7F2D));
    let Fight { what, mut world, mut bots } = begin(&mut dice);
    let mut found = BTreeSet::new();
    let mut tell = |world: &World, line: String| {
        if found.insert(line.split(':').next().unwrap_or_default().to_string()) {
            println!("FIRST={number} COUNT=1: {line}, at tick {} of {what}", world.tick);
        }
    };
    let kind = world.mission.as_ref().map(|mission| mission.kind);
    let yaw = i32::from(world.mechs[0].aim_yaw);
    let mut wild = Wild { yaw, pitch: 0, turns: [0; 2], stick: [0; 2], held: NOTHING, left: 0, aims: true, hits: 12 };
    let (mut pilot, mut own) = (Pilot::new(number as u32), Bot::new(number as u32, yaw as u16));
    // Of every ten seconds it is wild for so many, and flies as it should for the others.
    let share = dice.pick(&[3, 6, 10]);
    let unhurt = kind.is_some() || dice.one_in(3);
    let (mut was, mut inside) = (world.mechs[0].position, 0);
    let mut began = (0, was);
    for tick in 0..if kind.is_some() { MISSION } else { FIGHT } {
        let is_wild = tick / 60 % 10 < share && (kind.is_none() || tick < CALMS);
        let input = match kind {
            _ if is_wild => wild.think(&world, &mut dice),
            Some(_) => pilot.think(&world),
            None => own.think(&world, 0),
        };
        let inputs = with_bots(input, &mut bots, &world);
        if catch_unwind(AssertUnwindSafe(|| world.step(&inputs))).is_err() {
            tell(&world, "it crashed: see above".into());
            break;
        }
        if trace.is_some_and(|every| tick % every == 0) {
            let me = &world.mechs[0];
            println!("{tick}: goal {:?}, at {:?}, {input:?}", world.mission.as_ref().map(|it| it.goal), me.position);
        }
        for (index, mech) in world.mechs.iter().enumerate().filter(|(_, mech)| mech.alive()) {
            let most = world.tuning_of(index).armor_max;
            if mech.armor < 0 || mech.armor > most + fp_int(1) {
                tell(&world, format!("mech {index} has too much or too little armor: {} of {most}", mech.armor));
            }
            // Missions let some of them come from outside, and so does an ace.
            let on_the_way = world.arrives(index) || world.comes_in(index).is_some() || world.is_leaving(index);
            let far = world.arena.half + fp_int(60);
            let out =
                mech.position.x.abs() > far || mech.position.z.abs() > far || mech.position.y < world.arena.floor - fp_int(12);
            if out && !on_the_way && kind.is_none() {
                tell(&world, format!("mech {index} is outside: {:?}", mech.position));
            }
        }
        let goal = world.mission.as_ref().map_or(0, |mission| mission.goal);
        if goal != began.0 {
            began = (goal, world.mechs[0].position);
        }
        // From places that only somebody wild gets to the scripted pilot doesn't find back, where anybody else would: outside of
        // the walls, far past the cannon, behind a corner of the station, or so near to the hole that it takes a dash to get away
        // from it.
        let lost_in =
            [MissionKind::Landfall, MissionKind::Umbra, MissionKind::Breakaway, MissionKind::Blowout, MissionKind::Whiteout];
        let on_a_seam = world.rend().is_some_and(|rend| rend.drags[0].is_some());
        let gets_lost = kind.is_some_and(|kind| lost_in.contains(&kind)) && !on_a_seam;
        if gets_lost && tick > CALMS && tick.is_multiple_of(120 * 60) {
            world.mechs[0].position = began.1;
        }
        let over = world.mission.as_ref().is_some_and(|mission| mission.outcome.is_some());
        // The last order of the last duel is given without a stick, and so is the shot from the seat of the great cannon.
        let seated =
            matches!(kind, Some(MissionKind::LastLight) if goal >= 3) || matches!(kind, Some(MissionKind::Umbra) if goal >= 4);
        let me = &world.mechs[0];
        let free = me.alive() && !over && !seated && !me.commit.poised && !me.grab.busy();
        // What walks isn't among the arena's blocks. Whoever cuts their way through a wide building is in it for a while.
        let sees = me.alive() && world.giant.is_none() && !world.is_in_a_wall(0);
        let block = block_around(&world, me.position + Vec3Fp::ints(0, 8, 0)).filter(|_| sees);
        inside = if block.is_some() { inside + 1 } else { 0 };
        if inside == 40 {
            tell(&world, format!("the player is inside a block: {block:?}"));
        }
        if tick % 90 == 89 {
            if free && is_wild && (me.position - was).length() < 9 && gets_away(&world, &bots) < 12 {
                tell(&world, format!("the player can't get away: {:?}, goal {goal}", me.position));
            }
            was = me.position;
        }
        let only_blades =
            world.sabers || matches!(kind, Some(MissionKind::Flashover | MissionKind::LastLight | MissionKind::Breakaway));
        let in_a_shell = kind == Some(MissionKind::Freefall) && goal == 0;
        let has_the_cannon = kind == Some(MissionKind::Perigee) && goal >= 4;
        if tick % 1_201 == 1_200 && free && me.tanks.is_none() && !only_blades && !in_a_shell && !has_the_cannon {
            worn_out(&world).into_iter().for_each(|line| tell(&world, line));
        }
        if unhurt && world.mechs[0].alive() {
            world.mechs[0].armor = world.tuning_of(0).armor_max;
        }
        if over {
            // The game goes on for a while behind the last words.
            for _ in 0..400 {
                let inputs = with_bots(wild.think(&world, &mut dice), &mut bots, &world);
                if catch_unwind(AssertUnwindSafe(|| world.step(&inputs))).is_err() {
                    tell(&world, "it crashed after its end: see above".into());
                    break;
                }
            }
            break;
        }
    }
    if let Some(mission) = world.mission.as_ref().filter(|mission| mission.outcome.is_none() && found_no_crash(&world)) {
        let (goal, at) = (mission.goal, world.mechs[0].position);
        tell(&world, format!("it never ends: goal {goal} since tick {}, {at:?}", mission.since));
    }
    found.into_iter().collect()
}

/// Whether it was played for as long as a mission may take.
fn found_no_crash(world: &World) -> bool {
    world.tick >= MISSION
}

#[test]
#[ignore = "takes as long as it is told to"]
#[allow(clippy::disallowed_types)]
fn nothing_breaks_whatever_is_pressed() {
    let number = |name: &str| std::env::var(name).ok().map(|value| value.parse::<u64>().expect("a whole number"));
    let first = number("FIRST").unwrap_or(0);
    let ends = number("MINUTES").map(|minutes| std::time::Instant::now() + Duration::from_secs(minutes * 60));
    let last = first + number("COUNT").unwrap_or(if ends.is_some() { u64::MAX / 2 } else { 100 });
    let trace = number("TRACE").map(|every| every.max(1) as u32);
    let (next, wrong) = (AtomicU64::new(first), Mutex::new(Vec::new()));
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|all| {
        for _ in 0..threads {
            all.spawn(|| {
                loop {
                    let number = next.fetch_add(1, Ordering::Relaxed);
                    if number >= last || ends.is_some_and(|ends| std::time::Instant::now() >= ends) {
                        return;
                    }
                    // A step that crashes is caught in there. This is for the bots, the pilot and the looks at a copy of the world, or
                    // one crash would take the whole night's work along, and nobody would know which fight it was.
                    let found = catch_unwind(|| play(number, trace)).unwrap_or_else(|_| {
                        println!("FIRST={number} COUNT=1: it crashed outside of a step: see above");
                        vec!["it crashed outside of a step".into()]
                    });
                    wrong.lock().unwrap().extend(found.into_iter().map(|what| format!("{number}: {what}")));
                }
            });
        }
    });
    let (played, wrong) = (next.into_inner().min(last) - first, wrong.into_inner().unwrap());
    println!("about {played} fights played");
    assert!(
        wrong.is_empty(),
        "{} things were wrong. Play one again with FIRST=<number> COUNT=1:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
