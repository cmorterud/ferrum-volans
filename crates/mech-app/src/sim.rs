//! Runs the simulation, and works out where things are between its ticks.

use crate::design::Designs;
use crate::{Options, controls::Controls};
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::prelude::*;
use mech_art::places::tether::Surging;
use mech_sim::{Blow, Bot, Current, Input, Loadout, Mech, Place, Surge, TICKS_PER_SECOND, Tuning, World as SimWorld};
use std::f32::consts::TAU;
use std::time::Duration;

/// Which mech the person at the screen drives. Bots have the ones after it.
pub const PLAYER: usize = 0;
/// How many mechs are drawn at most: the player's and the bot's. In free roam the second isn't there.
pub const CREW: usize = 2;

/// What kind of match it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fight {
    /// Against one bot.
    #[default]
    Duel,
    /// Nobody but the player, who can't be hurt.
    Roam,
}

impl Fight {
    pub const ALL: [Self; 2] = [Self::Duel, Self::Roam];

    /// What it is called in the file with the settings.
    pub fn name(self) -> &'static str {
        match self {
            Self::Duel => "duel",
            Self::Roam => "roam",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|fight| fight.name() == name)
    }

    /// How many mechs are in it, the player's included.
    pub fn crew(self) -> usize {
        match self {
            Self::Duel => 2,
            Self::Roam => 1,
        }
    }
}

#[derive(Resource)]
pub struct Sim {
    pub world: SimWorld,
    fight: Fight,
    /// The mechs one tick earlier, to draw between.
    before: Vec<Mech>,
    /// Who drives every mech but the player's, in order.
    bots: Vec<Bot>,
}

impl Sim {
    /// The player's mech is made of the first loadout, and bots drive the others. There may be more
    /// loadouts than the fight has mechs. What draws the
    /// arena looks at [`Sim::place`] and follows.
    pub fn new(place: Place, fight: Fight, tuning: Tuning, loadouts: &[Loadout]) -> Self {
        let world = SimWorld::with_loadouts(place.arena(), tuning, &loadouts[..fight.crew()]);
        let bots = (1..world.mechs.len()).map(|index| Bot::new(index as u32, world.mechs[index].aim_yaw)).collect();
        Self { before: world.mechs.clone(), world, fight, bots }
    }

    pub fn player(&self) -> &Mech {
        &self.world.mechs[PLAYER]
    }

    pub fn place(&self) -> Place {
        self.world.arena.place
    }

    /// Back to the start, with the tuning as it stands.
    pub fn restart(&mut self) {
        let loadouts: Vec<Loadout> = self.world.mechs.iter().map(|mech| mech.loadout).collect();
        *self = Self::new(self.place(), self.fight, self.world.tuning, &loadouts);
    }

    pub fn fight(&self) -> Fight {
        self.fight
    }

    /// How hard a vent blows, from 0 to 1, for what is seen and felt of it.
    pub fn force(&self, vent: usize) -> f32 {
        // For a frame after going somewhere else, the steam of the last place is still being drawn.
        let Some(vent) = self.world.arena.vents.get(vent) else { return 0.0 };
        match vent.blow(self.world.tick) {
            Blow::Quiet => 0.0,
            Blow::Rumbles(part) => 0.04 + 0.16 * part.to_num::<f32>(),
            Blow::Erupts(_) => 1.0,
        }
    }

    /// What the surge does, `part` of a tick after the last one, for what is seen and heard of it.
    pub fn surge(&self, part: f32) -> Surging {
        let Some(surge) = self.world.arena.surge else { return Surging::default() };
        match surge.current(self.world.tick) {
            Current::Quiet => Surging::default(),
            Current::Gathers(share) => Surging { gathers: share.to_num(), runs: None },
            Current::Runs(radius) => {
                Surging { gathers: 0.0, runs: Some(radius.to_num::<f32>() + part * Surge::PACE as f32) }
            }
        }
    }

    /// Whether there is nobody but the player: free roam.
    pub fn alone(&self) -> bool {
        self.fight == Fight::Roam
    }

    /// Starts over with these loadouts, unless the mechs have them already. Says whether it did.
    pub fn refit(&mut self, loadouts: &[Loadout]) -> bool {
        let changed = self.world.mechs.iter().zip(loadouts).any(|(mech, loadout)| mech.loadout != *loadout);
        if changed {
            *self = Self::new(self.place(), self.fight, self.world.tuning, loadouts);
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
    let most = Duration::from_millis(100);
    let scripted = options.scripted();
    let designs = if scripted { Designs::named(&options.designs) } else { Designs::at_start(&options.designs) };
    app.insert_resource(Sim::new(options.arena, options.fight, Tuning::default(), &designs.loadouts()))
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
    if sim.alone() {
        // Only fuel tanks can hurt anybody in free roam, and nothing there should end it.
        let full = sim.world.tuning_of(PLAYER).armor_max;
        let mech = &mut sim.world.mechs[PLAYER];
        (mech.armor, mech.impact, mech.part_damage) = (full, default(), default());
    }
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
    fn free_roam_has_nobody_else_and_stays_that_way() {
        let mut sim = Sim::new(Place::Shipfall, Fight::Roam, default(), &[Loadout::default()]);
        assert!(sim.alone());
        sim.restart();
        assert!(sim.alone() && sim.place() == Place::Shipfall);
        let kestrel = crate::design::Design::find("kestrel").unwrap().loadout;
        assert!(!sim.refit(&[Loadout::default(), kestrel]), "the mech nobody drives doesn't count");
        assert!(sim.refit(&[kestrel, kestrel]) && sim.alone());
        assert_eq!(sim.player().loadout, kestrel);
    }

    #[test]
    fn a_vent_of_the_last_place_blows_no_more() {
        assert_eq!(Sim::new(Place::Colony, Fight::Roam, default(), &[Loadout::default()]).force(0), 0.0);
    }

    #[test]
    fn nothing_ends_free_roam() {
        let mut app = App::new();
        app.insert_resource(Sim::new(default(), Fight::Roam, default(), &[Loadout::default()]))
            .init_resource::<Controls>()
            .add_message::<Happened>()
            .add_systems(Update, step);
        app.world_mut().resource_mut::<Sim>().world.mechs[PLAYER].armor = mech_sim::Fp::ONE;
        app.update();
        let sim = app.world().resource::<Sim>();
        assert_eq!(sim.player().armor, sim.world.tuning_of(PLAYER).armor_max);
    }
}
