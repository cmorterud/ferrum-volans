//! The station that a blade cuts apart, as it is drawn: tells the art what is cut and what has broken away, and throws up
//! the fire where a blade is in the metal and where a piece of the arm is about to go.

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::combat::Combat;
use crate::look::{Look, Style};
use crate::menu;
use crate::scene::Sky;
use crate::sim::{Happened, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    places::halyard::{PARTS, Rending, Seam as Line},
};
use mech_sim::{EventKind, HALYARD_LEVEL as LEVEL, Objective, PAIRS, SEAM_PARTS, STAYS, STRAINS, Seam, TICKS_PER_SECOND, World};

/// How far behind the blade what it cut goes up.
const TRAILS: f32 = 110.0;
/// How often that is, in seconds.
const GOES_UP: f32 = 0.24;
/// The most blasts that wait for their turn.
const MOST: usize = 60;
/// Seconds after the duel until its end is seen from far off, from then until the arm splits, and what each further piece
/// of it takes.
const CUTS: f32 = 1.9;
const SPLITS: f32 = 1.1;
const EACH: f32 = 0.34;
/// Seconds after the duel until the words about how it ended.
pub const ENDS: f32 = 9.5;
/// From when to when, in seconds after the arm came free, that is seen from beside its neck. Nobody does anything meanwhile.
const BEHOLDS: std::ops::Range<f32> = 0.3..3.7;
/// For so many seconds the ends of the neck spit fire once it is through.
const SPITS: f32 = 26.0;
/// What was cut before anybody looked was cut this long ago, in ticks.
const LONG_AGO: u32 = 36_000;
/// The middle of the neck, where it is cut through.
const NECK: Vec3 = Vec3::new(0.0, LEVEL as f32, -300.0);

/// Since when what is broken is, in ticks.
#[derive(Resource, Default)]
struct Cuts {
    last_tick: u32,
    cut: Vec<[Option<u32>; PARTS]>,
    gone: Vec<Option<u32>>,
    /// Which pair of pieces each part of the spine lies on.
    pairs: Vec<usize>,
}

/// Blasts that wait for their turn: where, how large and when.
#[derive(Resource)]
pub struct Blasts {
    waiting: Vec<(Vec3, f32, f32)>,
    /// When the next one goes up behind each of the blades.
    next: [f32; 2],
    dice: Dice,
}

impl Blasts {
    /// One that goes up in so many seconds, in any mission.
    pub fn add(&mut self, at: Vec3, size: f32, when: f32) {
        if self.waiting.len() < MOST {
            self.waiting.push((at, size, when));
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Cuts>()
        .insert_resource(Blasts { waiting: Vec::new(), next: [0.0; 2], dice: Dice(29) })
        .add_systems(Update, tell.before(Draw::Art).before(Draw::Effects))
        .add_systems(Update, look_back.in_set(Draw::Camera).run_if(not(menu::on_stage).and_then(outside)))
        .add_systems(Update, (react, strain, grind, spit, split, burst).chain().in_set(Draw::Effects));
}

/// Seconds since the end of the arm is seen from far off, if it is.
fn since_outside(world: &World) -> Option<f32> {
    world.arm_goes().map(|ticks| ticks as f32 / TICKS_PER_SECOND as f32 - CUTS).filter(|since| *since >= 0.0)
}

/// Seconds since the arm came free, while everybody only watches that.
pub fn beholds(world: &World) -> Option<f32> {
    let since = world.tick - world.rend()?.parted?;
    let running = world.mission.as_ref()?.outcome.is_none();
    Some(since as f32 / TICKS_PER_SECOND as f32).filter(|since| running && BEHOLDS.contains(since))
}

pub fn is_outside(sim: &Sim) -> bool {
    since_outside(&sim.world).or(beholds(&sim.world)).is_some()
}

fn outside(sim: Res<Sim>) -> bool {
    is_outside(&sim)
}

/// When a pair of pieces goes in the end, in seconds from when that is seen from far off, if so many have gone before.
fn splits_at(pair: f32, gone: usize) -> f32 {
    SPLITS + EACH * (pair - gone as f32)
}

/// The lines that can be cut, for the art to lay its trenches along.
pub fn seams(world: &World) -> Vec<Line> {
    world.seams().iter().map(|seam| Line { from: vec3(seam.from), to: vec3(seam.to), out: vec3(seam.out) }).collect()
}

fn tell(sim: Res<Sim>, fixed: Res<Time<Fixed>>, mut cuts: ResMut<Cuts>, mut rending: ResMut<Rending>) {
    const { assert!(PARTS == SEAM_PARTS as usize) };
    let world = &sim.world;
    let Some(rend) = world.rend() else {
        if !cuts.cut.is_empty() {
            (*cuts, *rending) = default();
        }
        return;
    };
    let (tick, part) = (world.tick, fixed.overstep_fraction());
    if tick < cuts.last_tick {
        *cuts = default();
    }
    cuts.last_tick = tick;
    let since = if cuts.cut.is_empty() { tick.saturating_sub(LONG_AGO) } else { tick };
    cuts.cut.resize(rend.cut.len(), [None; PARTS]);
    for (since_when, bits) in cuts.cut.iter_mut().zip(rend.cut) {
        for (index, when) in since_when.iter_mut().enumerate() {
            *when = if bits >> index & 1 == 1 { when.or(Some(since)) } else { None };
        }
    }
    cuts.gone.resize(world.sections().len(), None);
    for (gone, (_, _, whole)) in cuts.gone.iter_mut().zip(world.standing_sections()) {
        *gone = if whole { None } else { gone.or(Some(since)) };
    }
    let seconds = |since: u32| ((tick - since) as f32 + part) / TICKS_PER_SECOND as f32;
    rending.cut = cuts.cut.iter().map(|line| line.map(|when| when.map_or(-1.0, seconds))).collect();
    rending.gone = cuts.gone.iter().map(|gone| gone.map(seconds)).collect();
    if cuts.pairs.is_empty() {
        let bounds: Vec<_> = (0..PAIRS).map(|pair| extent(world, pair * 2)).collect();
        let pair_at = |z: f32| bounds.iter().position(|(middle, half)| (z - middle.z).abs() <= half.z).unwrap_or(PAIRS - 1);
        let (from, to) = (vec3(world.seams()[0].from), vec3(world.seams()[0].to));
        cuts.pairs = (0..PARTS).map(|index| pair_at(from.lerp(to, (index as f32 + 0.5) / PARTS as f32).z)).collect();
    }
    rending.ends = since_outside(world);
    if let Some(since) = rending.ends {
        let since = since + part / TICKS_PER_SECOND as f32;
        // The last of it goes from the crown to the neck, and the trench flares up ahead of that.
        for (section, gone) in rending.gone.iter_mut().enumerate().take(STAYS) {
            let split = since - splits_at((section / 2).min(PAIRS) as f32, rend.gone);
            *gone = gone.or((split > 0.0).then_some(split));
        }
        for (index, age) in rending.cut[0].iter_mut().enumerate() {
            let flares = since + 0.9 - splits_at(index as f32 / PARTS as f32 * PAIRS as f32, rend.gone);
            if flares > 0.0 {
                *age = age.min(flares);
            }
        }
    }
    // The trench goes with what it is in.
    let rending = &mut *rending;
    for (age, pair) in rending.cut[0].iter_mut().zip(&cuts.pairs) {
        if rending.gone[pair * 2].is_some() {
            *age = -1.0;
        }
    }
    rending.parted = rend.parted.map(seconds);
    rending.stays = STAYS;
}

/// How far along a line a mech is as this frame shows it, and the way of the line.
fn along(seam: &Seam, at: Vec3) -> (f32, Vec3) {
    let (from, to) = (vec3(seam.from), vec3(seam.to));
    let way = (to - from).normalize();
    ((at - from).dot(way).clamp(0.0, from.distance(to)), way)
}

/// How a mech stands while its blade is in the metal: with its feet to the wall and its face to where it goes.
pub fn stands(world: &World, index: usize) -> Option<Quat> {
    let drag = world.rend()?.drags.get(index).copied().flatten()?;
    let seam = &world.seams()[drag.seam];
    let way = along(seam, Vec3::ZERO).1 * if drag.ahead { 1.0 } else { -1.0 };
    Some(Transform::default().looking_to(way, vec3(seam.out)).rotation)
}

/// What the words under the orders say, and whether it is urgent.
pub fn says(world: &World) -> Option<(String, bool)> {
    let rend = world.rend()?;
    if let Some(left) = rend.next_goes(&world.tuning) {
        let left = left.div_ceil(TICKS_PER_SECOND as u32);
        return Some((format!("the next piece goes in {}:{:02}", left / 60, left % 60), left <= 6));
    }
    let Objective::Sever(first, end) = world.mission.as_ref()?.goal()?.objective else { return None };
    let lines = first..end;
    if lines.len() > 1 {
        let left = lines.clone().filter(|&line| !rend.is_through(line)).count();
        return Some((format!("{left} of {} supports hold", lines.len()), false));
    }
    let share = rend.share(first).to_num::<f32>();
    Some((format!("{:.0}% cut", share * 100.0), false))
}

/// Where the lines are that still have to be cut: where to go into each of them from here.
pub fn marks(world: &World, me: Vec3) -> Vec<Vec3> {
    let goal = world.mission.as_ref().and_then(|mission| mission.goal());
    let (Some(rend), Some(Objective::Sever(first, end))) = (world.rend(), goal.map(|goal| goal.objective)) else {
        return Vec::new();
    };
    let left = (first..end).filter(|&line| !rend.is_through(line));
    let place = |line: usize| {
        let seam = &world.seams()[line];
        let (from, to) = (vec3(seam.from), vec3(seam.to));
        let whole = |index: &usize| rend.cut[line] >> index & 1 == 0;
        let at = |index: usize| from.lerp(to, (index as f32 + 0.5) / PARTS as f32);
        // The nearer end of what is left of it, and what is left ahead of a blade that is in there.
        let ends = [(0..PARTS).find(whole), (0..PARTS).rev().find(whole)].map(|index| at(index.unwrap_or(PARTS / 2)));
        ends.into_iter().min_by(|a, b| a.distance(me).total_cmp(&b.distance(me))).expect("it has two")
    };
    left.map(place).collect()
}

/// Where a section is, as the middle of it and half its size.
fn extent(world: &World, section: usize) -> (Vec3, Vec3) {
    let (mut min, mut max) = (Vec3::MAX, Vec3::MIN);
    for solid in world.sections()[section].solids() {
        (min, max) = (min.min(vec3(solid.min)), max.max(vec3(solid.max)));
    }
    ((min + max) / 2.0, (max - min) / 2.0)
}

/// Whether what stands here still has the station under it.
pub fn carries(rending: &Rending, world: &World, at: Vec3) -> bool {
    let under = |section: &usize| {
        let (middle, half) = extent(world, *section);
        (at - middle).xz().abs().cmple(half.xz()).all()
    };
    let gone = |section: usize| rending.gone.get(section).is_some_and(Option::is_some);
    world.rend().is_none() || (0..world.sections().len()).filter(under).any(|section| !gone(section))
}

/// How hard something shakes the view of whoever is at this place.
pub fn shakes(world: &World, event: &EventKind, at: Vec3) -> f32 {
    match event {
        EventKind::BladeBites { .. } => 0.35,
        EventKind::CutThrough { seam } => 0.7 * (1.0 - vec3(world.seams()[*seam].middle()).distance(at) / 900.0).max(0.0),
        EventKind::ArmParts => 1.0,
        EventKind::PairStrains { pair } => {
            let away = extent(world, pair * 2).0.lerp(extent(world, pair * 2 + 1).0, 0.5).distance(at);
            0.45 * (1.0 - away / 700.0).max(0.0)
        }
        _ => 0.0,
    }
}

/// Somewhere along one of the neck's four sides, as seen from its middle, and the way out from there.
fn round_the_neck(dice: &mut Dice) -> (Vec3, Vec3) {
    let along = dice.spread(1.0);
    match (dice.unit() * 4.0) as u32 {
        0 => (Vec3::new(along * 255.0, 230.0, 0.0), Vec3::Y),
        1 => (Vec3::new(along * 255.0, -230.0, 0.0), Vec3::NEG_Y),
        2 => (Vec3::new(330.0, along * 185.0, 0.0), Vec3::X),
        _ => (Vec3::new(-330.0, along * 185.0, 0.0), Vec3::NEG_X),
    }
}

/// A line that is through goes up along its whole length, and when the last of them is, so does all of the neck.
fn react(sim: Res<Sim>, fx: Res<Fx>, mut happened: MessageReader<Happened>, mut blasts: ResMut<Blasts>) {
    let (now, Blasts { waiting, dice, .. }) = (fx.now, &mut *blasts);
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::CutThrough { seam } => {
                let seam = &sim.world.seams()[seam];
                let (from, to, out) = (vec3(seam.from), vec3(seam.to), vec3(seam.out));
                let count = (from.distance(to) / 70.0).clamp(4.0, 12.0) as usize;
                for index in 0..count {
                    let at = from.lerp(to, (index as f32 + dice.unit()) / count as f32) + out * dice.range(0.0, 14.0);
                    waiting.push((at, dice.range(22.0, 46.0), now + dice.range(0.05, 0.7)));
                }
            }
            EventKind::ArmParts => {
                // All round the neck, and then out of the gap from the inside.
                for index in 0..46 {
                    let (at, out) = round_the_neck(dice);
                    let (at, size) = if index % 6 == 5 { (at * 0.45, 170.0) } else { (at + out * 12.0, 105.0) };
                    let when = now + 0.15 + index as f32 * 0.045 + dice.range(0.0, 0.12);
                    waiting.push((NECK + at + Vec3::Z * dice.spread(30.0), size * dice.range(0.55, 1.2), when));
                }
            }
            _ => {}
        }
    }
    let over = waiting.len().saturating_sub(MOST);
    waiting.drain(..over);
}

/// The next piece of the arm to go bursts along its edges, ever more often, until it does.
fn strain(time: Res<Time>, sim: Res<Sim>, fx: Res<Fx>, mut blasts: ResMut<Blasts>) {
    let world = &sim.world;
    let Some((rend, left)) = world.rend().and_then(|rend| Some((rend, rend.next_goes(&world.tuning)?))) else { return };
    if left > STRAINS || world.mission.as_ref().is_some_and(|mission| mission.outcome.is_some()) {
        return;
    }
    let near = 1.0 - left as f32 / STRAINS as f32;
    let Blasts { waiting, dice, .. } = &mut *blasts;
    let often = 1.5 + 7.0 * near * near;
    if dice.unit() > often * time.delta_secs() {
        return;
    }
    let section = rend.gone * 2 + usize::from(dice.unit() < 0.5);
    if section >= STAYS {
        return;
    }
    let (middle, half) = extent(world, section);
    // Along the joint to the next one, on top and outside, where it can be seen from there.
    let off = Vec3::new(dice.spread(1.0), if dice.unit() < 0.7 { 1.0 } else { dice.spread(1.0) }, dice.range(0.8, 1.0));
    waiting.push((middle + off * half, dice.range(9.0, 22.0) * (1.0 + near), fx.now));
}

/// Fire, scraps and drops of metal come out of both ends of the neck for a while.
fn spit(
    time: Res<Time>,
    sim: Res<Sim>,
    look: Res<Look>,
    rending: Res<Rending>,
    mut blasts: ResMut<Blasts>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
) {
    let Some(t) = rending.parted.filter(|t| *t < SPITS && look.shown == Style::Art) else { return };
    if since_outside(&sim.world).is_some() {
        return;
    }
    let (now, left) = (fx.now, 1.0 - t / SPITS);
    let Blasts { waiting, dice, .. } = &mut *blasts;
    let station = rending.station();
    let mut some = |rate: f32| (rate * left * left * time.delta_secs().min(0.05) + dice.unit()) as usize;
    let (drops, scraps, bursts) = (some(90.0), some(9.0), some(2.6));
    for index in 0..drops + scraps + bursts {
        // Somewhere along one of its four sides, at the arm's end or at the station's.
        let (at, out) = round_the_neck(dice);
        let ours = dice.unit() < 0.5;
        let at = NECK + at + out * dice.spread(16.0);
        let way = (dice.ball() * 0.7 + if ours { Vec3::NEG_Z } else { Vec3::Z } + out * 0.3).normalize_or(out);
        let (at, way) = if ours { (at, way) } else { (station.transform_point(at), station.rotation * way) };
        if index < drops {
            fx.puff(Puff {
                kind: if index % 3 == 0 { Kind::Glow } else { Kind::Streak },
                born: now,
                life: dice.range(0.8, 3.0),
                at,
                velocity: way * dice.range(14.0, 90.0),
                drag: 0.1,
                size: Vec2::new(dice.range(0.5, 1.9), 0.2),
                color: Vec3::new(7.0, 2.7, 0.6),
                hide: 0.0,
                seed: dice.unit(),
                weight: 0.0,
            });
        } else if index < drops + scraps {
            loose.throw(Thing::Chunk, at, way * dice.range(8.0, 34.0), dice.range(1.5, 6.0), dice.unit() < 0.3, now);
        } else {
            waiting.push((at, dice.range(10.0, 34.0), now));
        }
    }
}

/// In the end what is left of the arm opens along its trench, seen from far off.
fn split(sim: Res<Sim>, fx: Res<Fx>, mut blasts: ResMut<Blasts>, mut went: Local<usize>) {
    let world = &sim.world;
    let (Some(since), Some(rend)) = (since_outside(world), world.rend()) else {
        *went = 0;
        return;
    };
    let due = (rend.gone..=PAIRS).filter(|&pair| since > splits_at(pair as f32, rend.gone) - 0.12).count();
    let Blasts { waiting, dice, .. } = &mut *blasts;
    for pair in rend.gone + *went..rend.gone + due {
        // The last of them is the collar with what is left of the neck.
        let (middle, half) = extent(world, pair * 2);
        let last = pair == PAIRS;
        for index in 0..if last { 9 } else { 6 } {
            let off = Vec3::new(dice.spread(if last { 1.0 } else { 0.16 }), dice.range(0.2, 0.9), dice.spread(1.0));
            let size = if last { dice.range(140.0, 300.0) } else { dice.range(80.0, 190.0) };
            waiting.push((middle.with_x(0.0) + off * half, size, fx.now + index as f32 * 0.07 + dice.range(0.0, 0.08)));
        }
    }
    *went = due;
}

/// The camera is a few kilometres off at the end, and has all of it in view. It is close by when the arm comes free.
fn look_back(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let (parts, ends) = (beholds(&sim.world), since_outside(&sim.world));
    let Some(since) = parts.or(ends) else { return };
    let since = since + fixed.overstep_fraction() / TICKS_PER_SECOND as f32;
    let (mut transform, mut projection) = camera.into_inner();
    let (at, to, force) = if parts.is_some() {
        let at = NECK + Vec3::new(-960.0, 470.0, 520.0) + Vec3::new(-24.0, 10.0, 26.0) * since;
        (at, NECK + Vec3::new(0.0, -30.0, -40.0), 0.012 * (-since * 0.9).exp())
    } else {
        let at = NECK + Vec3::new(1_500.0, 760.0, 2_050.0) + Vec3::new(26.0, 9.0, 34.0) * since;
        let force = 0.006 * (since - SPLITS).clamp(0.0, 1.0) * (-(since - SPLITS).max(0.0) * 0.5).exp();
        (at, NECK + Vec3::new(0.0, -40.0, 560.0), force)
    };
    let shake = Quat::from_euler(EulerRot::YXZ, (since * 61.0).sin() * force, (since * 73.0).sin() * force, 0.0);
    *transform = Transform::from_translation(at).looking_at(to, Vec3::Y);
    transform.rotation *= shake;
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = 50_f32.to_radians();
    }
    sky.translation = at;
}

/// Everything that flies where a blade goes through metal at this speed.
fn grind(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    look: Res<Look>,
    mut blasts: ResMut<Blasts>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
) {
    let seconds = time.delta_secs().min(0.05);
    let Some(rend) = sim.world.rend() else { return };
    let now = fx.now;
    let Blasts { waiting, next, dice } = &mut *blasts;
    for (index, drag) in rend.drags.iter().enumerate() {
        let (Some(drag), Some(mech)) = (drag, shown.0.get(index)) else {
            next[index] = now + GOES_UP;
            continue;
        };
        let seam = &sim.world.seams()[drag.seam];
        let (far, way) = along(seam, mech.position);
        let (ahead, out) = (way * if drag.ahead { 1.0 } else { -1.0 }, vec3(seam.out));
        let side = ahead.cross(out);
        // The tip is a little behind the hand.
        let at = vec3(seam.from) + way * far - ahead * 9.0;
        let flicker = 0.85 + 0.3 * dice.unit();
        combat.flash(at + out * 9.0, Vec3::new(1.0, 0.6, 0.3), 1.1e8 * flicker, 0.05);
        if next[index] <= now {
            next[index] = now + GOES_UP * dice.range(0.7, 1.4);
            // Only where there is something cut already.
            let behind = if drag.ahead { far - TRAILS } else { far + TRAILS };
            if (0.0..vec3(seam.from).distance(vec3(seam.to))).contains(&behind) {
                let at = vec3(seam.from) + way * behind + out * 5.0 + side * dice.spread(9.0);
                waiting.push((at, dice.range(13.0, 27.0), now));
            }
        }
        if look.shown != Style::Art {
            continue;
        }
        fx.glow(at + out * 2.0, 9.0 * flicker, Vec3::new(7.0, 4.6, 2.6));
        fx.glow(at + out * 3.0, 34.0 * flicker, Vec3::new(0.9, 0.36, 0.1));
        let base = Puff {
            kind: Kind::Streak,
            born: now,
            life: 1.0,
            at,
            velocity: Vec3::ZERO,
            drag: 0.5,
            size: Vec2::ONE,
            color: Vec3::ONE,
            hide: 0.0,
            seed: 0.0,
            weight: 0.0,
        };
        let mut some = |rate: f32| (rate * seconds + dice.unit()) as usize;
        let (sparks, gobs, fires) = (some(420.0), some(46.0), some(34.0));
        // Sparks stand up out of the cut like the wake of a ship.
        for _ in 0..sparks {
            let to = if dice.unit() < 0.5 { -1.0 } else { 1.0 };
            let velocity =
                out * dice.range(40.0, 190.0) + side * to * dice.range(4.0, 74.0) + mech.velocity * dice.range(0.1, 0.62);
            fx.puff(Puff {
                at: at + ahead * dice.spread(4.0),
                velocity,
                life: dice.range(0.25, 1.1),
                size: Vec2::new(dice.range(0.14, 0.34), 0.06),
                color: Vec3::new(9.0, 4.6, 1.5),
                seed: dice.unit(),
                ..base
            });
        }
        // Drops of metal that go on glowing, and hang in the way of whoever comes back.
        for _ in 0..gobs {
            fx.puff(Puff {
                kind: Kind::Glow,
                at: at - ahead * dice.range(0.0, 14.0),
                velocity: out * dice.range(10.0, 60.0) + side * dice.spread(24.0) + mech.velocity * dice.range(0.0, 0.2),
                drag: 0.12,
                life: dice.range(1.2, 3.4),
                size: Vec2::new(dice.range(0.7, 2.1), 0.3),
                color: Vec3::new(6.5, 2.1, 0.45),
                seed: dice.unit(),
                ..base
            });
        }
        for _ in 0..fires {
            fx.puff(Puff {
                kind: Kind::Fire,
                at: at - ahead * dice.range(4.0, 26.0),
                velocity: out * dice.range(30.0, 95.0) + side * dice.spread(26.0) + mech.velocity * 0.18,
                drag: 1.6,
                life: dice.range(0.3, 0.75),
                size: Vec2::new(dice.range(2.0, 4.0), dice.range(9.0, 17.0)),
                color: Vec3::splat(1.2),
                hide: 0.7,
                seed: dice.unit(),
                ..base
            });
        }
    }
}

/// Whatever is due goes up.
fn burst(look: Res<Look>, mut blasts: ResMut<Blasts>, mut fx: ResMut<Fx>, mut combat: ResMut<Combat>) {
    let now = fx.now;
    let Blasts { waiting, dice, .. } = &mut *blasts;
    waiting.retain(|&(at, size, when)| {
        if when > now {
            // One from a fight before this one.
            return when < now + 10.0;
        }
        if look.shown == Style::Art {
            fx.explosion(at, size, dice);
        } else {
            combat.explode(at, size / 9.0, Vec3::new(1.0, 0.5, 0.2));
        }
        combat.flash(at, Vec3::new(1.0, 0.6, 0.3), 0.8e6 * size * size, 0.3);
        false
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::{MissionKind, Place};

    fn world() -> World {
        World::for_mission(MissionKind::Breakaway, default(), default(), default())
    }

    #[test]
    fn it_says_what_is_left_and_where() {
        let mut world = world();
        assert_eq!(says(&world), Some(("0% cut".into(), false)));
        let me = vec3(world.seams()[0].from);
        let first = marks(&world, me);
        assert!(first.len() == 1 && first[0].distance(me) < 40.0, "{first:?}");
        let mut pilot = mech_sim::Pilot::new(3);
        while world.rend().unwrap().cut[0].count_ones() < 32 {
            let input = pilot.think(&world);
            world.step(&[input, default()]);
            assert!(world.tick < 60 * 60, "it never cuts");
        }
        assert_eq!(says(&world), Some(("50% cut".into(), false)));
        let far = marks(&world, me)[0].distance(me);
        assert!(far > 600.0, "it goes on from there, and not {far} m away");
    }

    /// Which scripted run to have pictures of: when each goal is reached, and how it ends.
    #[test]
    #[ignore = "a tool: cargo test -p mech-app scripted_runs_along_the_station -- --ignored --nocapture"]
    fn scripted_runs_along_the_station() {
        std::thread::scope(|all| {
            for thread in 0..4 {
                all.spawn(move || (0..10).for_each(|run| println!("{}", follow(run * 4 + thread))));
            }
        });
    }

    fn follow(seed: u32) -> String {
        let fight = Fight::Mission(MissionKind::Breakaway);
        let tuning = crate::nerve::tuning(false);
        let mut sim = Sim::new(Place::Halyard, fight, tuning, &[default(); 2]).against(None, 0);
        let (mut pilot, mut goals) = (mech_sim::Pilot::new(seed), Vec::new());
        while sim.world.mission.as_ref().is_some_and(|mission| mission.outcome.is_none()) {
            let mut inputs = vec![pilot.think(&sim.world)];
            if sim.watching().is_some() || beholds(&sim.world).is_some() {
                let still = |mech: &mech_sim::Mech| mech_sim::Input { yaw: mech.aim_yaw, pitch: mech.aim_pitch, ..default() };
                inputs = sim.world.mechs.iter().map(still).collect();
            } else {
                inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1)));
            }
            sim.world.step(&inputs);
            if sim.world.events.iter().any(|event| matches!(event.kind, EventKind::GoalReached { .. })) {
                goals.push((sim.world.tick, sim.world.mechs[0].armor.to_num::<i32>()));
            }
        }
        format!("{seed}: {:?} at {}, goals at {goals:?}", sim.world.mission.as_ref().unwrap().outcome, sim.world.tick)
    }
}
