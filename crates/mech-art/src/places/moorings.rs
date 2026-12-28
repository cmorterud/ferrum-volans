//! What the war has brought to the foot of the tether: the paints of the machines that wade in to cut it. All the rest of
//! this place is the tether's.

use super::gravamen;
use crate::surfaces::{Textures, lit, works};
use bevy::prelude::*;

pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    Some(match name {
        "warden" => works(t, Vec3::new(0.15, 0.16, 0.175), 0.6, 0.45),
        "warden_dark" => works(t, Vec3::new(0.055, 0.06, 0.07), 0.62, 0.5),
        "warden_band" => works(t, Vec3::new(0.55, 0.3, 0.07), 0.6, 0.4),
        // Its windows, cold in all this red light.
        "warden_lit" => lit(Vec3::new(1.6, 3.0, 2.7)),
        "grave_hot" => return gravamen::paint(name, t),
        _ => return None,
    })
}
