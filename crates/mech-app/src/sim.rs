//! Runs the simulation, and works out where things are between its ticks.

use crate::design::Designs;
use crate::{Options, controls::Controls};
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::prelude::*;
use mech_sim::{Blow, Bot, Input, Loadout, Mech, Place, TICKS_PER_SECOND, Tuning, World as SimWorld};
use std::f32::consts::TAU;
use std::time::Duration;

/// Which mech the person at the screen drives. Bots have the ones after it.
pub const PLAYER: usize = 0;

#[derive(Resource)]
pub struct Sim {
    pub world: SimWorld,
    /// The mechs one tick earlier, to draw between.
    before: Vec<Mech>,
    /// Who drives every mech but the player's, in order.
    bots: Vec<Bot>,
}

impl Sim {
    /// The player's mech is made of the first loadout, and bots drive the others.
    pub fn new(place: Place, tuning: Tuning, loadouts: &[Loadout]) -> Self {
        let world = SimWorld::with_loadouts(place.arena(), tuning, loadouts);
        let bots = (1..world.mechs.len()).map(|index| Bot::new(index as u32, world.mechs[index].aim_yaw)).collect();
        Self { before: world.mechs.clone(), world, bots }
    }

    pub fn player(&self) -> &Mech {
        &self.world.mechs[PLAYER]
    }

    pub fn place(&self) -> Place {
        self.world.arena.place
    }

    /// Back to the start, with the tuning as it stands.
    pub fn restart(&mut self) {
        self.go_to(self.place());
    }

    /// Starts a new fight in this place. What draws the arena looks at [`Sim::place`] and follows.
    pub fn go_to(&mut self, place: Place) {
        let loadouts: Vec<Loadout> = self.world.mechs.iter().map(|mech| mech.loadout).collect();
        *self = Self::new(place, self.world.tuning, &loadouts);
    }

    /// How hard a vent blows, from 0 to 1, for what is seen and felt of it.
    pub fn force(&self, vent: usize) -> f32 {
        // The last place's steam is still there for a frame after the fight has gone elsewhere.
        let Some(vent) = self.world.arena.vents.get(vent) else { return 0.0 };
        match vent.blow(self.world.tick) {
            Blow::Quiet => 0.0,
            Blow::Rumbles(part) => 0.04 + 0.16 * part.to_num::<f32>(),
            Blow::Erupts(_) => 1.0,
        }
    }

    /// Starts over with these loadouts, unless the mechs have them already. Says whether it did.
    pub fn refit(&mut self, loadouts: &[Loadout]) -> bool {
        let changed = self.world.mechs.iter().zip(loadouts).any(|(mech, loadout)| mech.loadout != *loadout);
        if changed {
            *self = Self::new(self.place(), self.world.tuning, loadouts);
        }
        changed
    }
}

/// Something the simulation did, passed on for effects.
#[derive(Message, Clone, Copy)]
pub struct Happened(pub mech_sim::Event);

/// Every mech as this frame shows it, in the simulation's order.
#[derive(Resource, Default)]
pub struct Shown(pub Vec<ShownMech>);

impl Shown {
    pub fn player(&self) -> &ShownMech {
        &self.0[PLAYER]
    }
}

#[derive(Clone, Copy, Default)]
pub struct ShownMech {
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
    let scripted = options.scripted();
    let designs = if scripted { Designs::named(&options.designs) } else { Designs::at_start(&options.designs) };
    app.insert_resource(Sim::new(options.arena, Tuning::default(), &designs.loadouts()))
        .insert_resource(designs)
        .init_resource::<Shown>()
        .add_message::<Happened>()
        .insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
        .insert_resource(Time::<Virtual>::from_max_delta(most))
        .add_systems(FixedUpdate, step)
        .add_systems(RunFixedMainLoop, show.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop));
}

pub fn step(mut sim: ResMut<Sim>, mut controls: ResMut<Controls>, mut happened: MessageWriter<Happened>) {
    let sim = &mut *sim;
    sim.before.clone_from(&sim.world.mechs);
    let mut inputs: Vec<Input> = vec![controls.take(&sim.world)];
    inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1)));
    sim.world.step(&inputs);
    happened.write_batch(sim.world.events.iter().copied().map(Happened));
}

fn show(sim: Res<Sim>, fixed: Res<Time<Fixed>>, mut shown: ResMut<Shown>) {
    let part = fixed.overstep_fraction();
    shown.0.clear();
    shown.0.extend(sim.before.iter().zip(&sim.world.mechs).map(|(from, to)| {
        // The short way round.
        let turned = f32::from(to.body_yaw.wrapping_sub(from.body_yaw) as i16);
        let (was, is) = (vec3(from.position), vec3(to.position));
        // One that was put back at its start didn't fly there.
        let put = was.distance(is) > 60.0;
        ShownMech {
            position: if put { is } else { was.lerp(is, part) },
            velocity: vec3(from.velocity).lerp(vec3(to.velocity), part),
            body_yaw: (f32::from(from.body_yaw) + turned * part) / 65_536.0 * TAU,
        }
    }));
}

pub fn vec3(v: mech_sim::Vec3Fp) -> Vec3 {
    Vec3::new(v.x.to_num(), v.y.to_num(), v.z.to_num())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn going_elsewhere_keeps_the_mechs_and_leaves_the_vents_behind() {
        let loadouts = [Loadout::default(); 2];
        let mut sim = Sim::new(Place::Shipfall, Tuning::default(), &loadouts);
        let vents = sim.world.arena.vents.len();
        assert!(vents > 0);
        sim.go_to(Place::Colony);
        assert_eq!((sim.place(), sim.world.tick, sim.world.mechs.len()), (Place::Colony, 0, 2));
        // The wreck's steam still asks for one more frame.
        assert!((0..vents).all(|vent| sim.force(vent) == 0.0));
    }
}
