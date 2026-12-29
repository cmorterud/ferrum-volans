//! The light of the firebrand: the blade itself, what it leaves in the air behind it, and what flies when it
//! goes into something. Where the arm is comes from the detailed look (art.rs), or near enough from the
//! simulation in the plain one.

use crate::Draw;
use crate::art::{self, Drawn};
use crate::camera::ChaseCamera;
use crate::chain::Chains;
use crate::combat::{self, Combat, Paint, Particle, Quads, Sides, clear_of, spark};
use crate::cuts;
use crate::finish::Finish;
use crate::look::{Look, Style};
use crate::rip;
use crate::sim::{Happened, PLAYER, Shown, ShownMech, Sim, vec3};
use bevy::prelude::*;
use mech_art::blade::{Slash, Swing};
use mech_art::burnt::Fire;
use mech_art::mech::Mech as Body;
use mech_sim::{EventKind, Mech, Stance, Strike, TICKS_PER_SECOND, Tuning, Weapon};
use std::collections::VecDeque;

/// How long the blade is, and how much longer a sweep and a lunge draw it out, in metres.
const LONG: f32 = 17.0;
const SWEEP: f32 = 7.0;
const LUNGE: f32 = 5.0;
/// The same for a heavy strike that is all gathered.
const HEAVY: f32 = 15.0;
/// How much is left of the light of a blade that was just caught, and of one that was parried.
const DULL: f32 = 0.45;
const THROWN: f32 = 0.2;
/// Seconds that the star at a blade that is about to lunge takes to be all there.
const WARNS: f32 = 0.12;
/// How much longer a blade gets that is held up to parry, and how much of a flare stays in it for as long.
const PARRIES: f32 = 6.0;
/// And while it blocks: no brighter than ever, so that it can be told from a parry.
const BLOCKS: f32 = 3.0;
const UP: f32 = 0.55;
/// How far the light of a parry reaches, in metres.
const PARRIED: f32 = 54.0;
/// Seconds that what a stroke leaves in the air stays there, and that it stays white-hot.
const LINGERS: f32 = 0.46;
const FRESH: f32 = 0.15;
/// How much of its mech's speed that keeps, or a fast mech would leave it behind before anybody saw it.
const CARRIED: f32 = 0.72;
/// Seconds that the flare of a blade being lit takes, and the gash of light where one went into something.
const FLARES: f32 = 0.42;
const GASHES: f32 = 0.24;
/// Lamps for the blades nearest to the camera. They cast no shadows.
const LAMPS: usize = 3;
const LAMP: f32 = 0.6e8;

/// Every mech's blade, in the simulation's order, and what they cut open.
#[derive(Resource, Default)]
pub struct Edges {
    each: Vec<Edge>,
    gashes: Vec<Gash>,
    grinds: Vec<Grind>,
    /// What burns away in somebody's hands now, and whose it is.
    fires: Vec<(usize, Fire)>,
}

/// Two blades that hold against each other for a moment.
struct Grind {
    at: Vec3,
    units: [usize; 2],
    colors: [Vec3; 2],
    /// Seconds for which they still do, and how hard.
    left: f32,
    hard: f32,
}

/// A line of light where a blade went into something.
struct Gash {
    at: Vec3,
    way: Vec3,
    /// Half of how far it reaches.
    half: f32,
    color: Vec3,
    velocity: Vec3,
    age: f32,
}

impl Edges {
    /// The plane that somebody's blade went through in the last so many seconds, as a place on it and the way out of it, and
    /// the way that the blade went.
    pub fn swept(&self, by: usize, seconds: f32) -> Option<(Vec3, Vec3, Vec3)> {
        let strokes = &self.each.get(by)?.strokes;
        let last = strokes.back()?;
        let first = strokes.iter().find(|stroke| stroke.age <= seconds)?;
        let tip = |stroke: &Stroke| stroke.root + stroke.way * stroke.long;
        let way = (tip(last) - tip(first)).normalize_or(last.edge);
        // One that hardly turned was pushed along its edge.
        let out = if first.way.angle_between(last.way) > 0.3 { first.way.cross(last.way) } else { last.way.cross(last.edge) };
        Some((last.root, out.normalize_or(Vec3::Y), way))
    }
}

#[derive(Component)]
struct Lamp(usize);

#[derive(Default)]
struct Edge {
    /// How far it has come out, from 0 to 1.
    lit: f32,
    drawn_out: f32,
    heat: f32,
    /// Runs from 1 to 0 after it was lit.
    flare: f32,
    /// How much of a star stands at it because it is about to lunge, from 0 to 1, where that can be parried.
    warns: f32,
    /// Whether it is held up to parry.
    parries: bool,
    /// How far a heavy strike is gathered in it, from 0 to 1.
    gathered: f32,
    /// Where it was in the last frames, the newest last.
    strokes: VecDeque<Stroke>,
}

/// One frame of a blade.
#[derive(Clone, Copy)]
struct Stroke {
    root: Vec3,
    way: Vec3,
    /// Which way it cuts.
    edge: Vec3,
    long: f32,
    /// How hard it cuts the air, from 0 to 1.
    hard: f32,
    age: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Edges>().add_systems(Startup, hang_lamps).add_systems(
        Update,
        (trace, burn_up, react, shine).chain().in_set(Draw::Effects).before(combat::draw).after(art::flames),
    );
}

fn hang_lamps(mut commands: Commands) {
    for index in 0..LAMPS {
        let light = PointLight { intensity: 0.0, range: 170.0, radius: 1.0, ..default() };
        commands.spawn((Lamp(index), light, Transform::default(), Visibility::Hidden));
    }
}

/// The color of a blade at its deepest, one at its brightest.
fn deep(hot: Vec3) -> Vec3 {
    let color = hot / hot.max_element().max(0.01);
    color.map(|part| part.powf(1.12))
}

/// Seconds after a cut for which the blade waits on the side where it ended.
const WAITS: f32 = 0.85;

/// What the arm of a mech should be doing. `since` is how long ago its last strike ended, in seconds, and
/// `tick` how far this frame is on the way to the next tick. `heavy` is whether that last strike was a heavy one, and `slash` how
/// its last lunge ends.
pub fn swing_of(mech: &Mech, own: &Tuning, since: Option<(Strike, f32)>, heavy: bool, slash: Slash, tick: f32) -> Swing {
    let (blade, sweep_time) = (&mech.blade, own.sweep_time.to_num::<f32>());
    if let Some(done) = blade.gathered(own) {
        return Swing::Gather(done.to_num());
    }
    if blade.parries() {
        return Swing::Parry(0.0);
    }
    if blade.blocks() {
        return Swing::Guard;
    }
    match blade.strike {
        // It stays up there all the way, and comes down on them at the end of it.
        Some(Strike::Lunge) if blade.weight.heavy => Swing::Cleave(0.0),
        Some(Strike::Lunge) if blade.windup > 0 => Swing::Draws(slash),
        Some(Strike::Sweep) if blade.windup > 0 => Swing::Raised,
        Some(Strike::Lunge) => Swing::Lunge(slash),
        Some(Strike::Sweep) => {
            let left = (f32::from(blade.left) - tick) / TICKS_PER_SECOND as f32;
            Swing::Sweep((1.0 - left / sweep_time.max(0.01)).clamp(0.0, 1.0))
        }
        None => match since {
            Some((Strike::Lunge, ago)) if ago < 0.45 && heavy => Swing::Cleave(1.0 - (1.0 - (ago / 0.17).min(1.0)).powi(2)),
            // After the last of three it goes down at once. After the others it stays on that side for as long as another
            // one may follow, but not so far back that nobody could see it being drawn back for that.
            Some((Strike::Lunge, ago)) if ago < if slash == Slash::Over { 0.4 } else { WAITS } => {
                let (done, eases) = ((ago / 0.15).min(1.0), ((ago - 0.3) / 0.3).clamp(0.0, 1.0));
                Swing::Through(slash, 1.0 - (1.0 - done).powi(2) - 0.2 * eases * eases * (3.0 - 2.0 * eases))
            }
            Some((Strike::Sweep, ago)) if ago < 0.18 => Swing::Sweep(1.0),
            _ => Swing::Low,
        },
    }
}

/// The blade of a mech that is made of plain blocks: where it starts, its way and its edge.
fn plain(mech: &Mech, shown: &ShownMech, swing: Swing) -> (Vec3, Vec3, Vec3) {
    let body = Quat::from_rotation_y(shown.body_yaw);
    let through = |slash: Slash, done: f32| match slash {
        Slash::Down | Slash::Back => {
            let done = if slash == Slash::Down { done } else { 1.0 - done };
            let angle = 3.8 * done - 1.9;
            Vec3::new(-angle.sin(), 0.5 - done, -angle.cos())
        }
        Slash::Over => {
            let angle = 3.2 * done - 0.9;
            Vec3::new(-0.5 * angle.cos(), 0.85 * angle.cos(), -angle.sin())
        }
    };
    let way = match swing {
        Swing::Low => Vec3::new(0.7, -0.1, -0.7),
        Swing::Draws(Slash::Down) => Vec3::new(0.2, 0.7, 0.7),
        Swing::Raised => Vec3::new(-0.8, 0.1, 0.6),
        Swing::Gather(done) => Vec3::new(0.2, 0.7, 0.7).lerp(Vec3::new(0.1, 1.0, 0.1), done),
        Swing::Lunge(Slash::Down) => Vec3::new(0.9, 0.2, 0.42),
        Swing::Draws(slash) | Swing::Lunge(slash) => through(slash, 0.0),
        Swing::Through(slash, done) => through(slash, done),
        Swing::Guard => Vec3::new(-0.7, 0.66, -0.28),
        Swing::Parry(done) => Vec3::new(1.32 * done - 0.7, 0.7, -0.28),
        Swing::Drag => Vec3::new(0.1, -0.86, 0.5),
        Swing::Rip => Vec3::new(0.96, -0.06, 0.26),
        Swing::Thrown(done) => Vec3::new(0.1 + 0.5 * done, 0.6, 0.9 * done - 0.6),
        Swing::Cleave(done) => {
            let angle = 2.6 * done - 0.6;
            Vec3::new(0.1, angle.cos(), -angle.sin())
        }
        // Only the detailed look has it.
        Swing::Sever { ahead, .. } => ahead,
        Swing::Sweep(done) => {
            let angle = 2.2 - 4.4 * done;
            Vec3::new(-angle.sin(), 0.0, -angle.cos())
        }
    };
    let way = body * way.normalize();
    let edge = if mech.blade.strike == Some(Strike::Sweep) { way.cross(Vec3::Y).normalize_or(Vec3::X) } else { Vec3::Y };
    (shown.position + body * Vec3::new(3.6, 9.0, -1.5) + way * 3.0, way, edge)
}

/// Lights and puts out each blade, and remembers where it has been.
fn trace(
    time: Res<Time>,
    sim: Res<Sim>,
    sides: Sides,
    shown: Res<Shown>,
    look: Res<Look>,
    bodies: Query<(&Drawn, &Body)>,
    mut edges: ResMut<Edges>,
    mut combat: ResMut<Combat>,
    finish: Res<Finish>,
    fixed: Res<Time<Fixed>>,
    chains: Res<Chains>,
) {
    let seconds = time.delta_secs();
    let edges = &mut edges.each;
    edges.resize_with(sim.world.mechs.len(), Edge::default);
    for (index, (edge, mech)) in edges.iter_mut().zip(&sim.world.mechs).enumerate() {
        let blade = &mech.blade;
        // A sword burns too while it cuts.
        let carving = mech.carving(&sim.world.rig(index));
        // A broken guard is a blade that goes out, if only for a moment.
        let on = (blade.lit() && !blade.broken() || carving.is_some()) && mech.alive();
        // It leaps out, and sinks back.
        let was = edge.lit;
        // One that was parried sputters.
        let sputters = (time.elapsed_secs() * 71.0).sin() * (time.elapsed_secs() * 43.0).cos();
        let least = if blade.thrown() { THROWN * (1.0 + 0.6 * sputters) } else { DULL };
        let dull = on && blade.weight.bare > 0 && edge.lit > least;
        edge.lit = if dull {
            // Whoever sees that knows that nothing is in the way of the next strike.
            (edge.lit - seconds / 0.12).max(least)
        } else if on && blade.weight.bare > 0 {
            least
        } else {
            (edge.lit + if on { seconds / 0.13 } else { -seconds * finish.fades(index) / 0.2 }).clamp(0.0, 1.0)
        };
        if edge.lit == 0.0 {
            edge.strokes.clear();
            edge.flare = 0.0;
            continue;
        }
        if seconds == 0.0 {
            continue;
        }
        if was == 0.0 && blade.lit() {
            edge.flare = 1.0;
        }
        edge.flare = (edge.flare - seconds / FLARES).max(0.0);
        if blade.parries() {
            // For exactly as long as it turns something aside it burns thick and white.
            edge.flare = if edge.parries { edge.flare.max(UP) } else { 1.0 };
        }
        edge.parries = blade.parries();
        let warns = index != PLAYER && sim.world.warns(index);
        if warns && edge.warns == 0.0 {
            edge.flare = 0.8;
        }
        edge.warns = (edge.warns + if warns { seconds } else { -seconds } / WARNS).clamp(0.0, 1.0);
        // A block that is nearly worn away looks as one that is about to go out.
        let worn = if blade.blocks() { blade.weight.worn } else { mech_sim::Fp::ZERO };
        edge.heat = if blade.open() { blade.heat.max(worn).to_num() } else { 0.0 };
        let own = sim.world.rig(index).body;
        let (had, gathered) = (edge.gathered, blade.gathered(&own).map_or(0.0, |done| done.to_num::<f32>()));
        edge.gathered = if blade.weight.heavy && blade.windup == 0 { 1.0 } else { gathered };
        if had < 1.0 && edge.gathered == 1.0 {
            // All of it is in there now. It flares up, and that is the last moment to do something about it.
            edge.flare = 1.0;
        }
        let out = match blade.strike {
            _ if edge.gathered > 0.0 => HEAVY * edge.gathered,
            _ if blade.parries() => PARRIES,
            _ if blade.blocks() => BLOCKS,
            Some(Strike::Sweep) => SWEEP,
            Some(Strike::Lunge) if blade.windup == 0 => LUNGE,
            _ => 0.0,
        };
        edge.drawn_out += (out - edge.drawn_out) * (1.0 - (-18.0 * seconds).exp());
        let drawn = bodies.iter().find(|(drawn, _)| drawn.mech == index && look.shown == Style::Art);
        let place = drawn.and_then(|(_, body)| body.blade());
        let (root, way, cuts) = place.unwrap_or_else(|| {
            let swing = match carving {
                Some(carving) => cuts::swing_of(carving),
                None if sim.world.about_to_catch(index) || blade.still > 0 => Swing::Guard,
                None => swing_of(mech, &own, None, false, chains.of(index), 0.0),
            };
            plain(mech, &shown.0[index], swing)
        });
        // Along the cut that it makes, and as long as it gets.
        let guided = finish.guides(index, root, way);
        let (way, held) = guided.unwrap_or((way, 0.0));
        let bright = 1.0 - 0.4 * held;
        // The same while it is in a wall.
        let (way, ripped) = rip::guides(&sim.world, index, root, way, fixed.overstep_fraction()).unwrap_or((way, 0.0));
        edge.drawn_out += (SWEEP - edge.drawn_out) * held.max(ripped);
        let carried = shown.0[index].velocity * CARRIED * seconds;
        for stroke in &mut edge.strokes {
            stroke.age += seconds * finish.clears(index);
            stroke.root += carried;
        }
        while edge.strokes.front().is_some_and(|stroke| stroke.age > LINGERS) {
            edge.strokes.pop_front();
        }
        let turned = edge.strokes.back().map_or(0.0, |last| last.way.angle_between(way) / seconds);
        let hard = if blade.gathers() {
            0.6 * edge.gathered
        } else if blade.cutting() || carving.is_some_and(|carving| carving.made > 0 && carving.on < 0.3) {
            1.0
        } else {
            ((turned - 4.0) / 12.0).clamp(0.0, 1.0)
        };
        // It shoots out further than it is, and falls back.
        let leap = 1.0 + 0.45 * edge.flare * edge.flare;
        let long = (LONG + edge.drawn_out) * edge.lit.sqrt() * leap;
        edge.strokes.push_back(Stroke { root, way, edge: cuts, long, hard: hard * bright, age: 0.0 });
        if was < DULL && edge.lit >= DULL && blade.lit() {
            // As it is fully out, light runs off its tip.
            let hot = sides.right_hand(index).hot;
            for step in 0..36 {
                let share = step as f32 / 36.0;
                let away = way * (50.0 + 70.0 * share) + combat.scatter() * 26.0 + shown.0[index].velocity;
                let (life, thick) = (0.4 + 0.2 * combat.dice(), 0.34 + 0.12 * combat.dice());
                combat.add(Particle { drag: 2.2, fall: 26.0, ..spark(root + way * long * share, away, life, thick, hot + 1.2) });
            }
        }
    }
}

/// Sparks that run ahead of the fire from both ends of a gun to the hand that is about to hold a blade, and out of the hand
/// again as the gun comes back.
fn burn_up(
    time: Res<Time>,
    (sim, shown, look): (Res<Sim>, Res<Shown>, Res<Look>),
    sides: Sides,
    bodies: Query<(&Drawn, &Body)>,
    mut edges: ResMut<Edges>,
    mut combat: ResMut<Combat>,
    mut owed: Local<f32>,
) {
    const A_SECOND: f32 = 210.0;
    /// Seconds in which a spark covers most of the way that is left.
    const RUNS: f32 = 0.16;
    edges.fires.clear();
    if look.shown != Style::Art {
        return;
    }
    let burning = bodies.iter().filter(|(drawn, _)| drawn.present && drawn.mech < sim.world.mechs.len());
    edges.fires.extend(burning.flat_map(|(drawn, body)| body.fires().map(|fire| (drawn.mech, fire))));
    *owed = if edges.fires.is_empty() { 0.0 } else { (*owed + time.delta_secs() * A_SECOND).min(12.0) };
    let sparks = owed.floor();
    *owed -= sparks;
    for (mech, fire) in &edges.fires {
        let (hot, carried) = (sides.right_hand(*mech).hot, shown.0[*mech].velocity);
        let returns = sim.world.mechs[*mech].blade.stance == Stance::Stowing;
        for step in 0..sparks as usize {
            let end = fire.ends[usize::from(step % 3 == 2)];
            let far = fire.to - end;
            let at = end + combat.scatter() * 1.3;
            let away = if returns { far.normalize_or_zero() * -24.0 } else { far / RUNS };
            let velocity = carried + away + combat.scatter() * 11.0;
            let color = if step % 2 == 0 { hot * 1.2 + 1.0 } else { Vec3::new(5.0, 2.4, 0.8) };
            let (life, thick) = (if returns { 0.3 } else { RUNS }, 0.26 + 0.1 * combat.dice());
            combat.add(Particle { drag: 0.6, fall: if returns { 24.0 } else { 0.0 }, ..spark(at, velocity, life, thick, color) });
        }
    }
}

/// The light of the blades on whatever is around them.
fn shine(
    time: Res<Time>,
    sim: Res<Sim>,
    sides: Sides,
    edges: Res<Edges>,
    view: Single<&Transform, (With<ChaseCamera>, Without<Lamp>)>,
    mut lamps: Query<(&Lamp, &mut PointLight, &mut Transform, &mut Visibility)>,
) {
    let mut lit: Vec<_> = edges
        .each
        .iter()
        .enumerate()
        .filter_map(|(index, edge)| edge.strokes.back().map(|stroke| (index, edge, stroke)))
        .map(|(index, edge, stroke)| (stroke.root + stroke.way * stroke.long * 0.7, index, edge, stroke.hard))
        .collect();
    let away = |at: Vec3| at.distance_squared(view.translation);
    lit.sort_by(|one, other| away(one.0).total_cmp(&away(other.0)));
    for (Lamp(index), mut light, mut at, mut visibility) in &mut lamps {
        let Some((place, unit, edge, hard)) = lit.get(*index) else {
            // One that is dark still costs time on everything in its reach.
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let color = deep(sides.right_hand(*unit).hot) + 0.04;
        let shiver = 1.0 + 0.09 * (time.elapsed_secs() * 47.0).sin() * (time.elapsed_secs() * 29.0).cos();
        at.translation = *place;
        // Right over the ground it would burn that white.
        let near = ((place.y - art::floor_under(&sim, *place)) / 11.0).clamp(0.35, 1.0);
        light.intensity =
            LAMP * near * near * edge.lit * shiver * (1.0 + 0.3 * hard + 1.2 * edge.gathered + 2.0 * edge.flare * edge.flare);
        light.color = Color::linear_rgb(color.x, color.y, color.z);
    }
}

/// Sparks, flashes and steam.
fn react(
    mut happened: MessageReader<Happened>,
    time: Res<Time>,
    sim: Res<Sim>,
    sides: Sides,
    shown: Res<Shown>,
    mut edges: ResMut<Edges>,
    bodies: Query<(&Drawn, &Body)>,
    mut combat: ResMut<Combat>,
    finish: Res<Finish>,
    mut owed: Local<f32>,
) {
    const EVERY: f32 = 1.0 / 30.0;
    let white = Vec3::new(5.0, 4.2, 3.0);
    let seconds = time.delta_secs();
    for gash in &mut edges.gashes {
        gash.age += seconds;
        gash.at += gash.velocity * seconds;
    }
    edges.gashes.retain(|gash| gash.age < GASHES);
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::BladeLit => {
                let shown = &shown.0[event.mech];
                let hot = sides.right_hand(event.mech).hot;
                combat.surge(shown.position + Vec3::Y * 10.0, shown.velocity, 21.0, hot * 0.8 + 0.4, 4.0e8);
            }
            // It is only on its way there: see sever.rs.
            EventKind::Hit { weapon: Weapon::Blade, .. } if finish.takes(event.mech) => {}
            EventKind::Hit { weapon: Weapon::Blade, at, by, .. } => {
                let hot = sides.right_hand(by).hot;
                let (at, carried) = (vec3(at), shown.0[event.mech].velocity);
                // What is cut loose flies the way the blade went.
                let stroke = edges.each.get(by).and_then(|edge| edge.strokes.back());
                let way = stroke.map_or(Vec3::X, |stroke| (stroke.way + stroke.edge * 0.6).normalize_or(Vec3::X));
                // The line it cuts, along the way the blade went and not along the blade.
                let along = stroke.map_or(Vec3::X, |stroke| (stroke.edge + stroke.way * 0.25).normalize_or(Vec3::X));
                let is_mech = sim.world.is_mech(event.mech);
                let half = if is_mech { 30.0 } else { 15.0 };
                edges.gashes.push(Gash { at, way: along, half, color: hot, velocity: carried, age: 0.0 });
                let count = if is_mech { 90 } else { 22 };
                for step in 0..count {
                    // Half of it sprays along the cut, the rest everywhere.
                    let spread = if step % 2 == 0 { 0.35 } else { 1.0 };
                    let away = (way * 1.1 + combat.scatter() * spread).normalize_or(Vec3::Y) * (80.0 + 60.0 * combat.dice());
                    let white = if step % 3 == 0 { hot + 1.0 } else { white };
                    let (life, thick) = (0.55 + 0.3 * combat.dice(), 0.42 + 0.16 * combat.dice());
                    let at = at + combat.scatter() * 1.6;
                    combat.add(Particle { drag: 1.4, fall: 46.0, ..spark(at, away + carried, life, thick, white) });
                }
                combat.flash(at, hot * 0.2 + 0.3, 3.0e8, 0.24);
            }
            EventKind::Blocked { by, at } => {
                let at = vec3(at);
                let (own, other) = (sides.right_hand(event.mech).hot, sides.right_hand(by).hot);
                // What the strike brought with it sprays on past the blade that caught it.
                let on = (shown.0[event.mech].position - shown.0[by].position).normalize_or(Vec3::X);
                for step in 0..90 {
                    let fan = on.cross(Vec3::Y) * combat.dice() * 1.3 + Vec3::Y * (0.5 + 0.7 * combat.dice()) + on * 0.55;
                    let away = (fan + combat.scatter() * 0.3).normalize_or(Vec3::Y) * (62.0 + 48.0 * combat.dice());
                    let color = [own * 2.0 + 1.5, other * 2.0 + 1.5, white * 2.0][step % 3];
                    let life = 0.6 + 0.3 * combat.dice();
                    combat.add(Particle { drag: 2.0, fall: 44.0, ..spark(at, away, life, 0.62, color) });
                }
                cross(&mut edges, [event.mech, by], [own, other], at, 21.0);
                edges.grinds.push(Grind { at, units: [event.mech, by], colors: [own, other], left: 0.13, hard: 0.6 });
                combat.flash(at, (own + other) * 0.08 + 0.4, 3.0e8, 0.25);
            }
            EventKind::Parried { by, at } => {
                let at = vec3(at);
                let (own, other) = (sides.right_hand(event.mech).hot, sides.right_hand(by).hot);
                combat.surge(at, Vec3::ZERO, PARRIED, white * 2.2, 2.0e8);
                // All of what was in the strike goes back the way it came.
                let back = (shown.0[by].position - shown.0[event.mech].position).normalize_or(Vec3::X);
                for step in 0..170 {
                    let fan = back * (0.5 + 0.9 * combat.dice()) + combat.scatter() * 0.8 + Vec3::Y * 0.35;
                    let away = fan.normalize_or(Vec3::Y) * (80.0 + 90.0 * combat.dice());
                    let color = [white * 3.0, own * 2.0 + 2.0, other * 1.5 + 2.0][step % 3];
                    let (life, thick) = (0.55 + 0.45 * combat.dice(), 0.6 + 0.3 * combat.dice());
                    combat.add(Particle { drag: 2.2, fall: 46.0, ..spark(at, away, life, thick, color) });
                }
                cross(&mut edges, [event.mech, by], [white * 1.5, white * 1.5], at, 44.0);
                let left = sim.world.tuning.parry_stop.to_num();
                edges.grinds.push(Grind { at, units: [event.mech, by], colors: [white, white], left, hard: 1.5 });
                combat.flash(at, white * 0.2, 2.5e8, 0.3);
            }
            // A spark, so that nobody takes it for the other one.
            EventKind::ShotParried { at, .. } => {
                let (at, hot) = (vec3(at), sides.right_hand(event.mech).hot);
                for _ in 0..14 {
                    let away = combat.scatter().normalize_or(Vec3::Y) * (40.0 + 40.0 * combat.dice());
                    let velocity = away + shown.0[event.mech].velocity;
                    combat.add(Particle { drag: 2.6, fall: 40.0, ..spark(at, velocity, 0.3, 0.4, hot + 1.5) });
                }
                combat.flash(at, hot * 0.1 + 0.2, 6.0e7, 0.12);
            }
            EventKind::GuardBroken { .. } => {
                // The light flies apart, all along the blade.
                let shown = &shown.0[event.mech];
                let hot = sides.right_hand(event.mech).hot;
                let middle = shown.position + Vec3::Y * 10.0;
                let stroke = edges.each.get(event.mech).and_then(|edge| edge.strokes.back().copied());
                for step in 0..110 {
                    let at = stroke.map_or(middle, |stroke| stroke.root + stroke.way * stroke.long * (step as f32 / 110.0));
                    let away = combat.scatter().normalize_or(Vec3::Y) * (45.0 + 40.0 * combat.dice()) + shown.velocity * 0.7;
                    let color = if step % 4 == 0 { white } else { hot + 0.6 };
                    let life = 0.8 + 0.4 * combat.dice();
                    combat.add(Particle { drag: 1.1, fall: 30.0, ..spark(at, away, life, 0.5, color) });
                }
                combat.surge(middle, shown.velocity, 30.0, hot * 0.9 + 0.6, 5.0e8);
            }
            EventKind::LetsGo => {
                let shown = &shown.0[event.mech];
                let hot = sides.right_hand(event.mech).hot;
                combat.surge(shown.position + Vec3::Y * 16.0, shown.velocity, 26.0, hot * 0.9 + 0.8, 5.0e8);
            }
            EventKind::HeadOn { with, at } if [event.mech, with].iter().all(|unit| sim.world.mechs[*unit].blade.open()) => {
                let units = [event.mech, with];
                let colors = units.map(|unit| sides.right_hand(unit).hot);
                edges.grinds.push(Grind { at: vec3(at), units, colors, left: 0.1, hard: 0.8 });
            }
            EventKind::Clash { with, at } => {
                let at = vec3(at);
                let (one, other) = (sides.right_hand(event.mech).hot, sides.right_hand(with).hot);
                combat.surge(at, Vec3::ZERO, 34.0, (one + other) * 0.6 + 1.0, 2.0e8);
                for step in 0..130 {
                    let away = combat.scatter().normalize_or(Vec3::Y) * (62.0 + 50.0 * combat.dice());
                    let color = [one, other, white][step % 3] * 2.0 + 1.0;
                    let life = 0.8 + 0.35 * combat.dice();
                    combat.add(Particle { drag: 2.0, fall: 40.0, ..spark(at, away, life, 0.7, color) });
                }
                cross(&mut edges, [event.mech, with], [one, other], at, 38.0);
                let left = sim.world.tuning.clash_lock.to_num();
                edges.grinds.push(Grind { at, units: [event.mech, with], colors: [one, other], left, hard: 1.0 });
                combat.flash(at, (one + other) * 0.08 + 0.4, 3.5e8, 0.4);
            }
            _ => {}
        }
    }
    *owed = (*owed + time.delta_secs()).min(0.1);
    let Edges { each, grinds, .. } = &mut *edges;
    for grind in grinds {
        grind.left -= seconds;
        // A launch at each other holds them for longer.
        if sim.world.mechs.get(grind.units[0]).is_some_and(|mech| mech.grab.locked_with() == Some(grind.units[1])) {
            grind.left = grind.left.max(0.05);
        }
        // Where the blades really cross, now that both arms are up.
        if let [Some(one), Some(other)] = grind.units.map(|unit| each.get(unit).and_then(|edge| edge.strokes.back()))
            && let Some(at) = meets(one, other)
        {
            grind.at = at;
        }
    }
    edges.grinds.retain(|grind| grind.left > 0.0);
    while *owed >= EVERY {
        *owed -= EVERY;
        for grind in &edges.grinds {
            // For as long as they hold, it pours out between them.
            for step in 0..26 {
                let away = (combat.scatter() + Vec3::Y * 0.35).normalize_or(Vec3::Y) * (48.0 + 40.0 * combat.dice()) * grind.hard;
                let color = if step % 3 == 0 { white } else { grind.colors[step % 2] + 0.8 } * 2.0;
                let life = 0.5 + 0.2 * combat.dice();
                combat.add(Particle { drag: 1.0, fall: 60.0, ..spark(grind.at, away, life, 0.6, color) });
            }
            combat.flash(grind.at, (grind.colors[0] + grind.colors[1]) * 0.08 + 0.3, 1.5e8 * grind.hard, 0.08);
        }
        for (index, mech) in sim.world.mechs.iter().enumerate().filter(|(_, mech)| mech.alive() && mech.blade.open()) {
            let hot = mech.blade.heat.to_num::<f32>();
            let carried = shown.0[index].velocity;
            // Drops of light fall off a blade that runs hot.
            if let Some(stroke) = edges.each[index].strokes.back()
                && mech.blade.lit()
            {
                let color = sides.right_hand(index).hot;
                if combat.dice().abs() < 0.15 + 0.7 * hot {
                    let at = stroke.root + stroke.way * stroke.long * combat.dice().abs();
                    let away = combat.scatter() * 9.0 + carried * 0.6;
                    combat.add(Particle { drag: 0.6, fall: 34.0, ..spark(at, away, 0.5, 0.26, color * 0.7 + 1.2) });
                }
                // A heavy strike draws light in from all round it.
                let gathered = edges.each[index].gathered;
                for _ in 0..if mech.blade.gathers() { 3 + (5.0 * gathered) as u32 } else { 0 } {
                    let to = stroke.root + stroke.way * stroke.long * (0.55 + 0.45 * combat.dice());
                    let from = combat.scatter().normalize_or(Vec3::Y) * (13.0 + 7.0 * combat.dice());
                    let (life, thick) = (0.24, 0.3 + 0.25 * gathered);
                    let inward = -from / life * 0.9 + carried;
                    combat.add(Particle { drag: 0.0, fall: 0.0, ..spark(to + from, inward, life, thick, color * 1.4 + 1.0) });
                }
                // Motes stream along it and off its tip.
                let at = stroke.root + stroke.way * stroke.long * (0.5 + 0.5 * combat.dice()) + combat.scatter() * 1.2;
                let away = stroke.way * 26.0 + combat.scatter() * 8.0 + carried * 0.95;
                combat.add(Particle { drag: 0.4, fall: -10.0, ..spark(at, away, 0.42, 0.2, color + 0.5) });
                // It plows the ground where it comes close to it.
                let tip = stroke.root + stroke.way * stroke.long;
                let floor = art::floor_under(&sim, tip);
                if tip.y - floor < 3.5 && !sim.in_space() && (stroke.hard > 0.2 || carried.length() > 40.0) {
                    for _ in 0..4 {
                        let up = Vec3::Y * (26.0 + 18.0 * combat.dice()) + combat.scatter() * 18.0 + carried * 0.35;
                        let from = Vec3::new(tip.x, floor + 0.3, tip.z);
                        combat.add(Particle { drag: 0.8, fall: 60.0, ..spark(from, up, 0.45, 0.34, color * 0.5 + 1.6) });
                    }
                }
            }
            // One that got too hot has to breathe out before the armor can close.
            if mech.blade.stance == Stance::Stowing && hot > 0.6 {
                for (_, body) in bodies.iter().filter(|(drawn, _)| drawn.mech == index) {
                    for (at, way) in body.gills() {
                        let velocity = way * 20.0 + combat.scatter() * 5.0 + carried * 0.4;
                        combat.puff(at, velocity, 0.6, (0.7, 4.2), Vec3::splat(0.62), 0.26);
                    }
                }
            }
        }
    }
}

/// Where two blades cross, or come so near each other that it looks like it.
fn meets(one: &Stroke, other: &Stroke) -> Option<Vec3> {
    let (gap, along) = (one.root - other.root, one.way.dot(other.way));
    let slant = 1.0 - along * along;
    if slant < 0.02 {
        return None;
    }
    let (from, to) = (one.way.dot(gap), other.way.dot(gap));
    let first = ((along * to - from) / slant).clamp(0.0, one.long);
    let second = (to + along * first).clamp(0.0, other.long);
    let (here, there) = (one.root + one.way * first, other.root + other.way * second);
    (here.distance(there) < 9.0).then_some((here + there) / 2.0)
}

/// The light of two blades bursts out along both, so that it crosses where they met.
fn cross(edges: &mut Edges, units: [usize; 2], colors: [Vec3; 2], at: Vec3, half: f32) {
    for (unit, color) in units.into_iter().zip(colors) {
        let way = edges.each.get(unit).and_then(|edge| edge.strokes.back()).map_or(Vec3::Y, |stroke| stroke.way);
        edges.gashes.push(Gash { at, way, half, color, velocity: Vec3::ZERO, age: 0.0 });
    }
}

/// Draws every blade, what it leaves behind it and what it cut open.
pub(crate) fn draw(edges: &Edges, hot_of: impl Fn(usize) -> Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    for (index, edge) in edges.each.iter().enumerate().filter(|(_, edge)| edge.lit > 0.0) {
        let hot = hot_of(index);
        draw_wake(edge, hot, view, glow);
        if let Some(stroke) = edge.strokes.back() {
            draw_blade(edge, stroke, hot, now, view, glow);
        }
    }
    for (edge, stroke) in
        edges.each.iter().filter_map(|edge| Some((edge, edge.strokes.back()?))).filter(|(edge, _)| edge.warns > 0.0)
    {
        // A star at the tip of one that is about to come, which opens as it is raised.
        let (at, large) = (stroke.root + stroke.way * stroke.long * 0.92, edge.warns * (1.0 + 0.15 * (now * 83.0).sin()));
        let white = Vec3::splat(9.0);
        glow.spot(at, 7.0 * large, view, (white * 0.3).extend(1.0));
        glow.spot(at, 2.4 * large, view, white.extend(1.0));
        for (way, reach) in [(view.right(), 26.0), (view.up(), 17.0)] {
            streak(at, way * reach * large, 0.5, white * 0.8, view, glow);
        }
    }
    for (mech, fire) in &edges.fires {
        // The light of it, in the color of the blade that it becomes, and brightest as all of it comes together.
        let (color, strong) = (deep(hot_of(*mech)) * 3.0 + 0.4, 0.35 + 0.65 * fire.done);
        for end in fire.ends {
            glow.spot(end, 3.4, view, (color * 0.35 * strong).extend(1.0));
            let whole = (color * 0.5 * strong).extend(1.0);
            glow.stripe(fire.to, end, (0.9, 0.35), (0.5, 1.0), view, (whole, whole * 0.2));
        }
        glow.spot(fire.to, 5.0 * fire.done, view, (color * 0.8 * fire.done).extend(1.0));
    }
    for gash in &edges.gashes {
        draw_gash(gash, view, glow);
    }
    for grind in &edges.grinds {
        // A star where they hold against each other, that never keeps still.
        let shake = 1.0 + 0.3 * (now * 97.0).sin() * (now * 61.0).cos();
        let both = (grind.colors[0] + grind.colors[1]) * 0.5;
        glow.spot(grind.at, 9.0 * grind.hard * shake, view, (both * 0.7).extend(1.0));
        glow.spot(grind.at, 3.0 * grind.hard * shake, view, (both * 3.0 + 4.0).extend(1.0));
        for spike in 0..4 {
            let angle = spike as f32 * 0.79 + (now * 7.0).sin() * 0.4;
            let way = view.right() * angle.cos() + view.up() * angle.sin();
            let reach = (13.0 + 9.0 * (now * 43.0 + spike as f32 * 2.4).sin()) * grind.hard;
            streak(grind.at, way * reach, 0.6, grind.colors[spike % 2] * 1.5 + 0.8, view, glow);
        }
    }
}

/// White fire between two prongs that runs together at the tip, in a mantle of its own deep color.
///
/// White itself blooms white, so nearly all of the light is in the color, many times too bright for the screen:
/// the middle burns out to white and what spills from it stays blue or red.
fn draw_blade(edge: &Edge, stroke: &Stroke, hot: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    const STEPS: usize = 16;
    const TONGUES: usize = 9;
    let Stroke { root, way, edge: cuts, long, hard, .. } = *stroke;
    let deep = deep(hot) * hot.max_element();
    let flare = edge.flare * edge.flare;
    // It gets restless as it runs hot.
    let restless = 0.05 + 0.3 * (edge.heat - 0.55).max(0.0) + 0.12 * edge.gathered;
    let flicker = 1.0 + restless * (now * 173.0).sin() + 0.04 * (now * 61.0).sin();
    let wide = flicker * (1.0 + 0.3 * hard + 0.75 * edge.gathered + 1.1 * flare);
    let at = |share: f32| root + way * long * share;
    // How far apart the two lines are.
    let gap = |share: f32| 0.72 * (1.0 - share * share) + 0.05;
    let line = |half: &dyn Fn(f32) -> f32, off: &dyn Fn(f32) -> f32, color: &dyn Fn(f32) -> Paint| {
        let point = |step: usize| {
            let share = step as f32 / STEPS as f32;
            (at(share) + cuts * off(share), half(share) * wide, color(share) * edge.lit)
        };
        (0..=STEPS).map(point).collect::<Vec<_>>()
    };
    let round = |share: f32| (1.0 - share.powi(4)).max(0.0);
    // Swells of light that run from the prongs to the tip.
    let swell = |share: f32| {
        let one = (share * 9.0 - now * 34.0).sin();
        let other = (share * 17.0 - now * 53.0).sin();
        1.0 + 0.16 * one + 0.1 * other
    };
    let plain = |color: Vec3| move |_: f32| color.extend(1.0);
    // The widest one ends before the tip does, and fades out past it.
    let halo = |share: f32| 9.5 * (1.0 - 0.5 * share.powi(3));
    let halo = line(&halo, &|_| 0.0, &plain(deep * 0.14));
    glow.band(&halo[..=STEPS - 3], 0.6, view);
    fade_out(&halo[1], &halo[0], 0.6, view, glow);
    fade_out(&halo[STEPS - 4], &halo[STEPS - 3], 0.6, view, glow);
    let mantle = line(&|share| (3.9 * round(share) + 0.2) * swell(share), &|_| 0.0, &plain(deep * 0.62));
    glow.band(&mantle[..STEPS], 1.0, view);
    fade_out(&mantle[1], &mantle[0], 1.0, view, glow);
    fade_out(&mantle[STEPS - 2], &mantle[STEPS - 1], 1.0, view, glow);
    let body = |share: f32| (deep * 2.6 * swell(share)).extend(1.0);
    let body = line(&|share| (1.7 * round(share) + 0.1) * swell(share), &|_| 0.0, &body);
    glow.band(&body[..STEPS], 1.0, view);
    fade_out(&body[1], &body[0], 1.0, view, glow);
    fade_out(&body[STEPS - 2], &body[STEPS - 1], 1.0, view, glow);
    let fire = (deep * 9.0 + 3.0).extend(1.0);
    glow.band(&line(&|share| (0.72 * round(share) + 0.1) * swell(share), &|_| 0.0, &|_| fire), 1.0, view);
    for side in [-1.0, 1.0] {
        glow.band(&line(&|share| 0.36 * round(share) + 0.1, &|share| side * gap(share), &|_| fire), 1.0, view);
        // Fire leaps from one to the other.
        let leaps =
            |share: f32| 1.7 * gap(share) * (share * 23.0 * side - now * 47.0).sin() * (share * 9.0 + now * 31.0 * side).cos();
        glow.band(&line(&|_| 0.24, &leaps, &|share| (deep * 1.8 + 0.8).extend(1.0) * round(share)), 1.0, view);
        // Tongues of it lick off both edges and lean toward the tip. Each one grows, tears off and starts anew.
        for tongue in 0..TONGUES {
            let seed = (tongue as f32 + 0.5 * (side + 1.0) * 0.5) * 0.618;
            let age = (now * (3.1 + 1.7 * seed.fract()) + seed * 7.0).fract();
            let from = (tongue as f32 + 0.6 * seed.fract() + age * 0.9) / (TONGUES as f32 + 0.6);
            let high = (1.0 + 2.6 * seed.fract() + 1.6 * hard + 3.0 * edge.heat * edge.heat)
                * round(from)
                * (age * std::f32::consts::PI).sin();
            let base = at(from) + cuts * side * gap(from);
            let tip = base + cuts * side * high + way * (1.5 + 3.4 * age) * (0.6 + high * 0.3);
            let paint = (deep * 1.3).extend(1.0) * edge.lit * (1.0 - age);
            glow.stripe(base - way * 1.4, tip, (0.75, 0.12), (0.35, 0.85), view, (paint, paint * 0.5));
        }
    }
    // Where it starts. It ends in a bare point: a light there looks like a ball on a stick.
    let lit = edge.lit * flicker;
    glow.spot(root, (4.6 + 9.0 * flare) * lit, view, (deep * 0.55).extend(1.0));
    glow.spot(root, (1.7 + 2.6 * flare) * lit, view, fire);
    // A thin streak across the torch, long as it is lit and as it strikes.
    let reach = (5.0 + 5.0 * hard + 46.0 * flare) * lit;
    streak(root, view.right() * reach, 0.32 + 0.5 * flare, deep * (0.9 + 1.6 * flare), view, glow);
}

/// Half a round spot past the last point of a band, or it would show where it is cut off.
fn fade_out(before: &(Vec3, f32, Paint), last: &(Vec3, f32, Paint), least: f32, view: &Transform, glow: &mut Quads) {
    let (at, half, color) = *last;
    let along = (at - before.0).normalize_or_zero() * half;
    let across = along.cross(view.translation - at).normalize_or_zero() * half;
    let paint = color * clear_of(view, at, half).max(least);
    glow.quad([at - across, at + across, at + across + along, at - across + along], (0.5, 1.0), (paint, paint));
}

/// A line of light through a place, that thins out to nothing both ways.
fn streak(at: Vec3, reach: Vec3, half: f32, color: Vec3, view: &Transform, glow: &mut Quads) {
    let (full, none) = (color.extend(1.0), color.extend(1.0) * 0.1);
    for reach in [reach, -reach] {
        glow.stripe(at, at + reach, (half, half * 0.2), (0.5, 1.0), view, (full, none));
    }
}

/// The sheet of light behind a blade that cuts the air: white at its outer edge for a moment, and then threads of
/// deep color that spread and fade.
fn draw_wake(edge: &Edge, hot: Vec3, view: &Transform, glow: &mut Quads) {
    /// Strips of the sheet, from where to where along the blade, and how bright each is.
    const SHEET: [(f32, f32, f32); 3] = [(0.12, 0.66, 0.3), (0.42, 0.92, 0.6), (0.72, 1.08, 1.0)];
    /// Wisps in it: how far out along the blade, how bright, how far they drift outward, and how thick they are.
    const WISPS: [(f32, f32, f32, f32); 5] =
        [(0.36, 0.3, -0.05, 1.3), (0.55, 0.4, 0.03, 0.6), (0.7, 0.35, 0.06, 1.6), (0.83, 0.6, 0.09, 0.5), (0.93, 0.5, 0.15, 1.1)];
    struct Slice {
        root: Vec3,
        way: Vec3,
        long: f32,
        fresh: f32,
        old: f32,
        spread: f32,
    }
    let deep = deep(hot) * hot.max_element();
    let slice = |stroke: &Stroke| {
        let left = |of: f32| (1.0 - stroke.age / of).clamp(0.0, 1.0).powi(2) * stroke.hard * edge.lit;
        let Stroke { root, way, long, .. } = *stroke;
        Slice { root, way, long, fresh: left(FRESH), old: left(LINGERS), spread: stroke.age / LINGERS }
    };
    let mut slices: Vec<Slice> = Vec::new();
    let strokes = &edge.strokes;
    for index in 1..strokes.len() {
        let [before, from, to, after] =
            [index.saturating_sub(2), index - 1, index, (index + 1).min(strokes.len() - 1)].map(|index| &strokes[index]);
        // A quick blade turns a long way between two frames, and what it leaves is round.
        let steps = (from.way.angle_between(to.way) / 0.14).ceil().clamp(1.0, 10.0) as usize;
        let (one, other) = (slice(from), slice(to));
        let out = |stroke: &Stroke| stroke.way * stroke.long;
        let first = usize::from(!slices.is_empty());
        for step in first..=steps {
            let share = step as f32 / steps as f32;
            let mix = |one: f32, other: f32| one + (other - one) * share;
            let long = mix(one.long, other.long);
            slices.push(Slice {
                root: smooth([before.root, from.root, to.root, after.root], share),
                // It bends less than a circle between two points far apart, so its length is set apart.
                way: smooth([before, from, to, after].map(out), share).normalize_or(to.way),
                long,
                fresh: mix(one.fresh, other.fresh),
                old: mix(one.old, other.old),
                spread: mix(one.spread, other.spread),
            });
        }
    }
    // Right in front of the camera it would hide the fight.
    let clear = |slice: &Slice| clear_of(view, slice.root + slice.way * slice.long * 0.7, slice.long * 0.4);
    for pair in slices.windows(2) {
        let [one, other] = pair else { continue };
        if one.old + other.old < 0.01 {
            continue;
        }
        let (near, far) = (clear(one), clear(other));
        for (from, to, bright) in SHEET {
            let paint = |slice: &Slice, clear: f32| (deep * bright * clear * (0.9 * slice.fresh + 0.4 * slice.old)).extend(1.0);
            let place = |slice: &Slice, share: f32| slice.root + slice.way * slice.long * share;
            let corners = [place(one, from), place(one, to), place(other, to), place(other, from)];
            glow.quad(corners, (0.5, 0.5), (paint(one, near), paint(other, far)));
        }
    }
    for (number, (out, bright, drift, thick)) in WISPS.into_iter().enumerate() {
        // Uneven along the way, so that they look torn and not ruled.
        let wisp = |(step, slice): (usize, &Slice)| {
            let place = step as f32;
            let waver = (place * 0.43 + number as f32 * 2.1).sin() * (place * 0.19 + number as f32).cos();
            let at = slice.root + slice.way * slice.long * (out + drift * slice.spread + 0.03 * waver);
            let strong = (0.4 * slice.fresh + 0.8 * slice.old) * bright * (0.65 + 0.6 * waver);
            (at, thick * (0.5 + 1.3 * slice.spread), deep.extend(strong))
        };
        glow.band(&slices.iter().enumerate().map(wisp).collect::<Vec<_>>(), 0.0, view);
    }
    let rim = |half: f32, color: Vec3| {
        let point = |slice: &Slice| {
            let strong = slice.fresh + 0.12 * slice.old;
            (slice.root + slice.way * slice.long * 0.99, half * (0.35 + 0.65 * slice.fresh), color.extend(strong))
        };
        slices.iter().map(point).collect::<Vec<_>>()
    };
    glow.band(&rim(2.4, deep * 0.9), 0.4, view);
    glow.band(&rim(0.8, deep * 3.5 + 2.0), 0.4, view);
}

/// A place on the way from the second of these to the third, on a curve that goes through all of them.
fn smooth([before, from, to, after]: [Vec3; 4], share: f32) -> Vec3 {
    let (one, two, three) = (to - before, before * 2.0 - from * 5.0 + to * 4.0 - after, from * 3.0 - before - to * 3.0 + after);
    from + (one + (two + three * share) * share) * share * 0.5
}

/// It is there at once, and closes from its ends.
fn draw_gash(gash: &Gash, view: &Transform, glow: &mut Quads) {
    let left = 1.0 - gash.age / GASHES;
    let deep = deep(gash.color) * gash.color.max_element();
    let reach = gash.way * gash.half * (0.55 + 0.45 * left);
    streak(gash.at, reach, 3.4 * left, deep * 0.9 * left, view, glow);
    streak(gash.at, reach * 0.85, 1.0 * left, (deep * 4.0 + 4.0) * left, view, glow);
    glow.spot(gash.at, 9.0 * left, view, (deep * 0.8 * left * left).extend(1.0));
    streak(gash.at, view.right() * gash.half * 1.2 * left, 0.4 * left, deep * 1.4 * left, view, glow);
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::{Blade, Loadout, Place, Tuning, World};

    fn mech(blade: Blade) -> Mech {
        let mut world = World::with_loadouts(Place::Colony.arena(), Tuning::default(), &[Loadout::default(); 2]);
        world.mechs[0].blade = blade;
        world.mechs.swap_remove(0)
    }

    fn striking(strike: Strike, windup: u16, left: u16) -> Blade {
        let mut blade = Blade::default();
        (blade.strike, blade.windup, blade.left) = (Some(strike), windup, left);
        blade
    }

    #[test]
    fn the_arm_does_what_the_blade_does() {
        let own = Tuning::default();
        let of = |blade: Blade| swing_of(&mech(blade), &own, None, false, Slash::Down, 0.0);
        assert_eq!(of(Blade::default()), Swing::Low);
        let lunge = |windup| striking(Strike::Lunge, windup, 9);
        assert_eq!(of(lunge(4)), Swing::Draws(Slash::Down));
        assert_eq!(of(lunge(0)), Swing::Lunge(Slash::Down));
        let done = |left| match of(striking(Strike::Sweep, 0, left)) {
            Swing::Sweep(done) => done,
            other => panic!("{other:?}"),
        };
        assert!(done(12) < 0.05 && (done(6) - 0.5).abs() < 0.05 && done(0) == 1.0);
        let mut heavy = lunge(mech_sim::math::ticks(own.heavy_fuse));
        heavy.weight.heavy = true;
        assert_eq!(of(heavy.clone()), Swing::Gather(1.0), "it waits up there");
        heavy.windup = 0;
        assert_eq!(of(heavy), Swing::Cleave(0.0));
        let after = |ago| swing_of(&mech(Blade::default()), &own, Some((Strike::Lunge, ago)), false, Slash::Down, 0.0);
        assert_eq!(
            [after(0.0), after(0.2), after(0.9)],
            [Swing::Through(Slash::Down, 0.0), Swing::Through(Slash::Down, 1.0), Swing::Low]
        );
    }

    #[test]
    fn two_blades_cross_where_they_look_like_it() {
        let blade = |root: Vec3, way: Vec3| Stroke { root, way, edge: Vec3::Z, long: 17.0, hard: 0.0, age: 0.0 };
        let one = blade(Vec3::ZERO, Vec3::new(1.0, 1.0, 0.0).normalize());
        let other = blade(Vec3::new(10.0, 0.0, 2.0), Vec3::new(-1.0, 1.0, 0.0).normalize());
        assert!(meets(&one, &other).unwrap().distance(Vec3::new(5.0, 5.0, 1.0)) < 0.01);
        assert!(meets(&one, &blade(Vec3::X * 60.0, Vec3::Y)).is_none());
        assert!(meets(&one, &one).is_none(), "side by side they cross nowhere");
    }

    #[test]
    fn a_blade_costs_few_triangles() {
        let stroke = |turn: f32| Stroke {
            root: Vec3::ZERO,
            way: Quat::from_rotation_y(turn) * Vec3::NEG_Z,
            edge: Vec3::Y,
            long: 20.0,
            hard: 1.0,
            age: 0.02,
        };
        let strokes = (0..12).map(|step| stroke(step as f32 * 0.35)).collect();
        let edge = Edge { lit: 1.0, drawn_out: SWEEP, heat: 1.0, flare: 1.0, gathered: 1.0, strokes, warns: 1.0, parries: true };
        let edges = Edges { each: vec![edge], ..default() };
        let mut glow = Quads::default();
        let view = Transform::from_xyz(0.0, 30.0, 60.0).looking_at(Vec3::ZERO, Vec3::Y);
        draw(&edges, |_| Vec3::ONE, 1.0, &view, &mut glow);
        let quads = glow.len();
        assert!((60..900).contains(&quads), "{quads} quads");
    }
}
