//! The cut that ends somebody, when the player makes it or takes it. It is seen coming (foresee.rs), so time slows down
//! before the blade lands: the camera turns to the two of them, the blade goes through, and the mech comes apart along
//! exactly the way it went. The simulation only runs slower. All else here is only drawn.
//!
//! The fight itself has no such moment. The two pass each other at hundreds of meters a second, and a strike
//! reaches far past the blade. So for that moment whoever strikes is drawn where the blade does go through.

use crate::Options;
use crate::camera::ChaseCamera;
use crate::controls::Controls;
use crate::foresee::{CutDown, Foresees};
use crate::look::{Look, Style};
use crate::sim::{PLAYER, Shown, Sim};
use crate::view_tuning::ViewTuning;
use bevy::prelude::*;
use mech_art::blade::{Swing, severs_at};
use mech_art::fx::Fx;
use mech_art::loose::Loose;
use mech_art::severed::Slowly;
use mech_art::slice::Plane;
use mech_sim::{Strike, TICKS_PER_SECOND};
use mech_sound::Sound;
use std::sync::Arc;

/// Seconds of a clock on the wall from when it slows down until the blade lands, and that the blade then takes to go round.
const LEAD: f32 = 0.6;
const STROKE: f32 = 0.5;
/// Seconds for which it hangs there after that, with the cut glowing, for which the halves slide apart, and for which
/// it is still slow after what is left of it has gone up.
const HANGS: f32 = 0.3;
const SLIDES: f32 = 1.1;
const BURSTS: f32 = 0.35;
/// Seconds in which everything is back to its usual speed, and the camera with it.
const BACK: f32 = 0.5;
/// Seconds that whoever struck takes to be past what they cut.
const LEAVES: f32 = 1.0;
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

/// The one that is being shown.
#[derive(Resource, Default)]
pub struct Finish(Option<Cut>);

struct Cut {
    of: CutDown,
    /// Seconds since it slowed down, on a clock on the wall that stops with the game.
    clock: f32,
    /// Seconds of the fight from there until it lands, and when it did.
    ahead: f32,
    landed: Option<f32>,
    /// The tick that it was last seen at. A fight that starts over has none of this.
    tick: u32,
    scene: Scene,
    /// Where the camera is, and where whoever strikes comes to a stop.
    views: Option<(Vec3, Vec3)>,
    /// How many of its sounds have been heard.
    heard: u8,
    /// How much room there is for what is cut off to fly the way the blade goes, from 0 to 1.
    room: f32,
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
    fn of(cut: &CutDown) -> Self {
        let flat = (cut.at - cut.from).with_y(0.0);
        let level = flat.normalize_or(Vec3::X);
        let from = cut.at - level * flat.length().clamp(APART.0, APART.1) + Vec3::Y * (cut.from.y - cut.at.y).clamp(-4.0, 5.0);
        let middle = cut.at + Vec3::Y * MIDDLE;
        let ahead = (middle - from - Vec3::Y * SHOULDER).normalize();
        let right = ahead.cross(Vec3::Y).normalize();
        let up = right.cross(ahead);
        // A lunge comes down from the right, and a sweep round from the left.
        let (side, slants) = if cut.strike == Some(Strike::Sweep) { (-right, SWEEP_SLANTS) } else { (right, LUNGE_SLANTS) };
        let slants = slants.to_radians();
        Self { from, middle, ahead, across: side * slants.cos() + up * slants.sin() }
    }

    fn plane(&self) -> Plane {
        let out = self.ahead.cross(self.across).normalize();
        Plane::new(self.middle, if out.y < 0.0 { -out } else { out })
    }

    /// The share of the stroke after which the blade is at this place.
    fn passes(&self, at: Vec3) -> f32 {
        let way = at - self.from - Vec3::Y * SHOULDER;
        let angle = way.dot(self.across).atan2(way.dot(self.ahead));
        let (mut early, mut late) = (0.0, 1.0);
        for _ in 0..12 {
            let share = (early + late) / 2.0;
            if severs_at(eased(share)) > angle { early = share } else { late = share }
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

impl Cut {
    /// Seconds since it landed.
    fn since(&self) -> Option<f32> {
        self.landed.map(|landed| self.clock - landed)
    }

    /// How fast everything runs now.
    fn speed(&self) -> f32 {
        let Some(since) = self.since() else {
            // Such that it lands when it is due, or soon after.
            return (self.ahead / LEAD).clamp(SLOWEST, 1.0);
        };
        let whole = STROKE + HANGS;
        let slides = eased((since - whole) / 0.15);
        let back = ((since - whole - SLIDES - BURSTS) / BACK).clamp(0.0, 1.0);
        let slow = SLOWEST + (SLOW - SLOWEST) * slides;
        slow + (1.0 - slow) * back * back
    }

    fn is_over(&self) -> bool {
        self.since().map_or(self.clock > LEAD * 3.0, |since| since >= STROKE + HANGS + SLIDES + BURSTS + BACK)
    }

    /// How far whoever strikes is in their place, from 0 to 1.
    fn staged(&self) -> f32 {
        let there = if self.ahead > 0.0 { self.clock / LEAD } else { self.clock / 0.2 };
        eased(there) * (1.0 - self.back())
    }

    /// How far everything is back to what it was.
    fn back(&self) -> f32 {
        eased((self.since().unwrap_or(0.0) - STROKE - HANGS - SLIDES - BURSTS) / BACK)
    }

    /// How far they are on from there, past what they cut.
    fn past(&self) -> f32 {
        let share = (self.since().unwrap_or(0.0) - STROKE - 0.1) / LEAVES;
        1.0 - (1.0 - share.clamp(0.0, 1.0)).powi(3)
    }

    /// Where whoever strikes is drawn.
    fn place(&self) -> Vec3 {
        let Some((_, beyond)) = self.views else { return self.scene.from };
        let (from, past) = (self.scene.from, self.past());
        // Round what comes apart, on the side that the camera isn't on.
        from.lerp(beyond, past) + self.scene.right() * self.far_side() * 26.0 * past * (1.0 - past)
    }

    /// The side that the camera isn't on: 1 for the right of whoever strikes.
    fn far_side(&self) -> f32 {
        let right = self.views.is_some_and(|(eye, _)| (eye - self.scene.middle).dot(self.scene.right()) > 0.0);
        if right { -1.0 } else { 1.0 }
    }

    fn stroke(&self) -> f32 {
        eased(self.since().unwrap_or(0.0) / STROKE)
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
        cut.landed.get_or_insert(cut.clock);
        let scene = cut.scene;
        let passes = move |at: Vec3| now + scene.passes(at) * STROKE * SLOWEST;
        let slowly = Slowly { passes: Arc::new(passes), lets_go: now + (STROKE + HANGS) * SLOWEST, hard: 2.0 };
        Some((scene.plane(), -scene.across * cut.room, slowly))
    }

    /// What is to be heard of it now, on a clock on the wall.
    pub fn next_sound(&mut self) -> Option<Sound> {
        let cut = self.0.as_mut()?;
        let since = cut.since().unwrap_or(-1.0);
        // What is left of it goes up a moment before it is let go at full speed.
        let sounds = [
            (Sound::Hush, -1.0),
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

    /// Seconds of the fight from when it lands until what is left goes up.
    pub fn bursts_after() -> f32 {
        (STROKE + HANGS) * SLOWEST + (SLIDES - 0.08) * SLOW
    }

    /// What the arm of this mech does, if it is the one that strikes. `turn` is how the mech stands.
    pub fn swing(&self, by: usize, turn: Quat) -> Option<Swing> {
        let cut = self.0.as_ref().filter(|cut| cut.of.by == by && cut.staged() > 0.25)?;
        let own = |way: Vec3| turn.inverse() * way;
        Some(Swing::Sever { ahead: own(cut.scene.ahead), across: own(cut.scene.across), done: cut.stroke() })
    }

    /// How much of their thrust the engines of this mech keep: with all of it nobody would see the cut for the flames.
    pub fn throttle(&self, by: usize) -> f32 {
        self.0.as_ref().filter(|cut| cut.of.by == by).map_or(1.0, |cut| 1.0 - 0.8 * cut.staged())
    }

    /// How many times faster than everything else the light of whoever is cut down goes out.
    pub fn fades(&self, victim: usize) -> f32 {
        self.0.as_ref().filter(|cut| cut.of.victim == victim && cut.landed.is_some()).map_or(1.0, |_| 1.0 / SLOWEST)
    }

    /// How many times faster than everything else the light goes out that a blade leaves in the air. It would hang there
    /// for seconds, right in front of the cut.
    pub fn clears(&self, by: usize) -> f32 {
        self.0.as_ref().filter(|cut| cut.of.by == by && cut.landed.is_some()).map_or(1.0, |cut| (0.6 / cut.speed()).max(1.0))
    }

    /// The way that a blade points which starts here, so that it goes through what it cuts along the cut and nowhere else.
    pub fn guides(&self, by: usize, root: Vec3, way: Vec3) -> Option<Vec3> {
        let cut = self.0.as_ref().filter(|cut| cut.of.by == by && cut.since().is_some_and(|since| since < STROKE + HANGS))?;
        let plane = cut.scene.plane();
        let at = root + way * APART.0;
        Some((at - plane.out * plane.off(at) - root).normalize_or(way))
    }

    /// Where the blade is in what it cuts, while it is.
    pub fn front(&self) -> Option<(Vec3, Vec3)> {
        let cut = self.0.as_ref()?;
        let since = cut.since().filter(|since| *since < STROKE)?;
        let angle = severs_at(eased(since / STROKE));
        let far = cut.scene.middle.distance(cut.scene.from + Vec3::Y * SHOULDER);
        let on = |angle: f32| cut.scene.ahead * angle.cos() + cut.scene.across * angle.sin();
        (angle.abs() < 0.45).then(|| (cut.scene.from + Vec3::Y * SHOULDER + on(angle) * far, on(angle - 1.57)))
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
    mut foresees: ResMut<Foresees>,
) {
    // Scripted runs are compared with each other, tick by tick.
    let wanted = if options.scripted() { options.finishes } else { view.slow_cuts > 0.5 };
    foresees.0 = wanted && look.shown == Style::Art && !controls.idle && !controls.away && !finish.is_shown();
}

/// Begins with what is coming, or with what has just come unseen, and carries on with it.
pub fn run(mut finish: ResMut<Finish>, sim: Res<Sim>, mut shown: ResMut<Shown>, mut time: ResMut<Time<Virtual>>) {
    if let (None, Some(coming)) = (&finish.0, &sim.coming) {
        let ahead = coming.ticks as f32 / TICKS_PER_SECOND as f32;
        let scene = Scene::of(&coming.cut);
        info!("a cut that ends {} is {} ticks away at tick {}", coming.cut.victim, coming.ticks, sim.world.tick);
        finish.0 = Some(Cut {
            of: coming.cut,
            clock: 0.0,
            ahead,
            landed: None,
            tick: sim.world.tick,
            scene,
            views: None,
            heard: 0,
            room: 1.0,
        });
    }
    let Some(cut) = &mut finish.0 else { return };
    // What passed on a clock on the wall, unless it was paused.
    cut.clock += time.delta_secs() / time.effective_speed().max(0.01);
    if cut.is_over() || sim.world.tick < cut.tick {
        finish.0 = None;
        time.set_relative_speed(1.0);
        return;
    }
    cut.tick = sim.world.tick;
    time.set_relative_speed(cut.speed());
    let share = cut.staged();
    // At their speeds a mech is meters further on in each tick. Whoever is cut down waits where the blade goes through.
    if let Some(shown) = shown.0.get_mut(cut.of.victim).filter(|_| cut.landed.is_none()) {
        shown.position = shown.position.lerp(cut.of.at, share);
        shown.velocity *= 1.0 - share;
    }
    // Whoever strikes is drawn where the blade reaches, and is back where they are by the end.
    if let Some(shown) = shown.0.get_mut(cut.of.by) {
        shown.position = shown.position.lerp(cut.place(), share);
        shown.velocity *= 1.0 - share;
        let turn = Quat::from_rotation_y(shown.body_yaw).slerp(Quat::from_rotation_y(cut.scene.yaw()), share);
        shown.body_yaw = turn.to_euler(EulerRot::YXZ).0;
    }
}

/// The fire and smoke that the two brought with them is gone before the blade lands.
pub fn clear(finish: Res<Finish>, mut fx: ResMut<Fx>, time: Res<Time<Virtual>>) {
    let Some(cut) = finish.0.as_ref().filter(|cut| cut.since().is_none_or(|since| since < STROKE + HANGS)) else { return };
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
        cut.views = Some((eye, Vec3::ZERO));
        let aside = scene.right() * cut.far_side();
        let beyond = |far: f32| scene.from + scene.ahead.with_y(0.0) * (APART.0 + far) + aside * far * 0.5;
        // Not right behind what comes apart, or it could not be told what is whose.
        let clear = |at: &Vec3| {
            let (one, other) = (scene.middle - eye, *at + Vec3::Y * MIDDLE - eye);
            is_clear(&loose, *at + Vec3::Y * MIDDLE, 4.0) && one.with_y(0.0).angle_between(other.with_y(0.0)) > 0.3
        };
        let stops = [24.0, 30.0, 17.0, 11.0].map(beyond).into_iter().find(clear);
        cut.views = Some((eye, stops.unwrap_or(scene.from - scene.ahead.with_y(0.0) * 4.0)));
        let free = |far: &f32| is_clear(&loose, scene.middle - scene.across.with_y(0.0) * *far, 1.0);
        cut.room = [6.0, 9.0, 12.0, 15.0].iter().take_while(|far| free(far)).count() as f32 / 4.0;
    }
    let Some((eye, _)) = cut.views else { return };
    let since = cut.since().unwrap_or(0.0);
    let back = 1.0 - cut.back();
    // First both of them, and then only what comes apart.
    let closer = eased((since - STROKE) / 0.9);
    let at = scene.middle - scene.ahead * 5.0 * (1.0 - closer) - Vec3::Y * 1.0;
    // It drifts round a little, or it would look like a still.
    let round = Quat::from_rotation_y((cut.clock - LEAD) * 0.06);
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
pub fn surprised(finish: &mut Finish, foresees: &Foresees, sim: &Sim, shown: &Shown, victim: usize, by: usize) {
    if finish.0.is_some() || !foresees.0 || !sim.world.is_mech(victim) || victim != PLAYER && by != PLAYER {
        return;
    }
    let (Some(at), Some(from)) = (shown.0.get(victim), shown.0.get(by)) else { return };
    let of = CutDown { victim, by, strike: sim.world.mechs[by].blade.strike, at: at.position, from: from.position };
    let scene = Scene::of(&of);
    finish.0 =
        Some(Cut { of, clock: 0.0, ahead: 0.0, landed: None, tick: sim.world.tick, scene, views: None, heard: 1, room: 1.0 });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(strike: Strike) -> CutDown {
        CutDown { victim: 1, by: 0, strike: Some(strike), at: Vec3::new(40.0, 6.0, -30.0), from: Vec3::new(20.0, 9.0, -20.0) }
    }

    #[test]
    fn the_blade_goes_through_what_it_cuts_from_one_side_to_the_other() {
        for (strike, side) in [(Strike::Lunge, 1.0), (Strike::Sweep, -1.0)] {
            let scene = Scene::of(&cut(strike));
            let right = scene.ahead.cross(Vec3::Y);
            assert!(scene.ahead.dot(scene.across).abs() < 1e-3 && scene.across.dot(right) * side > 0.6 && scene.across.y > 0.1);
            assert!(
                scene.plane().off(scene.middle).abs() < 1e-3 && scene.plane().off(scene.from + Vec3::Y * SHOULDER).abs() < 0.01
            );
            assert!((scene.passes(scene.middle) - 0.5).abs() < 0.01);
            assert!(
                scene.passes(scene.middle + scene.across * 4.0) < 0.47 && scene.passes(scene.middle - scene.across * 4.0) > 0.53
            );
        }
    }

    #[test]
    fn each_of_its_sounds_is_heard_once_and_when_it_is_due() {
        let of = cut(Strike::Sweep);
        let scene = Scene::of(&of);
        let cut = Cut { of, clock: 0.0, ahead: 0.16, landed: None, tick: 0, scene, views: None, heard: 0, room: 1.0 };
        let mut finish = Finish(Some(cut));
        assert_eq!((finish.next_sound(), finish.next_sound()), (Some(Sound::Hush), None));
        let mut heard = Vec::new();
        for step in 0..200 {
            let cut = finish.0.as_mut().unwrap();
            (cut.landed, cut.clock) = (Some(LEAD), LEAD + step as f32 / 60.0);
            heard.extend(finish.next_sound().map(|sound| (sound, step)));
        }
        let [(Sound::Sever, 0), (Sound::Part, parts), (Sound::Destroyed, bursts)] = heard[..] else { panic!("{heard:?}") };
        assert!((45..=50).contains(&parts) && (105..=115).contains(&bursts), "{parts} {bursts}");
    }

    #[test]
    fn time_is_slowest_while_the_blade_goes_through_and_then_comes_back() {
        let of = cut(Strike::Lunge);
        let mut cut =
            Cut { of, clock: 0.0, ahead: 0.16, landed: None, tick: 0, scene: Scene::of(&of), views: None, heard: 0, room: 1.0 };
        assert!((0.2..0.4).contains(&cut.speed()) && !cut.is_over());
        cut.landed = Some(0.6);
        let speed = |cut: &mut Cut, since: f32| {
            cut.clock = 0.6 + since;
            cut.speed()
        };
        assert_eq!((speed(&mut cut, 0.0), speed(&mut cut, STROKE)), (SLOWEST, SLOWEST));
        assert!((speed(&mut cut, STROKE + HANGS + 0.5) - SLOW).abs() < 1e-3 && !cut.is_over());
        assert!(speed(&mut cut, STROKE + HANGS + SLIDES + BURSTS + BACK) > 0.99 && cut.is_over() && cut.staged() < 1e-3);
    }
}
