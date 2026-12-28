//! Towers that topple and bridges that drop, as they are drawn. What comes down, which way and when, the simulation says
//! (`mech_sim::topple`). Here their models go along with it, and marks on the ground say the rest without a word: amber
//! corners round the foot of whatever can be brought down, the lane it would fall on while the player aims at it, and that
//! lane in full while it falls.
//!
//! What a blade goes through is cut along the very line that this leaves on the wall (`rip.rs`, `mech_art::cleave`), beside the
//! game while the blade is still in there. Then both parts go their own ways.
//!
//! All of it follows from the state of the fight and not from its events, so that a fight that starts over, or goes on from
//! somewhere else, looks right as well. Only dust, sparks and shaking come from events.

use crate::art::Root;
use crate::combat::{Combat, Quads, spark};
use crate::dust::Dust;
use crate::look::art_shows;
use crate::rip::out_of;
use crate::sim::{Happened, PLAYER, Sim, step, vec3};
use crate::{Draw, ruins};
use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use mech_art::cleave::{Cleaving, Cleft, Tunnel};
use mech_art::fx::{Dice, Fx};
use mech_art::loose::Loose;
use mech_art::models::Rehearsal;
use mech_art::severed::{Bench, Inside, Standing};
use mech_art::slice::Plane;
use mech_sim::{EventKind, Fate, Footing, Fp, Landmark, Meets, Place, STANDS_OUT, Strip, Toppling, Vec3Fp, Wear, World};
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::{FRAC_PI_2, TAU};

/// The marks of what can be brought down, of what is about to come down, and of what comes down on somebody.
const LAMP: Vec3 = Vec3::new(2.6, 1.25, 0.18);
const WORN: Vec3 = Vec3::new(4.6, 0.55, 0.12);
const DANGER: Vec3 = Vec3::new(6.5, 0.7, 0.3);
/// How far one leans that has cracked.
const LEAN: f32 = 0.03;
/// How much wider than what falls its lane is drawn, on each side. The ground kicks there as well, and whoever shoots at a tower
/// would see nothing of a lane that is only as wide as that.
const WIDER: f32 = 14.0;
/// How far off the player may be to be shown what would come of a shot, in metres.
const SHOWN: f32 = 520.0;

pub fn plugin(app: &mut App) {
    app.init_resource::<Lanes>().add_systems(FixedUpdate, foresee.after(step)).add_systems(
        Update,
        (((stand, tear_open).run_if(resource_exists::<Root>), raise_dust.run_if(art_shows)).chain(), glint)
            .after(Draw::Camera)
            .before(Draw::Effects),
    );
}

/// The lane under what the player aims at.
#[derive(Resource, Default)]
pub struct Lanes {
    /// Which landmark, where it would land, and whether there is somebody to land on.
    aimed: Option<(usize, Strip, bool)>,
    /// How much of it shows, from 0 to 1.
    shows: f32,
}

/// Works out what a shot would bring down now.
fn foresee(sim: Res<Sim>, mut lanes: ResMut<Lanes>) {
    let world = &sim.world;
    let mech = sim.player();
    let aimed = (world.topples() && mech.alive() && !mech.commit.poised).then(|| {
        let locked = mech.lock_target.filter(|_| mech.locked).map(|foe| world.unit(foe.into()).middle());
        let far = Fp::from_num(SHOWN);
        world.in_the_way(
            PLAYER,
            locked.unwrap_or_else(|| mech.middle() + mech_sim::mech::look(mech.aim_yaw, mech.aim_pitch).scaled(far)),
        )
    });
    let near = |(landmark, _): &(usize, Strip)| {
        let gap = vec3(world.arena.landmarks[*landmark].blocks[0].middle() - mech.middle());
        gap.with_y(0.0).length() < SHOWN
    };
    match aimed.flatten().filter(near) {
        Some((landmark, lane)) => {
            let side = world.side(PLAYER);
            let falls_on = (0..world.crowd()).any(|unit| world.side(unit) != side && world.is_in_lane(unit, &lane));
            lanes.aimed = Some((landmark, lane, falls_on));
            lanes.shows = (lanes.shows + 0.12).min(1.0);
        }
        None => lanes.shows = (lanes.shows - 0.07).max(0.0),
    }
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let share = ((at - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

fn radians(yaw: u16) -> f32 {
    f32::from(yaw) / 65_536.0 * TAU
}

/// A part of something great that goes its own way down.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// All of a tower, or what is over the cut. All of what a bridge carries.
    Whole,
    /// What a tower was cut off from.
    Stump,
    /// What holds up a bridge, by the middle of its foot.
    Leg(Vec3),
    /// One side of a bridge that was cut in two: the way from the cut to its other end, as long as that is.
    Span(Vec3),
    /// Both parts of a leg that was cut.
    Thigh(Vec3),
    Shin(Vec3),
}

/// The steepest that a cut goes down into a tower.
const STEEP: f32 = 0.38;

/// The plane of the cut that a blade makes through something great along this line on its outside, what is on the outer side of
/// it and on the other one, and which of its blocks are cut. What is over it slides off.
fn through(mark: &Landmark, line: [Vec3Fp; 2]) -> (Plane, [Part; 2], Vec<usize>) {
    let [from, to] = line.map(vec3);
    let (at, way) = (from.midpoint(to), (to - from).normalize_or(Vec3::X));
    let out = out_of(mark, at, way);
    // Down into the wall, and along the line exactly.
    let tilted = |slope: f32| (Vec3::Y - way.with_y(0.0) * way.y / (1.0 - way.y * way.y) - out * slope).normalize();
    let deep = |block: &mech_sim::Solid| vec3(block.max - block.min).dot(out.abs());
    let feet = feet_of(mark);
    if mark.fate != Fate::Drops {
        let over = mark.loose(&Wear { cut: Some(line), ..default() });
        let half = deep(&over.blocks[0]) / 2.0;
        // No further down, or it would reach further than its lane once it lies there. All of it is over the tower's foot.
        let high = from.y.min(to.y) - vec3(mark.blocks[0].min).y;
        let slope = STEEP.min(7.0 / half).min((high - 2.0) / (2.0 * half));
        // What falls to the side has its whole slope from the line.
        let slope = if mark.made { 0.0 } else { slope };
        return (Plane::new(at, tilted(slope)), [Part::Whole, Part::Stump], (0..feet.len()).collect());
    }
    if out == Vec3::Y {
        let block = &mark.blocks[0];
        let (min, max) = (vec3(block.min), vec3(block.max));
        let along = if max.x - min.x > max.z - min.z { Vec3::X } else { Vec3::Z };
        let half = (max - min).dot(along) / 2.0;
        let off = (at - (min + max) / 2.0).dot(along);
        let parts = [Part::Span(along * (half - off)), Part::Span(-along * (half + off))];
        return (Plane::new(at, along + Vec3::Y * 0.2), parts, vec![0]);
    }
    let holds = |block: &mech_sim::Solid| {
        let (min, max) = (vec3(block.min) - 0.1, vec3(block.max) + 0.1);
        at.cmpge(min).all() && at.cmple(max).all()
    };
    let legs = mark.blocks.iter().enumerate().skip(1);
    let (number, block) = legs.clone().find(|(_, block)| holds(block)).or(legs.last()).unwrap_or((0, &mark.blocks[0]));
    let slope = 0.3_f32.min((from.y.min(to.y) - vec3(block.min).y - 2.0) / deep(block)).max(0.0);
    (Plane::new(at, tilted(slope)), [Part::Thigh(feet[number]), Part::Shin(feet[number])], vec![number])
}

/// How far something great has moved from where it was built, `share` of the way from the last tick to the next and `since`
/// seconds after it cracked, came loose or landed.
fn moved(
    mark: &Landmark,
    wear: &Wear,
    falls: Option<&Toppling>,
    share: f32,
    since: f32,
    part: Part,
    cut: Option<&Plane>,
) -> Transform {
    if mark.fate == Fate::Drops {
        return dropped(mark, wear, falls, share, since, part);
    }
    if part == Part::Stump {
        return Transform::default();
    }
    if mark.fate == Fate::Slips {
        return slipped(mark, wear, falls, share, cut);
    }
    let base = vec3(mark.blocks[0].middle()).with_y(vec3(mark.blocks[0].min).y);
    let way = Quat::from_rotation_y(radians(wear.yaw)) * Vec3::NEG_Z;
    let lean = LEAN * smooth(0.0, 0.3, since) * (1.0 + 0.5 * (-since * 4.0).exp() * (since * 16.0).sin());
    let (tilt, turned) = match wear.footing {
        Footing::Stands => (0.0, 0.0),
        Footing::Cracked => (lean, 0.0),
        Footing::Falls => falls.map_or((0.0, 0.0), |one| {
            let gone = one.takes - one.left;
            let [was, is] = [gone.saturating_sub(1), gone].map(|ticks| radians(one.tilt_at(ticks)));
            let tilt = was + (is - was) * share;
            (if cut.is_some() { tilt } else { tilt.max(LEAN) }, smooth(0.0, 0.55, tilt / FRAC_PI_2))
        }),
        // It springs back from the ground a little, for all its weight.
        Footing::Lies => (FRAC_PI_2 - 0.03 * (-since * 5.0).exp() * (since * 9.0).sin().abs(), 1.0),
    };
    // It comes to lie on one of its sides.
    let turn = i32::from(wear.yaw.wrapping_add(0x2000) & 0x3FFF) - 0x2000;
    let turn = turn as f32 / 65_536.0 * TAU * turned;
    let lane = mark.lane(wear.yaw);
    let slides = mark.slides.to_num::<f32>();
    let edge = Vec3::new(lane.from.x.to_num(), base.y, lane.from.z.to_num()) - way * slides;
    let (edge, slope) = match cut {
        Some(plane) => {
            // How far it goes down for each metre along the way that the tower falls, and how high it is at that edge.
            let slope = plane.out.dot(way) / plane.out.y;
            (edge + Vec3::Y * (-plane.off(edge) / plane.out.y), slope)
        }
        None => (edge, 0.0),
    };
    // What it lies on gives way under it.
    let sinks =
        edge.y - slope * slides - wear.low.to_num::<f32>() + (1.0 - STANDS_OUT.to_num::<f32>()) * lane.thick.to_num::<f32>();
    let (slid, down) = match (wear.footing, falls) {
        // First it slides off along the cut, and once it is over the edge of that it falls as anything does.
        (Footing::Falls, Some(one)) if cut.is_some() => {
            let (gone, takes) = (f32::from(one.takes - one.left) - 1.0 + share, f32::from(one.takes));
            let starts = (1.0 - (sinks.max(0.0) / 16.0).sqrt() * 60.0 / takes).clamp(0.3, 0.8);
            (slides * smooth(12.0, 80.0, gone), sinks * ((gone / takes - starts) / (1.0 - starts)).clamp(0.0, 1.0).powi(2))
        }
        _ => (slides, sinks * smooth(0.55, 1.0, tilt / FRAC_PI_2)),
    };
    let by = way * slid - Vec3::Y * (slope * slid + down);
    let over = about(edge, Quat::from_axis_angle(Vec3::Y.cross(way).normalize(), tilt), by);
    over * about(base, Quat::from_rotation_y(turn), Vec3::ZERO)
}

/// The same for what is too wide to go over: it grinds down along the cut a little way, and stops with a jolt.
fn slipped(mark: &Landmark, wear: &Wear, falls: Option<&Toppling>, share: f32, cut: Option<&Plane>) -> Transform {
    let way = Quat::from_rotation_y(radians(wear.yaw)) * Vec3::NEG_Z;
    let slope = cut.map_or(0.0, |plane| plane.out.dot(way) / plane.out.y);
    let done = match (wear.footing, falls) {
        (Footing::Falls, Some(one)) => {
            let done = ((f32::from(one.takes - one.left) - 1.0 + share) / f32::from(one.takes)).clamp(0.0, 1.0);
            // It hangs for a moment, and is fastest just before it stops.
            smooth(0.12, 1.5, done) / smooth(0.12, 1.5, 1.0)
        }
        (Footing::Lies, _) => 1.0,
        _ => 0.0,
    };
    let slid = mark.slides.to_num::<f32>() * done;
    Transform::from_translation(way * slid - Vec3::Y * slope * slid)
}

/// The same for a bridge.
fn dropped(mark: &Landmark, wear: &Wear, falls: Option<&Toppling>, share: f32, since: f32, part: Part) -> Transform {
    /// How much sooner than its end a span is down where it was cut.
    const SOONER: f32 = 0.8;
    let base = vec3(mark.blocks[0].middle()).with_y(vec3(mark.blocks[0].min).y);
    let deep = base.y - wear.low.to_num::<f32>();
    let fallen = |sooner: f32| match wear.footing {
        Footing::Stands => 0.0,
        Footing::Cracked => 0.7 * smooth(0.0, 0.25, since),
        Footing::Falls => falls.map_or(0.0, |one| {
            let gone = f32::from(one.takes - one.left) - 1.0 + share;
            // It hangs there for a moment.
            let share = ((gone / f32::from(one.takes) - 0.2) / (0.8 * sooner)).clamp(0.0, 1.0);
            0.7 + (deep - 0.7) * share * share
        }),
        Footing::Lies => deep,
    };
    let down = fallen(1.0);
    let long = vec3(mark.blocks[0].max - mark.blocks[0].min);
    // How far down it is at a leg, if it was cut in two: the legs next to the cut go first.
    let sinks = Transform::from_translation(Vec3::NEG_Y * down);
    let thick = |foot: Vec3| {
        mark.blocks.iter().map(|block| (vec3(block.middle()).distance(foot), block)).min_by(|a, b| a.0.total_cmp(&b.0))
    };
    match part {
        Part::Whole | Part::Stump => {
            // One end goes first, and both are down at the end.
            let axis = if long.x > long.z { Vec3::Z } else { Vec3::X };
            let tips = 0.055 * (down / deep.max(1.0) * std::f32::consts::PI).sin().max(0.0);
            about(base, Quat::from_axis_angle(axis, tips), Vec3::NEG_Y * down)
        }
        // Its legs give way under it, into the ground.
        Part::Leg(_) => sinks,
        Part::Span(out) => {
            // Where it was cut it goes down first, about its other end.
            let reach = out.length().max(1.0);
            let first = (fallen(SOONER) - down).clamp(0.0, 0.7 * reach);
            let half = if long.x > long.z { Vec3::X } else { Vec3::Z } * long.max_element() / 2.0;
            let end = base + half * half.dot(out).signum();
            about(
                end,
                Quat::from_axis_angle(out.cross(Vec3::Y).normalize_or(Vec3::X), (first / reach).asin()),
                Vec3::NEG_Y * down,
            )
        }
        Part::Thigh(foot) => {
            // It slides off the rest of the leg while it goes down with what it carries.
            let way = Quat::from_rotation_y(radians(wear.yaw)) * Vec3::NEG_Z;
            let wide = thick(foot).map_or(20.0, |(_, block)| vec3(block.max - block.min).xz().max_element());
            Transform::from_translation(way * wide * 1.1 * smooth(0.0, 0.45, down / deep.max(1.0)) - Vec3::Y * down)
        }
        Part::Shin(_) => {
            // Until that comes down on it.
            let top = wear.cut.map_or(0.0, |[from, to]| vec3(from).y.max(vec3(to).y));
            Transform::from_translation(Vec3::NEG_Y * (top - (base.y - down)).max(0.0))
        }
    }
}

/// Turned round this place, and then moved.
fn about(at: Vec3, turn: Quat, by: Vec3) -> Transform {
    Transform { translation: at - turn * at + by, rotation: turn, scale: Vec3::ONE }
}

/// The models of one that has moved, each with the place it was built at and the part that it belongs to.
#[derive(Default)]
struct Moved {
    models: Vec<(Entity, Transform, Part)>,
    foot: Option<Entity>,
    footing: Footing,
    since: f32,
    /// The line of a blade that goes through it, or that there is none and only a mech does. Then what has come of that.
    line: Option<Option<[Vec3Fp; 2]>>,
    /// The way of the first mech that burst through it, and how many of those that did are to be seen.
    tunnel: Option<[Vec3Fp; 2]>,
    tunnels: usize,
    cleaving: Option<(Cleaving, [Part; 2], Vec<usize>)>,
    cleft: Vec<Cleft>,
    cut: Option<Plane>,
}

/// What a tower breaks off from, seen from below: the models are open there, because nobody sees them from below while they stand.
fn broken_foot(size: Vec2) -> Mesh {
    const PARTS: usize = 8;
    let mut dice = Dice(size.x.to_bits() ^ size.y.to_bits().rotate_left(9));
    let mut corners = Vec::new();
    for index in 0..(PARTS + 1) * (PARTS + 1) {
        let (x, z) = (index % (PARTS + 1), index / (PARTS + 1));
        let inside = (1..PARTS).contains(&x) && (1..PARTS).contains(&z);
        let up = if inside { dice.range(0.0, 0.09) * size.min_element() } else { 0.0 };
        corners.push(Vec3::new((x as f32 / PARTS as f32 - 0.5) * size.x, up, (z as f32 / PARTS as f32 - 0.5) * size.y));
    }
    let index = (0..PARTS * PARTS).flat_map(|cell| {
        let at = (cell / PARTS * (PARTS + 1) + cell % PARTS) as u32;
        let next = at + PARTS as u32 + 1;
        [at, at + 1, next, at + 1, next + 1, next]
    });
    let uv: Vec<[f32; 2]> = corners.iter().map(|at| [at.x, at.z]).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; corners.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_indices(Indices::U32(index.collect()))
        .with_duplicated_vertices()
        .with_computed_flat_normals()
}

/// What `stand` needs to cut something great, and to close the foot of a tower that comes down whole.
#[derive(SystemParam)]
struct Feet<'w, 's> {
    commands: Commands<'w, 's>,
    bench: Bench<'w>,
    standing: Standing<'w, 's>,
}

/// Where the models of its blocks stand: at the middle of the foot of each.
fn feet_of(mark: &Landmark) -> Vec<Vec3> {
    if let Some(foot) = mark.foot {
        return vec![vec3(foot)];
    }
    mark.blocks.iter().map(|block| vec3(block.middle()).with_y(vec3(block.min).y)).collect()
}

impl Feet<'_, '_> {
    /// Begins to cut it along this line, if that isn't under way. Somebody who bursts through it goes `along`.
    /// `went` says that they are in there.
    fn cleave(&self, one: &mut Moved, mark: &Landmark, line: Option<[Vec3Fp; 2]>, along: Option<[Vec3Fp; 2]>, went: bool) {
        // It is worked out again if they turned at the last moment.
        let stays = along.is_none_or(|is| one.tunnel.is_some_and(|was| !went || !turned(was, is)));
        if one.line == Some(line) && (stays || !one.cleft.is_empty()) {
            return;
        }
        let feet = feet_of(mark);
        let (plane, parts, blocks) = match line {
            Some(line) => through(mark, line),
            // All of it is over this.
            None => (Plane::new(feet[0] - Vec3::Y * 20.0, Vec3::Y), [Part::Whole, Part::Stump], (0..feet.len()).collect()),
        };
        let own: Vec<Vec3> = blocks.iter().map(|block| feet[*block]).collect();
        let tunnel = along.filter(|_| mark.fate != Fate::Drops).map(tunnel);
        one.cleaving = Some((Cleaving::begin(&self.standing, &self.bench.meshes, &own, plane, tunnel), parts, blocks));
        (one.line, one.cut, one.tunnel) = (Some(line), line.map(|_| plane), along);
    }
}

/// Whether a way through something isn't the one that it is cut open along any more.
fn turned(was: [Vec3Fp; 2], is: [Vec3Fp; 2]) -> bool {
    let ([from, to], way) = (was.map(vec3), (vec3(was[1]) - vec3(was[0])).normalize_or_zero());
    // Off to the side is what is seen. How far along they are changes in every tick.
    is.map(vec3).iter().any(|at| (*at - from).reject_from(way).length() > 3.0) || vec3(is[1]).distance(to) > 12.0
}

/// What a mech leaves that burst through something along this way.
fn tunnel(along: [Vec3Fp; 2]) -> Tunnel {
    /// How much there is over a mech's head, and under its feet.
    const HIGH: f32 = 21.0;
    let [from, to] = along.map(|feet| vec3(feet) - Vec3::Y);
    Tunnel { from, to, half: mech_sim::BURST_WIDE.to_num(), high: HIGH + 1.0 }
}

/// Puts the models where they are by now, and back again when all is whole.
#[allow(clippy::type_complexity)]
fn stand(
    mut feet: Feet,
    sim: Res<Sim>,
    root: Res<Root>,
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    models: Query<(Entity, &Transform), (With<Mesh3d>, Without<Rehearsal>)>,
    mut all: Local<(Option<Entity>, BTreeMap<usize, Moved>)>,
) {
    let (of, all) = &mut *all;
    if *of != Some(root.0) {
        // What stood there is gone.
        *of = Some(root.0);
        all.clear();
    }
    let world = &sim.world;
    let bursts = |landmark: usize| {
        let goal = Meets::Building { landmark, before: false };
        world.ruins.bursts.iter().find(|burst| burst.goal == goal)
    };
    let line_in = |landmark: usize| {
        let rip = world.ruins.rips.iter().find(|rip| rip.landmark == landmark).map(|rip| rip.line);
        rip.or_else(|| bursts(landmark)?.line)
    };
    // How many of them went through it, and the first.
    let gone_through = |landmark: usize| world.ruins.passages.iter().filter(move |passage| passage.landmark == landmark);
    for landmark in all.keys().copied().collect::<Vec<_>>() {
        let coming = line_in(landmark).is_some() || bursts(landmark).is_some();
        if world.wear(landmark).footing != Footing::Stands || coming && all[&landmark].cleft.is_empty() {
            continue;
        }
        let Some(moved) = all.remove(&landmark) else { continue };
        for (model, built, _) in &moved.models {
            feet.commands.entity(*model).try_insert(*built);
        }
        if let Some(foot) = moved.foot {
            feet.commands.entity(foot).try_despawn();
        }
        moved.cleft.into_iter().for_each(|cleft| cleft.undo(&mut feet.commands));
    }
    for (landmark, mark) in world.arena.landmarks.iter().enumerate() {
        let wear = world.wear(landmark);
        let line = wear.cut.or(line_in(landmark));
        let along = gone_through(landmark).next().map(|passage| passage.path).or(bursts(landmark).map(|burst| burst.path));
        if wear.footing == Footing::Stands && line.is_none() && along.is_none() {
            continue;
        }
        let one = all.entry(landmark).or_insert_with(|| {
            let blocks = feet_of(mark);
            let own = models.iter().filter_map(|(model, place)| {
                let block = blocks.iter().position(|foot| foot.distance_squared(place.translation) < 0.01)?;
                let leg = mark.fate == Fate::Drops && block > 0;
                Some((model, *place, if leg { Part::Leg(blocks[block]) } else { Part::Whole }))
            });
            Moved { models: own.collect(), ..default() }
        });
        if line.is_some() || along.is_some() {
            // Its halves are there before the blade comes out.
            feet.cleave(one, mark, line, along, gone_through(landmark).next().is_some());
        }
        if wear.footing == Footing::Stands {
            continue;
        }
        let falls = world.ruins.toppling.iter().find(|falls| falls.landmark == landmark);
        if mark.fate == Fate::Topples && wear.cut.is_none() && along.is_none() && one.foot.is_none() {
            let size = vec3(mark.blocks[0].max - mark.blocks[0].min);
            let mesh = feet.bench.meshes.add(broken_foot(Vec2::new(size.x, size.z) * 0.97));
            let place = Transform::from_translation(feet_of(mark)[0] + Vec3::Y * 0.2);
            let paint = MeshMaterial3d(feet.bench.insides.of(Inside::Rubble));
            let foot = (Mesh3d(mesh), paint, place, MeshTag::new(0), NotShadowCaster, ChildOf(root.0));
            let foot = feet.commands.spawn(foot).id();
            one.models.push((foot, place, Part::Whole));
            one.foot = Some(foot);
        }
        one.since += time.delta_secs();
        if wear.cut.is_some() || along.is_some() {
            let Feet { commands, bench, .. } = &mut feet;
            let cleft = one.cleaving.as_mut().and_then(|(cleaving, parts, blocks)| {
                let cleft = cleaving.finish(commands, bench, root.0, Inside::Storey, time.elapsed_secs())?;
                Some((cleft, *parts, blocks.iter().map(|block| feet_of(mark)[*block]).collect::<Vec<_>>()))
            });
            if let Some((cleft, parts, gone)) = cleft {
                // Its models are only hidden, and stay where they are.
                one.models.retain(|(_, built, _)| gone.iter().all(|foot| foot.distance_squared(built.translation) > 0.01));
                one.models.extend(cleft.halves.into_iter().zip(parts).map(|(half, part)| (half, Transform::default(), part)));
                one.cleft.push(cleft);
                one.cleaving = None;
                one.since = 0.0;
                one.tunnels = usize::from(one.tunnel.is_some());
            } else if one.cleft.is_empty() && wear.cut.is_some() {
                // It holds together until then.
                continue;
            }
        }
        if let Some(cleft) = one.cleft.first_mut().filter(|_| mark.fate != Fate::Drops) {
            // Whoever came after the first went through what was left, wherever that was by then.
            for passage in gone_through(landmark).skip(one.tunnels) {
                one.tunnels += 1;
                for (half, part) in [Part::Whole, Part::Stump].into_iter().enumerate() {
                    let loose = mark.loose(&wear);
                    let place = moved(&loose, &wear, falls, fixed.overstep_fraction(), one.since, part, one.cut.as_ref());
                    cleft.bore(half, &place, tunnel(passage.path), &feet.bench.meshes);
                }
            }
            if cleft.is_busy() {
                cleft.open(&mut feet.commands, &mut feet.bench, time.elapsed_secs());
            }
        }
        if one.footing != wear.footing {
            (one.footing, one.since) = (wear.footing, 0.0);
        } else if wear.footing != Footing::Falls && one.since > 3.0 {
            // It is at rest.
            continue;
        }
        let loose = mark.loose(&wear);
        for &(model, built, part) in &one.models {
            let place = moved(&loose, &wear, falls, fixed.overstep_fraction(), one.since, part, one.cut.as_ref()) * built;
            feet.commands.entity(model).try_insert(place);
        }
    }
}

/// One of the wrecks that float at an angle, once somebody has burst through it.
#[derive(Default)]
struct Opened {
    /// The way that it is cut open along, and how many of them went through by now.
    path: Option<[Vec3Fp; 2]>,
    went: usize,
    cleaving: Option<Cleaving>,
    cleft: Option<Cleft>,
}

/// Opens the wrecks that somebody bursts through, and closes them again when all is whole.
fn tear_open(
    mut feet: Feet,
    sim: Res<Sim>,
    root: Res<Root>,
    time: Res<Time>,
    mut all: Local<(Option<Entity>, BTreeMap<usize, Opened>)>,
) {
    let (of, all) = &mut *all;
    if *of != Some(root.0) {
        *of = Some(root.0);
        all.clear();
    }
    let ruins = &sim.world.ruins;
    let coming = |hulk: usize| ruins.bursts.iter().find(|burst| burst.goal == Meets::Hulk(hulk)).map(|burst| burst.path);
    let went = |hulk: usize| ruins.bores.iter().filter(move |bore| bore.hulk == hulk).map(|bore| bore.path);
    for hulk in all.keys().copied().collect::<Vec<_>>() {
        if went(hulk).next().is_none()
            && coming(hulk).is_none()
            && let Some(Opened { cleft: Some(cleft), .. }) = all.remove(&hulk)
        {
            cleft.undo(&mut feet.commands);
        }
    }
    let hulks = ruins.bores.iter().map(|bore| bore.hulk);
    let hulks =
        hulks.chain(ruins.bursts.iter().filter_map(|burst| if let Meets::Hulk(hulk) = burst.goal { Some(hulk) } else { None }));
    for hulk in hulks.collect::<BTreeSet<_>>() {
        let Some(middle) = sim.world.arena.hulks.get(hulk).map(|hulk| vec3(hulk.middle)) else { continue };
        let one = all.entry(hulk).or_default();
        let first = went(hulk).next();
        if one.cleft.is_none()
            && let Some(path) = first.or(coming(hulk))
            && one.path.is_none_or(|was| first.is_some() && turned(was, path))
        {
            // All of it is over this.
            let plane = Plane::new(middle - Vec3::Y * 2_000.0, Vec3::Y);
            one.cleaving = Some(Cleaving::begin(&feet.standing, &feet.bench.meshes, &[middle], plane, Some(tunnel(path))));
            one.path = Some(path);
        }
        if first.is_none() {
            continue;
        }
        let Feet { commands, bench, .. } = &mut feet;
        if let Some(cleaving) = &mut one.cleaving
            && let Some(cleft) = cleaving.finish(commands, bench, root.0, Inside::Storey, time.elapsed_secs())
        {
            (one.cleft, one.cleaving, one.went) = (Some(cleft), None, 1);
        }
        let Some(cleft) = &mut one.cleft else { continue };
        for path in went(hulk).skip(one.went) {
            one.went += 1;
            (0..2).for_each(|half| cleft.bore(half, &Transform::IDENTITY, tunnel(path), &bench.meshes));
        }
        if cleft.is_busy() {
            cleft.open(commands, bench, time.elapsed_secs());
        }
    }
}

/// What the ground throws up: spray where it is water, and soot in the foundry.
pub fn tint(place: Place) -> Vec3 {
    match place {
        Place::Tether | Place::Moorings => Vec3::new(0.62, 0.6, 0.6),
        Place::Forge => Vec3::new(0.3, 0.25, 0.23),
        _ => ruins::DUST,
    }
}

/// Dust where its foot was, and all along it where it lands.
fn raise_dust(
    mut happened: MessageReader<Happened>,
    sim: Res<Sim>,
    mut dust: Local<Option<Dust>>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
) {
    let dust = dust.get_or_insert_with(|| Dust { tint: ruins::DUST, dice: Dice(97) });
    dust.tint = tint(sim.place());
    for Happened(event) in happened.read() {
        let (EventKind::LandmarkCracks { landmark }
        | EventKind::LandmarkFalls { landmark, .. }
        | EventKind::LandmarkFell { landmark }) = event.kind
        else {
            continue;
        };
        let wear = sim.world.wear(landmark);
        let mark = &sim.world.arena.landmarks[landmark].loose(&wear);
        let (min, max) = (vec3(mark.blocks[0].min), vec3(mark.blocks[0].max));
        match event.kind {
            EventKind::LandmarkFell { .. } if mark.fate == Fate::Slips => {
                // What slipped stops, and dust comes out of the cut all round.
                if mark.slides > 0 {
                    dust.come_down(&mut fx, min - Vec3::Y * 3.0, max.with_y(min.y + 5.0));
                }
            }
            EventKind::LandmarkFell { .. } => {
                info!("a landmark lies at {:.0}, at tick {}", vec3(sim.world.lies(landmark)), sim.world.tick);
                let low: f32 = wear.low.to_num();
                if sim.world.arena.storm.is_some_and(|storm| wear.low < storm.top) {
                    // The clouds close over it.
                } else if mark.fate == Fate::Drops {
                    dust.slam(&mut fx, min.with_y(low), max.with_y(low + max.y - min.y));
                    for share in [0.1, 0.3, 0.5, 0.7, 0.9] {
                        dust.debris(&fx, &mut loose, min.lerp(max, share).with_y(low + 6.0), 6, 44.0, 3.4);
                    }
                } else {
                    let lane = mark.lane(wear.yaw);
                    let along = |share: f32| corner(&lane, share, 0.0, low);
                    dust.flatten(&mut fx, along(0.0), along(1.0), lane.half.to_num());
                    for share in [0.2, 0.4, 0.6, 0.8] {
                        dust.debris(&fx, &mut loose, along(share) + Vec3::Y * 5.0, 5, 50.0, 3.6);
                    }
                    // The blow goes out through the ground.
                    for share in [0.3, 0.65, 0.95] {
                        combat.surge(along(share) + Vec3::Y * 4.0, Vec3::ZERO, 60.0, LAMP * 0.5, 3.0e8);
                    }
                    dust.debris(&fx, &mut loose, along(1.0) + Vec3::Y * 5.0, 12, 60.0, 4.2);
                }
            }
            // The cut is to be seen, and what is over it only slides off.
            EventKind::LandmarkFalls { .. } if wear.cut.is_some() || mark.made => {
                info!("a blade cuts a landmark at {:.0}, at tick {}", (min + max) / 2.0, sim.world.tick);
            }
            kind => {
                let cracks = matches!(kind, EventKind::LandmarkCracks { .. });
                let what = if cracks { "cracks" } else { "falls" };
                info!("a landmark {what} at {:.0}, at tick {}", (min + max) / 2.0, sim.world.tick);
                let high = if mark.fate == Fate::Drops { max.y } else { min.y + if cracks { 12.0 } else { 34.0 } };
                dust.come_down(&mut fx, min, max.with_y(high));
                dust.debris(&fx, &mut loose, ((min + max) / 2.0).with_y(min.y + 5.0), if cracks { 6 } else { 14 }, 40.0, 3.0);
            }
        }
    }
}

/// Sparks and dust out of the foot of one that has cracked, and of one that is on its way.
fn glint(time: Res<Time>, sim: Res<Sim>, mut combat: ResMut<Combat>, mut owed: Local<f32>) {
    /// Seconds from one handful to the next.
    const EVERY: f32 = 1.0 / 30.0;
    *owed = (*owed + time.delta_secs()).min(0.1);
    while *owed >= EVERY {
        *owed -= EVERY;
        for (landmark, mark) in sim.world.arena.landmarks.iter().enumerate() {
            let wear = sim.world.wear(landmark);
            let (footing, mark) = (wear.footing, &mark.loose(&wear));
            let falls = footing == Footing::Falls;
            if !(falls || footing == Footing::Cracked && combat.dice() < 0.2) {
                continue;
            }
            let block = if mark.fate == Fate::Drops { mark.blocks.last() } else { mark.blocks.first() };
            let Some(block) = block else { continue };
            let (min, max) = (vec3(block.min), vec3(block.max));
            let (along, side) = (combat.dice().abs(), (combat.dice().abs() * 4.0) as u32);
            let at = match side {
                0 => Vec3::new(min.x + (max.x - min.x) * along, 0.0, min.z),
                1 => Vec3::new(min.x + (max.x - min.x) * along, 0.0, max.z),
                2 => Vec3::new(min.x, 0.0, min.z + (max.z - min.z) * along),
                _ => Vec3::new(max.x, 0.0, min.z + (max.z - min.z) * along),
            };
            let at = at.with_y(min.y + 1.0 + 9.0 * combat.dice().abs());
            let out = (at - (min + max) / 2.0).with_y(0.0).normalize_or(Vec3::X);
            for _ in 0..if falls { 5 } else { 3 } {
                let velocity = out * (14.0 + 22.0 * combat.dice()) + combat.scatter() * 16.0 + Vec3::Y * 10.0;
                let life = 0.5 + 0.4 * combat.dice();
                combat.add(spark(at, velocity, life, 0.4, WORN * 1.3));
            }
            if falls {
                combat.puff(at, out * 20.0 + Vec3::Y * 9.0, 1.4, (4.0, 17.0), tint(sim.place()) * 0.8, 0.4);
            }
        }
    }
}

/// How hard it is felt, somewhere.
pub fn shakes(world: &World, kind: &EventKind, from: Vec3) -> f32 {
    let near = |at: Vec3Fp, reach: f32| (1.0 - vec3(at).with_y(from.y).distance(from) / reach).max(0.0).sqrt();
    let stood = |landmark: usize| world.arena.landmarks[landmark].blocks[0].middle();
    match *kind {
        EventKind::LandmarkCracks { landmark } => 0.3 * near(stood(landmark), 300.0),
        EventKind::LandmarkFalls { landmark, .. } => 0.4 * near(stood(landmark), 380.0),
        EventKind::LandmarkFell { landmark } if world.arena.landmarks[landmark].fate == Fate::Slips => {
            0.35 * near(world.lies(landmark), 200.0)
        }
        EventKind::LandmarkFell { landmark } => 1.1 * near(world.lies(landmark), 560.0),
        _ => 0.0,
    }
}

/// Seconds until something great lands on the player, if it will.
pub fn warns(world: &World) -> bool {
    world.comes_down_on(PLAYER).is_some_and(|(_, left)| left < Fp::lit("1.2"))
}

/// A place on a lane: how much of the way along it, and how much of half its width to the side.
fn corner(lane: &Strip, along: f32, side: f32, low: f32) -> Vec3 {
    let way = Vec3::new(lane.way().x.to_num(), 0.0, lane.way().z.to_num());
    let from = Vec3::new(lane.from.x.to_num(), low + 0.8, lane.from.z.to_num());
    from + way * along * lane.long.to_num::<f32>() + Vec3::new(-way.z, 0.0, way.x) * side * (lane.half.to_num::<f32>() + WIDER)
}

/// A line of light on the ground. It is seen from nearly level with it and from far off, so it stands up toward the viewer, and
/// never gets too thin.
fn line(a: Vec3, b: Vec3, half: f32, color: Vec3, view: &Transform, glow: &mut Quads) {
    const LONG: f32 = 24.0;
    let count = (a.distance(b) / LONG).ceil().max(1.0);
    let color = color.extend(1.0);
    for index in 0..count as u32 {
        let [from, to] = [index, index + 1].map(|step| a.lerp(b, step as f32 / count));
        let half = half.max(view.translation.distance((from + to) / 2.0) * 0.0045);
        glow.stripe(from, to, (half, half), (0.5, 0.5), view, (color, color));
    }
}

/// Its edges, and arrows that run along it the way that it falls.
fn draw_lane(lane: &Strip, drops: bool, color: Vec3, runs: f32, view: &Transform, glow: &mut Quads) {
    let low: f32 = lane.low.to_num();
    let (long, half) = (lane.long.to_num::<f32>(), lane.half.to_num::<f32>() + WIDER);
    let at = |along: f32, side: f32| corner(lane, along, side, low);
    for side in [-1.0, 1.0] {
        line(at(0.0, side), at(1.0, side), 0.7, color, view, glow);
    }
    line(at(1.0, -1.0), at(1.0, 1.0), 1.0, color, view, glow);
    if drops {
        line(at(0.0, -1.0), at(0.0, 1.0), 1.0, color, view, glow);
        return;
    }
    let count = (long / 26.0).round().max(2.0);
    for index in 0..count as u32 {
        let along = (index as f32 + runs.fract()) / count;
        // They come out of its foot, and go out at its end.
        let shows = (along * 5.0).min((1.0 - along) * 5.0).clamp(0.0, 1.0);
        let back = half * 0.6 / long;
        for side in [-1.0, 1.0] {
            line(at((along - back).max(0.0), side * 0.6), at(along, 0.0), 0.9, color * 0.8 * shows, view, glow);
        }
    }
}

/// Light on the ground of a lane, from one edge of it to this far from its middle, as a share of its half.
fn fill(lane: &Strip, side: f32, inner: f32, color: Vec3, glow: &mut Quads) {
    let low: f32 = lane.low.to_num();
    let at = |along: f32, side: f32| corner(lane, along, side, low);
    let color = color.extend(1.0);
    glow.quad([at(0.0, side), at(0.0, side * inner), at(1.0, side * inner), at(1.0, side)], (0.5, 0.5), (color, color));
}

/// All the marks on the ground. `now` is in seconds.
pub fn draw(world: &World, lanes: &Lanes, now: f32, view: &Transform, glow: &mut Quads) {
    if !world.topples() {
        return;
    }
    let half = world.tuning.topple_armor / 2;
    for (landmark, mark) in world.arena.landmarks.iter().enumerate() {
        let wear = world.wear(landmark);
        if mark.made || !matches!(wear.footing, Footing::Stands | Footing::Cracked) {
            continue;
        }
        let cracked = wear.footing == Footing::Cracked;
        let worn = (wear.damage.min(half) / half.max(Fp::ONE)).to_num::<f32>();
        // It flickers like a lamp with a broken wire once it has cracked.
        let beats =
            if cracked { 0.6 + 0.4 * (now * 17.0).sin() * (now * 7.3).sin().signum() } else { 0.8 + 0.2 * (now * 2.4).sin() };
        let color = LAMP.lerp(WORN, worn) * beats;
        // Whatever stands on the ground gets them, which of a bridge is its legs.
        let feet = if mark.fate == Fate::Drops { &mark.blocks[1..] } else { &mark.blocks[..1] };
        for foot in feet {
            let (min, max) = (vec3(foot.min), vec3(foot.max));
            let middle = ((min + max) / 2.0).with_y(min.y + 0.8);
            let out = (max - min).with_y(0.0) / 2.0 + Vec3::new(3.0, 0.0, 3.0);
            for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)] {
                let at = middle + out * Vec3::new(x, 0.0, z);
                let long = (out.x.min(out.z) * 0.55).min(12.0);
                line(at, at - Vec3::X * x * long, 0.8, color, view, glow);
                line(at, at - Vec3::Z * z * long, 0.8, color, view, glow);
                line(at, at + Vec3::Y * 7.0, 0.8, color, view, glow);
            }
        }
        // And a lamp on each corner of its top, to be seen from far off.
        let top = mark.blocks.iter().max_by_key(|block| block.max.y).expect("it is made of something");
        let (min, max) = (vec3(top.min), vec3(top.max));
        for (x, z) in [(min.x, min.z), (min.x, max.z), (max.x, max.z), (max.x, min.z)] {
            let at = Vec3::new(x, max.y + 1.0, z);
            let size = 2.2f32.max(view.translation.distance(at) * 0.004);
            glow.spot(at, size, view, (color * 1.4).extend(1.0));
        }
    }
    if let Some((landmark, lane, falls_on)) = &lanes.aimed
        && lanes.shows > 0.0
        && matches!(world.wear(*landmark).footing, Footing::Stands | Footing::Cracked)
    {
        let color = if *falls_on { WORN * (1.0 + 0.35 * (now * 11.0).sin()) } else { LAMP * 0.45 };
        let drops = world.arena.landmarks[*landmark].fate == Fate::Drops;
        draw_lane(lane, drops, color * lanes.shows, now * if *falls_on { 1.6 } else { 0.8 }, view, glow);
    }
    for one in world.ruins.toppling.iter().filter(|one| world.arena.landmarks[one.landmark].fate != Fate::Slips) {
        let gone = 1.0 - f32::from(one.left) / f32::from(one.takes);
        let drops = world.arena.landmarks[one.landmark].fate == Fate::Drops;
        let beats = 0.8 + 0.2 * (gone * gone * 60.0).sin();
        draw_lane(&one.lane, drops, DANGER * (0.45 + 0.75 * gone) * beats, now * (1.5 + 2.0 * gone), view, glow);
        // It fills from both edges, and is full when the thing lands.
        for side in [-1.0, 1.0] {
            fill(&one.lane, side, 1.0 - gone, DANGER * (0.05 + 0.1 * gone), glow);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::{Arena, Tuning};

    fn tower() -> (World, Landmark) {
        let world = World::new(Arena::colony(), Tuning { topple_on: Fp::ONE, ..default() }, 2);
        let mark = world.arena.landmarks[0].clone();
        (world, mark)
    }

    /// Its model ends up where the simulation says that it lies.
    #[test]
    fn a_tower_that_fell_lies_in_its_lane() {
        let (_, mark) = tower();
        let (min, max) = (vec3(mark.blocks[0].min), vec3(mark.blocks[0].max));
        for yaw in (0..64).map(|turn| turn * 0x400) {
            let wear = Wear { yaw, footing: Footing::Lies, ..default() };
            let whole = moved(&mark, &wear, None, 0.0, 10.0, Part::Whole, None);
            let lane = mark.lane(yaw);
            let mut far: f32 = 0.0;
            for corner in 0..8 {
                let pick = |bit: usize, low: f32, high: f32| if corner >> bit & 1 == 0 { low } else { high };
                let at = whole * Vec3::new(pick(0, min.x, max.x), pick(1, min.y, max.y), pick(2, min.z, max.z));
                let own = lane.own(mech_sim::Vec2Fp::new(Fp::from_num(at.x), Fp::from_num(at.z)));
                assert!((-0.5..=lane.long.to_num::<f32>() + 0.5).contains(&own.x.to_num::<f32>()), "{yaw}: {own:?}");
                assert!((own.z.to_num::<f32>().abs() - lane.half.to_num::<f32>()).abs() < 0.5, "{yaw}: {own:?}");
                far = far.max(at.y);
            }
            assert!((far - (max.x - min.x) * 0.6).abs() < 0.3, "{far}");
        }
    }

    /// The same for what was cut off, from low down and from high up. The rest stays under the cut all the way.
    #[test]
    fn what_a_blade_cuts_off_slides_down_the_cut_and_lies_in_its_lane() {
        for place in [Place::Colony, Place::Drum, Place::Refinery, Place::Forge, Place::Tether] {
            for mark in place.arena().landmarks.iter().filter(|mark| mark.fate == Fate::Topples) {
                for side in 0..4u16 {
                    let foot = mark.blocks[0].min.y;
                    let yaw = side * 0x4000;
                    let from = mark.blocks[0].middle()
                        - Vec3Fp::ZERO.with_flat(mech_sim::mech::forward(yaw).scaled(mech_sim::fp_int(90)));
                    for high in [Fp::lit("12"), mark.height() / 2, mark.height() - Fp::lit("18")] {
                        let (line, into) = mark.cut_from(0, Vec3Fp { y: foot + high, ..from }).unwrap();
                        assert!(vec3(into).dot(vec3(Vec3Fp::ZERO.with_flat(mech_sim::mech::forward(yaw)))) > 0.99);
                        let wear = Wear { yaw, footing: Footing::Lies, cut: Some(line), ..default() };
                        let (cut, ..) = through(mark, line);
                        // It goes along the line that the blade left.
                        assert!(line.iter().all(|end| cut.off(vec3(*end)).abs() < 0.05), "{line:?} {cut:?}");
                        let loose = mark.loose(&wear);
                        let base = loose.blocks[0];
                        let (min, max) = (vec3(base.min), vec3(base.max));
                        let lane = loose.lane(yaw);
                        for corner in [min, max, Vec3::new(min.x, 0.0, max.z), Vec3::new(max.x, 0.0, min.z)] {
                            let own = -cut.off(corner.with_y(0.0)) / cut.out.y - vec3(mark.blocks[0].min).y;
                            assert!(own > 0.5 && own < mark.height().to_num::<f32>() - 1.0, "{place:?} {high}: {own}");
                        }
                        let whole = moved(&loose, &wear, None, 0.0, 10.0, Part::Whole, Some(&cut));
                        let top = whole
                            * Vec3::new((min.x + max.x) / 2.0, vec3(loose.blocks.last().unwrap().max).y, (min.z + max.z) / 2.0);
                        let own = lane.own(mech_sim::Vec2Fp::new(Fp::from_num(top.x), Fp::from_num(top.z)));
                        let short = lane.long.to_num::<f32>() - own.x.to_num::<f32>();
                        assert!((-12.0..12.0).contains(&short), "{place:?} {high}: ends {short} short of its lane");
                        assert!(top.y > -2.0 && top.y < lane.thick.to_num::<f32>(), "{place:?} {high}: {top}");
                    }
                }
            }
        }
    }

    /// Both sides of a bridge go down first where it was cut, and lie flat in the end.
    #[test]
    fn a_bridge_that_was_cut_breaks_downwards() {
        let mark = Arena::colony().landmarks.iter().find(|mark| mark.fate == Fate::Drops).unwrap().clone();
        let (min, max) = (vec3(mark.blocks[0].min), vec3(mark.blocks[0].max));
        let middle = ((min + max) / 2.0).with_y(min.y);
        let mut world = World::new(Arena::colony(), Tuning { topple_on: Fp::ONE, ..default() }, 2);
        let landmark = world.arena.landmarks.iter().position(|one| *one == mark).unwrap();
        world.fell(0, landmark, mech_sim::mech::forward(0));
        let mut one = world.ruins.toppling[0].clone();
        let wear = world.wear(landmark);
        let half = Vec3::X * (max.x - min.x) / 2.0;
        one.left = one.takes / 4;
        for out in [half, -half] {
            let place = moved(&mark, &wear, Some(&one), 1.0, 0.0, Part::Span(out), None);
            let (cut, end) = ((place * middle).y, (place * (middle + out)).y);
            assert!(cut < end - 3.0 && cut > -1.0 && end < min.y, "{cut} and {end}");
            let wear = Wear { footing: Footing::Lies, ..wear };
            let place = moved(&mark, &wear, None, 1.0, 10.0, Part::Span(out), None);
            assert!((place * middle).distance((middle - Vec3::Y * min.y).with_y(wear.low.to_num())) < 0.1);
        }
    }

    /// Nothing about the way there jumps.
    #[test]
    fn it_gets_there_without_a_jerk() {
        let (mut world, _) = tower();
        let top = |world: &World, part: f32, since: f32| {
            let mark = &world.arena.landmarks[0];
            let falls = world.ruins.toppling.first();
            let at = vec3(mark.blocks[0].max);
            moved(mark, &world.wear(0), falls, part, since, Part::Whole, None) * at
        };
        // One who is thrown at it.
        let shell = |world: &mut World| {
            world.mechs[0].position = Vec3Fp::ints(200, 0, 40);
            let held = mech_sim::Buttons::RIGHT_HAND;
            world.step(&[mech_sim::Input { yaw: 0x4000, buttons: held, ..default() }, default()]);
        };
        let mut was = top(&world, 0.0, 9.0);
        let mut fell = false;
        for tick in 0..2400 {
            shell(&mut world);
            fell |= world.wear(0).footing == Footing::Lies;
            let is = top(&world, 1.0, 9.0);
            assert!(is.distance(was) < 6.0, "{tick}: {was} to {is}, {:?}", world.wear(0));
            was = is;
        }
        assert!(fell && was.y < 25.0, "{was}");
    }

    #[test]
    #[ignore = "a tool: cargo test -p mech-app --release scripted_falls -- --ignored --nocapture"]
    fn when_scripted_falls_happen() {
        use crate::sim::Fight;
        use mech_sim::{Bot, Level, fp_int};
        let run = |place: Place, level: Level, design: &str| {
            let own_mech = crate::design::Design::find(design).unwrap().loadout;
            let mut tuning = crate::nerve::tuning(false);
            let always = fp_int(100);
            (tuning.topple_on, tuning.topple_bot, tuning.normal_topples, tuning.easy_topples) = (Fp::ONE, always, always, always);
            let mut sim = Sim::new(place, Fight::Duel, tuning, &[own_mech, default()]).at(level);
            sim.world.ruins.breaks = place == Place::Colony;
            // Who plays in a scripted run, once the script is over.
            let mut own: Option<Bot> = None;
            let mut said = String::new();
            for tick in 0..10_800 {
                let first = if tick < crate::autotest::SCRIPT {
                    crate::autotest::script(tick)
                } else {
                    let yaw = sim.world.mechs[PLAYER].aim_yaw;
                    own.get_or_insert_with(|| Bot::new(900, yaw).with_blade(0)).think(&sim.world, PLAYER)
                };
                let mut inputs = vec![first];
                inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1)));
                sim.world.step(&inputs);
                for event in &sim.world.events {
                    match event.kind {
                        EventKind::LandmarkCracks { landmark } => said += &format!(" cracks {landmark} {tick},"),
                        EventKind::LandmarkFalls { landmark, .. } => {
                            said += &format!("\n   {} FELLS {landmark} {tick},", event.mech)
                        }
                        EventKind::LandmarkFell { landmark } => said += &format!(" lands {landmark} {tick},"),
                        EventKind::Blasted { damage, .. } if damage == tuning.topple_damage => {
                            said += &format!(" CRUSHES {} {tick},", event.mech);
                        }
                        _ => {}
                    }
                }
            }
            println!("{place:?} {} {design}: {said}", level.name());
        };
        std::thread::scope(|all| {
            for place in Place::ALL.into_iter().filter(|place| !place.arena().landmarks.is_empty()) {
                all.spawn(move || {
                    for design in ["standard", "gunsmith", "kestrel", "hermit", "lamplighter"] {
                        Level::ALL.iter().for_each(|level| run(place, *level, design));
                    }
                });
            }
        });
    }
}
