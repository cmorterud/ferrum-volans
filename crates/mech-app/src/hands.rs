//! What somebody's hands are doing, the same way for everything that is worked with lists: keys,
//! mouse and gamepad.

use crate::bindings::{Act, Bindings};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

/// How far a stick has to go to count as an arrow.
const STICK_ARROW: f32 = 0.6;
/// Seconds an arrow is held before it repeats, and then between repeats.
const REPEAT_AFTER: f32 = 0.35;
const REPEAT_EVERY: f32 = 0.09;

/// Everything that can be pressed, held or pushed.
#[derive(SystemParam)]
pub struct Hands<'w, 's> {
    pub keys: Res<'w, ButtonInput<KeyCode>>,
    pub mouse: Res<'w, ButtonInput<MouseButton>>,
    pub pads: Query<'w, 's, &'static Gamepad>,
}

/// One way through a list: its keys and buttons for less and for more, and its axis of the left stick.
struct Way {
    less: ([KeyCode; 2], GamepadButton),
    more: ([KeyCode; 2], GamepadButton),
    stick: fn(Vec2) -> f32,
}

const DOWN: Way = Way {
    less: ([KeyCode::ArrowUp, KeyCode::KeyW], GamepadButton::DPadUp),
    more: ([KeyCode::ArrowDown, KeyCode::KeyS], GamepadButton::DPadDown),
    stick: |stick| -stick.y,
};
const ACROSS: Way = Way {
    less: ([KeyCode::ArrowLeft, KeyCode::KeyA], GamepadButton::DPadLeft),
    more: ([KeyCode::ArrowRight, KeyCode::KeyD], GamepadButton::DPadRight),
    stick: |stick| stick.x,
};

impl Hands<'_, '_> {
    pub fn tapped(&self, keys: &[KeyCode], buttons: &[GamepadButton]) -> bool {
        self.keys.any_just_pressed(keys.iter().copied())
            || self.pads.iter().any(|pad| pad.any_just_pressed(buttons.iter().copied()))
    }

    /// Whether anything at all was pressed.
    pub fn any(&self) -> bool {
        self.keys.get_just_pressed().len() > 0
            || self.mouse.get_just_pressed().len() > 0
            || self.pads.iter().any(|pad| pad.get_just_pressed().next().is_some())
    }

    /// Whether a key was pressed that does this in a fight.
    pub fn does(&self, bindings: &Bindings, act: Act) -> bool {
        bindings.tapped(act, &self.keys, &self.mouse)
    }

    /// Steps down a list in this frame: 1, -1 for up, or 0.
    pub fn down(&self, held: &mut Held, seconds: f32) -> i32 {
        self.steps(&DOWN, held, seconds)
    }

    /// Steps to the right in this frame: 1, -1 for left, or 0.
    pub fn across(&self, held: &mut Held, seconds: f32) -> i32 {
        self.steps(&ACROSS, held, seconds)
    }

    fn steps(&self, way: &Way, held: &mut Held, seconds: f32) -> i32 {
        let is_held =
            |(keys, button): ([KeyCode; 2], _)| self.keys.any_pressed(keys) || self.pads.iter().any(|pad| pad.pressed(button));
        let sticks = self.pads.iter().map(|pad| (way.stick)(pad.left_stick()));
        let stick = sticks.fold(0.0, |most: f32, push| if push.abs() > most.abs() { push } else { most });
        let now = i32::from(is_held(way.more) || stick > STICK_ARROW) - i32::from(is_held(way.less) || stick < -STICK_ARROW);
        // A quick tap can be down and up again within one frame, so a tap counts as well as a hold.
        let tap = |(keys, button): ([KeyCode; 2], _)| i32::from(self.tapped(&keys, &[button]));
        held.step(tap(way.more) - tap(way.less), now, seconds)
    }
}

/// How long an arrow has been held, and which.
#[derive(Clone, Copy, Debug, Default)]
pub struct Held {
    way: i32,
    seconds: f32,
}

impl Held {
    pub fn step(&mut self, tapped: i32, now: i32, seconds: f32) -> i32 {
        let was = std::mem::replace(&mut self.way, now);
        if tapped != 0 || now != was {
            self.seconds = 0.0;
            return if tapped != 0 { tapped } else { now };
        }
        if now == 0 {
            return 0;
        }
        self.seconds += seconds;
        if self.seconds <= REPEAT_AFTER {
            return 0;
        }
        self.seconds -= REPEAT_EVERY;
        now
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_arrow_steps_once_and_repeats_after_a_while() {
        const FRAME: f32 = 1.0 / 60.0;
        let mut held = Held::default();
        assert_eq!(held.step(1, 1, FRAME), 1);
        let steps = |held: &mut Held, frames: u32| (0..frames).map(|_| held.step(0, 1, FRAME)).sum::<i32>();
        assert_eq!(steps(&mut held, 20), 0);
        assert!((9..=12).contains(&steps(&mut held, 60)));
        assert_eq!(held.step(0, 0, FRAME), 0);
        // Down and up again within a frame.
        assert_eq!((held.step(-1, 0, FRAME), held.step(0, 0, FRAME)), (-1, 0));
    }
}
