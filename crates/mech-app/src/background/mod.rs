//! Life far from the fight: when each part of it begins and ends, and where all of it is. What there is of it is
//! data, a few [`Scene`]s: for each arena in a file here, and for each mission as `background` in its own `Show`.
//! `mech-art/src/background` has the ships, trucks and mechs to pick from, and draws them.
//!
//! Three rules, which the tests here hold everybody to as far as a test can. None of it hurts, can be locked on to or
//! sets off a warning, so it must not look as if it did: it stays out of where people fight. Everything at once has to
//! be cheap. And what a mission has must change as its goals go by.

pub mod colony;
pub mod drift;
pub mod drum;
pub mod glacier;
pub mod headlong;
pub mod refinery;
pub mod shipfall;
pub mod tether;

use crate::Draw;
use crate::art::Root;
use crate::mission;
use crate::sim::{Fight, Sim};
use crate::view_tuning::ViewTuning;
use bevy::prelude::*;
use mech_art::background::{self, Background, BackgroundMaterial, Group, Now};
use mech_sim::{Outcome, Place, TICKS_PER_SECOND};

/// While something goes on.
#[derive(Clone, Copy)]
#[allow(dead_code, reason = "missions take what they need of these")]
pub enum When {
    Always,
    /// Once this many goals are behind the player, and from then on.
    From(usize),
    /// Until this many are.
    Until(usize),
    /// From the first number of goals until the second.
    Between(usize, usize),
    /// Once the mission is won.
    Won,
    /// Whatever else. It is asked in every frame.
    If(fn(&Sim) -> bool),
}

impl When {
    fn holds(self, sim: &Sim) -> bool {
        let goal = sim.world.mission.as_ref().map_or(0, |mission| mission.goal);
        match self {
            Self::Always => true,
            Self::From(first) => goal >= first,
            Self::Until(end) => goal < end,
            Self::Between(first, end) => (first..end).contains(&goal),
            Self::Won => sim.world.mission.as_ref().is_some_and(|mission| mission.outcome == Some(Outcome::Won)),
            Self::If(holds) => holds(sim),
        }
    }
}

/// How a scene is moved and how much of a war there is in it, for what changes all the time.
#[derive(Clone, Copy)]
pub struct Drive {
    pub at: Transform,
    /// From 0 to 1.
    pub full: f32,
}

impl Default for Drive {
    fn default() -> Self {
        Self { at: Transform::IDENTITY, full: 1.0 }
    }
}

/// Something that goes on in the background, and when it does.
pub struct Scene {
    pub when: When,
    pub group: Group,
    /// For a place that moves, or a front that comes closer. It is told how far the next tick has come, from 0 to 1.
    pub drive: Option<fn(&Sim, f32) -> Drive>,
    /// It goes by where somebody could get to, though nobody has a reason to.
    #[cfg_attr(not(test), allow(dead_code, reason = "the tests ask"))]
    pub nearby: bool,
}

impl Scene {
    pub fn new(when: When, group: Group) -> Self {
        Self { when, group, drive: None, nearby: false }
    }

    #[allow(dead_code, reason = "for missions in places that move")]
    pub fn driven(self, drive: fn(&Sim, f32) -> Drive) -> Self {
        Self { drive: Some(drive), ..self }
    }

    /// For places far larger than the fight in them. The tests don't look at it then, so whoever says this has to.
    pub fn nearby(self) -> Self {
        Self { nearby: true, ..self }
    }
}

/// All that goes on around a fight.
fn scenes(place: Place, fight: Fight) -> Vec<Scene> {
    match (fight, place) {
        (Fight::Mission(kind), _) => mission::background(kind),
        (_, Place::Colony) => colony::scenes(),
        (_, Place::Drum) => drum::scenes(),
        (_, Place::Tether) => tether::scenes(),
        (_, Place::Refinery) => refinery::scenes(),
        (_, Place::Shipfall) => shipfall::scenes(),
        (_, Place::Glacier) => glacier::scenes(),
        (_, Place::Drift) => drift::scenes(),
        (_, Place::Headlong) => headlong::scenes(),
        _ => Vec::new(),
    }
}

/// The light from all round there, for the side of things that no sun reaches.
fn fill(place: Place) -> Vec3 {
    match place {
        // By day.
        Place::Drum | Place::Bulkhead => Vec3::new(0.5, 0.5, 0.46),
        Place::Spaceport => Vec3::new(0.42, 0.42, 0.45),
        Place::Refinery | Place::Cape | Place::Outskirts | Place::Tether | Place::Moorings => Vec3::new(0.2, 0.19, 0.24),
        Place::Headlong => Vec3::new(0.13, 0.17, 0.25),
        _ => Vec3::new(0.09, 0.11, 0.16),
    }
}

/// The game may be this many ticks old before anything of it is seen.
const FIRST: u32 = 30;

/// When each scene began and ended, in ticks.
#[derive(Resource, Default)]
pub struct Running {
    scenes: Vec<Scene>,
    spans: Vec<Span>,
    last_tick: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Span {
    begins: Option<u32>,
    ends: Option<u32>,
}

impl Span {
    /// Goes on to this tick, in which it goes on or doesn't.
    fn follow(&mut self, tick: u32, holds: bool) {
        // Back to an earlier moment, when a mission goes on from its last goal: what came later hasn't happened.
        self.begins = self.begins.filter(|begins| *begins <= tick);
        self.ends = self.ends.filter(|ends| *ends <= tick && self.begins.is_some());
        let over = self.begins.is_none() || self.ends.is_some();
        if holds && over {
            // What goes on in the first moment went on before, too.
            *self = Self { begins: Some(if tick <= FIRST { 0 } else { tick }), ends: None };
        } else if !holds && !over {
            self.ends = Some(tick);
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Running>().add_systems(Update, tell.after(Draw::Art).before(Draw::Effects));
}

/// Puts up what goes on around this fight, along with the place itself.
pub fn dress(
    mut commands: Commands,
    root: Res<Root>,
    sim: Res<Sim>,
    mut running: ResMut<Running>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<BackgroundMaterial>>,
) {
    let scenes = scenes(sim.place(), sim.fight());
    if !scenes.is_empty() {
        let groups: Vec<Group> = scenes.iter().map(|scene| scene.group.clone()).collect();
        background::raise(&mut commands, root.0, &mut meshes, &mut materials, &groups, fill(sim.place()));
    }
    *running = Running { spans: vec![default(); scenes.len()], scenes, last_tick: 0 };
}

/// Says in every frame what goes on.
fn tell(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    view: Res<ViewTuning>,
    mut running: ResMut<Running>,
    all: Query<&Background>,
    mut shown: Query<&mut Visibility, With<MeshMaterial3d<BackgroundMaterial>>>,
    mut materials: ResMut<Assets<BackgroundMaterial>>,
) {
    let Running { scenes, spans, last_tick } = &mut *running;
    if scenes.is_empty() {
        return;
    }
    let (tick, part) = (sim.world.tick, fixed.overstep_fraction());
    if tick < *last_tick && tick <= FIRST {
        // From the beginning.
        spans.fill(default());
    }
    *last_tick = tick;
    let seconds = |tick: u32| tick as f32 / TICKS_PER_SECOND as f32;
    let now: Vec<Now> = scenes
        .iter()
        .zip(spans)
        .map(|(scene, span)| {
            span.follow(tick, scene.when.holds(&sim));
            let Drive { at, full } = scene.drive.map_or_else(default, |drive| drive(&sim, part));
            Now { begins: span.begins.map(seconds), ends: span.ends.map(seconds), at, full }
        })
        .collect();
    for mut shown in &mut shown {
        shown.set_if_neq(if view.background > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
    for background in &all {
        background.tell(&mut materials, seconds(tick) + part / TICKS_PER_SECOND as f32, &now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::vec3;
    use mech_sim::MissionKind;

    /// Everywhere that there can be a fight.
    fn fights() -> impl Iterator<Item = (Place, Fight)> {
        let places = Place::ALL.into_iter().map(|place| (place, Fight::Duel));
        places.chain(MissionKind::ALL.into_iter().map(|kind| (kind.place(), Fight::Mission(kind))))
    }

    /// Whatever is among those who fight looks like something to shoot or to dodge. A scene that is moved has its places
    /// where it is before that, so whoever moves one has to look.
    #[test]
    fn nothing_of_it_is_where_people_fight() {
        for (place, fight) in fights() {
            let sim = Sim::new(place, fight, default(), &[default(); 2]);
            let arena = &sim.world.arena;
            let (half, high) = (arena.half.to_num::<f32>() + 20.0, arena.ceiling.to_num::<f32>() + 20.0);
            // Nobody has anything to do beside the way over the sea to this one.
            let wide = if place == Place::Cape { 1_320.0 } else { half };
            // Where nobody can stand on it, whatever is behind a building or in a street far off may be there.
            let starts: Vec<Vec3> = arena.spawns.iter().map(|(at, _)| vec3(*at)).collect();
            for (index, scene) in
                scenes(place, fight).iter().enumerate().filter(|(_, scene)| scene.drive.is_none() && !scene.nearby)
            {
                for at in background::reaches(&scene.group) {
                    let inside = at.x.abs() < wide && at.z.abs() < half && at.y > -5.0 && at.y < high;
                    assert!(!inside, "scene {index} of {} in the {} comes to {at}", fight.name(), place.name());
                    assert!(starts.iter().all(|start| start.distance(at) > 150.0), "scene {index} of {}: {at}", fight.name());
                }
            }
        }
    }

    #[test]
    fn it_is_cheap_everywhere() {
        for (place, fight) in fights() {
            let groups: Vec<Group> = scenes(place, fight).into_iter().map(|scene| scene.group).collect();
            let (triangles, lights) = background::weigh(&groups);
            println!("{} in the {}: {triangles} triangles, {lights} lights", fight.name(), place.name());
            assert!(triangles < 150_000 && lights < 8_000, "{} in the {}", fight.name(), place.name());
        }
    }

    #[test]
    fn a_scene_begins_and_ends_with_its_goals_and_again_after_a_step_back() {
        let mut span = Span::default();
        span.follow(1, true);
        assert_eq!(span, Span { begins: Some(0), ends: None }, "it was going on before anybody came");
        span.follow(900, false);
        span.follow(901, false);
        assert_eq!(span, Span { begins: Some(0), ends: Some(900) });
        let mut later = Span::default();
        later.follow(1, false);
        later.follow(900, true);
        later.follow(1_500, true);
        assert_eq!(later, Span { begins: Some(900), ends: None });
        // Lost, and on from the goal.
        for (span, holds) in [(&mut span, false), (&mut later, true)] {
            let before = *span;
            span.follow(900, holds);
            assert_eq!(*span, before);
        }
        // And from the one before that.
        span.follow(300, true);
        later.follow(300, false);
        assert_eq!((span, later), (Span { begins: Some(0), ends: None }, Span::default()));
    }
}
