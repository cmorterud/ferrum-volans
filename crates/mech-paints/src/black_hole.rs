//! The sky of the frozen sea, with the black hole in it.

use bevy::{
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

/// Matches `Hole` in black_hole.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Hole {
    /// Toward the hole, and half the width of its shadow in radians.
    pub toward: Vec4,
    /// Two directions in the plane of the disk, and out of it. After them how far off the hole is,
    /// how far the picture of bent light reaches off the shadow, and how far round.
    pub first: Vec4,
    pub second: Vec4,
    pub out: Vec4,
    /// Toward the star, and half its width in radians.
    pub star: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct HoleMaterial {
    #[uniform(0)]
    pub hole: Hole,
    #[texture(1)]
    #[sampler(2)]
    pub bent: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub gas: Handle<Image>,
    #[texture(5, dimension = "cube")]
    #[sampler(6)]
    pub stars: Handle<Image>,
}

impl Material for HoleMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/black_hole.wesl".into()
    }
    // As `HeavensMaterial` has it, and for the same reasons.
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
