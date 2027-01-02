//! The pages of a survival run: the way into it, what there is to take along between two fights, and how it ended.

use super::*;
use crate::survival::words::{self as said, share, trial, won};
use crate::survival::{Ended, Run, Under};
use mech_sim::{LAP, Offer, Upgrades};

/// How high a card with something to take along is, and the space inside it.
const TALL: f32 = 208.0;
const INSIDE: f32 = 20.0;

/// All that is on show of a run.
#[derive(Clone, PartialEq)]
pub struct Journey {
    on: Option<Under>,
    ended: Option<Ended>,
    offers: Vec<Offer>,
    /// The most fights that were won on the level that is picked.
    best: u16,
    /// What repairs put back, as a share of all armor.
    mends: f32,
}

impl Journey {
    pub fn new(run: &Run, level: Level, mends: f32) -> Self {
        Self { on: run.on, ended: run.ended, offers: run.offers(), best: run.best(level), mends }
    }
}

fn mech(at: usize) -> String {
    campaign::mechs().get(at).map_or("your own build".into(), |mech| format!("the {}", mech.design.name))
}

/// What has been picked up so far, for the end of a page's head.
fn carries(top: &mut ChildSpawnerCommands, letters: &Letters, carry: &str, upgrades: Upgrades) {
    let names = crate::survival::carried(upgrades.iter());
    if !names.is_empty() {
        let narrow = Node { max_width: px(900), margin: UiRect::top(px(2)), ..default() };
        top.spawn((words(format!("{carry} {names}"), FAINT, 0.12), letters.plain(21.0), narrow));
    }
}

/// What is said of the best run so far.
fn best(level: Level, best: u16) -> String {
    let level = level.name();
    match best {
        0 => String::new(),
        best if best < LAP => format!("Your best on {level}: {best} of {LAP}"),
        LAP => format!("You got through all {LAP} on {level}"),
        best => format!("Your best on {level}: {best} fights"),
    }
}

/// The way into a run, or back into the one that goes on.
pub fn run(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let (Some(journey), Some(stage)) = (&shows.run, shows.fight.run()) else { return };
    let place = view::showing(shows.place).name;
    let next = format!("{}: {place}. {}", said::number(stage), trial(stage.trial())[0]);
    page.spawn(column(10.0)).with_children(|top| {
        let small = if journey.on.is_some() { "You are on a run" } else { "Fight after fight" };
        top.spawn((words(small, ORANGE, 0.0), letters.strong(26.0)));
        top.spawn((words("SURVIVAL", BONE, 0.0), letters.name(104.0)));
        let narrow = Node { max_width: px(640), ..default() };
        if let Some(on) = &journey.on {
            let carried = on.carries();
            let about = format!("You fly {}, with {} of its armor.", mech(on.mech), share(carried.armor.to_num()));
            top.spawn((words(about, BONE.with_alpha(0.86), 0.05), letters.plain(24.0), narrow));
            carries(top, letters, "You carry", carried.upgrades);
            return;
        }
        let about = format!(
            "{LAP} fights in {LAP} places, each harder than the last, and a rival at the end of every third. Armor that you \
             lose stays lost. After each fight you pick a repair, or something new for your mech. Go down, and it is over."
        );
        top.spawn((words(about, BONE.with_alpha(0.86), 0.05), letters.plain(24.0), narrow));
        let best = best(shows.level, journey.best);
        if !best.is_empty() {
            top.spawn((words(best, ORANGE, 0.1), letters.strong(24.0)));
        }
    });
    page.spawn(column(20.0)).with_children(|low| {
        low.spawn(column(5.0)).with_children(|list| {
            for (index, row) in shows.rows().iter().enumerate() {
                let after = 0.08 + index as f32 * NEXT;
                let (name, value, turns) = match row {
                    Row::Go => {
                        let part = Part::new(On::Row(index), after).fill(ORANGE.with_alpha(0.7), ORANGE);
                        let node = Node { width: px(PICKS), margin: UiRect::bottom(px(9)), ..plate_of(PICKS) };
                        let words = [called(*row, shows).0, &next];
                        plate_in(list, letters, Press::Row(index), part, words, [BONE, Color::WHITE], node);
                        continue;
                    }
                    Row::YourMech => ("Mech", mech(shows.flies), false),
                    Row::Level => ("Difficulty", level(shows.level, shows.fight).0.into(), true),
                    _ => {
                        row_of_words(list, letters, index, called(*row, shows).0, after);
                        continue;
                    }
                };
                // It stands by itself here.
                let value = value.strip_prefix("the ").map_or(value.clone(), String::from);
                line_to_pick(list, letters, index, name, &value, turns, after);
            }
        });
        foot(low, letters, shows);
    });
}

/// What something to take along is called, what it does, and what kind of thing it is.
fn card(offer: Offer, on: &Under, mends: f32) -> [String; 3] {
    let armor = on.carries().armor.to_num::<f32>();
    match offer {
        Offer::Mend => {
            let after = (armor + mends).min(1.0);
            let about = match armor {
                armor if armor >= 1.0 => "You have all of your armor.".into(),
                armor => format!("From {} of your armor back up to {}.", share(armor), share(after)),
            };
            ["Repair".into(), about, "Armor".into()]
        }
        Offer::Upgrade(new) => {
            let [name, about] = said::upgrade(new);
            [name.into(), about.into(), "Upgrade".into()]
        }
        Offer::Mech(chance) => {
            let other = &campaign::mechs()[on.trade(chance)];
            let about = format!("{} It comes with all of its armor, and you keep your upgrades.", other.prize.about);
            [other.design.name.clone(), about, "Another mech".into()]
        }
    }
}

/// Where it goes next, and what there is to take along.
pub fn offers(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let Some(journey) = &shows.run else { return };
    let (Some(on), Some(stage)) = (&journey.on, shows.fight.run()) else { return };
    let (place, [name, about]) = (view::showing(shows.place).name, trial(stage.trial()));
    page.spawn(column(10.0)).with_children(|top| {
        let next = if stage.number < LAP { format!("Next, {} of {LAP}", stage.number + 1) } else { said::number(stage) };
        top.spawn((words(format!("{next}: {name}"), ORANGE, 0.0), letters.strong(26.0)));
        top.spawn((words(place.to_uppercase(), BONE, 0.0), letters.name(104.0)));
        let narrow = Node { max_width: px(720), ..default() };
        top.spawn((words(about, BONE.with_alpha(0.86), 0.05), letters.plain(24.0), narrow));
        let left = format!("You have {} of your armor.", share(on.carries().armor.to_num()));
        top.spawn((words(left, BONE.with_alpha(0.86), 0.08), letters.plain(24.0)));
        carries(top, letters, "You carry", on.carries().upgrades);
    });
    page.spawn(column(18.0)).with_children(|low| {
        low.spawn((words("Pick one, and the next fight begins", BONE, 0.1), letters.strong(24.0)));
        let line = Node { width: percent(100), column_gap: px(GAP), ..default() };
        low.spawn(line).with_children(|cards| {
            for (index, offer) in journey.offers.iter().enumerate() {
                let part = Part::new(On::Row(index), 0.14 + index as f32 * 2.0 * NEXT);
                let node = Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    max_width: px(420),
                    min_height: px(TALL),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    padding: UiRect::all(px(INSIDE)),
                    border: UiRect::all(px(3)),
                    ..default()
                };
                let fill = part.fill(PLATE, PLATE_LIT).edge(NOTHING, ORANGE);
                let [name, about, sort] = card(*offer, on, journey.mends);
                let edge = (BackgroundColor(NOTHING), BorderColor::all(NOTHING));
                cards.spawn((Press::Row(index), node, fill, edge)).with_children(|card| {
                    card.spawn((Text::new(sort), letters.strong(18.0), TextColor(NOTHING), part.ink(ORANGE, ORANGE)));
                    let ink = part.ink(BONE, Color::WHITE);
                    let name = Text::new(name.to_uppercase());
                    card.spawn((name, letters.strong(34.0), LetterSpacing::Px(0.6), TextColor(NOTHING), ink));
                    card.spawn((Text::new(about), letters.plain(21.0), TextColor(NOTHING), part.ink(FAINT, BONE)));
                });
            }
        });
        foot(low, letters, shows);
    });
}

/// How far it went.
pub fn over(page: &mut ChildSpawnerCommands, letters: &Letters, shows: &Shows) {
    let Some(journey) = &shows.run else { return };
    let Some(ended) = &journey.ended else { return };
    let (stage, count) = (ended.stage, ended.stage.number + u16::from(ended.won));
    page.spawn(column(10.0)).with_children(|top| {
        let small =
            if ended.won { "Run complete".into() } else { format!("The run is over at {}", said::number(stage).to_lowercase()) };
        top.spawn((words(small, ORANGE, 0.0), letters.strong(26.0)));
        let name = if ended.won { "YOU MADE IT".into() } else { format!("{count} WON") };
        top.spawn((words(name, BONE, 0.03), letters.name(118.0)));
        let narrow = || Node { max_width: px(760), ..default() };
        let (place, [what, _]) = (view::showing(stage.place()).name, trial(stage.trial()));
        let how = match ended.won {
            true => format!("All {count} fights, on {}, in {}.", stage.level.name(), mech(ended.mech)),
            false => {
                format!("{}, on {}, in {}. {place}, {what}, was the end of it.", won(count), stage.level.name(), mech(ended.mech))
            }
        };
        top.spawn((words(how, BONE.with_alpha(0.86), 0.1), letters.plain(24.0), narrow()));
        let record = if ended.best { "You never got this far before".into() } else { best(stage.level, journey.best) };
        top.spawn((words(record, ORANGE, 0.2), letters.strong(24.0)));
        carries(top, letters, "You carried", stage.carried.upgrades);
    });
    page.spawn(column(20.0)).with_children(|low| {
        rows(low, letters, shows, 0.3);
        foot(low, letters, shows);
    });
}
