//! The models and pictures of the game, as they are in the program.
//!
//! They are 700 MB. In a crate of their own they are packed once, and not again after every change to the code that draws them.
//! They come from the scripts in `art/blender`, and `mech-art` knows what each is for.

macro_rules! built_in {
    ($($file:literal)*) => { &[$(($file, include_bytes!(concat!("../assets/", $file)))),*] };
}

/// Each file under the name that it is loaded by, and what is in it. A browser fetches them one by one, as they are needed, so there
/// is none of them in the program there.
#[cfg(target_arch = "wasm32")]
pub static FILES: &[(&str, &[u8])] = &[];
#[cfg(not(target_arch = "wasm32"))]
#[rustfmt::skip]
pub static FILES: &[(&str, &[u8])] = built_in![
    "models/mech.glb" "models/parts.glb" "models/great.glb" "models/trestle.glb" "models/ammonite.glb"
    "models/hermit.glb" "models/thumbsplitter.glb" "models/man_o_war.glb" "models/fiddler.glb" "models/wrecklight.glb"
    "models/volans.glb" "models/penitent.glb" "models/verdict.glb" "models/vigil.glb" "models/cinder.glb"
    "models/marshal.glb" "models/seawall.glb" "models/cloudburst.glb" "models/skipjack.glb" "models/marlin.glb"
    "models/groundswell.glb" "models/crosscurrent.glb" "models/carapace.glb" "models/moving.glb" "models/blade.glb"
    "models/bolt_ons.glb" "models/light.glb" "models/land.glb" "models/flyers.glb" "models/colony.glb"
    "models/arena.glb" "models/props.glb" "models/shipfall.glb" "models/drum.glb" "models/refinery.glb"
    "models/forge.glb" "models/tether.glb" "models/headlong.glb" "models/cape.glb" "models/keep.glb"
    "models/bulkhead.glb" "models/gravamen.glb" "models/candlemas.glb" "models/spaceport.glb" "models/outskirts.glb"
    "models/halyard.glb" "models/moorings.glb" "models/umbra.glb" "models/cantonment.glb" "models/drift.glb"
    "models/hearthside.glb" "models/stakes.glb" "models/keelrest.glb"
    "textures/sea_gas.jpg" "textures/sea_sky.jpg" "textures/storm.jpg" "textures/armor_color.png"
    "textures/armor_normal.png" "textures/armor_orm.png" "textures/hull_color.png" "textures/hull_normal.png"
    "textures/hull_orm.png" "textures/inner_color.png" "textures/inner_normal.png" "textures/inner_orm.png"
    "textures/windows.png" "textures/decals.png" "textures/marks.png" "textures/sky.png" "textures/probe.png"
    "textures/earth_day.jpg" "textures/earth_clouds.jpg" "textures/ice_maps.png" "textures/ice_normal.png"
    "textures/giant.jpg" "textures/rings.png" "textures/steam.png" "textures/vent.png" "textures/vent_glow.png"
    "textures/stone_color.png" "textures/stone_normal.png" "textures/stone_orm.png" "textures/glass_color.png"
    "textures/glass_normal.png" "textures/glass_orm.png" "textures/glass_glow.png" "textures/facade_color.png"
    "textures/facade_orm.png" "textures/road_color.png" "textures/lawn_color.png" "textures/land.jpg"
    "textures/clouds.png" "textures/cloud_sky.jpg" "textures/cloud_sea.png" "textures/fire.png" "textures/dusk.jpg"
    "textures/waves.png" "textures/descent.jpg" "textures/blaze.jpg" "textures/dawn.jpg" "textures/night.jpg"
    "textures/verdant.jpg"
];

#[cfg(test)]
mod tests {
    /// One that isn't in the list is never found, and the place that needs it stays empty.
    #[test]
    fn every_file_is_built_in() {
        for folder in ["models", "textures"] {
            for file in std::fs::read_dir(format!("{}/assets/{folder}", env!("CARGO_MANIFEST_DIR"))).unwrap() {
                let name = format!("{folder}/{}", file.unwrap().file_name().display());
                assert!(super::FILES.iter().any(|(file, _)| *file == name), "{name} is not in the list at the top of lib.rs");
            }
        }
    }
}
