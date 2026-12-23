//! Everything a fight throws about: bolts, missiles and their smoke, plasma, explosions.
//!
//! Hundreds of these can be on screen at once, so none of them is an entity. Each frame they are
//! all written into two meshes, one that glows and one that smokes, and drawn in two calls.

use crate::Draw;
use crate::camera::ChaseCamera;
use crate::effects::soft_spot;
use crate::look::{self, Style};
use crate::sim::{Happened, Shown, Sim, Team, step, vec3};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use mech_sim::{EventKind, Mech, PropKind, Slot, TICKS_PER_SECOND, Weapon};
use std::collections::VecDeque;
use std::f32::consts::TAU;

/// A colour that may be far brighter than white, and how solid it is.
type Paint = Vec4;

/// Seconds that what a shot leaves behind takes to fade.
fn trail_life(weapon: Weapon) -> f32 {
    match weapon {
        Weapon::Cannon => 0.4,
        Weapon::Missile => 1.1,
        Weapon::Plasma => 0.12,
        Weapon::Rotary => 0.08,
        Weapon::Shell => 0.35,
    }
}

/// The colours of each side: what is yours is blue, what your friends fire is a paler teal, and what is
/// coming for you is red.
pub struct Side {
    pub hot: Vec3,
    pub plasma: Vec3,
    smoke: Vec3,
}

pub fn side(team: Team) -> Side {
    match team {
        Team::Own => Side { hot: Vec3::new(0.5, 1.7, 4.6), plasma: Vec3::new(0.25, 3.0, 2.2), smoke: Vec3::new(0.62, 0.7, 0.82) },
        Team::Friend => {
            Side { hot: Vec3::new(0.3, 1.5, 1.9), plasma: Vec3::new(0.2, 1.8, 1.0), smoke: Vec3::new(0.6, 0.7, 0.74) }
        }
        Team::Foe => Side { hot: Vec3::new(5.0, 0.75, 0.3), plasma: Vec3::new(4.2, 0.4, 2.4), smoke: Vec3::new(0.8, 0.66, 0.6) },
    }
}

/// Where one shot has been, and when.
struct Trail {
    id: u32,
    weapon: Weapon,
    team: Team,
    points: VecDeque<(Vec3, f32)>,
}

/// One bit of an explosion.
#[derive(Clone, Copy)]
struct Particle {
    at: Vec3,
    velocity: Vec3,
    /// How fast it loses speed, and how hard it falls.
    drag: f32,
    fall: f32,
    age: f32,
    life: f32,
    /// Its half width at the start and at the end.
    from: f32,
    to: f32,
    color: Vec3,
    solid: f32,
    kind: Look,
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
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
        .add_systems(FixedUpdate, record.after(step))
        .add_systems(Update, (react, burn_and_smoke, move_along, draw, light).chain().in_set(Draw::Effects));
}

fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let spot = images.add(soft_spot());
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
    fn dice(&mut self) -> f32 {
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.dice >> 8) as f32 / 8_388_608.0 - 1.0
    }

    /// Any direction, and any length up to 1.
    fn scatter(&mut self) -> Vec3 {
        Vec3::new(self.dice(), self.dice(), self.dice()).clamp_length_max(1.0)
    }

    fn add(&mut self, particle: Particle) {
        self.particles.push(particle);
    }

    /// A flash, a fireball, sparks, and smoke that hangs about.
    fn explode(&mut self, at: Vec3, power: f32, tint: Vec3) {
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

    fn flash(&mut self, at: Vec3, color: Vec3, strength: f32, life: f32) {
        self.flashes.insert(0, Flash { at, color, strength, age: 0.0, life });
        self.flashes.truncate(LIGHTS);
    }
}

/// Where every shot is at the end of each tick, so that a trail is the same at any frame rate.
fn record(sim: Res<Sim>, mut combat: ResMut<Combat>) {
    let combat = &mut *combat;
    let world = &sim.world;
    if world.tick < combat.last_tick {
        // Started again: the old shots' numbers will be used by new ones.
        combat.trails.clear();
    }
    combat.last_tick = world.tick;
    let now = seconds(world.tick);
    for event in &world.events {
        if let EventKind::Launched { id, weapon, at, .. } = event.kind {
            let points = VecDeque::from([(vec3(at), now - 1.0 / TICKS_PER_SECOND as f32)]);
            combat.trails.push(Trail { id, weapon, team: sim.team(event.mech), points });
        }
        // Up to where it ended, which is never where a tick left it.
        if let EventKind::Hit { id, at, .. } | EventKind::Burst { id, at, .. } = event.kind
            && let Some(trail) = combat.trails.iter_mut().find(|trail| trail.id == id)
        {
            trail.points.push_back((vec3(at), now));
        }
    }
    // Both are in the order they were fired in.
    let mut shots = world.projectiles.iter().peekable();
    for trail in &mut combat.trails {
        while shots.peek().is_some_and(|shot| shot.id < trail.id) {
            shots.next();
        }
        if let Some(shot) = shots.next_if(|shot| shot.id == trail.id) {
            trail.points.push_back((vec3(shot.position), now));
        }
        let life = trail_life(trail.weapon);
        // One more than shows, so that the tail fades away rather than being cut off.
        while trail.points.get(1).is_some_and(|(_, when)| now - when > life) {
            trail.points.pop_front();
        }
    }
    combat.trails.retain(|trail| trail.points.back().is_some_and(|(_, when)| now - when <= trail_life(trail.weapon)));
}

fn seconds(tick: u32) -> f32 {
    tick as f32 / TICKS_PER_SECOND as f32
}

/// Every laser cannon of a mech's that is about to fire: its slot, and where it is as this frame shows it.
fn glowing(mech: &Mech, shown: Vec3) -> impl Iterator<Item = (Slot, Vec3)> {
    let glows = |slot: &Slot| mech.loadout.weapon(*slot) == Weapon::Cannon && mech.weapons[slot.mount()].windup > 0;
    let slots = Slot::MOUNTS.into_iter().filter(glows);
    slots.map(move |slot| (slot, vec3(mech.muzzle(slot)) - vec3(mech.position) + shown))
}

/// Burning powder, whoever fires it.
const POWDER: Vec3 = Vec3::new(3.2, 1.9, 0.7);

fn react(
    mut happened: MessageReader<Happened>,
    mut combat: ResMut<Combat>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    look: Res<look::Look>,
) {
    // The detailed look has its own for each weapon and surface, in strikes.rs.
    let detailed = look.shown == Style::Art;
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::Launched { .. } | EventKind::Hit { .. } | EventKind::Burst { .. } if detailed => {}
            EventKind::Launched { weapon, at, direction, .. } => {
                let (at, way) = (vec3(at), vec3(direction));
                let colors = side(sim.team(event.mech));
                match weapon {
                    Weapon::Cannon => combat.muzzle(at, way, 2.2, colors.hot),
                    Weapon::Missile => combat.muzzle(at, -way, 0.45, Vec3::new(3.0, 1.4, 0.5)),
                    Weapon::Plasma => combat.muzzle(at, way, 0.8, colors.plasma),
                    Weapon::Rotary => combat.muzzle(at, way, 0.7, POWDER),
                    Weapon::Shell => combat.muzzle(at, way, 2.6, POWDER),
                }
            }
            EventKind::Hit { weapon, at, by, .. } => blast(&mut combat, weapon, vec3(at), sim.team(by), 1.0),
            EventKind::Burst { weapon, at, .. } => blast(&mut combat, weapon, vec3(at), sim.team(event.mech), 0.75),
            EventKind::Staggered => {
                let at = shown.0[event.mech].position + Vec3::Y * 10.0;
                combat.explode(at, 1.5, Vec3::new(3.0, 2.6, 1.6));
            }
            // A light mech goes up in one blast. The detailed look has its own.
            EventKind::Destroyed { .. } if !sim.world.is_mech(event.mech) => {
                if !detailed {
                    let at = shown.0[event.mech].position + Vec3::Y * 6.0;
                    combat.explode(at, 2.6, Vec3::new(2.8, 1.4, 0.6));
                }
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

fn blast(combat: &mut Combat, weapon: Weapon, at: Vec3, team: Team, size: f32) {
    let colors = side(team);
    match weapon {
        Weapon::Cannon => combat.explode(at, 1.7 * size, colors.hot),
        Weapon::Missile => combat.explode(at, 1.15 * size, Vec3::new(2.0, 1.0, 0.4)),
        Weapon::Plasma => combat.explode(at, 1.0 * size, colors.plasma),
        Weapon::Rotary => combat.explode(at, 0.4 * size, POWDER),
        Weapon::Shell => combat.explode(at, 2.1 * size, POWDER),
    }
}

/// The cannon's glow before it fires, and what damage does to a mech: the worse it has it, the
/// more it smokes and sparks, from the places that were hit.
fn burn_and_smoke(time: Res<Time>, sim: Res<Sim>, shown: Res<Shown>, mut combat: ResMut<Combat>) {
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
        for (index, (mech, shown)) in sim.world.mechs.iter().zip(&shown.0).enumerate() {
            if !mech.alive() {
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
            // Drawn in to the muzzle as it charges.
            for (_, muzzle) in glowing(mech, shown.position) {
                for _ in 0..3 {
                    let from = combat.scatter().normalize_or(Vec3::Y) * 7.0;
                    combat.add(Particle {
                        at: muzzle + from,
                        velocity: -from / 0.14 + shown.velocity,
                        drag: 0.0,
                        fall: 0.0,
                        age: 0.0,
                        life: 0.14,
                        from: 0.3,
                        to: 0.12,
                        color: side(sim.team(index)).hot,
                        solid: 1.0,
                        kind: Look::Spark,
                    });
                }
            }
        }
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
fn clear_of(view: &Transform, at: Vec3, half: f32) -> f32 {
    ((view.translation.distance(at) - half.min(12.0) - 6.0) / 28.0).clamp(0.0, 1.0)
}

/// Soft-edged rectangles, each corner with a colour of its own.
#[derive(Default)]
struct Quads {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
}

impl Quads {
    /// Corners go round. The picture is a round spot: `ends` says which part of it runs along the
    /// first and third sides, so that 0.5 to 0.5 is a stripe that is only soft across.
    fn quad(&mut self, corners: [Vec3; 4], ends: (f32, f32), colors: (Paint, Paint)) {
        self.positions.extend(corners.map(|corner| corner.to_array()));
        self.uvs.extend([[ends.0, 0.0], [ends.0, 1.0], [ends.1, 1.0], [ends.1, 0.0]]);
        self.colors.extend([colors.0, colors.0, colors.1, colors.1].map(|color| color.to_array()));
    }

    /// A round spot facing the camera.
    fn spot(&mut self, at: Vec3, half: f32, view: &Transform, color: Paint) {
        let color = color * clear_of(view, at, half);
        if color.w <= 0.004 {
            return;
        }
        let (right, up) = (view.right() * half, view.up() * half);
        self.quad([at - right - up, at - right + up, at + right + up, at + right - up], (0.0, 1.0), (color, color));
    }

    /// A stripe from `a` to `b` turned toward the camera, `half.0` wide each way at `a` and `half.1` at `b`.
    fn stripe(&mut self, a: Vec3, b: Vec3, half: (f32, f32), ends: (f32, f32), view: &Transform, colors: (Paint, Paint)) {
        let middle = (a + b) / 2.0;
        let across = (b - a).cross(view.translation - middle).normalize_or_zero();
        let clear = clear_of(view, middle, half.0.max(half.1));
        let (wide_a, wide_b) = (across * half.0, across * half.1);
        self.quad([a - wide_a, a + wide_a, b + wide_b, b - wide_b], ends, (colors.0 * clear, colors.1 * clear));
    }

    /// A line with a width and colour at each point, that bends without creasing.
    fn ribbon(&mut self, line: &[(Vec3, f32, Paint)], view: &Transform) {
        let edge = |index: usize| {
            let (at, half, color) = line[index];
            let along = line[(index + 1).min(line.len() - 1)].0 - line[index.saturating_sub(1)].0;
            let across = along.cross(view.translation - at).normalize_or_zero() * half;
            (at - across, at + across, color * clear_of(view, at, half))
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

    fn into_mesh(mut self) -> Mesh {
        // Filled up to a round number with nothing, so that the graphics card's buffer is made
        // anew a few times in a game and not in every frame.
        let room = (self.positions.len().max(1)).next_multiple_of(8_192);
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

fn draw(
    sim: Res<Sim>,
    shown: Res<Shown>,
    fixed: Res<Time<Fixed>>,
    combat: Res<Combat>,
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
        draw_trail(trail, now, view, &mut glow, &mut smoke);
    }
    for shot in &sim.world.projectiles {
        let velocity = vec3(shot.velocity);
        // Not from before it left the barrel.
        let at = vec3(shot.position) - velocity * behind.min((f32::from(shot.age)) / TICKS_PER_SECOND as f32);
        let way = velocity.normalize_or(Vec3::Z);
        let colors = side(sim.team(usize::from(shot.owner)));
        match shot.weapon {
            Weapon::Cannon => {
                let long = (velocity.length() * f32::from(shot.age) / TICKS_PER_SECOND as f32).min(46.0);
                let tail = at - way * long;
                let (hot, white) = (colors.hot.extend(1.0), Vec3::splat(5.0).extend(1.0));
                glow.stripe(tail, at + way * 4.0, (1.2, 5.0), (0.2, 0.8), view, (hot * 0.4, hot));
                glow.stripe(tail, at + way * 2.0, (0.5, 1.9), (0.3, 0.8), view, (white * 0.3, white));
                glow.spot(at, 7.0, view, hot);
            }
            Weapon::Missile => {
                // A pale dart with a flame longer than itself. It flares when it commits.
                let flare = if shot.committed { 1.7 } else { 1.0 };
                let flicker = 1.0 + 0.25 * ((shot.id * 37 + sim.world.tick * 5) as f32).sin();
                let tail = at - way * 2.2;
                smoke.stripe(tail, at + way * 2.2, (0.7, 0.5), (0.35, 0.75), view, (Vec4::splat(0.9), Vec4::splat(1.0)));
                let fire = (colors.hot * 0.6 + Vec3::new(1.6, 0.9, 0.4)).extend(1.0) * flare;
                glow.stripe(
                    tail - way * 8.0 * flare * flicker,
                    tail + way,
                    (0.3, 1.6),
                    (0.1, 0.75),
                    view,
                    (fire * 0.2, fire * 1.4),
                );
                glow.spot(tail, 2.6 * flare, view, fire * 0.4);
            }
            // A tracer, and a big one.
            Weapon::Rotary | Weapon::Shell => {
                let (big, flown) = (if shot.weapon == Weapon::Shell { 2.2 } else { 1.0 }, f32::from(shot.age));
                let tail = at - way * (velocity.length() * flown / TICKS_PER_SECOND as f32).min(14.0 * big);
                let hot = POWDER.extend(1.0);
                glow.stripe(tail, at + way * big, (0.2 * big, 0.9 * big), (0.2, 0.8), view, (hot * 0.3, hot * 1.4));
                glow.spot(at, 1.6 * big, view, hot);
            }
            Weapon::Plasma => {
                let pulse = 1.0 + 0.1 * ((shot.id * 11) as f32 + now * 26.0).sin();
                let color = colors.plasma.extend(1.0);
                glow.spot(at, 8.0 * pulse, view, color * 0.5);
                glow.spot(at, 4.4, view, color * 1.3);
                glow.spot(at, 2.6 * pulse, view, (colors.plasma * 0.5 + 3.0).extend(1.0));
            }
        }
    }
    for (index, (mech, shown)) in sim.world.mechs.iter().zip(&shown.0).enumerate() {
        for (slot, at) in glowing(mech, shown.position).filter(|_| mech.alive()) {
            let windup = f32::from(mech.weapons[slot.mount()].windup);
            let whole = sim.world.rig(index).weapons[slot.mount()].cannon_windup.to_num::<f32>() * TICKS_PER_SECOND as f32;
            let full = 1.0 - (windup / whole.max(1.0)).min(1.0);
            let hot = side(sim.team(index)).hot;
            glow.spot(at, 2.0 + 7.0 * full, view, hot.extend(1.0) * (0.4 + 0.9 * full));
            glow.spot(at, 1.0 + 2.6 * full, view, Vec4::splat(4.0));
        }
    }
    for (index, troop) in sim.light().iter().enumerate().filter(|(_, troop)| troop.alive()) {
        let unit = sim.world.mechs.len() + index;
        let (at, hot) = (shown.0[unit].position, side(sim.team(unit)).hot.extend(1.0));
        if troop.gun.windup > 0 {
            // Its lance fills for as long as there is to get out of the way.
            let whole = sim.world.tuning.lance_windup.to_num::<f32>() * TICKS_PER_SECOND as f32;
            let full = 1.0 - (f32::from(troop.gun.windup) / whole.max(1.0)).min(1.0);
            let end = vec3(troop.muzzle()) - vec3(troop.position) + at;
            glow.spot(end, 1.4 + 5.0 * full, view, hot * (0.4 + 0.9 * full));
            glow.spot(end, 0.7 + 1.8 * full, view, Vec4::splat(4.0));
        }
        if sim.in_space() {
            // Its thrusters push it along.
            let flicker = 1.0 + 0.2 * ((unit as u32 * 31 + sim.world.tick * 7) as f32).sin();
            let going = shown.0[unit].velocity;
            let speed = (going.length() / sim.world.tuning.space_troop_speed.to_num::<f32>().max(1.0)).min(1.5);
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

    let (mut glow, mut smoke) = (Some(glow), Some(smoke));
    for (Batch(glows), mesh) in &batches {
        let quads = if *glows { glow.take() } else { smoke.take() };
        if let Some(quads) = quads {
            let _ = meshes.insert(&mesh.0, quads.into_mesh());
        }
    }
}

fn draw_trail(trail: &Trail, now: f32, view: &Transform, glow: &mut Quads, smoke: &mut Quads) {
    let life = trail_life(trail.weapon);
    let colors = side(trail.team);
    // How old each end of a piece is, 0 new to 1 gone. Points from the tick still being drawn
    // toward are in the future, and wait.
    let age = |when: f32| ((now - when) / life).clamp(0.0, 1.0);
    let look = |when: f32| {
        let age = age(when);
        let left = 1.0 - age;
        match trail.weapon {
            Weapon::Cannon => (0.3 + 1.5 * left, (colors.hot * 0.8).extend(1.0) * left * left),
            Weapon::Missile => (0.7 + 2.6 * age.sqrt(), colors.smoke.extend(0.5 * left.powf(1.4))),
            Weapon::Plasma => (2.6 * left, (colors.plasma * 0.35).extend(1.0) * left),
            Weapon::Rotary => (0.35 * left, (POWDER * 0.2).extend(1.0) * left),
            Weapon::Shell => (0.5 + 1.3 * age, colors.smoke.extend(0.4 * left)),
        }
    };
    let mut line: Vec<(Vec3, f32, Paint)> = Vec::with_capacity(trail.points.len());
    for (index, &(at, when)) in trail.points.iter().enumerate() {
        if when <= now {
            let (half, color) = look(when);
            line.push((at, half, color));
            continue;
        }
        // The newest piece only reaches as far as the shot has been drawn to.
        if index > 0 {
            let (from, since) = trail.points[index - 1];
            let (half, color) = look(now);
            line.push((from.lerp(at, (now - since) / (when - since)), half, color));
        }
        break;
    }
    let into = if matches!(trail.weapon, Weapon::Missile | Weapon::Shell) { smoke } else { glow };
    into.ribbon(&line, view);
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

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::{Bot, Tuning};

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
