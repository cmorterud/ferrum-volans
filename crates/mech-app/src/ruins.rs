//! Holes in the colony's buildings, and buildings that come down. What breaks and where it lands, the simulation says;
//! mech-art cuts the models, and this is what goes between the two, with the dust.
//!
//! Scripted runs leave the buildings whole unless they are asked with `--breaks`, so that they stay the same runs.

use crate::art::Root;
use crate::autotest;
use crate::combat::Combat;
use crate::controls::Controls;
use crate::dust::Dust;
use crate::look::art_shows;
use crate::replay::Leapt;
use crate::sim::{Happened, Sim, vec3};
use crate::{Draw, Options};
use bevy::prelude::*;
use mech_art::fx::{Dice, Fx};
use mech_art::loose::Loose;
use mech_art::severed::{Breakable, Drop, Goes, Standing, block, lump};
use mech_sim::{Event, EventKind, Fp, Place, PropKind, TICKS_PER_SECOND, Vec3Fp, World};

/// What the colony's walls turn into.
pub const DUST: Vec3 = Vec3::new(0.46, 0.45, 0.44);

/// Which of the arena's blocks this is, by its place in the list that the arena began with.
#[derive(Component)]
struct Struck(usize);

pub fn plugin(app: &mut App) {
    app.add_systems(PreUpdate, allow).add_systems(
        Update,
        (blow_open.run_if(resource_exists::<Root>), raise_dust.run_if(art_shows)).after(Draw::Camera).before(Draw::Effects),
    );
}

/// Only the colony's buildings can be drawn with holes in them so far.
fn allow(mut sim: ResMut<Sim>, options: Res<Options>, controls: Res<Controls>, mut spot: Local<Vec3Fp>) {
    // That was up to whoever fought it.
    if sim.is_replay() {
        return;
    }
    let so = sim.place() == Place::Colony && (options.breaks || options.grab || options.topples || !options.as_new());
    if sim.world.ruins.breaks != so {
        sim.world.ruins.breaks = so;
    }
    if let Some(wreck) = controls.wrecks.as_ref().filter(|_| options.topples) {
        let rival = sim.world.mechs[1].position;
        if let Some(at) = autotest::stands_under(&sim.world, wreck) {
            *spot = at;
            if (at - rival).flat().length() > 50 {
                sim.world.mechs[1].position = at;
            }
        } else if !sim.world.ruins.toppling.is_empty() {
            // It would dodge.
            sim.world.mechs[1].position = Vec3Fp { y: rival.y, ..*spot };
        }
    }
    if options.hews && options.topples {
        autotest::stand_before(&mut sim.world);
    }
    if options.bursts {
        autotest::launch(&mut sim.world);
    }
    if (options.breaks || options.hews || options.bursts) && sim.world.tuning.bot_moves > 0 {
        // The rival only watches: see autotest::wreck and autotest::hew.
        let tuning = &mut sim.world.tuning;
        (tuning.bot_fights, tuning.bot_moves) = (Fp::ZERO, Fp::ZERO);
        if options.hews || options.bursts {
            tuning.blade_endless = Fp::ONE;
        }
    }
}

/// Tears what the simulation took out of a building out of its model too.
fn blow_open(
    mut commands: Commands,
    mut happened: MessageReader<Happened>,
    mut leapt: MessageReader<Leapt>,
    time: Res<Time>,
    root: Res<Root>,
    sim: Res<Sim>,
    mut struck: Query<(Entity, &Struck, &mut Breakable)>,
    standing: Standing,
    mut past: Local<Vec<(Event, f32)>>,
) {
    let elsewhere = leapt.read().last().cloned();
    let leaps = elsewhere.is_some();
    // Everything is whole again when a fight starts over.
    if leaps || sim.world.ruins.holes.is_empty() {
        for (owner, _, breakable) in &struck {
            for old in &breakable.whole {
                commands.entity(*old).try_insert(Visibility::Inherited);
            }
            commands.entity(owner).despawn();
        }
    }
    if let Some(Leapt(all)) = elsewhere {
        // What was broken by then is, but not before the frame in which the whole buildings are back.
        *past = all;
        happened.clear();
        return;
    }
    let mut new: Vec<(Struck, Breakable)> = Vec::new();
    let past = std::mem::take(&mut *past);
    for (event, ago) in past.into_iter().chain(happened.read().map(|Happened(event)| (*event, 0.0))) {
        let (min, max, falls) = match event.kind {
            EventKind::WallBroken { hole, way } => (vec3(hole.min), vec3(hole.max), Err(vec3(way).normalize_or(Vec3::X))),
            EventKind::WallFalls { block, way, swings, takes, low } => {
                let takes = f32::from(takes) / TICKS_PER_SECOND as f32;
                let (min, max) = (vec3(block.min), vec3(block.max));
                let drop = Drop { min, max, low: low.to_num(), way: vec3(way), swings, born: time.elapsed_secs() - ago, takes };
                (min, max, Ok(drop))
            }
            _ => continue,
        };
        let middle = (min + max) / 2.0;
        let what = if falls.is_ok() { "something falls" } else { "a hole" };
        info!("{what} at {middle:.0}, {:.0} in size, at tick {}", max - min, sim.world.tick);
        let mut dice = Dice(sim.world.tick.wrapping_mul(7919) | 1);
        for (index, solid) in sim.place().arena().solids.iter().enumerate() {
            let (low, high) = (vec3(solid.min), vec3(solid.max));
            if high.y <= 5.0 || !(min.cmplt(high).all() && max.cmpgt(low).all()) {
                continue;
            }
            // Where it goes all the way to a side, it goes past it, or a skin would be left there.
            let past = |inside: Vec3, side: Vec3, more: Vec3| {
                Vec3::select((inside - side).abs().cmplt(Vec3::splat(0.6)), more, Vec3::ZERO)
            };
            let more = Vec3::splat(6.0);
            let one = match falls {
                Err(way) => {
                    let (min, max) = (min - past(min, low, more), max + past(max, high, more));
                    (lump((min + max) / 2.0, (max - min) / 2.0, &mut dice), Goes::Bursts(way))
                }
                // With everything that stands on its roof.
                Ok(drop) => {
                    let (min, max) = (min - past(min, low, more), max + past(max, high, more.with_y(120.0)));
                    (block(min, max), Goes::Falls(drop))
                }
            };
            if let Some((.., mut breakable)) = struck.iter_mut().find(|(_, struck, _)| struck.0 == index) {
                breakable.waiting.push(one);
                continue;
            }
            if let Some((_, breakable)) = new.iter_mut().find(|(struck, _)| struck.0 == index) {
                breakable.waiting.push(one);
                continue;
            }
            // Its models all stand at the middle of its foot.
            let foot = ((low + high) / 2.0).with_y(low.y);
            if let Some(mut breakable) = standing.at(foot) {
                breakable.waiting.push(one);
                new.push((Struck(index), breakable));
            }
        }
    }
    for (struck, breakable) in new {
        commands.spawn((struck, breakable, Transform::default(), Visibility::default(), ChildOf(root.0)));
    }
}

fn raise_dust(
    mut happened: MessageReader<Happened>,
    sim: Res<Sim>,
    mut dust: Local<Option<Dust>>,
    mut combat: ResMut<Combat>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
) {
    let dust = dust.get_or_insert_with(|| Dust { tint: DUST, dice: Dice(61) });
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::WallBroken { hole, way } => {
                let (min, max, way) = (vec3(hole.min), vec3(hole.max), vec3(way).normalize_or(Vec3::X));
                let middle = (min + max) / 2.0;
                let mut dice = Dice(sim.world.tick.wrapping_mul(7919) | 1);
                fx.explosion(middle - way * 5.0, 13.0, &mut dice);
                combat.crumble(middle - way * 7.0, (max - min) / 2.0, way * -70.0, PropKind::Barrier);
            }
            // It comes out all round its foot.
            EventKind::WallFalls { block, .. } => {
                let (min, max) = (vec3(block.min), vec3(block.max));
                dust.come_down(&mut fx, min - Vec3::Y * 6.0, max.with_y(min.y + 10.0));
            }
            EventKind::WallFell { lies, .. } => {
                let (min, max) = (vec3(lies.min), vec3(lies.max));
                dust.slam(&mut fx, min, max);
                for share in [0.15, 0.5, 0.85] {
                    let at = min.lerp(max, share).with_y(min.y + 4.0);
                    dust.debris(&fx, &mut loose, at, 7, 42.0, 3.4);
                }
            }
            _ => {}
        }
    }
}

/// How hard it is felt, somewhere.
pub fn shakes(world: &World, kind: &EventKind, from: Vec3) -> f32 {
    let near = |at: Vec3, reach: f32| (1.0 - at.distance(from) / reach).max(0.0).sqrt();
    let middle = |solid: &mech_sim::Solid| (vec3(solid.min) + vec3(solid.max)) / 2.0;
    match kind {
        EventKind::WallBroken { hole, .. } => 0.3 * near(middle(hole), 60.0),
        EventKind::WallFalls { block, .. } if world.ruins.breaks => 0.25 * near(middle(block), 260.0),
        EventKind::WallFell { lies, .. } => 0.95 * near(middle(lies), 420.0),
        _ => 0.0,
    }
}
