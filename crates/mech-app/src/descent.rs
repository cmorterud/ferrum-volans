//! A ship that falls, as it is drawn: tells the art how low it is, what has broken away and what burns, and
//! sets off the blasts as its sections come apart.

use crate::Draw;
use crate::combat::Combat;
use crate::look::{Look, Style};
use crate::sim::{Happened, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    places::{
        fireball,
        gravamen::{Descent, Plume, Section},
    },
};
use mech_sim::{EventKind, FixtureKind, Lies, Outcome, TICKS_PER_SECOND, World};
use std::f32::consts::PI;

/// Blasts that break out of the ship's head before the great one swallows it, and over how many seconds.
const LAST_BLASTS: usize = 26;
const LAST_SECONDS: f32 = 1.5;
/// How far the shaft in its face is open in front of the heart, in metres.
const SHAFT: f32 = 400.0;
/// Seconds after that until the air no longer burns.
const CLEARS_IN: f32 = 6.0;
/// How fast the air goes by that rubs on a mech, in metres a second. It is far less than the ship's fall, so that
/// it shows which way the mech flies through it.
const WIND: f32 = 420.0;
/// How high the middle of a mech is over its feet.
const MIDDLE: f32 = 9.0;
/// Blasts that wait for their turn. No more than this many, however much breaks at once.
const MOST_BLASTS: usize = 220;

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
        .add_systems(Update, (break_up, go_off, shine, engulf, rub).chain().in_set(Draw::Effects));
}

/// The sections of the ship there is, if there is one.
pub fn sections(world: &World) -> Vec<Section> {
    let section = |section: &mech_sim::Section| {
        let at = Transform::from_translation(vec3(section.at));
        let turn = match section.lies {
            Lies::Turned => Quat::from_rotation_y(PI),
            Lies::Rolled => Quat::from_rotation_z(PI),
            Lies::AsBuilt | Lies::Mirrored => Quat::IDENTITY,
        };
        // Its blocks lie as the ship has them, and the model is turned.
        let own = |solid: mech_sim::Solid| {
            let corners = [solid.min, solid.max].map(|corner| turn.inverse() * (vec3(corner) - at.translation));
            (corners[0].min(corners[1]), corners[0].max(corners[1]))
        };
        let blocks = section.solids().map(own).collect();
        Section { name: section.name, at: at.with_rotation(turn), blocks }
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
    descent.saved = match mission.outcome {
        Some(Outcome::Won) => seconds(mission.ended) / CLEARS_IN,
        _ => 0.0,
    };
    descent.flyer = world.mechs[0].alive().then(|| {
        let me = shown.player();
        (me.position + Vec3::Y * MIDDLE, (Vec3::Z * WIND - me.velocity).normalize_or(Vec3::Z))
    });
    let [before, now] = &breakup.chunks;
    descent.chunks.clear();
    descent.chunks.extend(
        now.iter()
            .enumerate()
            .map(|(index, &(at, radius))| (before.get(index).map_or(at, |(before, _)| before.lerp(at, part)), radius, None)),
    );
    descent.blast = world.last_blast().map(|(middle, ticks, front)| fireball::Blast {
        middle: vec3(middle),
        seconds: (ticks as f32 + part) / TICKS_PER_SECOND as f32,
        front: front.to_num(),
    });
    if let Some(blast) = descent.blast {
        let pieces = (0..descent.chunks.len()).filter_map(|index| thrown(index as u32, &blast)).collect();
        descent.chunks = pieces;
    }
}

/// What the last blast throws out: where one of the pieces is, half its size, and the way it goes. Those that fell
/// beside the ship until then are gone in the fire, and these come out of it.
fn thrown(index: u32, blast: &fireball::Blast) -> Option<(Vec3, f32, Option<Vec3>)> {
    /// Seconds until they are on their way.
    const BEGINS: f32 = 1.2;
    let t = blast.seconds - BEGINS;
    if t < 0.0 {
        return None;
    }
    let mut dice = Dice(index * 97 + 41);
    // To all sides, but more of them toward whoever set it off.
    let way = (dice.ball().normalize_or(Vec3::Y) + Vec3::new(0.0, 0.15, -0.55)).normalize_or(Vec3::NEG_Z);
    let far = dice.range(2_600.0, 5_200.0) * (1.0 - (-t * dice.range(0.22, 0.4)).exp());
    let radius = if index.is_multiple_of(6) { dice.range(80.0, 130.0) } else { dice.range(20.0, 58.0) };
    // They fall on with everything else, but the air holds them back.
    Some((blast.middle + way * far + Vec3::new(0.0, -4.0, 9.0) * t * t, radius, Some(way)))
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
                    breakup.last_blasts(vec3(heart.muzzle()), now);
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
        let long = half.length();
        let count = (long / 40.0).clamp(4.0, 15.0) as usize;
        for index in 0..count {
            let dice = &mut breakup.dice;
            // At its two ends first, and then anywhere on its outside.
            let mut off = Vec3::new(dice.spread(1.0), dice.spread(1.0), dice.spread(1.0));
            if index < count * 2 / 3 {
                off.z = if index % 2 == 0 { 1.0 } else { -1.0 };
            } else {
                off.x = off.x.signum();
            }
            let size = (long * dice.range(0.07, 0.17)).max(24.0);
            let blast = Blast { at: middle + off * half, size, when: now + index as f32 * dice.range(0.05, 0.2) };
            breakup.blasts.push(blast);
        }
    }
    let over = breakup.blasts.len().saturating_sub(MOST_BLASTS);
    breakup.blasts.drain(..over);
}

impl Breakup {
    /// The heart goes in one blast that comes out of its shaft, and then others break out of the hull on all sides
    /// until the great one has swallowed it.
    fn last_blasts(&mut self, heart: Vec3, now: f32) {
        self.blasts.push(Blast { at: heart, size: 520.0, when: now });
        for step in 1..=4 {
            let far = SHAFT * step as f32 / 3.0;
            let blast = Blast { at: heart - Vec3::Z * far, size: 180.0 + 40.0 * step as f32, when: now + 0.05 * step as f32 };
            self.blasts.push(blast);
        }
        for index in 1..LAST_BLASTS {
            let after = LAST_SECONDS * index as f32 / LAST_BLASTS as f32;
            let dice = &mut self.dice;
            // On the skin of the hull, further and further back.
            let round = dice.ball().with_z(0.0).normalize_or(Vec3::Y) * Vec3::new(720.0, 440.0, 0.0);
            let at = heart + round + Vec3::Z * (dice.range(-500.0, 0.0) + 900.0 * after);
            self.blasts.push(Blast { at, size: dice.range(120.0, 260.0), when: now + after });
        }
    }
}

/// Light bursts out of the ship from inside before the fire does, and then everything glows.
fn shine(look: Res<Look>, descent: Res<Descent>, mut fx: ResMut<Fx>) {
    /// Seconds that the lances of light last, and how many there are.
    const LANCES: (f32, usize) = (1.6, 34);
    let Some(blast) = descent.blast.filter(|_| look.shown == Style::Art) else { return };
    let t = blast.seconds;
    if t < LANCES.0 {
        let strong = (t / 0.12).min(1.0) * (1.0 - t / LANCES.0);
        for index in 0..LANCES.1 {
            let mut dice = Dice(index as u32 * 53 + 7);
            let way = dice.ball().normalize_or(Vec3::Y);
            let begins = dice.range(0.0, 0.5);
            let long = (t - begins).max(0.0) * dice.range(2_600.0, 5_200.0);
            if long > 0.0 {
                let color = Vec3::new(5.0, 3.6, 2.2) * strong;
                fx.streak(blast.middle, blast.middle + way * long.min(4_200.0), dice.range(7.0, 22.0), color);
            }
        }
    }
    let glow = (t / 0.25).min(1.0) * (-t * 0.55).exp();
    if glow > 0.01 {
        fx.glow(blast.middle, 2_200.0 + 1_500.0 * t, Vec3::new(1.5, 0.62, 0.2) * glow);
        fx.glow(blast.middle - Vec3::Z * SHAFT, 900.0, Vec3::new(5.0, 3.6, 2.4) * (-t * 2.2).exp());
    }
}

/// Sparks that the air rubs off the mech and off the tusks of the ship, which meet it first and are white with heat.
fn rub(
    time: Res<Time>,
    look: Res<Look>,
    sim: Res<Sim>,
    descent: Res<Descent>,
    mut breakup: ResMut<Breakup>,
    mut fx: ResMut<Fx>,
    mut owed: Local<f32>,
) {
    /// How many a second come off the mech and off all the tusks, once all of the air burns.
    const SPARKS: (f32, f32) = (150.0, 90.0);
    let burn = descent.burn();
    if burn < 0.05 || look.shown != Style::Art {
        return;
    }
    let (dice, now) = (&mut breakup.dice, fx.now);
    let spark = |at: Vec3, velocity: Vec3, life: f32, wide: f32, dice: &mut Dice| Puff {
        kind: Kind::Streak,
        born: now,
        life,
        at,
        velocity,
        drag: 0.6,
        size: Vec2::new(wide, wide * 0.3),
        color: Vec3::new(9.0, 3.4, 0.8) * dice.range(0.5, 1.2),
        hide: 0.0,
        seed: dice.unit(),
        weight: 0.0,
    };
    // No more than this in a frame, however late that is.
    *owed = (*owed + time.delta_secs()).min(0.05);
    let share = std::mem::take(&mut *owed) * burn * burn;
    let count = |rate: f32, dice: &mut Dice| (rate * share + dice.unit()) as usize;
    if let Some((at, wind)) = descent.flyer {
        let going = sim.player().velocity;
        for _ in 0..count(SPARKS.0, dice) {
            let off = dice.ball() * Vec3::new(5.0, 8.0, 4.0);
            let velocity = vec3(going) + wind * dice.range(90.0, 260.0) + dice.ball() * 22.0;
            let puff = spark(at + off, velocity, dice.range(0.15, 0.5), 0.13, dice);
            fx.puff(puff);
        }
        let flicker = 0.85 + 0.15 * (now * 37.0).sin();
        fx.glow(at - wind * 5.0, 15.0, Vec3::new(1.5, 0.45, 0.1) * 0.12 * burn * burn * flicker);
    }
    if descent.blast.is_some() {
        return;
    }
    let tusks = sim.world.standing_sections().filter(|(_, section, whole)| *whole && section.name == "tusk");
    for (index, (_, section, _)) in tusks.enumerate() {
        let front = section.solids().map(|solid| solid.min.z).min().unwrap_or(section.at.z);
        let tip = vec3(section.at).with_z(front.to_num());
        let flicker = 0.88 + 0.12 * (now * 29.0 + index as f32 * 2.0).sin();
        fx.glow(tip, 210.0, Vec3::new(2.6, 1.0, 0.28) * burn * flicker);
        fx.glow(tip, 70.0, Vec3::new(5.0, 3.4, 1.9) * burn * burn * flicker);
        for _ in 0..count(SPARKS.1 / 4.0, dice) {
            let out = dice.ball().with_z(0.0) * 70.0;
            let velocity = out * 1.6 + Vec3::Z * dice.range(500.0, 1_100.0);
            let puff = spark(tip + out + Vec3::Z * dice.range(20.0, 260.0), velocity, dice.range(0.5, 1.4), 3.2, dice);
            fx.puff(puff);
        }
    }
}

/// Flames tear past whoever the front of the blast goes over.
fn engulf(
    mut happened: MessageReader<Happened>,
    look: Res<Look>,
    shown: Res<Shown>,
    descent: Res<Descent>,
    mut breakup: ResMut<Breakup>,
    mut fx: ResMut<Fx>,
) {
    for Happened(event) in happened.read() {
        // Other missions end in such a blast too, and see to it themselves.
        if !matches!(event.kind, EventKind::Engulfed) || descent.blast.is_none() || look.shown != Style::Art {
            continue;
        }
        let (dice, me) = (&mut breakup.dice, shown.player().position);
        for index in 0..90 {
            let born = fx.now + index as f32 * 0.016;
            // In front of the mech, which is where the camera looks, and off along with the front.
            let at = me + Vec3::new(dice.spread(90.0), dice.spread(60.0), dice.range(40.0, 260.0));
            let puff = Puff {
                kind: Kind::Fire,
                born,
                life: dice.range(0.35, 0.8),
                at,
                velocity: Vec3::new(dice.spread(60.0), dice.spread(60.0), -dice.range(300.0, 700.0)),
                drag: 0.4,
                size: Vec2::new(dice.range(8.0, 16.0), dice.range(26.0, 60.0)),
                color: Vec3::splat(1.2),
                hide: 0.8,
                seed: dice.unit(),
                weight: 0.0,
            };
            fx.puff(puff);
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
        for name in ["rampart", "brow"] {
            let same: Vec<&Section> = all.iter().filter(|section| section.name == name).collect();
            assert!(same.iter().any(|section| section.at.rotation != Quat::IDENTITY));
            for section in &same {
                for (one, other) in section.blocks.iter().zip(&same[0].blocks) {
                    assert!(one.0.distance(other.0) < 0.01 && one.1.distance(other.1) < 0.01, "{name}: {one:?} {other:?}");
                }
            }
        }
    }
}
