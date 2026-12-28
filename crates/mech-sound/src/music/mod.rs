//! Music that follows the fight. See the README.

mod band;
mod conductor;
mod parts;
mod player;
mod score;
mod tape;

pub use conductor::Conductor;
pub(crate) use player::Player;
pub use player::{MusicLevel, ONE_BLOW};
pub use score::Theme;
pub use tape::{Layer, Sting, Suite, Tape};
