//! The look of the game: the mech, the colony, the sky, and everything that burns or blows up.
//!
//! It knows nothing of the simulation. The game tells a [`mech::Mech`] where it is and how it is
//! driven, a [`moves::Spray`] what just happened to it, and [`scars::Scars`] what was hit. Models and pictures come from `mech-assets`,
//! materials and shaders from `mech-paints`. All of them are built into the program, so it runs from anywhere.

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
pub mod mantle;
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

/// Gets everything ready to be loaded and drawn. Nothing is loaded until [`models::load`] asks.
pub struct ArtPlugin;

impl Plugin for ArtPlugin {
    fn build(&self, app: &mut App) {
        let registry = app.world_mut().get_resource_or_init::<EmbeddedAssetRegistry>();
        for (file, bytes) in mech_assets::FILES.iter().copied() {
            registry.insert_asset(PathBuf::from(file), &Path::new("mech_art").join(file), bytes);
        }
        app.add_plugins(mech_paints::plugin)
            .add_plugins((
                cloak::plugin,
                places::headlong::plugin,
                places::gravamen::plugin,
                places::candlemas::plugin,
                places::spaceport::plugin,
                places::outskirts::plugin,
                places::fireball::plugin,
                places::halyard::plugin,
                places::umbra::plugin,
                places::cantonment::plugin,
                places::karman::plugin,
                places::hearthside::plugin,
                places::keelrest::plugin,
            ))
            .add_plugins((severed::plugin, limbs::plugin, moving::plugin, mantle::plugin))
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
}
