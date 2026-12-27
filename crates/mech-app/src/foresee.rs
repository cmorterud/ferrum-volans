//! Sees a blade that is going to finish somebody a moment before it does, so that time can slow down first.
//!
//! The same inputs always lead to the same fight, bots included. So while a strike is under way that could be the
//! last one, the next few ticks are played ahead on a copy. If somebody is cut down there, the fight goes on with
//! exactly the inputs that it was played with, and it comes true.

use crate::controls::Controls;
use crate::sim::{PLAYER, Sim, vec3};
use bevy::prelude::{Resource, Vec3};
use mech_sim::{Event, EventKind, Input, Strike, Weapon, World};
use std::collections::VecDeque;

/// How many ticks ahead it looks for the player's own cuts. The player's orders are held for that long.
const AHEAD: usize = 10;
/// The same for whoever cuts the player down: too late to dodge by then anyway.
const TOO_LATE: usize = 3;
/// How many strikes at the most an enemy must be from the end for it to be worth a look.
const STRIKES: i32 = 4;

/// Whether it looks ahead at all.
#[derive(Resource, Default)]
pub struct Foresees(pub bool);

/// A cut that is on its way.
#[derive(Clone, Debug, PartialEq)]
pub struct Coming {
    pub cut: CutDown,
    /// Ticks from when it was seen until it lands.
    pub ticks: usize,
    /// What the player does until then.
    pub(crate) inputs: VecDeque<Input>,
}

/// Somebody that a blade cuts down, and where both are then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CutDown {
    pub victim: usize,
    pub by: usize,
    pub strike: Option<Strike>,
    pub at: Vec3,
    pub from: Vec3,
}

/// Whom a blade finished among what just happened: who, and by whom.
pub fn cut_down(events: &[Event]) -> impl Iterator<Item = (usize, usize)> {
    let cut = |victim: usize, whose: usize| {
        events.iter().any(|event| {
            matches!(event.kind, EventKind::Hit { weapon: Weapon::Blade | Weapon::Crescent, by, .. } if by == whose)
                && event.mech == victim
        })
    };
    events.iter().filter_map(move |event| match event.kind {
        EventKind::Destroyed { by } if cut(event.mech, by) => Some((event.mech, by)),
        _ => None,
    })
}

/// Whether these two are the player and somebody that a strike of one of them could finish.
fn could_end(world: &World, by: usize, victim: usize) -> bool {
    let (one, other, tuning) = (&world.mechs[by], &world.mechs[victim], &world.tuning);
    let strikes = one.blade.strike.is_some() || one.carving(&world.rig(by)).is_some();
    let heavy = if tuning.weighs_strikes() { tuning.heavy_damage } else { Default::default() };
    let pays = if tuning.parries() { mech_sim::fp_int(1).max(tuning.parry_pays / 100) } else { mech_sim::fp_int(1) };
    let most = tuning.lunge_damage.max(tuning.sweep_damage).max(heavy) * STRIKES * pays;
    let near = (one.position - other.position).length() < tuning.lunge_reach * 2;
    strikes && one.alive() && other.alive() && world.side(by) != world.side(victim) && other.armor <= most && near
}

/// Looks for the next cut that ends somebody, if the player strikes it or takes it.
pub fn look(sim: &Sim, controls: &Controls) -> Option<Coming> {
    let world = &sim.world;
    let others = || 1..world.mechs.len();
    let gives = others().any(|other| could_end(world, PLAYER, other));
    let takes = others().any(|other| could_end(world, other, PLAYER));
    if !gives && !takes {
        return None;
    }
    let (mut world, mut bots, mut controls) = (world.clone(), sim.bots.clone(), controls.clone());
    let mut played = VecDeque::new();
    for ticks in 1..=if gives { AHEAD } else { TOO_LATE } {
        let strikes: Vec<_> = world.mechs.iter().map(|mech| mech.blade.strike).collect();
        let mut inputs = vec![controls.take(&world)];
        played.push_back(inputs[0]);
        inputs.extend(bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index + 1)));
        world.step(&inputs);
        for (victim, by) in cut_down(&world.events) {
            if by != PLAYER && (victim != PLAYER || ticks > TOO_LATE) || !world.is_mech(victim) {
                continue;
            }
            let place = |mech: usize| vec3(world.mechs[mech].position);
            let cut = CutDown { victim, by, strike: strikes[by], at: place(victim), from: place(by) };
            return Some(Coming { cut, ticks, inputs: played });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Fight, Happened, step};
    use bevy::prelude::*;
    use mech_sim::{Buttons, Fp, Place, Vec3Fp};

    /// The player strikes at a bot that has next to nothing left, and `steers` in the middle of it.
    fn duel(steers: bool) -> (App, Vec<(u32, Option<Coming>, Vec<(usize, usize)>)>) {
        let mut app = App::new();
        let mut sim = Sim::new(Place::default(), Fight::Duel, default(), &[default(); 2]);
        sim.world.tuning.blade_endless = Fp::ONE;
        sim.world.mechs[1].armor = Fp::ONE;
        app.insert_resource(sim)
            .init_resource::<Controls>()
            .insert_resource(Foresees(true))
            .add_message::<Happened>()
            .add_systems(Update, step);
        app.world_mut().resource_mut::<Controls>().tap(Buttons::BLADE);
        let mut seen = Vec::new();
        for frame in 0..160 {
            if frame < 60 {
                // Always this far away until it strikes.
                let mechs = &mut app.world_mut().resource_mut::<Sim>().world.mechs;
                mechs[PLAYER].position = mechs[1].position + Vec3Fp { z: Fp::from_num(70), ..default() };
            } else {
                app.world_mut().resource_mut::<Controls>().tap(Buttons::RIGHT_HAND);
            }
            if steers && app.world().resource::<Sim>().coming.is_some() {
                app.world_mut().resource_mut::<Controls>().tap(Buttons::QUICK_BOOST);
            }
            app.update();
            let sim = app.world().resource::<Sim>();
            seen.push((sim.world.tick, sim.coming.clone(), cut_down(&sim.world.events).collect()));
        }
        (app, seen)
    }

    #[test]
    fn a_cut_is_seen_before_it_lands_and_nothing_can_stop_it_then() {
        for steers in [false, true] {
            let (_, seen) = duel(steers);
            let (tick, coming) = seen.iter().find_map(|(tick, coming, _)| Some((*tick, coming.clone()?))).expect("it is seen");
            let (lands, cut) =
                seen.iter().find(|(.., cut)| !cut.is_empty()).map(|(tick, _, cut)| (*tick, cut)).expect("it lands");
            assert_eq!(cut, &[(1, PLAYER)]);
            assert_eq!((coming.cut.victim, coming.cut.by, tick + coming.ticks as u32), (1, PLAYER, lands));
            assert!(coming.ticks >= 5, "it is seen only {} ticks ahead", coming.ticks);
        }
    }
    /// When scripted fights end with a cut, to have pictures of them, and what it costs to look ahead.
    #[test]
    #[ignore = "a tool: cargo test -p mech-app --release scripted_fights_end -- --ignored --nocapture"]
    #[allow(clippy::disallowed_types, clippy::disallowed_methods, reason = "it is a stopwatch")]
    fn when_scripted_fights_end_with_a_cut() {
        let run = |place: Place| {
            let mut sim = Sim::new(place, Fight::Duel, default(), &[default(); 2]).fencing(true);
            let mut controls = Controls::new(true, true);
            let (mut said, mut spent) = (Vec::new(), Vec::new());
            for _ in 0..10_800 {
                let mut inputs = vec![controls.take(&sim.world)];
                inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1)));
                sim.world.step(&inputs);
                let from = std::time::Instant::now();
                let coming = look(&sim, &controls);
                let took = from.elapsed().as_secs_f64() * 1e3;
                if took > 0.01 {
                    spent.push(took);
                }
                if let Some(coming) = coming.filter(|coming| coming.ticks == 1) {
                    said.push((sim.world.tick + 1, coming.cut.victim, coming.cut.strike));
                }
            }
            spent.sort_by(f64::total_cmp);
            let most = spent.last().copied().unwrap_or_default();
            println!(
                "{place:?}: {said:?}, looked {} times, median {:.2} ms, most {most:.2}",
                spent.len(),
                spent.get(spent.len() / 2).unwrap_or(&0.0)
            );
        };
        std::thread::scope(|all| {
            for place in [
                Place::Colony,
                Place::Glacier,
                Place::Refinery,
                Place::Tether,
                Place::Forge,
                Place::Drum,
                Place::FrozenSea,
                Place::Shipfall,
            ] {
                all.spawn(move || run(place));
            }
        });
    }
}
