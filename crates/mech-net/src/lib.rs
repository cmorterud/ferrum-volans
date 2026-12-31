//! A duel between two people over a network.
//!
//! Both of them run the whole fight, and all that they send each other is what they press. Nobody waits for that: each
//! copy goes on as if the other one kept doing what they last did, and once the truth is there it goes back to where that
//! was wrong and plays the moments since again ([`Session`]). What comes out is the same fight on both sides, to the bit.
//!
//! [`Link`] brings two copies together and keeps them so, over anything that can send a few bytes ([`Line`]). It has no
//! clock and is told the time, so that tests play whole duels over a bad line in no time.

mod duel;
mod line;
mod link;
mod session;
mod wire;

pub use duel::{COUNTDOWN, Duel, REMATCH, Rules, fingerprint};
pub use line::{Bad, Line, Local, Trouble, Udp, Worse, address};
pub use link::{Link, Side, Stage, Why};
pub use session::{BACK, Session, Shown};
pub use wire::{MOST_NAME, Made, PORT, Pilot, fits_a_name, name_of};
