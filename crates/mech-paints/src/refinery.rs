//! The sky, the sea of clouds and the mist of the refinery.

use bevy::{
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

/// Matches `Clouds` in clouds.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Clouds {
    /// Toward the sun, and what this is: the sky, the sea or mist.
    pub sun: Vec4,
    /// How high the clouds reach where the fight is.
    pub top: Vec4,
}

pub const SKY: f32 = 0.0;
pub const SEA: f32 = 1.0;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CloudMaterial {
    #[uniform(0, visibility(vertex, fragment))]
    pub clouds: Clouds,
    #[texture(1)]
    #[sampler(2)]
    pub sky: Handle<Image>,
    #[texture(3, visibility(vertex, fragment))]
    #[sampler(4, visibility(vertex, fragment))]
    pub sea: Handle<Image>,
}

impl Material for CloudMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/clouds.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/clouds.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.clouds.sun.w == SEA { AlphaMode::Opaque } else { AlphaMode::Blend }
    }
    /// The sky is drawn after everything solid and before anything else that can be seen through,
    /// as in heavens.rs.
    fn depth_bias(&self) -> f32 {
        if self.clouds.sun.w == SKY { -1.0e7 } else { 0.0 }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}
