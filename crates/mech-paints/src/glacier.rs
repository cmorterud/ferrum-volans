//! The evening sky over the glacier.

use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

/// The sky, worked out in dusk.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DuskMaterial {
    #[uniform(0)]
    pub sun: Vec4,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub billows: Handle<Image>,
}

impl Material for DuskMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/dusk.wesl".into()
    }
    /// As in `heavens.rs`: after everything solid, and behind everything else that can be seen through.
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
