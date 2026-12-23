//! The lightning of a storm on cables: what crawls down them while it gathers, and the bolts that leave their ends.
//! Where the cables are comes from the detailed look (art.rs), or near enough from the simulation in the plain one.

use crate::Draw;
use crate::art::{self, Drawn};
use crate::combat::{self, Combat, Particle, Quads, Sides, draw_bolt, spark};
use crate::look::{Look, Style};
use crate::sim::{Happened, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::mech::Mech as Body;
use mech_sim::EventKind;

/// Seconds that a bolt is there, and that it takes to fade at the end of them.
const LIFE: f32 = 0.22;
const FADES: f32 = 0.14;
/// How many of the cables have a spark leap over to the next one, or down to the ground.
const LEAPS: usize = 4;
/// The ground is struck from this near, in metres.
const DOWN: f32 = 16.0;
/// Where the hoop is in the plain look, over the feet.
const HOOP: Vec3 = Vec3::new(0.0, 13.0, 0.0);

/// What is in the air right now, and in the cables of every mech that has any.
#[derive(Resource, Default)]
pub struct Tempest {
    bolts: Vec<Bolt>,
    storms: Vec<Storm>,
}

struct Bolt {
    owner: usize,
    from: Vec3,
    to: Vec3,
    /// Whether it strikes somebody, and not just something that flies.
    foe: bool,
    seed: u32,
    age: f32,
}

/// The cables of one mech with something in them.
struct Storm {
    owner: usize,
    /// How much, from 0 to 1.
    full: f32,
    cables: Vec<[Vec3; 3]>,
    /// The ground under it.
    floor: f32,
    /// Changes many times a second, and the sparks with it.
    seed: u32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Tempest>()
        .add_systems(Update, (gather, strike).chain().in_set(Draw::Effects).before(combat::draw).after(art::flames));
}

/// Follows the cables of whoever has a storm in them.
fn gather(
    sim: Res<Sim>,
    sides: Sides,
    shown: Res<Shown>,
    look: Res<Look>,
    bodies: Query<(&Drawn, &Body)>,
    mut tempest: ResMut<Tempest>,
    mut combat: ResMut<Combat>,
) {
    tempest.storms.clear();
    let detailed = look.shown == Style::Art;
    for (index, mech) in sim.world.mechs.iter().enumerate().filter(|(_, mech)| mech.alive()) {
        if mech.storm(&sim.world.rig(index)).is_none() {
            continue;
        }
        let at = shown.0[index].position;
        let full = if mech.stings() { 1.0 } else { 0.4 };
        let body = bodies.iter().find(|(drawn, _)| detailed && drawn.mech == index).map(|(_, body)| body);
        let hot = sides.right_hand(index).hot;
        let flicker = 0.8 + 0.2 * combat.dice();
        combat.flash(at + HOOP, hot * 0.2 + 0.25, 1.1e8 * full * flicker, 0.05);
        tempest.storms.push(Storm {
            owner: index,
            full,
            cables: body.map(|body| body.cables().collect()).unwrap_or_default(),
            floor: art::floor_under(&sim, at),
            seed: sim.world.tick / 3 * 41 + index as u32 * 7_919,
        });
    }
}

/// Lets a cable go for each bolt, and burns where it lands.
fn strike(
    mut happened: MessageReader<Happened>,
    time: Res<Time>,
    sim: Res<Sim>,
    sides: Sides,
    shown: Res<Shown>,
    look: Res<Look>,
    mut bodies: Query<(&Drawn, &mut Body)>,
    mut tempest: ResMut<Tempest>,
    mut combat: ResMut<Combat>,
) {
    let seconds = time.delta_secs();
    tempest.bolts.iter_mut().for_each(|bolt| bolt.age += seconds);
    tempest.bolts.retain(|bolt| bolt.age < LIFE);
    for Happened(event) in happened.read() {
        let EventKind::Stung { to, foe } = event.kind else { continue };
        let (owner, to, chance) = (event.mech, vec3(to), combat.dice());
        let body = bodies.iter_mut().find(|(drawn, _)| drawn.mech == owner && look.shown == Style::Art);
        let from = body.and_then(|(_, mut body)| body.lash(to, chance)).unwrap_or(shown.0[owner].position + HOOP);
        let seed = sim.world.tick.wrapping_mul(31).wrapping_add(tempest.bolts.len() as u32 * 1_237);
        tempest.bolts.push(Bolt { owner, from, to, foe, seed, age: 0.0 });
        let hot = sides.right_hand(owner).hot;
        combat.flash(to, hot * 0.15 + 0.5, if foe { 2.4e8 } else { 7.0e7 }, 0.14);
        for _ in 0..if foe { 16 } else { 8 } {
            let away = combat.scatter().normalize_or(Vec3::Y) * (45.0 + 30.0 * combat.dice());
            combat.add(Particle { drag: 1.6, fall: 40.0, ..spark(to, away, 0.4, 0.3, hot * 0.5 + 2.0) });
        }
    }
}

/// Draws every bolt, and what runs down the cables.
pub(crate) fn draw(tempest: &Tempest, hot_of: impl Fn(usize) -> Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    for bolt in &tempest.bolts {
        let hot = hot_of(bolt.owner);
        // It takes another way there a few times before it goes out.
        let seed = bolt.seed.wrapping_add((bolt.age * 30.0) as u32 * 977);
        let left = 1.0 - ((bolt.age - (LIFE - FADES)) / FADES).clamp(0.0, 1.0);
        let strong = (0.8 + 0.2 * (now * 140.0).sin()) * left * left * if bolt.foe { 1.0 } else { 0.6 };
        draw_bolt((bolt.from, bolt.to), seed, (strong, if bolt.foe { 1.0 } else { 0.6 }), hot, view, glow);
        let wide = if bolt.foe { 9.0 } else { 6.0 };
        glow.spot(bolt.to, wide * strong, view, hot.extend(1.0) * strong);
        glow.spot(bolt.to, 0.4 * wide * strong, view, Vec4::splat(6.0) * strong);
    }
    for storm in &tempest.storms {
        draw_storm(storm, hot_of(storm.owner), now, view, glow);
    }
}

fn draw_storm(storm: &Storm, hot: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    const STEPS: usize = 8;
    for (index, &[top, bend, end]) in storm.cables.iter().enumerate() {
        // Knots of light run down it, one after another, and each cable is at another place in that.
        let pulse = |share: f32| (0.5 + 0.5 * (share * 9.0 - now * 26.0 + index as f32 * 2.1).sin()).powi(3);
        let run = |half: f32, color: Vec3| {
            let point = |step: usize| {
                let share = step as f32 / STEPS as f32;
                let at = if share < 0.5 { top.lerp(bend, share * 2.0) } else { bend.lerp(end, share * 2.0 - 1.0) };
                let bright = (0.2 + 0.8 * pulse(share)) * (0.3 + 0.7 * share) * storm.full;
                (at, half * (0.6 + 0.6 * bright), (color * bright).extend(1.0))
            };
            (0..=STEPS).map(point).collect::<Vec<_>>()
        };
        glow.band(&run(1.0, hot * 0.45), 0.4, view);
        glow.band(&run(0.26, hot * 0.5 + 3.0), 0.6, view);
        let flicker = 0.75 + 0.25 * (now * 90.0 + index as f32 * 1.7).sin();
        glow.spot(end, 2.6 * storm.full * flicker, view, (hot * storm.full).extend(1.0));
        glow.spot(end, 0.9 * storm.full * flicker, view, Vec4::splat(5.0 * storm.full));
    }
    let count = storm.cables.len();
    for leap in 0..LEAPS.min(count) {
        let dice = storm.seed.wrapping_add(leap as u32 * 613).wrapping_mul(2_654_435_761) >> 8;
        let one = dice as usize % count;
        let from = storm.cables[one][2];
        // Down, if there is anything to go to, or to another cable that isn't right across.
        let to = if leap % 2 == 0 && from.y - storm.floor < DOWN {
            Vec3::new(from.x, storm.floor + 0.3, from.z) + (from - storm.cables[one][0]).with_y(0.0) * 0.6
        } else {
            storm.cables[(one + 1 + dice as usize / count % 2) % count][2]
        };
        draw_bolt((from, to), dice, (0.55 * storm.full, 0.24), hot, view, glow);
    }
}
