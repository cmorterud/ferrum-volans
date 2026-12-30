//! Whether the arms of the mechs with the biggest guns stay out of those, whatever the mechs do, and whether a mech on four legs and
//! one with great fists keep those out of themselves. They are made from the real models and moved by the game's own systems, only
//! without a window.

use super::barrels::{on_stage, play_a_tick};
use super::*;
use crate::animate;
use mech_art::bare;
use mech_sim::{Arena, Buttons, Input, Vec3Fp, fp_int};

/// How deep a part of an arm may be in a gun in any frame, in meters. Fingers lie in the grooves of a grip.
const TOUCHES: f32 = 0.06;
const HOLDS: f32 = 0.2;
const THREADS: usize = 4;

const FIRE: Buttons = Buttons::RIGHT_HAND;
const RAISE: Buttons = Buttons::LEFT_HAND;
const NONE: Buttons = Buttons(0);

/// What it does, for how many ticks, and how high the other one is over it, in meters.
struct Scene {
    what: &'static str,
    ticks: u32,
    rises: i32,
    does: fn(u32) -> Input,
}

const fn scene(what: &'static str, ticks: u32, does: fn(u32) -> Input) -> Scene {
    Scene { what, ticks, rises: 0, does }
}

fn input(move_right: i8, move_forward: i8, buttons: Buttons) -> Input {
    Input { move_right, move_forward, buttons, ..default() }
}

/// Pulls the trigger long enough to charge either gun, and lets go of it while its beam burns out.
fn fires(tick: u32) -> Buttons {
    if (8..150).contains(&(tick % 260)) { FIRE } else { NONE }
}

/// A dash each way in turn.
fn dashes(tick: u32, buttons: Buttons) -> Input {
    let (right, forward) = [(127, 0), (0, -127), (-127, 0), (0, 127), (90, 90), (-90, -90)][(tick / 45 % 6) as usize];
    let dash = if tick % 45 < 14 { Buttons::QUICK_BOOST } else { NONE };
    input(right, forward, buttons.with(dash))
}

fn climbs(tick: u32) -> Buttons {
    if tick < 12 { Buttons::JUMP } else { Buttons::HOVER }
}

const SCENES: [Scene; 17] = [
    scene("stands", 60, |_| input(0, 0, NONE)),
    scene("walks", 100, |_| input(0, 127, NONE)),
    scene("walks back", 100, |_| input(60, -127, NONE)),
    scene("skates", 100, |tick| input(if tick < 50 { 127 } else { -127 }, 60, Buttons::BOOST)),
    scene("dashes", 270, |tick| dashes(tick, NONE)),
    scene("flies", 160, |tick| input(0, if tick < 90 { 127 } else { -127 }, climbs(tick).with(Buttons::BOOST))),
    scene("launches", 170, |tick| input(0, 127, if (10..90).contains(&tick) { Buttons::AFTERBURNER } else { NONE })),
    scene("fires", 260, |tick| input(0, 0, fires(tick))),
    scene("fires on the run", 260, |tick| input(if tick % 120 < 60 { 127 } else { -127 }, 40, fires(tick).with(Buttons::BOOST))),
    scene("fires in a dash", 260, |tick| dashes(tick, fires(tick))),
    scene("fires in the air", 260, |tick| input(127, 0, fires(tick).with(climbs(tick)))),
    scene("raises its left hand", 100, |tick| input(0, 60, if tick % 60 < 40 { RAISE } else { NONE })),
    scene("raises it in a dash", 200, |tick| dashes(tick, if tick % 60 < 40 { RAISE } else { NONE })),
    scene("fires braced", 260, |tick| input(0, 0, fires(tick).with(RAISE))),
    Scene { rises: 160, ..scene("fires up", 260, |tick| input(0, 0, fires(tick))) },
    Scene { rises: -160, ..scene("fires down", 260, |tick| input(0, 0, fires(tick).with(climbs(tick)))) },
    scene("looks round and fires", 260, |tick| Input { yaw: (tick * 400) as u16, ..input(0, 0, fires(tick)) }),
];

fn on_an_arm(part: &str) -> bool {
    ["shoulder", "upper_arm", "forearm", "hand"].iter().any(|own| part.starts_with(own))
}

/// The deepest that each part of the arms was in each piece of the gun, when that was, and where in the piece.
type Deepest = std::collections::BTreeMap<(String, String), (f32, u32, Vec3)>;

/// How deep each of these `parts` of it gets into what it holds in a scene.
fn play(scene: &Scene, design: &Design, body: Body, parts: fn(&str) -> bool) -> Deepest {
    // One that is far above or below stands on nothing, and falls slowly enough.
    let own = Vec3Fp::ints(0, 200.min(200 - scene.rises.max(0)).max(0) * i32::from(scene.rises != 0), 0);
    let foe = own + Vec3Fp::ints(20, scene.rises, -120);
    let mut app = on_stage(Arena::new(fp_int(3_000), fp_int(1_000), Vec::new(), [(own, 0), (foe, 0x8000)]), design, body);
    animate::rehearse(&mut app);
    let mut deepest = Deepest::new();
    for tick in 0..scene.ticks {
        let floats = if scene.rises == 0 { NONE } else { Buttons::HOVER };
        play_a_tick(&mut app, [(scene.does)(tick), Input { yaw: 0x8000, buttons: floats, ..default() }]);
        if tick % 8 != 0 {
            continue;
        }
        let mut bodies = app.world_mut().query::<(&Drawn, &Body)>();
        let body = bodies.iter(app.world()).find(|(drawn, _)| drawn.mech == PLAYER).expect("it is drawn").1;
        for (part, held, deep, at) in body.clips(parts, TOUCHES) {
            let known = deepest.entry((part.into(), held.into())).or_default();
            if deep > known.0 {
                *known = (deep, tick, at);
            }
        }
    }
    deepest
}

// It takes minutes of processor time, and comes out the same on every system.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "checked on Linux")]
fn no_arm_goes_through_the_gun_that_it_holds() {
    // One thread takes every fourth scene of either mech.
    let share = |first: usize| {
        let mut found = Vec::new();
        for name in ["seawall", "groundswell"] {
            let design = Design::find(name).unwrap();
            let body = bare::whole(&design.kit());
            for scene in SCENES.iter().skip(first).step_by(THREADS) {
                for ((part, held), (deep, tick, at)) in play(scene, &design, body.clone(), on_an_arm) {
                    let line = format!("{name:12} {:22} {part:14} {deep:5.2} m in {held} at tick {tick}, {at:.1}", scene.what);
                    println!("{line}");
                    if deep > if part.starts_with("hand") { HOLDS } else { TOUCHES } {
                        found.push(line);
                    }
                }
            }
        }
        found
    };
    let share = &share;
    let wrong: Vec<String> = std::thread::scope(|all| {
        let threads: Vec<_> = (0..THREADS).map(|first| all.spawn(move || share(first))).collect();
        threads.into_iter().flat_map(|thread| thread.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "arms that go through their guns:\n{}", wrong.join("\n"));
}

/// How deep the guns or fists of the others may be in a leg or a shoulder for a moment, in meters. Before they were
/// kept out they were in there by 0.88 and 1.32, and for much longer.
const GRAZES: f32 = 0.75;

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "checked on Linux")]
fn neither_guns_over_four_legs_nor_great_fists_go_through_their_own_mech() {
    let tries: [(&str, &[&str], fn(&str) -> bool); 2] = [
        (
            "dray",
            &["stands", "walks", "skates", "flies", "fires", "fires on the run", "fires in a dash", "fires in the air"],
            |part| part.starts_with("thigh") || part.starts_with("shin"),
        ),
        ("thumbsplitter", &["stands", "fires", "fires on the run"], |part| part.starts_with("shoulder")),
    ];
    let mut wrong = Vec::new();
    for (name, scenes, parts) in tries {
        let design = Design::find(name).unwrap();
        let body = bare::whole(&design.kit());
        for scene in SCENES.iter().filter(|scene| scenes.contains(&scene.what)) {
            for ((part, held), (deep, tick, at)) in play(scene, &design, body.clone(), parts) {
                let line = format!("{name:14} {:18} {part:12} {deep:5.2} m in {held} at tick {tick}, {at:.1}", scene.what);
                println!("{line}");
                if deep > GRAZES {
                    wrong.push(line);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "guns and fists that go through their own mech:\n{}", wrong.join("\n"));
}
