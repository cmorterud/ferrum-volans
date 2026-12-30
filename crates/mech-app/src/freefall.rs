//! A drop from orbit, as it is drawn: tells the art how high the player is and what has come apart, puts the flak in
//! the way of the shell, and sets off everything else that goes on round it, from the ships overhead to the shells that
//! come down behind the hills.

use crate::Draw;
use crate::cinema::{Frame, Plays, Scenery, Shot, smooth};
use crate::combat::Combat;
use crate::controls::Controls;
use crate::entrance::RIVAL;
use crate::look::{Look, Style};
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    places::{
        cantonment::{self, Burst, CLOUDS, FALLERS, Plunge, SHIPS},
        fireball::Blast,
        gravamen::Descent,
    },
};
use mech_sim::{COMES_DOWN, Drop, EventKind, FLIES, Flak, Mission, Moment, Objective, Outcome, Ride, TICKS_PER_SECOND, World};
use std::f32::consts::TAU;

/// How far down the view looks in the shell, in radians, and how far once the mech is out of it.
const LOOKS_DOWN: f32 = -1.02;
const LEVELS_AT: f32 = -0.2;
/// Seconds that the view takes to come up.
const LEVELS_IN: f32 = 0.9;
/// Where the carrier's pad is.
const PAD: Vec3 = Vec3::new(0.0, 0.0, -520.0);
/// How far a friend's shell comes down before it opens, and how fast it is.
const OPENS_AT: f32 = 220.0;
const FALLS: f32 = 190.0;
/// Seconds after its end until the words about it.
pub const ENDS: f32 = 6.5;
/// Ticks for which Marrow is looked at on the way out before that.
const SEEN_OFF: u32 = 160;
/// What lights a burst of flak, and a shell that strikes the ground.
const HOT: Vec3 = Vec3::new(1.0, 0.56, 0.24);

#[derive(Resource)]
struct Fall {
    last_tick: u32,
    /// Which of its engines the carrier still had when it left.
    lifters: [bool; 4],
    /// The crash goes on in steps: what goes off, and when.
    blasts: Vec<(Vec3, f32, f32)>,
    /// When the next burst goes off somewhere out there.
    next: f32,
    dice: Dice,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Fall { last_tick: 0, lifters: [true; 4], blasts: Vec::new(), next: 0.0, dice: Dice(131) })
        .init_resource::<Plunge>()
        .add_systems(Update, tell.before(Draw::Art).before(Draw::Effects))
        .add_systems(Update, look_down.before(Draw::Camera))
        .add_systems(Update, (happen, flak, wage_war, go_off).chain().in_set(Draw::Effects).run_if(on_a_drop));
}

fn on_a_drop(sim: Res<Sim>, look: Res<Look>) -> bool {
    sim.world.drop().is_some() && look.shown == Style::Art
}

/// A drop at a moment between two ticks.
struct Now<'a> {
    drop: &'a Drop,
    mission: &'a Mission,
    tick: u32,
    part: f32,
}

impl<'a> Now<'a> {
    fn of(world: &'a World, part: f32) -> Option<Self> {
        Some(Self { drop: world.drop()?, mission: world.mission.as_ref()?, tick: world.tick, part })
    }

    fn clock(&self) -> f32 {
        (self.tick as f32 + self.part) / TICKS_PER_SECOND as f32
    }

    fn since(&self, tick: Option<u32>) -> Option<f32> {
        tick.map(|tick| (self.tick.saturating_sub(tick) as f32 + self.part) / TICKS_PER_SECOND as f32)
    }

    /// How hard the air burns at this height, for whoever falls through it in a shell.
    fn burn(height: f32) -> f32 {
        // It begins far up, is hottest between that and the clouds, and glows on to the end.
        let begins = smooth((9_300.0 - height) / 1_900.0);
        begins * (0.42 + 0.58 * smooth((height - 2_400.0) / 2_400.0))
    }

    /// Where the carrier is from where it stood, and how hard its engines burn.
    fn carrier(&self) -> (Transform, f32) {
        let warms = self.since(self.drop.starts).map_or(0.0, |since| 0.06 + 0.4 * smooth(since / 7.0));
        let Some(flies) = self.since(self.drop.lifts) else {
            // It trembles harder and harder.
            let clock = self.clock();
            let shakes = Vec3::new((clock * 53.0).sin(), (clock * 47.0).sin(), (clock * 61.0).sin()) * 0.16 * warms;
            return (Transform::from_translation(shakes), warms);
        };
        flight(flies)
    }
}

/// The same, so many seconds after it left.
fn flight(flies: f32) -> (Transform, f32) {
    let whole = FLIES as f32 / TICKS_PER_SECOND as f32;
    let share = (flies / whole).min(1.0);
    let down = vec3(COMES_DOWN) - PAD;
    // Up on what it has left, slower and slower, over the gate, and then down on its side.
    let up = 176.0 * (std::f32::consts::PI * share.powf(0.8)).sin().max(0.0) - 14.0 * share;
    let away = down * share.powf(2.1);
    let turn =
        Quat::from_euler(EulerRot::YXZ, 0.5 * smooth(share * 1.2), 0.62 * smooth((share - 0.2) / 0.8), 0.24 * share.powi(2));
    let engines = 1.0 - 0.75 * smooth((share - 0.35) / 0.5);
    // It turns round where it stands.
    let place = Transform::from_translation(PAD + away + Vec3::Y * up) * Transform::from_rotation(turn);
    (place * Transform::from_translation(-PAD), engines)
}

/// What the camera shows of it by itself: the many that fall, the carrier that comes down on the gate and who comes in
/// through the fire, and the first light over what is left.
pub fn shot(world: &World) -> Option<Shot> {
    /// Ticks into its flight that the camera waits for the carrier from.
    const WAITS: u32 = 284;
    let now = Now::of(world, 0.0)?;
    if now.drop.ride == Ride::InTheShell && now.tick < 30 {
        let view = |scenery: &Scenery, since: f32| {
            let me = scenery.shown.player().position;
            // From among the others, with the edge of Earth behind it, and closer and closer.
            let near = smooth(since / 5.6);
            let eye = me + Vec3::new(-150.0, 74.0, 236.0).lerp(Vec3::new(-26.0, 40.0, 74.0), near);
            let at = me + Vec3::new(88.0, -6.0, -130.0).lerp(Vec3::new(6.0, -10.0, -30.0), near);
            Frame { eye, at, lens: 58.0, shakes: 0.25 + 0.2 * near }
        };
        return Some(Shot { name: "the drop", lasts: 5.4, blends: [0.0, 1.5], plays: Plays::HandsOff, view: Box::new(view) });
    }
    if now.mission.outcome == Some(Outcome::Won) {
        // Marrow is seen off first, as any rival is: `entrance.rs`.
        if world.leaves_since(1).is_some_and(|since| since < SEEN_OFF) {
            return None;
        }
        let from = vec3(world.mechs[PLAYER].position);
        let view = move |_: &Scenery, since: f32| {
            let rises = smooth(since / 6.5);
            let eye = from.with_y(0.0) + Vec3::new(-34.0, 24.0, 74.0).lerp(Vec3::new(-70.0, 104.0, 170.0), rises);
            Frame { eye, at: from.lerp(vec3(COMES_DOWN), 0.4) + Vec3::Y * (22.0 + 60.0 * rises), lens: 56.0, shakes: 0.0 }
        };
        return Some(Shot { name: "first light", lasts: 7.8, blends: [1.2, 0.0], plays: Plays::HandsOff, view: Box::new(view) });
    }
    let lifts = now.drop.lifts.filter(|lifts| (WAITS..FLIES).contains(&(now.tick - lifts)))?;
    let begins = (now.tick - lifts) as f32 / TICKS_PER_SECOND as f32;
    let strikes = FLIES as f32 / TICKS_PER_SECOND as f32 - begins;
    let view = move |_: &Scenery, since: f32| {
        // Up at it from inside the gate as it goes over, down with it, and then to who stands in the fire.
        let middle = flight(begins + since).0.transform_point(PAD + Vec3::Y * 50.0);
        let gate = Vec3::new(-40.0, 17.0, -950.0);
        let then = smooth((since - strikes - 0.9) / 1.2);
        let eye = Vec3::new(-150.0, 11.0, -640.0).lerp(Vec3::new(-62.0, 9.0, -745.0), smooth(since / (strikes + 2.6)));
        let past = since - strikes;
        let shakes = if past < 0.0 { 0.3 + 0.3 * since / strikes } else { (-past * 1.1).exp() };
        Frame { eye, at: middle.lerp(gate, then), lens: 66.0 - 24.0 * then, shakes }
    };
    let lasts = strikes + 4.2;
    Some(Shot { name: RIVAL, lasts, blends: [0.0; 2], plays: Plays::HandsOff, view: Box::new(view) })
}

/// Where friends come down, by which of them it is: as light mechs do that come back.
fn lands_at(friend: usize) -> Vec3 {
    Vec3::new((friend % 9) as f32 * 26.0 - 104.0, OPENS_AT, 480.0)
}

fn friends(world: &World, part: f32) -> Vec<Vec3> {
    // Until then they are only kept away.
    let called = world.drop().is_some_and(|drop| drop.alarm.is_some());
    let troops = world.battle.iter().flat_map(|battle| battle.troops.iter().enumerate());
    let coming = troops.filter(|(_, troop)| called && troop.side == 0 && !troop.alive() && troop.down_ticks < 700);
    coming
        .map(|(index, troop)| {
            let left = (f32::from(troop.down_ticks) - part) / TICKS_PER_SECOND as f32;
            lands_at(index) + Vec3::Y * left.max(0.0) * FALLS
        })
        .collect()
}

/// Shells that go off in the clouds: where in kilometres, how wide that is seen, and how bright it is by now.
fn flashes(clock: f32, height: f32) -> [Vec4; 4] {
    let high = smooth((height - CLOUDS) / 5_000.0);
    std::array::from_fn(|slot| {
        let (rate, shift) = (1.15 + 0.17 * slot as f32, slot as f32 * 0.37);
        let count = (clock * rate + shift).floor();
        let since = (clock * rate + shift - count) / rate;
        let mut dice = Dice(count as u32 * 977 + slot as u32 * 131 + 5);
        let turn = dice.unit() * TAU;
        let far = (3.0 + 22.0 * dice.unit()) * (1.0 + 7.0 * high);
        let wide = dice.range(0.9, 2.2) * (1.0 + 6.0 * high);
        // Two flickers, and then it fades.
        let bright = (-since * 7.0).exp() + 0.6 * (-(since - 0.13).abs() * 22.0).exp();
        Vec4::new(turn.sin() * far, wide, turn.cos() * far, bright * dice.range(0.25, 1.0))
    })
}

fn tell(
    sim: Res<Sim>,
    shown: Res<Shown>,
    fixed: Res<Time<Fixed>>,
    mut fall: ResMut<Fall>,
    mut plunge: ResMut<Plunge>,
    mut descent: ResMut<Descent>,
) {
    let world = &sim.world;
    let Some(now) = Now::of(world, fixed.overstep_fraction()) else {
        if plunge.clock > 0.0 {
            (*plunge, *descent) = (Plunge::default(), Descent::default());
        }
        return;
    };
    let fall = &mut *fall;
    if now.tick < fall.last_tick {
        fall.blasts.clear();
    }
    fall.last_tick = now.tick;
    let Now { drop, mission, .. } = now;
    let me = shown.player();
    let height = me.position.y.max(0.0);
    if drop.lifts.is_none() {
        let engines = mission.fixtures.iter().filter(|fixture| fixture.kind == mech_sim::FixtureKind::Lifter);
        fall.lifters.iter_mut().zip(engines).for_each(|(works, engine)| *works = engine.standing());
    }
    let (carrier, engines) = now.carrier();
    // It leans into where it is steered.
    let lean = Quat::from_rotation_z(-me.velocity.x / 620.0) * Quat::from_rotation_x(me.velocity.z / 620.0);
    let turn = lean * Quat::from_rotation_y(now.clock() * 0.12);
    let shell = (drop.ride == Ride::InTheShell).then(|| Transform::from_translation(me.position).with_rotation(turn));
    let burst = now.since(drop.broke).filter(|_| drop.ride != Ride::InTheShell).map(|seconds| {
        let nose = drop.shell.map(|(at, velocity)| vec3(at) + vec3(velocity) * now.part / TICKS_PER_SECOND as f32);
        let from = plunge.burst.map(|burst| burst.from).or(plunge.shell);
        let from = from.unwrap_or(Transform::from_translation(me.position + Vec3::Y * 60.0));
        Burst { seconds, from, nose }
    });
    let crashed = now.since(drop.crashed);
    let won = mission.outcome == Some(Outcome::Won);
    let ended = now.since(won.then_some(mission.ended));
    // The sky is lighter by the time that the carrier burns, and the day begins with the end.
    let day = 0.12 * smooth(now.clock() / 160.0)
        + crashed.map_or(0.0, |since| 0.28 * smooth(since / 40.0))
        + ended.map_or(0.0, |since| 0.6 * smooth(since / 7.0));
    let piece = |(index, flak): (usize, &Flak)| {
        let left = (flak.due as f32 - now.tick as f32 - now.part) / TICKS_PER_SECOND as f32;
        let mut dice = Dice(flak.due * 31 + index as u32);
        // It falls too, but the air holds it back.
        let at = vec3(flak.at) + Vec3::Y * 34.0 * left;
        let turn = Quat::from_axis_angle(dice.ball().normalize_or(Vec3::X), left * dice.range(1.6, 3.4));
        Transform { translation: at, rotation: turn, scale: Vec3::splat(1.25) }
    };
    let burn =
        if drop.ride == Ride::InTheShell || burst.is_some_and(|burst| burst.nose.is_some()) { Now::burn(height) } else { 0.0 };
    *plunge = Plunge {
        height,
        clock: now.clock(),
        shell,
        burst,
        burn,
        carrier,
        engines,
        lifters: fall.lifters,
        crashed,
        alarm: now.since(drop.alarm).filter(|_| ended.is_none()),
        day,
        wrecks: drop.flak.iter().filter(|flak| flak.piece).enumerate().map(piece).collect(),
        friends: friends(world, now.part),
        flashes: flashes(now.clock(), height),
    };
    // The fire that streams past the eye, and the great blast, are as on a ship that falls.
    let fire = if drop.ride == Ride::InTheShell { burn * 0.46 } else { 0.0 };
    descent.gone = if fire > 0.0 { vec![None] } else { Vec::new() };
    descent.height = 350.0 - 270.0 * fire;
    (descent.saved, descent.flyer) = (0.0, None);
    descent.blast = crashed.map(|seconds| Blast { middle: vec3(COMES_DOWN) + Vec3::Y * 20.0, seconds, front: 0.0 });
}

/// The view looks down for as long as there is nothing but the way down, and comes up as the shell goes.
fn look_down(time: Res<Time>, sim: Res<Sim>, mut controls: ResMut<Controls>, mut was: Local<Option<Ride>>) {
    let Some(drop) = sim.world.drop() else {
        *was = None;
        return;
    };
    if was.is_none_or(|was| was != Ride::InTheShell) && drop.ride == Ride::InTheShell {
        controls.pitch = LOOKS_DOWN;
    }
    *was = Some(drop.ride);
    let since = drop.broke.map_or(f32::MAX, |broke| (sim.world.tick - broke) as f32 / TICKS_PER_SECOND as f32);
    if drop.ride != Ride::InTheShell && since < LEVELS_IN && controls.pitch < LEVELS_AT {
        controls.pitch += (LEVELS_AT - controls.pitch) * (1.0 - (-7.0 * time.delta_secs()).exp());
    }
}

/// Seconds from the end to the words about it.
pub fn ends(world: &World) -> Option<f32> {
    let won = world.mission.as_ref()?.outcome == Some(Outcome::Won);
    let exit = if world.comes_and_goes(1) { SEEN_OFF as f32 / TICKS_PER_SECOND as f32 } else { 0.0 };
    world.drop().filter(|_| won).map(|_| ENDS + exit)
}

/// How hard something shakes whoever is at `me`.
pub fn shakes(kind: &EventKind, me: Vec3) -> f32 {
    let near = |at: Vec3, reach: f32| (1.0 - at.distance(me) / reach).max(0.0).sqrt();
    let EventKind::OnTheDrop(moment) = kind else { return 0.0 };
    match moment {
        Moment::Went(flak) => 0.75 * near(vec3(flak.at), 260.0),
        Moment::BrokeOut { .. } => 1.0,
        Moment::ShellStruck { at, .. } => 1.0 * near(vec3(*at), 700.0),
        Moment::CarrierLifts => 0.7,
        Moment::CarrierDown { .. } => 1.0,
        Moment::ShellLost { .. } => 0.4,
        Moment::Alarm | Moment::Wakes | Moment::CarrierStarts => 0.0,
    }
}

/// How the shell and the carrier's engines shake the player for as long as they do.
pub fn rumbles(world: &World) -> f32 {
    let Some(now) = Now::of(world, 0.0) else { return 0.0 };
    let me = vec3(world.mechs[PLAYER].position);
    if now.drop.ride == Ride::InTheShell {
        return 0.2 + 0.16 * Now::burn(me.y);
    }
    let (carrier, engines) = now.carrier();
    let away = carrier.transform_point(PAD).distance(me);
    if now.drop.crashed.is_some() { 0.0 } else { 0.42 * engines * (1.0 - away / 1_100.0).max(0.0) }
}

/// How many of those that were parked are up, while the rest of them is the goal.
pub fn awake(world: &World) -> usize {
    let asks = |mission: &Mission| matches!(mission.goal().map(|goal| goal.objective), Some(Objective::Wreck(_)));
    let troops = world.battle.iter().filter(|_| world.mission.as_ref().is_some_and(asks)).flat_map(|battle| &battle.troops);
    troops.filter(|troop| troop.side == 1 && troop.alive() && !troop.sleeps()).count()
}

/// The parked ones that are nearest, for their marks.
pub fn marks(world: &World, me: Vec3) -> Vec<Vec3> {
    const MOST: usize = 3;
    let troops = world.battle.iter().flat_map(|battle| &battle.troops);
    let asleep = troops.filter(|troop| troop.side == 1 && troop.alive() && troop.sleeps());
    let mut all: Vec<Vec3> = asleep.map(|troop| vec3(troop.position) + Vec3::Y * 9.0).collect();
    all.sort_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
    all.truncate(MOST);
    all
}

/// The blasts of what has just happened.
fn happen(
    mut happened: MessageReader<Happened>,
    time: Res<Time>,
    shown: Res<Shown>,
    mut fall: ResMut<Fall>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
) {
    let clock = time.elapsed_secs();
    let fall = &mut *fall;
    let now = fx.now;
    for Happened(event) in happened.read() {
        let EventKind::OnTheDrop(moment) = event.kind else { continue };
        let dice = &mut fall.dice;
        match moment {
            Moment::Went(flak) if !flak.piece => {
                let (at, reach) = (vec3(flak.at), flak.reach.to_num::<f32>());
                fx.explosion(at, reach * 0.85, dice);
                combat.flash(at, HOT, 4.0e5 * reach * reach, 0.3);
            }
            Moment::Went(_) => {}
            Moment::ShellLost { at } => {
                let at = vec3(at);
                fx.explosion(at, 90.0, dice);
                combat.flash(at, HOT, 2.5e9, 0.5);
            }
            Moment::BrokeOut { well } => {
                let at = shown.player().position + Vec3::Y * 9.0;
                // Bolts all round, and then it is torn open by the wind.
                for index in 0..18 {
                    let turn = index as f32 / 18.0 * TAU;
                    let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                    let puff = Puff {
                        kind: Kind::Fire,
                        born: now,
                        life: dice.range(0.25, 0.5),
                        at: at + out * 10.0 + Vec3::Y * dice.spread(9.0),
                        velocity: out * dice.range(50.0, 110.0) + Vec3::Y * dice.range(10.0, 60.0),
                        drag: 2.0,
                        size: Vec2::new(3.0, 13.0),
                        color: Vec3::splat(1.3),
                        hide: 0.5,
                        seed: dice.unit(),
                        weight: 0.0,
                    };
                    fx.puff(puff);
                    loose.throw(Thing::Shard, at + out * 9.0, out * dice.range(40.0, 90.0), dice.range(0.8, 2.4), true, now);
                }
                combat.flash(at, Vec3::new(1.0, 0.8, 0.6), if well { 9.0e9 } else { 4.0e9 }, 0.35);
            }
            Moment::ShellStruck { at, reach } => {
                let (at, reach) = (vec3(at), reach.to_num::<f32>());
                for (size, high) in [(1.1, 0.1), (0.75, 0.5), (0.55, 0.9)] {
                    fx.explosion(at + Vec3::Y * reach * high, reach * size, dice);
                }
                for index in 0..34 {
                    let turn = index as f32 / 34.0 * TAU + dice.spread(0.1);
                    let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                    let speed = dice.range(60.0, 150.0);
                    // What it digs up, and a wave of snow that runs out along the ground.
                    let away = out * speed + Vec3::Y * dice.range(40.0, 110.0);
                    loose.throw(Thing::Chunk, at + out * 12.0, away, dice.range(1.5, 5.0), index % 3 == 0, now);
                    fx.puff(Puff {
                        kind: Kind::Smoke,
                        born: now,
                        life: dice.range(1.4, 2.8),
                        at: at + out * 20.0 + Vec3::Y * 5.0,
                        velocity: out * speed * 1.3 + Vec3::Y * dice.range(2.0, 12.0),
                        drag: 1.1,
                        size: Vec2::new(14.0, 52.0),
                        color: Vec3::new(0.3, 0.32, 0.37),
                        hide: 0.75,
                        seed: dice.unit(),
                        weight: 0.0,
                    });
                }
                combat.flash(at + Vec3::Y * 20.0, HOT, 2.0e10, 0.7);
            }
            Moment::CarrierLifts => {
                // What held it down, and the snow under it.
                for index in 0..40 {
                    let turn = index as f32 / 40.0 * TAU;
                    let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                    fx.puff(Puff {
                        kind: Kind::Smoke,
                        born: now + dice.range(0.0, 0.8),
                        life: dice.range(1.6, 3.4),
                        at: PAD + out * dice.range(60.0, 150.0) + Vec3::Y * 6.0,
                        velocity: out * dice.range(60.0, 130.0) + Vec3::Y * dice.range(2.0, 16.0),
                        drag: 0.8,
                        size: Vec2::new(20.0, 74.0),
                        color: Vec3::new(0.34, 0.33, 0.35),
                        hide: 0.6,
                        seed: dice.unit(),
                        weight: 0.0,
                    });
                }
            }
            Moment::CarrierDown { at } => {
                let at = vec3(at);
                combat.flash(at + Vec3::Y * 60.0, HOT, 9.0e10, 2.2);
                for index in 0..16 {
                    let off = Vec3::new(dice.spread(230.0), dice.range(8.0, 90.0), dice.spread(90.0));
                    fall.blasts.push((at + off, dice.range(60.0, 130.0), clock + index as f32 * 0.21));
                }
                for _ in 0..40 {
                    let away = dice.ball() * Vec3::new(130.0, 60.0, 130.0) + Vec3::new(0.0, 90.0, 90.0);
                    loose.throw(Thing::Chunk, at + Vec3::Y * 30.0, away, dice.range(3.0, 11.0), true, now);
                }
            }
            Moment::Alarm | Moment::Wakes | Moment::CarrierStarts => {}
        }
    }
}

/// What is in the way of the shell: a mark round where each of them goes off that closes in, and the shell itself on its
/// way up to there.
fn flak(sim: Res<Sim>, fixed: Res<Time<Fixed>>, shown: Res<Shown>, mut fall: ResMut<Fall>, mut fx: ResMut<Fx>) {
    /// How many pieces a mark is drawn in.
    const PIECES: usize = 20;
    let Some(now) = Now::of(&sim.world, fixed.overstep_fraction()) else { return };
    let me = shown.player().position;
    for flak in &now.drop.flak {
        let at = vec3(flak.at);
        let left = (flak.due as f32 - now.tick as f32 - now.part) / TICKS_PER_SECOND as f32;
        let whole = (flak.due - flak.born).max(1) as f32 / TICKS_PER_SECOND as f32;
        let share = (1.0 - left / whole).clamp(0.0, 1.0);
        let reach = flak.reach.to_num::<f32>();
        if flak.piece {
            let hot = Vec3::new(3.0, 1.1, 0.25);
            let at = at + Vec3::Y * 34.0 * left;
            fx.glow(at, 34.0, hot * 0.5);
            fx.streak(at + Vec3::Y * 150.0, at, 9.0, hot);
            continue;
        }
        // Brighter when it is close, and white in the end.
        let near = 1.0 - ((me.y - at.y).abs() / 700.0).clamp(0.0, 1.0);
        let inside = me.xz().distance(at.xz()) < reach + 8.0;
        let color = Vec3::new(3.4, 0.62, 0.16).lerp(Vec3::new(6.0, 3.4, 1.4), near * near) * (0.16 + 0.42 * share);
        let color = if inside { color * 1.7 } else { color };
        let round = |turn: f32, radius: f32| at + Vec3::new(turn.cos(), 0.0, turn.sin()) * radius;
        let turned = share * 1.3;
        for piece in 0..PIECES {
            let turn = |step: f32| (piece as f32 + step) / PIECES as f32 * TAU + turned;
            fx.streak(round(turn(0.0), reach), round(turn(0.72), reach), 1.9, color);
        }
        // A smaller one that grows to the size of the first.
        for piece in 0..PIECES / 2 {
            let turn = |step: f32| (piece as f32 + step) / PIECES as f32 * 2.0 * TAU - turned;
            fx.streak(round(turn(0.0), reach * share), round(turn(0.4), reach * share), 1.2, color * 0.7);
        }
        fx.glow(at, reach * (0.7 + 0.5 * share), color * 0.12);
        // It comes up from the ground, slower and slower.
        let below = 1_500.0 * (left / whole).powf(1.4);
        let from = at - Vec3::Y * below;
        fx.streak(from - Vec3::Y * (50.0 + below * 0.14), from, 3.2, Vec3::new(7.0, 4.6, 2.2));
        fx.glow(from, 16.0, Vec3::new(4.0, 2.2, 0.9));
    }
    // Sparks off the shell.
    let burn = if now.drop.ride == Ride::InTheShell { Now::burn(me.y) } else { 0.0 };
    let (dice, born) = (&mut fall.dice, fx.now);
    for _ in 0..(burn * 3.0 + dice.unit()) as usize {
        let turn = dice.unit() * TAU;
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        fx.puff(Puff {
            kind: Kind::Streak,
            born,
            life: dice.range(0.2, 0.6),
            at: me + out * 9.0 - Vec3::Y * dice.range(3.0, 11.0),
            velocity: shown.player().velocity + Vec3::Y * dice.range(120.0, 260.0) + out * dice.range(4.0, 40.0),
            drag: 0.6,
            size: Vec2::new(0.3, 0.08),
            color: Vec3::new(9.0, 3.4, 0.8) * dice.range(0.5, 1.2),
            hide: 0.0,
            seed: dice.unit(),
            weight: 0.0,
        });
    }
}

/// Batteries beyond the hills that shoot at whatever comes down: where each stands.
const BATTERIES: [Vec3; 7] = [
    Vec3::new(-3_100.0, 20.0, -2_900.0),
    Vec3::new(2_700.0, 20.0, -4_200.0),
    Vec3::new(5_400.0, 20.0, -800.0),
    Vec3::new(-5_800.0, 20.0, 900.0),
    Vec3::new(-900.0, 20.0, -6_400.0),
    Vec3::new(3_400.0, 20.0, 4_100.0),
    Vec3::new(-3_900.0, 20.0, 4_800.0),
];

/// Everybody else's war: the ships over the clouds, what goes off among those that fall, batteries that shoot at them,
/// and what comes down behind the hills.
fn wage_war(
    time: Res<Time>,
    plunge: Res<Plunge>,
    shown: Res<Shown>,
    mut fall: ResMut<Fall>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
) {
    let (clock, seconds) = (plunge.clock, time.delta_secs());
    let (me, dice) = (shown.player().position, &mut fall.dice);
    let above = plunge.height > CLOUDS;
    if above {
        // Beams from ship to ship, each for a moment.
        for shot in 0..9 {
            let (rate, shift) = (0.9 + 0.11 * shot as f32, shot as f32 * 0.31);
            let count = (clock * rate + shift).floor();
            let since = (clock * rate + shift - count) / rate;
            let mut dice = Dice(count as u32 * 613 + shot as u32 * 71 + 3);
            let (from, to) = ((dice.unit() * SHIPS.len() as f32) as usize, (dice.unit() * SHIPS.len() as f32) as usize);
            if from == to || since > 0.42 {
                continue;
            }
            let [a, b] = [from, to].map(|ship| SHIPS[ship % SHIPS.len()].0 + dice.ball() * 90.0);
            let strong = (1.0 - since / 0.42).powi(2);
            let color = if shot % 2 == 0 { Vec3::new(1.4, 3.4, 6.0) } else { Vec3::new(6.0, 1.9, 0.7) };
            fx.streak(a, b, 9.0 + 10.0 * strong, color * strong * 1.6);
            fx.glow(b, 260.0, color * strong);
        }
    } else {
        for (index, battery) in BATTERIES.iter().enumerate() {
            let mut dice = Dice(index as u32 * 389 + 11);
            // A few seconds of fire, and then a rest.
            for shot in 0..14 {
                let (rate, shift) = (0.33, shot as f32 / 14.0 * 0.34 + dice.unit() * 0.02 + index as f32 * 0.21);
                let count = (clock * rate + shift).floor();
                let since = (clock * rate + shift - count) / rate;
                let mut way = Dice(count as u32 * 31 + index as u32);
                let way =
                    Vec3::new(way.spread(0.55), 1.0, way.spread(0.55)) + Vec3::new(dice.spread(0.05), 0.0, dice.spread(0.05));
                let (near, far) = (since * 900.0, since * 900.0 + 70.0);
                if near < 2_700.0 {
                    let fade = 1.0 - near / 2_700.0;
                    let way = way.normalize();
                    fx.streak(*battery + way * near, *battery + way * far, 5.0, Vec3::new(5.0, 2.2, 0.7) * fade);
                }
            }
        }
        // Where one of the others comes down, the sky is lit for a while.
        for index in 0..FALLERS {
            let (at, struck) = cantonment::faller(index, clock);
            if !(0.0..2.6).contains(&struck) {
                continue;
            }
            let far = at.distance(me);
            let glow = (1.0 - struck / 2.6).powi(2);
            fx.glow(at + Vec3::Y * (40.0 + 60.0 * struck), 180.0 + 0.055 * far + 130.0 * struck, Vec3::new(3.4, 1.5, 0.5) * glow);
            if struck < seconds && far < 4_200.0 {
                fx.explosion(at + Vec3::Y * 40.0, 170.0, dice);
                combat.flash(at + Vec3::Y * 90.0, HOT, 1.2e10, 0.6);
            }
        }
    }
    // What goes off among those that fall, up to where the clouds are.
    if fall.next <= time.elapsed_secs() && plunge.height > 1_200.0 {
        fall.next = time.elapsed_secs() + fall.dice.range(0.05, 0.16);
        let dice = &mut fall.dice;
        let turn = dice.unit() * TAU;
        let far = dice.range(420.0, 3_400.0);
        let at = Vec3::new(me.x + turn.sin() * far, me.y - dice.range(200.0, 1_900.0), me.z + turn.cos() * far);
        let size = dice.range(50.0, 120.0) * (1.0 + far / 3_000.0);
        let born = fx.now;
        let puff = |kind, life, size, color, hide| Puff {
            kind,
            born,
            life,
            at,
            velocity: Vec3::ZERO,
            drag: 0.0,
            size,
            color,
            hide,
            seed: far.fract(),
            weight: 0.0,
        };
        fx.puff(puff(Kind::Glow, 0.3, Vec2::new(size * 2.4, size), Vec3::new(5.0, 2.7, 1.1), 0.0));
        fx.puff(puff(Kind::Fire, 0.7, Vec2::new(size * 0.4, size), Vec3::ONE, 0.8));
        fx.puff(puff(Kind::Smoke, 3.0, Vec2::new(size * 0.6, size * 1.3), Vec3::splat(0.045), 0.6));
    }
}

/// What was set to go off later does. And the wreck of the carrier burns.
fn go_off(
    time: Res<Time>,
    plunge: Res<Plunge>,
    mut fall: ResMut<Fall>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
    mut owed: Local<f32>,
) {
    let now = time.elapsed_secs();
    let Fall { blasts, dice, .. } = &mut *fall;
    blasts.retain(|(at, size, when)| {
        if *when > now {
            return true;
        }
        fx.explosion(*at, *size, dice);
        combat.flash(*at, HOT, 7.0e5 * size * size, 0.5);
        false
    });
    let Some(since) = plunge.crashed.filter(|since| *since > 2.0) else { return };
    /// How many flames and clouds a second come off it.
    const RATE: f32 = 13.0;
    *owed = (*owed + time.delta_secs() * RATE).min(3.0);
    let born = fx.now;
    let middle = vec3(COMES_DOWN);
    while *owed >= 1.0 {
        *owed -= 1.0;
        let smoke = dice.unit() < 0.45;
        let at = middle + Vec3::new(dice.spread(250.0), dice.range(4.0, 30.0), dice.spread(60.0));
        fx.puff(Puff {
            kind: if smoke { Kind::Smoke } else { Kind::Fire },
            born,
            life: if smoke { dice.range(3.0, 5.0) } else { dice.range(0.8, 1.5) },
            at,
            velocity: Vec3::new(dice.spread(8.0), dice.range(26.0, 52.0), dice.spread(8.0)),
            drag: 0.2,
            size: if smoke { Vec2::new(30.0, 95.0) } else { Vec2::new(22.0, 44.0) },
            color: if smoke { Vec3::splat(0.03) } else { Vec3::splat(1.1) },
            hide: 0.8,
            seed: dice.unit(),
            weight: 0.0,
        });
    }
    let flicker = 0.85 + 0.15 * (since * 9.0).sin() * (since * 5.3).sin();
    fx.glow(middle + Vec3::Y * 50.0, 620.0, Vec3::new(1.5, 0.55, 0.14) * 0.5 * flicker);
    if (since * 8.0).fract() < 0.4 {
        combat.flash(middle + Vec3::Y * 70.0, HOT, 1.2e10 * flicker, 0.3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cinema::LONGEST;
    use mech_sim::{Bot, Level, MissionKind, Pilot};

    /// The carrier flies from where it stood to where it comes down, never jumps, and friends' shells end where they land.
    #[test]
    fn what_is_drawn_follows_a_whole_mission() {
        let mut world = World::for_mission(MissionKind::Freefall, default(), default(), default());
        world.set_mission_level(Level::Easy);
        let (mut pilot, mut rival) = (Pilot::new(1), Bot::new(51, 0x8000));
        let (mut before, mut seen) = (PAD, std::collections::HashSet::new());
        let (mut landed, mut stood) = (0, vec![false; 64]);
        while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 300 {
            let coming = friends(&world, 0.0);
            let inputs = [pilot.think(&world), rival.think(&world, 1)];
            world.step(&inputs);
            if let Some(shot) = shot(&world) {
                assert!(shot.lasts <= LONGEST, "{} is too long", shot.name);
                seen.insert(shot.name);
            }
            let now = Now::of(&world, 0.0).unwrap();
            let at = now.carrier().0.transform_point(PAD);
            assert!(at.distance(before) < 8.0, "it jumps from {before} to {at}");
            before = at;
            let troops = &world.battle.as_ref().unwrap().troops;
            let there: Vec<bool> = troops.iter().map(|troop| troop.side == 0 && troop.alive()).collect();
            for (index, troop) in troops.iter().enumerate().filter(|(index, _)| there[*index] && !stood[*index]) {
                let place = vec3(troop.position);
                assert!(place.distance(lands_at(index)) < 6.0, "{index} comes out of its shell at {place}");
                assert!(coming.iter().any(|shell| shell.distance(place) < 12.0), "{index} had no shell");
                landed += 1;
            }
            stood = there;
        }
        assert!(before.distance(vec3(COMES_DOWN)) < 20.0, "it ends up at {before}");
        assert!(landed > 0, "no friend came");
        seen.extend(shot(&world).map(|shot| shot.name));
        assert_eq!(seen.len(), 3, "{seen:?}");
    }
}
