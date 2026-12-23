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
use crate::props_art::is_ice;
use crate::sim::{Happened, Shown, Sim, Team, step, vec3};
use crate::wrecks;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use mech_art::{
    fx::{self, Dice, Fx},
    ice::Face,
    impacts::{self, Impact, Impacts, Shot, Surface, Weapon},
    loose::{self, Loose, Thing},
    mech::Mech as Body,
    scars::{Mark, Scar, Scars},
};
use mech_sim::{EventKind, Place, Slot, Stuff, TICKS_PER_SECOND};

/// Which way everything in flight is going. An event for a shot that ended comes after the shot is
/// gone, so this is kept from the tick before.
#[derive(Resource)]
struct Flights {
    ways: HashMap<u32, Vec3>,
    last_tick: u32,
    place: Place,
    restarted: bool,
    dice: Dice,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Flights { ways: default(), last_tick: 0, place: default(), restarted: false, dice: Dice(5) })
        .add_systems(FixedUpdate, follow.after(step))
        .add_systems(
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
        flights.restarted = true;
    }
    (flights.last_tick, flights.place) = (world.tick, world.arena.place);
    // One that ended this tick stays until the next frame has shown what it did.
    if flights.ways.len() > 4_000 {
        flights.ways.clear();
    }
    for event in &world.events {
        if let EventKind::Launched { id, direction, .. } = event.kind {
            flights.ways.insert(id, vec3(direction));
        }
    }
    for shot in &world.projectiles {
        flights.ways.insert(shot.id, vec3(shot.velocity).normalize_or(Vec3::NEG_Z));
    }
}

/// How the art names what the simulation fires.
fn weapon(of: mech_sim::Weapon, team: Team) -> Weapon {
    match of {
        mech_sim::Weapon::Cannon => Weapon::Beam,
        mech_sim::Weapon::Missile => Weapon::Missile,
        mech_sim::Weapon::Plasma => Weapon::Plasma { warm: team == Team::Foe },
        mech_sim::Weapon::Rotary => Weapon::Rotary,
        mech_sim::Weapon::Shell => Weapon::Shell,
    }
}

fn mark(weapon: Weapon) -> Mark {
    match weapon {
        Weapon::Rotary => Mark::Bullet,
        Weapon::Shell => Mark::Shell,
        Weapon::Beam => Mark::Beam,
        Weapon::Missile => Mark::Blast,
        Weapon::Plasma { warm: false } => Mark::PlasmaCool,
        Weapon::Plasma { warm: true } => Mark::PlasmaWarm,
    }
}

fn tint(weapon: Weapon, team: Team) -> Vec3 {
    match weapon {
        Weapon::Plasma { .. } => side(team).plasma,
        _ => side(team).hot,
    }
}

/// The simulation's numbers are exact to less than this.
const NEAR: f32 = 0.15;

fn inside(at: Vec3, min: Vec3, max: Vec3) -> bool {
    at.cmpge(min - NEAR).all() && at.cmple(max + NEAR).all()
}

/// The surface at a place on the outside of the arena's blocks, or on the ground: which it is, and
/// the way out of it. Nothing if the place is in the open air. `stuff` says what a block is made of,
/// or the ground if it is given none.
fn surface_at(
    at: Vec3,
    way: Vec3,
    solids: &[(Vec3, Vec3)],
    floor: f32,
    stuff: impl Fn(Option<&(Vec3, Vec3)>) -> Stuff,
) -> Option<(Surface, Vec3)> {
    let made = |of, metal| match stuff(of) {
        Stuff::Ice => Surface::Ice,
        Stuff::Water => Surface::Water,
        Stuff::Metal => metal,
    };
    if at.y.abs() < NEAR || at.y < floor + NEAR {
        return Some((made(None, Surface::Deck), Vec3::Y));
    }
    let solid = solids.iter().find(|(min, max)| inside(at, *min, *max))?;
    let (out, _) = side_of(at, way, solid.0, solid.1, NEAR)?;
    Some((made(Some(solid), Surface::Plating), out))
}

/// The way out of the side of a block that a place is on, and how far off that side it is. Nothing if it is
/// more than `off` outside the block.
pub fn side_of(at: Vec3, way: Vec3, min: Vec3, max: Vec3, off: f32) -> Option<(Vec3, f32)> {
    if at.cmplt(min - off).any() || at.cmpgt(max + off).any() {
        return None;
    }
    let sides = [Vec3::X, Vec3::Y, Vec3::Z]
        .into_iter()
        .flat_map(|axis| [(axis, (max - at).dot(axis).abs()), (-axis, (at - min).dot(axis).abs())]);
    // At an edge it came in through the side that faced it.
    let far = |(out, off): &(Vec3, f32)| off + if out.dot(way) > 0.0 { 4.0 } else { 0.0 };
    sides.min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// What a block is made of, or the ground.
fn stuff(sim: &Sim, block: Option<&(Vec3, Vec3)>) -> Stuff {
    let arena = &sim.world.arena;
    let Some(block) = block else { return arena.ground };
    if let Some(index) = arena.solids.iter().position(|solid| corners(solid) == *block) {
        return arena.stuff(index);
    }
    let prop = arena.props().iter().find(|prop| corners(&prop.solid) == *block);
    if prop.is_some_and(|prop| is_ice(sim, prop.kind)) { Stuff::Ice } else { Stuff::Metal }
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
    faces: Query<(&Face, &GlobalTransform, &InheritedVisibility)>,
) {
    impacts.eye = camera.translation;
    let again = std::mem::take(&mut flights.restarted);
    if again || loose.solids().is_empty() {
        (loose.floor, fx.floor) = (sim.world.arena.floor.to_num(), sim.world.arena.floor.to_num());
        loose.set_solids(sim.world.solids().map(corners));
        (loose.weightless, fx.weightless) = (sim.in_space(), sim.in_space());
    }
    if again {
        scars.clear();
        impacts.clear();
        loose::clear(&mut loose, &mut pieces);
        bodies.iter().for_each(|(_, _, body)| body.heal(&mut scars));
    }
    let born = time.elapsed_secs_wrapped();
    let Flights { ways, dice, .. } = &mut *flights;
    let way_of = |id: u32| ways.get(&id).copied().unwrap_or(Vec3::NEG_Y);
    // Different for every shot, and the same in every run.
    let seed = |id: u32| (id.wrapping_mul(2_654_435_761) >> 8) as f32 / 16_777_216.0;
    // What has just come apart was still there for the shot that did it.
    let mut broken: Vec<(Vec3, Vec3)> = Vec::new();
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::Launched { weapon: fired, mount, at, direction, .. } => {
                let body = bodies.iter().find(|(_, drawn, _)| drawn.mech == event.mech && sim.world.is_mech(event.mech));
                let team = sim.team(event.mech);
                let weapon = weapon(fired, team);
                let carried = shown.0[event.mech].velocity;
                // From the drawn gun. A light mech is drawn as the simulation has it, and missiles leave the rack one by one, from where the simulation says.
                let from = vec3(at) - vec3(sim.world.unit(event.mech).position) + shown.0[event.mech].position;
                let hand = [Slot::RightHand, Slot::LeftHand].into_iter().find(|hand| hand.mount() == usize::from(mount));
                let (at, port) = body.zip(hand).map_or((from, None), |((_, _, body), hand)| {
                    let (muzzle, port) = body.gun(hand == Slot::LeftHand);
                    (muzzle, Some(port))
                });
                let breech = port.filter(|_| matches!(weapon, Weapon::Rotary | Weapon::Shell));
                let floor = art::floor_under(&sim, at);
                let icy = sim.world.arena.ground == Stuff::Ice;
                let tint = tint(weapon, team);
                let shot = Shot { weapon, at, way: vec3(direction), carried, breech, floor, icy, tint };
                impacts.fire(&mut fx, &mut loose, &shot);
            }
            EventKind::Hit { id, weapon: fired, at, by, .. } if !sim.world.is_mech(event.mech) => {
                // Too plain to keep marks, and it won't be there for long.
                let (weapon, way, shown) = (weapon(fired, sim.team(by)), way_of(id), &shown.0[event.mech]);
                let at = vec3(at) - vec3(sim.world.unit(event.mech).position) + shown.position;
                let tint = tint(weapon, sim.team(by));
                let (surface, carried) = (Surface::Armor, shown.velocity);
                let impact = Impact { weapon, surface, at, out: -way, way, carried, part: None, tint };
                impacts.strike(&mut fx, &mut loose, &all, &impact);
            }
            EventKind::Destroyed { .. } if !sim.world.is_mech(event.mech) => {
                let (now, shown) = (fx.now, &shown.0[event.mech]);
                let at = shown.position + Vec3::Y * 6.0;

                fx.explosion(at, 9.0, dice);
                for _ in 0..7 {
                    let away = (dice.ball() + Vec3::Y * 0.5) * dice.range(12.0, 34.0);
                    loose.throw(
                        Thing::Shard,
                        at + dice.ball() * 2.5,
                        away + shown.velocity * 0.5,
                        dice.range(0.6, 1.5),
                        true,
                        now,
                    );
                }
            }
            EventKind::Hit { id, weapon: fired, at, by, .. } => {
                let Some((entity, _, body)) = bodies.iter().find(|(_, drawn, _)| drawn.mech == event.mech) else { continue };
                let team = sim.team(by);
                let weapon = weapon(fired, team);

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
                let tint = tint(weapon, team);
                let impact = Impact { weapon, surface: Surface::Armor, at, out, way, carried: shown.velocity, part, tint };
                impacts.strike(&mut fx, &mut loose, &all, &impact);
                if part.is_some() && mech.alive() {
                    let mark = mark(weapon);
                    let reach = mark.reach(true) * (0.85 + 0.3 * seed(id));
                    body.wound(&mut scars, Scar { at, out, way, reach, mark, seed: seed(id), born });
                }
            }
            EventKind::Burst { id, weapon: fired, at } => {
                let team = sim.team(event.mech);
                let (weapon, mut at, way) = (weapon(fired, team), vec3(at), way_of(id));
                let made = |block: Option<&(Vec3, Vec3)>| stuff(&sim, block);
                // A wreck that floats at an angle is none of the arena's blocks.
                let wreck = || {
                    let near = wrecks::near(&sim.world.arena, at, 1.0);
                    near.iter().find_map(|wreck| wreck.side_at(at, way, 0.4)).map(|out| (Surface::Plating, out))
                };
                let struck = surface_at(at, way, loose.solids(), loose.floor, made).or_else(wreck);
                let (surface, mut out) = struck.unwrap_or((Surface::Air, -way));
                // A block of ice is broken, and lies up to a few meters inside its box.
                let mut there = true;
                if surface == Surface::Ice && at.y >= NEAR {
                    let from = at - way * 4.0;
                    let seen = faces.iter().filter(|(_, _, seen)| seen.get());
                    let touches = seen.filter_map(|(face, stand, _)| face.first_touch(stand, from, way, 22.0));
                    match touches.min_by(|a, b| a.far.total_cmp(&b.far)) {
                        Some(touch) => (at, out) = (touch.at, touch.out),
                        // It went past a broken edge.
                        None => there = false,
                    }
                }
                let tint = tint(weapon, team);
                let impact = Impact { weapon, surface, at, out, way, carried: Vec3::ZERO, part: None, tint };
                impacts.strike(&mut fx, &mut loose, &all, &impact);
                if there
                    && !matches!(surface, Surface::Air | Surface::Water)
                    && !broken.iter().any(|(min, max)| inside(at, *min, *max))
                {
                    let mark = mark(weapon);
                    let reach = mark.reach(false) * (0.85 + 0.3 * seed(id));
                    scars.add(Scar { at, out, way, reach, mark, seed: seed(id), born });
                }
            }
            EventKind::Shocked { .. } => {
                for (_, _, body) in bodies.iter().filter(|(_, drawn, _)| drawn.mech == event.mech) {
                    impacts.shock(&mut fx, body.at, shown.0[event.mech].velocity);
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shot_marks_the_side_it_struck() {
        let solids = [(Vec3::new(-10.0, 0.0, -10.0), Vec3::new(10.0, 30.0, 10.0))];
        let at = |x, y, z, way: Vec3| surface_at(Vec3::new(x, y, z), way.normalize(), &solids, 0.0, |_| Stuff::Metal);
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
    fn ice_answers_as_ice() {
        let solids = [(Vec3::splat(-10.0), Vec3::splat(10.0)), (Vec3::new(20.0, 0.0, 0.0), Vec3::new(40.0, 9.0, 9.0))];
        let made = |block: Option<&(Vec3, Vec3)>| if block == Some(&solids[1]) { Stuff::Metal } else { Stuff::Ice };
        let at = |x, y| surface_at(Vec3::new(x, y, 5.0), Vec3::NEG_Y, &solids, 0.0, made).map(|(surface, _)| surface);
        assert_eq!([at(0.0, 10.0), at(30.0, 9.0), at(60.0, 0.0)], [Surface::Ice, Surface::Plating, Surface::Ice].map(Some));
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
