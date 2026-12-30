//! The sky of the last duel.

use bevy::{
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

/// Matches `Fall` in karman.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Falling {
    pub sun: Vec4,
    pub planet: Vec4,
    pub wind: Vec4,
    pub air: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FallMaterial {
    #[uniform(0)]
    pub fall: Falling,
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

impl Material for FallMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/karman.wesl".into()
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
