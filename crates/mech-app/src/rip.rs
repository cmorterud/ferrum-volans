//! A blade on its way through a tower or a bridge, as it is drawn (`mech_sim::rip`): how its mech stands meanwhile, where
//! exactly the blade goes into the wall, the line that it leaves glowing there, and the fire that it throws up.
//!
//! The same for a mech that bursts right through (`mech_sim::burst`): it swings once, across all of the wall, just before it is
//! there, and bricks and dust fly in with it and out on the other side.

use crate::Draw;
use crate::combat::{Combat, Particle, Quads, spark};
use crate::dust::Dust;
use crate::look::{Look, Style};
use crate::ruins;
use crate::sim::{Happened, PLAYER, Shown, Sim, step, vec3};
use bevy::prelude::*;
use mech_art::blade::Swing;
use mech_art::fx::{Dice, Fx, Kind, Puff};
use mech_art::loose::Loose;
use mech_sim::{Burst, EventKind, Fp, Meets, PropKind, Rip, World};

/// How far behind its mech the blade goes into the wall, in metres.
const TRAILS: f32 = 10.0;
/// How many ticks before it is there the arm is out.
const REACHES: f32 = 11.0;
/// Seconds that a line glows on once the blade is out of it, and that it is white-hot at first.
const GLOWS: f32 = 1.6;
const FRESH: f32 = 0.35;
/// How far it leans toward the wall.
const LEANS: f32 = 0.3;
const HOT: Vec3 = Vec3::new(5.2, 1.7, 0.34);

/// The lines that blades left in walls.
#[derive(Resource, Default)]
pub struct Seams {
    each: Vec<Seam>,
    /// What is left of the time until the next sparks.
    owed: f32,
    dice: Option<Dice>,
}

/// Ticks from the start of a swing on the way through a wall to where the blade is in the middle of it, and on to its end. The
/// first is that long before the mech is there: the blade is longer than its arm.
const SWINGS: (f32, f32, f32) = (6.0, 2.5, 3.0);
/// How far to each side of its mech the blade gets.
const SPREADS: f32 = 24.0;

struct Seam {
    by: usize,
    landmark: usize,
    from: Vec3,
    way: Vec3,
    long: f32,
    /// Out of the wall.
    out: Vec3,
    /// How far along it the blade is.
    reached: f32,
    speed: f32,
    /// Seconds since the blade came out, if it did.
    over: Option<f32>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Seams>()
        .add_systems(FixedUpdate, forget.after(step))
        .add_systems(Update, (follow, burst, break_through).chain().in_set(Draw::Effects).before(crate::combat::draw));
}

/// How far the blade is along its line in this frame, in metres.
fn along(rip: &Rip, part: f32) -> f32 {
    rip.along(Fp::from_num(f32::from(rip.age()) - 1.0 + part)).to_num::<f32>() - TRAILS
}

fn way(rip: &Rip) -> Vec3 {
    (vec3(rip.line[1]) - vec3(rip.line[0])).normalize()
}

/// How a mech stands with its blade in a wall: with its face to where it goes, and leaning on the blade.
pub fn stands(world: &World, index: usize) -> Option<Quat> {
    let rip = world.rips(index)?;
    let (into, way) = (vec3(rip.into), way(rip));
    let up = if into.y < 0.0 { Vec3::Y } else { Vec3::Y + into * LEANS };
    Some(Transform::default().looking_to(way, up).rotation)
}

/// Where a swing on the way through something is: 0 where it begins, 1 at its end, and half of that where the blade is right in
/// front.
fn swung(burst: &Burst, part: f32) -> f32 {
    let (from, middle, to) = SWINGS;
    let at = f32::from(burst.age) - 1.0 + part - (f32::from(burst.comes) - middle);
    if at < 0.0 { 0.5 + at / (from - middle) / 2.0 } else { 0.5 + at / to / 2.0 }
}

/// The line of its swing, and the way along that.
fn stroke(burst: &Burst) -> (Vec3, Vec3) {
    let at = vec3(burst.at);
    let way = match burst.line {
        Some([from, to]) => (vec3(to) - vec3(from)).normalize_or(Vec3::X),
        // To the left, and down.
        None => (vec3(burst.out).cross(Vec3::Y) - Vec3::Y * 0.3).normalize_or(Vec3::X),
    };
    let on = burst.line.map_or(at, |[from, _]| {
        let from = vec3(from);
        from + way * (at - from).dot(way)
    });
    (on, way)
}

/// How the arm of a mech goes that cuts its way through something. `turn` is that of the mech.
pub fn swings(world: &World, index: usize, turn: Quat, part: f32) -> Option<Swing> {
    let burst = world.bursts(index)?;
    let done = swung(burst, part);
    if !(-0.9..1.6).contains(&done) {
        return None;
    }
    let (_, way) = stroke(burst);
    let back = turn.inverse();
    let ahead = Vec3::NEG_Z;
    let across = back * -way;
    let across = (across - ahead * across.dot(ahead)).normalize_or(Vec3::X);
    let eased = done.clamp(-0.12, 1.0);
    Some(Swing::Sever { ahead, across, done: eased, body: eased.clamp(0.0, 1.0), firm: 1.0 })
}

/// Whether that is the way it cuts: down through what it flies over, or beside it.
pub fn goes_down(rip: &Rip) -> bool {
    rip.into.y < 0
}

/// The way that a blade points which starts here, so that it goes into the wall exactly where the line is, and how surely it
/// is held to that.
pub fn guides(world: &World, index: usize, root: Vec3, own: Vec3, part: f32) -> Option<(Vec3, f32)> {
    if let Some(burst) = world.bursts(index) {
        let done = swung(burst, part);
        let (on, way) = stroke(burst);
        let held = (1.0 - ((done - 0.5).abs() - 0.5) / 0.3).clamp(0.0, 1.0);
        let to = (on + way * (done.clamp(0.0, 1.0) * 2.0 - 1.0) * SPREADS - root).normalize_or(own);
        // Once the mech is past that place the arm goes on by itself.
        let held = if to.dot(vec3(burst.out)) > -0.1 { 0.0 } else { held };
        return Some((own.lerp(to, held).normalize_or(to), held));
    }
    let rip = world.rips(index)?;
    let left = f32::from(rip.starts()) - (f32::from(rip.age()) - 1.0 + part);
    let held = (1.0 - (left - 1.0) / REACHES).clamp(0.0, 1.0);
    let held = held * held * (3.0 - 2.0 * held);
    let at = vec3(rip.line[0]) + way(rip) * along(rip, part);
    let to = (at - root).normalize_or(own);
    Some((own.lerp(to, held).normalize_or(to), held))
}

/// How the view rumbles while the player does it.
pub fn rumbles(world: &World) -> f32 {
    if world.is_in_a_wall(PLAYER) {
        return 0.42;
    }
    world.rips(PLAYER).filter(|rip| along(rip, 0.0) > 0.0).map_or(0.0, |_| 0.34)
}

/// A fight that starts over has no lines in its walls.
fn forget(sim: Res<Sim>, mut seams: ResMut<Seams>) {
    let world = &sim.world;
    seams.each.retain(|seam| seam.over.is_none() || world.wear(seam.landmark).cut.is_some());
}

/// Lets every line grow behind its blade, with sparks that stand out of it.
fn follow(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    look: Res<Look>,
    mut seams: ResMut<Seams>,
    mut fx: ResMut<Fx>,
    mut combat: ResMut<Combat>,
) {
    /// Seconds from one handful of sparks to the next.
    const EVERY: f32 = 1.0 / 60.0;
    let (seconds, part) = (time.delta_secs(), fixed.overstep_fraction());
    let world = &sim.world;
    for index in 0..world.mechs.len() {
        let Some(rip) = world.rips(index) else { continue };
        let (from, way) = (vec3(rip.line[0]), way(rip));
        let long = from.distance(vec3(rip.line[1]));
        let open = seams.each.iter().position(|seam| seam.by == index && seam.over.is_none());
        let number = open.unwrap_or_else(|| {
            let seam = Seam {
                by: index,
                landmark: rip.landmark,
                from,
                way,
                long,
                out: -vec3(rip.into),
                reached: 0.0,
                speed: 0.0,
                over: None,
            };
            seams.each.push(seam);
            seams.each.len() - 1
        });
        let seam = &mut seams.each[number];
        seam.reached = along(rip, part).clamp(0.0, long);
        seam.speed = shown.0[index].velocity.length();
    }
    for burst in &world.ruins.bursts {
        let (Meets::Building { landmark, .. }, Some([from, to])) = (burst.goal, burst.line.map(|line| line.map(vec3))) else {
            continue;
        };
        let (long, done) = (from.distance(to), swung(burst, part));
        if done <= 0.0 || seams.each.iter().any(|seam| seam.landmark == landmark && seam.over.is_some()) {
            continue;
        }
        let known = seams.each.iter().position(|seam| seam.landmark == landmark);
        let number = known.unwrap_or_else(|| {
            let (by, way, out) = (usize::from(burst.by), (to - from) / long, vec3(burst.out));
            seams.each.push(Seam { by, landmark, from, way, long, out, reached: 0.0, speed: 0.0, over: None });
            seams.each.len() - 1
        });
        let seam = &mut seams.each[number];
        // Light runs along all of the wall in that time, however wide it is.
        seam.reached = done.min(1.0) * long;
        seam.speed = long * 60.0 / (SWINGS.0 + SWINGS.2 - SWINGS.1);
        seam.over = (done >= 1.0).then_some(0.0);
    }
    for seam in &mut seams.each {
        match &mut seam.over {
            Some(over) => *over += seconds,
            None if world.rips(seam.by).is_none() && world.bursts(seam.by).is_none() => seam.over = Some(0.0),
            None => {}
        }
    }
    seams.each.retain(|seam| seam.over.is_none_or(|over| over < GLOWS));

    let Seams { each, owed, dice } = &mut *seams;
    let dice = dice.get_or_insert_with(|| Dice(53));
    *owed = (*owed + seconds).min(0.06);
    while *owed >= EVERY {
        *owed -= EVERY;
        for seam in each.iter().filter(|seam| seam.over.is_none() && seam.reached > 0.0 && seam.reached < seam.long) {
            grind(seam, look.shown == Style::Art, dice, &mut fx, &mut combat);
        }
    }
}

/// What flies in a sixtieth of a second where a blade is in a wall.
fn grind(seam: &Seam, art: bool, dice: &mut Dice, fx: &mut Fx, combat: &mut Combat) {
    let Seam { way, out, .. } = *seam;
    let at = seam.from + way * seam.reached + out * 0.8;
    let across = way.cross(out);
    let flicker = 0.8 + 0.4 * dice.unit();
    combat.flash(at + out * 7.0, Vec3::new(1.0, 0.56, 0.26), 0.8e8 * flicker, 0.05);
    let fan = |dice: &mut Dice, fast: f32| {
        // Back along the cut and out of the wall, as from a grinding wheel.
        (out * dice.range(0.25, 1.0) - way * dice.range(0.1, 0.9) + across * dice.spread(0.5)) * dice.range(0.4, 1.0) * fast
            + way * seam.speed * 0.4
    };
    for step in 0..7 {
        let velocity = fan(dice, 95.0);
        let color = if step % 3 == 0 { Vec3::new(8.0, 6.4, 4.2) } else { Vec3::new(7.0, 2.7, 0.7) };
        let life = dice.range(0.35, 0.95);
        let thick = dice.range(0.28, 0.55);
        combat.add(Particle { drag: 1.0, fall: 55.0, ..spark(at, velocity, life, thick, color) });
    }
    // Drops of what the wall was run down from the line for a while.
    let behind = seam.from + way * seam.reached * dice.unit() + out * 1.0;
    let drops = out * dice.range(3.0, 12.0) + Vec3::Y * dice.range(-6.0, 5.0);
    combat.add(Particle { drag: 0.3, fall: 40.0, ..spark(behind, drops, dice.range(0.6, 1.1), 0.34, HOT * 1.2) });
    if !art {
        return;
    }
    fx.glow(at + out, 5.0 * flicker, Vec3::new(7.0, 4.6, 2.6));
    fx.glow(at + out * 2.0, 17.0 * flicker, Vec3::new(0.9, 0.36, 0.1));
    if dice.unit() < 0.4 {
        let velocity = fan(dice, 34.0) + Vec3::Y * 6.0;
        fx.puff(Puff {
            kind: Kind::Smoke,
            born: fx.now,
            life: dice.range(0.7, 1.3),
            at,
            velocity,
            drag: 1.6,
            size: Vec2::new(2.0, 9.0),
            color: Vec3::splat(0.3),
            hide: 0.32,
            seed: dice.unit(),
            weight: -0.1,
        });
    }
}

/// As the blade comes out, light and metal leap out of all of the line.
fn burst(mut happened: MessageReader<Happened>, sim: Res<Sim>, mut combat: ResMut<Combat>) {
    for Happened(event) in happened.read() {
        let EventKind::LandmarkFalls { landmark, .. } = event.kind else { continue };
        let Some([from, to]) = sim.world.wear(landmark).cut.map(|line| line.map(vec3)) else { continue };
        let way = (to - from).normalize_or(Vec3::X);
        let out = out_of(&sim.world.arena.landmarks[landmark], from.midpoint(to), way);
        for step in 0..110 {
            let at = from.lerp(to, step as f32 / 110.0) + out * 0.8;
            let away = out * (22.0 + 26.0 * combat.dice()) + way * (34.0 + 30.0 * combat.dice()) + combat.scatter() * 15.0;
            let color = if step % 3 == 0 { Vec3::new(8.0, 6.6, 4.6) } else { Vec3::new(6.4, 2.4, 0.6) };
            let life = 0.8 + 0.4 * combat.dice();
            combat.add(Particle { drag: 1.2, fall: 44.0, ..spark(at, away, life, 0.42, color) });
        }
        combat.flash(to + out * 6.0, Vec3::new(1.0, 0.6, 0.3), 3.0e8, 0.25);
    }
}

/// What flies as a mech goes in through a wall, and as it comes out on the other side.
#[allow(clippy::too_many_arguments)]
fn break_through(
    mut happened: MessageReader<Happened>,
    sim: Res<Sim>,
    look: Res<Look>,
    mut dust: Local<Option<Dust>>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
) {
    let dust = dust.get_or_insert_with(|| Dust { tint: ruins::DUST, dice: Dice(41) });
    for Happened(event) in happened.read() {
        let (at, way, out) = match event.kind {
            EventKind::BurstIn { at, way } => (vec3(at), vec3(way), false),
            EventKind::BurstOut { at, way } => (vec3(at), vec3(way), true),
            _ => continue,
        };
        info!("a mech bursts {} a building at {at:.0}, at tick {}", if out { "out of" } else { "into" }, sim.world.tick);
        let right = way.cross(Vec3::Y).normalize_or(Vec3::X);
        // In it goes with a ring of sparks and chips, and out with most of the wall.
        let (count, fast, wide) = if out { (90, 150.0, 0.55) } else { (60, 60.0, 1.0) };
        for step in 0..count {
            let angle = step as f32 * 2.4;
            let round = right * angle.cos() + Vec3::Y * angle.sin();
            let from = at + round * (4.0 + 6.0 * combat.dice().abs());
            let away = (way * if out { 1.0 } else { -0.35 } + round * wide * (0.4 + 0.6 * combat.dice().abs())) * fast;
            let color = if step % 3 == 0 { Vec3::new(8.0, 6.2, 4.0) } else { Vec3::new(6.2, 2.3, 0.6) };
            let (life, share) = (0.6 + 0.4 * combat.dice(), 0.7 + 0.5 * combat.dice());
            combat.add(Particle { drag: 1.5, fall: 40.0, ..spark(from, away * share, life, 0.4, color) });
        }
        combat.flash(at + way * if out { 6.0 } else { -6.0 }, Vec3::new(1.0, 0.62, 0.32), 2.4e8, 0.16);
        if look.shown != Style::Art {
            continue;
        }
        let half = Vec3::new(8.0, 9.0, 8.0);
        combat.crumble(at + way * if out { 4.0 } else { 0.0 }, half, way * if out { 130.0 } else { -28.0 }, PropKind::Barrier);
        for (share, many) in if out { [(0.0, 16), (14.0, 10)] } else { [(0.0, 8), (4.0, 0)] } {
            if many > 0 {
                dust.debris(&fx, &mut loose, at + way * share, many, if out { 95.0 } else { 44.0 }, 2.6);
            }
        }
        for step in 0..if out { 26 } else { 14 } {
            let round = right * dust.dice.spread(1.0) + Vec3::Y * dust.dice.spread(1.0);
            let shade = dust.dice.range(0.75, 1.1);
            let speed = if out { way * dust.dice.range(20.0, 130.0) } else { way * -dust.dice.range(4.0, 34.0) };
            let born = fx.now;
            fx.puff(Puff {
                kind: Kind::Smoke,
                born,
                life: dust.dice.range(1.1, 2.4),
                at: at + round * 8.0,
                velocity: speed + round * dust.dice.range(6.0, 26.0),
                drag: 2.2,
                size: Vec2::new(6.0, dust.dice.range(18.0, 30.0)),
                color: ruins::DUST * shade,
                hide: 0.6,
                seed: step as f32 * 0.37 % 1.0,
                weight: -0.1,
            });
        }
    }
}

/// The way out of the wall that a line lies on. Whoever cut it had the wall on their right.
pub fn out_of(mark: &mech_sim::Landmark, middle: Vec3, way: Vec3) -> Vec3 {
    let deck = &mark.blocks[0];
    if mark.fate == mech_sim::Fate::Drops && (middle.y - vec3(deck.max).y).abs() < 0.1 {
        return Vec3::Y;
    }
    -way.cross(Vec3::Y).normalize_or(Vec3::X)
}

/// Draws the lines: a white core that cools from where the blade went in, in the deep glow of metal that runs.
pub(crate) fn draw(seams: &Seams, now: f32, view: &Transform, glow: &mut Quads) {
    const STEPS: usize = 14;
    for seam in &seams.each {
        let Seam { from, way, out, reached, .. } = *seam;
        if reached < 0.5 {
            continue;
        }
        let over = seam.over.unwrap_or(0.0);
        let left = (1.0 - over / GLOWS).powi(2);
        let line = |half: f32, color: Vec3, cools: f32| {
            let point = |step: usize| {
                let share = step as f32 / STEPS as f32;
                // Seconds since the blade was there.
                let ago = (1.0 - share) * reached / seam.speed.max(60.0) + over;
                let hot = (1.0 - ago / cools).max(0.0);
                let waver = 1.0 + 0.16 * (share * 31.0 + now * 23.0).sin() * (share * 13.0 - now * 17.0).cos();
                (from + way * reached * share + out * 0.7, half * waver * (0.4 + 0.6 * hot), (color * hot).extend(left))
            };
            (0..=STEPS).map(point).collect::<Vec<_>>()
        };
        glow.band(&line(4.2, HOT * 0.22, GLOWS), 0.3, view);
        glow.band(&line(1.5, HOT * 1.1, GLOWS), 0.5, view);
        glow.band(&line(0.6, Vec3::new(12.0, 8.0, 4.6), FRESH + 0.4), 0.6, view);
    }
}

/// Seconds from the press of the button until the blade is out again.
#[cfg(test)]
fn takes(rip: &Rip) -> f32 {
    f32::from(rip.starts() + rip.lasts()) / mech_sim::TICKS_PER_SECOND as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::{Arena, Buttons, Input, Tuning, Vec3Fp, fp_int};

    /// A blade that starts at the mech's hand ends well inside the wall, all along it.
    #[test]
    fn the_blade_is_in_the_wall_from_one_edge_to_the_other() {
        for landmark in [0, 6] {
            let mut world = World::new(Arena::colony(), Tuning { topple_on: Fp::ONE, ..default() }, 1);
            let block = world.arena.landmarks[landmark].blocks[0];
            let over = if landmark == 6 { block.max.y } else { Fp::ZERO };
            let at = Vec3Fp { x: block.middle().x, y: over, z: block.max.z + fp_int(26) };
            for tick in 0..60 {
                world.mechs[0].position = at;
                let buttons = if tick == 0 { Buttons::BLADE } else { Buttons::default() };
                world.step(&[Input { buttons, ..default() }]);
            }
            world.step(&[Input { buttons: Buttons::SHOULDERS, ..default() }]);
            assert!(world.rips(0).is_some_and(|rip| takes(rip) < 1.5), "{landmark}");
            let mut inside = 0;
            while let Some(rip) = world.rips(0).cloned() {
                let (body, own) = (vec3(world.mechs[0].position), stands(&world, 0).unwrap());
                let hand = if goes_down(&rip) { Vec3::new(2.6, 9.0, 0.6) } else { Vec3::new(8.8, 12.0, 0.0) };
                let root = body + own * hand;
                let (to, held) = guides(&world, 0, root, own * Vec3::X, 1.0).unwrap();
                let along = along(&rip, 1.0);
                if (0.0..vec3(rip.line[0]).distance(vec3(rip.line[1]))).contains(&along) {
                    inside += 1;
                    assert_eq!(held, 1.0);
                    let deep = (root + to * 24.0 - vec3(rip.line[0])).dot(vec3(rip.into));
                    assert!(deep > 5.0, "{landmark}: only {deep} m of it at {along}");
                }
                world.step(&[default()]);
            }
            assert!(inside > 8 && world.wear(landmark).cut.is_some(), "{landmark}: {inside}");
            let line = world.wear(landmark).cut.unwrap().map(vec3);
            let out = out_of(&world.arena.landmarks[landmark], line[0].midpoint(line[1]), (line[1] - line[0]).normalize());
            assert!(out.dot(if landmark == 6 { Vec3::Y } else { Vec3::Z }) > 0.99, "{out}");
        }
    }
}
