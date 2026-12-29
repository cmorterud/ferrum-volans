//! Whether every beam comes out of its barrel and runs along it, as both are drawn: the mechs are made from the real models and
//! moved by the game's own systems, only without a window.

use super::*;
use crate::combat::{self, Combat, Guns};
use crate::design::Design;
use bevy::ecs::schedule::ScheduleLabel;
use mech_art::bare;
use mech_sim::{Arena, Buttons, Input, JOINED, Solid, Tuning, Vec3Fp, World as SimWorld, fp_int};
use std::time::Duration;

/// How far a beam may be off its barrel in any frame, in degrees, and how far from the end of the barrel it may begin, in meters.
const OFF: f32 = 1.0;
const APART: f32 = 0.05;
/// How far the line of a barrel may pass by the place that the simulation burns, in meters. The simulation has every gun in one
/// place, and a drawn one is where the arm has it, so something right in front of the muzzle doesn't count.
const PAST: f32 = 1.0;
const RIGHT_IN_FRONT: f32 = 25.0;
/// How far a gun may turn from one frame to the next to be on its beam, in degrees.
const SNAPS: f32 = 10.0;

const RIGHT: Buttons = Buttons::RIGHT_HAND;
const LEFT: Buttons = Buttons::LEFT_HAND;
const BOTH: Buttons = RIGHT.with(LEFT);
const NONE: Buttons = Buttons(0);

/// Every weapon that burns or shoots a line, on a mech that carries it: which triggers it takes, from which tick to which, when
/// its beam comes, and what it has pulled the rest of the time.
struct Gun {
    what: &'static str,
    design: &'static str,
    pulls: Buttons,
    ticks: (u32, u32),
    comes: u32,
    /// Pulled from the start, so that it stands steady by then.
    before: Buttons,
}

const fn gun(what: &'static str, design: &'static str, pulls: Buttons, ticks: (u32, u32), comes: u32) -> Gun {
    Gun { what, design, pulls, ticks, comes, before: NONE }
}

const GUNS: [Gun; 13] = [
    gun("groundswell", "groundswell", RIGHT, (60, 200), 218),
    Gun { before: LEFT, ..gun("groundswell, braced", "groundswell", BOTH, (60, 150), 168) },
    gun("seawall", "seawall", RIGHT, (60, 200), 90),
    gun("solstice", "lamplighter", RIGHT, (60, 250), 126),
    gun("volute", "ammonite", RIGHT, (60, 200), 218),
    gun("twin, right", "crosscurrent", RIGHT, (60, 62), 87),
    gun("twin, left", "crosscurrent", LEFT, (60, 62), 87),
    gun("twin, joined", "crosscurrent", BOTH, (60, 62), 108),
    gun("marlin", "marlin", RIGHT, (60, 62), 82),
    Gun { before: LEFT, ..gun("marlin, steady", "marlin", BOTH, (60, 62), 82) },
    gun("plumbline", "surveyor", RIGHT, (60, 140), 132),
    gun("loom, right", "[parts]\nright_hand = \"loom\"", RIGHT, (60, 62), 96),
    gun("loom, left", "weathervane", LEFT, (60, 62), 96),
];

/// What goes on while it fires.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Scene {
    /// The other mech stands there.
    Still,
    /// It dashes across, near enough to be hard to follow.
    Runs,
    /// It is high up over it.
    High,
    /// The one that fires is in the air itself, over the other one, and flies sideways.
    Low,
    /// Nobody is there, and the player looks round as the beam comes, half a turn in a second.
    Turns,
    /// A wall is close in front of it.
    Wall,
}

const SCENES: [Scene; 6] = [Scene::Still, Scene::Runs, Scene::High, Scene::Low, Scene::Turns, Scene::Wall];

/// What was worst while it burned.
#[derive(Default)]
struct Worst {
    frames: u32,
    off: f32,
    apart: f32,
    past: f32,
    /// How far the gun turned from one frame to the next as its beam came, and how far the beam swung round in all.
    jump: f32,
    swings: f32,
}

#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Tick;

#[derive(Resource, Default)]
struct Seen {
    worst: Worst,
    was: [Option<Vec3>; 2],
    first: Option<Vec3>,
    /// Where the beam out of each hand ended in the last tick, and where it does in this one.
    ends: [Option<(u32, Vec3, Vec3)>; 2],
}

fn look_at_it(
    (sim, combat, shown): (Res<Sim>, Res<Combat>, Res<Shown>),
    look: Res<Look>,
    fixed: Res<Time<Fixed>>,
    guns: Guns,
    mut seen: ResMut<Seen>,
) {
    let Seen { worst, was, first, ends } = &mut *seen;
    let body = guns.iter().find(|(drawn, _)| drawn.mech == PLAYER).expect("it is drawn").1;
    let drawn = combat::drawn_beams((&sim, &combat, &shown), &look, &guns, 1.0 - fixed.overstep_fraction());
    for (side, hand) in [Slot::RightHand, Slot::LeftHand].into_iter().enumerate() {
        let Some((end, way)) = body.barrel(hand == Slot::LeftHand) else { continue };
        let own: Vec<_> = drawn.iter().filter(|(owner, slot, ..)| (*owner, *slot) == (PLAYER, hand)).collect();
        // A fan's beams spread to both sides of its barrel, and those in the middle go along it.
        let middle = own.iter().skip(own.len().saturating_sub(1) / 2).take(2 - own.len() % 2);
        let along = middle.map(|(.., from, to)| (to - from).normalize()).sum::<Vec3>();
        if let Some((.., from, _)) = own.first() {
            worst.frames += 1;
            worst.off = worst.off.max(along.angle_between(way).to_degrees());
            worst.swings = worst.swings.max(first.get_or_insert(along).angle_between(along).to_degrees());
            worst.apart = worst.apart.max(from.distance(end));
            worst.jump = worst.jump.max(was[side].map_or(0.0, |was| was.angle_between(way).to_degrees()));
        }
        // Between two ticks a beam is drawn on its way from the one to the other.
        let tick = sim.world.tick;
        let burns = |beam: &&mech_sim::Beam| usize::from(beam.owner) == PLAYER && Slot::MOUNTS[usize::from(beam.mount)] == hand;
        if let Some(beam) = sim.world.beams.iter().find(burns).filter(|_| own.len() == 1) {
            let to = vec3(beam.to);
            let (_, before, to) = match ends[side] {
                Some(known) if known.0 == tick => known,
                Some((_, _, last)) if last.distance(to) < 40.0 => (tick, last, to),
                _ => (tick, to, to),
            };
            ends[side] = Some((tick, before, to));
            // Two guns that join burn along a line between them.
            let start = if beam.strand == JOINED { body.gun(false).0.midpoint(body.gun(true).0) } else { end };
            let gap = before.lerp(to, fixed.overstep_fraction()) - start;
            if gap.length() > RIGHT_IN_FRONT {
                worst.past = worst.past.max((gap - way * gap.dot(way)).length());
            }
        }
        was[side] = Some(way);
    }
}

/// A mech of this design and another one in this arena, moved and drawn by the game's own systems.
pub(super) fn on_stage(arena: Arena, design: &Design, body: Body) -> App {
    let sturdy = Tuning { armor_max: fp_int(30_000), ..default() };
    let world = SimWorld::with_loadouts(arena, sturdy, &[design.loadout, default()]);
    let mut app = App::new();
    app.insert_resource(Sim::in_world(world))
        .insert_resource(Look { wanted: Style::Art, shown: Style::Art })
        .insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
        .insert_resource(Engines(vec![default(); 2]))
        .init_resource::<Time>()
        .init_resource::<Combat>()
        .init_resource::<Shown>()
        .init_resource::<Owed>()
        .init_resource::<Fx>()
        .init_resource::<ViewTuning>()
        .init_resource::<Severed>()
        .init_resource::<crate::chain::Chains>()
        .init_resource::<Finish>()
        .add_message::<Happened>()
        .add_systems(Tick, (combat::record, combat::leave_the_barrel).chain())
        .add_systems(Update, (crate::sim::show, pose, combat::stay_on_the_barrel).chain())
        .configure_sets(Update, Draw::Mech.before(pose));
    app.world_mut().spawn((Drawn::new(PLAYER), body));
    app
}

/// One tick, and the frames that are drawn in it.
pub(super) fn play_a_tick(app: &mut App, inputs: [Input; 2]) {
    let mut sim = app.world_mut().resource_mut::<Sim>();
    sim.fly(&inputs);
    let happened: Vec<_> = sim.world.events.iter().copied().map(Happened).collect();
    app.world_mut().write_message_batch(happened);
    app.world_mut().run_schedule(Tick);
    // Two frames for each tick, and neither is right on it.
    for part in [0.25, 0.5] {
        let step = Duration::from_secs_f32(part / TICKS_PER_SECOND as f32);
        app.world_mut().resource_mut::<Time<Fixed>>().accumulate_overstep(step);
        app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(0.5 / TICKS_PER_SECOND as f32));
        app.update();
    }
    let mut fixed = app.world_mut().resource_mut::<Time<Fixed>>();
    let all = fixed.overstep();
    fixed.discard_overstep(all);
}

fn play(gun: &Gun, scene: Scene, design: &Design, body: Body) -> Worst {
    let foe = if scene == Scene::Turns { (0, 900) } else { (10, 130) };
    let wall = Solid { min: Vec3Fp::ints(-60, 0, -40), max: Vec3Fp::ints(60, 60, -32) };
    let solids = if scene == Scene::Wall { vec![wall] } else { Vec::new() };
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), solids, [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(foe.0, 0, -foe.1), 0x8000)]);
    let mut app = on_stage(arena, design, body);
    app.init_resource::<Seen>().add_systems(Update, look_at_it.after(combat::stay_on_the_barrel));
    let mut yaw = 0u16;
    for tick in 0..gun.ticks.1 + 190 {
        let (from, to) = gun.ticks;
        let pulls = if (from..to).contains(&tick) { gun.pulls } else { gun.before };
        let (mut own, mut foe) = (Input { buttons: pulls, ..default() }, Input { yaw: 0x8000, ..default() });
        // Everything begins a moment before the beam comes, and goes on while it burns.
        let since = (tick + 20).saturating_sub(gun.comes);
        match scene {
            Scene::Runs if since > 0 => {
                (foe.move_right, foe.buttons) = (127, Buttons::BOOST);
                if since % 45 < 6 {
                    foe.buttons = foe.buttons.with(Buttons::QUICK_BOOST);
                }
            }
            Scene::High if tick + 70 > gun.comes => foe.buttons = if since < 20 { Buttons::JUMP } else { Buttons::HOVER },
            Scene::Low if tick + 70 > gun.comes => {
                own.buttons = own.buttons.with(if since == 0 { Buttons::JUMP } else { Buttons::HOVER });
                own.move_right = if since > 0 { 127 } else { 0 };
            }
            Scene::Turns if since > 0 => yaw = yaw.wrapping_add(0x8000 / 60),
            _ => {}
        }
        own.yaw = yaw;
        play_a_tick(&mut app, [own, foe]);
    }
    std::mem::take(&mut app.world_mut().resource_mut::<Seen>().worst)
}

#[test]
fn every_beam_leaves_its_barrel_and_runs_along_it() {
    let all_scenes = |gun: &Gun| {
        let design = Design::find(gun.design).or_else(|_| Design::read(gun.design)).unwrap();
        let body = bare::body(&design.kit());
        let mut wrong = Vec::new();
        for scene in SCENES {
            let Worst { frames, off, apart, past, jump, swings } = play(gun, scene, &design, body.clone());
            let line = format!(
                "{:20} {:6} {frames:4} frames, {off:6.2} degrees off, {apart:5.2} m apart, {past:5.2} m past, {jump:5.2} degrees at once, {swings:5.1} round",
                gun.what,
                format!("{scene:?}")
            );
            println!("{line}");
            if frames == 0 || off > OFF || apart > APART || past > PAST || jump > SNAPS {
                wrong.push(line);
            }
        }
        wrong
    };
    let wrong: Vec<String> = std::thread::scope(|all| {
        let guns: Vec<_> = GUNS.iter().map(|gun| all.spawn(|| all_scenes(gun))).collect();
        guns.into_iter().flat_map(|gun| gun.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "beams that don't run along their barrels:\n{}", wrong.join("\n"));
}
