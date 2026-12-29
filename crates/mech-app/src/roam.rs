//! The free camera: in free roam the player can leave the mech standing and fly about to look at the
//! place, through walls too.

use crate::Draw;
use crate::bindings::{Act, Bindings, Key};
use crate::camera::ChaseCamera;
use crate::controls::Controls;
use crate::hands::Hands;
use crate::hud::small;
use crate::interface::{Bare, Cover};
use crate::menu;
use crate::pads::Names;
use crate::panel;
use crate::scene::Sky;
use crate::sim::Sim;
use crate::view_tuning::ViewTuning;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;

fn words(names: Names) -> String {
    if let Names::Pad(make) = names {
        use GamepadButton::*;
        let [up, down, faster, slower, speeds, back, hide] =
            [RightTrigger2, LeftTrigger2, RightTrigger, DPadLeft, DPadRight, DPadUp, DPadDown].map(|button| make.sign(button));
        return format!(
            "FREE CAMERA     move: left stick     up and down: {up} and {down}     faster: {faster}     \
             speed: {slower} {speeds}     back to the mech: {back}     hide this: {hide}"
        );
    }
    let [up, down, faster] = [Act::Jump, Act::Hover, Act::Dash].map(|act| names.key(act));
    let [back, hide] = [Act::FreeCamera, Act::Hide].map(|act| names.key(act));
    format!(
        "FREE CAMERA     move: {}     up and down: {up} and {down}     faster: {faster}     \
         speed: wheel     back to the mech: {back}     hide this: {hide}",
        names.moves()
    )
}

/// Metres per second to begin with, and the least and most the wheel makes of it.
const SPEED: f32 = 70.0;
const SPEEDS: [f32; 2] = [6.0, 400.0];
/// How much faster it goes in a hurry.
const HURRY: f32 = 4.0;
/// How quickly it gets up to speed and stops, per second.
const EASE: f32 = 7.0;
/// Straight up and down, short of flipping over.
const STEEPEST: f32 = 1.54;
/// Nothing is higher than this, and nothing is under the ground.
const HEIGHTS: [f32; 2] = [1.5, 900.0];

#[derive(Resource)]
struct Flight {
    at: Vec3,
    velocity: Vec3,
    yaw: f32,
    pitch: f32,
    speed: f32,
}

#[derive(Component)]
struct Hint;

#[derive(Component)]
struct HintText;

pub fn plugin(app: &mut App) {
    app.insert_resource(Flight { at: Vec3::ZERO, velocity: Vec3::ZERO, yaw: 0.0, pitch: 0.0, speed: SPEED })
        .add_systems(Startup, build)
        .add_systems(Update, leave.before(Draw::Mech).run_if(not(panel::open)))
        .add_systems(Update, fly.in_set(Draw::Camera).run_if(not(menu::on_stage).and_then(flying)))
        .add_systems(Update, hint.in_set(Draw::Hud));
}

/// A run condition.
pub fn flying(controls: Res<Controls>) -> bool {
    controls.away
}

fn build(mut commands: Commands) {
    let row = Node {
        position_type: PositionType::Absolute,
        bottom: px(18),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let words = (HintText, Text::default(), small(13.0), TextColor(Color::srgba(0.9, 0.93, 0.96, 0.95)));
    let plate =
        (Node { padding: UiRect::axes(px(16), px(7)), ..default() }, BackgroundColor(Color::srgba(0.02, 0.025, 0.035, 0.78)));
    commands.spawn((Hint, Cover, row, Visibility::Hidden, children![(plate, children![words])]));
}

/// Leaves the mech, or goes back to it.
fn leave(
    hands: Hands,
    bindings: Res<Bindings>,
    sim: Res<Sim>,
    mut controls: ResMut<Controls>,
    mut flight: ResMut<Flight>,
    camera: Single<&Transform, With<ChaseCamera>>,
) {
    let asked = hands.does(&bindings, Act::FreeCamera) || hands.tapped(&[], &[GamepadButton::DPadUp]);
    if !controls.playing || !sim.alone() || !asked {
        return;
    }
    controls.away = !controls.away;
    if controls.away {
        let (yaw, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);
        *flight = Flight { at: camera.translation, velocity: Vec3::ZERO, yaw, pitch, speed: flight.speed };
    }
}

fn fly(
    time: Res<Time<Real>>,
    hands: Hands,
    wheel: Res<AccumulatedMouseScroll>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    view: Res<ViewTuning>,
    sim: Res<Sim>,
    mut flight: ResMut<Flight>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let seconds = time.delta_secs().min(0.1);
    let flight = &mut *flight;
    let (stick, look) = controls.fly;
    flight.yaw += look.x;
    flight.pitch = (flight.pitch + look.y).clamp(-STEEPEST, STEEPEST);
    let rotation = Quat::from_euler(EulerRot::YXZ, flight.yaw, flight.pitch, 0.0);

    let mut wanted = Vec3::ZERO;
    if controls.playing {
        let held = |act| bindings.pressed(act, &hands.keys, &hands.mouse);
        let ctrl = KeyCode::ControlLeft;
        let down = held(Act::Hover) || (bindings.act(Key::Board(ctrl)).is_none() && hands.keys.pressed(ctrl));
        let up = held(Act::Jump) || held(Act::Afterburner);
        let pull = |button| hands.pads.iter().filter_map(|pad| pad.get(button)).fold(0.0, f32::max);
        let up =
            f32::from(i8::from(up) - i8::from(down)) + pull(GamepadButton::RightTrigger2) - pull(GamepadButton::LeftTrigger2);
        let hurry = held(Act::Dash) || hands.pads.iter().any(|pad| pad.pressed(GamepadButton::RightTrigger));
        let side = |button| i32::from(hands.tapped(&[], &[button]));
        let faster =
            wheel.delta.y.clamp(-3.0, 3.0) + 2.0 * (side(GamepadButton::DPadRight) - side(GamepadButton::DPadLeft)) as f32;
        flight.speed = (flight.speed * 1.15_f32.powf(faster)).clamp(SPEEDS[0], SPEEDS[1]);
        let way = rotation * Vec3::new(stick.x, 0.0, -stick.y) + Vec3::Y * up.clamp(-1.0, 1.0);
        wanted = way.clamp_length_max(1.0) * flight.speed * if hurry { HURRY } else { 1.0 };
    }
    flight.velocity += (wanted - flight.velocity) * (1.0 - (-EASE * seconds).exp());
    let half = sim.world.arena.half.to_num::<f32>() * 1.5;
    flight.at =
        (flight.at + flight.velocity * seconds).clamp(Vec3::new(-half, HEIGHTS[0], -half), Vec3::new(half, HEIGHTS[1], half));

    let (mut place, mut projection) = camera.into_inner();
    *place = Transform { translation: flight.at, rotation, ..default() };
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = view.fov.to_radians();
    }
    sky.translation = flight.at;
}

fn hint(
    controls: Res<Controls>,
    bare: Res<Bare>,
    bindings: Res<Bindings>,
    mut hint: Single<&mut Visibility, With<Hint>>,
    mut text: Single<&mut Text, With<HintText>>,
) {
    let show = controls.away && controls.playing && !bare.0;
    if show {
        text.set_if_neq(Text(words(controls.names(&bindings))));
    }
    hint.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
}
