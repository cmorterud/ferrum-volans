//! A ship that falls, as it is drawn: tells the art how low it is, what has broken away and what burns, and
//! sets off the blasts as its sections come apart.

use crate::Draw;
use crate::combat::Combat;
use crate::look::{Look, Style};
use crate::sim::{Happened, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx},
    loose::{Loose, Thing},
    places::gravamen::{Descent, Plume, Section},
};
use mech_sim::{EventKind, FixtureKind, Lies, Outcome, TICKS_PER_SECOND, World};
use std::f32::consts::PI;

/// How fast the heart falls at most, in metres a second.
const FALLS: f32 = 322.0;
/// The end of the heart: how many blasts, over how many seconds, and how far they run outward in one.
const LAST_BLASTS: usize = 54;
const LAST_SECONDS: f32 = 3.4;
const LAST_SPEED: f32 = 170.0;
/// Seconds after that until the air no longer burns.
const CLEARS_IN: f32 = 6.0;
/// Blasts that wait for their turn. No more than this many, however much breaks at once.
const MOST_BLASTS: usize = 160;

struct Blast {
    at: Vec3,
    size: f32,
    when: f32,
}

#[derive(Resource)]
struct Breakup {
    /// The tick that each of the sections broke away in.
    broke: Vec<Option<u32>>,
    last_tick: u32,
    /// The burning pieces one tick ago, to draw between.
    chunks: [Vec<(Vec3, f32)>; 2],
    blasts: Vec<Blast>,
    dice: Dice,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Breakup { broke: Vec::new(), last_tick: 0, chunks: default(), blasts: Vec::new(), dice: Dice(59) })
        .init_resource::<Descent>()
        .add_systems(Update, tell.before(Draw::Art).before(Draw::Effects))
        .add_systems(Update, (break_up, go_off).chain().in_set(Draw::Effects));
}

/// The sections of the ship there is, if there is one.
pub fn sections(world: &World) -> Vec<Section> {
    let section = |section: &mech_sim::Section| {
        let at = Transform::from_translation(vec3(section.at));
        let turn = if section.lies == Lies::Turned { PI } else { 0.0 };
        // Its blocks lie as the ship has them, and the model is turned.
        let own = |solid: mech_sim::Solid| {
            let corners = [solid.min, solid.max].map(|corner| Quat::from_rotation_y(-turn) * (vec3(corner) - at.translation));
            (corners[0].min(corners[1]), corners[0].max(corners[1]))
        };
        let blocks = section.solids().map(own).collect();
        Section { name: section.name, at: at.with_rotation(Quat::from_rotation_y(turn)), blocks }
    };
    world.sections().iter().map(section).collect()
}

pub fn plumes(world: &World) -> Vec<Plume> {
    world.plumes().map(|(from, long, radius)| Plume { from: vec3(from), long: long.to_num(), radius: radius.to_num() }).collect()
}

/// The mission that has all of this, for tests.
#[cfg(test)]
pub fn mission() -> World {
    World::for_mission(mech_sim::MissionKind::Perigee, default(), default(), default())
}

fn tell(sim: Res<Sim>, shown: Res<Shown>, fixed: Res<Time<Fixed>>, mut breakup: ResMut<Breakup>, mut descent: ResMut<Descent>) {
    let world = &sim.world;
    let Some((mission, fall)) = world.mission.as_ref().and_then(|mission| Some((mission, mission.fall?))) else {
        if !breakup.broke.is_empty() {
            breakup.broke.clear();
            *descent = Descent::default();
        }
        return;
    };
    let breakup = &mut *breakup;
    let (tick, part) = (world.tick, fixed.overstep_fraction());
    if tick < breakup.last_tick || breakup.broke.is_empty() {
        breakup.broke.clear();
        breakup.blasts.clear();
        breakup.chunks = default();
    }
    if tick != breakup.last_tick {
        breakup.chunks.swap(0, 1);
        breakup.chunks[1] = world.chunks().map(|chunk| (vec3(chunk.at), chunk.radius.to_num())).collect();
        breakup.last_tick = tick;
    }
    // What was gone before anybody looked has been gone for long.
    let looked = !breakup.broke.is_empty();
    breakup.broke.resize(world.sections().len(), None);
    for (broke, (_, _, whole)) in breakup.broke.iter_mut().zip(world.standing_sections()) {
        *broke = if whole { None } else { broke.or(Some(if looked { tick } else { tick.saturating_sub(36_000) })) };
    }
    let seconds = |since: u32| ((tick - since) as f32 + part) / TICKS_PER_SECOND as f32;
    descent.height = fall.height().to_num();
    descent.gone = breakup.broke.iter().map(|broke| broke.map(seconds)).collect();
    let of_kind = |kind| mission.fixtures.iter().enumerate().filter(move |(_, fixture)| fixture.kind == kind);
    descent.burns = of_kind(FixtureKind::Drive).map(|(_, drive)| drive.standing()).collect();
    if let Some((index, heart)) = of_kind(FixtureKind::Heart).next() {
        descent.heart = shown.0.get(world.first_fixture() + index).map_or(vec3(heart.position), |shown| shown.position);
        descent.heart_stands = heart.standing();
        // It goes on falling once it has slowed down to how fast the picture falls.
        let falls = vec3(heart.velocity).length() / FALLS;
        descent.falls = if mission.goal().is_some_and(|goal| goal.breaks_up) { falls.max(0.7) } else { 0.0 };
    }
    descent.saved = match mission.outcome {
        Some(Outcome::Won) => seconds(mission.ended) / CLEARS_IN,
        _ => 0.0,
    };
    let [before, now] = &breakup.chunks;
    descent.chunks.clear();
    descent.chunks.extend(
        now.iter()
            .enumerate()
            .map(|(index, &(at, radius))| (before.get(index).map_or(at, |(before, _)| before.lerp(at, part)), radius)),
    );
}

/// Blasts run along where a section tears loose, for a few seconds.
fn break_up(time: Res<Time>, sim: Res<Sim>, mut happened: MessageReader<Happened>, mut breakup: ResMut<Breakup>) {
    let now = time.elapsed_secs();
    for Happened(event) in happened.read() {
        let section = match event.kind {
            EventKind::BrokeAway { section } => section,
            EventKind::Destroyed { .. } => {
                let fixture = event.mech.checked_sub(sim.world.first_fixture()).and_then(|index| sim.world.fixtures().get(index));
                if let Some(heart) = fixture.filter(|fixture| fixture.kind == FixtureKind::Heart) {
                    let middle = vec3(heart.position) + Vec3::Y * 76.0;
                    breakup.last_blasts(middle, now);
                }
                continue;
            }
            _ => continue,
        };
        let section = &sim.world.sections()[section];
        let (mut min, mut max) = (Vec3::MAX, Vec3::MIN);
        for solid in section.solids() {
            (min, max) = (min.min(vec3(solid.min)), max.max(vec3(solid.max)));
        }
        let (middle, half) = ((min + max) / 2.0, (max - min) / 2.0);
        // More of them the larger it is.
        let count = (half.length() / 24.0).clamp(4.0, 15.0) as usize;
        for index in 0..count {
            let dice = &mut breakup.dice;
            // At its two ends first, and then anywhere on its outside.
            let mut off = Vec3::new(dice.spread(1.0), dice.spread(1.0), dice.spread(1.0));
            if index < count * 2 / 3 {
                off.z = if index % 2 == 0 { 1.0 } else { -1.0 };
            } else {
                off.x = off.x.signum();
            }
            let blast =
                Blast { at: middle + off * half, size: dice.range(26.0, 62.0), when: now + index as f32 * dice.range(0.05, 0.2) };
            breakup.blasts.push(blast);
        }
    }
    let over = breakup.blasts.len().saturating_sub(MOST_BLASTS);
    breakup.blasts.drain(..over);
}

impl Breakup {
    /// The heart goes in one great blast, and then in many that run outward.
    fn last_blasts(&mut self, middle: Vec3, now: f32) {
        self.blasts.push(Blast { at: middle, size: 210.0, when: now });
        for index in 1..LAST_BLASTS {
            let after = LAST_SECONDS * (index as f32 / LAST_BLASTS as f32).powf(1.5);
            let dice = &mut self.dice;
            let off = dice.ball().normalize_or(Vec3::Y) * (50.0 + LAST_SPEED * after);
            // Longer than it is high, since it falls so fast, and smaller toward the end.
            let at = middle + off * Vec3::new(1.0, 0.8, 1.4);
            let size = dice.range(70.0, 130.0) * (1.0 - 0.5 * after / LAST_SECONDS);
            self.blasts.push(Blast { at, size, when: now + after });
        }
    }
}

fn go_off(
    time: Res<Time>,
    look: Res<Look>,
    mut breakup: ResMut<Breakup>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
) {
    let now = time.elapsed_secs();
    let Breakup { blasts, dice, .. } = &mut *breakup;
    blasts.retain(|blast| {
        if blast.when > now {
            return true;
        }
        if look.shown == Style::Art {
            fx.explosion(blast.at, blast.size, dice);
            for _ in 0..3 {
                let far = blast.size.max(50.0) / 50.0;
                let (away, born) = (dice.ball() * dice.range(40.0, 120.0) * far, fx.now);
                loose.throw(
                    Thing::Shard,
                    blast.at + dice.ball() * 9.0 * far,
                    away,
                    dice.range(3.0, 7.0) * far.sqrt(),
                    true,
                    born,
                );
            }
        } else {
            combat.explode(blast.at, blast.size / 4.0, Vec3::new(2.8, 1.4, 0.6));
        }
        combat.flash(blast.at, Vec3::new(1.0, 0.6, 0.28), 6.0e5 * blast.size * blast.size, 0.5);
        false
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_section_has_the_same_blocks_as_one_that_is_not() {
        let all = sections(&mission());
        let ramparts: Vec<&Section> = all.iter().filter(|section| section.name == "rampart").collect();
        assert!(ramparts.iter().any(|section| section.at.rotation != Quat::IDENTITY));
        for section in &ramparts {
            for (one, other) in section.blocks.iter().zip(&ramparts[0].blocks) {
                assert!(one.0.distance(other.0) < 0.01 && one.1.distance(other.1) < 0.01, "{one:?} {other:?}");
            }
        }
    }
}
