//! What goes on far behind the fight: ships, traffic and shots. See `background` in `mech-art`.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

// These match background.wesl.
pub const GROUPS: usize = 16;
pub const ROUTES: usize = 48;
pub const POINTS: usize = 512;

#[derive(ShaderType, Clone, Copy, Debug)]
pub struct GroupUniform {
    pub at: Mat4,
    pub when: Vec4,
}

#[derive(ShaderType, Clone, Copy, Debug)]
pub struct Route {
    pub way: Vec4,
    pub how: Vec4,
    pub up: Vec4,
}

/// Matches `Background` in background.wesl.
#[derive(ShaderType, Clone, Debug)]
pub struct Settings {
    pub clock: Vec4,
    pub fill: Vec4,
    pub groups: [GroupUniform; GROUPS],
    pub routes: [Route; ROUTES],
    pub points: [Vec4; POINTS],
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(Part)]
pub struct BackgroundMaterial {
    #[uniform(0)]
    pub settings: Settings,
    pub part: Part,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Solids,
    Lights,
}

impl From<&BackgroundMaterial> for Part {
    fn from(material: &BackgroundMaterial) -> Self {
        material.part
    }
}

impl Material for BackgroundMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/background.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/background.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.part == Part::Solids { AlphaMode::Opaque } else { AlphaMode::Premultiplied }
    }
    /// Right after the sky, so that smoke and shots of the fight are drawn over it.
    fn depth_bias(&self) -> f32 {
        if self.part == Part::Solids { 0.0 } else { -4.0e6 }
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
        if key.bind_group_data == Part::Lights {
            pipeline.vertex.shader_defs.push("LIGHTS".into());
            if let Some(fragment) = &mut pipeline.fragment {
                fragment.shader_defs.push("LIGHTS".into());
            }
            pipeline.primitive.cull_mode = None;
        }
        Ok(())
    }
}
