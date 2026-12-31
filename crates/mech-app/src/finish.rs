//! The cut that ends somebody, when the player makes it or takes it. It is seen coming (foresee.rs), so time slows down
//! before the blade lands: the camera turns to the two of them, the blade goes through, and the mech comes apart along
//! exactly the way it went. The simulation only runs slower. All else here is only drawn.
//!
//! The fight itself has no such moment. The two pass each other at hundreds of meters a second, and a strike
//! reaches far past the blade. So for that moment whoever strikes is drawn where the blade does go through.
//!
//! Whoever strikes never stops for any of it. They still close in as the blade comes round, the body turns ahead of
//! the arm, and both carry on past what they cut. So everything they do is one curve over [`Cut::since`], which runs
//! on from before the blade lands to after it.

use crate::Options;
use crate::camera::ChaseCamera;
use crate::chain::Chains;
use crate::controls::Controls;
use crate::foresee::{CutDown, Foresees};
use crate::look::{Look, Style};
use crate::sim::{PLAYER, Shown, Sim};
use crate::view_tuning::ViewTuning;
use bevy::prelude::*;
use mech_art::blade::{Slash, Swing, severs_at};
use mech_art::fx::Fx;
use mech_art::loose::Loose;
use mech_art::severed::Slowly;
use mech_art::slice::Plane;
use mech_sim::{Strike, TICKS_PER_SECOND};
use mech_sound::Sound;
use std::sync::Arc;

/// Seconds of a clock on the wall from when it slows down until the blade lands, and that the blade is then on its way
/// through for.
const LEAD: f32 = 0.6;
const STROKE: f32 = 0.5;
/// The same for a cut that nobody saw coming, which has landed already.
const SHORT: f32 = 0.2;
/// It lands with a tick of the fight, which may be this late.
const LATE: f32 = 0.1;
/// The blade starts on its way round so long before it lands, and takes this long for it. It is still being drawn back
/// then, this much further than where a stroke begins and until so long before it lands, so that it never hangs still.
const TURNS: f32 = 0.31;
const ROUND: f32 = 1.0;
const DRAWN: f32 = 0.2;
const DRAWS: f32 = 0.16;
/// How long the body is ahead of the arm.
const LEADS: f32 = 0.13;
/// How far the whole mech turns with the blade, to each side, in degrees.
const WHEELS: f32 = 26.0;
/// How fast it still closes in as the blade goes through, in meters a second, and when it is where the scene has it.
const GLIDES: f32 = 13.0;
const THERE: f32 = 0.4;
/// Seconds for which it hangs there after that, with the cut glowing, for which the halves slide apart, and for which
/// it is still slow after what is left of it has gone up.
const HANGS: f32 = 0.3;
const SLIDES: f32 = 1.1;
const BURSTS: f32 = 0.35;
/// Seconds in which everything is back to its usual speed, and the camera with it.
const BACK: f32 = 0.5;
/// Seconds from when it lands until whoever struck picks up speed again, and that they take to be past what they cut.
const PICKS_UP: f32 = 0.36;
const LEAVES: f32 = 1.4;
/// How far round it they go, in meters.
const WIDE: f32 = 46.0;
/// How fast the simulation runs while the blade goes through, and while the halves slide apart.
const SLOWEST: f32 = 0.06;
const SLOW: f32 = 0.3;
/// How far apart the two are drawn, in meters: what is cut is halfway up the blade then.
const APART: (f32, f32) = (12.5, 14.5);
/// The middle of a mech, and the shoulder that the blade swings from, above its feet.
const MIDDLE: f32 = 9.8;
const SHOULDER: f32 = 12.4;
/// How far off the camera is.
const FAR: f32 = 38.0;
/// It never gets nearer than this to the middle of whoever struck.
const CLOSEST: f32 = 20.0;
/// How far a cut slants after a lunge and after a sweep, in degrees.
const LUNGE_SLANTS: f32 = 38.0;
const SWEEP_SLANTS: f32 = 14.0;
/// The same for the second and the third of three lunges in a row. The second one comes from below.
const BACK_SLANTS: f32 = -26.0;
const OVER_SLANTS: f32 = 48.0;

/// The one that is being shown.
#[derive(Resource, Default)]
pub struct Finish(Option<Cut>);

struct Cut {
    of: CutDown,
    /// Seconds since it slowed down, on a clock on the wall that stops with the game, and how long that has waited for
    /// a blade that is late.
    clock: f32,
    waited: f32,
    /// How long before it lands that began.
    lead: f32,
    /// Seconds of the fight from there until it lands, and whether it did.
    ahead: f32,
    landed: bool,
    /// The tick that it was last seen at. A fight that starts over has none of this.
    tick: u32,
    scene: Scene,
    /// Where the camera is, and the way that whoever strikes leaves.
    views: Option<(Vec3, Leaves)>,
    /// How many of its sounds have been heard.
    heard: u8,
    /// How much room there is for what is cut off to fly the way the blade goes, from 0 to 1.
    room: f32,
}

/// The way from where somebody strikes to where they come to a stop.
#[derive(Clone, Copy, Debug, Default)]
struct Leaves {
    beyond: Vec3,
    /// How far, and to where, it bends from the straight line.
    round: Vec3,
}

impl Leaves {
    /// The ways to leave `scene`, the best one first. `aside` is the side that the camera isn't on.
    fn all(scene: &Scene, aside: Vec3) -> impl Iterator<Item = Self> {
        let (from, on) = (scene.from, scene.ahead.with_y(0.0));
        // Round what comes apart, or with something in the way there up and over it.
        let round = move |far: f32| Self { beyond: from + on * (APART.0 + far) + aside * far * 0.5, round: aside * WIDE };
        let over = move |high: f32| Self { beyond: from + on * 8.0 + Vec3::Y * high, round: Vec3::ZERO };
        [24.0, 30.0, 17.0, 11.0].into_iter().map(round).chain([30.0, 24.0].map(over))
    }

    fn at(&self, from: Vec3, past: f32) -> Vec3 {
        from.lerp(self.beyond, past) + self.round * past * (1.0 - past)
    }
}

/// Where the two are for this, and how the blade goes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scene {
    /// The feet of whoever strikes.
    from: Vec3,
    /// What is in the middle of the cut.
    middle: Vec3,
    /// From the shoulder to there, and to the side that the blade comes from.
    ahead: Vec3,
    across: Vec3,
}

impl Scene {
    /// `slash` is how the lunge ends, if it is one.
    fn of(cut: &CutDown, slash: Slash) -> Self {
        let flat = (cut.at - cut.from).with_y(0.0);
        let level = flat.normalize_or(Vec3::X);
        let from = cut.at - level * flat.length().clamp(APART.0, APART.1) + Vec3::Y * (cut.from.y - cut.at.y).clamp(-4.0, 5.0);
        let middle = cut.at + Vec3::Y * MIDDLE;
        let ahead = (middle - from - Vec3::Y * SHOULDER).normalize();
        let right = ahead.cross(Vec3::Y).normalize();
        let up = right.cross(ahead);
        // Along the way that the arm is drawn back for.
        let (side, slants) = match (cut.strike, slash) {
            (Some(Strike::Sweep), _) => (-right, SWEEP_SLANTS),
            (_, Slash::Down) => (right, LUNGE_SLANTS),
            (_, Slash::Back) => (-right, BACK_SLANTS),
            (_, Slash::Over) => (-right, OVER_SLANTS),
        };
        let slants = slants.to_radians();
        Self { from, middle, ahead, across: side * slants.cos() + up * slants.sin() }
    }

    fn plane(&self) -> Plane {
        let out = self.ahead.cross(self.across).normalize();
        Plane::new(self.middle, if out.y < 0.0 { -out } else { out })
    }

    /// The shoulder that the blade swings from, this many seconds after it lands. It moves within the cut.
    fn shoulder(&self, since: f32) -> Vec3 {
        self.from + Vec3::Y * SHOULDER + self.ahead * GLIDES * (since - THERE)
    }

    /// How many seconds after it lands the blade is at this place.
    fn passes(&self, at: Vec3) -> f32 {
        let (mut early, mut late) = (-TURNS, ROUND - TURNS);
        for _ in 0..12 {
            let since = (early + late) / 2.0;
            let way = at - self.shoulder(since);
            let angle = way.dot(self.across).atan2(way.dot(self.ahead));
            if severs_at(swung(since)) > angle { early = since } else { late = since }
        }
        late
    }

    fn right(&self) -> Vec3 {
        self.ahead.cross(Vec3::Y).normalize_or(Vec3::X)
    }

    fn yaw(&self) -> f32 {
        (-self.ahead.x).atan2(-self.ahead.z)
    }
}

/// It picks up speed, is at its fastest in the middle, and runs out.
fn eased(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// How far the blade is on its way round this many seconds after it lands. It is drawn back a little first, and that
/// runs into the stroke.
fn swung(since: f32) -> f32 {
    (1.0 + DRAWN) * eased((since + TURNS) / ROUND) - DRAWN * eased((since + LEAD) / (LEAD - DRAWS))
}

impl Cut {
    /// Seconds since the blade lands, and less than 0 before.
    fn since(&self) -> f32 {
        self.clock - self.lead
    }

    /// What has passed on a clock on the wall.
    fn goes_on(&mut self, seconds: f32) {
        self.clock += seconds;
        let late = self.since() - LATE;
        if !self.landed && late > 0.0 {
            self.clock -= late;
            self.waited += late;
        }
    }

    /// How fast everything runs now.
    fn speed(&self) -> f32 {
        if !self.landed {
            // Such that it lands when it is due, or soon after.
            return (self.ahead / LEAD).clamp(SLOWEST, 1.0);
        }
        let since = self.since();
        let whole = STROKE + HANGS;
        let slides = eased((since - whole) / 0.15);
        let back = ((since - whole - SLIDES - BURSTS) / BACK).clamp(0.0, 1.0);
        let slow = SLOWEST + (SLOW - SLOWEST) * slides;
        slow + (1.0 - slow) * back * back
    }

    fn is_over(&self) -> bool {
        self.waited > 2.0 * LEAD || self.since() >= STROKE + HANGS + SLIDES + BURSTS + BACK
    }

    /// How far whoever strikes is in their place, from 0 to 1.
    fn staged(&self) -> f32 {
        eased(self.clock / self.lead) * (1.0 - self.back())
    }

    /// How far everything is back to what it was.
    fn back(&self) -> f32 {
        eased((self.since() - STROKE - HANGS - SLIDES - BURSTS) / BACK)
    }

    /// How far they are on from there, past what they cut.
    fn past(&self) -> f32 {
        let share = ((self.since() - PICKS_UP) / LEAVES).clamp(0.0, 1.0);
        // Off sooner than they come to rest.
        eased(1.0 - (1.0 - share).powf(1.5))
    }

    /// Where whoever strikes is drawn.
    fn place(&self) -> Vec3 {
        let past = self.past();
        let from = self.scene.from + self.scene.ahead * GLIDES * (self.since() - THERE) * (1.0 - past).powi(2);
        self.views.map_or(from, |(_, leaves)| leaves.at(from, past))
    }

    /// The side that the camera isn't on: 1 for the right of whoever strikes.
    fn far_side(&self) -> f32 {
        let right = self.views.is_some_and(|(eye, _)| (eye - self.scene.middle).dot(self.scene.right()) > 0.0);
        if right { -1.0 } else { 1.0 }
    }

    /// The way they face: with the blade behind them at first, and round with it.
    fn yaw(&self) -> f32 {
        let side = self.scene.across.dot(self.scene.right()).signum();
        self.scene.yaw() + side * (2.0 * swung(self.since() + LEADS) - 1.0) * WHEELS.to_radians()
    }

    /// How surely the blade is held to the cut, from 0 to 1: not before it comes round, nor once it is through.
    fn held(&self) -> f32 {
        eased((self.since() + TURNS) / TURNS) * (1.0 - eased((self.since() - STROKE - 0.1) / (HANGS - 0.1)))
    }
}

impl Finish {
    /// Whether the camera is on it.
    pub fn is_shown(&self) -> bool {
        self.0.is_some()
    }

    /// Whether this mech is the one that is cut down, by a blade that is still on its way through.
    pub fn takes(&self, victim: usize) -> bool {
        self.0.as_ref().is_some_and(|cut| cut.of.victim == victim)
    }

    /// Somebody was just cut down. Says how the cut goes, if it is one that is shown.
    pub fn lands(&mut self, victim: usize, by: usize, now: f32) -> Option<(Plane, Vec3, Slowly)> {
        let cut = self.0.as_mut().filter(|cut| (cut.of.victim, cut.of.by) == (victim, by))?;
        cut.landed = true;
        // When it should have landed.
        let (scene, due) = (cut.scene, now - cut.since() * SLOWEST);
        let passes = move |at: Vec3| due + scene.passes(at) * SLOWEST;
        let slowly = Slowly { passes: Arc::new(passes), lets_go: due + (STROKE + HANGS) * SLOWEST, hard: 2.0 };
        Some((scene.plane(), -scene.across * cut.room, slowly))
    }

    /// What is to be heard of it now, on a clock on the wall.
    pub fn next_sound(&mut self) -> Option<Sound> {
        let cut = self.0.as_mut()?;
        let since = if cut.landed { cut.since() } else { -LEAD };
        // What is left of it goes up a moment before it is let go at full speed.
        let sounds = [
            (Sound::Hush, -LEAD),
            (Sound::Sever, 0.0),
            (Sound::Part, STROKE + HANGS),
            (Sound::Destroyed, STROKE + HANGS + SLIDES - 0.08),
        ];
        let (sound, _) = *sounds.get(usize::from(cut.heard)).filter(|(_, from)| since >= *from)?;
        cut.heard += 1;
        Some(sound)
    }

    /// How far everything is slowed down, from 0 to 1.
    pub fn slows(&self) -> f32 {
        self.0.as_ref().map_or(0.0, |cut| ((1.0 - cut.speed()) / (1.0 - SLOW)).clamp(0.0, 1.0))
    }

    /// Seconds of the fight from now, as it lands, until what is left goes up.
    pub fn bursts_after(&self) -> f32 {
        let since = self.0.as_ref().map_or(0.0, Cut::since);
        (STROKE + HANGS - since) * SLOWEST + (SLIDES - 0.08) * SLOW
    }

    /// What the arm of this mech does, if it is the one that strikes. `turn` is how the mech stands.
    pub fn swing(&self, by: usize, turn: Quat) -> Option<Swing> {
        let cut = self.0.as_ref().filter(|cut| cut.of.by == by && cut.back() < 0.75)?;
        let own = |way: Vec3| turn.inverse() * way;
        let since = cut.since();
        Some(Swing::Sever {
            ahead: own(cut.scene.ahead),
            across: own(cut.scene.across),
            done: swung(since),
            body: swung(since + LEADS),
            firm: eased(cut.clock / cut.lead),
        })
    }

    /// How many times faster than everything else the body of whoever strikes moves: as fast as on a clock on the wall, or
    /// its weight would hold it back until long after the blade is through.
    pub fn quickens(&self, by: usize) -> f32 {
        let cut = self.0.as_ref().filter(|cut| cut.of.by == by);
        cut.map_or(1.0, |cut| 1.0 / cut.speed().max(0.01))
    }

    /// How much of their thrust the engines of this mech keep: with all of it nobody would see the cut for the flames.
    pub fn throttle(&self, by: usize) -> f32 {
        self.0.as_ref().filter(|cut| cut.of.by == by).map_or(1.0, |cut| 1.0 - 0.8 * cut.staged())
    }

    /// How many times faster than everything else the light of whoever is cut down goes out.
    pub fn fades(&self, victim: usize) -> f32 {
        self.0.as_ref().filter(|cut| cut.of.victim == victim && cut.landed).map_or(1.0, |_| 1.0 / SLOWEST)
    }

    /// How many times faster than everything else the light goes out that a blade leaves in the air. It would hang there
    /// for seconds, right in front of the cut.
    pub fn clears(&self, by: usize) -> f32 {
        self.0.as_ref().filter(|cut| cut.of.by == by && cut.landed).map_or(1.0, |cut| (0.6 / cut.speed()).max(1.0))
    }

    /// The way that a blade points which starts here, so that it goes through what it cuts along the cut and nowhere else,
    /// and how surely it is held to that.
    pub fn guides(&self, by: usize, root: Vec3, way: Vec3) -> Option<(Vec3, f32)> {
        let cut = self.0.as_ref().filter(|cut| cut.of.by == by && cut.held() > 0.0)?;
        let plane = cut.scene.plane();
        let at = root + way * APART.0;
        Some(((at - plane.out * plane.off(at) * cut.held() - root).normalize_or(way), cut.held()))
    }

    /// Where the blade is in what it cuts, while it is.
    pub fn front(&self) -> Option<(Vec3, Vec3)> {
        let cut = self.0.as_ref()?;
        let since = Some(cut.since()).filter(|since| cut.landed && *since < STROKE)?;
        let (angle, shoulder) = (severs_at(swung(since)), cut.scene.shoulder(since));
        let far = cut.scene.middle.distance(shoulder);
        let on = |angle: f32| cut.scene.ahead * angle.cos() + cut.scene.across * angle.sin();
        (angle.abs() < 0.45).then(|| (shoulder + on(angle) * far, on(angle - 1.57)))
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Finish>().init_resource::<Foresees>();
}

/// Whether finishing cuts are slowed down at all.
pub fn look_out(
    options: Res<Options>,
    view: Res<ViewTuning>,
    look: Res<Look>,
    controls: Res<Controls>,
    finish: Res<Finish>,
    sim: Res<Sim>,
    mut foresees: ResMut<Foresees>,
) {
    // Scripted runs are compared with each other, tick by tick.
    let wanted = if options.scripted() { options.finishes } else { view.slow_cuts > 0.5 };
    // Nor can time slow down for one of two people.
    foresees.0 =
        wanted && sim.far.is_none() && look.shown == Style::Art && !controls.idle && !controls.away && !finish.is_shown();
}

/// Begins with what is coming, or with what has just come unseen, and carries on with it.
pub fn run(
    mut finish: ResMut<Finish>,
    sim: Res<Sim>,
    chains: Res<Chains>,
    mut shown: ResMut<Shown>,
    mut time: ResMut<Time<Virtual>>,
) {
    if sim.is_replay() {
        finish.0 = None;
        return;
    }
    if let (None, Some(coming)) = (&finish.0, &sim.coming) {
        let ahead = coming.ticks as f32 / TICKS_PER_SECOND as f32;
        let scene = Scene::of(&coming.cut, chains.of(coming.cut.by));
        info!("a cut that ends {} is {} ticks away at tick {}", coming.cut.victim, coming.ticks, sim.world.tick);
        finish.0 = Some(Cut {
            of: coming.cut,
            clock: 0.0,
            waited: 0.0,
            lead: LEAD,
            ahead,
            landed: false,
            tick: sim.world.tick,
            scene,
            views: None,
            heard: 0,
            room: 1.0,
        });
    }
    let Some(cut) = &mut finish.0 else { return };
    // What passed on a clock on the wall, unless it was paused.
    cut.goes_on(time.delta_secs() / time.effective_speed().max(0.01));
    if cut.is_over() || sim.world.tick < cut.tick {
        finish.0 = None;
        time.set_relative_speed(1.0);
        return;
    }
    cut.tick = sim.world.tick;
    time.set_relative_speed(cut.speed());
    let share = cut.staged();
    // At their speeds a mech is meters further on in each tick. Whoever is cut down waits where the blade goes through.
    if let Some(shown) = shown.0.get_mut(cut.of.victim).filter(|_| !cut.landed) {
        shown.position = shown.position.lerp(cut.of.at, share);
        shown.velocity *= 1.0 - share;
    }
    // Whoever strikes is drawn where the blade reaches, and is back where they are by the end.
    if let Some(shown) = shown.0.get_mut(cut.of.by) {
        shown.position = shown.position.lerp(cut.place(), share);
        shown.velocity *= 1.0 - share;
        let turn = Quat::from_rotation_y(shown.body_yaw).slerp(Quat::from_rotation_y(cut.yaw()), share);
        shown.body_yaw = turn.to_euler(EulerRot::YXZ).0;
    }
}

/// The fire and smoke that the two brought with them is gone before the blade lands.
pub fn clear(finish: Res<Finish>, mut fx: ResMut<Fx>, time: Res<Time<Virtual>>) {
    let Some(cut) = finish.0.as_ref().filter(|cut| cut.since() < STROKE + HANGS) else { return };
    let real = time.delta_secs() / time.effective_speed().max(0.01);
    fx.hurry(cut.scene.middle, 55.0, real * 4.0);
}

/// The camera looks at both from the side.
pub fn watch(
    mut finish: ResMut<Finish>,
    loose: Res<Loose>,
    shown: Res<Shown>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
) {
    let Some(cut) = &mut finish.0 else { return };
    let (scene, into) = (cut.scene, eased(cut.clock / 0.4));
    if cut.views.is_none() {
        let eye = place_to_look(&scene, &loose);
        let stays = Leaves { beyond: scene.from, ..default() };
        cut.views = Some((eye, stays));
        let aside = scene.right() * cut.far_side();
        // Not to right behind what comes apart, or it could not be told what is whose.
        let clear = |leaves: &Leaves| {
            let (one, other) = (scene.middle - eye, leaves.beyond + Vec3::Y * MIDDLE - eye);
            let free = |past: f32| is_clear(&loose, leaves.at(scene.from, past) + Vec3::Y * MIDDLE, 4.0);
            [0.25, 0.5, 0.75, 1.0].into_iter().all(free) && one.angle_between(other) > 0.3
        };
        cut.views = Some((eye, Leaves::all(&scene, aside).find(clear).unwrap_or(stays)));
        let free = |far: &f32| is_clear(&loose, scene.middle - scene.across.with_y(0.0) * *far, 1.0);
        cut.room = [6.0, 9.0, 12.0, 15.0].iter().take_while(|far| free(far)).count() as f32 / 4.0;
    }
    let Some((eye, _)) = cut.views else { return };
    let since = cut.since();
    let back = 1.0 - cut.back();
    // First both of them, and then only what comes apart.
    let closer = eased((since - STROKE) / 0.9);
    let at = scene.middle - scene.ahead * 5.0 * (1.0 - closer) - Vec3::Y * 1.0;
    // It drifts round a little, or it would look like a still.
    let round = Quat::from_rotation_y(since * 0.06);
    let eye = at + round * (eye - scene.middle + scene.ahead * 5.0) * (1.0 - 0.2 * closer);
    let there = Transform::from_translation(eye).looking_at(at, Vec3::Y);
    let share = into * back;
    let (mut camera, mut projection) = camera.into_inner();
    camera.translation = camera.translation.lerp(there.translation, share);
    // On its way back whoever struck may be in its way, and it goes round them.
    if let Some(shown) = shown.0.get(cut.of.by).filter(|_| back < 1.0) {
        let off = camera.translation - shown.position - Vec3::Y * MIDDLE;
        camera.translation += off.normalize_or(Vec3::Y) * (CLOSEST - off.length()).max(0.0);
    }
    camera.rotation = camera.rotation.slerp(there.rotation, share);
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov += (46.0_f32.to_radians() - perspective.fov) * share;
    }
}

/// Whether this is over the ground and not in a building, nor this close to one.
fn is_clear(loose: &Loose, at: Vec3, by: f32) -> bool {
    let inside = |(low, high): &(Vec3, Vec3)| at.cmpgt(*low - by).all() && at.cmplt(*high + by).all();
    at.y > loose.floor + 1.0 && !loose.solids().iter().any(inside)
}

/// Square to the way between the two, as near as buildings let it.
fn place_to_look(scene: &Scene, loose: &Loose) -> Vec3 {
    let (middle, on) = (scene.middle, scene.ahead.with_y(0.0).normalize_or(Vec3::X));
    let between = middle - on * 5.0;
    let free = |eye: &Vec3| {
        is_clear(loose, *eye, 1.5) && (3..14).all(|step| is_clear(loose, between.lerp(*eye, step as f32 / 14.0), 0.3))
    };
    // From the side that the blade comes from, nothing is in front of it.
    let side = if scene.across.dot(on.cross(Vec3::Y)) > 0.0 { 1.0 } else { -1.0 };
    let place = |(turn, up): (f32, f32)| {
        let way = Quat::from_rotation_y(turn * side) * -on;
        between + (way + Vec3::Y * up).normalize() * FAR
    };
    // Not from right behind either of the two, who would hide the other.
    let turns = [1.45, -1.45, 1.15, -1.15, 1.8, -1.8, 2.1, -2.1, 0.85, -0.85];
    let mut places = [0.1, 0.5, 1.0].into_iter().flat_map(|up| turns.map(|turn| (turn, up))).map(place);
    places.find(free).unwrap_or(between + (Vec3::Y * 1.6 - on * 0.4).normalize() * FAR)
}

/// For [`Finish::is_shown`] as a condition.
pub fn shown(finish: Res<Finish>) -> bool {
    finish.is_shown()
}

/// Begins a cut that nobody saw coming, when it has already landed.
pub fn surprised(finish: &mut Finish, foresees: &Foresees, sim: &Sim, shown: &Shown, slash: Slash, victim: usize, by: usize) {
    if finish.0.is_some() || !foresees.0 || !sim.world.is_mech(victim) || victim != PLAYER && by != PLAYER {
        return;
    }
    let (Some(at), Some(from)) = (shown.0.get(victim), shown.0.get(by)) else { return };
    let of = CutDown { victim, by, strike: sim.world.mechs[by].blade.strike, at: at.position, from: from.position };
    let scene = Scene::of(&of, slash);
    finish.0 = Some(Cut {
        of,
        clock: 0.0,
        waited: 0.0,
        lead: SHORT,
        ahead: 0.0,
        landed: false,
        tick: sim.world.tick,
        scene,
        views: None,
        heard: 1,
        room: 1.0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(strike: Strike) -> CutDown {
        CutDown { victim: 1, by: 0, strike: Some(strike), at: Vec3::new(40.0, 6.0, -30.0), from: Vec3::new(20.0, 9.0, -20.0) }
    }

    #[test]
    fn the_blade_goes_through_what_it_cuts_from_one_side_to_the_other() {
        let ways = [
            (Strike::Lunge, Slash::Down, 1.0, 1.0),
            (Strike::Lunge, Slash::Back, -1.0, -1.0),
            (Strike::Lunge, Slash::Over, -1.0, 1.0),
            (Strike::Sweep, Slash::Down, -1.0, 1.0),
        ];
        for (strike, slash, side, up) in ways {
            let scene = Scene::of(&cut(strike), slash);
            let right = scene.ahead.cross(Vec3::Y);
            assert!(scene.ahead.dot(scene.across).abs() < 1e-3 && scene.across.dot(right) * side > 0.6);
            assert!(scene.across.y * up > 0.1, "{slash:?}: {}", scene.across);
            assert!(
                scene.plane().off(scene.middle).abs() < 1e-3 && scene.plane().off(scene.from + Vec3::Y * SHOULDER).abs() < 0.01
            );
            let [first, middle, last] = [4.0, 0.0, -4.0].map(|aside| scene.passes(scene.middle + scene.across * aside));
            assert!(LATE < first && first < middle && middle < last && last < STROKE, "{first} {middle} {last}");
            assert!((swung(middle) - 0.5).abs() < 0.01);
        }
    }

    fn begun(strike: Strike) -> Cut {
        let of = cut(strike);
        Cut {
            of,
            clock: 0.0,
            waited: 0.0,
            lead: LEAD,
            ahead: 0.16,
            landed: false,
            tick: 0,
            scene: Scene::of(&of, Slash::Down),
            views: None,
            heard: 0,
            room: 1.0,
        }
    }

    #[test]
    fn whoever_strikes_never_stops_until_they_are_past_what_they_cut() {
        let scene = begun(Strike::Lunge).scene;
        for leaves in Leaves::all(&scene, -scene.right()) {
            let mut cut = begun(Strike::Lunge);
            cut.views = Some((scene.middle + scene.right() * FAR, leaves));
            // They come up from far behind.
            let start = scene.from - scene.ahead * 60.0;
            let (mut steps, mut last) = (Vec::new(), None);
            while cut.since() < 1.2 {
                let at = start.lerp(cut.place(), cut.staged());
                if let Some(last) = last.replace(at) {
                    steps.push((cut.since(), (at - last).length() * 60.0));
                }
                let off = (at - cut.of.at).length();
                assert!(off > 8.0, "not through it: {off} m at {}, {leaves:?}", cut.since());
                cut.landed |= cut.since() >= 0.03;
                cut.goes_on(1.0 / 60.0);
            }
            assert!(steps[4..].iter().all(|(_, speed)| *speed > 7.0), "{leaves:?} {steps:?}");
            // Nor does anything jerk them.
            assert!(steps.windows(2).all(|two| (two[1].1 - two[0].1).abs() < 25.0), "{leaves:?} {steps:?}");
        }
    }

    #[test]
    fn the_blade_is_on_its_way_before_it_lands_and_the_body_ahead_of_it() {
        let on = |since: f32| swung(since + 0.01) - swung(since);
        assert!(on(-0.45) < 0.0 && on(0.0) > 0.0 && swung(LEAD + 0.1) > 0.99);
        assert!((0..=30).all(|step| swung(step as f32 / 60.0 + LEADS) > swung(step as f32 / 60.0)));
        // From one side to the other.
        for (strike, side) in [(Strike::Lunge, -1.0), (Strike::Sweep, 1.0)] {
            let mut cut = begun(strike);
            let turned = |cut: &mut Cut, clock: f32| {
                cut.clock = clock;
                (cut.yaw() - cut.scene.yaw()) * side
            };
            assert!(turned(&mut cut, LEAD - DRAWS - LEADS) > 0.4 && turned(&mut cut, LEAD + STROKE) < -0.4);
        }
    }

    #[test]
    fn a_blade_that_is_late_is_waited_for() {
        let mut cut = begun(Strike::Lunge);
        (0..60).for_each(|_| cut.goes_on(1.0 / 60.0));
        assert!((cut.since() - LATE).abs() < 1e-3 && !cut.is_over());
        (0..60).for_each(|_| cut.goes_on(1.0 / 60.0));
        assert!(cut.is_over(), "but not for good");
    }

    #[test]
    fn each_of_its_sounds_is_heard_once_and_when_it_is_due() {
        let mut finish = Finish(Some(begun(Strike::Sweep)));
        assert_eq!((finish.next_sound(), finish.next_sound()), (Some(Sound::Hush), None));
        let mut heard = Vec::new();
        for step in 0..200 {
            let cut = finish.0.as_mut().unwrap();
            (cut.landed, cut.clock) = (true, LEAD + step as f32 / 60.0);
            heard.extend(finish.next_sound().map(|sound| (sound, step)));
        }
        let [(Sound::Sever, 0), (Sound::Part, parts), (Sound::Destroyed, bursts)] = heard[..] else { panic!("{heard:?}") };
        assert!((45..=50).contains(&parts) && (105..=115).contains(&bursts), "{parts} {bursts}");
    }

    #[test]
    fn time_is_slowest_while_the_blade_goes_through_and_then_comes_back() {
        let mut cut = begun(Strike::Lunge);
        assert!((0.2..0.4).contains(&cut.speed()) && !cut.is_over());
        cut.landed = true;
        let speed = |cut: &mut Cut, since: f32| {
            cut.clock = LEAD + since;
            cut.speed()
        };
        assert_eq!((speed(&mut cut, 0.0), speed(&mut cut, STROKE)), (SLOWEST, SLOWEST));
        assert!((speed(&mut cut, STROKE + HANGS + 0.5) - SLOW).abs() < 1e-3 && !cut.is_over());
        assert!(speed(&mut cut, STROKE + HANGS + SLIDES + BURSTS + BACK) > 0.99 && cut.is_over() && cut.staged() < 1e-3);
    }
}
