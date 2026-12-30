//! Which shots a player has to heed. In a large battle the air is full of fire, and most of it is for somebody else:
//! what is going to hit the player is drawn brighter, and the rest of the enemy's dimmer.

use crate::Draw;
use crate::sim::{PLAYER, Sim, Team};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// Next to how a shot looks in a duel.
const HITS: f32 = 1.6;
const MISSES: f32 = 0.5;
/// Seconds that a shot takes to go from one to the other, when somebody turns into its way or out of it.
const TURNS: f32 = 0.12;
/// Seconds that a shot which is gone is remembered for, since its trail is still there.
const LASTS: f32 = 1.5;

#[derive(Resource, Default)]
pub struct Heed {
    /// By the shot's number: how bright, and seconds since it was last seen.
    shots: HashMap<u32, (f32, f32)>,
}

impl Heed {
    /// How bright this shot and its trail are, where 1 is as in a duel.
    pub fn of(&self, shot: u32) -> f32 {
        self.shots.get(&shot).map_or(1.0, |(bright, _)| *bright)
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Heed>().add_systems(Update, look.before(Draw::Effects));
}

fn look(sim: Res<Sim>, time: Res<Time>, mut heed: ResMut<Heed>) {
    // Only where the player is spared some of the fire can the rest be told apart from it.
    if sim.world.depth(PLAYER).is_none() || !sim.player().alive() {
        if !heed.shots.is_empty() {
            heed.shots.clear();
        }
        return;
    }
    let seconds = time.delta_secs();
    heed.shots.retain(|_, (_, unseen)| {
        *unseen += seconds;
        *unseen < LASTS
    });
    for shot in sim.world.projectiles.iter().filter(|shot| sim.team(shot.owner.into()) == Team::Foe) {
        let wants = if sim.world.on_course(shot, PLAYER).is_some() { HITS } else { MISSES };
        let (bright, unseen) = heed.shots.entry(shot.id).or_insert((wants, 0.0));
        let most = (HITS - MISSES) * seconds / TURNS;
        *bright += (wants - *bright).clamp(-most, most);
        *unseen = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::Input;

    /// One fight, and how bright its shots are at each of these moments, as if each was the first.
    fn at(fight: Fight, moments: impl Iterator<Item = u32>, mut each: impl FnMut(&App, Vec<(u32, bool, Team)>)) {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, look);
        app.insert_resource(Sim::new(default(), fight, default(), &[default(); 2]));
        for moment in moments {
            let mut sim = app.world_mut().resource_mut::<Sim>();
            let sim = &mut *sim;
            while sim.world.tick < moment {
                let mut inputs = vec![Input::default()];
                let world = &sim.world;
                inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(world, index + 1)));
                sim.world.step(&inputs);
            }
            let shots = sim.world.projectiles.iter();
            let shots = shots.map(|shot| (shot.id, sim.world.on_course(shot, PLAYER).is_some(), sim.team(shot.owner.into())));
            let shots = shots.collect();
            app.insert_resource(Heed::default());
            app.update();
            each(&app, shots);
        }
    }

    #[test]
    fn what_will_hit_is_bright_and_what_is_for_others_is_dim() {
        let mut seen = [0; 3];
        // Often, because few shots in a battle are for the player.
        at(Fight::BATTLE, (300..3_600).step_by(5), |app, shots| {
            if !app.world().resource::<Sim>().player().alive() {
                return;
            }
            for (id, hits, team) in shots {
                let bright = app.world().resource::<Heed>().of(id);
                let (which, wants) = match (team, hits) {
                    (Team::Foe, true) => (0, HITS),
                    (Team::Foe, false) => (1, MISSES),
                    _ => (2, 1.0),
                };
                assert_eq!(bright, wants, "{team:?}, {hits}");
                seen[which] += 1;
            }
        });
        assert!(seen.iter().all(|count| *count > 3), "{seen:?}");
    }

    #[test]
    fn a_duel_looks_as_it_always_did() {
        let mut seen = 0;
        // Often, because a bot that has drawn its blade doesn't shoot.
        at(Fight::Duel, (200..1_800).step_by(2), |app, shots| {
            seen += shots.len();
            assert!(shots.iter().all(|(id, ..)| app.world().resource::<Heed>().of(*id) == 1.0));
        });
        assert!(seen > 5, "{seen}");
    }
}
