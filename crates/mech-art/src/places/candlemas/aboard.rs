//! Who is still on board, and what goes on round the ship: people who run for the lifts behind the glass, lifts that go up
//! full, boats that leave, and the ship that kept this one company and doesn't wait. Then there is the side of the last
//! hall, which comes off.
//!
//! All of it goes by [`Burning::clock`] and by nothing else, so it is the same however often it is looked at.

use super::{Burning, Ship, put};
use crate::{fx::Dice, places::Scenery};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// The floors that people run on, by hall. art/blender/candlemas.py puts them there.
const FLOORS: [&[f32]; 3] = [&[60.0, 74.0, 88.0], &[59.0, 92.0], &[49.0, 84.0]];
/// How far behind the face of the wall they run, at least and at most.
const BEHIND: [[f32; 2]; 3] = [[3.0, 15.0], [2.0, 6.5], [2.0, 6.5]];
/// The landings of the first hall, each from one end to the lifts that it leads to, along z from the hall's middle.
/// What is between them are the shafts.
const LANDINGS: [[f32; 2]; 6] = [[196.0, 116.0], [44.0, 68.0], [44.0, 20.0], [-52.0, -28.0], [-52.0, -76.0], [-196.0, -124.0]];
/// The middle of each of the shafts, along z from the hall's middle. There are two lifts in each, so far from it.
const SHAFTS: [f32; 3] = [92.0, -4.0, -100.0];
const BESIDE: f32 = 10.7;
/// How high the shafts are, and how high a lift is.
const TOP: f32 = 138.0;
const CAB: f32 = 12.0;
/// The one that got stuck, by its number.
const STUCK: usize = 7;

/// How many pieces the side of the last hall comes off in, along the ship, how long each is, and at what height the
/// upper ones begin.
const TORN: usize = 10;
const PIECE: f32 = 34.0;
const SEAM: f32 = 74.0;

/// Somebody who runs, over and over, until their hall has burned for so long.
#[derive(Component)]
pub(super) struct Runner {
    hall: usize,
    from: Vec3,
    to: Vec3,
    /// In m/s, and how far ahead of the clock they are, in metres.
    fast: f32,
    ahead: f32,
    /// How far the hall is gone when they are.
    until: f32,
}

#[derive(Component)]
pub(super) struct Cab {
    index: usize,
    at: Vec3,
    turn: f32,
}

/// A boat that has left. They go one behind the other, and there is always a next one.
#[derive(Component)]
pub(super) struct Pod {
    from: Vec3,
    along: Vec3,
    ahead: f32,
}

#[derive(Component)]
pub(super) struct Escort;

/// A piece of the side: where it is in it, from the stern to the bow, and whether it is one of the upper ones.
#[derive(Component)]
pub(super) struct Side {
    index: usize,
    high: bool,
}

/// What was cut out of the first gate, and a stretch of the line that the blade left in it: how much of it is before this
/// one and with it, from 0 to 1, where it is, and how long.
#[derive(Component)]
pub(super) struct Slab;
/// The gate as it was before that.
#[derive(Component)]
pub(super) struct Whole;
#[derive(Component)]
pub(super) struct Line {
    from: f32,
    to: f32,
    place: Transform,
    long: f32,
}

/// The way in that the rival cuts, from one foot of it to the other, as x and y. art/blender/candlemas.py has the same.
const CUT: [Vec2; 7] = [
    Vec2::new(-13.0, 0.0),
    Vec2::new(-12.0, 20.0),
    Vec2::new(-7.0, 27.0),
    Vec2::new(0.0, 27.5),
    Vec2::new(8.0, 28.0),
    Vec2::new(13.0, 19.0),
    Vec2::new(13.5, 0.0),
];
/// Half the width of a gate.
const DOOR: f32 = 45.0;
/// Seconds in which the blade goes round it, and after which what is inside it is kicked in.
pub const TRACES: [f32; 2] = [0.4, 2.3];
pub const KICKED: f32 = 2.75;
/// Seconds that this flies for before it breaks on the deck.
pub const SLAB_FLIES: f32 = 1.15;

/// Where the blade is in the gate, so many seconds after it began, if it is in it. `gate` is where that is along z.
pub fn cutting(gate: f32, since: f32) -> Option<Vec3> {
    let mut left =
        (since - TRACES[0]) / (TRACES[1] - TRACES[0]) * CUT.windows(2).map(|pair| pair[0].distance(pair[1])).sum::<f32>();
    if left < 0.0 {
        return None;
    }
    for pair in CUT.windows(2) {
        let long = pair[0].distance(pair[1]);
        if left <= long {
            return Some(pair[0].lerp(pair[1], left / long).extend(gate + 5.0));
        }
        left -= long;
    }
    None
}

/// Where the piece that was cut out is, once it has been kicked in.
pub fn slab(gate: f32, since: f32) -> Option<Transform> {
    let past = (since - KICKED).max(0.0);
    if past > SLAB_FLIES {
        return None;
    }
    let at = Vec3::new(9.0 * past, 14.0 + 7.0 * past - 13.0 * past * past, gate + 96.0 * past);
    let turn = Quat::from_scaled_axis(Vec3::new(2.4, 0.5, 0.35) * past);
    Some(Transform { translation: at, rotation: turn, scale: Vec3::ONE })
}

/// How far a boat goes before it is another one's turn.
const FLIES: f32 = 5_200.0;

pub(super) fn board(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, ship: &Ship) {
    let mut dice = Dice(1_907);
    let middle = |hall: usize| (ship.halls[hall].0 + ship.halls[hall].1) / 2.0;
    let mut put_up = |name: &str, with: &dyn Fn(&mut EntityCommands)| {
        put(scenery, commands, parent, name, Transform::default(), |piece| {
            piece.insert(Visibility::Hidden);
            with(piece);
        });
    };
    // Where on each floor somebody runs from and to, along z.
    let mut ways: Vec<(usize, f32, f32)> = Vec::new();
    for (from, to) in LANDINGS.iter().map(|&[from, to]| (middle(0) + from, middle(0) + to)) {
        ways.extend([(0, from, to); 4]);
    }
    for hall in 1..FLOORS.len() {
        // The whole length of it, toward the bow.
        ways.extend([(hall, ship.halls[hall].0 - 4.0, ship.halls[hall].1 + 4.0); 7]);
    }
    for (hall, from, to) in ways {
        for floor in FLOORS[hall] {
            for side in [-1.0, 1.0] {
                let x = side * (ship.wall + dice.range(BEHIND[hall][0], BEHIND[hall][1]));
                let (from, to) = (Vec3::new(x, *floor, from), Vec3::new(x, *floor, to));
                let (fast, ahead, until) = (dice.range(6.0, 9.5), dice.range(0.0, 900.0), dice.range(0.25, 1.3));
                put_up("runner", &|piece| {
                    piece.insert(Runner { hall, from, to, fast, ahead, until });
                });
            }
        }
    }
    let mut index = 0;
    for side in [-1.0, 1.0] {
        for shaft in SHAFTS {
            for beside in [-BESIDE, BESIDE] {
                let at = Vec3::new(side * (ship.wall + 9.0), 0.0, middle(0) + shaft + beside);
                put_up("cab", &|piece| {
                    // Its open side is toward -z.
                    piece.insert(Cab { index, at, turn: side * FRAC_PI_2 });
                });
                index += 1;
            }
        }
    }
    // Rows of them: over the halls, from one side of the ship to the other, and along both sides of the last one.
    let rows = [
        (Vec3::new(-420.0, 60.0, 900.0), Vec3::new(210.0, 62.0, -96.0), 8, 640.0),
        (Vec3::new(-560.0, 40.0, 1_100.0), Vec3::new(-14.0, 16.0, -215.0), 7, 730.0),
        (Vec3::new(470.0, -30.0, 1_250.0), Vec3::new(44.0, 12.0, -210.0), 9, 560.0),
    ];
    for (row, (from, along, count, apart)) in rows.into_iter().enumerate() {
        for number in 0..count {
            // Those that go over the halls do so further and further ahead.
            let off = Vec3::new(dice.spread(70.0), dice.spread(46.0), if row == 0 { number as f32 * -115.0 } else { 0.0 });
            let ahead = number as f32 * apart + dice.spread(90.0) + row as f32 * 210.0;
            put_up("pod", &|piece| {
                piece.insert(Pod { from: from + off, along, ahead });
            });
        }
    }
    put_up("escort", &|piece| {
        piece.insert(Escort);
    });
    let gate = (ship.halls[0].1 + ship.halls[1].0) / 2.0;
    put_up("slab", &|piece| {
        piece.insert(Slab);
    });
    for side in [-1.0, 1.0] {
        put_up("leaf", &|piece| {
            piece.insert((Whole, Transform::from_xyz(side * DOOR / 2.0, 0.0, gate)));
        });
    }
    let whole: f32 = CUT.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let mut done = 0.0;
    for pair in CUT.windows(2) {
        let (long, turn) =
            (pair[0].distance(pair[1]), Quat::from_rotation_arc(Vec3::Y, (pair[1] - pair[0]).normalize().extend(0.0)));
        // Out of both sides of the gate.
        let place = Transform::from_translation(pair[0].extend(gate)).with_rotation(turn).with_scale(Vec3::new(0.8, 1.0, 10.4));
        let (from, to) = (done / whole, (done + long) / whole);
        put_up("spark", &|piece| {
            piece.insert(Line { from, to, place, long });
        });
        done += long;
    }
    for index in 0..TORN {
        for high in [false, true] {
            let name = [["side_low_a", "side_low_b"], ["side_high_a", "side_high_b"]][usize::from(high)]
                [(index + usize::from(high)) % 2];
            put_up(name, &|piece| {
                piece.insert(Side { index, high });
            });
        }
    }
}

type Who<'a> = (Option<&'a Runner>, Option<&'a Cab>, Option<&'a Pod>, Option<&'a Escort>, &'a mut Transform, &'a mut Visibility);

/// Everybody where they are now.
pub(super) fn go_on(
    burning: Res<Burning>,
    views: Query<&GlobalTransform, crate::voyage::Main>,
    mut all: Query<Who, Or<(With<Runner>, With<Cab>, With<Pod>, With<Escort>)>>,
) {
    let clock = burning.clock;
    let eye = views.iter().next().map_or(Vec3::ZERO, GlobalTransform::translation);
    for (runner, cab, pod, escort, mut place, mut visibility) in &mut all {
        let now = if burning.outside.is_some() {
            // From out there none of it could be told from sparks.
            None
        } else if let Some(runner) = runner {
            // Nobody can see them from another hall.
            Some(runner).filter(|runner| (runner.from.z - eye.z).abs() < 460.0).and_then(|runner| runner.at(clock, &burning.gone))
        } else if let Some(cab) = cab {
            cab.at(clock, burning.gone[0])
        } else if let Some(pod) = pod {
            pod.at(clock)
        } else {
            escort.map(|_| leaves(burning.last))
        };
        visibility.set_if_neq(if now.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(now) = now {
            place.set_if_neq(now);
        }
    }
}

impl Runner {
    fn at(&self, clock: f32, gone: &[f32; 4]) -> Option<Transform> {
        let (way, long) = (self.to - self.from, self.from.distance(self.to));
        // Somebody else comes after a while.
        let round = long + 60.0;
        let run = clock * self.fast + self.ahead;
        let on = run.rem_euclid(round);
        if on > long || gone[self.hall] > self.until {
            return None;
        }
        let step = run / 1.15 * PI;
        let at = self.from + way * (on / long) + Vec3::Y * 0.12 * step.sin().abs();
        // The model runs toward +x. Its legs are apart as far as they go, so they swing as it is drawn out and in.
        let turn = Quat::from_rotation_y(if way.z < 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 });
        Some(Transform { translation: at, rotation: turn, scale: Vec3::new(0.35 + 0.65 * step.cos().abs(), 1.0, 1.0) })
    }
}

fn eased(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Cab {
    /// Waits at one of the landings, goes up, and comes back for more.
    fn at(&self, clock: f32, gone: f32) -> Option<Transform> {
        let turn = Quat::from_rotation_y(self.turn);
        if self.index == STUCK {
            // It hangs by one rope, and swings on it.
            let swings = 0.075 + 0.014 * (clock * 1.7).sin();
            let at = self.at + Vec3::Y * 31.0;
            return Some(Transform { translation: at, rotation: turn * Quat::from_rotation_z(swings), scale: Vec3::ONE });
        }
        // The last ones went when the hall was well on fire.
        const ROUND: f32 = 15.0;
        let clock = clock + self.index as f32 * 4.7;
        let part = clock.rem_euclid(ROUND);
        let trip = (clock / ROUND) as usize + self.index;
        let low = FLOORS[0][trip % 3];
        let y = match part {
            _ if part < 5.0 => low,
            _ if part < 10.0 => low + (TOP - low) * eased((part - 5.0) / 5.0),
            _ => FLOORS[0][(trip + 1) % 3] + (TOP - FLOORS[0][(trip + 1) % 3]) * (1.0 - eased((part - 10.5) / 4.5)),
        };
        // Up there it is behind the arches.
        let seen = y < TOP - CAB && (gone < 0.8 || part > 5.0);
        seen.then(|| Transform { translation: self.at + Vec3::Y * y, rotation: turn, scale: Vec3::ONE })
    }
}

impl Pod {
    fn at(&self, clock: f32) -> Option<Transform> {
        let far = (clock * self.along.length() + self.ahead).rem_euclid(FLIES);
        let way = self.along.normalize();
        let at = self.from + way * far;
        // It rolls a little as it goes.
        let up = Quat::from_axis_angle(way, 0.3 * (far * 0.004 + self.ahead).sin()) * Vec3::Y;
        Some(Transform::from_translation(at).looking_to(way, up))
    }
}

/// The other ship: abeam as they come into the last hall, then ahead, and then only its engines are to be seen.
fn leaves(since: f32) -> Transform {
    let way = Vec3::new(0.34, 0.1, -0.93).normalize();
    let far = 9.0 * since + 0.75 * since * since;
    Transform::from_translation(Vec3::new(1_050.0, 95.0, -360.0) + way * far).looking_to(way, Vec3::new(-0.12, 1.0, 0.0))
}

/// Where a piece of the side is, so many seconds after the first of them gave way. It goes from the bow to the stern.
fn flies_off(side: &Side, ship: f32, torn: Option<f32>) -> Option<Transform> {
    let z = ship + (side.index as f32 + 0.5 - TORN as f32 / 2.0) * -PIECE;
    let half = if side.high { (150.0 - SEAM) / 2.0 } else { SEAM / 2.0 };
    let home = Vec3::new(180.0, if side.high { SEAM + half } else { half }, z);
    let turn = Quat::from_rotation_y(FRAC_PI_2);
    let mut dice = Dice((side.index * 2 + usize::from(side.high)) as u32 * 61 + 5);
    let from_bow = (TORN - 1 - side.index) as f32;
    let past = torn.unwrap_or(0.0) - from_bow * 0.13 - if side.high { 0.0 } else { 0.22 } - dice.range(0.0, 0.18);
    if past <= 0.0 {
        return Some(Transform { translation: home, rotation: turn, scale: Vec3::ONE });
    }
    if past > 45.0 {
        return None;
    }
    // It leans out first, and is pushed for as long as there is air behind it.
    let push = dice.range(50.0, 84.0);
    let out = if past < 1.6 { push * past * past / 1.6 } else { push * (2.0 * past - 1.6) };
    let drift = Vec3::new(0.0, dice.range(0.3, 0.75) * if side.high { 1.0 } else { -0.8 }, dice.spread(0.24));
    let spin = Vec3::new(dice.spread(0.12), dice.spread(0.2), if side.high { -0.34 } else { 0.24 } * dice.range(0.6, 1.2));
    let turned = Quat::from_scaled_axis(spin * past * (past / (past + 1.0)));
    let shakes = 0.6 * (past * 40.0).sin() * (1.0 - past).max(0.0);
    let at = home + Vec3::X * out + drift * out + Vec3::new(0.0, shakes, shakes);
    Some(Transform { translation: at, rotation: turned * turn, scale: Vec3::ONE })
}

type Cut<'a> = (Option<&'a Line>, Has<Whole>, &'a mut Transform, &'a mut Visibility);

/// The rival's way in: a line that grows round it, and then what is inside of that comes flying.
pub(super) fn cut_in(
    burning: Res<Burning>,
    alight: Res<super::Alight>,
    mut pieces: Query<Cut, Or<(With<Slab>, With<Whole>, With<Line>)>>,
) {
    let gate = (alight.halls[0].1 + alight.halls[1].0) / 2.0;
    let since = burning.cuts_in.filter(|_| burning.outside.is_none());
    for (line, whole, mut place, mut visibility) in &mut pieces {
        let now = match (since, line) {
            (None, _) => None,
            (Some(since), None) if whole => (since < KICKED).then_some(*place),
            (Some(since), None) => slab(gate, since).filter(|_| since >= KICKED),
            (Some(since), Some(line)) => {
                let done = (since - TRACES[0]) / (TRACES[1] - TRACES[0]);
                let share = ((done - line.from) / (line.to - line.from)).clamp(0.0, 1.0);
                (share > 0.0 && since < KICKED).then(|| {
                    let long = line.long * share;
                    let up = line.place.rotation * Vec3::Y;
                    let scale = line.place.scale.with_y(long);
                    Transform { translation: line.place.translation + up * long / 2.0, scale, ..line.place }
                })
            }
        };
        visibility.set_if_neq(if now.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(now) = now {
            place.set_if_neq(now);
        }
    }
}

/// The side of the last hall comes off.
pub(super) fn tear(
    burning: Res<Burning>,
    alight: Res<super::Alight>,
    mut pieces: Query<(&Side, &mut Transform, &mut Visibility)>,
) {
    let Some((from, to)) = alight.halls.last() else { return };
    for (side, mut place, mut visibility) in &mut pieces {
        let now = flies_off(side, (from + to) / 2.0, burning.torn);
        // From far off the hall has always been without it.
        let now = now.filter(|_| burning.outside.is_none() || burning.torn.is_none());
        visibility.set_if_neq(if now.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(now) = now {
            place.set_if_neq(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_side_is_whole_until_it_comes_off_and_then_all_of_it_goes_out() {
        for index in 0..TORN {
            for high in [false, true] {
                let side = Side { index, high };
                let home = flies_off(&side, -620.0, None).unwrap();
                assert_eq!(flies_off(&side, -620.0, Some(0.0)).unwrap(), home);
                let mut last = home.translation;
                for tick in 0..600 {
                    let at = flies_off(&side, -620.0, Some(tick as f32 / 60.0)).unwrap().translation;
                    assert!(at.distance(last) < 3.6, "{index} {high} jumps at {tick}");
                    last = at;
                }
                assert!(last.x > 380.0, "{index} {high} is still at {last}");
            }
        }
    }

    #[test]
    fn the_blade_goes_all_round_what_is_kicked_in() {
        assert!(cutting(450.0, 0.0).is_none() && cutting(450.0, KICKED).is_none());
        let way: Vec<_> = (0..180).filter_map(|tick| cutting(450.0, tick as f32 / 60.0)).collect();
        assert!(way.len() > 100 && way.windows(2).all(|pair| pair[0].distance(pair[1]) < 1.2));
        assert_eq!(way[0].truncate().round(), CUT[0]);
        assert!(slab(450.0, 0.0).unwrap().translation.z == 450.0 && slab(450.0, KICKED + 1.0).unwrap().translation.z > 500.0);
    }

    #[test]
    fn a_lift_never_jumps_where_it_is_seen() {
        for index in 0..12 {
            let cab = Cab { index, at: Vec3::ZERO, turn: 0.0 };
            let mut last: Option<Vec3> = None;
            for tick in 0..3_000 {
                let now = cab.at(tick as f32 / 60.0, 0.0).map(|place| place.translation);
                if let (Some(last), Some(now)) = (last, now) {
                    assert!(now.distance(last) < 0.6, "{index} at {tick}: {last} {now}");
                }
                last = now;
            }
        }
    }

    #[test]
    fn whoever_runs_stays_on_their_floor() {
        let runner = Runner { hall: 0, from: Vec3::Z * 9.0, to: Vec3::NEG_Z * 9.0, fast: 7.0, ahead: 3.0, until: 0.5 };
        let places: Vec<_> = (0..900).filter_map(|tick| runner.at(tick as f32 / 60.0, &[0.0; 4])).collect();
        assert!(places.len() > 60 && places.iter().all(|at| at.translation.z.abs() <= 9.0 && at.translation.y < 0.13));
        assert!(runner.at(0.0, &[0.6; 4]).is_none());
    }
}
