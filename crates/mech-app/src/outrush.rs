//! A colony whose air is on its way out, as it is drawn: tells the art what stands, what flies and how hard it
//! blows, and sets off the blasts as things come apart.

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::cinema::{self, Plays, Shot, View, smooth};
use crate::combat::Combat;
use crate::editor::Editor;
use crate::look::{Look, Style};
use crate::menu::{self, Menu};
use crate::scene::Sky;
use crate::sim::{Happened, PLAYER, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    places::{
        Block,
        bulkhead::{Cable, Flying, Outrush, What},
    },
};
use mech_sim::{
    Course, EventKind, Fixture, FixtureKind, Frame, GAPS, Gale, LASHES, Lash, Objective, Outcome, Piece, SHUTS, Stretch,
    TICKS_PER_SECOND, TOWER_FOOT, TOWER_PUSHES, TOWER_TOP, Tower, WALL_BREAKS, World, WreckKind,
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
    /// How far apart they were when it was won.
    held: f32,
    blown: f32,
    blasts: Vec<Blast>,
    /// The tower lay on the air when somebody last looked.
    floats: bool,
    dust: f32,
    dice: Dice,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Air {
        cut: Vec::new(),
        last_tick: 0,
        gap: GAPS[0] as f32,
        held: GAPS[0] as f32,
        blown: 0.0,
        blasts: Vec::new(),
        floats: false,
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

/// The moments that the camera shows by itself: the wall goes, somebody walks up the wind from where it was, the tower comes
/// down across the avenue, and it strikes. The doors come after the end, in [`look_on`].
pub fn shot(world: &World) -> Option<Shot> {
    /// How long before the wall breaks the camera is on its way down to the street, in ticks.
    const AHEAD: u32 = 48;
    let seconds = |ticks: u32| ticks as f32 / TICKS_PER_SECOND as f32;
    let (tick, gale, goal) = (world.tick, world.gale()?, world.mission.as_ref()?.goal()?);
    let me = vec3(world.mechs[PLAYER].position);
    if (WALL_BREAKS - AHEAD..WALL_BREAKS + 60).contains(&tick) {
        // Low behind whoever stands in the avenue, so that the wall is as high over them as it is.
        let there = me.x.abs() < 40.0 && me.y < 60.0 && me.z < 300.0;
        let side = if me.x > 0.0 { -15.0 } else { 15.0 };
        let eye =
            if there { Vec3::new(me.x + side, me.y + 13.0, (me.z + 38.0).max(-430.0)) } else { Vec3::new(-24.0, 9.0, -330.0) };
        let breaks = seconds(WALL_BREAKS.saturating_sub(tick));
        let view: View = Box::new(move |_, since| {
            let past = since - breaks;
            let shakes = if past < 0.0 { 0.0 } else { 0.35 + 0.65 * (-past * 1.1).exp() };
            // It is thrown back a little.
            let back = Vec3::new(0.0, 1.5, 9.0) * smooth(past / 0.5);
            let at = Vec3::new(0.0, 95.0, WALL).lerp(Vec3::new(0.0, 140.0, WALL), smooth(since / 3.0));
            cinema::Frame { eye: eye + back, at, lens: 66.0 - 8.0 * smooth(since / 2.0), shakes }
        });
        return Some(Shot { name: "wall", lasts: 4.4, blends: [0.7, 0.8], plays: Plays::HandsOff, view });
    }
    let rival = world.mechs.get(1).filter(|rival| rival.alive() && !world.arrives(1));
    if goal.objective == Objective::Breach(Stretch::Face) && rival.is_some() {
        // They are on their way already, and whoever plays flies on toward them. From up the wind, whichever way they turn, so
        // that what they came through is behind them.
        let side = if vec3(world.mechs[1].position).x > 0.0 { Vec3::NEG_X } else { Vec3::X };
        let view: View = Box::new(move |scenery, since| {
            let shown = &scenery.shown.0[1];
            let eye = shown.position + Vec3::Z * (46.0 - 5.0 * since) + side * (13.0 - 3.0 * since) + Vec3::Y * 4.0;
            cinema::Frame { eye, at: shown.position + Vec3::Y * 14.0, lens: 44.0, shakes: 0.3 }
        });
        // It cuts back, because there are houses on the way.
        return Some(Shot { name: "rival", lasts: 3.0, blends: [0.0, 0.0], plays: Plays::On, view });
    }
    match gale.tower.course {
        Course::Falls(since) if tick < since + 30 => {
            let view: View = Box::new(|_, since| {
                // Its roof comes down right in front of whoever stands there.
                let down = smooth((since - 0.6) / 3.4);
                let at = Vec3::new(-92.0, 150.0, 225.0).lerp(Vec3::new(-6.0, 46.0, 90.0), down);
                let shakes = 0.2 + 0.8 * smooth((since - 3.2) / 0.8);
                cinema::Frame { eye: Vec3::new(30.0, 8.0, -52.0), at, lens: 60.0 + 6.0 * down, shakes }
            });
            Some(Shot { name: "tower", lasts: 5.0, blends: [0.0, 0.6], plays: Plays::HandsOff, view })
        }
        Course::Sails(_) if gale.tower.left_to_go() < 66 => {
            let view: View = Box::new(|_, since| {
                let past = since - 0.55;
                let shakes = if past < 0.0 { 0.35 } else { 0.3 + 0.7 * (-past * 0.9).exp() };
                let at = Vec3::new(-6.0, 84.0, -690.0).lerp(Vec3::new(0.0, 100.0, WALL), smooth(since / 0.9));
                cinema::Frame { eye: Vec3::new(92.0, 30.0 + 4.0 * since, -560.0), at, lens: 62.0, shakes }
            });
            Some(Shot { name: "strike", lasts: 3.4, blends: [0.0, 0.7], plays: Plays::HandsOff, view })
        }
        _ => None,
    }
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

/// Where the loose end of a cable is, so many ticks after it was cut.
fn cable(foot: mech_sim::Vec3Fp, age: u32, part: f32) -> Cable {
    if age >= LASHES {
        return Cable::Gone;
    }
    let [before, now] = [age, age + 1].map(|age| vec3(Lash::ends(foot, age)[1]));
    Cable::Whips(before.lerp(now, part))
}

/// How far the top of a building leans over, in radians, once the air has pulled at it for so many seconds. The tower
/// goes a little further with every cable that is cut.
fn leans(top: usize, blows: f32, cut: usize, strength: f32) -> f32 {
    let (most, own) = if top == TOWER_TOP { (0.012 + 0.014 * cut as f32, 9.0) } else { (0.05, 5.0 + top as f32) };
    let sways = 0.15 * (blows * (0.9 + 0.13 * top as f32)).sin() * strength;
    most * (1.0 - (-blows / own).exp()) * (1.0 + sways)
}

/// How the tower lies between the last tick and the one before. The model's own up is toward its roof, which is ahead.
fn lies(tower: &Tower, part: f32) -> Transform {
    let place = |frame: &Frame| {
        let [x, y, z] = frame.axes.map(vec3);
        let turn = Quat::from_mat3(&Mat3::from_cols(x, -z, y)).normalize();
        Transform::from_translation(vec3(frame.at)).with_rotation(turn)
    };
    let [before, now] = tower.frames().map(|frame| place(&frame));
    Transform {
        translation: before.translation.lerp(now.translation, part),
        rotation: before.rotation.slerp(now.rotation, part),
        scale: Vec3::ONE,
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
        Some(since) => air.held * (1.0 - (since / falls).min(1.0).powi(2)),
        None => {
            // Nothing holds them any more once the tower has struck.
            let grinds = if gale.tower.course == Course::Stands { GRINDS } else { GRINDS * 1.6 };
            let (to, step) = (GAPS[gale.doors] as f32, grinds * time.delta_secs());
            air.held = air.gap + (to - air.gap).clamp(-step, step);
            air.held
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
    now.free = match gale.tower.course {
        Course::Struck(since) => Some(seconds((since + TOWER_PUSHES) as f32)).filter(|since| *since > 0.0),
        Course::Gone => Some(60.0),
        _ => None,
    };
    now.shut = won.map(|since| since - falls).filter(|since| *since >= 0.0);
    (now.gap, now.strength, now.blown) = (air.gap, strength, air.blown);
    let feet = of_kind(world, FixtureKind::Anchor).map(|anchor| anchor.position);
    now.cables =
        air.cut.iter().zip(feet).map(|(cut, foot)| cut.map_or(Cable::Holds, |cut| cable(foot, tick - cut, part))).collect();
    now.rams = of_kind(world, FixtureKind::Ram).map(Fixture::standing).collect();
    let blows = now.broke.unwrap_or(0.0).max(0.0);
    let top = world.parts().filter_map(|(piece, stands)| if let Piece::Top(top) = piece { Some((top, stands)) } else { None });
    let cut = air.cut.iter().flatten().count();
    now.tops = top.map(|(top, stands)| stands.then(|| leans(top, blows, cut, strength))).collect();
    now.flying.clear();
    if gale.tower.goes() {
        now.flying.push(Flying { what: What::Top(TOWER_TOP), at: lies(&gale.tower, part) });
    }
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
            // Its foot breaks from the side that lifts off to the one that it goes over.
            EventKind::TowerFalls => {
                let foot = vec3(TOWER_FOOT);
                for index in 0..16 {
                    let at = foot + Vec3::new(dice.spread(34.0), dice.range(0.0, 14.0), 28.0 - index as f32 * 3.8);
                    blast(at, dice.range(26.0, 58.0), index as f32 * 0.06, index % 3 == 0);
                }
            }
            EventKind::TowerStrikes { .. } => {
                blast(Vec3::new(0.0, 90.0, WALL + 30.0), 190.0, 0.0, true);
                for index in 0..44 {
                    // It goes on for as long as it takes to push all that out.
                    let after = index as f32 / 44.0 * 1.5;
                    let at = Vec3::new(dice.spread(110.0), dice.range(20.0, 230.0), WALL + dice.range(6.0, 60.0));
                    blast(at, dice.range(36.0, 96.0), after, index % 4 > 0);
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
    let clock = time.elapsed_secs();
    let Air { dust, dice, floats, blasts, .. } = &mut *air;
    *dust += time.delta_secs() * now.strength;
    let me = vec3(sim.player().position);
    let tower = sim.world.tower().filter(|tower| tower.floats());
    if let Some(tower) = tower
        && !*floats
    {
        // The street under it feels it, all along.
        for index in 0..18 {
            let (side, along) = (if index % 2 == 0 { 40.0 } else { -40.0 }, index as f32 * 9.5 - 80.0);
            let at = vec3(tower.frame.at).with_y(3.0) + Vec3::new(side, 0.0, along);
            blasts.push(Blast { at, size: dice.range(24.0, 44.0), when: clock + dice.range(0.0, 0.25), burns: false });
        }
    }
    *floats = tower.is_some();
    while *dust > EVERY {
        *dust -= EVERY;
        let mouth = dice.unit() < 0.5;
        let (at, size) = if let Some(tower) = tower.filter(|_| dice.unit() < 0.45) {
            // What it was built of goes on coming loose, at its broken foot and along its edges.
            let side = if dice.unit() < 0.5 { -29.0 } else { 29.0 };
            let own = if mouth {
                Vec3::new(dice.spread(28.0), dice.spread(28.0), 92.0)
            } else {
                Vec3::new(side, -26.0, dice.spread(80.0))
            };
            let [x, y, z] = tower.frame.axes.map(vec3);
            (vec3(tower.frame.at) + x * own.x + y * own.y + z * own.z, 20.0)
        } else if mouth {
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
