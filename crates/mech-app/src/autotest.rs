//! `--autotest SECONDS`: the same run every time, for comparing frame times and pictures. First a
//! script goes through every movement, and then a bot takes the player's place and fights.

use crate::{Options, camera::ChaseCamera, frame_stats::FrameStats, loading::Loading, offscreen::Offscreen, sim::Sim};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::time::TimeUpdateStrategy;
use mech_sim::math::yaw_of;
use mech_sim::{
    Buttons, EventKind, Fate, Footing, Fp, Input, Mission, Outcome, Prop, PropKind, Solid, Vec2Fp, Vec3Fp, World, fp_int,
};

/// The script's length in ticks.
pub const SCRIPT: u32 = 1_200;

pub fn script(at: u32) -> Input {
    let (right, forward, buttons) = match at {
        // Stand, boost off, dodge to one side, then hold a dash to the other, round a curve and back again.
        0..45 => (0, 0, Buttons::default()),
        45..130 => (0, 127, Buttons::default()),
        130..134 => (127, 0, Buttons::QUICK_BOOST),
        134..150 => (127, 0, Buttons::default()),
        150..172 => (-127, 0, Buttons::QUICK_BOOST),
        172..182 => (-90, 90, Buttons::QUICK_BOOST),
        182..210 => (127, 0, Buttons::QUICK_BOOST),
        // Jump, climb, hover.
        210..290 => (0, 60, Buttons::JUMP),
        290..292 => (0, 0, Buttons::HOVER),
        292..340 => (40, 40, Buttons::default()),
        340..342 => (0, 0, Buttons::HOVER),
        342..450 => (0, 0, Buttons::default()),
        // Charge, launch, coast, break off with a dash that is held, charge again in that, and flow into a second launch.
        450..510 => (0, 0, Buttons::AFTERBURNER),
        510..640 => (0, 127, Buttons::default()),
        640..665 => (-127, 0, Buttons::QUICK_BOOST),
        665..701 => (-127, 0, Buttons::QUICK_BOOST.with(Buttons::AFTERBURNER)),
        701..740 => (0, 0, Buttons::default()),
        // Cut the engines, glide on and turn round, and dash off with all of that speed.
        740..742 => (0, 0, Buttons::AFTERBURNER),
        742..800 => (0, 0, Buttons::default()),
        800..830 => (127, 0, Buttons::QUICK_BOOST),
        // And one launched into the air.
        830..886 => (0, 0, Buttons::AFTERBURNER),
        // Hot by now, one more dash and launch.
        960..985 => (127, 0, Buttons::QUICK_BOOST),
        985..1021 => (127, 0, Buttons::QUICK_BOOST.with(Buttons::AFTERBURNER)),
        _ => (0, 0, Buttons::default()),
    };
    // Turning back down the arena at the end keeps it off the far wall.
    let back = at.saturating_sub(745) * 1_000;
    let turned = (at.saturating_sub(650) * 600).min(0x8000).saturating_sub(back);
    let fire = match at {
        60..63 | 345..348 => Buttons::SHOULDERS,
        90..130 | 380..440 | 782..790 => Buttons::RIGHT_HAND,
        300..303 | 460..463 => Buttons::LEFT_HAND,
        _ => Buttons::default(),
    };
    let pitch = match at {
        // Over what stands on the ground.
        695..745 => 0x0700,
        1_000.. => 0,
        841.. => ((at - 840) * 120).min(0x1400) as i16,
        _ => -0x0200,
    };
    Input { move_right: right, move_forward: forward, yaw: turned as u16, pitch, buttons: buttons.with(fire) }
}

/// For a run with `--breaks`: goes from one building to the next, and shoots at the foot of each until it is gone. Each is where
/// it stands to do that, and the place that it aims at.
const WRECKS: [([i32; 2], [i32; 3]); 6] = [
    ([125, 170], [110, 9, 48]),
    ([-60, 470], [-90, 9, 556]),
    ([-150, 230], [-150, 9, 160]),
    ([-60, -70], [-110, 9, -40]),
    ([196, 262], [240, 9, 212]),
    ([60, -470], [90, 9, -556]),
];

/// Ticks for which it stands and watches one come down.
const WATCHES: u32 = 280;

/// How far a run with `--breaks` has got: which of the buildings it is at, and when that began to fall.
#[derive(Clone, Copy, Default, Debug)]
pub struct Wreck {
    on: usize,
    fell: Option<u32>,
}

/// What the player does then.
pub fn wreck(world: &World, wreck: &mut Wreck) -> Input {
    let mech = &world.mechs[0];
    let foot = |[x, y, z]: [i32; 3]| Vec3Fp::ints(x, y, z);
    let stands = |at: Vec3Fp| {
        let over = |solid: &&Solid| solid.nearest(at.flat()) == at.flat() && solid.max.y > fp_int(38);
        world.arena.solids.iter().find(over).is_some()
    };
    let inward = |at: Vec3Fp, from: [i32; 2]| at + (at - foot([from[0], 9, from[1]])).normalized().scaled(fp_int(6));
    if let Some(fell) = wreck.fell {
        if world.tick > fell + WATCHES && wreck.on + 1 < WRECKS.len() {
            *wreck = Wreck { on: wreck.on + 1, fell: None };
        }
    } else if !stands(inward(foot(WRECKS[wreck.on].1), WRECKS[wreck.on].0)) {
        wreck.fell = Some(world.tick);
    }
    let ([x, z], [aim_x, aim_y, aim_z]) = WRECKS[wreck.on];
    // Looking up at what falls.
    let aim = [aim_x, if wreck.fell.is_some() { 26 } else { aim_y }, aim_z];
    let to = foot([x, 0, z]) - mech.position;
    let far = to.flat().length();
    let look = foot(aim) - mech.middle();
    let yaw = yaw_of(look.flat());
    let ahead = to.flat().normalized();
    // As it sees it, with the way that it looks ahead.
    let on_way = look.flat().normalized();
    let part = |share: Fp| if far < 6 { 0 } else { (share.to_num::<f32>() * 127.0).clamp(-127.0, 127.0) as i8 };
    let right = Vec2Fp::new(-on_way.z, on_way.x);
    let pitch = (look.y.to_num::<f32>().atan2(look.flat().length().to_num())) / std::f32::consts::TAU * 65_536.0;
    let guns = Buttons::RIGHT_HAND.with(Buttons::LEFT_HAND).with(Buttons::SHOULDERS);
    let buttons = if wreck.fell.is_some() {
        Buttons::default()
    } else if far < 14 {
        guns
    } else if mech.velocity.length() < 12 && world.tick % 40 < 24 {
        Buttons::JUMP
    } else {
        Buttons::default()
    };
    // While it watches, it goes round to the side of what falls away from it.
    let (sideways, forward) = if wreck.fell.is_some() { (-127, 0) } else { (part(ahead.dot(right)), part(ahead.dot(on_way))) };
    Input { move_right: sideways, move_forward: forward, yaw, pitch: pitch as i16, buttons }
}

/// For a run with `--breaks --topples`: goes from one of the great towers and bridges to the next, and brings each down.
pub fn topple(world: &World, wreck: &mut Wreck) -> Input {
    /// How far off it stands, and the ticks that it takes over one at most.
    const FAR: Fp = fp_int(170);
    // Not to their twins.
    let marks: Vec<_> = world.arena.landmarks.iter().step_by(2).collect();
    let mech = &world.mechs[0];
    let Some(mark) = marks.get(wreck.on) else { return Input { yaw: mech.aim_yaw, ..Input::default() } };
    let gone = world.wear(wreck.on * 2).footing >= Footing::Falls;
    match wreck.fell {
        None if gone => wreck.fell = Some(world.tick),
        Some(fell) if world.tick > fell + WATCHES => *wreck = Wreck { on: wreck.on + 1, fell: None },
        _ => {}
    }
    // Of a bridge it shoots at a leg, if that has any.
    let block = if mark.fate == Fate::Drops { mark.blocks.last() } else { mark.blocks.first() }.expect("it is made of something");
    let foot = block.min.y;
    let middle = if wreck.fell.is_some() { world.lies(wreck.on * 2) + Vec3Fp::up(fp_int(20)) } else { block.middle() };
    let aim = if wreck.fell.is_some() { middle } else { Vec3Fp { y: middle.y.min(foot + fp_int(30)), ..middle } };
    let to = aim - mech.middle();
    let far = to.flat().length();
    let pitch = (to.y.to_num::<f32>().atan2(far.to_num())) / std::f32::consts::TAU * 65_536.0;
    let ahead = if far > FAR + fp_int(20) { 127 } else { -127 * i8::from(far < FAR - fp_int(30)) };
    // From somewhat above, to see the ground.
    let low = mech.position.y < foot + fp_int(60);
    let mut buttons =
        if low || mech.velocity.length() < 12 && far > FAR + fp_int(40) { Buttons::JUMP } else { Buttons::default() };
    if wreck.fell.is_none() && far < FAR + fp_int(40) {
        buttons = buttons.with(Buttons::RIGHT_HAND).with(Buttons::LEFT_HAND).with(Buttons::SHOULDERS);
    }
    let right = if wreck.fell.is_some() { 127 } else { 0 };
    Input { move_right: right, move_forward: ahead, yaw: yaw_of(to.flat()), pitch: pitch as i16, buttons }
}

/// Where the rival has to be then: on the other side of it, where it will land.
pub fn stands_under(world: &World, wreck: &Wreck) -> Option<Vec3Fp> {
    let mark = world.arena.landmarks.get(wreck.on * 2).filter(|_| wreck.fell.is_none())?;
    let base = &mark.blocks[0];
    let way = base.middle().flat() - world.mechs[0].position.flat();
    let near = way.length() < 260 && way.length() > 100;
    let out = if mark.fate == Fate::Drops { Fp::ZERO } else { mark.height() * 3 / 5 };
    near.then(|| Vec3Fp::up(base.min.y).with_flat(base.middle().flat() + way.normalized().scaled(out)))
}

/// Ticks that a run with `--hews --topples` spends on one landmark, and when in that it strikes.
const CLEAVES: u32 = 330;
const STRIKES: u32 = 20;

/// For such a run: puts the player in front of one great tower or bridge after another with a blade in hand, and the rival behind
/// it.
pub fn stand_before(world: &mut World) {
    let (on, at) = ((world.tick / CLEAVES) as usize, world.tick % CLEAVES);
    if world.tick < 60 || at >= STRIKES + 4 {
        return;
    }
    let Some(mark) = world.arena.landmarks.get(on.max(1) * 2 - 2).cloned() else { return };
    let base = &mark.blocks[0];
    let foot = if mark.fate == Fate::Drops { base.max.y } else { base.min.y };
    // Strikes from close by, and lunges from further off.
    let far = fp_int(if on % 2 == 0 { 16 } else { 34 });
    let ways = [0u16, 0x4000, 0x8000, 0xC000];
    let spot = |yaw: u16| {
        let way = mech_sim::mech::forward(yaw);
        let deep = if way.x.abs() > way.z.abs() { base.max.x - base.min.x } else { base.max.z - base.min.z } / 2;
        let aside = if mark.fate == Fate::Drops { Vec2Fp::new(-way.z, way.x).scaled(fp_int(24)) } else { Vec2Fp::ZERO };
        Vec3Fp::up(foot).with_flat(base.middle().flat() - way.scaled(deep + far) + aside)
    };
    let free = |yaw: &u16| {
        let at = spot(*yaw);
        let open = !world.arena.solids.iter().any(|solid| (solid.closest(at + Vec3Fp::up(fp_int(9))) - at).length() < 8);
        let small = |yaw: u16| {
            let way = mech_sim::mech::forward(yaw);
            let size = base.max - base.min;
            if way.x.abs() > way.z.abs() { size.x <= size.z } else { size.z <= size.x }
        };
        open && (mark.fate == Fate::Topples || small(*yaw))
    };
    let yaw = ways.into_iter().find(free).unwrap_or(0);
    let way = mech_sim::mech::forward(yaw);
    if at < STRIKES {
        let mech = &mut world.mechs[0];
        (mech.position, mech.velocity, mech.aim_yaw, mech.body_yaw) = (spot(yaw), Vec3Fp::ZERO, yaw, yaw);
    }
    let out = if mark.fate == Fate::Drops { Fp::ZERO } else { mark.height() * 3 / 5 };
    world.mechs[1].position = Vec3Fp::up(base.min.y).with_flat(base.middle().flat() + way.scaled(out));
}

/// What the player does then.
pub fn cleave(world: &World) -> Input {
    let (on, at) = (world.tick / CLEAVES, world.tick % CLEAVES);
    let mech = &world.mechs[0];
    let buttons = match at {
        _ if !mech.blade.lit() => {
            if world.tick.is_multiple_of(40) {
                Buttons::BLADE
            } else {
                Buttons::default()
            }
        }
        STRIKES..=22 if on % 2 == 0 => Buttons::SHOULDERS,
        STRIKES..=22 => Buttons::RIGHT_HAND,
        _ => Buttons::default(),
    };
    // Then it backs off and turns round, to see it fall.
    let (backs, turns) = ((STRIKES + 50..STRIKES + 110).contains(&at), at > STRIKES + 50);
    let mark = world.arena.landmarks.get(on.max(1) as usize * 2 - 2).filter(|_| turns && world.rips(0).is_none());
    let to = mark.map_or(mech.aim_yaw, |mark| yaw_of((mark.blocks[0].middle() - mech.position).flat()));
    let turn = (to.wrapping_sub(mech.aim_yaw) as i16).clamp(-640, 640);
    let yaw = mech.aim_yaw.wrapping_add_signed(turn);
    Input {
        move_right: 0,
        move_forward: if backs { -127 } else { 0 },
        yaw,
        pitch: if at > 70 { 0x0500 } else { 0x0100 },
        buttons,
    }
}

/// Ticks that a run with `--bursts` spends on one building, and when in that it is launched.
const BURSTS: u32 = 240;
const LAUNCHES: u32 = 30;

/// The buildings that such a run is launched at: where from, and which way. Each kind of them comes once.
fn runs_up(world: &World) -> Vec<(Vec3Fp, u16)> {
    let arena = world.arena.place.arena();
    let mut known = Vec::new();
    let mut all = Vec::new();
    // Whoever is launched from under the clouds of a storm is lost.
    let low = arena.storm.map_or(Fp::MIN, |storm| storm.top);
    let towers = arena.props().iter().filter(|prop| prop.kind == PropKind::Tower).map(|prop| &prop.solid);
    for block in arena.solids.iter().chain(towers).filter(|block| block.max.y - block.min.y > 24 && block.min.y > low) {
        let size = block.max - block.min;
        if known.contains(&size) {
            continue;
        }
        let start = |yaw: u16| {
            let way = mech_sim::mech::forward(yaw);
            let deep = if way.x.abs() > way.z.abs() { size.x } else { size.z } / 2;
            Vec3Fp::up(block.min.y.max(Fp::ZERO)).with_flat(block.middle().flat() - way.scaled(deep + fp_int(170)))
        };
        // From somewhere in the arena, with nothing in between.
        let free = |yaw: &u16| {
            let (from, way) = (start(*yaw), mech_sim::mech::forward(*yaw));
            let clear = |far: i32| {
                let at = from + Vec3Fp::up(fp_int(9)) + Vec3Fp::ZERO.with_flat(way.scaled(fp_int(far)));
                !arena.solids.iter().any(|solid| (solid.closest(at) - at).length() < 8)
            };
            from.x.abs() < arena.half - fp_int(20)
                && from.z.abs() < arena.half - fp_int(20)
                && (0..15).all(|step| clear(step * 10))
        };
        let from = known.len() % 4;
        if let Some(yaw) = [0u16, 0x4000, 0x8000, 0xC000].into_iter().cycle().skip(from).take(4).find(free) {
            known.push(size);
            all.push((start(yaw), yaw));
        }
    }
    // The wrecks that float at an angle, each kind once.
    let mut names = Vec::new();
    for hulk in arena.hulks.iter().filter(|hulk| !hulk.level) {
        if !names.contains(&hulk.name) {
            names.push(hulk.name);
            let yaw = [0u16, 0x4000][names.len() % 2];
            let way = Vec3Fp::ZERO.with_flat(mech_sim::mech::forward(yaw));
            all.push((hulk.middle - way.scaled(hulk.reach + fp_int(170)) - Vec3Fp::up(fp_int(9)), yaw));
        }
    }
    all
}

/// For such a run: launches the player at the next one.
pub fn launch(world: &mut World) {
    let (on, at) = ((world.tick / BURSTS) as usize, world.tick % BURSTS);
    if on == 0 || at > LAUNCHES {
        return;
    }
    let all = runs_up(world);
    let Some(&(from, yaw)) = all.get((on - 1) % all.len().max(1)) else { return };
    if let Some(other) = world.mechs.get_mut(1) {
        other.position = Vec3Fp::up(other.position.y).with_flat(-from.flat());
    }
    let mech = &mut world.mechs[0];
    (mech.position, mech.velocity, mech.aim_yaw, mech.body_yaw) = (from, Vec3Fp::ZERO, yaw, yaw);
    if at == LAUNCHES {
        (mech.burn_ticks, mech.burn_yaw, mech.burn_pitch) = (80, yaw, 0);
        (mech.charge, mech.boosting) = (Fp::ONE, true);
    }
}

/// What the player does then: it looks back at what is left.
pub fn burst(world: &World) -> Input {
    let at = world.tick % BURSTS;
    let mech = &world.mechs[0];
    let draws = !mech.blade.lit() && world.tick.is_multiple_of(40);
    let turns = (LAUNCHES + 75..LAUNCHES + 75 + 32).contains(&at) && world.tick > BURSTS;
    let yaw = mech.aim_yaw.wrapping_add(if turns { 0x0400 } else { 0 });
    let back = (LAUNCHES + 60..LAUNCHES + 75).contains(&at);
    Input {
        move_right: 0,
        move_forward: if back { -127 } else { 0 },
        yaw,
        pitch: if at > LAUNCHES + 75 { 0x0300 } else { 0 },
        buttons: if draws { Buttons::BLADE } else { Buttons::default() },
    }
}

/// For a run with `--hews`: goes from one thing that a blade cuts to the next, the largest and masts above all, and cuts it down.
/// Until the tick in `watches` it stands and looks at the place of the last one.
pub fn hew(world: &World, watches: &mut (u32, Vec3Fp)) -> Input {
    let mech = &world.mechs[0];
    for event in &world.events {
        if let (0, EventKind::PropBroken { cut: true, at, .. }) = (event.mech, event.kind) {
            *watches = (world.tick + 130, at);
        }
    }
    if world.tick < watches.0 {
        // First it sees its strike through.
        if mech.blade.strike.is_some() {
            return Input { yaw: mech.aim_yaw, ..default() };
        }
        // Then it looks past it, or it would stand in front of what it cut.
        let to = watches.1 - mech.position;
        let up = (to.y - fp_int(9)).to_num::<f32>().atan2(to.flat().length().to_num::<f32>().max(20.0)).clamp(-0.4, 0.4);
        let pitch = (up / std::f32::consts::TAU * 65_536.0) as i16;
        return Input { yaw: yaw_of(to.flat()).wrapping_add(0xf600), pitch, ..default() };
    }
    let standing = world.arena.props().iter().zip(&world.props).filter(|(prop, state)| {
        !state.broken && prop.kind.is_cut() && prop.kind != PropKind::Tank && (prop.solid.min.y - mech.position.y).abs() < 20
    });
    let gap = |solid: &Solid| solid.closest(mech.middle()) - mech.middle();
    let far = |prop: &Prop| {
        gap(&prop.solid).flat().length()
            / match prop.kind {
                PropKind::Spar => 100,
                PropKind::Mast => 3,
                _ => 1,
            }
    };
    let Some((next, _)) = standing.min_by_key(|(prop, _)| far(prop)) else { return Input::default() };
    let to = gap(&next.solid).flat();
    let to = if to == Vec2Fp::ZERO { next.solid.middle().flat() - mech.position.flat() } else { to };
    let near = to.length();
    // A lunge from further off now and then, and sweeps from close by.
    let lunges = world.tick % 512 < 180;
    let strikes = mech.blade.lit() && mech.blade.strike.is_none() && world.tick.is_multiple_of(24);
    let buttons = if !mech.blade.lit() {
        if world.tick.is_multiple_of(40) { Buttons::BLADE } else { Buttons::default() }
    } else if strikes && near < 45 && lunges {
        Buttons::RIGHT_HAND
    } else if strikes && near < 15 {
        Buttons::SHOULDERS
    } else if near > 50 && mech.velocity.length() < 12 && world.tick % 40 < 24 {
        Buttons::JUMP
    } else {
        Buttons::default()
    };
    Input {
        move_forward: if near > 50 {
            110
        } else if near > 13 {
            45
        } else {
            0
        },
        yaw: yaw_of(to),
        buttons,
        ..default()
    }
}

/// The ticks worth a picture.
const SHOTS: &[u32] = &[
    30, 75, 125, 139, 178, 192, 255, 325, 420, 505, 514, 522, 545, 585, 610, 648, 690, 712, 750, 775, 808, 880, //
    960, 1010, 1060, 1110, 1160, 1210, 1260, 1310, 1360, 1410, 1460, 1510, 1560, 1610, 1660, 1710, 1760,
];

/// Ticks from the start of a goal to its first picture in a run with `--check`, and from one picture to the next.
const GOAL_BEGINS: u32 = 120;
const CHECKS: u32 = 600;

/// For `--check`: which moment a picture is of.
fn moment(sim: &Sim) -> String {
    match &sim.world.mission {
        Some(mission) => format!("goal-{:02}-{:05}", mission.goal + 1, sim.world.tick - mission.since),
        None => format!("tick-{:05}", sim.world.tick),
    }
}

/// Where the picture is taken from and where every mech stands, for `--check`. Where two builds have the same, their pictures
/// should be the same too.
fn view(sim: &Sim, camera: &Transform) -> String {
    let (at, ahead) = (camera.translation, camera.forward());
    let mechs = sim.world.mechs.iter().map(|mech| mech.position);
    let mechs = mechs.map(|at| format!("{:.1},{:.1},{:.1}", at.x.to_num::<f32>(), at.y.to_num::<f32>(), at.z.to_num::<f32>()));
    let camera = format!("{:.1},{:.1},{:.1},{:.3},{:.3},{:.3}", at.x, at.y, at.z, ahead.x, ahead.y, ahead.z);
    format!("camera {camera} mechs {}", mechs.collect::<Vec<_>>().join(";"))
}

/// How far a mission got, for `--check`.
fn how_it_went(mission: &Mission) -> String {
    let (goal, all) = (mission.goal + 1, mission.kind.goals().len());
    match mission.outcome {
        Some(Outcome::Won) => format!("won at tick {}", mission.ended),
        Some(Outcome::Lost) => format!("lost at tick {}, at goal {goal} of {all}", mission.ended),
        None => format!("not over, at goal {goal} of {all} since tick {}", mission.since),
    }
}

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    let (autotest, shots, only_shots) = (options.autotest.is_some(), options.shots.is_some(), options.only_shots);
    if autotest {
        app.add_systems(PostUpdate, (watch, add_up));
        if shots {
            app.init_resource::<Frames>().add_systems(PreUpdate, one_tick_a_frame);
        }
    }
    if only_shots {
        app.add_systems(Update, rest_between_shots);
    }
}

/// Frames since it was loaded. With `--finishes` or `--commit` time runs slower now and then, so that there are more of them than ticks.
#[derive(Resource, Default)]
struct Frames(u32);

/// The first tick from this one on that is worth a picture.
fn next_shot(options: &Options, sim: &Sim, from: u32) -> Option<u32> {
    if let Some(reel) = crate::reel::plan() {
        return reel.next(from);
    }
    // Goals are reached a little sooner or later whenever something about the fight changes. Counted from there on, the
    // pictures of a mission show the same moments anyway.
    if let (true, Some(mission)) = (options.check, &sim.world.mission) {
        let first = mission.since + GOAL_BEGINS;
        let on = from.max(options.from).saturating_sub(first).next_multiple_of(options.every.unwrap_or(CHECKS));
        return Some(first + on);
    }
    // The script is for a duel. A battle has nothing at the same moment twice.
    match options.every.or(sim.world.battle.as_ref().map(|_| 100)) {
        Some(every) => Some(from.max(options.from).max(1).next_multiple_of(every)),
        None => SHOTS.iter().copied().find(|shot| *shot >= from.max(options.from)),
    }
}

/// Pictures of two builds can only be compared if nothing in them depends on how long frames took.
fn one_tick_a_frame(loading: Res<Loading>, mut time: ResMut<TimeUpdateStrategy>, mut frames: ResMut<Frames>) {
    if loading.ready {
        frames.0 += 1;
        *time = TimeUpdateStrategy::FixedTimesteps(1);
    }
}

/// With `--shots` each frame is one tick, so the frames to draw are known.
fn rest_between_shots(
    options: Res<Options>,
    sim: Res<Sim>,
    loading: Res<Loading>,
    frames: Res<Frames>,
    mut cameras: Query<&mut Camera>,
) {
    let due = slowed(&options, &sim, &frames).unwrap_or_else(|| next_shot(&options, &sim, sim.ticks()) == Some(sim.ticks()));
    let draw = !loading.ready || due;
    for mut camera in &mut cameras {
        camera.is_active = draw;
    }
}

/// Whether this frame is worth a picture, where they are counted by frames and not by ticks.
fn slowed(options: &Options, sim: &Sim, frames: &Frames) -> Option<bool> {
    let every = options.every.filter(|_| options.finishes || options.commit)?;
    Some(sim.world.tick >= options.from && frames.0.is_multiple_of(every))
}

/// Seconds that all threads of the game have kept the processor busy. Only Linux tells it so simply.
fn processor_seconds() -> Option<f64> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    // Behind the name, which may have anything in it. Both are in hundredths of a second.
    let numbers: Vec<_> = stat.rsplit_once(')')?.1.split_whitespace().collect();
    let ticks = |at: usize| numbers.get(at)?.parse::<f64>().ok();
    Some((ticks(11)? + ticks(12)?) / 100.0)
}

/// Says at the end what a frame took all threads together. A frame time only shows the slower of the two that take turns, the game
/// and the drawing, and hides what the other one does. The start is left out, where everything is still being loaded.
fn add_up(options: Res<Options>, sim: Res<Sim>, mut from: Local<Option<f64>>, mut frames: Local<u32>, mut done: Local<bool>) {
    let tick = sim.ticks();
    if *done || tick < 3 * mech_sim::TICKS_PER_SECOND as u32 {
        return;
    }
    if from.is_none() {
        *from = processor_seconds();
        return;
    }
    *frames += 1;
    if tick >= options.autotest.unwrap_or(0) * mech_sim::TICKS_PER_SECOND as u32 {
        *done = true;
        if let (Some(from), Some(now)) = (*from, processor_seconds()) {
            println!("autotest: {:.2} ms of the processor for each frame", (now - from) * 1000.0 / f64::from(*frames));
        }
    }
}

fn watch(
    mut commands: Commands,
    options: Res<Options>,
    sim: Res<Sim>,
    stats: Res<FrameStats>,
    offscreen: Option<Res<Offscreen>>,
    mut exit: MessageWriter<AppExit>,
    frames: Option<Res<Frames>>,
    online: Option<Res<crate::online::Online>>,
    camera: Single<&Transform, With<ChaseCamera>>,
    saving: Query<(), With<Screenshot>>,
    mut next: Local<u32>,
    mut done: Local<bool>,
) {
    let tick = sim.ticks();
    let mut over = false;
    let slowed = frames.as_ref().and_then(|frames| slowed(&options, &sim, frames));
    if let Some(folder) = &options.shots
        && crate::reel::plan().is_none()
        && slowed.unwrap_or_else(|| next_shot(&options, &sim, *next).is_some_and(|shot| tick >= shot))
    {
        *next = tick + 1;
        // Whoever follows the run knows from this which picture is of what. A mission has nothing more to show after its last words.
        let name = options.check.then(|| moment(&sim));
        if let Some(name) = &name {
            println!("check: picture {name} tick {tick} {}", view(&sim, &camera));
        }
        over = options.check && crate::mission::told(&sim);
        let number = if slowed.is_some() { frames.map_or(0, |frames| frames.0) } else { tick };
        let name = name.unwrap_or_else(|| format!("tick-{number:04}"));
        let picture = offscreen.map_or_else(Screenshot::primary_window, |offscreen| Screenshot::image(offscreen.image.clone()));
        commands.spawn(picture).observe(save_to_disk(folder.join(format!("{name}.png"))));
    }
    // What was asked for last is still on its way to the disk.
    if *done && options.check && saving.is_empty() {
        exit.write(AppExit::Success);
    }
    if (over || tick >= options.autotest.unwrap_or(0) * mech_sim::TICKS_PER_SECOND as u32) && !*done {
        *done = true;
        if let (true, Some(mission)) = (options.check, &sim.world.mission) {
            println!("check: {}", how_it_went(mission));
        }
        let run = stats.whole_run();
        println!("autotest: {} frames, {run}", run.frames);
        match online.and_then(|online| online.result()) {
            Some(result) => println!("autotest: tick {tick}, {result}"),
            None => println!("autotest: tick {tick}, checksum {:016x}", sim.world.checksum()),
        }
        if !options.check {
            exit.write(AppExit::Success);
        }
    }
}
