//! What the wind carries out of the breach.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

/// Matches gust.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct GustMaterial {
    /// How far the air has come in metres, how strong it blows, the gap between the doors, and how far what it
    /// carried has fallen since it came to rest.
    #[uniform(0)]
    pub gust: [Vec4; 2],
}

impl Material for GustMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/gust.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/gust.wesl".into()
    }
    /// Scraps are solid and streaks only add light.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    /// Right after the sky, so that smoke and shots are drawn over them.
    fn depth_bias(&self) -> f32 {
        -5.0e6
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
