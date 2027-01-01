//! Two people in one fight over a network: against each other in a duel, or side by side in a battle.
//!
//! Both of them run the whole fight, and all that they send each other is what they press. Nobody waits for that: each
//! copy goes on as if the other one kept doing what they last did, and once the truth is there it goes back to where that
//! was wrong and plays the moments since again ([`Session`]). What comes out is the same fight on both sides, to the bit.
//!
//! [`Link`] brings two copies together and keeps them so, over anything that can send a few bytes ([`Line`]). It has no
//! clock and is told the time, so that tests play whole fights over a bad line in no time.

mod bout;
mod line;
mod link;
mod session;
mod wire;

pub use bout::{Bout, COUNTDOWN, Hired, MOST, REMATCH, Rules, Together, fingerprint, nobody};
pub use line::{Bad, Line, Local, Trouble, Udp, Worse, address};
pub use link::{Link, Side, Stage, Why};
pub use session::{BACK, Session, Shown};
pub use wire::{MOST_NAME, Made, PORT, Pilot, fits_a_name, name_of};
