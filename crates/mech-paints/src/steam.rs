//! Steam that rises from vents.

use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

/// Matches `Steam` in steam.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct SteamMaterial {
    #[uniform(0)]
    pub steam: [Vec4; 3],
    #[texture(1)]
    #[sampler(2)]
    pub maps: Handle<Image>,
}

impl Material for SteamMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/steam.wesl".into()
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
}
