//! The look of the game: the mech, the colony, the sky, and everything that burns or blows up.
//!
//! It knows nothing of the simulation. The game tells a [`mech::Mech`] where it is and how it is
//! driven, a [`moves::Spray`] what just happened to it, and [`scars::Scars`] what was hit. Models, pictures and shaders are built
//! into the program, so it runs from anywhere.

pub mod aim;
pub mod background;
pub mod bare;
pub mod blade;
pub mod burnt;
pub mod cleave;
pub mod cloak;
pub mod coats;
pub mod colony;
pub mod extras;
pub mod four;
pub mod fx;
mod gate;
pub mod glacier;
pub mod greatsword;
pub mod heavens;
mod holds;
pub mod ice;
pub mod impacts;
mod joined;
pub mod kit;
mod knives;
mod lance;
pub mod light_mechs;
pub mod limbs;
pub mod loose;
pub mod marks;
pub mod mech;
pub mod models;
pub mod moves;
pub mod moving;
pub mod places;
pub mod puffers;
pub mod raised;
pub mod room;
pub mod scars;
pub mod severed;
pub mod shadows;
pub mod shape;
pub mod sky;
mod sleeves;
pub mod slice;
pub mod surfaces;
mod swing;
mod two;
pub mod voyage;

use bevy::asset::{AssetEventSystems, io::embedded::EmbeddedAssetRegistry};
use bevy::camera::visibility::VisibilitySystems;
use bevy::prelude::*;
use std::path::{Path, PathBuf};

/// Where models and pictures are loaded from. They are built into the program, but for a browser, which finds them beside the
/// page.
pub(crate) const ROOT: &str = if cfg!(target_arch = "wasm32") { "mech_art" } else { "embedded://mech_art" };

macro_rules! built_in {
    ($($file:literal)*) => { [$(($file, include_bytes!(concat!("../assets/", $file)).as_slice())),*] };
}

/// Keeps the shaders that only other shaders use.
#[derive(Resource)]
struct Shared(#[expect(dead_code)] [Handle<Shader>; 3]);

/// Gets everything ready to be loaded and drawn. Nothing is loaded until [`models::load`] asks.
pub struct ArtPlugin;

impl Plugin for ArtPlugin {
    fn build(&self, app: &mut App) {
        let registry = app.world_mut().get_resource_or_init::<EmbeddedAssetRegistry>();
        let shaders = built_in![
            "shaders/battle.wesl" "shaders/colony.wesl" "shaders/scars.wesl" "shaders/cut.wesl" "shaders/coats.wesl"
            "shaders/cloth.wesl" "shaders/earth.wesl" "shaders/fx.wesl" "shaders/frost.wesl" "shaders/heavens.wesl"
            "shaders/steam.wesl" "shaders/drum.wesl" "shaders/gale.wesl" "shaders/clouds.wesl" "shaders/dusk.wesl"
            "shaders/star.wesl" "shaders/melt.wesl" "shaders/rush.wesl" "shaders/streaks.wesl" "shaders/track.wesl"
            "shaders/tether.wesl" "shaders/black_hole.wesl" "shaders/ice_sea.wesl" "shaders/sea_mirror.wesl"
            "shaders/sea_mech.wesl" "shaders/cape.wesl" "shaders/gust.wesl" "shaders/descent.wesl"
            "shaders/plasma.wesl" "shaders/fireball.wesl" "shaders/scorch.wesl" "shaders/wake.wesl"
            "shaders/blaze.wesl" "shaders/ascent.wesl" "shaders/halyard.wesl" "shaders/rend.wesl"
            "shaders/umbra.wesl" "shaders/flood.wesl" "shaders/karman.wesl" "shaders/plunge.wesl"
            "shaders/drift.wesl" "shaders/voyage.wesl" "shaders/lens.wesl" "shaders/background.wesl"
        ];
        // A browser fetches these one by one, as they are needed: together they are most of a gigabyte.
        #[cfg(target_arch = "wasm32")]
        let models: [(&str, &[u8]); 0] = [];
        #[cfg(not(target_arch = "wasm32"))]
        let models = built_in![
            "models/mech.glb" "models/parts.glb" "models/great.glb" "models/trestle.glb" "models/ammonite.glb"
            "models/hermit.glb" "models/thumbsplitter.glb" "models/man_o_war.glb" "models/fiddler.glb"
            "models/wrecklight.glb" "models/volans.glb" "models/penitent.glb" "models/verdict.glb" "models/vigil.glb"
            "models/cinder.glb" "models/marshal.glb" "models/seawall.glb" "models/cloudburst.glb"
            "models/skipjack.glb" "models/marlin.glb" "models/groundswell.glb" "models/crosscurrent.glb"
            "models/carapace.glb" "models/moving.glb" "models/blade.glb" "models/bolt_ons.glb" "models/light.glb"
            "models/land.glb" "models/flyers.glb" "models/colony.glb" "models/arena.glb" "models/props.glb"
            "models/shipfall.glb" "models/drum.glb" "models/refinery.glb" "models/forge.glb" "models/tether.glb"
            "models/headlong.glb" "textures/sea_gas.jpg" "textures/sea_sky.jpg" "models/cape.glb" "models/keep.glb"
            "textures/storm.jpg" "textures/armor_color.png" "textures/armor_normal.png" "textures/armor_orm.png"
            "textures/hull_color.png" "textures/hull_normal.png" "textures/hull_orm.png" "textures/inner_color.png"
            "textures/inner_normal.png" "textures/inner_orm.png" "textures/windows.png" "textures/decals.png"
            "textures/marks.png" "textures/sky.png" "textures/probe.png" "textures/earth_day.jpg"
            "textures/earth_clouds.jpg" "textures/ice_maps.png" "textures/ice_normal.png" "textures/giant.jpg"
            "textures/rings.png" "textures/steam.png" "textures/vent.png" "textures/vent_glow.png"
            "textures/stone_color.png" "textures/stone_normal.png" "textures/stone_orm.png"
            "textures/glass_color.png" "textures/glass_normal.png" "textures/glass_orm.png" "textures/glass_glow.png"
            "textures/facade_color.png" "textures/facade_orm.png" "textures/road_color.png" "textures/lawn_color.png"
            "textures/land.jpg" "textures/clouds.png" "textures/cloud_sky.jpg" "textures/cloud_sea.png"
            "textures/fire.png" "textures/dusk.jpg" "textures/waves.png" "models/bulkhead.glb" "models/gravamen.glb"
            "textures/descent.jpg" "models/candlemas.glb" "textures/blaze.jpg" "models/spaceport.glb"
            "models/outskirts.glb" "textures/dawn.jpg" "models/halyard.glb" "textures/night.jpg"
            "models/moorings.glb" "models/umbra.glb" "models/cantonment.glb" "models/drift.glb"
            "textures/verdant.jpg"
        ];
        for (file, bytes) in shaders.into_iter().chain(models) {
            registry.insert_asset(PathBuf::from(file), &Path::new("mech_art").join(file), bytes);
        }
        app.add_plugins((
            MaterialPlugin::<surfaces::BattleMaterial>::default(),
            MaterialPlugin::<surfaces::ColonyMaterial>::default(),
            MaterialPlugin::<sky::EarthMaterial>::default(),
            MaterialPlugin::<fx::FxMaterial>::default(),
            MaterialPlugin::<surfaces::FrostMaterial>::default(),
            MaterialPlugin::<heavens::HeavensMaterial>::default(),
            MaterialPlugin::<places::SteamMaterial>::default(),
            places::headlong::materials,
            MaterialPlugin::<places::drum::DrumMaterial>::default(),
            MaterialPlugin::<places::drum::GaleMaterial>::default(),
            MaterialPlugin::<places::refinery::CloudMaterial>::default(),
            MaterialPlugin::<places::glacier::DuskMaterial>::default(),
            MaterialPlugin::<places::forge::StarMaterial>::default(),
            MaterialPlugin::<places::forge::HeatMaterial>::default(),
            MaterialPlugin::<places::tether::TetherMaterial>::default(),
        ))
        // Bevy takes no more than 15 at a time.
        .add_plugins((
            MaterialPlugin::<places::black_hole::HoleMaterial>::default(),
            MaterialPlugin::<places::frozen_sea::SeaMaterial>::default(),
            MaterialPlugin::<places::frozen_sea::MirrorMaterial>::default(),
            MaterialPlugin::<places::bulkhead::GustMaterial>::default(),
        ))
        .add_plugins((MaterialPlugin::<places::drift::OrbitMaterial>::default(), cloak::plugin))
        .add_plugins(MaterialPlugin::<places::cape::CapeMaterial>::default())
        .add_plugins(MaterialPlugin::<background::BackgroundMaterial>::default())
        .add_plugins(places::gravamen::materials)
        .add_plugins((places::candlemas::materials, places::spaceport::materials))
        .add_plugins((
            places::outskirts::plugin,
            places::fireball::materials,
            places::halyard::materials,
            places::umbra::materials,
            places::cantonment::materials,
            places::karman::materials,
        ))
        .add_plugins((severed::plugin, limbs::plugin, moving::plugin, MaterialPlugin::<voyage::VoyageMaterial>::default()))
        .init_resource::<fx::Fx>()
        .init_resource::<shadows::Shapes>()
        .init_resource::<scars::Scars>()
        .init_resource::<impacts::Impacts>()
        .init_resource::<loose::Loose>()
        .add_systems(
            Update,
            (
                models::prepare,
                places::blow,
                places::tether::climb,
                places::drift::turn,
                places::drum::pull,
                places::refinery::burn,
                places::forge::burn,
                (places::bulkhead::follow, places::evening::go_on),
            ),
        )
        // Whatever this frame has put up gets its shape before the sun sees it, or it would be drawn into the shadows in
        // full for a frame, with steps that the graphics card has never prepared.
        .add_systems(
            PostUpdate,
            (shadows::take_over, places::frozen_sea::reflect, voyage::come_aboard)
                .chain()
                .in_set(shadows::TakeOver)
                .before(AssetEventSystems)
                .before(TransformSystems::Propagate)
                .before(VisibilitySystems::VisibilityPropagate),
        )
        .add_systems(PostUpdate, places::refinery::close_in)
        .add_systems(PostUpdate, (scars::upload, places::tether::flow, places::cape::flow, places::cape::feed));
        // Other shaders are written with these. They are found by name, once they are loaded.
        let assets = app.world().resource::<AssetServer>();
        let shared = ["scars", "coats", "sea_mirror"].map(|name| assets.load(format!("embedded://mech_art/shaders/{name}.wesl")));
        app.insert_resource(Shared(shared));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bevy ends the program if something is added twice, as when two places bring the same material.
    #[test]
    fn it_can_all_be_added() {
        let ground = (MinimalPlugins, AssetPlugin::default(), ImagePlugin::default(), bevy::mesh::MeshPlugin);
        App::new().add_plugins(ground).init_asset::<Shader>().add_plugins(ArtPlugin);
    }

    /// One that isn't in the list is never found, and the place that needs it stays empty.
    #[test]
    fn every_asset_is_built_in() {
        let list = include_str!("lib.rs");
        for folder in ["models", "shaders", "textures"] {
            for file in std::fs::read_dir(format!("{}/assets/{folder}", env!("CARGO_MANIFEST_DIR"))).unwrap() {
                let name = format!("\"{folder}/{}\"", file.unwrap().file_name().display());
                assert!(list.contains(&name), "{name} is not in the list at the top of lib.rs");
            }
        }
    }
}
