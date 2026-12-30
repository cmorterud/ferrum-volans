//! What a blade cuts of the scenery: masts, containers and low walls come apart along the way that the blade really went.
//! The lower part stands there with its edge glowing, and the rest slides off it.
//!
//! What is cut, the simulation says. To it the thing is gone, so whoever walks into what still stands there knocks it over.

use crate::Draw;
use crate::art::Root;
use crate::combat::{Combat, Particle, spark};
use crate::dust::Dust;
use crate::firebrand::Edges;
use crate::look::{Look, Style, art_shows};
use crate::props::Standing;
use crate::props_art::is_ice;
use crate::sim::{Happened, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::fx::{Dice, Fx};
use mech_art::limbs::Torn;
use mech_art::severed::{self, Bench, Chunk, Drawn, Inside, Paint, Piece, Severing};
use mech_art::shadows::Caster;
use mech_art::slice::Plane;
use mech_art::surfaces::{ColonyMaterial, FrostMaterial};
use mech_sim::{EventKind, PropKind, Stuff};

/// Seconds for which the blade is followed, and that it all holds together after that.
const FOLLOWS: f32 = 0.07;
const HOLDS: f32 = 0.09;
/// So many things at once. Whatever else is cut then breaks to pieces, which costs less.
const MOST: usize = 10;
/// Where there is gravity nothing is cut higher over the feet of whoever does it than this.
const HIGH: f32 = 17.0;

/// The props of the last events that are cut here, and not by `props.rs`.
#[derive(Resource, Default)]
pub struct Hewn {
    props: Vec<usize>,
    /// Where something heavy has just landed, and how loud that is, for `sound.rs`.
    pub landed: Vec<(Vec3, f32)>,
}

impl Hewn {
    pub fn has(&self, prop: usize) -> bool {
        self.props.contains(&prop)
    }
}

/// Ties what is being cut to who did it.
#[derive(Component)]
pub struct Hewing {
    by: usize,
    prop: usize,
    min: Vec3,
    max: Vec3,
    /// For what is held at one end and sticks out: the way it does.
    sticks: Option<Vec3>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Hewn>().add_systems(Update, (clear, aim, knock_over, land).chain().in_set(Draw::Hud).run_if(art_shows));
}

type Model<'a> =
    (&'a Mesh3d, &'a GlobalTransform, Option<&'a MeshMaterial3d<ColonyMaterial>>, Option<&'a MeshMaterial3d<FrostMaterial>>);

/// Takes over what a blade has cut, before `props.rs` lets it go to pieces.
pub fn hew(
    mut commands: Commands,
    mut happened: MessageReader<Happened>,
    mut hewn: ResMut<Hewn>,
    mut bench: Bench,
    root: Res<Root>,
    sim: Res<Sim>,
    look: Res<Look>,
    standing: Query<(Entity, &Standing)>,
    children: Query<&Children>,
    models: Query<Model, Without<Standing>>,
    shadows: Query<&Mesh3d, With<Caster>>,
    busy: Query<(), (With<Severing>, With<Hewing>)>,
) {
    hewn.props.clear();
    let mut room = MOST.saturating_sub(busy.iter().len());
    for Happened(event) in happened.read() {
        let EventKind::PropBroken { prop, cut: true, .. } = event.kind else { continue };
        if room == 0 || look.shown != Style::Art {
            continue;
        }
        let Some((own, _)) = standing.iter().find(|(_, standing)| standing.0 == prop) else { continue };
        let mut place = None;
        let mut drawn = Vec::new();
        for part in children.iter_descendants(own) {
            let Ok((mesh, at, colony, frost)) = models.get(part) else { continue };
            let paint = match (colony, frost) {
                (Some(paint), _) => Paint::Colony(paint.0.clone()),
                (_, Some(paint)) => Paint::Frost(paint.0.clone()),
                _ => continue,
            };
            place.get_or_insert(at.compute_transform());
            drawn.push(Drawn { mesh: mesh.0.clone(), paint, solid: true, tag: 0 });
        }
        let Some(place) = place else { continue };
        let what = sim.world.arena.props()[prop];
        let (min, max) = (vec3(what.solid.min), vec3(what.solid.max));
        // The model stands on the middle of its foot, turned by a quarter or not at all.
        let size = (place.rotation.inverse() * (max - min)).abs();
        let half = Vec3::new(size.x / 2.0, 0.0, size.z / 2.0);
        // The simple shape that has cast its shadow until now. The model itself would need a step that the graphics card has never
        // prepared.
        let shadow = children.iter_descendants(own).find_map(|part| shadows.get(part).ok()).map(|mesh| mesh.0.clone());
        let bounds = (-half, half + Vec3::Y * size.y);
        let piece = Piece { place, parent: None, joint: place.translation, drawn, shadow, bounds, soft: false };
        let (owner, mut severing) = severed::begin(&mut commands, &mut bench, root.0, vec![piece], Vec3::ZERO);
        severing.inside = match what.kind {
            kind if is_ice(&sim, kind) => Inside::Ice,
            PropKind::Barrier => Inside::Rubble,
            _ => Inside::Machine,
        };
        let sticks = sticks_out(&sim, what.kind, min, max);
        // A beam that lies on something at both ends comes down whole.
        let lies = what.kind == PropKind::Spar && size.y < size.xz().max_element();
        severing.rooted = !sim.in_space() && (sticks.is_some() || !lies);
        // What is tall goes over like a tree.
        severing.topples = if sim.in_space() { 0.0 } else { ((size.y - 12.0) / 28.0).clamp(0.0, 1.0) * 0.5 };
        commands.entity(owner).insert((severing, Hewing { by: event.mech, prop, min, max, sticks }));
        hewn.props.push(prop);
        debug!("a blade cut a {:?} at tick {}", what.kind, sim.world.tick);
        room -= 1;
    }
}

/// Nothing is left of it once a restart puts the thing itself back, or once a rocket lifts off and leaves it behind.
fn clear(
    mut commands: Commands,
    sim: Res<Sim>,
    cuts: Query<(Entity, &Hewing)>,
    chunks: Query<(Entity, &Chunk)>,
    mut last: Local<u32>,
) {
    let lifts = sim.world.rocket().and_then(|launch| launch.lifted).is_some_and(|tick| *last <= tick);
    *last = sim.world.tick;
    for (owner, hewing) in &cuts {
        if lifts || !sim.world.props.get(hewing.prop).is_some_and(|prop| prop.broken) {
            chunks.iter().filter(|(_, chunk)| chunk.of == owner).for_each(|(chunk, _)| commands.entity(chunk).despawn());
            commands.entity(owner).despawn();
        }
    }
}

/// The way that a long thing sticks out of what holds it at only one end.
fn sticks_out(sim: &Sim, kind: PropKind, min: Vec3, max: Vec3) -> Option<Vec3> {
    let size = max - min;
    let way = if size.x > size.z { Vec3::X } else { Vec3::Z };
    if kind != PropKind::Spar || size.y > size.dot(way) {
        return None;
    }
    let middle = (min + max) / 2.0;
    let held = |out: Vec3| {
        let end = middle + out * (size.dot(way) / 2.0 + 0.5);
        sim.world.arena.solids.iter().any(|solid| end.cmpge(vec3(solid.min)).all() && end.cmple(vec3(solid.max)).all())
    };
    match (held(way), held(-way)) {
        (true, false) => Some(-way),
        (false, true) => Some(way),
        _ => None,
    }
}

/// The way out of a cut, turned until it goes across something this long, and up or away along it.
fn across(out: Vec3, long: Vec3) -> Vec3 {
    const STEEP: f32 = 0.77;
    let out = if out.dot(long) < 0.0 { -out } else { out };
    if out.dot(long) >= STEEP {
        return out;
    }
    let aside = (out - long * out.dot(long)).normalize_or(long.any_orthonormal_vector());
    aside * f32::sqrt(1.0 - STEEP * STEEP) + long * STEEP
}

/// Follows the blade for a moment, and cuts along the way it went.
fn aim(
    mut severing: Query<(&mut Severing, &Hewing)>,
    sim: Res<Sim>,
    edges: Res<Edges>,
    shown: Res<Shown>,
    mut combat: ResMut<Combat>,
) {
    for (mut severing, &Hewing { by, min, max, sticks, .. }) in &mut severing {
        if severing.is_cut() || severing.age() < FOLLOWS {
            continue;
        }
        let from = shown.0.get(by).copied().unwrap_or_default().position;
        let middle = (min + max) / 2.0;
        let on = (middle - from).with_y(0.0).normalize_or(Vec3::X);
        let (at, out, swing) = edges.swept(by, severing.age() + 0.12).unwrap_or_else(|| {
            let along = on.cross(Vec3::Y);
            (from + Vec3::Y * 9.0, (Vec3::Y + along * 0.4).normalize(), along)
        });
        let out = if out.y < 0.0 { -out } else { out };
        let size = max - min;
        // Never lengthwise through a mast or a beam.
        let long = [Vec3::Y, Vec3::X, Vec3::Z].into_iter().find(|way| size.dot(*way) > 2.0 * (size - size * *way).max_element());
        let out = long.map_or(out, |way| across(out, sticks.unwrap_or(way)));
        let lies = long.is_some_and(|way| way.y == 0.0);
        // In space nothing stands on anything, and the blade gets to all that is cut.
        let highest = if sim.in_space() { f32::MAX } else { HIGH };
        let (low, high) = (min.y + (size.y * 0.2).min(6.0), (max.y - size.y * 0.15).min(from.y + highest));
        let plane = if low > high {
            // It stood on what was cut, and comes down whole.
            Plane::new(min - Vec3::Y, Vec3::Y)
        } else {
            // It always goes through, at a height that the blade gets to.
            let through = middle.with_y((from.y + 9.0).clamp(low, high));
            let through = if lies {
                let edge = size * 0.15;
                (from + Vec3::Y * 9.0).clamp(min + edge, max - edge)
            } else {
                through
            };
            let up = if lies { 0.0 } else { (high - through.y).min(through.y - low) * out.y };
            let reach = up + (out.x.abs() * size.x + out.z.abs() * size.z) * 0.3;
            Plane::new(through + out * out.dot(at - through).clamp(-reach, reach), out)
        };
        severing.along(plane, swing, HOLDS);
        if low > high {
            continue;
        }
        let along = out.cross(on).normalize_or(Vec3::X);
        let wide = size.xz().max_element() / 2.0;
        for step in 0..16 {
            let place = plane.at + (along * combat.dice() + on * combat.dice()) * wide;
            let away = swing * (30.0 + 45.0 * combat.dice().abs()) + combat.scatter() * 16.0;
            let color = if step % 3 == 0 { Vec3::new(6.0, 5.0, 3.6) } else { Vec3::new(5.0, 1.9, 0.5) };
            let life = 0.45 + 0.3 * combat.dice();
            combat.add(Particle { drag: 1.6, fall: 40.0, ..spark(place, away, life, 0.28, color) });
        }
    }
}

/// It is heard and seen when a large part comes down.
fn land(
    time: Res<Time>,
    sim: Res<Sim>,
    cuts: Query<(), With<Hewing>>,
    mut chunks: Query<(&mut Chunk, Has<Torn>)>,
    mut last: Local<f32>,
    mut dust: Local<Option<Dust>>,
    mut fx: ResMut<Fx>,
    mut hewn: ResMut<Hewn>,
) {
    let dust = dust.get_or_insert_with(|| Dust { tint: Vec3::ZERO, dice: Dice(67) });
    dust.tint = if sim.world.arena.ground == Stuff::Ice { Vec3::new(0.62, 0.7, 0.78) } else { Vec3::new(0.46, 0.45, 0.44) };
    for (mut chunk, is_arm) in &mut chunks {
        let Some((at, speed)) = chunk.bypass_change_detection().struck.take() else { continue };
        // Many at once are one crash.
        if !is_arm && cuts.get(chunk.of).is_err() || time.elapsed_secs() - *last < 0.12 {
            continue;
        }
        *last = time.elapsed_secs();
        let hard = (speed / 40.0).min(1.0);
        hewn.landed.push((at, 0.35 + 0.65 * hard));
        for _ in 0..(2.0 + 7.0 * hard) as u32 {
            let away = dust.dice.ball() * Vec3::new(1.0, 0.2, 1.0) * (14.0 + 26.0 * hard);
            dust.puff(
                &mut fx,
                at + away * 0.1 + Vec3::Y,
                away + Vec3::Y * 3.0,
                Vec2::new(3.0, 11.0) * (0.6 + hard * 0.6),
                1.7,
                1.8,
            );
        }
    }
}

/// Nothing holds up a mech that goes through what is left standing.
fn knock_over(shown: Res<Shown>, sim: Res<Sim>, cuts: Query<(), With<Hewing>>, mut chunks: Query<(&mut Chunk, &Transform)>) {
    for (mut chunk, at) in &mut chunks {
        if cuts.get(chunk.of).is_err() || chunk.age < 0.25 {
            continue;
        }
        for (unit, mech) in shown.0.iter().enumerate().take(sim.world.first_fixture()) {
            let speed = mech.velocity.with_y(0.0);
            let high = if sim.world.is_mech(unit) { [3.0, 9.0, 15.0] } else { [2.0, 5.0, 8.0] };
            // It is pushed ahead of whoever comes, and never faster than they are.
            let slower = chunk.velocity.dot(speed.normalize_or_zero()) < speed.length() * 0.6;
            if speed.length() < 6.0 || !slower || !high.iter().any(|y| chunk.is_near(at, mech.position + Vec3::Y * y, 4.5)) {
                continue;
            }
            let mut dice = Dice((chunk.age * 7919.0) as u32 | 1);
            let aside = (at.translation - mech.position).with_y(0.0).normalize_or(Vec3::X);
            let push = speed * 0.7 + aside * speed.length() * 0.35 + Vec3::Y * (4.0 + speed.length() * 0.08);
            let spin = Vec3::Y.cross(push) * 0.02 + dice.ball() * 0.6;
            chunk.throw(push.clamp_length_max(90.0), spin.clamp_length_max(3.0));
        }
    }
}
