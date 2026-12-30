//! The sky of the falling fortress, and the fire around it.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

/// Matches `Descent` in descent.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Air {
    pub sun: Vec4,
    pub earth: Vec4,
    pub air: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DescentMaterial {
    #[uniform(0)]
    pub air: Air,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub land: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    pub clouds: Handle<Image>,
}

impl Material for DescentMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/descent.wesl".into()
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

/// Fire that streams along something. How strong it is comes from the [`MeshTag`], from 0 to 1023.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct PlasmaMaterial {
    #[uniform(0)]
    pub plasma: [Vec4; 3],
    #[texture(1)]
    #[sampler(2)]
    pub threads: Handle<Image>,
}

impl Material for PlasmaMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/plasma.wesl".into()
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
