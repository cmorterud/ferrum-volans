//! Slackwater: how deep the player is, what listens for them, and which of the mines are still there to be let go.

use super::{GOLD, LOST, PALE, SHOWN, Show, goals, left, rival};
use crate::background::{Scene, When};
use crate::radio::{self, call, script::slackwater as lines};
use crate::sim::vec3;
use crate::sound::Wish;
use crate::undersea;
use bevy::prelude::*;
use mech_art::background::{Group, Path, Traffic, models};
use mech_sim::{DRAWS_BREATH, DeepPart as Part, HunterCourse as Course, Objective};

/// No more of the cradles than these have a mark: the ones that are nearest.
const MARKED: usize = 3;

pub(super) const SHOW: Show = Show {
    par: 195,
    left: |now| match now.sim.world.deep() {
        Some(deep) if matches!(deep.part, Part::Hunt | Part::Dark | Part::Runs) => {
            (format!("mine {} of 3", deep.hunter.hits + 1), PALE)
        }
        Some(deep) if deep.part == Part::Sink => default(),
        _ => left(now),
    },
    state: |now| {
        let Some(over) = now.sim.world.water_over() else { return default() };
        let deep = over.to_num::<i32>();
        let said = if deep < 1_000 { deep.to_string() } else { format!("{} {:03}", deep / 1_000, deep % 1_000) };
        (format!("{said} m deep"), PALE)
    },
    warns: |now| {
        let world = &now.sim.world;
        let Some(deep) = world.deep() else { return default() };
        let me = world.mechs[crate::sim::PLAYER].position;
        // From a little under the edge the water crushes whoever is there.
        if me.y < -60 {
            return ("too deep, the water crushes your armor".into(), LOST);
        }
        if !deep.torpedoes.is_empty() {
            return ("torpedoes, shoot them or put rock between you".into(), LOST);
        }
        let listens = matches!(deep.part, Part::Hunt) && deep.reels(world.tick).is_none();
        match deep.hunter.course {
            Course::Comes { .. } => ("it comes straight at you, out from under it".into(), LOST),
            _ if listens && deep.listens < 2 * DRAWS_BREATH => ("it is about to listen, get behind a rock".into(), GOLD),
            _ if deep.part == Part::Runs => ("keep a loaded cradle between you".into(), GOLD),
            _ if deep.part == Part::Dark && world.mechs[crate::sim::PLAYER].burn_ticks > 0 => {
                ("it hears your afterburner".into(), GOLD)
            }
            _ => default(),
        }
    },
    cries: undersea::cries,
    bar: rival,
    marks: |now, me| {
        let world = &now.sim.world;
        match now.objective() {
            Some(Objective::Deep(Part::Sink)) => Vec::new(),
            // One that would get there now has the mark before any that only is near.
            Some(Objective::Deep(_)) => {
                let mut cradles: Vec<_> = world
                    .loaded_cradles()
                    .map(|(_, at)| (!world.would_meet(at, 14), vec3(at).distance(me), vec3(at) + Vec3::Y * 12.0))
                    .collect();
                cradles.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
                cradles.into_iter().take(MARKED).map(|cradle| cradle.2).collect()
            }
            _ => goals(now, me),
        }
    },
    tally: |now| {
        let hits = now.sim.world.deep().map_or(0, |deep| deep.hunter.hits);
        format!("Mines that met it   {hits} of 3")
    },
    moment: undersea::shot,
    ends: |sim| {
        let deep = sim.world.deep().filter(|deep| deep.hunter.hits > 2);
        deep.map(|_| undersea::ENDS)
    },
    radio: &[
        call(|now| now.at(0, 0.8), lines::BEGINS),
        call(|now| now.at(1, 1.2), lines::THE_ROAD),
        call(|now| now.at(1, 0.0) && passes(now), lines::SHE_PASSES),
        call(|now| now.rival(1.0), lines::VIGIL_COMES),
        call(|now| now.beaten, lines::VIGIL_LEAVES),
        call(|now| now.at(3, 5.2), lines::THE_MINES),
        call(|now| now.at(3, 9.0) && now.world.deep().is_some_and(|deep| !deep.torpedoes.is_empty()), lines::HEARD),
        call(|now| now.at(4, 3.4), lines::ONE),
        call(|now| now.at(5, 3.4), lines::TWO),
        call(|now| now.won(1.6), lines::SHE_GOES),
        call(|now| now.won(9.6), lines::WON).waits(20.0),
    ],
    music,
    background: scenes,
    ..SHOWN
};

/// Whether the submarine is right over the road.
fn passes(now: &radio::Scene) -> bool {
    now.world.deep().is_some_and(|deep| deep.part == Part::Road && deep.hunter.at.x < -60)
}

/// Quiet on the way down and in the dark. It leads up to every mine that is on its way to the keel, and is as loud as it gets while the
/// submarine comes at the player.
fn music(now: &radio::Scene) -> Wish {
    let wish = Wish::NONE;
    let Some(deep) = now.world.deep() else { return wish };
    // All of it, from when its bow turns to the player until it is by.
    let comes = matches!(deep.hunter.course, Course::Comes { .. });
    if let Some(left) = undersea::strikes_in(now.world) {
        return wish.least(if comes { 2.9 } else { 1.8 }).strikes(left);
    }
    match deep.part {
        Part::Sink => wish.most(0.3),
        Part::Road => wish.most(1.6),
        Part::Guard => wish,
        Part::Hunt => wish.least(1.5),
        Part::Dark => wish.most(1.2),
        Part::Runs => wish.least(if comes { 2.9 } else { 2.2 }),
        Part::Over => wish.most(0.6),
    }
}

/// What lives out there has lights of its own, and nobody down there ever saw more of it than those. It keeps away from the noise, and
/// comes near once there isn't any.
fn scenes() -> Vec<Scene> {
    let swims = |from: Vec3, to: Vec3, speed: f32, gap: f32, size: f32| Traffic {
        model: models::leviathan,
        path: Path::new([from, from.lerp(to, 0.33) + Vec3::Y * 26.0, from.lerp(to, 0.66) - Vec3::Y * 18.0, to]),
        speed,
        gap,
        spread: Vec3::new(40.0, 18.0, gap * 0.2),
        size: [size, size * 1.3],
        ..default()
    };
    let (wide, near) = (1_250.0, 420.0);
    let far = vec![
        // Over the canyon, and along the trench.
        swims(Vec3::new(-wide, 330.0, 1_050.0), Vec3::new(wide, 290.0, 780.0), 15.0, 1_500.0, 1.0),
        swims(Vec3::new(wide, 300.0, 330.0), Vec3::new(-wide, 350.0, 120.0), 13.0, 1_700.0, 1.1),
        swims(Vec3::new(-wide, 215.0, -1_420.0), Vec3::new(wide, 260.0, -1_500.0), 17.0, 900.0, 1.3),
    ];
    let comes = vec![
        swims(Vec3::new(-near * 1.5, 120.0, -1_300.0), Vec3::new(near * 1.2, 150.0, -60.0), 21.0, 330.0, 1.1),
        swims(Vec3::new(near * 1.5, 175.0, -1_200.0), Vec3::new(-near, 130.0, -150.0), 18.0, 390.0, 1.5),
    ];
    vec![
        Scene::new(When::Always, Group { traffic: far, ..default() }).nearby(),
        Scene::new(When::Won, Group { traffic: comes, ..default() }).nearby(),
    ]
}
