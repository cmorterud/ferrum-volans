//! The flight that hides the loading.

use bevy::{
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

/// Matches `World` in voyage.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Drawn {
    pub toward: Vec4,
    pub kind: Vec4,
    pub air: Vec4,
}

/// Matches `Voyage` in voyage.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Skies {
    pub sun: Vec4,
    pub first: Drawn,
    pub second: Drawn,
}

/// The sky, with the worlds in it.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct VoyageMaterial {
    #[uniform(0)]
    pub skies: Skies,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub stars: Handle<Image>,
    #[texture(3)]
    pub land: Handle<Image>,
    #[texture(5)]
    pub clouds: Handle<Image>,
    #[texture(6)]
    #[sampler(4)]
    pub bands: Handle<Image>,
    #[texture(7)]
    pub cracks: Handle<Image>,
    #[texture(8)]
    pub rings: Handle<Image>,
}

impl Material for VoyageMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/voyage.wesl".into()
    }
    /// Drawn after everything solid, so that what is hidden is never worked out.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    /// And before all else that can be seen through.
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
