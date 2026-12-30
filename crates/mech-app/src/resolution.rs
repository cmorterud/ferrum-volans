//! How many pixels the 3D picture has. A MacBook's screen has nearly three times as many as a
//! 1080p one, so close together that few eyes can tell them apart, and each costs time. So the
//! fight is drawn to a picture of its own, no bigger than need be, and that is stretched over the
//! screen. Readouts and menus are drawn on top of it with every pixel the screen has.
//!
//! When frames run late, as in a big blast close by, the picture is made smaller until they don't.

use crate::Options;
use crate::camera::ChaseCamera;
use crate::loading::Loading;
use crate::offscreen::Offscreen;
use crate::screen::in_one_go;
use crate::voyage::Flight;
use bevy::asset::RenderAssetUsages;
use bevy::camera::{ImageRenderTarget, RenderTarget, ShadowLodOrigin, Viewport, visibility::RenderLayers};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};
use bevy::window::PrimaryWindow;
use std::time::Duration;
use web_time::Instant;

/// The most pixels the 3D picture has, and what F6 changes to next.
const MOST: [(f32, &str); 4] =
    [(1920.0 * 1200.0, "balanced"), (f32::INFINITY, "every pixel"), (1600.0 * 900.0, "fastest"), (1280.0 * 720.0, "coarse")];

/// How much of each side is left at each step down.
const STEPS: [f32; 4] = [1.0, 0.86, 0.73, 0.62];
/// A frame that takes longer than this is late. 60 a second leaves 16.7 ms, and no two are the same.
const LATE: Duration = Duration::from_micros(18_500);
/// One that takes longer than this is very late.
const VERY_LATE: Duration = Duration::from_millis(28);
/// Frames until one with a new size comes through: some are always on their way.
const ON_THEIR_WAY: u32 = 4;
/// How long nothing has to be late before the picture grows again, at first and at most.
const CALM: [Duration; 2] = [Duration::from_millis(1500), Duration::from_secs(12)];
/// A frame of a larger picture is expected to keep up if it should take no longer than this.
const FITS: f32 = 0.016;
/// How much of a frame's time goes with the pixels, for that. Rather too much of it than too little.
const BY_PIXELS: f32 = 0.8;
/// How long after a change a larger picture may be expected to keep up, at first and at most.
const SOON: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(3)];
/// About how far back it counts what frames usually take, in seconds.
const USUALLY: f32 = 0.5;
/// Being late again within so many frames of growing means that it was too early.
const TOO_EARLY: u32 = 90;
/// If the smallest picture is late for so long, then its size is not what takes the time.
const NO_USE: Duration = Duration::from_secs(3);
/// It is then left whole for this long.
const GIVE_UP: Duration = Duration::from_secs(20);

#[derive(Resource, Default)]
pub struct Resolution {
    chosen: usize,
    /// Makes the picture smaller still, on each side. The profile uses it.
    pub less: Option<f32>,
    /// What is drawn now.
    pub size: UVec2,
    /// The whole picture, of which that may be a part.
    whole: UVec2,
    /// How much of what is only for show has been taken away, from 0 to 1.
    eased: f32,
    /// None of that is wanted at all.
    bare: bool,
}

impl Resolution {
    /// How much there is room for of what is only for show, from 0 to 1. It goes while frames run late.
    pub fn spare(&self) -> f32 {
        if self.bare { 0.0 } else { 1.0 - self.eased }
    }

    /// Whether what is only for show is wanted.
    pub fn set_extras(&mut self, wanted: bool) {
        self.bare = !wanted;
    }

    /// `took` seconds later. It goes fast and comes back slowly, so that nobody sees it come and go.
    fn ease(&mut self, took: f32) {
        // The profile makes the picture smaller to learn what that saves, and all else has to stay as it is for that.
        let late = self.is_smaller() && self.less.is_none();
        self.eased = (self.eased + if late { took / 0.4 } else { -took / 3.0 }).clamp(0.0, 1.0);
    }

    /// The whole picture.
    pub fn whole(&self) -> UVec2 {
        self.whole
    }

    /// Whether less than the whole picture is drawn, to keep up.
    pub fn is_smaller(&self) -> bool {
        self.size != self.whole
    }
}

/// How much of each side is drawn where nobody can see it.
const TINY: f32 = 0.06;

/// Finds the largest picture that keeps up.
struct Pace {
    step: usize,
    /// Frames since the last change, and time.
    since: u32,
    ago: Duration,
    /// What a frame has usually taken since then, in seconds.
    usual: Option<f32>,
    /// That change was to a larger picture.
    grew: bool,
    /// The last eight frames, a bit each: which were late.
    late: u8,
    calm: Duration,
    /// How long it has to be calm, which grows each time that growing turns out to be too early.
    needed: Duration,
    /// How long after a change it may grow because a larger picture should keep up. This grows in the same way.
    soon: Duration,
    /// How long it has been late at the last step.
    in_vain: Duration,
    rest: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        let none = Duration::ZERO;
        Self {
            step: 0,
            since: 0,
            ago: none,
            usual: None,
            grew: false,
            late: 0,
            calm: none,
            needed: CALM[0],
            soon: SOON[0],
            in_vain: none,
            rest: none,
        }
    }
}

impl Pace {
    /// Takes in how long a frame took, and says how much of each side to draw.
    fn next(&mut self, took: Duration) -> f32 {
        if self.rest > Duration::ZERO {
            self.rest = self.rest.saturating_sub(took);
            return STEPS[0];
        }
        self.since += 1;
        if self.since <= ON_THEIR_WAY {
            return STEPS[self.step];
        }
        let late = took > LATE;
        self.late = self.late << 1 | u8::from(late);
        self.calm = if late { Duration::ZERO } else { self.calm + took };
        self.ago += took;
        let seconds = took.as_secs_f32();
        let usual = self.usual.map_or(seconds, |usual| usual + (seconds - usual) * (seconds / USUALLY).min(1.0));
        self.usual = Some(usual);
        // One late frame is a hiccup, which fewer pixels wouldn't have helped.
        let down = if took > VERY_LATE && self.late & 0b11 == 0b11 { 2 } else { usize::from(self.late.count_ones() >= 4) };
        let last = STEPS.len() - 1;
        if down > 0 && self.step == last {
            self.in_vain += took;
            if self.in_vain > NO_USE {
                *self = Self { rest: GIVE_UP, ..default() };
            }
        } else if down > 0 {
            if self.grew && self.since < TOO_EARLY {
                self.needed = (self.needed * 2).min(CALM[1]);
                self.soon = (self.soon * 2).min(SOON[1]);
            }
            self.change((self.step + down).min(last));
        } else if self.calm > self.needed {
            self.in_vain = Duration::ZERO;
            if self.step == 0 {
                (self.needed, self.soon) = (CALM[0], SOON[0]);
            } else {
                self.change(self.step - 1);
            }
        } else if self.late == 0 && self.ago > self.soon {
            // In a long fight some frame is always late, so it would never be calm for long.
            let step = (0..self.step).find(|step| usual * self.costs(*step) < FITS);
            step.into_iter().for_each(|step| self.change(step));
        }
        STEPS[self.step]
    }

    /// About how many times as long as now a frame would take at another step.
    fn costs(&self, step: usize) -> f32 {
        1.0 + ((STEPS[step] / STEPS[self.step]).powi(2) - 1.0) * BY_PIXELS
    }

    fn change(&mut self, step: usize) {
        self.grew = step < self.step;
        (self.step, self.since, self.late, self.calm) = (step, 0, 0, Duration::ZERO);
        (self.ago, self.usual) = (Duration::ZERO, None);
    }
}

impl Resolution {
    /// How sharp the picture is asked to be, in words, one for each choice.
    pub const NAMES: [&str; MOST.len()] = [MOST[0].1, MOST[1].1, MOST[2].1, MOST[3].1];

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
        .add_systems(PreUpdate, (choose, fit, ease).chain().after(bevy::input::InputSystems));
}

pub fn build(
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
        in_one_go(true),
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

fn ease(time: Res<Time<Real>>, mut resolution: ResMut<Resolution>) {
    resolution.ease(time.delta_secs());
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

/// Keeps the picture the size it should be, as the window and the time that frames take change.
/// Growing and shrinking with the time only uses more or less of it: making a new one takes time too.
fn fit(
    window: Query<&Window, With<PrimaryWindow>>,
    offscreen: Option<Res<Offscreen>>,
    (options, loading, flight): (Res<Options>, Res<Loading>, Res<Flight>),
    picture: Res<Picture>,
    mut resolution: ResMut<Resolution>,
    mut images: ResMut<Assets<Image>>,
    camera: Single<(&mut Camera, &mut RenderTarget), With<ChaseCamera>>,
    mut backdrop: Single<&mut ImageNode, With<Backdrop>>,
    (mut pace, mut last): (Local<Pace>, Local<Option<Instant>>),
) {
    let now = Instant::now();
    let took = last.replace(now).map(|last| now - last);
    let (screen, scale) = match (window.single(), offscreen) {
        (Ok(window), _) => (window.physical_size(), window.scale_factor()),
        (_, Some(offscreen)) => (offscreen.size, 1.0),
        _ => return,
    };
    // A window that is put away has no size.
    if screen.min_element() == 0 {
        return;
    }
    let (most, name) = MOST[resolution.chosen];
    let whole = (screen.as_vec2() * share(screen, most)).round().as_uvec2().max(UVec2::ONE);
    // Scripted runs are for comparing, a tour is for looking at, and whoever wants every pixel gets it at any speed.
    let keep_up = most.is_finite()
        && loading.ready
        && !flight.is_up()
        && (options.keep_up || !(options.scripted() || options.tour.is_some()));
    let part = match (keep_up, took) {
        (true, Some(took)) => pace.next(took),
        _ => {
            *pace = Pace::default();
            1.0
        }
    };
    // Behind the flight there it is only drawn for everything to be prepared.
    let part = if flight.covers() { TINY } else { part };
    let size = (whole.as_vec2() * part * resolution.less.unwrap_or(1.0)).round().as_uvec2().max(UVec2::ONE);
    if whole != resolution.whole {
        if resolution.whole != UVec2::ZERO {
            info!("the 3D picture is {} by {} ({name})", whole.x, whole.y);
        }
        if let Some(mut image) = images.get_mut(&picture.0) {
            image.resize(Extent3d { width: whole.x, height: whole.y, ..default() });
        }
    } else if size == resolution.size {
        return;
    } else if options.keep_up {
        info!("the 3D picture is drawn {} by {}", size.x, size.y);
    }
    (resolution.whole, resolution.size) = (whole, size);
    let (mut camera, mut target) = camera.into_inner();
    camera.viewport = Some(Viewport { physical_size: size, ..default() });
    // What lies outside is left over from larger pictures, and must not bleed in at the edge.
    backdrop.rect = Some(Rect { min: Vec2::ZERO, max: size.as_vec2() - 0.5 });
    // With its scale changed along, places on the picture are still places on the screen.
    let scale_factor = scale * size.x as f32 / screen.x as f32;
    *target = RenderTarget::Image(ImageRenderTarget { handle: picture.0.clone(), scale_factor });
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

    #[test]
    fn what_is_only_for_show_goes_while_frames_run_late_and_comes_back() {
        let whole = UVec2::new(1920, 1080);
        let mut resolution = Resolution { size: whole, whole, ..default() };
        resolution.ease(0.1);
        assert_eq!(resolution.spare(), 1.0);
        resolution.size = whole / 2;
        resolution.ease(0.2);
        assert!((0.4..0.6).contains(&resolution.spare()));
        resolution.ease(0.5);
        assert_eq!(resolution.spare(), 0.0);
        resolution.size = whole;
        resolution.ease(1.0);
        assert!((0.2..0.4).contains(&resolution.spare()));
        (resolution.size, resolution.less) = (whole / 2, Some(0.5));
        resolution.ease(5.0);
        assert_eq!(resolution.spare(), 1.0);
    }

    /// Frames of a card that needs `whole` milliseconds for the whole picture, a tenth of it for
    /// other things than pixels, until `time` has passed. Gives the last step.
    fn play(pace: &mut Pace, whole: f32, time: Duration) -> usize {
        let mut played = Duration::ZERO;
        while played < time {
            let took = Duration::from_secs_f32(whole * (0.1 + 0.9 * STEPS[pace.step].powi(2)) / 1000.0);
            pace.next(took);
            played += took;
        }
        pace.step
    }

    #[test]
    fn a_blast_shrinks_the_picture_and_it_grows_back() {
        let mut pace = Pace::default();
        assert_eq!(play(&mut pace, 15.0, Duration::from_secs(5)), 0);
        // It keeps up again within a fifth of a second.
        let step = play(&mut pace, 30.0, Duration::from_millis(400));
        assert!(step > 0 && 30.0 * (0.1 + 0.9 * STEPS[step].powi(2)) < 18.5, "step {step}");
        assert_eq!(play(&mut pace, 15.0, Duration::from_secs(8)), 0);
    }

    /// As logged on a MacBook: about 12 ms, but every half a second one frame is late.
    #[test]
    fn a_late_frame_now_and_then_does_not_keep_the_picture_small() {
        let mut pace = Pace::default();
        assert!(play(&mut pace, 30.0, Duration::from_millis(400)) > 0);
        for _ in 0..10 {
            play(&mut pace, 12.0, Duration::from_millis(500));
            pace.next(Duration::from_micros(20_800));
        }
        assert_eq!(pace.step, 0);
        // One that wouldn't keep up with more pixels isn't given any.
        let mut pace = Pace::default();
        play(&mut pace, 24.0, Duration::from_secs(1));
        let step = pace.step;
        for _ in 0..10 {
            play(&mut pace, 24.0, Duration::from_millis(500));
            pace.next(Duration::from_micros(20_800));
            assert!(pace.step >= step.min(1), "step {}", pace.step);
        }
    }

    #[test]
    fn a_slow_card_settles_instead_of_going_back_and_forth() {
        let mut pace = Pace::default();
        play(&mut pace, 22.0, Duration::from_secs(60));
        let mut changes = 0;
        for _ in 0..600 {
            let before = pace.step;
            play(&mut pace, 22.0, Duration::from_millis(100));
            changes += usize::from(pace.step != before);
        }
        assert!(changes <= 12, "{changes} changes in a minute");
    }

    #[test]
    fn a_single_hiccup_changes_nothing_and_pixels_are_kept_if_they_are_not_what_is_slow() {
        let mut pace = Pace::default();
        play(&mut pace, 15.0, Duration::from_secs(1));
        pace.next(Duration::from_millis(90));
        assert_eq!(play(&mut pace, 15.0, Duration::from_secs(1)), 0);
        // Always 33 ms, however few pixels there are.
        for _ in 0..200 {
            pace.next(Duration::from_millis(33));
        }
        assert_eq!((pace.step, pace.rest > Duration::ZERO), (0, true));
    }
}
