//! A rocket on its way up, as it is drawn: tells the art how high it is, what burns and what it has thrown off, sets
//! off the blasts at its foot, and takes away what stays behind on the ground.

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::combat::Combat;
use crate::look::{Look, Style};
use crate::menu;
use crate::scene::Sky;
use crate::sim::{PLAYER, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    places::{fireball, gravamen::Descent, spaceport::Ascent},
};
use mech_sim::{Launch, Outcome, TICKS_PER_SECOND, Vec3Fp, World};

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
const CUTS: f32 = 2.2;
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
        .add_systems(Update, smoulder.in_set(Draw::Effects))
        .add_systems(Update, look_back.in_set(Draw::Camera).run_if(not(menu::on_stage)));
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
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
        let at = |tick: u32| self.launch.height(tick).to_num::<f32>();
        // Its first metres are less than what the simulation's numbers can tell apart.
        if let Some(seconds) = self.since(self.launch.lifted).filter(|seconds| *seconds < 12.0) {
            return seconds.powi(3) / 2_500.0;
        }
        at(self.tick) + (at(self.tick + 1) - at(self.tick)) * self.part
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
    use mech_sim::{Bot, MissionKind, Pilot};

    /// What the picture shows follows the simulation through a whole flight, and never jumps on the way.
    #[test]
    fn it_goes_up_without_a_jump_and_the_ship_is_there_in_time() {
        let mut world = World::for_mission(MissionKind::Liftoff, default(), default(), default());
        let (mut pilot, mut rival) = (Pilot::new(1), Bot::new(51, 0x8000));
        let (mut height, mut ship, mut steps) = (0.0_f32, None::<f32>, 0);
        while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 300 {
            let inputs = [pilot.think(&world), rival.think(&world, 1)];
            world.step(&inputs);
            let now = Moment::of(&world, 0.0).unwrap();
            assert!(now.height() >= height && now.height() - height < 0.12, "from {height} to {} km", now.height());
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
