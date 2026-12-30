//! The sky of the rocket launch, for every height.

use bevy::{
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

/// Matches `Ascent` in ascent.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Air {
    pub sun: Vec4,
    pub turn: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct AscentMaterial {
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

impl Material for AscentMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/ascent.wesl".into()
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
