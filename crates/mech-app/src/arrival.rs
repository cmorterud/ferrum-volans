//! The name of a mech that has one, in large letters for a moment as it arrives: at the start of a fight, and
//! whenever it comes back. A mech without a name comes without a word. An ace has a line to go with theirs,
//! another for when half of their armor is gone, and one for when they get away.

use crate::Draw;
use crate::aces::{billing, for_us, hunted, spoils};
use crate::battle::OURS;
use crate::design::Designs;
use crate::entrance;
use crate::sim::{Fight, Happened, PLAYER, Sim};
use crate::survival;
use bevy::prelude::*;
use mech_sim::{Ace, EventKind, TICKS_PER_SECOND};

/// How long it is there, and how much of that it takes to fade, in ticks.
const STAYS: u32 = 4 * TICKS_PER_SECOND as u32;
const FADES: u32 = TICKS_PER_SECOND as u32;
/// Ticks before they are there that whoever makes an entrance is named.
const NAMED: i32 = 8;
/// Until when a last word stays, if there is something else to say after it.
const SAYS: u32 = 2 * TICKS_PER_SECOND as u32;
const COLORS: [Color; 2] = [Color::srgb(0.93, 0.92, 0.86), Color::srgb(1.0, 0.45, 0.32)];

/// Over what else there is to read, and out of the way of an ace who is being looked at.
const TOP: Val = Val::Px(58.0);
/// Under what each side has left, in a battle.
const UNDER: Val = Val::Px(84.0);
/// And under the orders of a mission, a new one included, and the warnings under those.
const ORDERED: Val = Val::Percent(28.5);
const LOW: Val = Val::Percent(76.0);
/// The same between the bars of what a mission shows by itself.
const FRAMED: Val = Val::Percent(68.0);

/// What somebody has to know who has walked up to a lamp of Hush's once.
const FOLLOW: &str = "Follow the line, not the lamp";

/// The line for a side's first mech.
#[derive(Component)]
pub struct Line(usize);

/// Around both lines.
#[derive(Component)]
pub struct Names;

/// The tick that the first mech of each side arrived at.
#[derive(Default)]
struct Arrived {
    at: [Option<u32>; 2],
    last: u32,
    /// And that an ace changed at, and got away at.
    /// The newest thing that whoever is known has said in the middle of the fight, and when.
    says: Option<(u32, &'static str)>,
    left: Option<u32>,
    /// It was the first time, and it left something behind that can be worn.
    won: bool,
    /// The ace who did, or who was the last to arrive.
    who: Option<Ace>,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, announce.in_set(Draw::Hud));
}

fn build(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let stencil = fonts.add(Font::from_bytes(include_bytes!("../assets/fonts/SairaStencilOne-Regular.ttf").to_vec()));
    let column = Node {
        position_type: PositionType::Absolute,
        top: TOP,
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(2),
        ..default()
    };
    commands.spawn((Names, column)).with_children(|column| {
        for (side, size) in [58.0, 27.0].into_iter().enumerate() {
            let font = TextFont { font: stencil.clone().into(), font_size: FontSize::Px(size), ..default() };
            let shadow = TextShadow { offset: Vec2::splat(2.0), color: Color::NONE };
            column.spawn((Line(side), Text::default(), font, shadow, TextColor(Color::NONE)));
        }
    });
}

fn announce(
    sim: Res<Sim>,
    designs: Res<Designs>,
    mut happened: MessageReader<Happened>,
    mut arrived: Local<Arrived>,
    mut names: Query<&mut Node, With<Names>>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor, &mut TextShadow)>,
) {
    let now = sim.world.tick;
    let brings_a_friend = sim.brings_a_friend();
    let top = match sim.fight() {
        _ if sim.watching().is_some() || entrance::is_on(&sim) || brings_a_friend && sim.stage.has_the_screen() => LOW,
        _ if sim.names_the_ace() => FRAMED,
        Fight::Battle { .. } | Fight::Together { .. } => UNDER,
        Fight::Mission(_) => ORDERED,
        _ => TOP,
    };
    names.iter_mut().filter(|node| node.top != top).for_each(|mut node| node.top = top);
    if now < arrived.last || arrived.last == 0 {
        arrived.at = if now == 0 { [None; 2] } else { [Some(now); 2] };
        (arrived.says, arrived.left) = (None, None);
        arrived.who = None;
    }
    arrived.last = now;
    let mut comes_down = false;
    for Happened(event) in happened.read() {
        // Penitent changes in its own way.
        if matches!(event.kind, EventKind::Turned)
            || matches!(event.kind, EventKind::SealsBroke) && sim.world.comes_and_goes(event.mech)
        {
            arrived.says = sim.world.rival(event.mech).map(|rival| (now, billing(rival.ace).turns));
        }
        // And in a hunt there is more to say.
        let says = match event.kind {
            // On a survival run the player may get up again as well.
            EventKind::Rises if event.mech == PLAYER => None,
            EventKind::Rises | EventKind::LampOut { found: true, .. } => sim.ace().map(|rival| hunted(rival.ace)[1]),
            EventKind::LampLit { .. } => Some(FOLLOW),
            _ => None,
        };
        arrived.says = says.map(|words| (now, words)).or(arrived.says);
        if matches!(event.kind, EventKind::Withdrew { .. }) {
            arrived.left = Some(now);
            let rival = sim.world.rival(event.mech);
            arrived.won = rival.is_some_and(|rival| rival.beaten == 1 && !spoils(rival.ace).is_empty());
            arrived.who = rival.map(|rival| rival.ace);
        }
        // A friend is named once they have come down, and nobody has to ask who that was.
        if matches!(event.kind, EventKind::Slams { .. }) && brings_a_friend {
            arrived.at[1] = Some(now);
            comes_down = true;
        }
        if !matches!(event.kind, EventKind::Respawned)
            || sim.world.rival(event.mech).is_some_and(|rival| sim.is_a_friend(rival.ace))
        {
            continue;
        }
        // An ace may come in place of any of them.
        if sim.world.rival(event.mech).is_some() {
            arrived.at[1] = Some(now);
        }
        for side in (0..2).filter(|side| sim.fight().lead(*side) == event.mech) {
            arrived.at[side] = Some(now);
        }
    }
    // Whoever makes an entrance is named once there is somebody to see.
    if let Some(left) = sim.foe().and_then(|rival| sim.world.comes_in(rival.mech)) {
        arrived.at[1] = if left > NAMED { None } else { arrived.at[1].or(Some(now)) };
    }
    // Whoever has got away for good is still named for a moment, also if there is another.
    // A friend's name goes before that of whomever they came down on.
    if comes_down {
        arrived.left = None;
    }
    if arrived.left.is_none_or(|left| left + STAYS < now) || arrived.at[1] > arrived.left {
        arrived.who = sim.ace().map(|rival| rival.ace);
    }
    let is_a_friend = arrived.who.is_some_and(|ace| sim.is_a_friend(ace));
    let ace = arrived.who.map(billing);
    // In a mission they say what they have to say over the radio.
    let speaks = sim.world.comes_and_goes(1) && sim.world.mission.is_none();
    // The newest thing there is to say of an ace has both lines, since the player knows their own name.
    let said = match (&ace, arrived.at[1], arrived.left) {
        (Some(ace), at, Some(left)) if at.is_none_or(|at| at < left) => {
            let words = if !speaks {
                let won = if arrived.won { ". Its parts are in your hangar" } else { "" };
                [String::new(), format!("{} gets away{won}", ace.name)]
            } else if arrived.won && now > left + SAYS {
                [String::new(), format!("The parts of {} are in your hangar", ace.name)]
            } else {
                [ace.name.to_uppercase(), ace.leaves.into()]
            };
            Some((left, words))
        }
        // No name over that, since the fight goes on.
        (Some(_), at, _) if speaks && arrived.says.map(|(at, _)| at) > at => {
            arrived.says.map(|(at, words)| (at, [String::new(), words.into()]))
        }
        (Some(ace), Some(at), _) => {
            let line = match sim.fight() {
                Fight::Hunt(ace) => hunted(ace)[0],
                _ => arrived.who.filter(|_| is_a_friend).map_or(ace.line, for_us),
            };
            Some((at, [ace.name.to_uppercase(), line.into()]))
        }
        _ => None,
    };
    let left_of = |at: u32| (at + STAYS).saturating_sub(now);
    let said = said.map(|(at, words)| (left_of(at), words)).filter(|(left, _)| *left > 0);
    for (Line(side), mut text, mut color, mut shadow) in &mut lines {
        // Who leads the enemy in a battle for two was picked by nobody.
        let led = !matches!(sim.fight(), Fight::Together { .. });
        let there = *side == 0 || (!sim.alone() && ace.is_none() && led);
        // On a run it says what this fight is, and that has two lines whoever is in it.
        let opens = sim.fight().run().map(survival::opens);
        let own = match opens {
            Some(_) if ace.is_none() => arrived.at[0].map_or(0, left_of),
            _ => arrived.at[*side].filter(|_| there).map_or(0, left_of),
        };
        let (left, words, whose) = match &said {
            Some((left, words)) => (*left, words[*side].clone(), 1),
            None if own > 0 => (own, opens.map_or_else(|| words(&designs, *side), |words| words[*side].clone()), *side),
            None => (0, String::new(), *side),
        };
        if text.0 != words {
            text.0 = words;
        }
        let solid = (left as f32 / FADES as f32).min(1.0);
        let color_of = if is_a_friend { OURS } else { COLORS[whose] };
        color.set_if_neq(TextColor(color_of.with_alpha(solid)));
        shadow.color = Color::linear_rgba(0.0, 0.0, 0.0, 0.8 * solid);
    }
}

/// What there is to say of a side's first mech: its name, and the number if one was picked.
fn words(designs: &Designs, side: usize) -> String {
    let marks = &designs.shown(side).marks;
    let Some(name) = marks.name.as_deref().map(str::trim).filter(|name| !name.is_empty()) else { return String::new() };
    let number = marks.number.map(|number| format!("  {number:02}")).unwrap_or_default();
    format!("{}{name}{number}", if side == 1 { "against  " } else { "" })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::Design;
    use crate::sim::Fight;
    use mech_sim::Event;

    #[test]
    fn a_name_is_shown_when_its_mech_arrives_and_goes_away() {
        let mut designs = Designs::named(&[Some(Design::read("[marks]\nname = \"Bad Penny\"\nnumber = 3").unwrap()), None]);
        let mut app = App::new();
        app.insert_resource(Sim::new(default(), Fight::Duel, default(), &[default(); 2]))
            .add_message::<Happened>()
            .add_systems(Update, announce);
        designs.chosen[1].marks.name = Some(String::new());
        app.insert_resource(designs);
        app.world_mut().spawn_batch([0, 1].map(|side| {
            (Line(side), Text::default(), TextColor(Color::NONE), TextShadow { offset: Vec2::ZERO, color: Color::NONE })
        }));
        let mut at = |tick: u32| {
            app.world_mut().resource_mut::<Sim>().world.tick = tick;
            if tick == 1000 {
                app.world_mut().write_message(Happened(Event { mech: 0, kind: EventKind::Respawned }));
            }
            app.update();
            let mut lines: Vec<_> =
                app.world_mut().query::<(&Line, &Text)>().iter(app.world()).map(|(l, t)| (l.0, t.0.clone())).collect();
            lines.sort();
            lines.into_iter().map(|(_, text)| text).collect::<Vec<_>>()
        };
        let (named, nothing) = (["BAD PENNY  03", ""], ["", ""]);
        assert_eq!(at(0), nothing);
        assert_eq!(at(1), named);
        assert_eq!(at(STAYS / 2), named);
        assert_eq!(at(STAYS + 2), nothing);
        assert_eq!(at(1000), named);
        assert_eq!(at(1000 + STAYS), nothing);
        assert_eq!(at(2), named, "it started over");
    }
}
