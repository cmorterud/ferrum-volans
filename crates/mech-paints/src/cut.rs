//! The inside of whatever a blade has cut.

use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

/// What shows where something was opened. Which of them it is, as cut.wesl has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inside {
    Machine,
    /// The hot skin beside a cut.
    Skin,
    Rooms,
    Rubble,
    Ice,
    /// A building that was cut across, seen from above.
    Storey,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CutMaterial {
    #[uniform(0)]
    pub kind: Vec4,
}

impl CutMaterial {
    pub fn is_skin(&self) -> bool {
        self.kind.x == Inside::Skin as u32 as f32
    }
}

impl Material for CutMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/cut.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.is_skin() { AlphaMode::Add } else { AlphaMode::Opaque }
    }
    fn depth_bias(&self) -> f32 {
        if self.is_skin() { 4.0 } else { 0.0 }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}
