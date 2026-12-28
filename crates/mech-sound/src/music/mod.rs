//! Music that follows the fight. See docs/development.md.

mod band;
mod conductor;
mod parts;
mod player;
mod score;
mod singer;
mod song;
mod tape;

pub use conductor::Conductor;
pub(crate) use player::Player;
pub use player::{MusicLevel, ONE_BLOW};
pub use score::Theme;
pub use tape::{Layer, Sting, Suite, Tape};
