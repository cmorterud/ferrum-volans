//! Which key or mouse button does what in a fight. The player changes it on a page of the settings, and everything
//! on the screen that names a key asks here for it. Gamepads and the menus have fixed buttons.

use bevy::prelude::*;
use mech_sim::Buttons;

/// What a key can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Forward,
    Left,
    Back,
    Right,
    Jump,
    Dash,
    Afterburner,
    Hover,
    Boost,
    Follow,
    Target,
    Hide,
    RightHand,
    LeftHand,
    Shoulders,
    Blade,
    Reprisal,
    Core,
    Chest,
    Restart,
    NextPlace,
    FreeCamera,
    Mute,
}

/// A key, or a button of the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Board(KeyCode),
    Mouse(MouseButton),
}

use Key::{Board, Mouse};

/// The two keys that something has. The first is the one that is named on the screen.
type Pair = [Option<Key>; 2];

struct About {
    act: Act,
    /// Its name in the settings file, which never changes, and on the screen.
    id: &'static str,
    name: &'static str,
    keys: Pair,
}

const fn one(act: Act, id: &'static str, name: &'static str, key: Key) -> About {
    About { act, id, name, keys: [Some(key), None] }
}

const fn two(act: Act, id: &'static str, name: &'static str, keys: [Key; 2]) -> About {
    About { act, id, name, keys: [Some(keys[0]), Some(keys[1])] }
}

/// In the order of the page.
const ALL: [About; 23] = [
    one(Act::Forward, "forward", "Forward", Board(KeyCode::KeyW)),
    one(Act::Left, "left", "Left", Board(KeyCode::KeyA)),
    one(Act::Back, "back", "Back", Board(KeyCode::KeyS)),
    one(Act::Right, "right", "Right", Board(KeyCode::KeyD)),
    one(Act::Jump, "jump", "Burst up, climb", Board(KeyCode::Space)),
    one(Act::Dash, "dash", "Dash", Board(KeyCode::ShiftLeft)),
    one(Act::Afterburner, "afterburner", "Afterburner", Board(KeyCode::KeyE)),
    one(Act::Hover, "hover", "Hover", Board(KeyCode::KeyC)),
    one(Act::Boost, "boost", "Boost on and off", Board(KeyCode::KeyX)),
    two(Act::Follow, "follow", "Follow the target", [Board(KeyCode::KeyF), Mouse(MouseButton::Middle)]),
    one(Act::Target, "target", "Next target", Board(KeyCode::KeyT)),
    one(Act::Hide, "hide", "Hide the readouts", Board(KeyCode::KeyH)),
    one(Act::RightHand, "right_hand", "Right hand's weapon", Mouse(MouseButton::Left)),
    one(Act::LeftHand, "left_hand", "Left hand's weapon", Mouse(MouseButton::Right)),
    // The thumb's buttons on the side of a mouse that has them.
    two(Act::Shoulders, "shoulders", "Shoulder weapon", [Board(KeyCode::KeyQ), Mouse(MouseButton::Back)]),
    one(Act::Blade, "blade", "Firebrand", Board(KeyCode::Tab)),
    one(Act::Reprisal, "reprisal", "Reprisal", Board(KeyCode::KeyV)),
    two(Act::Core, "core", "Core", [Board(KeyCode::KeyZ), Mouse(MouseButton::Forward)]),
    one(Act::Chest, "chest", "Chest guns", Board(KeyCode::KeyG)),
    one(Act::Restart, "restart", "Restart", Board(KeyCode::KeyR)),
    one(Act::NextPlace, "next_arena", "Next arena", Board(KeyCode::KeyN)),
    one(Act::FreeCamera, "free_camera", "Free camera", Board(KeyCode::KeyP)),
    one(Act::Mute, "mute", "Sound on and off", Board(KeyCode::KeyM)),
];

/// Every key that can be picked, with its name on the screen and in the settings file. Escape and the row of
/// function keys, and those for the volume, always do the same.
const NAMES: &[(Key, &str)] = &[
    (Mouse(MouseButton::Left), "L-CLICK"),
    (Mouse(MouseButton::Right), "R-CLICK"),
    (Mouse(MouseButton::Middle), "M-CLICK"),
    (Mouse(MouseButton::Back), "SIDE 1"),
    (Mouse(MouseButton::Forward), "SIDE 2"),
    (Mouse(MouseButton::Other(6)), "MOUSE 6"),
    (Mouse(MouseButton::Other(7)), "MOUSE 7"),
    (Mouse(MouseButton::Other(8)), "MOUSE 8"),
    (Mouse(MouseButton::Other(9)), "MOUSE 9"),
    (Mouse(MouseButton::Other(10)), "MOUSE 10"),
    (Mouse(MouseButton::Other(11)), "MOUSE 11"),
    (Mouse(MouseButton::Other(12)), "MOUSE 12"),
    (Board(KeyCode::KeyA), "A"),
    (Board(KeyCode::KeyB), "B"),
    (Board(KeyCode::KeyC), "C"),
    (Board(KeyCode::KeyD), "D"),
    (Board(KeyCode::KeyE), "E"),
    (Board(KeyCode::KeyF), "F"),
    (Board(KeyCode::KeyG), "G"),
    (Board(KeyCode::KeyH), "H"),
    (Board(KeyCode::KeyI), "I"),
    (Board(KeyCode::KeyJ), "J"),
    (Board(KeyCode::KeyK), "K"),
    (Board(KeyCode::KeyL), "L"),
    (Board(KeyCode::KeyM), "M"),
    (Board(KeyCode::KeyN), "N"),
    (Board(KeyCode::KeyO), "O"),
    (Board(KeyCode::KeyP), "P"),
    (Board(KeyCode::KeyQ), "Q"),
    (Board(KeyCode::KeyR), "R"),
    (Board(KeyCode::KeyS), "S"),
    (Board(KeyCode::KeyT), "T"),
    (Board(KeyCode::KeyU), "U"),
    (Board(KeyCode::KeyV), "V"),
    (Board(KeyCode::KeyW), "W"),
    (Board(KeyCode::KeyX), "X"),
    (Board(KeyCode::KeyY), "Y"),
    (Board(KeyCode::KeyZ), "Z"),
    (Board(KeyCode::Digit0), "0"),
    (Board(KeyCode::Digit1), "1"),
    (Board(KeyCode::Digit2), "2"),
    (Board(KeyCode::Digit3), "3"),
    (Board(KeyCode::Digit4), "4"),
    (Board(KeyCode::Digit5), "5"),
    (Board(KeyCode::Digit6), "6"),
    (Board(KeyCode::Digit7), "7"),
    (Board(KeyCode::Digit8), "8"),
    (Board(KeyCode::Digit9), "9"),
    (Board(KeyCode::Space), "SPACE"),
    (Board(KeyCode::Tab), "TAB"),
    (Board(KeyCode::CapsLock), "CAPS LOCK"),
    (Board(KeyCode::ShiftLeft), "SHIFT"),
    (Board(KeyCode::ShiftRight), "R SHIFT"),
    (Board(KeyCode::ControlLeft), "CTRL"),
    (Board(KeyCode::ControlRight), "R CTRL"),
    (Board(KeyCode::AltLeft), "ALT"),
    (Board(KeyCode::AltRight), "R ALT"),
    (Board(KeyCode::Enter), "ENTER"),
    (Board(KeyCode::Backspace), "BACKSPACE"),
    (Board(KeyCode::Backquote), "`"),
    (Board(KeyCode::IntlBackslash), "<"),
    (Board(KeyCode::BracketLeft), "["),
    (Board(KeyCode::BracketRight), "]"),
    (Board(KeyCode::Backslash), "\\"),
    (Board(KeyCode::Semicolon), ";"),
    (Board(KeyCode::Quote), "'"),
    (Board(KeyCode::Comma), ","),
    (Board(KeyCode::Period), "."),
    (Board(KeyCode::Slash), "/"),
    (Board(KeyCode::ArrowUp), "UP"),
    (Board(KeyCode::ArrowDown), "DOWN"),
    (Board(KeyCode::ArrowLeft), "LEFT"),
    (Board(KeyCode::ArrowRight), "RIGHT"),
    (Board(KeyCode::Insert), "INSERT"),
    (Board(KeyCode::Delete), "DELETE"),
    (Board(KeyCode::Home), "HOME"),
    (Board(KeyCode::End), "END"),
    (Board(KeyCode::PageUp), "PAGE UP"),
    (Board(KeyCode::PageDown), "PAGE DOWN"),
    (Board(KeyCode::Numpad0), "NUM 0"),
    (Board(KeyCode::Numpad1), "NUM 1"),
    (Board(KeyCode::Numpad2), "NUM 2"),
    (Board(KeyCode::Numpad3), "NUM 3"),
    (Board(KeyCode::Numpad4), "NUM 4"),
    (Board(KeyCode::Numpad5), "NUM 5"),
    (Board(KeyCode::Numpad6), "NUM 6"),
    (Board(KeyCode::Numpad7), "NUM 7"),
    (Board(KeyCode::Numpad8), "NUM 8"),
    (Board(KeyCode::Numpad9), "NUM 9"),
    (Board(KeyCode::NumpadAdd), "NUM +"),
    (Board(KeyCode::NumpadSubtract), "NUM -"),
    (Board(KeyCode::NumpadMultiply), "NUM *"),
    (Board(KeyCode::NumpadDivide), "NUM /"),
    (Board(KeyCode::NumpadDecimal), "NUM ."),
    (Board(KeyCode::NumpadEnter), "NUM ENTER"),
];

impl Key {
    /// Its name, if it can be picked at all.
    pub fn name(self) -> Option<&'static str> {
        NAMES.iter().find(|(key, _)| *key == self).map(|(_, name)| *name)
    }

    fn named(name: &str) -> Option<Self> {
        NAMES.iter().find(|(_, known)| known.eq_ignore_ascii_case(name)).map(|(key, _)| *key)
    }
}

impl Act {
    pub const COUNT: usize = ALL.len();

    /// In the order of the page.
    pub fn all() -> impl Iterator<Item = Self> {
        ALL.iter().map(|about| about.act)
    }

    pub fn name(self) -> &'static str {
        ALL[self as usize].name
    }

    /// The order that it gives to the mech.
    pub const fn button(self) -> Option<Buttons> {
        Some(match self {
            Self::Jump => Buttons::JUMP,
            Self::Dash => Buttons::QUICK_BOOST,
            Self::Afterburner => Buttons::AFTERBURNER,
            Self::Hover => Buttons::HOVER,
            Self::Boost => Buttons::BOOST,
            Self::Target => Buttons::SWITCH,
            Self::RightHand => Buttons::RIGHT_HAND,
            Self::LeftHand => Buttons::LEFT_HAND,
            Self::Shoulders => Buttons::SHOULDERS,
            Self::Blade => Buttons::BLADE,
            Self::Reprisal => Buttons::REPRISAL,
            Self::Core => Buttons::CORE,
            Self::Chest => Buttons::GATES,
            _ => return None,
        })
    }
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Bindings {
    /// By [`Act`]. No key does two things, and nothing has only a second key.
    keys: [Pair; Act::COUNT],
}

impl Default for Bindings {
    fn default() -> Self {
        Self { keys: ALL.each_ref().map(|about| about.keys) }
    }
}

impl Bindings {
    pub fn keys(&self, act: Act) -> Pair {
        self.keys[act as usize]
    }

    /// The name of its first key.
    pub fn label(&self, act: Act) -> Option<&'static str> {
        self.keys(act)[0].and_then(Key::name)
    }

    /// The names of all its keys, for a list.
    pub fn labels(&self, act: Act) -> String {
        let names: Vec<_> = self.keys(act).into_iter().flatten().filter_map(Key::name).collect();
        if names.is_empty() { "no key".into() } else { names.join(" / ") }
    }

    /// The four keys that move, in one word if they are letters: WASD.
    pub fn moves(&self) -> String {
        let names = [Act::Forward, Act::Left, Act::Back, Act::Right].map(|act| self.label(act).unwrap_or("-"));
        names.join(if names.iter().all(|name| name.len() == 1) { "" } else { " " })
    }

    pub fn tapped(&self, act: Act, keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>) -> bool {
        self.keys(act).into_iter().flatten().any(|key| match key {
            Board(key) => keys.just_pressed(key),
            Mouse(button) => mouse.just_pressed(button),
        })
    }

    pub fn pressed(&self, act: Act, keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>) -> bool {
        self.keys(act).into_iter().flatten().any(|key| match key {
            Board(key) => keys.pressed(key),
            Mouse(button) => mouse.pressed(button),
        })
    }

    /// What this key does.
    pub fn act(&self, key: Key) -> Option<Act> {
        Act::all().find(|act| self.keys(*act).contains(&Some(key)))
    }

    /// Gives `act` a key as its first or second. Whatever had that key gets the one that was here, and is returned.
    pub fn put(&mut self, act: Act, slot: usize, key: Key) -> Option<Act> {
        let last = self.keys[act as usize][slot];
        let from = self.act(key);
        if let Some(from) = from {
            for held in self.keys[from as usize].iter_mut().filter(|held| **held == Some(key)) {
                *held = last;
            }
        }
        self.keys[act as usize][slot] = Some(key);
        self.close_up();
        from.filter(|from| *from != act)
    }

    pub fn clear(&mut self, act: Act, slot: usize) {
        self.keys[act as usize][slot] = None;
        self.close_up();
    }

    fn close_up(&mut self) {
        for pair in self.keys.iter_mut().filter(|pair| pair[0].is_none()) {
            pair.swap(0, 1);
        }
    }

    /// What is not as it is in a new game, for the settings file.
    pub fn as_table(&self) -> toml::Table {
        let changed = ALL.iter().filter(|about| self.keys(about.act) != about.keys);
        let names = |act| self.keys(act).into_iter().flatten().filter_map(Key::name).map(toml::Value::from).collect::<Vec<_>>();
        changed.map(|about| (about.id.into(), names(about.act).into())).collect()
    }

    /// Reads what [`Self::as_table`] made, and says what it could not use.
    pub fn from_table(table: &toml::Table) -> (Self, Vec<String>) {
        let (mut own, mut trouble) = (Self::default(), Vec::new());
        let mut taken: Vec<Key> = Vec::new();
        let mut changed = Vec::new();
        for (id, value) in table {
            let about = ALL.iter().find(|about| about.id == id);
            let (Some(about), Some(names)) = (about, value.as_array().filter(|names| names.len() <= 2)) else {
                trouble.push(format!("{id} is nothing a key does, or not a list of at most two keys"));
                continue;
            };
            let mut keys = [None; 2];
            for (slot, name) in names.iter().enumerate() {
                match name.as_str().and_then(Key::named) {
                    Some(key) if !taken.contains(&key) => {
                        taken.push(key);
                        keys[slot] = Some(key);
                    }
                    Some(_) => trouble.push(format!("{name} is given to two things")),
                    None => trouble.push(format!("{name} is not a key")),
                }
            }
            own.keys[about.act as usize] = keys;
            changed.push(about.act);
        }
        // What the player picked wins over what a new version of the game has on the same key.
        for act in Act::all().filter(|act| !changed.contains(act)) {
            for held in &mut own.keys[act as usize] {
                *held = held.filter(|key| !taken.contains(key));
            }
        }
        own.close_up();
        (own, trouble)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const Q: Key = Board(KeyCode::KeyQ);
    const B: Key = Board(KeyCode::KeyB);
    const RIGHT: Key = Mouse(MouseButton::Right);

    #[test]
    fn everything_has_a_key_of_its_own_and_every_key_a_name_of_its_own() {
        for (at, about) in ALL.iter().enumerate() {
            assert_eq!(about.act as usize, at, "{} is not in its place", about.id);
            for key in about.keys.into_iter().flatten() {
                assert!(key.name().is_some() && Bindings::default().act(key) == Some(about.act), "{key:?}");
            }
        }
        for (at, (key, name)) in NAMES.iter().enumerate() {
            assert_eq!(Key::named(name), Some(*key));
            assert!(NAMES[at + 1..].iter().all(|(other, _)| other != key), "{name}");
        }
        assert_eq!(Bindings::default().moves(), "WASD");
    }

    #[test]
    fn a_key_that_was_taken_is_exchanged_for_the_one_that_was_there() {
        let mut keys = Bindings::default();
        assert_eq!(keys.put(Act::LeftHand, 0, Q), Some(Act::Shoulders));
        assert_eq!((keys.label(Act::LeftHand), keys.label(Act::Shoulders)), (Some("Q"), Some("R-CLICK")));
        assert_eq!(keys.put(Act::LeftHand, 0, Q), None, "it has it already");
        assert_eq!(keys.put(Act::Jump, 1, B), None);
        assert_eq!(keys.labels(Act::Jump), "SPACE / B");
        // There was nothing to give for it, and nothing keeps only a second key.
        assert_eq!(keys.put(Act::Dash, 1, RIGHT), Some(Act::Shoulders));
        assert_eq!((keys.labels(Act::Dash), keys.labels(Act::Shoulders)), ("SHIFT / R-CLICK".into(), "SIDE 1".into()));
        assert_eq!(keys.put(Act::Dash, 0, RIGHT), None);
        assert_eq!(keys.labels(Act::Dash), "R-CLICK / SHIFT", "the other way round");
        keys.clear(Act::Dash, 0);
        assert_eq!(keys.labels(Act::Dash), "SHIFT");
        keys.clear(Act::Dash, 0);
        assert_eq!((keys.label(Act::Dash), keys.labels(Act::Dash)), (None, "no key".into()));
    }

    #[test]
    fn only_changes_are_kept_and_they_come_back() {
        assert!(Bindings::default().as_table().is_empty());
        let mut keys = Bindings::default();
        keys.put(Act::LeftHand, 0, Q);
        keys.clear(Act::Mute, 0);
        let table = keys.as_table();
        assert_eq!(table.len(), 3, "{table}");
        assert_eq!(Bindings::from_table(&table), (keys, Vec::new()));
    }

    #[test]
    fn a_file_written_by_hand_is_used_as_far_as_it_goes() {
        let table = "jump = [\"q\", \"wing\"]\ndash = [\"Q\", \"B\"]\nfly = [\"T\"]\nhover = 3".parse().unwrap();
        let (keys, trouble) = Bindings::from_table(&table);
        assert_eq!(trouble.len(), 4, "{trouble:?}");
        // One of them has it, and what had it in a new game doesn't any more.
        assert_eq!([Act::Jump, Act::Dash].iter().filter(|act| keys.keys(**act).contains(&Some(Q))).count(), 1);
        assert_eq!(keys.labels(Act::Shoulders), "SIDE 1");
        assert_eq!(keys.labels(Act::Hover), "C");
    }
}
