//! Cloaks and banners.

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

pub type ClothMaterial = ExtendedMaterial<StandardMaterial, Cloth>;

/// Matches `Cloth` in cloth.wesl.
#[derive(ShaderType, Reflect, Debug, Clone, Copy)]
pub struct ClothSettings {
    pub color: Vec4,
    /// The border along its sides.
    pub trim: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Cloth {
    #[uniform(50)]
    pub settings: ClothSettings,
}

impl MaterialExtension for Cloth {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/cloth.wesl".into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/cloth.wesl".into()
    }
}
