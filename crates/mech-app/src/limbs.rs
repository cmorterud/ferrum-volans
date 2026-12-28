//! Mechs that lose an arm and fight on. Who loses which one, the simulation says. mech-art takes it off the model, in its limbs.rs,
//! and this is what goes between the two, with the fire, sparks and smoke that go with it.

use crate::Draw;
use crate::art::{Drawn, Root};
use crate::combat::{Combat, Look, Particle, spark};
use crate::editor::Editor;
use crate::look::art_shows;
use crate::menu::{Menu, on_stage};
use crate::sim::{Happened, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_art::fx::{Dice, Fx};
use mech_art::limbs::{Blow, Stump, Surgery, Torn};
use mech_art::mech::Mech as Body;
use mech_art::severed::Chunk;
use mech_sim::EventKind;

/// Seconds for which what flies off smokes and burns, and for which the stump smokes the most.
const TRAILS: f32 = 2.6;
const BURNS: f32 = 1.5;
const SMOKES: f32 = 7.0;
/// Sparks out of a cable that is still live.
const LIVE: Vec3 = Vec3::new(2.6, 4.2, 9.0);
const MOLTEN: Vec3 = Vec3::new(6.0, 2.4, 0.6);

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (burst, smoke).after(Draw::Art).before(Draw::Effects).run_if(art_shows));
}

/// Takes arms off the models of mechs that have lost them, and puts them back on whoever has both again. Behind the menu
/// and in the hangar everybody is whole.
pub fn tear(
    sim: Res<Sim>,
    shown: Res<Shown>,
    root: Res<Root>,
    (menu, editor): (Res<Menu>, Res<Editor>),
    mut happened: MessageReader<Happened>,
    mut surgery: Surgery,
    mut bodies: Query<(Entity, &Drawn, &mut Body, Option<&Stump>)>,
    mut dice: Local<Option<Dice>>,
) {
    let dice = dice.get_or_insert_with(|| Dice(911));
    let blows: Vec<_> = happened
        .read()
        .filter_map(|Happened(event)| match event.kind {
            EventKind::LostArm { left, way } => Some((event.mech, left, vec3(way).normalize_or_zero())),
            _ => None,
        })
        .collect();
    let whole = on_stage(menu, editor);
    for (entity, drawn, mut body, stump) in &mut bodies {
        let Some(mech) = sim.world.mechs.get(drawn.mech).filter(|_| !whole) else {
            if let Some(stump) = stump {
                surgery.put_back(entity, &mut body, stump);
            }
            continue;
        };
        let gone = mech.lost.any().then_some(mech.lost.left);
        match (stump, gone) {
            (Some(stump), gone) if gone != Some(stump.left) => surgery.put_back(entity, &mut body, stump),
            (None, Some(left)) => {
                info!("mech {} has lost an arm at tick {}, left: {left}", drawn.mech, sim.world.tick);
                let blow = blows.iter().find(|(who, side, _)| *who == drawn.mech && *side == left);
                let going = shown.0.get(drawn.mech).map_or(Vec3::ZERO, |shown| shown.velocity);
                let blow = blow.map(|(.., way)| Blow { going, way: *way, dice: dice.ball() });
                surgery.tear_off(entity, &mut body, left, root.0, blow);
            }
            _ => {}
        }
    }
}

/// The moment itself: a blast in the shoulder that throws metal the way the arm goes.
fn burst(
    mut happened: MessageReader<Happened>,
    shown: Res<Shown>,
    bodies: Query<(&Drawn, &Body)>,
    mut combat: ResMut<Combat>,
    mut fx: ResMut<Fx>,
    mut dice: Local<Option<Dice>>,
) {
    let dice = dice.get_or_insert_with(|| Dice(577));
    for Happened(event) in happened.read() {
        let EventKind::LostArm { left, way } = event.kind else { continue };
        let Some((_, body)) = bodies.iter().find(|(drawn, _)| drawn.mech == event.mech) else { continue };
        let going = shown.0.get(event.mech).map_or(Vec3::ZERO, |shown| shown.velocity);
        let side = body.turn * if left { Vec3::NEG_X } else { Vec3::X };
        let at = body.point(if left { "shoulder_L" } else { "shoulder_R" }, Vec3::new(if left { -4.6 } else { 4.6 }, 12.4, 0.0));
        let away = (side + vec3(way).normalize_or_zero() * 0.8 + Vec3::Y * 0.5).normalize_or(side);
        fx.explosion(at, 7.0, dice);
        combat.surge(at, going * 0.6, 30.0, Vec3::new(5.0, 2.6, 1.0), 3.0e8);
        for step in 0..70 {
            let fast = 30.0 + 75.0 * combat.dice().abs();
            let velocity = going * 0.7 + (away + combat.scatter() * 0.7) * fast;
            let color = if step % 4 == 0 { LIVE } else { MOLTEN };
            let (life, thick) = (0.55 + 0.35 * combat.dice(), 0.26 + 0.1 * combat.dice());
            let place = at + combat.scatter() * 1.6;
            combat.add(Particle { drag: 1.4, fall: 40.0, ..spark(place, velocity, life, thick, color) });
        }
    }
}

/// Smoke behind what flies off, and out of what is left. Long after that a live cable still spits now and then.
fn smoke(
    time: Res<Time>,
    shown: Res<Shown>,
    chunks: Query<(&Transform, &Chunk, &Torn)>,
    stumps: Query<(&Drawn, &Body, &Stump)>,
    mut combat: ResMut<Combat>,
    mut owed: Local<f32>,
) {
    /// Seconds from one bit of it to the next.
    const EVERY: f32 = 1.0 / 45.0;
    *owed = (*owed + time.delta_secs()).min(0.1);
    let steps = (*owed / EVERY) as u32;
    *owed -= steps as f32 * EVERY;
    for _ in 0..steps {
        for (place, chunk, torn) in chunks.iter().filter(|(_, chunk, _)| chunk.age < TRAILS) {
            let left = 1.0 - chunk.age / TRAILS;
            let at = place.transform_point(torn.end) - chunk.velocity * time.delta_secs() * combat.dice().abs();
            let velocity = chunk.velocity * 0.2 + combat.scatter() * 3.0 + Vec3::Y * 3.0;
            combat.puff(at, velocity, 1.3, (1.2, 5.0), Vec3::splat(0.07), 0.5 * left);
            // It burns, so that it is seen from afar.
            if chunk.age < BURNS {
                let fire = Particle { kind: Look::Glow, fall: -6.0, to: 0.4, ..spark(at, velocity, 0.3, 2.2, MOLTEN * 0.4) };
                combat.add(fire);
            }
            if combat.dice() < left * 1.6 - 1.0 {
                let velocity = chunk.velocity * 0.5 + combat.scatter() * 24.0;
                combat.add(Particle { fall: 40.0, ..spark(at, velocity, 0.5, 0.2, MOLTEN) });
            }
        }
        for (drawn, body, stump) in stumps.iter().filter(|(drawn, ..)| drawn.present) {
            let age = time.elapsed_secs() - stump.born;
            let going = shown.0.get(drawn.mech).map_or(Vec3::ZERO, |shown| shown.velocity);
            let (at, out) = stump.end(body);
            let left = 1.0 - age / SMOKES;
            // A dark trail tells from afar who has lost one.
            let lately = left.max(0.0);
            let velocity = going * 0.62 + out * 4.0 + combat.scatter() * 2.5 + Vec3::Y * 6.0;
            combat.puff(at + out * 0.4, velocity, 0.8 + 0.6 * lately, (1.1, 5.2), Vec3::splat(0.045), 0.34 + 0.26 * lately);
            if combat.dice() < lately * 2.2 - 0.8 {
                let velocity = going * 0.94 + out * 3.0 + combat.scatter() * 2.0 + Vec3::Y * 5.0;
                combat.add(Particle { kind: Look::Glow, fall: -8.0, to: 0.3, ..spark(at, velocity, 0.28, 1.3, MOLTEN * 0.45) });
            }
            // Often at first.
            let often = if left > 0.0 { 0.06 } else { 0.022 };
            if combat.dice().abs() > often {
                continue;
            }
            for _ in 0..12 {
                let velocity = going * 0.85 + (out + combat.scatter() * 0.9) * (16.0 + 14.0 * combat.dice());
                let life = 0.35 + 0.2 * combat.dice();
                combat.add(Particle { fall: 34.0, ..spark(at, velocity, life, 0.15, LIVE) });
            }
            let glow = Particle { kind: Look::Glow, drag: 0.0, fall: 0.0, to: 0.6, ..spark(at, going, 0.1, 2.2, LIVE * 0.5) };
            combat.add(glow);
            combat.flash(at, Vec3::new(0.5, 0.7, 1.0), 1.5e7, 0.08);
        }
    }
}
