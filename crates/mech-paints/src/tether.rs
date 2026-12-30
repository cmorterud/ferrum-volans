//! The sky, the water and the cable of the space elevator.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

// These match tether.wesl.
pub const BOXES: usize = 48;
pub const MECHS: usize = 8;

/// Matches `Tether` in tether.wesl.
#[derive(ShaderType, Debug, Clone)]
pub struct Settings {
    pub sun: Vec4,
    pub light: Vec4,
    pub surge: Vec4,
    pub mechs: [Vec4; MECHS],
    pub low: [Vec4; BOXES],
    pub high: [Vec4; BOXES],
}

/// Which of the shaders in tether.wesl a thing gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Sky,
    Water,
    Curtain,
    Strand,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(Part)]
pub struct TetherMaterial {
    #[uniform(0)]
    pub settings: Settings,
    #[texture(1)]
    #[sampler(2)]
    pub dusk: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub waves: Handle<Image>,
    pub part: Part,
}

impl From<&TetherMaterial> for Part {
    fn from(material: &TetherMaterial) -> Self {
        material.part
    }
}

impl Material for TetherMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/tether.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        match self.part {
            Part::Sky | Part::Strand => AlphaMode::Blend,
            Part::Water => AlphaMode::Opaque,
            Part::Curtain => AlphaMode::Add,
        }
    }
    /// The sky moves with the camera, so it has to be told to be behind everything. The cable comes next.
    fn depth_bias(&self) -> f32 {
        match self.part {
            Part::Sky => -1.0e7,
            Part::Strand => -9.0e6,
            Part::Water | Part::Curtain => 0.0,
        }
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
        let part = match key.bind_group_data {
            Part::Sky => "SKY",
            Part::Water => "WATER",
            Part::Curtain => "CURTAIN",
            Part::Strand => "STRAND",
        };
        if let Some(fragment) = &mut pipeline.fragment {
            fragment.shader_defs.push(part.into());
        }
        if key.bind_group_data == Part::Curtain {
            pipeline.primitive.cull_mode = None;
        }
        Ok(())
    }
}
