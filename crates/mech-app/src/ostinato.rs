//! The fortress that walks, as it is drawn: tells the art where its hull and each of its spars are between two
//! ticks, and raises the dust of its steps, the smoke of its funnels and all that comes down with it.

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::cinema::{self, Plays, Scenery, Shot, smooth};
use crate::combat::Combat;
use crate::controls::Controls;
use crate::dust::Dust;
use crate::look::{Look, Style};
use crate::sim::{Happened, Shown, Sim, step, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    places::{
        fireball,
        outskirts::{STEPS, SWALLOWED, Walk},
    },
};
use mech_sim::{
    EventKind, FixtureKind, Frame, Gait, Giant, HEAVE_WARNS, MawPhase, MissionKind, Objective, Place, PropKind, TICKS_PER_SECOND,
    World,
};
use std::f32::consts::{PI, TAU};

/// How large the wheels are that haul its spars, in metres from the middle.
const WHEEL: f32 = 46.0;
/// How far over the middle of its shoe a spar's joint is.
const ANKLE: Vec3 = Vec3::new(0.0, 30.0, 0.0);
/// The mouths of its funnels, and the lamps along the edges of its deck, on the hull.
const FUNNELS: [Vec3; 3] = [Vec3::new(-38.0, 86.0, -226.0), Vec3::new(0.0, 106.0, -226.0), Vec3::new(38.0, 86.0, -226.0)];
const LAMPS: [Vec3; 8] = [
    Vec3::new(-112.0, 5.0, 240.0),
    Vec3::new(112.0, 5.0, 240.0),
    Vec3::new(-112.0, 5.0, 105.0),
    Vec3::new(112.0, 5.0, 105.0),
    Vec3::new(-112.0, 5.0, -60.0),
    Vec3::new(112.0, 5.0, -60.0),
    Vec3::new(-112.0, 5.0, -240.0),
    Vec3::new(112.0, 5.0, -240.0),
];
/// Seconds that the way out is shown for.
const FUSE_SHOT: f32 = 1.9;
/// The middle of its main gun, on the hull.
const GUN: Vec3 = Vec3::new(0.0, -66.0, 362.0);
/// What the ground throws up here.
pub(crate) const DUST: Vec3 = Vec3::new(0.36, 0.265, 0.2);
/// How strong its fire shows while it is only seen coming.
const SEEN_COMING: f32 = 0.24;

/// Seconds from the last blast to the words about how it ended: for whoever got away, who sees all of it, and for
/// whoever didn't.
pub const ENDS: (f32, f32) = (10.5, 5.5);
/// Seconds that fire breaks out of its hull for before all of it goes: enough to turn round.
pub const BREAKS: f32 = 0.95;
/// Ticks from when a leg breaks until it lies there, and from the last of them until the hull does.
pub const LIES_AFTER: u32 = 432;
pub const HULL_LIES_AFTER: u32 = 288;
/// How long the player's view is turned back to it, and how fast.
const LOOKS_BACK: (f32, f32) = (9.0, 5.0);
/// How often something bursts on its hull while its fuse burns: at first, and in the end, in seconds.
const BURSTS: (f32, f32) = (0.85, 0.16);

/// Where all of it was in one tick.
#[derive(Clone)]
pub(crate) struct Pose {
    hull: Transform,
    spars: Vec<[Transform; 2]>,
    /// How far round the plates about its furnace are, in turns.
    spin: f32,
}

/// Where the fortress is, for whatever is drawn on it.
#[derive(Resource, Default)]
pub struct Stride {
    now: Option<Pose>,
    before: Option<Pose>,
    /// Between the two, as this frame shows it.
    shown: Option<Pose>,
    last_tick: u32,
    /// How far it has walked, in metres, which turns its wheels.
    walked: f32,
    steps: Vec<Vec3>,
    /// How strong its fire is, the low one and the high one. It takes a moment to catch.
    jets: [f32; 2],
    /// Seconds since the hatch and the gate were blown open, or long ago.
    opened: [Option<f32>; 2],
}

#[derive(Resource)]
struct Smokes {
    /// When the next smoke comes out of the funnels and from under its keel, in seconds.
    funnels: f32,
    keel: f32,
    /// And the next burst on its hull.
    bursts: f32,
    /// Those that wait for their turn once it goes up: where, how large and when.
    waiting: Vec<(Vec3, f32, f32)>,
    dust: Dust,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Stride>()
        .init_resource::<Walk>()
        .insert_resource(Smokes {
            funnels: 0.0,
            keel: 0.0,
            bursts: 0.0,
            waiting: Vec::new(),
            dust: Dust { tint: DUST, dice: Dice(83) },
        })
        .add_systems(FixedUpdate, record.after(step))
        .add_systems(Update, tell.before(Draw::Art).before(Draw::Effects).before(Draw::Camera))
        .add_systems(Update, look_back.before(Draw::Camera))
        .add_systems(Update, (stir, smoke, shine, burst, engulf).chain().in_set(Draw::Effects));
}

fn placed(frame: &Frame) -> Transform {
    let turn = Mat3::from_cols_array_2d(&frame.axes.map(|axis| vec3(axis).to_array()));
    Transform::from_translation(vec3(frame.at)).with_rotation(Quat::from_mat3(&turn).normalize())
}

impl Pose {
    fn of(giant: &Giant) -> Self {
        Self {
            hull: placed(&giant.frame),
            spars: giant.spars.iter().map(|spar| spar.frames().each_ref().map(placed)).collect(),
            spin: f32::from(giant.spin) / 65_536.0,
        }
    }

    fn to(&self, next: &Self, part: f32) -> Self {
        let between = |a: &Transform, b: &Transform| Transform {
            translation: a.translation.lerp(b.translation, part),
            rotation: a.rotation.slerp(b.rotation, part),
            scale: Vec3::ONE,
        };
        let spars = self.spars.iter().zip(&next.spars).map(|(a, b)| [between(&a[0], &b[0]), between(&a[1], &b[1])]);
        // The short way round.
        let turned = (next.spin - self.spin + 0.5).rem_euclid(1.0) - 0.5;
        Self { hull: between(&self.hull, &next.hull), spars: spars.collect(), spin: self.spin + turned * part }
    }
}

/// Where a spar that was whole is, so many seconds after the fortress went up: it is thrown out to its own side, turns
/// over and over, and lies where it comes down.
fn thrown(shaft: &Transform, middle: Vec3, seconds: f32, index: usize) -> Transform {
    /// Things this large seem to fall slowly.
    const FALLS: f32 = 24.0;
    /// From its foot to its middle, along it.
    const HALF: Vec3 = Vec3::new(0.0, 386.0, 0.0);
    let t = (seconds - 0.55).max(0.0);
    if t == 0.0 {
        return *shaft;
    }
    let mut dice = Dice(index as u32 * 61 + 5);
    let center = shaft.transform_point(HALF);
    let out = (center - middle).with_y(0.0).normalize_or(Vec3::X);
    let velocity = out * dice.range(150.0, 215.0) + Vec3::Y * dice.range(125.0, 180.0);
    // Until it is on the ground.
    let up = velocity.y + (velocity.y.powi(2) + 2.0 * FALLS * (center.y - 20.0).max(0.0)).sqrt();
    let t = t.min(up / FALLS);
    let turn = Quat::from_axis_angle(out.cross(Vec3::Y), -dice.range(0.3, 0.52) * t);
    let rotation = turn * shaft.rotation;
    let center = center + velocity * t - Vec3::Y * FALLS * t * t / 2.0;
    Transform { translation: center - rotation * HALF, rotation, scale: Vec3::ONE }
}

impl Stride {
    /// Where something of the mission's stands on it, and how that is turned. Nothing for what stands on the ground.
    pub fn under(&self, world: &World, fixture: usize) -> Option<Transform> {
        let giant = world.giant.as_ref()?;
        let shown = self.shown.as_ref()?;
        let fixtures = world.fixtures();
        let this = fixtures.get(fixture)?;
        if this.kind == FixtureKind::Ankle {
            let before = fixtures[..fixture].iter().filter(|other| other.kind == FixtureKind::Ankle).count();
            return Some(*shown.spars.get(before)?.last()? * Transform::from_translation(ANKLE));
        }
        Some(shown.hull * Transform::from_translation(vec3(giant.frame.own(this.position))))
    }

    /// Whether there is one.
    pub fn stands(&self) -> bool {
        self.shown.is_some()
    }
}

fn record(sim: Res<Sim>, mut stride: ResMut<Stride>) {
    let world = &sim.world;
    let stride = &mut *stride;
    let pose = world.giant.as_ref().filter(|giant| giant.stands()).map(Pose::of);
    // From the start or from the last goal once more: it was put there, and didn't walk.
    let anew = world.tick <= stride.last_tick || stride.now.is_none();
    if world.tick < stride.last_tick {
        stride.steps.clear();
    }
    stride.last_tick = world.tick;
    stride.before = if anew { pose.clone() } else { stride.now.take() };
    if let (Some(before), Some(now)) = (&stride.before, &pose) {
        stride.walked += now.hull.translation.z - before.hull.translation.z;
    }
    stride.now = pose;
    for event in &world.events {
        if let EventKind::Footfall { at, .. } = event.kind {
            if stride.steps.len() == STEPS {
                stride.steps.remove(0);
            }
            stride.steps.push(vec3(at));
        }
    }
}

pub(crate) fn tell(
    time: Res<Time>,
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    mut stride: ResMut<Stride>,
    mut walk: ResMut<Walk>,
    mut stood: Local<Option<Pose>>,
) {
    let world = &sim.world;
    if world.arena.place != Place::Outskirts {
        if stride.shown.is_some() {
            (*stride, *walk) = default();
        }
        return;
    }
    let stride = &mut *stride;
    stride.shown = match (&stride.before, &stride.now, &world.giant) {
        (Some(before), Some(now), Some(_)) => Some(before.to(now, fixed.overstep_fraction())),
        (_, _, Some(giant)) => giant.stands().then(|| Pose::of(giant)),
        // Nobody fights here: it is only looked at, and stands where it starts.
        (_, _, None) => Some(
            stood
                .get_or_insert_with(|| {
                    let world = World::for_mission(MissionKind::Aftershock, default(), default(), default());
                    Pose::of(world.giant.as_ref().expect("that mission has it"))
                })
                .clone(),
        ),
    };
    walk.blast = None;
    if let (Some(giant), Some((middle, ticks, front))) = (&world.giant, world.giant_goes()) {
        let part = fixed.overstep_fraction();
        let seconds = (ticks as f32 + part) / TICKS_PER_SECOND as f32;
        let mut pose = Pose::of(giant);
        for (index, (spar, [shaft, _])) in giant.spars.iter().zip(&mut pose.spars).enumerate() {
            if spar.broke.is_none() {
                *shaft = thrown(shaft, vec3(middle), seconds - BREAKS, index);
            }
        }
        stride.shown = Some(pose);
        let seconds = seconds - BREAKS;
        walk.blast = (seconds > 0.0).then(|| fireball::Blast { middle: vec3(middle), seconds, front: front.to_num() });
    }
    let gone = walk.blast.is_some_and(|blast| blast.seconds > SWALLOWED);
    let burns = world.giant.as_ref().and_then(|giant| Some((usize::from(giant.high), giant.beams()?.1)));
    let ease = 1.0 - (-14.0 * time.delta_secs()).exp();
    for (index, strong) in stride.jets.iter_mut().enumerate() {
        let to = match burns {
            Some((which, true)) if which == index => 1.0,
            Some((which, false)) if which == index => SEEN_COMING,
            _ => 0.0,
        };
        *strong += (to - *strong) * ease;
    }
    let giant = world.giant.as_ref();
    walk.hull = stride.shown.as_ref().filter(|_| !gone).map(|pose| pose.hull);
    walk.spars = stride.shown.as_ref().map(|pose| pose.spars.clone()).unwrap_or_default();
    walk.spin = stride.shown.as_ref().map_or(0.0, |pose| pose.spin * TAU);
    walk.sunk = giant.map_or(0.0, |giant| giant.sunk.to_num());
    walk.wheels = stride.walked * 3.0 / WHEEL;
    walk.hatch = giant.is_none_or(|giant| !giant.hatch);
    walk.gate = giant.is_none_or(|giant| !giant.gate);
    for ((opened, shut), thrown) in stride.opened.iter_mut().zip([walk.hatch, walk.gate]).zip(&mut walk.thrown) {
        // What was open from the start of the fight is long gone.
        *opened = if shut { Some(0.0) } else { opened.map(|seconds| seconds + time.delta_secs()) };
        *thrown = opened.map_or(1.0e3, |seconds| 18.0 * seconds + 46.0 * seconds * seconds);
    }
    walk.jets = stride.jets;
    walk.steps.clone_from(&stride.steps);
}

/// What there is to say about it while the mission runs, and whether that is urgent: how far it still is from the city,
/// or how long until it goes up.
pub fn says(world: &World) -> (String, bool) {
    let Some(giant) = &world.giant else { return default() };
    if let Some(fuse) = giant.fuse {
        let left = u32::from(fuse).div_ceil(TICKS_PER_SECOND as u32);
        return (format!("it goes up in 0:{left:02}"), left <= 6);
    }
    let left = giant.left_to_go().to_num::<f32>();
    (format!("{:.0} m from the city", (left / 10.0).ceil() * 10.0), left < 300.0)
}

/// Whether the way into it is what there is to do.
fn is_open(world: &World) -> bool {
    world.mission.as_ref().and_then(|mission| mission.goal()).is_some_and(|goal| goal.objective == Objective::Enter)
}

/// What the camera shows of it by itself.
pub fn shot(world: &World) -> Option<Shot> {
    let giant = world.giant.as_ref()?;
    let mission = world.mission.as_ref()?;
    // The first foot that it lifts, seen from the street that it comes down in.
    if mission.goal == 0 && world.tick < 200 {
        let (index, spar) = giant.spars.iter().enumerate().find(|(_, spar)| spar.swing > 0)?;
        let (lands, to) = (f32::from(spar.swing) / TICKS_PER_SECOND as f32, vec3(spar.to));
        let view = move |scenery: &Scenery, since: f32| first_foot(scenery, index, to, since, lands);
        return Some(Shot {
            name: "the first foot",
            lasts: lands + 2.6,
            blends: [0.0; 2],
            plays: Plays::HandsOff,
            view: Box::new(view),
        });
    }
    let hands_off = |name, lasts, view: cinema::View| Some(Shot { name, lasts, blends: [0.0; 2], plays: Plays::HandsOff, view });
    let just = |tick: u32| world.tick.checked_sub(tick).is_some_and(|ticks| ticks < 20);
    // Its locks are gone, and the hatch falls in. Then its furnace is, and the gate is the only way out.
    if is_open(world) && world.tick - mission.since < 20 {
        return hands_off("the way in", 2.1, Box::new(hatch_falls));
    }
    let fuse = (world.tuning.giant_fuse.to_num::<f32>() * TICKS_PER_SECOND as f32) as u16;
    if giant.fuse.is_some_and(|left| fuse.saturating_sub(left) < 20) {
        return hands_off("the way out", FUSE_SHOT, Box::new(gate_flies));
    }
    // It goes down on its keel.
    if giant.gait != Gait::Walks {
        let down = giant.spars.iter().any(|spar| spar.broke.is_some_and(|broke| just(broke + 60)));
        let bow = vec3(giant.frame.at);
        return if down { hands_off("the hull comes down", 6.6, Box::new(move |_, since| hull_down(bow, since))) } else { None };
    }
    // One of its legs goes over: the first is seen from under it, the next from where its head lands.
    let gone = giant.spars.iter().filter(|spar| spar.broke.is_some()).count();
    let since = |ticks: u32| giant.spars.iter().position(|spar| spar.broke.is_some_and(|broke| just(broke + ticks)));
    let foot = |spar: usize| vec3(giant.spars[spar].foot).with_y(0.0);
    if let Some(index) = since(0).filter(|_| gone == 1) {
        let foot = foot(index);
        return hands_off("the first leg", 4.9, Box::new(move |scenery, since| leg_over(scenery, index, foot, since)));
    }
    if let Some(index) = since(150).filter(|_| gone == 2) {
        let foot = foot(index);
        return hands_off("the second leg", 5.6, Box::new(move |scenery, since| leg_lands(scenery, index, foot, since)));
    }
    // And then it turns on whoever did that.
    if matches!(giant.maw.phase, MawPhase::Opens(_)) {
        return hands_off("it turns on you", 2.3, Box::new(turns_on_you));
    }
    None
}

/// How high up a leg is, at so many meters along it.
fn up_the_leg(scenery: &Scenery, index: usize, far: f32) -> Option<Vec3> {
    Some(scenery.walk.spars.get(index)?[0].transform_point(Vec3::Y * far))
}

/// Up from the street: the joint gives way, all that stands on it leans over, and comes down over the camera.
fn leg_over(scenery: &Scenery, index: usize, foot: Vec3, since: f32) -> cinema::Frame {
    let side = if index < 3 { -1.0 } else { 1.0 };
    let eye = foot + Vec3::new(side * (205.0 + 6.0 * since), 6.0, 128.0);
    let up = smooth((since - 0.9) / 1.7);
    let joint = foot + Vec3::Y * 42.0;
    let at = joint.lerp(up_the_leg(scenery, index, 60.0 + 330.0 * up).unwrap_or(joint), up);
    cinema::Frame { eye, at, lens: 66.0, shakes: 0.75 * (-since * 1.3).exp() + 0.12 }
}

/// Where its head comes down, eight hundred meters out: it falls right at the camera.
fn leg_lands(scenery: &Scenery, index: usize, foot: Vec3, since: f32) -> cinema::Frame {
    let side = if index < 3 { -1.0 } else { 1.0 };
    let eye = foot + Vec3::new(side * 735.0, 6.0, 58.0);
    let head = up_the_leg(scenery, index, 700.0).unwrap_or(foot);
    // It is on the ground after so many seconds.
    let hit = since - 4.7;
    let shakes = if hit < 0.0 { 0.1 } else { (-hit * 1.6).exp() };
    cinema::Frame { eye, at: head.lerp(foot + Vec3::Y * 40.0, 0.2), lens: 64.0, shakes }
}

/// Into its barrel, from where it points: it swings round to the player, and its jaws come apart.
fn turns_on_you(scenery: &Scenery, since: f32) -> cinema::Frame {
    let me = scenery.shown.player().position;
    let gun = scenery.walk.hull.map_or(me + Vec3::Y * 200.0, |hull| hull.transform_point(GUN));
    let way = (me - gun).normalize_or(Vec3::Z);
    // Not straight down it, or it would have no length.
    let aside = way.cross(Vec3::Y).normalize_or(Vec3::X) * 0.24;
    let eye = gun + (way + aside).normalize() * (235.0 - 75.0 * smooth(since / 2.1));
    cinema::Frame { eye, at: gun, lens: 40.0, shakes: 0.16 + 0.2 * since }
}

/// Down on the hatch, which falls into the fire under it.
fn hatch_falls(scenery: &Scenery, since: f32) -> cinema::Frame {
    let hull = scenery.walk.hull.unwrap_or_default();
    let eye = hull.transform_point(Vec3::new(44.0, 196.0 - 9.0 * since, -24.0));
    let at = hull.transform_point(Vec3::new(0.0, 128.0 - 24.0 * smooth(since / 1.5), -88.0));
    cinema::Frame { eye, at, lens: 62.0, shakes: 0.6 * (-since * 1.4).exp() + 0.1 }
}

/// Past the furnace to the gate, which is blown out into the daylight.
fn gate_flies(scenery: &Scenery, since: f32) -> cinema::Frame {
    let hull = scenery.walk.hull.unwrap_or_default();
    let eye = hull.transform_point(Vec3::new(66.0, -84.0, 62.0 + 26.0 * since));
    let at = hull.transform_point(Vec3::new(0.0, -86.0, 236.0));
    cinema::Frame { eye, at, lens: 58.0, shakes: 0.8 * (-since * 0.9).exp() + 0.2 }
}

/// From the street ahead of it: it groans, sinks, and the dust of it comes down the street.
fn hull_down(bow: Vec3, since: f32) -> cinema::Frame {
    let eye = Vec3::new(-74.0, 8.0, bow.z + 545.0 + 5.0 * since);
    let sinks = smooth((since - 1.4) / 2.6);
    let at = Vec3::new(0.0, bow.y - 40.0 - (bow.y - 90.0) * sinks, bow.z + 200.0);
    let hit = since - 3.8;
    let shakes = if hit < 0.0 { 0.12 + 0.05 * since } else { (-hit * 1.1).exp() };
    cinema::Frame { eye, at, lens: 62.0, shakes }
}

/// From between the houses: up at the hull first, then down along the spar with its foot, and what that throws up goes over
/// the camera.
fn first_foot(scenery: &Scenery, index: usize, to: Vec3, since: f32, lands: f32) -> cinema::Frame {
    let foot = scenery.walk.spars.get(index).map_or(to, |[_, shoe]| shoe.translation);
    let hull = scenery.walk.hull.map_or(to + Vec3::Y * 330.0, |hull| hull.translation);
    let eye = to + Vec3::new(-to.x.signum() * 52.0, 5.0, 150.0 - 4.0 * since);
    let down = smooth(since / (lands * 0.8));
    // Up at it again once the dust is on its way.
    let up = smooth((since - lands - 0.7) / 1.9);
    let at = (hull - Vec3::Y * 40.0).lerp(foot + Vec3::Y * 34.0, down).lerp(hull + Vec3::new(0.0, -90.0, 120.0), up * 0.55);
    let past = since - lands - 0.12;
    let shakes = if past < 0.0 { 0.12 } else { (-past * 1.5).exp() };
    cinema::Frame { eye, at, lens: 64.0, shakes }
}

/// Whoever guards the hatch has been thrown off balance, and has no shield up.
pub fn guard_reels(world: &World) -> bool {
    let duel = world.mission.as_ref().and_then(|mission| mission.goal());
    duel.is_some_and(|goal| matches!(goal.objective, Objective::Beat(_)))
        && world.mechs[1].alive()
        && world.mechs[1].stagger_ticks > 12
}

/// It is about to heave, and the player stands on it.
pub fn jump_now(world: &World) -> bool {
    world.giant.as_ref().is_some_and(|giant| giant.carries(0) && giant.heave.is_some_and(|left| left <= HEAVE_WARNS))
}

/// How hard what it does shakes whoever is there.
pub fn shakes(world: &World, kind: &EventKind, from: Vec3) -> f32 {
    let near = |at: Vec3, reach: f32| (1.0 - at.distance(from) / reach).max(0.0);
    match *kind {
        // Each of its steps, from right across the town.
        EventKind::Footfall { at, .. } => 0.32 + 0.68 * near(vec3(at), 520.0).sqrt(),
        EventKind::SparBroke { spar } => {
            let at = world.giant.as_ref().map_or(from, |giant| vec3(giant.spars[spar].foot));
            0.4 + 0.5 * near(at, 700.0)
        }
        EventKind::SparFell { from: foot, to } => 0.5 + 0.5 * near(vec3(foot).midpoint(vec3(to)), 900.0).sqrt(),
        EventKind::MawOpens => 0.4,
        EventKind::MawFires => 0.9,
        EventKind::MawCarves { at, .. } => 0.2 + 0.5 * near(vec3(at), 320.0),
        EventKind::Groans => 0.45,
        EventKind::GiantDown { .. } | EventKind::GiantBlew { .. } | EventKind::Engulfed => 1.0,
        EventKind::Heaves | EventKind::ShakenOff => 0.8,
        _ => 0.0,
    }
}

impl Smokes {
    /// The ring that runs out over the ground, as fast as the one that hurts, and what stands up in its middle.
    fn step(&mut self, fx: &mut Fx, loose: &mut Loose, at: Vec3, reach: f32) {
        const SPEED: f32 = 105.0;
        for index in 0..44 {
            let turn = (index as f32 + self.dust.dice.range(-0.3, 0.3)) / 44.0 * TAU;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let life = (reach - 24.0) / SPEED;
            self.dust.puff(fx, at + out * 24.0 + Vec3::Y * 3.0, out * SPEED + Vec3::Y * 2.0, Vec2::new(8.0, 17.0), life, 0.0);
        }
        for _ in 0..26 {
            let turn = self.dust.dice.range(0.0, TAU);
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let velocity = out * self.dust.dice.range(26.0, 74.0) + Vec3::Y * self.dust.dice.range(8.0, 44.0);
            self.dust.puff(fx, at + out * 34.0 + Vec3::Y * 4.0, velocity, Vec2::new(13.0, 40.0), 3.4, 1.1);
        }
        self.dust.debris(fx, loose, at, 16, 46.0, 3.4);
    }
}

/// What it does is seen to.
fn stir(
    sim: Res<Sim>,
    look: Res<Look>,
    mut happened: MessageReader<Happened>,
    mut smokes: ResMut<Smokes>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
) {
    if look.shown != Style::Art {
        happened.clear();
        return;
    }
    let smokes = &mut *smokes;
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::Footfall { at, .. } => {
                smokes.step(&mut fx, &mut loose, vec3(at), sim.world.tuning.step_reach.to_num());
            }
            EventKind::SparLifts { spar } => {
                // Earth that falls off it.
                let Some(giant) = &sim.world.giant else { continue };
                let at = vec3(giant.spars[spar].foot);
                for _ in 0..12 {
                    let turn = smokes.dust.dice.range(0.0, TAU);
                    let out = Vec3::new(turn.cos(), 0.1, turn.sin());
                    let velocity = out * smokes.dust.dice.range(4.0, 22.0) + Vec3::Y * 10.0;
                    smokes.dust.puff(&mut fx, at + out * 32.0, velocity, Vec2::new(10.0, 26.0), 2.6, 0.8);
                }
            }
            EventKind::SparFell { from, to } => {
                smokes.dust.crash(&mut fx, &mut loose, vec3(from), vec3(to), 62.0);
            }
            EventKind::PropBroken { prop, .. } => {
                let Some(solid) = sim.world.arena.props().get(prop).map(|prop| (prop.kind, prop.solid)) else { continue };
                let (kind, solid) = solid;
                if matches!(kind, PropKind::House | PropKind::Tower) {
                    smokes.dust.come_down(&mut fx, vec3(solid.min), vec3(solid.max));
                }
            }
            // The hatch falls in, and what burns under it comes up the shaft.
            EventKind::GoalReached { .. } if is_open(&sim.world) => {
                let Some(giant) = &sim.world.giant else { continue };
                let hull = placed(&giant.frame);
                let now = fx.now;
                for step in 0..26 {
                    let dice = &mut smokes.dust.dice;
                    let at =
                        hull.transform_point(Vec3::new(dice.spread(17.0), dice.range(30.0, 110.0), -90.0 + dice.spread(17.0)));
                    fx.puff(Puff {
                        kind: Kind::Fire,
                        born: now + 0.35 + step as f32 * 0.05,
                        life: dice.range(0.6, 1.2),
                        at,
                        velocity: Vec3::Y * dice.range(50.0, 120.0) + dice.ball() * 9.0,
                        drag: 0.8,
                        size: Vec2::new(8.0, dice.range(20.0, 34.0)),
                        color: Vec3::splat(1.25),
                        hide: 0.85,
                        seed: dice.unit(),
                        weight: 0.0,
                    });
                }
                for lock in [Vec3::new(-24.0, 137.0, -66.0), Vec3::new(24.0, 137.0, -66.0), Vec3::new(0.0, 137.0, -114.0)] {
                    fx.explosion(hull.transform_point(lock), 13.0, &mut smokes.dust.dice);
                }
            }
            EventKind::GiantBlew { at } => {
                let now = fx.now;
                smokes.last_bursts(vec3(at), now);
            }
            EventKind::GiantDown { at } => {
                let at = vec3(at).with_y(0.0);
                for side in [-1.0, 1.0] {
                    let from = at + Vec3::new(side * 70.0, 0.0, -210.0);
                    smokes.dust.crash(&mut fx, &mut loose, from, from + Vec3::Z * 420.0, 92.0);
                }
                // A wall of dust goes out ahead of it, down every street.
                for step in 0..46 {
                    let dice = &mut smokes.dust.dice;
                    let across = (step as f32 / 45.0 - 0.5) * 2.0;
                    let from = at + Vec3::new(across * 120.0, 6.0, 225.0 + dice.range(0.0, 60.0));
                    let fast = Vec3::new(across * 90.0, dice.range(2.0, 12.0), dice.range(110.0, 190.0));
                    smokes.dust.puff(&mut fx, from, fast, Vec2::new(22.0, 74.0), 4.6, 0.36);
                }
                for end in [-1.0, 1.0] {
                    let from = at + Vec3::new(-60.0, 0.0, end * 215.0);
                    smokes.dust.crash(&mut fx, &mut loose, from, from + Vec3::X * 120.0, 92.0);
                }
            }
            _ => {}
        }
    }
}

impl Smokes {
    /// Fire breaks out of its hull on all sides, until the great blast has swallowed that.
    fn last_bursts(&mut self, middle: Vec3, now: f32) {
        self.waiting.clear();
        for index in 0..34 {
            let part = index as f32 / 34.0;
            let along = 60.0 + if index % 2 == 0 { 1.0 } else { -1.0 } * (60.0 + 240.0 * part);
            let side = Vec3::new(self.dust.dice.spread(1.0), self.dust.dice.spread(1.0), 0.0).normalize_or(Vec3::Y);
            let at = middle + side * Vec3::new(130.0, 110.0, 0.0) + Vec3::Z * along;
            self.waiting.push((at, self.dust.dice.range(50.0, 90.0) * (1.0 + part), now + (BREAKS + 1.0) * part));
        }
    }
}

/// Whoever got away sees it go: their view is turned round to it for a moment, and is their own again after that.
fn look_back(time: Res<Time>, sim: Res<Sim>, shown: Res<Shown>, mut controls: ResMut<Controls>) {
    let Some((middle, ticks, _)) = sim.world.giant_goes().filter(|_| sim.player().alive() && !controls.scripted) else { return };
    if ticks as f32 / TICKS_PER_SECOND as f32 > LOOKS_BACK.0 {
        return;
    }
    // At the cloud over it, and not at the ground, and on up with that.
    let rises = (ticks as f32 / TICKS_PER_SECOND as f32 - 2.0).max(0.0) * 62.0;
    let way = vec3(middle) + Vec3::Y * (90.0 + rises) - shown.player().position;
    let to = (-way.x).atan2(-way.z);
    let ease = 1.0 - (-LOOKS_BACK.1 * time.delta_secs()).exp();
    let turn = (to - controls.yaw + PI).rem_euclid(TAU) - PI;
    controls.yaw = (controls.yaw + turn * ease).rem_euclid(TAU);
    controls.pitch += (way.y.atan2(way.xz().length()) - controls.pitch) * ease;
}

/// Light bursts out of it before the fire does, and then everything glows.
fn shine(look: Res<Look>, walk: Res<Walk>, mut fx: ResMut<Fx>, mut combat: ResMut<Combat>) {
    /// Seconds that the lances of light last, and how many there are.
    const LANCES: (f32, usize) = (1.3, 30);
    let Some(blast) = walk.blast.filter(|_| look.shown == Style::Art) else { return };
    let t = blast.seconds;
    if t < LANCES.0 {
        let strong = (t / 0.1).min(1.0) * (1.0 - t / LANCES.0);
        for index in 0..LANCES.1 {
            let mut dice = Dice(index as u32 * 53 + 11);
            let way = dice.ball().normalize_or(Vec3::Y);
            let way = way.with_y(way.y.abs());
            let long = (t - dice.range(0.0, 0.4)).max(0.0) * dice.range(1_100.0, 2_400.0);
            if long > 0.0 {
                let color = Vec3::new(5.0, 3.2, 1.7) * strong;
                fx.streak(blast.middle, blast.middle + way * long.min(1_700.0), dice.range(3.0, 10.0), color);
            }
        }
    }
    let glow = (t / 0.2).min(1.0) * (-t * 0.6).exp();
    if glow > 0.01 {
        fx.glow(blast.middle + Vec3::Y * 90.0 * t, 1_100.0 + 700.0 * t, Vec3::new(1.4, 0.56, 0.17) * glow);
        combat.flash(blast.middle + Vec3::Y * 320.0, Vec3::new(1.0, 0.56, 0.24), 4.0e10 * glow, 0.06);
    }
}

/// What bursts on its hull: now and then while its fuse burns, ever more often, and then all of that at once.
fn burst(
    sim: Res<Sim>,
    look: Res<Look>,
    stride: Res<Stride>,
    mut smokes: ResMut<Smokes>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
) {
    let now = fx.now;
    let smokes = &mut *smokes;
    let giant = sim.world.giant.as_ref().filter(|giant| giant.stands());
    if let (Some(fuse), Some(pose)) = (giant.and_then(|giant| giant.fuse), &stride.shown) {
        let whole = sim.world.tuning.giant_fuse.to_num::<f32>();
        let left = (f32::from(fuse) / TICKS_PER_SECOND as f32 / whole).clamp(0.0, 1.0);
        if smokes.bursts <= now {
            smokes.bursts = now + BURSTS.1 + (BURSTS.0 - BURSTS.1) * left;
            let side = if smokes.dust.dice.unit() < 0.5 { -1.0 } else { 1.0 };
            let own = Vec3::new(side * 118.0, smokes.dust.dice.range(-110.0, 4.0), smokes.dust.dice.range(-240.0, 240.0));
            smokes.waiting.push((pose.hull.transform_point(own), smokes.dust.dice.range(16.0, 46.0) * (1.6 - left), now));
        }
    } else if giant.is_some() {
        // From the last goal once more.
        smokes.waiting.clear();
    }
    let Smokes { waiting, dust: Dust { dice, .. }, .. } = smokes;
    waiting.retain(|&(at, size, when)| {
        if when > now {
            return true;
        }
        if look.shown == Style::Art {
            fx.explosion(at, size, dice);
            let far = (size / 50.0).max(0.6);
            for _ in 0..3 {
                let away = (dice.ball() + Vec3::Y * 0.5) * dice.range(40.0, 110.0) * far;
                loose.throw(Thing::Shard, at + dice.ball() * 9.0 * far, away, dice.range(3.0, 7.0) * far.sqrt(), true, fx.now);
            }
        } else {
            combat.explode(at, size / 4.0, Vec3::new(2.8, 1.4, 0.6));
        }
        combat.flash(at, Vec3::new(1.0, 0.6, 0.28), 6.0e5 * size * size, 0.5);
        false
    });
}

/// Flames tear past whoever the front of the blast goes over, and embers are left in the air.
fn engulf(
    mut happened: MessageReader<Happened>,
    look: Res<Look>,
    walk: Res<Walk>,
    shown: Res<Shown>,
    mut smokes: ResMut<Smokes>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
) {
    for Happened(event) in happened.read() {
        let Some(blast) = walk.blast.filter(|_| matches!(event.kind, EventKind::Engulfed) && look.shown == Style::Art) else {
            continue;
        };
        let (dice, me) = (&mut smokes.dust.dice, shown.player().position);
        let out = (me - blast.middle).with_y(0.0).normalize_or(Vec3::Z);
        let side = out.cross(Vec3::Y);
        for index in 0..80 {
            let at = me - out * dice.range(30.0, 230.0) + side * dice.spread(90.0) + Vec3::Y * dice.range(-40.0, 70.0);
            let born = fx.now + index as f32 * 0.016;
            fx.puff(Puff {
                kind: Kind::Fire,
                born,
                life: dice.range(0.35, 0.8),
                at,
                velocity: out * dice.range(260.0, 620.0) + dice.ball() * 60.0,
                drag: 0.4,
                size: Vec2::new(dice.range(8.0, 16.0), dice.range(26.0, 56.0)),
                color: Vec3::splat(1.2),
                hide: 0.8,
                seed: dice.unit(),
                weight: 0.0,
            });
        }
        for _ in 0..26 {
            let at = me - out * dice.range(60.0, 420.0) + side * dice.spread(260.0) + Vec3::Y * dice.range(60.0, 260.0);
            loose.throw(Thing::Shard, at, out * dice.range(30.0, 120.0) + dice.ball() * 20.0, dice.range(1.5, 5.0), true, fx.now);
        }
    }
}

/// What goes on for as long as it walks: the smoke of its funnels, the dust under its keel once it drags, and the lamps
/// that warn of a heave.
fn smoke(
    time: Res<Time>,
    sim: Res<Sim>,
    look: Res<Look>,
    stride: Res<Stride>,
    view: Single<&Transform, With<ChaseCamera>>,
    mut smokes: ResMut<Smokes>,
    mut fx: ResMut<Fx>,
) {
    let stands = sim.world.giant.as_ref().is_none_or(Giant::stands);
    let Some(pose) = stride.shown.as_ref().filter(|_| stands && look.shown == Style::Art) else { return };
    let (now, smokes) = (time.elapsed_secs(), &mut *smokes);
    if smokes.funnels <= now {
        smokes.funnels = now + 0.42;
        for funnel in FUNNELS {
            let (born, size) = (fx.now, Vec2::new(11.0, 46.0) * smokes.dust.dice.range(0.8, 1.2));
            fx.puff(Puff {
                kind: Kind::Smoke,
                born,
                life: smokes.dust.dice.range(6.0, 8.0),
                at: pose.hull.transform_point(funnel),
                velocity: Vec3::new(14.0 + smokes.dust.dice.spread(4.0), smokes.dust.dice.range(24.0, 32.0), -10.0),
                drag: 0.12,
                size,
                color: Vec3::new(0.085, 0.07, 0.066),
                hide: 0.72,
                seed: smokes.dust.dice.unit(),
                weight: 0.0,
            });
        }
    }
    let Some(giant) = &sim.world.giant else { return };
    if giant.gait == Gait::Drags && giant.speed > 1 && smokes.keel <= now {
        smokes.keel = now + 0.16;
        for side in [-1.0, 1.0] {
            let along = smokes.dust.dice.range(-150.0, 215.0);
            let at = pose.hull.transform_point(Vec3::new(side * 34.0, 0.0, along)).with_y(3.0);
            let velocity = Vec3::new(side * smokes.dust.dice.range(14.0, 36.0), smokes.dust.dice.range(4.0, 14.0), 5.0);
            smokes.dust.puff(&mut fx, at, velocity, Vec2::new(12.0, 34.0), 2.8, 0.7);
        }
    }
    // They blink ever faster until it comes.
    if let Some(left) = giant.heave.filter(|left| *left <= HEAVE_WARNS) {
        let left = f32::from(left) / TICKS_PER_SECOND as f32;
        let on = ((left * left * 2.2).fract() < 0.55) || left < 0.12;
        for lamp in LAMPS {
            let at = pose.hull.transform_point(lamp);
            let size = 7.0_f32.max(at.distance(view.translation) * 0.02);
            if on {
                fx.glow(at, size * 2.4, Vec3::new(1.5, 0.34, 0.04));
                fx.glow(at, size * 0.8, Vec3::new(5.0, 2.2, 0.6));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is drawn is where the simulation has it, and between two ticks nothing jumps.
    #[test]
    fn it_is_drawn_where_it_is() {
        let mut world = World::for_mission(MissionKind::Aftershock, default(), default(), default());
        let mut before = Pose::of(world.giant.as_ref().unwrap());
        for _ in 0..900 {
            world.step(&[default(), default()]);
            let giant = world.giant.as_ref().unwrap();
            let now = Pose::of(giant);
            let half = before.to(&now, 0.5);
            assert!(half.hull.translation.distance(now.hull.translation) < 1.0);
            for (index, spar) in giant.spars.iter().enumerate() {
                let foot = now.spars[index][1].transform_point(Vec3::ZERO);
                assert!(foot.distance(vec3(spar.foot)) < 0.05, "spar {index}");
                assert!(half.spars[index][0].translation.distance(now.spars[index][0].translation) < 4.0, "spar {index}");
            }
            before = now;
        }
    }
}
