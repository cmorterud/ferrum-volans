//! What is seen of a mech that has got hold of another: the hit, whatever breaks on the back of the one it holds, the ring
//! that shuts on that one, and the sparks where it is dragged along something. Who holds whom and for how long, the
//! simulation says (`mech_sim::grab`), and how both hold themselves is in the art's stances.

use crate::Draw;
use crate::combat::{Combat, Quads, spark};
use crate::sim::{Happened, PLAYER, Shown, Sim, vec3};
use bevy::prelude::*;
use mech_sim::{Event, EventKind, Fp, Grip, Mech, TICKS_PER_SECOND, World};

/// Hot metal, and what a dash that breaks free throws off.
const HOT: Vec3 = Vec3::new(4.4, 2.3, 0.9);
const FREE: Vec3 = Vec3::new(1.8, 3.2, 5.2);
/// The ring, as it closes and as it is shut.
const CLOSES: Vec3 = Vec3::new(7.0, 0.7, 0.35);
const SHUT: Vec3 = Vec3::new(9.0, 8.0, 6.0);
/// What a trigger does for whoever holds somebody.
pub const THROWS: &str = "FIRE TO THROW";
/// Seconds before a grab from which on it stretches out its arms, and from which on whom it is about to hit is warned.
const REACHES: f32 = 0.55;
const WARNS: f32 = 0.7;
/// How long it takes to press a key once it is called for, in ticks.
const HAND: i32 = 9;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (strike, scrape).after(Draw::Camera).before(Draw::Effects));
}

/// Scripted runs stay as they were, unless they are asked for this.
pub fn switch(on: bool) -> Fp {
    if on { Fp::ONE } else { Fp::ZERO }
}

/// Whether both of them feel this, and not only whose event it is.
pub fn concerns(event: &Event) -> bool {
    let other = match event.kind {
        EventKind::Grabbed { other, .. }
        | EventKind::Smashed { other, .. }
        | EventKind::Crashed { other, .. }
        | EventKind::Threw { other, .. } => other,
        EventKind::BrokeFree { from } => from,
        EventKind::Slipped { by } => by,
        _ => return false,
    };
    event.mech == PLAYER || other == PLAYER
}

/// How hard the view is shaken by it.
pub fn shakes(event: &Event) -> f32 {
    if !concerns(event) {
        return if (event.mech, event.kind) == (PLAYER, EventKind::Strained) { 0.2 } else { 0.0 };
    }
    match event.kind {
        EventKind::Slipped { .. } => 0.4,
        EventKind::Threw { .. } => 0.6,
        EventKind::Smashed { heavy: false, .. } => 0.55,
        _ => 1.0,
    }
}

/// How far a mech has stretched out its arms for whom it is about to hit, from 0 to 1.
pub fn reaches(world: &World, index: usize) -> f32 {
    if !world.grabs() || world.mechs[index].burn_ticks == 0 {
        return 0.0;
    }
    let soon = (0..world.mechs.len()).filter(|other| *other != index).filter_map(|other| world.rushes(index, other)).min();
    soon.map_or(0.0, |left| ((REACHES - left.to_num::<f32>()) / 0.2).clamp(0.0, 1.0))
}

/// What the pilot has to do about it, and whether at once.
pub fn warning(world: &World) -> Option<(&'static str, bool)> {
    if let Some(grip) = world.grip(PLAYER) {
        let window = i32::from((world.tuning.grab_window * TICKS_PER_SECOND).to_num::<u16>()) / 2;
        return Some(if grip.wasted {
            ("TOO SOON: WAIT FOR THE NEXT RING", false)
        } else if grip.left <= window + HAND && grip.left >= -window {
            ("DASH", true)
        } else {
            ("DASH AS THE RING SHUTS", false)
        });
    }
    let (_, left) = world.grab_comes(PLAYER)?;
    (left < Fp::from_num(WARNS)).then_some(("DODGE", true))
}

/// What a trigger does now, while the player holds somebody.
pub fn hint(mech: &Mech) -> Option<&'static str> {
    mech.grab.holds().map(|_| THROWS)
}

/// The ring that shuts on the player, `ahead` seconds after the last tick. The thin one stands where it will be shut.
pub fn draw_ring(world: &World, middle: Vec3, ahead: f32, view: &Transform, glow: &mut Quads) {
    /// How large it is then, and how much larger when it opens.
    const LEAST: f32 = 10.0;
    const WIDER: f32 = 21.0;
    let Some(Grip { left, whole, now, wasted }) = world.grip(PLAYER) else { return };
    let moves = if world.mechs[PLAYER].grab.still > 0 { 0.0 } else { ahead * TICKS_PER_SECOND as f32 };
    let open = ((left as f32 - moves) / f32::from(whole)).clamp(0.0, 1.0);
    let across = (*view.right(), *view.up());
    if wasted {
        glow.ring(middle, across, LEAST + WIDER * open, 0.3, (Vec3::splat(0.5)).extend(1.0));
        return;
    }
    let color = if now { SHUT } else { CLOSES * (1.0 - 0.6 * open) };
    glow.ring(middle, across, LEAST, if now { 0.5 } else { 0.22 }, (color * 0.6).extend(1.0));
    glow.ring(middle, across, LEAST + WIDER * open, if now { 1.3 } else { 0.5 + 0.5 * (1.0 - open) }, color.extend(1.0));
}

fn strike(mut happened: MessageReader<Happened>, shown: Res<Shown>, mut combat: ResMut<Combat>) {
    for Happened(event) in happened.read() {
        let Some(mech) = shown.0.get(event.mech) else { continue };
        let middle = mech.position + Vec3::Y * 10.0;
        match event.kind {
            EventKind::Grabbed { at, .. } => {
                let at = vec3(at);
                combat.explode(at, 1.2, HOT * 0.5);
                combat.surge(at, mech.velocity * 0.5, 44.0, HOT, 2.0e8);
            }
            EventKind::Smashed { at, way, heavy, .. } => {
                let (at, way) = (vec3(at), vec3(way));
                combat.explode(at, if heavy { 1.8 } else { 0.7 }, HOT * 0.5);
                if heavy {
                    combat.surge(at + way * 6.0, way * 30.0, 40.0, HOT * 0.8, 3.0e8);
                }
            }
            EventKind::Crashed { at, .. } => {
                let at = vec3(at);
                combat.explode(at, 3.4, HOT * 0.7);
                combat.surge(at, Vec3::ZERO, 66.0, HOT, 7.0e8);
            }
            EventKind::Threw { way, .. } => combat.surge(middle + vec3(way) * 7.0, vec3(way) * 90.0, 34.0, HOT, 3.0e8),
            EventKind::BrokeFree { .. } => {
                combat.explode(middle, 1.8, FREE * 0.6);
                combat.surge(middle, Vec3::ZERO, 58.0, FREE, 6.0e8);
            }
            EventKind::Slipped { .. } => combat.surge(middle, mech.velocity * 0.4, 24.0, FREE, 1.0e8),
            _ => {}
        }
    }
}

/// Somebody's back leaves sparks along the ground.
fn scrape(time: Res<Time>, sim: Res<Sim>, shown: Res<Shown>, mut combat: ResMut<Combat>, mut owed: Local<f32>) {
    /// Seconds from one handful to the next.
    const EVERY: f32 = 1.0 / 60.0;
    *owed = (*owed + time.delta_secs()).min(0.06);
    while *owed >= EVERY {
        *owed -= EVERY;
        for (mech, shown) in sim.world.mechs.iter().zip(&shown.0).filter(|(mech, _)| mech.grab.scrapes) {
            let feet = shown.position - shown.velocity * *owed + Vec3::Y * 0.6;
            for _ in 0..4 {
                let away = combat.scatter();
                let velocity = shown.velocity * (0.5 + 0.2 * combat.dice()) + away * 26.0 + Vec3::Y * 24.0;
                let life = 0.45 + 0.2 * combat.dice();
                combat.add(spark(feet + away * 2.5 * Vec3::new(1.0, 0.0, 1.0), velocity, life, 0.4, HOT * 1.3));
            }
            if mech.grab.still == 0 && combat.dice() > 0.2 {
                combat.puff(feet, shown.velocity * 0.25 + Vec3::Y * 8.0, 0.9, (2.5, 8.0), Vec3::splat(0.4), 0.3);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::{Bot, Buttons, Hold, Input, Level, Place};

    /// The rival is about to hit the player, then has them, and lets go at last.
    #[test]
    fn whoever_is_grabbed_is_told_when_to_dash_and_the_ring_is_there() {
        let mut tuning = crate::nerve::tuning(true);
        tuning.grab_on = Fp::ONE;
        // With nothing to run into.
        let mut sim = Sim::new(Place::FrozenSea, Fight::Duel, tuning, &[default(); 2]);
        assert_eq!(warning(&sim.world), None);
        let mut said = Vec::new();
        for _ in 0..900 {
            let (me, them) = (sim.world.mechs[0].middle(), sim.world.mechs[1].middle());
            let look = |way: mech_sim::Vec3Fp| Input { yaw: mech_sim::math::yaw_of(way.flat()), ..Input::default() };
            // It charges as far as it goes, and lets go.
            let rival = &sim.world.mechs[1];
            let charges = rival.burn_ticks == 0 && rival.charge < Fp::ONE && !rival.grab.busy();
            let buttons = if charges { Buttons::AFTERBURNER } else { Buttons::default() };
            sim.world.step(&[look(them - me), Input { buttons, ..look(me - them) }]);
            if let Some((words, _)) = warning(&sim.world)
                && said.last() != Some(&words)
            {
                said.push(words);
            }
            if sim.world.mechs[1].grab.holds().is_some() {
                assert!(hint(&sim.world.mechs[1]).is_some() && sim.world.mechs[0].grab.hold == Hold::Held(1));
            }
        }
        assert!(said.starts_with(&["DODGE", "DASH AS THE RING SHUTS", "DASH"]), "{said:?}");
    }

    #[test]
    #[ignore = "a tool: cargo test -p mech-app --release scripted_grabs -- --ignored --nocapture"]
    fn when_scripted_grabs_happen() {
        // The first is who plays in a scripted run.
        let seeds = 900..901_u32;
        let ticks = 7_200;
        let run = |place: Place, level: Level, seed: u32| {
            let mut tuning = crate::nerve::tuning(false);
            let always = mech_sim::fp_int(100);
            (tuning.grab_on, tuning.grab_bot, tuning.normal_grabs, tuning.easy_grabs) = (Fp::ONE, always, always, always);
            let mut sim = Sim::new(place, Fight::Duel, tuning, &[default(); 2]).at(level);
            sim.world.ruins.breaks = place == Place::Colony;
            let mut own = Bot::new(seed, sim.player().aim_yaw).with_blade(0);
            let mut said = String::new();
            for _ in 0..ticks {
                let mut inputs = vec![own.think(&sim.world, PLAYER)];
                inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1)));
                sim.world.step(&inputs);
                for event in &sim.world.events {
                    let what = match event.kind {
                        EventKind::Grabbed { .. } => "\n   GRABS",
                        EventKind::Smashed { heavy: true, .. } => "building",
                        EventKind::Smashed { .. } => "smash",
                        EventKind::Crashed { .. } => "crash",
                        EventKind::Threw { .. } => "throws",
                        EventKind::BrokeFree { .. } => "free",
                        _ => continue,
                    };
                    said += &format!("{what} {} {}, ", event.mech, sim.world.tick);
                }
            }
            if !said.is_empty() {
                println!("{place:?} {} {seed}: {said}", level.name());
            }
        };
        std::thread::scope(|all| {
            for place in [Place::Colony, Place::Forge, Place::Refinery, Place::Drum] {
                let seeds = seeds.clone();
                all.spawn(move || seeds.for_each(|seed| Level::ALL.iter().for_each(|level| run(place, *level, seed))));
            }
        });
    }
}
