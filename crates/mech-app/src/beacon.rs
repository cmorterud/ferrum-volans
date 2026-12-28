//! The fortress of Landfall as it is taken apart: the light that finds whoever comes over the sea, the gate that comes down
//! behind them, the shells of its dynamos, the braces of its lighthouse, and that lighthouse going over in the end.
//!
//! When each of these happens the simulation says (`mech_sim::beacon`). All that moves follows from the state of the fight, so
//! that a fight that starts over looks right as well. Only dust, fire and shaking come from events.

use crate::Draw;
use crate::art::Root;
use crate::barrage::LAMP;
use crate::camera::ChaseCamera;
use crate::cinema::{self, Frame, Plays, Scenery, Shot, smooth};
use crate::combat::{Combat, Quads};
use crate::dust::Dust;
use crate::look::{Look, Style, art_shows};
use crate::menu;
use crate::scene::Sky;
use crate::sim::{Happened, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    models::Workshop,
    places::cape::{Beam, Fed, LIGHT, Tower},
};
use mech_sim::{
    BRACE_LANDS, DYNAMOS, Dynamo, EventKind, Fixture, FixtureKind, LIGHT_BREAKS, LIGHT_FINDS, LIGHT_LANDS, LIGHT_SPLASHES,
    TICKS_PER_SECOND, World, quarter,
};
use std::f32::consts::TAU;

/// What a dynamo's shell is made of.
const PETALS: usize = 8;
/// How far from its middle and how high up the foot of a plate is.
const PETAL_FOOT: (f32, f32) = (20.0, 5.0);
/// How far a plate leans out when the shell is open, and when there is nothing left to close round.
const OPEN: f32 = 1.12;
const FLAT: f32 = 1.52;

/// The pin that a brace stands on, over the foot of its fixture, and where it meets the lighthouse.
const PIN: f32 = 23.0;
const TOP: Vec3 = Vec3::new(40.0, 330.0, -6_630.0);
/// How long the model of one is.
const BRACE: f32 = mech_sim::BRACE as f32;
/// Seconds that one takes to come down.
const COMES_DOWN: f32 = BRACE_LANDS as f32 / TICKS_PER_SECOND as f32;

/// Where the gate's leaf runs, how high its lower edge hangs while nobody is near, and how low it is by the time that somebody
/// goes by under it.
const LEAF: f32 = -5_028.0;
const HANGS: f32 = 122.0;
const LOWER: f32 = 66.0;

/// The front edge of the lighthouse's foot, over which it goes.
const EDGE: Vec3 = Vec3::new(0.0, 150.0, -6_625.0);
/// How far over it is when it lies across the hill and the terrace, in radians.
const LIES: f32 = 1.94;
/// Where the lamp comes down in the basin.
const SPLASH: Vec3 = Vec3::new(62.0, -6.0, -5_880.0);
/// How hard the lamp falls, in metres per second and second.
const FALLS: f32 = 34.0;

/// Seconds after the lighthouse came loose until that is seen from the water, and until the words about it.
const CUTS: f32 = 1.5;
pub const ENDS: f32 = CUTS + cinema::LONGEST;
/// When the camera goes from the water up to the terrace, right after the lamp broke off, and when back to the water, where that
/// is about to come down.
const LEAVES: f32 = LIGHT_BREAKS as f32 / TICKS_PER_SECOND as f32 + 0.55;
const RETURNS: f32 = LIGHT_LANDS as f32 / TICKS_PER_SECOND as f32 + 0.85;

/// Seconds into the fight: when the light begins to look for whoever comes, when it has found them, and when it lets go of them.
const LOOKS: f32 = 1.2;
const FINDS: f32 = LIGHT_FINDS as f32 / TICKS_PER_SECOND as f32;
const LETS_GO: f32 = 6.6;

/// A model that moves in a way of its own.
#[derive(Component, Clone, Copy)]
enum Part {
    /// A plate of a dynamo's shell: whose, by the place in the list of fixtures and among the dynamos, and which way it faces.
    Petal { fixture: usize, dynamo: usize, turn: f32 },
    /// A brace, by its foot in the list of fixtures.
    Strut { fixture: usize },
    /// A part of the gate's leaf, by how far it is from the middle.
    Leaf { across: f32 },
}

/// Since when each thing that the fortress stands on has been gone, and how far each shell is open.
#[derive(Resource, Default)]
struct Broken {
    last_tick: u32,
    gone: Vec<Option<f32>>,
    open: [f32; DYNAMOS],
    /// Ticks from the last frame to this one, within which something may have become due.
    from: Option<f32>,
}

/// How the lighthouse lies by now, for what stands on it.
#[derive(Resource, Default, Clone, Copy)]
pub struct Toppled {
    shaft: Option<Transform>,
    neck: Option<Transform>,
    girder: Option<Transform>,
}

impl Toppled {
    /// How what stood here has moved since it was built, if it is a part of what falls.
    pub fn moved(&self, fixture: &Fixture) -> Option<Transform> {
        self.neck.filter(|_| fixture.kind == FixtureKind::Lamp)
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Broken>()
        .init_resource::<Toppled>()
        .add_systems(Update, (count, go_dark).chain().before(Draw::Art).before(Draw::Effects))
        .add_systems(Update, look_on.in_set(Draw::Camera).run_if(not(menu::on_stage).and_then(outside)))
        .add_systems(Update, ((turn, go_over).run_if(art_shows), (react, shine, come_apart).chain()).in_set(Draw::Effects));
}

fn seconds(ticks: u32) -> f32 {
    ticks as f32 / TICKS_PER_SECOND as f32
}

/// Seconds since the lighthouse came loose.
fn since_loose(world: &World, part: f32) -> Option<f32> {
    world.light_falls().map(|ticks| (ticks as f32 + part) / TICKS_PER_SECOND as f32)
}

/// Whether all of that is over, and the camera stays where it saw it from.
pub fn is_outside(sim: &Sim) -> bool {
    since_loose(&sim.world, 0.0).is_some_and(|since| since >= ENDS)
}

fn outside(sim: Res<Sim>) -> bool {
    is_outside(&sim)
}

fn dynamos(world: &World) -> impl Iterator<Item = (usize, &Fixture)> {
    world.fixtures().iter().enumerate().filter(|(_, fixture)| fixture.kind == FixtureKind::Dynamo)
}

/// How bright the light is that looks for whoever comes over the sea, from where, and where it ends. It is over before the first
/// gun can reach that far.
pub fn search(world: &World, part: f32, player: Vec3) -> Option<(Vec3, Vec3, f32)> {
    world.keep()?;
    let now = (world.tick as f32 + part) / TICKS_PER_SECOND as f32;
    if !(LOOKS..LETS_GO).contains(&now) || world.mission.as_ref()?.goal > 0 {
        return None;
    }
    let lamp = world.fixtures().iter().find(|fixture| fixture.kind == FixtureKind::Lamp)?;
    // It comes over the water from one side, goes a little too far, and comes back.
    let share = smooth((now - LOOKS) / (FINDS - LOOKS));
    let past = (1.0 - share) * 1.12 - 0.12 * (share * TAU / 2.0).sin();
    let off = Vec3::new(-2_900.0, 0.0, -2_300.0) * past;
    let bright = ((now - LOOKS) * 3.0).min((LETS_GO - now) * 2.5).clamp(0.0, 1.0);
    Some((vec3(lamp.position) + Vec3::Y * 30.0, player + Vec3::Y * 7.0 + off, bright))
}

/// The same for the water, which mirrors it.
pub fn mirrored(world: &World, part: f32, player: Vec3) -> Option<Beam> {
    let (from, to, bright) = search(world, part, player)?;
    Some(Beam { from, to: to.with_y(0.0), bright: bright * 0.4, lamp: true })
}

/// How high the lower edge of the gate's leaf hangs.
fn leaf_at(world: &World, part: f32, player: Vec3) -> f32 {
    let far = player.z - LEAF;
    // It never comes down onto whoever is under it.
    let low = LOWER.max(player.y + 30.0);
    let hangs = HANGS + (low - HANGS).min(0.0) * smooth(1.0 - (far - 120.0) / 1_500.0);
    let Some(gate) = world.keep().and_then(|keep| keep.gate) else { return hangs };
    let since = (world.tick.saturating_sub(gate) as f32 + part) / TICKS_PER_SECOND as f32;
    let down = LOWER * (1.0 - (since / 0.26).powi(2));
    if down > 0.0 { down } else { 3.0 * (-(since - 0.26) * 9.0).exp() * ((since - 0.26) * 20.0).sin().abs() }
}

/// Puts up what isn't among the blocks and fixtures. Runs when the place is built.
pub fn dress(mut commands: Commands, sim: Res<Sim>, root: Res<Root>, mut workshop: Workshop) {
    let world = &sim.world;
    if world.keep().is_none() {
        return;
    }
    let mut put = |name: &str, part: Part| {
        for (mesh, slot) in workshop.pieces(name).unwrap_or_default() {
            let paint = workshop.paint(&slot);
            commands.spawn((part, Mesh3d(mesh), MeshMaterial3d(paint), Transform::default(), ChildOf(root.0)));
        }
    };
    for (dynamo, (fixture, _)) in dynamos(world).enumerate() {
        for petal in 0..PETALS {
            put("dynamo_petal", Part::Petal { fixture, dynamo, turn: petal as f32 / PETALS as f32 * TAU });
        }
    }
    for (fixture, one) in world.fixtures().iter().enumerate() {
        if one.kind == FixtureKind::Brace {
            put("brace", Part::Strut { fixture });
        }
    }
    for across in [-60.0, -20.0, 20.0, 60.0] {
        put("gate", Part::Leaf { across });
    }
}

/// Keeps account of what is gone and how far the shells are open.
fn count(
    time: Res<Time>,
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    (mut broken, mut toppled): (ResMut<Broken>, ResMut<Toppled>),
    mut last: Local<Option<f32>>,
) {
    let world = &sim.world;
    let Some(keep) = world.keep() else {
        if !broken.gone.is_empty() {
            *broken = default();
        }
        if toppled.shaft.is_some() {
            *toppled = default();
        }
        return;
    };
    let broken = &mut *broken;
    if world.tick < broken.last_tick {
        *broken = default();
    }
    broken.last_tick = world.tick;
    // What was gone before anybody looked has been for long.
    let new = if broken.gone.is_empty() { 1_000.0 } else { 0.0 };
    broken.gone.resize(world.fixtures().len(), None);
    for (gone, fixture) in broken.gone.iter_mut().zip(world.fixtures()) {
        *gone = if fixture.standing() { None } else { Some(gone.map_or(new, |since| since + time.delta_secs())) };
    }
    for (open, dynamo) in broken.open.iter_mut().zip(keep.dynamos) {
        // It springs open and is drawn shut again.
        let (to, speed) = match dynamo {
            Dynamo::Open(left) if seconds(left.into()) > 0.55 => (1.0, 7.0),
            // The plates rattle as it fills up.
            Dynamo::Gathers(left) => (0.05 + 0.05 * (f32::from(left) * 1.9).sin(), 6.0),
            _ => (0.0, 2.2),
        };
        *open += (to - *open).clamp(-speed * time.delta_secs(), speed * time.delta_secs());
    }
    let since = since_loose(world, fixed.overstep_fraction());
    broken.from = if since.is_some() { last.filter(|last| Some(*last) <= since).or(Some(0.0)) } else { None };
    *last = since;
    *toppled = since.map_or_else(default, lies);
}

/// How far over the lighthouse is, in radians: hardly at first, and then all at once.
fn tilt(since: f32) -> f32 {
    const STARTS: f32 = 0.25;
    const STEEP: f32 = 2.2;
    let share = (since - STARTS) / (seconds(LIGHT_LANDS) - STARTS);
    if share < 1.0 {
        return LIES * ((STEEP * share.max(0.0)).exp() - 1.0) / (STEEP.exp() - 1.0);
    }
    // It springs back from the ground a little, for all its weight.
    let after = since - seconds(LIGHT_LANDS);
    LIES - 0.035 * (-after * 3.5).exp() * (after * 7.0).sin().abs()
}

fn over(tilt: f32) -> Transform {
    let turn = Quat::from_rotation_x(tilt);
    Transform { translation: EDGE - turn * EDGE, rotation: turn, scale: Vec3::ONE }
}

/// Where the lighthouse's pieces are, next to where they were built.
fn lies(since: f32) -> Toppled {
    let shaft = over(tilt(since));
    let apart = since - seconds(LIGHT_BREAKS);
    if apart <= 0.0 {
        return Toppled { shaft: Some(shaft), neck: Some(shaft), girder: Some(shaft) };
    }
    let broke = over(tilt(seconds(LIGHT_BREAKS)));
    // Each flies on from where it was, and turns about its own middle.
    let flies = |middle: Vec3, to: Vec3, lasts: f32, spin: Vec3| {
        let from = broke.transform_point(middle);
        let share = (apart / lasts).min(1.0);
        let up = 0.5 * FALLS * lasts * lasts * share * (1.0 - share);
        let rest = (apart - lasts).max(0.0);
        // Out of the water a little once more, and then down in it.
        let bobs = if to.y < 0.0 { 7.0 * (-rest * 0.8).exp() * (rest * 2.2).sin() - 9.0 * smooth(rest / 4.0) } else { 0.0 };
        let turn = Quat::from_scaled_axis(spin * apart.min(lasts + 0.6 * (1.0 - (-rest * 1.5).exp()))) * broke.rotation;
        let at = from.lerp(to, share) + Vec3::Y * (up + bobs);
        Transform { translation: at - turn * middle, rotation: turn, scale: Vec3::ONE }
    };
    let neck = flies(Vec3::new(0.0, 455.0, -6_680.0), SPLASH, seconds(LIGHT_SPLASHES - LIGHT_BREAKS), Vec3::new(0.42, 0.0, 0.16));
    let girder = flies(Vec3::new(0.0, 356.0, -6_811.0), Vec3::new(-74.0, 103.0, -6_560.0), 3.4, Vec3::new(0.12, 0.35, -0.1));
    Toppled { shaft: Some(shaft), neck: Some(neck), girder: Some(girder) }
}

/// The windows of what a dynamo fed flicker and go out, and those of the lighthouse as it falls.
fn go_dark(sim: Res<Sim>, broken: Res<Broken>, fed: Option<ResMut<Fed>>) {
    let Some(mut fed) = fed.filter(|_| sim.world.keep().is_some()) else { return };
    let dims = |since: f32, takes: f32| {
        let left = 1.0 - since / takes;
        // It comes back a few times, weaker each time.
        if left > 0.0 { left * if (since * 23.0).sin() * (since * 9.1).sin() > -0.1 { 1.0 } else { 0.08 } } else { 0.0 }
    };
    let mut now = Fed::default();
    for (index, dynamo) in dynamos(&sim.world) {
        if let Some(since) = broken.gone[index] {
            now.0[quarter(dynamo.position)] = dims(since, 1.9);
        }
    }
    if let Some(since) = since_loose(&sim.world, 0.0) {
        now.0[LIGHT] = dims(since, 4.6);
    }
    fed.set_if_neq(now);
}

/// Moves the plates of the shells, the braces and the gate's leaf.
fn turn(
    sim: Res<Sim>,
    shown: Res<Shown>,
    fixed: Res<Time<Fixed>>,
    broken: Res<Broken>,
    mut parts: Query<(&Part, &mut Transform)>,
) {
    let world = &sim.world;
    for (part, mut place) in &mut parts {
        let to = match *part {
            Part::Petal { fixture, dynamo, turn } => {
                let Some(one) = world.fixtures().get(fixture) else { continue };
                let round = Quat::from_rotation_y(turn);
                // One that has blown up lies there with its plates flat on the ground, each a little otherwise.
                let lean = match broken.gone[fixture] {
                    None => OPEN * broken.open[dynamo],
                    Some(since) => {
                        let flat = FLAT + 0.09 * (turn * 5.0 + dynamo as f32).sin();
                        flat * smooth(since / 0.3) - 0.12 * (-since * 5.0).exp() * (since * 14.0).sin().abs()
                    }
                };
                let foot = vec3(one.position) + round * Vec3::NEG_Z * PETAL_FOOT.0 + Vec3::Y * PETAL_FOOT.1;
                Transform { translation: foot, rotation: round * Quat::from_rotation_x(-lean), scale: Vec3::ONE }
            }
            Part::Strut { fixture } => {
                let Some(one) = world.fixtures().get(fixture) else { continue };
                strut(vec3(one.position), broken.gone[fixture])
            }
            Part::Leaf { across } => {
                let up = leaf_at(world, fixed.overstep_fraction(), shown.player().position);
                Transform::from_xyz(across, up, LEAF)
            }
        };
        place.set_if_neq(to);
    }
}

/// How a brace stands on its foot, or how far down it has come this long after that broke.
fn strut(foot: Vec3, gone: Option<f32>) -> Transform {
    let side = foot.x.signum();
    let pin = foot + Vec3::Y * PIN;
    let stands = TOP * Vec3::new(side, 1.0, 1.0) - pin;
    let share = (gone.unwrap_or(0.0) / COMES_DOWN).min(1.0);
    let lies = Vec3::new(side * 0.97, -0.028, 0.24);
    let to = Quat::from_rotation_arc(Vec3::Y, stands.normalize());
    let down = Quat::from_rotation_arc(stands.normalize(), lies.normalize());
    let turn = Quat::IDENTITY.slerp(down, share * share * (0.35 + 0.65 * share)) * to;
    let scale = Vec3::new(1.0, stands.length() / BRACE, 1.0);
    Transform { translation: pin - Vec3::Y * 15.0 * share * share, rotation: turn, scale }
}

/// Moves the lighthouse. Its lamp is a fixture, so fortress.rs moves that along.
fn go_over(
    toppled: Res<Toppled>,
    mut pieces: Query<(Entity, &Tower, &mut Transform)>,
    mut built: Local<Vec<(Entity, Transform)>>,
) {
    if toppled.shaft.is_none() {
        for (piece, stood) in built.drain(..) {
            if let Ok((_, _, mut place)) = pieces.get_mut(piece) {
                *place = stood;
            }
        }
        return;
    }
    if built.is_empty() {
        built.extend(pieces.iter().map(|(piece, _, place)| (piece, *place)));
    }
    for (piece, stood) in &*built {
        let Ok((_, tower, mut place)) = pieces.get_mut(*piece) else { continue };
        let moved = match tower {
            Tower::Shaft => toppled.shaft,
            Tower::Neck => toppled.neck,
            Tower::Girder => toppled.girder,
        };
        *place = moved.unwrap_or_default() * *stood;
    }
}

/// How hard something shakes the view of whoever is at this place.
pub fn shakes(world: &World, event: &mech_sim::Event, at: Vec3) -> f32 {
    let near = |from: Vec3, reach: f32| (1.0 - from.distance(at) / reach).max(0.0);
    match event.kind {
        EventKind::GateFell => 0.9 * near(Vec3::new(0.0, 20.0, LEAF), 700.0),
        EventKind::DynamoStrikes => 0.8 * near(vec3(world.unit(event.mech).position), 420.0),
        EventKind::Destroyed { .. } if event.mech >= world.first_fixture() => {
            let fixture = &world.fixtures()[event.mech - world.first_fixture()];
            match fixture.kind {
                FixtureKind::Dynamo => 0.6 * near(vec3(fixture.position), 600.0),
                FixtureKind::Brace => 0.8 * near(vec3(fixture.position), 900.0),
                FixtureKind::Hinge => 1.0,
                _ => 0.0,
            }
        }
        _ => 0.0,
    }
}

/// The light over the sea, the lamps of the gate, and how a dynamo tells that it is about to strike. `part` is how far this
/// frame is from the last tick to the next.
pub fn draw(world: &World, part: f32, player: Vec3, view: &Transform, glow: &mut Quads) {
    let Some(keep) = world.keep() else { return };
    let clock = (world.tick as f32 + part) / TICKS_PER_SECOND as f32;
    if let Some((from, to, bright)) = search(world, part, player) {
        let far = from.distance(to);
        let wide = |share: f32| 9.0 + 46.0 * share;
        let at = |share: f32, half: f32, color: Vec3| (from.lerp(to, share), half * wide(share), color.extend(1.0));
        // Beyond the haze it hardly lights up the air, and more the nearer it comes.
        for (half, strong) in [(1.0, 0.06), (0.45, 0.15)] {
            // It goes on past whom it is after, and is lost in the air there.
            let color = |share: f32| LAMP * strong * bright * (0.35 + 0.65 * share) * (1.0 - smooth((share - 0.99) / 0.05));
            let shares = [0.0, 0.3, 0.6, 0.8, 0.9, 0.95, 0.98, 0.99, 1.0, 1.01, 1.02, 1.03, 1.04];
            let line: Vec<_> = shares.map(|share| at(share, half, color(share))).into();
            glow.band(&line, 0.0, view);
        }
        glow.spot(from, far * 0.011, view, (LAMP * bright * 0.8).extend(1.0));
        glow.spot(from, far * 0.0035, view, Vec4::splat(5.0 * bright));
    }
    // The leaf's lower edge can be seen coming down from far off.
    let up = leaf_at(world, part, player);
    if keep.gate.is_none() && player.z > LEAF {
        let blinks = if (clock * 2.6).fract() < 0.5 { 1.0 } else { 0.15 };
        for across in [-72.0, -36.0, 0.0, 36.0, 72.0] {
            let at = Vec3::new(across, up + 2.0, LEAF + 6.5);
            let size = 2.4f32.max(view.translation.distance(at) * 0.0035);
            glow.spot(at, size, view, (Vec3::new(5.0, 0.5, 0.2) * blinks).extend(1.0));
        }
    }
    let reach: f32 = world.tuning.dynamo_reach.to_num();
    for ((_, fixture), dynamo) in dynamos(world).zip(keep.dynamos).filter(|((_, fixture), _)| fixture.standing()) {
        let foot = vec3(fixture.position);
        match dynamo {
            Dynamo::Gathers(left) => {
                let whole = world.tuning.dynamo_gathers.to_num::<f32>() * TICKS_PER_SECOND as f32;
                let full = (1.0 - (f32::from(left) - part) / whole).clamp(0.0, 1.0);
                gathers(foot, reach, full, clock, view, glow);
            }
            Dynamo::Open(_) => {
                let beats = 0.85 + 0.15 * (clock * 31.0).sin();
                glow.spot(foot + Vec3::Y * 20.0, 34.0, view, (HEART * 0.35 * beats).extend(1.0));
            }
            _ => {}
        }
    }
}

/// What burns in a dynamo, and what it strikes with.
const HEART: Vec3 = Vec3::new(5.5, 1.9, 0.55);
const SPARK: Vec3 = Vec3::new(2.2, 3.6, 7.5);

/// How far the strike will reach is drawn on the ground from the start, and light runs in from there until it is full.
fn gathers(foot: Vec3, reach: f32, full: f32, clock: f32, view: &Transform, glow: &mut Quads) {
    const SIDES: usize = 48;
    let ring = |radius: f32, up: f32, half: f32, color: Vec3, glow: &mut Quads| {
        let at = |step: usize| {
            let (sin, cos) = (step as f32 / SIDES as f32 * TAU).sin_cos();
            let at = foot + Vec3::new(cos * radius, up, sin * radius);
            (at, half.max(at.distance(view.translation) * 0.0016), color.extend(1.0))
        };
        let line: Vec<_> = (0..=SIDES).map(at).collect();
        glow.band(&line, 0.2, view);
    };
    let warns = Vec3::new(6.0, 1.1, 0.35) * (0.25 + 0.75 * full);
    ring(reach, 2.0, 0.7, warns, glow);
    ring(reach * (1.0 - full * full), 3.0, 1.2, SPARK * (0.2 + 0.5 * full), glow);
    // Posts of light, because a ring on the ground is hard to see from low down.
    for post in 0..12 {
        let (sin, cos) = (post as f32 / 12.0 * TAU + clock * 0.12).sin_cos();
        let at = foot + Vec3::new(cos * reach, 1.0, sin * reach);
        glow.stripe(
            at,
            at + Vec3::Y * (6.0 + 12.0 * full),
            (0.8, 0.5),
            (0.5, 0.5),
            view,
            (warns.extend(1.0), (warns * 0.0).extend(1.0)),
        );
    }
    let shivers = 0.8 + 0.2 * (clock * 47.0).sin();
    glow.spot(foot + Vec3::Y * 22.0, 20.0 + 26.0 * full, view, (SPARK * 0.4 * full * shivers).extend(1.0));
    glow.spot(foot + Vec3::Y * 44.0, 5.0 + 9.0 * full, view, (SPARK * full * shivers).extend(1.0));
}

/// Fire where something is to go up, how large it is and when.
#[derive(Default)]
struct Waiting(Vec<(Vec3, f32, f32)>);

/// Sparks, dust and fire of what happens in the fortress.
fn react(
    sim: Res<Sim>,
    look: Res<Look>,
    mut happened: MessageReader<Happened>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
    mut dust: Local<Option<Dust>>,
) {
    let dust = dust.get_or_insert_with(dusty);
    let world = &sim.world;
    let art = look.shown == Style::Art;
    let first = world.first_fixture();
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::GoalReached { goal } if world.keep().is_some() => info!("goal {goal} is reached at tick {}", world.tick),
            EventKind::GateFell => {
                let (min, max) = (Vec3::new(-80.0, 0.0, LEAF - 5.0), Vec3::new(80.0, 104.0, LEAF + 5.0));
                combat.surge(Vec3::new(0.0, 8.0, LEAF - 8.0), Vec3::ZERO, 90.0, Vec3::new(2.4, 1.5, 0.7), 6.0e8);
                if art {
                    dust.tint = SPRAY;
                    dust.slam(&mut fx, min, max);
                    dust.tint = STONE;
                    dust.debris(&fx, &mut loose, Vec3::new(0.0, 90.0, LEAF - 14.0), 8, 30.0, 2.6);
                }
            }
            EventKind::DynamoStrikes => {
                let foot = vec3(world.fixtures()[event.mech - first].position);
                let reach: f32 = world.tuning.dynamo_reach.to_num();
                combat.surge(foot + Vec3::Y * 24.0, Vec3::ZERO, reach, SPARK, 2.6e9);
                if !art {
                    continue;
                }
                let born = fx.now;
                for index in 0..26 {
                    let (sin, cos) = (index as f32 / 26.0 * TAU + dust.dice.spread(0.15)).sin_cos();
                    let to = foot
                        + Vec3::new(cos, 0.0, sin) * reach * dust.dice.range(0.45, 1.0)
                        + Vec3::Y * dust.dice.range(-12.0, 6.0);
                    let from = foot + Vec3::new(cos * 9.0, dust.dice.range(16.0, 40.0), sin * 9.0);
                    let arc = Puff {
                        kind: Kind::Arc,
                        born: born + dust.dice.range(0.0, 0.12),
                        life: dust.dice.range(0.16, 0.42),
                        at: from,
                        velocity: to - from,
                        drag: 0.0,
                        size: Vec2::new(5.0, 3.0),
                        color: SPARK * 1.3,
                        hide: 0.0,
                        seed: dust.dice.unit(),
                        weight: 0.0,
                    };
                    fx.puff(arc);
                    let out = Vec3::new(cos, 0.12, sin) * dust.dice.range(70.0, 170.0);
                    dust.puff(
                        &mut fx,
                        foot + Vec3::new(cos, 0.0, sin) * 30.0 - Vec3::Y * 8.0,
                        out,
                        Vec2::new(8.0, 30.0),
                        1.5,
                        1.6,
                    );
                }
            }
            EventKind::Destroyed { .. } if event.mech >= first && art => {
                let fixture = &world.fixtures()[event.mech - first];
                let foot = vec3(fixture.position);
                match fixture.kind {
                    FixtureKind::Dynamo => {
                        combat.surge(foot + Vec3::Y * 20.0, Vec3::ZERO, 190.0, SPARK, 3.0e9);
                        dust.debris(&fx, &mut loose, foot + Vec3::Y * 12.0, 14, 70.0, 3.2);
                    }
                    // It tears loose at its upper end first.
                    FixtureKind::Brace => {
                        let top = TOP * Vec3::new(foot.x.signum(), 1.0, 1.0);
                        for _ in 0..5 {
                            let at = top + dust.dice.ball() * 14.0;
                            fx.explosion(at, dust.dice.range(16.0, 34.0), &mut dust.dice);
                        }
                        dust.debris(&fx, &mut loose, top, 12, 46.0, 3.4);
                        dust.come_down(&mut fx, top - Vec3::new(16.0, 60.0, 16.0), top + 16.0);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

/// What the fortress is built of, and the water of its basin, as either flies.
const STONE: Vec3 = Vec3::new(0.42, 0.4, 0.36);
const SPRAY: Vec3 = Vec3::new(0.66, 0.7, 0.72);

fn dusty() -> Dust {
    Dust { tint: STONE, dice: Dice(211) }
}

/// Whoever the light has found stands in it.
fn shine(sim: Res<Sim>, shown: Res<Shown>, fixed: Res<Time<Fixed>>, mut combat: ResMut<Combat>) {
    let player = shown.player().position;
    if let Some((from, to, bright)) = search(&sim.world, fixed.overstep_fraction(), player) {
        let near = 1.0 - (to.distance(player) / 160.0).min(1.0);
        if near > 0.0 {
            let toward = (from - player).normalize_or(Vec3::NEG_Z);
            combat.flash(player + toward * 30.0 + Vec3::Y * 16.0, LAMP / 5.0, 2.4e8 * near * bright, 0.05);
        }
    }
}

/// Dust and fire of the lighthouse as it goes over, and of a brace as it lands.
#[allow(clippy::too_many_arguments)]
fn come_apart(
    time: Res<Time>,
    sim: Res<Sim>,
    broken: Res<Broken>,
    look: Res<Look>,
    toppled: Res<Toppled>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
    mut all: Local<(Waiting, Option<Dust>)>,
) {
    let (Waiting(waiting), dust) = &mut *all;
    let dust = dust.get_or_insert_with(dusty);
    let art = look.shown == Style::Art;
    let step = time.delta_secs();
    if art {
        for (fixture, gone) in sim.world.fixtures().iter().zip(&broken.gone) {
            // It lies there along its whole length.
            if fixture.kind == FixtureKind::Brace && gone.is_some_and(|gone| gone >= COMES_DOWN && gone - step < COMES_DOWN) {
                let foot = vec3(fixture.position);
                let to = strut(foot, Some(COMES_DOWN)).transform_point(Vec3::Y * BRACE);
                dust.crash(&mut fx, &mut loose, foot + Vec3::Y * 4.0, to.with_y(foot.y + 4.0), 26.0);
                combat.surge(to.with_y(foot.y + 6.0), Vec3::ZERO, 60.0, HEART * 0.4, 4.0e8);
            }
        }
    }
    let (Some(from), Some(since)) = (broken.from, since_loose(&sim.world, 0.0)) else {
        waiting.clear();
        return;
    };
    let shaft = toppled.shaft.unwrap_or_default();
    let due = |at: f32| from <= at && at < since;
    let now = fx.now;
    if due(0.0) || (from == 0.0 && since > 0.0 && waiting.is_empty() && since < 0.2) {
        // Where the girder was held, and then along it to the neck.
        for index in 0..14 {
            let share = index as f32 / 13.0;
            let at = Vec3::new(0.0, 356.0, -6_900.0).lerp(Vec3::new(0.0, 360.0, -6_736.0), share) + dust.dice.ball() * 12.0;
            waiting.push((at, dust.dice.range(16.0, 38.0), now + 0.1 + share * 1.1));
        }
    }
    if due(seconds(LIGHT_BREAKS)) {
        // The neck gives way, and what fed the lamp burns out through it.
        let neck = shaft.transform_point(Vec3::new(0.0, 404.0, -6_680.0));
        for index in 0..12 {
            waiting.push((neck + dust.dice.ball() * 46.0, dust.dice.range(40.0, 105.0), now + index as f32 * 0.05));
        }
        combat.flash(neck, Vec3::new(1.0, 0.72, 0.4), 6.0e10, 0.9);
        dust.debris(&fx, &mut loose, neck, 22, 70.0, 6.0);
    }
    if due(seconds(LIGHT_LANDS)) {
        // The side of it that is underneath, from its foot to where its neck was.
        let [foot, end] = [160.0, 398.0].map(|up| shaft.transform_point(Vec3::new(0.0, up, -6_628.0)));
        if art {
            dust.flatten(&mut fx, foot, end, 62.0);
            dust.flatten(&mut fx, foot.lerp(end, 0.4), end, 74.0);
            for share in [0.2, 0.4, 0.6, 0.8, 1.0] {
                dust.debris(&fx, &mut loose, foot.lerp(end, share) + Vec3::Y * 8.0, 9, 84.0, 6.5);
            }
        }
        for share in [0.35, 0.7, 1.0] {
            combat.surge(foot.lerp(end, share) + Vec3::Y * 8.0, Vec3::ZERO, 210.0, HEART * 0.3, 2.5e8);
        }
        // The terrace burns, near where it lies first and then further out.
        for index in 0..18 {
            let out = 60.0 + index as f32 * 15.0;
            let side = if index % 2 == 0 { 1.0 } else { -1.0 };
            let at = Vec3::new(side * out * dust.dice.range(0.7, 1.2), 52.0, -6_420.0 + dust.dice.range(-40.0, 150.0));
            waiting.push((at, dust.dice.range(26.0, 74.0), now + 0.12 + index as f32 * 0.13));
        }
    }
    if due(seconds(LIGHT_SPLASHES)) {
        splash(SPLASH.with_y(0.0), &mut fx, dust, art);
        combat.flash(SPLASH.with_y(30.0), Vec3::new(1.0, 0.86, 0.6), 1.4e10, 1.2);
    }
    let creaks = tilt(since);
    if art && creaks < LIES * 0.98 && dust.dice.unit() < step * 26.0 {
        // Stone breaks out of its foot for as long as it turns on that.
        let at = EDGE + Vec3::new(dust.dice.spread(58.0), dust.dice.range(-4.0, 10.0), dust.dice.range(-30.0, 6.0));
        let falls = Vec3::new(dust.dice.spread(16.0), 9.0, dust.dice.range(6.0, 30.0));
        dust.puff(&mut fx, at, falls, Vec2::new(12.0, 46.0), 3.4, 0.7);
        loose.throw(Thing::Chunk, at, Vec3::new(dust.dice.spread(24.0), 18.0, 34.0), dust.dice.range(2.0, 6.0), false, now);
    }
    waiting.retain(|&(at, size, when)| {
        if when > now {
            return true;
        }
        if art {
            fx.explosion(at, size, &mut dust.dice);
            for _ in 0..3 {
                let away = (dust.dice.ball() + Vec3::Y * 0.5) * dust.dice.range(20.0, 80.0);
                loose.throw(Thing::Shard, at, away, dust.dice.range(1.4, 4.0), true, now);
            }
        } else {
            combat.explode(at, size / 4.0, Vec3::new(2.8, 1.4, 0.6));
        }
        combat.flash(at, Vec3::new(1.0, 0.6, 0.28), 6.0e5 * size * size, 0.4);
        false
    });
}

/// A wall of water where the lamp comes down, higher than the terrace, and rain out of it.
fn splash(at: Vec3, fx: &mut Fx, dust: &mut Dust, art: bool) {
    if !art {
        return;
    }
    let born = fx.now;
    let dice = &mut dust.dice;
    for index in 0..86 {
        let (sin, cos) = (index as f32 * 2.399).sin_cos();
        let out = Vec3::new(cos, 0.0, sin);
        // A column in the middle, and a crown round it that leans out.
        let high = if index % 3 == 0 { 1.0 } else { 0.55 };
        let velocity = out * dice.range(12.0, 58.0) * (1.6 - high) + Vec3::Y * dice.range(70.0, 150.0) * high;
        let spray = Puff {
            kind: Kind::Smoke,
            born: born + dice.range(0.0, 0.14),
            life: dice.range(2.0, 3.8),
            at: at + out * dice.range(4.0, 34.0),
            velocity,
            drag: 0.35,
            size: Vec2::new(9.0, dice.range(28.0, 52.0)),
            color: SPRAY * dice.range(0.7, 1.1),
            hide: 0.5,
            seed: dice.unit(),
            weight: 46.0,
        };
        fx.puff(spray);
        for _ in 0..2 {
            fx.puff(Puff {
                kind: Kind::Streak,
                velocity: velocity * dice.range(0.9, 1.5) + dice.ball() * 26.0,
                size: Vec2::new(0.7, 0.3),
                color: Vec3::splat(1.1),
                hide: 0.2,
                ..spray
            });
        }
    }
    // What goes out over the water.
    for index in 0..30 {
        let (sin, cos) = (index as f32 / 30.0 * TAU).sin_cos();
        let out = Vec3::new(cos, 0.0, sin);
        dust.tint = SPRAY;
        dust.puff(fx, at + out * 30.0 + Vec3::Y * 3.0, out * 74.0 + Vec3::Y * 5.0, Vec2::new(8.0, 30.0), 2.6, 0.9);
    }
    dust.tint = STONE;
}

/// What the camera shows of it by itself: how it ends.
pub fn shot(world: &World) -> Option<Shot> {
    let since = since_loose(world, 0.0)?;
    let view = |scenery: &Scenery, since: f32| {
        // By the clock of what falls, so that both go together even if this began late.
        let world = &scenery.sim.world;
        from_the_water(since_loose(world, scenery.part()).unwrap_or(since + CUTS))
    };
    (since >= CUTS).then(|| Shot {
        name: "the lighthouse falls",
        lasts: cinema::LONGEST,
        blends: [0.0; 2],
        plays: Plays::HandsOff,
        view: Box::new(view),
    })
}

/// From far out in the basin at first and off to one side, so that it stands high over all that is before it and is seen to lean. Then from the terrace, beside where it
/// lands. Then from close to the water again, where its lamp comes down.
fn from_the_water(since: f32) -> Frame {
    let after = |ticks: u32| since - seconds(ticks);
    let blow = |ticks: u32, hard: f32| if since > seconds(ticks) { hard * (-after(ticks) * 0.8).exp() } else { 0.0 };
    let shakes = blow(LIGHT_BREAKS, 0.3).max(blow(LIGHT_LANDS, 0.7)).max(blow(LIGHT_SPLASHES, 0.6));
    let swell = 1.3 * (since * 1.15).sin();
    if since < LEAVES {
        let eye = Vec3::new(-452.0 + 6.0 * since, 7.0 + swell, -5_390.0);
        return Frame { eye, at: Vec3::new(24.0, 268.0, -6_650.0), lens: 28.0, shakes };
    }
    if since < RETURNS {
        let share = smooth((since - LEAVES) / (seconds(LIGHT_LANDS) - LEAVES));
        let at = Vec3::new(0.0, 260.0, -6_560.0).lerp(Vec3::new(0.0, 84.0, -6_440.0), share);
        return Frame { eye: Vec3::new(262.0, 52.0, -6_250.0), at, lens: 62.0, shakes };
    }
    let wave = |after: f32| if after > 0.0 { (-after * 0.7).exp() * (after * 3.1).sin() } else { 0.0 };
    let swell = swell + 9.0 * wave(after(LIGHT_SPLASHES) - 0.5).max(-0.3);
    let eye = Vec3::new(150.0, 9.0 + swell, -5_735.0) + Vec3::new(-2.0, 0.0, -3.0) * since;
    let falls = smooth((since - RETURNS) / (seconds(LIGHT_SPLASHES) - RETURNS));
    let at = Vec3::new(30.0, 150.0, -6_100.0).lerp(Vec3::new(34.0, 62.0, -6_060.0), falls);
    Frame { eye, at, lens: 56.0, shakes }
}

/// Once that has been seen the camera stays there, behind the words about how it ended.
fn look_on(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let Some(since) = since_loose(&sim.world, fixed.overstep_fraction()) else { return };
    let Frame { eye, at, lens, .. } = from_the_water(since);
    let (mut transform, mut projection) = camera.into_inner();
    *transform = Transform::from_translation(eye).looking_at(at, Vec3::Y);
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = lens.to_radians();
    }
    sky.translation = eye;
}
