//! What a practice range is for, in the corner of the screen: the moves that take something to fill first, how each
//! is done, and whether it could be done now. Nobody has to look a key up in the middle of trying it.

use crate::Draw;
use crate::bindings::{Act, Bindings};
use crate::controls::Controls;
use crate::hud::small;
use crate::sim::{PLAYER, Sim};
use bevy::prelude::*;
use mech_sim::CoreKind;

const TITLE: Color = Color::srgb(1.0, 0.62, 0.22);
const READY: Color = Color::srgb(1.0, 0.97, 0.9);
const FILLS: Color = Color::srgba(0.75, 0.8, 0.86, 0.55);
const WIDE: f32 = 330.0;

#[derive(Component)]
struct Card;

/// One of the lines, by its place in [`lines`].
#[derive(Component, Clone, Copy)]
struct Line(usize);

/// How many there are.
const LINES: usize = 5;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, show.in_set(Draw::Hud));
}

fn build(mut commands: Commands) {
    let card = Node {
        position_type: PositionType::Absolute,
        top: px(14),
        right: px(14),
        width: px(WIDE),
        padding: UiRect::axes(px(14), px(10)),
        flex_direction: FlexDirection::Column,
        row_gap: px(8),
        ..default()
    };
    let dark = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45));
    commands.spawn((Card, card, dark, Visibility::Hidden)).with_children(|card| {
        card.spawn((Text::new("PRACTICE RANGE"), small(18.0), TextColor(TITLE)));
        for line in 0..LINES {
            card.spawn((Line(line), Text::default(), small(15.0), TextColor(FILLS)));
        }
    });
}

/// What each line says, and whether it could be done now.
fn lines(sim: &Sim, bindings: Option<&Bindings>) -> [(String, bool); LINES] {
    let key = |act, pad: &'static str| bindings.map_or(pad, |bindings| bindings.label(act).unwrap_or("NO KEY"));
    let (nerve, core) = (key(Act::Reprisal, "L3 + R3"), key(Act::Core, "D-PAD UP"));
    let mech = sim.player();
    let does = mech.loadout.core().map(|kind| match kind {
        CoreKind::Floodtide => "floodtide. For a while your energy never runs out, and you are faster",
        CoreKind::Broadside => "broadside. Every weapon is loaded, and all of them fire",
        CoreKind::Molt => "molt. Your outer armor bursts off and hurts whoever is close",
    });
    let core = match does {
        Some(does) => format!("{core}: core, {does}."),
        None => "This mech has no core. The hangar has three to pick from.".into(),
    };
    let (dash, up) = (key(Act::Dash, "LT"), key(Act::Jump, "LB"));
    [
        (format!("Tap {nerve}: reprisal. Spears go for whoever is ahead."), mech.nerve_ready()),
        (
            format!(
                "Hold {nerve} until time slows: commit. Push the way you want to dash, look where you want to end up, and \
                 fire a weapon to go. Here you have all the time you want."
            ),
            sim.world.can_commit(PLAYER) || mech.commit.poised,
        ),
        (core, mech.core_ready()),
        (format!("{dash}: dash. Forward goes where you look, up or down too. Tap {up} to burst up, hold it to climb."), false),
        ("The target never attacks. Pause to have it move or stand still.".into(), false),
    ]
}

fn show(
    sim: Res<Sim>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    mut card: Single<&mut Visibility, With<Card>>,
    mut texts: Query<(&Line, &mut Text, &mut TextColor)>,
) {
    let on = sim.world.practice.is_some();
    card.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    if !on {
        return;
    }
    let lines = lines(&sim, (!controls.on_pad).then_some(&*bindings));
    for (Line(at), mut text, mut color) in &mut texts {
        let (words, ready) = &lines[*at];
        if text.0 != *words {
            text.0.clone_from(words);
        }
        color.set_if_neq(TextColor(if *ready { READY } else { FILLS }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::Key;
    use crate::sim::Fight;
    use mech_sim::{Fp, Loadout, Slot};

    #[test]
    fn the_card_names_the_keys_as_they_are_and_the_core_that_is_there() {
        let mut own = Loadout::default();
        own.set(Slot::Core, "broadside").unwrap();
        let mut sim = Sim::new(default(), Fight::Practice, default(), &[own, default()]);
        let mut keys = Bindings::default();
        let said = lines(&sim, Some(&keys));
        assert!(said[0].0.starts_with("Tap V") && said[1].0.starts_with("Hold V") && said[2].0.starts_with("Z: core, broadside"));
        assert!(said.iter().all(|(_, ready)| !ready), "nothing is full yet");
        sim.world.mechs[PLAYER].nerve.charge = Fp::ONE;
        sim.world.mechs[PLAYER].core.charge = Fp::ONE;
        keys.put(Act::Reprisal, 0, Key::Board(KeyCode::KeyK));
        let said = lines(&sim, Some(&keys));
        assert!(said[1].0.starts_with("Hold K") && said[..3].iter().all(|(_, ready)| *ready));
        assert!(lines(&sim, None)[2].0.starts_with("D-PAD UP"));
        let bare = Sim::new(default(), Fight::Practice, default(), &[default(); 2]);
        assert!(lines(&bare, None)[2].0.contains("no core"));
    }
}
