//! The graybox arena and what hangs in the sky behind it. No art: flat greys and lines for scale.

use crate::Draw;
use crate::look::{Look, Plain, Style};
use crate::sim::{Sim, vec3};
use crate::wrecks;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{CascadeShadowConfigBuilder, NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use mech_sim::{Footing, Place, Stuff};

/// Moves with the camera, so it is always infinitely far off.
#[derive(Component)]
pub struct Sky;

pub fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(Color::srgb(0.004, 0.005, 0.012)))
        .insert_resource(GlobalAmbientLight { color: Color::srgb(0.6, 0.72, 1.0), brightness: 420.0, ..default() })
        .add_systems(Startup, build_sky)
        .add_systems(PreUpdate, build_arena)
        .add_systems(Update, (blow, pour, earth).in_set(Draw::Mech));
}

/// Flat rectangles gathered into one mesh, so that thousands of lines cost one draw.
#[derive(Default)]
struct Quads {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    indices: Vec<u32>,
}

impl Quads {
    /// A rectangle around `middle`, reaching `along` and `across` each way. It faces `along` × `across`.
    fn add(&mut self, middle: Vec3, along: Vec3, across: Vec3) {
        let first = self.positions.len() as u32;
        self.positions.extend([
            middle - along - across,
            middle + along - across,
            middle + along + across,
            middle - along + across,
        ]);
        self.normals.extend([along.cross(across).normalize(); 4]);
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// The steam of a vent, by its place in the simulation's list.
#[derive(Component)]
struct Steam(usize);

/// The wave of fire in one of the simulation's channels, or what falls into the middle.
#[derive(Component)]
struct Wave(Option<usize>);
/// The surge's ring.
#[derive(Component)]
struct Ring;

/// Builds the arena when the game starts, and again when the fight goes to another place or a building breaks.
fn build_arena(
    mut commands: Commands,
    sim: Res<Sim>,
    look: Res<Look>,
    mut built: Local<Option<(Place, usize, Entity)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let place = sim.place();
    // Every hole, and whatever great has come loose, and has landed.
    let ruins = &sim.world.ruins;
    let fell = |footing: Footing| ruins.wear.iter().filter(|wear| wear.footing >= footing).count();
    let holes = ruins.holes.len() + fell(Footing::Falls) + fell(Footing::Lies);
    if let Some((of, broken, old)) = *built {
        // The art draws its own holes, so these wait until somebody looks.
        if of == place && (broken == holes || look.shown == Style::Art) {
            return;
        }
        commands.entity(old).despawn();
    }
    // One switch hides it all.
    let root = commands.spawn((Plain, Transform::default(), Visibility::default())).id();
    *built = Some((place, holes, root));
    let arena = &sim.world.arena;
    let half: f32 = arena.half.to_num();
    let matte = |color| StandardMaterial { base_color: color, perceptual_roughness: 0.9, ..default() };
    let glow = |color: LinearRgba| StandardMaterial { base_color: color.into(), unlit: true, ..default() };

    // The deck runs on well past the edge of play. Over a storm it is the top of the clouds.
    let level = Transform::from_xyz(0.0, arena.storm.map_or(0.0, |storm| storm.top.to_num()), 0.0);
    let deck = meshes.add(Plane3d::default().mesh().size(half * 8.0, half * 8.0));
    let ground = match arena.ground {
        Stuff::Ice => Color::srgb(0.27, 0.32, 0.38),
        Stuff::Water => Color::srgb(0.1, 0.17, 0.24),
        _ => Color::srgb(0.19, 0.2, 0.22),
    };
    let grounded = arena.space.is_none();
    if grounded {
        commands.spawn((Mesh3d(deck), MeshMaterial3d(materials.add(matte(ground))), level, NotShadowCaster, ChildOf(root)));
    }

    // One unit cube for every block, so that they draw together.
    let cube = meshes.add(Cuboid::default());
    let greys = [0.36, 0.44, 0.52].map(|grey| materials.add(matte(Color::srgb(grey, grey, grey * 1.04))));
    let ices = [0.42, 0.5, 0.58].map(|grey| materials.add(matte(Color::srgb(grey * 0.8, grey * 0.97, grey * 1.15))));
    // The wrecks that float at an angle.
    for hulk in arena.hulks.iter().filter(|hulk| !hulk.level) {
        let at = Transform::from_translation(vec3(hulk.middle)).with_rotation(wrecks::turn(hulk));
        let whole = commands.spawn((at, Visibility::default(), ChildOf(root))).id();
        for (index, block) in hulk.blocks.iter().enumerate() {
            let (min, max) = (vec3(block.min), vec3(block.max));
            let place = Transform::from_translation((min + max) / 2.0).with_scale(max - min);
            let paint = MeshMaterial3d(greys[index % greys.len()].clone());
            commands.spawn((Mesh3d(cube.clone()), paint, place, ChildOf(whole)));
        }
    }
    let mut lines = Quads::default();
    for (index, solid) in arena.solids.iter().enumerate() {
        let (min, max) = (vec3(solid.min), vec3(solid.max));
        let paints = if arena.stuff(index) == Stuff::Ice { &ices } else { &greys };
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(paints[index / 2 % paints.len()].clone()),
            Transform::from_translation((min + max) / 2.0).with_scale(max - min),
            ChildOf(root),
        ));
        block_lines(&mut lines, min, max);
    }
    let paint = materials.add(matte(Color::srgb(0.1, 0.11, 0.13)));
    commands.spawn((Mesh3d(meshes.add(lines.mesh())), MeshMaterial3d(paint), NotShadowCaster, ChildOf(root)));

    if !grounded {
        // Nothing lies on a ground that isn't there.
        return;
    }

    // A 40 m grid, with every fifth line heavier: speed and distance read off it.
    let mut grid = Quads::default();
    let mut heavy = Quads::default();
    let count = (half / 40.0) as i32;
    for line in -count..=count {
        let at = line as f32 * 40.0;
        let (lines, width) = if line % 5 == 0 { (&mut heavy, 0.7) } else { (&mut grid, 0.25) };
        lines.add(Vec3::new(at, 0.06, 0.0), Vec3::Z * half, Vec3::X * width);
        lines.add(Vec3::new(0.0, 0.06, at), Vec3::Z * width, Vec3::X * half);
    }
    for (lines, color) in [(grid, Color::srgb(0.3, 0.32, 0.36)), (heavy, Color::srgb(0.42, 0.45, 0.5))] {
        let paint = materials.add(matte(color));
        commands.spawn((Mesh3d(meshes.add(lines.mesh())), MeshMaterial3d(paint), level, NotShadowCaster, ChildOf(root)));
    }

    // The edge of play: a lit strip and posts.
    let mut edge = Quads::default();
    for (out, along) in [(Vec3::X, Vec3::Z), (Vec3::NEG_X, Vec3::NEG_Z), (Vec3::Z, Vec3::NEG_X), (Vec3::NEG_Z, Vec3::X)] {
        edge.add(out * half + Vec3::Y * 0.1, along * half, out * 1.2);
        for post in -10..=10 {
            let foot = out * half + along * (post as f32 * half / 10.0);
            for face in [out, along] {
                edge.add(foot + Vec3::Y * 9.0, face * 0.4, Vec3::Y * 9.0);
                edge.add(foot + Vec3::Y * 9.0, -face * 0.4, Vec3::Y * 9.0);
            }
        }
    }
    let warning = materials.add(glow(LinearRgba::rgb(1.6, 0.45, 0.08)));
    commands.spawn((Mesh3d(meshes.add(edge.mesh())), MeshMaterial3d(warning.clone()), level, NotShadowCaster, ChildOf(root)));

    // Vents: a ring to find each by, and a pale column while it blows.
    let steam = materials.add(StandardMaterial {
        base_color: Color::srgba(0.8, 0.9, 1.0, 0.35),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    // The hole in the hull: how wide it is, and how far out it takes hold.
    if let Some(breach) = &arena.breach {
        let flat = Transform::from_xyz(breach.at.x.to_num(), 0.12, breach.at.z.to_num())
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
        for (radius, wide) in [(breach.radius.to_num::<f32>(), 3.0), (breach.reach.to_num(), 0.8)] {
            let ring = meshes.add(Annulus::new(radius - wide, radius).mesh().resolution(96));
            commands.spawn((Mesh3d(ring), MeshMaterial3d(warning.clone()), flat, NotShadowCaster, ChildOf(root)));
        }
    }
    for (index, vent) in arena.vents.iter().enumerate() {
        let at = Vec3::new(vent.at.x.to_num(), 0.0, vent.at.z.to_num());
        let (radius, height): (f32, f32) = (vent.radius.to_num(), vent.height.to_num());
        let ring = meshes.add(Annulus::new(radius - 1.5, radius));
        let flat =
            Transform::from_translation(at + Vec3::Y * 0.12).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
        commands.spawn((Mesh3d(ring), MeshMaterial3d(warning.clone()), flat, NotShadowCaster, ChildOf(root)));
        let column =
            meshes.add(Cylinder::new(radius, height).mesh().without_caps().build().translated_by(Vec3::Y * height / 2.0));
        let gone = Transform::from_translation(at).with_scale(Vec3::ZERO);
        commands.spawn((Steam(index), Mesh3d(column), MeshMaterial3d(steam.clone()), gone, NotShadowCaster, ChildOf(root)));
    }

    // Molten metal: a dull glow, and over it the wave, which is as high as it burns.
    let metal = materials.add(glow(LinearRgba::rgb(0.9, 0.2, 0.02)));
    let fire = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.55, 0.12, 0.45),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    for (index, melt) in arena.melts.iter().enumerate() {
        let (min, max): ([f32; 2], [f32; 2]) =
            ([melt.min.x.to_num(), melt.min.z.to_num()], [melt.max.x.to_num(), melt.max.z.to_num()]);
        let at = Vec3::new((min[0] + max[0]) / 2.0, melt.level.to_num::<f32>() + 0.14, (min[1] + max[1]) / 2.0);
        let sheet = meshes.add(Plane3d::default().mesh().size(max[0] - min[0], max[1] - min[1]));
        let flat = Transform::from_translation(at);
        commands.spawn((Mesh3d(sheet), MeshMaterial3d(metal.clone()), flat, NotShadowCaster, ChildOf(root)));
        let gone = Transform::from_scale(Vec3::ZERO);
        let wave = (Wave(Some(index)), Mesh3d(cube.clone()), MeshMaterial3d(fire.clone()));
        commands.spawn((wave, gone, NotShadowCaster, ChildOf(root)));
    }
    if !arena.melts.is_empty() {
        let falls = (Wave(None), Mesh3d(cube.clone()), MeshMaterial3d(fire.clone()));
        commands.spawn((falls, Transform::from_scale(Vec3::ZERO), NotShadowCaster, ChildOf(root)));
    }
    if arena.surge.is_some() {
        let ring = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(96).without_caps().build().translated_by(Vec3::Y / 2.0));
        let paint = materials.add(StandardMaterial {
            base_color: Color::LinearRgba(LinearRgba::new(0.5, 0.9, 3.0, 0.6)),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let gone = Transform::from_scale(Vec3::ZERO);
        commands.spawn((Ring, Mesh3d(ring), MeshMaterial3d(paint), gone, NoFrustumCulling, NotShadowCaster, ChildOf(root)));
    }
}

/// Moves the plain look's fire along the channels, and lets the metal fall.
fn pour(sim: Res<Sim>, mut waves: Query<(&Wave, &mut Transform)>) {
    let (world, half) = (&sim.world, Vec3::splat(0.5));
    for (Wave(melt), mut place) in &mut waves {
        let fire = match melt {
            Some(index) => world.arena.melts.get(*index).and_then(|melt| melt.fire(world.tick)),
            None => world.arena.stream(world.tick),
        };
        let fire = fire.map(|(min, max)| (vec3(min), vec3(max)));
        let now = fire.map_or(Transform::from_scale(Vec3::ZERO), |(min, max)| {
            Transform::from_translation((min + max) * half).with_scale(max - min)
        });
        place.set_if_neq(now);
    }
}

/// Runs the plain ring of the surge out, and grows it in the middle while it gathers.
fn earth(fixed: Res<Time<Fixed>>, sim: Res<Sim>, mut rings: Query<&mut Transform, With<Ring>>) {
    let surge = sim.surge(fixed.overstep_fraction());
    let radius = surge.runs.unwrap_or(surge.gathers * 90.0);
    for mut place in &mut rings {
        place.set_if_neq(place.with_scale(if radius > 0.0 { Vec3::new(radius, 5.0, radius) } else { Vec3::ZERO }));
    }
}

/// Lets the plain columns of steam rise.
fn blow(sim: Res<Sim>, mut columns: Query<(&Steam, &mut Transform)>) {
    for (Steam(vent), mut place) in &mut columns {
        // The fight may have gone somewhere else since these were built.
        let force = sim.force(*vent);
        place.set_if_neq(place.with_scale(if force > 0.0 { Vec3::new(1.0, force, 1.0) } else { Vec3::ZERO }));
    }
}

/// A line round a block every 12 m up, about two thirds of a mech, and round the edge of its roof.
fn block_lines(lines: &mut Quads, min: Vec3, max: Vec3) {
    /// Far enough off the face not to fight with it at a distance.
    const OFF: f32 = 0.08;
    let middle = (min + max) / 2.0;
    let half = (max - min) / 2.0;
    let sides =
        [(Vec3::X, half.x, half.z), (Vec3::NEG_X, half.x, half.z), (Vec3::Z, half.z, half.x), (Vec3::NEG_Z, half.z, half.x)];
    for (out, reach, wide) in sides {
        let along = Vec3::Y.cross(out);
        let face = middle.with_y(0.0) + out * (reach + OFF);
        let mut height = min.y + 12.0;
        while height < max.y - 4.0 {
            lines.add(face + Vec3::Y * height, along * wide, Vec3::Y * 0.18);
            height += 12.0;
        }
        lines.add(face + Vec3::Y * (max.y - 0.5), along * wide, Vec3::Y * 0.5);
        lines.add(middle.with_y(max.y + OFF) + out * (reach - 0.6), out * 0.6, Vec3::Y.cross(out) * -wide);
    }
}

fn build_sky(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let to_sun = Vec3::new(-0.78, 0.55, 0.26).normalize();
    commands.spawn((
        Plain,
        DirectionalLight { illuminance: 9_000.0, color: Color::srgb(1.0, 0.96, 0.9), shadow_maps_enabled: true, ..default() },
        Transform::default().looking_to(-to_sun, Vec3::Y),
        CascadeShadowConfigBuilder { num_cascades: 3, first_cascade_far_bound: 90.0, maximum_distance: 900.0, ..default() }
            .build(),
    ));
    let mut unlit = |color: LinearRgba| materials.add(StandardMaterial { base_color: color.into(), unlit: true, ..default() });
    let (sun, star) = (unlit(LinearRgba::rgb(40.0, 36.0, 30.0)), unlit(LinearRgba::rgb(0.9, 0.95, 1.1)));
    let earth = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.42, 0.72),
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        ..default()
    });

    let sky = commands.spawn((Sky, Plain, Transform::default(), Visibility::default())).id();
    let far = (NoFrustumCulling, NotShadowCaster, NotShadowReceiver, ChildOf(sky));
    commands.spawn((
        Plain,
        Mesh3d(meshes.add(Sphere::new(130.0))),
        MeshMaterial3d(sun),
        Transform::from_translation(to_sun * 9_000.0),
        far.clone(),
    ));
    let at = Vec3::new(0.5, 0.36, -0.8).normalize() * 9_000.0;
    let ball = meshes.add(Sphere::new(1_700.0).mesh().ico(24).expect("few enough triangles"));
    commands.spawn((Plain, Mesh3d(ball), MeshMaterial3d(earth), Transform::from_translation(at), far.clone()));

    let mut stars = Quads::default();
    for index in 0..1_400_u32 {
        let noise = |which: u32| scrambled(index * 3 + which);
        let height = noise(0) * 2.0 - 1.0;
        let turn = noise(1) * std::f32::consts::TAU;
        let flat = (1.0 - height * height).sqrt();
        let out = Vec3::new(turn.cos() * flat, height, turn.sin() * flat);
        let size = 9.0 + 26.0 * noise(2).powi(6);
        let across = out.any_orthonormal_vector() * size;
        // Facing inward.
        stars.add(out * 9_800.0, across, across.cross(out));
    }
    commands.spawn((Plain, Mesh3d(meshes.add(stars.mesh())), MeshMaterial3d(star), far));
}

/// A number from 0 to 1 that looks like chance but is the same every run. Every bit of `from`
/// reaches every bit of the result, so neighbours have nothing in common.
fn scrambled(from: u32) -> f32 {
    let mut bits = from.wrapping_add(0x9E37_79B9);
    bits = (bits ^ (bits >> 16)).wrapping_mul(0x85EB_CA6B);
    bits = (bits ^ (bits >> 13)).wrapping_mul(0xC2B2_AE35);
    (bits ^ (bits >> 16)) as f32 / u32::MAX as f32
}
