//! Last Light: the rival's armor, and whether it is worth more to hit them now. All the rest is in `plunge.rs`.

use super::{Bar, GOLD, SHOWN, Show, rival};
use crate::plunge::{self, answered, is_at};
use crate::radio::{call, script::last_light as lines};
use mech_sim::{Act, Choice};

pub(super) const SHOW: Show = Show {
    bar: |world| {
        let bar = rival(world)?;
        Some(if plunge::stands_open(world) { Bar { color: GOLD, ..bar } } else { bar })
    },
    ends: |sim| plunge::ends(&sim.world),
    is_outside: plunge::is_outside,
    radio: &[
        // As the camera leaves them, whose name has been on the screen until then.
        call(|now| is_at(now.world, Act::Opens, plunge::TO_PLAYER), lines::BEGINS),
        call(|now| is_at(now.world, Act::Guns, 6.0) && now.rival(0.82), lines::GLOWS),
        call(|now| is_at(now.world, Act::Turns, 2.4), lines::GUNS_BURN),
        call(|now| is_at(now.world, Act::Blades, 6.0), lines::BLADES),
        call(|now| is_at(now.world, Act::Blades, 12.0) && now.rival(0.38), lines::HURT),
        call(|now| is_at(now.world, Act::Pass, 0.0), lines::LAST_PASS).waits(1.3),
        call(|now| is_at(now.world, Act::Falls, 0.0), lines::VOLANS_BEATEN),
        call(|now| is_at(now.world, Act::Falls, 6.0), lines::LAST_NAME),
        // Each of them after the last words that are on the screen, and before the title.
        call(|now| answered(now.world, Choice::PowerDown, 12.6), lines::POWERS_DOWN),
        call(|now| answered(now.world, Choice::FlyOn, 8.6), lines::FLIES_ON),
    ],
    ..SHOWN
};
