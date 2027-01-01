//! The storm over Hearthside as it is drawn: tells the art what the simulation's snow, shield and bunker are doing between two
//! ticks, throws up the powder, the clods, the steam and the light of all of it, and has what the camera shows of it by
//! itself. What lies on mechs and what they sweep away is in mantle.rs.

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::cinema::{self, Plays, Scenery, Shot, smooth};
use crate::dust::Dust;
use crate::look::{Look, Style};
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    mantle::Mantle,
    mech::Mech as Body,
    places::hearthside::{BUNKER, FALLS, SHIELD, Shield, Storm, wind},
};
use mech_sim::{Blizzard, EventKind, Gaze, Outcome, Place, StormPart as Part, TICKS_PER_SECOND, Whiteout, World, hearthside};
use std::f32::consts::{PI, TAU};

/// What a gust throws about.
const POWDER: Vec3 = Vec3::new(0.62, 0.7, 0.8);
const HOT: Vec3 = Vec3::new(1.0, 0.42, 0.1);
const COLD: Vec3 = Vec3::new(0.4, 0.72, 1.0);
/// How fast the wind is in metres a second, at its weakest and at its hardest.
const WIND: (f32, f32) = (17.0, 46.0);
/// Seconds in which the player's mech lies under the snow at the start, if nobody moves it, and how long it is looked at.
const BURIED: f32 = 2.5;
const OPENING: f32 = 5.0;
/// Seconds from the third crack until the shield breaks, in which it does, until the warm ring sets out, and how fast that is.
const BREAKS: f32 = 1.15;
const BREAKS_FOR: f32 = 1.7;
const THAWS: f32 = 1.5;
const RUNS: f32 = 300.0;
/// Seconds from the end to the words about it.
pub const ENDS: f32 = 10.0;
const LAST_SHOT: f32 = 7.8;
/// Gratings are this far apart along the street. places/hearthside.rs in mech-art has the same.
const GRATINGS: f32 = 64.0;

#[derive(Resource)]
struct Weather {
    /// How far the wind has carried what is in it.
    blown: Vec3,
    /// Seconds of it so far, and how hard it blows.
    clock: f32,
    hard: f32,
    /// Where the eye was in the last frame.
    eye: Option<Vec3>,
    /// What there was to hit in this tick and in the one before, and which kind of thing that is.
    mark: Option<(u32, f32, Vec3, Vec3)>,
    /// What last fed the shield, and when.
    fed: Option<(Vec3, f32)>,
    /// How hard the shield was just hit, from 0 to 1. It goes down by itself.
    struck: f32,
    /// How bright the city's lights are.
    lamps: f32,
    /// Seconds until more steam comes up.
    steams: f32,
    last_tick: u32,
    dust: Dust,
}

pub fn plugin(app: &mut App) {
    let dust = Dust { tint: POWDER, dice: Dice(301) };
    app.insert_resource(Weather {
        blown: Vec3::ZERO,
        clock: 0.0,
        hard: 0.6,
        eye: None,
        mark: None,
        fed: None,
        struck: 0.0,
        lamps: 0.8,
        steams: 0.0,
        last_tick: 0,
        dust,
    })
    .add_systems(Update, tell.before(Draw::Art).before(Draw::Effects).before(Draw::Camera).run_if(is_here))
    .add_systems(Update, (stir, drift).chain().in_set(Draw::Effects).run_if(is_here));
}

fn is_here(sim: Res<Sim>) -> bool {
    sim.place() == Place::Hearthside
}

fn seconds(ticks: f32) -> f32 {
    ticks / TICKS_PER_SECOND as f32
}

/// Whether the player's mech still lies under the snow: until they move, and not for long.
fn is_buried(world: &World, tick: f32) -> bool {
    let at = vec3(world.mechs[PLAYER].position);
    world.whiteout().is_some() && seconds(tick) < BURIED && at.distance(vec3(world.arena.spawns[0].0)) < 1.5
}

/// Where everybody lies who was left here, and whether they still do.
fn mounds(world: &World, tick: f32) -> Vec<(Vec3, bool)> {
    let me = (vec3(world.arena.spawns[0].0), is_buried(world, tick));
    let troops = world.battle.iter().flat_map(|battle| &battle.troops).filter(|troop| troop.side == 1);
    // Whoever stands in the open still once it is over isn't covered again.
    let over = world.whiteout().is_none_or(|storm| !storm.is_shut());
    std::iter::once(me).chain(troops.map(|troop| (vec3(troop.position), troop.alive() && troop.sleeps() && !over))).collect()
}

/// How the shield is, `now` ticks into the fight.
fn shield(world: &World, storm: &Whiteout, weather: &Weather, now: f32, part: f32) -> Option<Shield> {
    let cracked = storm.cracked.map(|tick| seconds(now - tick as f32));
    let gone = if storm.is_shut() { 0.0 } else { cracked.map_or(1.0, |since| ((since - BREAKS) / BREAKS_FOR).clamp(0.0, 1.0)) };
    if gone >= 1.0 {
        return None;
    }
    let middle = vec3(hearthside::BUNKER);
    let way = |at: Vec3| (at - middle).normalize_or(Vec3::Z);
    let mut state = Vec4::ZERO;
    let mut mark = Vec3::Z;
    if let (Some(target), Some((_, since, before, at))) = (world.bunker_target(), weather.mark) {
        let kind = match storm.part {
            Part::Patch => 1.0,
            Part::Eye => 2.0,
            _ => 3.0,
        };
        // The light burns on for a while after it can be hit.
        let open = if target.open || storm.gaze == Gaze::Burns { 1.0 } else { 0.0 };
        state = Vec4::new(kind, target.ripe.to_num::<f32>(), open, since);
        mark = way(before.lerp(at, part));
    }
    // It draws breath until the eye opens, and the harder the less time is left.
    let breath = match storm.part {
        Part::Eye | Part::Light => state.y * state.y,
        _ => 0.35 + 0.35 * (weather.clock * 0.9).sin(),
    };
    // A hit is as new as it is. Before the last there is none.
    let scars = [0, 1, 2].map(|nth| {
        let hit = nth < usize::from(storm.cracks);
        let newest = nth + 1 == usize::from(storm.cracks);
        let since = if newest { cracked.unwrap_or(60.0) } else { 60.0 };
        way(vec3(storm.scars[nth])).extend(if hit { since.max(0.0) } else { -1.0 })
    });
    Some(Shield {
        ball: middle.extend(SHIELD),
        mark: mark.extend(world.tuning.white_mark.to_num()),
        state,
        life: Vec4::new(weather.clock, breath, weather.struck, gone),
        scars,
        fed: weather.fed.map_or(Vec4::NEG_ONE, |(at, when)| way(at).extend(weather.clock - when)),
    })
}

/// What the art has to know in this frame.
fn tell(
    time: Res<Time>,
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    camera: Single<&Transform, With<ChaseCamera>>,
    mut weather: ResMut<Weather>,
    mut storm: ResMut<Storm>,
) {
    let (world, weather) = (&sim.world, &mut *weather);
    let step = time.delta_secs();
    let part = fixed.overstep_fraction();
    let now = world.tick as f32 - 1.0 + part;
    if world.tick < weather.last_tick {
        (weather.fed, weather.mark, weather.struck) = (None, None, 0.0);
    }
    weather.clock += step;
    weather.struck *= (-step * 3.0).exp();

    // Two gusts that are never in step, and every now and then one on top.
    let t = weather.clock;
    let gust = 0.5 + 0.26 * (t * 0.37).sin() + 0.16 * (t * 0.83 + 1.0).sin() + 0.2 * (t * 0.17 + 2.0).sin().max(0.0).powi(4);
    let over = world.whiteout().filter(|storm| !storm.is_shut()).and_then(|storm| storm.cracked);
    let since = over.map(|tick| seconds(now - tick as f32).max(0.0));
    let calms = since.map_or(0.0, |since| smooth((since - THAWS) / 5.0));
    // Up at the bunker it is clearer, so that what there is to hit is seen from far enough off.
    let near_it = world.whiteout().is_some_and(|storm| storm.part >= Part::Patch);
    let hard = gust.clamp(0.0, 1.0) * if near_it { 0.5 } else { 1.0 } * (1.0 - calms);
    weather.hard += (hard - weather.hard) * (1.0 - (-step * 1.6).exp());
    let speed = WIND.0.lerp(WIND.1, weather.hard) * (1.0 - 0.9 * calms);
    let velocity = wind() * speed - Vec3::Y * (5.5 - 3.5 * calms);
    weather.blown += velocity * step;

    // How the flakes pass whoever looks. After a cut they don't.
    let eye = camera.translation;
    let moves = weather.eye.filter(|was| was.distance(eye) < 30.0).map_or(Vec3::ZERO, |was| (eye - was) / step.max(1e-3));
    weather.eye = Some(eye);

    if let Some(target) = world.bunker_target() {
        let at = vec3(target.at);
        let which = world.whiteout().map_or(0, |storm| (storm.part as u32) << 16 | u32::from(storm.breath));
        weather.mark = Some(match weather.mark {
            Some((was, since, before, last)) if was == which => {
                let (before, last) = if world.tick == weather.last_tick { (before, last) } else { (last, at) };
                (was, since + step, before, last)
            }
            _ => (which, 0.0, at, at),
        });
    } else {
        weather.mark = None;
    }
    weather.last_tick = world.tick;

    // It starves the city of its light, and gives it back.
    let warm = since.map_or(0.0, |since| smooth((since - THAWS) / 4.0));
    weather.lamps = (0.72 + 0.05 * (t * 7.3).sin() * (t * 1.9).sin()).lerp(1.35, warm);

    storm.blown = weather.blown;
    storm.hard = weather.hard;
    storm.passes = velocity - moves;
    storm.thaw = since.filter(|since| *since > THAWS).map(|since| SHIELD * 0.5 + RUNS * (since - THAWS));
    storm.open = since.map_or(0.0, |since| ((since - THAWS) / 9.5).clamp(0.0, 1.0));
    storm.morning = since.map_or(0.0, |since| smooth((since - 2.2) / 6.0));
    storm.hot = match since {
        Some(since) => 0.9 * (1.0 - smooth((since - BREAKS) / 2.0)) + 1.2 * (-since * 2.0).exp() + 2.6 * shaft(since),
        None => 0.55 + 0.1 * (t * 0.9).sin(),
    };
    storm.lamps = weather.lamps;
    storm.shield = match world.whiteout() {
        Some(whiteout) => shield(world, whiteout, weather, now, part),
        // Nobody fights here: it is only looked at.
        None => Some(Shield {
            ball: BUNKER.extend(SHIELD),
            life: Vec4::new(t, 0.5, 0.0, 0.0),
            scars: [Vec4::NEG_ONE; 3],
            fed: Vec4::NEG_ONE,
            ..default()
        }),
    };
    storm.shelves.clear();
    storm.mounds.clear();
    storm.rings.clear();
    if let Some(whiteout) = world.whiteout() {
        storm.shelves.extend(whiteout.shelves.iter().map(|shelf| shelf.broke.map(|broke| seconds(now - broke as f32).max(0.0))));
        storm.mounds = mounds(world, now);
        let ring = |ring: &mech_sim::Shiver| {
            let (at, grows) = (ring.radius().to_num::<f32>(), 115.0 / TICKS_PER_SECOND as f32);
            (at + grows * (part - 1.0), ring.left().to_num())
        };
        storm.rings.extend(whiteout.shivers.iter().map(ring));
    }
    // What lies on mechs goes as well.
    // (mantle.rs melts it by what is left here.)
}

impl Weather {
    fn smoke(&mut self, fx: &mut Fx, at: Vec3, velocity: Vec3, size: [f32; 2], life: f32, color: Vec3, hide: f32) {
        let dice = &mut self.dust.dice;
        fx.puff(Puff {
            kind: Kind::Smoke,
            born: fx.now,
            life: life * dice.range(0.75, 1.25),
            at,
            velocity,
            drag: 1.3,
            size: Vec2::from(size) * dice.range(0.8, 1.2),
            color: color * dice.range(0.85, 1.12),
            hide,
            seed: dice.unit(),
            weight: 0.0,
        });
    }

    fn sparks(&mut self, fx: &mut Fx, at: Vec3, way: Vec3, many: usize, hard: f32, color: Vec3) {
        let dice = &mut self.dust.dice;
        for _ in 0..many {
            let velocity = (way + dice.ball() * 0.9) * hard * dice.range(0.35, 1.0);
            fx.puff(Puff {
                kind: Kind::Streak,
                born: fx.now,
                life: dice.range(0.5, 1.5),
                at: at + dice.ball() * 3.0,
                velocity,
                drag: 0.9,
                size: Vec2::new(0.3, 0.1),
                color: color * dice.range(3.0, 7.0),
                hide: 0.0,
                seed: dice.unit(),
                weight: 26.0,
            });
        }
    }

    fn flash(&mut self, fx: &mut Fx, at: Vec3, size: f32, color: Vec3, life: f32) {
        for (kind, size, bright) in [(Kind::Star, size, 1.0), (Kind::Glow, size * 2.2, 0.5)] {
            fx.puff(Puff {
                kind,
                born: fx.now,
                life,
                at,
                velocity: Vec3::ZERO,
                drag: 0.0,
                size: Vec2::new(size, size * 1.3),
                color: color * bright,
                hide: 0.0,
                seed: self.dust.dice.unit(),
                weight: 0.0,
            });
        }
    }

    /// Somebody throws off what lies on them: powder up and out, and lumps that fly.
    fn burst(&mut self, fx: &mut Fx, loose: &mut Loose, at: Vec3, wide: f32) {
        let many = (wide * 1.5) as usize;
        for index in 0..many {
            let turn = (index as f32 + self.dust.dice.unit()) / many as f32 * TAU;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let up = self.dust.dice.range(0.15, 1.5);
            let velocity = (out + Vec3::Y * up) * self.dust.dice.range(9.0, 21.0) * (wide / 10.0).sqrt();
            self.smoke(
                fx,
                at + out * wide * 0.45 + Vec3::Y * wide * 0.4 * up,
                velocity,
                [wide * 0.3, wide * 1.05],
                1.5,
                POWDER,
                0.55,
            );
            for _ in 0..4 {
                let dice = &mut self.dust.dice;
                let fast = (out + Vec3::Y * dice.range(0.5, 2.0) + dice.ball() * 0.4) * dice.range(9.0, 24.0);
                let from = at + out * wide * 0.4 + Vec3::Y * dice.range(0.2, 1.0) * wide;
                loose.throw(Thing::Clod, from, fast, dice.range(0.25, 0.85) * (wide / 10.0).sqrt(), false, fx.now);
            }
        }
    }
}

/// What happens is seen to.
fn stir(
    (sim, shown, look): (Res<Sim>, Res<Shown>, Res<Look>),
    mut happened: MessageReader<Happened>,
    mut weather: ResMut<Weather>,
    mut mantle: ResMut<Mantle>,
    (mut fx, mut loose): (ResMut<Fx>, ResMut<Loose>),
    bodies: Query<&Body>,
    storm: Res<Storm>,
    mut was_buried: Local<bool>,
) {
    if look.shown != Style::Art {
        happened.clear();
        return;
    }
    mantle.stays = storm.thaw.map_or(1.0, |far| 1.0 - smooth((far - SHIELD - 60.0) / 500.0));
    let weather = &mut *weather;
    let (fx, loose, world) = (&mut *fx, &mut *loose, &sim.world);
    // Out from under it.
    let buried = storm.mounds.first().is_some_and(|mound| mound.1);
    if std::mem::replace(&mut *was_buried, buried) && !buried && world.tick > 1 {
        let me = shown.player().position;
        weather.burst(fx, loose, me, 21.0);
        if let Some(body) = bodies.iter().find(|body| body.at.distance(me) < 4.0) {
            mantle.shake(body, Vec3::Y * 14.0, 0.2);
        }
        mantle.clear(me.with_y(0.0), 15.0, 1.0, 0.8);
    }
    let shelf_at = |shelf: usize| world.whiteout().and_then(|storm| storm.shelves.get(shelf)).copied();
    for Happened(event) in happened.read() {
        let EventKind::InTheStorm(what) = event.kind else { continue };
        match what {
            Blizzard::Wakes => {
                let at = vec3(world.unit(event.mech).position);
                weather.burst(fx, loose, at, 10.0);
                mantle.clear(at.with_y(0.0), 8.0, 0.9, 0.0);
            }
            Blizzard::SnowBreaks { shelf } => {
                let Some(shelf) = shelf_at(shelf) else { continue };
                let (at, out) = (vec3(shelf.at), Vec3::X * -shelf.side as f32);
                for index in 0..11 {
                    let along = Vec3::Z * (index as f32 - 5.0) * 5.2;
                    let velocity = out * weather.dust.dice.range(2.0, 11.0) + Vec3::Y * weather.dust.dice.range(-6.0, 7.0);
                    weather.smoke(fx, at + along + out * 4.0, velocity, [4.0, 15.0], 1.6, POWDER, 0.55);
                }
            }
            Blizzard::SnowLands { shelf } => {
                let Some(shelf) = shelf_at(shelf) else { continue };
                let at = vec3(shelf.below());
                let out = Vec3::X * -shelf.side as f32;
                // It goes out over the street in a wall of powder.
                for index in 0..34 {
                    let dice = &mut weather.dust.dice;
                    let turn = (index as f32 + dice.unit()) / 34.0 * TAU;
                    let round = Vec3::new(turn.cos(), 0.0, turn.sin());
                    let velocity = (round + out * 0.5) * dice.range(24.0, 52.0) + Vec3::Y * dice.range(2.0, 15.0);
                    let from = at + round * Vec3::new(19.0, 0.0, 21.0) + Vec3::Y * dice.range(1.0, 6.0);
                    weather.smoke(fx, from, velocity, [9.0, 31.0], 2.5, POWDER, 0.62);
                }
                for _ in 0..30 {
                    let dice = &mut weather.dust.dice;
                    let off = Vec3::new(dice.spread(20.0), dice.range(2.0, 7.0), dice.spread(23.0));
                    let fast = off.with_y(0.0) * dice.range(0.4, 1.3) + Vec3::Y * dice.range(8.0, 27.0);
                    loose.throw(Thing::Clod, at + off, fast, dice.range(0.4, 1.5), false, fx.now);
                }
            }
            Blizzard::Opens { at } => weather.flash(fx, vec3(at), 34.0, Vec3::new(5.0, 3.2, 1.5), 0.3),
            Blizzard::Holds { at } => weather.flash(fx, vec3(at), 40.0, Vec3::new(5.0, 4.6, 3.6), 0.32),
            Blizzard::Feeds { at } => {
                weather.fed = Some((vec3(at), weather.clock));
                weather.flash(fx, vec3(at), 16.0, COLD * 2.0, 0.25);
            }
            Blizzard::Shivers => {
                weather.struck = weather.struck.max(0.5);
                for index in 0..30 {
                    let turn = index as f32 / 30.0 * TAU;
                    let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                    weather.smoke(fx, BUNKER + out * (SHIELD + 3.0) + Vec3::Y * 2.0, out * 95.0, [6.0, 20.0], 1.3, POWDER, 0.5);
                }
            }
            Blizzard::Cracks { nth, at } => {
                let at = vec3(at);
                let out = (at - BUNKER).normalize_or(Vec3::Z);
                weather.struck = 1.0;
                weather.flash(fx, at + out * 3.0, 70.0, Vec3::new(8.0, 5.0, 2.4), 0.45);
                weather.sparks(fx, at, out, 70, 120.0, HOT);
                weather.sparks(fx, at, out, 40, 80.0, COLD);
                for _ in 0..16 {
                    let dice = &mut weather.dust.dice;
                    let velocity = (out + dice.ball() * 0.6) * dice.range(25.0, 70.0);
                    weather.smoke(fx, at + out * 4.0, velocity, [5.0, 26.0], 2.2, Vec3::new(0.95, 0.72, 0.56), 0.4);
                }
                for _ in 0..22 {
                    let dice = &mut weather.dust.dice;
                    let fast = (out + dice.ball() * 0.8 + Vec3::Y * 0.3) * dice.range(25.0, 75.0);
                    loose.throw(Thing::Splinter, at + dice.ball() * 5.0, fast, dice.range(1.0, 3.4), false, fx.now);
                }
                if nth == 3 {
                    mantle.clear(BUNKER, SHIELD + 30.0, 1.0, 0.7);
                }
            }
        }
    }
}

/// What goes on all the time: steam over the gratings, the hem of the rings, the fire the shield goes up in, and how all of
/// it ends.
fn drift(
    (time, sim, look): (Res<Time>, Res<Sim>, Res<Look>),
    camera: Single<&Transform, With<ChaseCamera>>,
    mut weather: ResMut<Weather>,
    (mut fx, mut loose): (ResMut<Fx>, ResMut<Loose>),
    storm: Res<Storm>,
    mut broke: Local<bool>,
) {
    let step = time.delta_secs();
    if look.shown != Style::Art || step == 0.0 {
        return;
    }
    let (weather, fx) = (&mut *weather, &mut *fx);
    let eye = camera.translation;
    weather.steams -= step;
    if weather.steams < 0.0 {
        weather.steams = 0.055;
        // One of those that are near, and lean in the wind as they rise.
        let nth = (weather.dust.dice.range(-1.0, 5.0) + 0.5).floor();
        let ahead = camera.forward().z.signum();
        let z = ((eye.z / GRATINGS).round() + nth * ahead) * GRATINGS;
        if (-800.0..1_780.0).contains(&z) && eye.x.abs() < 250.0 && eye.y < 220.0 {
            let dice = &mut weather.dust.dice;
            let at = Vec3::new(dice.spread(2.8), 0.5, z + dice.spread(14.0));
            let velocity = Vec3::Y * dice.range(7.0, 13.0) + wind() * (3.0 + 11.0 * weather.hard);
            let warm = Vec3::new(0.62, 0.6, 0.62).lerp(Vec3::new(1.0, 0.58, 0.3), dice.unit() * 0.5);
            weather.smoke(fx, at, velocity, [2.4, 10.0], 2.3, warm, 0.26);
        }
    }
    // Somebody under the snow starts their engines.
    if let Some((at, true)) = storm.mounds.first().copied().filter(|_| sim.world.tick > 1) {
        let since = seconds(sim.world.tick as f32);
        let wakes = smooth((since - 0.9) / 1.3);
        let dice = &mut weather.dust.dice;
        let flickers = if dice.unit() < wakes { 1.0 } else { 0.35 };
        fx.glow(at + Vec3::new(0.0, 17.0, -6.2), 5.0 * wakes, Vec3::new(0.25, 0.8, 1.0) * 1.1 * wakes * flickers);
        if dice.unit() < wakes * 0.8 {
            let side = if dice.unit() < 0.5 { -1.0 } else { 1.0 };
            let from = at + Vec3::new(side * dice.range(2.0, 9.0), 15.0, 3.0);
            let velocity = Vec3::new(side * 3.0, dice.range(7.0, 15.0), 5.0);
            weather.smoke(fx, from, velocity, [1.4, 7.0], 1.1, Vec3::splat(0.85), 0.35 * wakes);
        }
    }
    // Powder stands over each ring as it goes.
    for (far, left) in &storm.rings {
        for _ in 0..3 {
            let turn = weather.dust.dice.range(0.0, TAU);
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let at = BUNKER + out * *far + Vec3::Y * 2.5;
            if at.distance(eye) < 420.0 {
                weather.smoke(fx, at, out * 70.0 + Vec3::Y * 9.0, [3.5, 10.0], 0.7, POWDER, 0.5 * left.min(1.0));
            }
        }
    }
    // The moment in which it breaks.
    let gone = storm.shield.map_or(1.0, |shield| shield.life.w);
    let breaks = gone > 0.0 && gone < 1.0;
    if breaks {
        for _ in 0..5 {
            let dice = &mut weather.dust.dice;
            let way = dice.ball().normalize_or(Vec3::Y);
            let way = way.with_y(way.y.abs());
            let at = BUNKER + way * SHIELD;
            loose.throw(Thing::Splinter, at, way * dice.range(15.0, 60.0), dice.range(1.6, 5.0), false, fx.now);
            weather.sparks(fx, at, way, 4, 60.0, HOT);
            weather.smoke(fx, at, way * 30.0, [8.0, 34.0], 2.2, Vec3::new(0.84, 0.83, 0.87), 0.4);
        }
    }
    if std::mem::replace(&mut *broke, breaks) != breaks && breaks {
        weather.flash(fx, BUNKER + Vec3::Y * 45.0, 190.0, Vec3::new(5.0, 3.0, 1.6), 0.6);
    }
    // All that it had taken goes straight up, and through the clouds.
    let cracked = sim.world.whiteout().filter(|storm| !storm.is_shut()).and_then(|storm| storm.cracked);
    let bright = cracked.map_or(0.0, |tick| shaft(seconds(sim.world.tick.saturating_sub(tick) as f32)));
    if bright > 0.01 {
        let (foot, head) = (BUNKER + Vec3::Y * 12.0, BUNKER + Vec3::Y * 900.0);
        for (wide, color) in [
            (62.0, Vec3::new(1.0, 0.36, 0.1) * 0.9),
            (26.0, Vec3::new(1.0, 0.62, 0.3) * 2.6),
            (9.0, Vec3::new(1.0, 0.9, 0.76) * 6.0),
        ] {
            fx.beam(foot, head, wide * (0.35 + 0.65 * bright), color * bright, weather.clock);
        }
        fx.glow(foot + Vec3::Y * 20.0, 150.0, Vec3::new(1.0, 0.5, 0.2) * 1.4 * bright);
        for _ in 0..2 {
            let dice = &mut weather.dust.dice;
            let round = Vec3::new(dice.spread(26.0), dice.range(0.0, 30.0), dice.spread(26.0));
            let velocity = Vec3::Y * dice.range(110.0, 210.0) + round.with_y(0.0) * 0.5;
            weather.smoke(fx, foot + round, velocity, [14.0, 48.0], 1.9, Vec3::new(0.9, 0.84, 0.84), 0.24);
        }
        weather.sparks(fx, foot, Vec3::Y, 4, 190.0, HOT);
    }
    // The warm ring: steam along all of its front.
    if let Some(far) = storm.thaw.filter(|far| *far < 2_600.0) {
        for _ in 0..7 {
            let dice = &mut weather.dust.dice;
            let turn = PI * 0.5 + dice.spread(0.3 + 60.0 / far);
            let at = BUNKER + Vec3::new(turn.cos(), 0.0, turn.sin()) * (far - dice.unit() * 30.0);
            let velocity = Vec3::Y * dice.range(8.0, 22.0) + Vec3::Z * 60.0;
            weather.smoke(fx, at, velocity, [9.0, 34.0], 2.6, Vec3::new(0.9, 0.86, 0.87), 0.3);
        }
    }
}

/// How bright the shaft of light is that goes up as the shield breaks, so many seconds after the third crack.
fn shaft(since: f32) -> f32 {
    smooth((since - BREAKS) / 0.25) * (1.0 - smooth((since - BREAKS - 1.1) / 2.3))
}

/// How hard what it does shakes whoever is there.
pub fn shakes(world: &World, kind: &EventKind, from: Vec3) -> f32 {
    let EventKind::InTheStorm(what) = *kind else { return 0.0 };
    let near = |at: Vec3, reach: f32| (1.0 - at.distance(from) / reach).max(0.0).sqrt();
    match what {
        Blizzard::SnowLands { shelf } => {
            let at = world.whiteout().and_then(|storm| storm.shelves.get(shelf)).map_or(from, |shelf| vec3(shelf.below()));
            0.75 * near(at, 260.0)
        }
        Blizzard::Cracks { nth, .. } => 0.55 + 0.15 * f32::from(nth),
        Blizzard::Shivers => 0.35 * near(BUNKER, 600.0),
        _ => 0.0,
    }
}

/// Whether there is something to do this very moment.
pub fn cries(world: &World) -> Option<&'static str> {
    let storm = world.whiteout()?;
    let me = vec3(world.mechs[PLAYER].position);
    // A ring is a second away or less, and whoever stands on the ground is in its way.
    let away = me.with_y(0.0).distance(BUNKER);
    let comes = storm.shivers.iter().map(|ring| away - ring.radius().to_num::<f32>());
    if comes.into_iter().any(|left| (-4.0..75.0).contains(&left)) && me.y < 9.0 {
        return Some("JUMP");
    }
    let target = world.bunker_target()?;
    match storm.part {
        Part::Eye | Part::Light if target.open => Some("NOW"),
        _ => None,
    }
}

/// What the camera shows of it by itself.
pub fn shot(world: &World) -> Option<Shot> {
    let (storm, mission) = (world.whiteout()?, world.mission.as_ref()?);
    let hands_off = |name, lasts, view: cinema::View| Some(Shot { name, lasts, blends: [0.0; 2], plays: Plays::HandsOff, view });
    if mission.outcome == Some(Outcome::Won) {
        let scar = vec3(storm.scars[2]);
        return (world.tick - mission.ended < 20)
            .then(|| hands_off("it goes off", LAST_SHOT, Box::new(move |scenery, since| goes_off(scenery, scar, since))))
            .flatten();
    }
    if mission.outcome.is_some() {
        return None;
    }
    let just = world.tick - storm.since < 20;
    match storm.part {
        Part::Street if world.tick < 20 => {
            hands_off("under the snow", OPENING, Box::new(under_the_snow)).map(|shot| Shot { blends: [0.0, 1.1], ..shot })
        }
        Part::Square if just => hands_off("they get up", 4.2, Box::new(they_get_up)),
        Part::Patch if just && storm.cracks == 0 => {
            hands_off("the icehouse", 2.9, Box::new(the_icehouse)).map(|shot| Shot { blends: [0.0, 0.7], ..shot })
        }
        _ => None,
    }
}

/// A heap of snow in an empty street, and then it isn't one.
fn under_the_snow(scenery: &Scenery, since: f32) -> cinema::Frame {
    let me = scenery.shown.player().position;
    let out = since - BURIED;
    // Low over the snow from the front, and then round to where the player looks from, so that nothing jumps.
    let round = smooth((out - 0.55) / 1.75);
    let turn = -0.6 + 0.09 * since - 2.35 * round;
    let far = 56.0 - 3.0 * since - 8.0 * round;
    let eye = me + Vec3::new(turn.sin() * far, 4.6 + 0.5 * since + 9.0 * round, -turn.cos() * far);
    let at = me + Vec3::Y * (10.5 + 3.0 * round);
    let shakes = if out < 0.0 { 0.04 + 0.1 * (since / BURIED).powi(4) } else { 0.75 * (-out * 2.0).exp() };
    cinema::Frame { eye, at, lens: 46.0, shakes }
}

/// Over the square: those who get up, and what hangs over them.
fn they_get_up(_: &Scenery, since: f32) -> cinema::Frame {
    // The first of them are on the left.
    let (left, next) = (Vec3::new(-118.0, 6.0, 210.0), Vec3::new(118.0, 6.0, 114.0));
    let eye = Vec3::new(-22.0 - 10.0 * since, 12.0 + 2.0 * since, 262.0 - 12.0 * since);
    let up = smooth((since - 1.9) / 1.3);
    let over = smooth((since - 3.1) / 1.0);
    let at = left.lerp(Vec3::new(-138.0, 52.0, 205.0), up).lerp(next, over * 0.25);
    cinema::Frame { eye, at, lens: 56.0, shakes: 0.06 + if since > 1.0 { 0.3 * (-(since - 1.0) * 1.6).exp() } else { 0.0 } }
}

/// The bunker at the end of the street, as it comes out of the snow.
fn the_icehouse(scenery: &Scenery, since: f32) -> cinema::Frame {
    let me = scenery.shown.player().position;
    let rise = smooth(since / 2.6);
    let eye = me + Vec3::new(17.0 - 5.0 * rise, 8.0 + 21.0 * rise, 30.0 + 8.0 * rise);
    cinema::Frame { eye, at: BUNKER + Vec3::Y * (34.0 + 10.0 * rise), lens: 50.0 - 9.0 * rise, shakes: 0.05 }
}

/// The last shot sits: the shield goes from there, and what it has drunk runs back into the city and takes the storm with it.
fn goes_off(scenery: &Scenery, scar: Vec3, since: f32) -> cinema::Frame {
    let me = scenery.shown.player().position;
    let side = if me.x < 0.0 { -1.0 } else { 1.0 };
    let toward = (BUNKER - me).with_y(0.0).normalize_or(Vec3::NEG_Z);
    let aside = Vec3::Y.cross(toward) * side;
    let near = me - toward * 27.0 + aside * 11.0 + Vec3::Y * 15.0;
    // Then straight up, over the ring as it goes by, until all of the sky is in it.
    let rise = smooth((since - 1.5) / 5.2);
    let eye = near - toward * 95.0 * rise + Vec3::Y * 120.0 * rise;
    let at = scar.lerp(BUNKER + Vec3::Y * 40.0, smooth(since / 1.4)).lerp(BUNKER + Vec3::new(0.0, 105.0, -260.0), rise);
    let hit = since - BREAKS - 0.15;
    let shakes = if hit < 0.0 { 0.35 * (-since * 2.0).exp() + 0.12 } else { 0.9 * (-hit * 1.1).exp() };
    cinema::Frame { eye, at, lens: 52.0 + 10.0 * rise, shakes }
}

/// Seconds since the shield was cracked for good, and how long after that it breaks: for the music.
pub fn breaks_in(world: &World) -> Option<f32> {
    let storm = world.whiteout().filter(|storm| !storm.is_shut())?;
    Some(BREAKS + 0.1 - seconds((world.tick - storm.cracked?) as f32))
}

/// Seconds until what hangs from a front is down, for the next that comes.
pub fn lands_in(world: &World) -> Option<f32> {
    let storm = world.whiteout()?;
    let falling = storm.shelves.iter().filter_map(|shelf| shelf.broke);
    falling.map(|broke| FALLS - seconds((world.tick - broke) as f32)).filter(|left| *left > -0.1).min_by(f32::total_cmp)
}
