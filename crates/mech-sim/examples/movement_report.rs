//! What the tuning adds up to, in numbers: `cargo run -p mech-sim --example movement_report`.
//! Run it before and after changing a default, to see what else moved.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Input, Tuning, World, mech};

const FORWARD: Input = Input { move_right: 0, move_forward: 127, yaw: 0, pitch: 0, buttons: Buttons(0) };

fn world() -> World {
    World::new(Arena::flat(16_000), Tuning::default(), 1)
}

fn speed(world: &World) -> f64 {
    world.mechs[0].velocity.flat().length().to_num()
}

fn seconds(ticks: u32) -> f64 {
    f64::from(ticks) / 60.0
}

/// Steps until `done`, and says how many ticks it took.
fn until(world: &mut World, input: Input, done: impl Fn(&World) -> bool) -> u32 {
    for tick in 1..=3_600 {
        world.step(&[input]);
        if done(world) {
            return tick;
        }
    }
    panic!("not in a minute");
}

fn main() {
    let top: f64 = Tuning::default().boost_speed.to_num();

    let mut run = world();
    let to_speed = until(&mut run, FORWARD, |world| speed(world) > top * 0.95);
    println!("boost       {top:.0} m/s, 95% of it after {:.2} s", seconds(to_speed));
    until(&mut run, FORWARD, |world| speed(world) >= top - 0.01);
    let mut back = run.clone();
    let from = run.mechs[0].position.z;
    let stop = until(&mut run, Input::default(), |world| speed(world) == 0.0);
    println!("stop        {:.2} s, {:.0} m", seconds(stop), (from - run.mechs[0].position.z).to_num::<f64>());
    let turn =
        until(&mut back, Input { move_forward: -127, ..FORWARD }, |world| world.mechs[0].velocity.z.to_num::<f64>() > top * 0.95);
    println!("turn back   {:.2} s to the same speed the other way", seconds(turn));

    let mut dash = world();
    let side = Input { move_right: 127, move_forward: 0, ..FORWARD };
    let quick = Input { buttons: Buttons::QUICK_BOOST, ..side };
    let mut clear = None;
    let mut peak = 0.0_f64;
    for tick in 1..=30 {
        dash.step(&[if tick == 1 { quick } else { side }]);
        peak = peak.max(speed(&dash));
        if clear.is_none() && dash.mechs[0].position.x > mech::RADIUS * 2 {
            clear = Some(tick);
        }
    }
    let clear = clear.map_or("never".into(), |tick| format!("{:.2} s", seconds(tick)));
    let far: f64 = dash.mechs[0].position.x.to_num();
    println!("quick boost {peak:.0} m/s, its own width to the side after {clear}, {far:.0} m in 0.5 s");

    let mut burn = world();
    let hold = Input { move_forward: 0, buttons: Buttons::AFTERBURNER, ..FORWARD };
    let full = until(&mut burn, hold, |world| world.mechs[0].charge == 1);
    let let_go = Input { move_forward: 0, ..FORWARD };
    burn.step(&[let_go]);
    let from = burn.mechs[0].position.z;
    let mut peak = 0.0_f64;
    let mut ticks = 0;
    while burn.mechs[0].burn_ticks > 0 {
        burn.step(&[let_go]);
        peak = peak.max(speed(&burn));
        ticks += 1;
    }
    let burned = (from - burn.mechs[0].position.z).to_num::<f64>();
    let coast = until(&mut burn, let_go, |world| !world.mechs[0].coasting);
    let all = (from - burn.mechs[0].position.z).to_num::<f64>();
    println!("afterburner charges in {:.2} s, {peak:.0} m/s, burns {:.2} s for {burned:.0} m", seconds(full), seconds(ticks));
    println!("            coasts {:.2} s more, {all:.0} m in all", seconds(coast));

    let mut up = world();
    let climb = Input { buttons: Buttons::JUMP, move_forward: 0, ..FORWARD };
    let dry = until(&mut up, climb, |world| world.events.iter().any(|event| event.kind == EventKind::Burnout));
    println!("climb       {:.0} m on a full tank, {:.1} s", up.mechs[0].position.y.to_num::<f64>(), seconds(dry));
    let down = until(&mut up, let_go, |world| world.mechs[0].grounded);
    let ready = until(&mut up, let_go, |world| !world.mechs[0].burnout);
    println!("burnout     {:.1} s to the ground, {:.1} s more until the thrusters work", seconds(down), seconds(ready));
}
