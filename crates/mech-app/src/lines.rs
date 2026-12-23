//! What goes with a harpoon and a false light: the line between a gun and its spear, what flies about where that goes
//! in and comes out, and the light of a lamp that hangs in the air. The spear and the lamp themselves are pieces of
//! the mech, which art.rs sends there.

use crate::Draw;
use crate::art::{self, Drawn};
use crate::combat::{self, Combat, Particle, Quads, Sides, spark};
use crate::look::{Look, Style};
use crate::sim::{Happened, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::mech::Mech as Body;
use mech_sim::{EventKind, Slot, TICKS_PER_SECOND, Weapon};

/// Seconds that a line takes to fall down once it holds nothing any more.
const FALLS: f32 = 0.4;
/// Pieces that a line is drawn in.
const STEPS: usize = 18;
/// Seconds before the end at which a lamp begins to swell.
const SWELLS: f32 = 0.9;

/// Every line that is out, and those that are falling.
#[derive(Resource, Default)]
pub struct Lines {
    out: Vec<Line>,
    falling: Vec<Line>,
}

#[derive(Clone, Debug)]
struct Line {
    owner: usize,
    from: Vec3,
    to: Vec3,
    /// 0 for one that is pulled at with all there is, 1 for one that only trails behind.
    slack: f32,
    /// Seconds that it has been falling.
    age: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Lines>()
        .add_systems(Update, (gather, react, shine).chain().in_set(Draw::Effects).before(combat::draw).after(art::flames));
}

/// Follows every line from the gun it comes out of to the end of the spear.
fn gather(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    look: Res<Look>,
    bodies: Query<(&Drawn, &Body)>,
    mut lines: ResMut<Lines>,
) {
    let seconds = time.delta_secs();
    let before = std::mem::take(&mut lines.out);
    for (index, mech) in sim.world.mechs.iter().enumerate().filter(|(_, mech)| mech.alive()) {
        if mech.loadout.weapon(Slot::RightHand) != Weapon::Harpoon {
            continue;
        }
        let own = |shot: &&mech_sim::Projectile| shot.weapon == Weapon::Harpoon && usize::from(shot.owner) == index;
        let flying = sim.world.projectiles.iter().find(own).map(|shot| vec3(shot.position));
        let Some(end) = mech.line.map(|line| vec3(line.at)).or(flying) else { continue };
        let body = bodies.iter().find(|(drawn, _)| drawn.mech == index && look.shown == Style::Art).map(|(_, body)| body);
        let plain = vec3(mech.muzzle(Slot::RightHand)) - vec3(mech.position) + shown.0[index].position;
        let from = body.map_or(plain, |body| body.gun(false).0);
        let to = body.and_then(Body::spear_tail).unwrap_or(end);
        // It is pulled straight in no time.
        let was = before.iter().find(|line| line.owner == index).map_or(1.0, |line| line.slack);
        let slack = if mech.line.is_some() { was * (-14.0 * seconds).exp() } else { 1.0 };
        lines.out.push(Line { owner: index, from, to, slack, age: 0.0 });
    }
    // What isn't there any more falls down.
    for line in before {
        if !lines.out.iter().any(|new| new.owner == line.owner) {
            lines.falling.push(line);
        }
    }
    lines.falling.iter_mut().for_each(|line| line.age += seconds);
    lines.falling.retain(|line| line.age < FALLS);
}

/// Sparks where a spear goes in and comes out, and a lamp that bursts.
fn react(mut happened: MessageReader<Happened>, sim: Res<Sim>, sides: Sides, shown: Res<Shown>, mut combat: ResMut<Combat>) {
    for Happened(event) in happened.read() {
        let toward = |at: Vec3| (shown.0[event.mech].position + Vec3::Y * 10.0 - at).normalize_or(Vec3::Y);
        let (at, count, hard) = match event.kind {
            EventKind::Hooked { at, foe } => (vec3(at), if foe { 26 } else { 16 }, 55.0),
            EventKind::LineGone { at, torn: true } => (vec3(at), 46, 95.0),
            EventKind::LineGone { at, torn: false } => (vec3(at), 14, 40.0),
            EventKind::LampSent { at } => {
                let hot = sides.of(event.mech, Slot::Shoulders.mount()).hot;
                combat.flash(vec3(at), hot * 0.2 + 0.2, 1.6e8, 0.25);
                continue;
            }
            EventKind::LampBurst { at } => {
                let (at, hot) = (vec3(at), sides.of(event.mech, Slot::Shoulders.mount()).hot);
                let reach = sim.world.rig(event.mech).weapons[Slot::Shoulders.mount()].lure_blast.to_num::<f32>();
                combat.explode(at, 3.0, hot);
                combat.surge(at, Vec3::ZERO, reach, hot, 7.0e8);
                combat.flash(at, hot * 0.25 + 0.6, 1.2e9, 0.35);
                // The glass.
                for _ in 0..40 {
                    let away = combat.scatter().normalize_or(Vec3::Y) * (50.0 + 45.0 * combat.dice());
                    combat.add(Particle { drag: 1.2, fall: 45.0, ..spark(at, away, 0.8, 0.4, hot * 0.6 + 1.5) });
                }
                continue;
            }
            _ => continue,
        };
        // Back along the line.
        let way = toward(at);
        combat.flash(at, Vec3::new(1.0, 0.7, 0.4), if count > 30 { 3.0e8 } else { 1.0e8 }, 0.16);
        if count > 30 {
            combat.explode(at, 1.3, Vec3::new(3.0, 1.7, 0.7));
        }
        for _ in 0..count {
            let velocity = way * hard * (0.7 + 0.4 * combat.dice()) + combat.scatter() * hard * 0.6;
            let color = Vec3::new(4.2, 2.4, 0.9);
            combat.add(Particle { drag: 1.4, fall: 50.0, ..spark(at, velocity, 0.55, 0.36, color) });
        }
    }
}

/// The light of every lamp on what is round it.
fn shine(sim: Res<Sim>, sides: Sides, mut combat: ResMut<Combat>) {
    for index in 0..sim.world.mechs.len() {
        let Some(lamp) = sim.world.lamp_of(index) else { continue };
        let hot = sides.of(index, Slot::Shoulders.mount()).hot;
        let flicker = 0.9 + 0.1 * combat.dice();
        combat.flash(vec3(lamp.position), hot * 0.2 + 0.15, 2.4e8 * flicker, 0.05);
    }
}

pub(crate) fn draw(
    lines: &Lines,
    hot_of: impl Fn(usize) -> Vec3,
    now: f32,
    view: &Transform,
    glow: &mut Quads,
    smoke: &mut Quads,
) {
    for line in lines.out.iter().chain(&lines.falling) {
        let left = 1.0 - line.age / FALLS;
        let (gap, long) = (line.to - line.from, line.from.distance(line.to));
        let across = gap.cross(Vec3::Y).normalize_or(Vec3::X);
        // Loose, it sags and snakes, and more so as it falls.
        let slack = line.slack.max(line.age * 5.0);
        let point = |share: f32| {
            let held = (share * std::f32::consts::PI).sin();
            let snakes = (share * 15.0 - now * 38.0).sin() * 0.018 * long.min(120.0) * slack.min(1.6);
            let trembles = (share * 60.0 + now * 210.0).sin() * 0.12 * (1.0 - slack).max(0.0);
            line.from + gap * share + (across * (snakes + trembles) - Vec3::Y * 0.05 * long * slack) * held
        };
        let shares = || (0..=STEPS).map(|step| step as f32 / STEPS as f32);
        let hemp: Vec<_> = shares().map(|share| (point(share), 0.26, Vec4::new(0.62, 0.56, 0.42, left))).collect();
        smoke.band(&hemp, 0.6, view);
        // Light runs back along it to whoever reels it in.
        let hot = hot_of(line.owner);
        let runs = |share: f32| 0.35 + 1.5 * (1.0 - line.slack) * (0.5 + 0.5 * (share * 30.0 + now * 42.0).sin()).powi(4);
        let light: Vec<_> = shares().map(|share| (point(share), 0.42, (hot * runs(share) * left).extend(1.0))).collect();
        glow.band(&light, 0.6, view);
    }
}

/// A lamp in the air: a halo, and two beams that go round like those of a lighthouse. `age` and `left` are seconds.
pub(crate) fn draw_lamp(at: Vec3, (age, left): (f32, f32), hot: Vec3, view: &Transform, glow: &mut Quads) {
    /// How far the beams go, in metres, and how fast they turn.
    const LONG: f32 = 62.0;
    const TURNS: f32 = 2.6;
    let up = (age / 0.35).clamp(0.0, 1.0);
    // It gives itself away a moment before it bursts.
    let end = (1.0 - left / SWELLS).clamp(0.0, 1.0);
    let beats = 1.0 + end * (0.5 + 0.9 * (left * 34.0).sin());
    let strong = up * beats * (0.94 + 0.06 * (age * 23.0).sin());
    glow.spot(at, 17.0 * strong, view, (hot * 0.4).extend(1.0));
    glow.spot(at, 7.0 * strong, view, (hot * 0.9).extend(1.0));
    glow.spot(at, 2.6 * strong, view, Vec4::splat(5.0) * up);
    for side in [0.0, std::f32::consts::PI] {
        let (sin, cos) = (age * TURNS + side).sin_cos();
        let way = Vec3::new(cos, -0.1, sin);
        // Brightest when it goes over whoever looks.
        let eye = (view.translation - at).normalize_or(Vec3::Z);
        let toward = way.normalize().dot(eye).max(0.0).powi(8);
        let color = (hot * (0.3 + 0.9 * toward) * up).extend(1.0);
        let faint = color * 0.0;
        glow.stripe(at + way * 1.5, at + way * LONG, (1.3, 8.5), (0.5, 0.5), view, (color, faint));
    }
}

/// Seconds that this lamp has burnt, and that it still has.
pub(crate) fn burns(sim: &Sim, lamp: &mech_sim::Drone, behind: f32) -> (f32, f32) {
    let whole = sim.world.rig(lamp.owner.into()).weapons[Slot::Shoulders.mount()].lure_burn.to_num::<f32>();
    let age = (f32::from(lamp.age) / TICKS_PER_SECOND as f32 - behind).max(0.0);
    (age, (whole - age).max(0.0))
}
