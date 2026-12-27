//! The field of wrecks. A green planet fills everything below, a white sun stands over its edge, and what is
//! left of a fleet and its harbour goes on for kilometres past where the fight ends.
//!
//! The wrecks that are collided with come from the simulation, each with its place and its turn. The rest is
//! only here: the two halves of the flagship, the harbour's outer ring, belts of scrap, and litter small
//! enough to fly through, which shows how fast one is going where nothing else does.

use super::{Backdrop, Picture, Scenery};
use crate::{
    fx::Dice,
    heavens, shadows,
    surfaces::{ColonyMaterial, Kind, Textures},
};
use bevy::{
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
use std::f32::consts::TAU;

/// One square of the planet, which repeats.
pub(super) const PICTURES: [Picture; 1] = [("verdant.jpg", Kind::Color)];

/// The names of the wrecks' models in drift.glb, which the simulation uses as well.
#[derive(Clone, Debug, PartialEq)]
pub struct Hulk {
    pub name: &'static str,
    pub at: Transform,
}

/// To the left of whoever starts nearest, and a little ahead.
pub fn sun() -> Vec3 {
    Vec3::new(-0.8, 0.4, -0.38).normalize()
}

/// Toward the middle of the planet. Nearly straight down, so that everybody knows which way that is, and
/// its edge stands highest ahead of the first side's start.
fn planet() -> Vec3 {
    Vec3::new(0.06, -1.0, -0.13).normalize()
}

/// The sine of half its width: it is 142 degrees across.
const PLANET: f32 = 0.945;

/// Matches `Orbit` in drift.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
struct Orbit {
    sun: Vec4,
    planet: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct OrbitMaterial {
    #[uniform(0)]
    orbit: Orbit,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    land: Handle<Image>,
}

impl Material for OrbitMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/drift.wesl".into()
    }
    /// As for [`heavens::HeavensMaterial`]: after everything solid, and behind it.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn depth_bias(&self) -> f32 {
        -1.0e7
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Turns slowly for as long as it is there, by so many radians a second about each axis.
#[derive(Component)]
pub(crate) struct Adrift(Vec3);

pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    use crate::surfaces::works;
    Some(match name {
        "fleet" => works(t, Vec3::new(0.62, 0.54, 0.41), 0.82, 0.12),
        "fleet_dark" => works(t, Vec3::new(0.105, 0.098, 0.092), 0.78, 0.5),
        "fleet_trim" => works(t, Vec3::new(0.07, 0.24, 0.2), 0.8, 0.15),
        "husk" => works(t, Vec3::new(0.21, 0.1, 0.085), 0.76, 0.35),
        "husk_trim" => works(t, Vec3::new(0.62, 0.5, 0.3), 0.8, 0.15),
        _ => return super::umbra::paint(name, t),
    })
}

/// Puts the models up. Their paints are made once for all of them.
pub(super) struct Yard<'a, 'w, 'cw, 'cs> {
    pub scenery: &'a mut Scenery<'w>,
    pub commands: &'a mut Commands<'cw, 'cs>,
    pub parent: Entity,
    pub paints: HashMap<String, Handle<ColonyMaterial>>,
    pub models: HashMap<&'static str, Vec<(Handle<Mesh>, String)>>,
}

/// How a thing is lit, which costs less the less of it there is.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Shade {
    /// It throws shadows, and has them fall on it.
    Both,
    /// So far off, or so small, that neither would be seen.
    None,
}

impl Yard<'_, '_, '_, '_> {
    /// Puts up one model, turning by `spin` if that is not zero.
    pub fn put(&mut self, name: &'static str, at: Transform, shade: Shade, spin: Vec3) -> Vec<Entity> {
        let mut put = Vec::new();
        let workshop = &self.scenery.workshop;
        let pieces = self.models.entry(name).or_insert_with(|| {
            workshop.pieces(name).unwrap_or_else(|| {
                warn!("there is no model of {name}. art/blender/drift.py makes them.");
                Vec::new()
            })
        });
        for (mesh, slot) in pieces.clone() {
            if !self.paints.contains_key(&slot) {
                let paint = self.scenery.workshop.paint(&slot);
                self.paints.insert(slot.clone(), paint);
            }
            let paint = MeshMaterial3d(self.paints[&slot].clone());
            let mut piece = self.commands.spawn((Mesh3d(mesh), paint, at, ChildOf(self.parent)));
            if shade == Shade::None {
                piece.insert((NotShadowCaster, NotShadowReceiver));
            } else if matches!(slot.as_str(), "decal" | "lamp" | "heat" | "gnomon_glow") {
                piece.insert(NotShadowCaster);
            }
            if spin != Vec3::ZERO {
                piece.insert(Adrift(spin));
            }
            put.push(piece.id());
        }
        put
    }
}

pub(super) fn raise(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    half: f32,
    high: f32,
    hulks: &[Hulk],
) -> Backdrop {
    let sky = scenery.orbit.add(OrbitMaterial {
        orbit: Orbit { sun: sun().extend(0.0), planet: planet().extend(PLANET) },
        stars: scenery.sky.stars(),
        land: scenery.workshop.models.textures.own("verdant.jpg"),
    });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky);
    lights(commands, parent);
    let mut yard = Yard { scenery, commands, parent, paints: HashMap::default(), models: HashMap::default() };
    for hulk in hulks {
        yard.put(hulk.name, hulk.at, Shade::Both, Vec3::ZERO);
    }
    litter(&mut yard, half, high);
    edge(&mut yard, half, high);
    beyond(&mut yard, high);

    let probe = heavens::probe(|way| {
        // The planet lights everything from below, brightest on the sun's side.
        let down = way.dot(planet());
        let ground = Vec3::new(0.2, 0.36, 0.32) * ((down - 0.3) / 0.5).clamp(0.0, 1.0) * (0.75 + 0.35 * way.dot(sun()));
        let limb = Vec3::new(0.3, 0.55, 0.5) * (1.0 - (down - 0.42).abs() * 7.0).max(0.0) * (0.5 + 0.5 * way.dot(sun()));
        let sun = Vec3::new(1.0, 0.96, 0.88) * way.dot(sun()).max(0.0).powi(24);
        Vec3::splat(0.012) + ground + limb + sun
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: yard.scenery.images.add(probe), intensity: 3_000.0, ..default() },
        // The dust of so many ships. It makes what is far look far.
        haze: Some(DistanceFog {
            color: Color::linear_rgb(0.045, 0.125, 0.125),
            directional_light_color: Color::linear_rgb(0.1, 0.095, 0.08),
            directional_light_exponent: 10.0,
            falloff: FogFalloff::Exponential { density: 0.000_125 },
        }),
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.96, 0.9), illuminance: 17_000.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1_500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    // What the planet throws back up.
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.6, 0.95, 0.86), illuminance: 3_000.0, ..default() },
        Transform::default().looking_to(-(planet() + Vec3::X * 0.35), Vec3::Z),
        ChildOf(parent),
    ));
}

pub(super) fn any_turn(dice: &mut Dice) -> Quat {
    Quat::from_euler(EulerRot::YXZ, dice.range(0.0, TAU), dice.spread(1.5), dice.spread(1.5))
}

/// Scraps all through the field, too small to matter to a mech.
fn litter(yard: &mut Yard, half: f32, high: f32) {
    let mut dice = Dice(61);
    for index in 0..64 {
        let at = Vec3::new(dice.spread(half * 0.85), high * dice.range(0.06, 0.94), dice.spread(half * 0.85));
        let stand =
            Transform::from_translation(at).with_rotation(any_turn(&mut dice)).with_scale(Vec3::splat(dice.range(0.8, 1.3)));
        let spin = dice.ball() * 0.022;
        yard.put(["litter_a", "litter_b"][index % 2], stand, Shade::None, spin);
    }
}

/// A buoy every so often along every side of the field, with lamps that can be seen from the far side.
fn edge(yard: &mut Yard, half: f32, high: f32) {
    const EVERY: i32 = 3;
    let far = half + 12.0;
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * TAU / 4.0);
        for step in -EVERY..=EVERY {
            for level in [0.0, 0.5, 1.0] {
                let along = (step as f32 + if level == 0.5 { 0.5 } else { 0.0 }) / EVERY as f32 * half;
                let at = turn * Vec3::new(along, 0.0, far) + Vec3::Y * high * level;
                let stand = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(along * 0.01 + level));
                yard.put("buoy", stand, Shade::None, Vec3::Y * 0.25);
            }
        }
    }
}

/// What nobody gets to: it only has to look as large as it is.
fn beyond(yard: &mut Yard, high: f32) {
    let turned = |yaw: f32, pitch: f32, roll: f32| {
        Quat::from_euler(EulerRot::YXZ, yaw.to_radians(), pitch.to_radians(), roll.to_radians())
    };
    let level = Vec3::Y * high / 2.0;
    // The flagship lies across the far end of the field, in two halves that have come 700 m apart. The model
    // runs along -y as glTF turns it, so that its bow is up before it is turned.
    let middle = level + Vec3::new(-250.0, 1_050.0, -3_700.0);
    for (name, off, way) in [
        ("titan_bow", Vec3::new(-420.0, 190.0, 260.0), turned(24.0, 0.0, 68.0)),
        ("titan_stern", Vec3::new(330.0, -60.0, 0.0), turned(4.0, 14.0, 84.0)),
    ] {
        yard.put(name, Transform::from_translation(middle + off).with_rotation(way), Shade::None, Vec3::ZERO);
    }
    // The harbour's ring, 3 km across, across the other end: each side has a giant ahead of it.
    let ring = Transform::from_translation(level + Vec3::new(900.0, 650.0, 3_700.0))
        .with_rotation(turned(-6.0, 24.0, 14.0))
        .with_scale(Vec3::splat(3.0));
    yard.put("wheel", ring, Shade::None, Vec3::ZERO);

    let mut dice = Dice(97);
    // Belts of scrap, along the way everything here goes round the planet.
    for index in 0..18 {
        let bearing = (index as f32 + dice.spread(0.35)) / 18.0 * TAU;
        let far = dice.range(1_900.0, 5_600.0);
        let at = level + Vec3::new(bearing.sin() * far, dice.spread(0.16) * far - 120.0, bearing.cos() * far);
        let way = Quat::from_rotation_y(bearing + dice.spread(0.3)) * Quat::from_rotation_z(dice.spread(0.14));
        let stand = Transform::from_translation(at).with_rotation(way).with_scale(Vec3::splat(far / 2_600.0));
        yard.put(["belt_a", "belt_b"][index % 2], stand, Shade::None, Vec3::ZERO);
    }
    // More of the fleet, thinning out with distance, and some of it far below.
    let kinds = ["bow", "drive", "ribs", "slab", "turret", "bow", "spoke", "carrier", "slab"];
    let mut found = 0;
    while found < 26 {
        let (bearing, far) = (dice.unit() * TAU, 1_800.0 + dice.unit().powf(1.3) * 3_600.0);
        let rise = dice.spread(0.42) - 0.08;
        let at = level + Vec3::new(bearing.sin(), rise, bearing.cos()) * far;
        // Not across the two giants, which are best seen whole.
        let hides = |giant: Vec3| (at.xz() - giant.xz()).length() < 2_100.0;
        if (hides(middle) || hides(ring.translation)) && at.y > level.y - 100.0 {
            continue;
        }
        let stand =
            Transform::from_translation(at).with_rotation(any_turn(&mut dice)).with_scale(Vec3::splat(dice.range(0.9, 1.9)));
        yard.put(kinds[found % kinds.len()], stand, Shade::None, dice.ball() * 0.012);
        found += 1;
    }
}

/// Turns whatever drifts.
pub(crate) fn turn(time: Res<Time>, mut adrift: Query<(&Adrift, &mut Transform)>) {
    let seconds = time.delta_secs();
    if seconds == 0.0 {
        return;
    }
    for (spin, mut place) in &mut adrift {
        place.rotation = (Quat::from_scaled_axis(spin.0 * seconds) * place.rotation).normalize();
    }
}
