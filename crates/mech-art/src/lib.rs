//! The look of the game: the mech, the colony, the sky, and everything that burns or blows up.
//!
//! It knows nothing of the simulation. The game tells a [`mech::Mech`] where it is and how it is
//! driven, and a [`moves::Spray`] what just happened to it. Models, pictures and shaders are built
//! into the program, so it runs from anywhere.

pub mod colony;
pub mod fx;
pub mod heavens;
pub mod ice;
pub mod kit;
pub mod mech;
pub mod models;
pub mod moves;
pub mod places;
pub mod shadows;
pub mod sky;
pub mod surfaces;

use bevy::{asset::io::embedded::EmbeddedAssetRegistry, prelude::*};
use std::path::{Path, PathBuf};

/// Where the files built into the program are loaded from.
pub(crate) const ROOT: &str = "embedded://mech_art";

macro_rules! built_in {
    ($($file:literal)*) => { [$(($file, include_bytes!(concat!("../assets/", $file)).as_slice())),*] };
}

/// Gets everything ready to be loaded and drawn. Nothing is loaded until [`models::load`] asks.
pub struct ArtPlugin;

impl Plugin for ArtPlugin {
    fn build(&self, app: &mut App) {
        let registry = app.world_mut().get_resource_or_init::<EmbeddedAssetRegistry>();
        for (file, bytes) in built_in![
            "models/mech.glb" "models/parts.glb" "models/colony.glb" "models/arena.glb" "models/props.glb"
            "models/shipfall.glb"
            "shaders/battle.wesl" "shaders/earth.wesl" "shaders/fx.wesl"
            "shaders/frost.wesl" "shaders/heavens.wesl" "shaders/steam.wesl"
            "textures/armor_color.png" "textures/armor_normal.png" "textures/armor_orm.png"
            "textures/hull_color.png" "textures/hull_normal.png" "textures/hull_orm.png"
            "textures/inner_color.png" "textures/inner_normal.png" "textures/inner_orm.png"
            "textures/windows.png" "textures/decals.png" "textures/sky.png" "textures/probe.png"
            "textures/earth_day.jpg" "textures/earth_clouds.jpg"
            "textures/ice_maps.png" "textures/ice_normal.png" "textures/giant.jpg" "textures/rings.png"
            "textures/steam.png" "textures/vent.png" "textures/vent_glow.png"
        ] {
            registry.insert_asset(PathBuf::from(file), &Path::new("mech_art").join(file), bytes);
        }
        app.add_plugins((
            MaterialPlugin::<surfaces::BattleMaterial>::default(),
            MaterialPlugin::<sky::EarthMaterial>::default(),
            MaterialPlugin::<fx::FxMaterial>::default(),
            MaterialPlugin::<surfaces::FrostMaterial>::default(),
            MaterialPlugin::<heavens::HeavensMaterial>::default(),
            MaterialPlugin::<places::SteamMaterial>::default(),
        ))
        .init_resource::<fx::Fx>()
        .init_resource::<shadows::Shapes>()
        .add_systems(Update, (models::prepare, places::blow, shadows::take_over));
    }
}
