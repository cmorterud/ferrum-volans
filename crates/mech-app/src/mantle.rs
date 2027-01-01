//! Tells what lies on mechs and on the ground what the fight does to it: jets, blasts, blades and feet clear snow, ash and
//! sand away, and heat melts what can melt. What then comes off is let loose here, as clods, powder, steam and drops.
//! mech_art's mantle.rs keeps how much there is of it, and mantle.wesl draws it.
//!
//! All of it is for show. The simulation knows nothing about any of this.

use crate::{
    Draw,
    art::{self, Drawn},
    camera::ChaseCamera,
    look::art_shows,
    menu,
    replay::Leapt,
    sim::{Happened, Shown, Sim, step, vec3},
};
use bevy::prelude::*;
use mech_art::{
    fx::{self, Dice, Fx, Kind, Puff},
    impacts::Impacts,
    loose::{Loose, Thing},
    mantle::{Mantle, Shed, Weathers},
    mech::Mech as Body,
    moves::STEP,
};
use mech_sim::{EventKind, Strike, Stuff, Weapon};

/// Further off than this, nobody sees what comes off a mech.
const SEEN: f32 = 260.0;
/// Further off than this, lumps are too small to see, and one puff does for several.
const NEAR: f32 = 120.0;
/// This far behind the camera, things may still come into view before they are gone.
const BEHIND: f32 = 30.0;
/// At most this many clods and this many puffs come off everybody together in one frame.
const CLODS: usize = 26;
const PUFFS: usize = 44;
/// About how long a lit blade is.
const BLADE: f32 = 14.0;
/// Whoever comes this near to falling metal stands in its sparks.
const SPARKS: f32 = 75.0;
/// This low and this fast over the ground, a mech drags what lies there along behind it, in two curtains.
const LOW: f32 = 15.0;
const FAST: f32 = 130.0;
/// Each light mech marks the ground in one frame out of this many.
const TURNS: usize = 6;
const FOAM: Vec3 = Vec3::new(1.15, 0.98, 1.02);

#[derive(Resource)]
struct Weather {
    dice: Dice,
    last_tick: u32,
    afresh: bool,
    /// When the last blast that was seen to went off.
    seen: f32,
    owed: f32,
    clods: usize,
    puffs: usize,
    /// Whose turn it is to leave tracks.
    turn: usize,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Weather {
        dice: Dice(23),
        last_tick: 0,
        afresh: false,
        seen: 0.0,
        owed: 0.0,
        clods: 0,
        puffs: 0,
        turn: 0,
    })
    .add_systems(PreUpdate, leap)
    .add_systems(FixedUpdate, follow.after(step))
    .add_systems(
        Update,
        (begin, (ground, mechs).chain().run_if(not(menu::on_stage)))
            .chain()
            .in_set(Draw::Effects)
            .after(art::flames)
            .before(fx::draw)
            .run_if(art_shows),
    );
}

/// After a jump to another moment, everything lies as it did at first.
fn leap(mut leapt: MessageReader<Leapt>, mut weather: ResMut<Weather>) {
    weather.afresh |= leapt.read().last().is_some();
}

fn follow(sim: Res<Sim>, mut weather: ResMut<Weather>) {
    weather.afresh |= sim.world.tick < weather.last_tick;
    weather.last_tick = sim.world.tick;
}

/// In the hangar a mech is clean, and so it is in a new fight, until the place has its way with it.
fn begin(
    stage: (Res<menu::Menu>, Res<crate::editor::Editor>),
    mut was: Local<bool>,
    mut weather: ResMut<Weather>,
    mut mantle: ResMut<Mantle>,
    mut fx: ResMut<Fx>,
) {
    let on_stage = menu::on_stage(stage.0, stage.1);
    if std::mem::replace(&mut *was, on_stage) != on_stage || std::mem::take(&mut weather.afresh) {
        weather.afresh = false;
        mantle.again();
    }
    fx.lies = mantle.lays().in_the_air();
    (weather.clods, weather.puffs) = (CLODS, PUFFS);
}

/// What a shot of a kind does to what lies where it ends: how far it clears that, and how hot it is, from 0 to 1.
fn sweeps(weapon: Weapon) -> (f32, f32) {
    match weapon {
        Weapon::Rotary | Weapon::Downpour | Weapon::Scatter | Weapon::Quill | Weapon::Drone | Weapon::Slug => (1.7, 0.1),
        Weapon::Shell | Weapon::Hammer => (9.0, 0.35),
        Weapon::Mortar => (12.0, 0.5),
        Weapon::Missile | Weapon::Rocket | Weapon::Cluster | Weapon::Bomblet | Weapon::Spear | Weapon::Lure => (6.5, 0.45),
        Weapon::Plasma => (8.0, 1.0),
        Weapon::Cannon | Weapon::Crescent => (5.5, 0.9),
        Weapon::Rail | Weapon::Ward | Weapon::Rifle => (5.0, 0.3),
        Weapon::Beam | Weapon::Coil | Weapon::Twin | Weapon::Fan | Weapon::Swell | Weapon::Sting | Weapon::Blade => (3.2, 1.0),
        Weapon::Greatsword | Weapon::Harpoon | Weapon::Arc => (4.0, 0.3),
        Weapon::Bare | Weapon::Guard | Weapon::Brace => (0.0, 0.0),
    }
}

/// Clears the ground along the way that something went in this frame, which may be far.
fn sweep(mantle: &mut Mantle, to: Vec3, went: Vec3, reach: f32, much: f32, heat: f32) {
    let went = went.with_y(0.0);
    let times = (went.length() / reach).ceil().clamp(1.0, 8.0);
    for part in 0..times as u32 {
        mantle.clear(to.with_y(0.0) - went * (part as f32 / times), reach, much, heat);
    }
}

/// What shots and blasts do where they end.
fn ground(
    sim: Res<Sim>,
    impacts: Res<Impacts>,
    mut happened: MessageReader<Happened>,
    mut weather: ResMut<Weather>,
    mut mantle: ResMut<Mantle>,
    mut loose: ResMut<Loose>,
    fx: Res<Fx>,
    bodies: Query<(&Drawn, &Body)>,
    camera: Single<&Transform, With<ChaseCamera>>,
) {
    let near = |at: Vec3, reach: f32| {
        bodies.iter().filter(move |(drawn, body)| drawn.present && body.at.distance(at) < reach + 20.0).map(|(_, body)| body)
    };
    let water = sim.world.arena.ground == Stuff::Water;
    for Happened(event) in happened.read() {
        let (at, weapon, struck) = match event.kind {
            EventKind::Burst { weapon, at, .. } => (vec3(at), weapon, None),
            EventKind::Hit { weapon, at, .. } => (vec3(at), weapon, Some(event.mech)),
            _ => continue,
        };
        let (reach, hot) = sweeps(weapon);
        if reach == 0.0 {
            continue;
        }
        if struck.is_none() {
            mantle.clear(at, reach, 1.0, hot);
            let shows = in_view(&camera, at).is_some_and(|far| far < NEAR);
            if shows && reach > 3.0 && at.y.abs() < 2.5 && mantle.lays().returns > 0.0 {
                let Weather { dice, clods, .. } = &mut *weather;
                for _ in 0..((reach * 1.3) as usize).min(*clods) {
                    let out = (dice.ball() * Vec3::new(1.0, 0.0, 1.0) + Vec3::Y * dice.range(0.7, 1.9)) * dice.range(8.0, 19.0);
                    loose.throw(Thing::Clod, at + Vec3::Y * 0.6, out, dice.range(0.5, 1.5), false, fx.now);
                    *clods -= 1;
                }
            }
        }
        // Small shots only shake off what lay right there.
        let (far, hard) = if reach > 2.0 { (reach * 1.35, 0.95) } else { (4.5, 0.45) };
        for body in near(at, far) {
            mantle.knock(body, at, far, hard, hot > 0.6);
            if water && struck.is_none() && reach > 3.0 && at.y < 1.5 {
                mantle.douse(body, at.y, 16.0, 0.9 * (1.0 - body.at.distance(at) / (far + 20.0)));
            }
        }
    }
    for beam in sim.world.beams.iter().filter(|beam| beam.lands && beam.met.is_none()) {
        mantle.clear(vec3(beam.to), 3.4, 1.0, 1.0);
    }
    // And whatever else went up.
    let last = weather.seen;
    for blast in impacts.blasts().iter().filter(|blast| blast.born > last) {
        weather.seen = weather.seen.max(blast.born);
        let strong = blast.power.max(0.0).sqrt();
        if blast.muzzle {
            // What leaves a great gun blows away what lies under it.
            mantle.clear(blast.at.with_y(0.0), (strong * 7.0 - blast.at.y * 0.35).max(0.0), 0.8, 0.1);
            continue;
        }
        mantle.clear(blast.at - Vec3::Y * 2.0, strong * 5.5, 1.0, 0.5);
        for body in near(blast.at, strong * 10.0) {
            mantle.knock(body, blast.at, strong * 10.0, 0.9, true);
            mantle.sear(body, 0.5 * (1.0 - body.at.distance(blast.at) / (strong * 10.0 + 20.0)));
        }
    }
    // Light mechs leave tracks, too. There are many, and none gets far in a few frames, so they take turns.
    if mantle.lays().returns > 0.0 {
        weather.turn = (weather.turn + 1) % TURNS;
        let turn = weather.turn;
        let troop = |unit: usize| unit % TURNS == turn && sim.world.is_troop(unit);
        for (_, unit) in sim.world.units().filter(|(unit, is)| is.alive && troop(*unit)) {
            let (at, speed) = (vec3(unit.position), vec3(unit.velocity).length());
            if at.y < 1.5 && speed > 2.0 {
                mantle.clear(at, 2.2, 0.75, 0.0);
            }
        }
    }
    // Time began anew.
    if fx.now < weather.seen {
        weather.seen = fx.now;
    }
}

/// What a mech's own moves do, to what is on it and to what is under it.
fn mechs(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    mut happened: MessageReader<Happened>,
    mut weather: ResMut<Weather>,
    mut mantle: ResMut<Mantle>,
    mut loose: ResMut<Loose>,
    mut fx: ResMut<Fx>,
    bodies: Query<(&Drawn, &Body)>,
    camera: Single<&Transform, With<ChaseCamera>>,
) {
    let seconds = time.delta_secs();
    let happened: Vec<_> = happened.read().map(|Happened(event)| *event).collect();
    if seconds == 0.0 {
        return;
    }
    weather.owed = (weather.owed + seconds).min(0.1);
    let steps = (weather.owed / STEP) as u32;
    weather.owed -= steps as f32 * STEP;
    let world = &sim.world;
    let water = world.arena.ground == Stuff::Water;
    let stream = world.arena.stream(world.tick).map(|(min, max)| (vec3(min) + vec3(max)).with_y(0.0) / 2.0);
    for (drawn, body) in bodies.iter().filter(|(drawn, _)| drawn.present && drawn.mech < world.mechs.len()) {
        let (mech, shown) = (&world.mechs[drawn.mech], &shown.0[drawn.mech]);
        let (at, velocity) = (body.at, shown.velocity);
        let speed = velocity.length();
        // Not at the bottom of a crevasse: the map is of what lies at the height of 0.
        let over_ground = (-1.0..0.5).contains(&art::floor_under(&sim, at)) && at.y > -2.0;
        let exhausts = body.exhausts();
        let back = exhausts[0].1;
        for event in happened.iter().filter(|event| event.mech == drawn.mech) {
            match event.kind {
                // A launch shakes nearly all of it off at once, and digs a hole where it began.
                EventKind::Afterburner { charge } => {
                    let charge: f32 = charge.to_num();
                    mantle.shake(body, -velocity * 0.15 + Vec3::Y * 9.0, 0.4 + 0.35 * charge);
                    if over_ground && at.y < 14.0 {
                        let strong = (0.6 + 0.6 * charge) * (1.0 - at.y / 22.0);
                        let away = back.with_y(0.0).normalize_or_zero();
                        for far in 0..3 {
                            let reach = (13.0 - 2.5 * far as f32) * strong;
                            mantle.clear(at.with_y(0.0) + away * far as f32 * 11.0 * strong, reach, 1.0, 0.7);
                        }
                    }
                }
                EventKind::QuickBoost { .. } | EventKind::Reversed { .. } | EventKind::Vaulted | EventKind::Leapt { .. } => {
                    mantle.shake(body, -velocity * 0.1 + Vec3::Y * 4.0, 0.3);
                    if over_ground && at.y < 6.0 {
                        mantle.clear(at.with_y(0.0), 6.5, 0.85, 0.15);
                    }
                }
                EventKind::BladeSwung { strike: Strike::Lunge } => mantle.shake(body, -velocity * 0.1 + Vec3::Y * 4.0, 0.3),
                EventKind::Landed { speed } => {
                    let hard = (speed.to_num::<f32>() / 95.0).min(1.0);
                    mantle.shake(body, Vec3::NEG_Y * 2.0 - velocity * 0.1, 0.12 + 0.5 * hard);
                    if over_ground {
                        mantle.clear(at.with_y(0.0), 4.5 + 9.0 * hard, 0.95, 0.0);
                        if water {
                            mantle.douse(body, 0.0, 7.0 + 15.0 * hard, 1.0);
                        }
                    }
                }
                EventKind::HitWall { .. } | EventKind::Rammed { .. } | EventKind::Clash { .. } | EventKind::Parried { .. } => {
                    mantle.shake(body, Vec3::Y * 6.0, 0.55);
                }
                // The kick of its own guns.
                EventKind::Launched { weapon: Weapon::Shell | Weapon::Scatter | Weapon::Cluster, .. }
                | EventKind::Pierced { .. }
                | EventKind::BeamFired => mantle.shake(body, Vec3::Y * 3.0, 0.22),
                EventKind::Shocked { .. } => mantle.douse(body, at.y, 24.0, 1.0),
                EventKind::Burned { .. } => mantle.sear(body, 0.35),
                _ => {}
            }
        }
        // Jets that blow at the ground, and feet that slide over it.
        let thrust = body.drive.thrust;
        if over_ground {
            for (from, way, _) in exhausts.into_iter().filter(|(from, way, _)| thrust > 0.3 && from.y < 24.0 && way.y < -0.15) {
                let far = from.y / -way.y;
                if far < 34.0 {
                    let strong = thrust.min(1.4) * (1.0 - far / 34.0);
                    let reach = 3.0 + 5.5 * strong;
                    sweep(&mut mantle, from + way * far, velocity * seconds, reach, (1.3 * strong).min(1.0), strong * 0.8);
                }
            }
            if body.grounded {
                let slides = speed > 20.0;
                for (foot, _) in body.feet().into_iter().filter(|(foot, _)| slides || foot.y < 0.45) {
                    sweep(&mut mantle, foot, velocity * seconds, if slides { 2.3 } else { 2.0 }, 0.9, 0.0);
                }
            }
        }
        let low = (1.0 - at.y / LOW).clamp(0.0, 1.0) * ((velocity.with_y(0.0).length() - FAST) / 170.0).clamp(0.0, 1.0);
        if over_ground && low > 0.0 && !body.grounded {
            sweep(&mut mantle, at, velocity * seconds, 3.0 + 3.0 * low, 0.35 + 0.65 * low, 0.1);
            if let Some(far) = in_view(&camera, at).filter(|_| water || mantle.lays().returns > 0.0) {
                for step in (0..steps).step_by(if far < NEAR { 1 } else { 2 }) {
                    curtain(&mut fx, &mut weather.dice, at, velocity, step as f32 * STEP, low, water);
                }
            }
        }
        let blade = body.blade().filter(|_| mech.blade.lit()).map(|(root, way, _)| (root, root + way * BLADE));
        if let Some((root, tip)) = blade {
            let low = if tip.y < root.y { tip } else { root };
            if over_ground && low.y < 4.0 {
                mantle.clear(low.with_y(0.0), 2.6, 1.0, 1.0);
            }
        }
        if let Some(stream) = stream {
            let near = 1.0 - at.with_y(0.0).distance(stream) / SPARKS;
            if near > 0.0 {
                mantle.sear(body, near * 1.3 * seconds);
            }
        }
        let (mut spray, mut reaches) = (0.0, 1.0);
        if water && over_ground {
            let high = at.y.max(0.0);
            (spray, reaches) = if body.grounded {
                (0.5 + speed / 90.0, 7.0 + speed / 7.0)
            } else {
                (0.5 * thrust * (1.0 - high / 16.0).max(0.0), 12.0)
            };
        } else if over_ground && body.grounded && mantle.lays().returns > 0.0 && speed > 25.0 {
            // Its own legs get some of what its feet throw up.
            (spray, reaches) = ((speed / 110.0).min(1.0), 4.0 + speed / 16.0);
        }
        mantle.weather(
            body,
            &Weathers {
                seconds,
                speed,
                thrust,
                mouths: exhausts.map(|(from, way, _)| from + way * 1.5),
                blade,
                spray: spray.min(1.6),
                reaches,
                feet: at.y,
            },
        );
        // It drips for as long as it is wet.
        if steps > 0 && in_view(&camera, at).is_some_and(|far| far < NEAR) {
            let drips = mantle.drips(body);
            for _ in 0..2.min(drips.len()) {
                let (from, wet) = drips[(weather.dice.unit() * drips.len() as f32) as usize % drips.len()];
                if weather.dice.unit() < wet * 0.8 {
                    let dice = &mut weather.dice;
                    let drop =
                        drop_of(fx.now, from + dice.ball() * 0.8, velocity * 0.85 + dice.ball() * 1.5, dice.range(0.4, 0.8));
                    fx.puff(drop);
                }
            }
        }
    }
    for shed in mantle.take_shed() {
        if let Some(far) = in_view(&camera, shed.at) {
            comes_off(&shed, far < NEAR, &mantle, &mut weather, &mut loose, &mut fx);
        }
    }
}

/// What a mech that goes low and fast tears up on both sides of its way. `ago` is how many seconds ago it was there.
fn curtain(fx: &mut Fx, dice: &mut Dice, at: Vec3, velocity: Vec3, ago: f32, strong: f32, water: bool) {
    let ahead = velocity.with_y(0.0).normalize_or(Vec3::NEG_Z);
    let aside = Vec3::new(-ahead.z, 0.0, ahead.x);
    let from = (at - velocity * (ago + 0.02)).with_y(0.6);
    for side in [-1.0, 1.0] {
        let up = dice.range(9.0, 21.0) * (0.5 + 0.5 * strong);
        fx.puff(Puff {
            kind: Kind::Smoke,
            born: fx.now,
            life: dice.range(0.7, 1.25) * if water { 0.8 } else { 1.2 },
            at: from + aside * side * dice.range(1.5, 4.0) - ahead * dice.range(0.0, 8.0),
            velocity: aside * side * dice.range(8.0, 20.0) + Vec3::Y * up + velocity * 0.12,
            drag: if water { 0.6 } else { 1.7 },
            size: Vec2::new(1.8, 7.0) * (0.7 + 0.5 * strong),
            color: if water { FOAM } else { fx.dust() },
            hide: 0.3 + 0.2 * strong,
            seed: dice.unit(),
            weight: if water { 26.0 } else { 7.0 },
        });
    }
}

/// How far off it is, or nothing where nobody would see it. In a big battle most of it is there.
fn in_view(camera: &Transform, at: Vec3) -> Option<f32> {
    let to = at - camera.translation;
    (to.length() < SEEN && to.dot(camera.forward().as_vec3()) > -BEHIND).then_some(to.length())
}

fn drop_of(born: f32, at: Vec3, velocity: Vec3, life: f32) -> Puff {
    Puff {
        kind: Kind::Streak,
        born,
        life,
        at,
        velocity,
        drag: 0.3,
        size: Vec2::new(0.07, 0.04),
        color: FOAM * 0.7,
        hide: 0.3,
        seed: 0.0,
        weight: 28.0,
    }
}

/// Lets loose what came off one part: lumps of it that fall, powder that hangs in the air, steam or drops.
fn comes_off(shed: &Shed, near: bool, mantle: &Mantle, weather: &mut Weather, loose: &mut Loose, fx: &mut Fx) {
    let Weather { dice, clods, puffs, .. } = weather;
    let (born, carried) = (fx.now, shed.carried);
    let wide = shed.size.clamp(1.0, 9.0);
    if shed.steam {
        if *puffs > 0 {
            *puffs -= 1;
            fx.puff(Puff {
                kind: Kind::Smoke,
                born,
                life: dice.range(0.6, 1.3),
                at: shed.at + dice.ball() * wide * 0.3,
                velocity: carried * 0.5 + Vec3::Y * dice.range(3.0, 7.0) + dice.ball() * 1.5,
                drag: 1.6,
                size: Vec2::new(0.5, 2.6),
                color: Vec3::splat(0.9),
                hide: 0.2,
                seed: dice.unit(),
                weight: -2.0,
            });
        }
        return;
    }
    if shed.much == 0.0 {
        for _ in 0..3.min(*puffs) {
            *puffs -= 1;
            let way = carried * 0.7 + shed.way * dice.range(0.3, 0.9) + dice.ball() * 5.0;
            fx.puff(drop_of(born, shed.at + dice.ball() * wide * 0.3, way, dice.range(0.3, 0.7)));
        }
        return;
    }
    // What lies thicker breaks off in lumps.
    let lumps = if mantle.lays().thick > 0.07 { (shed.much * wide * 0.9).ceil() as usize } else { (shed.much * 1.6) as usize };
    let lumps = if shed.way == Vec3::ZERO { usize::from(dice.unit() < 0.35) } else { lumps };
    for _ in 0..if near { lumps.min(4).min(*clods) } else { 0 } {
        *clods -= 1;
        let way = carried * 0.8 + shed.way * dice.range(0.3, 1.0) + dice.ball() * 4.0;
        let size = dice.range(0.24, 0.5) * wide.sqrt();
        loose.throw(Thing::Clod, shed.at + dice.ball() * wide * 0.25, way, size, false, born);
    }
    let Some(color) = mantle.lays().in_the_air() else { return };
    // A blast drives it out well past its own fire, where it hangs for a while and sinks.
    let driven = shed.way.length() > 12.0;
    let most = if driven && near && wide > 2.0 { 1 + (shed.much * 3.5) as usize } else { 1 };
    for _ in 0..most.min(*puffs) {
        *puffs -= 1;
        let (life, goes) = if driven { (dice.range(0.9, 2.1), dice.range(0.5, 1.3)) } else { (dice.range(0.5, 1.2), 0.5) };
        fx.puff(Puff {
            kind: Kind::Smoke,
            born,
            life,
            at: shed.at + dice.ball() * wide * 0.25,
            velocity: carried * 0.55 + shed.way * goes + dice.ball() * if driven { 7.0 } else { 2.5 },
            drag: if driven { 1.7 } else { 2.2 },
            size: Vec2::new(0.5 + 0.1 * wide, 1.6 + 0.5 * wide),
            color,
            hide: (0.22 + 0.4 * shed.much).min(0.5),
            seed: dice.unit(),
            weight: 5.0,
        });
    }
}
