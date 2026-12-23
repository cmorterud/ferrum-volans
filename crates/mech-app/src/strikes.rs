//! Tells the detailed look what the fight did: which shots left which gun, and what each one struck.
//!
//! The simulation says where a shot ended. It checks simple shapes, a cylinder for a mech and boxes
//! for buildings, so from there this carries on to the plate that is really in the way. Nothing here
//! reaches back into the simulation.

use crate::Draw;
use crate::art::{self, Drawn};
use crate::camera::ChaseCamera;
use crate::combat::side;
use crate::look::art_shows;
use crate::sim::{Happened, PLAYER, Shown, Sim, step, vec3};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use mech_art::{
    fx::{self, Fx},
    impacts::{self, Impact, Impacts, Shot, Surface, Weapon},
    loose::{self, Loose},
    mech::Mech as Body,
    scars::{Mark, Scar, Scars},
};
use mech_sim::{EventKind, Place, Slot, TICKS_PER_SECOND};

/// Which way everything in flight is going. An event for a shot that ended comes after the shot is
/// gone, so this is kept from the tick before.
#[derive(Resource, Default)]
struct Flights {
    ways: HashMap<u32, Vec3>,
    /// Where beams have burnt since the last frame.
    burns: Vec<Burn>,
    /// The last place each mech's beam left a mark, and the way out of the surface there.
    trench: HashMap<usize, (Vec3, Vec3)>,
    last_tick: u32,
    place: Place,
    restarted: bool,
}

/// One tick of a beam.
struct Burn {
    owner: usize,
    at: Vec3,
    way: Vec3,
    lands: bool,
    tick: u32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Flights>().add_systems(FixedUpdate, follow.after(step)).add_systems(
        Update,
        (strike, (loose::tumble, impacts::carry_on))
            .chain()
            .in_set(Draw::Effects)
            .after(art::flames)
            .before(fx::draw)
            .run_if(art_shows),
    );
}

fn follow(sim: Res<Sim>, mut flights: ResMut<Flights>) {
    let world = &sim.world;
    if world.tick < flights.last_tick || world.arena.place != flights.place {
        flights.ways.clear();
        flights.burns.clear();
        flights.trench.clear();
        flights.restarted = true;
    }
    (flights.last_tick, flights.place) = (world.tick, world.arena.place);
    // One that ended this tick stays until the next frame has shown what it did.
    if flights.ways.len() > 4_000 {
        flights.ways.clear();
    }
    let burns = world.beams.iter().map(|beam| Burn {
        owner: usize::from(beam.owner),
        at: vec3(beam.to),
        way: (vec3(beam.to) - vec3(beam.from)).normalize_or(Vec3::NEG_Z),
        lands: beam.lands,
        tick: world.tick,
    });
    // While the plain look is on nobody takes them.
    if flights.burns.len() > 600 {
        flights.burns.clear();
    }
    flights.burns.extend(burns);
    for event in &world.events {
        match event.kind {
            EventKind::Launched { id, direction, .. } => {
                flights.ways.insert(id, vec3(direction));
            }
            EventKind::Hit { id, weapon: mech_sim::Weapon::Beam, by, .. } => {
                if let Some(way) = flights.burns.iter().rev().find(|burn| burn.owner == by).map(|burn| burn.way) {
                    flights.ways.insert(id, way);
                }
            }
            _ => {}
        }
    }
    for shot in &world.projectiles {
        flights.ways.insert(shot.id, vec3(shot.velocity).normalize_or(Vec3::NEG_Z));
    }
}

/// How the art names what the simulation fires.
fn weapon(of: mech_sim::Weapon, owner: usize) -> Weapon {
    match of {
        mech_sim::Weapon::Cannon => Weapon::Beam,
        mech_sim::Weapon::Missile => Weapon::Missile,
        mech_sim::Weapon::Plasma => Weapon::Plasma { warm: owner != PLAYER },
        mech_sim::Weapon::Rotary => Weapon::Rotary,
        mech_sim::Weapon::Shell => Weapon::Shell,
        mech_sim::Weapon::Beam => Weapon::Ray,
    }
}

fn mark(weapon: Weapon) -> Mark {
    match weapon {
        Weapon::Rotary => Mark::Bullet,
        Weapon::Shell => Mark::Shell,
        Weapon::Beam | Weapon::Ray => Mark::Beam,
        Weapon::Missile => Mark::Blast,
        Weapon::Plasma { warm: false } => Mark::PlasmaCool,
        Weapon::Plasma { warm: true } => Mark::PlasmaWarm,
    }
}

fn tint(weapon: Weapon, owner: usize) -> Vec3 {
    match weapon {
        Weapon::Plasma { .. } => side(owner).plasma,
        _ => side(owner).hot,
    }
}

/// The simulation's numbers are exact to less than this.
const NEAR: f32 = 0.15;

fn inside(at: Vec3, min: Vec3, max: Vec3) -> bool {
    at.cmpge(min - NEAR).all() && at.cmple(max + NEAR).all()
}

/// The surface at a place on the outside of the arena's blocks, or on the ground: which it is, and
/// the way out of it. Nothing if the place is in the open air.
fn surface_at(at: Vec3, way: Vec3, solids: &[(Vec3, Vec3)]) -> Option<(Surface, Vec3)> {
    if at.y < NEAR {
        return Some((Surface::Deck, Vec3::Y));
    }
    let (min, max) = solids.iter().find(|(min, max)| inside(at, *min, *max))?;
    let sides = [Vec3::X, Vec3::Y, Vec3::Z]
        .into_iter()
        .flat_map(|axis| [(axis, (*max - at).dot(axis).abs()), (-axis, (at - *min).dot(axis).abs())]);
    // At an edge it came in through the side that faced it.
    let far = |(out, off): &(Vec3, f32)| off + if out.dot(way) > 0.0 { 4.0 } else { 0.0 };
    let (out, _) = sides.min_by(|a, b| far(a).total_cmp(&far(b)))?;
    Some((Surface::Plating, out))
}

/// Where a shot was when it touched a mech's cylinder, from where the mech stands now. The mech
/// moved during that tick, and the shot met it part of the way through.
fn from_feet(at: Vec3, now: Vec3, velocity: Vec3) -> Vec3 {
    let reach = mech_sim::mech::RADIUS.to_num::<f32>();
    let off = |share: f32| at - (now - velocity * (1.0 - share) / TICKS_PER_SECOND as f32);
    let miss = |share: &f32| (off(*share).xz().length() - reach - 1.0).abs();
    let shares = [0.0, 0.25, 0.5, 0.75, 1.0];
    off(shares.into_iter().min_by(|a, b| miss(a).total_cmp(&miss(b))).unwrap_or(1.0))
}

/// Where a beam that now burns here has left marks since the last one, so close together that they run
/// into one. None, if it has hardly moved.
fn along_the_trench(last: Option<(Vec3, Vec3)>, at: Vec3, out: Vec3) -> Vec<Vec3> {
    /// Metres from one to the next.
    const APART: f32 = 3.2;
    /// Most in one tick. A beam that skims the ground goes too far in one to fill it all.
    const MOST: f32 = 4.0;
    match last {
        Some((from, same)) if same.dot(out) > 0.99 && (at - from).dot(out).abs() < 0.5 && from.distance(at) < 120.0 => {
            let steps = (from.distance(at) / APART).floor().min(MOST) as u32;
            (1..=steps).map(|step| from.lerp(at, step as f32 / steps as f32)).collect()
        }
        _ => vec![at],
    }
}

fn corners(solid: &mech_sim::Solid) -> (Vec3, Vec3) {
    (vec3(solid.min), vec3(solid.max))
}

fn strike(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    mut happened: MessageReader<Happened>,
    mut flights: ResMut<Flights>,
    mut fx: ResMut<Fx>,
    mut impacts: ResMut<Impacts>,
    mut loose: ResMut<Loose>,
    mut scars: ResMut<Scars>,
    bodies: Query<(Entity, &Drawn, &Body)>,
    all: Query<&Body>,
    camera: Single<&Transform, With<ChaseCamera>>,
    mut pieces: Query<&mut Visibility, With<loose::Piece>>,
) {
    impacts.eye = camera.translation;
    let again = std::mem::take(&mut flights.restarted);
    if again || loose.solids().is_empty() {
        loose.set_solids(sim.world.solids().map(corners));
    }
    if again {
        scars.clear();
        impacts.clear();
        loose::clear(&mut loose, &mut pieces);
        bodies.iter().for_each(|(_, _, body)| body.heal(&mut scars));
    }
    let born = time.elapsed_secs_wrapped();
    let way_of = |id: u32| flights.ways.get(&id).copied().unwrap_or(Vec3::NEG_Y);
    // Different for every shot, and the same in every run.
    let seed = |id: u32| (id.wrapping_mul(2_654_435_761) >> 8) as f32 / 16_777_216.0;
    // What has just come apart was still there for the shot that did it.
    let mut broken: Vec<(Vec3, Vec3)> = Vec::new();
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::Launched { weapon: fired, mount, at, direction, .. } => {
                let Some((_, _, body)) = bodies.iter().find(|(_, drawn, _)| drawn.mech == event.mech) else { continue };
                let weapon = weapon(fired, event.mech);
                let carried = shown.0[event.mech].velocity;
                // From the drawn gun. Missiles leave the rack one by one, from where the simulation says.
                let from = vec3(at) - vec3(sim.world.mechs[event.mech].position) + shown.0[event.mech].position;
                let hand = [Slot::RightHand, Slot::LeftHand].into_iter().find(|hand| hand.mount() == usize::from(mount));
                let (at, port) = hand.map_or((from, None), |hand| {
                    let (muzzle, port) = body.gun(hand == Slot::LeftHand);
                    (muzzle, Some(port))
                });
                let breech = port.filter(|_| matches!(weapon, Weapon::Rotary | Weapon::Shell));
                let floor = art::floor_under(&sim, at);
                let shot = Shot { weapon, at, way: vec3(direction), carried, breech, floor, tint: tint(weapon, event.mech) };
                impacts.fire(&mut fx, &mut loose, &shot);
            }
            EventKind::BeamFired => {
                let Some((_, _, body)) = bodies.iter().find(|(_, drawn, _)| drawn.mech == event.mech) else { continue };
                let (at, _) = body.gun(false);
                let way = sim.world.mechs[event.mech].beam.map_or(body.turn * Vec3::NEG_Z, vec3);
                let (carried, floor) = (shown.0[event.mech].velocity, art::floor_under(&sim, at));
                let (weapon, tint) = (Weapon::Ray, tint(Weapon::Ray, event.mech));
                impacts.fire(&mut fx, &mut loose, &Shot { weapon, at, way, carried, breech: None, floor, tint });
            }
            EventKind::Hit { id, weapon: fired, at, by, .. } => {
                let Some((entity, _, body)) = bodies.iter().find(|(_, drawn, _)| drawn.mech == event.mech) else { continue };
                let weapon = weapon(fired, by);
                let (mech, shown) = (&sim.world.mechs[event.mech], &shown.0[event.mech]);
                let way = way_of(id);
                let near = shown.position + from_feet(vec3(at), vec3(mech.position), vec3(mech.velocity));
                // Straight on to whatever is there, or else to the middle of the body.
                let middle = body.at + Vec3::Y * (near.y - shown.position.y).clamp(4.0, 13.0);
                let from = near - way * 6.0;
                let aimed = (middle - from).normalize_or(way);
                let touch = body.first_touch(from, way, 26.0).or_else(|| body.first_touch(from, aimed, 40.0));
                let (part, at, out) = match touch {
                    Some((part, touch)) => (Some((entity, part)), touch.at, touch.out),
                    None => (None, near, -way),
                };
                let tint = tint(weapon, by);
                let impact = Impact { weapon, surface: Surface::Armor, at, out, way, carried: shown.velocity, part, tint };
                impacts.strike(&mut fx, &mut loose, &all, &impact);
                if part.is_some() && mech.alive() {
                    let mark = mark(weapon);
                    let reach = mark.reach(true) * (0.85 + 0.3 * seed(id));
                    body.wound(&mut scars, Scar { at, out, way, reach, mark, seed: seed(id), born });
                }
            }
            EventKind::Burst { id, weapon: fired, at } => {
                let (weapon, at, way) = (weapon(fired, event.mech), vec3(at), way_of(id));
                let (surface, out) = surface_at(at, way, loose.solids()).unwrap_or((Surface::Air, -way));
                let tint = tint(weapon, event.mech);
                let impact = Impact { weapon, surface, at, out, way, carried: Vec3::ZERO, part: None, tint };
                impacts.strike(&mut fx, &mut loose, &all, &impact);
                if surface != Surface::Air && !broken.iter().any(|(min, max)| inside(at, *min, *max)) {
                    let mark = mark(weapon);
                    let reach = mark.reach(false) * (0.85 + 0.3 * seed(id));
                    scars.add(Scar { at, out, way, reach, mark, seed: seed(id), born });
                }
            }
            EventKind::PropBroken { prop, .. } => {
                let (min, max) = corners(&sim.world.arena.props()[prop].solid);
                scars.clear_box(min - NEAR, max + NEAR);
                broken.push((min, max));
            }
            EventKind::Destroyed { .. } | EventKind::Respawned => {
                // What comes back is a new machine.
                for (entity, _, body) in bodies.iter().filter(|(_, drawn, _)| drawn.mech == event.mech) {
                    body.heal(&mut scars);
                    impacts.forget(entity);
                }
            }
            _ => {}
        }
    }
    if !broken.is_empty() {
        loose.set_solids(sim.world.solids().map(corners));
    }
    let Flights { burns, trench, .. } = &mut *flights;
    for Burn { owner, at, way, lands, tick } in burns.drain(..) {
        let found = if lands { surface_at(at, way, loose.solids()) } else { None };
        let Some((surface, out)) = found else {
            trench.remove(&owner);
            continue;
        };
        let weapon = Weapon::Ray;
        if tick % u32::from(mech_sim::BITE) == 0 {
            let tint = tint(weapon, owner);
            let impact = Impact { weapon, surface, at, out, way, carried: Vec3::ZERO, part: None, tint };
            impacts.strike(&mut fx, &mut loose, &all, &impact);
        }
        let mark = mark(weapon);
        for at in along_the_trench(trench.get(&owner).copied(), at, out) {
            let seed = seed((at.x * 8.0) as i32 as u32 ^ ((at.z * 8.0) as i32 as u32).rotate_left(16));
            let reach = mark.reach(false) * (1.05 + 0.25 * seed);
            scars.add(Scar { at, out, way, reach, mark, seed, born });
            trench.insert(owner, (at, out));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shot_marks_the_side_it_struck() {
        let solids = [(Vec3::new(-10.0, 0.0, -10.0), Vec3::new(10.0, 30.0, 10.0))];
        let at = |x, y, z, way: Vec3| surface_at(Vec3::new(x, y, z), way.normalize(), &solids);
        assert_eq!(at(10.02, 12.0, 3.0, Vec3::NEG_X), Some((Surface::Plating, Vec3::X)));
        assert_eq!(at(2.0, 12.0, -10.0, Vec3::Z), Some((Surface::Plating, Vec3::NEG_Z)));
        assert_eq!(at(2.0, 30.05, 1.0, Vec3::NEG_Y), Some((Surface::Plating, Vec3::Y)));
        assert_eq!(at(40.0, 0.0, 1.0, Vec3::NEG_Y), Some((Surface::Deck, Vec3::Y)));
        assert_eq!(at(40.0, 9.0, 1.0, Vec3::NEG_Y), None);
        // On the edge between two sides, the one that faced the shot.
        assert_eq!(at(10.0, 12.0, 10.0, Vec3::new(-1.0, 0.0, 0.2)), Some((Surface::Plating, Vec3::X)));
        assert_eq!(at(10.0, 12.0, 10.0, Vec3::new(0.2, 0.0, -1.0)), Some((Surface::Plating, Vec3::Z)));
    }

    #[test]
    fn a_beam_that_moves_leaves_one_long_mark() {
        let (from, up) = (Vec3::ZERO, Vec3::Y);
        assert_eq!(along_the_trench(None, from, up), [from]);
        assert!(along_the_trench(Some((from, up)), Vec3::X * 2.0, up).is_empty(), "it has hardly moved");
        let marks = along_the_trench(Some((from, up)), Vec3::X * 10.0, up);
        assert!(marks.len() == 3 && marks[2] == Vec3::X * 10.0, "{marks:?}");
        assert!(along_the_trench(Some((from, up)), Vec3::X * 100.0, up).len() <= 4);
        // Onto the side of a building it starts again.
        assert_eq!(along_the_trench(Some((from, up)), Vec3::X * 10.0, Vec3::Z), [Vec3::X * 10.0]);
    }

    #[test]
    fn a_hit_on_a_fast_mech_stays_on_its_outside() {
        // It crossed 5 m in the tick, and was struck half way.
        let velocity = Vec3::X * 300.0;
        let now = Vec3::new(100.0, 0.0, 0.0);
        let at = Vec3::new(97.5, 9.0, 5.0);
        assert!((from_feet(at, now, velocity) - Vec3::new(0.0, 9.0, 5.0)).length() < 0.01);
    }
}
