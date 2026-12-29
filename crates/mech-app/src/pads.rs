//! What the buttons of a gamepad do and what they are called. Everything on the screen that names a key or a button
//! asks [`Names`] for it, and gets it as the player has it in hand: a key, or a button as it is printed on that gamepad.

use crate::bindings::{Act, Bindings};
use bevy::prelude::*;

/// Sony's number, which its controllers give for whoever made them.
pub const SONY: u16 = 0x054c;

/// Whose signs are on the buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Make {
    /// Also for whatever says nothing about itself, as most others have the same letters.
    #[default]
    Xbox,
    PlayStation,
}

/// Which button does what in a fight. Weapons and moves that are held while the player aims are on the four at the back,
/// where they leave both thumbs on the sticks. A reprisal takes both sticks at once.
pub const BUTTONS: &[(GamepadButton, Act)] = &[
    (GamepadButton::RightTrigger2, Act::RightHand),
    (GamepadButton::LeftTrigger, Act::LeftHand),
    (GamepadButton::West, Act::Shoulders),
    (GamepadButton::North, Act::Blade),
    (GamepadButton::LeftTrigger2, Act::Dash),
    (GamepadButton::RightTrigger, Act::Afterburner),
    (GamepadButton::South, Act::Jump),
    (GamepadButton::East, Act::Hover),
    (GamepadButton::DPadRight, Act::Target),
    (GamepadButton::DPadUp, Act::Core),
    (GamepadButton::DPadLeft, Act::Chest),
];
/// Over the core in free roam, where there is nobody to spend one on.
pub const FREE_CAMERA: GamepadButton = GamepadButton::DPadUp;
/// Each of these counts when it comes up again, as both together mean something else.
pub const STICKS: [(GamepadButton, Act); 2] = [(GamepadButton::LeftThumb, Act::Boost), (GamepadButton::RightThumb, Act::Follow)];

impl Make {
    pub fn of(pad: &Gamepad) -> Self {
        if pad.vendor_id() == Some(SONY) { Self::PlayStation } else { Self::Xbox }
    }

    /// What is printed on a button. The signs that no letter has are drawn by `PadSigns.ttf`.
    pub const fn sign(self, button: GamepadButton) -> &'static str {
        use GamepadButton::*;
        match (button, self) {
            (South, Self::PlayStation) => "\u{2715}",
            (East, Self::PlayStation) => "\u{25cb}",
            (West, Self::PlayStation) => "\u{25a1}",
            (North, Self::PlayStation) => "\u{25b3}",
            (LeftTrigger, Self::PlayStation) => "L1",
            (RightTrigger, Self::PlayStation) => "R1",
            (LeftTrigger2, Self::PlayStation) => "L2",
            (RightTrigger2, Self::PlayStation) => "R2",
            (Select, Self::PlayStation) => "CREATE",
            (Start, Self::PlayStation) => "OPTIONS",
            (South, Self::Xbox) => "A",
            (East, Self::Xbox) => "B",
            (West, Self::Xbox) => "X",
            (North, Self::Xbox) => "Y",
            (LeftTrigger, Self::Xbox) => "LB",
            (RightTrigger, Self::Xbox) => "RB",
            (LeftTrigger2, Self::Xbox) => "LT",
            (RightTrigger2, Self::Xbox) => "RT",
            (Select, Self::Xbox) => "VIEW",
            (Start, Self::Xbox) => "MENU",
            (LeftThumb, _) => "L3",
            (RightThumb, _) => "R3",
            (DPadUp, _) => "\u{e000}",
            (DPadDown, _) => "\u{e001}",
            (DPadLeft, _) => "\u{e002}",
            (DPadRight, _) => "\u{e003}",
            _ => "?",
        }
    }
}

/// What the player has in hand, for whatever names a key.
#[derive(Clone, Copy, Debug)]
pub enum Names<'a> {
    Keys(&'a Bindings),
    Pad(Make),
}

impl Names<'_> {
    pub fn on_pad(self) -> bool {
        matches!(self, Self::Pad(_))
    }

    /// What does this in a fight, if anything does.
    pub fn label(self, act: Act) -> Option<&'static str> {
        match self {
            Self::Keys(bindings) => bindings.label(act),
            Self::Pad(_) if act == Act::Reprisal => Some("L3 + R3"),
            Self::Pad(make) => {
                let mut all = BUTTONS.iter().chain(&STICKS);
                all.find(|(_, does)| *does == act).map(|(button, _)| make.sign(*button))
            }
        }
    }

    /// The same, for where something has to stand.
    pub fn key(self, act: Act) -> &'static str {
        self.label(act).unwrap_or("NO KEY")
    }

    /// Every key for it, or the one button.
    pub fn all(self, act: Act) -> String {
        match self {
            Self::Keys(bindings) => bindings.labels(act),
            Self::Pad(_) => self.key(act).into(),
        }
    }

    /// `key`, or the button that does the same outside of a fight.
    pub fn or(self, key: &'static str, button: GamepadButton) -> &'static str {
        match self {
            Self::Keys(_) => key,
            Self::Pad(make) => make.sign(button),
        }
    }

    /// What moves the mech.
    pub fn moves(self) -> String {
        match self {
            Self::Keys(bindings) => bindings.moves(),
            Self::Pad(_) => "LEFT STICK".into(),
        }
    }

    /// Stops the fight, with the menu over it.
    pub fn pauses(self) -> &'static str {
        self.or("Esc", GamepadButton::Start)
    }
}

/// The page that shows a gamepad's buttons: which, and what each does, in groups of what belongs together.
pub fn layout(make: Make) -> [Vec<(&'static str, &'static str)>; 4] {
    use GamepadButton::*;
    let of = |button, does| (make.sign(button), does);
    [
        vec![
            of(RightTrigger2, "Right hand's weapon. Blade: lunge"),
            of(LeftTrigger, "Left hand's weapon. Blade: sweep or parry"),
            of(West, "Shoulder weapon"),
            of(North, "Draw the firebrand, or put it away"),
        ],
        vec![
            of(LeftTrigger2, "Dash where you look, hold to keep burning"),
            of(RightTrigger, "Hold: charge the afterburner. Let go: launch"),
            of(South, "Burst up, hold to climb"),
            of(East, "Hover on and off, in the air"),
        ],
        vec![
            ("LEFT STICK", "Move"),
            ("RIGHT STICK", "Look and aim"),
            of(LeftThumb, "Boost on and off"),
            of(RightThumb, "View follows the target, on and off"),
            ("L3 + R3", "Reprisal. Hold it to Commit"),
        ],
        vec![
            of(DPadRight, "Next target"),
            of(DPadUp, "Spend the core. Free roam: free camera"),
            of(DPadLeft, "Open or close the chest guns"),
            of(Start, "Pause"),
            of(Select, "All the buttons, on and off. Skips a scene"),
        ],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_button_does_two_things_and_every_order_to_the_mech_has_one() {
        for make in [Make::Xbox, Make::PlayStation] {
            let names = Names::Pad(make);
            let all: Vec<_> = BUTTONS.iter().chain(&STICKS).collect();
            for (at, (button, act)) in all.iter().enumerate() {
                assert!(all[at + 1..].iter().all(|(other, does)| other != button && does != act), "{button:?}");
                assert_eq!(names.label(*act), Some(make.sign(*button)));
                assert_ne!(make.sign(*button), "?");
                assert!(layout(make).iter().flatten().any(|(sign, _)| *sign == make.sign(*button)), "{act:?}");
            }
            for act in Act::all().filter(|act| act.button().is_some()) {
                assert!(names.label(act).is_some(), "{act:?} has no button");
            }
        }
    }

    /// Or it would show as an empty box.
    #[test]
    fn whatever_the_letters_lack_is_among_the_signs() {
        let signs = include_bytes!("../assets/fonts/PadSigns.ttf");
        for make in [Make::Xbox, Make::PlayStation] {
            for sign in layout(make).iter().flatten().flat_map(|(sign, _)| sign.chars()) {
                // The font's own list of what it has names both ends of each row of letters.
                let ends = if ('\u{e000}'..='\u{e003}').contains(&sign) { ['\u{e000}', '\u{e003}'] } else { [sign; 2] };
                let has = |end: char| signs.windows(2).any(|pair| pair == (end as u16).to_be_bytes());
                assert!(sign.is_ascii() || ends.into_iter().all(has), "{sign:?}");
            }
        }
    }
}
