//! Spares every pixel two things that Bevy's shaders do and this game has no use for. Both functions
//! are replaced as soon as Bevy's are loaded.
//!
//! **Light from the sky.** Where a card can hold many skies at once, Bevy's shader walks through a
//! list of the ones around a point for every pixel, in case rooms have their own. This game has one sky for all of an
//! arena, and the walk alone took a twelfth of a frame on an Apple chip. The light that comes out of
//! the direct lookup is the same.
//!
//! **Haze.** Where it glows toward the sun, Bevy looks up the sun's shadow a second time, to take the
//! glow off what lies in shadow. But haze glows all along the way there, and the shadows end 1,500 m
//! out, so that things far off against the sun changed color at a line.

use bevy::prelude::*;
use bevy::shader::{Shader, Source};

const BEVYS: &str = "@if(MULTIPLE_LIGHT_PROBES_IN_ARRAY)\n\nfn compute_radiances(";
const BEVYS_OTHER: &str = "@else   // MULTIPLE_LIGHT_PROBES_IN_ARRAY";

const OURS: &str = "
@if(MULTIPLE_LIGHT_PROBES_IN_ARRAY)
fn compute_radiances(
    input: LayerLightingInput,
    clusterable_object_index_ranges: ptr<function, ClusterableObjectIndexRanges>,
    world_position: vec3<f32>,
    found_diffuse_indirect: bool,
) -> EnvironmentMapRadiances {
    var radiances: EnvironmentMapRadiances;
    if (light_probes.view_cubemap_index < 0) {
        return radiances;
    }
    // With no room to have its own, the sky is the only one there is.
    if (!found_diffuse_indirect) {
        var toward = quat_rotate(light_probes.view_rotation, input.N);
        toward.z = -toward.z;
        radiances.irradiance = light_probes.intensity_for_view * textureSampleLevel(
            bindings::diffuse_environment_maps[0], bindings::environment_map_sampler, toward, 0.0).rgb;
    }
    var toward = quat_rotate(light_probes.view_rotation, radiance_sample_direction(input.N, input.R, input.roughness));
    toward.z = -toward.z;
    let blur = input.perceptual_roughness * f32(light_probes.smallest_specular_mip_level_for_view);
    radiances.radiance = light_probes.intensity_for_view * textureSampleLevel(
        bindings::specular_environment_maps[0], bindings::environment_map_sampler, toward, blur).rgb;
    return radiances;
}

";

pub fn plugin(app: &mut App) {
    app.add_systems(PreUpdate, replace);
}

const SHADED_HAZE: &str =
    "shadow = shadows::fetch_directional_shadow(i, fragment_world_position_vec4, view_direction_normal, view_z, frag_coord_xy);";

fn replace(mut loaded: MessageReader<AssetEvent<Shader>>, mut shaders: ResMut<Assets<Shader>>) {
    for event in loaded.read() {
        let AssetEvent::Added { id } = event else { continue };
        let Some(shader) = shaders.get(*id) else { continue };
        let Source::Wesl(source) = &shader.source else { continue };
        let new = if shader.path.ends_with("light_probe/environment_map.wesl") {
            plain(source)
        } else if shader.path.ends_with("render/pbr_functions.wesl") {
            source.contains(SHADED_HAZE).then(|| source.replace(SHADED_HAZE, ""))
        } else {
            continue;
        };
        match new {
            Some(new) => shaders.get_mut(*id).expect("it was there").source = Source::Wesl(new.into()),
            None => warn!("Bevy has changed {}, so it stays as Bevy has it", shader.path),
        }
    }
}

/// Bevy's function ends where the one for cards that hold a single sky begins.
fn plain(source: &str) -> Option<String> {
    let (before, rest) = source.split_once(BEVYS)?;
    let (_, after) = rest.split_once(BEVYS_OTHER)?;
    Some([before, OURS, BEVYS_OTHER, after].concat())
}
