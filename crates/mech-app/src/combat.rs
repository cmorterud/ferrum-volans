//! Everything a fight throws about: bolts, missiles and their smoke, plasma, explosions.
//!
//! Hundreds of these can be on screen at once, so none of them is an entity. Each frame they are
//! all written into two meshes, one that glows and one that smokes, and drawn in two calls.

use crate::Draw;
use crate::art::Drawn;
use crate::barrage::{self, Barrage};
use crate::beacon;
use crate::bulwark;
use crate::camera::ChaseCamera;
use crate::carapace;
use crate::commit::{self, Plan};
use crate::controls::Controls;
use crate::cuts::{self, Cut};
use crate::design::Designs;
use crate::effects::soft_spot;
use crate::finish::Finish;
use crate::firebrand::{self, Edges};
use crate::grab;
use crate::great_cannon;
use crate::greatsword::{self, Wakes};
use crate::heed::Heed;
use crate::joust;
use crate::lesson;
use crate::light;
use crate::lines::{self, Lines};
use crate::long_guns::{self, Needle};
use crate::look::{self, Style};
use crate::maw::{self, Barrel};
use crate::passing::Passing;
use crate::quills;
use crate::rip::{self, Seams};
use crate::river::{self, Flow, River};
use crate::sever::Severed;
use crate::shots::{self, Flying};
use crate::sim::{Happened, PLAYER, Shown, Sim, Team, step, vec3};
use crate::stakes;
use crate::stemmed::{self, Contact, Parts};
use crate::strikes;
use crate::tempest::{self, Tempest};
use crate::topple::{self, Lanes};
use crate::twin;
use crate::view_tuning::ViewTuning;
use crate::{pack, plasma};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::ecs::system::SystemParam;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use mech_art::aim::Burn;
use mech_art::fx::KeepsRoom;
use mech_art::mech::Mech as Body;
use mech_sim::{CoreKind, EventKind, JOINED, Met, PropKind, Slot, TICKS_PER_SECOND, TroopKind, Weapon, World};
use std::collections::VecDeque;
use std::f32::consts::TAU;

/// A colour that may be far brighter than white, and how solid it is.
pub(crate) type Paint = Vec4;

/// What color the beams, the plasma and the smoke of a shot have.
#[derive(Clone, Copy)]
pub struct Side {
    pub hot: Vec3,
    pub plasma: Vec3,
    pub smoke: Vec3,
}

impl Side {
    /// For shots of a color that somebody picked, which is at its brightest.
    fn of_color(color: Vec3) -> Self {
        let pale = |share: f32| color.lerp(Vec3::ONE, share);
        Self { hot: pale(0.05) * 4.8, plasma: pale(0.12) * 3.4, smoke: pale(0.8) * 0.75 }
    }
}

/// The colors of every weapon in the fight.
#[derive(SystemParam)]
pub struct Sides<'w> {
    sim: Res<'w, Sim>,
    designs: Res<'w, Designs>,
}

impl Sides<'_> {
    /// Those of one of a unit's weapons, by [`Slot::mount`], or of what is built into its torso.
    pub fn of(&self, unit: usize, mount: usize) -> Side {
        // Where the ship burns, the rival's blade is as red as no fire is, and no blade that the player could have brought.
        if unit == 1 && self.sim.world.blaze().is_some() {
            return Side::of_color(Vec3::new(1.0, 0.03, 0.035));
        }
        let paint = self.sim.world.is_mech(unit).then(|| self.designs.paint(self.sim.fight().role(unit))).flatten();
        let picked = paint.and_then(|paint| paint.shots(Slot::MOUNTS.get(mount).copied().unwrap_or(Slot::Torso)));
        picked.map_or_else(|| side(self.sim.team(unit)), Side::of_color)
    }

    pub fn right_hand(&self, unit: usize) -> Side {
        self.of(unit, Slot::RightHand.mount())
    }
}

/// The colors of each side, unless a mech has its own: what is yours is blue, what your friends fire is a
/// paler teal, and what is coming for you is red.
pub fn side(team: Team) -> Side {
    match team {
        Team::Own => Side { hot: Vec3::new(0.5, 1.7, 4.6), plasma: Vec3::new(0.25, 3.0, 2.2), smoke: Vec3::new(0.62, 0.7, 0.82) },
        Team::Friend => {
            Side { hot: Vec3::new(0.3, 1.5, 1.9), plasma: Vec3::new(0.2, 1.8, 1.0), smoke: Vec3::new(0.6, 0.7, 0.74) }
        }
        Team::Foe => Side { hot: Vec3::new(5.0, 0.75, 0.3), plasma: Vec3::new(4.2, 0.4, 2.4), smoke: Vec3::new(0.8, 0.66, 0.6) },
    }
}

/// What a flare burns with. The same for both sides: it only means that something homes.
const FLARE: Vec3 = Vec3::new(4.6, 2.5, 1.0);

/// Where one shot has been, and when.
pub(crate) struct Trail {
    pub id: u32,
    pub weapon: Weapon,
    /// Whose it is, and which of their weapons it came from.
    owner: usize,
    mount: usize,
    /// How much larger it is than the usual shot of its kind: see [`shots::might`].
    pub might: f32,
    /// When a missile committed to where it is going.
    committed: Option<f32>,
    pub points: VecDeque<(Vec3, f32)>,
    leaves: Option<Leaves>,
}

/// A shot leaves the drawn gun, which is lowered or raised to aim, and not from where the simulation has it. Over the first stretch it
/// comes round to the way that it really flies.
#[derive(Clone, Copy, Debug)]
struct Leaves {
    from: Vec3,
    /// From there to the end of the drawn barrel.
    aside: Vec3,
    /// How long that stretch is.
    over: f32,
}

impl Leaves {
    /// Where to draw a shot that is at this place.
    fn shown(&self, at: Vec3) -> Vec3 {
        at + self.aside * (1.0 - self.from.distance(at) / self.over).max(0.0)
    }

    /// The same, and which way it seems to fly there.
    fn shown_on(&self, at: Vec3, way: Vec3) -> (Vec3, Vec3) {
        let (now, before) = (self.shown(at), self.shown(at - way * self.from.distance(at).min(12.0)));
        (now, (now - before).normalize_or(way))
    }
}

/// A beam, for as long as it burns and a moment longer.
struct Ray {
    owner: usize,
    slot: Slot,
    /// Which of those side by side, and whether it is one of the thin ones of a fan.
    strand: u8,
    thin: bool,
    /// How wide it is next to a common one.
    size: f32,
    /// Which of the two that are as wide as a house, and half of how wide that is.
    river: Option<(River, f32)>,
    /// Where it ended a tick ago, and where it ends now.
    before: Vec3,
    to: Vec3,
    /// The way that the simulation burns, of length 1.
    way: Vec3,
    lands: bool,
    /// A shield that ends it, or that it goes round.
    met: Option<Met>,
    /// When it started, and when it last burned.
    since: f32,
    seen: f32,
}

impl Ray {
    /// Where it ends in a frame that is this much of a tick behind the last one. Once it has gone out it only fades where it was.
    fn end(&self, now: f32, behind: f32) -> Vec3 {
        if now > self.seen { self.to } else { self.to.lerp(self.before, behind) }
    }
}

/// Where a rail gun's slug went. It is over at once, but the air takes a while to close behind it.
struct Slug {
    from: Vec3,
    to: Vec3,
    /// Where it went in the simulation. What is drawn leaves the drawn barrel for the same place.
    shot: Burn,
    owner: usize,
    born: f32,
}

/// Seconds the flash of a slug lasts, and the torn air behind it.
const SLUG_FLASH: f32 = 0.16;
const SLUG_AIR: f32 = 1.3;

/// One leap of lightning.
struct Bolt {
    from: Vec3,
    to: Vec3,
    lands: bool,
    owner: usize,
    seed: u32,
    born: f32,
}

/// Where a shield swallowed a shot: whose it is, the way there from the middle of its mech, and when.
struct Ripple {
    owner: usize,
    way: Vec3,
    born: f32,
}

/// A shot that a shield has stopped: whose shield, from its feet, which way it went, half as wide as what it was, whose, from which
/// mount, and when.
struct Stop {
    owner: usize,
    at: Vec3,
    way: Vec3,
    half: f32,
    by: usize,
    mount: usize,
    born: f32,
}

/// So many of them at once are enough of a barrage.
const STOPS: usize = 14;

/// A shot that only just missed the player: where it went by, on its way, and when.
struct Whip {
    at: Vec3,
    way: Vec3,
    close: f32,
    born: f32,
}

/// Seconds that shows.
const WHIP: f32 = 0.3;

/// What a mech glows with once its nerve is full.
const DARING: Vec3 = Vec3::new(4.6, 1.3, 3.4);

/// Seconds a ripple runs over a shield.
const RIPPLE: f32 = 0.5;
/// How far from its mech's middle a shield stands.
const DOME: f32 = 12.5;

/// Seconds that lightning shows.
const BOLT: f32 = 0.42;

/// A burning flare: its number, and where it has been and when.
struct Burning {
    id: u32,
    points: VecDeque<(Vec3, f32)>,
}

/// Seconds the smoke of a flare takes to fade.
const FLARE_SMOKE: f32 = 1.5;
/// Seconds before it is burnt out that a flare begins to go dim.
const DIMS: f32 = 0.7;

/// Seconds a beam takes to open to its full width, and to close again.
const OPENS: f32 = 0.09;
const CLOSES: f32 = 0.17;

/// One bit of an explosion.
#[derive(Clone, Copy)]
pub(crate) struct Particle {
    pub at: Vec3,
    pub velocity: Vec3,
    /// How fast it loses speed, and how hard it falls.
    pub drag: f32,
    pub fall: f32,
    pub age: f32,
    pub life: f32,
    /// Its half width at the start and at the end.
    pub from: f32,
    pub to: f32,
    pub color: Vec3,
    pub solid: f32,
    pub kind: Look,
}

/// A spark this thick, for this many seconds.
pub(crate) fn spark(at: Vec3, velocity: Vec3, life: f32, thick: f32, color: Vec3) -> Particle {
    let (drag, fall, solid, kind) = (1.0, 20.0, 1.0, Look::Spark);
    Particle { at, velocity, drag, fall, age: 0.0, life, from: thick, to: 0.06, color, solid, kind }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Look {
    Glow,
    Smoke,
    /// Drawn out along the way it goes.
    Spark,
    /// Facing the camera, open in the middle.
    Ring,
}

/// A light that goes with a blast. Only the newest few are real lights.
#[derive(Clone, Copy)]
struct Flash {
    at: Vec3,
    color: Vec3,
    strength: f32,
    age: f32,
    life: f32,
}

/// More than this and the oldest go early.
const MOST_PARTICLES: usize = 3_500;
const LIGHTS: usize = 6;

#[derive(Resource, Default)]
pub struct Combat {
    trails: Vec<Trail>,
    rays: Vec<Ray>,
    slugs: Vec<Slug>,
    needles: Vec<Needle>,
    bolts: Vec<Bolt>,
    ripples: Vec<Ripple>,
    stops: Vec<Stop>,
    whips: Vec<Whip>,
    flares: Vec<Burning>,
    particles: Vec<Particle>,
    flashes: Vec<Flash>,
    dice: u32,
    last_tick: u32,
    /// Time not yet spent on smoke from damage.
    owed: f32,
}

/// One of the two meshes, by whether it glows.
#[derive(Component)]
pub struct Batch(bool);

#[derive(Component)]
struct FlashLight(usize);

pub fn plugin(app: &mut App) {
    app.init_resource::<Combat>()
        .add_systems(Startup, build)
        .add_systems(FixedUpdate, (record, leave_the_barrel).chain().after(step))
        .add_systems(Update, (react, burn_and_smoke, move_along, stay_on_the_barrel, draw, light).chain().in_set(Draw::Effects));
}

fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let spot = images.add(soft_spot());
    commands.spawn(KeepsRoom(meshes.add(Quads::default().into_mesh())));
    for glows in [true, false] {
        let material = StandardMaterial {
            base_color_texture: Some(spot.clone()),
            unlit: true,
            alpha_mode: if glows { AlphaMode::Add } else { AlphaMode::Blend },
            cull_mode: None,
            ..default()
        };
        commands.spawn((
            Batch(glows),
            Mesh3d(meshes.add(Quads::default().into_mesh())),
            MeshMaterial3d(materials.add(material)),
            Transform::default(),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
    for index in 0..LIGHTS {
        let light = PointLight { intensity: 0.0, range: 220.0, radius: 2.0, ..default() };
        commands.spawn((FlashLight(index), light, Transform::default(), Visibility::Hidden));
    }
}

impl Combat {
    /// -1 to 1.
    pub(crate) fn dice(&mut self) -> f32 {
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.dice >> 8) as f32 / 8_388_608.0 - 1.0
    }

    /// Any direction, and any length up to 1.
    pub(crate) fn scatter(&mut self) -> Vec3 {
        Vec3::new(self.dice(), self.dice(), self.dice()).clamp_length_max(1.0)
    }

    pub(crate) fn add(&mut self, particle: Particle) {
        self.particles.push(particle);
    }

    /// A bit of smoke or steam that grows from one size to the other.
    pub(crate) fn puff(&mut self, at: Vec3, velocity: Vec3, life: f32, (from, to): (f32, f32), color: Vec3, solid: f32) {
        let (drag, fall, kind) = (2.0, 0.0, Look::Smoke);
        self.add(Particle { at, velocity, drag, fall, age: 0.0, life, from, to, color, solid, kind });
    }

    /// A flash, a fireball, sparks, and smoke that hangs about.
    pub fn explode(&mut self, at: Vec3, power: f32, tint: Vec3) {
        let still = |at, life, from, to, color, kind| Particle {
            at,
            velocity: Vec3::ZERO,
            drag: 0.0,
            fall: 0.0,
            age: 0.0,
            life,
            from,
            to,
            color,
            solid: 1.0,
            kind,
        };
        self.add(still(at, 0.1, 9.0 * power, 15.0 * power, Vec3::splat(3.0) + tint * 1.2, Look::Glow));
        self.add(still(at, 0.32, 2.0 * power, 17.0 * power, tint * 0.7 + 0.3, Look::Ring));
        for _ in 0..(9.0 * power.min(3.0)) as u32 {
            let way = self.scatter();
            let hot = 0.6 + 0.4 * self.dice().abs();
            self.add(Particle {
                velocity: way * 42.0 * power.sqrt(),
                drag: 5.0,
                ..still(
                    at + way * 1.5 * power,
                    0.34 + 0.16 * hot,
                    4.6 * power * hot,
                    0.6 * power,
                    Vec3::new(4.0, 1.5, 0.35) * hot,
                    Look::Glow,
                )
            });
        }
        for _ in 0..(12.0 * power.min(3.0)) as u32 {
            let way = self.scatter().normalize_or(Vec3::Y);
            let speed = (70.0 + 45.0 * self.dice()) * power.sqrt();
            let life = 0.45 + 0.25 * self.dice();
            self.add(Particle {
                velocity: way * speed,
                drag: 1.6,
                fall: 50.0,
                ..still(at, life, 0.35, 0.1, Vec3::new(5.0, 2.4, 0.8) + tint * 0.4, Look::Spark)
            });
        }
        // Smoke is what costs most to draw, so a big blast gets darker smoke rather than more of it.
        let thick = power.min(2.2);
        for _ in 0..(5.0 * power.min(1.6)) as u32 {
            let way = self.scatter();
            let (grey, life) = (0.13 + 0.05 * self.dice(), 1.3 + 0.4 * self.dice());
            self.add(Particle {
                velocity: way * 17.0 * power.sqrt() + Vec3::Y * 5.0,
                drag: 2.2,
                solid: 0.55,
                ..still(at + way * 2.0 * power, life, 3.0 * thick, 8.0 * thick, Vec3::splat(grey / thick), Look::Smoke)
            });
        }
        self.flash(at, Vec3::new(1.0, 0.6, 0.3) + tint * 0.15, 6.0e7 * power, 0.28);
    }

    /// Which weapon a shot came from. A beam's bites were never launched.
    fn mount_of(&self, id: u32) -> usize {
        self.trails.iter().find(|trail| trail.id == id).map_or(Slot::RightHand.mount(), |trail| trail.mount)
    }

    /// Light and fire where a shot leaves the barrel.
    fn muzzle(&mut self, at: Vec3, way: Vec3, size: f32, tint: Vec3) {
        let glow = Particle {
            at,
            velocity: way * 30.0,
            drag: 4.0,
            fall: 0.0,
            age: 0.0,
            life: 0.12,
            from: 4.5 * size,
            to: 1.0 * size,
            color: tint + 0.8,
            solid: 1.0,
            kind: Look::Glow,
        };
        self.add(glow);
        for _ in 0..(5.0 * size) as u32 {
            let spread = self.scatter() * 0.35;
            let speed = 90.0 + 50.0 * self.dice();
            self.add(Particle {
                velocity: (way + spread) * speed,
                life: 0.2,
                from: 0.5 * size,
                to: 0.1,
                kind: Look::Spark,
                ..glow
            });
        }
        self.flash(at, tint, 1.6e7 * size, 0.12);
    }

    /// A prop coming apart: dust and sparks, or a fireball if it was full of fuel. `half` is half
    /// its size and `way` the velocity of what broke it.
    pub fn crumble(&mut self, at: Vec3, half: Vec3, way: Vec3, kind: PropKind) {
        if kind == PropKind::Tank {
            let tint = Vec3::new(3.2, 1.5, 0.5);
            self.explode(at, 4.2, tint);
            for _ in 0..4 {
                let away = self.scatter() * 13.0 + Vec3::Y * 5.0;
                let power = 1.6 + 0.6 * self.dice();
                self.explode(at + away, power, tint * 0.8);
            }
            self.flash(at, Vec3::new(1.0, 0.6, 0.3), 6.0e8, 0.7);
            return;
        }
        let carried = way.clamp_length_max(110.0) * 0.45;
        let speck = Particle {
            at,
            velocity: carried,
            drag: 1.8,
            fall: 0.0,
            age: 0.0,
            life: 1.0,
            from: 2.0,
            to: 8.5,
            color: Vec3::splat(0.3),
            solid: 0.55,
            kind: Look::Smoke,
        };
        for _ in 0..(half.element_product() / 60.0).clamp(4.0, 8.0) as u32 {
            let (place, life) = (self.scatter() * half, 0.9 + 0.4 * self.dice());
            let velocity = carried * (0.7 + 0.3 * self.dice()) + self.scatter() * 14.0 + Vec3::Y * 4.0;
            self.add(Particle { at: at + place, velocity, life, ..speck });
        }
        for _ in 0..12 {
            let place = self.scatter() * half;
            let velocity = carried * 1.6 + self.scatter() * 60.0 + Vec3::Y * 14.0;
            let life = 0.4 + 0.2 * self.dice();
            self.add(Particle {
                at: at + place,
                velocity,
                fall: 50.0,
                life,
                from: 0.3,
                to: 0.08,
                color: Vec3::new(5.0, 2.8, 1.0),
                solid: 1.0,
                kind: Look::Spark,
                ..speck
            });
        }
    }

    /// A mech lets go of its core: a ring that races out from it, a flash, and sparks.
    pub fn surge(&mut self, at: Vec3, velocity: Vec3, reach: f32, color: Vec3, light: f32) {
        let speck = Particle {
            at,
            velocity,
            drag: 0.0,
            fall: 0.0,
            age: 0.0,
            life: 0.4,
            from: 4.0,
            to: reach,
            color: color * 0.5,
            solid: 1.0,
            kind: Look::Ring,
        };
        self.add(speck);
        self.add(Particle { to: reach * 0.6, life: 0.55, color: color * 0.3, ..speck });
        self.add(Particle { from: 13.0, to: 5.0, life: 0.25, color: color * 0.8, kind: Look::Glow, ..speck });
        for _ in 0..34 {
            let away = self.scatter().normalize_or(Vec3::Y);
            let (speed, life) = (60.0 + 50.0 * self.dice(), 0.5 + 0.2 * self.dice());
            self.add(Particle {
                at: at + away * 5.0,
                velocity: velocity + away * speed,
                drag: 1.6,
                fall: 20.0,
                life,
                from: 0.4,
                to: 0.08,
                color,
                kind: Look::Spark,
                ..speck
            });
        }
        self.flash(at, color / 5.0, light, 0.35);
    }

    /// Sparks that a shot tears out of the air beside the player. The line it left is drawn from `whips`.
    fn whip(&mut self, at: Vec3, way: Vec3, close: f32, going: Vec3) {
        for _ in 0..(3.0 + 6.0 * close) as u32 {
            let velocity = way * (90.0 + 50.0 * self.dice()) + self.scatter() * 26.0 + going * 0.8;
            let at = at + way * 8.0 * self.dice();
            self.add(Particle {
                at,
                velocity,
                drag: 1.5,
                fall: 0.0,
                age: 0.0,
                life: 0.26,
                from: 0.28,
                to: 0.05,
                color: Vec3::splat(3.0) + DARING * 0.5,
                solid: 1.0,
                kind: Look::Spark,
            });
        }
    }

    /// Nothing that was fired up to now is still on its way.
    pub(crate) fn forget(&mut self) {
        self.trails.clear();
        self.rays.clear();
        self.slugs.clear();
        self.needles.clear();
        self.bolts.clear();
        self.ripples.clear();
        self.stops.clear();
        self.whips.clear();
        self.flares.clear();
    }

    pub fn flash(&mut self, at: Vec3, color: Vec3, strength: f32, life: f32) {
        self.flashes.insert(0, Flash { at, color, strength, age: 0.0, life });
        self.flashes.truncate(LIGHTS);
    }
}

/// The line of something that was shot all at once.
fn shot_from(from: Vec3, to: Vec3) -> Burn {
    Burn { way: (to - from).normalize_or(Vec3::NEG_Z), to: Some(to) }
}

/// Where every shot is at the end of each tick, so that a trail is the same at any frame rate.
pub(crate) fn record(sim: Res<Sim>, mut combat: ResMut<Combat>) {
    note(&sim.world, &mut combat);
}

/// The same for a tick that nobody sees, on the way to another moment of a fight that is watched again.
pub(crate) fn note(world: &World, combat: &mut Combat) {
    if world.tick < combat.last_tick {
        // Started again: the old shots' numbers will be used by new ones.
        combat.forget();
    }
    combat.last_tick = world.tick;
    let now = seconds(world.tick);
    for event in &world.events {
        if let EventKind::Launched { id, weapon, mount, at, .. } = event.kind {
            let points = VecDeque::from([(vec3(at), now - 1.0 / TICKS_PER_SECOND as f32)]);
            let might = shots::might(world, event.mech, usize::from(mount), weapon);
            combat.trails.push(Trail {
                id,
                weapon: world.looks_like(event.mech, weapon),
                owner: event.mech,
                mount: usize::from(mount),
                might,
                committed: None,
                points,
                leaves: None,
            });
        }
        match event.kind {
            EventKind::Pierced { from, to, .. } => {
                let (from, to) = (vec3(from), vec3(to));
                combat.slugs.push(Slug { from, to, shot: shot_from(from, to), owner: event.mech, born: now });
            }
            EventKind::Needled { from, to, sharp, .. } => {
                let (from, to) = (vec3(from), vec3(to));
                combat.needles.push(Needle { from, to, shot: shot_from(from, to), owner: event.mech, born: now, sharp });
            }
            EventKind::Arced { from, to, lands } => {
                let seed = world.tick.wrapping_mul(31).wrapping_add(combat.bolts.len() as u32 * 7);
                let (from, to, owner) = (vec3(from), vec3(to), event.mech);
                combat.bolts.push(Bolt { from, to, lands, owner, seed, born: now });
            }
            // Only the player's own, which are the ones to feel.
            EventKind::NearMiss { at, way, close } if event.mech == PLAYER => {
                combat.whips.push(Whip { at: vec3(at), way: vec3(way), close: close.to_num(), born: now });
            }
            EventKind::Fended { id, weapon, by, at, way } => {
                let trail = combat.trails.iter().find(|trail| trail.id == id && trail.owner == by);
                let (mount, might) = trail.map_or((Slot::RightHand.mount(), 1.0), |trail| (trail.mount, trail.might));
                let half = match weapon {
                    Weapon::Plasma => plasma::size(world, by, mount) * 1.6,
                    Weapon::Crescent => 3.0,
                    Weapon::Rail | Weapon::Rifle | Weapon::Shell | Weapon::Mortar | Weapon::Arc => 1.7,
                    Weapon::Slug => 2.2,
                    Weapon::Scatter | Weapon::Rotary | Weapon::Drone | Weapon::Quill | Weapon::Downpour => 0.6,
                    _ => 1.4,
                } * might.min(2.0);
                let at = vec3(at) - vec3(world.unit(event.mech).position);
                combat.stops.push(Stop { owner: event.mech, at, way: vec3(way), half, by, mount, born: now });
                let most = combat.stops.len().saturating_sub(STOPS);
                combat.stops.drain(..most);
            }
            EventKind::Swallowed { at, .. } | EventKind::Stopped { at, .. } => {
                let way = (vec3(at) - vec3(world.unit(event.mech).middle())).normalize_or(Vec3::NEG_Z);
                combat.ripples.push(Ripple { owner: event.mech, way, born: now });
            }
            _ => {}
        }
        // Up to where it ended, which is never where a tick left it.
        if let EventKind::Hit { id, at, .. }
        | EventKind::Burst { id, at, .. }
        | EventKind::Swallowed { id, at }
        | EventKind::ShotParried { id, at, .. }
        | EventKind::Stopped { id, at } = event.kind
            && let Some(trail) = combat.trails.iter_mut().find(|trail| trail.id == id)
        {
            trail.points.push_back((vec3(at), now));
        }
    }
    for beam in &world.beams {
        let (owner, to) = (usize::from(beam.owner), vec3(beam.to));
        let way = (to - vec3(beam.from)).normalize_or(Vec3::NEG_Z);
        let (slot, strand) = (Slot::MOUNTS[usize::from(beam.mount)], beam.strand);
        let same = |ray: &Ray| (ray.owner, ray.slot, ray.strand) == (owner, slot, strand);
        if let Some(ray) = combat.rays.iter_mut().find(|ray| same(ray) && now - ray.seen < CLOSES / 2.0) {
            // From one wall to the next it jumps, and from a shield to what is behind that.
            let same = ray.met.map(|met| met.ends) == beam.met.map(|met| met.ends);
            ray.before = if same && ray.to.distance(to) < 40.0 { ray.to } else { to };
            (ray.to, ray.way, ray.lands, ray.met, ray.seen) = (to, way, beam.lands, beam.met, now);
        } else {
            let thin = world.mechs[owner].loadout.weapon(slot) == Weapon::Fan;
            let size = match world.mechs[owner].loadout.weapon(slot) {
                Weapon::Coil => 2.1,
                Weapon::Twin if strand == JOINED => twin::WIDE,
                Weapon::Twin => twin::THIN,
                _ => 1.0,
            };
            let river = River::of(world, owner, slot);
            combat.rays.push(Ray {
                owner,
                slot,
                strand,
                thin,
                size,
                river,
                before: to,
                to,
                way,
                lands: beam.lands,
                met: beam.met,
                since: now,
                seen: now,
            });
        }
    }
    combat.rays.retain(|ray| now - ray.seen < CLOSES);
    combat.slugs.retain(|slug| now - slug.born < SLUG_AIR);
    combat.needles.retain(|needle| now - needle.born < needle.lasts());
    combat.bolts.retain(|bolt| now - bolt.born < BOLT);
    combat.stops.retain(|stop| now - stop.born < stemmed::SHOT);
    combat.ripples.retain(|ripple| now - ripple.born < RIPPLE);
    combat.whips.retain(|whip| now - whip.born < WHIP);
    for flare in &world.flares {
        let at = vec3(flare.position);
        let known = combat.flares.iter().position(|burning| burning.id == flare.id);
        let known = known.unwrap_or_else(|| {
            let from = at - vec3(flare.velocity) / TICKS_PER_SECOND as f32;
            combat.flares.push(Burning { id: flare.id, points: VecDeque::from([(from, now - 1.0 / TICKS_PER_SECOND as f32)]) });
            combat.flares.len() - 1
        });
        combat.flares[known].points.push_back((at, now));
    }
    for burning in &mut combat.flares {
        while burning.points.get(1).is_some_and(|(_, when)| now - when > FLARE_SMOKE) {
            burning.points.pop_front();
        }
    }
    combat.flares.retain(|burning| burning.points.back().is_some_and(|(_, when)| now - when <= FLARE_SMOKE));
    // Both are in the order they were fired in.
    let mut shots = world.projectiles.iter().peekable();
    for trail in &mut combat.trails {
        while shots.peek().is_some_and(|shot| shot.id < trail.id) {
            shots.next();
        }
        if let Some(shot) = shots.next_if(|shot| shot.id == trail.id) {
            let at = vec3(shot.position);
            trail.points.push_back((trail.leaves.map_or(at, |leaves| leaves.shown(at)), now));
            if shot.committed && trail.committed.is_none() {
                trail.committed = Some(now);
            }
        }
        let life = shots::trail_life(trail.weapon);
        // One more than shows, so that the tail fades away rather than being cut off.
        while trail.points.get(1).is_some_and(|(_, when)| now - when > life) {
            trail.points.pop_front();
        }
    }
    combat.trails.retain(|trail| trail.points.back().is_some_and(|(_, when)| now - when <= shots::trail_life(trail.weapon)));
}

impl Combat {
    /// The beam out of each hand of this mech, right and left, for the arms to lay the barrels along: they end where they are drawn
    /// to end. `guns` are the ends of its barrels.
    pub(crate) fn burns(&self, world: &World, owner: usize, guns: [Vec3; 2], behind: f32) -> [Option<Burn>; 2] {
        let now = seconds(world.tick);
        [Slot::RightHand, Slot::LeftHand].map(|hand| {
            let own = |ray: &&Ray| ray.owner == owner && ray.slot == hand;
            // It goes off, and kicks, a tick before there is anything of its beam.
            let mech = &world.mechs[owner];
            let fires = mech.beam.filter(|_| mech.burns() && mech.loadout.two_handed()).map(|way| {
                let to = vec3(world.points_at(owner, Slot::RightHand.mount()));
                Burn { way: vec3(way).normalize_or(Vec3::NEG_Z), to: Some(to) }
            });
            if mech.has_twins() {
                let joined = self.rays.iter().find(|ray| ray.owner == owner && ray.strand == JOINED);
                let joined = joined.map(|ray| Burn { way: ray.way, to: Some(ray.end(now, behind)) });
                if let Some(line) = joined.or(fires) {
                    // Both leave their guns side by side, and wind round each other from there.
                    return Some(Burn { way: line.out_of(guns[0].midpoint(guns[1])), to: None });
                }
            }
            // The one in the middle of a fan, or halfway between two.
            let count = self.rays.iter().filter(own).count();
            let mut middle = self.rays.iter().filter(own).skip(count.saturating_sub(1) / 2).take(2 - count % 2);
            if let Some(one) = middle.next() {
                let other = middle.next().unwrap_or(one);
                let to = one.end(now, behind).midpoint(other.end(now, behind));
                return Some(Burn { way: (one.way + other.way).normalize_or(one.way), to: Some(to) });
            }
            let needles = self.needles.iter().filter(|needle| now - needle.born < needle.lasts());
            let slugs = self.slugs.iter().filter(|slug| now - slug.born < SLUG_FLASH);
            let lines = slugs.map(|slug| (slug.owner, slug.shot)).chain(needles.map(|needle| (needle.owner, needle.shot)));
            let mut lines = lines.filter(|_| hand == Slot::RightHand);
            let shot = lines.find_map(|(whose, shot)| (whose == owner).then_some(shot));
            shot.or(fires.filter(|_| hand == Slot::RightHand))
        })
    }
}

/// What a gun has shot along a line leaves its barrel for as long as that flashes, wherever its mech goes meanwhile.
pub(crate) fn stay_on_the_barrel(
    sim: Res<Sim>,
    shown: Res<Shown>,
    look: Res<look::Look>,
    guns: Guns,
    mut combat: ResMut<Combat>,
) {
    let (world, now, combat) = (&sim.world, seconds(sim.world.tick), &mut *combat);
    let line = |owner: usize, shot: Burn| {
        let from = muzzle(world, owner, Slot::RightHand, shown.0[owner].position, &look, &guns);
        let way = barrel(owner, Slot::RightHand, &look, &guns).unwrap_or_else(|| shot.out_of(from));
        (from, from + way * shot.to.map_or(0.0, |to| (to - from).dot(way)).max(1.0))
    };
    let is_there = |owner: usize| world.mechs.get(owner).is_some_and(|mech| mech.alive());
    for slug in combat.slugs.iter_mut().filter(|slug| now - slug.born < SLUG_FLASH && is_there(slug.owner)) {
        (slug.from, slug.to) = line(slug.owner, slug.shot);
    }
    for needle in combat.needles.iter_mut().filter(|needle| now - needle.born < needle.lasts() && is_there(needle.owner)) {
        (needle.from, needle.to) = line(needle.owner, needle.shot);
    }
}

/// Has what was fired this tick start at the end of the drawn gun.
pub(crate) fn leave_the_barrel(sim: Res<Sim>, shown: Res<Shown>, look: Res<look::Look>, guns: Guns, mut combat: ResMut<Combat>) {
    /// By then it is on its way, unless it lands sooner.
    const OVER: f32 = 90.0;
    /// Nothing is lowered or raised by more than this. What is farther off left from somewhere else.
    const MOST: f32 = 20.0;
    let world = &sim.world;
    let combat = &mut *combat;
    for event in world.events.iter().filter(|event| event.mech < world.mechs.len()) {
        let (from, mount, of) = match event.kind {
            EventKind::Launched { id, weapon, mount, at, .. } if from_a_barrel(weapon) => (at, usize::from(mount), Some(id)),
            EventKind::Arced { from, .. } => (from, holding(world, event.mech, Weapon::Arc), None),
            _ => continue,
        };
        let Some(slot) = Slot::MOUNTS.into_iter().find(|slot| slot.mount() == mount && slot.other_hand().is_some()) else {
            continue;
        };
        let (mech, stands) = (&world.mechs[event.mech], shown.0[event.mech].position);
        let from = vec3(from);
        let aside = muzzle(world, event.mech, slot, stands, &look, &guns) - stands - (from - vec3(mech.position));
        if aside.length() > MOST {
            continue;
        }
        if let Some(id) = of {
            let target = mech.lock_target.filter(|_| mech.locked).map(|target| vec3(world.unit(target.into()).middle()));
            let over = target.map_or(OVER, |target| (from.distance(target) * 0.8).clamp(15.0, OVER));
            let leaves = Leaves { from, aside, over };
            if let Some(trail) = combat.trails.iter_mut().rev().find(|trail| trail.id == id) {
                trail.points.iter_mut().for_each(|(at, _)| *at = leaves.shown(*at));
                trail.leaves = Some(leaves);
            }
            continue;
        }
        let bolts = combat.bolts.iter_mut().filter(|bolt| bolt.owner == event.mech && bolt.from == from);
        bolts.for_each(|bolt| bolt.from += aside);
    }
}

/// Whether what this weapon fires flies out of a barrel in a hand.
fn from_a_barrel(weapon: Weapon) -> bool {
    matches!(
        weapon,
        Weapon::Cannon | Weapon::Plasma | Weapon::Rotary | Weapon::Shell | Weapon::Slug | Weapon::Scatter | Weapon::Harpoon
    )
}

/// The mount of the first weapon of this kind that a mech carries.
fn holding(world: &World, unit: usize, weapon: Weapon) -> usize {
    let has = |mech: &mech_sim::Mech| Slot::MOUNTS.iter().position(|slot| mech.loadout.weapon(*slot) == weapon);
    world.mechs.get(unit).and_then(has).unwrap_or(0)
}

fn seconds(tick: u32) -> f32 {
    tick as f32 / TICKS_PER_SECOND as f32
}

/// The guns as they are drawn, which is not quite where the simulation has them.
pub(crate) type Guns<'w, 's> = Query<'w, 's, (&'static Drawn, &'static Body)>;

/// Where a weapon's shots leave it, as this frame shows it.
fn muzzle(world: &World, index: usize, slot: Slot, shown: Vec3, look: &look::Look, guns: &Guns) -> Vec3 {
    let drawn = guns.iter().find(|(drawn, _)| drawn.mech == index && look.shown == Style::Art && slot.other_hand().is_some());
    let mech = &world.mechs[index];
    if index == PLAYER && slot == Slot::RightHand && world.holds_great_cannon() {
        return drawn.map_or_else(|| shown + Vec3::Y * 9.0, |(_, body)| great_cannon::muzzle(body));
    }
    drawn.map_or_else(|| vec3(mech.muzzle(slot)) - vec3(mech.position) + shown, |(_, body)| body.gun(slot == Slot::LeftHand).0)
}

/// The way that the barrel in this hand is drawn to point, if it is drawn at all.
fn barrel(index: usize, slot: Slot, look: &look::Look, guns: &Guns) -> Option<Vec3> {
    let (_, body) = guns.iter().find(|(drawn, _)| drawn.mech == index && look.shown == Style::Art)?;
    body.barrel(slot == Slot::LeftHand).map(|(_, way)| way)
}

/// The way that two guns point whose streams join, or else the way from between them to where that ends.
fn between_barrels(owner: usize, guns: [Vec3; 2], to: Vec3, look: &look::Look, drawn: &Guns) -> Vec3 {
    let ways = [Slot::RightHand, Slot::LeftHand].map(|hand| barrel(owner, hand, look, drawn));
    let both = ways[0].zip(ways[1]).and_then(|(right, left)| (right + left).try_normalize());
    both.unwrap_or_else(|| (to - guns[0].midpoint(guns[1])).normalize_or(Vec3::NEG_Z))
}

/// Where a beam begins and ends as it is drawn, out of the gun in this hand. `behind` is how much is still missing to the last tick.
/// It runs along the barrel, which has been laid toward where it burns: see [`Combat::burns`].
fn line_of(world: &World, ray: &Ray, hand: Slot, shown: &Shown, look: &look::Look, guns: &Guns, behind: f32) -> (Vec3, Vec3) {
    /// Radians between the two. Only a gun that is on its way out of the hand is further off, and then the beam goes by itself.
    const OFF: f32 = 0.6;
    let from = muzzle(world, ray.owner, hand, shown.0[ray.owner].position, look, guns);
    let to = ray.end(seconds(world.tick), behind);
    // The strands of a fan lie to both sides of it.
    match barrel(ray.owner, hand, look, guns).filter(|way| !ray.thin && ray.strand != JOINED && way.angle_between(ray.way) < OFF)
    {
        Some(way) => (from, from + way * (to - from).dot(way).max(1.0)),
        None => (from, to),
    }
}

/// A weapon that glows because it is about to fire.
pub(crate) struct Glow {
    pub(crate) slot: Slot,
    /// From 0 to 1, when it fires.
    pub(crate) full: f32,
    /// Next to a laser cannon's.
    size: f32,
    plasma: bool,
    /// Its aim stands still, so this is the moment to get out of the way.
    flash: bool,
}

impl Glow {
    fn color(&self, colors: &Side) -> Vec3 {
        if self.plasma { colors.plasma } else { colors.hot }
    }
}

pub(crate) fn glowing(world: &World, index: usize) -> impl Iterator<Item = Glow> {
    let mech = &world.mechs[index];
    Slot::MOUNTS.into_iter().filter(|_| mech.alive()).filter_map(move |slot| {
        // Two guns that join gather as one.
        let joins = mech.joins() && slot != Slot::Shoulders;
        let windup = mech.weapons[if joins { Slot::RightHand } else { slot }.mount()].windup;
        if mech.loadout.weapon(slot) == Weapon::Swell {
            let (_, full) = long_guns::gathers(mech, &world.rig(index))?;
            return Some(Glow { slot, full, size: 2.4, plasma: false, flash: world.flashes(index, slot) });
        }
        if windup == 0 {
            return None;
        }
        let own = &world.rig(index).weapons[slot.mount()];
        if mech.loadout.weapon(slot) == Weapon::Coil {
            // It gathers in the muzzle once it is let go, and before that there is only a glimmer.
            let full = world.charge(index)?.to_num::<f32>();
            let full = full * if mech.burns_soon() { 1.0 } else { 0.35 };
            return Some(Glow { slot, full, size: 2.6, plasma: false, flash: false });
        }
        let (whole, size) = match mech.loadout.weapon(slot) {
            Weapon::Cannon => (own.cannon_windup, 1.0),
            Weapon::Shell => (own.shell_windup, 1.5),
            Weapon::Scatter => (own.scatter_windup, 1.2),
            Weapon::Rocket => (own.volley_windup, 1.5),
            Weapon::Beam => (own.beam_charge, 1.9),
            Weapon::Twin if joins => (own.twin_join_charge, 1.7),
            Weapon::Twin => (own.twin_windup, 1.0),
            Weapon::Rail => (own.rail_charge, 1.5),
            Weapon::Arc => (own.arc_windup, 1.1),
            Weapon::Rifle => (own.rifle_windup, 1.0),
            Weapon::Fan => (own.fan_windup, 1.0),
            Weapon::Plasma => (own.plasma_windup, 1.3 * plasma::size(world, index, slot.mount()).sqrt()),
            _ => return None,
        };
        let whole = (whole.to_num::<f32>() * TICKS_PER_SECOND as f32).max(1.0);
        Some(Glow {
            slot,
            full: 1.0 - (f32::from(windup) / whole).min(1.0),
            size,
            plasma: mech.loadout.weapon(slot) == Weapon::Plasma,
            flash: world.flashes(index, slot)
                || joins && windup <= (own.twin_flash.to_num::<f32>() * TICKS_PER_SECOND as f32) as u16,
        })
    })
}

/// The same white star for every gun that is about to fire, so that one look says when to dash whatever it is.
fn draw_flash(at: Vec3, size: f32, view: &Transform, glow: &mut Quads) {
    let size = size.sqrt();
    let (white, none) = (Vec4::splat(4.5), Vec4::splat(0.0));
    glow.spot(at, 9.0 * size, view, white * 0.35);
    glow.spot(at, 3.4 * size, view, white);
    for (way, far) in [(view.right(), 17.0), (view.left(), 17.0), (view.up(), 10.0), (view.down(), 10.0)] {
        glow.stripe(at, at + way * far * size, (1.1 * size, 0.1), (0.8, 0.1), view, (white, none));
    }
}

/// Burning powder, whoever fires it.
pub(crate) const POWDER: Vec3 = Vec3::new(3.2, 1.9, 0.7);

fn react(
    mut happened: MessageReader<Happened>,
    mut combat: ResMut<Combat>,
    sim: Res<Sim>,
    sides: Sides,
    shown: Res<Shown>,
    look: Res<look::Look>,
    (severed, finish): (Res<Severed>, Res<Finish>),
) {
    // The detailed look has its own for each weapon and surface, in strikes.rs.
    let detailed = look.shown == Style::Art;
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::Launched { .. } | EventKind::Hit { .. } | EventKind::Burst { .. } | EventKind::Hammered { .. }
                if detailed && !matches!(event.kind, EventKind::Launched { weapon: Weapon::Quill, .. }) => {}
            EventKind::Hammered { at, direction, reach } => {
                let reach = reach.to_num::<f32>();
                combat.surge(vec3(at), vec3(direction) * reach * 2.0, reach * 0.8, POWDER, 4.0e8);
            }
            EventKind::Launched { weapon, mount, at, direction, .. } => {
                let (at, way) = (vec3(at), vec3(direction));
                let colors = sides.of(event.mech, usize::from(mount));
                match weapon {
                    Weapon::Cannon => combat.muzzle(at, way, 2.2, colors.hot),
                    Weapon::Missile => combat.muzzle(at, -way, 0.45, Vec3::new(3.0, 1.4, 0.5)),
                    Weapon::Plasma => combat.muzzle(at, way, 0.8, colors.plasma),
                    Weapon::Rotary => combat.muzzle(at, way, 0.7, POWDER),
                    Weapon::Slug => combat.muzzle(at, way, 1.7, POWDER),
                    Weapon::Shell | Weapon::Cluster | Weapon::Harpoon => combat.muzzle(at, way, 2.6, POWDER),
                    Weapon::Scatter => combat.muzzle(at, way, 1.2, POWDER),
                    Weapon::Rocket => combat.muzzle(at, -way, 0.7, Vec3::new(3.0, 1.4, 0.5)),
                    // Those come out of the sky, or out of another shell.
                    Weapon::Mortar | Weapon::Bomblet => {}
                    Weapon::Drone => combat.muzzle(at, way, 0.6, colors.hot),
                    Weapon::Ward => combat.muzzle(at, way, 4.0, colors.hot),
                    // Their glow is on the mech itself.
                    Weapon::Spear => {}
                    Weapon::Quill => combat.muzzle(at, way, 0.7, colors.hot),
                    Weapon::Beam
                    | Weapon::Coil
                    | Weapon::Swell
                    | Weapon::Twin
                    | Weapon::Rail
                    | Weapon::Arc
                    | Weapon::Fan
                    | Weapon::Hammer
                    | Weapon::Greatsword
                    | Weapon::Downpour
                    | Weapon::Sting
                    | Weapon::Crescent
                    | Weapon::Lure
                    | Weapon::Bare
                    | Weapon::Guard
                    | Weapon::Rifle
                    | Weapon::Brace
                    | Weapon::Blade => {}
                }
            }
            EventKind::Hit { .. } if finish.takes(event.mech) => {}
            EventKind::Hit { weapon, at, .. } if !strikes::by_hand(weapon) && sim.world.has_a_shield_up(event.mech, at) => {}
            EventKind::Hit { id, weapon, at, by, .. } => {
                let mount = combat.mount_of(id);
                let colors = sides.of(by, mount);
                blast(&mut combat, weapon, vec3(at), &colors, plain(&sim.world, weapon, by, mount, 1.0));
            }
            EventKind::Burst { weapon: Weapon::Crescent, .. } => {}
            EventKind::Burst { id, weapon, at } => {
                let mount = combat.mount_of(id);
                let colors = sides.of(event.mech, mount);
                blast(&mut combat, weapon, vec3(at), &colors, plain(&sim.world, weapon, event.mech, mount, 0.75));
            }
            EventKind::TwinFired { mount } if !detailed => {
                let mech = &sim.world.mechs[event.mech];
                let from = vec3(mech.muzzle(Slot::MOUNTS[usize::from(mount)]));
                let way = (vec3(sim.world.points_at(event.mech, mount.into())) - from).normalize_or(Vec3::NEG_Z);
                combat.muzzle(from, way, 2.4, sides.of(event.mech, mount.into()).hot);
            }
            EventKind::BeamFired if !detailed && sim.world.is_mech(event.mech) => {
                let mech = &sim.world.mechs[event.mech];
                let way = mech.beam.map_or(Vec3::NEG_Z, vec3);
                combat.muzzle(vec3(mech.muzzle(Slot::RightHand)), way, 4.0, sides.right_hand(event.mech).hot);
            }
            EventKind::Core { kind } => {
                let at = shown.0[event.mech].position + Vec3::Y * 10.0;
                let color = match kind {
                    CoreKind::Floodtide => Vec3::new(2.6, 3.4, 5.0),
                    CoreKind::Broadside => Vec3::new(5.0, 2.6, 0.8),
                    CoreKind::Molt => Vec3::new(3.4, 2.8, 2.2),
                };
                combat.surge(at, shown.0[event.mech].velocity, if kind == CoreKind::Molt { 70.0 } else { 26.0 }, color, 4.0e8);
            }
            EventKind::NearMiss { at, way, close } if event.mech == PLAYER => {
                let close = close.to_num::<f32>();
                combat.whip(vec3(at), vec3(way), close, shown.0[PLAYER].velocity);
            }
            EventKind::NerveFull => {
                let shown = &shown.0[event.mech];
                combat.surge(shown.position + Vec3::Y * 10.0, shown.velocity, 18.0, DARING, 4.0e7);
            }
            EventKind::Reprisal => {
                let shown = &shown.0[event.mech];
                combat.surge(shown.position + Vec3::Y * 11.0, shown.velocity, 46.0, DARING, 1.0e8);
            }
            EventKind::Rammed { other, at, .. } if sim.world.is_mech(other) => {
                combat.explode(vec3(at), 2.4, Vec3::new(3.0, 2.2, 1.2));
                combat.surge(vec3(at), Vec3::ZERO, 38.0, Vec3::new(4.0, 2.8, 1.4), 4.0e8);
            }
            EventKind::Pierced { from, to, .. } => {
                let (from, way) = (vec3(from), (vec3(to) - vec3(from)).normalize_or(Vec3::NEG_Z));
                let hot = sides.right_hand(event.mech).hot;
                if !detailed {
                    combat.muzzle(from, way, 3.4, hot);
                }
                combat.flash(from + way * 6.0, hot * 0.2 + 0.5, 6.0e8, 0.22);
            }
            EventKind::Needled { from, to, sharp, .. } => {
                let (from, way) = (vec3(from), (vec3(to) - vec3(from)).normalize_or(Vec3::NEG_Z));
                let hot = sides.right_hand(event.mech).hot;
                if !detailed {
                    combat.muzzle(from, way, 2.4, hot);
                }
                combat.flash(from + way * 6.0, hot * 0.25 + 0.4, if sharp { 3.6e8 } else { 1.8e8 }, 0.16);
            }
            EventKind::Released { at } => {
                let (at, up) = (vec3(at), Vec3::Y);
                combat.muzzle(at, -up, 0.6, Vec3::new(3.0, 1.4, 0.5));
            }
            EventKind::DroneDown { at } if !detailed => combat.explode(vec3(at), 1.0, POWDER),
            // Its wall takes a whole barrage, and shows each hit itself.
            EventKind::Swallowed { at, .. } if sim.world.mechs.get(event.mech).is_some_and(carapace::has_one) => {
                combat.flash(vec3(at), sides.of(event.mech, Slot::LeftHand.mount()).hot * 0.2, 1.2e7, 0.12);
            }
            EventKind::Swallowed { at, .. } => {
                combat.flash(
                    vec3(at),
                    sides.of(event.mech, holding(&sim.world, event.mech, Weapon::Ward)).hot * 0.2 + 0.2,
                    5.0e7,
                    0.15,
                );
            }
            // So bright and so short that nobody takes it for a hit.
            EventKind::Stopped { at, .. } => {
                let hot = sides.of(event.mech, holding(&sim.world, event.mech, Weapon::Guard)).hot;
                combat.flash(vec3(at), hot * 0.3 + 0.7, 4.0e8, 0.12);
            }
            EventKind::ShieldBroken { mount } => {
                let hot = sides.of(event.mech, mount.into()).hot;
                combat.flash(vec3(sim.world.unit(event.mech).middle()), hot * 0.4 + 0.2, 2.5e8, 0.35);
            }
            EventKind::Arced { to, .. } => {
                combat.flash(
                    vec3(to),
                    sides.of(event.mech, holding(&sim.world, event.mech, Weapon::Arc)).hot * 0.15 + 0.5,
                    1.6e8,
                    0.2,
                );
            }
            EventKind::Staggered => {
                let at = shown.0[event.mech].position + Vec3::Y * 10.0;
                combat.explode(at, 1.5, Vec3::new(3.0, 2.6, 1.6));
            }
            // A light mech goes up in one blast. The detailed look has its own.
            // What a base is defended by has its own as well (fortress.rs).
            EventKind::Destroyed { .. } if event.mech >= sim.world.first_fixture() || severed.just_now(event.mech) => {}
            EventKind::Destroyed { .. } if !sim.world.is_mech(event.mech) => {
                if !detailed {
                    let at = shown.0[event.mech].position + Vec3::Y * 6.0;
                    combat.explode(at, 2.6, Vec3::new(2.8, 1.4, 0.6));
                }
            }
            EventKind::WreckBurst { at, reach } if !detailed => {
                combat.explode(vec3(at), reach.to_num::<f32>() / 9.0, Vec3::new(3.0, 1.5, 0.6));
            }
            EventKind::Withdrew { .. } => {
                let at = shown.0[event.mech].position + Vec3::Y * 12.0;
                combat.explode(at, 3.0, Vec3::new(3.0, 1.6, 0.8));
                combat.flash(at, Vec3::new(1.0, 0.65, 0.35), 5.0e8, 0.6);
            }
            EventKind::Destroyed { .. } => {
                let at = shown.0[event.mech].position + Vec3::Y * 9.0;
                combat.explode(at, 5.0, Vec3::new(3.0, 1.6, 0.8));
                for _ in 0..5 {
                    let away = combat.scatter() * Vec3::new(13.0, 9.0, 13.0);
                    let power = 1.4 + 0.5 * combat.dice();
                    combat.explode(at + away, power, Vec3::new(2.4, 1.0, 0.4));
                }
                combat.flash(at, Vec3::new(1.0, 0.65, 0.35), 9.0e8, 0.9);
            }
            _ => {}
        }
    }
}

/// How large to draw a blast that is usually this large. Plasma's is as large as what it does.
fn plain(world: &World, weapon: Weapon, by: usize, mount: usize, usual: f32) -> f32 {
    if weapon == Weapon::Plasma { plasma::size(world, by, mount) } else { usual }
}

fn blast(combat: &mut Combat, weapon: Weapon, at: Vec3, colors: &Side, size: f32) {
    match weapon {
        Weapon::Cannon => combat.explode(at, 1.7 * size, colors.hot),
        Weapon::Bare | Weapon::Guard | Weapon::Brace => {}
        Weapon::Rifle => combat.explode(at, 1.1 * size, colors.hot),
        Weapon::Missile => combat.explode(at, 1.15 * size, Vec3::new(2.0, 1.0, 0.4)),
        Weapon::Plasma => combat.explode(at, 1.0 * size, colors.plasma),
        Weapon::Rotary | Weapon::Downpour => combat.explode(at, 0.4 * size, POWDER),
        Weapon::Slug => combat.explode(at, 0.9 * size, POWDER),
        Weapon::Shell => combat.explode(at, 2.1 * size, POWDER),
        Weapon::Scatter => combat.explode(at, 0.45 * size, POWDER),
        Weapon::Rocket => combat.explode(at, 1.25 * size, Vec3::new(2.0, 1.0, 0.4)),
        Weapon::Mortar => combat.explode(at, 3.0 * size, POWDER),
        Weapon::Cluster => combat.explode(at, 1.4 * size, POWDER),
        Weapon::Bomblet => combat.explode(at, 1.3 * size, Vec3::new(2.6, 1.1, 0.35)),
        Weapon::Rail => combat.explode(at, 2.4 * size, POWDER),
        Weapon::Arc => combat.explode(at, 1.2 * size, colors.hot),
        Weapon::Sting => combat.explode(at, 0.6 * size, colors.hot),
        Weapon::Drone => combat.explode(at, 0.4 * size, colors.hot),
        Weapon::Ward => combat.explode(at, 3.0 * size, colors.hot),
        // It cuts and doesn't burst: firebrand.rs draws the gash.
        Weapon::Blade => combat.explode(at, 1.2 * size, colors.hot),
        // One that fades makes no noise about it.
        Weapon::Crescent => combat.explode(at, 1.2 * size, colors.hot),
        Weapon::Harpoon => combat.explode(at, 1.0 * size, POWDER),
        Weapon::Lure => combat.explode(at, 3.0 * size, colors.hot),
        Weapon::Spear => combat.explode(at, 0.9 * size, colors.hot),
        // One that finds nobody goes out without a burst.
        Weapon::Quill => combat.explode(at, 0.6 * size, colors.hot),
        // A bite of many.
        Weapon::Fan => combat.explode(at, 0.35 * size, colors.hot),
        Weapon::Beam | Weapon::Twin => combat.explode(at, 0.7 * size, colors.hot),
        Weapon::Hammer => combat.explode(at, 2.4 * size, POWDER),
        Weapon::Greatsword => combat.explode(at, 1.2 * size, colors.hot),
        Weapon::Coil | Weapon::Swell => combat.explode(at, 1.1 * size, colors.hot),
    }
}

/// The cannon's glow before it fires, and what damage does to a mech: the worse it has it, the
/// more it smokes and sparks, from the places that were hit.
fn burn_and_smoke(
    time: Res<Time>,
    sim: Res<Sim>,
    sides: Sides,
    shown: Res<Shown>,
    look: Res<look::Look>,
    guns: Guns,
    mut combat: ResMut<Combat>,
) {
    const EVERY: f32 = 1.0 / 30.0;
    /// Right of, above and behind the feet, in the order of the simulation's parts.
    const PLACES: [Vec3; 9] = [
        Vec3::new(0.0, 15.5, 0.0),
        Vec3::new(0.0, 11.0, -1.8),
        Vec3::new(0.0, 7.5, 0.0),
        Vec3::new(-3.8, 11.0, 0.0),
        Vec3::new(3.8, 11.0, 0.0),
        Vec3::new(-1.7, 4.0, 0.0),
        Vec3::new(1.7, 4.0, 0.0),
        Vec3::new(-2.0, 12.0, 3.0),
        Vec3::new(2.0, 12.0, 3.0),
    ];
    combat.owed = (combat.owed + time.delta_secs()).min(0.1);
    while combat.owed >= EVERY {
        combat.owed -= EVERY;
        for beam in &sim.world.beams {
            if beam.strand > 0 {
                continue;
            }
            let owner = usize::from(beam.owner);
            let mount = usize::from(beam.mount);
            let at = muzzle(&sim.world, owner, Slot::MOUNTS[mount], shown.0[owner].position, &look, &guns);
            combat.flash(at, sides.of(owner, mount).hot * 0.25 + 0.3, 9.0e7, 0.05);
            // The detailed look has its own (strikes.rs).
            if beam.lands && beam.met.is_none() && look.shown == Style::Plain && combat.dice() > 0.2 {
                combat.explode(vec3(beam.to), 0.7, sides.of(owner, mount).hot);
            }
            if let Some(met) = beam.met {
                // Sparks fly off along the shield.
                let hot = sides.of(owner, mount).hot;
                let half: f32 = sim.world.swath_of(owner, mount).map_or(2.0, |half| half.to_num());
                let (at, way) = (vec3(met.at), (vec3(beam.to) - vec3(beam.from)).normalize_or(Vec3::NEG_Z));
                for _ in 0..if half > 3.0 { 5 } else { 3 } {
                    let away = combat.scatter();
                    let away = (away - way * away.dot(way)).normalize_or(Vec3::Y) - way * (0.3 + 0.2 * combat.dice());
                    let velocity = away * (70.0 + 35.0 * combat.dice());
                    let life = 0.45 + 0.2 * combat.dice();
                    combat.add(spark(at - way + away * half.min(6.0) * 0.4, velocity, life, 0.3, hot * 0.8 + 1.5));
                }
            }
        }
        // One light for each side's flares, in the middle of them.
        for owner in 0..sim.world.mechs.len() {
            let its = sim.world.flares.iter().filter(|flare| usize::from(flare.owner) == owner);
            let (sum, count) = its.fold((Vec3::ZERO, 0.0), |(sum, count), flare| (sum + vec3(flare.position), count + 1.0));
            if count > 0.0 {
                let flicker = 1.0 + 0.2 * combat.dice();
                combat.flash(sum / count + Vec3::Y * 2.0, FLARE.normalize(), 3.2e7 * count * flicker, 0.06);
            }
        }
        for flare in &sim.world.flares {
            // Burning drops fall out of it.
            if combat.dice() > 0.1 {
                let velocity = vec3(flare.velocity) * 0.35 + combat.scatter() * 14.0;
                combat.add(Particle {
                    at: vec3(flare.position),
                    velocity,
                    drag: 0.8,
                    fall: 38.0,
                    age: 0.0,
                    life: 0.7,
                    from: 0.3,
                    to: 0.08,
                    color: FLARE * 1.3,
                    solid: 1.0,
                    kind: Look::Spark,
                });
            }
        }
        for (index, (mech, shown)) in sim.world.mechs.iter().zip(&shown.0).enumerate() {
            if !sim.world.is_there(index) {
                continue;
            }
            let full: f32 = sim.world.tuning_of(index).armor_max.to_num();
            let turn = Quat::from_rotation_y(shown.body_yaw);
            let worn = 1.0 - mech.armor.to_num::<f32>() / full;
            for (place, damage) in PLACES.into_iter().zip(mech.part_damage) {
                // A sixth of all it can take, on one part, is as bad as it gets.
                let bad = (damage.to_num::<f32>() / full * 6.0).min(1.0) * worn;
                let at = shown.position + turn * place;
                if combat.dice().abs() < bad * 0.7 {
                    let drift = combat.scatter() * 3.0 + Vec3::Y * 9.0 + shown.velocity * 0.3;
                    let (from, to) = (1.0 + bad, 3.5 + 3.0 * bad);
                    combat.add(Particle {
                        at,
                        velocity: drift,
                        drag: 1.0,
                        fall: 0.0,
                        age: 0.0,
                        life: 0.9,
                        from,
                        to,
                        color: Vec3::splat(0.07),
                        solid: 0.5,
                        kind: Look::Smoke,
                    });
                }
                if combat.dice().abs() < bad * bad * 0.35 {
                    let velocity = combat.scatter() * 26.0 + shown.velocity;
                    combat.add(Particle {
                        at,
                        velocity,
                        drag: 1.0,
                        fall: 45.0,
                        age: 0.0,
                        life: 0.35,
                        from: 0.22,
                        to: 0.05,
                        color: Vec3::new(6.0, 3.0, 1.0),
                        solid: 1.0,
                        kind: Look::Spark,
                    });
                }
            }
            if mech.stagger_ticks > 0 {
                let at = shown.position + Vec3::Y * 10.0 + combat.scatter() * Vec3::new(4.0, 7.0, 4.0);
                let velocity = combat.scatter() * 50.0 + shown.velocity;
                combat.add(Particle {
                    at,
                    velocity,
                    drag: 2.0,
                    fall: 20.0,
                    age: 0.0,
                    life: 0.3,
                    from: 0.35,
                    to: 0.05,
                    color: Vec3::new(3.0, 4.0, 6.0),
                    solid: 1.0,
                    kind: Look::Spark,
                });
            }
            if mech.nerve.windup > 0 {
                // All round it is drawn in, and in a moment it comes out again.
                let middle = shown.position + Vec3::Y * 11.0;
                combat.flash(middle, DARING / 4.0, 3.5e7, 0.05);
                for _ in 0..7 {
                    let from = combat.scatter().normalize_or(Vec3::Y) * 24.0;
                    combat.add(Particle {
                        at: middle + from,
                        velocity: -from / 0.16 + shown.velocity,
                        drag: 0.0,
                        fall: 0.0,
                        age: 0.0,
                        life: 0.15,
                        from: 0.5,
                        to: 0.2,
                        color: DARING,
                        solid: 1.0,
                        kind: Look::Spark,
                    });
                }
            } else if mech.nerve_ready() || mech.striking() {
                // Embers rise off it, so that others see what it has in store.
                let at = shown.position + Vec3::Y * 8.0 + combat.scatter() * Vec3::new(5.0, 7.0, 5.0);
                let velocity = Vec3::Y * 22.0 + combat.scatter() * 8.0 + shown.velocity * 0.85;
                combat.add(Particle {
                    at,
                    velocity,
                    drag: 0.4,
                    fall: 0.0,
                    age: 0.0,
                    life: 0.5,
                    from: 0.45,
                    to: 0.08,
                    color: DARING,
                    solid: 1.0,
                    kind: Look::Spark,
                });
            }
            // Drawn in to the muzzle as it charges.
            for gun in glowing(&sim.world, index) {
                let Glow { slot, full, size, .. } = gun;
                let muzzle = muzzle(&sim.world, index, slot, shown.position, &look, &guns);
                let hot = gun.color(&sides.of(index, slot.mount()));
                if size > 1.0 {
                    combat.flash(muzzle, hot, 5.0e7 * full, 0.05);
                }
                for _ in 0..(3.0 * size) as u32 {
                    let from = combat.scatter().normalize_or(Vec3::Y) * 7.0 * size;
                    combat.add(Particle {
                        at: muzzle + from,
                        velocity: -from / 0.14 + shown.velocity,
                        drag: 0.0,
                        fall: 0.0,
                        age: 0.0,
                        life: 0.14,
                        from: 0.3 * size,
                        to: 0.12 * size,
                        color: hot,
                        solid: 1.0,
                        kind: Look::Spark,
                    });
                }
            }
        }
    }
}

/// Lightning from `from` to `to`: a line that is broken again and again, each time half as far, with branches
/// that lead nowhere. The same `seed` gives the same one. At a width of 1 it is as wide as it gets.
pub(crate) fn draw_bolt(
    (from, to): (Vec3, Vec3),
    seed: u32,
    (strong, wide): (f32, f32),
    hot: Vec3,
    view: &Transform,
    glow: &mut Quads,
) {
    let mut state = seed.wrapping_mul(2_654_435_761) | 1;
    let mut dice = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        (state >> 8) as f32 / 8_388_608.0 - 1.0
    };
    let long = from.distance(to);
    let (right, up) = ((to - from) / long.max(0.01)).any_orthonormal_pair();
    let mut line = vec![from, to];
    // Straighter by the gun: there it is close to the camera, and would swing across half the picture.
    let calm = |at: Vec3| (0.22 + at.distance(from) / 110.0).min(1.0);
    let mut off = (long * 0.065).min(9.0);
    while line.len() < 33 && off > 0.35 {
        let bent = line.windows(2).flat_map(|ends| {
            let middle = (ends[0] + ends[1]) / 2.0;
            [ends[0], middle + (right * dice() + up * dice()) * off * calm(middle)]
        });
        line = bent.chain([to]).collect();
        off *= 0.56;
    }
    let mut strand = |line: &[Vec3], thick: f32, strong: f32| {
        let last = (line.len() - 1).max(1) as f32;
        let run = |half: f32, color: Vec3| {
            let point = |(step, at): (usize, &Vec3)| {
                // Branches run out to nothing.
                let ends = if thick < 1.0 { 1.0 - step as f32 / last } else { 1.0 };
                // Never thinner than about a pixel, however far away.
                let half = (half * wide * thick * (0.3 + 0.7 * ends)).max(view.translation.distance(*at) * 0.0009);
                (*at, half, (color * strong).extend(1.0) * (0.15 + 0.85 * ends))
            };
            line.iter().enumerate().map(point).collect::<Vec<_>>()
        };
        glow.band(&run(3.4, hot * 0.5), 0.6, view);
        glow.band(&run(0.75, hot * 0.7 + 5.0), 1.0, view);
    };
    strand(&line, 1.0, strong);
    if line.len() < 9 {
        return;
    }
    for branch in 0..4 {
        let start = 2 + branch * (line.len() - 6) / 4;
        let mut at = line[start];
        let mut way = ((to - from) * 0.7 / long + right * dice() * 1.3 + up * dice() * 1.3).normalize_or(up);
        let mut twig = vec![at];
        for _ in 0..6 {
            at += way * long.min(150.0) * 0.045 * (1.3 + dice()) * calm(line[start]);
            way = (way + (right * dice() + up * dice()) * 0.7).normalize_or(way);
            twig.push(at);
        }
        strand(&twig, 0.55, strong * 0.7);
    }
}

/// The height of the ground at a place, without anything that stands on it.
fn ground_under(sim: &Sim, at: Vec3) -> f32 {
    let at = mech_sim::Vec2Fp::new(mech_sim::Fp::saturating_from_num(at.x), mech_sim::Fp::saturating_from_num(at.z));
    sim.world.arena.ground_at(at).to_num()
}

fn move_along(time: Res<Time>, sim: Res<Sim>, mut combat: ResMut<Combat>) {
    let seconds = time.delta_secs();
    let combat = &mut *combat;
    for particle in &mut combat.particles {
        particle.age += seconds;
        particle.at += particle.velocity * seconds;
        particle.velocity *= (-particle.drag * seconds).exp();
        if sim.in_space() {
            continue;
        }
        particle.velocity.y -= particle.fall * seconds;
        if particle.at.y < 0.2 && particle.at.y < ground_under(&sim, particle.at) + 0.2 {
            particle.at.y = ground_under(&sim, particle.at) + 0.2;
            particle.velocity.y = particle.velocity.y.abs() * 0.4;
        }
    }
    combat.particles.retain(|particle| particle.age < particle.life);
    let extra = combat.particles.len().saturating_sub(MOST_PARTICLES);
    combat.particles.drain(..extra);
    for flash in &mut combat.flashes {
        flash.age += seconds;
    }
    combat.flashes.retain(|flash| flash.age < flash.life);
}

/// 1 for most things, down to 0 right in front of the camera: fire and smoke there would hide the
/// whole fight, and cost the most to draw.
pub(crate) fn clear_of(view: &Transform, at: Vec3, half: f32) -> f32 {
    ((view.translation.distance(at) - half.min(12.0) - 6.0) / 28.0).clamp(0.0, 1.0)
}

/// Soft-edged rectangles, each corner with a colour of its own.
#[derive(Default)]
pub struct Quads {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    /// What is drawn from here on is so many times as bright, less 1. For smoke only how solid it is goes down.
    pub brighter: f32,
}

impl Quads {
    /// Corners go round. The picture is a round spot: `ends` says which part of it runs along the
    /// first and third sides, so that 0.5 to 0.5 is a stripe that is only soft across.
    pub fn quad(&mut self, corners: [Vec3; 4], ends: (f32, f32), colors: (Paint, Paint)) {
        self.positions.extend(corners.map(|corner| corner.to_array()));
        self.uvs.extend([[ends.0, 0.0], [ends.0, 1.0], [ends.1, 1.0], [ends.1, 0.0]]);
        let bright = 1.0 + self.brighter;
        self.colors.extend([colors.0, colors.0, colors.1, colors.1].map(|color| (color * bright).to_array()));
    }

    /// A flat piece with hard edges. Corners go round, and each has a color of its own.
    pub fn panel(&mut self, corners: [Vec3; 4], colors: [Paint; 4]) {
        self.positions.extend(corners.map(|corner| corner.to_array()));
        self.uvs.extend([[0.5, 0.5]; 4]);
        let bright = 1.0 + self.brighter;
        self.colors.extend(colors.map(|color| (color * bright).to_array()));
    }

    /// A round spot facing the camera.
    pub fn spot(&mut self, at: Vec3, half: f32, view: &Transform, color: Paint) {
        let color = color * clear_of(view, at, half);
        if color.w <= 0.004 {
            return;
        }
        let (right, up) = (view.right() * half, view.up() * half);
        self.quad([at - right - up, at - right + up, at + right + up, at + right - up], (0.0, 1.0), (color, color));
    }

    /// A stripe from `a` to `b` turned toward the camera, `half.0` wide each way at `a` and `half.1` at `b`.
    pub fn stripe(&mut self, a: Vec3, b: Vec3, half: (f32, f32), ends: (f32, f32), view: &Transform, colors: (Paint, Paint)) {
        let middle = (a + b) / 2.0;
        let across = (b - a).cross(view.translation - middle).normalize_or_zero();
        let clear = clear_of(view, middle, half.0.max(half.1));
        let (wide_a, wide_b) = (across * half.0, across * half.1);
        self.quad([a - wide_a, a + wide_a, b + wide_b, b - wide_b], ends, (colors.0 * clear, colors.1 * clear));
    }

    /// A flat ring on the ground.
    fn hoop(&mut self, at: Vec3, radius: f32, half: f32, color: Paint) {
        self.ring(at, (Vec3::X, Vec3::Z), radius, half, color);
    }

    /// A flat ring in the plane of two directions.
    pub fn ring(&mut self, at: Vec3, (right, up): (Vec3, Vec3), radius: f32, half: f32, color: Paint) {
        let sides = if radius > 11.0 { 64 } else { 28 };
        let edge = |step: u32| {
            let (sin, cos) = (step as f32 / sides as f32 * TAU).sin_cos();
            let out = right * cos + up * sin;
            (at + out * (radius - half).max(0.0), at + out * (radius + half))
        };
        for step in 0..sides {
            let ((a, b), (c, d)) = (edge(step), edge(step + 1));
            self.quad([a, b, d, c], (0.5, 0.5), (color, color));
        }
    }

    /// A line with a width and colour at each point, that bends without creasing.
    pub fn ribbon(&mut self, line: &[(Vec3, f32, Paint)], view: &Transform) {
        self.band(line, 0.0, view);
    }

    /// A line like a [`band`](Self::band), but with harder sides: only the middle `share` of the soft picture is on it.
    pub fn bar(&mut self, line: &[(Vec3, f32, Paint)], share: f32, view: &Transform) {
        let edge = |index: usize| {
            let (at, half, color) = line[index];
            let along = line[(index + 1).min(line.len() - 1)].0 - line[index.saturating_sub(1)].0;
            let across = along.cross(view.translation - at).normalize_or_zero() * half;
            (at - across, at + across, color)
        };
        let bright = 1.0 + self.brighter;
        let (low, high) = (0.5 - share / 2.0, 0.5 + share / 2.0);
        for index in 1..line.len() {
            let (last, next) = (edge(index - 1), edge(index));
            self.positions.extend([last.0, last.1, next.1, next.0].map(|corner| corner.to_array()));
            self.uvs.extend([[0.5, low], [0.5, high], [0.5, high], [0.5, low]]);
            self.colors.extend([last.2, last.2, next.2, next.2].map(|color| (color * bright).to_array()));
        }
    }

    /// The same, but at least this strong right in front of the camera.
    pub fn band(&mut self, line: &[(Vec3, f32, Paint)], least: f32, view: &Transform) {
        let edge = |index: usize| {
            let (at, half, color) = line[index];
            let along = line[(index + 1).min(line.len() - 1)].0 - line[index.saturating_sub(1)].0;
            let across = along.cross(view.translation - at).normalize_or_zero() * half;
            (at - across, at + across, color * clear_of(view, at, half).max(least))
        };
        if line.len() < 2 {
            return;
        }
        let mut last = edge(0);
        for index in 1..line.len() {
            let next = edge(index);
            if last.2.w + next.2.w > 0.008 {
                self.quad([last.0, last.1, next.1, next.0], (0.5, 0.5), (last.2, next.2));
            }
            last = next;
        }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.positions.len() / 4
    }

    /// Whether every corner is a place and has a color.
    #[cfg(test)]
    pub fn sound(&self) -> bool {
        self.positions.iter().flatten().chain(self.colors.iter().flatten()).all(|it| it.is_finite())
    }

    fn into_mesh(mut self) -> Mesh {
        // Filled up to a round number with nothing, so that the graphics card's buffer is made
        // anew a few times in a game and not in every frame.
        let filled = self.positions.len();
        let room = if filled > 8_192 { filled.next_multiple_of(8_192) } else { filled.next_power_of_two().max(256) };
        self.positions.resize(room, [0.0, -100.0, 0.0]);
        self.uvs.resize(room, [0.0; 2]);
        self.colors.resize(room, [0.0; 4]);
        let corners = (0..room as u32 / 4).flat_map(|quad| [0, 1, 2, 0, 2, 3].map(|corner| quad * 4 + corner));
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_indices(Indices::U32(corners.collect()))
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
}

pub(crate) fn draw(
    sim: Res<Sim>,
    sides: Sides,
    shown: Res<Shown>,
    fixed: Res<Time<Fixed>>,
    combat: Res<Combat>,
    (controls, barrage, barrel, edges, wakes, tempest, lines, plan): (
        Res<Controls>,
        Res<Barrage>,
        Res<Barrel>,
        Res<Edges>,
        Res<Wakes>,
        Res<Tempest>,
        Res<Lines>,
        Res<Plan>,
    ),
    (lanes, seams, gaits, shines): (Res<Lanes>, Res<Seams>, Res<light::Gaits>, stakes::Shines),
    mut passing: ResMut<Passing>,
    (look, heed, set): (Res<look::Look>, Res<Heed>, Res<ViewTuning>),
    guns: Guns,
    view: Single<&Transform, With<ChaseCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    batches: Query<(&Batch, &Mesh3d)>,
) {
    let view = *view;
    let (mut glow, mut smoke) = (Quads::default(), Quads::default());
    // Shots are drawn where they were part of a tick ago, like the mechs.
    let behind = (1.0 - fixed.overstep_fraction()) / TICKS_PER_SECOND as f32;
    let now = seconds(sim.world.tick) - behind;

    for trail in &combat.trails {
        // Smoke is no light, so it only ever gets thinner.
        glow.brighter = heed.of(trail.id) - 1.0;
        smoke.brighter = glow.brighter.min(0.0);
        shots::draw_trail(trail, &sides.of(trail.owner, trail.mount), now, view, &mut glow, &mut smoke);
    }
    smoke.brighter = 0.0;
    for shot in &sim.world.projectiles {
        glow.brighter = heed.of(shot.id) - 1.0;
        let velocity = vec3(shot.velocity);
        // Not from before it left the barrel.
        let at = vec3(shot.position) - velocity * behind.min((f32::from(shot.age)) / TICKS_PER_SECOND as f32);
        let way = velocity.normalize_or(Vec3::Z);
        let known = combat.trails.binary_search_by_key(&shot.id, |trail| trail.id).ok();
        let trail = known.map(|index| &combat.trails[index]);
        let (at, way) = trail.and_then(|trail| trail.leaves).map_or((at, way), |leaves| leaves.shown_on(at, way));
        let colors = sides.of(usize::from(shot.owner), usize::from(shot.mount));
        let boost = sim.world.boost_of(shot).to_num::<f32>();
        if boost > 0.05 {
            // Fired at speed, it burns the air behind it, whatever it is.
            let long = (velocity.length() * f32::from(shot.age) / TICKS_PER_SECOND as f32).min(16.0 + 60.0 * boost);
            let hot = (Vec3::new(4.0, 1.9, 0.6) * (0.25 + 1.1 * boost)).extend(1.0);
            glow.stripe(at - way * long, at + way * 2.0, (0.2, 1.4 + 4.0 * boost), (0.05, 0.75), view, (hot * 0.05, hot));
        }
        match shot.weapon {
            Weapon::Quill => {
                if let Some(quill) = sim.world.quill(shot) {
                    quills::draw(shot, quill, at, colors.hot, view, &mut glow);
                }
            }
            Weapon::Crescent => {
                let (age, left) = (seconds(shot.age.into()) - behind, cuts::left(shot, behind));
                let (edge, half) = (vec3(shot.edge()), sim.world.half_edge(shot).to_num());
                cuts::draw(&Cut { at, way, edge, half, age: age.max(0.0), left }, colors.hot, now, view, &mut glow);
            }
            // It runs along the ground, which is what shows it.
            Weapon::Greatsword => {}
            Weapon::Ward => draw_wave(at, way, shot.power.to_num::<f32>() / 900.0, colors.hot, now, view, &mut glow),
            // Its line is what shows where it is, and the spear itself is a piece of the mech.
            Weapon::Harpoon => {
                let hot = colors.hot.extend(1.0);
                glow.stripe(at - way * 16.0, at + way * 2.0, (0.2, 1.3), (0.1, 0.9), view, (hot * 0.1, hot * 0.6));
                if look.shown == Style::Plain {
                    let ends = (Vec4::splat(0.8), Vec4::splat(1.0));
                    smoke.stripe(at - way * 4.0, at + way * 4.0, (0.5, 0.9), (0.35, 0.75), view, ends);
                }
            }
            _ => {
                let long = velocity.length() * f32::from(shot.age) / TICKS_PER_SECOND as f32;
                let might = trail.map_or(1.0, |trail| trail.might);
                let committed = trail.and_then(|trail| trail.committed).map(|when| (now - when).max(0.0));
                let for_you = shot.target.map(usize::from) == Some(PLAYER);
                let weapon = sim.world.looks_like(shot.owner.into(), shot.weapon);
                let flying = Flying { shot, weapon, at, way, long, might, now, committed, for_you };
                shots::draw(&flying, &colors, view, &mut glow, &mut smoke);
                let (color, strength) = shots::lights(weapon, &colors, might);
                passing.shot(at, color, strength * set.blast_light);
            }
        }
    }
    glow.brighter = 0.0;
    stakes::draw(&sim, &shines.lights(), fixed.overstep_fraction() - 1.0, view, &mut glow);
    // It is for whoever has to dodge, and not for somebody who watches that later from over there.
    let dodge_ring = if sim.is_replay() && !controls.as_flown { 0.0 } else { set.dodge_ring };
    if sim.world.jousts() {
        joust::draw_light(&sim.world, &shown, now, view, &mut glow);
        joust::draw_ring(&sim.world, &shown, -behind, view, &mut glow);
    }
    if sim.world.grabs() {
        let middle = vec3(sim.player().middle()) - vec3(sim.player().position) + shown.0[PLAYER].position;
        grab::draw_ring(&sim.world, middle, -behind, view, &mut glow);
        if let Some((_, left)) = sim.world.grab_comes(PLAYER) {
            shots::closing_in(middle, left.to_num::<f32>() + behind, dodge_ring, view, &mut glow);
        }
    }
    if let Some(first) = sim.world.threats(PLAYER).first().filter(|first| first.committed) {
        let middle = vec3(sim.player().middle()) - vec3(sim.player().position) + shown.0[PLAYER].position;
        shots::closing_in(middle, first.seconds.to_num::<f32>() + behind, dodge_ring, view, &mut glow);
    }
    let lure = sides.of(sim.fight().lead(1), Slot::Shoulders.mount()).hot;
    lines::draw_lure(&sim.world, behind, lure, view, &mut glow, &mut smoke);
    for drone in &sim.world.drones {
        let velocity = vec3(drone.velocity);
        let (at, way) = (vec3(drone.position) - velocity * behind, velocity.normalize_or(Vec3::Y));
        let hot = sides.of(drone.owner.into(), Slot::Shoulders.mount()).hot;
        if sim.world.mechs[usize::from(drone.owner)].has_lamp() {
            lines::draw_lamp(at, lines::burns(&sim, drone, behind), hot, view, &mut glow);
            if look.shown == Style::Plain {
                let ends = (Vec4::splat(0.8), Vec4::splat(1.0));
                smoke.stripe(at - Vec3::Y * 2.0, at + Vec3::Y * 2.0, (1.4, 1.4), (0.35, 0.75), view, ends);
            }
            continue;
        }
        let flicker = 1.0 + 0.2 * ((drone.id * 29 + sim.world.tick * 7) as f32).sin();
        // Its engines draw the circle it flies.
        let tail = at - velocity * 0.11 * flicker;
        glow.stripe(tail, at, (0.2, 1.5), (0.1, 0.7), view, ((hot * 0.2).extend(1.0), (hot * 0.9 + 0.4).extend(1.0)));
        glow.spot(at - way * 1.5, 2.6, view, (hot * 0.8 + 0.3).extend(1.0));
        pack::draw_sight(&sim.world, drone, at, behind, hot, view, &mut glow);
        if look.shown == Style::Plain {
            let ends = (Vec4::splat(0.8), Vec4::splat(1.0));
            smoke.stripe(at - way * 3.0, at + way * 3.0, (1.6, 0.6), (0.35, 0.75), view, ends);
        }
    }
    for (index, shown) in shown.0.iter().enumerate().take(sim.world.mechs.len()) {
        let mech = &sim.world.mechs[index];
        let shell = guns.iter().find(|(drawn, _)| drawn.mech == index && look.shown == Style::Art && carapace::has_one(mech));
        if let Some((slot, (_, body))) = mech.guard().filter(|_| mech.alive()).zip(shell) {
            // While its plates go home again the light has gone out.
            let up = carapace::lit(body.drive.plates) * if mech.guarding().is_some() { 1.0 } else { 0.0 };
            if up > 0.0 {
                let hits: Vec<_> = combat
                    .ripples
                    .iter()
                    .filter(|ripple| ripple.owner == index)
                    .map(|ripple| (ripple.way, now - ripple.born))
                    .collect();
                let worn = 1.0 - mech.guard_left(&sim.world.rig(index).weapons[slot.mount()]).to_num::<f32>();
                let wall = carapace::Wall { up, worn, hits: &hits };
                carapace::draw(&wall, mech, shown.position, sides.of(index, slot.mount()).hot, now, view, &mut glow, &mut smoke);
            }
        } else if let Some(slot) = mech.guarding().filter(|_| mech.alive()) {
            let ripples = combat.ripples.iter().filter(|ripple| ripple.owner == index);
            let ripples: Vec<_> = ripples.map(|ripple| (ripple.way, now - ripple.born)).collect();
            let plate = guns
                .iter()
                .find(|(drawn, _)| drawn.mech == index && look.shown == Style::Art)
                .and_then(|(_, body)| body.bulwark());
            let worn = 1.0 - mech.guard_left(&sim.world.rig(index).weapons[slot.mount()]).to_num::<f32>();
            if let Some(plate) = plate {
                let state = bulwark::State { worn, fresh: mech.weapons[slot.mount()].windup > 0, blows: &ripples };
                bulwark::draw(&plate, &state, sides.of(index, slot.mount()).hot, now, view, &mut glow);
                continue;
            }
            let ahead = vec3(mech_sim::mech::look(mech.aim_yaw, 0));
            let shield = Shield { middle: shown.position + Vec3::Y * 9.0, ahead, open: 1.0, store: worn * 0.6 };
            draw_shield(&shield, &ripples, sides.of(index, slot.mount()).hot, now, view, &mut glow);
        }
        let Some(slot) = mech.ward().filter(|_| mech.alive()) else { continue };
        let own = &sim.world.rig(index).weapons[slot.mount()];
        let left = seconds(mech.weapons[slot.mount()].left.into()) + behind;
        let up = own.ward_time.to_num::<f32>() - left;
        let store = mech.wards[usize::from(slot == Slot::LeftHand)] / own.ward_most.max(mech_sim::Fp::ONE);
        let shield = Shield {
            middle: shown.position + Vec3::Y * 9.0,
            ahead: vec3(mech_sim::mech::look(mech.aim_yaw, 0)),
            // It springs open, and is drawn in when its time is up.
            open: (up / 0.16).clamp(0.0, 1.0).min((left / 0.12).clamp(0.0, 1.0)),
            store: store.to_num(),
        };
        let ripples = combat.ripples.iter().filter(|ripple| ripple.owner == index);
        let ripples: Vec<_> = ripples.map(|ripple| (ripple.way, now - ripple.born)).collect();
        let hot = sides.of(index, slot.mount()).hot;
        draw_shield(&shield, &ripples, hot, now, view, &mut glow);
        let gun = muzzle(&sim.world, index, slot, shown.position, &look, &guns);
        glow.spot(gun, 2.5 + 6.0 * shield.store, view, hot.extend(1.0) * (0.5 + shield.store));
        glow.spot(gun, 0.8 + 2.4 * shield.store, view, Vec4::splat(4.0));
    }
    for mark in &sim.world.marked {
        let whole = sim.world.rig(usize::from(mark.owner)).weapons[usize::from(mark.mount)].mortar_fall.to_num::<f32>();
        let left = seconds(mark.ticks.into()) + behind;
        draw_mark(vec3(mark.at), (left / whole).clamp(0.0, 1.0), side(sim.team(usize::from(mark.owner))).hot, view, &mut glow);
    }
    for burning in &combat.flares {
        let flare = sim.world.flares.iter().find(|flare| flare.id == burning.id);
        let left = flare.map_or(0.0, |flare| sim.world.tuning.flare_burn.to_num::<f32>() - seconds(flare.age.into()));
        draw_flare(burning, (left / DIMS).clamp(0.0, 1.0), now, view, &mut glow, &mut smoke);
    }
    for (index, shown) in shown.0.iter().enumerate().take(sim.world.mechs.len()) {
        for gun in glowing(&sim.world, index) {
            let Glow { slot, full, size, .. } = gun;
            let at = muzzle(&sim.world, index, slot, shown.position, &look, &guns);
            let hot = gun.color(&sides.of(index, slot.mount()));
            if gun.flash {
                draw_flash(at, size, view, &mut glow);
            }
            if gun.plasma {
                let size = plasma::size(&sim.world, index, slot.mount());
                plasma::gathers(at, full, size, hot, now, view, &mut glow);
                continue;
            }
            if sim.world.mechs[index].loadout.weapon(slot) == Weapon::Swell {
                long_guns::draw_gathering(at, long_guns::ahead(&sim.world, index), full, hot, now, view, &mut glow);
                continue;
            }
            glow.spot(at, (2.0 + 7.0 * full) * size, view, hot.extend(1.0) * (0.4 + 0.9 * full));
            glow.spot(at, (1.0 + 2.6 * full) * size, view, Vec4::splat(4.0));
            match sim.world.mechs[index].loadout.weapon(slot) {
                // Small ones play round the gun before the great one.
                Weapon::Arc => {
                    for spark in 0..3 {
                        let seed = sim.world.tick / 2 * 13 + spark * 101 + index as u32;
                        let turn = (seed.wrapping_mul(2_654_435_761) >> 20) as f32;
                        let away = Vec3::new(turn.sin(), (turn * 0.37).cos(), (turn * 1.7).sin()) * (1.5 + 3.5 * full);
                        draw_bolt((at, at + away), seed, (0.4 + 0.5 * full, 1.0), hot, view, &mut glow);
                    }
                }
                Weapon::Rifle => {
                    if let Some((_, to)) = sim.world.rifle_line(index) {
                        let own = &sim.world.rig(index).weapons[slot.mount()];
                        let left = seconds(sim.world.mechs[index].weapons[slot.mount()].windup.into()) + behind;
                        let nears = gun.flash.then(|| 1.0 - (left / own.rifle_flash.to_num::<f32>()).clamp(0.0, 1.0));
                        long_guns::draw_sight((at, vec3(to)), nears, hot, view, &mut glow);
                    }
                }
                Weapon::Rail => {
                    if let Some(way) = sim.world.mechs[index].beam {
                        draw_aim(at, vec3(way).normalize_or(Vec3::NEG_Z), full, hot, now, view, &mut glow);
                    }
                }
                _ => {}
            }
        }
    }
    for (drawn, body) in guns.iter().filter(|_| look.shown == Style::Art) {
        let Some(mech) = sim.world.mechs.get(drawn.mech).filter(|mech| mech.alive()) else { continue };
        if let Some(bristling) = mech.bristling(&sim.world.rig(drawn.mech)) {
            quills::draw_tips(bristling, (drawn, body), sides.right_hand(drawn.mech).hot, view, &mut glow);
        }
    }
    for slug in &combat.slugs {
        draw_slug(slug, (now - slug.born).max(0.0), sides.right_hand(slug.owner).hot, view, &mut glow, &mut smoke);
    }
    for needle in &combat.needles {
        long_guns::draw_needle(needle, now, sides.right_hand(needle.owner).hot, view, &mut glow);
    }
    for bolt in &combat.bolts {
        let age = (now - bolt.born).max(0.0);
        // It strikes again and again along the same way, and then the last one fades.
        let seed = bolt.seed.wrapping_add((age.min(0.24) * 30.0) as u32 * 977);
        let flicker = 0.75 + 0.25 * (age * 140.0).sin();
        let strong = flicker * (1.0 - ((age - 0.2) / (BOLT - 0.2)).clamp(0.0, 1.0)).powi(2);
        let hot = sides.of(bolt.owner, holding(&sim.world, bolt.owner, Weapon::Arc)).hot;
        draw_bolt((bolt.from, bolt.to), seed, (strong, 1.0), hot, view, &mut glow);
        if bolt.lands {
            glow.spot(bolt.to, 13.0 * strong, view, hot.extend(1.0) * strong);
            glow.spot(bolt.to, 5.0 * strong, view, Vec4::splat(6.0) * strong);
        }
    }
    for stop in combat.stops.iter().filter(|stop| stop.owner < shown.0.len()) {
        let contact = Contact {
            at: shown.0[stop.owner].position + stop.at,
            way: stop.way,
            half: stop.half,
            wide: 9.0,
            hot: sides.of(stop.by, stop.mount).hot,
            shield: shield_light(&sim.world, &sides, stop.owner),
            left: 1.0,
            mine: stop.owner == PLAYER,
        };
        stemmed::burst(&contact, (now - stop.born).max(0.0), view, &mut glow);
    }
    for ray in combat.rays.iter().filter(|ray| ray.owner < sim.world.mechs.len()) {
        let behind = 1.0 - fixed.overstep_fraction();
        let line = |hand: Slot| line_of(&sim.world, ray, hand, &shown, &look, &guns, behind);
        let (from, to) = line(ray.slot);
        if let Some((met, contact)) = stemmed_by(ray, (from, to), &sim.world, &sides, now) {
            stemmed::splash(&contact, now, view, &mut glow);
            passing.beam(contact.at - contact.way * 3.0, contact.at, view.translation, contact.hot, met * set.blast_light);
        }
        let draws = if ray.thin { draw_strand } else { draw_ray };
        let hot = sides.of(ray.owner, ray.slot.mount()).hot;
        let from = if ray.strand == JOINED && sim.world.mechs[ray.owner].has_twins() {
            let left = line(Slot::LeftHand).0;
            let strong = ((now - ray.since) / OPENS + 0.2).clamp(0.0, 1.0) * (1.0 - ((now - ray.seen) / CLOSES).clamp(0.0, 1.0));
            let way = between_barrels(ray.owner, [from, left], to, &look, &guns);
            twin::feed([from, left], (way, to), hot, strong, now, view, &mut glow)
        } else {
            from
        };
        if let Some((kind, half)) = ray.river {
            let left = 1.0 - ((now - ray.seen) / CLOSES).clamp(0.0, 1.0);
            let mine = ray.owner == PLAYER;
            let flow = Flow {
                kind,
                half,
                from,
                to,
                // What a shield does with it is drawn below.
                lands: ray.lands && ray.met.is_none_or(|met| !met.ends),
                parts: ray.met.filter(|met| !met.ends).map(|met| {
                    let way = (to - from).normalize_or(Vec3::NEG_Z);
                    let gap = shown.0[usize::from(met.whose)].position + Vec3::Y * 10.0 - from;
                    Parts { along: (vec3(met.at) - from).dot(way), off: gap - way * gap.dot(way), half: met.half.to_num() }
                }),
                age: now - ray.since,
                left,
                floor: ground_under(&sim, from),
                mine,
            };
            river::draw(&flow, hot, now, view, &mut glow, &mut smoke);
            passing.beam(from, to, view.translation, hot, 3.0e6 * half * left * set.blast_light);
            continue;
        }
        draws(ray, hot, (from, to), now, view, &mut glow);
        let left = 1.0 - ((now - ray.seen) / CLOSES).clamp(0.0, 1.0);
        let strength = if ray.thin { 1.2e7 } else { 6.0e7 } * ray.size;
        passing.beam(from, to, view.translation, hot, strength * left * set.blast_light);
    }
    for whip in &combat.whips {
        draw_whip(whip, (now - whip.born).max(0.0), view, &mut glow);
    }
    barrage.draw(&sim.world, fixed.overstep_fraction(), view, &mut glow);
    maw::draw(&barrel, now, view, &mut glow);
    let swords = guns.iter().filter(|(drawn, _)| look.shown == Style::Art && drawn.present);
    let swords =
        swords.filter(|(drawn, _)| sim.world.mechs.get(drawn.mech).is_some_and(|mech| mech.alive() && greatsword::has_one(mech)));
    let swords = swords.map(|(drawn, body)| (drawn.mech, body.at, body.fists(), body.blades()));
    greatsword::draw((&wakes, &sim), swords, |unit| sides.right_hand(unit).hot, view, &mut glow);
    firebrand::draw(&edges, |unit| sides.right_hand(unit).hot, now, view, &mut glow);
    rip::draw(&seams, now, view, &mut glow);
    lines::draw(&lines, |unit| sides.right_hand(unit).hot, now, view, &mut glow, &mut smoke);
    tempest::draw(&tempest, |unit| sides.right_hand(unit).hot, now, view, &mut glow);
    if sim.world.has_great_shot() {
        barrage::lane(&sim.world, fixed.overstep_fraction(), view, &mut glow);
        let from = muzzle(&sim.world, PLAYER, Slot::RightHand, shown.player().position, &look, &guns);
        barrage::great_shot(&sim.world, from, fixed.overstep_fraction(), view, &mut glow);
    }
    for (index, troop) in sim.light().iter().enumerate().filter(|(_, troop)| troop.alive()) {
        let unit = sim.world.mechs.len() + index;
        let (at, hot) = (shown.0[unit].position, side(sim.team(unit)).hot.extend(1.0));
        if troop.gun.windup > 0 {
            // Its gun fills for as long as there is to get out of the way.
            let whole = troop.kind.windup(&sim.world.tuning).to_num::<f32>() * TICKS_PER_SECOND as f32;
            let full = 1.0 - (f32::from(troop.gun.windup) / whole.max(1.0)).min(1.0);
            // A heavy one is seen from far off, flashes once its aim stands still, and a machine gun only gets hot.
            let large = match troop.kind {
                TroopKind::Stoker | TroopKind::Grouper => {
                    if troop.flashes() {
                        3.4
                    } else {
                        2.1
                    }
                }
                kind if kind.streams() => 0.45,
                _ => 1.0,
            };
            for end in gaits.gun_ends(index).unwrap_or_else(|| vec![at + Vec3::Y * 6.4]) {
                glow.spot(end, large * (1.4 + 5.0 * full), view, hot * (0.4 + 0.9 * full));
                glow.spot(end, large * (0.7 + 1.8 * full), view, Vec4::splat(4.0));
            }
        }
        let engines = gaits.engines(index);
        if !engines.is_empty() {
            for (seed, (from, way, push)) in engines.iter().enumerate() {
                let flicker = 1.0 + 0.2 * ((seed as u32 * 17 + unit as u32 * 31 + sim.world.tick * 7) as f32).sin();
                let to = *from + *way * (1.0 + 8.5 * push) * flicker;
                glow.stripe(to, *from, (0.15, 0.85), (0.1, 0.8), view, (hot * 0.1, hot));
                glow.spot(*from, 0.8 + 0.9 * push, view, hot * 0.7);
            }
        } else if troop.kind == TroopKind::Skate {
            // Its fans carry it.
        } else if sim.world.is_flier(troop) {
            // Its thrusters push it along.
            let flicker = 1.0 + 0.2 * ((unit as u32 * 31 + sim.world.tick * 7) as f32).sin();
            let going = shown.0[unit].velocity;
            let speed = (going.length() / troop.top_speed(&sim.world.tuning, true).to_num::<f32>().max(1.0)).min(1.5);
            let from = at + Vec3::Y * 7.0 + Quat::from_rotation_y(shown.0[unit].body_yaw) * Vec3::Z * 2.6;
            let to = from - going.normalize_or(Vec3::Y) * (2.0 + 9.0 * speed) * flicker;
            glow.stripe(to, from, (0.3, 1.5), (0.1, 0.8), view, (hot * 0.1, hot));
        } else if !troop.grounded {
            // It comes down on its thrusters.
            let flicker = 1.0 + 0.2 * ((unit as u32 * 31 + sim.world.tick * 7) as f32).sin();
            glow.stripe(at - Vec3::Y * 9.0 * flicker, at + Vec3::Y * 3.0, (0.4, 2.4), (0.1, 0.8), view, (hot * 0.1, hot));
        }
    }
    for particle in &combat.particles {
        draw_particle(particle, view, &mut glow, &mut smoke);
    }
    commit::draw(&plan, shown.player().position, view, &mut glow);
    topple::draw(&sim.world, &lanes, now, view, &mut glow);
    beacon::draw(&sim.world, fixed.overstep_fraction(), shown.player().position, view, &mut glow);
    lesson::draw(&sim, fixed.overstep_fraction(), view, &mut glow);

    let (mut glow, mut smoke) = (Some(glow), Some(smoke));
    for (Batch(glows), mesh) in &batches {
        let quads = if *glows { glow.take() } else { smoke.take() };
        if let Some(quads) = quads {
            let _ = meshes.insert(&mesh.0, quads.into_mesh());
        }
    }
}

/// A shield as it stands.
struct Shield {
    middle: Vec3,
    ahead: Vec3,
    /// From 0 to 1: how far it has opened, and how much it has swallowed of what it can.
    open: f32,
    store: f32,
}

/// A net of light over the front of a mech. It is faint, since its pilot has to see through it, and flares up
/// where something strikes it.
fn draw_shield(shield: &Shield, ripples: &[(Vec3, f32)], hot: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    /// How far it reaches to each side, down and up.
    const SIDE: f32 = 1.45;
    const DOWN: f32 = -0.62;
    const UP: f32 = 0.95;
    const THREADS: i32 = 9;
    const STEPS: i32 = 12;
    let right = shield.ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    let radius = DOME * (0.35 + 0.65 * shield.open);
    // Across from -1 to 1, and up from 0 to 1.
    let place = |across: f32, high: f32| {
        let (side, front) = (across * SIDE).sin_cos();
        let (up, flat) = (DOWN + (UP - DOWN) * high).sin_cos();
        (right * side + shield.ahead * front) * flat + Vec3::Y * up
    };
    let lit = |way: Vec3| {
        let waves = ripples.iter().map(|(from, age)| {
            let (far, old) = (way.distance(*from), age / RIPPLE);
            let front = (far - 1.5 * old) / 0.24;
            (-front * front).exp() * (1.0 - old).max(0.0) * 1.8
        });
        waves.sum::<f32>()
    };
    let point = |across: f32, high: f32, half: f32, base: f32| {
        let way = place(across, high);
        let shine = (base + lit(way)) * shield.open;
        let at = shield.middle + way * radius;
        let half = half.max(view.translation.distance(at) * 0.0008);
        (at, half, (hot * 0.55 + 0.25 * shine).extend(1.0) * shine)
    };
    let base = 0.13 + 0.3 * shield.store + 0.03 * (now * 9.0).sin();
    // Threads that lean one way and the other cross in a net.
    for thread in -THREADS..=THREADS {
        for lean in [-1.0, 1.0] {
            let start = thread as f32 / THREADS as f32 * 1.35;
            let line = (0..=STEPS).map(|step| step as f32 / STEPS as f32).map(|high| (start + lean * (high - 0.5) * 0.7, high));
            let line: Vec<_> =
                line.filter(|(across, _)| across.abs() <= 1.0).map(|(across, high)| point(across, high, 0.12, base)).collect();
            glow.band(&line, 0.35, view);
        }
    }
    let rim = base * 2.4 + 0.12;
    for high in [0.0, 1.0] {
        glow.band(
            &(-STEPS..=STEPS).map(|step| point(step as f32 / STEPS as f32, high, 0.3, rim)).collect::<Vec<_>>(),
            0.35,
            view,
        );
    }
    for across in [-1.0, 1.0] {
        glow.band(&(0..=STEPS).map(|step| point(across, step as f32 / STEPS as f32, 0.3, rim)).collect::<Vec<_>>(), 0.35, view);
    }
    for (way, age) in ripples {
        let left = (1.0 - age / 0.2).max(0.0);
        glow.spot(shield.middle + *way * radius, 2.0 + 4.0 * left, view, (hot * 0.6 + 0.8).extend(1.0) * left);
    }
}

/// All that a shield swallowed, on its way back: a bow of light as wide as a mech is tall. `power` is 1 when it
/// is full.
fn draw_wave(at: Vec3, way: Vec3, power: f32, hot: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    const STEPS: i32 = 10;
    let across = way.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = across.cross(way);
    let power = power.clamp(0.0, 1.0);
    let bow = |lean: f32, wide: f32, half: f32, back: f32, color: Vec3, strong: f32| {
        let axis = across * lean.cos() + up * lean.sin();
        let point = |step: i32| {
            let share = step as f32 / STEPS as f32;
            let (side, front) = (share * 1.25).sin_cos();
            let thin = (1.0 - share * share).max(0.02);
            let shiver = 1.0 + 0.15 * (now * 47.0 + share * 9.0 + lean * 5.0).sin();
            (
                at + axis * side * wide - way * (back + (1.0 - front) * wide),
                half * thin * shiver,
                color.extend(1.0) * strong * thin,
            )
        };
        (-STEPS..=STEPS).map(point).collect::<Vec<_>>()
    };
    let wide = 10.0 + 9.0 * power;
    for (lean, share) in [(0.0, 1.0), (0.5, 0.6), (-0.5, 0.6), (std::f32::consts::FRAC_PI_2, 0.62)] {
        glow.band(&bow(lean, wide * share, 3.6 + 2.6 * power, 0.0, hot * 0.7, 0.9), 0.5, view);
        glow.band(&bow(lean, wide * share, 0.9 + 0.7 * power, 0.0, hot * 0.4 + 5.0, 1.0), 0.8, view);
        // Fainter ones follow it.
        glow.band(&bow(lean, wide * share * 0.8, 2.6, 7.0, hot * 0.4, 0.6), 0.3, view);
    }
    glow.spot(at, 9.0 + 7.0 * power, view, hot.extend(1.0) * 0.8);
}

/// Where a shell will land: a ring as wide as it is dangerous, another that closes to the middle as it comes
/// down, and a thread of light up to where it falls from. `left` goes from 1 to 0.
fn draw_mark(at: Vec3, left: f32, hot: Vec3, view: &Transform, glow: &mut Quads) {
    const WIDE: f32 = 15.0;
    let at = at + Vec3::Y * 0.5;
    let shows = ((1.0 - left) * 8.0).min(1.0);
    // It blinks faster and faster.
    let blink = 0.75 + 0.25 * (40.0 / (left + 0.35)).sin();
    let color = hot.extend(1.0) * shows * blink;
    glow.hoop(at, WIDE, 0.9, color * 0.8);
    glow.hoop(at, WIDE * left + 0.6, 0.6, color);
    let thread = 90.0 * shows;
    glow.stripe(at, at + Vec3::Y * thread, (0.55, 0.1), (0.5, 0.9), view, (color * 0.7, color * 0.0));
}

/// The line along which a rail gun is about to fire: thin, and brighter the nearer that is. It goes through
/// walls, as the slug will.
fn draw_aim(from: Vec3, way: Vec3, full: f32, hot: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    const LONG: f32 = 1_400.0;
    // It holds still at the end, and says so.
    let set = full > 0.84;
    let blink = if set { 0.6 + 0.4 * (now * 110.0).sin() } else { 1.0 };
    let color = (hot * (0.25 + 0.5 * full) + if set { 1.6 } else { 0.0 }) * blink;
    let point = |step: i32| {
        let at = from + way * LONG * (step as f32 / 24.0).powi(2);
        let far = view.translation.distance(at);
        (at, (0.1 + 0.16 * full).max(far * (0.0008 + 0.0007 * full)), color.extend(1.0))
    };
    glow.band(&(0..=24).map(point).collect::<Vec<_>>(), 0.4, view);
}

/// A slug that has gone by: a white line that is there for a blink, rings of air thrown off it, and the thin
/// cloud it leaves, which spreads and is gone. `age` in seconds.
fn draw_slug(slug: &Slug, age: f32, hot: Vec3, view: &Transform, glow: &mut Quads, smoke: &mut Quads) {
    let (from, long) = (slug.from, slug.from.distance(slug.to));
    let way = (slug.to - from) / long.max(0.01);
    let places: Vec<f32> =
        (0..48).map(|step| 2.0 * step as f32 * (1.0 + step as f32 * 0.4)).take_while(|at| *at < long).collect();
    let places = || places.iter().copied().chain([long]);
    let flash = 1.0 - age / SLUG_FLASH;
    if flash > 0.0 {
        let line = |half: f32, color: Vec3| {
            let point = |at: f32| {
                let far = view.translation.distance(from + way * at);
                (from + way * at, (half * flash).max(far * 0.0012), color.extend(1.0) * flash)
            };
            places().map(point).collect::<Vec<_>>()
        };
        glow.band(&line(7.0, hot * 0.8), 0.6, view);
        glow.band(&line(1.9, Vec3::splat(9.0)), 1.0, view);
        glow.spot(from, 16.0 * flash, view, (hot * 1.4).extend(1.0) * flash);
    }
    // Wound like a drill, wider the longer it hangs.
    let old = age / SLUG_AIR;
    let left = (1.0 - old).powi(2);
    let cloud = |at: f32| {
        let shows = (at / 14.0).min(1.0) * left;
        let lit = Vec3::splat(0.75) + hot * 0.5 * (-age * 7.0).exp();
        (from + way * at, 0.5 + 2.3 * old.sqrt(), lit.extend(0.34 * shows))
    };
    smoke.band(&places().map(cloud).collect::<Vec<_>>(), 0.0, view);
    let (right, up) = way.any_orthonormal_pair();
    let coil = |step: usize| {
        let at = step as f32 * 2.6;
        let (sin, cos) = (at * 0.42).sin_cos();
        let off = (right * cos + up * sin) * (0.7 + 4.2 * old.sqrt());
        let shows = (1.0 - at / 240.0).max(0.0) * (1.0 - age / 0.7).max(0.0);
        (from + way * at + off, 0.28, (hot * 0.8 + 0.5).extend(1.0) * shows)
    };
    if age < 0.7 {
        let steps = (long.min(240.0) / 2.6) as usize;
        glow.band(&(0..steps).map(coil).collect::<Vec<_>>(), 0.3, view);
    }
    if age < 0.4 {
        let grown = age / 0.4;
        for (at, wide) in [(5.0, 8.0), (16.0, 6.0), (34.0, 4.6), (60.0, 3.6)] {
            let color = Vec3::splat(1.0).extend(0.5) * (1.0 - grown).powi(2);
            let (at, radius) = (from + way * at, 1.0 + wide * grown.sqrt() * 1.6);
            smoke.ring(at, (right, up), radius, 0.5 + 0.8 * grown, color);
        }
    }
}

/// The air that closes behind a shot that has just gone by: a pale line, thickest beside the player, and a ring that
/// opens round it. `age` in seconds.
fn draw_whip(whip: &Whip, age: f32, view: &Transform, glow: &mut Quads) {
    const LONG: f32 = 46.0;
    let left = 1.0 - (age / WHIP).min(1.0);
    let strong = (0.35 + 0.65 * whip.close) * left * left;
    let color = Vec3::splat(1.6) + DARING * 0.45;
    let point = |step: i32| {
        let along = step as f32 / 6.0;
        let thin = 1.0 - along * along;
        // It runs on after the shot.
        (whip.at + whip.way * LONG * (along + 0.5 * age / WHIP), 0.15 + 0.75 * thin * left, color.extend(1.0) * strong * thin)
    };
    glow.band(&(-6..=6).map(point).collect::<Vec<_>>(), 0.35, view);
    let radius = 1.5 + (4.0 + 6.0 * whip.close) * (1.0 - left * left);
    glow.ring(whip.at, whip.way.any_orthonormal_pair(), radius, 0.3 + 0.4 * left, color.extend(1.0) * strong * 0.5);
}

/// One of the thin beams of a fan.
fn draw_strand(ray: &Ray, hot: Vec3, (from, to): (Vec3, Vec3), now: f32, view: &Transform, glow: &mut Quads) {
    let long = from.distance(to);
    let way = (to - from) / long.max(0.01);
    let left = ((now - ray.since) / OPENS + 0.2).clamp(0.0, 1.0) * (1.0 - ((now - ray.seen) / CLOSES).clamp(0.0, 1.0));
    let line = |half: f32, color: Vec3| {
        let point = |step: i32| {
            let at = long * (step as f32 / 12.0).powi(2);
            let place = from + way * at;
            let wave = (at * 0.16 - now * 60.0 + f32::from(ray.strand) * 1.7).sin();
            let half = (half * (1.0 + 0.16 * wave) * left).max(view.translation.distance(place) * 0.0009);
            (place, half, (color * (1.0 + 0.25 * wave)).extend(1.0) * left)
        };
        (0..=12).map(point).collect::<Vec<_>>()
    };
    glow.band(&line(2.7, hot * 0.75), 0.8, view);
    glow.band(&line(0.75, hot * 0.4 + 5.0), 1.0, view);
    if ray.strand == 0 {
        glow.spot(from, 7.0, view, hot.extend(1.0) * left);
        glow.spot(from, 3.0, view, Vec4::splat(6.0) * left);
    }
    if ray.lands && ray.met.is_none() {
        glow.spot(to, 5.5, view, (hot * 0.7 + 0.6).extend(1.0) * left);
    }
}

/// White-hot magnesium with a halo, on a line of smoke that it lights itself. `heat` goes from 1 to 0 as it
/// burns out.
fn draw_flare(burning: &Burning, heat: f32, now: f32, view: &Transform, glow: &mut Quads, smoke: &mut Quads) {
    let mut line: Vec<(Vec3, f32, Paint)> = Vec::with_capacity(burning.points.len());
    for (index, &(at, when)) in burning.points.iter().enumerate() {
        let (at, last) = if when <= now || index == 0 {
            (at, false)
        } else {
            let (from, since) = burning.points[index - 1];
            (from.lerp(at, ((now - since) / (when - since)).clamp(0.0, 1.0)), true)
        };
        let age = ((now - when) / FLARE_SMOKE).clamp(0.0, 1.0);
        let lit = Vec3::splat(0.8) + FLARE * 0.9 * (-age * 9.0).exp() * heat;
        line.push((at, 0.6 + 3.2 * age.sqrt(), lit.extend(0.55 * (1.0 - age).powf(1.5))));
        if last {
            break;
        }
    }
    smoke.ribbon(&line, view);
    let (Some(&(head, ..)), Some(&(before, ..))) = (line.last(), line.iter().rev().nth(3)) else { return };
    if heat <= 0.0 {
        return;
    }
    let flicker = 1.0 + 0.16 * (now * 83.0 + burning.id as f32 * 2.4).sin() + 0.1 * (now * 141.0 + burning.id as f32).sin();
    let hot = FLARE.extend(1.0) * heat * flicker;
    // Drawn out while it is fast.
    glow.stripe(before, head, (0.3, 2.6), (0.1, 0.8), view, (hot * 0.3, hot * 1.8));
    glow.spot(head, 13.0 * flicker, view, hot * 0.14);
    glow.spot(head, 4.2 * flicker, view, hot * 0.9);
    glow.spot(head, 1.7, view, Vec4::splat(9.0) * heat);
}

/// What the shield of this mech glows with.
fn shield_light(world: &World, sides: &Sides, index: usize) -> Vec3 {
    let hand = world.mechs.get(index).and_then(|mech| mech.guard().or(mech.ward()));
    sides.of(index, hand.unwrap_or(Slot::LeftHand).mount()).hot
}

/// Where a shield is in the way of a beam that is drawn along this line, and how strong the light there is.
fn stemmed_by(ray: &Ray, (from, to): (Vec3, Vec3), world: &World, sides: &Sides, now: f32) -> Option<(f32, Contact)> {
    let met = ray.met?;
    let whose = usize::from(met.whose);
    let way = (to - from).normalize_or(Vec3::NEG_Z);
    let at = if met.ends { to } else { from + way * (vec3(met.at) - from).dot(way) };
    let left = ((now - ray.since) / OPENS + 0.2).clamp(0.0, 1.0) * (1.0 - ((now - ray.seen) / CLOSES).clamp(0.0, 1.0));
    let half = ray.river.map_or(if ray.thin { 0.5 } else { 1.5 * ray.size }, |(_, half)| half);
    let contact = Contact {
        at,
        way,
        half,
        wide: met.half.to_num(),
        hot: sides.of(ray.owner, ray.slot.mount()).hot,
        shield: shield_light(world, sides, whose),
        left,
        mine: whose == PLAYER,
    };
    Some((if ray.thin { 4.0e6 } else { 3.0e7 * half.min(6.0).sqrt() } * left, contact))
}

/// A beam: a white middle in a color, with waves running along it and two threads wound round it.
fn draw_ray(ray: &Ray, hot: Vec3, (from, to): (Vec3, Vec3), now: f32, view: &Transform, glow: &mut Quads) {
    let long = from.distance(to);
    let way = (to - from) / long.max(0.01);
    let opens = ((now - ray.since) / OPENS + 0.2).clamp(0.0, 1.0);
    let left = 1.0 - ((now - ray.seen) / CLOSES).clamp(0.0, 1.0);
    // It closes to a thread before it is gone, and the first moment of it is the widest.
    let wide = opens * left * (1.0 + 0.5 * (-(now - ray.since) * 9.0).exp()) * ray.size;
    // A wider beam has less glow around it for its size, or that would be all its pilot sees.
    let halo = wide / ray.size.sqrt();
    let white = Vec3::splat(7.0);
    // Close together near the gun, where they are seen large.
    let places: Vec<f32> =
        (0..64).map(|step| 1.6 * (step as f32) * (1.0 + step as f32 * 0.21)).take_while(|at| *at < long).collect();
    let line = |half: f32, waves: f32, color: Vec3| {
        let point = |at: f32| {
            let wave = (at * 0.21 - now * 71.0).sin() * 0.6 + (at * 0.083 - now * 43.0).sin() * 0.4;
            let half = half * wide * (1.0 + waves * wave) * (0.55 + 0.45 * (at / 9.0).min(1.0));
            (from + way * at, half, (color * (1.0 + 0.5 * waves * wave)).extend(1.0) * left)
        };
        places.iter().map(|at| point(*at)).chain([point(long)]).collect::<Vec<_>>()
    };
    glow.band(&line(18.0 * halo / wide.max(0.01), 0.12, hot * 0.16), 0.3, view);
    glow.band(&line(9.0, 0.2, hot * 0.95), 1.0, view);
    glow.band(&line(3.6, 0.14, white), 1.0, view);
    let (right, up) = way.any_orthonormal_pair();
    for turn in [0.0, 0.5] {
        let thread = |step: usize| {
            let at = step as f32 * 2.2;
            // Neither runs evenly, or they would look like springs.
            let uneven = (at * 0.19 - now * 23.0 + turn * 9.0).sin() * (at * 0.071 + now * 17.0).cos();
            let (sin, cos) = ((at * 0.011 - now * 3.1 + turn + 0.08 * uneven) * TAU).sin_cos();
            let off = (right * cos + up * sin) * (5.0 + 2.2 * uneven + 0.012 * at) * wide * (at / 14.0).min(1.0);
            let bright = (0.55 + 0.7 * uneven).max(0.0) * (1.0 - at / 260.0);
            (from + way * at + off, 0.6, (hot * 0.8 + 0.8).extend(1.0) * left * bright)
        };
        let steps = (long.min(256.0) / 2.2) as usize;
        glow.band(&(0..steps).map(thread).collect::<Vec<_>>(), 1.0, view);
    }
    let flicker = 1.0 + 0.12 * (now * 190.0).sin();
    glow.spot(from, 9.0 * halo * flicker, view, hot.extend(1.0) * left);
    glow.spot(from, 4.6 * halo, view, white.extend(1.0) * left);
    if ray.lands && ray.met.is_none() {
        glow.spot(to, 17.0 * wide * flicker, view, (hot * 0.5).extend(1.0) * left);
        glow.spot(to, 7.0 * wide * flicker, view, (white * 0.8).extend(1.0) * left);
    }
}

fn draw_particle(particle: &Particle, view: &Transform, glow: &mut Quads, smoke: &mut Quads) {
    let part = particle.age / particle.life;
    let left = 1.0 - part;
    // Out fast, then slowly.
    let half = particle.from + (particle.to - particle.from) * (1.0 - left * left);
    match particle.kind {
        Look::Glow => glow.spot(particle.at, half * 1.6, view, particle.color.extend(1.0) * left),
        Look::Smoke => {
            // It thickens for a moment before it thins.
            let solid = particle.solid * left * (part * 8.0).min(1.0);
            smoke.spot(particle.at, half * 1.5, view, particle.color.extend(solid));
        }
        Look::Spark => {
            let tail = particle.at - particle.velocity * 0.035;
            let color = particle.color.extend(1.0) * left;
            glow.stripe(tail, particle.at, (half * 0.5, half * 1.6), (0.15, 0.8), view, (color * 0.2, color));
        }
        Look::Ring => {
            const PIECES: usize = 28;
            let (right, up) = (view.right(), view.up());
            let color = particle.color.extend(1.0) * left * left;
            let thick = half * 0.16 * left;
            let out = |piece: usize| {
                let angle = piece as f32 / PIECES as f32 * TAU;
                right * angle.cos() + up * angle.sin()
            };
            for piece in 0..PIECES {
                let (a, b) = (out(piece), out(piece + 1));
                let at = |way: Vec3, off: f32| particle.at + way * (half + off);
                glow.quad([at(a, -thick), at(a, thick), at(b, thick), at(b, -thick)], (0.5, 0.5), (color, color));
            }
        }
    }
}

fn light(combat: Res<Combat>, mut lights: Query<(&FlashLight, &mut PointLight, &mut Transform, &mut Visibility)>) {
    for (FlashLight(index), mut light, mut at, mut visibility) in &mut lights {
        let Some(flash) = combat.flashes.get(*index) else {
            // One that is dark still costs time on everything in its reach.
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let left = 1.0 - flash.age / flash.life;
        at.translation = flash.at;
        light.intensity = flash.strength * left * left;
        light.color = Color::linear_rgb(flash.color.x, flash.color.y, flash.color.z);
    }
}

/// Every beam as it is drawn at this moment: whose it is, which hand's, and where it begins and ends. Two streams that join are
/// one from each hand, up to where they do.
#[cfg(test)]
pub(crate) fn drawn_beams(
    (sim, combat, shown): (&Sim, &Combat, &Shown),
    look: &look::Look,
    guns: &Guns,
    behind: f32,
) -> Vec<(usize, Slot, Vec3, Vec3)> {
    let (world, now) = (&sim.world, seconds(sim.world.tick));
    let mut all = Vec::new();
    for ray in &combat.rays {
        let line = |hand| line_of(world, ray, hand, shown, look, guns, behind);
        if ray.strand == JOINED && world.mechs[ray.owner].has_twins() {
            let hands = [Slot::RightHand, Slot::LeftHand];
            let (ends, to) = (hands.map(|hand| line(hand).0), line(ray.slot).1);
            let way = between_barrels(ray.owner, ends, to, look, guns);
            let far = twin::joins(ends, way, to);
            all.extend(hands.map(|hand| (ray.owner, hand, line(hand).0, line(hand).0 + way * far)));
        } else {
            let (from, to) = line(ray.slot);
            all.push((ray.owner, ray.slot, from, to));
        }
    }
    let flashes = combat.slugs.iter().map(|slug| (slug.owner, slug.from, slug.to, slug.born, SLUG_FLASH));
    let needles = combat.needles.iter().map(|needle| (needle.owner, needle.from, needle.to, needle.born, needle.lasts()));
    let flashes = flashes.chain(needles).filter(|(.., born, lasts)| now - born < *lasts);
    all.extend(flashes.map(|(owner, from, to, ..)| (owner, Slot::RightHand, from, to)));
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::{Bot, Tuning};

    #[test]
    fn a_shot_leaves_the_drawn_barrel_and_lands_where_it_really_does() {
        let leaves = Leaves { from: Vec3::new(4.0, 50.0, -8.0), aside: Vec3::new(0.0, -7.0, 3.0), over: 60.0 };
        let way = Vec3::new(0.0, -0.8, -0.6);
        assert_eq!(leaves.shown(leaves.from), leaves.from + leaves.aside);
        let far = leaves.from + way * 80.0;
        assert_eq!(leaves.shown_on(far, way), (far, way));
        // On a straight line from one to the other.
        let near = leaves.from + way * 30.0;
        let (at, seems) = leaves.shown_on(near, way);
        let line = (leaves.from + way * leaves.over - leaves.from - leaves.aside).normalize();
        assert!(at.distance(near) < leaves.aside.length() && seems.angle_between(line) < 0.01, "{at} {seems}");
    }

    /// A fight between two bots, seen only through what `record` keeps.
    #[test]
    fn trails_follow_the_shots_and_fade_after_them() {
        let mut app = App::new();
        app.insert_resource(Sim::new(default(), default(), Tuning::default(), &[default(); 2]))
            .init_resource::<Combat>()
            .add_systems(Update, record);
        let mut bots = [Bot::new(1, 0), Bot::new(2, 0x8000)];
        let mut most = 0;
        for _ in 0..1_800 {
            let mut sim = app.world_mut().resource_mut::<Sim>();
            let inputs = [0, 1].map(|index| bots[index].think(&sim.world, index));
            sim.world.step(&inputs);
            app.update();
            let (sim, combat) = (app.world().resource::<Sim>(), app.world().resource::<Combat>());
            for shot in &sim.world.projectiles {
                let trail = combat.trails.iter().find(|trail| trail.id == shot.id).expect("every shot has a trail");
                assert_eq!(trail.points.back().unwrap().0, vec3(shot.position));
                assert!(trail.points.len() < 80);
                assert_eq!(trail.committed.is_some(), shot.committed);
            }
            most = most.max(combat.trails.len());
        }
        assert!(most > 20, "never more than {most} trails");
        let mut sim = app.world_mut().resource_mut::<Sim>();
        for _ in 0..700 {
            sim.world.step(&[default(); 2]);
        }
        app.update();
        assert!(app.world().resource::<Combat>().trails.is_empty());
    }

    #[test]
    fn the_meshes_keep_their_size_from_frame_to_frame() {
        let mut quads = Quads::default();
        let size = Quads::default().into_mesh().count_vertices();
        for _ in 0..500 {
            quads.spot(Vec3::ZERO, 1.0, &Transform::default(), Vec4::ONE);
        }
        assert_eq!(quads.into_mesh().count_vertices(), size);
    }
}
