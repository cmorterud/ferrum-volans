//! Who has the screen: the readouts of a fight, or something that covers all of it, such as the menu
//! or the editor. The readouts can also be put away to see nothing but the picture.

use crate::arrival::Names;
use crate::bindings::{Act, Bindings};
use crate::controls::Controls;
use crate::editor::Editor;
use crate::entrance;
use crate::finish::Finish;
use crate::hands::Hands;
use crate::menu::Menu;
use crate::mission;
use crate::outrush;
use crate::panel;
use crate::plunge;
use crate::resolution::Backdrop;
use crate::sim::Sim;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// The window that the menu and the editor are laid out for. In a larger or smaller one all of it grows or shrinks.
const MEANT_FOR: Vec2 = Vec2::new(1440.0, 900.0);

/// On what covers the screen itself, so that it stays when the readouts are put away.
#[derive(Component)]
pub struct Cover;

/// How a readout was laid out before it was put away.
#[derive(Component)]
struct PutAway(Display);

/// Somebody wants to see nothing but the picture.
#[derive(Resource, Default)]
pub struct Bare(pub bool);

pub fn plugin(app: &mut App) {
    app.init_resource::<Bare>().add_systems(Update, (bare.run_if(not(panel::open)), put_away, fit_window).chain());
}

fn bare(hands: Hands, bindings: Res<Bindings>, controls: Res<Controls>, sim: Res<Sim>, mut bare: ResMut<Bare>) {
    // On a gamepad only while the camera flies by itself: a mech draws its blade with that button. Whoever watches a fight
    // again has another one for it.
    let pad: &[GamepadButton] = match (controls.away, sim.is_replay()) {
        (true, false) => &[GamepadButton::DPadDown],
        (true, true) => &[GamepadButton::Select],
        _ => &[],
    };
    if controls.playing && (hands.does(&bindings, Act::Hide) || hands.tapped(&[], pad)) {
        bare.0 = !bare.0;
    }
}

/// Hides everything else that lies over the picture, and brings it back.
fn put_away(
    mut commands: Commands,
    editor: Res<Editor>,
    menu: Res<Menu>,
    bare: Res<Bare>,
    controls: Res<Controls>,
    sim: Option<Res<Sim>>,
    finish: Option<Res<Finish>>,
    mut others: Query<
        (Entity, &mut Node, Option<&PutAway>, Has<Names>, Has<mission::Readouts>, Has<plunge::Words>),
        (Without<ChildOf>, Without<Cover>, Without<Backdrop>),
    >,
) {
    let cut = finish.is_some_and(|finish| finish.is_shown());
    let away = editor.is_open() || menu.is_open() || controls.away || bare.0 || cut;
    // Only who it is, while an ace arrives.
    let watching = sim.as_ref().is_some_and(|sim| sim.names_the_ace() || entrance::is_on(sim));
    // And only how it ended, once there is no mech left to look at.
    let outside = sim
        .as_ref()
        .is_some_and(|sim| mission::is_outside(sim) || outrush::is_closing(sim) || sim.stage.has_the_screen() && !watching);
    // A friend is named while they are shown.
    let joined = sim.as_ref().is_some_and(|sim| sim.brings_a_friend());
    let told = sim.is_some_and(|sim| mission::told(&sim));
    for (entity, mut node, put, names, verdict, tells) in &mut others {
        let away = away || (watching && !names) || (outside && !(verdict && told) && !((watching || joined) && names) && !tells);
        match put {
            None if away => {
                commands.entity(entity).insert(PutAway(node.display));
                node.display = Display::None;
            }
            Some(PutAway(display)) if !away => {
                node.display = *display;
                commands.entity(entity).remove::<PutAway>();
            }
            _ => {}
        }
    }
}

fn fit_window(
    editor: Res<Editor>,
    menu: Res<Menu>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    offscreen: Option<Res<crate::offscreen::Offscreen>>,
    mut scale: ResMut<UiScale>,
) {
    let drawn = offscreen.map(|offscreen| offscreen.size.as_vec2());
    let size = window.map(|window| window.size()).or(drawn).unwrap_or(MEANT_FOR);
    let covered = editor.is_open() || menu.is_open();
    let wanted = if covered { (size / MEANT_FOR).min_element().max(0.4) } else { 1.0 };
    if scale.0 != wanted {
        scale.0 = wanted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 3D picture is a node as well, and it is what there is to see.
    #[test]
    fn readouts_are_put_away_but_not_the_picture() {
        let mut app = App::new();
        app.init_resource::<Bare>()
            .init_resource::<Menu>()
            .init_resource::<Editor>()
            .init_resource::<Controls>()
            .add_systems(Update, put_away);
        let picture = app.world_mut().spawn((Backdrop, Node::default())).id();
        let cover = app.world_mut().spawn((Cover, Node::default())).id();
        let readout = app.world_mut().spawn(Node::default()).id();
        let mut shown = |bare: bool| {
            app.world_mut().resource_mut::<Bare>().0 = bare;
            app.update();
            [picture, cover, readout].map(|node| app.world().get::<Node>(node).unwrap().display == Display::Flex)
        };
        assert_eq!(shown(true), [true, true, false]);
        assert_eq!(shown(false), [true, true, true]);
    }
}
