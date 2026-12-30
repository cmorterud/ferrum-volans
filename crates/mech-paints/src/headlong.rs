//! What rushes past the starship.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

/// The sky: its glow ahead and astern, the furthest stars, and thin clouds that stream past.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct RushMaterial {
    /// Toward the sun.
    #[uniform(0)]
    pub sun: Vec4,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub clouds: Handle<Image>,
}

impl Material for RushMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/rush.wesl".into()
    }
    /// Drawn after everything solid, so that what is hidden is never worked out.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    /// It moves with the camera, and has to be drawn before all else that can be seen through.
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

/// The stars that go by, and the engines' plumes.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct StreakMaterial {
    /// x is how fast they go by, y how much dimmer they are than they could be, and z how far along the way
    /// what they go by has come. w is how high the middle of it all is.
    #[uniform(0)]
    pub rush: Vec4,
}

impl Material for StreakMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/streaks.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/streaks.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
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
    /// A ribbon turns to the camera with either side.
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

/// The light that runs along a cargo track, as fast as the track does.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct TrackMaterial {
    /// Its color. w is how fast it goes to +z.
    #[uniform(0)]
    pub light: Vec4,
}

impl Material for TrackMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/track.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
    fn depth_bias(&self) -> f32 {
        -1.0e6
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}
