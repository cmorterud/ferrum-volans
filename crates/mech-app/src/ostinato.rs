//! The fortress that walks, as it is drawn: tells the art where its hull and each of its spars are between two
//! ticks, and raises the dust of its steps, the smoke of its funnels and all that comes down with it.

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::combat::Combat;
use crate::controls::Controls;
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
use mech_sim::{EventKind, FixtureKind, Frame, Gait, Giant, HEAVE_WARNS, MissionKind, Place, PropKind, TICKS_PER_SECOND, World};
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
/// What the ground throws up here.
const DUST: Vec3 = Vec3::new(0.36, 0.265, 0.2);
/// How strong its fire shows while it is only seen coming.
const SEEN_COMING: f32 = 0.24;

/// Seconds from the last blast to the words about how it ended: for whoever got away, who sees all of it, and for
/// whoever didn't.
pub const ENDS: (f32, f32) = (10.5, 5.5);
/// Seconds that fire breaks out of its hull for before all of it goes: enough to turn round.
const BREAKS: f32 = 0.95;
/// How long the player's view is turned back to it, and how fast.
const LOOKS_BACK: (f32, f32) = (9.0, 5.0);
/// How often something bursts on its hull while its fuse burns: at first, and in the end, in seconds.
const BURSTS: (f32, f32) = (0.85, 0.16);

/// Where all of it was in one tick.
#[derive(Clone)]
struct Pose {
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
    dice: Dice,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Stride>()
        .init_resource::<Walk>()
        .insert_resource(Smokes { funnels: 0.0, keel: 0.0, bursts: 0.0, waiting: Vec::new(), dice: Dice(83) })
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

fn tell(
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
    walk.wheels = stride.walked * 3.0 / WHEEL;
    walk.hatch = giant.is_none_or(|giant| !giant.hatch);
    walk.gate = giant.is_none_or(|giant| !giant.gate);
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
        EventKind::Groans => 0.45,
        EventKind::GiantDown { .. } | EventKind::GiantBlew { .. } | EventKind::Engulfed => 1.0,
        EventKind::Heaves | EventKind::ShakenOff => 0.8,
        _ => 0.0,
    }
}

impl Smokes {
    fn dust(&mut self, fx: &mut Fx, at: Vec3, velocity: Vec3, size: Vec2, life: f32, drag: f32) {
        let shade = self.dice.range(0.75, 1.15);
        fx.puff(Puff {
            kind: Kind::Smoke,
            born: fx.now,
            life: life * self.dice.range(0.8, 1.2),
            at,
            velocity,
            drag,
            size: size * self.dice.range(0.8, 1.2),
            color: DUST * shade,
            hide: 0.62,
            seed: self.dice.unit(),
            weight: 0.0,
        });
    }

    fn debris(&mut self, fx: &Fx, loose: &mut Loose, at: Vec3, count: u32, speed: f32, size: f32) {
        for _ in 0..count {
            let turn = self.dice.range(0.0, TAU);
            let out = Vec3::new(turn.cos(), self.dice.range(0.7, 1.8), turn.sin());
            let away = out * speed * self.dice.range(0.5, 1.0);
            loose.throw(Thing::Chunk, at + out * 12.0, away, size * self.dice.range(0.5, 1.3), false, fx.now);
        }
    }

    /// The ring that runs out over the ground, as fast as the one that hurts, and what stands up in its middle.
    fn step(&mut self, fx: &mut Fx, loose: &mut Loose, at: Vec3, reach: f32) {
        const SPEED: f32 = 105.0;
        for index in 0..44 {
            let turn = (index as f32 + self.dice.range(-0.3, 0.3)) / 44.0 * TAU;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let life = (reach - 24.0) / SPEED;
            self.dust(fx, at + out * 24.0 + Vec3::Y * 3.0, out * SPEED + Vec3::Y * 2.0, Vec2::new(8.0, 17.0), life, 0.0);
        }
        for _ in 0..26 {
            let turn = self.dice.range(0.0, TAU);
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let velocity = out * self.dice.range(26.0, 74.0) + Vec3::Y * self.dice.range(8.0, 44.0);
            self.dust(fx, at + out * 34.0 + Vec3::Y * 4.0, velocity, Vec2::new(13.0, 40.0), 3.4, 1.1);
        }
        self.debris(fx, loose, at, 16, 46.0, 3.4);
    }

    /// A house or a tower comes down in its own dust.
    fn come_down(&mut self, fx: &mut Fx, min: Vec3, max: Vec3) {
        let size = max - min;
        let wide = size.x.max(size.z);
        for index in 0..(size.y / 14.0).ceil().clamp(2.0, 12.0) as u32 {
            let share = Vec3::new(self.dice.unit(), index as f32 * 14.0 / size.y.max(28.0), self.dice.unit());
            let at = min + size * share;
            let velocity = self.dice.ball() * Vec3::new(20.0, 5.0, 20.0) + Vec3::Y * 4.0;
            self.dust(fx, at, velocity, Vec2::new(0.5, 1.3) * wide, 4.4, 0.8);
        }
    }

    /// Something long comes down between two places.
    fn crash(&mut self, fx: &mut Fx, loose: &mut Loose, from: Vec3, to: Vec3, size: f32) {
        let along = (to - from).normalize_or(Vec3::X);
        let side = along.cross(Vec3::Y);
        let count = (from.distance(to) / 13.0) as u32;
        for index in 0..count {
            let at = from.lerp(to, index as f32 / count as f32);
            for way in [side, -side] {
                let velocity = way * self.dice.range(24.0, 82.0) + Vec3::Y * self.dice.range(6.0, 40.0);
                self.dust(fx, at + way * 14.0 + Vec3::Y * 5.0, velocity, Vec2::new(0.35, 1.0) * size, 4.2, 0.9);
            }
            if index % 3 == 0 {
                self.debris(fx, loose, at, 3, 40.0, 3.2);
            }
        }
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
                    let turn = smokes.dice.range(0.0, TAU);
                    let out = Vec3::new(turn.cos(), 0.1, turn.sin());
                    let velocity = out * smokes.dice.range(4.0, 22.0) + Vec3::Y * 10.0;
                    smokes.dust(&mut fx, at + out * 32.0, velocity, Vec2::new(10.0, 26.0), 2.6, 0.8);
                }
            }
            EventKind::SparFell { from, to } => {
                smokes.crash(&mut fx, &mut loose, vec3(from), vec3(to), 62.0);
            }
            EventKind::PropBroken { prop, .. } => {
                let Some(solid) = sim.world.arena.props().get(prop).map(|prop| (prop.kind, prop.solid)) else { continue };
                let (kind, solid) = solid;
                if matches!(kind, PropKind::House | PropKind::Tower) {
                    smokes.come_down(&mut fx, vec3(solid.min), vec3(solid.max));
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
                    smokes.crash(&mut fx, &mut loose, from, from + Vec3::Z * 420.0, 92.0);
                }
                for end in [-1.0, 1.0] {
                    let from = at + Vec3::new(-60.0, 0.0, end * 215.0);
                    smokes.crash(&mut fx, &mut loose, from, from + Vec3::X * 120.0, 92.0);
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
            let side = Vec3::new(self.dice.spread(1.0), self.dice.spread(1.0), 0.0).normalize_or(Vec3::Y);
            let at = middle + side * Vec3::new(130.0, 110.0, 0.0) + Vec3::Z * along;
            self.waiting.push((at, self.dice.range(50.0, 90.0) * (1.0 + part), now + (BREAKS + 1.0) * part));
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
            let side = if smokes.dice.unit() < 0.5 { -1.0 } else { 1.0 };
            let own = Vec3::new(side * 118.0, smokes.dice.range(-110.0, 4.0), smokes.dice.range(-240.0, 240.0));
            smokes.waiting.push((pose.hull.transform_point(own), smokes.dice.range(16.0, 46.0) * (1.6 - left), now));
        }
    } else if giant.is_some() {
        // From the last goal once more.
        smokes.waiting.clear();
    }
    let Smokes { waiting, dice, .. } = smokes;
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
        let (dice, me) = (&mut smokes.dice, shown.player().position);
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
            let (born, size) = (fx.now, Vec2::new(11.0, 46.0) * smokes.dice.range(0.8, 1.2));
            fx.puff(Puff {
                kind: Kind::Smoke,
                born,
                life: smokes.dice.range(6.0, 8.0),
                at: pose.hull.transform_point(funnel),
                velocity: Vec3::new(14.0 + smokes.dice.spread(4.0), smokes.dice.range(24.0, 32.0), -10.0),
                drag: 0.12,
                size,
                color: Vec3::new(0.085, 0.07, 0.066),
                hide: 0.72,
                seed: smokes.dice.unit(),
                weight: 0.0,
            });
        }
    }
    let Some(giant) = &sim.world.giant else { return };
    if giant.gait == Gait::Drags && giant.speed > 1 && smokes.keel <= now {
        smokes.keel = now + 0.16;
        for side in [-1.0, 1.0] {
            let along = smokes.dice.range(-150.0, 215.0);
            let at = pose.hull.transform_point(Vec3::new(side * 34.0, 0.0, along)).with_y(3.0);
            let velocity = Vec3::new(side * smokes.dice.range(14.0, 36.0), smokes.dice.range(4.0, 14.0), 5.0);
            smokes.dust(&mut fx, at, velocity, Vec2::new(12.0, 34.0), 2.8, 0.7);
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
