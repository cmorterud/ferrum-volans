//! The last duel as it is drawn: tells the art how the fall is going, holds the camera in the moments that nobody has the
//! stick in, throws up the fire as the wreckage and the guns go, and says what the last order asks and what came of it.

use crate::Draw;
use crate::Options;
use crate::aces::billing;
use crate::bindings::{self, Bindings};
use crate::camera::ChaseCamera;
use crate::campaign;
use crate::combat::Combat;
use crate::controls::Controls;
use crate::finish::Finish;
use crate::hud::small;
use crate::letters;
use crate::look::{Look, Style};
use crate::menu::{self, Menu};
use crate::scene::Sky;
use crate::sim::{PLAYER, Shown, Sim, vec3};
use crate::targeting::on_screen;
use crate::view_tuning::ViewTuning;
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    places::karman::{Fall, WIND, flame},
};
use mech_sim::{Ace, Act, Choice, FALL_TURNS, GUNS_GO, HOLDS, OPENS, Plunge, THROWN_APART, TICKS_PER_SECOND, World};
use mech_sound::Sound;
use std::f32::consts::TAU;

/// The middle of play, and of a mech over its feet.
pub const MIDDLE: Vec3 = Vec3::new(0.0, 1_200.0, 0.0);
const CHEST: Vec3 = Vec3::new(0.0, 9.0, 0.0);
/// How fast the air goes by that burns round a mech, in meters a second. It is far less than they fall, so that it
/// shows which way they fly through it.
const STREAMS: f32 = 420.0;
/// Seconds into the first moment that the view goes to the rival, and to the player.
const TO_RIVAL: f32 = 2.4;
pub const TO_PLAYER: f32 = 4.2;
/// The same as the guns are gone: to the player while that happens, and to the rival.
const LIGHTS_UP: f32 = 1.95;
const ANSWERS: f32 = 3.7;
/// Seconds of a moment after which it flies over to where the camera always is.
const HOME: f32 = 0.8;
/// How slow time gets as they come at each other.
const SLOW: f32 = 0.42;
/// Seconds after the answer until the words about how it all ended.
const LANDS: f32 = 21.0;
const LEAVES: f32 = 17.0;
/// How long it takes until the sun is up.
const SUNRISE: f32 = 11.0;

/// How much of the picture's height each of the two bars takes, in percent.
const BARS: f32 = 10.5;

const PALE: Color = Color::srgb(0.88, 0.92, 0.96);
const GOLD: Color = Color::srgb(1.0, 0.78, 0.36);

/// Everything that this says. It stays when the other readouts are put away.
#[derive(Component)]
pub struct Words;

#[derive(Component, Clone, Copy, PartialEq)]
enum Line {
    /// Who that is, and what they say of themselves.
    Name,
    Says,
    /// That they are open, and when to strike in the last pass.
    Open,
    Strike,
    /// What the last order says.
    Order,
    Asks,
    /// Each of the two answers.
    Answer(usize),
    /// What came of it, and what there is to say at the very end.
    Told,
    Last,
    Skip,
}

/// How far the key of an answer has been held.
#[derive(Component)]
struct Held(usize);

#[derive(Component)]
struct Answers;

/// One of the two black bars that say that this is only to be watched, as in `cinema.rs`.
#[derive(Component)]
struct Bar;

/// The ring round the rival: gold while they stand open, and closing in when it is about one strike.
#[derive(Component, Clone, Copy, PartialEq)]
enum Ring {
    Round,
    Closes,
}

/// What is drawn here and isn't in the simulation.
#[derive(Resource)]
struct Embers {
    last_tick: u32,
    /// The tick that each of the wrecks went in.
    went: Vec<Option<u32>>,
    bare: bool,
    /// How much of the sun is up in the end.
    morning: f32,
    /// Seconds since the last blow.
    after: f32,
    /// Blasts that wait for their turn: where, how large, and when.
    blasts: Vec<(Vec3, f32, f32)>,
    /// Whether some of the wreckage has only just gone, which nobody has heard yet.
    breaks: bool,
    slowed: bool,
    dice: Dice,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Embers {
        last_tick: 0,
        went: Vec::new(),
        bare: false,
        morning: 0.0,
        after: 0.0,
        blasts: Vec::new(),
        breaks: false,
        slowed: false,
        dice: Dice(97),
    })
    .init_resource::<Fall>()
    .add_systems(Startup, build)
    .add_systems(Update, tell.before(Draw::Art).before(Draw::Effects))
    .add_systems(Update, face.before(Draw::Camera))
    .add_systems(Update, film.in_set(Draw::Camera).run_if(not(menu::on_stage).and_then(outside)))
    .add_systems(Update, (burst, rub, slow_down).chain().in_set(Draw::Effects))
    .add_systems(Update, (say, ring).in_set(Draw::Hud));
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn over(from: f32, to: f32, x: f32) -> f32 {
    smooth((x - from) / (to - from))
}

/// Whether the camera is not behind the player because of all this.
pub fn is_outside(sim: &Sim) -> bool {
    sim.world.plunge().is_some_and(Plunge::leads) && sim.player().alive()
}

fn outside(sim: Res<Sim>) -> bool {
    is_outside(&sim)
}

/// Whether the rival is worth more to hit now.
pub fn stands_open(world: &World) -> bool {
    let guns = world.plunge().is_some_and(|plunge| plunge.act == Act::Guns);
    guns && world.duel_with().is_some_and(|(rival, _)| world.stands_open(rival))
}

/// Seconds from the end until the words about it, if this is what ends.
pub fn ends(world: &World) -> Option<f32> {
    world.answered().map(|(choice, _)| title(choice))
}

/// The same from the answer to the last words of all.
pub fn title(choice: Choice) -> f32 {
    match choice {
        Choice::PowerDown => LANDS,
        Choice::FlyOn => LEAVES,
    }
}

/// Whether this was the answer, so many seconds ago.
pub fn answered(world: &World, choice: Choice, seconds: f32) -> bool {
    world.answered().is_some_and(|(made, ticks)| made == choice && ticks as f32 >= seconds * TICKS_PER_SECOND as f32)
}

/// Whether this act has been going on for so many seconds.
pub fn is_at(world: &World, act: Act, since: f32) -> bool {
    world.plunge().is_some_and(|plunge| plunge.act == act && seconds(plunge, 0.0) >= since)
}

/// How much their engines burn: nobody's any more once they are told to stop.
pub fn throttle(world: &World) -> f32 {
    match world.answered() {
        Some((Choice::PowerDown, ticks)) => 1.0 - over(0.0, 1.6, ticks as f32 / TICKS_PER_SECOND as f32),
        _ => 1.0,
    }
}

/// How hard the air shakes whoever is in it.
pub fn shakes(world: &World) -> f32 {
    let heat = world.plunge().map_or(0.0, |plunge| plunge.heat.to_num::<f32>());
    0.3 * heat * heat
}

/// Seconds since this act began, as this frame shows it.
fn seconds(plunge: &Plunge, part: f32) -> f32 {
    (plunge.ticks as f32 + part) / TICKS_PER_SECOND as f32
}

fn tell(
    sim: Res<Sim>,
    shown: Res<Shown>,
    fixed: Res<Time<Fixed>>,
    time: Res<Time>,
    fx: Res<Fx>,
    mut embers: ResMut<Embers>,
    mut fall: ResMut<Fall>,
) {
    let world = &sim.world;
    let Some(plunge) = world.plunge() else {
        if fall.there {
            *fall = default();
        }
        return;
    };
    let (tick, part) = (world.tick, fixed.overstep_fraction());
    let embers = &mut *embers;
    let looked = !embers.went.is_empty() && tick >= embers.last_tick;
    if !looked {
        embers.went.clear();
        embers.blasts.clear();
        embers.bare = plunge.is_bare();
    }
    embers.last_tick = tick;
    embers.went.resize(plunge.whole().hulks.len(), None);
    for (index, (went, stands)) in embers.went.iter_mut().zip(plunge.standing()).enumerate() {
        let before = *went;
        // What was gone before anybody looked has been gone for long.
        *went = if stands { None } else { went.or(Some(if looked { tick } else { tick.saturating_sub(36_000) })) };
        if before.is_none() && *went == Some(tick) {
            break_up(plunge, index, fx.now, &mut embers.blasts, &mut embers.dice);
            embers.breaks = true;
        }
    }
    let since = |went: u32| ((tick - went) as f32 + part) / TICKS_PER_SECOND as f32;
    let (heat, passed) = (plunge.heat.to_num::<f32>(), time.delta_secs());
    let ended = plunge.act >= Act::Falls;
    embers.after = if ended { embers.after + passed } else { 0.0 };
    embers.morning = if ended { ((embers.after - 3.0) / SUNRISE).clamp(0.0, 1.0) } else { 0.0 };
    fall.there = true;
    fall.heat = heat;
    fall.over = if ended { 1.0 - heat } else { 0.0 };
    fall.morning = embers.morning;
    fall.low = if ended { 0.8 + 0.2 * embers.morning } else { 0.8 * heat };
    fall.seconds = (tick as f32 + part) / TICKS_PER_SECOND as f32;
    fall.gone = embers.went.iter().map(|went| went.map(since)).collect();
    // Right in front of the camera it is left thin, or the player would see less of the other one for it.
    let own = if plunge.leads() { 0.9 } else { 0.6 };
    fall.flyers = [0, 1].map(|who| match (shown.0.get(who), world.mechs.get(who)) {
        (Some(shown), Some(mech)) if mech.alive() => {
            let wind = WIND.normalize() * STREAMS - shown.velocity;
            (shown.position + CHEST, wind.normalize_or(Vec3::Z), if who == PLAYER { own } else { 0.85 })
        }
        _ => (MIDDLE, Vec3::Z, 0.0),
    });
}

/// A wreck goes up along its whole length.
fn break_up(plunge: &Plunge, index: usize, now: f32, blasts: &mut Vec<(Vec3, f32, f32)>, dice: &mut Dice) {
    let hulk = &plunge.whole().hulks[index];
    let axes = hulk.axes.map(vec3);
    let count = (hulk.blocks.len() * 2).clamp(3, 9);
    for turn in 0..count {
        let block = &hulk.blocks[turn % hulk.blocks.len()];
        let (min, max) = (vec3(block.min), vec3(block.max));
        let own = (min + max) / 2.0 + (max - min) / 2.0 * Vec3::new(dice.spread(0.9), dice.spread(0.9), dice.spread(0.9));
        let at = vec3(hulk.middle) + axes[0] * own.x + axes[1] * own.y + axes[2] * own.z;
        let size = (max - min).length() * dice.range(0.1, 0.24);
        blasts.push((at, size.clamp(12.0, 70.0), now + turn as f32 * 0.06 + dice.range(0.0, 0.12)));
    }
}

/// Keeps the player's view on the rival while somebody else has the stick, so that it is where it should be after that.
fn face(sim: Res<Sim>, shown: Res<Shown>, mut controls: ResMut<Controls>) {
    let Some(plunge) = sim.world.plunge().filter(|plunge| plunge.leads() && plunge.act < Act::Falls) else { return };
    let (Some(me), Some(other)) = (shown.0.first(), shown.0.get(1)) else { return };
    let way = if plunge.act == Act::Pass { -vec3(plunge.line()) } else { other.position - me.position };
    controls.yaw = (-way.x).atan2(-way.z).rem_euclid(TAU);
    controls.pitch = 0.0;
}

/// Somewhere to look from, what at, and how much of it is in the picture from top to bottom, in degrees.
#[derive(Clone, Copy)]
struct Shot {
    from: Vec3,
    to: Vec3,
    wide: f32,
}

impl Shot {
    fn toward(self, other: Self, share: f32) -> Self {
        // It goes by the distance that it looks, so that what is close stays in the picture.
        let ahead = |shot: Self| shot.from + (shot.to - shot.from).normalize_or(Vec3::NEG_Z) * 60.0;
        let to = ahead(self).lerp(ahead(other), share);
        Self { from: self.from.lerp(other.from, share), to, wide: self.wide + (other.wide - self.wide) * share }
    }
}

/// Where the camera always is, for the player to take over.
fn usual(view: &ViewTuning, controls: &Controls, me: Vec3) -> Shot {
    let look = Quat::from_euler(EulerRot::YXZ, controls.yaw, controls.pitch, 0.0);
    let from = me + Vec3::Y * view.camera_up + look * Vec3::new(view.camera_side, 0.0, view.camera_back);
    Shot { from, to: from + look * Vec3::NEG_Z * 60.0, wide: view.fov }
}

/// Which side of the line between the two there is less wreckage on as the guns go, 1 or -1.
fn clearer_side(plunge: &Plunge) -> f32 {
    let side = vec3(plunge.line()).cross(Vec3::Y);
    let lies = plunge.whole().hulks.iter().map(|hulk| (vec3(hulk.middle) - MIDDLE).dot(side)).filter(|off| off.abs() < 420.0);
    if lies.map(|off| off.signum() * (420.0 - off.abs())).sum::<f32>() > 0.0 { -1.0 } else { 1.0 }
}

/// The view at each moment that nobody has the stick in. `line` is the way from the rival to the player.
fn shot(plunge: &Plunge, t: f32, [me, other]: [Vec3; 2], home: Shot, after: f32, answered: Option<(Choice, f32)>) -> Shot {
    let line = {
        let gap = (me - other).with_y(0.0);
        if gap.length() > 1.0 { gap.normalize() } else { Vec3::Z }
    };
    let side = line.cross(Vec3::Y);
    let (whole, last) = match plunge.act {
        Act::Opens => (OPENS, TO_PLAYER),
        Act::Turns => (FALL_TURNS, ANSWERS),
        _ => (0, 0.0),
    };
    let whole = whole as f32 / TICKS_PER_SECOND as f32;
    let comes_home = over(whole - HOME, whole, t);
    match plunge.act {
        // Two sparks over all of that, toward the last of the sun.
        Act::Opens if t < TO_RIVAL => {
            // From where nothing is in the way of either of them, and the sun is right between the two.
            let from = MIDDLE + Vec3::new(0.86, 0.0, 0.51) * (1_090.0 - 34.0 * t) + Vec3::Y * (58.0 - 7.0 * t);
            Shot { from, to: MIDDLE - Vec3::Y * 22.0, wide: 25.0 }
        }
        Act::Opens if t < TO_PLAYER => {
            let t = t - TO_RIVAL;
            // With the last of the sun over one shoulder.
            let from = other + Vec3::new(0.76 - 0.05 * t, -0.03, 0.65 + 0.03 * t) * (44.0 - 4.0 * t) + Vec3::Y * 5.0;
            Shot { from, to: other + CHEST * 0.8, wide: 40.0 }
        }
        Act::Opens => {
            let t = t - last;
            let from = me + line * (30.0 + 9.0 * t) + side * 20.0 + Vec3::Y * 4.0;
            Shot { from, to: me.lerp(other, 0.3) + CHEST, wide: 50.0 }.toward(home, comes_home)
        }
        // Both of them, as what is left round them burns away.
        Act::Turns if t < LIGHTS_UP => {
            // As far off as it takes to have both, from the side with less in the way.
            let (between, gap) = ((me + other) / 2.0 + CHEST, me.distance(other));
            let side = side * clearer_side(plunge);
            let from = between + side * (95.0 + 0.72 * gap - 9.0 * t) - Vec3::Y * 22.0 + line * 0.16 * gap;
            Shot { from, to: between, wide: 50.0 }
        }
        Act::Turns if t < ANSWERS => {
            let t = t - LIGHTS_UP;
            let from = me - line * (31.0 - 2.0 * t) + side * (14.0 - 4.0 * t) + Vec3::Y * (3.0 + 1.5 * t);
            Shot { from, to: me + CHEST, wide: 44.0 }
        }
        Act::Turns => {
            let t = t - last;
            let from = other + line * (36.0 - 3.0 * t) - side * (12.0 - 3.0 * t) + Vec3::Y * 3.0;
            // The player is on the way from there to where the camera always is, so that this ends with a cut.
            if comes_home > 0.0 { home } else { Shot { from, to: other + CHEST * 1.2, wide: 42.0 } }
        }
        // From so far off that they are two sparks again, thrown apart.
        Act::Pass if plunge.ticks < THROWN_APART => {
            let from = MIDDLE + side * (560.0 + 20.0 * t) + Vec3::Y * 90.0;
            Shot { from, to: MIDDLE, wide: 46.0 }
        }
        Act::Pass => {
            let on = plunge.rushes().map_or(0.0, |on| on.to_num::<f32>());
            let from = me + line * (34.0 - 9.0 * on) + side * (17.0 - 5.0 * on) + Vec3::Y * (15.0 - 3.0 * on);
            Shot { from, to: other + CHEST, wide: 60.0 - 14.0 * smooth(on) }
        }
        // Round whoever is left, and further and further off, until the sun comes up behind them.
        _ => {
            let morning = Vec3::new(0.42, -0.05, -0.91).normalize();
            let met = vec3(plunge.line());
            // It comes round from the side that the one who is out of it doesn't fly past on: that is behind the player at
            // first, and then on the side where they met.
            let clear = |turn: f32| (Quat::from_rotation_y(turn) * -morning).dot(met + met.cross(Vec3::Y));
            let start = if clear(1.9) > clear(-1.9) { 1.9 } else { -1.9 };
            let turn = (1.0 - smooth(after / 11.0)) * start;
            let back = Quat::from_rotation_y(turn) * -morning;
            let far = 34.0 + 34.0 * over(1.0, 8.0, after) - 14.0 * over(8.0, 12.0, after);
            let from = me + back * far + Vec3::Y * (2.0 + 7.0 * over(0.0, 8.0, after)) + back.cross(Vec3::Y) * 9.0;
            // They are in the upper half by the time that there is something to read in the lower one.
            let down = 9.0 * over(5.0, 8.5, after);
            let near = Shot { from, to: me + CHEST + morning * 20.0 - Vec3::Y * down, wide: 46.0 };
            match answered {
                // It falls out of the picture, and what is left is the day.
                Some((Choice::PowerDown, since)) => {
                    let sinks = over(2.0, 15.0, since);
                    let rises = Vec3::Y * 120.0 * sinks + back * 60.0 * sinks;
                    Shot { from: near.from + rises, to: near.to + morning * 900.0 * sinks + Vec3::Y * 60.0 * sinks, wide: 46.0 }
                }
                _ => near,
            }
        }
    }
}

fn film(
    (sim, shown, controls): (Res<Sim>, Res<Shown>, Res<Controls>),
    (view, embers): (Res<ViewTuning>, Res<Embers>),
    (fixed, time): (Res<Time<Fixed>>, Res<Time>),
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
    mut stays: Local<Option<Vec3>>,
) {
    let Some(plunge) = sim.world.plunge() else { return };
    let part = fixed.overstep_fraction();
    let me = shown.player().position;
    let other = shown.0.get(1).map_or(me, |other| other.position);
    let answered = sim.world.answered().map(|(choice, ticks)| (choice, (ticks as f32 + part) / TICKS_PER_SECOND as f32));
    // Whoever flies on leaves the camera behind.
    let leaves = answered.is_some_and(|(choice, _)| choice == Choice::FlyOn);
    let seen_from = if leaves { *stays.get_or_insert(me) } else { me };
    if !leaves {
        *stays = None;
    }
    let home = usual(&view, &controls, me);
    let mut shot = shot(plunge, seconds(plunge, part), [seen_from, other], home, embers.after, answered);
    if leaves {
        shot.to = shot.to.lerp(me, over(0.0, 1.5, answered.map_or(0.0, |(_, since)| since)));
    }
    let heat = plunge.heat.to_num::<f32>();
    let force = 0.0035 * view.shake * heat * heat * 46.0 / shot.wide;
    let t = time.elapsed_secs();
    let shake = Quat::from_euler(EulerRot::YXZ, (t * 61.0).sin() * force, (t * 73.0).sin() * force, (t * 47.0).sin() * force);
    let (mut transform, mut projection) = camera.into_inner();
    *transform = Transform::from_translation(shot.from).looking_at(shot.to, Vec3::Y);
    transform.rotation *= shake;
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = shot.wide.to_radians();
    }
    sky.translation = shot.from;
}

/// Time runs slowly as they come at each other, so that there is time to strike.
fn slow_down(
    sim: Res<Sim>,
    options: Res<Options>,
    finish: Res<Finish>,
    mut embers: ResMut<Embers>,
    mut time: ResMut<Time<Virtual>>,
) {
    let rushes = sim.world.plunge().and_then(Plunge::rushes).filter(|_| !options.scripted() || options.finishes);
    if finish.is_shown() {
        // That has a pace of its own, and sees to it that everything is as fast as before in the end.
        embers.slowed = false;
        return;
    }
    if let Some(on) = rushes {
        time.set_relative_speed(1.0 - (1.0 - SLOW) * over(0.3, 0.75, on.to_num()));
        embers.slowed = true;
    } else if std::mem::take(&mut embers.slowed) {
        time.set_relative_speed(1.0);
    }
}

// What burns ------------------------------------------------------------------------------------

/// Whatever is due goes up, and so do the guns when the heat has them.
fn burst(
    (sim, shown, look): (Res<Sim>, Res<Shown>, Res<Look>),
    mut embers: ResMut<Embers>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    (mut combat, mut menu): (ResMut<Combat>, ResMut<Menu>),
) {
    let Some(plunge) = sim.world.plunge() else { return };
    let cues = &mut menu.bypass_change_detection().cues;
    if std::mem::take(&mut embers.breaks) {
        cues.extend([Sound::FuelTank, Sound::Crumple]);
    }
    let (now, art) = (fx.now, look.shown == Style::Art);
    let Embers { blasts, dice, bare, .. } = &mut *embers;
    let wind = WIND.normalize();
    if plunge.is_bare() != std::mem::replace(bare, plunge.is_bare()) && plunge.is_bare() {
        cues.push(Sound::BigBlast);
        for (who, mech) in shown.0.iter().enumerate().take(2) {
            let turn = Quat::from_rotation_y(mech.body_yaw);
            for (index, off) in [(6.5, 8.0, -4.0), (-6.5, 8.0, -4.0), (5.0, 15.5, 2.0), (-5.0, 15.5, 2.0)].into_iter().enumerate()
            {
                let at = mech.position + turn * Vec3::from(off);
                blasts.push((at, dice.range(5.0, 8.0), now + index as f32 * 0.07 + who as f32 * 0.03));
                if art {
                    for _ in 0..7 {
                        let away = wind * dice.range(40.0, 130.0) + dice.ball() * 30.0;
                        loose.throw(Thing::Chunk, at, away, dice.range(0.5, 1.8), true, now);
                    }
                }
            }
            combat.flash(mech.position + CHEST, Vec3::new(1.0, 0.7, 0.4), 6.0e8, 0.5);
        }
    }
    blasts.retain(|&(at, size, when)| {
        if when > now {
            // One from a fight before this one.
            return when < now + 10.0;
        }
        if art {
            fx.explosion(at, size, dice);
        } else {
            combat.explode(at, size / 9.0, Vec3::new(1.0, 0.5, 0.2));
        }
        combat.flash(at, Vec3::new(1.0, 0.6, 0.3), 0.8e6 * size * size, 0.3);
        false
    });
}

/// Sparks stream off both of them, the more the hotter it is, and the guns glow before they go.
fn rub((time, look, sim, shown): (Res<Time>, Res<Look>, Res<Sim>, Res<Shown>), mut embers: ResMut<Embers>, mut fx: ResMut<Fx>) {
    /// Seconds from one glint of a mech far off to the next.
    const GLINTS: f32 = 1.7;
    /// How many a second come off each.
    const SPARKS: f32 = 170.0;
    let Some(plunge) = sim.world.plunge().filter(|_| look.shown == Style::Art) else { return };
    let (heat, now, dice) = (plunge.heat.to_num::<f32>(), fx.now, &mut embers.dice);
    let far = match plunge.act {
        Act::Opens => plunge.ticks as f32 / (TICKS_PER_SECOND as f32) < TO_RIVAL,
        Act::Pass => plunge.ticks < THROWN_APART,
        _ => false,
    };
    if far {
        // Two lights far off, before anybody can see what they are.
        for (who, one) in shown.0.iter().enumerate().take(2) {
            let glint = 0.55 + 0.45 * (now / GLINTS * TAU + who as f32 * 2.0).sin();
            fx.glow(
                one.position + CHEST,
                15.0 + 9.0 * glint,
                [Vec3::new(2.4, 1.0, 0.4), Vec3::new(1.0, 1.6, 2.8)][who] * (0.5 + glint),
            );
        }
    }
    if heat < 0.08 {
        return;
    }
    let color = flame((heat + 0.2).min(1.0)) * 8.0 + Vec3::splat(0.6);
    for (who, one) in shown.0.iter().enumerate().take(2) {
        if !sim.world.mechs[who].alive() {
            continue;
        }
        let wind = (WIND.normalize() * STREAMS - one.velocity).normalize_or(Vec3::Z);
        for _ in 0..(SPARKS * heat * heat * time.delta_secs().min(0.05) + dice.unit()) as usize {
            fx.puff(Puff {
                kind: Kind::Streak,
                born: now,
                life: dice.range(0.2, 0.7),
                at: one.position + CHEST + dice.ball() * Vec3::new(6.0, 9.0, 5.0),
                velocity: one.velocity + wind * dice.range(90.0, 280.0) + dice.ball() * 24.0,
                drag: 0.6,
                size: Vec2::new(0.14, 0.05),
                color: color * dice.range(0.5, 1.2),
                hide: 0.0,
                seed: dice.unit(),
                weight: 0.0,
            });
        }
        // White-hot for a second, and then they are gone.
        let glows = if plunge.act == Act::Turns && plunge.ticks < GUNS_GO {
            over(0.25, 1.0, plunge.ticks as f32 / GUNS_GO as f32)
        } else {
            0.0
        };
        if glows > 0.0 {
            let turn = Quat::from_rotation_y(one.body_yaw);
            for off in [(6.5, 8.0, -5.0), (-6.5, 8.0, -5.0), (5.0, 16.0, 2.0), (-5.0, 16.0, 2.0)] {
                let at = one.position + turn * Vec3::from(off);
                fx.glow(at, 5.0 + 3.0 * dice.unit(), Vec3::new(3.6, 1.5, 0.5) * glows * glows);
            }
        }
    }
}

// What it says ----------------------------------------------------------------------------------

fn build(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let stencil = fonts.add(Font::from_bytes(include_bytes!("../assets/fonts/SairaStencilOne-Regular.ttf").to_vec()));
    let large = |size: f32| {
        let shadow = TextShadow { offset: Vec2::splat(2.0), color: Color::srgba(0.0, 0.0, 0.0, 0.8) };
        (letters::faced(stencil.clone(), size), shadow)
    };
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    let across = |top: f32| Node {
        position_type: PositionType::Absolute,
        top: percent(top),
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(8),
        ..default()
    };
    let middle = || TextLayout::justify(Justify::Center);
    commands.spawn((Words, whole, Visibility::Hidden)).with_children(|all| {
        for (top, bottom) in [(px(0), Val::Auto), (Val::Auto, px(0))] {
            let bar =
                Node { position_type: PositionType::Absolute, top, bottom, width: percent(100), height: percent(0), ..default() };
            all.spawn((Bar, bar, BackgroundColor(Color::BLACK)));
        }
        all.spawn(across(65.0)).with_children(|column| {
            column.spawn((Line::Name, Text::default(), large(58.0), TextColor(PALE)));
            column.spawn((Line::Says, Text::default(), large(27.0), TextColor(PALE)));
        });
        all.spawn(across(15.0)).with_children(|column| {
            column.spawn((Line::Open, Text::default(), small(40.0), TextColor(GOLD)));
        });
        all.spawn(across(70.0)).with_children(|column| {
            column.spawn((Line::Strike, Text::default(), small(44.0), TextColor(PALE)));
        });
        all.spawn((Answers, across(45.0))).with_children(|column| {
            column.spawn((Line::Order, Text::default(), small(18.0), TextColor(GOLD)));
            column.spawn((Line::Asks, Text::default(), small(28.0), TextColor(PALE), middle()));
            let row = Node { column_gap: px(70), margin: UiRect::top(px(26)), ..default() };
            column.spawn(row).with_children(|row| {
                for index in 0..2 {
                    let one = Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(9),
                        ..default()
                    };
                    row.spawn(one).with_children(|one| {
                        one.spawn((Line::Answer(index), Text::default(), small(22.0), TextColor(PALE)));
                        let track = Node { width: px(250), height: px(8), ..default() };
                        let bar = Node { width: percent(0), height: percent(100), ..default() };
                        let color = [Color::srgb(0.42, 0.82, 1.0), Color::srgb(1.0, 0.55, 0.25)][index];
                        one.spawn((track, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6))))
                            .with_children(|track| _ = track.spawn((Held(index), bar, BackgroundColor(color))));
                    });
                }
            });
        });
        all.spawn(across(24.0)).with_children(|column| {
            column.spawn((Line::Told, Text::default(), small(26.0), TextColor(PALE), middle()));
            column.spawn((Line::Last, Text::default(), large(72.0), TextColor(PALE), middle()));
        });
        let corner = Node { position_type: PositionType::Absolute, right: px(26), bottom: px(20), ..default() };
        all.spawn((Line::Skip, corner, Text::default(), small(16.0), TextColor(PALE)));
        for (ring, wide) in [(Ring::Round, 3.0), (Ring::Closes, 2.0)] {
            let node = Node { position_type: PositionType::Absolute, border: UiRect::all(px(wide)), ..default() };
            all.spawn((ring, Node { border_radius: BorderRadius::MAX, ..node }, BorderColor::all(GOLD), Visibility::Hidden));
        }
    });
}

/// What there is to say after the answer, one thing after another: from when to when, in seconds.
fn told(choice: Choice, since: f32) -> (String, f32, String, f32) {
    let shows = |from: f32, to: f32| over(from, from + 1.0, since) * (1.0 - over(to - 1.0, to, since));
    // Everybody whom the war had a name for, and nobody of them is a name in it any more.
    let names: Vec<String> = Ace::ALL
        .iter()
        .filter(|ace| campaign::LIST.iter().any(|(listed, _)| listed == *ace))
        .map(|ace| billing(*ace).name.to_uppercase())
        .chain(["YOU".into()])
        .collect();
    let names: Vec<String> = names.chunks(3).map(|row| row.join("     ")).collect();
    let parts: &[(f32, f32, String)] = &match choice {
        Choice::PowerDown => [
            (1.5, 5.5, "Engines cold. Weapons cold.\nThe air does the rest.".to_string()),
            (6.0, 12.5, format!("ALL PILOTS ACCOUNTED FOR\n\n{}\n\nNobody is wanted for anything today.", names.join("\n"))),
        ],
        Choice::FlyOn => [(1.0, 4.5, "All pilots have powered down.".to_string()), (5.0, 8.5, "All but one.".to_string())],
    };
    let (words, strong) = parts
        .iter()
        .find(|(from, to, _)| (*from..*to).contains(&since))
        .map_or_else(Default::default, |(from, to, words)| (words.clone(), shows(*from, *to)));
    let (from, to) = if choice == Choice::PowerDown { (16.0, LANDS) } else { (12.4, LEAVES) };
    let last = if since > from { "FERRUM VOLANS" } else { "" };
    (words, strong, last.into(), shows(from, to))
}

fn say(
    (sim, options): (Res<Sim>, Res<Options>),
    (controls, bindings): (Res<Controls>, Res<Bindings>),
    fixed: Res<Time<Fixed>>,
    mut all: Single<&mut Visibility, (With<Words>, Without<Answers>)>,
    mut answers: Single<&mut Visibility, (With<Answers>, Without<Words>)>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor, Option<&mut TextShadow>)>,
    mut bars: Query<(&Held, &mut Node), Without<Bar>>,
    mut black: Query<&mut Node, With<Bar>>,
) {
    let plunge = sim.world.plunge().filter(|_| sim.player().alive());
    all.set_if_neq(if plunge.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some(plunge) = plunge else { return };
    let part = fixed.overstep_fraction();
    let t = seconds(plunge, part);
    let names = controls.names(&bindings);
    let ace = sim.world.duel_with().and_then(|(rival, _)| sim.world.rival(rival)).map(|rival| billing(rival.ace));
    let named = if plunge.act == Act::Opens {
        over(TO_RIVAL, TO_RIVAL + 0.3, t) * (1.0 - over(TO_PLAYER - 0.3, TO_PLAYER, t))
    } else {
        0.0
    };
    let watched = match plunge.act {
        Act::Opens => 1.0 - over(-HOME, 0.0, t - OPENS as f32 / TICKS_PER_SECOND as f32),
        Act::Turns => over(0.0, 0.5, t) * (1.0 - over(-HOME, 0.0, t - FALL_TURNS as f32 / TICKS_PER_SECOND as f32)),
        Act::Pass => over(0.0, 0.4, t) * (1.0 - over(1.6, 2.2, t)),
        Act::Falls => over(1.5, 2.5, t),
        Act::Order | Act::Done => 1.0,
        Act::Guns | Act::Blades => 0.0,
    };
    let high = percent(BARS * watched);
    black.iter_mut().filter(|bar| bar.height != high).for_each(|mut bar| bar.height = high);
    let asks = plunge.act == Act::Order;
    answers.set_if_neq(if asks { Visibility::Inherited } else { Visibility::Hidden });
    let ended = sim.world.answered().map(|(choice, ticks)| told(choice, (ticks as f32 + part) / TICKS_PER_SECOND as f32));
    let ended = ended.unwrap_or_default();
    for (line, mut text, mut color, shadow) in &mut lines {
        let (said, shade, strong) = match line {
            Line::Name if named > 0.0 => (ace.as_ref().map_or(String::new(), |ace| ace.name.to_uppercase()), PALE, named),
            Line::Says if named > 0.0 => (ace.as_ref().map_or(String::new(), |ace| ace.line.into()), PALE, named),
            Line::Open if stands_open(&sim.world) => ("OPEN".into(), GOLD, 0.9),
            Line::Strike if plunge.rushes().is_some() && !plunge.struck => {
                let now = plunge.is_the_moment(&sim.world.tuning);
                let strike = names.key(bindings::Act::RightHand);
                if now { (format!("{strike}   STRIKE"), Color::WHITE, 1.0) } else { ("WAIT".into(), GOLD, 0.8) }
            }
            Line::Order if asks => ("TO ALL PILOTS, ON ALL SIDES".into(), GOLD, over(0.2, 1.0, t)),
            Line::Asks if asks => ("This is the last order. Power down your mech.".into(), PALE, over(0.8, 1.8, t)),
            Line::Answer(index) if asks => {
                let act = [bindings::Act::Blade, bindings::Act::Afterburner][*index];
                (format!("hold {}   {}", names.key(act), ["power down", "fly on"][*index]), PALE, over(2.0, 3.0, t))
            }
            Line::Told => (ended.0.clone(), PALE, ended.1),
            Line::Last => (ended.2.clone(), PALE, ended.3),
            Line::Skip if matches!(plunge.act, Act::Opens | Act::Turns | Act::Falls) && !options.scripted() => {
                let from = if plunge.act == Act::Falls { 2.0 } else { 0.7 };
                (format!("{}   skip", names.key(bindings::Act::Jump)), PALE, 0.55 * over(from, from + 0.5, t))
            }
            _ => (String::new(), PALE, 0.0),
        };
        // Not even its shadow stays.
        text.set_if_neq(Text(if strong > 0.0 { said } else { String::new() }));
        if let Some(mut shadow) = shadow {
            shadow.set_if_neq(TextShadow { color: Color::BLACK.with_alpha(0.8 * strong), ..*shadow });
        }
        color.set_if_neq(TextColor(shade.with_alpha(shade.alpha() * strong)));
    }
    for (Held(index), mut bar) in &mut bars {
        let width = percent(100.0 * f32::from(plunge.held[*index]) / f32::from(HOLDS));
        if bar.width != width {
            bar.width = width;
        }
    }
}

fn ring(
    (sim, shown, time): (Res<Sim>, Res<Shown>, Res<Time<Real>>),
    camera: Single<(&Camera, &Transform, &Projection), With<ChaseCamera>>,
    mut rings: Query<(&Ring, &mut Node, &mut BorderColor, &mut Visibility)>,
) {
    let (camera, view, projection) = *camera;
    let plunge = sim.world.plunge();
    let rushes = plunge.filter(|plunge| !plunge.struck).and_then(Plunge::rushes).map(|on| on.to_num::<f32>());
    let open = stands_open(&sim.world);
    let place = shown.0.get(1).map(|other| other.position + CHEST).filter(|_| open || rushes.is_some());
    let at = place.and_then(|place| on_screen(camera, view, place));
    let high = camera.logical_viewport_size().map_or(720.0, |size| size.y);
    let lens = if let Projection::Perspective(lens) = projection { (lens.fov / 2.0).tan() } else { 1.0 };
    let now = plunge.zip(rushes).is_some_and(|(plunge, _)| plunge.is_the_moment(&sim.world.tuning));
    for (ring, mut node, mut border, mut visibility) in &mut rings {
        let Some((place, at)) = place.zip(at).filter(|_| rushes.is_some() || *ring == Ring::Round) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        // A little wider than they are, and never so small that it could be missed.
        let wide = (26.0 / place.distance(view.translation).max(1.0) / lens * high).clamp(64.0_f32.min(0.6 * high), 0.6 * high);
        let wide = match (ring, rushes) {
            // It is on the other one from when it is time to strike.
            (Ring::Closes, Some(on)) => wide * (1.0 + 3.4 * ((0.6 - on) / 0.6).max(0.0)),
            (_, None) => wide * (1.0 + 0.05 * (time.elapsed_secs() * 11.0).sin()),
            _ => wide,
        };
        let to =
            Node { left: px(at.x - wide / 2.0), top: px(at.y - wide / 2.0), width: px(wide), height: px(wide), ..node.clone() };
        node.set_if_neq(to);
        border.set_if_neq(BorderColor::all(if now { Color::WHITE } else { GOLD.with_alpha(0.85) }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::{FALLS, MissionKind, Pilot, Place};

    /// From its start to its end as somebody who plays well flies it.
    fn follow(seed: u32, mut see: impl FnMut(&Sim)) -> Sim {
        let tuning = crate::nerve::tuning(false);
        let mut sim = Sim::new(Place::Karman, Fight::Mission(MissionKind::LastLight), tuning, &[default(); 2]).against(None, 0);
        let mut pilot = Pilot::new(seed);
        while sim.world.mission.as_ref().is_some_and(|mission| mission.outcome.is_none()) && sim.world.tick < 60 * 420 {
            let mut inputs = vec![pilot.think(&sim.world)];
            inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1)));
            sim.world.step(&inputs);
            see(&sim);
        }
        sim
    }

    #[test]
    fn the_camera_is_never_in_a_wreck_nor_in_a_mech() {
        // Which way they go past each other at the end is another one each time, and not every fight gets there.
        let ends: usize = std::thread::scope(|all| {
            assert!(keeps_clear(1, Act::Opens) > 600);
            let all: Vec<_> = (2..10).map(|seed| all.spawn(move || keeps_clear(seed, Act::Falls))).collect();
            all.into_iter().map(|one| usize::from(one.join().unwrap() > 600)).sum()
        });
        assert!(ends >= 3, "only {ends} of 8 were won");
    }

    /// In how many ticks of one fight, from this act on, the camera had to be somewhere.
    fn keeps_clear(seed: u32, first: Act) -> u32 {
        let view = ViewTuning::default();
        let controls = Controls::default();
        let mut seen = 0;
        follow(seed, |sim| {
            let Some(plunge) = sim.world.plunge().filter(|plunge| plunge.leads() && plunge.act >= first) else { return };
            seen += 1;
            let both = [0, 1].map(|who| vec3(sim.world.mechs[who].position));
            let home = usual(&view, &controls, both[0]);
            let t = seconds(plunge, 0.0);
            let shot = shot(plunge, t, both, home, t, None);
            assert!(shot.from.is_finite() && shot.from.distance(shot.to) > 1.0);
            for at in both {
                assert!(shot.from.distance(at + CHEST) > 14.0, "{:?} at {t} of {seed}", plunge.act);
            }
            for hulk in &sim.world.arena.hulks {
                // Not where it would be looked at from the inside.
                let own = shot.from - vec3(hulk.middle);
                let own = Vec3::from(hulk.axes.map(|axis| vec3(axis).dot(own)));
                let inside =
                    |block: &mech_sim::Solid| own.cmpgt(vec3(block.min) - 2.0).all() && own.cmplt(vec3(block.max) + 2.0).all();
                assert!(!hulk.blocks.iter().any(inside), "in {} at {t} of {:?} of {seed}", hulk.name, plunge.act);
            }
        });
        seen
    }

    #[test]
    fn both_answers_have_an_end_of_their_own() {
        for choice in [Choice::PowerDown, Choice::FlyOn] {
            let end = if choice == Choice::PowerDown { LANDS } else { LEAVES };
            let mut said = std::collections::BTreeSet::new();
            for step in 0..=(end * 10.0) as u32 {
                let (words, strong, last, _) = told(choice, step as f32 / 10.0);
                assert!((0.0..=1.0).contains(&strong));
                said.extend([words, last]);
            }
            assert_eq!(said.len(), 4, "{said:?}");
        }
        const { assert!(FALLS > 5 * TICKS_PER_SECOND as u32, "there has to be time to see that it is over") };
    }

    /// Which scripted run to have pictures of: when each act begins, and how it ends.
    #[test]
    #[ignore = "a tool: cargo test -p mech-app scripted_runs_of_the_last_duel -- --ignored --nocapture"]
    fn scripted_runs_of_the_last_duel() {
        std::thread::scope(|all| {
            for thread in 0..4 {
                all.spawn(move || {
                    for run in 0..8 {
                        let mut acts = Vec::new();
                        let sim = follow(run * 4 + thread, |sim| {
                            let act = sim.world.plunge().unwrap().act;
                            if acts.last().is_none_or(|(last, _)| *last != act) {
                                acts.push((act, sim.world.tick));
                            }
                        });
                        let mission = sim.world.mission.as_ref().unwrap();
                        println!("{}: {:?} at {}, {acts:?}", run * 4 + thread, mission.outcome, sim.world.tick);
                    }
                });
            }
        });
    }
}
