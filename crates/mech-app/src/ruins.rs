//! Holes in the colony's buildings, and buildings that come down. What breaks and where it lands, the simulation says;
//! mech-art cuts the models, and this is what goes between the two, with the dust.
//!
//! Scripted runs leave the buildings whole unless they are asked with `--breaks`, so that they stay the same runs.

use crate::art::Root;
use crate::combat::Combat;
use crate::dust::Dust;
use crate::look::art_shows;
use crate::sim::{Happened, Sim, vec3};
use crate::{Draw, Options};
use bevy::prelude::*;
use mech_art::fx::{Dice, Fx};
use mech_art::loose::Loose;
use mech_art::severed::{Breakable, Drop, Goes, Standing, block, lump};
use mech_sim::{EventKind, Fp, Place, PropKind, TICKS_PER_SECOND, World};

/// What the colony's walls turn into.
const DUST: Vec3 = Vec3::new(0.3, 0.3, 0.31);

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
fn allow(mut sim: ResMut<Sim>, options: Res<Options>) {
    let so = sim.place() == Place::Colony && (options.breaks || !options.as_new());
    if sim.world.ruins.breaks != so {
        sim.world.ruins.breaks = so;
        if options.breaks {
            // The rival only watches: see autotest::wreck.
            let tuning = &mut sim.world.tuning;
            (tuning.bot_fights, tuning.bot_moves) = (Fp::ZERO, Fp::ZERO);
        }
    }
}

/// Tears what the simulation took out of a building out of its model too.
fn blow_open(
    mut commands: Commands,
    mut happened: MessageReader<Happened>,
    time: Res<Time>,
    root: Res<Root>,
    sim: Res<Sim>,
    mut struck: Query<(Entity, &Struck, &mut Breakable)>,
    standing: Standing,
) {
    // Everything is whole again when a fight starts over.
    if sim.world.ruins.holes.is_empty() {
        for (owner, _, breakable) in &struck {
            for old in &breakable.whole {
                commands.entity(*old).try_insert(Visibility::Inherited);
            }
            commands.entity(owner).despawn();
        }
    }
    let mut new: Vec<(Struck, Breakable)> = Vec::new();
    for Happened(event) in happened.read() {
        let (min, max, falls) = match event.kind {
            EventKind::WallBroken { hole, way } => (vec3(hole.min), vec3(hole.max), Err(vec3(way).normalize_or(Vec3::X))),
            EventKind::WallFalls { block, way, takes, low } => {
                let takes = f32::from(takes) / TICKS_PER_SECOND as f32;
                let (min, max) = (vec3(block.min), vec3(block.max));
                let drop = Drop { min, max, low: low.to_num(), way: vec3(way), born: time.elapsed_secs(), takes };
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
            EventKind::WallFell { lies, way, .. } => {
                let (min, max, way) = (vec3(lies.min), vec3(lies.max), vec3(way));
                let size = max - min;
                // From one end to the other, or across its longer side.
                let along = if way != Vec3::ZERO {
                    way
                } else if size.x > size.z {
                    Vec3::X
                } else {
                    Vec3::Z
                };
                let half = along * (size.dot(along.abs()) / 2.0);
                let middle = ((min + max) / 2.0).with_y(min.y + 2.0);
                let wide = (size - size * along.abs()).with_y(0.0).length();
                dust.crash(&mut fx, &mut loose, middle - half, middle + half, wide.clamp(26.0, 60.0));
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
