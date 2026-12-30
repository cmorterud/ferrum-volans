//! The star of the forge, and all that is hot there.

use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

/// Matches `Forge` in forge.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct StarMaterial {
    #[uniform(0)]
    pub star: Vec4,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub fire: Handle<Image>,
}

impl Material for StarMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/star.wesl".into()
    }
    /// As for the other skies: drawn last, behind everything.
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

/// Which hot thing a [`HeatMaterial`] is, as melt.wesl has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hot {
    Sheet = 0,
    Glow = 1,
    Stream = 2,
    Flame = 3,
}

/// Everything here that gives off its own light and moves.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct HeatMaterial {
    #[uniform(0)]
    pub kind: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub fire: Handle<Image>,
    pub alpha: AlphaMode,
}

impl HeatMaterial {
    pub fn new(kind: Hot, fire: &Handle<Image>) -> Self {
        let alpha = if matches!(kind, Hot::Glow | Hot::Flame) { AlphaMode::Add } else { AlphaMode::Opaque };
        Self { kind: Vec4::new(kind as u32 as f32, 0.0, 0.0, 0.0), fire: fire.clone(), alpha }
    }
}

impl Material for HeatMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/melt.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        self.alpha
    }
    fn enable_shadows() -> bool {
        false
    }
}
