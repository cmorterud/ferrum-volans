//! Deciding on a move while time nearly stands still (`mech_sim::commit`), as the player sees it.
//!
//! The same inputs always lead to the same fight, bots included. So for as long as the player decides, the move is
//! played out on copies with everybody else in them, once for each weapon that it could end with, and again whenever the
//! player steers it elsewhere. The line, the ghosts and the word about each weapon are all read off those copies, and
//! the press of a trigger gives the fight the very order that the copy was given: what was shown is what happens. That
//! holds until the move is over. After that the player does something else again, and nobody can know what.

use crate::arms;
use crate::art::Drawn;
use crate::bindings::{Act, Bindings};
use crate::camera::ChaseCamera;
use crate::combat::{self, Quads};
use crate::controls::{Choice, Controls};
use crate::finish::Finish;
use crate::hud::small;
use crate::look::art_shows;
use crate::pads::Names;
use crate::sim::{Others, PLAYER, Shown, Sim, vec3};
use crate::view_tuning::ViewTuning;
use crate::{Draw, Options};
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::camera::primitives::Aabb;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::view::ColorGrading;
use bevy::tasks::{AsyncComputeTaskPool, Task, TaskPool, block_on};
use mech_art::shadows::Caster;
use mech_sim::{Buttons, EventKind, Input, Slot, Weapon, World as SimWorld};
use std::f32::consts::TAU;
use std::sync::Arc;
use web_time::Instant;

/// The middle of a mech above its feet, where the line goes.
const MIDDLE: Vec3 = Vec3::new(0.0, 10.0, 0.0);
/// Ticks that a move takes at the very most.
const LONGEST: usize = 240;
/// A shot that comes no nearer than this to the way isn't shown, nor are more than so many.
const NEAR: f32 = 150.0;
const MOST_SHOTS: usize = 70;
/// How near to a place where the player is hurt the line is red. A distance, not a time: at the end of a move the mech is so slow
/// that a few ticks are hidden behind its ghost.
const REDDENS: f32 = 16.0;
/// Seconds on a clock on the wall that slowing down takes, and that a light takes along the line.
const SLOWS: f32 = 0.12;
const RUNS: f32 = 0.9;
/// The same for the camera to rise and the world to go dark, and for both to be back.
const RISES: f32 = 0.3;
const SINKS: f32 = 0.45;
/// Seconds after time slows before a press counts. One that comes sooner was still meant for the fight.
const SETTLES: f32 = 0.2;
/// Seconds that there are to decide against somebody at another copy of the game. Time can't slow down for one of two, so
/// whoever decides hangs there with nobody at the controls, and has to be quick about it.
const RUSHES: f32 = 1.6;
/// How far the camera rises then. They have to see what is coming.
const PEEKS: f32 = 0.4;
/// How much darker the world is then, in stops, and how much of its color it keeps.
const DARKER: f32 = 1.7;
const COLOR: f32 = 0.85;

const OWN: Vec3 = Vec3::new(0.06, 1.0, 2.5);
const HURT: Vec3 = Vec3::new(4.0, 0.1, 0.03);
const THEIRS: Vec3 = Vec3::new(2.0, 0.6, 0.06);
const STRIKES: Vec3 = Vec3::new(2.6, 2.1, 0.7);

/// What the player is deciding on or has just decided on.
#[derive(Resource, Default)]
pub struct Plan {
    /// Whether it was being decided on in the last frame, and for how long on a clock on the wall.
    poised: bool,
    clock: f32,
    /// How far time is slowed down, from 0 to 1, and how far the camera has risen and the world gone dark for it.
    slow: f32,
    lift: f32,
    /// What comes of the move with each thing it could end with: nothing first, and then every weapon there is.
    options: Vec<Seen>,
    /// Which of them the line and the ghosts are of.
    shows: usize,
    /// The blocks that the player's mech and the one it goes for are made of, seen from where each stands.
    forms: Vec<(usize, Vec<Mat4>)>,
    /// What is being looked at right now, on other threads.
    looking: Option<Looking>,
    /// A run that is to come out the same each time waits for that.
    waits: bool,
    /// How often it was looked ahead for this one, and the most milliseconds until that was there to see.
    looks: (u32, f32),
    /// How many moves were made.
    made: usize,
}

impl Plan {
    /// Whether what it could end with is on the screen, at the top, to pick from.
    pub fn asks(&self) -> bool {
        self.poised && !self.options.is_empty()
    }

    fn seen(&self) -> Option<&Seen> {
        self.options.get(self.shows)
    }

    /// Shows what was being looked at, and makes it what a press would do. If it isn't through, that waits for it.
    fn takes_in(&mut self, controls: &mut Controls) {
        if let Some(Looking { wish, since, options }) = self.looking.take() {
            self.options = options.into_iter().map(block_on).collect();
            self.looks = (self.looks.0 + 1, self.looks.1.max(since.elapsed().as_secs_f32() * 1e3));
            controls.order = Some(wish);
        }
    }

    /// How far everything is slowed down, from 0 to 1.
    pub fn slows(&self) -> f32 {
        self.slow
    }

    /// How far the camera has risen to look down on it, from 0 to 1.
    pub fn lifts(&self) -> f32 {
        self.lift * self.lift * (3.0 - 2.0 * self.lift)
    }
}

/// What comes of an order, read off a copy.
struct Seen {
    order: Input,
    /// The tick that the copy was made at.
    tick: u32,
    /// Where the player's mech is after each tick, and the damage that it takes in that.
    path: Vec<(Vec3, f32)>,
    /// Which way it faces in the end.
    yaw: f32,
    /// Whom it goes for: who that is, where they are after each tick, and which way they face in the end.
    foe: Option<(usize, Vec<Vec3>, f32)>,
    shots: Vec<Flight>,
    /// What it ends with, if with anything.
    weapon: Option<Weapon>,
    /// The damage that its attack does before the move is over, and whether more of it is still in the air then.
    deals: f32,
    flies_on: bool,
}

/// A look ahead that isn't through yet: for which wish, and since when.
struct Looking {
    wish: Input,
    since: Instant,
    options: Vec<Task<Seen>>,
}

/// A shot of somebody else's: where it is after each tick from this one on, and whether it strikes the player.
struct Flight {
    from: usize,
    places: Vec<Vec3>,
    strikes: bool,
}

impl Flight {
    /// How near it comes to the player, at the same moment.
    fn nears(&self, path: &[(Vec3, f32)]) -> f32 {
        let gaps = self.places.iter().zip(path.iter().skip(self.from)).map(|(shot, (own, _))| shot.distance(*own + MIDDLE));
        gaps.fold(f32::MAX, f32::min)
    }
}

pub fn plugin(app: &mut App) {
    // In a browser nothing can: its other tasks only go on once the frame is over.
    let waits = app.world().resource::<Options>().scripted() && cfg!(not(target_arch = "wasm32"));
    app.insert_resource(Plan { waits, ..default() })
        .add_systems(Startup, build)
        .add_systems(RunFixedMainLoop, decide.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop))
        .add_systems(Update, (show, darken).in_set(Draw::Hud))
        .add_systems(Update, pose.in_set(Draw::Effects).before(combat::draw).run_if(art_shows));
}

/// Plays an order out on a copy, up to the moment that the player can do something else again.
fn foresee(world: &SimWorld, others: &Others, order: Input) -> Seen {
    let (mut world, mut others) = (world.clone(), others.clone());
    let own = world.side(PLAYER);
    let yaw_of = |world: &SimWorld, mech: usize| f32::from(world.mechs[mech].body_yaw) / 65_536.0 * TAU;
    let slot = Slot::MOUNTS.into_iter().find(|slot| order.buttons.has(slot.button()));
    let weapon =
        slot.map(|slot| if world.mechs[PLAYER].blade.open() { Weapon::Blade } else { world.mechs[PLAYER].loadout.weapon(slot) });
    let fired: Vec<u32> = world.projectiles.iter().map(|shot| shot.id).collect();
    let mut seen = Seen {
        order,
        tick: world.tick,
        path: Vec::with_capacity(80),
        yaw: 0.0,
        foe: None,
        shots: Vec::new(),
        weapon,
        deals: 0.0,
        flies_on: false,
    };
    let mut flights: HashMap<u32, Flight> = HashMap::default();
    for tick in 0..LONGEST {
        let inputs = others.after(if tick == 0 { order } else { Input::default() }, &world);
        let before = world.mechs[PLAYER].armor;
        world.step(&inputs);
        let player = &world.mechs[PLAYER];
        let at = vec3(player.position);
        seen.path.push((at, (before - player.armor).to_num::<f32>().max(0.0)));
        if tick == 0 {
            seen.foe = player.commit.target.map(usize::from).filter(|foe| world.is_mech(*foe)).map(|foe| (foe, Vec::new(), 0.0));
        }
        if let Some((foe, places, yaw)) = &mut seen.foe {
            places.push(vec3(world.mechs[*foe].position));
            *yaw = yaw_of(&world, *foe);
        }
        for shot in world.projectiles.iter().filter(|shot| world.side(usize::from(shot.owner)) != own) {
            let flight = flights.entry(shot.id).or_insert(Flight { from: tick, places: Vec::new(), strikes: false });
            flight.places.push(vec3(shot.position));
        }
        for event in &world.events {
            match event.kind {
                EventKind::Hit { by: PLAYER, damage, weapon: with, .. } if Some(with) == weapon => {
                    seen.deals += damage.to_num::<f32>();
                }
                // Whatever is gone now and was right here a tick ago is what struck.
                EventKind::Hit { .. } if event.mech == PLAYER => {
                    let gone = flights.values_mut().filter(|flight| flight.from + flight.places.len() == tick);
                    let near = |flight: &Flight| flight.places.last().map_or(f32::MAX, |last| last.distance(at + MIDDLE));
                    if let Some(flight) = gone.min_by(|a, b| near(a).total_cmp(&near(b))).filter(|flight| near(flight) < 60.0) {
                        flight.strikes = true;
                    }
                }
                _ => {}
            }
        }
        if !world.mechs[PLAYER].commit.under_way() {
            break;
        }
    }
    seen.yaw = yaw_of(&world, PLAYER);
    let still = |shot: &mech_sim::Projectile| usize::from(shot.owner) == PLAYER && !fired.contains(&shot.id);
    seen.flies_on = world.projectiles.iter().any(|shot| still(shot) && Some(shot.weapon) == weapon);
    let mut shots: Vec<(f32, u32, Flight)> = flights
        .into_iter()
        .map(|(id, flight)| (if flight.strikes { 0.0 } else { flight.nears(&seen.path) }, id, flight))
        .filter(|(near, _, flight)| *near < NEAR && flight.places.len() > 1)
        .collect();
    shots.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    shots.truncate(MOST_SHOTS);
    seen.shots = shots.into_iter().map(|(_, _, flight)| flight).collect();
    seen
}

/// Looks at everything that a move could end with, on other threads: with a whole battle in it that takes as long as a
/// frame or two.
fn look(sim: &Sim, wish: Input) -> Looking {
    let weapons = ORDER.into_iter().filter(|slot| arms::called(sim, *slot, Names::Pad(default())).is_some());
    let blade = sim.player().blade.open();
    let button = |slot: Slot| if blade && slot == Slot::LeftHand { Buttons::SHOULDERS } else { slot.button() };
    let ends = std::iter::once(Buttons::QUICK_BOOST).chain(weapons.map(button));
    let now = Arc::new((sim.world.clone(), sim.others()));
    let pool = AsyncComputeTaskPool::get_or_init(TaskPool::default);
    let options = ends.map(|buttons| {
        let now = now.clone();
        pool.spawn(async move { foresee(&now.0, &now.1, Input { buttons, ..wish }) })
    });
    Looking { wish, since: Instant::now(), options: options.collect() }
}

/// How many seconds there are to decide. There is no end to them on a practice range.
fn time_for_it(sim: &Sim, view: &ViewTuning) -> Option<f32> {
    let most = if sim.far.is_some() { view.commit_decides.min(RUSHES) } else { view.commit_decides };
    sim.world.practice.is_none().then_some(most)
}

/// Slows time down for as long as the player decides, and keeps what they see up with what they want.
fn decide(
    sim: Res<Sim>,
    view: Res<ViewTuning>,
    finish: Res<Finish>,
    mut controls: ResMut<Controls>,
    mut plan: ResMut<Plan>,
    mut time: ResMut<Time<Virtual>>,
) {
    // What is watched again was decided long ago, and goes as fast as the viewer wants it to.
    if sim.is_replay() {
        if plan.poised || !plan.options.is_empty() {
            *plan = Plan { waits: plan.waits, made: plan.made, ..default() };
        }
        return;
    }
    let commit = &sim.player().commit;
    if !commit.poised && !plan.poised && plan.slow == 0.0 && plan.lift == 0.0 && plan.options.is_empty() {
        return;
    }
    // What passed on a clock on the wall, unless it was paused.
    let seconds = time.delta_secs() / time.effective_speed().max(0.001);
    let begins = commit.poised && !plan.poised;
    plan.poised = commit.poised;
    if begins {
        (plan.clock, plan.looks, plan.shows) = (0.0, (0, 0.0), 0);
        plan.options.clear();
        plan.forms.clear();
        plan.looking = None;
        (controls.choice, controls.chooses, controls.order) = (Choice::Open, false, None);
    } else if commit.poised {
        plan.clock += seconds;
        controls.chooses = plan.clock >= SETTLES && controls.order.is_some();
        // Nothing goes off that nobody picked. On a practice range there is all the time in the world.
        if controls.choice == Choice::Open && time_for_it(&sim, &view).is_some_and(|most| plan.clock >= most) {
            controls.choice = Choice::Off;
        }
    }
    if commit.poised && controls.scripted {
        play(&mut controls, plan.clock, seconds, plan.made, sim.far.is_some());
    }
    let decides = commit.poised && controls.choice == Choice::Open;
    let tick = sim.world.tick;
    if decides {
        if plan.looking.as_ref().is_some_and(|looking| looking.options.iter().all(Task::is_finished)) {
            plan.takes_in(&mut controls);
        }
        let wish = controls.wish();
        let known = controls.order == Some(wish) && plan.seen().is_some_and(|seen| seen.tick == tick);
        if !known && plan.looking.is_none() {
            plan.looking = Some(look(&sim, wish));
            if plan.waits {
                plan.takes_in(&mut controls);
            }
        }
    } else if commit.poised
        && let Choice::Goes(attack) = controls.choice
    {
        plan.looking = None;
        plan.shows = plan.options.iter().position(|seen| seen.order.buttons == attack).unwrap_or(0);
        if let (Some(aim), Some(true)) = (controls.order, plan.seen().map(|seen| seen.tick != tick)) {
            // The fight went on by a tick since that was looked at, which changes a little of what is going to happen.
            plan.options = vec![foresee(&sim.world, &sim.others(), Input { buttons: attack, ..aim })];
            plan.shows = 0;
        }
    }
    if !commit.poised {
        if controls.order.take().is_some() {
            let (looks, most) = plan.looks;
            let (choice, clock) = (controls.choice, plan.clock);
            plan.made += usize::from(choice != Choice::Off);
            info!("a move: {choice:?} after {clock:.1} s, by tick {tick}: {looks} looks ahead, {most:.1} ms at most");
        }
        (controls.choice, controls.chooses, plan.looking) = (Choice::Open, false, None);
        // It stays up until the mech has flown it.
        if !commit.under_way() {
            plan.options.clear();
        }
    }
    // Not at once, but back to full speed in the very frame that the player lets go.
    let slow = if decides && sim.far.is_none() { (plan.slow + seconds / SLOWS).min(1.0) } else { 0.0 };
    // A cut that ends somebody has a pace of its own.
    if slow != plan.slow || slow > 0.0 && !finish.is_shown() {
        time.set_relative_speed(1.0 + (view.commit_slow - 1.0) * slow * (2.0 - slow));
    }
    plan.slow = slow;
    let most = if sim.far.is_some() { PEEKS } else { 1.0 };
    plan.lift = if decides { (plan.lift + seconds / RISES).min(most) } else { (plan.lift - seconds / SINKS).max(0.0) };
}

/// What a scripted run decides on, for whoever watches: from one side to the other, and then an attack.
fn play(controls: &mut Controls, clock: f32, seconds: f32, made: usize, rushes: bool) {
    let side = if made.is_multiple_of(2) { 1.0 } else { -1.0 };
    let across = ((clock - 0.35) / 0.6).clamp(0.0, 1.0);
    let sweep = across * across * (3.0 - 2.0 * across);
    let turn = if (0.35..0.95).contains(&clock) { side * 0.5 * seconds } else { 0.0 };
    let attack = [Slot::RightHand, Slot::Shoulders, Slot::LeftHand][made % 3].button();
    let choice = if clock > if rushes { RUSHES - 0.4 } else { 1.75 } { Choice::Goes(attack) } else { Choice::Open };
    controls.plays(Vec2::new(side * (1.0 - 2.0 * sweep), 0.55), turn, choice);
}

/// The way, what flies across it, and what comes of the attack. `own` is where the player's mech is drawn.
pub fn draw(plan: &Plan, own: Vec3, view: &Transform, glow: &mut Quads) {
    let Some(seen) = plan.seen() else { return };
    // Whatever is picked in the end, it shouldn't come as a surprise.
    let options = if plan.poised { &plan.options[..] } else { std::slice::from_ref(seen) };
    // What is on its way already only leaves a trace of it.
    // The dark takes some of it away again.
    let strong = if plan.poised { 0.5 + 1.8 * plan.lift } else { 0.5 + 0.7 * plan.lift };
    let thin = |at: Vec3, half: f32, share: f32| half.max(view.translation.distance(at) * share);
    let last = seen.path.len() - 1;
    let paths = options.iter().flat_map(|seen| &seen.path);
    let wounds: Vec<Vec3> = paths.filter(|(_, damage)| *damage > 0.0).map(|(at, _)| *at).collect();
    let hurts = |at: Vec3| wounds.iter().any(|wound| wound.distance(at) < REDDENS);
    let line = |half: f32, share: f32, bright: f32| -> Vec<(Vec3, f32, Vec4)> {
        let point = |at: Vec3| {
            let (color, wider) = if hurts(at) { (HURT, 1.7) } else { (OWN, 1.0) };
            (at + MIDDLE, thin(at, half * wider, share * wider), (color * bright * strong).extend(1.0))
        };
        std::iter::once(own).chain(seen.path.iter().map(|(at, _)| *at)).map(point).collect()
    };
    // From close by, as when flying it, its shine would fill the picture.
    glow.band(&line(6.0, 0.016, if plan.poised { 0.22 } else { 0.05 }), 0.8, view);
    glow.band(&line(1.5, 0.0045, 1.0), 1.0, view);
    let end = seen.path[last].0 + MIDDLE;
    if let Some((foe, places, _)) = &seen.foe {
        let way: Vec<_> =
            places.iter().map(|at| (*at + MIDDLE, thin(*at, 0.4, 0.001), (THEIRS * 0.5 * strong).extend(1.0))).collect();
        glow.band(&way, 0.6, view);
        let hits = options.iter().any(|seen| seen.deals > 0.0);
        if let Some(there) = places.last().filter(|_| *foe != PLAYER && (hits || plan.poised)) {
            let to = *there + MIDDLE;
            let lands = if hits { 1.0 } else { 0.25 };
            let point = |step: i32| {
                let at = end.lerp(to, step as f32 / 10.0);
                // In dashes, so that it isn't taken for a part of the way.
                let shows = if step % 2 == 0 { 1.0 } else { 0.35 };
                (at, thin(at, 0.5, 0.0013), (STRIKES * lands * strong * shows).extend(1.0))
            };
            glow.band(&(0..=10).map(point).collect::<Vec<_>>(), 0.7, view);
            if hits {
                glow.spot(to, 9.0, view, (STRIKES * 0.7 * strong).extend(1.0));
            }
        }
    }
    if !plan.poised {
        return;
    }
    for wound in &wounds {
        glow.spot(*wound + MIDDLE, thin(*wound, 11.0, 0.03), view, (HURT * 0.5 * strong).extend(1.0));
    }
    for (mech, blocks) in &plan.forms {
        let (at, yaw, color) = match &seen.foe {
            _ if *mech == PLAYER => (seen.path[last].0, seen.yaw, if hurts(seen.path[last].0) { HURT * 0.6 } else { OWN }),
            Some((foe, places, yaw)) if foe == mech => (places[last], *yaw, THEIRS),
            _ => continue,
        };
        let stands = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), at);
        draw_ghost(blocks, stands, color * 0.95 * strong, view, glow);
    }
    // A light runs along the way and one along each shot, all at the same moment, so that it shows who is where when.
    let now = (plan.clock / RUNS).fract() * last as f32;
    let at_moment = |places: &dyn Fn(usize) -> Option<Vec3>| {
        let (one, other) = (places(now as usize)?, places(now as usize + 1)?);
        Some(one.lerp(other, now.fract()))
    };
    if let Some(at) = at_moment(&|tick| seen.path.get(tick).map(|(at, _)| *at + MIDDLE)) {
        glow.spot(at, thin(at, 3.4, 0.012), view, (OWN * 1.6).extend(1.0));
        glow.spot(at, thin(at, 1.3, 0.005), view, Vec4::splat(5.0));
    }
    for shot in &seen.shots {
        let (color, bright) = if shot.strikes { (HURT, 0.9) } else { (THEIRS, 0.3) };
        let count = shot.places.len() as f32;
        let point = |(step, at): (usize, &Vec3)| {
            // It fades in from where the shot is now.
            let shows = 0.35 + 0.65 * (step as f32 / count);
            (*at, thin(*at, 0.22, 0.0008), (color * bright * shows * strong).extend(1.0))
        };
        let steps = shot.places.iter().enumerate().filter(|(step, _)| step % 3 == 0 || *step + 1 == shot.places.len());
        glow.band(&steps.map(point).collect::<Vec<_>>(), 0.4, view);
        if let Some(at) = at_moment(&|tick| shot.places.get(tick.checked_sub(shot.from)?).copied()) {
            glow.spot(at, thin(at, 1.3, 0.005), view, (color * 1.4 * strong).extend(1.0));
        }
    }
}

/// Takes down how both mechs stand once there is something to show, from the shapes that cast their shadows.
fn pose(
    mut plan: ResMut<Plan>,
    (drawn, shown): (Query<(Entity, &Drawn)>, Res<Shown>),
    children: Query<&Children>,
    shapes: Query<(&Aabb, &GlobalTransform, &InheritedVisibility), With<Caster>>,
) {
    let foe = match plan.seen() {
        Some(seen) if plan.poised && plan.forms.is_empty() => seen.foe.as_ref().map(|(foe, ..)| *foe),
        _ => return,
    };
    let form = |mech: usize| {
        let (body, _) = drawn.iter().find(|(_, drawn)| drawn.mech == mech)?;
        // As good as still by now, so where it is drawn in this frame is where it was in the last one.
        let stands = shown.0[mech];
        let turn = Quat::from_rotation_y(stands.body_yaw);
        let own = Mat4::from_rotation_translation(turn, stands.position).inverse();
        let parts = children.iter_descendants(body).filter_map(|part| shapes.get(part).ok()).filter(|(.., shows)| shows.get());
        let parts = parts.map(|(block, at, _)| {
            let half = Vec3::from(block.half_extents) * 1.25;
            own * at.to_matrix() * Mat4::from_scale_rotation_translation(half, Quat::IDENTITY, block.center.into())
        });
        Some((mech, parts.collect()))
    };
    plan.forms = std::iter::once(PLAYER).chain(foe).filter_map(form).collect();
}

/// A mech made of light, standing here. Of each of its blocks only the sides that face the viewer are drawn.
fn draw_ghost(blocks: &[Mat4], stands: Mat4, color: Vec3, view: &Transform, glow: &mut Quads) {
    for block in blocks {
        let place = stands * *block;
        let middle = place.transform_point3(Vec3::ZERO);
        for axis in 0..3 {
            let [out, across, along] = [0, 1, 2].map(|step| place.col((axis + step) % 3).truncate());
            let out = if out.dot(view.translation - middle) < 0.0 { -out } else { out };
            // Lit from above, or it would be one flat patch.
            let lit = 0.55 + 0.45 * out.normalize_or(Vec3::Y).y;
            let paint = (color * lit).extend(1.0);
            let corner = |a: f32, b: f32| middle + out + across * a + along * b;
            glow.quad([corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)], (0.5, 0.5), (paint, paint));
        }
    }
}

/// The world steps back behind the line and the ghosts.
fn darken(plan: Res<Plan>, mut grading: Single<&mut ColorGrading, With<ChaseCamera>>) {
    let (exposure, color) = (-DARKER * plan.lifts(), 1.0 - (1.0 - COLOR) * plan.lifts());
    let global = &grading.global;
    if (global.exposure, global.post_saturation) != (exposure, color) {
        (grading.global.exposure, grading.global.post_saturation) = (exposure, color);
    }
}

#[derive(Component, Clone, Copy)]
enum Piece {
    /// Around it all.
    All,
    /// What is left of the time.
    Time,
    /// One of the things to press: its key, what that does, and what comes of it.
    Attack(usize),
    /// What the way there costs.
    Says,
    /// How to get out of it.
    Out,
}

/// In the order of the arms at the bottom of the screen. After them comes a dash without an attack.
const ORDER: [Slot; 3] = [Slot::RightHand, Slot::LeftHand, Slot::Shoulders];
const PALE: Color = Color::srgb(0.6, 0.92, 1.0);
const DARK: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
const DULL: Color = Color::srgba(0.75, 0.8, 0.86, 0.6);
const BAD: Color = Color::srgb(1.0, 0.45, 0.35);
const HITS: Color = Color::srgb(1.0, 0.86, 0.4);

fn build(mut commands: Commands) {
    let column = Node {
        position_type: PositionType::Absolute,
        top: percent(9),
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(9),
        ..default()
    };
    commands.spawn((Piece::All, column, Visibility::Hidden)).with_children(|all| {
        all.spawn((Node { width: px(420), height: px(6), ..default() }, BackgroundColor(DARK))).with_child((
            Piece::Time,
            Node { width: percent(100), height: percent(100), ..default() },
            BackgroundColor(PALE),
        ));
        all.spawn((Text::new("PRESS ONE TO GO"), small(18.0), TextColor(Color::WHITE)));
        all.spawn(Node { column_gap: px(10), ..default() }).with_children(|row| {
            for index in 0..=ORDER.len() {
                let frame = Node { padding: UiRect::axes(px(16), px(6)), min_width: px(150), ..default() };
                let text = (Text::default(), small(18.0), TextColor(PALE), TextLayout::justify(Justify::Center));
                row.spawn((Piece::Attack(index), frame, BackgroundColor(DARK), text));
            }
        });
        all.spawn((Piece::Says, Text::default(), small(20.0), TextColor(PALE), TextLayout::justify(Justify::Center)));
        all.spawn((Piece::Out, Text::default(), small(16.0), TextColor(DULL), TextLayout::justify(Justify::Center)));
    });
}

/// What comes of an attack, in a word.
fn outcome(seen: &Seen) -> (&'static str, Color) {
    match seen.weapon {
        // It is there to hold up, and not to hit with.
        None | Some(Weapon::Ward | Weapon::Guard | Weapon::Bare | Weapon::Brace) => ("", PALE),
        _ if seen.deals > 0.0 => ("HITS", HITS),
        // What happens to it then isn't known: the player does something else again.
        _ if seen.flies_on => ("MAY HIT", PALE),
        _ => ("MISSES", DULL),
    }
}

/// What the way there costs, whatever it ends with.
fn price(options: &[Seen]) -> (String, Color) {
    let costs = options.iter().map(|seen| seen.path.iter().map(|(_, damage)| damage).sum::<f32>().round());
    let (least, most) = costs.fold((f32::MAX, 0.0_f32), |(least, most), cost| (least.min(cost), most.max(cost)));
    match (least, most) {
        (_, 0.0) => ("NOTHING HITS YOU".into(), PALE),
        _ if least == most => (format!("YOU ARE HIT FOR {most}"), BAD),
        _ => (format!("YOU ARE HIT FOR {least} TO {most}"), BAD),
    }
}

fn show(
    plan: Res<Plan>,
    sim: Res<Sim>,
    view: Res<ViewTuning>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    mut pieces: Query<(&Piece, &mut Node, &mut Visibility, Option<(&mut Text, &mut TextColor)>)>,
) {
    let on = plan.asks();
    let names = controls.names(&bindings);
    for (piece, mut node, mut visibility, text) in &mut pieces {
        if let Piece::All = piece {
            visibility.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
        }
        if !on {
            continue;
        }
        let said = match *piece {
            Piece::All => None,
            Piece::Time => {
                let left = time_for_it(&sim, &view).map_or(1.0, |most| 1.0 - plan.clock / most);
                node.width = percent(100.0 * left.clamp(0.0, 1.0));
                None
            }
            Piece::Attack(index) => {
                let called = match ORDER.get(index) {
                    Some(slot) => arms::called(&sim, *slot, names),
                    None => Some(("DASH ONLY", names.key(Act::Dash))),
                };
                node.display = if called.is_some() { Display::Flex } else { Display::None };
                // They were looked at in the same order as they stand here, after the dash alone.
                let before = ORDER.iter().take(index).filter(|slot| arms::called(&sim, **slot, names).is_some()).count();
                let seen = plan.options.get(if index < ORDER.len() { before + 1 } else { 0 });
                called.zip(seen).map(|((name, key), seen)| {
                    let (comes, color) = outcome(seen);
                    (format!("{key}\n{name}\n{comes}"), color)
                })
            }
            Piece::Says => Some(price(&plan.options)),
            Piece::Out => {
                let waste = sim.world.tuning.commit_waste;
                Some((format!("{}: CANCEL, COSTS {waste}% NERVE", names.key(Act::Reprisal)), DULL))
            }
        };
        if let (Some((words, paint)), Some((mut text, mut color))) = (said, text) {
            text.set_if_neq(Text(words));
            color.set_if_neq(TextColor(paint));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Fight, Happened, step};
    use mech_sim::{Fp, MissionKind, Place};

    /// A fight in which every frame is one tick, and nobody at the controls but the test.
    fn duel(seed: u32, place: Place) -> App {
        fighting(seed, place, Fight::Duel)
    }

    fn fighting(seed: u32, place: Place, fight: Fight) -> App {
        let mut app = App::new();
        let mut tuning = crate::nerve::tuning(true);
        tuning.commit_on = Fp::ONE;
        let mut sim = Sim::new(place, fight, tuning, &[default(); 2]);
        // On into the fight, to where there is something in the air.
        for _ in 0..400 + seed * 37 {
            let mut inputs = vec![Input::default()];
            inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1)));
            sim.world.step(&inputs);
            let full = sim.world.tuning_of(PLAYER).armor_max;
            (sim.world.mechs[PLAYER].armor, sim.world.mechs[PLAYER].impact) = (full, Fp::ZERO);
        }
        sim.world.mechs[PLAYER].nerve.charge = Fp::ONE;
        app.insert_resource(sim)
            .init_resource::<Controls>()
            .insert_resource(Plan { waits: true, ..default() })
            .init_resource::<Finish>()
            .init_resource::<ViewTuning>()
            .init_resource::<Time<Virtual>>()
            .add_message::<Happened>()
            .add_systems(Update, (step, decide).chain());
        app
    }

    fn hands(app: &mut App, stick: Vec2, choice: Choice) {
        app.world_mut().resource_mut::<Controls>().plays(stick, 0.0, choice);
        app.update();
    }

    /// Presses the button for long enough, and lets go of it.
    fn poise(app: &mut App) {
        for _ in 0..12 {
            app.world_mut().resource_mut::<Sim>().world.mechs[PLAYER].nerve.charge = Fp::ONE;
            app.world_mut().resource_mut::<Controls>().tap(Buttons::REPRISAL);
            hands(app, Vec2::ZERO, Choice::Open);
        }
        assert!(app.world().resource::<Sim>().player().commit.poised);
    }

    /// Picks each of these in turn once it was looked ahead, and has the fight go on as was seen.
    fn comes_true(app: &mut App, attack: Buttons, name: &str) -> usize {
        poise(app);
        hands(app, Vec2::new(1.0, 0.2), Choice::Open);
        hands(app, Vec2::new(-0.7, 0.7), Choice::Open);
        let options = std::mem::take(&mut app.world_mut().resource_mut::<Plan>().options);
        let blade = app.world().resource::<Sim>().player().blade.open();
        assert_eq!(options.len(), if blade { 3 } else { 4 }, "a dash alone, and one with each weapon");
        let seen = options.into_iter().find(|seen| seen.order.buttons == attack).unwrap();
        let armor = |app: &App| app.world().resource::<Sim>().player().armor.to_num::<f32>();
        let mut struck = 0;
        // The hands do something else in the very moment that they pick it, and after it.
        for (tick, (at, damage)) in seen.path.iter().enumerate() {
            let before = armor(app);
            hands(app, Vec2::new(0.3, -1.0), Choice::Goes(attack));
            let sim = app.world().resource::<Sim>();
            assert_eq!(vec3(sim.player().position), *at, "{name}, tick {tick}");
            assert!((before - armor(app) - damage).abs() < 0.01, "{name}, tick {tick}");
            struck += usize::from(*damage > 0.0);
        }
        assert!(!app.world().resource::<Sim>().player().commit.under_way(), "it is over when that was said");
        struck
    }

    const ENDS: [Buttons; 4] = [Buttons::RIGHT_HAND, Buttons::SHOULDERS, Buttons::LEFT_HAND, Buttons::QUICK_BOOST];

    #[test]
    fn what_is_shown_is_what_happens_whatever_is_picked() {
        let mut struck = 0;
        for (seed, place) in [(0, Place::Colony), (1, Place::Glacier), (2, Place::Forge), (3, Place::Tether), (4, Place::Drum)] {
            struck += comes_true(&mut duel(seed, place), ENDS[seed as usize % 4], &format!("{place:?}"));
        }
        assert!(struck > 0, "nobody was hit in any of them, so this says little");
    }

    /// With everybody who is in it.
    #[test]
    fn it_holds_in_a_battle_and_in_missions_too() {
        let fights = [Fight::BATTLE, Fight::Mission(MissionKind::Flashover), Fight::Mission(MissionKind::Aftershock)];
        for (fight, attack) in fights.into_iter().zip(ENDS) {
            let place = if let Fight::Mission(kind) = fight { kind.place() } else { Place::Colony };
            comes_true(&mut fighting(3, place, fight), attack, &format!("{fight:?}"));
        }
    }

    /// Nobody asked for such moves there with a switch, and the nerve fills by itself in the copy too.
    #[test]
    fn it_works_on_a_practice_range_as_it_is() {
        let mut app = duel(0, Place::Colony);
        app.insert_resource(Sim::new(Place::Colony, Fight::Practice, default(), &[default(); 2]));
        for attack in ENDS {
            (0..70).for_each(|_| hands(&mut app, Vec2::ZERO, Choice::Open));
            assert_eq!(comes_true(&mut app, attack, "practice"), 0);
        }
    }

    /// A frame of a clock on the wall, however slow the fight is.
    fn pass(app: &mut App) {
        let mut time = app.world_mut().resource_mut::<Time<Virtual>>();
        let slowed = time.effective_speed();
        time.advance_by(std::time::Duration::from_secs_f32(slowed / 60.0));
        app.update();
    }

    #[test]
    fn once_the_time_is_up_it_is_called_off_and_time_is_as_it_was() {
        let speed = |app: &App| app.world().resource::<Time<Virtual>>().relative_speed();
        let nerve = |app: &App| app.world().resource::<Sim>().player().nerve.charge.to_num::<f32>();
        for practice in [false, true] {
            let mut app = duel(0, Place::Colony);
            if practice {
                app.insert_resource(Sim::new(Place::Colony, Fight::Practice, default(), &[default(); 2]));
            }
            // A tick passes here with every frame, and a rival that shoots would have time to stagger somebody.
            app.world_mut().resource_mut::<Sim>().world.tuning.bot_fights = Fp::ZERO;
            poise(&mut app);
            (0..300).for_each(|_| pass(&mut app));
            assert!((speed(&app) - 0.03).abs() < 1e-4 && app.world().resource::<Plan>().slows() == 1.0);
            for _ in 0..70 {
                pass(&mut app);
                assert!(!app.world().resource::<Sim>().player().commit.under_way(), "nothing goes off by itself");
            }
            let player = app.world().resource::<Sim>().player();
            assert_eq!(player.commit.poised, practice, "there is no hurry on a range");
            if !practice {
                assert!(speed(&app) == 1.0 && (0.5..0.7).contains(&nerve(&app)), "{} {}", speed(&app), nerve(&app));
            }
        }
    }

    #[test]
    fn against_somebody_at_another_copy_time_goes_on_and_there_is_little_of_it() {
        let mut app = duel(0, Place::Colony);
        poise(&mut app);
        let world = app.world().resource::<Sim>().world.clone();
        app.insert_resource(Sim::online(world, default()));
        let mut frames = 0;
        while app.world().resource::<Controls>().choice == Choice::Open {
            pass(&mut app);
            frames += 1;
            assert!(frames < 200 && app.world().resource::<Time<Virtual>>().relative_speed() == 1.0);
        }
        let seconds = frames as f32 / 60.0;
        assert!(app.world().resource::<Controls>().choice == Choice::Off && (seconds - RUSHES).abs() < 0.2, "{seconds}");
        assert!(app.world().resource::<Plan>().options.len() > 1, "and it is looked ahead all the while");
    }

    #[test]
    fn each_thing_to_press_says_what_comes_of_it() {
        let seen = |deals: f32, flies_on: bool, weapon: Option<Weapon>, costs: f32| Seen {
            order: default(),
            tick: 0,
            path: vec![(Vec3::ZERO, 0.0), (Vec3::ZERO, costs)],
            yaw: 0.0,
            foe: None,
            shots: Vec::new(),
            weapon,
            deals,
            flies_on,
        };
        let laser = Some(Weapon::Cannon);
        assert_eq!(outcome(&seen(9.0, true, laser, 0.0)).0, "HITS");
        assert_eq!(outcome(&seen(0.0, true, laser, 0.0)).0, "MAY HIT");
        assert_eq!(outcome(&seen(0.0, false, laser, 0.0)).0, "MISSES");
        assert_eq!(outcome(&seen(0.0, false, None, 0.0)).0, "");
        let price = |costs: [f32; 2]| price(&costs.map(|cost| seen(0.0, false, None, cost))).0;
        assert_eq!(price([0.0, 0.0]), "NOTHING HITS YOU");
        assert_eq!(price([12.0, 12.0]), "YOU ARE HIT FOR 12");
        assert_eq!(price([30.0, 0.0]), "YOU ARE HIT FOR 0 TO 30");
    }

    /// `cargo test --release -p mech-app how_long_looking_ahead -- --ignored --nocapture`
    #[test]
    #[ignore = "a tool: it lists how long looking ahead takes, in every kind of fight"]
    fn how_long_looking_ahead_takes() {
        let missions = MissionKind::ALL.into_iter().map(|kind| (kind.place(), Fight::Mission(kind)));
        for (place, fight) in [(Place::Colony, Fight::Duel), (Place::Colony, Fight::BATTLE)].into_iter().chain(missions) {
            let (mut times, mut own, mut length) = (Vec::new(), Vec::new(), 0);
            for seed in 0..8 {
                let mut app = fighting(seed * 4, place, fight);
                app.world_mut().resource_mut::<Sim>().world.mechs[PLAYER].tanks = None;
                app.world_mut().resource_mut::<Sim>().world.mechs[PLAYER].stagger_ticks = 0;
                (0..12).for_each(|_| {
                    app.world_mut().resource_mut::<Controls>().tap(Buttons::REPRISAL);
                    app.update();
                });
                let sim = app.world().resource::<Sim>();
                for _ in 0..5 {
                    let from = Instant::now();
                    let looking = look(sim, Input { move_right: 90, move_forward: 90, ..default() });
                    own.push(from.elapsed().as_secs_f32() * 1e3);
                    looking.options.into_iter().for_each(|seen| length = block_on(seen).path.len());
                    times.push(from.elapsed().as_secs_f32() * 1e3);
                }
            }
            for times in [&mut times, &mut own] {
                times.sort_by(f32::total_cmp);
            }
            let of = |times: &[f32]| format!("{:.1} ms, {:.1} at most", times[times.len() / 2], times[times.len() - 1]);
            println!("{fight:?}: there after {}, holds up a frame for {}, {length} ticks", of(&times), of(&own));
        }
    }
}
