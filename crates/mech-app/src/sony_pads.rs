//! PlayStation controllers on a Mac, read through Apple's own framework.
//!
//! The library that Bevy reads gamepads with takes a controller's reports as the controller describes them. By Bluetooth a
//! PlayStation 5 controller describes everything it sends as one lump that only Sony has the key to, so nothing on it does
//! anything. Apple's framework knows these controllers, by cable and by Bluetooth. It gives Bevy a gamepad like any other
//! here, and what the library makes of the same controller is left out.

use crate::pads::SONY;
use bevy::input::InputSystems;
use bevy::input::gamepad::{
    GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use bevy::prelude::*;

const BUTTONS: [GamepadButton; 16] = [
    GamepadButton::South,
    GamepadButton::East,
    GamepadButton::West,
    GamepadButton::North,
    GamepadButton::LeftTrigger,
    GamepadButton::RightTrigger,
    GamepadButton::LeftTrigger2,
    GamepadButton::RightTrigger2,
    GamepadButton::LeftThumb,
    GamepadButton::RightThumb,
    GamepadButton::DPadUp,
    GamepadButton::DPadDown,
    GamepadButton::DPadLeft,
    GamepadButton::DPadRight,
    GamepadButton::Start,
    GamepadButton::Select,
];
const AXES: [GamepadAxis; 4] =
    [GamepadAxis::LeftStickX, GamepadAxis::LeftStickY, GamepadAxis::RightStickX, GamepadAxis::RightStickY];

/// How far everything on a controller is pressed or pushed, in the order of [`BUTTONS`] and [`AXES`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct State {
    buttons: [f32; BUTTONS.len()],
    axes: [f32; AXES.len()],
}

/// A controller that is connected.
struct Found {
    /// Its own for as long as it stays.
    id: usize,
    name: String,
    state: State,
}

/// All that are connected in this frame.
#[derive(Resource, Default)]
struct Around(Vec<Found>);

/// The gamepads that Bevy knows from here. One whose controller has gone waits for the next.
#[derive(Resource, Default)]
struct Known(Vec<(Entity, Option<usize>, State)>);

#[cfg(target_os = "macos")]
pub fn plugin(app: &mut App) {
    app.add_plugins(gamepads).add_systems(PreUpdate, mac::look.before(tell)).add_systems(Update, mac::keep_awake);
}

/// All of it but where [`Around`] comes from.
pub fn gamepads(app: &mut App) {
    app.init_resource::<Around>().init_resource::<Known>();
    app.add_systems(PreUpdate, (tell.before(InputSystems), leave_out_twins.after(InputSystems)));
}

/// Says what is new since the last frame, in the words of the library that Bevy reads gamepads with.
fn tell(
    mut commands: Commands,
    around: Res<Around>,
    mut known: ResMut<Known>,
    mut news: MessageWriter<RawGamepadEvent>,
    mut comings: MessageWriter<GamepadConnectionEvent>,
) {
    let mut connect = |gamepad: Entity, connection: GamepadConnection| {
        let event = GamepadConnectionEvent::new(gamepad, connection);
        news.write(event.clone().into());
        comings.write(event);
    };
    for (gamepad, id, state) in &mut known.0 {
        if id.is_some_and(|id| around.0.iter().all(|found| found.id != id)) {
            (*id, *state) = (None, State::default());
            connect(*gamepad, GamepadConnection::Disconnected);
        }
    }
    for found in &around.0 {
        if known.0.iter().any(|(_, id, _)| *id == Some(found.id)) {
            continue;
        }
        let free = known.0.iter().position(|(_, id, _)| id.is_none()).unwrap_or_else(|| {
            known.0.push((commands.spawn_empty().id(), None, State::default()));
            known.0.len() - 1
        });
        known.0[free].1 = Some(found.id);
        let connection = GamepadConnection::Connected { name: found.name.clone(), vendor_id: Some(SONY), product_id: None };
        connect(known.0[free].0, connection);
    }
    for (gamepad, id, before) in &mut known.0 {
        let Some(found) = around.0.iter().find(|found| Some(found.id) == *id) else { continue };
        for ((button, now), before) in BUTTONS.into_iter().zip(found.state.buttons).zip(before.buttons) {
            if now != before {
                news.write(RawGamepadButtonChangedEvent::new(*gamepad, button, now).into());
            }
        }
        for ((axis, now), before) in AXES.into_iter().zip(found.state.axes).zip(before.axes) {
            if now != before {
                news.write(RawGamepadAxisChangedEvent::new(*gamepad, axis, now).into());
            }
        }
        *before = found.state;
    }
}

/// By cable the library finds the same controller, and every button would count twice.
fn leave_out_twins(mut commands: Commands, known: Res<Known>, pads: Query<(Entity, &Gamepad)>) {
    if known.0.iter().all(|(_, id, _)| id.is_none()) {
        return;
    }
    for (twin, pad) in &pads {
        if pad.vendor_id() == Some(SONY) && known.0.iter().all(|(gamepad, ..)| *gamepad != twin) {
            commands.entity(twin).remove::<Gamepad>();
        }
    }
}

/// One controller with these held and its sticks like that, for the tests of what is played with one. None is around without.
#[cfg(test)]
pub fn hold(app: &mut App, held: Option<(&[GamepadButton], [f32; AXES.len()])>) {
    let state = |(held, axes): (&[GamepadButton], _)| State {
        buttons: BUTTONS.map(|button| f32::from(u8::from(held.contains(&button)))),
        axes,
    };
    let found = |held| Found { id: 1, name: "DualSense".into(), state: state(held) };
    app.world_mut().resource_mut::<Around>().0 = held.map(found).into_iter().collect();
}

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use crate::controls::Controls;
    use bevy::ecs::system::NonSendMarker;
    use bevy::window::PrimaryWindow;
    use objc2::rc::Retained;
    use objc2::runtime::{NSObjectProtocol, ProtocolObject};
    use objc2_foundation::{NSActivityOptions, NSProcessInfo, ns_string};
    use objc2_game_controller::{GCController, GCControllerButtonInput, GCDevice, GCExtendedGamepad, GCSystemGestureState};
    use std::cell::RefCell;

    /// Reads every PlayStation controller there is. Others are left to the library, which does well with them.
    pub fn look(
        _main_thread: NonSendMarker,
        window: Option<Single<&Window, With<PrimaryWindow>>>,
        mut around: ResMut<Around>,
        mut begun: Local<bool>,
    ) {
        // Nobody holds a controller in a run without a window.
        let Some(window) = window else { return };
        // SAFETY: all of this is on the main thread, where the framework changes what it hands out.
        unsafe {
            if !std::mem::replace(&mut *begun, true) {
                // Or a button that is let go of while another window is in front stays down.
                GCController::setShouldMonitorBackgroundEvents(true);
            }
            around.0.clear();
            for controller in &GCController::controllers() {
                let kind = controller.productCategory().to_string();
                let Some(gamepad) = controller.extendedGamepad().filter(|_| kind.starts_with("Dual")) else { continue };
                // The Mac would keep a long or a double press of these to itself, to take pictures of the screen.
                for button in [Some(gamepad.buttonMenu()), gamepad.buttonOptions()].into_iter().flatten() {
                    if button.preferredSystemGestureState() != GCSystemGestureState::Disabled {
                        button.setPreferredSystemGestureState(GCSystemGestureState::Disabled);
                    }
                }
                let state = if window.focused { state(&gamepad) } else { State::default() };
                around.0.push(Found { id: Retained::as_ptr(&controller) as usize, name: kind, state });
            }
        }
    }

    /// # Safety
    /// Only on the main thread.
    unsafe fn state(gamepad: &GCExtendedGamepad) -> State {
        let value = |button: Retained<GCControllerButtonInput>| unsafe { button.value() };
        let maybe = |button: Option<Retained<GCControllerButtonInput>>| button.map_or(0.0, value);
        unsafe {
            let (cross, left, right) = (gamepad.dpad(), gamepad.leftThumbstick(), gamepad.rightThumbstick());
            State {
                buttons: [
                    value(gamepad.buttonA()),
                    value(gamepad.buttonB()),
                    value(gamepad.buttonX()),
                    value(gamepad.buttonY()),
                    value(gamepad.leftShoulder()),
                    value(gamepad.rightShoulder()),
                    value(gamepad.leftTrigger()),
                    value(gamepad.rightTrigger()),
                    maybe(gamepad.leftThumbstickButton()),
                    maybe(gamepad.rightThumbstickButton()),
                    value(cross.up()),
                    value(cross.down()),
                    value(cross.left()),
                    value(cross.right()),
                    value(gamepad.buttonMenu()),
                    maybe(gamepad.buttonOptions()),
                ],
                axes: [left.xAxis().value(), left.yAxis().value(), right.xAxis().value(), right.yAxis().value()],
            }
        }
    }

    thread_local! {
        /// Lets the screen go dark again once it is given back.
        static AWAKE: RefCell<Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>> = const { RefCell::new(None) };
    }

    /// A Mac turns its screen off when nobody touches the keys or the mouse for a while, whatever is done with a controller.
    pub fn keep_awake(_main_thread: NonSendMarker, controls: Res<Controls>) {
        let wanted = controls.playing && controls.on_pad();
        AWAKE.with_borrow_mut(|awake| {
            if wanted == awake.is_some() {
                return;
            }
            let info = NSProcessInfo::processInfo();
            match awake.take() {
                // SAFETY: it is what the same call below gave.
                Some(before) => unsafe { info.endActivity(&before) },
                None => {
                    let how = NSActivityOptions::IdleDisplaySleepDisabled;
                    *awake = Some(info.beginActivityWithOptions_reason(how, ns_string!("Played with a controller")));
                }
            }
        });
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Apple gives out a controller that nobody holds, whose buttons a program presses.
        #[test]
        fn every_button_and_stick_arrives_as_what_it_is() {
            // SAFETY: nobody else knows of this controller.
            unsafe {
                let controller = GCController::controllerWithExtendedGamepad();
                let gamepad = controller.extendedGamepad().expect("it was asked for with one");
                assert_eq!(state(&gamepad), State::default());
                let cross = gamepad.dpad();
                let all = [
                    Some(gamepad.buttonA()),
                    Some(gamepad.buttonB()),
                    Some(gamepad.buttonX()),
                    Some(gamepad.buttonY()),
                    Some(gamepad.leftShoulder()),
                    Some(gamepad.rightShoulder()),
                    Some(gamepad.leftTrigger()),
                    Some(gamepad.rightTrigger()),
                    gamepad.leftThumbstickButton(),
                    gamepad.rightThumbstickButton(),
                    None,
                    None,
                    None,
                    None,
                    Some(gamepad.buttonMenu()),
                    gamepad.buttonOptions(),
                ];
                for (at, button) in all.into_iter().enumerate() {
                    let Some(button) = button else { continue };
                    button.setValue(1.0);
                    let now = state(&gamepad).buttons;
                    assert!(now.iter().enumerate().all(|(other, value)| (other == at) == (*value > 0.5)), "{at}: {now:?}");
                    button.setValue(0.0);
                }
                // Of the cross only the whole of it can be pressed from here.
                for (at, [x, y]) in [[0.0, 1.0], [0.0, -1.0], [-1.0, 0.0], [1.0, 0.0]].into_iter().enumerate() {
                    cross.setValueForXAxis_yAxis(x, y);
                    let now = state(&gamepad).buttons;
                    let only = |(other, value): (usize, &f32)| (other == at + 10) == (*value > 0.5);
                    assert!(now.iter().enumerate().all(only), "{at}: {now:?}");
                }
                cross.setValueForXAxis_yAxis(0.0, 0.0);
                gamepad.leftThumbstick().setValueForXAxis_yAxis(0.5, 1.0);
                gamepad.rightThumbstick().setValueForXAxis_yAxis(-1.0, -0.5);
                assert_eq!(state(&gamepad).axes, [0.5, 1.0, -1.0, -0.5]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::InputPlugin;

    /// The gamepads that Bevy knows after a frame with these controllers around.
    fn after(app: &mut App, around: &[(usize, State)]) -> Vec<Entity> {
        let found = |&(id, state): &(usize, State)| Found { id, name: "DualSense".into(), state };
        app.world_mut().resource_mut::<Around>().0 = around.iter().map(found).collect();
        app.update();
        app.world_mut().query_filtered::<Entity, With<Gamepad>>().iter(app.world()).collect()
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((InputPlugin, gamepads));
        app
    }

    #[test]
    fn a_controller_is_a_gamepad_until_it_goes_and_again_when_it_is_back() {
        let mut app = app();
        assert!(after(&mut app, &[]).is_empty());
        let mut state = State { axes: [0.0, 1.0, -0.5, 0.0], ..default() };
        state.buttons[BUTTONS.iter().position(|button| *button == GamepadButton::RightTrigger2).unwrap()] = 1.0;
        let first = after(&mut app, &[(7, state)]);
        assert_eq!(first.len(), 1);
        let gamepad = first[0];
        assert!(
            app.world().get::<Gamepad>(gamepad).unwrap().just_pressed(GamepadButton::RightTrigger2)
                && app.world().get::<Gamepad>(gamepad).unwrap().vendor_id() == Some(SONY)
        );
        assert!(
            app.world().get::<Gamepad>(gamepad).unwrap().left_stick().y > 0.9
                && app.world().get::<Gamepad>(gamepad).unwrap().right_stick().x < -0.3
        );
        after(&mut app, &[(7, state)]);
        assert!(
            app.world().get::<Gamepad>(gamepad).unwrap().pressed(GamepadButton::RightTrigger2)
                && !app.world().get::<Gamepad>(gamepad).unwrap().just_pressed(GamepadButton::RightTrigger2)
        );
        after(&mut app, &[(7, State::default())]);
        assert!(
            app.world().get::<Gamepad>(gamepad).unwrap().just_released(GamepadButton::RightTrigger2)
                && app.world().get::<Gamepad>(gamepad).unwrap().left_stick() == Vec2::ZERO
        );
        after(&mut app, &[(7, state)]);
        assert!(after(&mut app, &[]).is_empty(), "it was pulled out");
        // With another number, as a new connection has, and nothing left over from before.
        assert_eq!(after(&mut app, &[(9, State::default())]), first);
        assert!(
            !app.world().get::<Gamepad>(gamepad).unwrap().pressed(GamepadButton::RightTrigger2)
                && app.world().get::<Gamepad>(gamepad).unwrap().left_stick() == Vec2::ZERO
        );
        assert_eq!(after(&mut app, &[(9, State::default()), (7, state)]).len(), 2);
    }

    #[test]
    fn what_the_library_makes_of_the_same_controller_is_left_out() {
        let mut app = app();
        let mut connect = |vendor| {
            let gamepad = app.world_mut().spawn_empty().id();
            let connection = GamepadConnection::Connected { name: "a".into(), vendor_id: Some(vendor), product_id: None };
            app.world_mut().write_message(GamepadConnectionEvent::new(gamepad, connection));
            gamepad
        };
        let (twin, other) = (connect(SONY), connect(0x045e));
        assert_eq!(after(&mut app, &[]).len(), 2, "without Apple's framework there is nothing else to go by");
        let seen = after(&mut app, &[(7, State::default())]);
        assert!(seen.len() == 2 && seen.contains(&other) && !seen.contains(&twin));
    }
}
