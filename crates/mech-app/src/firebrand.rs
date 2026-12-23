//! The light of the firebrand: the blade itself, what it leaves in the air behind it, and what flies when it
//! goes into something. Where the arm is comes from the detailed look (art.rs), or near enough from the
//! simulation in the plain one.

use crate::Draw;
use crate::art::{self, Drawn};
use crate::combat::{self, Combat, Paint, Particle, Quads, Sides, spark};
use crate::cuts;
use crate::look::{Look, Style};
use crate::sim::{Happened, Shown, ShownMech, Sim, vec3};
use bevy::prelude::*;
use mech_art::{blade::Swing, mech::Mech as Body};
use mech_sim::{EventKind, Mech, Stance, Strike, TICKS_PER_SECOND, Weapon};
use std::collections::VecDeque;

/// How long the blade is, and how much longer a sweep and a lunge draw it out, in metres.
const LONG: f32 = 17.0;
const SWEEP: f32 = 7.0;
const LUNGE: f32 = 5.0;
/// Seconds that what a stroke leaves in the air stays there.
const LINGERS: f32 = 0.2;

/// Every mech's blade, in the simulation's order.
#[derive(Resource, Default)]
pub struct Edges(Vec<Edge>);

#[derive(Default)]
struct Edge {
    /// How far it has come out, from 0 to 1.
    lit: f32,
    drawn_out: f32,
    heat: f32,
    /// Where it was in the last frames, the newest last.
    strokes: VecDeque<Stroke>,
}

/// One frame of a blade.
#[derive(Clone, Copy)]
struct Stroke {
    root: Vec3,
    way: Vec3,
    /// Which way it cuts.
    edge: Vec3,
    long: f32,
    /// How hard it cuts the air, from 0 to 1.
    hard: f32,
    age: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Edges>()
        .add_systems(Update, (trace, react).chain().in_set(Draw::Effects).before(combat::draw).after(art::flames));
}

/// What the arm of a mech should be doing. `since` is how long ago its last strike ended, in seconds, and
/// `tick` how far this frame is on the way to the next tick.
pub fn swing_of(mech: &Mech, sweep_time: f32, since: Option<(Strike, f32)>, tick: f32) -> Swing {
    let blade = &mech.blade;
    match blade.strike {
        Some(strike) if blade.windup > 0 => Swing::Raised { lunge: strike == Strike::Lunge },
        Some(Strike::Lunge) => Swing::Lunge,
        Some(Strike::Sweep) => {
            let left = (f32::from(blade.left) - tick) / TICKS_PER_SECOND as f32;
            Swing::Sweep((1.0 - left / sweep_time.max(0.01)).clamp(0.0, 1.0))
        }
        None => match since {
            Some((Strike::Lunge, ago)) if ago < 0.4 => {
                let done = (ago / 0.15).min(1.0);
                Swing::Through(1.0 - (1.0 - done).powi(2))
            }
            Some((Strike::Sweep, ago)) if ago < 0.18 => Swing::Sweep(1.0),
            _ => Swing::Low,
        },
    }
}

/// The blade of a mech that is made of plain blocks: where it starts, its way and its edge.
fn plain(mech: &Mech, shown: &ShownMech, swing: Swing) -> (Vec3, Vec3, Vec3) {
    let body = Quat::from_rotation_y(shown.body_yaw);
    let way = match swing {
        Swing::Low => Vec3::new(0.7, -0.1, -0.7),
        Swing::Raised { lunge: true } => Vec3::new(0.2, 0.7, 0.7),
        Swing::Raised { lunge: false } => Vec3::new(-0.8, 0.1, 0.6),
        Swing::Lunge => Vec3::new(0.9, 0.2, 0.42),
        Swing::Through(done) => {
            let angle = 3.8 * done - 1.9;
            Vec3::new(-angle.sin(), 0.5 - done, -angle.cos())
        }
        Swing::Cleave(done) => {
            let angle = 2.6 * done - 0.6;
            Vec3::new(0.1, angle.cos(), -angle.sin())
        }
        Swing::Sweep(done) => {
            let angle = 2.2 - 4.4 * done;
            Vec3::new(-angle.sin(), 0.0, -angle.cos())
        }
    };
    let way = body * way.normalize();
    let edge = if mech.blade.strike == Some(Strike::Sweep) { way.cross(Vec3::Y).normalize_or(Vec3::X) } else { Vec3::Y };
    (shown.position + body * Vec3::new(3.6, 9.0, -1.5) + way * 3.0, way, edge)
}

/// Lights and puts out each blade, and remembers where it has been.
fn trace(
    time: Res<Time>,
    sim: Res<Sim>,
    sides: Sides,
    shown: Res<Shown>,
    look: Res<Look>,
    bodies: Query<(&Drawn, &Body)>,
    mut edges: ResMut<Edges>,
    mut combat: ResMut<Combat>,
) {
    let seconds = time.delta_secs();
    let edges = &mut edges.0;
    edges.resize_with(sim.world.mechs.len(), Edge::default);
    for (index, (edge, mech)) in edges.iter_mut().zip(&sim.world.mechs).enumerate() {
        let blade = &mech.blade;
        // A sword burns too while it cuts.
        let carving = mech.carving(&sim.world.rig(index));
        let on = (blade.lit() || carving.is_some()) && mech.alive();
        // It leaps out, and sinks back.
        edge.lit = (edge.lit + if on { seconds / 0.13 } else { -seconds / 0.2 }).clamp(0.0, 1.0);
        if edge.lit == 0.0 {
            edge.strokes.clear();
            continue;
        }
        if seconds == 0.0 {
            continue;
        }
        edge.heat = if blade.open() { blade.heat.to_num() } else { 0.0 };
        let out = match blade.strike {
            Some(Strike::Sweep) => SWEEP,
            Some(Strike::Lunge) if blade.windup == 0 => LUNGE,
            _ => 0.0,
        };
        edge.drawn_out += (out - edge.drawn_out) * (1.0 - (-18.0 * seconds).exp());
        let drawn = bodies.iter().find(|(drawn, _)| drawn.mech == index && look.shown == Style::Art);
        let place = drawn.and_then(|(_, body)| body.blade());
        let (root, way, cuts) = place.unwrap_or_else(|| {
            let whole = sim.world.rig(index).body.sweep_time.to_num();
            let swing = carving.map_or_else(|| swing_of(mech, whole, None, 0.0), cuts::swing_of);
            plain(mech, &shown.0[index], swing)
        });
        edge.strokes.iter_mut().for_each(|stroke| stroke.age += seconds);
        while edge.strokes.front().is_some_and(|stroke| stroke.age > LINGERS) {
            edge.strokes.pop_front();
        }
        let turned = edge.strokes.back().map_or(0.0, |last| last.way.angle_between(way) / seconds);
        let hard = if blade.cutting() || carving.is_some_and(|carving| carving.made > 0 && carving.on < 0.3) {
            1.0
        } else {
            ((turned - 4.0) / 12.0).clamp(0.0, 1.0)
        };
        let long = (LONG + edge.drawn_out) * edge.lit.sqrt();
        edge.strokes.push_back(Stroke { root, way, edge: cuts, long, hard, age: 0.0 });
        let hot = sides.right_hand(index).hot;
        combat.flash(root + way * long * 0.45, hot * 0.24 + 0.1, 3.4e7 * edge.lit * (1.0 + hard), 0.05);
    }
}

/// Sparks, flashes and steam.
fn react(
    mut happened: MessageReader<Happened>,
    time: Res<Time>,
    sim: Res<Sim>,
    sides: Sides,
    shown: Res<Shown>,
    edges: Res<Edges>,
    bodies: Query<(&Drawn, &Body)>,
    mut combat: ResMut<Combat>,
    mut owed: Local<f32>,
) {
    const EVERY: f32 = 1.0 / 30.0;
    let white = Vec3::new(5.0, 4.2, 3.0);
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::BladeLit => {
                let shown = &shown.0[event.mech];
                let hot = sides.right_hand(event.mech).hot;
                combat.surge(shown.position + Vec3::Y * 10.0, shown.velocity, 21.0, hot * 0.8 + 0.4, 4.0e8);
            }
            EventKind::Hit { weapon: Weapon::Blade, at, by, .. } => {
                let hot = sides.right_hand(by).hot;
                let (at, carried) = (vec3(at), shown.0[event.mech].velocity);
                // What is cut loose flies the way the blade went.
                let stroke = edges.0.get(by).and_then(|edge| edge.strokes.back());
                let way = stroke.map_or(Vec3::X, |stroke| (stroke.way + stroke.edge * 0.6).normalize_or(Vec3::X));
                let count = if sim.world.is_mech(event.mech) { 70 } else { 22 };
                for _ in 0..count {
                    let away = (way * 1.1 + combat.scatter()).normalize_or(Vec3::Y) * (70.0 + 55.0 * combat.dice());
                    let (life, thick) = (0.55 + 0.3 * combat.dice(), 0.42 + 0.16 * combat.dice());
                    let at = at + combat.scatter() * 1.6;
                    combat.add(Particle { drag: 1.4, fall: 46.0, ..spark(at, away + carried, life, thick, white) });
                }
                combat.flash(at, hot * 0.2 + 0.6, 7.0e8, 0.28);
            }
            EventKind::Clash { with, at } => {
                let at = vec3(at);
                let (one, other) = (sides.right_hand(event.mech).hot, sides.right_hand(with).hot);
                combat.surge(at, Vec3::ZERO, 34.0, (one + other) * 0.6 + 1.0, 4.0e8);
                for step in 0..90 {
                    let away = combat.scatter().normalize_or(Vec3::Y) * (80.0 + 60.0 * combat.dice());
                    let color = [one, other, white][step % 3] + 0.6;
                    let life = 0.6 + 0.35 * combat.dice();
                    combat.add(Particle { drag: 1.2, fall: 40.0, ..spark(at, away, life, 0.5, color) });
                }
                combat.flash(at, (one + other) * 0.1 + 0.8, 1.4e9, 0.4);
            }
            _ => {}
        }
    }
    *owed = (*owed + time.delta_secs()).min(0.1);
    while *owed >= EVERY {
        *owed -= EVERY;
        for (index, mech) in sim.world.mechs.iter().enumerate().filter(|(_, mech)| mech.alive() && mech.blade.open()) {
            let hot = mech.blade.heat.to_num::<f32>();
            let carried = shown.0[index].velocity;
            // Drops of light fall off a blade that runs hot.
            if let Some(stroke) = edges.0[index].strokes.back()
                && mech.blade.lit()
                && combat.dice().abs() < 0.15 + 0.7 * hot
            {
                let at = stroke.root + stroke.way * stroke.long * combat.dice().abs();
                let away = combat.scatter() * 9.0 + carried * 0.6;
                let color = sides.right_hand(index).hot * 0.7 + 1.2;
                combat.add(Particle { drag: 0.6, fall: 34.0, ..spark(at, away, 0.5, 0.26, color) });
            }
            // One that got too hot has to breathe out before the armor can close.
            if mech.blade.stance == Stance::Stowing && hot > 0.6 {
                for (_, body) in bodies.iter().filter(|(drawn, _)| drawn.mech == index) {
                    for (at, way) in body.gills() {
                        let velocity = way * 20.0 + combat.scatter() * 5.0 + carried * 0.4;
                        combat.puff(at, velocity, 0.6, (0.7, 4.2), Vec3::splat(0.62), 0.26);
                    }
                }
            }
        }
    }
}

/// Draws every blade and what it leaves behind it.
pub(crate) fn draw(edges: &Edges, hot_of: impl Fn(usize) -> Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    for (index, edge) in edges.0.iter().enumerate().filter(|(_, edge)| edge.lit > 0.0) {
        let hot = hot_of(index);
        draw_wake(edge, hot, view, glow);
        if let Some(stroke) = edge.strokes.back() {
            draw_blade(edge, stroke, hot, now, view, glow);
        }
    }
}

/// Two lines of light that leave the prongs and meet at the tip, with fire caught between them.
fn draw_blade(edge: &Edge, stroke: &Stroke, hot: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    const STEPS: usize = 12;
    let Stroke { root, way, edge: cuts, long, hard, .. } = *stroke;
    // It gets restless as it runs hot.
    let restless = 0.05 + 0.3 * (edge.heat - 0.55).max(0.0);
    let flicker = 1.0 + restless * (now * 173.0).sin() + 0.04 * (now * 61.0).sin();
    let white = Vec3::splat(6.0).extend(1.0);
    let at = |share: f32| root + way * long * share;
    // How far apart the two lines are.
    let gap = |share: f32| 0.62 * (1.0 - share * share) + 0.1;
    let line = |half: &dyn Fn(f32) -> f32, off: &dyn Fn(f32) -> f32, color: &dyn Fn(f32) -> Paint| {
        let point = |step: usize| {
            let share = step as f32 / STEPS as f32;
            (at(share) + cuts * off(share), half(share) * flicker, color(share) * edge.lit)
        };
        (0..=STEPS).map(point).collect::<Vec<_>>()
    };
    let round = |share: f32| (1.0 - share.powi(4)).max(0.0);
    let tinted = |bright: f32| move |_: f32| (hot * bright).extend(1.0);
    glow.band(&line(&|share| (3.6 + 1.2 * hard) * (0.35 + 0.65 * round(share)), &|_| 0.0, &tinted(0.2)), 1.0, view);
    glow.band(&line(&|share| 1.5 * round(share) + 0.2, &|_| 0.0, &tinted(0.95)), 1.0, view);
    for side in [-1.0, 1.0] {
        glow.band(&line(&|share| 0.34 * round(share) + 0.1, &|share| side * gap(share), &|_| white), 1.0, view);
        // Fire leaps from one to the other.
        let leaps = |share: f32| gap(share) * (share * 23.0 * side - now * 47.0).sin() * (share * 9.0 + now * 31.0 * side).cos();
        glow.band(&line(&|_| 0.2, &leaps, &|share| (hot * 1.2 + 1.0).extend(1.0) * round(share)), 1.0, view);
    }
    glow.spot(root, 2.6 * flicker * edge.lit, view, hot.extend(1.0));
    glow.spot(root, 1.1 * edge.lit, view, white * 0.7);
    glow.spot(at(1.0), 1.7 * flicker * edge.lit, view, (hot + 0.6).extend(1.0));
}

/// The sheet of light behind a blade that cuts the air, brightest at its outer edge.
fn draw_wake(edge: &Edge, hot: Vec3, view: &Transform, glow: &mut Quads) {
    let strength = |stroke: &Stroke| (1.0 - stroke.age / LINGERS).clamp(0.0, 1.0).powi(2) * stroke.hard * edge.lit;
    let mut rim: Vec<(Vec3, f32, Paint)> = Vec::new();
    let mut last: Option<(Vec3, Vec3, f32)> = None;
    for (from, to) in edge.strokes.iter().zip(edge.strokes.iter().skip(1)) {
        // A quick blade turns a long way between two frames, and what it leaves is round.
        let steps = (from.way.angle_between(to.way) / 0.12).ceil().clamp(1.0, 10.0) as usize;
        let turn = Quat::from_rotation_arc(from.way, to.way);
        for step in 0..=steps {
            let share = step as f32 / steps as f32;
            let way = Quat::IDENTITY.slerp(turn, share) * from.way;
            let (root, long) = (from.root.lerp(to.root, share), from.long + (to.long - from.long) * share);
            let strong = strength(from) + (strength(to) - strength(from)) * share;
            let (inner, outer) = (root + way * long * 0.3, root + way * long * 1.02);
            if let Some((was_in, was_out, was)) = last.filter(|(.., was)| was + strong > 0.01) {
                let paint = |strong: f32| (hot * 0.5).extend(1.0) * strong;
                glow.quad([was_in, was_out, outer, inner], (0.5, 0.5), (paint(was), paint(strong)));
            }
            last = Some((inner, outer, strong));
            rim.push((root + way * long * 0.97, 0.35 + 0.9 * strong, (hot * 0.8 + 0.8).extend(1.0) * strong));
        }
    }
    glow.band(&rim, 1.0, view);
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::{Blade, Loadout, Place, Tuning, World};

    fn mech(blade: Blade) -> Mech {
        let mut world = World::with_loadouts(Place::Colony.arena(), Tuning::default(), &[Loadout::default(); 2]);
        world.mechs[0].blade = blade;
        world.mechs.swap_remove(0)
    }

    fn striking(strike: Strike, windup: u16, left: u16) -> Blade {
        let mut blade = Blade::default();
        (blade.strike, blade.windup, blade.left) = (Some(strike), windup, left);
        blade
    }

    #[test]
    fn the_arm_does_what_the_blade_does() {
        let of = |blade: Blade| swing_of(&mech(blade), 0.2, None, 0.0);
        assert_eq!(of(Blade::default()), Swing::Low);
        let lunge = |windup| striking(Strike::Lunge, windup, 9);
        assert_eq!(of(lunge(4)), Swing::Raised { lunge: true });
        assert_eq!(of(lunge(0)), Swing::Lunge);
        let done = |left| match of(striking(Strike::Sweep, 0, left)) {
            Swing::Sweep(done) => done,
            other => panic!("{other:?}"),
        };
        assert!(done(12) < 0.05 && (done(6) - 0.5).abs() < 0.05 && done(0) == 1.0);
        let after = |ago| swing_of(&mech(Blade::default()), 0.2, Some((Strike::Lunge, ago)), 0.0);
        assert_eq!([after(0.0), after(0.2), after(0.9)], [Swing::Through(0.0), Swing::Through(1.0), Swing::Low]);
    }

    #[test]
    fn a_blade_costs_few_triangles() {
        let stroke = |turn: f32| Stroke {
            root: Vec3::ZERO,
            way: Quat::from_rotation_y(turn) * Vec3::NEG_Z,
            edge: Vec3::Y,
            long: 20.0,
            hard: 1.0,
            age: 0.02,
        };
        let strokes = (0..12).map(|step| stroke(step as f32 * 0.35)).collect();
        let edges = Edges(vec![Edge { lit: 1.0, drawn_out: SWEEP, heat: 1.0, strokes }]);
        let mut glow = Quads::default();
        let view = Transform::from_xyz(0.0, 30.0, 60.0).looking_at(Vec3::ZERO, Vec3::Y);
        draw(&edges, |_| Vec3::ONE, 1.0, &view, &mut glow);
        let quads = glow.len();
        assert!((60..260).contains(&quads), "{quads} quads");
    }
}
