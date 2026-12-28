//! Blast, exhaust, dust, and streaks that show speed in open space.
//!
//! Every piece is made at the start and used again. Making them as they are needed would cost
//! most in exactly the frames where the most is going on.

use crate::Draw;
use crate::animate::Engines;
use crate::camera::ChaseCamera;
use crate::controls::Controls;
use crate::grab;
use crate::look::{Plain, plain_shows};
use crate::mission;
use crate::outrush;
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use crate::view_tuning::ViewTuning;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use mech_sim::{EventKind, Weapon, mech};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Hot exhaust, blue or orange.
    Blue,
    Orange,
    Dust,
    /// A shock ring, facing along its velocity. Each has a colour of its own, to fade by.
    Ring,
}

const POOLS: [(Kind, usize); 4] = [(Kind::Blue, 120), (Kind::Orange, 220), (Kind::Dust, 160), (Kind::Ring, 10)];

const RING: LinearRgba = LinearRgba::rgb(0.5, 0.75, 1.2);

/// One reusable piece. It is out of use once its age passes its life.
#[derive(Component, Clone, Copy)]
struct Puff {
    kind: Kind,
    at: Vec3,
    velocity: Vec3,
    age: f32,
    life: f32,
    from: f32,
    to: f32,
}

#[derive(Resource, Default)]
struct Pools {
    pieces: Vec<Vec<Entity>>,
    next: [usize; POOLS.len()],
    waiting: Vec<Puff>,
    dice: u32,
    /// Time not yet spent on the steady trails.
    owed: f32,
}

impl Pools {
    fn add(&mut self, kind: Kind, at: Vec3, velocity: Vec3, life: f32, from: f32, to: f32) {
        self.waiting.push(Puff { kind, at, velocity, age: 0.0, life, from, to });
    }

    /// -1 to 1.
    fn dice(&mut self) -> f32 {
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.dice >> 8) as f32 / 8_388_608.0 - 1.0
    }

    fn scatter(&mut self) -> Vec3 {
        Vec3::new(self.dice(), self.dice(), self.dice())
    }
}

/// A speck hanging in space. Standing still it is a dot; at speed it is a streak.
#[derive(Component)]
struct Speck;

/// Lights what is around a mech's engines. Holds which mech.
#[derive(Component)]
struct EngineLight(usize);

/// Shows where the mech is over the ground.
#[derive(Component)]
struct Marker;

pub fn plugin(app: &mut App) {
    app.init_resource::<Pools>().add_systems(Startup, build).add_systems(
        Update,
        ((react, trails, puffs).chain().run_if(plain_shows), specks, light_and_marker, rumble).chain().in_set(Draw::Effects),
    );
}

/// A round spot that fades to nothing at its edge.
pub fn soft_spot() -> Image {
    const SIZE: u32 = 64;
    let mut pixels = Vec::new();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let from_middle = |at: u32| (at as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
            let edge = (1.0 - from_middle(x).hypot(from_middle(y))).clamp(0.0, 1.0);
            let light = (edge * edge * (3.0 - 2.0 * edge) * 255.0) as u8;
            pixels.extend([light; 4]);
        }
    }
    let size = Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 };
    Image::new(size, TextureDimension::D2, pixels, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD)
}

fn build(
    mut commands: Commands,
    mut pools: ResMut<Pools>,
    sim: Res<Sim>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let spot = images.add(soft_spot());
    let mut soft = |color: LinearRgba, mode| {
        let texture = Some(spot.clone());
        materials.add(StandardMaterial {
            base_color: color.into(),
            base_color_texture: texture,
            unlit: true,
            alpha_mode: mode,
            cull_mode: None,
            ..default()
        })
    };
    let (blue, orange) =
        (soft(LinearRgba::rgb(0.25, 0.8, 2.6), AlphaMode::Add), soft(LinearRgba::rgb(2.4, 0.75, 0.16), AlphaMode::Add));
    let dust = soft(LinearRgba::new(0.42, 0.43, 0.46, 0.3), AlphaMode::Blend);
    let mut glow = |color: LinearRgba, mode| {
        materials.add(StandardMaterial { base_color: color.into(), unlit: true, alpha_mode: mode, cull_mode: None, ..default() })
    };
    // Turned to the camera each frame. Twice as wide as its size, since the edge fades out.
    let card = meshes.add(Rectangle::new(4.0, 4.0));
    let ring =
        meshes.add(Torus { minor_radius: 0.022, major_radius: 1.0 }.mesh().major_resolution(64).minor_resolution(6).build());
    let start = vec3(sim.player().position);
    for (kind, count) in POOLS {
        let mesh = if kind == Kind::Ring { &ring } else { &card };
        // Each starts in view and too small to see, so that the graphics card has met every kind
        // before the first one matters.
        let puff = Puff { kind, at: start + Vec3::Y * 10.0, velocity: Vec3::ZERO, age: 0.0, life: 1.0, from: 0.01, to: 0.01 };
        let mut material = || match kind {
            Kind::Blue => blue.clone(),
            Kind::Orange => orange.clone(),
            Kind::Dust => dust.clone(),
            Kind::Ring => glow(RING, AlphaMode::Add),
        };
        let mut piece = || {
            (
                (puff, Plain),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material()),
                Transform::from_translation(puff.at).with_scale(Vec3::splat(0.01)),
                NotShadowCaster,
                NotShadowReceiver,
            )
        };
        pools.pieces.push((0..count).map(|_| commands.spawn(piece()).id()).collect());
    }

    let cube = meshes.add(Cuboid::default());
    let faint = glow(LinearRgba::rgb(0.35, 0.42, 0.55), AlphaMode::Add);
    for _ in 0..220 {
        let at = pools.scatter() * REACH;
        commands.spawn((
            Speck,
            Mesh3d(cube.clone()),
            MeshMaterial3d(faint.clone()),
            Transform::from_translation(at),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
    let disc = meshes.add(Annulus::new(3.4, 4.0).mesh().build().rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)));
    let mark = glow(LinearRgba::rgb(0.05, 0.5, 0.45), AlphaMode::Add);
    commands.spawn((Marker, Mesh3d(disc), MeshMaterial3d(mark), Transform::default(), NotShadowCaster, NotShadowReceiver));
    for mech in 0..sim.world.mechs.len() {
        let light = PointLight { intensity: 0.0, range: 160.0, radius: 1.0, ..default() };
        commands.spawn((EngineLight(mech), light, Transform::default(), Plain));
    }
}

/// The one-off blasts.
fn react(
    mut happened: MessageReader<Happened>,
    mut pools: ResMut<Pools>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    engines: Res<Engines>,
) {
    for Happened(event) in happened.read() {
        // Light mechs have no engines to speak of.
        let Some(engines) = engines.0.get(event.mech).filter(|_| sim.world.is_mech(event.mech)) else { continue };
        let feet = shown.0[event.mech].position;
        let middle = feet + Vec3::Y * 10.0;
        match event.kind {
            EventKind::QuickBoost { direction } => {
                let rise = sim.world.mechs[event.mech].quick_rise.to_num();
                let away = -Vec3::new(direction.x.to_num(), rise, direction.z.to_num());
                for nozzle in engines.nozzles {
                    for _ in 0..14 {
                        let spread = pools.scatter() * 16.0;
                        pools.add(Kind::Blue, nozzle, away * 70.0 + spread, 0.32, 2.2, 0.2);
                    }
                }
                pools.add(Kind::Ring, middle + away * 6.0, away * 25.0, 0.3, 3.0, 13.0);
                kick_up_dust(&mut pools, feet, 10, 30.0);
            }
            EventKind::Vaulted => {
                for nozzle in engines.nozzles {
                    for _ in 0..14 {
                        let spread = pools.scatter() * 16.0;
                        pools.add(Kind::Blue, nozzle, Vec3::NEG_Y * 70.0 + spread, 0.32, 2.2, 0.2);
                    }
                }
                pools.add(Kind::Ring, feet + Vec3::Y * 4.0, Vec3::NEG_Y * 25.0, 0.3, 3.0, 13.0);
            }
            EventKind::Reversed { direction } => {
                let away = -vec3(direction);
                pools.add(Kind::Ring, middle + away * 6.0, away * 25.0, 0.3, 3.0, 13.0);
                kick_up_dust(&mut pools, feet, 10, 30.0);
            }
            EventKind::Afterburner { charge } => {
                let power = 0.6 + 0.4 * charge.to_num::<f32>();
                let away = engines.exhaust;
                for nozzle in engines.nozzles {
                    for _ in 0..34 {
                        let spread = pools.scatter() * 42.0 * power;
                        let far = 60.0 + 60.0 * pools.dice();
                        pools.add(Kind::Orange, nozzle, away * far * power + spread, 0.75, 5.5 * power, 0.3);
                    }
                }
                pools.add(Kind::Orange, middle + away * 4.0, Vec3::ZERO, 0.16, 6.0, 26.0 * power);
                pools.add(Kind::Ring, middle, away * 20.0, 0.55, 4.0, 48.0 * power);
                pools.add(Kind::Ring, middle + away * 10.0, away * 45.0, 0.7, 3.0, 30.0 * power);
                if feet.y < 25.0 {
                    pools.add(Kind::Ring, feet.with_y(feet.y + 0.6), Vec3::Y * 0.01, 0.7, 5.0, 75.0 * power);
                }
                kick_up_dust(&mut pools, feet, 60, 95.0 * power);
            }
            EventKind::Landed { speed } => {
                let hard = speed.to_num::<f32>();
                if hard > 25.0 {
                    kick_up_dust(&mut pools, feet, (hard * 0.4) as u32, hard * 0.6);
                }
            }
            EventKind::HitWall { .. } => {
                for _ in 0..40 {
                    let spread = pools.scatter() * 60.0;
                    pools.add(Kind::Dust, middle, spread, 0.8, 1.5, 5.0);
                }
            }
            EventKind::Jumped => kick_up_dust(&mut pools, feet, 14, 24.0),
            _ => {}
        }
    }
}

fn kick_up_dust(pools: &mut Pools, feet: Vec3, count: u32, speed: f32) {
    for _ in 0..count {
        let out = (pools.scatter() * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::X);
        let (rise, size) = (pools.dice().abs() * 0.25, 2.5 + pools.dice());
        pools.add(Kind::Dust, feet + out * 2.0 + Vec3::Y, (out + Vec3::Y * rise) * speed, 0.9, size, size * 2.6);
    }
}

/// What the engines leave behind for as long as they burn.
fn trails(time: Res<Time>, sim: Res<Sim>, shown: Res<Shown>, engines: Res<Engines>, mut pools: ResMut<Pools>) {
    /// Seconds from one set to the next.
    const EVERY: f32 = 1.0 / 90.0;
    pools.owed = (pools.owed + time.delta_secs()).min(0.1);
    while pools.owed >= EVERY {
        pools.owed -= EVERY;
        for ((mech, shown), engines) in sim.world.mechs.iter().zip(&shown.0).zip(&engines.0) {
            // Where the mech was then, so that the trail is even at any frame rate.
            let ago = shown.velocity * pools.owed;
            for nozzle in engines.nozzles {
                let nozzle = nozzle - ago;
                let spread = pools.scatter();
                let out = engines.exhaust;
                if mech.burn_ticks > 0 {
                    pools.add(Kind::Orange, nozzle + out * 8.0, out * 25.0 + spread * 9.0, 0.7, 3.4, 0.2);
                } else if mech.dashing() || mech.commit.runs() {
                    pools.add(Kind::Blue, nozzle, out * 40.0 + spread * 8.0, 0.35, 2.4, 0.2);
                }
            }
            // Skimming close to the deck stirs it up.
            let skimming = shown.position.y < 3.0 && shown.velocity.length() > 50.0;
            if skimming && pools.dice() > 0.2 {
                let side = pools.scatter() * Vec3::new(9.0, 3.0, 9.0) + Vec3::Y * 4.0;
                pools.add(Kind::Dust, shown.position - ago + Vec3::Y, side + shown.velocity * 0.15, 0.7, 1.4, 4.0);
            }
        }
    }
}

/// Puts what was asked for into the oldest pieces, and moves everything along.
fn puffs(
    time: Res<Time>,
    mut pools: ResMut<Pools>,
    camera: Single<&Transform, (With<ChaseCamera>, Without<Puff>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut all: Query<(&mut Puff, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>)>,
) {
    let pools = &mut *pools;
    for asked in pools.waiting.drain(..) {
        let pool = POOLS.iter().position(|(kind, _)| *kind == asked.kind).expect("every kind has a pool");
        let next = &mut pools.next[pool];
        let entity = pools.pieces[pool][*next];
        *next = (*next + 1) % pools.pieces[pool].len();
        if let Ok((mut puff, _, mut visibility, _)) = all.get_mut(entity) {
            *puff = asked;
            *visibility = Visibility::Visible;
        }
    }
    let seconds = time.delta_secs();
    for (mut puff, mut transform, mut visibility, material) in &mut all {
        if *visibility == Visibility::Hidden {
            continue;
        }
        puff.age += seconds;
        if puff.age >= puff.life {
            *visibility = Visibility::Hidden;
            continue;
        }
        let step = puff.velocity * seconds;
        puff.at += step;
        puff.velocity *= (-3.2 * seconds).exp();
        let part = puff.age / puff.life;
        // Out fast, then slowly.
        let size = puff.from + (puff.to - puff.from) * (1.0 - (1.0 - part) * (1.0 - part));
        transform.translation = puff.at;
        if puff.kind == Kind::Ring {
            transform.scale = Vec3::splat(size);
            transform.rotation = Quat::from_rotation_arc(Vec3::Y, puff.velocity.normalize_or(Vec3::Y));
            if let Some(mut material) = materials.get_mut(&material.0) {
                material.base_color = (RING * (1.0 - part).powi(2)).into();
            }
            continue;
        }
        transform.rotation = camera.rotation;
        // Pieces of a kind share a colour, so dust can't fade. It shrinks away at the end instead.
        transform.scale = Vec3::splat(if puff.kind == Kind::Dust { size * (1.0 - part.powi(4)) } else { size });
    }
}

/// How far from the camera specks hang.
const REACH: f32 = 150.0;

fn specks(
    camera: Single<&Transform, With<ChaseCamera>>,
    (sim, shown): (Res<Sim>, Res<Shown>),
    mut specks: Query<&mut Transform, (With<Speck>, Without<ChaseCamera>)>,
) {
    // The camera out there doesn't fly along with anybody.
    let apart = mission::is_outside(&sim) || outrush::is_closing(&sim) || sim.stage.now().is_some();
    let velocity = if apart { Vec3::ZERO } else { shown.player().velocity };
    let speed = velocity.length();
    let along = velocity.normalize_or(Vec3::Z);
    let turn = Quat::from_rotation_arc(Vec3::Z, along);
    let scale = Vec3::new(0.07, 0.07, 0.07 + speed * 0.045);
    for mut speck in &mut specks {
        // One that is left behind comes round again ahead.
        let from = speck.translation - camera.translation;
        let mut round = (from + REACH).rem_euclid(Vec3::splat(REACH * 2.0)) - REACH + camera.translation;
        // None underground.
        if round.y < 0.5 {
            round.y += REACH * 2.0;
        }
        // It drifts by slowly, so one right in front of it would be a pale box in the middle of the picture.
        let near = if apart { (round.distance(camera.translation) / 20.0).min(1.0) } else { 1.0 };
        *speck = Transform { translation: round, rotation: turn, scale: scale * near };
    }
}

fn light_and_marker(
    sim: Res<Sim>,
    shown: Res<Shown>,
    engines: Res<Engines>,
    mut lights: Query<(&EngineLight, &mut PointLight, &mut Transform), Without<Marker>>,
    marker: Single<(&mut Transform, &mut Visibility), With<Marker>>,
) {
    for (EngineLight(mech), mut light, mut at) in &mut lights {
        let engines = &engines.0[*mech];
        at.translation = (engines.nozzles[0] + engines.nozzles[1]) / 2.0 + engines.exhaust * 5.0;
        // Astern it lights what is ahead of it, and would only blind.
        light.intensity = (1.0 - 0.7 * engines.astern) * (2.5e7 * engines.level * engines.level + 7.0e7 * engines.burn);
        let warm = Vec3::new(1.0, 0.55, 0.25);
        let color = Vec3::new(0.45, 0.7, 1.0).lerp(warm, engines.burn);
        light.color = Color::linear_rgb(color.x, color.y, color.z);
    }

    // Straight down onto whatever is there.
    let (feet, mut under) = (sim.player().position, if sim.in_space() { f32::NEG_INFINITY } else { 0.0 });
    for solid in sim.world.solids() {
        if solid.max.y <= feet.y + mech::RADIUS && solid.under(feet.flat(), mech::RADIUS) {
            under = under.max(solid.max.y.to_num());
        }
    }
    let (mut transform, mut visibility) = marker.into_inner();
    let at = shown.player().position;
    let height = at.y - under;
    // In open space there may be nothing there.
    let there = height < 1_000.0;
    if there {
        transform.translation = at.with_y(under + 0.15);
        transform.scale = Vec3::splat(1.0 + height * 0.012);
    }
    *visibility = if height > 3.0 && there { Visibility::Visible } else { Visibility::Hidden };
}

fn rumble(
    mut happened: MessageReader<Happened>,
    time: Res<Time>,
    (sim, controls): (Res<Sim>, Res<Controls>),
    mut next_hum: Local<f32>,
    view: Res<ViewTuning>,
    pads: Query<Entity, With<Gamepad>>,
    mut requests: MessageWriter<GamepadRumbleRequest>,
    shown: Res<Shown>,
) {
    /// Seconds from one stretch of a held dash's hum to the next. Each lasts a little longer than that.
    const HUM: f32 = 0.1;
    let mut shake = |strong: f32, weak: f32, seconds: f32| {
        // One that lies on the table while somebody plays with the mouse stays still.
        if view.rumble == 0.0 || !controls.on_pad {
            return;
        }
        for gamepad in &pads {
            requests.write(GamepadRumbleRequest::Add {
                gamepad,
                duration: Duration::from_secs_f32(seconds),
                intensity: GamepadRumbleIntensity { strong_motor: strong * view.rumble, weak_motor: weak * view.rumble },
            });
        }
    };
    *next_hum -= time.delta_secs();
    if sim.player().dash_ticks > 0 && *next_hum <= 0.0 {
        *next_hum = HUM;
        shake(0.1, 0.25, HUM * 1.3);
    }
    let feet = shown.0.first().map_or(Vec3::ZERO, |player| player.position);
    for Happened(event) in happened.read().filter(|Happened(event)| event.mech == PLAYER || grab::concerns(event)) {
        let (strong, weak, seconds) = match event.kind {
            EventKind::QuickBoost { .. } => (0.35, 0.6, 0.14),
            EventKind::Vaulted => (0.45, 0.6, 0.16),
            EventKind::Reversed { .. } => (0.7, 0.7, 0.2),
            EventKind::Afterburner { .. } => (1.0, 1.0, 0.6),
            EventKind::WellTimed => (1.0, 1.0, 0.9),
            EventKind::RunsHot => (0.2, 0.8, 0.25),
            EventKind::HitWall { .. } => (1.0, 0.6, 0.35),
            EventKind::Landed { speed } => ((speed.to_num::<f32>() / 95.0).min(1.0), 0.1, 0.18),
            EventKind::Launched { weapon: Weapon::Cannon, .. } => (0.7, 0.5, 0.12),
            EventKind::Launched { weapon: Weapon::Missile, .. } => (0.1, 0.5, 0.05),
            EventKind::Launched { weapon: Weapon::Rotary, .. } => (0.3, 0.6, 0.06),
            EventKind::Launched { weapon: Weapon::Rocket, .. } => (0.2, 0.6, 0.06),
            EventKind::Lobbed { .. } => (0.7, 0.4, 0.12),
            EventKind::Leapt { .. } => (0.7, 0.8, 0.25),
            EventKind::Hammered { .. } => (1.0, 1.0, 0.5),
            EventKind::Reaped { .. } => (1.0, 0.7, 0.4),
            EventKind::Launched { weapon: Weapon::Slug, .. } => (0.55, 0.45, 0.1),
            EventKind::Launched { weapon: Weapon::Shell | Weapon::Scatter | Weapon::Cluster, .. } => (1.0, 0.7, 0.2),
            EventKind::BeamFired | EventKind::Pierced { .. } => (1.0, 1.0, 0.45),
            EventKind::TwinFired { .. } => (0.5, 0.7, 0.14),
            EventKind::Launched { weapon: Weapon::Swell, .. } => (1.0, 1.0, 0.5),
            EventKind::Needled { sharp, .. } => (if sharp { 0.9 } else { 0.5 }, 0.8, 0.16),
            EventKind::Braced => (0.4, 0.2, 0.1),
            EventKind::Brimming => (0.2, 0.7, 0.12),
            EventKind::Arced { .. } => (0.5, 1.0, 0.2),
            EventKind::Stung { .. } => (0.2, 0.8, 0.1),
            EventKind::Launched { weapon: Weapon::Ward, .. } => (1.0, 0.8, 0.35),
            EventKind::Swallowed { .. } => (0.2, 0.4, 0.06),
            EventKind::Stopped { .. } => (0.6, 1.0, 0.12),
            EventKind::ShieldBroken { .. } => (1.0, 0.8, 0.4),
            EventKind::Released { .. } => (0.15, 0.5, 0.05),
            EventKind::BladeDrawn => (0.3, 0.6, 0.3),
            EventKind::BladeLit => (0.9, 0.9, 0.3),
            EventKind::BladeSwung { .. } => (0.5, 0.8, 0.16),
            EventKind::Clash { .. } => (1.0, 1.0, 0.4),
            EventKind::Blocked { .. } => (0.8, 1.0, 0.2),
            EventKind::Parried { .. } => (1.0, 1.0, 0.3),
            EventKind::ShotParried { .. } => (0.1, 0.4, 0.05),
            EventKind::GuardBroken { .. } => (1.0, 1.0, 0.7),
            EventKind::CoreReady => (0.0, 0.5, 0.12),
            EventKind::Core { .. } => (1.0, 1.0, 0.4),
            EventKind::Gates { .. } => (0.6, 0.4, 0.12),
            EventKind::Shield { shut: true } => (0.4, 0.2, 0.1),
            EventKind::Flares => (0.25, 0.7, 0.35),
            EventKind::Burned { .. } | EventKind::Singed { .. } => (0.3, 0.4, 0.12),
            EventKind::Hit { damage, .. } => ((damage.to_num::<f32>() / 150.0).min(1.0), 0.6, 0.14),
            EventKind::PropBroken { at, .. } if vec3(at).distance(feet) < 24.0 => (0.8, 0.7, 0.16),
            EventKind::NearMiss { close, .. } => (0.0, 0.2 + 0.5 * close.to_num::<f32>(), 0.07),
            EventKind::NerveFull => (0.4, 0.7, 0.3),
            EventKind::Reprisal => (1.0, 1.0, 0.6),
            EventKind::Poised => (0.2, 0.5, 0.12),
            EventKind::Committed { .. } => (1.0, 0.8, 0.4),
            EventKind::Rammed { .. } | EventKind::Slammed { .. } => (1.0, 1.0, 0.45),
            EventKind::Grabbed { .. } | EventKind::Crashed { .. } | EventKind::BrokeFree { .. } => (1.0, 1.0, 0.45),
            EventKind::Smashed { heavy, .. } => (1.0, 0.8, if heavy { 0.3 } else { 0.16 }),
            EventKind::HeadOn { .. } => (1.0, 1.0, 0.3),
            EventKind::Shoved => (0.6, 1.0, 0.15),
            EventKind::SmashedThrough { .. } | EventKind::BlownApart { .. } => (1.0, 1.0, 0.8),
            EventKind::Threw { .. } => (0.9, 1.0, 0.25),
            EventKind::Slipped { .. } => (0.4, 0.8, 0.15),
            EventKind::Staggered => (1.0, 1.0, 0.5),
            EventKind::Struck { .. } | EventKind::Backwash { .. } => (1.0, 1.0, 0.7),
            EventKind::Destroyed { .. } => (1.0, 1.0, 0.9),
            _ => continue,
        };
        shake(strong, weak, seconds);
    }
}
