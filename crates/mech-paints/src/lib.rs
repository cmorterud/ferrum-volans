//! The paints of the game: every material that has shaders of its own, and those shaders, in `assets/shaders`.
//!
//! They only say what a shader is given. What is painted with them, and when, is up to `mech-art`, which has a file of the same name
//! for most of these. Bevy makes a large piece of code for each kind of material, more than half of all that `mech-art` was. So
//! they are a crate of their own, which is built once and not after every change to the look.

pub mod background;
pub mod black_hole;
pub mod bulkhead;
pub mod candlemas;
pub mod cantonment;
pub mod cape;
pub mod cloth;
pub mod cut;
pub mod drift;
pub mod drum;
pub mod fireball;
pub mod forge;
pub mod frozen_sea;
pub mod fx;
pub mod glacier;
pub mod gravamen;
pub mod halyard;
pub mod headlong;
pub mod hearthside;
pub mod heavens;
pub mod karman;
pub mod keelrest;
pub mod reentry;
pub mod refinery;
pub mod sky;
pub mod spaceport;
pub mod steam;
pub mod surfaces;
pub mod tether;
pub mod umbra;
pub mod voyage;

use bevy::{asset::io::embedded::EmbeddedAssetRegistry, prelude::*};
use std::path::{Path, PathBuf};

macro_rules! built_in {
    ($($file:literal)*) => { [$(($file, include_bytes!(concat!("../assets/", $file)).as_slice())),*] };
}

/// Keeps the shaders that only other shaders use.
#[derive(Resource)]
struct Shared(#[expect(dead_code)] [Handle<Shader>; 5]);

/// Makes every paint known to Bevy, and its shaders. They are found under the name of `mech_art`, as the shaders name each other so,
/// too.
pub fn plugin(app: &mut App) {
    let registry = app.world_mut().get_resource_or_init::<EmbeddedAssetRegistry>();
    for (file, bytes) in built_in![
        "shaders/battle.wesl" "shaders/colony.wesl" "shaders/scars.wesl" "shaders/cut.wesl" "shaders/coats.wesl"
        "shaders/cloth.wesl" "shaders/earth.wesl" "shaders/fx.wesl" "shaders/frost.wesl" "shaders/heavens.wesl"
        "shaders/steam.wesl" "shaders/drum.wesl" "shaders/gale.wesl" "shaders/clouds.wesl" "shaders/dusk.wesl"
        "shaders/star.wesl" "shaders/melt.wesl" "shaders/rush.wesl" "shaders/streaks.wesl" "shaders/track.wesl"
        "shaders/tether.wesl" "shaders/black_hole.wesl" "shaders/ice_sea.wesl" "shaders/sea_mirror.wesl"
        "shaders/sea_mech.wesl" "shaders/cape.wesl" "shaders/gust.wesl" "shaders/descent.wesl" "shaders/plasma.wesl"
        "shaders/fireball.wesl" "shaders/scorch.wesl" "shaders/wake.wesl" "shaders/blaze.wesl" "shaders/ascent.wesl"
        "shaders/halyard.wesl" "shaders/rend.wesl" "shaders/umbra.wesl" "shaders/flood.wesl" "shaders/karman.wesl"
        "shaders/plunge.wesl" "shaders/drift.wesl" "shaders/voyage.wesl" "shaders/lens.wesl" "shaders/background.wesl"
        "shaders/snow.wesl" "shaders/flurry.wesl" "shaders/squall.wesl" "shaders/shield.wesl"
        "shaders/mantle.wesl" "shaders/undersea.wesl" "shaders/seabed.wesl" "shaders/motes.wesl" "shaders/shaft.wesl"
        "shaders/fathoms.wesl" "shaders/pens.wesl"
    ] {
        registry.insert_asset(PathBuf::from(file), &Path::new("mech_art").join(file), bytes);
    }
    // Bevy takes no more than 15 at a time.
    app.add_plugins((
        MaterialPlugin::<surfaces::BattleMaterial>::default(),
        MaterialPlugin::<surfaces::ColonyMaterial>::default(),
        MaterialPlugin::<sky::EarthMaterial>::default(),
        MaterialPlugin::<fx::FxMaterial>::default(),
        MaterialPlugin::<surfaces::FrostMaterial>::default(),
        MaterialPlugin::<heavens::HeavensMaterial>::default(),
        MaterialPlugin::<steam::SteamMaterial>::default(),
        MaterialPlugin::<headlong::RushMaterial>::default(),
        MaterialPlugin::<headlong::StreakMaterial>::default(),
        MaterialPlugin::<headlong::TrackMaterial>::default(),
        MaterialPlugin::<drum::DrumMaterial>::default(),
        MaterialPlugin::<drum::GaleMaterial>::default(),
        MaterialPlugin::<refinery::CloudMaterial>::default(),
        MaterialPlugin::<glacier::DuskMaterial>::default(),
    ))
    .add_plugins((
        MaterialPlugin::<forge::StarMaterial>::default(),
        MaterialPlugin::<forge::HeatMaterial>::default(),
        MaterialPlugin::<tether::TetherMaterial>::default(),
        MaterialPlugin::<black_hole::HoleMaterial>::default(),
        MaterialPlugin::<frozen_sea::SeaMaterial>::default(),
        MaterialPlugin::<frozen_sea::MirrorMaterial>::default(),
        MaterialPlugin::<bulkhead::GustMaterial>::default(),
        MaterialPlugin::<drift::OrbitMaterial>::default(),
        MaterialPlugin::<cloth::ClothMaterial>::default(),
        MaterialPlugin::<cape::CapeMaterial>::default(),
        MaterialPlugin::<background::BackgroundMaterial>::default(),
        MaterialPlugin::<gravamen::DescentMaterial>::default(),
        MaterialPlugin::<gravamen::PlasmaMaterial>::default(),
        MaterialPlugin::<reentry::ScorchMaterial>::default(),
    ))
    .add_plugins((
        MaterialPlugin::<reentry::WakeMaterial>::default(),
        MaterialPlugin::<candlemas::BlazeMaterial>::default(),
        MaterialPlugin::<spaceport::AscentMaterial>::default(),
        MaterialPlugin::<fireball::FireballMaterial>::default(),
        MaterialPlugin::<halyard::NightMaterial>::default(),
        MaterialPlugin::<halyard::RendMaterial>::default(),
        MaterialPlugin::<umbra::DarkMaterial>::default(),
        MaterialPlugin::<umbra::FloodMaterial>::default(),
        MaterialPlugin::<cantonment::PlungeMaterial>::default(),
        MaterialPlugin::<karman::FallMaterial>::default(),
        MaterialPlugin::<cut::CutMaterial>::default(),
        MaterialPlugin::<voyage::VoyageMaterial>::default(),
    ))
    .add_plugins((
        MaterialPlugin::<hearthside::SnowMaterial>::default(),
        MaterialPlugin::<hearthside::FlurryMaterial>::default(),
        MaterialPlugin::<hearthside::SquallMaterial>::default(),
        MaterialPlugin::<hearthside::ShieldMaterial>::default(),
        MaterialPlugin::<keelrest::SeabedMaterial>::default(),
        MaterialPlugin::<keelrest::MotesMaterial>::default(),
        MaterialPlugin::<keelrest::ShaftMaterial>::default(),
        MaterialPlugin::<keelrest::FathomsMaterial>::default(),
        MaterialPlugin::<keelrest::PensMaterial>::default(),
    ));
    // Other shaders are written with these. They are found by name, once they are loaded.
    let assets = app.world().resource::<AssetServer>();
    let shared = ["scars", "coats", "sea_mirror", "mantle", "undersea"]
        .map(|name| assets.load(format!("embedded://mech_art/shaders/{name}.wesl")));
    app.insert_resource(Shared(shared));
}

#[cfg(test)]
mod tests {
    /// One that isn't in the list is never found, and whatever is painted with it stays away.
    #[test]
    fn every_shader_is_built_in() {
        let list = include_str!("lib.rs");
        for file in std::fs::read_dir(format!("{}/assets/shaders", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let name = format!("\"shaders/{}\"", file.unwrap().file_name().display());
            assert!(list.contains(&name), "{name} is not in the list at the top of lib.rs");
        }
    }
}
