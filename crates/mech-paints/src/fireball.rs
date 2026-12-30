//! Large balls of fire that hide what is behind them.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FireballMaterial {
    #[uniform(0)]
    pub sun: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub clouds: Handle<Image>,
}

impl Material for FireballMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/fireball.wesl".into()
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
        // It is seen from inside too.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}
