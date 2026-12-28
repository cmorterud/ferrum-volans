//! Carapace's shell: how its six plates leave its back and come to stand before it, and the wall of light that they hold up
//! between them. The wall is seven thick plates of light that lie over each other like scales. Where a shot lands that one turns
//! white, and the more the wall has taken, the more cracks run through it.

use crate::Draw;
use crate::combat::{self, Combat, Look, Particle, Quads, Sides};
use crate::sim::{Happened, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::mech::{Jet, Mech as Body};
use mech_sim::{EventKind, Mech, Slot};
use std::f32::consts::{PI, TAU};

/// How far from its mech the wall stands, and how high the middle of it is.
const REACH: f32 = 11.0;
const MIDDLE: f32 = 10.3;
/// What the wall bends round is this far behind its mech.
const BEHIND: f32 = 1.4;
/// Seconds that the plates take to get there, and to get back.
const OUT: f32 = 0.24;
const BACK: f32 = 0.75;
/// How far on their way they are when the first light is between them.
const LIGHTS: f32 = 0.7;
/// Where the plates float behind its back, on its right side: upper, middle and lower. As in art/blender/carapace.py.
const SEATS: [Vec3; 3] = [Vec3::new(2.0, 18.0, 5.6), Vec3::new(4.1, 14.5, 5.6), Vec3::new(2.0, 11.0, 5.6)];
/// And where they stand in front: how far round, in degrees, and how high.
const STANDS: [(f32, f32); 3] = [(27.0, 8.4), (55.0, 0.0), (27.0, -8.4)];

pub fn plugin(app: &mut App) {
    app.add_systems(Update, shatter.in_set(Draw::Effects).before(combat::draw));
}

/// Whether this mech has such a shell.
pub(crate) fn has_one(mech: &Mech) -> bool {
    mech.loadout.get(Slot::Torso).id == "carapace_torso"
}

/// Places its plates. `out` is how far they have come, from 0 to 1, and moves on by itself.
pub(crate) fn send(jets: &mut [Jet; 6], out: &mut f32, mech: &Mech, body: &Body, at: Vec3, seconds: f32) {
    let up = mech.guarding().is_some() && mech.alive();
    *out = (*out + if up { seconds / OUT } else { -seconds / BACK }).clamp(0.0, 1.0);
    if *out <= 0.0 {
        *jets = [Jet::Home; 6];
        return;
    }
    let frame = Frame::of(mech, at);
    // Those that have failed come back anyhow, turning over.
    let broken = mech.guard().is_some_and(|hand| mech.weapons[hand.mount()].wait > 0);
    let home = (body.direction("torso", Vec3::Y), body.direction("torso", Vec3::Z));
    let home_turn = Transform::default().looking_to(-home.1, home.0).rotation;
    for (seat, jet) in jets.iter_mut().enumerate() {
        let (row, side) = (seat / 2, if seat % 2 == 0 { 1.0 } else { -1.0 });
        let done = ease((*out * 1.3 - 0.15 * row as f32).clamp(0.0, 1.0));
        let rests = body.point("torso", SEATS[row] * Vec3::new(side, 1.0, 1.0));
        let (from, far, high) = frame.seen(rests);
        // Each goes round its own side, however its mech is turned.
        let from = if from * side < 0.0 { from + TAU * side } else { from };
        let (stands, above) = STANDS[row];
        let swings = (done * PI).sin();
        let round = from.lerp(stands.to_radians() * side, done);
        let there = frame.at(round, far.lerp(REACH + 1.0, done) + 2.4 * swings, high.lerp(MIDDLE + above, done));
        let faces = Transform::default().looking_to(-frame.out(round), Vec3::Y).rotation;
        let tumbles = if broken { Quat::from_rotation_x(side * TAU * done) } else { Quat::IDENTITY };
        *jet = Jet::Away(there, home_turn.slerp(faces, (done * 1.6).min(1.0)) * tumbles, 1.0);
    }
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Where a mech stands and faces: places round it by an angle to the right of straight ahead, a distance and a height.
struct Frame {
    at: Vec3,
    ahead: Vec3,
    right: Vec3,
}

impl Frame {
    fn of(mech: &Mech, at: Vec3) -> Self {
        let ahead = vec3(mech_sim::mech::look(mech.aim_yaw, 0)).normalize_or(Vec3::NEG_Z);
        Self { at: at - ahead * BEHIND, ahead, right: ahead.cross(Vec3::Y) }
    }

    fn out(&self, round: f32) -> Vec3 {
        self.ahead * round.cos() + self.right * round.sin()
    }

    fn at(&self, round: f32, far: f32, high: f32) -> Vec3 {
        self.at + self.out(round) * far + Vec3::Y * high
    }

    fn seen(&self, place: Vec3) -> (f32, f32, f32) {
        let off = place - self.at;
        let (x, z) = (off.dot(self.right), off.dot(self.ahead));
        (x.atan2(z), x.hypot(z), off.y)
    }
}

/// One of the plates of light: how far round its middle is and how high, half its size in degrees and in metres, and how far it
/// stands out from the others.
struct Plate {
    round: f32,
    high: f32,
    wide: f32,
    tall: f32,
    out: f32,
}

const PLATES: [Plate; 7] = [
    Plate { round: -37.0, high: 0.0, wide: 20.0, tall: 3.9, out: 0.0 },
    Plate { round: 37.0, high: 0.0, wide: 20.0, tall: 3.9, out: 0.0 },
    Plate { round: -18.5, high: 5.7, wide: 20.0, tall: 3.9, out: 0.35 },
    Plate { round: 18.5, high: 5.7, wide: 20.0, tall: 3.9, out: 0.35 },
    Plate { round: -18.5, high: -5.7, wide: 20.0, tall: 3.9, out: 0.35 },
    Plate { round: 18.5, high: -5.7, wide: 20.0, tall: 3.9, out: 0.35 },
    // The one in the middle lies on top.
    Plate { round: 0.0, high: 0.0, wide: 21.0, tall: 4.4, out: 0.8 },
];
/// Its outline, across and up, from -1 to 1.
const EDGE: [Vec2; 8] = [
    Vec2::new(-1.0, 0.42),
    Vec2::new(-0.62, 1.0),
    Vec2::new(0.62, 1.0),
    Vec2::new(1.0, 0.42),
    Vec2::new(1.0, -0.42),
    Vec2::new(0.62, -1.0),
    Vec2::new(-0.62, -1.0),
    Vec2::new(-1.0, -0.42),
];

impl Plate {
    fn point(&self, frame: &Frame, on: Vec2, out: f32) -> Vec3 {
        frame.at((self.round + on.x * self.wide).to_radians(), REACH + self.out + out, MIDDLE + self.high + on.y * self.tall)
    }

    /// How far its face stands out there: it rises to a boss in the middle.
    fn face(on: Vec2) -> f32 {
        let far = (on.x.abs()).max(on.y.abs());
        1.35 - (far - 0.1).max(0.0) * 1.2
    }
}

/// How a wall stands: how far it has come up, how much of it is used up, both from 0 to 1, and which way from its mech it was
/// struck, how many seconds ago.
pub(crate) struct Wall<'a> {
    pub up: f32,
    pub worn: f32,
    pub hits: &'a [(Vec3, f32)],
}

/// How far the light between them is up when they have come this far.
pub(crate) fn lit(out: f32) -> f32 {
    ((out - LIGHTS) / (1.0 - LIGHTS)).clamp(0.0, 1.0)
}

pub(crate) fn draw(
    wall: &Wall,
    mech: &Mech,
    at: Vec3,
    hot: Vec3,
    now: f32,
    view: &Transform,
    glow: &mut Quads,
    smoke: &mut Quads,
) {
    /// Seconds that a plate stays white, and that a wave runs on from there.
    const WHITE: f32 = 0.22;
    const WAVE: f32 = 0.5;
    let frame = Frame::of(mech, at);
    let color = hot / hot.max_element().max(0.01);
    // The light is paler where it is dense, and deep in between.
    let (rim_color, deep) = (color.powf(1.7), color.powf(3.0));
    // Which plate each shot has met, and where on it.
    let struck: Vec<_> = wall
        .hits
        .iter()
        .map(|(way, age)| {
            let (round, _, high) = frame.seen(at + Vec3::Y * MIDDLE + *way * REACH);
            let round = round.to_degrees();
            let on = |plate: &Plate| Vec2::new((round - plate.round) / plate.wide, (high - MIDDLE - plate.high) / plate.tall);
            let far = |index: &usize| on(&PLATES[*index]).abs().max_element() - PLATES[*index].out * 0.2;
            let met = (0..PLATES.len()).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(6);
            (met, on(&PLATES[met]).clamp(Vec2::splat(-0.7), Vec2::splat(0.7)), *age, at + Vec3::Y * MIDDLE + *way * REACH)
        })
        .collect();
    // As it is about to fail it flickers.
    let fails = ((wall.worn - 0.7) / 0.3).clamp(0.0, 1.0);
    for (index, plate) in PLATES.iter().enumerate() {
        // From the outside in.
        let up = ((wall.up * 1.8 - if index == 6 { 0.8 } else { 0.25 * (index / 2) as f32 }) / 1.0).clamp(0.0, 1.0);
        if up <= 0.0 {
            continue;
        }
        let seed = index as f32 * 2.7;
        let gutters = 1.0 - fails * 0.55 * (0.5 + 0.5 * ((now * 31.0 + seed).sin() * (now * 17.3 + seed * 3.0).sin()));
        let flash = struck
            .iter()
            .filter(|(met, ..)| *met == index)
            .map(|(_, _, age, _)| (1.0 - age / WHITE).max(0.0))
            .fold(0.0, f32::max);
        let light = |place: Vec3| {
            let waves = struck.iter().map(|(_, _, age, from)| {
                let front = (place.distance(*from) - 34.0 * age) / 1.7;
                (-front * front).exp() * (1.0 - age / WAVE).max(0.0)
            });
            // Slow streaks run up through it.
            let streak = 0.5
                + 0.5
                    * (place.y * 1.1 - now * 3.1 + (place.x + place.z) * 0.6 + seed).sin()
                    * (place.y * 0.37 + now * 1.3 + seed).cos();
            // A whole barrage must not turn all of it white.
            (streak, waves.sum::<f32>().min(0.8))
        };
        let mut face = |inner: (f32, f32), outer: (f32, f32), rim: f32, body: f32, solid: f32| {
            for corner in 0..EDGE.len() {
                let (a, b) = (EDGE[corner], EDGE[(corner + 1) % EDGE.len()]);
                let half = a.midpoint(b);
                for (a, b) in [(a, half), (half, b)] {
                    let spot = |on: Vec2, (scale, out): (f32, f32)| plate.point(&frame, on * scale * (0.3 + 0.7 * up), out);
                    let corners = [spot(a, inner), spot(b, inner), spot(b, outer), spot(a, outer)];
                    let normal = (corners[2] - corners[0]).cross(corners[3] - corners[1]).normalize_or(frame.ahead);
                    let paint = |place: Vec3| {
                        let toward = (view.translation - place).normalize_or(Vec3::Y);
                        // Seen along the light there is more of it to look through.
                        let along = 1.0 - normal.dot(toward).abs();
                        let (streak, wave) = light(place);
                        let rim_light = rim_color * rim * (0.45 + 0.55 * streak + 0.9 * along * along);
                        let body_light = deep * body * (0.6 + 1.3 * streak * streak + 1.5 * along * along);
                        let white = 0.8 * wave * (body * 2.0 + rim).min(1.0) + 0.8 * flash * (body + rim);
                        ((rim_light + body_light) * gutters + (color * 0.7 + 0.3) * white) * up
                    };
                    glow.panel(corners, corners.map(|place| paint(place).extend(1.0)));
                    if solid > 0.0 {
                        // Under the light it is dark glass, so that it stands out before a bright sky as well.
                        smoke.panel(corners, [(deep * 0.16).extend(solid * up); 4]);
                    }
                }
            }
        };
        // Its edge is a bar of its own: a side, a chamfer and a lit groove inside that.
        face((0.98, -0.3), (1.0, -0.05), 0.9, 0.0, 0.3);
        face((1.0, -0.05), (0.95, 0.42), 1.2, 0.0, 0.35);
        face((0.95, 0.42), (0.84, 0.5), 1.7, 0.0, 0.3);
        face((0.84, 0.5), (0.79, 0.3), 2.6, 0.0, 0.0);
        // Then the slope up to the boss, and that.
        face((0.79, 0.3), (0.45, 0.94), 0.0, 0.8, 0.52);
        face((0.45, 0.94), (0.4, 1.16), 1.3, 0.0, 0.2);
        face((0.4, 1.16), (0.01, 1.35), 0.0, 1.0, 0.52);
        crack(plate, index, &frame, wall.worn, color, flash, view, glow, up);
        // The newest are enough of a barrage, and each is fainter for the others.
        let newest = struck.iter().rev().filter(|(met, _, age, _)| *met == index && *age < WHITE);
        let share = 1.0 / (newest.clone().count().max(1) as f32).sqrt();
        for (_, on, age, _) in newest.take(3) {
            let left = (1.0 - age / WHITE).max(0.0) * share;
            let place = plate.point(&frame, *on, Plate::face(*on) + 0.15);
            glow.spot(place, 1.2 + 2.6 * left, view, (color * 0.7 + 0.6).extend(1.0) * left * 1.6);
            star(plate, *on, &frame, left, color, view, glow);
        }
    }
    // Each plate of armor holds its end of it with two thick arms of light.
    let pulse = 0.8 + 0.2 * (now * 11.0).sin();
    for (round, above) in STANDS {
        for side in [1.0, -1.0] {
            let from = frame.at((round * side).to_radians(), REACH + 0.9, MIDDLE + above);
            let ends = if above == 0.0 { [(55.0, 1.2), (55.0, -1.2)] } else { [(33.0, above * 0.94), (22.0, above * 1.05)] };
            for (round, above) in ends {
                let to = frame.at((round * side * 0.93_f32).to_radians(), REACH + 0.5, MIDDLE + above * 0.86);
                let strong = wall.up * pulse * gutter(fails, now, round);
                glow.stripe(
                    from,
                    to,
                    (0.55, 0.3),
                    (0.5, 0.5),
                    view,
                    ((color * 2.6).extend(1.0) * strong, (color * 1.6).extend(1.0) * strong),
                );
            }
        }
    }
}

fn gutter(fails: f32, now: f32, seed: f32) -> f32 {
    1.0 - fails * 0.6 * (0.5 + 0.5 * (now * 37.0 + seed).sin())
}

/// Numbers from 0 to 1 that are always the same.
fn roll(seed: u32) -> f32 {
    (seed.wrapping_mul(2_654_435_769) >> 12 & 0xffff) as f32 / 65_536.0
}

/// Cracks from the middle of where it was struck most, each longer and with more branches as the wall wears out.
#[allow(clippy::too_many_arguments)]
fn crack(
    plate: &Plate,
    index: usize,
    frame: &Frame,
    worn: f32,
    color: Vec3,
    flash: f32,
    view: &Transform,
    glow: &mut Quads,
    up: f32,
) {
    /// Of one plate at the end.
    const MOST: u32 = 9;
    const STEPS: u32 = 5;
    // The one in the middle takes the most.
    let worn = ((worn - 0.06 * (index as f32 * 0.7 % 1.0)) * if index == 6 { 1.15 } else { 1.0 }).clamp(0.0, 1.0);
    let seed = index as u32 * 97 + 13;
    let middle = Vec2::new(roll(seed) - 0.5, roll(seed + 1) - 0.5) * 0.7;
    let bright = (color * 0.6 + 0.75) * (0.8 + 1.6 * flash) * up;
    for line in 0..MOST {
        let long = (worn * 1.5 - line as f32 / MOST as f32 * 0.8).clamp(0.0, 1.0);
        if long < 0.05 {
            continue;
        }
        let mut turn = (line as f32 + 0.6 * roll(seed + 7 + line)) / MOST as f32 * TAU;
        let mut at = middle;
        let mut points = vec![(at, 1.0)];
        for step in 0..STEPS {
            turn += (roll(seed + 31 * line + 5 * step) - 0.5) * 1.5;
            let next = at + Vec2::from_angle(turn) * 0.24 * long * (0.6 + 0.8 * roll(seed + 17 * line + step));
            if next.abs().max_element() > 0.9 {
                break;
            }
            at = next;
            points.push((at, 1.0 - (step + 1) as f32 / (STEPS + 1) as f32));
        }
        let place = |(on, thick): &(Vec2, f32)| {
            let strong = bright * (0.35 + 0.65 * thick);
            (plate.point(frame, *on, Plate::face(*on) + 0.08), 0.05 + 0.13 * thick * (0.5 + worn), strong.extend(1.0))
        };
        glow.band(&points.iter().map(place).collect::<Vec<_>>(), 0.4, view);
    }
}

/// White rays along the face from where a shot has just struck.
fn star(plate: &Plate, on: Vec2, frame: &Frame, left: f32, color: Vec3, view: &Transform, glow: &mut Quads) {
    if left <= 0.0 {
        return;
    }
    let white = (color * 0.4 + 0.9) * 2.4 * left;
    let from = plate.point(frame, on, Plate::face(on) + 0.12);
    for ray in 0..11 {
        let long = (0.35 + 0.5 * roll(ray * 7 + 3)) * (1.3 - 0.6 * left);
        let to = on + Vec2::from_angle(ray as f32 / 11.0 * TAU + 0.4 * roll(ray)) * long;
        let to = plate.point(frame, to, Plate::face(to) + 0.12);
        glow.stripe(from, to, (0.22, 0.03), (0.5, 0.5), view, (white.extend(1.0), (white * 0.3).extend(1.0)));
    }
}

/// Once it has taken all it can, all seven plates fly apart.
fn shatter(mut happened: MessageReader<Happened>, sim: Res<Sim>, shown: Res<Shown>, sides: Sides, mut combat: ResMut<Combat>) {
    for Happened(event) in happened.read() {
        let EventKind::ShieldBroken { mount } = event.kind else { continue };
        let Some(mech) = sim.world.mechs.get(event.mech).filter(|mech| has_one(mech)) else { continue };
        let shown = &shown.0[event.mech];
        let (frame, hot) = (Frame::of(mech, shown.position), sides.of(event.mech, mount.into()).hot);
        for plate in &PLATES {
            for _ in 0..9 {
                let on = Vec2::new(combat.dice() * 1.7 - 0.85, combat.dice() * 1.7 - 0.85);
                let away = frame.out((plate.round + on.x * plate.wide).to_radians());
                let life = 0.35 + 0.45 * combat.dice();
                let velocity = shown.velocity * 0.6 + away * (14.0 + 26.0 * combat.dice()) + combat.scatter() * 13.0;
                combat.add(Particle {
                    at: plate.point(&frame, on, Plate::face(on)),
                    velocity,
                    drag: 1.6,
                    fall: 16.0,
                    age: 0.0,
                    life,
                    from: 0.5,
                    to: 0.08,
                    color: hot * 0.7 + 0.8,
                    solid: 1.0,
                    kind: Look::Spark,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The plates come round the sides of the mech, and never through it.
    #[test]
    fn a_plate_keeps_clear_of_its_mech() {
        let frame = Frame { at: Vec3::ZERO, ahead: Vec3::NEG_Z, right: Vec3::X };
        for (row, (stands, _)) in STANDS.into_iter().enumerate() {
            let (from, far, _) = frame.seen(SEATS[row]);
            assert!(from > 0.0, "it starts on its own side");
            for step in 0..=20 {
                let done = step as f32 / 20.0;
                let far = far.lerp(REACH + 1.0, done) + 2.4 * (done * PI).sin();
                let place = frame.at(from.lerp(stands.to_radians(), done), far, 0.0);
                assert!(place.length() > 5.5, "{row} at {done}: {place}");
            }
        }
    }
}
