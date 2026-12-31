//! Tells the detailed look what the fight did: which shots left which gun, and what each one struck.
//!
//! The simulation says where a shot ended. It checks simple shapes, a cylinder for a mech and boxes
//! for buildings, so from there this carries on to the plate that is really in the way. Nothing here
//! reaches back into the simulation.

use crate::Draw;
use crate::art::{self, Drawn};
use crate::beacon;
use crate::camera::ChaseCamera;
use crate::combat::{Side, Sides};
use crate::finish::Finish;
use crate::look::art_shows;
use crate::mission;
use crate::plasma;
use crate::props_art::is_ice;
use crate::replay::Leapt;
use crate::sever::Severed;
use crate::shots;
use crate::sim::{Happened, PLAYER, Shown, Sim, step, vec3};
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
use mech_sim::{CHEST, CoreKind, EventKind, Place, Slot, Stroke, Stuff, TICKS_PER_SECOND};

/// Which way everything in flight is going. An event for a shot that ended comes after the shot is
/// gone, so this is kept from the tick before.
#[derive(Resource)]
struct Flights {
    ways: HashMap<u32, Vec3>,
    /// Which of their owner's weapons they came from, and how heavy they are for their kind.
    mounts: HashMap<u32, (usize, f32)>,
    /// How hot the barrel in each hand is, 0 to 1, by whose it is and whether it is the left one.
    barrels: HashMap<(usize, bool), f32>,
    /// Where beams have burnt since the last frame.
    burns: Vec<Burn>,
    /// The last place each mech's beam left a mark, and the way out of the surface there.
    trench: HashMap<(usize, (u8, u8)), (Vec3, Vec3)>,
    /// The way each mech's last slug or lightning went.
    last: HashMap<usize, Vec3>,
    last_tick: u32,
    place: Place,
    restarted: bool,
    /// The ticks of what a rocket has done that it may be on.
    step: Option<[Option<u32>; 3]>,
    dice: Dice,
}

/// The strands of a wide beam from here on are its edges.
const EDGES: u8 = 100;

/// One tick of a beam.
struct Burn {
    owner: usize,
    /// The weapon's mount, and which of its beams.
    strand: (u8, u8),
    /// One of the many of a fan.
    thin: bool,
    at: Vec3,
    way: Vec3,
    lands: bool,
    /// How many times as wide as a common one it is, and leaves its mark.
    wide: f32,
    tick: u32,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Flights {
        ways: default(),
        mounts: default(),
        barrels: default(),
        burns: default(),
        trench: default(),
        last: default(),
        last_tick: 0,
        place: default(),
        restarted: false,
        step: None,
        dice: Dice(5),
    })
    .add_systems(PreUpdate, forget)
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

/// After a jump to another moment nothing that was hit before then says where.
fn forget(mut leapt: MessageReader<Leapt>, mut flights: ResMut<Flights>) {
    if leapt.read().last().is_some() {
        flights.last_tick = u32::MAX;
    }
}

fn follow(sim: Res<Sim>, mut flights: ResMut<Flights>) {
    let world = &sim.world;
    if world.tick < flights.last_tick || world.arena.place != flights.place {
        flights.ways.clear();
        flights.mounts.clear();
        flights.barrels.clear();
        flights.burns.clear();
        flights.trench.clear();
        flights.restarted = true;
    }
    (flights.last_tick, flights.place) = (world.tick, world.arena.place);
    // One that ended this tick stays until the next frame has shown what it did.
    if flights.ways.len() > 4_000 {
        flights.ways.clear();
        flights.mounts.clear();
    }
    let swath = |beam: &mech_sim::Beam| world.swath_of(usize::from(beam.owner), usize::from(beam.mount));
    let burns = world.beams.iter().map(|beam| Burn {
        owner: usize::from(beam.owner),
        at: vec3(beam.to),
        thin: world.mechs[usize::from(beam.owner)].loadout.weapon(Slot::MOUNTS[usize::from(beam.mount)]) == mech_sim::Weapon::Fan,
        strand: (beam.mount, beam.strand),
        way: (vec3(beam.to) - vec3(beam.from)).normalize_or(Vec3::NEG_Z),
        // On a shield it leaves nothing.
        lands: beam.lands && beam.met.is_none(),
        wide: swath(beam).map_or(1.0, |half| (half.to_num::<f32>() / 3.0).clamp(1.0, 3.2)),
        tick: world.tick,
    });
    // What the edges of a wide one graze sparks and glows as well, now and then.
    let grazes = world.beams.iter().filter(|_| world.tick.is_multiple_of(2 * u32::from(mech_sim::BITE)));
    let grazes = grazes.filter_map(|beam| Some((beam, swath(beam)?))).flat_map(|(beam, half)| {
        world.grazed(beam, half).into_iter().enumerate().map(|(edge, at)| Burn {
            owner: usize::from(beam.owner),
            at: vec3(at),
            thin: false,
            strand: (beam.mount, EDGES + edge as u8),
            way: (vec3(beam.to) - vec3(beam.from)).normalize_or(Vec3::NEG_Z),
            lands: true,
            wide: 1.4,
            tick: world.tick,
        })
    });
    // While the plain look is on nobody takes them.
    if flights.burns.len() > 600 {
        flights.burns.clear();
    }
    flights.burns.extend(burns.chain(grazes));
    for event in &world.events {
        match event.kind {
            EventKind::Launched { id, mount, direction, weapon, .. } => {
                let mount = usize::from(mount);
                let might = shots::might(world, event.mech, mount, weapon);
                flights.mounts.insert(id, (mount, might));
                flights.ways.insert(id, vec3(direction));
            }
            EventKind::Pierced { id, from, to } | EventKind::Needled { id, from, to, .. } => {
                let way = (vec3(to) - vec3(from)).normalize_or(Vec3::NEG_Z);
                flights.ways.insert(id, way);
                flights.last.insert(event.mech, way);
            }
            // From where the attacker stands, or its blade would seem to come from above.
            EventKind::Hit { id, weapon: mech_sim::Weapon::Blade, by, .. } => {
                let gap = world.unit(event.mech).middle() - world.unit(by).middle();
                flights.ways.insert(id, vec3(gap).normalize_or(Vec3::NEG_Z));
            }
            EventKind::Stung { to, foe: true } => {
                let way = vec3(to) - vec3(world.mechs[event.mech].middle());
                flights.last.insert(event.mech, way.normalize_or(Vec3::NEG_Z));
            }
            // Told just before the hit.
            EventKind::Arced { from, to, .. } => {
                flights.last.insert(event.mech, (vec3(to) - vec3(from)).normalize_or(Vec3::NEG_Z));
            }
            // So is this.
            EventKind::Hammered { direction, .. } | EventKind::Reaped { direction, .. } => {
                flights.last.insert(event.mech, vec3(direction).normalize_or(Vec3::NEG_Z));
            }
            EventKind::Hit {
                id,
                weapon:
                    mech_sim::Weapon::Rail
                    | mech_sim::Weapon::Rifle
                    | mech_sim::Weapon::Arc
                    | mech_sim::Weapon::Hammer
                    | mech_sim::Weapon::Greatsword
                    | mech_sim::Weapon::Sting,
                by,
                ..
            } => {
                if let Some(way) = flights.last.get(&by).copied() {
                    flights.ways.insert(id, way);
                }
            }
            EventKind::Hit {
                id,
                weapon:
                    mech_sim::Weapon::Beam
                    | mech_sim::Weapon::Coil
                    | mech_sim::Weapon::Twin
                    | mech_sim::Weapon::Fan
                    | mech_sim::Weapon::Swell,
                by,
                ..
            } => {
                let guns = world.mission.iter().flat_map(|mission| &mission.rays).filter(|ray| ray.gun == by);
                let guns = guns.map(|ray| (vec3(ray.to) - vec3(ray.from)).normalize_or(Vec3::NEG_Z));
                let own = flights.burns.iter().rev().filter(|burn| burn.owner == by).map(|burn| burn.way);
                if let Some(way) = own.chain(guns).next() {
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
fn weapon(of: mech_sim::Weapon, colors: &Side) -> Weapon {
    match of {
        mech_sim::Weapon::Cannon | mech_sim::Weapon::Arc | mech_sim::Weapon::Blade | mech_sim::Weapon::Crescent => Weapon::Beam,
        // Nothing ever leaves these.
        mech_sim::Weapon::Bare | mech_sim::Weapon::Guard | mech_sim::Weapon::Brace => Weapon::Beam,
        mech_sim::Weapon::Rifle => Weapon::Beam,
        mech_sim::Weapon::Missile => Weapon::Missile,
        mech_sim::Weapon::Plasma => Weapon::Plasma { warm: colors.plasma.x > colors.plasma.y.max(colors.plasma.z) },
        mech_sim::Weapon::Rotary | mech_sim::Weapon::Downpour => Weapon::Rotary,
        mech_sim::Weapon::Shell => Weapon::Shell,
        mech_sim::Weapon::Beam | mech_sim::Weapon::Coil | mech_sim::Weapon::Twin | mech_sim::Weapon::Swell => Weapon::Ray,
        mech_sim::Weapon::Fan | mech_sim::Weapon::Sting => Weapon::Ray,
        mech_sim::Weapon::Slug => Weapon::Slug,
        // A slug that goes on through throws up as much as a shell.
        mech_sim::Weapon::Rail | mech_sim::Weapon::Ward => Weapon::Shell,
        mech_sim::Weapon::Drone | mech_sim::Weapon::Harpoon | mech_sim::Weapon::Quill => Weapon::Rotary,
        mech_sim::Weapon::Scatter => Weapon::Rotary,
        mech_sim::Weapon::Rocket | mech_sim::Weapon::Bomblet | mech_sim::Weapon::Spear | mech_sim::Weapon::Lure => {
            Weapon::Missile
        }
        mech_sim::Weapon::Mortar | mech_sim::Weapon::Cluster | mech_sim::Weapon::Hammer => Weapon::Shell,
        // Steel on steel: sparks and splinters, and no fire. greatsword.rs adds the rest.
        mech_sim::Weapon::Greatsword => Weapon::Rotary,
    }
}

/// The same for a shot as it leaves its gun.
fn leaves(of: mech_sim::Weapon, colors: &Side) -> Weapon {
    match of {
        // All its slugs go in one great flash.
        mech_sim::Weapon::Scatter | mech_sim::Weapon::Harpoon => Weapon::Shell,
        mech_sim::Weapon::Ward => Weapon::Ray,
        of => weapon(of, colors),
    }
}

/// Whether somebody strikes with it from right there, and it never flies.
pub fn by_hand(of: mech_sim::Weapon) -> bool {
    use mech_sim::Weapon::{Blade, Greatsword, Hammer, Harpoon, Sting};
    matches!(of, Blade | Greatsword | Hammer | Harpoon | Sting)
}

/// No shot blasts or strikes more than this much larger than the usual one: a great plasma bolt has bursts of its own.
const MOST: f32 = 1.7;

/// How heavy a shot is next to the art's usual one of that kind, when it strikes.
fn heavy(of: mech_sim::Weapon) -> f32 {
    match of {
        // It comes down from a mile up.
        mech_sim::Weapon::Mortar => 1.45,
        mech_sim::Weapon::Rail | mech_sim::Weapon::Ward => 1.15,
        // It opens in the air, and what it lets go does the rest.
        mech_sim::Weapon::Cluster => 0.8,
        mech_sim::Weapon::Scatter | mech_sim::Weapon::Harpoon => 1.25,
        mech_sim::Weapon::Drone => 0.65,
        mech_sim::Weapon::Greatsword => MOST,
        _ => 1.0,
    }
}

/// The same as it leaves its gun.
fn blasts(of: mech_sim::Weapon) -> f32 {
    match of {
        mech_sim::Weapon::Cluster => 0.9,
        mech_sim::Weapon::Harpoon => 0.7,
        mech_sim::Weapon::Drone => 0.5,
        _ => 1.0,
    }
}

fn mark(weapon: Weapon) -> Mark {
    match weapon {
        Weapon::Rotary | Weapon::Slug => Mark::Bullet,
        Weapon::Shell => Mark::Shell,
        Weapon::Beam | Weapon::Ray => Mark::Beam,
        Weapon::Missile => Mark::Blast,
        Weapon::Plasma { warm: false } => Mark::PlasmaCool,
        Weapon::Plasma { warm: true } => Mark::PlasmaWarm,
    }
}

fn tint(weapon: Weapon, colors: &Side) -> Vec3 {
    match weapon {
        Weapon::Plasma { .. } => colors.plasma,
        _ => colors.hot,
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

/// What a mech is on that stands or lies here, and how high that is. Nothing over open air, or on something that
/// walks.
pub fn underfoot(sim: &Sim, at: Vec3) -> Option<(Surface, Vec3)> {
    let at = at.with_y(art::floor_under(sim, at));
    let solids: Vec<_> = sim.world.solids().map(corners).collect();
    let (surface, out) = surface_at(at, Vec3::NEG_Y, &solids, sim.world.arena.floor.to_num(), |block| stuff(sim, block))?;
    (out == Vec3::Y).then_some((surface, at))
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
    (sim, sides, severed, finish): (Res<Sim>, Sides, Res<Severed>, Res<Finish>),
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
    // A rocket that lifts off leaves the ground behind, with every mark on it and all that lies there.
    // And what it goes on with has other solids at every step.
    let step = sim.world.rocket().map(|launch| [launch.lifted, launch.staged, launch.floats]);
    let before = std::mem::replace(&mut flights.step, step);
    let other = before != step;
    if other && before.is_some_and(|before| before[0].is_none()) && step.is_some_and(|step| step[0].is_some()) {
        scars.clear();
        impacts.clear();
        loose::clear(&mut loose, &mut pieces);
    }
    if again || other || loose.solids().is_empty() {
        (loose.floor, fx.floor) = (sim.world.arena.floor.to_num(), sim.world.arena.floor.to_num());
        loose.set_solids(sim.world.solids().map(corners));
        (loose.weightless, fx.weightless) = (sim.in_space(), sim.in_space());
    }
    fx.bottomless = sim.in_space() || mission::is_outside(&sim) && !beacon::is_outside(&sim);
    if again {
        scars.clear();
        impacts.clear();
        loose::clear(&mut loose, &mut pieces);
        bodies.iter().for_each(|(_, _, body)| body.heal(&mut scars));
    }
    let born = time.elapsed_secs_wrapped();
    let Flights { ways, mounts, barrels, dice, burns, trench, .. } = &mut *flights;
    // A beam's bites were never launched, and it takes both hands.
    let mount_of = |id: u32| mounts.get(&id).map_or(Slot::RightHand.mount(), |(mount, _)| *mount);
    let colors_of = |unit: usize, id: u32| sides.of(unit, mount_of(id));
    let might_of = |id: u32| mounts.get(&id).map_or(1.0, |(_, might)| might.min(MOST));
    let way_of = |id: u32| ways.get(&id).copied().unwrap_or(Vec3::NEG_Y);
    // Different for every shot, and the same in every run.
    let seed = |id: u32| (id.wrapping_mul(2_654_435_761) >> 8) as f32 / 16_777_216.0;
    // Where something that ended on the arena really lies: on what, the place, the way out of it, and
    // whether anything is there.
    let landing = |mut at: Vec3, way: Vec3, loose: &Loose| {
        let made = |block: Option<&(Vec3, Vec3)>| stuff(&sim, block);
        // A wreck that floats at an angle is none of the arena's blocks.
        let wreck = || {
            let near = wrecks::near(&sim.world.arena, at, 1.0);
            near.iter().find_map(|wreck| wreck.side_at(at, way, 0.4)).map(|out| (Surface::Plating, out))
        };
        let struck = surface_at(at, way, loose.solids(), loose.floor, made).or_else(wreck);
        // One that walks away from under them keeps no marks.
        let walks = || {
            let near = wrecks::walking(&sim.world, at, 1.5);
            near.iter().find_map(|wreck| wreck.side_at(at, way, 0.6)).map(|out| (Surface::Plating, out))
        };
        let walking = if struck.is_none() { walks() } else { None };
        let mut there = struck.is_some_and(|(surface, _)| surface != Surface::Air);
        let (surface, mut out) = struck.or(walking).unwrap_or((Surface::Air, -way));
        // A block of ice is broken, and lies up to a few meters inside its box.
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
        (surface, at, out, there)
    };
    // What has just come apart was still there for the shot that did it.
    let mut broken: Vec<(Vec3, Vec3)> = Vec::new();
    // The mounts that have flashed already, where one shot is many.
    let mut flashed: Vec<(usize, u8)> = Vec::new();
    for Happened(event) in happened.read() {
        match event.kind {
            // Those come out of the sky, or out of another shell, or out of thin air, or from a back.
            EventKind::Launched {
                weapon:
                    mech_sim::Weapon::Mortar
                    | mech_sim::Weapon::Bomblet
                    | mech_sim::Weapon::Spear
                    | mech_sim::Weapon::Crescent
                    | mech_sim::Weapon::Quill
                    | mech_sim::Weapon::Greatsword,
                ..
            } => {}
            EventKind::Launched { weapon: mech_sim::Weapon::Scatter, mount, .. } if flashed.contains(&(event.mech, mount)) => {}
            EventKind::Lobbed { .. } => {
                let Some((_, _, body)) = bodies.iter().find(|(_, drawn, _)| drawn.mech == event.mech) else { continue };
                // From one shoulder and then the other.
                let side = if sim.world.marked.len().is_multiple_of(2) { 1.0 } else { -1.0 };
                let at = body.point("torso", Vec3::new(3.2 * side, 16.5, 0.5));
                let colors = sides.of(event.mech, Slot::Shoulders.mount());
                let icy = sim.world.arena.ground == Stuff::Ice;
                let (carried, floor) = (shown.0[event.mech].velocity, art::floor_under(&sim, at));
                let way = (body.turn * Vec3::new(0.0, 0.9, -0.44)).normalize();
                // A great flash each would hide the target behind them.
                let (weapon, tint) = (Weapon::Missile, tint(Weapon::Missile, &colors));
                impacts.fire(&mut fx, &mut loose, &Shot { weapon, at, way, carried, breech: None, floor, icy, tint, power: 1.0 });
            }
            EventKind::Launched { weapon: fired, mount, at, direction, .. } => {
                flashed.push((event.mech, mount));
                let body = bodies.iter().find(|(_, drawn, _)| drawn.mech == event.mech && sim.world.is_mech(event.mech));
                let colors = sides.of(event.mech, usize::from(mount));
                let weapon = leaves(sim.world.looks_like(event.mech, fired), &colors);
                let carried = shown.0[event.mech].velocity;
                // From the drawn gun. A light mech is drawn as the simulation has it, and missiles leave the rack one by one, from where the simulation says.
                let from = vec3(at) - vec3(sim.world.unit(event.mech).position) + shown.0[event.mech].position;
                let hand = [Slot::RightHand, Slot::LeftHand].into_iter().find(|hand| hand.mount() == usize::from(mount));
                // Even those on a hand's trigger leave a rack.
                let hand = hand.filter(|_| fired != mech_sim::Weapon::Missile);
                let gun = |body: &Body| match hand {
                    Some(hand) => Some(body.gun(hand == Slot::LeftHand)),
                    // One of the two in the chest: the one on this side.
                    None if fired == mech_sim::Weapon::Drone => None,
                    None if usize::from(mount) == CHEST => Some(body.chest_gun((from - body.at).dot(body.turn * Vec3::X) < 0.0)),
                    None => None,
                };
                let gun = body.and_then(|(_, _, body)| gun(body));
                let (at, port) = gun.map_or((from, None), |(muzzle, port)| (muzzle, Some(port)));
                let breech = port.filter(|_| matches!(weapon, Weapon::Rotary | Weapon::Slug | Weapon::Shell));
                let floor = art::floor_under(&sim, at);
                let icy = sim.world.arena.ground == Stuff::Ice;
                let tint = tint(weapon, &colors);
                // In a crowd, what the others fire must not hide what comes for you.
                let crowd = if event.mech != PLAYER && sim.world.battle.is_some() { 0.75 } else { 1.0 };
                let power = blasts(fired) * shots::might(&sim.world, event.mech, usize::from(mount), fired).min(MOST) * crowd;
                let shot = Shot { weapon, at, way: vec3(direction), carried, breech, floor, icy, tint, power };
                if let (Some(hand), Weapon::Rotary | Weapon::Slug | Weapon::Shell) = (hand.filter(|_| body.is_some()), weapon) {
                    let heat = barrels.entry((event.mech, hand == Slot::LeftHand)).or_default();
                    let adds = match weapon {
                        Weapon::Shell => 0.8,
                        Weapon::Slug => 0.16,
                        _ => 0.07,
                    };
                    *heat = (*heat + adds).min(1.0);
                }
                impacts.fire(&mut fx, &mut loose, &shot);
            }
            EventKind::TwinFired { mount } => {
                let Some((_, _, body)) = bodies.iter().find(|(_, drawn, _)| drawn.mech == event.mech) else { continue };
                let (at, _) = body.gun(usize::from(mount) == Slot::LeftHand.mount());
                let way = (vec3(sim.world.points_at(event.mech, mount.into())) - at).normalize_or(Vec3::NEG_Z);
                let icy = sim.world.arena.ground == Stuff::Ice;
                let (carried, floor) = (shown.0[event.mech].velocity, art::floor_under(&sim, at));
                let (weapon, tint) = (Weapon::Ray, tint(Weapon::Ray, &sides.of(event.mech, mount.into())));
                impacts.fire(
                    &mut fx,
                    &mut loose,
                    &Shot { weapon, at, way, carried, breech: None, floor, icy, tint, power: 0.42 },
                );
            }
            EventKind::BeamFired | EventKind::Pierced { .. } | EventKind::Needled { .. } => {
                let Some((_, _, body)) = bodies.iter().find(|(_, drawn, _)| drawn.mech == event.mech) else { continue };
                let (at, _) = body.gun(false);
                // Two that join go off together.
                let at = if sim.world.mechs[event.mech].has_twins() { at.midpoint(body.gun(true).0) } else { at };
                let way = match event.kind {
                    EventKind::Pierced { from, to, .. } | EventKind::Needled { from, to, .. } => {
                        (vec3(to) - vec3(from)).normalize_or(Vec3::NEG_Z)
                    }
                    _ => sim.world.mechs[event.mech].beam.map_or(body.turn * Vec3::NEG_Z, vec3),
                };
                let icy = sim.world.arena.ground == Stuff::Ice;
                let (carried, floor) = (shown.0[event.mech].velocity, art::floor_under(&sim, at));
                let (weapon, tint) = (Weapon::Ray, tint(Weapon::Ray, &sides.right_hand(event.mech)));
                // One for every shot of a rifle mustn't hide what it is after.
                let power = match event.kind {
                    EventKind::Needled { sharp: true, .. } => 0.55,
                    EventKind::Needled { .. } => 0.35,
                    _ => 1.0,
                };
                impacts.fire(&mut fx, &mut loose, &Shot { weapon, at, way, carried, breech: None, floor, icy, tint, power });
            }
            EventKind::DroneDown { at } => {
                let (now, at) = (fx.now, vec3(at));
                fx.explosion(at, 5.0, dice);
                for _ in 0..3 {
                    let away = (dice.ball() + Vec3::Y * 0.3) * dice.range(12.0, 30.0);
                    loose.throw(Thing::Shard, at + dice.ball(), away, dice.range(0.5, 1.0), true, now);
                }
            }
            EventKind::Core { kind: CoreKind::Molt } => {
                let (now, shown) = (fx.now, &shown.0[event.mech]);
                let Some((_, _, body)) = bodies.iter().find(|(_, drawn, _)| drawn.mech == event.mech) else { continue };
                for (at, out) in body.plates() {
                    for _ in 0..3 {
                        let away = (out + dice.ball() * 0.6 + Vec3::Y * 0.25).normalize_or(Vec3::Y) * dice.range(38.0, 85.0);
                        let size = dice.range(1.1, 2.4);
                        loose.throw(Thing::Shard, at + dice.ball(), away + shown.velocity, size, false, now);
                    }
                }
            }
            EventKind::Hit { id, weapon: fired, at, by, .. } if !sim.world.is_mech(event.mech) => {
                // Too plain to keep marks, and it won't be there for long.
                let colors = colors_of(by, id);
                let (weapon, way, shown) = (weapon(sim.world.looks_like(by, fired), &colors), way_of(id), &shown.0[event.mech]);
                let at = vec3(at) - vec3(sim.world.unit(event.mech).position) + shown.position;
                let tint = tint(weapon, &colors);
                let (surface, carried) = (Surface::Armor, shown.velocity);
                let power = heavy(fired) * might_of(id);
                let impact = Impact { weapon, surface, at, out: -way, way, carried, part: None, tint, power };
                impacts.strike(&mut fx, &mut loose, &all, &impact);
                if fired == mech_sim::Weapon::Plasma {
                    plasma::bursts(&mut fx, at, -way, plasma::size(&sim.world, by, mount_of(id)), tint, dice);
                }
            }
            // Light mechs have ways of their own to go down (light/falls.rs).
            EventKind::Destroyed { .. } if !sim.world.is_mech(event.mech) || severed.just_now(event.mech) => {}
            EventKind::Hit { .. } if finish.takes(event.mech) => {}
            // What comes through a shield does so out of sight: all there is to see is on that.
            EventKind::Hit { weapon, at, .. } if !by_hand(weapon) && sim.world.has_a_shield_up(event.mech, at) => {}
            EventKind::Hit { id, weapon: fired, at, by, .. } => {
                let Some((entity, _, body)) = bodies.iter().find(|(_, drawn, _)| drawn.mech == event.mech) else { continue };
                let colors = colors_of(by, id);
                let weapon = weapon(sim.world.looks_like(by, fired), &colors);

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
                let tint = tint(weapon, &colors);
                let power = heavy(fired) * might_of(id);
                let impact = Impact { weapon, surface: Surface::Armor, at, out, way, carried: shown.velocity, part, tint, power };
                impacts.strike(&mut fx, &mut loose, &all, &impact);
                if fired == mech_sim::Weapon::Plasma {
                    plasma::bursts(&mut fx, at, out, plasma::size(&sim.world, by, mount_of(id)), tint, dice);
                }
                if matches!(fired, mech_sim::Weapon::Blade | mech_sim::Weapon::Greatsword) {
                    // One long cut across the whole of it, from the shoulder down.
                    let across = way.cross(Vec3::Y).normalize_or(Vec3::X);
                    let lean = if seed(id) > 0.5 { 0.55 } else { -0.55 };
                    let down = (across + Vec3::Y * lean).normalize();
                    for step in -4..=4 {
                        let from = middle + down * step as f32 * 1.15 - way * 12.0;
                        let Some((_, touch)) = body.first_touch(from, way, 24.0) else { continue };
                        let reach = 1.5 + 0.5 * seed(id.wrapping_add(step as u32));
                        let scar = Scar { at: touch.at, out: touch.out, way, reach, mark: Mark::Beam, seed: seed(id), born };
                        if mech.alive() {
                            body.wound(&mut scars, scar);
                        }
                    }
                } else if part.is_some() && mech.alive() {
                    let mark = mark(weapon);
                    let reach = mark.reach(true) * (0.85 + 0.3 * seed(id));
                    body.wound(&mut scars, Scar { at, out, way, reach, mark, seed: seed(id), born });
                }
            }
            // It bursts on a shield as it would on armor, and leaves no mark.
            EventKind::Fended { id, weapon: fired, by, at, way } => {
                let colors = colors_of(by, id);
                let (weapon, way, shown) = (weapon(sim.world.looks_like(by, fired), &colors), vec3(way), &shown.0[event.mech]);
                let at = vec3(at) - vec3(sim.world.unit(event.mech).position) + shown.position - way * 0.8;
                let (tint, power) = (tint(weapon, &colors), heavy(fired) * might_of(id) * 0.8);
                let (surface, carried) = (Surface::Air, shown.velocity);
                let impact = Impact { weapon, surface, at, out: -way, way, carried, part: None, tint, power };
                impacts.strike(&mut fx, &mut loose, &all, &impact);
                if fired == mech_sim::Weapon::Plasma {
                    plasma::bursts(&mut fx, at, -way, plasma::size(&sim.world, by, mount_of(id)), tint, dice);
                }
            }
            EventKind::Burst { id, weapon: fired, at } => {
                let colors = colors_of(event.mech, id);
                let (weapon, at, way) = (weapon(sim.world.looks_like(event.mech, fired), &colors), vec3(at), way_of(id));
                let (surface, at, out, there) = landing(at, way, &loose);
                if fired == mech_sim::Weapon::Crescent && !there {
                    // It has only faded.
                    continue;
                }
                let tint = tint(weapon, &colors);
                let power = heavy(fired) * might_of(id);
                let impact = Impact { weapon, surface, at, out, way, carried: Vec3::ZERO, part: None, tint, power };
                impacts.strike(&mut fx, &mut loose, &all, &impact);
                if fired == mech_sim::Weapon::Plasma {
                    plasma::bursts(&mut fx, at, out, plasma::size(&sim.world, event.mech, mount_of(id)), tint, dice);
                }
                if there
                    && !matches!(surface, Surface::Air | Surface::Water)
                    && !broken.iter().any(|(min, max)| inside(at, *min, *max))
                {
                    let mark = mark(weapon);
                    let reach = mark.reach(false) * (0.85 + 0.3 * seed(id));
                    scars.add(Scar { at, out, way, reach, mark, seed: seed(id), born });
                }
            }
            EventKind::Hammered { at, direction, reach }
            | EventKind::Reaped { at, direction, reach, stroke: Stroke::Sweep | Stroke::Hook | Stroke::Shear } => {
                let near = |(_, drawn, _): &(_, &art::Drawn, _)| drawn.mech == event.mech;
                let Some((_, _, body)) = bodies.iter().find(near) else { continue };
                let (from, way) = (body.at + vec3(at) - vec3(sim.world.mechs[event.mech].position), vec3(direction));
                let floor = art::floor_under(&sim, from);
                let surface = match sim.world.arena.ground {
                    _ if sim.in_space() => Surface::Air,
                    Stuff::Ice => Surface::Ice,
                    Stuff::Water if floor < 0.5 => Surface::Water,
                    _ => Surface::Deck,
                };
                impacts.clap(&mut fx, from, way, reach.to_num(), floor, surface);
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
            // Its marks would stay behind where it was.
            EventKind::BrokeAway { section } => {
                for solid in sim.world.sections()[section].solids() {
                    let (min, max) = corners(&solid);
                    scars.clear_box(min - NEAR, max + NEAR);
                    broken.push((min, max));
                }
            }
            EventKind::WallBroken { hole: gone, .. } | EventKind::WallFalls { block: gone, .. } => {
                let (min, max) = corners(&gone);
                scars.clear_box(min, max);
                broken.push((min, max));
            }
            EventKind::LandmarkFalls { landmark, .. } => {
                for block in &sim.world.arena.landmarks[landmark].blocks {
                    let (min, max) = corners(block);
                    scars.clear_box(min - NEAR, max + NEAR);
                    broken.push((min, max));
                }
            }
            // What lies there now is new.
            EventKind::LandmarkFell { landmark } => {
                let at = vec3(sim.world.lies(landmark));
                broken.push((at, at));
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
    let seconds = time.delta_secs().min(0.05);
    barrels.retain(|(mech, left), heat| {
        *heat -= seconds * 0.42;
        // One that is gone for the blade smokes no more.
        let has_it = sim.world.mechs.get(*mech).is_none_or(|mech| !mech.blade.open());
        if let Some((_, _, body)) = bodies.iter().find(|(_, drawn, _)| has_it && drawn.mech == *mech && drawn.present) {
            impacts.smolder(&mut fx, body.gun(*left).0, shown.0[*mech].velocity, heat.max(0.0), seconds);
        }
        *heat > 0.0
    });
    if !broken.is_empty() {
        loose.set_solids(sim.world.solids().map(corners));
    }
    for Burn { owner, strand, thin, at, way, lands, wide, tick } in burns.drain(..) {
        let bites = tick % u32::from(mech_sim::BITE) == 0;
        // Eight thin ones leave marks less often than a thick one, and only some of them throw sparks.
        if thin && !bites {
            continue;
        }
        let owner = (owner, strand);
        let (surface, at, out, there) = landing(at, way, &loose);
        if !lands || !there {
            trench.remove(&owner);
            continue;
        }
        let weapon = Weapon::Ray;
        let sparks = !thin || (u32::from(strand.1) + tick / u32::from(mech_sim::BITE)).is_multiple_of(4);
        if bites && sparks {
            let tint = tint(weapon, &sides.of(owner.0, usize::from(owner.1.0)));
            let impact = Impact { weapon, surface, at, out, way, carried: Vec3::ZERO, part: None, tint, power: wide.min(MOST) };
            impacts.strike(&mut fx, &mut loose, &all, &impact);
        }
        if surface == Surface::Water {
            trench.remove(&owner);
            continue;
        }
        let mark = mark(weapon);
        let last = trench.get(&owner).copied().filter(|_| !thin);
        for at in along_the_trench(last, at, out) {
            let seed = seed((at.x * 8.0) as i32 as u32 ^ ((at.z * 8.0) as i32 as u32).rotate_left(16));
            let reach = mark.reach(false) * (1.05 + 0.25 * seed) * if thin { 0.45 } else { wide };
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
