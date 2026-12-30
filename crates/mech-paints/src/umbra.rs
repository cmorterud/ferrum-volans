//! The dark of the dead fleet, and the light of the great cannon.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, Face, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

/// Matches `Dark` in umbra.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Dark {
    pub sun: Vec4,
    pub planet: Vec4,
    /// Where the light of a shot comes from, and how strong that is.
    pub shot: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DarkMaterial {
    #[uniform(0)]
    pub dark: Dark,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub land: Handle<Image>,
}

impl Material for DarkMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/umbra.wesl".into()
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

/// Matches `Flood` in flood.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Flood {
    /// Where it comes out, and how wide it is there.
    pub from: Vec4,
    /// The way it goes, and how much wider it gets.
    pub way: Vec4,
    /// What is in its way, and how large that is. 0 for nothing.
    pub shade: Vec4,
    /// How strong it is, how far it has come, and its seconds.
    pub now: Vec4,
}

/// The light of a shot, seen from the side or from inside.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FloodMaterial {
    #[uniform(0)]
    pub flood: Flood,
}

impl Material for FloodMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/flood.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    /// Its far side is what is drawn, so that it is there for whoever is inside too.
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = Some(Face::Front);
        Ok(())
    }
}
