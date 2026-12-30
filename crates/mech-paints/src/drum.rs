//! The land inside the colony, and the dust that blows out of it.

use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

/// Matches drum.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DrumMaterial {
    /// The air, the great hole overhead, and the z of a wall that ends the drum on this side, or 0.
    #[uniform(0)]
    pub drum: [Vec4; 3],
    #[texture(1)]
    #[sampler(2)]
    pub land: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub clouds: Handle<Image>,
    #[texture(5, dimension = "cube")]
    #[sampler(6)]
    pub stars: Handle<Image>,
    #[texture(7)]
    #[sampler(8)]
    pub globe: Handle<Image>,
}

impl Material for DrumMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/drum.wesl".into()
    }
    /// The sky is drawn after everything solid, and before anything else that can be seen through.
    /// What is under the hole is solid, or the sky would be drawn over it.
    fn alpha_mode(&self) -> AlphaMode {
        if self.drum[0].w > 0.5 { AlphaMode::Opaque } else { AlphaMode::Blend }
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

/// Matches gale.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct GaleMaterial {
    #[uniform(0)]
    pub dust: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub maps: Handle<Image>,
}

impl Material for GaleMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/gale.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &bevy::pbr::MaterialPipeline,
        descriptor: &mut bevy::render::render_resource::RenderPipelineDescriptor,
        _: &bevy::mesh::MeshVertexBufferLayoutRef,
        _: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        // Seen from inside as well.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}
