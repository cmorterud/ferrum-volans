//! A rocket on its way up, as it is drawn: tells the art how high it is, what burns and what it has thrown off, sets
//! off the blasts at its foot, and takes away what stays behind on the ground.

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::cinema::{Frame, Plays, Scenery, Shot, View, smooth};
use crate::combat::Combat;
use crate::look::{Look, Style};
use crate::menu;
use crate::scene::Sky;
use crate::sim::{PLAYER, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    places::{fireball, gravamen::Descent, spaceport::Ascent},
};
use mech_sim::{FixtureKind, Launch, Outcome, TICKS_PER_SECOND, TORCH_FADES, TORCH_WARNS, Vec3Fp, World};

/// Seconds that the first stage's engines take to burn as hard as they can.
const CATCHES: f32 = 3.2;
/// Seconds that the ship takes for the last of its way once everybody floats, and how far off it is then.
const ARRIVES: f32 = 2.6;
const NEAR: f32 = 650.0;
/// How far off it is when it is first seen, over that, and in how many seconds it is a third as far.
const FAR: f32 = 7_600.0;
const COMES: f32 = 10.0;
/// When the front of its blast leaves it, and how fast that is.
const FRONT: (f32, f32) = (1.1, 1_250.0);
/// Seconds after its end until the rocket's own engines burn.
const GOES_ON: f32 = 3.2;
/// Where the rocket goes up if it is lost.
const ROCKET: Vec3 = Vec3::new(0.0, 430.0, 0.0);
/// Seconds after the ship's end that are worth a look before the words about it.
const ENDS: f32 = 10.0;
/// Seconds after its end until it is seen from far off, once the fire has gone over everybody.
pub const CUTS: f32 = 2.2;
/// What the camera takes in out there.
const FOV: f32 = 46.0;
/// The same once it follows the rocket, and in how many seconds it gets there, from the moment that the engines burn.
const CLOSE: f32 = 21.0;
const DRAWS_IN: f32 = 6.0;

#[derive(Resource)]
struct Flight {
    last_tick: u32,
    /// The tick that each of the sections went in.
    went: Vec<Option<u32>>,
    /// When the engines throw up the next of what lies about, in seconds.
    next: f32,
    dice: Dice,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Flight { last_tick: 0, went: Vec::new(), next: 0.0, dice: Dice(83) })
        .init_resource::<Ascent>()
        .add_systems(Update, tell.before(Draw::Art).before(Draw::Effects))
        .add_systems(Update, (smoulder, torch, crash).in_set(Draw::Effects))
        .add_systems(Update, look_back.in_set(Draw::Camera).run_if(not(menu::on_stage)));
}

/// What is known of a launch at a moment between two ticks.
struct Moment<'a> {
    launch: &'a Launch,
    tick: u32,
    part: f32,
}

impl<'a> Moment<'a> {
    fn of(world: &'a World, part: f32) -> Option<Self> {
        Some(Self { launch: world.rocket()?, tick: world.tick, part })
    }

    fn since(&self, tick: Option<u32>) -> Option<f32> {
        tick.map(|tick| (self.tick.saturating_sub(tick) as f32 + self.part) / TICKS_PER_SECOND as f32)
    }

    fn height(&self) -> f32 {
        // As everything else is drawn: on the way from where it was a tick ago to where it is.
        let behind = self.launch.speed.to_num::<f32>() * (1.0 - self.part) / TICKS_PER_SECOND as f32;
        (self.launch.height().to_num::<f32>() - behind / 1_000.0).max(0.0)
    }

    /// How hard the engines of its first stage burn.
    fn engines(&self) -> f32 {
        match (self.since(self.launch.ignited), self.launch.floats) {
            (Some(lit), None) => (lit / CATCHES).clamp(0.0, 1.0).powf(1.6),
            _ => 0.0,
        }
    }

    /// How far off the ship in its way is. It is seen from the moment that the boosters are gone.
    fn ship(&self) -> Option<f32> {
        let off = |seconds: f32| NEAR + FAR * (-seconds / COMES).exp();
        let seen = self.since(self.launch.staged)?;
        Some(match self.since(self.launch.floats) {
            Some(floats) => off(seen - floats) * (1.0 - smooth(floats / ARRIVES)),
            None => off(seen),
        })
    }
}

/// Seconds from the end of it to the words about that, if it ends in a blast.
pub fn ends(world: &World) -> Option<f32> {
    let won = world.mission.as_ref()?.outcome == Some(Outcome::Won);
    world.rocket().filter(|launch| won || launch.hull == 0).map(|_| ENDS)
}

/// Seconds since the camera has been far off, if it is: the ship is gone, or the rocket.
fn since_outside(world: &World) -> Option<f32> {
    ends(world)?;
    let ended = world.tick.saturating_sub(world.mission.as_ref()?.ended);
    Some(ended as f32 / TICKS_PER_SECOND as f32 - CUTS).filter(|since| *since >= 0.0)
}

pub fn is_outside(sim: &Sim) -> bool {
    since_outside(&sim.world).is_some()
}

/// What the camera shows of it by itself.
pub fn shot(world: &World) -> Option<Shot> {
    /// Ticks after something in which it is still time to begin with it.
    const LATE: u32 = 20;
    let launch = world.rocket()?;
    let mission = world.mission.as_ref()?;
    if mission.outcome.is_some() {
        return None;
    }
    let new = |tick: Option<u32>| tick.is_some_and(|tick| world.tick.saturating_sub(tick) < LATE);
    let me = vec3(world.mechs[PLAYER].position);
    let out = me.with_y(0.0).normalize_or(Vec3::NEG_Z);
    let beside = Vec3::new(-out.z, 0.0, out.x);
    let still = |name, lasts, view: View| Some(Shot { name, lasts, blends: [0.0; 2], plays: Plays::HandsOff, view });
    if mission.goal == 0 && world.tick < LATE {
        return still("the rocket", 6.6, Box::new(all_the_way_down));
    }
    if new(launch.torched) {
        return still("the beam from space", 3.0, Box::new(it_comes_down));
    }
    if new(launch.lifted) {
        let far = far_off(world, out);
        return still("it leaves", 4.3, Box::new(move |scenery, since| it_leaves(scenery, since, (out, beside), far)));
    }
    if launch.caught.is_none() && on_its_way(world) {
        // From far off to the side that the player isn't on.
        let view = move |scenery: &Scenery, since: f32| a_spark(scenery, since, out, beside);
        return Some(Shot { name: "a spark", lasts: 2.0, blends: [0.0; 2], plays: Plays::On, view: Box::new(view) });
    }
    if new(launch.caught)
        && let Some(lands) = world.arrivals().iter().find(|arrival| arrival.unit == PLAYER)
    {
        let (out, beside) = beside_whoever_lands(vec3(lands.place(lands.takes.into())));
        return still("aboard", 2.1, Box::new(move |scenery, since| aboard(scenery, since, out, beside)));
    }
    if new(launch.staged) {
        return still("the boosters go", 3.6, Box::new(boosters_go));
    }
    if new(launch.floats) {
        return still("the ship in its way", 4.8, Box::new(the_ship));
    }
    None
}

/// Whether the player burns after the rocket, is not there yet, and is about to be if they go on like this. So it does
/// no harm that they can't steer for a moment.
fn on_its_way(world: &World) -> bool {
    let (Some(launch), me) = (world.rocket(), &world.mechs[PLAYER]) else { return false };
    if launch.lifted.is_none_or(|lifted| world.tick - lifted < 290) || me.burn_ticks == 0 || me.tanks.is_none() {
        return false;
    }
    let off = Vec3::Y * 200.0 - vec3(me.position);
    let speed = vec3(me.velocity) - Vec3::Y * launch.speed.to_num::<f32>();
    let closes = speed.dot(off.normalize());
    let passes = (off - speed.normalize_or_zero() * off.dot(speed.normalize_or_zero())).length();
    closes > 40.0 && passes < 210.0 && (330.0..1_500.0).contains(&off.length())
}

/// Down along all of the rocket, to the one in front of it.
fn all_the_way_down(scenery: &Scenery, since: f32) -> Frame {
    let me = scenery.shown.player().position;
    let down = smooth(since / 5.2);
    let ahead = Vec3::NEG_Z;
    // Close to its hull at first, and close to the ground in the end.
    let from = Vec3::new(150.0, 1_120.0, -210.0);
    let to = me + ahead * 44.0 + Vec3::new(15.0, 4.0, 0.0);
    let eye = from.lerp(to, down) + Vec3::new(70.0, 0.0, -90.0) * (down * std::f32::consts::PI).sin();
    let along = Vec3::new(0.0, 1_040.0, 0.0).lerp(Vec3::new(0.0, 330.0, 0.0), smooth(since / 4.4));
    let at = along.lerp(me + Vec3::Y * 21.0, smooth((since - 2.6) / 2.8));
    Frame { eye, at, lens: 58.0 + 12.0 * smooth((since - 2.6) / 2.8), shakes: 0.0 }
}

/// Over the pad at the desert, where it burns its way down.
fn it_comes_down(scenery: &Scenery, since: f32) -> Frame {
    let torch = scenery.sim.world.rocket().and_then(|launch| launch.torch).map_or(Vec3::new(-800.0, 0.0, -750.0), vec3);
    let eye = Vec3::new(690.0 - 16.0 * since, 150.0 - 8.0 * since, -70.0);
    let struck = since - TORCH_WARNS as f32 / TICKS_PER_SECOND as f32;
    let shakes = if struck < 0.0 { 0.1 } else { 0.35 + 0.65 * (-struck * 1.6).exp() };
    let up = smooth(since / 1.1);
    Frame { eye, at: torch + Vec3::Y * (900.0 - 720.0 * up), lens: 62.0, shakes }
}

/// Right behind whoever is left standing there, up at it.
fn it_leaves(scenery: &Scenery, since: f32, (out, beside): (Vec3, Vec3), far: Vec3) -> Frame {
    let me = scenery.shown.player().position;
    /// When it is seen from far off instead, over the fire that comes out from under it.
    const CUTS: f32 = 2.3;
    if since > CUTS {
        let ground = -scenery.ascent.height * 1_000.0;
        let eye = far + Vec3::Y * ground + far.cross(Vec3::Y).normalize() * 25.0 * (since - CUTS);
        return Frame { eye, at: Vec3::new(0.0, 0.42 * ground + 420.0, 0.0), lens: 46.0, shakes: 0.3 };
    }
    // Over the walls that somebody may have in front of them.
    let eye = me + out * (38.0 + 5.0 * since) + beside * 16.0 + Vec3::Y * 27.0;
    let away = eye.with_y(0.0).length();
    // From its foot, where the fire is, to where it goes. The camera sinks with the ground.
    let up = smooth(since / 3.4);
    let at = Vec3::Y * (60.0 + (0.5 * away + 120.0) * up);
    let front = away / 330.0;
    let shakes = 0.42 + 0.58 * (-(since - front).abs() * 2.2).exp();
    Frame { eye, at, lens: 66.0, shakes }
}

/// A place far out in the desert with nothing in front of the rocket, on about the side that the player is on.
fn far_off(world: &World, out: Vec3) -> Vec3 {
    const TURNS: [f32; 11] = [0.5, -0.5, 0.75, -0.75, 0.25, -0.25, 1.1, -1.1, 1.6, -1.6, std::f32::consts::PI];
    let places = [1_560.0, 1_250.0]
        .into_iter()
        .flat_map(|away| TURNS.map(|turn| Quat::from_rotation_y(turn) * out * away + Vec3::Y * 170.0));
    let clear = |at: &Vec3| {
        // It moves to the side a little while it looks.
        let goes = at.cross(Vec3::Y).normalize() * 55.0;
        [*at, *at + goes].into_iter().all(|at| world.sees_the_pad(Vec3Fp::ints(at.x as i32, at.y as i32, at.z as i32)))
    };
    places.clone().find(clear).or_else(|| places.clone().next()).expect("there are some")
}

/// All of the rocket and its fire, and a spark under it.
fn a_spark(scenery: &Scenery, since: f32, out: Vec3, beside: Vec3) -> Frame {
    let me = scenery.shown.player().position;
    let at = me.lerp(Vec3::Y * 620.0, 0.52);
    let far = 1_050.0 + 0.62 * me.distance(Vec3::Y * 620.0) + 70.0 * since;
    let eye = at + (beside * 0.9 + out * 0.42).normalize() * far - Vec3::Y * 260.0;
    Frame { eye, at, lens: 46.0, shakes: 0.16 }
}

/// Straight out from the hull over the side of the deck that they come down on, and along that to the corner further
/// from there. The boosters at the corners are in the way of everything else.
fn beside_whoever_lands(at: Vec3) -> (Vec3, Vec3) {
    if at.y > 480.0 {
        let out = at.with_y(0.0).normalize_or(Vec3::NEG_Z);
        return (out, Vec3::new(-out.z, 0.0, out.x));
    }
    let away = |part: f32| if part > 0.0 { -1.0 } else { 1.0 };
    if at.x.abs() > at.z.abs() {
        (Vec3::X * -away(at.x), Vec3::Z * away(at.z))
    } else {
        (Vec3::Z * -away(at.z), Vec3::X * away(at.x))
    }
}

fn from_the_edge(deck: f32, since: f32, out: Vec3, beside: Vec3) -> Vec3 {
    out * 124.0 + beside * (46.0 + 2.0 * since) + Vec3::Y * (deck + 16.0 + since)
}

/// From the edge of the deck, where no strut is in the way, and over what stands there, at whoever comes down on it.
fn aboard(scenery: &Scenery, since: f32, out: Vec3, beside: Vec3) -> Frame {
    let me = scenery.shown.player().position;
    let deck = if me.y > 480.0 { 496.0 } else { 150.0 };
    let eye = from_the_edge(deck, since, out, beside);
    let landed = (since - 1.0).max(0.0);
    let shakes = if landed > 0.0 { 0.15 + 0.5 * (-landed * 5.0).exp() } else { 0.15 };
    Frame { eye, at: me + Vec3::Y * 10.0, lens: 62.0, shakes }
}

/// Past the rocket at Earth, and what falls back to it.
fn boosters_go(_: &Scenery, since: f32) -> Frame {
    let eye = Vec3::new(330.0 + 12.0 * since, 640.0 + 22.0 * since, -300.0);
    let falls = 21.0 * since * since;
    let at = Vec3::new(0.0, 300.0 - 0.72 * falls, 0.0);
    Frame { eye, at, lens: 64.0, shakes: 0.6 * (-since * 1.7).exp() }
}

/// Over the nose of the rocket at what comes to a halt in front of it.
fn the_ship(_: &Scenery, since: f32) -> Frame {
    let eye = Vec3::new(150.0 - 8.0 * since, 1_010.0 + 26.0 * since, 330.0 - 20.0 * since);
    Frame { eye, at: Vec3::new(0.0, 1_430.0, -1_500.0), lens: 60.0 - 2.0 * since, shakes: 0.0 }
}

/// The beam that a ship far up in space burns across the desert, the line that shows it the way, and what is left of
/// where it was.
fn torch(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    look: Res<Look>,
    shown: Res<Shown>,
    ascent: Res<Ascent>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
    mut burnt: Local<Vec<(Vec3, u32)>>,
    mut last: Local<(u32, Option<Vec3>)>,
) {
    /// Where the ship is, seen from the rocket's pad, as far off as it makes a difference.
    const UP: Vec3 = Vec3::new(-2_600.0, 9_000.0, -5_200.0);
    /// Ticks for which the ground glows where it was.
    const GLOWS: u32 = 540;
    let world = &sim.world;
    let Some(launch) = world.rocket().filter(|_| look.shown == Style::Art) else {
        burnt.clear();
        return;
    };
    let tick = world.tick;
    let fresh = tick != last.0;
    let before = if fresh { launch.torch.map(vec3).and(last.1) } else { last.1 };
    let down = Vec3::NEG_Y * ascent.height * 1_000.0;
    burnt.retain(|(_, when)| *when <= tick && tick - when < GLOWS);
    for pair in burnt.windows(2) {
        let left = 1.0 - (tick - pair[1].1) as f32 / GLOWS as f32;
        let hot = Vec3::new(2.6, 0.7, 0.12) * left * left;
        fx.streak(pair[0].0 + down + Vec3::Y * 1.5, pair[1].0 + down + Vec3::Y * 1.5, 26.0, hot);
    }
    let Some(torched) = launch.torched else { return };
    let time = (tick as f32 + fixed.overstep_fraction()) / TICKS_PER_SECOND as f32;
    let since = (tick - torched) as f32 / TORCH_WARNS as f32;
    // The line that shows it the way.
    let first = world.first_fixture();
    let spotter = world.fixtures().iter().enumerate().find(|(_, one)| one.kind == FixtureKind::Spotter);
    if let Some((index, _)) = spotter.filter(|(_, one)| one.standing() && launch.lifted.is_none())
        && let Some(at) = shown.0.get(first + index)
    {
        let from = at.position + Vec3::Y * 9.0;
        let to = Vec3::new(from.x, 0.0, from.z).normalize() * 52.0 + Vec3::Y * 300.0;
        let beats = 0.65 + 0.35 * (time * 19.0).sin();
        fx.streak(from, to, 2.6, Vec3::new(6.0, 0.35, 0.2) * beats);
        fx.glow(to, 38.0, Vec3::new(5.0, 0.3, 0.16) * beats);
        fx.glow(from, 30.0, Vec3::new(5.0, 0.3, 0.16) * beats);
    }
    let Some(now) = launch.torch.map(vec3) else {
        *last = (tick, None);
        return;
    };
    let at = before.map_or(now, |before| before.lerp(now, fixed.overstep_fraction()));
    if fresh {
        *last = (tick, Some(now));
    }
    let top = at + UP;
    if since < 1.0 {
        // First only a thread of light.
        let grows = since * since;
        fx.beam(top, at, 2.0 + 7.0 * grows, Vec3::new(1.2, 2.0, 3.6) * (0.3 + grows), time);
        fx.glow(at, 60.0 + 60.0 * grows, Vec3::new(1.0, 1.7, 3.2) * grows);
        return;
    }
    let fades = launch.astray.map_or(1.0, |astray| 1.0 - (tick - astray) as f32 / TORCH_FADES as f32).clamp(0.0, 1.0);
    let bursts = 1.0 + 2.2 * (-(since - 1.0) * 5.0).exp();
    let wide = (30.0 + 3.0 * (time * 47.0).sin()) * bursts.sqrt() * (0.25 + 0.75 * fades);
    fx.beam(top, at, wide, Vec3::new(3.0, 5.0, 8.5) * fades * bursts, time);
    fx.beam(top, at, wide * 3.4, Vec3::new(0.5, 1.1, 2.6) * fades * bursts, time * 0.7);
    fx.glow(at + Vec3::Y * 12.0, 260.0 * bursts, Vec3::new(3.4, 3.6, 4.4) * fades);
    fx.glow(at + Vec3::Y * 20.0, 620.0 * bursts, Vec3::new(1.5, 0.62, 0.22) * fades);
    combat.flash(at + Vec3::Y * 60.0, Vec3::new(0.75, 0.85, 1.0), 6.0e9 * fades * bursts, 0.1);
    if !fresh {
        return;
    }
    if burnt.last().is_none_or(|(there, _)| there.distance(now) > 22.0) {
        burnt.push((now, tick));
    }
    let mut dice = Dice(tick.wrapping_mul(97) + 11);
    let born = fx.now;
    for index in 0..2 {
        let away = Vec3::new(dice.spread(1.0), 0.0, dice.spread(1.0)).normalize_or(Vec3::X);
        let hot = index == 0;
        fx.puff(Puff {
            kind: if hot { Kind::Fire } else { Kind::Smoke },
            born,
            life: if hot { dice.range(0.5, 1.0) } else { dice.range(2.2, 3.6) },
            at: at + away * dice.range(8.0, 34.0) + Vec3::Y * 4.0,
            velocity: away * dice.range(20.0, 90.0) + Vec3::Y * dice.range(40.0, 130.0),
            drag: 0.9,
            size: if hot { Vec2::new(14.0, 52.0) } else { Vec2::new(26.0, 110.0) } * bursts.sqrt(),
            color: if hot { Vec3::splat(1.2) } else { Vec3::new(0.16, 0.11, 0.08) },
            hide: if hot { 0.8 } else { 0.55 },
            seed: dice.unit(),
            weight: 0.0,
        });
    }
}

/// What was shot down over the desert goes up once more where it comes down.
fn crash(
    sim: Res<Sim>,
    time: Res<Time>,
    look: Res<Look>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
    mut fell: Local<Vec<bool>>,
) {
    let fixtures = sim.world.fixtures();
    if sim.world.rocket().is_none() {
        return;
    }
    let still = fell.len() == fixtures.len();
    fell.resize(fixtures.len(), false);
    let mut dice = Dice((time.elapsed_secs() * 60.0) as u32 * 31 + 5);
    for (fell, fixture) in fell.iter_mut().zip(fixtures) {
        let flies = matches!(fixture.kind, FixtureKind::Raider | FixtureKind::Spotter);
        let down = flies && !fixture.standing() && !fixture.shut && fixture.position.y < 8;
        if down && !*fell && still {
            let at = vec3(fixture.position).with_y(6.0);
            if look.shown == Style::Art {
                for off in [Vec3::ZERO, Vec3::new(26.0, 8.0, -14.0), Vec3::new(-20.0, 14.0, 18.0)] {
                    fx.explosion(at + off, 38.0, &mut dice);
                }
            } else {
                combat.explode(at, 9.0, Vec3::new(2.8, 1.4, 0.6));
            }
            combat.flash(at + Vec3::Y * 20.0, Vec3::new(1.0, 0.6, 0.28), 4.0e9, 0.8);
        }
        *fell = down;
    }
}

/// The camera stands kilometres away: all of the fire, and the rocket that comes out of it.
fn look_back(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    ascent: Res<Ascent>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let Some(since) = since_outside(&sim.world) else { return };
    let since = since + fixed.overstep_fraction() / TICKS_PER_SECOND as f32;
    let back = 1.0 + 0.012 * since.min(30.0);
    let close = smooth((ascent.wrecked.unwrap_or_default() - GOES_ON) / DRAWS_IN);
    let (at, to) = if ascent.lost.is_some() {
        (Vec3::new(6_200.0, 900.0, 1_500.0) * back, ROCKET + Vec3::new(0.0, 380.0, 420.0))
    } else {
        // It stays with the fire at first, and then goes along with the rocket.
        let with = Vec3::Y * ascent.ship_off().unwrap_or_default().y.max(-900.0);
        let from = Vec3::new(5_300.0, 1_900.0, 2_300.0) * back + with;
        (from, Vec3::new(0.0, 1_500.0, -1_000.0).lerp(Vec3::new(0.0, 1_250.0, -1_650.0), close) + with)
    };
    let force = 0.01 * (-since * 1.4).exp();
    let shake = Quat::from_euler(EulerRot::YXZ, (since * 61.0).sin() * force, (since * 73.0).sin() * force, 0.0);
    let (mut transform, mut projection) = camera.into_inner();
    *transform = Transform::from_translation(at).looking_at(to, Vec3::Y);
    transform.rotation *= shake;
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = (FOV + (CLOSE - FOV) * close).to_radians();
    }
    sky.translation = at;
}

/// How much the engines shake everybody who is near, from 0 to 1.
pub fn shakes(world: &World) -> f32 {
    let Some(now) = Moment::of(world, 0.0) else { return 0.0 };
    let engines = now.engines();
    match now.since(now.launch.lifted) {
        // The further it stands from them the less.
        None => {
            let away = vec3(world.mechs[PLAYER].position).length();
            0.5 * engines * (1.0 - away / 1_500.0).max(0.15)
        }
        // Hard as it leaves the ground and where the air is thickest for how fast it goes, and hardly in the end.
        Some(up) => {
            let height = now.height();
            let thick = smooth((height - 1.0) / 4.0) * (1.0 - smooth((height - 8.0) / 14.0));
            engines * (0.16 + 0.42 * (-up / 5.0).exp() + 0.1 * thick)
        }
    }
}

fn tell(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    mut flight: ResMut<Flight>,
    mut ascent: ResMut<Ascent>,
    mut descent: ResMut<Descent>,
) {
    let world = &sim.world;
    let Some(now) = Moment::of(world, fixed.overstep_fraction()) else {
        if !flight.went.is_empty() || ascent.height != 0.0 {
            flight.went.clear();
            (*ascent, descent.blast) = (Ascent::default(), None);
        }
        return;
    };
    let flight = &mut *flight;
    if world.tick < flight.last_tick {
        flight.went.clear();
    }
    flight.last_tick = world.tick;
    // What was gone before anybody looked has been gone for long.
    let looked = !flight.went.is_empty();
    flight.went.resize(world.sections().len(), None);
    for (went, (_, _, whole)) in flight.went.iter_mut().zip(world.standing_sections()) {
        *went = if whole { None } else { went.or(Some(if looked { now.tick } else { now.tick.saturating_sub(36_000) })) };
    }
    let mission = world.mission.as_ref().expect("a launch is one");
    let won = mission.outcome == Some(Outcome::Won);
    let wrecked = now.since(won.then_some(mission.ended));
    let lost = now.since((mission.outcome == Some(Outcome::Lost) && now.launch.hull == 0).then_some(mission.ended));
    let engines = if lost.is_some() { 0.0 } else { now.engines() };
    let upper = wrecked.map_or(0.0, |seconds| smooth((seconds - GOES_ON) / 1.5));
    *ascent = Ascent {
        height: now.height(),
        engines,
        upper,
        lit: now.since(now.launch.ignited),
        lifted: now.since(now.launch.lifted),
        gone: flight.went.iter().map(|went| now.since(*went)).collect(),
        ship: now.ship(),
        wrecked,
        lost,
    };
    let middle = if lost.is_some() { ROCKET } else { ship_middle(world) + ascent.ship_off().unwrap_or_default() };
    descent.blast =
        wrecked.or(lost).map(|seconds| fireball::Blast { middle, seconds, front: (seconds - FRONT.0).max(0.0) * FRONT.1 });
}

/// The middle of the ship in its way.
fn ship_middle(world: &World) -> Vec3 {
    let ship: Vec<Vec3Fp> = world.sections().iter().rev().take(3).map(|section| section.at).collect();
    ship.iter().map(|at| vec3(*at)).sum::<Vec3>() / ship.len().max(1) as f32
}

/// What the engines throw up from the ground, round whoever is near.
fn smoulder(
    time: Res<Time>,
    look: Res<Look>,
    ascent: Res<Ascent>,
    mut flight: ResMut<Flight>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
) {
    /// Seconds from one handful of it to the next, and how high the rocket is when there is no more of it.
    const EVERY: f32 = 0.05;
    const UNTIL: f32 = 0.35;
    let Some(lit) = ascent.lit.filter(|_| look.shown == Style::Art && ascent.height < UNTIL) else { return };
    let now = time.elapsed_secs();
    if flight.next > now {
        return;
    }
    flight.next = now + EVERY;
    let dice = &mut flight.dice;
    let strong = ascent.engines * (1.0 - ascent.height / UNTIL);
    let down = Vec3::NEG_Y * ascent.height * 1_000.0;
    combat.flash(Vec3::Y * 40.0 + down, Vec3::new(1.0, 0.55, 0.22), 2.2e10 * strong, 0.12);
    for side in [-1.0, 1.0] {
        // Sand and sparks race along the ground ahead of the clouds.
        let at = Vec3::new(dice.spread(60.0), 4.0, side * dice.range(230.0, 330.0)) + down;
        let velocity = Vec3::new(dice.spread(70.0), dice.range(6.0, 30.0), side * dice.range(90.0, 220.0)) * strong.max(0.2);
        let hot = lit < 6.0 || dice.unit() < 0.4;
        let born = fx.now;
        fx.puff(Puff {
            kind: if hot { Kind::Fire } else { Kind::Smoke },
            born,
            life: dice.range(0.7, 1.6),
            at,
            velocity,
            drag: 0.6,
            size: Vec2::new(dice.range(8.0, 16.0), dice.range(34.0, 62.0)),
            color: if hot { Vec3::splat(1.1) } else { Vec3::new(0.2, 0.13, 0.09) },
            hide: 0.7 * strong,
            seed: dice.unit(),
            weight: 0.0,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::{Bot, Input, MissionKind, Pilot};

    #[test]
    fn nothing_hides_it_when_it_leaves() {
        let mut world = World::for_mission(MissionKind::Liftoff, default(), default(), default());
        world.step(&[Input::default(); 2]);
        for degrees in (0..360).step_by(5) {
            let out = Quat::from_rotation_y((degrees as f32).to_radians()) * Vec3::NEG_Z;
            let far = far_off(&world, out);
            let sees = world.sees_the_pad(Vec3Fp::ints(far.x as i32, far.y as i32, far.z as i32));
            assert!(sees, "nothing is clear at {degrees} degrees: {far}");
        }
    }

    /// Wherever they caught it, they come down on its deck and not in a booster, and the picture shows it.
    #[test]
    fn nothing_hides_whoever_lands_on_it() {
        for degrees in (0..360).step_by(15) {
            let mut world = World::for_mission(MissionKind::Liftoff, default(), default(), default());
            world.tuning.siege_time = mech_sim::fp_int(1);
            world.tuning.raid_time = mech_sim::fp_int(1);
            while world.rocket().unwrap().lifted.is_none() {
                world.step(&[Input::default(); 2]);
            }
            let out = Quat::from_rotation_y((degrees as f32).to_radians()) * Vec3::NEG_Z * 190.0;
            world.mechs[PLAYER].position = Vec3Fp::ints(out.x as i32, 215, out.z as i32);
            while !world.arrives(PLAYER) {
                world.step(&[Input::default(); 2]);
            }
            let lands = world.arrivals().iter().find(|arrival| arrival.unit == PLAYER).unwrap().clone();
            let at = vec3(lands.place(lands.takes.into()));
            let (out, beside) = beside_whoever_lands(at);
            let (eye, to) = (from_the_edge(150.0, 0.0, out, beside), at + Vec3::Y * 10.0);
            for step in 0..=100 {
                let point = eye.lerp(to, step as f32 / 100.0);
                let inside = |solid: &mech_sim::Solid| {
                    let (min, max) = (vec3(solid.min), vec3(solid.max));
                    point.cmpgt(min).all() && point.cmplt(max).all()
                };
                assert!(!world.solids().any(inside), "{degrees} degrees: {point} is in something, from {eye} to {to}");
            }
        }
    }

    /// What the picture shows follows the simulation through a whole flight, and never jumps on the way.
    #[test]
    fn it_goes_up_without_a_jump_and_the_ship_is_there_in_time() {
        // One that takes its time. Whoever is on it as it lifts off is done lower down.
        let mut world = World::for_mission(MissionKind::Liftoff, default(), default(), default());
        let (mut pilot, mut rival) = (Pilot::new(4), Bot::new(54, 0x8000));
        let (mut height, mut ship, mut steps) = (0.0_f32, None::<f32>, 0);
        while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 300 {
            let inputs = [pilot.think(&world), rival.think(&world, 1)];
            world.step(&inputs);
            let now = Moment::of(&world, 0.0).unwrap();
            assert!(now.height() > height - 1e-5 && now.height() - height < 0.12, "from {height} to {} km", now.height());
            height = now.height();
            if let (Some(before), Some(after)) = (ship, now.ship()) {
                assert!(after <= before + 0.01 && before - after < 40.0, "from {before} to {after} m");
            }
            ship = now.ship();
            if now.since(now.launch.floats).is_some_and(|seconds| seconds > ARRIVES) {
                assert_eq!((ship, now.engines()), (Some(0.0), 0.0));
                steps += 1;
            }
        }
        assert!(steps > 60 && height > 50.0, "it got to {height} km");
    }
}
