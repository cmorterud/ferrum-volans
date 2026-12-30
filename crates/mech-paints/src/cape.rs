//! The sea and the storm around the cape.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

// These match cape.wesl.
pub const BOXES: usize = 24;
pub const BEAMS: usize = 12;
pub const WAKE: usize = 20;
pub const MECHS: usize = 4;

/// Matches `Cape` in cape.wesl.
#[derive(ShaderType, Debug, Clone)]
pub struct Settings {
    pub sun: Vec4,
    pub light: Vec4,
    pub counts: Vec4,
    pub mechs: [Vec4; MECHS],
    pub low: [Vec4; BOXES],
    pub high: [Vec4; BOXES],
    pub from_gun: [Vec4; BEAMS],
    pub to_end: [Vec4; BEAMS],
    pub wake: [Vec4; WAKE],
}

/// Which of the shaders in cape.wesl a thing gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Sky,
    Sea,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(Part)]
pub struct CapeMaterial {
    #[uniform(0)]
    pub settings: Settings,
    #[texture(1)]
    #[sampler(2)]
    pub storm: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub waves: Handle<Image>,
    pub part: Part,
}

impl From<&CapeMaterial> for Part {
    fn from(material: &CapeMaterial) -> Self {
        material.part
    }
}

impl Material for CapeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/cape.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.part == Part::Sky { AlphaMode::Blend } else { AlphaMode::Opaque }
    }
    /// The sky moves with the camera, so it has to be told to be behind everything.
    fn depth_bias(&self) -> f32 {
        if self.part == Part::Sky { -1.0e7 } else { 0.0 }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        pipeline: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let part = if key.bind_group_data == Part::Sky { "SKY" } else { "SEA" };
        if let Some(fragment) = &mut pipeline.fragment {
            fragment.shader_defs.push(part.into());
        }
        Ok(())
    }
}
