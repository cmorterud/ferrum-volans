//! The sky and the land of the drop from orbit.

use bevy::{
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

/// Matches `Plunge` in plunge.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Air {
    pub sun: Vec4,
    pub air: Vec4,
    pub flashes: [Vec4; 4],
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct PlungeMaterial {
    #[uniform(0)]
    pub air: Air,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub land: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    pub clouds: Handle<Image>,
}

impl Material for PlungeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/plunge.wesl".into()
    }
    /// As for [`crate::heavens::HeavensMaterial`]: after everything solid, and behind it.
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
