//! The beams of a base's guns: the line that warns, how near it will come, and the beam itself, with the
//! steam where it meets the water. Dozens of these can be there at once, so all of them are in the one
//! mesh that everything else that glows is in.

use crate::Draw;
use crate::beacon;
use crate::combat::{Combat, Quads, side};
use crate::look::art_shows;
use crate::sim::{PLAYER, Sim, Team, step, vec3};
use crate::stemmed::{self, Contact};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    places::cape::{Beam, Weather},
};
use mech_sim::{FixtureKind, Place, Ray, TICKS_PER_SECOND, World};
use std::f32::consts::TAU;

/// Seconds a beam takes to close once it has burned.
const CLOSES: f32 = 0.16;
pub const LAMP: Vec3 = Vec3::new(5.0, 3.5, 1.7);

/// The beams as they were one tick ago, to draw between, and those that have just gone out.
#[derive(Resource, Default)]
pub struct Barrage {
    now: Vec<Ray>,
    before: Vec<Ray>,
    closing: Vec<(Ray, u32)>,
    last_tick: u32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Barrage>()
        .init_resource::<Weather>()
        .add_systems(FixedUpdate, record.after(step))
        .add_systems(Update, (tell_the_sea, boil.run_if(art_shows)).in_set(Draw::Effects));
}

fn record(sim: Res<Sim>, mut barrage: ResMut<Barrage>) {
    let barrage = &mut *barrage;
    let tick = sim.world.tick;
    if tick < barrage.last_tick {
        *barrage = Barrage::default();
    }
    barrage.last_tick = tick;
    std::mem::swap(&mut barrage.now, &mut barrage.before);
    barrage.now.clear();
    barrage.now.extend(sim.world.mission.iter().flat_map(|mission| &mission.rays));
    let burnt = |ray: &&Ray| ray.warning.is_none() && !barrage.now.iter().any(|now| now.gun == ray.gun);
    let gone: Vec<Ray> = barrage.before.iter().filter(burnt).copied().collect();
    barrage.closing.extend(gone.into_iter().map(|ray| (ray, tick)));
    barrage.closing.retain(|(_, since)| ((tick - since) as f32) < CLOSES * TICKS_PER_SECOND as f32);
}

fn kind(world: &World, ray: &Ray) -> Option<FixtureKind> {
    Some(world.fixtures().get(ray.gun.checked_sub(world.first_fixture())?)?.kind)
}

impl Barrage {
    /// Where a beam ends `part` of the way from the last tick to this one. It is the `nth` of its gun.
    fn end(&self, ray: &Ray, nth: usize, part: f32) -> Vec3 {
        let to = vec3(ray.to);
        let before = self.before.iter().filter(|before| before.gun == ray.gun).nth(nth);
        let was = before.map_or(to, |before| vec3(before.to));
        // From the water to something that stands in it, it jumps.
        let from = vec3(ray.from);
        if (was - from).normalize_or_zero().dot((to - from).normalize_or_zero()) > 0.995 && was.distance(to) < 400.0 {
            was.lerp(to, part)
        } else {
            to
        }
    }

    /// Every beam and warning, with where it ends in this frame.
    fn shown(&self, part: f32) -> impl Iterator<Item = (&Ray, Vec3)> {
        let mut nth = (usize::MAX, 0);
        self.now.iter().map(move |ray| {
            nth = if nth.0 == ray.gun { (ray.gun, nth.1 + 1) } else { (ray.gun, 0) };
            (ray, self.end(ray, nth.1, part))
        })
    }

    pub fn draw(&self, world: &World, part: f32, view: &Transform, glow: &mut Quads) {
        let me = world.unit(PLAYER);
        let (at, velocity) = (vec3(me.middle()), vec3(me.velocity));
        for (ray, to) in self.shown(part) {
            let (from, lamp) = (start(world, ray, part), kind(world, ray) == Some(FixtureKind::Lamp));
            match ray.warning {
                Some(left) => {
                    let left = left.to_num::<f32>();
                    warn(ray, from, to, left, lamp, view, glow);
                    if me.alive {
                        foretell(ray, from, to, left, lamp, at, velocity, view, glow);
                    }
                }
                None => burn(world, ray, from, to, 1.0, lamp, view, glow),
            }
        }
        for (ray, since) in &self.closing {
            let gone = ((world.tick - since) as f32 + part) / TICKS_PER_SECOND as f32;
            let left = (1.0 - gone / CLOSES).clamp(0.0, 1.0);
            let lamp = kind(world, ray) == Some(FixtureKind::Lamp);
            burn(world, ray, start(world, ray, part), vec3(ray.to), left, lamp, view, glow);
        }
    }
}

/// Where a beam begins. Some of the guns move.
fn start(world: &World, ray: &Ray, part: f32) -> Vec3 {
    let gun = ray.gun.checked_sub(world.first_fixture()).and_then(|gun| world.fixtures().get(gun));
    let moves = gun.map_or(Vec3::ZERO, |gun| vec3(gun.velocity));
    vec3(ray.from) - moves * (1.0 - part) / TICKS_PER_SECOND as f32
}

fn hot(lamp: bool) -> Vec3 {
    if lamp { LAMP } else { side(Team::Foe).hot }
}

/// Places along a line, close together where it goes by the eye.
pub(crate) fn along(from: Vec3, to: Vec3, eye: Vec3) -> impl Iterator<Item = Vec3> {
    const STEPS: [f32; 19] = [
        -9_000.0, -3_600.0, -1_500.0, -640.0, -280.0, -130.0, -62.0, -28.0, -10.0, 0.0, 10.0, 28.0, 62.0, 130.0, 280.0, 640.0,
        1_500.0, 3_600.0, 9_000.0,
    ];
    let long = from.distance(to).max(0.01);
    let way = (to - from) / long;
    let near = (eye - from).dot(way).clamp(0.0, long);
    let between = STEPS.into_iter().map(move |step| near + step).filter(move |at| *at > 0.5 && *at < long - 0.5);
    std::iter::once(0.0).chain(between).chain([long]).map(move |at| from + way * at)
}

/// A band that is never thinner on the screen than `least`, as a share of how far off it is.
pub(crate) fn band(line: &[Vec3], half: f32, least: f32, color: Vec4, view: &Transform, glow: &mut Quads) {
    let points: Vec<_> = line
        .iter()
        .map(|at| {
            let far = at.distance(view.translation);
            let half = half.max(far * least);
            // Right in front of the eye it would be all there is to see.
            (*at, half, color * (far / (half * 3.0)).min(1.0))
        })
        .collect();
    glow.band(&points, 0.35, view);
}

/// The line that shows where it will burn: thin while it follows its target, and bright once it stands still.
fn warn(ray: &Ray, from: Vec3, to: Vec3, left: f32, lamp: bool, view: &Transform, glow: &mut Quads) {
    let line: Vec<Vec3> = along(from, to, view.translation).collect();
    let color = hot(lamp).extend(1.0);
    let near = 1.0 - left;
    if ray.fixed {
        band(&line, 1.1, 0.0032, color * 0.34, view, glow);
        band(&line, 0.36, 0.0011, Vec4::new(5.0, 2.6, 1.8, 1.0), view, glow);
    } else {
        band(&line, 0.3, 0.0011, color * (0.16 + 0.3 * near), view, glow);
    }
    // The gun fills with light, which can be seen from the far end of the crossing.
    let far = from.distance(view.translation);
    let big = (if lamp { 26.0 } else { 6.0_f32 }).max(far * 0.0042) * (0.4 + 0.9 * near);
    glow.spot(from, big * 2.2, view, color * (0.2 + 0.5 * near));
    glow.spot(from, big * 0.8, view, Vec4::splat(1.2 + 3.4 * near));
    if to.y < 2.0 && !ray.fixed {
        return;
    }
    glow.spot(to, 5.0 + 5.0 * near, view, color * 0.4);
}

/// Shows what of it matters to the player: where it will be when they get there, in a ring that closes until it
/// burns, and for one that sweeps, how it will go across.
fn foretell(
    ray: &Ray,
    from: Vec3,
    to: Vec3,
    left: f32,
    lamp: bool,
    at: Vec3,
    velocity: Vec3,
    view: &Transform,
    glow: &mut Quads,
) {
    let way = (to - from).normalize_or(Vec3::Z);
    // As long as a warning lasts is how far ahead of the player the guns aim.
    let ahead = at + velocity * left * if lamp { 2.5 } else { 1.25 };
    let reach = (ahead - from).dot(way).clamp(0.0, from.distance(to));
    let there = from + way * reach;
    let color = hot(lamp).extend(1.0);
    let ends = vec3(ray.ends);
    if ends.distance(to) > 1.0 {
        // A band at the height it will come at, with marks that run the way it will go.
        let other = from + (ends - from).normalize_or(way) * reach;
        let half = ray.radius.to_num::<f32>();
        let strong = if ray.fixed { 0.62 } else { 0.14 + 0.2 * (1.0 - left) };
        let line: Vec<Vec3> = (0..=10).map(|step| there.lerp(other, step as f32 / 10.0)).collect();
        band(&line, half, 0.0012, color * strong * 0.6, view, glow);
        let run = (1.0 - left) * 5.0 % 1.0;
        for step in 0..6 {
            let share = (step as f32 + run) / 6.0;
            let mark = there.lerp(other, share);
            glow.spot(mark, half * 2.4, view, color * strong * (1.0 - share * 0.6));
        }
        return;
    }
    if there.distance(ahead) > 70.0 {
        return;
    }
    let radius = 6.0 + 30.0 * left;
    let color = if ray.fixed { Vec4::new(5.0, 2.8, 2.0, 1.0) } else { color * (0.3 + 0.5 * (1.0 - left)) };
    ring(there, radius, view, color, glow);
}

fn ring(at: Vec3, radius: f32, view: &Transform, color: Vec4, glow: &mut Quads) {
    const PIECES: usize = 24;
    let (right, up) = (view.right() * radius, view.up() * radius);
    let line: Vec<Vec3> = (0..=PIECES)
        .map(|piece| {
            let (sin, cos) = (piece as f32 / PIECES as f32 * std::f32::consts::TAU).sin_cos();
            at + right * cos + up * sin
        })
        .collect();
    band(&line, 0.5, 0.0019, color, view, glow);
}

/// The beam: a white middle in a color, as wide as what it hits. `left` closes it.
#[allow(clippy::too_many_arguments)]
fn burn(world: &World, ray: &Ray, from: Vec3, to: Vec3, left: f32, lamp: bool, view: &Transform, glow: &mut Quads) {
    let tick = world.tick;
    // A shield in its way ends it.
    let shield = world.shield_on(world.side(ray.gun), ray.from, ray.to - ray.from);
    let to = shield.map_or(to, |(share, _)| vec3(ray.from + (ray.to - ray.from).scaled(share)));
    let line: Vec<Vec3> = along(from, to, view.translation).collect();
    // Every other tick it is a little wider.
    let flicker = 1.0 + 0.07 * ((tick * 5 + ray.gun as u32 * 3) as f32).sin();
    // The first moment of it is the widest.
    let opens = 1.0 + 0.7 * ((ray.left.to_num::<f32>() - 0.8) / 0.2).clamp(0.0, 1.0);
    let half = ray.radius.to_num::<f32>() * left * flicker * opens;
    let color = hot(lamp).extend(1.0);
    band(&line, half * if lamp { 3.2 } else { 5.0 }, 0.0085 * left, color * 0.13 * left, view, glow);
    band(&line, half * 1.9, 0.0036 * left, color * 0.6, view, glow);
    band(&line, half * 0.45, 0.0012 * left, Vec4::splat(6.0), view, glow);
    let far = from.distance(view.translation);
    let big = (half * 5.0).max(far * 0.0085 * left);
    glow.spot(from, big * 1.8, view, color * 0.7 * left);
    glow.spot(from, big * 0.8, view, Vec4::splat(5.0) * left);
    if let Some((_, whose)) = shield {
        let way = (to - from).normalize_or(Vec3::NEG_Z);
        let (hot, shield) = (hot(lamp), Vec3::new(0.7, 1.4, 2.4));
        let contact = Contact { at: to, way, half: half.max(0.8), wide: 9.0, hot, shield, left, mine: whose == PLAYER };
        stemmed::splash(&contact, tick as f32 / TICKS_PER_SECOND as f32, view, glow);
    } else if ray.lands {
        let big = (half * 5.0).max(to.distance(view.translation) * 0.006 * left);
        glow.spot(to, big * 1.8, view, color * 0.55 * left);
        glow.spot(to, big * 0.7, view, Vec4::splat(4.5) * left);
    }
}

/// Light that streams into the shaft in the face of what falls, on the edges of where the great shot is good for
/// anything. It shows whoever has the cannon where to go, and is gone once that is there.
pub fn lane(world: &World, part: f32, view: &Transform, glow: &mut Quads) {
    /// How wide the shaft is from its middle, how far the light reaches, and how steeply it opens out: as the
    /// simulation has it in great_shot.rs.
    const SHAFT: f32 = 150.0;
    const FAR: f32 = 2_800.0;
    const OPENS: f32 = 0.194;
    let Some(mission) = &world.mission else { return };
    let heart = mission.fixtures.iter().find(|fixture| fixture.kind == FixtureKind::Heart && fixture.standing());
    let Some(heart) = heart.filter(|_| mission.shot.burning == 0 && !world.lined_up()).map(|heart| vec3(heart.muzzle())) else {
        return;
    };
    let clock = (world.tick as f32 + part) / TICKS_PER_SECOND as f32;
    let color = Vec3::new(2.6, 1.0, 0.22);
    for edge in 0..12 {
        let (sin, cos) = (edge as f32 / 12.0 * TAU).sin_cos();
        let at = |far: f32| {
            let out = SHAFT.max(far * OPENS);
            heart + Vec3::new(cos * out, sin * out, -far)
        };
        // One dash after another runs in along each.
        for dash in 0..5 {
            let run = (clock * 0.55 + dash as f32 / 5.0 + edge as f32 * 0.382).fract();
            let (head, tail) = (FAR * (1.0 - run) + 420.0, FAR * (1.0 - run) + 700.0);
            let strong = (run * 5.0).min(1.0) * (0.35 + 0.65 * run);
            let points = [(at(tail), 1.2, (color * 0.0).extend(1.0)), (at(head), 2.6, (color * strong).extend(1.0))];
            glow.band(&points, 0.05, view);
        }
    }
}

/// The great shot: light that gathers at the muzzle, and then the beam, wider than a mech is tall.
pub fn great_shot(world: &World, from: Vec3, part: f32, view: &Transform, glow: &mut Quads) {
    let Some(mission) = &world.mission else { return };
    let shot = &mission.shot;
    let color = side(Team::Own).hot.extend(1.0);
    let clock = (world.tick as f32 + part) / TICKS_PER_SECOND as f32;
    if let Some((_, to, hits)) = shot.line {
        let to = vec3(to);
        // It opens at once, burns, and closes at the end.
        let left = shot.burning as f32 / TICKS_PER_SECOND as f32;
        let wide = (left / 0.25).min(1.0) * (1.0 + 0.09 * (clock * 47.0).sin() + 0.05 * (clock * 91.0).sin());
        let line: Vec<Vec3> = along(from, to, view.translation).collect();
        // Narrow at the muzzle, or it would hide all that is ahead.
        let drawn = |half: f32, color: Vec4, glow: &mut Quads| {
            let points: Vec<_> =
                line.iter().map(|at| (*at, half * wide * (0.12 + at.distance(from) / 170.0).min(1.0), color)).collect();
            glow.band(&points, 0.35, view);
        };
        drawn(96.0, color * 0.16, glow);
        drawn(46.0, color * 0.7, glow);
        drawn(20.0, Vec4::splat(7.0), glow);
        // Knots of light run down it.
        let long = from.distance(to).max(1.0);
        for knot in 0..14 {
            let share = (knot as f32 / 14.0 + clock * 1.9).fract();
            if share * long > 90.0 {
                glow.spot(from.lerp(to, share), 48.0 * wide, view, color * 0.8);
            }
        }
        glow.spot(from, 11.0 * wide, view, color * 1.4);
        glow.spot(from, 5.0 * wide, view, Vec4::splat(6.0));
        if hits {
            glow.spot(to, 300.0 * wide, view, color * 0.5);
            glow.spot(to, 90.0 * wide, view, Vec4::splat(5.0));
        }
        return;
    }
    let full = shot.charge.to_num::<f32>();
    if full <= 0.0 {
        return;
    }
    let ready = full >= 1.0;
    let beat = if ready { 1.0 + 0.16 * (clock * 26.0).sin() } else { 1.0 };
    glow.spot(from, (2.5 + 9.0 * full) * beat, view, color * (0.5 + 0.9 * full));
    glow.spot(from, (0.8 + 3.2 * full) * beat, view, Vec4::splat(3.0 + 4.0 * full));
    // Light is drawn in from all round, faster and faster.
    for spoke in 0..18 {
        let turn = spoke as f32 * 2.399;
        let run = (clock * (1.1 + 1.6 * full) + spoke as f32 * 0.37).fract();
        let (sin, cos) = turn.sin_cos();
        let out = view.right() * cos + view.up() * sin + view.forward() * (turn * 1.7).sin() * 0.6;
        let (head, tail) = ((1.0 - run) * 34.0 + 2.0, (1.0 - run) * 34.0 + 5.0 + 9.0 * full);
        let points = [(from + out * tail, 0.05, color * 0.0), (from + out * head, 0.3 + 0.3 * full, color * (0.3 + full) * run)];
        glow.band(&points, 0.05, view);
    }
    // A thread shows where it will go.
    let far = from + vec3(shot.way) * 2_600.0;
    let line: Vec<Vec3> = along(from, far, view.translation).collect();
    band(&line, 0.2 + 0.5 * full, 0.0008 + 0.0008 * full, color * (0.1 + 0.5 * full), view, glow);
}

/// The sea mirrors the beams that burn nearest to the camera.
fn tell_the_sea(
    sim: Res<Sim>,
    shown: Res<crate::sim::Shown>,
    barrage: Res<Barrage>,
    fixed: Res<Time<Fixed>>,
    view: Single<&Transform, With<crate::camera::ChaseCamera>>,
    mut weather: ResMut<Weather>,
) {
    if sim.place() != Place::Cape {
        return;
    }
    weather.player = shown.player().position;
    let burning = barrage.shown(fixed.overstep_fraction()).filter(|(ray, _)| ray.warning.is_none());
    let beams = burning.map(|(ray, to)| Beam {
        from: vec3(ray.from),
        to,
        bright: 1.0,
        lamp: kind(&sim.world, ray) == Some(FixtureKind::Lamp),
    });
    let mut beams: Vec<Beam> = beams.collect();
    let off = |beam: &Beam| {
        let way = beam.to - beam.from;
        let share = ((view.translation - beam.from).dot(way) / way.length_squared().max(1.0)).clamp(0.0, 1.0);
        (beam.from + way * share).distance_squared(view.translation)
    };
    beams.extend(beacon::mirrored(&sim.world, fixed.overstep_fraction(), weather.player));
    beams.sort_by(|a, b| off(a).total_cmp(&off(b)));
    weather.beams = beams;
}

/// Water goes up in steam along the line that a beam draws over it.
fn boil(
    sim: Res<Sim>,
    barrage: Res<Barrage>,
    view: Single<&Transform, With<crate::camera::ChaseCamera>>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
    mut last: Local<u32>,
    mut dice: Local<Option<Dice>>,
) {
    /// Further off than this it would not be seen.
    const FAR: f32 = 2_600.0;
    let tick = sim.world.tick;
    if std::mem::replace(&mut *last, tick) == tick {
        return;
    }
    let dice = dice.get_or_insert(Dice(77));
    let born = fx.now;
    let burning = barrage.now.iter().filter(|ray| ray.warning.is_none() && ray.lands && ray.to.y < 1);
    let mut lights = 0;
    for ray in burning {
        let at = vec3(ray.to);
        let far = at.distance(view.translation);
        if far > FAR {
            continue;
        }
        let lamp = kind(&sim.world, ray) == Some(FixtureKind::Lamp);
        let big = if lamp { 3.0 } else { 1.0 } * (1.0 + far / 900.0);
        // Less of it the further off, where it is also larger.
        if dice.unit() > 1.3 - far / FAR {
            continue;
        }
        let steam = Puff {
            kind: Kind::Smoke,
            born,
            life: dice.range(0.9, 1.7),
            at: at + dice.ball() * Vec3::new(3.0, 0.5, 3.0) * big,
            velocity: Vec3::new(dice.spread(7.0), dice.range(24.0, 44.0), dice.spread(7.0)) * big.sqrt(),
            drag: 1.6,
            size: Vec2::new(2.6, dice.range(8.0, 13.0)) * big,
            color: Vec3::new(0.5, 0.52, 0.53) + hot(lamp) * 0.05,
            hide: 0.55,
            seed: dice.unit(),
            weight: 6.0,
        };
        fx.puff(steam);
        for _ in 0..2 {
            fx.puff(Puff {
                kind: Kind::Streak,
                life: dice.range(0.4, 0.9),
                velocity: Vec3::new(dice.spread(34.0), dice.range(30.0, 66.0), dice.spread(34.0)) * big.sqrt(),
                size: Vec2::new(0.3, 0.12) * big,
                color: hot(lamp) * 0.5 + 0.8,
                hide: 0.2,
                weight: 46.0,
                drag: 0.5,
                at,
                ..steam
            });
        }
        if lights < 2 {
            lights += 1;
            combat.flash(at + Vec3::Y * 6.0, hot(lamp).normalize(), 1.6e8 * big, 0.06);
        }
    }
}
