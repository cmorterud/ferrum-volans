//! The stars, the sun and the giant planet.

use bevy::{
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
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
