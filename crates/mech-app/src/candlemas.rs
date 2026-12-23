//! The duel in the burning ship, as it is drawn: tells the art how far each hall is gone and where everything is that
//! comes down, and sets off the blasts as the halls go, one after the other, and the ship after them.

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::combat::Combat;
use crate::editor::Editor;
use crate::look::{Look, Style};
use crate::menu;
use crate::scene::Sky;
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    places::candlemas::{Burning, Outside, Ship, lies},
};
use mech_sim::{EventKind, GROANS, SHAKES, TICKS_PER_SECOND, World, candlemas, hangs_at};
use std::f32::consts::TAU;

/// How high a girder is as long as it holds, right under the arches of the roof.
const UP: f32 = 138.0;
/// Seconds that a leaf of a gate is seen flying.
const LEAF_FLIES: f32 = 2.6;
/// Seconds after the duel until it is seen from outside how the ship goes up, and until there is nothing more to see.
const CUTS: f32 = 1.7;
pub const ENDS: f32 = 10.2;
/// Where the ship breaks, along z: ahead of the engines, and behind the last hall.
const SEAMS: [f32; 2] = [430.0, -390.0];
/// What the camera takes in out there.
const FOV: f32 = 42.0;
/// Blasts that wait for their turn. No more than this many, however much breaks at once.
const MOST_BLASTS: usize = 120;
/// How fast the smoke and the light change, per second.
const EASES: f32 = 1.4;

struct Blast {
    at: Vec3,
    size: f32,
    when: f32,
}

#[derive(Resource)]
struct Collapse {
    last_tick: u32,
    /// How far the wall of fire was a tick ago.
    front: [f32; 2],
    /// The tick in which each of the loose things was first seen broken.
    broke: Vec<Option<u32>>,
    blasts: Vec<Blast>,
    /// When the next piece of the ship that nobody sees goes, in seconds.
    next: f32,
    ended: bool,
    dice: Dice,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Collapse {
        last_tick: 0,
        front: [0.0; 2],
        broke: Vec::new(),
        blasts: Vec::new(),
        next: 0.0,
        ended: false,
        dice: Dice(71),
    })
    .init_resource::<Burning>()
    .add_systems(Update, tell.before(Draw::Art).before(Draw::Effects))
    .add_systems(Update, (fall_apart, fly_off, go_off).chain().in_set(Draw::Effects))
    .add_systems(Update, look_back.in_set(Draw::Camera).run_if(not(menu::on_stage).and_then(outside)));
}

/// Seconds since the camera has been outside the ship, if it is.
fn since_outside(world: &World) -> Option<f32> {
    world.ship_goes().map(|ticks| ticks as f32 / TICKS_PER_SECOND as f32 - CUTS).filter(|since| *since >= 0.0)
}

/// A run condition: the duel is over, and the ship is seen from far off as it goes up.
pub fn outside(sim: Res<Sim>) -> bool {
    is_outside(&sim)
}

pub fn is_outside(sim: &Sim) -> bool {
    since_outside(&sim.world).is_some()
}

/// The ship, if this is a fight in it. It is there without a fight as well, for the menu.
pub fn ship(world: &World) -> Option<Ship> {
    if world.arena.place != mech_sim::Place::Candlemas {
        return None;
    }
    let half = candlemas::LEAVES..candlemas::LEAVES + candlemas::LOOSE;
    let name = |prop: usize| {
        if !half.contains(&prop) {
            "leaf"
        } else if candlemas::is_girder(prop - candlemas::LEAVES) {
            "girder"
        } else {
            ["plate_a", "plate_b"][prop % 2]
        }
    };
    Some(Ship {
        halls: candlemas::HALLS.iter().map(|hall| (hall.from as f32, hall.to as f32)).collect(),
        wall: candlemas::WALL as f32,
        roof: candlemas::ROOF as f32,
        well: candlemas::WELL as f32,
        spine: candlemas::SPINE as f32,
        middle: candlemas::MIDDLE.z.to_num(),
        loose: (0..half.end).map(name).collect(),
    })
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn tell(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    fixed: Res<Time<Fixed>>,
    mut collapse: ResMut<Collapse>,
    mut burning: ResMut<Burning>,
    (menu, editor): (Res<menu::Menu>, Res<Editor>),
) {
    let world = &sim.world;
    if world.arena.place != mech_sim::Place::Candlemas {
        return;
    }
    let (tick, part) = (world.tick, fixed.overstep_fraction());
    let collapse = &mut *collapse;
    let staged = menu::on_stage(menu, editor);
    let Some(blaze) = world.blaze().filter(|_| !staged) else {
        // Nobody fights here: it is only looked at, from within the last hall.
        let holds = |prop: &mech_sim::Prop| Some(Transform::from_translation(foot(prop)));
        *burning =
            Burning { gone: [0.75; 4], front: 830.0, wall: 0.7, ring: 170.0, closes: 0.6, glare: 0.3, smoke: 0.35, ..default() };
        burning.loose = loose(world).map(|(index, prop)| if girder(index) { hung(prop, UP) } else { holds(prop) }).collect();
        return;
    };
    let front: f32 = blaze.front.to_num();
    let anew = tick < collapse.last_tick || collapse.broke.is_empty();
    if anew {
        (collapse.front, collapse.ended, collapse.next) = ([front; 2], false, 0.0);
        collapse.blasts.clear();
        collapse.broke.clear();
    }
    if tick != collapse.last_tick || anew {
        // It starts over at the next hall's end, and wasn't anywhere between.
        let before = if (collapse.front[1] - front).abs() < 10.0 { collapse.front[1] } else { front };
        collapse.front = [before, front];
        collapse.last_tick = tick;
        let count = candlemas::LEAVES + candlemas::LOOSE;
        // What was broken before anybody looked has been so for long.
        let since = if collapse.broke.is_empty() { tick.saturating_sub(36_000) } else { tick };
        collapse.broke.resize(count, None);
        for (broke, state) in collapse.broke.iter_mut().zip(&world.props) {
            *broke = if state.broken { broke.or(Some(since)) } else { None };
        }
    }
    burning.outside = since_outside(world).map(|since| apart(since + part / TICKS_PER_SECOND as f32));
    let over = world.mission.as_ref().is_some_and(|mission| mission.outcome.is_some());
    let gone: f32 = blaze.gone().to_num();
    for hall in 0..4 {
        burning.gone[hall] = match hall.cmp(&blaze.hall) {
            std::cmp::Ordering::Less => 1.0,
            // Even a hall that has only just begun to burn does burn.
            std::cmp::Ordering::Equal => 0.16 + 0.84 * gone,
            std::cmp::Ordering::Greater => 0.05,
        };
    }
    let last = blaze.is_last();
    burning.front = collapse.front[0] + (front - collapse.front[0]) * part;
    burning.wall = if blaze.hall > 0 || blaze.going > 0 { 1.0 } else { 0.25 + 0.75 * smooth(gone * 1.6) };
    burning.ring = if last || burning.outside.is_some() { blaze.ring.to_num::<f32>() } else { 900.0 };
    burning.closes = if burning.outside.is_some() {
        1.0
    } else if last {
        smooth((blaze.total - blaze.left) as f32 / 240.0) * (0.72 + 0.28 * gone)
    } else {
        0.0
    };
    // How the light and the air change, a little behind what changes them.
    let ease = if anew { 1.0 } else { 1.0 - (-EASES * time.delta_secs()).exp() };
    let near = (1.0 - (burning.front - shown.player().position.z) / 240.0).clamp(0.0, 1.0) * burning.wall;
    let goes = blaze.going > 0 && !last;
    let glare = if last { near.max(0.25 + 0.35 * gone) } else { near.max(0.22 + 0.2 * gone) };
    let smoke = if goes || over && !last {
        0.75
    } else if last {
        0.1 + 0.2 * gone
    } else {
        0.26 + 0.34 * gone
    };
    burning.glare += (glare - burning.glare) * ease;
    burning.smoke += (smoke - burning.smoke) * ease;
    burning.loose = loose(world)
        .map(|(index, prop)| {
            let broke = collapse.broke[index].map(|since| ((tick - since) as f32 + part) / TICKS_PER_SECOND as f32);
            if index < candlemas::LEAVES {
                return leaf(index, prop, broke);
            }
            let ticks = blaze.loose[index - candlemas::LEAVES];
            if girder(index) { comes_down(index, prop, ticks, part, broke.is_some()) } else { drops(index, prop, ticks, broke) }
        })
        .collect();
}

/// How the ship lies out there, so many seconds after the camera has been put outside.
fn apart(since: f32) -> Outside {
    let after = |tick: u32| {
        let past = (since + CUTS - tick as f32 / TICKS_PER_SECOND as f32).max(0.0);
        // Something this large takes its time to get going.
        past * past / (past + 1.2)
    };
    let drifts = |middle: f32, along: Vec3, turns: Vec3, past: f32| {
        let (middle, turn) = (Vec3::new(0.0, 20.0, middle), Quat::from_scaled_axis(turns * past));
        Transform { translation: middle + along * past - turn * middle, rotation: turn, scale: Vec3::ONE }
    };
    let [first, second] = candlemas::BREAKS.map(after);
    let middle = drifts(20.0, Vec3::new(-10.0, -30.0, 50.0), Vec3::new(-0.065, 0.02, 0.05), second);
    let stern = drifts(925.0, Vec3::new(-26.0, -34.0, 74.0), Vec3::new(0.08, 0.05, -0.09), first);
    Outside { burns: 0.12 + 0.88 * smooth(since / 5.5), parts: [stern * middle, middle, Transform::IDENTITY] }
}

/// All that comes down or flies off, by its place among the props.
fn loose(world: &World) -> impl Iterator<Item = (usize, &mech_sim::Prop)> {
    world.arena.props().iter().take(candlemas::LEAVES + candlemas::LOOSE).enumerate()
}

fn girder(prop: usize) -> bool {
    prop >= candlemas::LEAVES && candlemas::is_girder(prop - candlemas::LEAVES)
}

/// The middle of a prop at its foot. A plate's model has its middle where one stands on it.
fn foot(prop: &mech_sim::Prop) -> Vec3 {
    let (min, max) = (vec3(prop.solid.min), vec3(prop.solid.max));
    ((min + max) / 2.0).with_y(if max.y < 1.0 { max.y } else { min.y })
}

fn across(prop: &mech_sim::Prop) -> bool {
    prop.solid.max.x - prop.solid.min.x > prop.solid.max.z - prop.solid.min.z
}

fn hung(prop: &mech_sim::Prop, y: f32) -> Option<Transform> {
    Some(Transform::from_translation(foot(prop).with_y(y)).with_rotation(lies(across(prop))))
}

/// A leaf of a gate, so many seconds after the fire has blown it out of its door.
fn leaf(index: usize, prop: &mech_sim::Prop, broke: Option<f32>) -> Option<Transform> {
    let home = foot(prop);
    let Some(seconds) = broke else { return Some(Transform::from_translation(home)) };
    if seconds > LEAF_FLIES {
        return None;
    }
    let mut dice = Dice(index as u32 * 71 + 3);
    let side = home.x.signum();
    // It goes over on its face as it flies, and to the side, out of the way of whoever comes after it.
    let along = Vec3::new(side * dice.range(34.0, 52.0), dice.range(20.0, 34.0), -dice.range(80.0, 120.0)) * seconds;
    let turn = Quat::from_scaled_axis(Vec3::new(-dice.range(1.6, 2.6), side * 1.4, side * 0.5) * seconds);
    // About its middle, which is thirty-five metres up.
    let middle = home + Vec3::Y * 35.0 + along - Vec3::Y * 22.0 * seconds * seconds;
    Some(Transform { translation: middle - turn * Vec3::Y * 35.0, rotation: turn, scale: Vec3::ONE })
}

/// A girder: up in the roof, groaning, on its way down, or lying there until somebody cuts it apart.
fn comes_down(index: usize, prop: &mech_sim::Prop, ticks: u16, part: f32, broken: bool) -> Option<Transform> {
    if ticks == 0 {
        return hung(prop, UP);
    }
    let y = |ticks: u16| hangs_at(ticks).to_num::<f32>();
    let landed = ticks > GROANS && y(ticks) <= 0.0;
    if landed {
        return if broken { None } else { hung(prop, 0.0) };
    }
    let mut dice = Dice(index as u32 * 37 + 11);
    let sags = ((f32::from(ticks) + part) / f32::from(GROANS)).min(1.0);
    let low = y(ticks) + (y(ticks + 1) - y(ticks)) * part;
    let mut now = hung(prop, low + (UP - y(1)) * (1.0 - sags * sags))?;
    // One end lets go first. It is level again as it lands.
    let tilt = dice.spread(0.2) * sags * (low / 126.0).clamp(0.0, 1.0);
    let shiver = 0.012 * sags * ((f32::from(ticks) + part) * 1.9).sin();
    now.rotation *=
        Quat::from_rotation_z(tilt + shiver) * Quat::from_rotation_x(dice.spread(0.5) * (low / 126.0).min(1.0) * sags);
    Some(now)
}

/// A plate of the deck over the well: it shakes, and then it drops into the fire.
fn drops(index: usize, prop: &mech_sim::Prop, ticks: u16, broke: Option<f32>) -> Option<Transform> {
    let mut dice = Dice(index as u32 * 53 + 7);
    let mut now = Transform::from_translation(foot(prop));
    match broke {
        None if ticks > 0 => {
            let (t, share) = (f32::from(ticks), f32::from(ticks) / f32::from(SHAKES));
            now.translation.y -= 0.5 * share + 0.28 * share * (t * 1.7).sin().abs();
            now.rotation = Quat::from_euler(EulerRot::XZY, 0.012 * share * (t * 1.3).sin(), 0.014 * share * (t * 0.9).cos(), 0.0);
        }
        None => {}
        Some(seconds) => {
            now.translation.y -= 31.0 * seconds * seconds + 0.5;
            if now.translation.y < candlemas::WELL as f32 - 30.0 {
                return None;
            }
            now.rotation = Quat::from_scaled_axis(Vec3::new(dice.spread(1.1), 0.0, dice.spread(1.1)) * seconds);
        }
    }
    Some(now)
}

/// What is heard to break is seen to: blasts along a hall that goes, dust and sparks where something lands.
fn fall_apart(
    time: Res<Time>,
    sim: Res<Sim>,
    look: Res<Look>,
    shown: Res<Shown>,
    mut happened: MessageReader<Happened>,
    mut collapse: ResMut<Collapse>,
    mut fx: ResMut<Fx>,
) {
    let now = time.elapsed_secs();
    let world = &sim.world;
    let collapse = &mut *collapse;
    let detailed = look.shown == Style::Art;
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::HallGoes { hall } => collapse.hall_goes(hall, now),
            EventKind::GivesWay { loose } if detailed && candlemas::is_girder(loose) => {
                let prop = &world.arena.props()[candlemas::prop_of(loose)];
                // Something up there parts, and it rains sparks on whoever is under it.
                sparks(&mut fx, &mut collapse.dice, foot(prop).with_y(UP + 6.0), half(prop), 60, 24.0);
            }
            EventKind::CameDown { loose } if detailed => {
                let prop = &world.arena.props()[candlemas::prop_of(loose)];
                let at = foot(prop);
                if candlemas::is_girder(loose) {
                    sparks(&mut fx, &mut collapse.dice, at + Vec3::Y * 3.0, half(prop), 80, 62.0);
                    dust(&mut fx, &mut collapse.dice, at, half(prop));
                } else {
                    // The fire comes up through the hole.
                    collapse.blasts.push(Blast { at: at - Vec3::Y * 34.0, size: 34.0, when: now + 0.55 });
                }
            }
            _ => {}
        }
    }
    let Some(blaze) = world.blaze() else { return };
    let over = world.mission.as_ref().is_some_and(|mission| mission.outcome.is_some());
    if over && !collapse.ended {
        collapse.ended = true;
        if world.ship_goes().is_some() {
            collapse.the_end(now);
        }
    }
    // Somewhere something always goes, more and more of it.
    if now > collapse.next && !over {
        let gone: f32 = blaze.gone().to_num();
        let hall = candlemas::HALLS[blaze.hall];
        let dice = &mut collapse.dice;
        let side = if dice.unit() < 0.5 { -1.0 } else { 1.0 };
        let near = shown.player().position.z + dice.spread(170.0);
        let z = near.clamp(hall.to as f32 + 14.0, hall.from as f32 - 14.0);
        let at = Vec3::new(side * (candlemas::WALL as f32 - 4.0), dice.range(30.0, 135.0), z);
        let size = dice.range(9.0, 17.0) * (1.0 + 0.7 * gone);
        collapse.blasts.push(Blast { at, size, when: now });
        collapse.next = now + dice.range(1.6, 3.4) * (1.15 - 0.75 * gone);
    }
    let over = collapse.blasts.len().saturating_sub(MOST_BLASTS);
    collapse.blasts.drain(..over);
}

/// Half as long and half as wide as it is.
fn half(prop: &mech_sim::Prop) -> Vec3 {
    (vec3(prop.solid.max) - vec3(prop.solid.min)) / 2.0
}

fn sparks(fx: &mut Fx, dice: &mut Dice, at: Vec3, half: Vec3, count: usize, fast: f32) {
    let born = fx.now;
    for _ in 0..count {
        let off = Vec3::new(dice.spread(half.x), 0.0, dice.spread(half.z));
        fx.puff(Puff {
            kind: Kind::Streak,
            born: born + dice.unit() * 0.12,
            life: dice.range(0.5, 1.5),
            at: at + off,
            velocity: (dice.ball() + Vec3::Y * 0.35) * fast * dice.range(0.4, 1.0),
            drag: 0.9,
            size: Vec2::new(0.42, 0.14),
            color: Vec3::new(9.0, 3.6, 0.8),
            hide: 0.0,
            seed: dice.unit(),
            weight: 38.0,
        });
    }
}

fn dust(fx: &mut Fx, dice: &mut Dice, at: Vec3, half: Vec3) {
    let born = fx.now;
    for index in 0..16 {
        let share = (index as f32 + 0.5) / 8.0 - 1.0;
        let along = if half.x > half.z { Vec3::X } else { Vec3::Z };
        let out = if index % 2 == 0 { 1.0 } else { -1.0 } * Vec3::new(along.z, 0.0, along.x);
        fx.puff(Puff {
            kind: Kind::Smoke,
            born,
            life: dice.range(1.3, 2.4),
            at: at + along * share * 32.0 + out * 4.0 + Vec3::Y * 2.0,
            velocity: out * dice.range(14.0, 30.0) + Vec3::Y * dice.range(2.0, 8.0),
            drag: 1.7,
            size: Vec2::new(6.0, dice.range(13.0, 21.0)),
            color: Vec3::new(0.17, 0.11, 0.075),
            hide: 0.5,
            seed: dice.unit(),
            weight: 0.0,
        });
    }
}

impl Collapse {
    /// The gate goes first, and then blasts come through the hall from its far end, ahead of the fire.
    fn hall_goes(&mut self, hall: usize, now: f32) {
        let Some(hall) = candlemas::HALLS.get(hall) else { return };
        let (from, to) = (hall.from as f32, hall.to as f32);
        for (x, y, size, after) in [(0.0, 34.0, 46.0, 0.0), (-22.0, 22.0, 34.0, 0.08), (22.0, 52.0, 34.0, 0.14)] {
            self.blasts.push(Blast { at: Vec3::new(x, y, to - 10.0), size, when: now + after });
        }
        for index in 0..26 {
            let share = index as f32 / 26.0;
            let side = if index % 2 == 0 { 1.0 } else { -1.0 };
            let x = side * self.dice.range(70.0, 172.0);
            let at = Vec3::new(x, self.dice.range(6.0, 130.0), from + (to - from) * share);
            let size = self.dice.range(26.0, 52.0);
            // As fast as the wall of fire is, and a little ahead of it.
            self.blasts.push(Blast { at, size, when: now + 0.35 + share * 5.6 + self.dice.unit() * 0.2 });
        }
    }

    /// The ship goes: first round whoever is still in it, and then, seen from outside, from the stern to the bow.
    fn the_end(&mut self, now: f32) {
        for index in 0..9 {
            let angle = self.dice.unit() * TAU;
            let at = Vec3::new(
                angle.cos() * 176.0,
                self.dice.range(0.0, 110.0),
                candlemas::MIDDLE.z.to_num::<f32>() + angle.sin() * 200.0,
            );
            let size = self.dice.range(40.0, 80.0);
            self.blasts.push(Blast { at, size, when: now + 0.6 + 0.12 * index as f32 });
        }
        let breaks = candlemas::BREAKS.map(|tick| tick as f32 / TICKS_PER_SECOND as f32);
        for index in 0..62 {
            let share = index as f32 / 62.0;
            let side = if self.dice.unit() < 0.7 { 1.0 } else { -1.0 };
            let (x, y) =
                if index % 2 == 0 { (self.dice.range(20.0, 190.0), 200.0) } else { (250.0, self.dice.range(-90.0, 130.0)) };
            let at = Vec3::new(side * x, y, 1_400.0 - 1_900.0 * share + self.dice.spread(160.0));
            let size = self.dice.range(26.0, 60.0) * (1.0 + 0.9 * share);
            self.blasts.push(Blast { at, size, when: now + CUTS + 0.15 + (breaks[1] - CUTS + 0.6) * share.powf(0.7) });
        }
        // Where it breaks it goes up from side to side.
        for (seam, when) in SEAMS.into_iter().zip(breaks) {
            for index in 0..26 {
                let angle = index as f32 / 13.0 * TAU + 0.2;
                let at = Vec3::new(angle.cos() * 215.0, 25.0 + angle.sin() * 165.0, seam + self.dice.spread(60.0));
                let size = self.dice.range(120.0, 210.0);
                self.blasts.push(Blast { at, size, when: now + when - 0.12 + 0.045 * index as f32 });
            }
            self.blasts.push(Blast { at: Vec3::new(60.0, 60.0, seam), size: 420.0, when: now + when });
        }
        // And the last hall after them.
        for index in 0..8 {
            let at = Vec3::new(self.dice.spread(190.0), self.dice.range(0.0, 170.0), -420.0 - 55.0 * index as f32);
            let size = self.dice.range(100.0, 180.0);
            self.blasts.push(Blast { at, size, when: now + breaks[1] + 0.5 + 0.16 * index as f32 });
        }
    }
}

/// The two who fought get out of it: a spark each, that leaves a line behind.
fn fly_off(sim: Res<Sim>, time: Res<Time>, mut fx: ResMut<Fx>, mut dice: Local<Option<Dice>>) {
    let Some(since) = since_outside(&sim.world) else { return };
    let dice = dice.get_or_insert(Dice(9));
    let from = Vec3::new(0.0, 190.0, candlemas::MIDDLE.z.to_num());
    let ways = [
        (PLAYER, 1.7, Vec3::new(0.62, 0.52, 0.3), Vec3::new(1.6, 2.6, 5.0)),
        (1, 0.7, Vec3::new(-0.3, 0.62, -0.7), Vec3::new(5.0, 1.7, 0.6)),
    ];
    for (mech, starts, way, color) in ways {
        let flown = since - starts;
        // Who has fallen stays in there.
        if flown < 0.0 || !sim.world.mechs[mech].alive() && mech == PLAYER {
            continue;
        }
        let at = |flown: f32| from + way * (70.0 * flown + 85.0 * flown * flown);
        let base = Puff {
            kind: Kind::Glow,
            born: fx.now,
            life: 0.05,
            at: at(flown),
            velocity: Vec3::ZERO,
            drag: 0.0,
            size: Vec2::new(26.0, 20.0),
            color: color * 1.4,
            hide: 0.0,
            seed: dice.unit(),
            weight: 0.0,
        };
        fx.puff(base);
        let step = time.delta_secs() / 4.0;
        for index in 0..4 {
            let at = at((flown - step * index as f32).max(0.0));
            fx.puff(Puff { life: dice.range(1.1, 1.5), at, size: Vec2::new(7.0, 1.5), color: color * 0.5, ..base });
        }
    }
}

/// The camera stands far off, astern and to one side: the ship from end to end, and the planet that it was on its
/// way to.
fn look_back(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let Some(since) = since_outside(&sim.world) else { return };
    let since = since + fixed.overstep_fraction() / TICKS_PER_SECOND as f32;
    let part = since / (ENDS - CUTS);
    let at = Vec3::new(850.0, 420.0, 2_500.0).lerp(Vec3::new(930.0, 540.0, 2_250.0), part);
    let to = Vec3::new(80.0, 190.0, 150.0);
    // It arrives out here too, a while after it is seen.
    let felt = candlemas::BREAKS.map(|tick| {
        let past = since + CUTS - tick as f32 / TICKS_PER_SECOND as f32 - 0.25;
        if past < 0.0 { 0.0 } else { (-past * 2.2).exp() }
    });
    let force = 0.012 * felt[0].max(felt[1]);
    let shake = Quat::from_euler(EulerRot::YXZ, (since * 61.0).sin() * force, (since * 73.0).sin() * force, 0.0);
    let (mut transform, mut projection) = camera.into_inner();
    *transform = Transform::from_translation(at).looking_at(to, Vec3::Y);
    transform.rotation *= shake;
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = FOV.to_radians();
    }
    sky.translation = at;
}

fn go_off(
    time: Res<Time>,
    look: Res<Look>,
    mut collapse: ResMut<Collapse>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
) {
    let now = time.elapsed_secs();
    let Collapse { blasts, dice, .. } = &mut *collapse;
    blasts.retain(|blast| {
        if blast.when > now {
            return true;
        }
        if look.shown == Style::Art {
            fx.explosion(blast.at, blast.size, dice);
            let far = (blast.size / 40.0).max(0.4);
            for _ in 0..2 {
                let (away, born) = (dice.ball() * dice.range(30.0, 90.0) * far, fx.now);
                let size = dice.range(2.0, 5.0) * far.sqrt();
                loose.throw(Thing::Shard, blast.at + dice.ball() * 6.0 * far, away, size, true, born);
            }
        } else {
            combat.explode(blast.at, blast.size / 4.0, Vec3::new(2.8, 1.4, 0.6));
        }
        combat.flash(blast.at, Vec3::new(1.0, 0.55, 0.22), 5.0e5 * blast.size * blast.size, 0.45);
        false
    });
}

/// How hard something that comes down shakes whoever is so far from it.
pub fn shakes(world: &World, kind: &EventKind, from: Vec3) -> f32 {
    match *kind {
        EventKind::HallGoes { .. } => 1.0,
        EventKind::GivesWay { loose } | EventKind::CameDown { loose } => {
            let prop = &world.arena.props()[candlemas::prop_of(loose)];
            let near = (1.0 - foot(prop).distance(from) / 260.0).max(0.0);
            let most = if matches!(kind, EventKind::GivesWay { .. }) { 0.2 } else { 0.95 };
            most * near.sqrt()
        }
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::MissionKind;

    #[test]
    fn a_girder_never_jumps_on_its_way_down() {
        let world = World::for_mission(MissionKind::Flashover, default(), default(), default());
        let prop = &world.arena.props()[candlemas::prop_of(0)];
        let heights: Vec<f32> =
            (0..200).map(|ticks| comes_down(candlemas::prop_of(0), prop, ticks, 0.0, false).unwrap().translation.y).collect();
        assert_eq!((heights[0], heights[199]), (UP, 0.0));
        assert!(heights.windows(2).all(|pair| pair[1] <= pair[0] + 0.01 && pair[0] - pair[1] < 2.6), "{heights:?}");
    }

    #[test]
    fn all_that_comes_loose_has_a_name() {
        let world = World::for_mission(MissionKind::Flashover, default(), default(), default());
        let ship = ship(&world).unwrap();
        assert_eq!(ship.loose.len(), loose(&world).count());
        for (index, prop) in loose(&world) {
            let size = half(prop) * 2.0;
            let name = ship.loose[index];
            let fits = match name {
                "leaf" => size.y > 60.0,
                "girder" => size.y == 9.0,
                _ => size == Vec3::new(50.0, 6.0, 60.0),
            };
            assert!(fits, "{index} is no {name}: {size}");
        }
        let elsewhere = World::new(mech_sim::Place::Colony.arena(), default(), 2);
        assert!(super::ship(&elsewhere).is_none());
    }
}
