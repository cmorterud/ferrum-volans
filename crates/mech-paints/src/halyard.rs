//! The night around the station, and the trench that is cut along it.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

/// How many parts a line is cut in.
pub const PARTS: usize = 64;

/// Matches `Night` in halyard.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Night {
    pub sun: Vec4,
    pub planet: Vec4,
    pub turned: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct NightMaterial {
    #[uniform(0)]
    pub night: Night,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub land: Handle<Image>,
}

impl Material for NightMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/halyard.wesl".into()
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

/// Matches `Rend` in rend.wesl.
#[derive(ShaderType, Debug, Clone)]
pub struct Rend {
    pub sun: Vec4,
    pub size: Vec4,
    pub line: Vec4,
    pub cut: [Vec4; PARTS / 4],
}

/// The trench along one of the lines.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct RendMaterial {
    #[uniform(0)]
    pub rend: Rend,
    #[texture(1)]
    #[sampler(2)]
    pub maps: Handle<Image>,
}

impl Material for RendMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/rend.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/rend.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}
