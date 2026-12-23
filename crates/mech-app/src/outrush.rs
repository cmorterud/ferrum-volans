//! A colony whose air is on its way out, as it is drawn: tells the art what stands, what flies and how hard it
//! blows, and sets off the blasts as things come apart.

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::combat::Combat;
use crate::editor::Editor;
use crate::look::{Look, Style};
use crate::menu::{self, Menu};
use crate::scene::Sky;
use crate::sim::{Happened, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    places::{
        Block,
        bulkhead::{Flying, Outrush, What},
    },
};
use mech_sim::{
    EventKind, Fixture, FixtureKind, GAPS, Gale, Outcome, Piece, SHUTS, TICKS_PER_SECOND, WALL_BREAKS, World, WreckKind,
};
use std::f32::consts::TAU;

/// The wall, and the middle of the hole in it.
const WALL: f32 = -800.0;
const MIDDLE: Vec3 = Vec3::new(0.0, 210.0, -790.0);
/// How fast a door grinds on, in metres a second.
const GRINDS: f32 = 17.0;
/// Blasts that wait for their turn.
const MOST_BLASTS: usize = 90;

struct Blast {
    at: Vec3,
    size: f32,
    when: f32,
    /// Whether it is fire, or only dust.
    burns: bool,
}

#[derive(Resource)]
struct Air {
    /// The tick each anchor was cut in.
    cut: Vec<Option<u32>>,
    last_tick: u32,
    gap: f32,
    blown: f32,
    blasts: Vec<Blast>,
    dust: f32,
    dice: Dice,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Air {
        cut: Vec::new(),
        last_tick: 0,
        gap: GAPS[0] as f32,
        blown: 0.0,
        blasts: Vec::new(),
        dust: 0.0,
        dice: Dice(83),
    })
    .init_resource::<Outrush>()
    .add_systems(Update, tell.before(Draw::Art).before(Draw::Effects))
    .add_systems(Update, (break_up, go_off, raise_dust).chain().in_set(Draw::Effects))
    .add_systems(Update, look_on.in_set(Draw::Camera).run_if(not(menu::on_stage).and_then(closing)));
}

/// The tops of buildings that come off, in their order.
pub fn tops(world: &World) -> Vec<Block> {
    let props = world.parts().zip(world.arena.props());
    let top = props.filter(|((piece, _), _)| matches!(piece, Piece::Top(_)));
    top.map(|(_, prop)| Block { min: vec3(prop.solid.min), max: vec3(prop.solid.max), ice: false }).collect()
}

fn of_kind(world: &World, kind: FixtureKind) -> impl Iterator<Item = &Fixture> {
    world.fixtures().iter().filter(move |fixture| fixture.kind == kind)
}

pub fn feet(world: &World, kind: FixtureKind) -> Vec<Vec3> {
    of_kind(world, kind).map(|fixture| vec3(fixture.position)).collect()
}

/// Seconds from the end of it until the view goes over to the doors.
const TURNS: f32 = 0.3;
/// And to the words about how it ended.
pub const ENDS: f32 = 6.0;
/// How wide the view on the doors is, in degrees.
const FOV: f32 = 62.0;

fn since_won(world: &World) -> Option<f32> {
    world.gale()?;
    let mission = world.mission.as_ref().filter(|mission| mission.outcome == Some(Outcome::Won))?;
    Some(world.tick.saturating_sub(mission.ended) as f32 / TICKS_PER_SECOND as f32)
}

/// A run condition: it is won, and the doors are seen closing.
pub fn closing(sim: Res<Sim>) -> bool {
    is_closing(&sim)
}

pub fn is_closing(sim: &Sim) -> bool {
    since_won(&sim.world).is_some_and(|since| since >= TURNS)
}

/// The camera stands in the avenue and looks up at the doors as they fall shut, wherever the mech is.
fn look_on(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let Some(since) = since_won(&sim.world) else { return };
    let since = since + fixed.overstep_fraction() / TICKS_PER_SECOND as f32;
    // Back over the city, once they are shut.
    let part = 1.0 - (-since * since / 14.0).exp();
    let at = Vec3::new(-14.0, 80.0, -340.0).lerp(Vec3::new(20.0, 215.0, 130.0), part);
    // It is felt here a moment after it is seen.
    let past = since - SHUTS as f32 / TICKS_PER_SECOND as f32 - 0.1;
    let force = if past < 0.0 { 0.0025 } else { 0.022 * (-past * 1.8).exp() };
    let shake = Quat::from_euler(EulerRot::YXZ, (since * 61.0).sin() * force, (since * 73.0).sin() * force, 0.0);
    let (mut transform, mut projection) = camera.into_inner();
    *transform = Transform::from_translation(at).looking_at(Vec3::new(0.0, 210.0 - 60.0 * part, WALL), Vec3::Y);
    transform.rotation *= shake;
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = FOV.to_radians();
    }
    sky.translation = at;
}

/// Whether what stands in the hole of a wall is there already.
pub fn has_come(now: &Outrush) -> bool {
    now.broke.is_none_or(|since| since >= 0.0)
}

/// How hard it shakes whoever is at this place, from 0 to 1.
pub fn shakes(world: &World, at: Vec3) -> f32 {
    let Some(gale) = world.gale() else { return 0.0 };
    let strength = gale.strength.to_num::<f32>();
    let near = 1.0 - (at.distance(MIDDLE) / 900.0).min(1.0);
    (strength * (0.07 + 0.2 * near) + (strength - 1.0).max(0.0) * 0.22).min(0.5)
}

fn what(kind: WreckKind, id: u32) -> What {
    match kind {
        WreckKind::Crate => What::Crate,
        WreckKind::Truck => What::Truck,
        WreckKind::Slab if id.is_multiple_of(2) => What::Slab,
        WreckKind::Slab => What::Slate,
        WreckKind::Tram => What::Tram,
        WreckKind::Top(top) => What::Top(top),
    }
}

fn angle(turn: f32) -> f32 {
    turn / 65_536.0 * TAU
}

fn tell(
    time: Res<Time>,
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    menu: Res<Menu>,
    editor: Res<Editor>,
    mut air: ResMut<Air>,
    mut now: ResMut<Outrush>,
) {
    let world = &sim.world;
    let Some((mission, gale)) = world.mission.as_ref().and_then(|mission| Some((mission, world.gale()?))) else {
        if now.broke.is_some() {
            *now = Outrush::default();
        }
        return;
    };
    let (tick, part, air) = (world.tick, fixed.overstep_fraction(), &mut *air);
    let looked = now.broke.is_some() && tick >= air.last_tick;
    if !looked {
        air.cut.clear();
        air.blasts.clear();
        (air.gap, air.blown) = (GAPS[gale.doors] as f32, 0.0);
    }
    air.last_tick = tick;
    let seconds = |since: f32| (tick as f32 - since + part) / TICKS_PER_SECOND as f32;
    air.cut.resize(of_kind(world, FixtureKind::Anchor).count(), None);
    for (cut, anchor) in air.cut.iter_mut().zip(of_kind(world, FixtureKind::Anchor)) {
        // What was gone before anybody looked has been gone for long.
        let since = if looked { tick } else { tick.saturating_sub(36_000) };
        *cut = if anchor.standing() { None } else { cut.or(Some(since)) };
    }
    let won = (mission.outcome == Some(Outcome::Won)).then(|| seconds(mission.ended as f32));
    let falls = SHUTS as f32 / TICKS_PER_SECOND as f32;
    air.gap = match won {
        // They fall shut, faster and faster.
        Some(since) => GAPS[GAPS.len() - 2] as f32 * (1.0 - (since / falls).min(1.0).powi(2)),
        None => {
            let (to, step) = (GAPS[gale.doors] as f32, GRINDS * time.delta_secs());
            air.gap + (to - air.gap).clamp(-step, step)
        }
    };
    let staged = menu::on_stage(menu, editor);
    let strength = if staged { 1.0 } else { gale.strength.to_num::<f32>() };
    air.blown += strength * world.tuning.air_speed.to_num::<f32>() * time.delta_secs();
    now.broke = Some(seconds(WALL_BREAKS as f32));
    if staged {
        // Behind the menu the fight hasn't begun, and it looks as it will a while after the wall broke.
        now.broke = Some(60.0);
    }
    now.free = won;
    now.shut = won.map(|since| since - falls).filter(|since| *since >= 0.0);
    (now.gap, now.strength, now.blown) = (air.gap, strength, air.blown);
    now.cut = air.cut.iter().map(|cut| cut.map(|cut| seconds(cut as f32))).collect();
    now.rams = of_kind(world, FixtureKind::Ram).map(Fixture::standing).collect();
    now.tops = world.parts().filter(|(piece, _)| matches!(piece, Piece::Top(_))).map(|(_, stands)| stands).collect();
    now.flying.clear();
    for wreck in &gale.wrecks {
        // What is shown lies between the last tick and the one before.
        let back = if wreck.rests { 0.0 } else { part - 1.0 };
        let at = vec3(wreck.at) + vec3(wreck.velocity) * back / TICKS_PER_SECOND as f32;
        let turned = |angle_now: u16, spin: i16| angle(f32::from(angle_now) + f32::from(spin) * back);
        let turn =
            Quat::from_rotation_y(turned(wreck.yaw, wreck.spin.1)) * Quat::from_rotation_x(turned(wreck.tilt, wreck.spin.0));
        // What comes from nowhere grows, too far off for anybody to see it.
        let grown =
            if matches!(wreck.kind, WreckKind::Top(_) | WreckKind::Crate) { 1.0 } else { (f32::from(wreck.age) / 14.0).min(1.0) };
        let place = Transform { translation: at, rotation: turn, scale: Vec3::splat(grown.max(0.01)) };
        now.flying.push(Flying { what: what(wreck.kind, wreck.id), at: place });
    }
}

fn break_up(time: Res<Time>, sim: Res<Sim>, mut happened: MessageReader<Happened>, mut air: ResMut<Air>) {
    let now = time.elapsed_secs();
    let Air { blasts, dice, .. } = &mut *air;
    let mut blast = |at, size, after, burns| blasts.push(Blast { at, size, when: now + after, burns });
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::WallBroke => {
                blast(MIDDLE + Vec3::Z * 20.0, 330.0, 0.0, true);
                for index in 0..34 {
                    // Outward from the middle, and most of it along the edge.
                    let (turn, far) = (dice.unit() * TAU, 0.35 + 0.65 * dice.unit().sqrt());
                    let at = MIDDLE + Vec3::new(turn.cos() * 230.0 * far, 40.0 + turn.sin() * 260.0 * far, dice.range(0.0, 60.0));
                    let at = at.with_y(at.y.max(12.0));
                    blast(at, dice.range(45.0, 120.0), far * 0.7 + dice.range(0.0, 0.3), index % 3 > 0);
                }
            }
            EventKind::TornOff { top, .. } => {
                let Some(top) = tops(&sim.world).get(top).copied() else { continue };
                let size = top.size();
                for _ in 0..9 {
                    let off = Vec3::new(dice.spread(0.5), 0.0, dice.spread(0.5)) * size;
                    let at = Vec3::new((top.min.x + top.max.x) / 2.0, top.min.y, (top.min.z + top.max.z) / 2.0) + off;
                    blast(at, dice.range(22.0, 46.0), dice.range(0.0, 0.5), dice.unit() < 0.4);
                }
            }
            EventKind::DoorsClose { place } if place + 1 == GAPS.len() => {
                for step in 0..11 {
                    let at = Vec3::new(0.0, 20.0 + 60.0 * step as f32, WALL + 26.0);
                    blast(at, dice.range(70.0, 130.0), 0.02 * step as f32, step % 2 == 0);
                }
            }
            EventKind::DoorsClose { place } => {
                for side in [-1.0, 1.0] {
                    for _ in 0..5 {
                        let at = Vec3::new(side * GAPS[place] as f32, dice.range(5.0, 460.0), WALL + 26.0);
                        blast(at, dice.range(16.0, 34.0), dice.range(0.0, 1.2), true);
                    }
                }
            }
            EventKind::WreckBroke { kind, at, .. } => {
                let (radius, half) = kind.reach();
                let size: f32 = (radius + half).to_num();
                blast(vec3(at), size * 2.0, 0.0, matches!(kind, WreckKind::Truck | WreckKind::Tram));
            }
            EventKind::WreckFell { at, .. } => blast(vec3(at).with_y(1.0), 18.0, 0.0, false),
            _ => {}
        }
    }
    let over = blasts.len().saturating_sub(MOST_BLASTS);
    blasts.drain(..over);
}

fn go_off(
    time: Res<Time>,
    look: Res<Look>,
    now: Res<Outrush>,
    mut air: ResMut<Air>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
) {
    let clock = time.elapsed_secs();
    let Air { blasts, dice, .. } = &mut *air;
    // All of it is drawn off to the hole.
    let wind = Vec3::NEG_Z * 42.0 * now.strength;
    blasts.retain(|blast| {
        if blast.when > clock {
            return true;
        }
        if look.shown == Style::Art {
            let born = fx.now;
            if blast.burns {
                fx.explosion(blast.at, blast.size, dice);
            }
            for _ in 0..if blast.burns { 1 } else { 4 } {
                fx.puff(Puff {
                    kind: Kind::Smoke,
                    born,
                    life: dice.range(1.2, 2.4),
                    at: blast.at + dice.ball() * blast.size * 0.25,
                    velocity: dice.ball() * blast.size * 0.4 + wind,
                    drag: 0.3,
                    size: Vec2::new(0.35, 1.1) * blast.size,
                    color: Vec3::new(0.3, 0.28, 0.25),
                    hide: 0.5,
                    seed: dice.unit(),
                    weight: 0.0,
                });
            }
            for _ in 0..4 {
                let away = dice.ball() * dice.range(20.0, 70.0) + wind * 1.4;
                let size = dice.range(1.2, 3.4) * (blast.size / 40.0).clamp(0.5, 2.2);
                loose.throw(Thing::Shard, blast.at + dice.ball() * blast.size * 0.2, away, size, blast.burns, born);
            }
        } else {
            combat.explode(blast.at, blast.size / 4.0, Vec3::new(2.8, 1.4, 0.6));
        }
        if blast.burns {
            combat.flash(blast.at, Vec3::new(1.0, 0.6, 0.28), 6.0e5 * blast.size * blast.size, 0.4);
        }
        false
    });
}

/// Dust that is dragged along the streets and out at the mouth. Only a few clouds, because they are dear.
fn raise_dust(time: Res<Time>, look: Res<Look>, sim: Res<Sim>, now: Res<Outrush>, mut air: ResMut<Air>, mut fx: ResMut<Fx>) {
    /// Seconds from one cloud to the next.
    const EVERY: f32 = 0.11;
    if look.shown != Style::Art || now.strength < 0.1 {
        return;
    }
    let Air { dust, dice, .. } = &mut *air;
    *dust += time.delta_secs() * now.strength;
    let me = vec3(sim.player().position);
    while *dust > EVERY {
        *dust -= EVERY;
        let mouth = dice.unit() < 0.5;
        let (at, size) = if mouth {
            let side = if dice.unit() < 0.5 { -1.0 } else { 1.0 };
            (Vec3::new(side * dice.range(60.0, now.gap + 90.0), dice.range(2.0, 60.0), WALL + dice.range(70.0, 190.0)), 30.0)
        } else {
            // Ahead of whoever looks down the wind, and never on top of them.
            (Vec3::new(dice.spread(58.0), 1.5, me.z - dice.range(60.0, 260.0)), 12.0)
        };
        if at.z < WALL {
            continue;
        }
        let toward = (MIDDLE.with_y(at.y + 30.0) - at).normalize_or(Vec3::NEG_Z);
        let born = fx.now;
        fx.puff(Puff {
            kind: Kind::Smoke,
            born,
            life: dice.range(1.3, 2.1),
            at,
            velocity: toward * dice.range(60.0, 95.0) * now.strength,
            drag: 0.0,
            size: Vec2::new(0.4, 1.2) * size,
            color: Vec3::new(0.34, 0.32, 0.28),
            hide: 0.22,
            seed: dice.unit(),
            weight: 0.0,
        });
    }
}

/// What the screen says about the air: how long somebody has out in space, or that a gust is on its way.
pub fn warning(world: &World) -> Option<(String, bool)> {
    let gale = world.gale()?;
    if let Some(left) = world.air_left() {
        return Some((format!("GET BACK INSIDE   {:.1}", left.to_num::<f32>()), true));
    }
    let blows = gale.strength > 0 && world.mission.as_ref().is_some_and(|mission| mission.outcome.is_none());
    match Gale::gust(world.tick) {
        mech_sim::Blow::Rumbles(_) if blows => Some(("GUST COMING".into(), false)),
        _ => None,
    }
}
