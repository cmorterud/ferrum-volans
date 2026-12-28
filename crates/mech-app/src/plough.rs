//! What a beam as wide as a house does to the ground that it goes over: it burns a trench into it that glows for a long while,
//! throws up slag to both sides, and once it is over, dust rises out of the trench and the ground goes up here and there. Neither
//! comes earlier, or it would hide the beam. The ground of the simulation stays as it was, so nobody can fall into any of this.

use crate::Draw;
use crate::dust::Dust;
use crate::look::art_shows;
use crate::river::River;
use crate::sim::{Sim, vec3};
use crate::{art, strikes};
use bevy::prelude::*;
use mech_art::{
    fx::{self, Dice, Fx, Kind, Puff},
    impacts::Surface,
    loose::{Loose, Thing},
    scars::{Mark, Scar, Scars},
};
use mech_sim::{Beam, Slot};

/// The trench begins this far from the gun, and nobody sees one further off than that.
const FROM: f32 = 20.0;
const FAR: f32 = 560.0;
/// How fast it runs out from the gun, in m/s.
const RUNS: f32 = 900.0;
/// How far over the ground its edge may be for that to melt.
const SEARS: f32 = 5.0;
/// Seconds from one handful of what is thrown up to the next.
const EVERY: f32 = 1.0 / 30.0;
/// Fire this near the gun would hide the beam from whoever fires it.
const CLEAR: f32 = 60.0;
/// Seconds that a trench smokes after the beam is gone.
const SMOKES: f32 = 0.9;

/// One beam, and what it has done so far.
struct Cut {
    owner: u8,
    mount: u8,
    kind: River,
    /// When it came on, and when it burned last.
    since: f32,
    seen: f32,
    /// Where it ran when it burned last, how far, and half as wide as what.
    from: Vec3,
    way: Vec3,
    long: f32,
    half: f32,
    /// Where it last left a mark, for each step along it.
    marks: Vec<Option<Vec3>>,
    /// Marks that it may still leave: the list of all of them is not long.
    left: u32,
    brews: u32,
}

/// Ground that goes up in a moment: where, how large, and how many seconds after the beam is gone.
struct Brew {
    at: Vec3,
    size: f32,
    wait: f32,
}

#[derive(Resource)]
struct Trenches {
    dust: Dust,
    cuts: Vec<Cut>,
    brews: Vec<Brew>,
    owed: f32,
}

pub fn plugin(app: &mut App) {
    let dust = Dust { tint: Vec3::new(0.42, 0.4, 0.37), dice: Dice(83) };
    app.insert_resource(Trenches { dust, cuts: Vec::new(), brews: Vec::new(), owed: 0.0 })
        .add_systems(Update, (plough, erupt).chain().in_set(Draw::Effects).before(fx::draw).run_if(art_shows));
}

/// What there is to say of one of them, so far along it.
struct Under {
    surface: Surface,
    at: Vec3,
    /// From 0 to 1: it only singes the ground, or half of it is in there.
    deep: f32,
}

/// The ground under a place in a beam that is `half` so wide there, if it reaches that.
fn under(sim: &Sim, on: Vec3, half: f32) -> Option<Under> {
    let (surface, at) = strikes::underfoot(sim, on)?;
    let gap = on.y - at.y - half;
    let deep = 1.0 - (gap + half * 0.5) / (half * 0.5 + SEARS);
    (gap < SEARS && surface != Surface::Air).then_some(Under { surface, at, deep: deep.clamp(0.0, 1.0) })
}

/// How far apart its marks are, how far one reaches, how many there may be, and how often the ground goes up.
fn sizes(kind: River) -> (f32, f32, u32, u32) {
    match kind {
        River::Sea => (6.5, 12.0, 100, 0),
        River::Ground => (13.0, 23.0, 110, 9),
    }
}

fn plough(
    (time, sim): (Res<Time>, Res<Sim>),
    (mut trenches, mut fx, mut loose, mut scars): (ResMut<Trenches>, ResMut<Fx>, ResMut<Loose>, ResMut<Scars>),
) {
    let (now, born) = (fx.now, time.elapsed_secs_wrapped());
    let Trenches { dust, cuts, brews, owed } = &mut *trenches;
    *owed = (*owed + time.delta_secs()).min(0.1);
    let handfuls = (*owed / EVERY) as u32;
    *owed -= handfuls as f32 * EVERY;
    cuts.retain(|cut| (0.0..SMOKES).contains(&(now - cut.seen)));
    for beam in &sim.world.beams {
        let Beam { owner, mount, from, to, met, .. } = *beam;
        let Some((kind, half)) = River::of(&sim.world, usize::from(owner), Slot::MOUNTS[usize::from(mount)]) else { continue };
        let (apart, reach, most, goes_up) = sizes(kind);
        let known =
            cuts.iter().position(|cut| (cut.owner, cut.mount) == (owner, mount) && now - cut.seen < 0.2).unwrap_or_else(|| {
                let marks = vec![None; ((FAR - FROM) / apart) as usize];
                let (from, way) = (vec3(from), Vec3::NEG_Z);
                cuts.push(Cut {
                    owner,
                    mount,
                    kind,
                    since: now,
                    seen: now,
                    from,
                    way,
                    long: 0.0,
                    half,
                    marks,
                    left: most,
                    brews: goes_up,
                });
                cuts.len() - 1
            });
        let cut = &mut cuts[known];
        cut.seen = now;
        let (from, to) = (vec3(from), vec3(to));
        let long = from.distance(to).min(FAR).min((now - cut.since) * RUNS);
        let way = (to - from).normalize_or(Vec3::NEG_Z);
        let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
        // Behind a shield that it goes round, only what is to both sides of that burns.
        let lee = met.map_or(f32::MAX, |met| (vec3(met.at) - from).dot(way));
        let lee_half = met.map_or(0.0, |met| met.half.to_num::<f32>());
        (cut.from, cut.way, cut.long, cut.half) = (from, way, long, half);
        for (step, mark) in cut.marks.iter_mut().enumerate() {
            let along = FROM + apart * step as f32;
            if along > long || cut.left == 0 {
                break;
            }
            let on = from + way * along;
            // Where it swings, the next one goes beside it.
            if mark.is_some_and(|last| last.xz().distance(on.xz()) < reach * 0.8) {
                continue;
            }
            *mark = Some(on);
            if along > lee {
                for side in [side, -side] {
                    let on = on + side * (lee_half + half) * 0.55;
                    let Some(Under { surface, at, .. }) = under(&sim, on, half) else { continue };
                    if surface != Surface::Water && cut.left > 0 {
                        cut.left -= 1;
                        let seed = dust.dice.unit();
                        scars.add(Scar { at, out: Vec3::Y, way, reach: reach * 0.42, mark: Mark::Beam, seed, born });
                    }
                }
                continue;
            }
            let Some(Under { surface, at, deep }) = under(&sim, on, half) else { continue };
            if surface == Surface::Water {
                continue;
            }
            cut.left -= 1;
            let seed = dust.dice.unit();
            let reach = reach * (0.55 + 0.45 * deep) * (0.92 + 0.16 * seed);
            scars.add(Scar { at, out: Vec3::Y, way, reach, mark: Mark::Beam, seed, born });
            if cut.brews > 0 && surface != Surface::Ice && along > 45.0 && dust.dice.unit() < 0.3 {
                cut.brews -= 1;
                let aside = side * dust.dice.spread(half * 0.7);
                brews.push(Brew { at: at + aside, size: dust.dice.range(6.0, 10.0), wait: dust.dice.range(0.05, 1.3) });
            }
        }
        let great = cut.kind == River::Ground;
        for _ in 0..handfuls * if great { 3 } else { 2 } {
            // More of it where it is near enough to be seen.
            let along = FROM + (long.min(300.0) - FROM).max(0.0) * dust.dice.unit().powf(1.3);
            if along > long {
                continue;
            }
            let beside = if along > lee { side * (lee_half + half * 0.5) * dust.dice.spread(1.0).signum() } else { Vec3::ZERO };
            let Some(Under { surface, at, deep }) = under(&sim, from + way * along + beside, half) else { continue };
            if dust.dice.unit() > 0.35 + deep {
                continue;
            }
            throw(&mut dust.dice, &mut fx, &mut loose, (surface, at), (way, side), half, (great, along > CLEAR));
        }
    }
    for cut in cuts.iter().filter(|cut| now - cut.seen > 0.05) {
        let side = cut.way.cross(Vec3::Y).normalize_or(Vec3::X);
        for _ in 0..handfuls * 2 {
            let along = FROM + (cut.long.min(300.0) - FROM).max(0.0) * dust.dice.unit().powf(1.3);
            if let Some(Under { surface, at, .. }) = under(&sim, cut.from + cut.way * along, cut.half)
                && along < cut.long
            {
                let at = at + side * dust.dice.spread(cut.half);
                smoke(dust, &mut fx, (surface, at), cut.kind == River::Ground);
            }
        }
    }
}

/// A handful of what it tears out of the ground, to one side of it.
fn throw(
    dice: &mut Dice,
    fx: &mut Fx,
    loose: &mut Loose,
    (surface, at): (Surface, Vec3),
    (way, side): (Vec3, Vec3),
    half: f32,
    (great, burns): (bool, bool),
) {
    let now = fx.now;
    let out = if dice.unit() < 0.5 { side } else { -side };
    let edge = at + out * half * dice.range(0.75, 1.05) + Vec3::Y;
    let size: f32 = if great { 1.0 } else { 0.55 };
    let icy = surface == Surface::Ice;
    let thing = match surface {
        Surface::Water => {
            let fast = out * dice.range(10.0, 26.0) + Vec3::Y * dice.range(10.0, 26.0);
            fx.puff(Puff {
                kind: Kind::Smoke,
                born: now,
                life: 0.8,
                at: edge,
                velocity: fast * size.sqrt(),
                drag: 1.5,
                size: Vec2::new(3.0, 12.0) * size,
                color: Vec3::new(0.8, 0.88, 0.95),
                hide: 0.35,
                seed: dice.unit(),
                weight: 20.0,
            });
            return;
        }
        Surface::Ice => Thing::Splinter,
        Surface::Deck => Thing::Chunk,
        _ => Thing::Shard,
    };
    let fast = out * dice.range(14.0, 46.0) + Vec3::Y * dice.range(18.0, 52.0) + way * dice.range(0.0, 34.0);
    loose.throw(thing, edge, fast * size.sqrt(), dice.range(0.9, 2.6) * size, !icy && dice.unit() < 0.7, now);
    if burns && !icy && dice.unit() < 0.4 {
        // Slag that burns as it flies.
        let fast = out * dice.range(14.0, 30.0) + Vec3::Y * dice.range(14.0, 34.0) + way * 20.0;
        fx.puff(Puff {
            kind: Kind::Fire,
            born: now,
            life: 0.4,
            at: edge,
            velocity: fast,
            drag: 1.6,
            size: Vec2::new(1.5, 6.0) * size,
            color: Vec3::splat(1.2),
            hide: 0.7,
            seed: dice.unit(),
            weight: 16.0,
        });
    }
}

/// What rises out of the trench once the beam no longer burns it away.
fn smoke(dust: &mut Dust, fx: &mut Fx, (surface, at): (Surface, Vec3), great: bool) {
    let size: f32 = if great { 1.0 } else { 0.55 };
    let pale = if matches!(surface, Surface::Ice | Surface::Water) { Vec3::new(0.8, 0.88, 0.95) } else { dust.tint };
    let tint = std::mem::replace(&mut dust.tint, pale);
    let fast = Vec3::new(dust.dice.spread(6.0), dust.dice.range(6.0, 18.0), dust.dice.spread(6.0)) * size;
    dust.puff(fx, at + Vec3::Y * 2.0, fast, Vec2::new(4.0, 15.0) * size, 1.6, 1.0);
    dust.tint = tint;
}

/// A while later the ground goes up where it was cut the deepest.
fn erupt(time: Res<Time>, sim: Res<Sim>, mut trenches: ResMut<Trenches>, mut fx: ResMut<Fx>, mut loose: ResMut<Loose>) {
    let now = fx.now;
    let Trenches { dust, cuts, brews, .. } = &mut *trenches;
    if cuts.iter().any(|cut| (0.0..0.05).contains(&(now - cut.seen))) {
        return;
    }
    brews.retain_mut(|Brew { at, size, wait }| {
        *wait -= time.delta_secs();
        let (at, size) = (*at, *size);
        // It may have been on top of something that is gone.
        if *wait > 0.0 || at.y > art::floor_under(&sim, at) + 1.0 {
            return *wait > 0.0;
        }
        fx.explosion(at + Vec3::Y * size * 0.3, size, &mut dust.dice);
        dust.debris(&fx, &mut loose, at, 4, 44.0, 2.2);
        false
    });
}
