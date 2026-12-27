//! The main gun of the fortress that walks, as it is drawn: where it points, how its jaws open, its beam, and what that does to
//! the town.

use crate::Draw;
use crate::barrage::{along, band};
use crate::combat::{Combat, Quads, side};
use crate::dust::Dust;
use crate::look::{Look, Style};
use crate::ostinato::{DUST, tell};
use crate::sim::{Happened, Sim, Team, step, vec3};
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    places::outskirts::{Aim, Walk},
    scars::{Mark, Scar, Scars},
};
use mech_sim::{EventKind, Gait, MAW_RADIUS, MAW_WARNS, Maw, MawPhase, Place, TICKS_PER_SECOND};

/// What it points at while it has nobody, as seen from the fortress: down along its way.
const AT_REST: Vec3 = Vec3::new(0.0, -120.0, 460.0);
/// How fast it turns while it looks for somebody and while it burns, and how fast its jaws move, all per second.
const LOOKS: f32 = 3.2;
const FOLLOWS: f32 = 26.0;
const JAWS: f32 = 2.6;
/// Seconds that its beam takes to close.
const CLOSES: f32 = 0.3;
/// Seconds from the beam to when the ground behind it goes up, and how far it is from one of those to the next.
const BREWS: f32 = 0.42;
const APART: f32 = 34.0;
/// How far a mark of the trench reaches, and how far it is to the next.
const TRENCH: f32 = 26.0;
const NEXT_MARK: f32 = 13.0;

/// What is seen of it in this frame.
#[derive(Resource, Default)]
pub struct Barrel {
    aim: Option<Aim>,
    /// Where its line ended in the last tick and in the one before it.
    ends: [Vec3; 2],
    /// Seconds since its beam went out.
    closed: f32,
    /// Between the two, as this frame shows it, and where its muzzle is.
    end: Vec3,
    pub muzzle: Vec3,
    now: Option<Shows>,
}

/// What there is to draw of its line.
#[derive(Clone, Copy, PartialEq)]
enum Shows {
    /// It gathers, from 0 to 1.
    Warns(f32),
    Burns,
    /// How much of it is left.
    Closes(f32),
}

/// What the beam leaves behind it.
#[derive(Resource)]
struct Trench {
    dust: Dust,
    last: Option<Vec3>,
    /// How far it has come since the last of those that wait: where, how large, and when.
    since: f32,
    brews: Vec<(Vec3, f32, f32)>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Barrel>()
        .insert_resource(Trench { dust: Dust { tint: DUST, dice: Dice(47) }, last: None, since: 0.0, brews: Vec::new() })
        .add_systems(FixedUpdate, record.after(step))
        .add_systems(Update, aim.after(tell).before(Draw::Art).before(Draw::Effects).before(Draw::Camera))
        .add_systems(Update, (carve, erupt).chain().in_set(Draw::Effects));
}

fn gun(sim: &Sim) -> Option<&Maw> {
    sim.world.giant.as_ref().filter(|giant| giant.gait == Gait::Walks).map(|giant| &giant.maw)
}

fn record(sim: Res<Sim>, mut barrel: ResMut<Barrel>) {
    if let Some(maw) = gun(&sim) {
        barrel.ends = [vec3(maw.ends), barrel.ends[0]];
    }
}

fn seconds(ticks: u16, part: f32) -> f32 {
    (f32::from(ticks) - part).max(0.0) / TICKS_PER_SECOND as f32
}

/// Turns it to whom it is after, and opens it.
fn aim(time: Res<Time>, sim: Res<Sim>, fixed: Res<Time<Fixed>>, mut walk: ResMut<Walk>, mut barrel: ResMut<Barrel>) {
    let barrel = &mut *barrel;
    let (Some(hull), Place::Outskirts) = (walk.hull, sim.world.arena.place) else {
        *barrel = default();
        walk.maw = None;
        return;
    };
    let part = fixed.overstep_fraction();
    // Where nobody fights it is there too, and shut.
    let rests = Maw::default();
    let maw = match &sim.world.giant {
        Some(_) => gun(&sim),
        None => Some(&rests),
    };
    let Some(maw) = maw else {
        // The hull has come down on it.
        *barrel = default();
        walk.maw = None;
        return;
    };
    let [now, before] = barrel.ends;
    // From a tower to what is behind it, it jumps.
    barrel.end = if now.distance(before) < 60.0 { before.lerp(now, part) } else { now };
    let (target, fast, open) = match maw.phase {
        MawPhase::Rests(_) | MawPhase::Halts(_) => (hull.transform_point(AT_REST), LOOKS, 0.0),
        MawPhase::Opens(left) => (vec3(maw.spot), LOOKS, if seconds(left, part) < 1.1 { 1.0 } else { 0.0 }),
        MawPhase::Warns(_) => (barrel.end, LOOKS * 2.0, 1.0),
        MawPhase::Burns(_) => (barrel.end, FOLLOWS, 1.0),
        MawPhase::Cools(left) => (barrel.end, LOOKS * 0.3, if seconds(left, part) < 0.8 { 0.0 } else { 1.0 }),
    };
    let turned = barrel.aim.is_some();
    let was = barrel.aim.unwrap_or(Aim { turn: 0.0, down: 0.2, open });
    let way = hull.rotation.inverse() * (target - hull.transform_point(was.pivot()));
    let to = Aim { turn: way.x.atan2(way.z), down: (-way.y).atan2(way.xz().length()), open };
    let step = if turned { time.delta_secs() } else { 10.0 };
    let (ease, jaws) = (1.0 - (-fast * step).exp(), 1.0 - (-JAWS * step).exp());
    let aim = Aim {
        turn: was.turn + (to.turn - was.turn) * ease,
        down: was.down + (to.down - was.down) * ease,
        open: was.open + (to.open - was.open) * jaws,
    };
    barrel.aim = Some(aim);
    walk.maw = barrel.aim;
    barrel.muzzle = hull.transform_point(aim.muzzle());
    barrel.now = match maw.phase {
        MawPhase::Warns(left) => Some(Shows::Warns(1.0 - seconds(left, part) * TICKS_PER_SECOND as f32 / f32::from(MAW_WARNS))),
        MawPhase::Burns(_) => Some(Shows::Burns),
        MawPhase::Cools(_) if barrel.closed < CLOSES => Some(Shows::Closes(1.0 - barrel.closed / CLOSES)),
        _ => None,
    };
    barrel.closed = if matches!(maw.phase, MawPhase::Cools(_)) { barrel.closed + time.delta_secs() } else { 0.0 };
}

/// Its beam, wider than a mech is, and the light that gathers before it comes.
pub fn draw(barrel: &Barrel, clock: f32, view: &Transform, glow: &mut Quads) {
    let Some(shows) = barrel.now else { return };
    let (from, to) = (barrel.muzzle, barrel.end);
    let hot = side(Team::Foe).hot.extend(1.0);
    let way = (to - from).normalize_or(Vec3::Z);
    let left = match shows {
        Shows::Warns(near) => {
            let line: Vec<Vec3> = along(from, to, view.translation).collect();
            let blinks = if near > 0.6 { 0.55 + 0.45 * (clock * 34.0).sin() } else { 1.0 };
            band(&line, 0.7, 0.0016, hot * (0.2 + 0.7 * near) * blinks, view, glow);
            // Where it will come down.
            glow.spot(to + Vec3::Y * 3.0, 26.0 + 30.0 * near, view, hot * (0.16 + 0.5 * near) * blinks);
            glow.spot(from, 10.0 + 44.0 * near * near, view, hot * (0.4 + 1.2 * near));
            glow.spot(from, 4.0 + 15.0 * near, view, Vec4::splat(2.0 + 5.0 * near));
            // Light is drawn into it from all round, faster and faster.
            let (right, up) = way.any_orthonormal_pair();
            for spoke in 0..22 {
                let (sin, cos) = (spoke as f32 * 2.399).sin_cos();
                let run = (clock * (0.8 + 1.5 * near) + spoke as f32 * 0.37).fract();
                let out = right * cos + up * sin + way * (0.3 + 0.7 * (spoke as f32 * 1.7).sin().abs());
                let head = (1.0 - run) * (90.0 + 60.0 * near) + 4.0;
                let tail = head + 14.0 + 40.0 * near;
                let points =
                    [(from + out * tail, 0.2, hot * 0.0), (from + out * head, 1.0 + 1.4 * near, hot * (0.3 + near) * run)];
                glow.band(&points, 0.05, view);
            }
            return;
        }
        Shows::Burns => 1.0,
        Shows::Closes(left) => left,
    };
    let wide = MAW_RADIUS.to_num::<f32>() * left * (1.0 + 0.08 * (clock * 47.0).sin() + 0.05 * (clock * 91.0).sin());
    let line: Vec<Vec3> = along(from, to, view.translation).collect();
    band(&line, wide * 4.2, 0.011 * left, hot * 0.11 * left, view, glow);
    band(&line, wide * 2.1, 0.006 * left, hot * 0.75, view, glow);
    band(&line, wide * 0.8, 0.002 * left, Vec4::splat(7.0), view, glow);
    // Knots of light run down it.
    let long = from.distance(to).max(1.0);
    for knot in 0..12 {
        let share = (knot as f32 / 12.0 + clock * 1.7).fract();
        if share * long > 40.0 {
            glow.spot(from.lerp(to, share), wide * 3.2, view, hot * 0.7);
        }
    }
    glow.spot(from, wide * 5.0, view, hot * 1.2);
    glow.spot(from, wide * 2.2, view, Vec4::splat(6.0) * left);
    glow.spot(to, wide * 6.5, view, hot * 0.4);
    glow.spot(to, wide * 2.6, view, Vec4::splat(4.5) * left);
}

/// The trench, and all that is thrown out of it.
fn carve(
    sim: Res<Sim>,
    look: Res<Look>,
    time: Res<Time>,
    mut happened: MessageReader<Happened>,
    (mut trench, mut fx, mut loose): (ResMut<Trench>, ResMut<Fx>, ResMut<Loose>),
    (mut combat, mut scars): (ResMut<Combat>, ResMut<Scars>),
) {
    let (trench, now) = (&mut *trench, fx.now);
    if gun(&sim).is_none_or(|maw| !maw.burns()) {
        trench.last = None;
    }
    for Happened(event) in happened.read() {
        let EventKind::MawCarves { at, held } = event.kind else { continue };
        let at = vec3(at);
        combat.flash(at + Vec3::Y * 26.0, Vec3::new(1.0, 0.42, 0.2), 4.0e8, 0.12);
        if look.shown != Style::Art {
            combat.explode(at, 5.0, Vec3::new(2.8, 1.0, 0.5));
            continue;
        }
        if held {
            // It sprays off the tower that is in its way.
            trench.last = None;
            let out = (sim.world.giant.as_ref().map_or(at, |giant| vec3(giant.port())) - at).normalize_or(Vec3::Y);
            for _ in 0..7 {
                let way = (out + trench.dust.dice.ball() * 0.95).normalize_or(Vec3::Y);
                let fast = way * trench.dust.dice.range(60.0, 170.0);
                fx.puff(fire(at + out * 6.0, fast, 0.55, Vec2::new(5.0, 21.0), now, &mut trench.dust.dice));
                loose.throw(Thing::Shard, at + out * 8.0, fast * 0.6, trench.dust.dice.range(0.8, 2.6), true, fx.now);
            }
            continue;
        }
        let last = trench.last.replace(at).filter(|last| last.distance(at) < 90.0).unwrap_or(at);
        let long = last.distance(at);
        let way = (at - last).with_y(0.0).normalize_or(Vec3::Z);
        let on_the_ground = at.y < 3.0;
        // White fire where it is, thrown up and back.
        for _ in 0..5 {
            let dice = &mut trench.dust.dice;
            let fast = Vec3::Y * dice.range(50.0, 130.0) + dice.ball() * 46.0 - way * 24.0;
            let near = at + dice.ball().with_y(0.0) * 9.0 + Vec3::Y * 4.0;
            fx.puff(fire(near, fast, dice.range(0.4, 0.8), Vec2::new(7.0, 27.0), now, dice));
        }
        for _ in 0..2 {
            let dice = &mut trench.dust.dice;
            let fast = Vec3::Y * dice.range(40.0, 95.0) + dice.ball() * 50.0;
            loose.throw(Thing::Shard, at + Vec3::Y * 4.0, fast, dice.range(1.2, 4.2), dice.unit() < 0.6, fx.now);
        }
        for side in [-1.0, 1.0] {
            let across = way.cross(Vec3::Y) * side;
            let fast = across * trench.dust.dice.range(30.0, 70.0) + Vec3::Y * 12.0;
            trench.dust.puff(&mut fx, at + across * 12.0 + Vec3::Y * 4.0, fast, Vec2::new(9.0, 34.0), 2.6, 1.2);
        }
        if on_the_ground {
            let marks = (long / NEXT_MARK).ceil().max(1.0) as u32;
            for mark in 0..marks {
                let at = last.lerp(at, (mark + 1) as f32 / marks as f32).with_y(0.0);
                let (seed, reach) = (trench.dust.dice.unit(), TRENCH * trench.dust.dice.range(0.9, 1.1));
                scars.add(Scar { at, out: Vec3::Y, way, reach, mark: Mark::Beam, seed, born: time.elapsed_secs_wrapped() });
            }
        }
        // And a moment later all of that goes up.
        trench.since += long;
        if trench.since >= APART {
            trench.since = 0.0;
            let size = trench.dust.dice.range(21.0, 34.0);
            trench.brews.push((at, size, fx.now + BREWS));
        }
    }
}

fn fire(at: Vec3, velocity: Vec3, life: f32, size: Vec2, born: f32, dice: &mut Dice) -> Puff {
    let (color, seed) = (Vec3::splat(1.3), dice.unit());
    Puff { kind: Kind::Fire, born, life, at, velocity, drag: 1.3, size, color, hide: 0.85, seed, weight: 14.0 }
}

/// The ground behind the beam goes up, one place after another, as tall as the houses.
fn erupt(look: Res<Look>, mut trench: ResMut<Trench>, mut fx: ResMut<Fx>, mut loose: ResMut<Loose>, mut combat: ResMut<Combat>) {
    let now = fx.now;
    let Trench { dust, brews, .. } = &mut *trench;
    // From the last goal once more.
    brews.retain(|(_, _, when)| *when < now + 5.0);
    brews.retain(|&(at, size, when)| {
        if when > now {
            return true;
        }
        combat.flash(at + Vec3::Y * size, Vec3::new(1.0, 0.5, 0.22), 7.0e5 * size * size, 0.45);
        if look.shown == Style::Art {
            fx.explosion(at + Vec3::Y * size * 0.35, size, &mut dust.dice);
            for step in 0..5 {
                let fast = Vec3::Y * (70.0 + 34.0 * step as f32) + dust.dice.ball() * 16.0;
                let wide = Vec2::new(size * 0.35, size * (0.95 - 0.1 * step as f32));
                fx.puff(fire(at + Vec3::Y * 6.0, fast, dust.dice.range(0.7, 1.1), wide, now, &mut dust.dice));
            }
            dust.debris(&fx, &mut loose, at, 5, 60.0, 3.4);
        }
        false
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::{Frame, Giant, MissionKind, World};

    /// The simulation's beam comes out of the barrel that is drawn.
    #[test]
    fn it_is_drawn_where_it_burns_from() {
        let world = World::for_mission(MissionKind::Aftershock, default(), default(), default());
        let giant: &Giant = world.giant.as_ref().unwrap();
        let Frame { at, .. } = &giant.frame;
        let own = vec3(giant.port()) - vec3(*at);
        let aim = Aim { turn: 0.0, down: 0.0, open: 0.0 };
        assert!(own.distance(aim.pivot()) < 0.5, "{own} {}", aim.pivot());
    }
}
