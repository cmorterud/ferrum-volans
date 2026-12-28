//! The cannon at the end of the dead fleet, as it is seen: tells the art what it does and what has burned away, throws up
//! the fire where its light strikes something, and has the camera show the three moments of the mission.

use crate::Draw;
use crate::camera::{self, ChaseCamera};
use crate::cinema::{Frame, Plays, Scenery, Shot, smooth};
use crate::combat::Combat;
use crate::controls::Controls;
use crate::halyard::Blasts;
use crate::look::{Look, Style};
use crate::scene::Sky;
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    places::umbra::{Gloom, Ship},
};
use mech_sim::{
    ESCORT, EventKind, Fp, GnomonPhase, MUZZLE, Mission, Objective, Outcome, SEAT, SHIPS, TICKS_PER_SECOND, UMBRA_LEVEL, World,
};

/// Where its light comes out.
pub const MOUTH: Vec3 = Vec3::new(0.0, UMBRA_LEVEL as f32, MUZZLE as f32 + 30.0);
/// How far off it is shown where the player's beam goes, which is about where the ships are.
const AIMS: f32 = 8_900.0;
/// Half of how long a ship is whose model is drawn as it is.
const HALF: f32 = 330.0;
/// What was gone before anybody looked was gone this long ago, in ticks.
const LONG_AGO: u32 = 36_000;
/// How many ticks before the first shot the camera goes there, and how many seconds it stays.
const LOOKS: u16 = 100;
const FIRST: f32 = 5.6;
/// Seconds that the ships are seen for as they come, that the player's own shot is seen for from among the wrecks, and
/// that what it leaves is.
const COMING: f32 = 3.8;
const PASSES: f32 = 1.7;
const LEAVES: f32 = 8.0;
/// Seconds that a ship goes on burning where it was cut.
const BURNS: f32 = 16.0;

/// Since when what it did is, in ticks.
#[derive(Resource, Default)]
struct Watch {
    last_tick: u32,
    first: Option<u32>,
    /// When it last fired, and for how many seconds.
    fired: Option<(u32, f32)>,
    gone: Vec<Option<u32>>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Watch>()
        .add_systems(Update, tell.before(Draw::Art).before(Draw::Effects))
        .add_systems(Update, look_down.in_set(Draw::Camera).after(camera::follow).run_if(here))
        .add_systems(Update, (react, shine, graze, smoulder).chain().in_set(Draw::Effects).run_if(here));
}

fn here(sim: Res<Sim>) -> bool {
    sim.world.gnomon().is_some()
}

/// Whether something keeps the next shot from the player, once the cannon takes aim at them.
pub fn covered(world: &World) -> Option<bool> {
    let gnomon = world.gnomon()?;
    // The first one is for somebody else.
    if gnomon.phase != GnomonPhase::Gathers || gnomon.shots == 0 {
        return None;
    }
    world.in_its_light(world.mechs[PLAYER].middle()).map(|lit| !lit)
}

/// Somewhere on the way that the beam goes, for the sight to be there.
pub fn points_at(way: Vec3) -> Vec3 {
    MOUTH + way * AIMS
}

/// How many ticks it has burned for, and for how many it does.
pub fn burns(world: &World) -> Option<(u32, u32)> {
    let gnomon = world.gnomon()?;
    if let Some(seat) = gnomon.seat.filter(|seat| seat.burning > 0) {
        let whole = (world.tuning.seat_burns * Fp::from_num(TICKS_PER_SECOND)).to_num::<u32>();
        return Some((whole.saturating_sub(u32::from(seat.burning)), whole));
    }
    let own = gnomon.phase == GnomonPhase::Burns;
    own.then(|| (u32::from(gnomon.whole - gnomon.left), u32::from(gnomon.whole)))
}

fn tell(sim: Res<Sim>, fixed: Res<Time<Fixed>>, mut watch: ResMut<Watch>, mut gloom: ResMut<Gloom>) {
    let world = &sim.world;
    let Some(gnomon) = world.gnomon() else {
        if !watch.gone.is_empty() {
            (*watch, *gloom) = default();
        }
        return;
    };
    let (tick, part) = (world.tick, fixed.overstep_fraction());
    if tick < watch.last_tick {
        *watch = default();
    }
    watch.last_tick = tick;
    if let Some((since, whole)) = burns(world) {
        watch.fired = Some((tick.saturating_sub(since), whole as f32 / TICKS_PER_SECOND as f32));
    }
    let now = if watch.gone.is_empty() { tick.saturating_sub(LONG_AGO) } else { tick };
    if gnomon.shots > 0 {
        let first = watch.fired.map_or(now, |(fired, _)| fired);
        watch.first.get_or_insert(first);
    }
    watch.gone.resize(world.arena.hulks.len(), None);
    for (gone, hulk) in watch.gone.iter_mut().zip(&world.arena.hulks) {
        *gone = if hulk.blocks.is_empty() { gone.or(Some(now)) } else { None };
    }
    let seconds = |since: u32| ((tick - since) as f32 + part) / TICKS_PER_SECOND as f32;
    let seat = gnomon.seat.as_ref();
    gloom.gathered = match seat {
        Some(seat) => seat.charge.to_num(),
        None if gnomon.phase == GnomonPhase::Gathers => gnomon.gathered().to_num(),
        None => 0.0,
    };
    gloom.fired = watch.fired.map(|(since, lasts)| (seconds(since), lasts));
    gloom.ends = seat.is_some_and(|seat| seat.shots > 0);
    gloom.way = vec3(seat.map_or(gnomon.way, |seat| seat.way));
    let shade = burns(world).and_then(|_| world.shade_of(world.mechs[PLAYER].middle())).map(|hulk| &world.arena.hulks[hulk]);
    gloom.shade = shade.map(|hulk| (vec3(hulk.middle), hulk.reach.to_num()));
    gloom.gone = watch.gone.iter().map(|gone| gone.map(seconds)).collect();
    gloom.escort = match watch.first {
        Some(first) => seconds(first),
        None => (part - gnomon.fires_in(&world.tuning).unwrap_or(0) as f32) / TICKS_PER_SECOND as f32,
    };
    gloom.ships = (0..SHIPS.len())
        .filter_map(|ship| {
            let [at, next] = [tick, tick + 1].map(|tick| gnomon.ship_at(ship, tick).map(vec3));
            let cut = seat.and_then(|seat| seat.cut[ship]).map(seconds);
            Some(Ship { at: at?.lerp(next?, part), size: SHIPS[ship].half.to_num::<f32>() / HALF, cut })
        })
        .collect();
}

/// How hard it shakes the view of whoever is at this place.
pub fn shakes(world: &World, event: &EventKind, at: Vec3) -> f32 {
    match event {
        EventKind::GnomonFires => 0.6 + 0.3 * (1.0 - MOUTH.distance(at) / 6_000.0).max(0.0),
        EventKind::Shaded { .. } => 0.55,
        EventKind::SeatFires => 1.0,
        EventKind::ShipCut { .. } => 0.35,
        EventKind::WreckGone { wreck } => {
            0.9 * (1.0 - vec3(world.arena.hulks[*wreck].middle).distance(at) / 700.0).max(0.0).sqrt()
        }
        _ => 0.0,
    }
}

/// What it strikes goes up.
fn react(
    sim: Res<Sim>,
    fx: Res<Fx>,
    mut happened: MessageReader<Happened>,
    mut blasts: ResMut<Blasts>,
    mut loose: ResMut<Loose>,
    mut dice: Local<Option<Dice>>,
    mut was_lost: Local<bool>,
) {
    let (world, now) = (&sim.world, fx.now);
    let dice = dice.get_or_insert(Dice(83));
    for Happened(event) in happened.read() {
        match event.kind {
            // The ship that led the way in.
            EventKind::GnomonFires if world.gnomon().is_some_and(|gnomon| gnomon.shots == 1) => {
                for index in 0..11 {
                    let off = Vec3::new(dice.spread(12.0), dice.spread(12.0), dice.spread(58.0));
                    let when = now + 0.04 + index as f32 * 0.11 + dice.range(0.0, 0.08);
                    blasts.add(vec3(ESCORT) + off, dice.range(18.0, 52.0), when);
                }
                for _ in 0..12 {
                    let way = (dice.ball() + Vec3::Z * 0.5) * dice.range(20.0, 80.0);
                    loose.throw(Thing::Chunk, vec3(ESCORT) + dice.ball() * 14.0, way, dice.range(2.0, 6.0), true, now);
                }
            }
            EventKind::BurnedUp { at } => blasts.add(vec3(at), dice.range(15.0, 26.0), now + dice.range(0.0, 0.3)),
            EventKind::WreckGone { wreck } => {
                let hulk = &world.arena.hulks[wreck];
                let (middle, reach) = (vec3(hulk.middle), hulk.reach.to_num::<f32>());
                for index in 0..8 {
                    let at = middle + dice.ball() * reach * dice.range(0.1, 0.7);
                    blasts.add(at, dice.range(0.16, 0.36) * reach, now + index as f32 * 0.07 + dice.range(0.0, 0.06));
                }
            }
            EventKind::ShipCut { ship, at } => {
                let size = SHIPS[ship].half.to_num::<f32>() / HALF;
                for index in 0..9 {
                    let off = Vec3::new(dice.spread(60.0), dice.spread(90.0), dice.spread(50.0)) * size;
                    blasts.add(vec3(at) + off, dice.range(70.0, 150.0) * size, now + index as f32 * 0.09);
                }
            }
            _ => {}
        }
    }
    // Too late: the ships shoot, at whoever sits there.
    let lost = |mission: &Mission| mission.outcome == Some(Outcome::Lost) && world.is_seated() && world.mechs[PLAYER].alive();
    let lost = world.mission.as_ref().is_some_and(lost);
    if lost && !*was_lost {
        for index in 0..12 {
            let at = vec3(SEAT) + Vec3::new(dice.spread(120.0), dice.spread(60.0), dice.range(-40.0, 260.0));
            blasts.add(at, dice.range(30.0, 90.0), now + index as f32 * 0.09);
        }
    }
    *was_lost = lost;
}

fn is_won(world: &World) -> bool {
    world.mission.as_ref().is_some_and(|mission| mission.outcome == Some(Outcome::Won))
}

/// What tells a ship from a wreck when it is ten kilometres off.
fn running_lights(gloom: &Gloom, fx: &mut Fx) {
    for ship in &gloom.ships {
        let at = |along: f32, up: f32| ship.at + Vec3::new(along, up, 0.0) * ship.size;
        // Its engines go out when it is cut.
        let burns = ship.cut.map_or(1.0, |since| (1.0 - since / 1.5).max(0.0));
        fx.glow(at(-318.0, 0.0), 120.0 * ship.size, Vec3::new(3.4, 1.5, 0.6) * burns);
        for (along, up, color) in [(300.0, 6.0, Vec3::new(2.4, 1.7, 1.0)), (-150.0, 150.0, Vec3::new(3.0, 0.5, 0.3))] {
            let blinks = (fx.now * 1.3 + ship.at.y).fract() < 0.7;
            fx.glow(at(along, up), 26.0 * ship.size, color * f32::from(u8::from(blinks)) * burns);
        }
    }
}

/// The light in the mouth of it, which can be seen from everywhere.
fn shine(gloom: Res<Gloom>, look: Res<Look>, mut fx: ResMut<Fx>, mut combat: ResMut<Combat>) {
    if look.shown == Style::Art {
        running_lights(&gloom, &mut fx);
    }
    let (glare, gathered) = (gloom.glare(), gloom.gathered * gloom.gathered);
    let strong = glare.max(gathered * 0.5);
    if strong < 0.01 {
        return;
    }
    let color = Vec3::new(1.0, 0.66, 0.34);
    combat.flash(MOUTH + Vec3::Z * 60.0, color, 1.5e9 * strong, 0.05);
    if look.shown == Style::Art {
        fx.glow(MOUTH, 60.0 + 110.0 * strong, Vec3::new(8.0, 6.0, 4.0) * strong);
        fx.glow(MOUTH, 330.0 * strong.sqrt(), color * 1.6 * strong);
        fx.glow(MOUTH, 1_500.0 * glare, color * 0.5 * glare);
    }
}

/// Sparks tear off the edges of the wreck that keeps it from the player, and fire off the player if nothing does.
fn graze(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    look: Res<Look>,
    gloom: Res<Gloom>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
    mut dice: Local<Option<Dice>>,
) {
    let world = &sim.world;
    if look.shown != Style::Art || burns(world).is_none() || world.is_seated() {
        return;
    }
    let dice = dice.get_or_insert(Dice(57));
    let (now, seconds, way) = (fx.now, time.delta_secs().min(0.05), gloom.way);
    let base = Puff {
        kind: Kind::Streak,
        born: now,
        life: 1.0,
        at: Vec3::ZERO,
        velocity: Vec3::ZERO,
        drag: 0.5,
        size: Vec2::ONE,
        color: Vec3::new(9.0, 5.4, 2.4),
        hide: 0.0,
        seed: 0.0,
        weight: 0.0,
    };
    let some = |rate: f32, dice: &mut Dice| (rate * seconds + dice.unit()) as usize;
    if let Some((middle, reach)) = gloom.shade {
        for _ in 0..some(520.0, dice) {
            let out = dice.ball().reject_from_normalized(way).normalize_or(Vec3::Y);
            fx.puff(Puff {
                at: middle + out * reach * dice.range(0.35, 0.85) - way * reach * dice.range(-0.2, 0.4),
                velocity: way * dice.range(160.0, 520.0) + out * dice.range(6.0, 60.0),
                life: dice.range(0.25, 0.9),
                size: Vec2::new(dice.range(0.4, 1.3), 0.12),
                seed: dice.unit(),
                ..base
            });
        }
        // The side that it strikes boils away, past both ends of the wreck.
        for _ in 0..some(70.0, dice) {
            let out = dice.ball().reject_from_normalized(way).normalize_or(Vec3::Y);
            fx.puff(Puff {
                kind: Kind::Fire,
                at: middle + out * reach * dice.range(0.5, 0.95) - way * reach * 0.3,
                velocity: way * dice.range(90.0, 240.0) + out * dice.range(10.0, 50.0),
                drag: 1.1,
                life: dice.range(0.4, 1.0),
                size: Vec2::new(dice.range(4.0, 9.0), dice.range(14.0, 34.0)),
                color: Vec3::splat(1.5),
                hide: 0.35,
                seed: dice.unit(),
                ..base
            });
        }
    }
    for (mech, body) in shown.0.iter().zip(&world.mechs) {
        if !body.alive() || world.in_its_light(body.middle()) != Some(true) {
            continue;
        }
        let at = mech.position + Vec3::Y * 9.0;
        combat.flash(at - way * 14.0, Vec3::new(1.0, 0.7, 0.4), 3.0e7, 0.05);
        for index in 0..some(260.0, dice) {
            let fire = index % 4 == 0;
            fx.puff(Puff {
                kind: if fire { Kind::Fire } else { Kind::Streak },
                at: at + dice.ball() * 7.0,
                velocity: way * dice.range(120.0, 300.0) + dice.ball() * 24.0,
                life: dice.range(0.2, 0.6),
                size: if fire { Vec2::new(2.5, 9.0) } else { Vec2::new(dice.range(0.2, 0.6), 0.1) },
                hide: if fire { 0.4 } else { 0.0 },
                color: if fire { Vec3::splat(1.4) } else { base.color },
                seed: dice.unit(),
                ..base
            });
        }
    }
}

/// Ships that were cut burn from inside, along the edges of the cut.
fn smoulder(time: Res<Time>, gloom: Res<Gloom>, fx: Res<Fx>, mut blasts: ResMut<Blasts>, mut dice: Local<Option<Dice>>) {
    let dice = dice.get_or_insert(Dice(19));
    for ship in &gloom.ships {
        let Some(since) = ship.cut.filter(|since| (0.8..BURNS).contains(since)) else { continue };
        let rate = 5.0 * (1.0 - since / BURNS);
        if dice.unit() < rate * time.delta_secs() {
            // More and more along the whole of it.
            let along = dice.spread(1.0) * dice.unit() * (40.0 + since * 24.0).min(280.0);
            let off = Vec3::new(along, dice.spread(50.0), dice.spread(40.0)) * ship.size;
            blasts.add(ship.at + off, dice.range(22.0, 80.0) * ship.size, fx.now);
        }
    }
}

/// The view of whoever sits at the cannon: over their mech's head, and with a longer lens, because the ships are far off.
fn look_down(
    sim: Res<Sim>,
    controls: Res<Controls>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
    mut sits: Local<f32>,
    time: Res<Time>,
) {
    if !sim.world.is_seated() {
        *sits = 0.0;
        return;
    }
    // It gets there from where it was, or it is there when a moment of its own is over.
    let shows = sim.stage.now().is_some();
    *sits = if shows { 1.0 } else { (*sits + time.delta_secs() / 0.9).min(1.0) };
    if shows {
        return;
    }
    let share = smooth(*sits);
    let (mut place, mut projection) = camera.into_inner();
    let turned = Quat::from_euler(EulerRot::YXZ, controls.yaw, controls.pitch, 0.0);
    let eye = vec3(SEAT) + Vec3::Y * 31.0 - turned * Vec3::NEG_Z * 34.0;
    place.translation = place.translation.lerp(eye, share);
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov += (34_f32.to_radians() - lens.fov) * share;
    }
    sky.translation = place.translation;
}

/// Seconds from the end until the words about it.
pub fn ends(sim: &Sim) -> Option<f32> {
    is_won(&sim.world).then_some(LEAVES - 0.4)
}

/// What the camera shows by itself: the first shot, the ships that come, the player's own shot from among the wrecks, and
/// what that leaves.
pub fn moment(world: &World) -> Option<Shot> {
    let (gnomon, mission) = (world.gnomon()?, world.mission.as_ref()?);
    let shot = |name, lasts, blends, plays, view: fn(&Scenery, f32) -> Frame| {
        Some(Shot { name, lasts, blends, plays, view: Box::new(view) })
    };
    if is_won(world) {
        return shot("what it leaves", LEAVES, [0.0; 2], Plays::HandsOff, what_it_leaves);
    }
    if mission.outcome.is_some() {
        return None;
    }
    match mission.goal()?.objective {
        Objective::Reach(_) if gnomon.shots == 0 && gnomon.phase == GnomonPhase::Gathers && gnomon.left <= LOOKS => {
            shot("the first shot", FIRST, [0.0, 1.3], Plays::HandsOff, first_shot)
        }
        Objective::Bore if world.tick < gnomon.since? + 60 => {
            let view = Box::new(they_come(vec3(gnomon.ship_at(0, world.tick)?)));
            Some(Shot { name: "they come", lasts: COMING, blends: [0.0; 2], plays: Plays::HandsOff, view })
        }
        Objective::Fire if burns(world).is_some_and(|(since, _)| since < 20) => {
            shot("it passes", PASSES, [0.0; 2], Plays::On, it_passes)
        }
        _ => None,
    }
}

/// How much is left of a jolt so many seconds after it.
fn jolt(since: f32) -> f32 {
    if since < 0.0 { 0.0 } else { (-since * 1.3).exp() }
}

/// From behind the ship that leads the way in, with the cannon small and far ahead of it.
fn first_shot(_: &Scenery, since: f32) -> Frame {
    let fires = f32::from(LOOKS) / TICKS_PER_SECOND as f32;
    let past = since - fires;
    let at = vec3(ESCORT);
    let eye = at + Vec3::new(-150.0 - 7.0 * since, 46.0 + 4.0 * since, 330.0 + 16.0 * since);
    // At the cannon first, and at what it did once it has done that.
    let ahead = at.lerp(MOUTH, 0.1) + Vec3::new(-60.0, -10.0, 0.0);
    Frame { eye, at: ahead, lens: 46.0, shakes: 0.95 * jolt(past) }
}

/// Right under where the flagship goes, which takes its time to get by. It was here when that began.
fn they_come(from: Vec3) -> impl Fn(&Scenery, f32) -> Frame {
    move |scenery, since| {
        let tick = scenery.sim.world.tick;
        let ship = scenery.sim.world.gnomon().and_then(|gnomon| gnomon.ship_at(0, tick)).map_or(from, vec3);
        let half = SHIPS[0].half.to_num::<f32>();
        let eye = from + Vec3::new(half + 1_050.0, -290.0, 330.0);
        let at = ship + Vec3::new(half * (0.9 - 0.24 * since), -20.0, 0.0);
        let near = (1.0 - (ship.x + half - eye.x).abs() / 900.0).max(0.0);
        Frame { eye, at, lens: 60.0, shakes: 0.15 + 0.4 * near }
    }
}

/// Among the wrecks, as it goes by.
fn it_passes(_: &Scenery, since: f32) -> Frame {
    let eye = Vec3::new(-900.0, UMBRA_LEVEL as f32 + 420.0, 3_300.0) + Vec3::new(0.0, 6.0, 20.0) * since;
    Frame { eye, at: Vec3::new(260.0, UMBRA_LEVEL as f32 + 40.0, 700.0), lens: 58.0, shakes: 0.5 * jolt(since) + 0.25 }
}

/// The ships in two, and behind them all those that they killed, and the cannon.
fn what_it_leaves(scenery: &Scenery, since: f32) -> Frame {
    let world = &scenery.sim.world;
    let ship = world.gnomon().and_then(|gnomon| gnomon.ship_at(0, world.tick)).map_or(MOUTH, vec3);
    let eye = ship + Vec3::new(-760.0 - 22.0 * since, 330.0 + 16.0 * since, 1_900.0 + 60.0 * since);
    Frame { eye, at: ship + Vec3::new(120.0, -90.0, -500.0), lens: 54.0, shakes: 0.3 * jolt(since) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::{MissionKind, Pilot, Place};

    #[test]
    fn it_says_whether_the_player_is_covered_only_when_that_matters() {
        let mut world = World::for_mission(MissionKind::Umbra, default(), default(), default());
        assert_eq!(covered(&world), None);
        while world.gnomon().unwrap().phase != GnomonPhase::Gathers {
            world.step(&[default(), default()]);
        }
        assert_eq!(covered(&world), None, "the first shot is for somebody else");
        while world.gnomon().unwrap().shots == 0 || world.gnomon().unwrap().phase != GnomonPhase::Gathers {
            world.step(&[default(), default()]);
        }
        assert!(covered(&world).is_some());
    }

    #[test]
    fn every_moment_comes_once_and_in_its_turn() {
        let mut sim = Sim::new(Place::Umbra, Fight::Mission(MissionKind::Umbra), default(), &[default(); 2]);
        let mut seen: Vec<&str> = Vec::new();
        let mut pilot = Pilot::new(1);
        for _ in 0..60 * 20 {
            seen.extend(moment(&sim.world).map(|shot| shot.name).filter(|name| seen.last() != Some(name)));
            let inputs = [pilot.think(&sim.world), default()];
            sim.world.step(&inputs);
        }
        assert_eq!(seen, ["the first shot"]);
    }

    /// Which scripted run to have pictures of: when each goal is reached, and how it ends.
    #[test]
    #[ignore = "a tool: cargo test -p mech-app scripted_runs_at_the_cannon -- --ignored --nocapture"]
    fn scripted_runs_at_the_cannon() {
        std::thread::scope(|all| {
            for thread in 0..4 {
                all.spawn(move || (0..5).for_each(|run| println!("{}", follow(run * 4 + thread))));
            }
        });
    }

    /// As in the game, with the moments in which nobody does anything.
    fn follow(seed: u32) -> String {
        let fight = Fight::Mission(MissionKind::Umbra);
        let sim = Sim::new(Place::Umbra, fight, crate::nerve::tuning(false), &[default(); 2]);
        let mut sim = sim.against(Some(MissionKind::Umbra.ace()), 0).at(mech_sim::Level::Normal);
        let (mut pilot, mut goals) = (Pilot::new(seed), Vec::new());
        while sim.world.mission.as_ref().is_some_and(|mission| mission.outcome.is_none()) {
            let world = &sim.world;
            sim.stage.direct(world, None, true);
            sim.world.spared = sim.stage.now().is_some();
            let still = |mech: &mech_sim::Mech| mech_sim::Input { yaw: mech.aim_yaw, pitch: mech.aim_pitch, ..default() };
            let inputs: Vec<_> = if sim.stage.has_hands_off() {
                sim.world.mechs.iter().map(still).collect()
            } else {
                let own = pilot.think(&sim.world);
                let bots = sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1));
                std::iter::once(own).chain(bots).collect()
            };
            sim.world.step(&inputs);
            if sim.world.events.iter().any(|event| matches!(event.kind, EventKind::GoalReached { .. })) {
                goals.push((sim.world.tick, sim.world.mechs[0].armor.to_num::<i32>()));
            }
        }
        format!("{seed}: {:?} at {}, goals at {goals:?}", sim.world.mission.as_ref().unwrap().outcome, sim.world.tick)
    }
}
