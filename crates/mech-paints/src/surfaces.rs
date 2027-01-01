//! What mechs, buildings and ice are painted with. All of it can be scarred.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

pub type BattleMaterial = ExtendedMaterial<StandardMaterial, Battle>;
pub type ColonyMaterial = ExtendedMaterial<StandardMaterial, Scarred>;

// The kinds below are "bindless": all materials of a kind sit in one table, so that the graphics card
// draws everything made of them in one go. That works on a Mac only with textures, not with buffers,
// which is why the scars come as a picture. scars.wesl has the other end of it. It reads one kind of
// row, so all of them have places 50 to 55, though only ice uses 52 to 54. The last is what the place lays on things, for
// mantle.wesl.

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[data(50, BattleSettings, binding_array(101))]
#[bind_group_data(Coated)]
#[bindless(index_table(range(50..56), binding(100)))]
pub struct Battle {
    pub settings: BattleSettings,
    #[texture(51, visibility(fragment))]
    pub wounds: Handle<Image>,
    #[texture(55, visibility(fragment))]
    pub mantle: Handle<Image>,
}

impl From<&Battle> for BattleSettings {
    fn from(battle: &Battle) -> Self {
        battle.settings.clone()
    }
}

/// Whether there is more to its paint than colors, which has a shader of its own, so that a mech without it costs
/// nothing more.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coated(pub bool);

impl From<&Battle> for Coated {
    fn from(battle: &Battle) -> Self {
        let BattleSettings { pattern, second, more, .. } = &battle.settings;
        Self(*pattern != 0 || second.w != 0.0 || more.x != 0.0)
    }
}

/// Matches `Battle` in battle.wesl.
#[derive(ShaderType, Reflect, Debug, Clone, Default)]
pub struct BattleSettings {
    pub kind: u32,
    pub wear: f32,
    pub glow: f32,
    /// The pattern on armor and trim, by its place in `Pattern::ALL`.
    pub pattern: u32,
    /// Its second color, and what the weather left, by its place in `Weather::ALL`.
    pub second: Vec4,
    /// How pearly the paint is.
    pub more: Vec4,
    /// For joined pieces, two for each name in [`MECH_PAINTS`]: its color and how rough it is, and
    /// then its metal, kind and glow.
    pub paints: [Vec4; MECH_PAINTS.len() * 2],
}

/// The materials of a mech that differ only in paint. Pieces made of them are joined.
pub const MECH_PAINTS: [&str; 9] = ["armor", "accent", "bone", "dark", "hazard", "frame", "steel", "chrome", "burnt"];

impl MaterialExtension for Battle {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/battle.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/battle.wesl".into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/battle.wesl".into()
    }
    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.0
            && let Some(fragment) = &mut descriptor.fragment
        {
            fragment.shader_defs.push("COATED".into());
        }
        Ok(())
    }
}

/// Ice, and metal with ice on it.
pub type FrostMaterial = ExtendedMaterial<StandardMaterial, Frost>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[data(50, FrostSettings, binding_array(101))]
#[bind_group_data(Mantled)]
#[bindless(index_table(range(50..56), binding(100)))]
pub struct Frost {
    pub settings: FrostSettings,
    #[texture(51, visibility(fragment))]
    pub scars: Handle<Image>,
    #[texture(52)]
    #[sampler(53)]
    pub maps: Handle<Image>,
    #[texture(54)]
    pub bumps: Handle<Image>,
    #[texture(55, visibility(fragment))]
    pub mantle: Handle<Image>,
    /// Whether that says anything about this. Without it, a shader that knows nothing of it does.
    pub mantled: bool,
}

/// Whether there is a map of what lies on the ground.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mantled(pub bool);

impl From<&Frost> for Mantled {
    fn from(frost: &Frost) -> Self {
        Self(frost.mantled)
    }
}

impl From<&Scarred> for Mantled {
    fn from(scarred: &Scarred) -> Self {
        Self(scarred.mantled)
    }
}

fn define(descriptor: &mut RenderPipelineDescriptor, mantled: Mantled) {
    if mantled.0
        && let Some(fragment) = &mut descriptor.fragment
    {
        fragment.shader_defs.push("MANTLED".into());
    }
}

impl From<&Frost> for FrostSettings {
    fn from(frost: &Frost) -> Self {
        frost.settings.clone()
    }
}

/// Matches `Frost` in frost.wesl.
#[derive(ShaderType, Reflect, Debug, Clone, Default)]
pub struct FrostSettings {
    /// Clear ice where it is deep. w is 1 for ice and 0 for metal.
    pub deep: Vec4,
    /// And where it is shallow. w is how much frost lies on what faces up. On rock, the color of what lies there if
    /// that isn't frost.
    pub shallow: Vec4,
    /// For a glacier: how plain its layers are, how much light comes through the walls of its crevasses, whether this
    /// is thin ice, and how worn that is.
    pub glacier: Vec4,
}

impl MaterialExtension for Frost {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/frost.wesl".into()
    }
    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        define(descriptor, key.bind_group_data);
        Ok(())
    }
}

/// Shows the scars of the fight on the colony.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[data(50, Surface, binding_array(101))]
#[bind_group_data(Mantled)]
#[bindless(index_table(range(50..56), binding(100)))]
pub struct Scarred {
    pub kind: u32,
    #[texture(51, visibility(fragment))]
    pub scars: Handle<Image>,
    #[texture(55, visibility(fragment))]
    pub mantle: Handle<Image>,
    pub mantled: bool,
}

/// Matches `Surface` in colony.wesl.
#[derive(ShaderType)]
pub struct Surface {
    pub kind: UVec4,
}

impl From<&Scarred> for Surface {
    fn from(scarred: &Scarred) -> Self {
        Self { kind: UVec4::new(scarred.kind, 0, 0, 0) }
    }
}

impl MaterialExtension for Scarred {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/colony.wesl".into()
    }
    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        define(descriptor, key.bind_group_data);
        Ok(())
    }
}
