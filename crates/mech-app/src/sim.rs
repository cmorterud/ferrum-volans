//! Runs the simulation, and works out where things are between its ticks.

use crate::{Options, controls::Controls};
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::prelude::*;
use mech_sim::{Arena, Input, Mech, TICKS_PER_SECOND, Tuning, World as SimWorld};
use std::f32::consts::TAU;
use std::time::Duration;

/// Which mech the person at the screen drives.
pub const PLAYER: usize = 0;

#[derive(Resource)]
pub struct Sim {
    pub world: SimWorld,
    /// The mechs one tick earlier, to draw between.
    before: Vec<Mech>,
}

impl Sim {
    pub fn new(tuning: Tuning) -> Self {
        let world = SimWorld::new(Arena::colony(), tuning, 1);
        Self { before: world.mechs.clone(), world }
    }

    pub fn player(&self) -> &Mech {
        &self.world.mechs[PLAYER]
    }

    /// Back to the start, with the tuning as it stands.
    pub fn restart(&mut self) {
        *self = Self::new(self.world.tuning);
    }
}

/// Something the simulation did, passed on for effects.
#[derive(Message, Clone, Copy)]
pub struct Happened(pub mech_sim::Event);

/// The player's mech as this frame shows it.
#[derive(Resource, Default)]
pub struct Shown {
    pub position: Vec3,
    pub velocity: Vec3,
    pub body_yaw: f32,
}

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    // A long frame is caught up on, but not so far that catching up makes the next one long too.
    // Pictures take one tick a frame, however long the frame took, so that they repeat.
    let most =
        if options.shots.is_some() { Duration::from_secs(1) / TICKS_PER_SECOND as u32 } else { Duration::from_millis(100) };
    app.insert_resource(Sim::new(Tuning::default()))
        .init_resource::<Shown>()
        .add_message::<Happened>()
        .insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
        .insert_resource(Time::<Virtual>::from_max_delta(most))
        .add_systems(FixedUpdate, step)
        .add_systems(RunFixedMainLoop, show.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop));
}

fn step(mut sim: ResMut<Sim>, mut controls: ResMut<Controls>, mut happened: MessageWriter<Happened>) {
    let sim = &mut *sim;
    sim.before.clone_from(&sim.world.mechs);
    let mut inputs = vec![Input::default(); sim.world.mechs.len()];
    inputs[PLAYER] = controls.take(sim.world.tick);
    sim.world.step(&inputs);
    happened.write_batch(sim.world.events.iter().copied().map(Happened));
}

fn show(sim: Res<Sim>, fixed: Res<Time<Fixed>>, mut shown: ResMut<Shown>) {
    let part = fixed.overstep_fraction();
    let (from, to) = (&sim.before[PLAYER], sim.player());
    shown.position = vec3(from.position).lerp(vec3(to.position), part);
    shown.velocity = vec3(from.velocity).lerp(vec3(to.velocity), part);
    // The short way round.
    let turned = f32::from(to.body_yaw.wrapping_sub(from.body_yaw) as i16);
    shown.body_yaw = (f32::from(from.body_yaw) + turned * part) / 65_536.0 * TAU;
}

pub fn vec3(v: mech_sim::Vec3Fp) -> Vec3 {
    Vec3::new(v.x.to_num(), v.y.to_num(), v.z.to_num())
}
