//! What goes over the line, as bytes, and back.
//!
//! Anybody can send anything here. So nothing is taken for granted about what comes in: whatever isn't exactly as one of
//! these would have been written is nothing at all, and no number in it says how much room to make.

use crate::bout::{Rules, Together};
use mech_sim::{Buttons, Input, Level, Loadout, Place, Strikes};

/// Goes up with every change to what is sent, and with a change to the rules that the fight in `fingerprint` may not show.
pub const VERSION: u32 = 6;
/// From this version on, a knock and a refusal say which build they come from, at the same place in every version.
const TELLS_ITS_BUILD: u32 = 4;
/// Where somebody waits for the other one, unless they say otherwise.
pub const PORT: u16 = 41_150;
/// Nothing that is sent is longer than this, which fits every way without being cut into pieces.
pub const LONGEST: usize = 1_100;
/// Inputs in one message. Everything that hasn't been heard yet is said again each time.
pub const MOST_INPUTS: usize = 100;
/// Letters of a name.
pub const MOST_NAME: usize = 16;

const MARK: [u8; 4] = *b"FeVo";

/// Who somebody is and what they fly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pilot {
    pub name: String,
    pub mech: Loadout,
    /// The name of its design, for the paint. It says nothing about what the mech is made of.
    pub design: String,
}

/// Which build of the game somebody has, so that two who don't have the same one can be told who has to get another. It is only
/// for people to read: whether two copies go together is up to [`crate::fingerprint`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Made {
    /// When what it was built from was written, in seconds since 1970, and the first 28 bits of its commit. Both are 0 where the
    /// build didn't say.
    pub at: u32,
    pub commit: u32,
}

impl Made {
    pub fn is_known(&self) -> bool {
        self.at != 0
    }
}

/// Why somebody isn't let in, or goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The two copies don't play the same way.
    OtherGame,
    /// Somebody else is there already.
    Taken,
    /// They left.
    Left,
    /// The two fights are no longer the same.
    Apart,
}

/// What each says to the other over and over while they play.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Play {
    /// The sender's present, and by how many tenths of a tick they think that they are ahead.
    pub tick: u32,
    pub ahead: i16,
    /// The sender's clock in milliseconds, the last such number that they got, and for how long they have had that.
    pub sent: u32,
    pub echo: u32,
    pub since: u16,
    /// They have everything up to this tick.
    pub heard: u32,
    /// The checksum of a moment that is certain for them. The tick is 0 if there is none yet.
    pub sum: (u32, u64),
    /// What they do from this tick on.
    pub first: u32,
    pub inputs: Vec<Input>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    /// The guest knocks. `token` is a number that only they know, and `pass` what the host gave them for it, or 0.
    Knock {
        print: u64,
        token: u64,
        pass: u64,
        made: Made,
        who: Pilot,
    },
    /// The host has them knock again with this, to see that they are where they say they are.
    Pass {
        token: u64,
        pass: u64,
    },
    /// They are in. `session` is on everything that is sent from now on.
    Welcome {
        token: u64,
        session: u64,
        made: Made,
        rules: Rules,
        who: Pilot,
    },
    /// They are not.
    Refused {
        token: u64,
        why: Reason,
        made: Made,
    },
    /// The sender has everything loaded and can begin.
    Ready {
        session: u64,
    },
    /// The sender is still there, and still loading.
    Loading {
        session: u64,
    },
    Play {
        session: u64,
        play: Play,
    },
    Bye {
        session: u64,
        why: Reason,
    },
}

pub fn fits_a_name(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || " -_.'".contains(letter)
}

/// A name that can be shown: a few plain letters. Nothing of what else somebody sends gets onto the screen.
pub fn name_of(text: &str) -> String {
    let name: String = text.chars().filter(|letter| fits_a_name(*letter)).take(MOST_NAME).collect();
    name.trim().to_owned()
}

#[derive(Default)]
struct Out(Vec<u8>);

impl Out {
    fn byte(&mut self, value: u8) {
        self.0.push(value);
    }

    fn put<const N: usize>(&mut self, bytes: [u8; N]) {
        self.0.extend(bytes);
    }

    fn text(&mut self, text: &str) {
        let text = name_of(text);
        self.byte(text.len() as u8);
        self.0.extend(text.bytes());
    }

    fn made(&mut self, made: Made) {
        self.put(made.at.to_le_bytes());
        self.put(made.commit.to_le_bytes());
    }

    fn pilot(&mut self, who: &Pilot) {
        self.text(&who.name);
        self.text(&who.design);
        self.put(who.mech.code());
    }
}

struct In<'a>(&'a [u8]);

impl In<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (first, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*first)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take::<1>().map(|[byte]| byte)
    }

    fn u16(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }

    fn u32(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }

    fn u64(&mut self) -> Option<u64> {
        self.take().map(u64::from_le_bytes)
    }

    fn text(&mut self) -> Option<String> {
        let length = usize::from(self.byte()?);
        if length > MOST_NAME || length > self.0.len() {
            return None;
        }
        let (text, rest) = self.0.split_at(length);
        self.0 = rest;
        let text = std::str::from_utf8(text).ok()?;
        (name_of(text) == text).then(|| text.to_owned())
    }

    fn made(&mut self) -> Option<Made> {
        Some(Made { at: self.u32()?, commit: self.u32()? })
    }

    fn pilot(&mut self) -> Option<Pilot> {
        Some(Pilot { name: self.text()?, design: self.text()?, mech: Loadout::from_code(self.take()?)? })
    }

    fn reason(&mut self) -> Option<Reason> {
        [Reason::OtherGame, Reason::Taken, Reason::Left, Reason::Apart].get(usize::from(self.byte()?)).copied()
    }

    fn rules(&mut self) -> Option<Rules> {
        let place = Place::ALL.get(usize::from(self.byte()?)).copied()?;
        let strikes = Strikes::ALL.get(usize::from(self.byte()?)).copied()?;
        let wins = Some(self.byte()?).filter(|wins| (1..=9).contains(wins))?;
        // No full mechs is no battle.
        let [full, light, level, goals] = self.take()?;
        let goals = [false, true].get(usize::from(goals)).copied()?;
        let level = Level::ALL.get(usize::from(level)).copied()?;
        let battle = Together { full, light, goals, level };
        let battle = match full {
            0 => None,
            _ => Some(Some(battle).filter(|battle| battle.is_possible() && place.holds_battles())?),
        };
        Some(Rules { place, strikes, wins, battle })
    }

    fn input(&mut self) -> Option<Input> {
        let [move_right, move_forward] = self.take::<2>()?.map(|part| part as i8);
        Some(Input { move_right, move_forward, yaw: self.u16()?, pitch: self.u16()? as i16, buttons: Buttons(self.u16()?) })
    }

    fn play(&mut self) -> Option<Play> {
        let (tick, ahead, sent, echo) = (self.u32()?, self.u16()? as i16, self.u32()?, self.u32()?);
        let (since, heard, sum, first) = (self.u16()?, self.u32()?, (self.u32()?, self.u64()?), self.u32()?);
        let count = Some(usize::from(self.byte()?)).filter(|count| *count <= MOST_INPUTS)?;
        let inputs = (0..count).map(|_| self.input()).collect::<Option<_>>()?;
        Some(Play { tick, ahead, sent, echo, since, heard, sum, first, inputs })
    }
}

impl Message {
    pub fn write(&self) -> Vec<u8> {
        let mut out = Out::default();
        out.put(MARK);
        out.put(VERSION.to_le_bytes());
        match self {
            Self::Knock { print, token, pass, made, who } => {
                out.byte(0);
                [print, token, pass].into_iter().for_each(|value| out.put(value.to_le_bytes()));
                out.made(*made);
                out.pilot(who);
                // As long as any answer to it, or somebody could have a host send more to others than they send themselves.
                out.0.resize(out.0.len().max(100), 0);
            }
            Self::Pass { token, pass } => {
                out.byte(1);
                [token, pass].into_iter().for_each(|value| out.put(value.to_le_bytes()));
            }
            Self::Welcome { token, session, made, rules, who } => {
                out.byte(2);
                [token, session].into_iter().for_each(|value| out.put(value.to_le_bytes()));
                out.made(*made);
                out.byte(rules.place.index() as u8);
                out.byte(rules.strikes as u8);
                out.byte(rules.wins);
                out.put(
                    rules.battle.map_or([0; 4], |battle| [battle.full, battle.light, battle.level as u8, battle.goals.into()]),
                );
                out.pilot(who);
            }
            Self::Refused { token, why, made } => {
                out.byte(3);
                out.put(token.to_le_bytes());
                out.byte(*why as u8);
                out.made(*made);
            }
            Self::Ready { session } => {
                out.byte(4);
                out.put(session.to_le_bytes());
            }
            Self::Loading { session } => {
                out.byte(5);
                out.put(session.to_le_bytes());
            }
            Self::Play { session, play } => {
                out.byte(6);
                out.put(session.to_le_bytes());
                let Play { tick, ahead, sent, echo, since, heard, sum, first, inputs } = play;
                out.put(tick.to_le_bytes());
                out.put(ahead.to_le_bytes());
                out.put(sent.to_le_bytes());
                out.put(echo.to_le_bytes());
                out.put(since.to_le_bytes());
                out.put(heard.to_le_bytes());
                out.put(sum.0.to_le_bytes());
                out.put(sum.1.to_le_bytes());
                out.put(first.to_le_bytes());
                let inputs = &inputs[..inputs.len().min(MOST_INPUTS)];
                out.byte(inputs.len() as u8);
                for Input { move_right, move_forward, yaw, pitch, buttons } in inputs {
                    out.put([*move_right as u8, *move_forward as u8]);
                    out.put(yaw.to_le_bytes());
                    out.put(pitch.to_le_bytes());
                    out.put(buttons.0.to_le_bytes());
                }
            }
            Self::Bye { session, why } => {
                out.byte(7);
                out.put(session.to_le_bytes());
                out.byte(*why as u8);
            }
        }
        debug_assert!(out.0.len() <= LONGEST);
        out.0
    }

    /// Nothing if it isn't one of ours, or not one that this copy would have written.
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let mut from = In(bytes);
        if from.take()? != MARK {
            return None;
        }
        let version = from.u32()?;
        let kind = from.byte()?;
        if version != VERSION {
            // Whatever else is in there is for another version to know. But either side can see that it is one.
            let nobody = Pilot { name: String::new(), mech: Loadout::default(), design: String::new() };
            let tells = version >= TELLS_ITS_BUILD;
            return match (kind, from.u64()?) {
                (0, _) => {
                    let (token, _pass) = (from.u64()?, from.u64()?);
                    let made = if tells { from.made()? } else { Made::default() };
                    Some(Self::Knock { print: 0, token, pass: 0, made, who: nobody })
                }
                (3, token) => {
                    let _why = from.byte()?;
                    let made = if tells { from.made()? } else { Made::default() };
                    Some(Self::Refused { token, why: Reason::OtherGame, made })
                }
                _ => None,
            };
        }
        let message = match kind {
            0 => {
                let (print, token, pass) = (from.u64()?, from.u64()?, from.u64()?);
                let knock = Self::Knock { print, token, pass, made: from.made()?, who: from.pilot()? };
                if bytes.len() < 100 {
                    return None;
                }
                from.0 = &[];
                knock
            }
            1 => Self::Pass { token: from.u64()?, pass: from.u64()? },
            2 => {
                let (token, session) = (from.u64()?, from.u64()?);
                Self::Welcome { token, session, made: from.made()?, rules: from.rules()?, who: from.pilot()? }
            }
            3 => Self::Refused { token: from.u64()?, why: from.reason()?, made: from.made()? },
            4 => Self::Ready { session: from.u64()? },
            5 => Self::Loading { session: from.u64()? },
            6 => Self::Play { session: from.u64()?, play: from.play()? },
            7 => Self::Bye { session: from.u64()?, why: from.reason()? },
            _ => return None,
        };
        from.0.is_empty().then_some(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Message> {
        let who = Pilot { name: "Somebody of 16 l".into(), mech: Loadout::default(), design: "falconer".into() };
        let input = Input { move_right: -127, move_forward: 5, yaw: 60_000, pitch: -9_000, buttons: Buttons(0x155) };
        let play = Play {
            tick: 70_000,
            ahead: -15,
            sent: 123_456,
            echo: 7,
            since: 3,
            heard: 69_990,
            sum: (69_984, u64::MAX / 3),
            first: 69_995,
            inputs: vec![input; MOST_INPUTS],
        };
        let made = Made { at: 1_798_000_000, commit: 0x1A2_7F5D };
        let battle = Some(Together { full: 4, light: 30, goals: false, level: Level::Hard });
        let (together, nobody) = (Rules { battle, ..Rules::default() }, Pilot { name: String::new(), ..who.clone() });
        vec![
            Message::Knock { print: 1, token: 2, pass: 3, made, who: who.clone() },
            Message::Pass { token: 2, pass: 9 },
            Message::Welcome { token: 2, session: 5, made, rules: Rules { place: Place::Drift, ..Rules::default() }, who },
            Message::Refused { token: 2, why: Reason::Taken, made },
            Message::Ready { session: 5 },
            Message::Welcome { token: 2, session: 5, made, rules: together, who: nobody },
            Message::Loading { session: 5 },
            Message::Play { session: 5, play },
            Message::Bye { session: 5, why: Reason::Apart },
        ]
    }

    #[test]
    fn everything_comes_out_as_it_went_in_and_nothing_shorter_or_longer_does() {
        for message in all() {
            let bytes = message.write();
            assert!(bytes.len() <= LONGEST);
            assert_eq!(Message::read(&bytes), Some(message.clone()));
            for end in 0..bytes.len() {
                assert_eq!(Message::read(&bytes[..end]), None, "{message:?} cut off at {end}");
            }
            if !matches!(message, Message::Knock { .. }) {
                assert_eq!(Message::read(&[&bytes[..], &[0]].concat()), None);
            }
        }
    }

    /// No answer to somebody who may not be there is longer than what they sent.
    #[test]
    fn nobody_can_have_a_host_shout_at_others() {
        let [knock, pass, welcome, refused, ..] = &all()[..] else { panic!() };
        for answer in [pass, welcome, refused] {
            assert!(answer.write().len() <= knock.write().len(), "{answer:?}");
        }
    }

    /// Bytes at random, and good messages with some of their bytes changed. Anything goes but a panic.
    #[test]
    fn nothing_that_comes_in_can_hurt() {
        let mut dice = 1_u64;
        let mut roll = move || {
            dice ^= dice << 13;
            dice ^= dice >> 7;
            dice ^= dice << 17;
            dice
        };
        let good: Vec<Vec<u8>> = all().iter().map(Message::write).collect();
        let mut read = 0;
        for round in 0..200_000 {
            let mut bytes = if round % 4 == 0 {
                (0..roll() % 200).map(|_| roll() as u8).collect()
            } else {
                good[roll() as usize % good.len()].clone()
            };
            for _ in 0..roll() % 4 {
                if !bytes.is_empty() {
                    let at = roll() as usize % bytes.len();
                    bytes[at] = roll() as u8;
                }
            }
            if let Some(message) = Message::read(&bytes) {
                read += 1;
                // Whatever is let in, this copy could have sent.
                assert_eq!(Message::read(&message.write()), Some(message));
            }
        }
        assert!(read > 1_000);
    }

    #[test]
    fn a_name_is_only_letters() {
        assert_eq!(name_of("  <b>Cody\n\u{202e} the 1st, of many</b>"), "bCody the 1st");
        assert_eq!(name_of("\u{1f600}"), "");
        assert_eq!(name_of(&"a".repeat(99)).len(), MOST_NAME);
    }

    /// Whoever hosts could ask for anything.
    #[test]
    fn a_battle_that_is_too_much_is_none() {
        let asks = |place, full, light| {
            let rules = Rules { place, battle: Some(Together { full, light, ..Together::default() }), ..Rules::default() };
            let who = Pilot { name: String::new(), mech: Loadout::default(), design: String::new() };
            let bytes = Message::Welcome { token: 1, session: 1, made: Made::default(), rules, who }.write();
            Message::read(&bytes).is_some()
        };
        assert!(asks(Place::Colony, 3, 15) && asks(Place::Colony, 6, 60));
        assert!(!asks(Place::Colony, 7, 15) && !asks(Place::Colony, 1, 15) && !asks(Place::Colony, 3, 61));
        assert!(!asks(Place::FrozenSea, 3, 15), "it is for duels");
    }

    #[test]
    fn another_version_is_known_by_its_knock() {
        let made = Made { at: 1_798_000_000, commit: 0x1A2_7F5D };
        let of_version = |message: usize, version: u8| {
            let mut bytes = all()[message].write();
            bytes[4] = version;
            Message::read(&bytes)
        };
        let knock = |version| match of_version(0, version) {
            Some(Message::Knock { print: 0, token: 2, made, .. }) => made,
            other => panic!("{other:?}"),
        };
        assert_eq!((knock(77), knock(3)), (made, Made::default()), "older ones say nothing about their build");
        let refused = |version| of_version(3, version);
        let why = Reason::OtherGame;
        assert_eq!(refused(77), Some(Message::Refused { token: 2, why, made }));
        assert_eq!(refused(3), Some(Message::Refused { token: 2, why, made: Made::default() }));
    }
}
