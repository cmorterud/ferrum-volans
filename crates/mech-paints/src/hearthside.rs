//! The snowed-in city: the snow on its ground, the flakes in its air, the storm over it, and the shield that is round its bunker.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

pub type SnowMaterial = ExtendedMaterial<StandardMaterial, Snow>;

/// Matches `Snow` in snow.wesl.
#[derive(ShaderType, Reflect, Debug, Clone, Copy, Default)]
pub struct SnowSettings {
    /// How far the wind has blown, in metres, which way, and how hard it blows, from 0 to 1.
    pub wind: Vec4,
    /// How far from the bunker the warm ring is, how much of the snow that leaves, whether this lies on the ground (0) or
    /// hangs and stands (1), and how bright the lamps of the street are.
    pub melt: Vec4,
    /// Where the bunker is, and from where to where along the street there are lamps.
    pub place: Vec4,
    /// How a place on the ground is found on the map of what was swept away.
    pub frame: Vec4,
}

/// Snow, and what shows where there is none left. The first number of its texture coordinates is how deep it lies, in metres, and
/// the second is 1 for ice.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Snow {
    #[uniform(50)]
    pub settings: SnowSettings,
    #[texture(52)]
    #[sampler(53)]
    pub maps: Handle<Image>,
    #[texture(54)]
    pub bumps: Handle<Image>,
    /// How much of it was swept away or melted, and how wet and hot it is there. mantle.rs in mech-art keeps that.
    #[texture(55, visibility(vertex, fragment))]
    pub swept: Handle<Image>,
}

impl MaterialExtension for Snow {
    // It lies lower where it was swept away, which a pass before this one wouldn't know.
    fn enable_prepass() -> bool {
        false
    }
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/snow.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/snow.wesl".into()
    }
}

/// Everything in the air: flakes close to the eye, and snow that is torn off the ground. Matches flurry.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FlurryMaterial {
    /// How far the wind has carried them, and how hard it blows. Then their color, and how many of them there are, from 0 to 1.
    /// Then how the eye moves, in metres a second, for the streaks that they become.
    #[uniform(0)]
    pub flurry: [Vec4; 3],
}

impl Material for FlurryMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/flurry.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/flurry.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The storm overhead. Matches squall.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct SquallMaterial {
    /// The color of the air, and how far the clouds have been blown. Then the middle of the storm, and how hot that glows. Then how
    /// far the storm has torn open, and how much of the morning is behind it.
    #[uniform(0)]
    pub squall: [Vec4; 3],
    #[texture(1)]
    #[sampler(2)]
    pub clouds: Handle<Image>,
    #[texture(3, dimension = "cube")]
    #[sampler(4)]
    pub stars: Handle<Image>,
}

impl Material for SquallMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/squall.wesl".into()
    }
    /// Drawn after everything solid, and before anything else that can be seen through.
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

/// Matches `Shield` in shield.wesl.
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct Shield {
    /// Its middle, and how far it is from there.
    pub ball: Vec4,
    /// What there is to hit: which way from the middle, and how far round that it counts, as the sine of an angle.
    pub mark: Vec4,
    /// What that is: 0 nothing, 1 the bare patch, 2 the eye, 3 the light. Then how ripe it is, whether it is open, and the seconds
    /// for which it has been that.
    pub state: Vec4,
    /// Seconds, how full of breath it is, how hard it was just hit, and how much of it is gone, from 0 to 1.
    pub life: Vec4,
    /// Where each of the three sat, and the seconds since then, or less than nothing.
    pub scars: [Vec4; 3],
    /// Where a shot that fed it met it, and the seconds since then.
    pub fed: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ShieldMaterial {
    #[uniform(0)]
    pub shield: Shield,
    #[texture(1)]
    #[sampler(2)]
    pub threads: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub frost: Handle<Image>,
}

impl Material for ShieldMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/shield.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}
