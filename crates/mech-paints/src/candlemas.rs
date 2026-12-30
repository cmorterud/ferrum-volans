//! The fire, smoke and embers of the burning ship.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

/// Flames, smoke and embers. How strong a mesh of them is comes from its [`MeshTag`], from 0 to 1023, and what they
/// are from its corners.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct BlazeMaterial {
    #[uniform(0)]
    pub state: Vec4,
    /// Which way the air of the last hall goes, by how much it takes the flames with it, and how much of its side has been
    /// torn off, from 0 to 1.
    #[uniform(0)]
    pub air: Vec4,
    /// How far it has taken the embers.
    #[uniform(0)]
    pub drift: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub maps: Handle<Image>,
}

impl Material for BlazeMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/blaze.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/blaze.wesl".into()
    }
    /// It gives light, and hides some of what is behind it.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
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
