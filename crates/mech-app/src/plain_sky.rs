//! Looks up the light from the sky directly.
//!
//! Where a card can hold many skies at once, Bevy's shader walks through a list of the ones around
//! a point for every pixel, in case rooms have their own. This game has one sky for all of an
//! arena, and the walk alone took a sixth of a frame on an Apple chip. So that one function of
//! Bevy's shader is replaced as soon as it is loaded; the light that comes out is the same.

use bevy::prelude::*;
use bevy::shader::{Shader, Source};

const BEVYS: &str = "@if(MULTIPLE_LIGHT_PROBES_IN_ARRAY)\n\nfn compute_radiances(";
const BEVYS_OTHER: &str = "@else   // MULTIPLE_LIGHT_PROBES_IN_ARRAY";

const OURS: &str = "
@if(MULTIPLE_LIGHT_PROBES_IN_ARRAY && !TEMPORAL_JITTER)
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

fn replace(mut loaded: MessageReader<AssetEvent<Shader>>, mut shaders: ResMut<Assets<Shader>>) {
    for event in loaded.read() {
        let AssetEvent::Added { id } = event else { continue };
        let Some(shader) = shaders.get(*id).filter(|s| s.path.ends_with("light_probe/environment_map.wesl")) else {
            continue;
        };
        let Source::Wesl(source) = &shader.source else { continue };
        match plain(source) {
            Some(plain) => shaders.get_mut(*id).expect("it was there").source = Source::Wesl(plain.into()),
            None => warn!("Bevy's light from the sky has changed, so it stays as Bevy has it"),
        }
    }
}

fn plain(source: &str) -> Option<String> {
    (source.contains(BEVYS) && source.contains(BEVYS_OTHER)).then(|| {
        source
            .replace(BEVYS, &(OURS.to_owned() + "@if(MULTIPLE_LIGHT_PROBES_IN_ARRAY && TEMPORAL_JITTER)\nfn compute_radiances("))
            .replace(BEVYS_OTHER, "@if(!MULTIPLE_LIGHT_PROBES_IN_ARRAY)")
    })
}
