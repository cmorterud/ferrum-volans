//! What is seen of two mechs that have launched at each other and won't give way: a camera beside them, the light between them that
//! grows for as long as they hold, the ring that shuts on both, and the blast that ends it. Who wins, the simulation says
//! (`mech_sim::joust`), and how both hold themselves is in the art's stances.

use crate::Draw;
use crate::camera::{self, ChaseCamera, clear_view};
use crate::combat::{Combat, Particle, Quads, spark};
use crate::grab::{CLOSES, HOT, SHUT};
use crate::scene::Sky;
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use crate::{cinema, menu, mission, outrush, roam, strikes};
use bevy::prelude::*;
use mech_art::impacts::Surface;
use mech_art::loose::{Loose, Thing};
use mech_art::scars::{Mark, Scar, Scars};
use mech_sim::{Bind, EventKind, TICKS_PER_SECOND, World};

/// The fire of two launches that meet.
const BURNS: Vec3 = Vec3::new(2.6, 4.2, 7.0);
/// How far over its feet the middle of a mech is, in meters.
const CHEST: Vec3 = Vec3::new(0.0, 10.0, 0.0);
/// From this many ticks before the ring is shut it is time to press, so that a hand that answers to it is there by then.
const HAND: i32 = 12;
/// A press this close to the moment is a good one, in ticks.
const GOOD: i32 = 3;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        watch.in_set(Draw::Camera).after(camera::follow).after(cinema::show).run_if(
            not(menu::on_stage).and_then(not(roam::flying)).and_then(not(mission::outside)).and_then(not(outrush::closing)),
        ),
    )
    .add_systems(Update, (strike, strain).after(Draw::Camera).before(Draw::Effects));
}

/// How much of the ring is still open, from 1 to 0, `ahead` seconds after the last tick.
fn open(world: &World, bind: &Bind, ahead: f32) -> f32 {
    let moves = if world.mechs[PLAYER].grab.still > 0 { 0.0 } else { ahead * TICKS_PER_SECOND as f32 };
    ((bind.left as f32 - moves) / f32::from(bind.whole)).clamp(0.0, 1.0)
}

/// What the pilot has to do about it, and whether at once.
pub fn warning(world: &World) -> Option<(&'static str, bool)> {
    let bind = world.bind(PLAYER)?;
    Some(match bind.pressed {
        None if bind.left <= HAND => ("DASH", true),
        None => ("DASH AS THE RING SHUTS", false),
        Some(off) if off < -GOOD => ("TOO SOON", false),
        Some(_) => return None,
    })
}

/// The ring that shuts on the two of them, `ahead` seconds after the last tick. The thin one stands where it will be shut. Once the
/// player has pressed, it stays where it was then.
pub fn draw_ring(world: &World, shown: &Shown, ahead: f32, view: &Transform, glow: &mut Quads) {
    /// How large it is then, and how much larger when it opens.
    const LEAST: f32 = 8.0;
    const WIDER: f32 = 19.0;
    let Some(bind) = world.bind(PLAYER) else { return };
    let middle = between(shown, PLAYER, bind.with);
    let across = (*view.right(), *view.up());
    if let Some(off) = bind.pressed {
        let size = LEAST + WIDER * (-off as f32 / f32::from(bind.whole)).clamp(0.0, 1.0);
        let (color, half) = if off.abs() <= GOOD { (SHUT, 1.1) } else { (Vec3::splat(0.55), 0.35) };
        glow.ring(middle, across, LEAST, 0.22, (color * 0.4).extend(1.0));
        glow.ring(middle, across, size, half, color.extend(1.0));
        return;
    }
    let (open, now) = (open(world, &bind, ahead), bind.left <= GOOD);
    let color = if now { SHUT } else { CLOSES * (1.0 - 0.6 * open) };
    glow.ring(middle, across, LEAST, if now { 0.5 } else { 0.22 }, (color * 0.6).extend(1.0));
    glow.ring(middle, across, LEAST + WIDER * open, if now { 1.2 } else { 0.45 + 0.5 * (1.0 - open) }, color.extend(1.0));
}

fn between(shown: &Shown, one: usize, other: usize) -> Vec3 {
    (shown.0[one].position + shown.0[other].position) / 2.0 + CHEST
}

/// From where the player's own lock is seen.
struct Seat {
    eye: Vec3,
    at: Vec3,
    /// Seconds that it has been looked at from there, and that it still is once it is over.
    since: f32,
    left: f32,
}

/// Seconds until the camera is there, for how long it stays once it is over, and until it is back.
const COMES: f32 = 0.18;
const STAYS: f32 = 0.24;
const GOES: f32 = 0.36;

impl Seat {
    /// How much of the view is from there, 0 to 1.
    fn share(&self) -> f32 {
        let smooth = |share: f32| {
            let share = share.clamp(0.0, 1.0);
            share * share * (3.0 - 2.0 * share)
        };
        smooth(self.since / COMES) * smooth(1.0 + self.left / GOES)
    }
}

/// A place beside two who stand along `along`, where nothing is in the way: how far to the side and how high.
fn beside(sim: &Sim, middle: Vec3, along: Vec3, near: Vec3) -> Option<Vec3> {
    let right = along.cross(Vec3::Y).normalize_or(Vec3::X);
    // The side that the camera is on already.
    let right = if (near - middle).dot(right) < 0.0 { -right } else { right };
    let floor = sim.world.arena.floor.to_num::<f32>() + 2.5;
    // Low, to look up at them, if there is room for that.
    let places = [(1.0, -5.5), (0.75, -4.0), (1.0, 7.0), (0.7, 12.0)];
    places.iter().flat_map(|(far, up)| [right, -right].map(|side| side * far * AWAY + Vec3::Y * *up)).find_map(|to| {
        let eye = middle + to;
        let to = if sim.in_space() { to } else { eye.with_y(eye.y.max(floor)) - middle };
        // Both of them have to be seen, and still when it has gone round them.
        let sees = |since: f32, who: f32| {
            let at = middle + along.with_y(0.0).normalize_or_zero() * who * 12.0;
            clear_view(sim, at, middle, middle + rounds(to, since))
        };
        [0.0, 1.0].iter().all(|since| [-1.0, 0.0, 1.0].iter().all(|who| sees(*since, *who))).then_some(to)
    })
}

/// How far to the side that is, in meters.
const AWAY: f32 = 48.0;

/// Where the camera is from the two, so many seconds after it set out for `to`: it goes round them, and closer.
fn rounds(to: Vec3, since: f32) -> Vec3 {
    /// How much closer it comes as the ring shuts, and how far it goes round them, in radians a second.
    const CLOSER: f32 = 0.24;
    const ROUND: f32 = 0.2;
    let near = 1.0 - CLOSER * (since / 1.1).min(1.0);
    Quat::from_rotation_y(ROUND * since) * to * Vec3::new(near, 1.0, near)
}

/// The view goes to the side of the two for as long as they hold each other, and comes back as one of them flies off. Nobody can
/// hurt either of them meanwhile. Between walls it stays where it was.
fn watch(
    (time, fixed): (Res<Time>, Res<Time<Fixed>>),
    (sim, shown): (Res<Sim>, Res<Shown>),
    mut seat: Local<Option<Seat>>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    const LENS: f32 = 48.0;
    let seconds = time.delta_secs();
    let (mut camera, mut projection) = camera.into_inner();
    let bind = sim.world.bind(PLAYER);
    let mut force = 1.0;
    if let Some(bind) = bind {
        let middle = between(&shown, PLAYER, bind.with);
        if seat.as_ref().is_none_or(|seat| seat.left < STAYS || seat.at.distance(middle) > 40.0) {
            let along = shown.0[bind.with].position - shown.0[PLAYER].position;
            *seat = beside(&sim, middle, along, camera.translation).map(|eye| Seat { eye, at: middle, since: 0.0, left: STAYS });
        }
        if let Some(seat) = &mut *seat {
            (seat.at, seat.left) = (middle, STAYS);
        }
        force = 0.35 + 0.5 * (1.0 - open(&sim.world, &bind, fixed.overstep_fraction() / TICKS_PER_SECOND as f32));
    }
    let Some(now) = &mut *seat else { return };
    now.since += seconds;
    if bind.is_none() {
        now.left -= seconds;
    }
    let share = now.share();
    if share <= 0.0 && now.since > COMES || sim.world.tick == 0 {
        *seat = None;
        return;
    }
    // A mission's own view comes first.
    if sim.stage.now().is_some() {
        return;
    }
    let eye = now.at + rounds(now.eye, now.since);
    let force = 0.03 * force * force;
    let clock = time.elapsed_secs();
    let shake =
        Quat::from_euler(EulerRot::YXZ, (clock * 67.0).sin() * force, (clock * 83.0).sin() * force, (clock * 59.0).sin() * force);
    let turned = Transform::from_translation(eye).looking_at(now.at + Vec3::Y * 1.5, Vec3::Y).rotation * shake;
    camera.translation = camera.translation.lerp(eye, share);
    camera.rotation = camera.rotation.slerp(turned, share);
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov += (LENS.to_radians() - perspective.fov) * share;
    }
    sky.translation = camera.translation;
}

/// What the ground throws up: its color, and how much of it hides what is behind.
fn dust(surface: Surface) -> (Vec3, f32) {
    match surface {
        Surface::Water => (Vec3::new(0.95, 0.98, 1.0), 0.5),
        Surface::Ice => (Vec3::new(0.78, 0.87, 0.96), 0.45),
        _ => (Vec3::new(0.42, 0.4, 0.37), 0.36),
    }
}

/// The ground under a lock, if it is close enough to feel it.
fn ground(sim: &Sim, middle: Vec3) -> Option<(Surface, Vec3)> {
    strikes::underfoot(sim, middle - CHEST).filter(|(_, at)| middle.y - at.y < 26.0)
}

/// They meet, and it ends.
fn strike(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    mut happened: MessageReader<Happened>,
    (mut combat, mut scars, mut loose): (ResMut<Combat>, ResMut<Scars>, ResMut<Loose>),
) {
    for Happened(event) in happened.read() {
        match event.kind {
            EventKind::HeadOn { at, .. } => {
                let at = vec3(at);
                combat.explode(at, 1.6, BURNS * 0.5);
                combat.surge(at, Vec3::ZERO, 70.0, BURNS, 6.0e8);
            }
            EventKind::Shoved => {
                let Some(shown) = shown.0.get(event.mech) else { continue };
                combat.surge(shown.position + CHEST, Vec3::ZERO, 20.0, BURNS * 0.7, 1.0e8);
            }
            EventKind::SmashedThrough { at, way, .. } => {
                let (at, way) = (vec3(at), vec3(way));
                burst(&sim, at, time.elapsed_secs(), time.elapsed_secs_wrapped(), (&mut combat, &mut scars, &mut loose));
                // All of it goes the way that the loser does.
                combat.surge(at + way * 12.0, way * 130.0, 60.0, HOT, 1.0e8);
                for _ in 0..70 {
                    let away = (way * 1.4 + combat.scatter() * 0.6).normalize_or(way) * (120.0 + 80.0 * combat.dice());
                    let (life, thick) = (0.6 + 0.3 * combat.dice(), 0.5 + 0.2 * combat.dice());
                    combat.add(Particle { drag: 1.2, fall: 30.0, ..spark(at, away, life, thick, HOT * 1.4) });
                }
            }
            EventKind::BlownApart { at, .. } => {
                let at = vec3(at);
                burst(&sim, at, time.elapsed_secs(), time.elapsed_secs_wrapped(), (&mut combat, &mut scars, &mut loose));
                combat.surge(at, Vec3::ZERO, 150.0, HOT, 1.0e8);
            }
            _ => {}
        }
    }
}

/// All that both had put into it goes off at once: light, fire, a ring over the ground, and what that tears out of it.
fn burst(sim: &Sim, at: Vec3, now: f32, clock: f32, (combat, scars, loose): (&mut Combat, &mut Scars, &mut Loose)) {
    const DUSTS: u32 = 26;
    combat.explode(at, 3.6, BURNS * 0.5);
    combat.surge(at, Vec3::ZERO, 105.0, BURNS, 2.0e8);
    for _ in 0..90 {
        let away = combat.scatter().normalize_or(Vec3::Y) * (95.0 + 60.0 * combat.dice());
        let life = 0.6 + 0.3 * combat.dice();
        combat.add(Particle { drag: 1.6, fall: 34.0, ..spark(at, away, life, 0.6, BURNS) });
    }
    combat.flash(at + Vec3::Y * 12.0, Vec3::new(0.7, 0.85, 1.0), 4.0e8, 0.45);
    let Some((surface, under)) = ground(sim, at) else { return };
    let (color, solid) = dust(surface);
    for step in 0..DUSTS {
        let way = Quat::from_rotation_y(step as f32 / DUSTS as f32 * std::f32::consts::TAU) * Vec3::X;
        let velocity = way * (75.0 + 25.0 * combat.dice()) + Vec3::Y * (6.0 + 5.0 * combat.dice());
        let life = 0.9 + 0.4 * combat.dice();
        combat.puff(under + way * 9.0 + Vec3::Y * 2.0, velocity, life, (3.0, 13.0), color, solid);
    }
    if surface == Surface::Water {
        return;
    }
    let seed = 0.5 + 0.49 * combat.scatter().x;
    scars.add(Scar { at: under, out: Vec3::Y, way: Vec3::X, reach: 30.0, mark: Mark::Blast, seed, born: clock });
    let thing = match surface {
        Surface::Ice => Thing::Splinter,
        Surface::Deck => Thing::Chunk,
        _ => Thing::Shard,
    };
    for _ in 0..16 {
        let way = combat.scatter().with_y(0.0).normalize_or(Vec3::X);
        let velocity = way * (30.0 + 25.0 * combat.dice()) + Vec3::Y * (32.0 + 16.0 * combat.dice());
        loose.throw(thing, under + way * 5.0 + Vec3::Y * 1.5, velocity, 1.2 + 0.8 * combat.dice(), surface != Surface::Ice, now);
    }
}

/// For as long as they hold each other: fire that bursts out between them to all sides, brighter and brighter, and what their engines
/// tear up behind them.
fn strain((time, sim, shown): (Res<Time>, Res<Sim>, Res<Shown>), mut combat: ResMut<Combat>, mut owed: Local<f32>) {
    /// Seconds from one handful to the next.
    const EVERY: f32 = 1.0 / 60.0;
    *owed = (*owed + time.delta_secs()).min(0.06);
    let steps = (*owed / EVERY) as u32;
    *owed -= steps as f32 * EVERY;
    if steps == 0 {
        return;
    }
    for (index, mech) in sim.world.mechs.iter().enumerate() {
        let Some(bind) = mech.grab.locked_with().filter(|with| index < *with).and_then(|_| sim.world.bind(index)) else {
            continue;
        };
        let middle = between(&shown, index, bind.with);
        let along = (shown.0[bind.with].position - shown.0[index].position).with_y(0.0).normalize_or(Vec3::X);
        let right = along.cross(Vec3::Y);
        let tight = 1.0 - (bind.left as f32 / f32::from(bind.whole)).clamp(0.0, 1.0);
        let force = 0.45 + 0.75 * tight;
        for step in 0..steps * 12 {
            // Out of the gap between the two, like water between two hands.
            let turn = combat.scatter();
            let away = (right * turn.x + Vec3::Y * turn.y + along * turn.z * 0.22).normalize_or(Vec3::Y);
            let color = if step % 3 == 0 { Vec3::splat(6.0) } else { BURNS };
            let life = 0.3 + 0.14 * combat.dice();
            let velocity = away * (85.0 + 45.0 * combat.dice()) * force;
            combat.add(Particle {
                drag: 1.4,
                fall: 26.0,
                ..spark(middle + away * 2.0, velocity, life, 0.32 + 0.3 * force, color)
            });
        }
        let flickers = 0.9 + 0.2 * combat.dice();
        combat.flash(middle + Vec3::Y * 3.0, Vec3::new(0.55, 0.78, 1.0), 2.6e8 * force * flickers, 0.05);
        let Some((surface, under)) = ground(&sim, middle) else { continue };
        let (color, solid) = dust(surface);
        for way in [along, -along] {
            for _ in 0..steps {
                let velocity = way * (62.0 + 26.0 * combat.dice()) * force
                    + right * 20.0 * combat.scatter().x
                    + Vec3::Y * (4.0 + 7.0 * combat.dice());
                let life = 0.55 + 0.25 * combat.dice();
                combat.puff(under + way * 11.0 + Vec3::Y * 1.5, velocity, life, (2.0, 9.0), color, solid * 0.8);
            }
        }
    }
}

/// The light between two who are locked, `ahead` seconds after the last tick.
pub fn draw_light(world: &World, shown: &Shown, now: f32, view: &Transform, glow: &mut Quads) {
    for (index, mech) in world.mechs.iter().enumerate() {
        let Some(bind) = mech.grab.locked_with().filter(|with| index < *with).and_then(|_| world.bind(index)) else { continue };
        // In front of their arms, or those would hide it.
        let middle = between(shown, index, bind.with);
        let middle = middle + (view.translation - middle).normalize_or(Vec3::Y) * 7.0;
        let tight = 1.0 - (bind.left as f32 / f32::from(bind.whole)).clamp(0.0, 1.0);
        let flickers = 1.0 + 0.12 * (now * 91.0).sin() + 0.08 * (now * 143.0).sin();
        glow.spot(middle, (6.0 + 8.0 * tight) * flickers, view, (BURNS * 0.35 * (0.5 + tight)).extend(1.0));
        glow.spot(middle, (2.0 + 3.0 * tight * tight) * flickers, view, Vec4::new(7.0, 8.0, 9.0, 1.0));
        // A long flare across it, as a lens has with a light like that.
        let long = *view.right() * (14.0 + 34.0 * tight) * flickers;
        let (end, bright) = ((BURNS * 0.02).extend(1.0), (BURNS * 0.5).extend(1.0));
        glow.stripe(middle - long, middle, (0.05, 0.5), (0.05, 0.9), view, (end, bright));
        glow.stripe(middle + long, middle, (0.05, 0.5), (0.05, 0.9), view, (end, bright));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grab;
    use crate::sim::Fight;
    use mech_sim::{Buttons, Fp, Input, Place};

    /// Both wind up a launch and let go at the same time, and then the player presses `off` ticks after the ring is shut.
    fn meet(off: i32) -> (Vec<&'static str>, Vec<EventKind>) {
        let mut tuning = crate::nerve::tuning(true);
        (tuning.grab_on, tuning.joust_on) = (Fp::ONE, Fp::ONE);
        let mut sim = Sim::new(Place::FrozenSea, Fight::Duel, tuning, &[default(); 2]);
        let (mut said, mut ends) = (Vec::new(), Vec::new());
        for _ in 0..900 {
            let world = &sim.world;
            let (me, them) = (world.mechs[0].middle(), world.mechs[1].middle());
            let winds = |mech: &mech_sim::Mech| mech.burn_ticks == 0 && mech.charge < Fp::ONE && !mech.grab.busy();
            let both = winds(&world.mechs[0]) || winds(&world.mechs[1]);
            let presses = world.bind(PLAYER).is_some_and(|bind| bind.left == -off);
            let input = |way: mech_sim::Vec3Fp, dashes: bool| {
                let buttons = if both { Buttons::AFTERBURNER } else { Buttons::default() };
                let buttons = if dashes { Buttons::QUICK_BOOST } else { buttons };
                Input { yaw: mech_sim::math::yaw_of(way.flat()), buttons, ..Input::default() }
            };
            let inputs = [input(them - me, presses), input(me - them, false)];
            sim.world.step(&inputs);
            if let Some((words, _)) = warning(&sim.world)
                && said.last() != Some(&words)
            {
                said.push(words);
            }
            assert_eq!(sim.world.bind(PLAYER).is_some(), sim.world.bind(1).is_some());
            let all = sim.world.events.iter().filter(|event| {
                let ends = matches!(event.kind, EventKind::SmashedThrough { .. } | EventKind::BlownApart { .. });
                assert!(!ends || grab::concerns(event) && grab::shakes(event) == 1.0, "the player feels it whoever wins");
                ends
            });
            ends.extend(all.map(|event| event.kind));
            if !ends.is_empty() {
                break;
            }
        }
        (said, ends)
    }

    #[test]
    fn the_pilot_is_told_when_to_press_and_when_it_was_too_soon() {
        let (said, ends) = meet(0);
        assert_eq!(said, ["DASH AS THE RING SHUTS", "DASH"]);
        assert!(matches!(ends[..], [EventKind::SmashedThrough { other: 1, .. }]), "{ends:?}");
        let (said, ends) = meet(-15);
        assert_eq!(said, ["DASH AS THE RING SHUTS", "TOO SOON"]);
        assert!(matches!(ends[..], [EventKind::SmashedThrough { other: 1, .. }]), "still better than nothing at all: {ends:?}");
    }

    #[test]
    fn the_view_goes_beside_them_and_comes_back() {
        let mut seat = Seat { eye: Vec3::X, at: Vec3::ZERO, since: 0.0, left: STAYS };
        assert_eq!(seat.share(), 0.0);
        seat.since = COMES;
        assert_eq!(seat.share(), 1.0);
        seat.left = 0.0;
        assert_eq!(seat.share(), 1.0, "it sees who flies off");
        seat.left = -GOES;
        assert_eq!(seat.share(), 0.0);
    }

    #[test]
    fn it_looks_from_a_side_where_nothing_is_in_the_way() {
        let sim = Sim::new(Place::FrozenSea, Fight::Duel, crate::nerve::tuning(true), &[default(); 2]);
        let middle = vec3(sim.world.mechs[0].position) + CHEST;
        for near in [Vec3::X, Vec3::NEG_X] {
            let eye = beside(&sim, middle, Vec3::Z, middle + near * 20.0).expect("there is only ice");
            assert!(eye.dot(near) > 20.0 && eye.z.abs() < 0.1, "it stays on the side where it is: {eye}");
            assert!(middle.y + eye.y > sim.world.arena.floor.to_num::<f32>() + 2.0);
        }
    }
}
