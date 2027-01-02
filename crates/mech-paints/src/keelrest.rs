//! The floor of the sea: its silt and rock and what rusts there, what drifts in the water, the light of lamps in it, the water itself, and
//! what grows there.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

pub type SeabedMaterial = ExtendedMaterial<StandardMaterial, Seabed>;

/// Matches `Seabed` in seabed.wesl.
#[derive(ShaderType, Reflect, Debug, Clone, Copy, Default)]
pub struct SeabedSettings {
    /// What it is: 0 for ground and rock, 1 for what was built, 2 for the submarine, 3 for what shines on that. Then how much silt lies
    /// on it, which of the submarine's four lengths it belongs to, and 1 for the mouth that it calls with.
    pub what: Vec4,
    /// How a place on the ground is found on the map of what was swept away.
    pub frame: Vec4,
}

/// Silt, rock and rust. What changes from one moment to the next is in the picture that mantle.rs in mech-art keeps.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Seabed {
    #[uniform(50)]
    pub settings: SeabedSettings,
    #[texture(52)]
    #[sampler(53)]
    pub maps: Handle<Image>,
    #[texture(54)]
    pub bumps: Handle<Image>,
    #[texture(55)]
    pub swept: Handle<Image>,
}

impl MaterialExtension for Seabed {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/seabed.wesl".into()
    }
}

/// Matches `Motes` in motes.wesl.
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct Motes {
    /// How far the water has carried them, and seconds.
    pub drift: Vec4,
    /// How the eye moves, in metres a second, and how bright they are without any lamp.
    pub passes: Vec4,
    /// Lamps: where each is and how far it reaches, and which way it shines and the cosine of half its angle.
    pub lamps: [Vec4; 3],
    pub ways: [Vec4; 3],
    /// Where something stirs the water, and how far round.
    pub stirs: [Vec4; 6],
}

/// Everything that drifts in the water.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct MotesMaterial {
    #[uniform(0)]
    pub motes: Motes,
}

/// What shines and hides nothing, and is seen from both sides.
macro_rules! only_light {
    ($shader:literal) => {
        fn alpha_mode(&self) -> AlphaMode {
            // With nothing in the last number of a color this only adds.
            AlphaMode::Premultiplied
        }
        fn enable_prepass() -> bool {
            false
        }
        fn enable_shadows() -> bool {
            false
        }
        fn fragment_shader() -> ShaderRef {
            concat!("embedded://mech_art/shaders/", $shader).into()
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
    };
}

impl Material for MotesMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/motes.wesl".into()
    }
    only_light!("motes.wesl");
}

/// The cone of a lamp in the water. Matches shaft.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ShaftMaterial {
    /// Its color and how bright it is. Then how long it is in metres, how much it is broken up by what is in the water, and how far from
    /// the eye it begins to show.
    #[uniform(0)]
    pub shaft: [Vec4; 2],
    #[texture(1)]
    #[sampler(2)]
    pub clouds: Handle<Image>,
}

impl Material for ShaftMaterial {
    only_light!("shaft.wesl");
}

/// The water where there is nothing else. Matches fathoms.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FathomsMaterial {
    /// How bright the day above is, and how far from the middle of the basin everything that lives there shines.
    #[uniform(0)]
    pub fathoms: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub clouds: Handle<Image>,
}

impl Material for FathomsMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/fathoms.wesl".into()
    }
    /// Drawn after everything solid, and before anything else that can be seen through.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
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

/// Matches `Pens` in pens.wesl.
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct Pens {
    /// Where something is that wakes them, and how far round.
    pub stirs: [Vec4; 6],
    /// Where the player's lamp is and how bright, and which way it shines.
    pub lamp: Vec4,
    pub way: Vec4,
}

/// Stalks with a light at the end, many of them in one mesh.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct PensMaterial {
    #[uniform(0)]
    pub pens: Pens,
    #[texture(1, visibility(vertex))]
    pub sea: Handle<Image>,
}

impl Material for PensMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/pens.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/pens.wesl".into()
    }
    // They bend, which a pass before this one wouldn't know.
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}
