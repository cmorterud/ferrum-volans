//! Where the viewer of a replay sits: three ways to look at it, and the keys to go through it with. The camera is around a
//! mech, or where the player's was as they fought, or it flies wherever the viewer wants it to. Pushing a stick or a key to
//! move leaves the first two for the last.

use super::shelf::Shelf;
use super::tape::Tape;
use super::{Leapt, is_on};
use crate::bindings::{Act, Bindings};
use crate::camera::{self, ChaseCamera};
use crate::controls::{self, Controls};
use crate::hands::{Hands, Held};
use crate::roam::{Flight, Orders, rises};
use crate::scene::Sky;
use crate::sim::{PLAYER, Shown, Sim};
use crate::view_tuning::ViewTuning;
use crate::{Draw, menu, panel};
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use mech_sim::TICKS_PER_SECOND;
use std::sync::Arc;

const SECOND: u32 = TICKS_PER_SECOND as u32;
/// Seconds that one press of an arrow goes on or back.
const STEP: u32 = 5;
/// How far around a mech the camera is to begin with, in meters, and the least and most of it.
const FAR: f32 = 62.0;
const REACH: [f32; 2] = [20.0, 400.0];
/// What it looks at there, over the mech's feet.
const CHEST: Vec3 = Vec3::new(0.0, 13.0, 0.0);
/// How much further a turn of the wheel takes it, and a trigger held for a second.
const WHEEL: f32 = 1.12;
const PULL: f32 = 4.0;
/// How far a stick is pushed before the camera leaves the mech.
const LEAVES: f32 = 0.35;
/// How fast it gets from one mech to the next, and back out to its distance once no wall is in the way, per second.
const TURNS_TO: f32 = 6.0;
const BACK_OUT: f32 = 2.5;
/// As steep as it looks down on a mech, and up at it.
const DOWN: f32 = -1.5;
const UP: f32 = 0.5;
/// Seconds that what was just done stays on the screen.
pub const SAYS: f32 = 2.6;

/// Where the picture is taken from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seat {
    #[default]
    Around,
    AsFlown,
    Free,
}

#[derive(Resource)]
pub struct Booth {
    pub seat: Seat,
    /// The mech that it is about.
    pub on: usize,
    /// The moment to go to.
    pub wants: Option<u32>,
    /// What to tell the viewer, and for how much longer.
    pub says: (String, f32),
    /// From where around the mech it looks, how far off it is, and how much of that walls leave.
    yaw: f32,
    pitch: f32,
    far: f32,
    room: f32,
    /// How far it still is from the mech that it goes over to.
    behind: Vec3,
    flight: Flight,
    held: Held,
    /// Which fight all of this is for.
    of: Option<Arc<Tape>>,
}

impl Default for Booth {
    fn default() -> Self {
        Self {
            seat: Seat::default(),
            on: PLAYER,
            wants: None,
            says: default(),
            yaw: 0.0,
            pitch: -0.24,
            far: FAR,
            room: 1.0,
            behind: Vec3::ZERO,
            flight: Flight::default(),
            held: Held::default(),
            of: None,
        }
    }
}

impl Booth {
    pub fn say(&mut self, what: impl Into<String>) {
        self.says = (what.into(), SAYS);
    }

    /// Over to another mech, without a jump.
    fn turn_to(&mut self, mech: usize, shown: &Shown) {
        if let (Some(from), Some(to)) = (shown.0.get(self.on), shown.0.get(mech)) {
            self.behind += from.position - to.position;
        }
        self.on = mech;
    }

    fn sit(&mut self, seat: Seat, camera: &Transform) {
        if seat == Seat::Free && self.seat != Seat::Free {
            self.flight.leaves(camera);
        }
        self.seat = seat;
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Booth>()
        .add_systems(PreUpdate, take_a_seat)
        .add_systems(
            RunFixedMainLoop,
            work.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop)
                .after(controls::read)
                .run_if(is_on.and_then(not(panel::open))),
        )
        .add_systems(Update, see_as_they_did.before(Draw::Mech).run_if(is_on))
        .add_systems(Update, look.in_set(Draw::Camera).run_if(is_on.and_then(not(menu::on_stage))));
}

/// The hands are the viewer's for as long as there is something to view, and then the mech's again.
fn take_a_seat(sim: Res<Sim>, mut booth: ResMut<Booth>, mut controls: ResMut<Controls>) {
    let Some(plays) = &sim.plays else {
        if booth.of.take().is_some() {
            (controls.away, controls.as_flown) = (false, false);
        }
        return;
    };
    if booth.of.as_ref().is_none_or(|of| !Arc::ptr_eq(of, &plays.tape)) {
        // Over the player's shoulder, a little to the side.
        let yaw = f32::from(sim.player().aim_yaw) / 65_536.0 * std::f32::consts::TAU + 0.6;
        *booth = Booth { yaw, of: Some(plays.tape.clone()), wants: booth.wants, ..default() };
    }
    (controls.away, controls.as_flown) = (true, booth.seat == Seat::AsFlown);
}

/// Everything that the hands do.
pub fn work(
    hands: Hands,
    bindings: Res<Bindings>,
    controls: Res<Controls>,
    real: Res<Time<Real>>,
    shown: Res<Shown>,
    camera: Single<&Transform, With<ChaseCamera>>,
    mut shelf: ResMut<Shelf>,
    mut sim: ResMut<Sim>,
    mut booth: ResMut<Booth>,
) {
    let (sim, booth) = (&mut *sim, &mut *booth);
    let (world, now, mechs) = (&sim.world, sim.world.tick, sim.world.mechs.len());
    let Some(plays) = &mut sim.plays else { return };
    if !controls.playing || !plays.is_read() {
        return;
    }
    let seconds = real.delta_secs().min(0.1);
    booth.says.1 = (booth.says.1 - seconds).max(0.0);
    if controls.scripted {
        show_around(booth, now, mechs, &shown);
        return;
    }
    let key = |key: KeyCode| hands.keys.just_pressed(key);
    if hands.tapped(&[KeyCode::Space], &[GamepadButton::South]) {
        // From its end there is nowhere to go on to but the start.
        if plays.stands && now >= plays.until {
            booth.wants = Some(0);
        }
        plays.stands = !plays.stands;
    }
    // Along the fight: some seconds, or to where somebody went down.
    let shift = hands.keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
        || hands.pads.iter().any(|pad| pad.pressed(GamepadButton::LeftTrigger));
    let is = |key, button| i32::from(hands.keys.pressed(key) || hands.pads.iter().any(|pad| pad.pressed(button)));
    let tap = |key, button| i32::from(hands.tapped(&[key], &[button]));
    let (left, right) = ((KeyCode::ArrowLeft, GamepadButton::DPadLeft), (KeyCode::ArrowRight, GamepadButton::DPadRight));
    let tapped = tap(right.0, right.1) - tap(left.0, left.1);
    let steps = booth.held.step(tapped, is(right.0, right.1) - is(left.0, left.1), seconds);
    if steps != 0 && shift && tapped != 0 {
        match plays.next_down(now, steps > 0) {
            Some(at) => booth.wants = Some(at),
            None if steps < 0 => booth.wants = Some(0),
            None => booth.say("Nobody goes down after this"),
        }
    } else if steps != 0 && !shift {
        booth.wants = Some(now.saturating_add_signed(steps * (STEP * SECOND) as i32).min(plays.until));
    }
    if hands.does(&bindings, Act::Restart) {
        (booth.wants, plays.stands) = (Some(0), false);
    }
    let faster = tap(KeyCode::ArrowUp, GamepadButton::DPadUp) - tap(KeyCode::ArrowDown, GamepadButton::DPadDown);
    if faster != 0 {
        plays.faster(faster);
    }
    if key(KeyCode::KeyK) || hands.tapped(&[], &[GamepadButton::RightThumb]) {
        let said = shelf.keep(&plays.tape);
        booth.say(said);
    }
    // Who, and from where.
    if hands.does(&bindings, Act::Target) || hands.tapped(&[], &[GamepadButton::West]) {
        // There is nothing to see of whoever went down and stays down.
        let mut others = (1..mechs).map(|on| (booth.on + on) % mechs);
        if let Some(next) = others.find(|mech| world.mechs[*mech].alive()) {
            booth.turn_to(next, &shown);
        }
        booth.sit(Seat::Around, &camera);
    }
    if hands.tapped(&[KeyCode::Tab], &[GamepadButton::North]) {
        let next = match booth.seat {
            Seat::Around => Seat::AsFlown,
            Seat::AsFlown => Seat::Free,
            Seat::Free => Seat::Around,
        };
        booth.sit(next, &camera);
    } else if controls.fly.0.length() > LEAVES {
        booth.sit(Seat::Free, &camera);
    }
}

/// A scripted run goes from one seat to the next by itself, for whoever looks at its pictures.
fn show_around(booth: &mut Booth, now: u32, mechs: usize, shown: &Shown) {
    /// Ticks in each.
    const EACH: u32 = 5 * SECOND;
    let turn = now / EACH;
    booth.seat = if turn % 3 == 1 { Seat::AsFlown } else { Seat::Around };
    let on = if turn % 3 == 2 { (turn as usize / 3) % (mechs - 1).max(1) + 1 } else { PLAYER };
    if on != booth.on && on < mechs {
        booth.turn_to(on, shown);
    }
    booth.yaw += 0.2 / SECOND as f32;
}

/// The view goes where it went when it was fought, between two ticks as everything else.
fn see_as_they_did(sim: Res<Sim>, fixed: Res<Time<Fixed>>, mut controls: ResMut<Controls>) {
    if !controls.as_flown {
        return;
    }
    let Some(plays) = &sim.plays else { return };
    let last = sim.world.tick.saturating_sub(1);
    let Some(to) = plays.tape.input(last, PLAYER) else { return };
    let from = plays.tape.input(last.saturating_sub(1), PLAYER).unwrap_or(to);
    let part = fixed.overstep_fraction();
    // The short way round.
    let between = |from: i16, turn: i16| (f32::from(from) + f32::from(turn) * part) / 65_536.0 * std::f32::consts::TAU;
    controls.yaw = between(from.yaw as i16, to.yaw.wrapping_sub(from.yaw) as i16);
    controls.pitch = between(from.pitch, to.pitch.wrapping_sub(from.pitch));
}

fn look(
    real: Res<Time<Real>>,
    hands: Hands,
    wheel: Res<AccumulatedMouseScroll>,
    bindings: Res<Bindings>,
    controls: Res<Controls>,
    view: Res<ViewTuning>,
    (sim, shown): (Res<Sim>, Res<Shown>),
    mut leapt: MessageReader<Leapt>,
    mut booth: ResMut<Booth>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let booth = &mut *booth;
    if leapt.read().last().is_some() {
        booth.behind = Vec3::ZERO;
    }
    // The chase camera does that by itself.
    if booth.seat == Seat::AsFlown {
        return;
    }
    let seconds = real.delta_secs().min(0.1);
    let (mut place, mut projection) = camera.into_inner();
    let ((up, hurry), wheel) =
        if controls.playing { (rises(&hands, &bindings, false), wheel.delta.y.clamp(-3.0, 3.0)) } else { default() };
    let world = &sim.world;
    if booth.seat == Seat::Free {
        let orders = Orders { fly: controls.fly, up, hurry, faster: wheel };
        *place = booth.flight.goes(orders, world.arena.half.to_num(), seconds);
    } else {
        let Some(on) = shown.0.get(booth.on) else { return };
        let turn = controls.fly.1;
        booth.yaw += turn.x;
        booth.pitch = (booth.pitch + turn.y).clamp(DOWN, UP);
        booth.far = (booth.far * WHEEL.powf(-wheel) * PULL.powf(up * seconds)).clamp(REACH[0], REACH[1]);
        booth.behind *= (-TURNS_TO * seconds).exp();
        let middle = on.position + CHEST + booth.behind;
        let rotation = Quat::from_euler(EulerRot::YXZ, booth.yaw, booth.pitch, 0.0);
        let mut eye = middle + rotation * Vec3::Z * booth.far;
        if world.arena.space.is_none() {
            // Not under the ground, but along it.
            eye.y = eye.y.max(world.arena.floor.to_num::<f32>() + 2.5);
        }
        let room = camera::free_way(&sim, middle, eye);
        booth.room = if room < booth.room { room } else { room.min(booth.room + BACK_OUT * seconds) };
        eye = middle.lerp(eye, booth.room.max(0.05));
        *place = Transform::from_translation(eye).looking_at(middle, Vec3::Y);
    }
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = view.fov.to_radians();
    }
    sky.translation = place.translation;
}
