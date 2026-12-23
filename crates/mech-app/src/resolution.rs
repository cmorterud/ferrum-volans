//! How many pixels the 3D picture has. A MacBook's screen has nearly three times as many as a
//! 1080p one, so close together that few eyes can tell them apart, and each costs time. So the
//! fight is drawn to a picture of its own, no bigger than need be, and that is stretched over the
//! screen. Readouts and menus are drawn on top of it with every pixel the screen has.

use crate::camera::ChaseCamera;
use crate::offscreen::Offscreen;
use bevy::asset::RenderAssetUsages;
use bevy::camera::{ImageRenderTarget, RenderTarget, ShadowLodOrigin, visibility::RenderLayers};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};
use bevy::window::PrimaryWindow;

/// The most pixels the 3D picture has, and what F6 changes to next.
const MOST: [(f32, &str); 3] = [(1920.0 * 1200.0, "balanced"), (f32::INFINITY, "every pixel"), (1600.0 * 900.0, "fastest")];

#[derive(Resource, Default)]
pub struct Resolution {
    chosen: usize,
    /// Makes the picture smaller still, on each side. The profile uses it.
    pub less: Option<f32>,
    /// What is drawn now.
    pub size: UVec2,
}

impl Resolution {
    /// How sharp the picture is asked to be, in words, one for each choice.
    pub const NAMES: [&str; MOST.len()] = [MOST[0].1, MOST[1].1, MOST[2].1];

    pub fn chosen(&self) -> usize {
        self.chosen
    }

    pub fn choose(&mut self, which: usize) {
        self.chosen = which.min(MOST.len() - 1);
    }
}

/// The 3D picture as it lies on the screen, behind everything else there.
#[derive(Component)]
pub struct Backdrop;

/// The picture the 3D camera draws to.
#[derive(Resource)]
pub struct Picture(pub Handle<Image>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Resolution>()
        .add_systems(PostStartup, build)
        .add_systems(PreUpdate, (choose, fit).chain().after(bevy::input::InputSystems));
}

fn build(
    mut commands: Commands,
    camera: Single<Entity, With<ChaseCamera>>,
    offscreen: Option<Res<Offscreen>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut picture = Image::new_target_texture(64, 64, TextureFormat::Rgba8UnormSrgb, None);
    // Only the graphics card ever holds it.
    picture.data = None;
    picture.copy_on_resize = false;
    picture.asset_usage = RenderAssetUsages::default();
    let picture = images.add(picture);
    // Shadows look for the camera of the primary window, which this one no longer is.
    commands.entity(*camera).insert((RenderTarget::Image(picture.clone().into()), ShadowLodOrigin));
    let mut screen = commands.spawn((
        Camera2d,
        Camera { order: 1, ..default() },
        Msaa::Off,
        IsDefaultUiCamera,
        // It has nothing of its own to draw: only the readouts, and the picture behind them.
        RenderLayers::none(),
    ));
    if let Some(offscreen) = offscreen {
        screen.insert(RenderTarget::Image(offscreen.image.clone().into()));
    }
    commands.spawn((
        Backdrop,
        ImageNode { image: picture.clone(), image_mode: NodeImageMode::Stretch, ..default() },
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        GlobalZIndex(i32::MIN),
        Pickable::IGNORE,
    ));
    commands.insert_resource(Picture(picture));
}

fn choose(keys: Res<ButtonInput<KeyCode>>, mut resolution: ResMut<Resolution>) {
    if keys.just_pressed(KeyCode::F6) {
        resolution.chosen = (resolution.chosen + 1) % MOST.len();
    }
}

/// How much of each side of the screen the picture keeps, for it to have no more pixels than `most`.
fn share(screen: UVec2, most: f32) -> f32 {
    (most / screen.as_vec2().element_product().max(1.0)).sqrt().min(1.0)
}

/// Keeps the picture the size it should be, as the window changes.
fn fit(
    window: Query<&Window, With<PrimaryWindow>>,
    offscreen: Option<Res<Offscreen>>,
    picture: Res<Picture>,
    mut resolution: ResMut<Resolution>,
    mut images: ResMut<Assets<Image>>,
    mut camera: Single<&mut RenderTarget, With<ChaseCamera>>,
) {
    let (screen, scale) = match (window.single(), offscreen) {
        (Ok(window), _) => (window.physical_size(), window.scale_factor()),
        (_, Some(offscreen)) => (offscreen.size, 1.0),
        _ => return,
    };
    // A window that is put away has no size.
    if screen.min_element() == 0 {
        return;
    }
    let share = share(screen, MOST[resolution.chosen].0) * resolution.less.unwrap_or(1.0);
    let size = (screen.as_vec2() * share).round().as_uvec2().max(UVec2::ONE);
    if size == resolution.size {
        return;
    }
    if resolution.size != UVec2::ZERO {
        info!("the 3D picture is {} by {} ({})", size.x, size.y, MOST[resolution.chosen].1);
    }
    resolution.size = size;
    if let Some(mut image) = images.get_mut(&picture.0) {
        image.resize(Extent3d { width: size.x, height: size.y, ..default() });
    }
    // With its scale changed along, places on the picture are still places on the screen.
    let target = ImageRenderTarget { handle: picture.0.clone(), scale_factor: scale * size.x as f32 / screen.x as f32 };
    **camera = RenderTarget::Image(target);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_screen_keeps_every_pixel_and_a_large_one_gives_some_up() {
        let most = MOST[0].0;
        assert_eq!(share(UVec2::new(1920, 1080), most), 1.0);
        let mac = UVec2::new(3200, 1800);
        let kept = mac.as_vec2() * share(mac, most);
        assert!((kept.element_product() - most).abs() < 10.0);
        assert!((kept.x / kept.y - 16.0 / 9.0).abs() < 0.001);
        assert_eq!(share(mac, f32::INFINITY), 1.0);
    }
}
