//! Skies that are worked out in a shader: the planet, its rings, the moons and the sun in one draw.

use crate::sky::FarAway;
use bevy::{
    asset::RenderAssetUsages,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
    shader::ShaderRef,
};

/// Matches `Heavens` in heavens.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Heavens {
    /// Toward the sun.
    pub sun: Vec4,
    /// Toward the middle of the giant planet, and the sine of half its width.
    pub giant: Vec4,
    /// The axis it turns round, and which side of it faces us.
    pub axis: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct HeavensMaterial {
    #[uniform(0)]
    pub sky: Heavens,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub giant: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    pub rings: Handle<Image>,
}

impl Material for HeavensMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/heavens.wesl".into()
    }
    /// Drawn after everything solid, so that what is hidden is never worked out.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    /// It moves with the camera, so by its place alone it would count as the nearest thing there
    /// is and be drawn over smoke and steam.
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

/// Puts the sky round the camera, further off than anything else.
pub fn spawn<M: Material>(commands: &mut Commands, parent: Entity, meshes: &mut Assets<Mesh>, material: Handle<M>) -> Entity {
    /// Within the camera's reach, and past the last of the scenery.
    const FAR: f32 = 60_000.0;
    // Seen from inside.
    let ball = meshes.add(Sphere::new(1.0).mesh().ico(4).expect("few enough triangles"));
    let sky = commands.spawn((
        Mesh3d(ball),
        MeshMaterial3d(material),
        Transform::from_scale(Vec3::new(-FAR, FAR, FAR)),
        bevy::camera::visibility::NoFrustumCulling,
        FarAway(Vec3::ZERO),
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(parent),
    ));
    sky.id()
}

/// A picture of the light from every side, for metal and ice to reflect. `light` gives the
/// brightness of a direction, where 1 is white.
pub fn probe(light: impl Fn(Vec3) -> Vec3) -> Image {
    const SIZE: u32 = 64;
    let faces: [fn(f32, f32) -> Vec3; 6] = [
        |u, v| Vec3::new(1.0, -v, -u),
        |u, v| Vec3::new(-1.0, -v, u),
        |u, v| Vec3::new(u, 1.0, v),
        |u, v| Vec3::new(u, -1.0, -v),
        |u, v| Vec3::new(u, -v, 1.0),
        |u, v| Vec3::new(-u, -v, -1.0),
    ];
    let mut data = Vec::new();
    for face in faces {
        for y in 0..SIZE {
            for x in 0..SIZE {
                let at = |i: u32| (i as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
                // Cube maps are seen from inside, which turns z round.
                let way = face(at(x), at(y)).normalize() * Vec3::new(1.0, 1.0, -1.0);
                let color = Color::linear_rgb(light(way).x, light(way).y, light(way).z).to_srgba();
                data.extend([color.red, color.green, color.blue, 1.0].map(|c| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8));
            }
        }
    }
    let size = Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 6 };
    let mut image = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    image.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    image
}
