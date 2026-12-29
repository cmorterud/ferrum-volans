//! What a sword as long as a mech does to the air and the ground: the gleam that runs down it before a blow, the lines on the
//! ground that say where that will go, the wake behind it, and the split that runs on from where it went in. How the arms
//! carry it is in mech-art/src/greatsword.rs, and what it does in mech-sim/src/greatsword.rs.

use crate::Draw;
use crate::art::{self, Drawn};
use crate::combat::{self, Combat, Paint, Particle, Quads, Sides, spark};
use crate::sim::{Happened, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{greatsword::Bout, mech::Mech as Body};
use mech_sim::{EventKind, Fp, Mech, Reaping, Rig, Slot, Stage, Stroke, TICKS_PER_SECOND, Vow, Weapon};
use std::collections::VecDeque;

/// Seconds that a wake stays in the air, and that a crack in the ground glows.
const LINGERS: f32 = 0.3;
/// How long a sword is from where its blade begins. A shorter blade has less of everything.
const LONG: f32 = 12.0;
const COOLS: f32 = 2.6;
/// How far apart the corners of a crack are, how far each is off its line, and how many there can be.
const STEP: f32 = 7.0;
const OFF: f32 = 2.6;
const MOST: usize = 160;
/// How far a slam reaches. As in the simulation.
const SLAM: f32 = 58.0;
/// What a mech throws up as its fists or its sword go into the ground.
const EARTH: Vec3 = Vec3::new(0.16, 0.14, 0.12);

/// Where every sword and every long knife has just been, those of the right hand and of the left one, and where the ground is
/// split.
#[derive(Resource, Default)]
pub struct Wakes {
    each: Vec<[VecDeque<Slice>; 2]>,
    cracks: Vec<Crack>,
}

/// One frame of a blade.
#[derive(Clone, Copy)]
struct Slice {
    root: Vec3,
    tip: Vec3,
    hard: f32,
    age: f32,
}

/// One corner of a split.
struct Crack {
    /// Whose it is, and the shot that made it.
    of: usize,
    id: u32,
    at: Vec3,
    /// Without what it is off its line.
    from: Vec3,
    age: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Wakes>()
        .add_systems(Update, (trace, react).chain().in_set(Draw::Effects).before(combat::draw).after(art::flames));
}

/// What the arms of a mech with a sword should be doing.
pub(crate) fn bout_of(reaping: Option<Reaping>) -> Bout {
    let Some(Reaping { stroke, stage }) = reaping else { return Bout::Rest };
    let part: f32 = match stage {
        Stage::Rises(done) => done.to_num::<f32>().min(0.999),
        Stage::Flashes(done) => 1.0 + done.to_num::<f32>().min(0.999),
        Stage::Comes(done) => 2.0 + done.to_num::<f32>().min(0.949),
        Stage::Rests(done) => 3.0 + done.to_num::<f32>(),
    };
    match stroke {
        Stroke::Sweep => Bout::Sweep(part),
        Stroke::Cleave => Bout::Cleave(part),
        Stroke::Hook => Bout::Hook(part),
        Stroke::Slam => Bout::Slam(part),
        Stroke::Stab => Bout::Stab(part),
        Stroke::Shear => Bout::Shear(part),
        Stroke::Thrust => Bout::Thrust(part),
        Stroke::Charge => Bout::Charge(part),
    }
}

/// How brightly the line in the blade glows: a little always, and all of it as the blow is certain.
pub(crate) fn glow_of(reaping: Option<Reaping>) -> f32 {
    match reaping.map(|reaping| reaping.stage) {
        None => 0.16,
        Some(Stage::Rises(done)) => 0.2 + 0.4 * done.to_num::<f32>(),
        Some(Stage::Flashes(_) | Stage::Comes(_)) => 1.0,
        Some(Stage::Rests(done)) => 1.0 - 0.84 * done.to_num::<f32>(),
    }
}

/// Whether its engines throw it at somebody for a blow.
pub(crate) fn lunges(reaping: Option<Reaping>) -> bool {
    reaping.is_some_and(|reaping| matches!(reaping.stage, Stage::Comes(_)) && reaping.stroke != Stroke::Slam)
}

/// What these triggers are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Steel {
    /// One sword for both hands.
    Sword,
    /// A long knife in each.
    Knives,
    Lance,
}

pub(crate) fn steel(rig: &Rig) -> Steel {
    match rig.weapons[Slot::RightHand.mount()].sword_kind.to_num::<i32>() {
        0 => Steel::Sword,
        1 => Steel::Knives,
        _ => Steel::Lance,
    }
}

/// Whether what it carries is a sword of this kind.
pub(crate) fn has_one(mech: &Mech) -> bool {
    mech.loadout.weapon(Slot::RightHand) == Weapon::Greatsword
}

/// Remembers where the blades have been, and splits the ground behind whatever runs along it.
fn trace(
    time: Res<Time>,
    sim: Res<Sim>,
    sides: Sides,
    bodies: Query<(&Drawn, &Body)>,
    mut wakes: ResMut<Wakes>,
    mut combat: ResMut<Combat>,
) {
    let seconds = time.delta_secs();
    if seconds == 0.0 {
        return;
    }
    let wakes = &mut *wakes;
    wakes.each.resize_with(sim.world.mechs.len(), default);
    for (index, hands) in wakes.each.iter_mut().enumerate() {
        for wake in hands.iter_mut() {
            wake.iter_mut().for_each(|slice| slice.age += seconds);
            while wake.front().is_some_and(|slice| slice.age > LINGERS) {
                wake.pop_front();
            }
        }
        let mech = &sim.world.mechs[index];
        if !has_one(mech) || !mech.alive() {
            hands.iter_mut().for_each(VecDeque::clear);
            continue;
        }
        let body = bodies.iter().find(|(drawn, _)| drawn.mech == index && drawn.present);
        let blades = body.map_or([None; 2], |(_, body)| body.blades());
        // Brought back it is no danger to anybody, and shouldn't look like it.
        let reaping = sim.world.reaping(index);
        let back = matches!(reaping, Some(Reaping { stage: Stage::Rests(done), .. }) if done > Fp::lit("0.45"));
        // Knives and lances go about with its arms as it runs, and only one of two knives stabs.
        let swings = steel(&sim.world.rig(index)) != Steel::Sword;
        for (left, (wake, blade)) in hands.iter_mut().zip(blades).enumerate() {
            let Some((root, tip, _)) = blade else { continue };
            let way = |root: Vec3, tip: Vec3| (tip - root).normalize_or(Vec3::Y);
            let turned = wake.back().map_or(0.0, |last| way(last.root, last.tip).angle_between(way(root, tip)) / seconds);
            let struck = |reaping: Reaping| match (reaping.stage, reaping.stroke) {
                (Stage::Comes(_) | Stage::Rests(_), Stroke::Stab) => left == 0,
                (Stage::Comes(_) | Stage::Rests(_), _) => true,
                _ => false,
            };
            let idle = swings && !reaping.is_some_and(struck);
            let hard = match reaping {
                _ if back || idle => 0.0,
                // The point goes straight ahead, so it hardly turns.
                Some(Reaping { stroke: Stroke::Stab | Stroke::Thrust | Stroke::Charge, .. }) => 0.8,
                _ => ((turned - 3.0) / 9.0).clamp(0.0, 1.0),
            };
            wake.push_back(Slice { root, tip, hard, age: 0.0 });
        }
    }
    wakes.cracks.retain_mut(|crack| {
        crack.age += seconds;
        crack.age < COOLS
    });
    let behind = |velocity: Vec3| velocity / TICKS_PER_SECOND as f32;
    for rift in sim.world.projectiles.iter().filter(|shot| shot.weapon == Weapon::Greatsword) {
        let (velocity, owner) = (vec3(rift.velocity), usize::from(rift.owner));
        let way = velocity.normalize_or(Vec3::NEG_Z);
        let at = vec3(rift.position) - behind(velocity);
        let ground = at.with_y(art::floor_under(&sim, at) + 0.35);
        let last = wakes.cracks.iter().rev().find(|crack| crack.id == rift.id).map(|crack| crack.from);
        let from = last.unwrap_or(ground - way * STEP);
        let steps = ((ground - from).length() / STEP) as usize;
        for step in 1..=steps.min(8) {
            let from = from.lerp(ground, step as f32 * STEP / (ground - from).length().max(STEP));
            let side = way.cross(Vec3::Y) * OFF * combat.dice();
            if wakes.cracks.len() < MOST {
                wakes.cracks.push(Crack { of: owner, id: rift.id, at: from + side, from, age: 0.0 });
            }
            // The ground is thrown up out of it, with fire under that.
            let hot = sides.right_hand(owner).hot;
            for _ in 0..4 {
                let away = Vec3::Y * (34.0 + 26.0 * combat.dice()) + combat.scatter() * 16.0 + way * 24.0;
                let life = 0.5 + 0.2 * combat.dice();
                combat.add(Particle { fall: 60.0, ..spark(from, away, life, 0.34, hot) });
            }
            let up = Vec3::Y * 17.0 + combat.scatter() * 7.0 + way * 10.0;
            combat.puff(from + Vec3::Y * 2.0, up, 1.1, (3.0, 11.0), EARTH, 0.5);
        }
    }
}

/// Where a blow lands, and the seals as they burst.
fn react(
    mut happened: MessageReader<Happened>,
    sim: Res<Sim>,
    sides: Sides,
    shown: Res<Shown>,
    bodies: Query<(&Drawn, &Body)>,
    mut combat: ResMut<Combat>,
) {
    for Happened(event) in happened.read() {
        let body = || bodies.iter().find(|(drawn, _)| drawn.mech == event.mech && drawn.present).map(|(_, body)| body);
        match event.kind {
            EventKind::Reaped { stroke: stroke @ (Stroke::Cleave | Stroke::Slam), at, direction, .. } => {
                let ahead = if stroke == Stroke::Cleave { 15.0 } else { 6.0 };
                let at = vec3(at) + vec3(direction) * ahead;
                let floor = art::floor_under(&sim, at);
                if at.y - floor > 24.0 {
                    continue;
                }
                let (at, hot) = (at.with_y(floor + 0.8), sides.right_hand(event.mech).hot);
                combat.surge(at + Vec3::Y * 2.0, Vec3::ZERO, 24.0, hot * 0.7, 4.0e8);
                let all = if stroke == Stroke::Slam { 40 } else { 18 };
                for step in 0..all {
                    let (sin, cos) = (step as f32 / all as f32 * std::f32::consts::TAU).sin_cos();
                    let out = Vec3::new(sin, 0.0, cos);
                    // It runs out along the ground to where that still throws anybody off their feet.
                    let far = if stroke == Stroke::Slam { SLAM } else { 22.0 };
                    let velocity = out * far * (2.3 + 0.4 * combat.dice()) + Vec3::Y * (9.0 + 5.0 * combat.dice());
                    combat.puff(at + out * 4.0, velocity, 0.9, (3.0, 10.0), EARTH, 0.55);
                    let away = out * (50.0 + 30.0 * combat.dice()) + Vec3::Y * (36.0 + 20.0 * combat.dice());
                    combat.add(Particle { fall: 60.0, ..spark(at, away, 0.6, 0.36, hot) });
                }
            }
            // A sheet of sparks out of the wound, on along the way of the blow.
            EventKind::Hit { weapon: Weapon::Greatsword, by, at, .. } => {
                let gap = vec3(sim.world.unit(event.mech).middle() - sim.world.unit(by).middle());
                let way = gap.with_y(0.0).normalize_or(Vec3::NEG_Z);
                let (at, hot) = (vec3(at) - way * 2.0, sides.right_hand(by).hot);
                combat.surge(at, Vec3::ZERO, 15.0, hot * 0.8 + 0.6, 5.0e8);
                let across = way.cross(Vec3::Y).normalize_or(Vec3::X);
                for step in 0..56 {
                    let share = step as f32 / 27.5 - 1.0;
                    let away = (across * share * 1.2 - way * 0.5 + Vec3::Y * 0.35).normalize() * (55.0 + 70.0 * combat.dice());
                    let away = away + combat.scatter() * 14.0;
                    let (from, life) = (at + across * share * 3.0, 0.45 + 0.4 * combat.dice());
                    combat.add(Particle { fall: 46.0, ..spark(from, away, life, 0.42, hot + 1.5) });
                }
            }
            EventKind::SealsBroke => {
                let middle = shown.0[event.mech].position + Vec3::Y * 10.0;
                let hot = sides.right_hand(event.mech).hot;
                combat.surge(middle, Vec3::ZERO, 90.0, hot, 9.0e8);
                for at in body().map_or([middle; 4], Body::seals) {
                    combat.surge(at, (at - middle) * 1.5, 13.0, hot * 0.8, 1.0e8);
                    for _ in 0..14 {
                        let away = (at - middle).normalize_or(Vec3::Y) * 40.0 + combat.scatter() * 60.0;
                        combat.add(Particle { fall: 40.0, ..spark(at, away, 0.9, 0.5, hot + 1.0) });
                    }
                    let velocity = (at - middle) * 2.0 + combat.scatter() * 10.0;
                    combat.puff(at, velocity, 1.4, (3.0, 12.0), EARTH, 0.5);
                }
            }
            EventKind::SwordDrawn => {
                let Some((root, tip, _)) = body().and_then(Body::greatsword) else { continue };
                let hot = sides.right_hand(event.mech).hot;
                for step in 0..30 {
                    let away = (tip - root).normalize_or(Vec3::Y) * 60.0 + combat.scatter() * 24.0;
                    combat.add(Particle { fall: 26.0, ..spark(root.lerp(tip, step as f32 / 30.0), away, 0.6, 0.34, hot + 1.0) });
                }
            }
            _ => {}
        }
    }
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Everything of it that glows.
pub(crate) fn draw(
    (wakes, sim): (&Wakes, &Sim),
    bodies: impl Iterator<Item = (usize, Vec3, [Vec3; 2], [Option<(Vec3, Vec3, Vec3)>; 2])>,
    hot_of: impl Fn(usize) -> Vec3,
    view: &Transform,
    glow: &mut Quads,
) {
    for (index, hands) in wakes.each.iter().enumerate() {
        for wake in hands.iter().filter(|wake| wake.len() > 1) {
            draw_wake(wake, hot_of(index), view, glow);
        }
    }
    draw_cracks(&wakes.cracks, &hot_of, view, glow);
    for (index, at, fists, blades) in bodies {
        let (hot, reaping) = (hot_of(index), sim.world.reaping(index));
        if let Some(Vow::Breaks(_)) = sim.world.vow(index) {
            for fist in fists {
                glow.spot(fist, 4.0, view, (hot * 0.5).extend(1.0));
            }
        }
        let Some(Reaping { stroke, stage }) = reaping else { continue };
        let way = vec3(sim.world.mechs[index].sights[stroke.slot().mount()]).with_y(0.0).normalize_or_zero();
        let done = match stage {
            Stage::Flashes(done) => done.to_num::<f32>(),
            Stage::Comes(_) => 1.0,
            _ => continue,
        };
        // A star that is there at once and goes out slowly.
        let flash = if matches!(stage, Stage::Comes(_)) { 0.25 } else { 1.0 - 0.6 * smooth(0.2, 1.0, done) };
        for (hand, (fist, blade)) in fists.into_iter().zip(blades).enumerate() {
            match blade {
                Some(blade) if hand == 0 || stroke == Stroke::Shear => gleam(blade, hot, (flash, done), view, glow),
                None if stroke == Stroke::Slam || hand == 0 => star(fist, 1.0, hot, flash, view, glow),
                _ => {}
            }
        }
        let floor = |at: Vec3| at.with_y(art::floor_under(sim, at) + 0.4);
        match stroke {
            // A line on the ground runs out to where that will split.
            Stroke::Cleave if at.y - floor(at).y < 14.0 => {
                let far = 230.0 * smooth(0.0, 0.7, done);
                let point = |step: u32| {
                    let share = step as f32 / 12.0;
                    (floor(at + way * (12.0 + far * share)), 0.75 - 0.3 * share, (hot * (1.1 - 0.7 * share)).extend(1.0))
                };
                glow.ribbon(&(0..=12).map(point).collect::<Vec<_>>(), view);
            }
            // Where the point is going, a little above the ground as that is all there is to it.
            Stroke::Stab | Stroke::Thrust | Stroke::Charge if matches!(stage, Stage::Flashes(_)) => {
                if let Some((_, tip, _)) = blades[0] {
                    let long = if stroke == Stroke::Charge { 240.0 } else { 70.0 };
                    let far = long * smooth(0.0, 0.6, done);
                    let paint: Paint = (hot * 0.8 * (1.0 - 0.6 * done)).extend(1.0);
                    glow.stripe(tip, tip + way * far, (0.45, 0.1), (0.5, 0.9), view, (paint, paint * 0.1));
                }
            }
            // A ring runs out to where it still strikes.
            Stroke::Slam => {
                let reach = SLAM * smooth(0.0, 0.6, done);
                glow.ring(floor(at), (Vec3::X, Vec3::Z), reach, 0.8, (hot * 0.9).extend(1.0));
                glow.ring(floor(at), (Vec3::X, Vec3::Z), reach, 3.2, (hot * 0.14).extend(1.0));
            }
            _ => {}
        }
    }
}

/// Four spikes and a spot.
fn star(at: Vec3, size: f32, hot: Vec3, strong: f32, view: &Transform, glow: &mut Quads) {
    let (color, white) = ((hot * strong).extend(1.0), Vec4::splat(6.0 * strong));
    glow.spot(at, 7.0 * size, view, color * 0.5);
    glow.spot(at, 2.2 * size, view, white);
    for (way, long) in [(view.right().as_vec3(), 15.0), (view.up().as_vec3(), 9.0)] {
        for side in [-1.0, 1.0] {
            let end = at + way * side * long * size * (0.5 + 0.5 * strong);
            glow.stripe(at, end, (0.7 * size, 0.05), (0.5, 0.95), view, (white, color * 0.2));
        }
    }
}

/// Its edge lights up from the hilt to the point, with a star running ahead of that.
fn gleam((root, tip, edge): (Vec3, Vec3, Vec3), hot: Vec3, (flash, done): (f32, f32), view: &Transform, glow: &mut Quads) {
    let size = (root.distance(tip) / LONG).min(1.0);
    let on_edge = |share: f32| root.lerp(tip, share) + edge * 1.25 * size * size;
    let runs = smooth(0.0, 0.45, done);
    let color: Paint = (hot * 1.4 * flash).extend(1.0);
    let end = on_edge(runs);
    let wide = |from: f32, to: f32| (from * size, to * size);
    glow.stripe(on_edge(0.0), end, wide(0.9, 1.7), (0.4, 0.6), view, (color * 0.3, color));
    glow.stripe(on_edge(0.0), end, wide(0.25, 0.4), (0.4, 0.6), view, (Vec4::splat(2.0 * flash), Vec4::splat(7.0 * flash)));
    glow.stripe(root, root.lerp(tip, runs), wide(4.0, 5.0), (0.3, 0.7), view, (color * 0.05, color * 0.12));
    star(end, 1.25 * size.max(0.7), hot, flash, view, glow);
}

/// A sheet of heat behind the outer part of the blade, brightest where the point went.
fn draw_wake(wake: &VecDeque<Slice>, hot: Vec3, view: &Transform, glow: &mut Quads) {
    const SHEET: [(f32, f32, f32); 3] = [(0.25, 0.7, 0.1), (0.5, 0.95, 0.2), (0.86, 1.06, 0.7)];
    for (from, to) in wake.iter().zip(wake.iter().skip(1)) {
        let fresh = |slice: &Slice| slice.hard * (1.0 - slice.age / LINGERS).max(0.0).powi(2);
        let (one, other) = (fresh(from), fresh(to));
        if one.max(other) < 0.01 {
            continue;
        }
        // Between two frames it goes round and not straight.
        let turn = (from.tip - from.root).normalize_or(Vec3::Y).angle_between((to.tip - to.root).normalize_or(Vec3::Y));
        let steps = (turn / 0.16).ceil().clamp(1.0, 8.0) as u32;
        let slice = |share: f32| {
            let root = from.root.lerp(to.root, share);
            let long = (from.tip - from.root).length();
            let way = (from.tip - from.root).lerp(to.tip - to.root, share).normalize_or(Vec3::Y);
            (root, way * long, one + (other - one) * share)
        };
        for step in 0..steps {
            let (a, b) = (slice(step as f32 / steps as f32), slice((step + 1) as f32 / steps as f32));
            for (near, far, bright) in SHEET {
                let color = |strong: f32| (hot * bright * strong).extend(1.0);
                glow.quad(
                    [a.0 + a.1 * near, a.0 + a.1 * far, b.0 + b.1 * far, b.0 + b.1 * near],
                    (0.5, 0.5),
                    (color(a.2), color(b.2)),
                );
            }
        }
        glow.stripe(
            from.tip,
            to.tip,
            (0.5 * one, 0.5 * other),
            (0.5, 0.5),
            view,
            (Vec4::splat(3.0 * one), Vec4::splat(3.0 * other)),
        );
    }
}

/// The ground glows where it is split, white as it opens and then red, and sheets of fire stand over the newest of it.
fn draw_cracks(cracks: &[Crack], hot_of: &impl Fn(usize) -> Vec3, view: &Transform, glow: &mut Quads) {
    for (index, crack) in cracks.iter().enumerate() {
        let Some(next) = cracks[index + 1..].iter().find(|next| next.id == crack.id) else { continue };
        let hot = hot_of(crack.of);
        let left = |crack: &Crack| (1.0 - crack.age / COOLS).max(0.0).powi(2);
        let new = |crack: &Crack| (1.0 - crack.age / 0.22).max(0.0);
        let color = |crack: &Crack| (hot * 1.3 * left(crack)).extend(1.0) + Vec4::splat(5.0) * new(crack);
        glow.stripe(crack.at, next.at, (0.9, 0.9), (0.5, 0.5), view, (color(crack), color(next)));
        let halo = |crack: &Crack| (hot * 0.16 * left(crack)).extend(1.0);
        glow.stripe(crack.at, next.at, (4.0, 4.0), (0.5, 0.5), view, (halo(crack), halo(next)));
        let high = |crack: &Crack| Vec3::Y * 17.0 * new(crack).sqrt();
        if new(next) > 0.0 {
            let foot = |crack: &Crack| (hot * 1.2 * new(crack)).extend(1.0);
            // The lower half of each sheet is in the ground, so that it is brightest where it comes out.
            let (up, on) = (high(crack), high(next));
            glow.quad([crack.at - up, crack.at + up, next.at + on, next.at - on], (0.5, 0.5), (foot(crack), foot(next)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arms_never_go_back_within_a_blow() {
        let stages = [Stage::Rises, Stage::Flashes, Stage::Comes, Stage::Rests];
        let parts: Vec<f32> = stages
            .iter()
            .flat_map(|stage| [Fp::ZERO, Fp::lit("0.5"), Fp::ONE].map(stage))
            .map(|stage| match bout_of(Some(Reaping { stroke: Stroke::Sweep, stage })) {
                Bout::Sweep(part) => part,
                other => panic!("{other:?}"),
            })
            .collect();
        assert!(parts.windows(2).all(|pair| pair[0] <= pair[1]), "{parts:?}");
        assert_eq!(bout_of(None), Bout::Rest);
    }
}
