//! Whether the music knows how a fight is going. What it sounds like is for ears.

use mech_sim::{Ace, Arena, Bot, Fp, Input, Loadout, MissionKind, Outcome, TICKS_PER_SECOND, Tuning, World};
use mech_sound::music::{Conductor, MusicLevel};

const TICK: f32 = 1.0 / TICKS_PER_SECOND as f32;

fn go(world: &mut World, conductor: &mut Conductor, inputs: &[Input]) -> MusicLevel {
    world.step(inputs);
    for event in &world.events {
        conductor.hear(world, event);
    }
    conductor.level(world, TICK)
}

#[test]
fn a_duel_is_a_fight_most_of_the_time_and_as_hard_as_one_gets_only_now_and_then() {
    let tuning = Tuning { nerve_on: Fp::ONE, ..Tuning::default() };
    let mut heats = Vec::new();
    for seed in [900, 7, 55] {
        let mut world = World::with_loadouts(Arena::colony(), tuning, &[Loadout::default(); 2]);
        let mut bots = [0, 1].map(|index| Bot::new(seed + index as u32, world.mechs[index].aim_yaw));
        let mut conductor = Conductor::new(0);
        for _ in 0..90 * TICKS_PER_SECOND {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            heats.push(go(&mut world, &mut conductor, &inputs).heat);
        }
    }
    let share = |from: f32| heats.iter().filter(|heat| **heat >= from).count() as f32 / heats.len() as f32;
    assert!(heats.iter().all(|heat| (0.0..=3.0).contains(heat)));
    assert!(share(1.5) > 0.75, "{}", share(1.5));
    assert!((0.1..0.6).contains(&share(2.7)), "{}", share(2.7));
}

#[test]
fn a_rivals_song_opens_once_half_of_their_armor_is_gone() {
    let mut world = World::new(Arena::colony(), Tuning::default(), 2);
    world.cast(1, Ace::Marrow, &[Loadout::default()], 0);
    let mut bots = [0, 1].map(|index| Bot::new(7 + index as u32, world.mechs[index].aim_yaw));
    let mut conductor = Conductor::new(0);
    let mut opened = [0, 0];
    for tick in 0..60 * TICKS_PER_SECOND {
        // Neither of them falls, and the rival is worn down halfway through.
        let whole = world.tuning_of(1).armor_max;
        world.mechs[0].armor = whole;
        world.mechs[1].armor = if tick < 30 * TICKS_PER_SECOND { whole * 3 / 4 } else { whole / 4 };
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        let heat = go(&mut world, &mut conductor, &inputs).heat;
        opened[usize::from(tick >= 30 * TICKS_PER_SECOND)] += u32::from(heat >= 2.4);
    }
    assert_eq!(opened, [0, 30 * TICKS_PER_SECOND as u32], "it winds up before, and stays open after");
}

#[test]
fn it_is_calm_with_nobody_there_and_waits_while_somebody_only_stands_there() {
    let mut roam = World::new(Arena::colony(), Tuning::default(), 1);
    let mut duel = World::new(Arena::colony(), Tuning::default(), 2);
    let (mut alone, mut watched) = (Conductor::new(0), Conductor::new(0));
    let (mut calm, mut looming) = (MusicLevel::default(), MusicLevel::default());
    for _ in 0..5 * TICKS_PER_SECOND {
        calm = go(&mut roam, &mut alone, &[Input::default()]);
        looming = go(&mut duel, &mut watched, &[Input::default(); 2]);
    }
    assert!(calm.heat < 0.1 && (0.5..1.2).contains(&looming.heat), "{} {}", calm.heat, looming.heat);
}

#[test]
fn it_knows_when_a_mission_is_over_and_how() {
    let mut world = World::for_mission(MissionKind::Landfall, Tuning::default(), Loadout::default(), Loadout::default());
    let mut conductor = Conductor::new(0);
    assert_eq!(conductor.level(&world, TICK).ended, None);
    for (outcome, won) in [(Outcome::Won, true), (Outcome::Lost, false)] {
        world.mission.as_mut().expect("it is one").outcome = Some(outcome);
        assert_eq!(conductor.level(&world, TICK).ended, Some(won));
    }
}
