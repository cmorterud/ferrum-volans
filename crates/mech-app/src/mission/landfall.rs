//! Landfall has nothing on the screen but what every mission has.

use super::{SHOWN, Show};
use crate::radio::{call, script::landfall as lines};

pub(super) const SHOW: Show = Show {
    par: 120,
    radio: &[
        call(|now| now.at(0, 0.0), lines::BEGINS),
        call(|now| now.at(0, 14.0), lines::SEEN),
        call(|now| now.at(1, 0.0), lines::INSIDE),
        call(|now| now.left(1, 1), lines::ONE_LEFT),
        call(|now| now.at(2, 0.0), lines::THE_LIGHT).waits(20.0),
        call(|now| now.beaten, lines::ODILE_BEATEN),
        call(|now| now.won(2.0), lines::WON).waits(15.0),
    ],
    ..SHOWN
};
