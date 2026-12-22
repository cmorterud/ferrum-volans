//! Stars, Earth, the sun, and the light they give.

use bevy::{
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver, Skybox},
    prelude::*,
    render::render_resource::{AsBindGroup, TextureViewDescriptor, TextureViewDimension},
    shader::ShaderRef,
};

/// Toward the sun. It rakes across the deck, so tall things throw long shadows.
pub fn sun() -> Vec3 {
    Vec3::new(-0.75, 0.5, 0.26).normalize()
}

/// Toward the middle of Earth, seen through the open side of the rim.
pub fn earth() -> Vec3 {
    Vec3::new(0.34, 0.2, -1.0).normalize()
}

const EARTH_DISTANCE: f32 = 40_000.0;
const EARTH_RADIUS: f32 = 20_500.0;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct EarthMaterial {
    #[uniform(0)]
    sun: Vec4,
    #[texture(1)]
    #[sampler(2)]
    day: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    clouds: Handle<Image>,
}

impl Material for EarthMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/earth.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.sun.w > 0.5 { AlphaMode::Add } else { AlphaMode::Opaque }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Things so far away that they move with the camera.
#[derive(Component)]
pub struct FarAway(Vec3);

#[derive(Resource)]
pub struct SkyImages {
    pub stars: Handle<Image>,
    pub probe: Handle<Image>,
    ready: bool,
}

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<EarthMaterial>>,
) {
    commands.insert_resource(SkyImages {
        stars: assets.load("textures/sky.png"),
        probe: assets.load("textures/probe.png"),
        ready: false,
    });
    let (day, clouds) = (assets.load("textures/earth_day.jpg"), assets.load("textures/earth_clouds.jpg"));
    let ball = meshes.add(Sphere::new(1.0).mesh().uv(160, 96));
    // Turned so that a coast and cloud bands face the deck instead of open ocean.
    let turn = Quat::from_euler(EulerRot::XYZ, 0.55, 2.2, 0.35);
    for (air, size) in [(0.0, 1.0), (1.0, 1.022)] {
        commands.spawn((
            Mesh3d(ball.clone()),
            MeshMaterial3d(materials.add(EarthMaterial { sun: sun().extend(air), day: day.clone(), clouds: clouds.clone() })),
            Transform::from_rotation(turn * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(EARTH_RADIUS * size)),
            FarAway(earth() * EARTH_DISTANCE),
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.95, 0.88), illuminance: 11_500.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1500.0, ..default() }
            .build(),
        Transform::default().looking_to(-sun(), Vec3::Y),
    ));
    // Light coming back from Earth, soft and blue, on the side the sun leaves dark.
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.68, 0.81, 1.0), illuminance: 2_100.0, ..default() },
        Transform::default().looking_to(-(earth() + Vec3::Y * 0.25), Vec3::Y),
    ));
    // Bounce from the far side of the rim overhead.
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.94, 0.85), illuminance: 2_400.0, ..default() },
        Transform::default().looking_to(Vec3::new(-0.45, -0.7, -0.6), Vec3::Y),
    ));
}

pub fn follow(camera: Single<&Transform, With<Camera3d>>, mut far: Query<(&mut Transform, &FarAway), Without<Camera3d>>) {
    for (mut t, f) in &mut far {
        t.translation = camera.translation + f.0;
    }
}

/// The pictures hold six stacked faces; once loaded they become cube maps.
pub fn finish(
    mut commands: Commands,
    sky: Option<ResMut<SkyImages>>,
    mut images: ResMut<Assets<Image>>,
    camera: Query<Entity, With<Camera3d>>,
) {
    let Some(mut sky) = sky else { return };
    let Ok(camera) = camera.single() else { return };
    if sky.ready || images.get(&sky.stars).is_none() || images.get(&sky.probe).is_none() {
        return;
    }
    for h in [&sky.stars, &sky.probe] {
        let mut image = images.get_mut(h).unwrap();
        image.reinterpret_stacked_2d_as_array(6).expect("six square faces");
        image.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    }
    commands.entity(camera).insert((
        Skybox { image: Some(sky.stars.clone()), brightness: 1100.0, ..default() },
        GeneratedEnvironmentMapLight { environment_map: sky.probe.clone(), intensity: 2100.0, ..default() },
    ));
    sky.ready = true;
}

/// Adds the smaller copies of a picture that keep it from shimmering at a distance.
pub fn add_mips(image: &mut Image) {
    let size = image.texture_descriptor.size;
    let (Some(data), 1, 1) = (image.data.as_mut(), size.depth_or_array_layers, image.texture_descriptor.mip_level_count) else {
        return;
    };
    let (mut w, mut h) = (size.width as usize, size.height as usize);
    if data.len() != w * h * 4 {
        return;
    }
    let mut last = data.clone();
    let mut levels = 1;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = Vec::with_capacity(nw * nh * 4);
        for y in 0..nh {
            for x in 0..nw {
                let (x0, y0) = (x * 2, y * 2);
                let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
                for c in 0..4 {
                    let at = |x: usize, y: usize| last[(y * w + x) * 4 + c] as u32;
                    next.push(((at(x0, y0) + at(x1, y0) + at(x0, y1) + at(x1, y1) + 2) / 4) as u8);
                }
            }
        }
        data.extend_from_slice(&next);
        last = next;
        (w, h) = (nw, nh);
        levels += 1;
    }
    image.texture_descriptor.mip_level_count = levels;
}

impl SkyImages {
    pub fn is_ready(&self) -> bool {
        self.ready
    }
}
