//! How a mech moves at the bottom of a sea, next to how it does in the air.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, Input, Tuning, World};

/// What a second of something comes to: how far, how fast at most, and how long until it is done.
#[derive(Debug)]
struct Gone {
    far: f64,
    fastest: f64,
}

fn goes(water: bool, ticks: u32, input: impl Fn(u32) -> Input) -> (Gone, World) {
    let arena = Arena::flat(900);
    let arena = if water { arena.under_water() } else { arena };
    let mut world = World::new(arena, Tuning::default(), 1);
    let from = world.mechs[0].position;
    let mut fastest = 0.0_f64;
    for tick in 0..ticks {
        world.step(&[input(tick)]);
        fastest = fastest.max(world.mechs[0].velocity.length().to_num());
    }
    let far = (world.mechs[0].position - from).length().to_num();
    (Gone { far, fastest }, world)
}

fn ahead(buttons: Buttons) -> Input {
    Input { move_forward: 127, buttons, ..Input::default() }
}

#[test]
#[ignore = "prints how each way of moving goes in the air and in the water"]
fn table() {
    let moves: [(&str, u32, fn(u32) -> Input); 7] = [
        ("walk or skate 3 s", 180, |_| ahead(Buttons::default())),
        ("tapped dash 1 s", 60, |tick| ahead(if tick == 0 { Buttons::QUICK_BOOST } else { Buttons::default() })),
        ("dashes, one after another, 3 s", 180, |tick| {
            ahead(if tick % 4 == 0 { Buttons::QUICK_BOOST } else { Buttons::default() })
        }),
        ("held dash 2 s", 120, |_| ahead(Buttons::QUICK_BOOST)),
        ("launch and coast 4 s", 240, |tick| ahead(if tick < 50 { Buttons::AFTERBURNER } else { Buttons::default() })),
        ("tap up 1 s", 60, |tick| Input {
            buttons: if tick < 2 { Buttons::JUMP } else { Buttons::default() },
            ..Input::default()
        }),
        ("climb 2 s", 120, |_| Input { buttons: Buttons::JUMP, ..Input::default() }),
    ];
    for (name, ticks, input) in moves {
        let [dry, wet] = [false, true].map(|water| goes(water, ticks, input));
        let left = |world: &World| world.mechs[0].energy.to_num::<i32>();
        println!(
            "{name:>32}: {:>4.0} m, {:>3.0} m/s, energy {:>3} | {:>4.0} m, {:>3.0} m/s, energy {:>3}",
            dry.0.far,
            dry.0.fastest,
            left(&dry.1),
            wet.0.far,
            wet.0.fastest,
            left(&wet.1)
        );
    }
}
