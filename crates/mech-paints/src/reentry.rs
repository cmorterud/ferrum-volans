//! Metal that glows as it falls, and the flames torn off it.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

/// Metal that glows from the air that rubs on it. It is put on the same mesh as the paint under it. Its
/// `scorched` tag says how hot it is.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ScorchMaterial {
    #[uniform(0)]
    pub scorch: [Vec4; 2],
    #[texture(1)]
    #[sampler(2)]
    pub threads: Handle<Image>,
}

impl ScorchMaterial {
    /// For what has this middle and is this large to each side, across the wind, and stays hot for `reach` meters.
    pub fn new(middle: Vec2, half: Vec2, reach: f32, threads: Handle<Image>) -> Self {
        Self { scorch: [Vec4::new(middle.x, middle.y, half.x, half.y), Vec4::new(reach, 260.0, 0.0, 0.0)], threads }
    }
}

impl Material for ScorchMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/scorch.wesl".into()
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
        // It lies exactly where the paint does, so it has to win against that.
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.bias.constant = 24;
            depth.bias.slope_scale = 1.0;
        }
        Ok(())
    }
}

/// Flames that are torn off something. How strong they are comes from the [`MeshTag`], from 0 to 1023.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct WakeMaterial {
    #[uniform(0)]
    pub wake: [Vec4; 4],
    #[texture(1)]
    #[sampler(2)]
    pub threads: Handle<Image>,
}

impl Material for WakeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/wake.wesl".into()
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
