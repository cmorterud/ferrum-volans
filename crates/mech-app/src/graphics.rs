//! How much the picture costs: a choice of four for whoever doesn't want to know more, and the lines of the settings
//! that it sets. Which of the four a new player starts with goes by their graphics card.
//!
//! It only changes what is worth its time on a slow card: how many pixels there are (`resolution.rs`), how the sun's
//! shadows are made, how edges are smoothed, and the effects that are only for show (`lens.rs`, `passing.rs`).
//! No choice shows less of the fight than another.

use crate::Options;
use crate::camera::ChaseCamera;
use crate::loading::Loading;
use crate::resolution::Resolution;
use crate::voyage::Eye;
use bevy::anti_alias::fxaa::Fxaa;
use bevy::light::{CascadeShadowConfig, DirectionalLightShadowMap, ShadowFilteringMethod};
use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::settings::Backends;
use wgpu_types::DeviceType;

/// How the sun's shadows are made. Each layer of them is drawn anew in every frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shadows {
    Simple,
    Good,
    Full,
    Finest,
}

impl Shadows {
    pub const ALL: [Self; 4] = [Self::Simple, Self::Good, Self::Full, Self::Finest];
    pub const NAMES: [&str; 4] = ["simple", "good", "full", "finest"];

    /// How many pixels a layer has on each side.
    fn size(self) -> usize {
        [1024, 2048, 2048, 4096][self as usize]
    }

    /// The most layers there are.
    fn layers(self) -> usize {
        [2, 3, 4, 4][self as usize]
    }

    fn edges(self) -> ShadowFilteringMethod {
        match self {
            Self::Simple | Self::Good => ShadowFilteringMethod::Hardware2x2,
            Self::Full | Self::Finest => ShadowFilteringMethod::Gaussian,
        }
    }
}

/// How the edges of things are smoothed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edges {
    Rough,
    /// By looking at the finished picture.
    Quick,
    /// By drawing every edge four times as finely.
    Smooth,
}

impl Edges {
    pub const ALL: [Self; 3] = [Self::Rough, Self::Quick, Self::Smooth];
    pub const NAMES: [&str; 3] = ["rough", "quick", "smooth"];
}

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Graphics {
    pub shadows: Shadows,
    pub edges: Edges,
    /// Light rays, the light of blasts and shots on what is around them, and the smear of speed.
    pub extras: bool,
}

impl Default for Graphics {
    fn default() -> Self {
        Preset::High.graphics()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Low,
    Medium,
    High,
    Best,
}

impl Preset {
    pub const ALL: [Self; 4] = [Self::Low, Self::Medium, Self::High, Self::Best];
    pub const NAMES: [&str; 4] = ["low", "medium", "high", "best"];

    pub fn named(name: &str) -> Option<Self> {
        Self::NAMES.iter().position(|known| *known == name).map(|which| Self::ALL[which])
    }

    pub fn graphics(self) -> Graphics {
        let (shadows, edges, extras) = match self {
            Self::Low => (Shadows::Simple, Edges::Quick, false),
            Self::Medium => (Shadows::Good, Edges::Smooth, true),
            Self::High => (Shadows::Full, Edges::Smooth, true),
            Self::Best => (Shadows::Finest, Edges::Smooth, true),
        };
        Graphics { shadows, edges, extras }
    }

    /// Which of [`Resolution::NAMES`] goes with it.
    pub fn sharpness(self) -> usize {
        let name = ["coarse", "fastest", "balanced", "every pixel"][self as usize];
        Resolution::NAMES.iter().position(|known| *known == name).expect("a test looks at all four")
    }

    /// The one that these are, unless somebody made a mix of their own.
    pub fn of(graphics: &Graphics, sharpness: usize) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.graphics() == *graphics && preset.sharpness() == sharpness)
    }

    /// Where to start on this card. The picture gets smaller by itself while a card can't keep up, so a guess that is a
    /// little too high does no harm.
    pub fn guess(backend: Backends, kind: DeviceType) -> Self {
        match kind {
            // Apple's are a part of the processor too, and do well.
            _ if backend.contains(Backends::METAL) => Self::High,
            DeviceType::DiscreteGpu => Self::High,
            DeviceType::IntegratedGpu | DeviceType::Cpu => Self::Low,
            DeviceType::VirtualGpu | DeviceType::Other => Self::Medium,
        }
    }

    pub fn for_card(card: &RenderAdapterInfo) -> Self {
        Self::guess(Backends::from(card.backend), card.device_type)
    }
}

/// How a place has the layers of its sun's shadows, before any are taken away.
#[derive(Component)]
struct AsBuilt(CascadeShadowConfig);

pub fn plugin(app: &mut App) {
    let preset = app.world().resource::<Options>().graphics.unwrap_or(Preset::High);
    app.insert_resource(preset.graphics())
        .add_systems(PostStartup, start.after(crate::resolution::build))
        .add_systems(PostUpdate, (set, layer).before(bevy::light::SimulationLightSystems::UpdateDirectionalLightCascades));
}

/// What the command line asks for goes with its own number of pixels. The settings read theirs later.
fn start(options: Res<Options>, mut resolution: ResMut<Resolution>) {
    if let Some(preset) = options.graphics {
        resolution.choose(preset.sharpness());
    }
}

/// Everything but the layers.
fn set(
    mut commands: Commands,
    graphics: Res<Graphics>,
    mut before: Local<Option<Graphics>>,
    mut map: ResMut<DirectionalLightShadowMap>,
    mut resolution: ResMut<Resolution>,
    mut loading: ResMut<Loading>,
    cameras: Query<Entity, Or<(With<ChaseCamera>, With<Eye>)>>,
) {
    let was = before.replace(*graphics);
    if was == Some(*graphics) {
        return;
    }
    if map.size != graphics.shadows.size() {
        map.size = graphics.shadows.size();
    }
    resolution.set_extras(graphics.extras);
    for camera in &cameras {
        let mut camera = commands.entity(camera);
        camera.insert((graphics.shadows.edges(), if graphics.edges == Edges::Smooth { Msaa::Sample4 } else { Msaa::Off }));
        if graphics.edges == Edges::Quick {
            camera.insert(Fxaa::default());
        } else {
            camera.remove::<Fxaa>();
        }
    }
    // The card needs other steps for everything there is, also for what doesn't show yet.
    let steps = |graphics: Graphics| (graphics.shadows.edges(), graphics.edges == Edges::Smooth);
    if was.is_some_and(|was| steps(was) != steps(*graphics)) {
        loading.rehearse_again();
    }
}

/// Fewer layers reach as far, and are coarser. A new place comes with all of its own.
fn layer(
    mut commands: Commands,
    graphics: Res<Graphics>,
    mut suns: Query<(Entity, &mut CascadeShadowConfig, Option<&AsBuilt>), With<DirectionalLight>>,
) {
    for (sun, mut layers, built) in &mut suns {
        let whole = match built {
            Some(_) if !graphics.is_changed() => continue,
            Some(built) => built.0.clone(),
            None => {
                commands.entity(sun).insert(AsBuilt(layers.clone()));
                layers.clone()
            }
        };
        let bounds = fewer(&whole.bounds, graphics.shadows.layers());
        if layers.bounds != bounds {
            *layers = CascadeShadowConfig { bounds, ..whole };
        }
    }
}

/// Keeps where the last layer ends, so that no shadow ends sooner, and of the others those close by, but not only the
/// closest: with two layers of four, that is the second and the last.
fn fewer(bounds: &[f32], most: usize) -> Vec<f32> {
    let gone = bounds.len().saturating_sub(most);
    if gone == 0 {
        return bounds.to_vec();
    }
    let (last, near) = bounds.split_last().expect("there are more than that");
    near.iter().skip(gone / 2).take(most - 1).chain([last]).copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_is_told_from_the_others_and_a_mix_is_none_of_them() {
        for (preset, name) in Preset::ALL.into_iter().zip(Preset::NAMES) {
            assert_eq!(Preset::of(&preset.graphics(), preset.sharpness()), Some(preset));
            assert_eq!(Preset::named(name), Some(preset));
        }
        let mix = Graphics { extras: false, ..Preset::High.graphics() };
        assert_eq!(Preset::of(&mix, Preset::High.sharpness()), None);
        assert_eq!(Preset::High.sharpness(), Resolution::default().chosen(), "a scripted run is drawn as it always was");
    }

    #[test]
    fn a_weak_card_starts_low_and_a_mac_does_not() {
        assert_eq!(Preset::guess(Backends::METAL, DeviceType::IntegratedGpu), Preset::High);
        assert_eq!(Preset::guess(Backends::VULKAN, DeviceType::IntegratedGpu), Preset::Low);
        assert_eq!(Preset::guess(Backends::DX12, DeviceType::DiscreteGpu), Preset::High);
    }

    #[test]
    fn fewer_layers_reach_as_far() {
        let all = [45.0, 145.0, 466.0, 1500.0];
        assert_eq!(fewer(&all, 4), all);
        assert_eq!(fewer(&all, 3), [45.0, 145.0, 1500.0]);
        assert_eq!(fewer(&all, 2), [145.0, 1500.0]);
        assert_eq!(fewer(&[900.0], 2), [900.0]);
    }
}
