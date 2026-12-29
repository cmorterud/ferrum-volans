//! Last Light: the rival's armor, and whether it is worth more to hit them now. All the rest is in `plunge.rs`.

use super::{Bar, GOLD, SHOWN, Show, rival};
use crate::background::{Drive, Scene, When};
use crate::plunge::{self, MIDDLE, answered, is_at};
use crate::radio::{self, call, script::last_light as lines};
use crate::sound::Wish;
use bevy::prelude::*;
use mech_art::background::{Ends, Group, Path, Traffic, models};
use mech_sim::{Act, Choice, GUNS_GO, OPENS, RUSHES, THROWN_APART, TICKS_PER_SECOND};
use mech_sound::music::Theme;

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
    background: scenes,
    par: 150,
    music,
    ..SHOWN
};

/// How much armor the rival has left as the fight turns.
const TURNED: f32 = 0.42;
/// Eight bars of the song, in ticks: for so long the whole band plays on after the last blow.
const PLAYS_ON: u32 = 778;

/// Two old enemies with nobody else left. It holds its breath more often than anywhere else, and says the last word with
/// the last picture. With blades it is a song: it winds itself up until a blow of the player's turns the fight, and opens
/// with that one.
fn music(now: &radio::Scene) -> Wish {
    let (wish, world) = (Wish::NONE, now.world);
    let song = wish.plays(Theme::Daybreak);
    let Some(plunge) = world.plunge() else { return wish };
    if let Some((choice, ticks)) = world.answered() {
        return song.strikes(plunge::title(choice) - ticks as f32 / TICKS_PER_SECOND as f32);
    }
    let left = |ends: u32| Some(i64::from(ends) - i64::from(plunge.ticks));
    match plunge.act {
        Act::Opens => wish.most(0.4).strikes_in(left(OPENS)),
        Act::Guns => wish.least(1.8).soon(Theme::Daybreak),
        Act::Turns if plunge.ticks < GUNS_GO => wish.most(0.3).strikes_in(left(GUNS_GO)).soon(Theme::Daybreak),
        Act::Turns => song.least(1.0).most(1.0).strikes_in(left(GUNS_GO)),
        Act::Blades if now.rival(TURNED) => song.least(3.0),
        Act::Blades => song.least(1.5).most(2.0),
        // The band falls silent, and whoever sings goes on alone.
        Act::Pass => song.most(0.2).strikes_in(left(THROWN_APART + RUSHES)),
        // It opens once more with the last blow, and half of the way down there is only the voice left.
        Act::Falls if plunge.ticks < PLAYS_ON => song.least(3.0),
        Act::Falls | Act::Order | Act::Done => song.most(0.3),
    }
}

/// Both fleets have stood down. They hang there side by side with their lights on and watch, and as the two fall they
/// are left behind, further and further up.
fn scenes() -> Vec<Scene> {
    let ship = |model: fn() -> models::Shape, at: Vec3, size: f32| {
        // Toward the gap between the fleets, and each a little different.
        let bow = Vec3::new(-at.x.signum(), 0.0, 0.0012 * at.x.abs() - 1.4);
        Traffic { model, path: Path::stand(MIDDLE + at, bow), speed: 0.0, count: 1, size: [size; 2], ..default() }
    };
    let fleets = vec![
        ship(|| models::battleship().adrift(), Vec3::new(-1_750.0, 560.0, -2_900.0), 1.3),
        ship(|| models::cruiser().adrift(), Vec3::new(-900.0, 430.0, -2_500.0), 1.4),
        ship(|| models::cruiser().adrift(), Vec3::new(-2_300.0, 960.0, -2_300.0), 1.4),
        ship(|| models::frigate().adrift(), Vec3::new(-1_250.0, 860.0, -2_200.0), 1.6),
        ship(|| models::frigate().adrift(), Vec3::new(-1_900.0, 380.0, -1_700.0), 1.6),
        ship(|| models::battleship().adrift(), Vec3::new(1_600.0, 760.0, -3_000.0), 1.3),
        ship(|| models::cruiser().adrift(), Vec3::new(850.0, 640.0, -2_700.0), 1.4),
        ship(|| models::cruiser().adrift(), Vec3::new(2_300.0, 520.0, -2_200.0), 1.4),
        ship(|| models::frigate().adrift(), Vec3::new(1_150.0, 1_080.0, -2_300.0), 1.6),
        ship(|| models::frigate().adrift(), Vec3::new(1_800.0, 330.0, -1_900.0), 1.6),
    ];
    let there = When::If(|sim| sim.world.plunge().is_some_and(|plunge| plunge.act <= Act::Turns));
    let watch = Group { ends: Ends::Vanishes, traffic: fleets, ..default() };
    vec![Scene::new(there, watch).driven(|sim, _| {
        let fallen = sim.world.plunge().map_or(0.0, |plunge| plunge.heat.to_num::<f32>() - 0.06);
        Drive { at: Transform::from_translation(Vec3::Y * 9_000.0 * fallen.max(0.0).powf(1.5)), full: 1.0 }
    })]
}
