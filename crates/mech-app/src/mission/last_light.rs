//! Last Light: the rival's armor, and whether it is worth more to hit them now. All the rest is in `plunge.rs`.

use super::{Bar, GOLD, SHOWN, Show, rival};
use crate::plunge;

pub(super) const SHOW: Show = Show {
    bar: |world| {
        let bar = rival(world)?;
        Some(if plunge::stands_open(world) { Bar { color: GOLD, ..bar } } else { bar })
    },
    ends: |sim| plunge::ends(&sim.world),
    is_outside: plunge::is_outside,
    ..SHOWN
};
