//! The street life of the city in `bulkhead.rs`: cars and a tram on an evening like any other, and what becomes of them once
//! the wall is gone. The lamp of the city flickers, its windows go dark block by block away from the hole, whatever
//! stands in the avenue slides out, and at the far end the lifeboats leave.
//!
//! None of it is part of the fight, and nobody can touch it. It follows from the seconds since the wall broke and from how far
//! the air has come since then, both of which the game says in [`Outrush`], so it is the same in every run.

use super::Scenery;
use super::bulkhead::{Outrush, WALL};
use crate::fx::Dice;
use crate::surfaces::ColonyMaterial;
use bevy::prelude::*;
use std::f32::consts::PI;

/// How long before the wall breaks all this begins, in seconds.
const BEFORE: f32 = 12.0;
/// The streets that cross the avenue lie this far apart, and one of them is here. The tram comes along another.
const APART: f32 = 135.0;
const CROSSING: f32 = 172.5;
const RAILS: f32 = -712.5;
/// Metres a second, of a tram and of the air that puts out the lights as it goes by.
const TRAM: f32 = 17.0;
const DARKENS: f32 = 95.0;
/// How long a lifeboat can be seen, and from one to the next.
const LEAVES: f32 = 19.0;
const EVERY: f32 = 6.5;
const BOATS: usize = 7;

/// Glass or a lamp of a building, and where that stands.
#[derive(Component)]
pub struct Window(pub Vec3);

/// The lamp down the axis, and how bright it is.
#[derive(Component)]
pub struct Daylight(pub f32);

/// What the windows and lamps are made of once there is no power.
#[derive(Resource)]
pub struct Dark([(Handle<ColonyMaterial>, Handle<ColonyMaterial>); 2]);

/// Something that is only there to be seen.
#[derive(Component, Clone, Copy, Debug)]
pub enum Goes {
    Car(Car),
    /// Along the street here, from so far on its way to where it stops, and which way it goes.
    Tram {
        z: f32,
        stops: f32,
        way: f32,
    },
    Boat(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Car {
    from: Vec3,
    /// -1 if it drives toward the wall, and 1 away from it.
    way: f32,
    speed: f32,
    /// How far it is to the red light, if it comes to one.
    stops: f32,
    /// How far the air has to come until it takes this one along.
    holds: f32,
    /// From -1 to 1, and different for each.
    own: f32,
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Car {
    /// How far it has driven, so many seconds after the wall broke.
    fn driven(&self, broke: f32) -> f32 {
        if self.speed == 0.0 {
            return 0.0;
        }
        let on = |time: f32| {
            // It rolls out in front of the light.
            let rolls = 1.6 * self.speed;
            let left = self.stops - self.speed * time;
            if left > rolls { self.speed * time } else { self.stops - rolls * (left / rolls - 1.0).exp() }
        };
        let time = broke + BEFORE;
        if broke <= 0.0 {
            return on(time);
        }
        // Everybody hits the brakes.
        let speed = (on(BEFORE) - on(BEFORE - 0.05)) / 0.05;
        on(BEFORE) + speed * 0.7 * (1.0 - (-broke / 0.7).exp())
    }

    fn at(&self, broke: f32, blown: f32) -> Option<Transform> {
        let mut at = self.from + Vec3::Z * self.way * self.driven(broke);
        let heading = if self.way > 0.0 { PI } else { 0.0 };
        let pulled = blown - self.holds;
        if pulled <= 0.0 {
            return Some(Transform::from_translation(at).with_rotation(Quat::from_rotation_y(heading)));
        }
        // Slowly at first.
        let slid = if pulled < 160.0 { pulled * pulled / 400.0 } else { 0.8 * (pulled - 80.0) };
        at.z -= slid;
        if at.z < WALL - 500.0 {
            return None;
        }
        // Past what stands in the middle of the hole, on either side of it.
        let side = if at.x < 0.0 { -1.0 } else { 1.0 };
        at.x += (side * (66.0 + 9.0 * self.own) - at.x) * smooth(-330.0, WALL + 40.0, at.z) * smooth(0.0, 70.0, slid);
        let rolls = (slid - 26.0 - 30.0 * self.own.abs()).max(0.0) * (0.05 + 0.03 * self.own.abs());
        // On its side it lies higher than on its wheels.
        at.y += (rolls.sin().abs() * 1.6 + (1.0 - rolls.cos()) * 1.0) * rolls.min(1.0);
        at.y += (70.0 + 60.0 * self.own) * smooth(WALL + 210.0, WALL - 60.0, at.z) * smooth(10.0, 130.0, slid);
        let turn = Quat::from_rotation_y(heading + self.own * slid * 0.022) * Quat::from_rotation_z(rolls * self.own.signum());
        Some(Transform::from_translation(at).with_rotation(turn))
    }
}

fn tram(z: f32, stops: f32, way: f32, broke: f32, blown: f32) -> Option<Transform> {
    let on = if broke <= 0.0 { TRAM * broke } else { TRAM * 1.1 * (1.0 - (-broke / 1.1).exp()) };
    let mut at = Vec3::new(stops + way * on, 0.0, z);
    let along = Quat::from_rotation_y(-way * PI / 2.0);
    // Only the one that is in the middle of the avenue is in the way of the air.
    let pulled = if stops.abs() < 60.0 { (blown - 60.0).max(0.0) } else { 0.0 };
    let slid = if pulled < 90.0 { pulled * pulled / 180.0 } else { pulled - 45.0 };
    at.z -= slid;
    if at.z < WALL - 700.0 {
        return None;
    }
    // It goes over, and out beside the machine.
    let falls = smooth(4.0, 60.0, slid);
    at.x += (96.0 - at.x) * smooth(RAILS, WALL + 20.0, at.z);
    at.y += 4.0 * falls + 90.0 * smooth(40.0, 190.0, slid);
    let turn = Quat::from_rotation_y(slid * 0.006) * Quat::from_rotation_x(-falls * PI / 2.0 - slid * 0.004) * along;
    Some(Transform::from_translation(at).with_rotation(turn))
}

/// Where a lifeboat is, so many seconds after it left.
fn boat(index: usize, since: f32) -> Transform {
    let x = [172.5, -307.5, 442.5, -172.5, 307.5, -442.5, 172.5][index % 7];
    let z = [847.5, 712.5, 847.5, 847.5, 712.5, 847.5, 982.5][index % 7];
    let place = |time: f32| {
        let away = (time - 3.0).max(0.0);
        Vec3::new(x * (1.0 - 0.55 * smooth(3.0, 15.0, time)), 24.0 + 560.0 * smooth(-0.6, 15.0, time), z + 7.5 * away * away)
    };
    let way = (place(since + 0.1) - place(since - 0.1)).normalize_or(Vec3::Y);
    Transform::from_translation(place(since)).looking_to(way, Vec3::NEG_Z.lerp(Vec3::Y, smooth(3.0, 9.0, since)))
}

/// Everything that drives and flies, and the paints for when the lights are out. `put` puts up a model by its name.
pub(super) fn raise(
    scenery: &mut Scenery,
    commands: &mut Commands,
    mut put: impl FnMut(&mut Scenery, &mut Commands, &str, Goes),
) {
    let paints = ["glass", "lamp"].map(|name| {
        let lit = scenery.workshop.paint(name);
        let out = scenery.workshop.unlit(&lit);
        (lit, out)
    });
    commands.insert_resource(Dark(paints));

    let mut dice = Dice(577);
    let mut car = |scenery: &mut Scenery, commands: &mut Commands, from: Vec3, way: f32, speed: f32, stops: f32| {
        let name = ["car_a", "car_b", "car_c", "car_van", "car_a", "car_c"][(dice.unit() * 5.99) as usize];
        // Some go at once, and others stand until somebody has nearly forgotten them.
        let holds = (from.z - WALL) * 0.4 + 60.0 + dice.unit().powi(3) * 9_000.0;
        put(scenery, commands, name, Goes::Car(Car { from, way, speed, stops, holds, own: dice.spread(1.0) }));
    };
    let mut gaps = Dice(31);
    // Those that wait for the tram, and those that got through before it.
    for (lane, x) in [10.0, 18.0, 26.0].into_iter().enumerate() {
        for place in 0..11 {
            let stop = RAILS + 30.0 + place as f32 * 11.5;
            let from = -590.0 + place as f32 * gaps.range(27.0, 40.0) + lane as f32 * 13.0;
            car(scenery, commands, Vec3::new(x, 0.0, from), -1.0, 17.0, from - stop);
        }
        for place in 0..13 {
            let from = RAILS + 60.0 + place as f32 * gaps.range(40.0, 62.0) + lane as f32 * 17.0;
            car(scenery, commands, Vec3::new(-x, 0.0, from), 1.0, gaps.range(17.0, 19.0), 1.0e6);
        }
    }
    // Along the curb on both sides, but not where another street comes in.
    for side in [-1.0, 1.0] {
        let mut z = -735.0;
        while z < 640.0 {
            z += if gaps.unit() < 0.3 { gaps.range(16.0, 40.0) } else { gaps.range(9.5, 11.5) };
            let across = (z.abs() - CROSSING).rem_euclid(APART);
            if z.abs() < 66.0 || !(28.0..=APART - 28.0).contains(&across) {
                continue;
            }
            car(scenery, commands, Vec3::new(side * 33.5, 0.0, z), -side, 0.0, 0.0);
        }
    }
    for (z, stops, way) in [(RAILS, 6.0, 1.0), (-442.5, -480.0, -1.0), (307.5, 620.0, 1.0), (442.5, -640.0, -1.0)] {
        put(scenery, commands, "street_tram", Goes::Tram { z, stops, way });
    }
    (0..BOATS).for_each(|index| put(scenery, commands, "lifeboat", Goes::Boat(index)));
}

/// Whether a building this far from the hole still has light, so many seconds after the wall broke.
fn has_power(at: Vec3, broke: f32) -> bool {
    let own = (at.x * 0.37 + at.z * 0.11).sin();
    let since = broke - 2.4 - at.distance(Vec3::new(0.0, 0.0, WALL)) / DARKENS - 0.5 * own;
    // It comes back twice for a moment.
    since < 0.0 || (0.12..0.22).contains(&since) || (0.4..0.47).contains(&since)
}

/// How bright the city's own lamp is, where 1 is as always.
fn daylight(broke: f32) -> f32 {
    /// What is left of it.
    const LEFT: f32 = 0.84;
    if broke < 0.0 {
        return 1.0;
    }
    let shudders = ((broke * 31.0).sin() * (broke * 17.3).sin()).abs() * (-broke / 1.3).exp();
    let falls = 1.0 - (1.0 - LEFT) * smooth(0.0, 1.6, broke);
    falls * (1.0 - 0.75 * shudders)
}

/// Puts everything where it is by now, and turns the lights off.
pub fn go_on(
    now: Option<Res<Outrush>>,
    dark: Option<Res<Dark>>,
    mut things: Query<(&Goes, &mut Transform, &mut Visibility)>,
    mut windows: Query<(&Window, &mut MeshMaterial3d<ColonyMaterial>)>,
    mut lamps: Query<(&Daylight, &mut DirectionalLight)>,
) {
    let (Some(now), Some(dark)) = (now, dark) else { return };
    let Some(broke) = now.broke.filter(|_| !things.is_empty()) else { return };
    for (goes, mut place, mut visibility) in &mut things {
        let to = match *goes {
            Goes::Car(car) => car.at(broke, now.blown),
            Goes::Tram { z, stops, way } => tram(z, stops, way, broke, now.blown),
            Goes::Boat(index) => {
                let since = broke - 5.0 - index as f32 * EVERY;
                // The same ones again, for as long as people wait for them.
                Some(since.rem_euclid(EVERY * BOATS as f32))
                    .filter(|at| since > 0.0 && *at < LEAVES)
                    .map(|since| boat(index, since))
            }
        };
        visibility.set_if_neq(if to.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(to) = to {
            place.set_if_neq(to);
        }
    }
    for (daylight_of, mut lamp) in &mut lamps {
        let bright = daylight_of.0 * daylight(broke);
        if lamp.illuminance != bright {
            lamp.illuminance = bright;
        }
    }
    for (window, mut paint) in &mut windows {
        let powered = has_power(window.0, broke);
        for (lit, out) in &dark.0 {
            let (is, wants) = if powered { (out, lit) } else { (lit, out) };
            if paint.0 == *is {
                paint.0 = wants.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cars() -> impl Iterator<Item = Car> {
        [(17.0, 200.0), (18.0, 1.0e6), (0.0, 0.0)].into_iter().flat_map(|(speed, stops)| {
            (0..9).map(move |place| {
                let own = place as f32 / 4.0 - 1.0;
                let from = Vec3::new(own * 34.0, 0.0, -450.0 + 120.0 * place as f32);
                Car { from, way: if place % 2 == 0 { -1.0 } else { 1.0 }, speed, stops, holds: 100.0, own }
            })
        })
    }

    #[test]
    fn cars_stay_on_the_street_until_the_air_takes_them_and_never_jump() {
        for car in cars() {
            let mut last: Option<Vec3> = None;
            for step in 0..60 * 40 {
                let broke = step as f32 / 60.0 - BEFORE;
                let Some(at) = car.at(broke, broke.max(0.0) * 50.0) else { break };
                let at = at.translation;
                assert!(at.is_finite() && at.y >= 0.0, "{car:?}: {at}");
                assert!(broke > 0.0 || at.y == 0.0 && at.x == car.from.x, "{car:?}: {at}");
                assert!(last.is_none_or(|last| last.distance(at) < 3.0), "{car:?} jumps to {at} at {broke}");
                last = Some(at);
            }
            assert!(car.at(60.0, 3_000.0).is_none(), "{car:?} is still there");
            let driven = car.driven(0.0);
            assert!(driven <= car.stops, "{car:?} drove {driven} m");
        }
    }

    #[test]
    fn the_tram_is_in_the_avenue_when_the_wall_goes_and_then_goes_too() {
        let at = |broke: f32| tram(RAILS, 6.0, 1.0, broke, broke.max(0.0) * 50.0).map(|at| at.translation);
        assert_eq!(at(0.0), Some(Vec3::new(6.0, 0.0, RAILS)));
        assert!(at(-12.0).unwrap().x < -150.0 && at(60.0).is_none());
        // The others only stop.
        assert!(tram(307.5, 620.0, 1.0, 100.0, 5_000.0).unwrap().translation.distance(Vec3::new(638.7, 0.0, 307.5)) < 0.1);
    }

    #[test]
    fn lifeboats_leave_upward_and_then_away_from_the_hole() {
        for index in 0..BOATS {
            let [from, soon, last] = [0.0, 3.0, LEAVES].map(|since| boat(index, since).translation);
            assert!(soon.y > from.y + 60.0 && soon.xz().distance(from.xz()) < 20.0, "{from} to {soon}");
            assert!(last.z > 2_000.0 && last.y > 500.0, "{last}");
        }
    }

    #[test]
    fn the_lights_go_out_from_the_hole_on() {
        let out = |z: f32| (0..400).map(|step| step as f32 * 0.1).rfind(|broke| has_power(Vec3::new(105.0, 0.0, z), *broke));
        let times = [-645.0, -240.0, 240.0, 780.0].map(|z| out(z).unwrap());
        assert!(times.is_sorted() && times[0] > 2.0 && times[3] < 22.0, "{times:?}");
    }
}
