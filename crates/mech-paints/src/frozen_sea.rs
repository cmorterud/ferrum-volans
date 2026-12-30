//! The ice of the frozen sea, and the mechs that it mirrors.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, ColorWrites, Face, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

/// The ice of the sea: the ground, and the waves on it.
pub type SeaMaterial = ExtendedMaterial<StandardMaterial, Sea>;

/// The most things that the ground mirrors, apart from mechs.
pub const MIRRORED: usize = 16;

/// Matches `Sea` in ice_sea.wesl.
#[derive(ShaderType, Reflect, Debug, Clone)]
pub struct SeaSettings {
    /// Toward the star, and 0 for the ground or 1 for a wave.
    pub star: Vec4,
    /// Toward the hole, and how many things the ground mirrors.
    pub hole: Vec4,
    /// Two corners of a box, or the middle of a dome with 1 and how far it reaches each way.
    pub solids: [Vec4; MIRRORED * 2],
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Sea {
    #[uniform(50)]
    pub settings: SeaSettings,
    #[texture(51, visibility(fragment))]
    pub scars: Handle<Image>,
    #[texture(52)]
    #[sampler(53)]
    pub maps: Handle<Image>,
    #[texture(54)]
    pub bumps: Handle<Image>,
    #[texture(55)]
    pub mirrored: Handle<Image>,
}

impl MaterialExtension for Sea {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/ice_sea.wesl".into()
    }
}

/// A mech as the ice mirrors it. The ice itself only works out how the sky and what stands still look
/// in it.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(OnlyDepth)]
pub struct MirrorMaterial {
    /// Toward the star, toward the hole, and the mech's color.
    #[uniform(0)]
    pub lights: [Vec4; 3],
    #[texture(1)]
    #[sampler(2)]
    pub maps: Handle<Image>,
    #[texture(3)]
    pub mirrored: Handle<Image>,
    /// Every shape is drawn twice. The first time only finds out what is in front, because all of
    /// them are see-through and one mustn't show through another.
    pub only_depth: bool,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct OnlyDepth(pub bool);

impl From<&MirrorMaterial> for OnlyDepth {
    fn from(material: &MirrorMaterial) -> Self {
        Self(material.only_depth)
    }
}

impl Material for MirrorMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/sea_mech.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/sea_mech.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    /// After the sky, and before smoke and fire.
    fn depth_bias(&self) -> f32 {
        if self.only_depth { -9.0e6 } else { -8.0e6 }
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
        // Upside down, its faces turn the other way.
        pipeline.primitive.cull_mode = Some(Face::Front);
        if let Some(depth) = &mut pipeline.depth_stencil {
            depth.depth_write_enabled = key.bind_group_data.0.into();
        }
        if let (true, Some(fragment)) = (key.bind_group_data.0, &mut pipeline.fragment) {
            fragment.shader_defs.push("ONLY_DEPTH".into());
            for target in fragment.targets.iter_mut().flatten() {
                target.write_mask = ColorWrites::empty();
            }
        }
        Ok(())
    }
}
