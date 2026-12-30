//! The Earth as it is seen from the colony.

use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct EarthMaterial {
    #[uniform(0)]
    pub sun: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub day: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub clouds: Handle<Image>,
}

impl Material for EarthMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/earth.wesl".into()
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
