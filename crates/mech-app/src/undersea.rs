//! Keelrest as it is drawn: tells the art where the submarine, its rings, its torpedoes and its mines are between two ticks, and has
//! the player's lamp shine where they look. It throws up the bubbles, the silt and the light of whatever happens down there, and has
//! what the camera shows of it by itself. What water does to every other effect is in fx.rs of mech-art.

use crate::Draw;
use crate::art::Exhausts;
use crate::camera::ChaseCamera;
use crate::cinema::{self, Plays, Scenery, Shot, smooth};
use crate::controls::Controls;
use crate::look::{Look, Style};
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    impacts::Impacts,
    loose::{Loose, Thing},
    mantle::Mantle,
    places::keelrest::{BASIN, BELLY, Deep, EYES, Hull, Ring, lamps_of},
};
use mech_sim::{
    DeepPart as Part, EventKind, FixtureKind, HunterCourse as Course, Outcome, Place, TICKS_PER_SECOND, Undersea, World,
};

/// Seconds from the end to the words about it, and how long each of the two things lasts that are seen until then.
pub const ENDS: f32 = 14.6;
const GOES_DOWN: f32 = 7.9;
const WAKES: f32 = 6.3;
/// Seconds after the last hit at which the first light comes back by itself, from the middle of the basin, and how fast it gets on.
const ALIVE: f32 = 8.0;
const SPREADS: f32 = 74.0;
/// Seconds that the way down is looked at from outside.
const OPENING: f32 = 7.4;
/// The silt that lies there.
const SILT: Vec3 = Vec3::new(0.42, 0.4, 0.34);
const FOAM: Vec3 = Vec3::new(0.5, 0.72, 0.76);
/// Metres in a second: rings, mines on their way up, and charges on their way down. deep.rs of mech-sim has the same.
const RING: f32 = 250.0;
const RISES: f32 = 48.0;
const FALLS: f32 = 34.0;

#[derive(Resource)]
struct Sea {
    dice: Dice,
    clock: f32,
    /// How far the water has carried what is in it, and where the eye was in the last frame.
    drift: Vec3,
    eye: Option<Vec3>,
    /// How far the submarine's screw has turned, and how bright its lamps are.
    turned: f32,
    lamps: f32,
    /// How much there is to see by along the road.
    road: f32,
    /// Which way the player's lamp shines.
    looks: Vec3,
    /// How loud the submarine's mouth is, from 0 to 1. It goes down by itself.
    calls: f32,
    /// Bubbles that are still owed, for each of those that leave some behind.
    owed: f32,
    last_tick: u32,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Sea {
        dice: Dice(907),
        clock: 0.0,
        drift: Vec3::ZERO,
        eye: None,
        turned: 0.0,
        lamps: 1.0,
        road: 1.0,
        looks: Vec3::NEG_Z,
        calls: 0.0,
        owed: 0.0,
        last_tick: 0,
    })
    .add_systems(Update, soak.before(Draw::Art).before(Draw::Effects).before(Draw::Camera))
    .add_systems(Update, tell.after(soak).before(Draw::Art).before(Draw::Effects).before(Draw::Camera).run_if(is_here))
    .add_systems(Update, (stir, drift).chain().in_set(Draw::Effects).run_if(is_here));
}

fn is_here(sim: Res<Sim>) -> bool {
    sim.place() == Place::Keelrest
}

/// Everything that burns has to know that it is under water, and where it is dry again.
fn soak(sim: Res<Sim>, deep: Res<Deep>, mut fx: ResMut<Fx>) {
    fx.drowned = sim.world.arena.water;
    fx.lamp = deep.lamp.filter(|_| fx.drowned);
}

fn seconds(ticks: f32) -> f32 {
    ticks / TICKS_PER_SECOND as f32
}

/// Where the submarine is, `part` of the way from the last tick but one to the last.
fn hull_at(hunter: &mech_sim::Hunter, part: f32) -> Transform {
    let of = |frame: &mech_sim::Frame| {
        let [right, up, back] = frame.axes.map(vec3);
        (vec3(frame.at), Quat::from_mat3(&Mat3::from_cols(right, up, back)).normalize())
    };
    let ((was, leant), (at, leans)) = (of(&hunter.before), of(&hunter.frame));
    Transform::from_translation(was.lerp(at, part)).with_rotation(leant.slerp(leans, part))
}

/// Seconds since the last of the three mines met it.
fn since_the_last(world: &World, now: f32) -> Option<f32> {
    let hunter = &world.deep()?.hunter;
    Some(seconds(now - hunter.hit.filter(|_| hunter.hits > 2)? as f32).max(0.0))
}

/// What the art has to know in this frame.
fn tell(
    (time, fixed): (Res<Time>, Res<Time<Fixed>>),
    (sim, shown, controls): (Res<Sim>, Res<Shown>, Res<Controls>),
    camera: Single<&Transform, With<ChaseCamera>>,
    mut sea: ResMut<Sea>,
    mut deep: ResMut<Deep>,
) {
    let (world, sea, deep) = (&sim.world, &mut *sea, &mut *deep);
    let step = time.delta_secs();
    let part = fixed.overstep_fraction();
    let now = world.tick as f32 - 1.0 + part;
    sea.clock += step;
    sea.calls *= (-step * 1.7).exp();
    // The water goes back and forth over the floor, and a little more one way than the other.
    let t = sea.clock;
    let current = Vec3::new(1.5 + 1.3 * (t * 0.21).sin(), 0.16 * (t * 0.37).sin() - 0.12, 0.9 * (t * 0.17 + 1.0).sin());
    sea.drift += current * step;
    let eye = camera.translation;
    let moves = sea.eye.filter(|was| was.distance(eye) < 30.0).map_or(Vec3::ZERO, |was| (eye - was) / step.max(1e-3));
    sea.eye = Some(eye);

    let me = shown.player();
    let sinks = since_the_last(world, now);
    let begins = world.deep().is_some() && world.tick < (OPENING * TICKS_PER_SECOND as f32) as u32;

    // The lamp on the player's head shines where they look, and straight ahead while somebody else has the camera.
    let ahead = Quat::from_rotation_y(me.body_yaw) * Vec3::new(0.0, if begins { -0.5 } else { -0.2 }, -1.0);
    let looks = if sim.stage.has_the_screen() { ahead } else { *camera.forward() - Vec3::Y * 0.1 };
    sea.looks = sea.looks.lerp(looks.normalize_or(Vec3::NEG_Z), 1.0 - (-step * 11.0).exp()).normalize_or(Vec3::NEG_Z);
    let alive = world.mechs.get(PLAYER).is_some_and(|mech| mech.alive());
    deep.lamp = alive.then(|| (me.position + Vec3::Y * 17.5 + sea.looks.with_y(0.0).normalize_or_zero() * 10.0, sea.looks, 1.0));

    deep.now = t;
    deep.drift = sea.drift;
    deep.passes = current - moves;
    // Daylight is left behind on the way down.
    deep.day = (smooth((me.position.y - 30.0) / 240.0) * if world.deep().is_some() { 1.0 } else { 0.3 }).max(0.0);
    // The harbour's lamps come on for whoever comes down, the way old lamps do.
    let on = if begins {
        let since = seconds(now) - 2.6;
        let flickers = if (since * 23.0).sin() * (since * 9.7).sin() > 0.1 { 1.0 } else { 0.15 };
        if since < 0.0 { 0.0 } else { smooth(since / 1.1) * if since < 0.9 { flickers } else { 1.0 } }
    } else {
        1.0
    };
    // And go out with the submarine, so that there is nothing but what lives there.
    let out = sinks.map_or(1.0, |since| 1.0 - 0.85 * smooth((since - 5.5) / 2.0));
    sea.road = on * out;
    deep.lamps = sea.road;
    deep.alive = match sinks {
        Some(since) => {
            let since = (since - ALIVE).max(0.0);
            SPREADS * since + 24.0 * since * since
        }
        None => 0.0,
    };
    deep.calls = sea.calls;

    deep.rings.clear();
    deep.mines.clear();
    deep.cradles.clear();
    deep.risers.clear();
    deep.torpedoes.clear();
    deep.charges.clear();
    let back = (part - 1.0) / TICKS_PER_SECOND as f32;
    for fixture in world.fixtures() {
        let at = vec3(fixture.position);
        match fixture.kind {
            FixtureKind::Mine => deep.mines.push((at, fixture.standing())),
            FixtureKind::Cradle => deep.cradles.push((at, fixture.standing() && (!fixture.shut || controls.idle))),
            _ => {}
        }
    }
    deep.hull = match world.deep().filter(|_| !controls.idle) {
        Some(below) => {
            let hunter = &below.hunter;
            deep.rings.extend(below.pings.iter().map(|ping| Ring {
                at: vec3(ping.at),
                far: (ping.radius().to_num::<f32>() + RING * back).max(0.1),
                armed: ping.armed,
                left: 1.0 - ping.radius().to_num::<f32>() / 950.0,
            }));
            deep.risers.extend(below.risers.iter().map(|riser| vec3(riser.at) + Vec3::Y * RISES * back));
            let fast = world.tuning.deep_torpedo_speed.to_num::<f32>();
            deep.torpedoes.extend(below.torpedoes.iter().map(|torpedo| {
                let way = vec3(torpedo.way);
                (vec3(torpedo.at) + way * fast * back, way)
            }));
            deep.charges.extend(below.charges.iter().map(|charge| vec3(charge.at) - Vec3::Y * FALLS * back));
            // They flicker when it is hit, and when they are switched off they die down.
            let since = hunter.hit.map(|tick| seconds(now - tick as f32)).filter(|since| (0.0..2.4).contains(since));
            let flickers = since.map_or(1.0, |since| if (since * 31.0).sin() * (since * 13.0).sin() > 0.0 { 1.0 } else { 0.1 });
            let lit = if hunter.lit { 1.0 } else { 0.0 };
            sea.lamps += (lit - sea.lamps) * (1.0 - (-step * 3.0).exp());
            let speed = hunter.speed.to_num::<f32>();
            sea.turned += step * speed * 0.085;
            let lamps = if sea.lamps < 0.02 { 0.0 } else { sea.lamps * flickers };
            Some(Hull {
                at: hull_at(hunter, part),
                speed,
                lamps,
                // What it pushes through lights up, and that is all there is to see of it in the dark.
                glows: (1.0 - sea.lamps).clamp(0.0, 1.0) * if sinks.is_none() { 1.0 } else { 0.5 },
                turned: sea.turned,
                sinks,
            })
        }
        // From the menu it is only looked at, and waits over the basin.
        None => {
            sea.turned += step * 2.0;
            let way = Vec3::new(-0.72, -0.02, 0.69);
            let at = BASIN + Vec3::new(74.0, 84.0, 70.0) + way * 14.0 * (t * 0.05).sin();
            Some(Hull {
                at: Transform::from_translation(at).looking_to(way, Vec3::Y),
                speed: 6.0,
                lamps: 1.0,
                glows: 0.25,
                turned: sea.turned,
                sinks: None,
            })
        }
    };

    // Whoever moves stirs the water, and so does the submarine.
    let mut stirs = [Vec4::ZERO; 6];
    let moving = |shown: &crate::sim::ShownMech| {
        let fast = (shown.velocity.length() / 60.0).min(1.0);
        (shown.position + Vec3::Y * 8.0).extend(9.0 + 22.0 * fast)
    };
    stirs[0] = moving(me);
    if let Some(hull) = &deep.hull {
        stirs[1] = (hull.at * Vec3::new(0.0, -10.0, -90.0)).extend(48.0);
        stirs[2] = (hull.at * Vec3::new(0.0, -10.0, 110.0)).extend(60.0);
    }
    // The player's rival, and then whoever else is nearest.
    let there = (1..world.first_fixture()).filter(|unit| world.unit(*unit).alive).filter_map(|unit| shown.0.get(unit));
    let mut near: Vec<_> = there.map(|shown| (shown.position.distance_squared(eye), moving(shown))).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (to, (_, stir)) in stirs[3..].iter_mut().zip(near) {
        *to = stir;
    }
    deep.stirs = stirs;
    sea.last_tick = world.tick;
}

impl Sea {
    fn bubbles(&mut self, fx: &mut Fx, at: Vec3, velocity: Vec3, size: [f32; 2], life: f32, hide: f32) {
        let dice = &mut self.dice;
        fx.puff(Puff {
            kind: Kind::Bubbles,
            born: fx.now,
            life: life * dice.range(0.75, 1.3),
            at,
            velocity,
            drag: 1.5,
            size: Vec2::from(size) * dice.range(0.8, 1.25),
            color: FOAM * dice.range(0.85, 1.15),
            hide,
            seed: dice.unit(),
            weight: -dice.range(3.0, 7.0),
        });
    }

    /// Silt off the ground, which hangs there for a long time.
    fn silt(&mut self, fx: &mut Fx, at: Vec3, velocity: Vec3, size: [f32; 2], life: f32, hide: f32) {
        let dice = &mut self.dice;
        let color = fx.lies.unwrap_or(SILT);
        fx.puff(Puff {
            kind: Kind::Smoke,
            born: fx.now,
            life: life * dice.range(0.75, 1.3),
            at,
            velocity,
            drag: 1.1,
            size: Vec2::from(size) * dice.range(0.8, 1.25),
            color: color * dice.range(0.85, 1.1),
            hide,
            seed: dice.unit(),
            weight: 0.0,
        });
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
                seed: self.dice.unit(),
                weight: 0.0,
            });
        }
    }

    /// Something goes off: light on all that is round it, the hollow that it tears, and what it blows off the ground.
    fn blast(&mut self, fx: &mut Fx, impacts: &mut Impacts, mantle: &mut Mantle, at: Vec3, size: f32) {
        fx.explosion(at, size, &mut self.dice);
        impacts.light_up(fx.now, at, Vec3::new(1.0, 0.86, 0.62), 1.4e7 * size * size.sqrt());
        let low = (1.0 - at.y / (size * 2.2)).clamp(0.0, 1.0);
        if low > 0.0 {
            let many = (14.0 * low) as usize + 3;
            for index in 0..many {
                let turn = (index as f32 + self.dice.unit()) / many as f32 * std::f32::consts::TAU;
                let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                let fast = out * size * self.dice.range(1.4, 2.9) + Vec3::Y * size * self.dice.range(0.1, 0.7);
                let from = (at + out * size * 0.5).with_y(1.5);
                self.silt(fx, from, fast, [size * 0.3, size * 1.1], 4.2, 0.5 * low);
            }
            mantle.clear(at.with_y(0.0), size * 1.1 * low, 0.9, 0.0);
        }
    }
}

/// What happens is seen to.
fn stir(
    (sim, look): (Res<Sim>, Res<Look>),
    mut happened: MessageReader<Happened>,
    mut sea: ResMut<Sea>,
    (mut fx, mut loose): (ResMut<Fx>, ResMut<Loose>),
    (mut mantle, mut impacts): (ResMut<Mantle>, ResMut<Impacts>),
    deep: Res<Deep>,
) {
    if look.shown != Style::Art {
        happened.clear();
        return;
    }
    let (sea, fx, loose) = (&mut *sea, &mut *fx, &mut *loose);
    let (mantle, impacts) = (&mut *mantle, &mut *impacts);
    for Happened(event) in happened.read() {
        let EventKind::InTheDeep(what) = event.kind else { continue };
        match what {
            Undersea::Wakes => {
                let at = vec3(sim.world.unit(event.mech).position);
                for _ in 0..9 {
                    let off = sea.dice.ball() * 4.0;
                    sea.bubbles(fx, at + Vec3::Y * 8.0 + off, off * 1.5 + Vec3::Y * 5.0, [0.8, 2.6], 1.5, 0.6);
                }
                for _ in 0..6 {
                    let off = sea.dice.ball().with_y(0.0) * 5.0;
                    sea.silt(fx, at + off + Vec3::Y, off * 2.0 + Vec3::Y * 2.0, [2.0, 8.0], 3.5, 0.45);
                }
            }
            Undersea::MineGoes { at } => sea.blast(fx, impacts, mantle, vec3(at), 21.0),
            Undersea::Freed { at } => {
                let at = vec3(at) + Vec3::Y * 8.0;
                for _ in 0..16 {
                    let off = sea.dice.ball();
                    sea.bubbles(fx, at + off * 4.0, off * 9.0 + Vec3::Y * 12.0, [1.0, 4.0], 1.8, 0.7);
                }
                sea.flash(fx, at, 9.0, Vec3::new(6.0, 1.4, 0.4), 0.35);
            }
            Undersea::Filled { at } => {
                let at = vec3(at) + Vec3::Y * 4.0;
                for _ in 0..6 {
                    let off = sea.dice.ball();
                    sea.bubbles(fx, at + off * 4.0, off * 4.0 + Vec3::Y * 5.0, [0.7, 2.2], 1.4, 0.55);
                }
            }
            Undersea::Pings { at, armed } => {
                sea.calls = 1.0;
                let color = if armed { Vec3::new(3.4, 1.0, 0.5) } else { Vec3::new(0.7, 3.4, 3.0) };
                sea.flash(fx, vec3(at), 26.0, color, 0.5);
            }
            Undersea::ShootsIt { from, at } => {
                fx.streak(vec3(from), vec3(at), 1.1, Vec3::new(7.0, 5.0, 2.2));
                sea.flash(fx, vec3(from), 12.0, Vec3::new(6.0, 4.4, 2.0), 0.16);
            }
            Undersea::Launches { at } => {
                for _ in 0..14 {
                    let off = sea.dice.ball();
                    sea.bubbles(fx, vec3(at) + off * 4.0, off * 11.0, [1.6, 7.0], 2.2, 0.7);
                }
            }
            Undersea::TorpedoGoes { at } => sea.blast(fx, impacts, mantle, vec3(at), 13.0),
            Undersea::ChargeGoes { at } => sea.blast(fx, impacts, mantle, vec3(at), 17.0),
            Undersea::Drops { at } => {
                for _ in 0..4 {
                    let off = sea.dice.ball();
                    sea.bubbles(fx, vec3(at) + off * 2.0, off * 4.0, [0.8, 3.0], 1.3, 0.6);
                }
            }
            Undersea::Strikes { nth, at } => {
                let at = vec3(at);
                sea.blast(fx, impacts, mantle, at, if nth == 3 { 40.0 } else { 30.0 });
                let Some(hull) = &deep.hull else { continue };
                // Plates come off it, and sink.
                for _ in 0..26 {
                    let off = sea.dice.ball();
                    let fast = (off - Vec3::Y * 0.5) * sea.dice.range(8.0, 34.0) + hull.at.forward() * hull.speed * 0.5;
                    loose.throw(Thing::Splinter, at + off * 8.0, fast, sea.dice.range(1.4, 5.0), false, fx.now);
                }
                // And what was in there comes out.
                for _ in 0..30 {
                    let along = hull.at * Vec3::new(sea.dice.spread(18.0), -12.0, sea.dice.spread(60.0));
                    let off = sea.dice.ball();
                    sea.bubbles(fx, along, off * 16.0 - Vec3::Y * 6.0, [4.0, 15.0], 3.4, 0.72);
                }
            }
            Undersea::Rams => {
                let at = vec3(sim.world.mechs[PLAYER].position) + Vec3::Y * 8.0;
                sea.flash(fx, at, 14.0, Vec3::new(5.0, 4.0, 2.4), 0.2);
                for _ in 0..16 {
                    let off = sea.dice.ball();
                    sea.bubbles(fx, at + off * 5.0, off * 20.0, [1.5, 6.0], 1.8, 0.7);
                }
            }
            Undersea::Found | Undersea::Missed | Undersea::Heard | Undersea::Comes => {}
        }
    }
}

/// What goes on all the time: what leaves bubbles behind, and lamps that are seen from afar.
fn drift(
    (time, sim, look): (Res<Time>, Res<Sim>, Res<Look>),
    camera: Single<&Transform, With<ChaseCamera>>,
    (mut sea, deep, exhausts): (ResMut<Sea>, Res<Deep>, Res<Exhausts>),
    mut fx: ResMut<Fx>,
    shown: Res<Shown>,
) {
    let step = time.delta_secs();
    if look.shown != Style::Art || step == 0.0 {
        return;
    }
    let (sea, fx) = (&mut *sea, &mut *fx);
    let eye = camera.translation;
    sea.owed += step * 30.0;
    let many = sea.owed.floor();
    sea.owed -= many;
    for _ in 0..(many as usize).min(3) {
        // Engines boil the water.
        for (at, strong) in exhausts.0.iter().filter(|(at, strong)| *strong > 0.12 && at.distance(eye) < 260.0) {
            if sea.dice.unit() < 0.25 + 0.75 * strong {
                let off = sea.dice.ball();
                sea.bubbles(fx, *at + off * 0.7, off * 3.0, [0.5 + 0.6 * strong, 1.6 + 3.2 * strong], 1.25, 0.34 + 0.25 * strong);
            }
        }
        for (at, way) in &deep.torpedoes {
            let off = sea.dice.ball();
            sea.bubbles(fx, *at - *way * 6.0 + off, -*way * 9.0 + off * 2.0, [0.9, 3.6], 1.7, 0.62);
        }
        for at in &deep.risers {
            let off = sea.dice.ball();
            sea.bubbles(fx, *at - Vec3::Y * 5.0 + off * 2.5, off * 3.0, [0.9, 3.4], 1.5, 0.6);
        }
        for at in &deep.charges {
            let off = sea.dice.ball();
            sea.bubbles(fx, *at + Vec3::Y * 3.0 + off, off * 2.0, [0.5, 1.7], 1.0, 0.5);
        }
        let Some(hull) = &deep.hull else { continue };
        // Its screw leaves a wake, and every hole that the player made in it leaks.
        if hull.sinks.is_none_or(|since| since < 6.0) && hull.at.translation.distance(eye) < 420.0 {
            let turn = sea.dice.range(0.0, std::f32::consts::TAU);
            let tip = Vec3::new(turn.cos() * 15.0, turn.sin() * 15.0, 172.0);
            let back = hull.at.back() * 10.0;
            sea.bubbles(fx, hull.at * tip, back, [1.6, 6.5], 2.6, 0.45);
        }
        // With its lamps out, what it pushes aside shines on behind it for a while, and shows which way it went.
        for _ in 0..(5.0 * hull.glows).round() as usize {
            let turn = sea.dice.range(0.0, std::f32::consts::TAU);
            let along = sea.dice.range(-165.0, 150.0);
            let wide = 21.0 - 7.0 * (along.abs() / 165.0).powi(4);
            let at = hull.at * Vec3::new(turn.cos() * wide, turn.sin() * wide * 0.9, along);
            let (seed, bright) = (sea.dice.unit(), sea.dice.range(0.3, 1.1));
            fx.puff(Puff {
                kind: Kind::Glow,
                born: fx.now,
                life: sea.dice.range(2.0, 5.5),
                at,
                velocity: sea.dice.ball() * 2.5,
                drag: 0.4,
                size: Vec2::new(1.5, 5.0) * sea.dice.range(0.6, 1.4),
                color: Vec3::new(0.07, 0.85, 1.25).lerp(Vec3::new(0.1, 1.2, 0.7), seed * seed) * bright * hull.glows,
                hide: 0.0,
                seed,
                weight: 0.0,
            });
        }
        if let Some(below) = sim.world.deep() {
            for hole in &below.hunter.holes[..usize::from(below.hunter.hits).min(3)] {
                let off = sea.dice.ball();
                sea.bubbles(fx, hull.at * vec3(*hole) + off * 4.0, off * 5.0 - Vec3::Y * 3.0, [2.0, 9.0], 3.0, 0.62);
            }
        }
        // Going down, it loses all the air that it still has, and ploughs up the edge.
        if let Some(since) = hull.sinks {
            let hard = smooth(since / 2.0) * (1.0 - smooth((since - 11.0) / 5.0));
            for _ in 0..(3.0 * hard).round() as usize {
                let from = hull.at * Vec3::new(sea.dice.spread(19.0), sea.dice.spread(14.0), sea.dice.spread(150.0));
                let off = sea.dice.ball();
                sea.bubbles(fx, from, off * 9.0 + Vec3::Y * 8.0, [3.0, 17.0], 4.0, 0.55);
            }
        }
    }
    // A light on each of its torpedoes, mines and charges, so that they are seen from as far as the water lets through.
    let beat = 0.55 + 0.45 * (sea.clock * 9.0).sin();
    for (at, way) in &deep.torpedoes {
        fx.glow(*at - *way * 6.0, 7.0, Vec3::new(5.0, 2.0, 0.7));
        fx.glow(*at, 26.0, Vec3::new(1.5, 0.5, 0.2));
    }
    for at in &deep.risers {
        fx.glow(*at, 13.0 + 6.0 * beat, Vec3::new(6.0, 0.7, 0.16) * (0.5 + beat));
    }
    for (charge, at) in sim.world.deep().iter().flat_map(|below| &below.charges).zip(&deep.charges) {
        // The sooner it goes off, the faster it blinks.
        let left = f32::from(charge.fuse) / f32::from(mech_sim::CHARGE_FUSE);
        let on = (seconds(f32::from(charge.fuse)) * (5.0 + 16.0 * (1.0 - left))).fract() < 0.5;
        fx.glow(*at, if on { 15.0 } else { 7.0 }, Vec3::new(5.0, 3.2, 0.7) * if on { 1.0 } else { 0.3 });
    }
    let mines = deep.mines.iter().filter(|mine| mine.1).map(|(at, _)| *at);
    let loaded = deep.cradles.iter().filter(|cradle| cradle.1).map(|(at, _)| *at + Vec3::Y * 11.0);
    for (index, at) in mines.chain(loaded).enumerate().filter(|(_, at)| at.distance(eye) < 420.0) {
        let beat = 0.4 + 0.6 * (sea.clock * 2.6 + index as f32 * 0.9).sin().max(0.0);
        fx.glow(at, 9.0, Vec3::new(3.6, 0.36, 0.08) * beat);
    }
    // The lamps of the road are seen one behind the other, and so are the submarine's.
    for at in deep.road.iter().filter(|at| at.distance(eye) < 620.0) {
        fx.glow(*at, 5.5, Vec3::new(4.2, 2.5, 1.0) * deep.lamps);
        fx.glow(*at - Vec3::Y * 2.0, 24.0, Vec3::new(0.62, 0.36, 0.14) * deep.lamps);
    }
    if let Some(hull) = &deep.hull {
        let bright = lamps_of(hull);
        for at in EYES {
            fx.glow(hull.at * at, 13.0, Vec3::new(4.4, 5.6, 4.6) * bright[0]);
            fx.glow(hull.at * at, 62.0, Vec3::new(0.34, 0.6, 0.5) * bright[0]);
        }
        for (index, at) in BELLY.into_iter().enumerate() {
            fx.glow(hull.at * at, 20.0, Vec3::new(0.9, 1.4, 1.2) * bright[if index == 2 { 2 } else { 1 }]);
        }
    }
    // Whoever stands in the dark has a lamp on as well.
    let world = &sim.world;
    for unit in 1..world.first_fixture() {
        let (Some(there), true) = (shown.0.get(unit), world.unit(unit).alive) else { continue };
        let (at, big) = (there.position, world.unit(unit).size.height.to_num::<f32>());
        if at.distance(eye) < 420.0 && at.y > -40.0 {
            let ahead = Quat::from_rotation_y(there.body_yaw) * Vec3::NEG_Z;
            fx.glow(at + Vec3::Y * big * 0.86 + ahead * 2.0, 3.4 + big * 0.16, Vec3::new(3.0, 1.5, 0.6));
        }
    }
}

/// How hard what goes off down there shakes whoever is near.
pub fn shakes(world: &World, kind: &EventKind, from: Vec3) -> f32 {
    let EventKind::InTheDeep(what) = *kind else { return 0.0 };
    let near = |at: Vec3, reach: f32| (1.0 - at.distance(from) / reach).max(0.0).sqrt();
    match what {
        Undersea::MineGoes { at } => 0.8 * near(vec3(at), 230.0),
        Undersea::TorpedoGoes { at } | Undersea::ChargeGoes { at } => 0.6 * near(vec3(at), 150.0),
        Undersea::Strikes { nth, .. } => 0.5 + 0.15 * f32::from(nth),
        Undersea::Pings { armed: true, at } => 0.16 * near(vec3(at), 600.0),
        Undersea::Rams => 1.1,
        Undersea::Comes => 0.2 * near(vec3(world.deep().map_or(default(), |deep| deep.hunter.at)), 700.0),
        _ => 0.0,
    }
}

/// Whether there is something to do this very moment.
pub fn cries(world: &World) -> Option<&'static str> {
    let deep = world.deep()?;
    let me = world.mechs[PLAYER].position;
    // It is as good as over the player, and so is what falls from it.
    if let Course::Comes { .. } = deep.hunter.course {
        let off = vec3(deep.hunter.bow() - me).with_y(0.0);
        let fast = deep.hunter.speed.to_num::<f32>().max(1.0);
        let ahead = vec3(deep.hunter.velocity()).with_y(0.0).normalize_or_zero();
        let left = -off.dot(ahead) / fast;
        let beside = (off - ahead * off.dot(ahead)).length();
        if (-1.2..1.1).contains(&left) && beside < 52.0 && me.y < 90 {
            return Some("DASH");
        }
    }
    // A mine that is let go now gets there.
    let near = |at: mech_sim::Vec3Fp| vec3(at - me).length() < 300.0;
    let fresh = deep.reels(world.tick).is_none() && deep.risers.is_empty();
    (fresh && matches!(deep.part, Part::Hunt | Part::Dark | Part::Runs))
        .then(|| world.loaded_cradles().any(|(_, at)| near(at) && world.would_meet(at, 14)))?
        .then_some("NOW")
}

/// Seconds until the next mine on its way up is as high as the keel over it: for the music.
pub fn strikes_in(world: &World) -> Option<f32> {
    let deep = world.deep()?;
    let keel = deep.hunter.at.y.to_num::<f32>() - 17.0;
    let left = deep.risers.iter().map(|riser| (keel - riser.at.y.to_num::<f32>()) / RISES);
    left.filter(|left| *left > 0.0).min_by(f32::total_cmp)
}

/// What the camera shows of it by itself.
pub fn shot(world: &World) -> Option<Shot> {
    let (deep, mission) = (world.deep()?, world.mission.as_ref()?);
    let show = |name, lasts, blends, view: cinema::View| Some(Shot { name, lasts, blends, plays: Plays::HandsOff, view });
    // A cue is there for a while, in case something else is on.
    let due = |since: u32, from: f32| (0..24).contains(&(since as i32 - (from * TICKS_PER_SECOND as f32) as i32));
    if mission.outcome == Some(Outcome::Won) {
        let since = world.tick - mission.ended;
        if due(since, 0.0) {
            return show("it goes down", GOES_DOWN, [0.0; 2], Box::new(goes_down));
        }
        return due(since, GOES_DOWN + 0.05).then(|| show("it wakes", WAKES, [0.0; 2], Box::new(wakes))).flatten();
    }
    if mission.outcome.is_some() {
        return None;
    }
    if world.tick < 20 {
        return show("down", OPENING, [0.0, 1.3], Box::new(down));
    }
    let just = world.tick - deep.since < 20;
    match deep.part {
        // The first time that it goes over the road, right over whoever is on it.
        Part::Road => {
            let (at, me) = (vec3(deep.hunter.at), vec3(world.mechs[PLAYER].position));
            let inward = (hull_at(&deep.hunter, 0.0).rotation * Vec3::NEG_Z).x * at.x < 0.0;
            let comes = (40.0..150.0).contains(&at.x.abs()) && inward && matches!(deep.hunter.course, Course::Makes { .. });
            let near = (at.z - me.z).abs() < 260.0;
            (comes && near).then(|| show("it goes over", 4.4, [0.5, 0.5], Box::new(goes_over))).flatten()
        }
        Part::Hunt if just => show("the hunter", 4.6, [0.0, 0.8], Box::new(the_hunter)),
        Part::Dark if just => show("the first", 3.0, [0.0, 0.6], Box::new(it_is_hit)),
        Part::Runs if just => show("the second", 3.0, [0.0, 0.6], Box::new(it_is_hit)),
        _ => None,
    }
}

/// From the day into the dark: first against the light from above, and then past the player, down to where the lamps come on.
fn down(scenery: &Scenery, since: f32) -> cinema::Frame {
    let me = scenery.shown.player().position + Vec3::Y * 9.0;
    let round = smooth((since - 1.5) / 3.6);
    // From under the mech and in front of it to over its back.
    let under = Vec3::new(13.0, -30.0, -25.0);
    let over = Vec3::new(5.0, 20.0, 40.0);
    let aside = Vec3::new(40.0, -2.0, 6.0) * (round * std::f32::consts::PI).sin();
    let eye = me + under.lerp(over, round) + aside + Vec3::Y * since * 0.8;
    let mut at = (me + Vec3::Y * 4.0).lerp(me + Vec3::new(0.0, -36.0, -80.0), smooth((since - 2.0) / 2.4));
    // And there somebody else is on their way.
    if let Some(deep) = scenery.sim.world.deep() {
        let hull = hull_at(&deep.hunter, scenery.part());
        let bow = hull * Vec3::new(0.0, -6.0, -60.0);
        at = at.lerp(
            eye + (bow - eye).normalize_or(Vec3::NEG_Z) * 100.0,
            0.8 * smooth((since - 3.5) / 1.5) * (1.0 - smooth((since - 6.3) / 1.1)),
        );
    }
    cinema::Frame { eye, at, lens: 62.0 - 4.0 * round, shakes: 0.05 }
}

/// Flat on the road, looking up, as all of it goes by overhead.
fn goes_over(scenery: &Scenery, since: f32) -> cinema::Frame {
    let me = scenery.shown.player().position;
    let Some(deep) = scenery.sim.world.deep() else { return still(me) };
    let hull = hull_at(&deep.hunter, scenery.part());
    let eye = me + Vec3::new(9.0 - since, 4.0, 30.0 + 2.0 * since);
    // A little ahead of its middle, so that it comes into the picture and leaves it.
    let bow = hull * Vec3::new(0.0, 0.0, -70.0 + 20.0 * since);
    let near = (1.0 - (hull.translation.x - me.x).abs() / 260.0).max(0.0);
    cinema::Frame { eye, at: bow.lerp(me + Vec3::Y * 30.0, 0.3), lens: 70.0, shakes: 0.1 + 0.22 * near }
}

/// A mine on its cradle in front, and over it, far up, the keel.
fn the_hunter(scenery: &Scenery, since: f32) -> cinema::Frame {
    let world = &scenery.sim.world;
    let me = scenery.shown.player().position;
    let Some(deep) = world.deep() else { return still(me) };
    let hull = hull_at(&deep.hunter, scenery.part());
    // The cradle that it comes to next, and always the same one.
    let ahead = hull * Vec3::new(0.0, 0.0, -230.0 + 50.0 * since);
    let cradles = (0..8).map(|index| vec3(mech_sim::keelrest::cradle(index)));
    let cradle = cradles.min_by(|a, b| {
        let far = |at: &Vec3| at.with_y(0.0).distance(ahead.with_y(0.0));
        far(a).total_cmp(&far(b))
    });
    let cradle = cradle.unwrap_or(BASIN);
    let mine = cradle + Vec3::Y * 10.0;
    let out = (cradle - BASIN).with_y(0.0).normalize_or(Vec3::Z);
    let eye = mine - out * (40.0 - 3.0 * since) + out.cross(Vec3::Y) * 16.0 + Vec3::Y * (5.0 - 6.0 * smooth(since / 3.0));
    let up = smooth((since - 1.0) / 2.0);
    let at = mine.lerp((hull * Vec3::new(0.0, -10.0, -60.0)).lerp(mine, 0.25), up);
    cinema::Frame { eye, at, lens: 50.0 + 14.0 * up, shakes: 0.08 }
}

/// A mine has gone off under its keel: seen from beside it, so that all of it is in the picture.
fn it_is_hit(scenery: &Scenery, since: f32) -> cinema::Frame {
    let world = &scenery.sim.world;
    let me = scenery.shown.player().position;
    let Some(deep) = world.deep() else { return still(me) };
    let hunter = &deep.hunter;
    let hull = hull_at(hunter, scenery.part());
    let nth = usize::from(hunter.hits.clamp(1, 3)) - 1;
    let hole = hull * vec3(hunter.holes[nth]);
    // From the side that the player is on, and a little lower.
    let side = if (hull.rotation.inverse() * (me - hull.translation)).x < 0.0 { -1.0 } else { 1.0 };
    let eye = hull * Vec3::new(side * (118.0 + 12.0 * since), -46.0 - 6.0 * since, -95.0 - 14.0 * since);
    let at = hole.lerp(hull * Vec3::new(0.0, 2.0, -28.0), smooth(since / 1.2));
    cinema::Frame { eye: eye.with_y(eye.y.max(9.0)), at, lens: 58.0, shakes: 0.85 * (-since * 1.5).exp() + 0.05 }
}

/// It staggers on over the edge, and its lamps go out one length after another.
fn goes_down(scenery: &Scenery, since: f32) -> cinema::Frame {
    let me = scenery.shown.player().position;
    let Some(deep) = scenery.sim.world.deep() else { return still(me) };
    let hull = hull_at(&deep.hunter, scenery.part());
    let side = if (hull.rotation.inverse() * (me - hull.translation)).x < 0.0 { -1.0 } else { 1.0 };
    // Beside it at first, and then it gets away.
    let falls_back = smooth((since - 2.0) / 5.5);
    let off = Vec3::new(side * (122.0 - 46.0 * falls_back), -38.0 + 52.0 * falls_back, -78.0 + 268.0 * falls_back);
    let eye = hull * off;
    let at = hull * Vec3::new(0.0, 0.0, 10.0 - 30.0 * falls_back);
    let hits: f32 = mech_art::places::keelrest::GIVES_IN
        .iter()
        .map(|when| (since - when).max(-1.0))
        .map(|gone| if gone < 0.0 { 0.0 } else { 0.45 * (-gone * 2.6).exp() })
        .sum();
    cinema::Frame { eye: eye.with_y(eye.y.max(12.0)), at, lens: 60.0, shakes: 0.8 * (-since * 1.3).exp() + hits + 0.04 }
}

/// Nothing is left that makes a noise, and everything that lives there lights up, from the middle on.
fn wakes(scenery: &Scenery, since: f32) -> cinema::Frame {
    let me = scenery.shown.player().position;
    // Over the player's shoulder and up, toward the middle of the basin.
    let toward = (BASIN - me).with_y(0.0);
    let toward = if toward.length() < 30.0 { Vec3::NEG_Z } else { toward.normalize() };
    let rise = smooth((since - 0.4) / 5.6);
    let eye = me - toward * (24.0 + 64.0 * rise) + toward.cross(Vec3::Y) * 9.0 + Vec3::Y * (10.0 + 62.0 * rise);
    let at = me + toward * (60.0 + 60.0 * rise) + Vec3::Y * (12.0 - 22.0 * rise);
    cinema::Frame { eye, at, lens: 60.0 + 6.0 * rise, shakes: 0.0 }
}

/// For when there is nothing to be seen after all.
fn still(me: Vec3) -> cinema::Frame {
    cinema::Frame { eye: me + Vec3::new(0.0, 16.0, 46.0), at: me + Vec3::Y * 10.0, lens: 60.0, shakes: 0.0 }
}
