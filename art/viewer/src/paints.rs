//! Rows of mechs in different paint or with different marks, to judge them next to each other.

use bevy::prelude::*;
use mech_art::{
    blade::{Slash, Swing},
    coats::{Finish, Pattern, Weather},
    extras::{Antennas, Cables, Cloak, Crest, Extras, Fins, Plates, Skirts},
    kit::{Kit, ZONES},
    marks::{Emblem, Marks, Spot},
    mech::{Drive, Mech},
    surfaces::{LIONFISH, Livery, RIVAL},
};
use mech_sim::Slot;

/// How far apart they stand.
const APART: f32 = 15.0;

const STROKES: [Swing; 5] =
    [Swing::Low, Swing::Draws(Slash::Down), Swing::Lunge(Slash::Down), Swing::Through(Slash::Down, 0.55), Swing::Sweep(0.7)];

/// One mech of a row.
#[derive(Clone)]
pub struct Look {
    pub paint: [Livery; ZONES],
    pub kit: Kit,
    pub marks: Marks,
    pub extras: Extras,
}

/// The mechs in the picture of this name, from left to right, or none if it is of something else.
pub fn row(name: &str) -> Vec<Look> {
    let marked = |(index, kit): (usize, Kit)| Look {
        paint: [LIONFISH; ZONES],
        kit,
        marks: Marks {
            number: Some(12 + 23 * index as u8),
            name: Some(["OLD THUNDER", "PLAN B", "GOOD NEIGHBOR", "UNDERTOW", "SECOND WIND", "BAD PENNY"][index % 6].into()),
            emblem: Some(Emblem::ALL[(index * 7 + 1) % 20]),
            spot: Spot::Both,
            ink: None,
            wins: 23,
        },
        extras: Extras::default(),
    };
    let plain = |paint| Look { paint, kit: Kit::default(), marks: Marks::default(), extras: Extras::default() };
    let wears = |extras| Look { extras, ..plain([LIONFISH; ZONES]) };
    let fitted = |kit| Look { kit, ..wears(worn()[2]) };
    match name.trim_end_matches("-back") {
        "extras" => worn().map(wears).into(),
        "extras-1" => vec![wears(worn()[0])],
        "extras-2" => vec![wears(worn()[1])],
        "extras-3" => vec![wears(worn()[2])],
        "extras-4" => vec![wears(worn()[3])],
        // The same things on every other part they can be fixed to.
        "fit-heads" => Slot::Head.choices().map(|item| fitted(Kit { head: item.id, ..default() })).collect(),
        "fit-torsos" => Slot::Torso.choices().map(|item| fitted(Kit { torso: item.id, ..default() })).collect(),
        "fit-arms" => Slot::Arms.choices().map(|item| fitted(Kit { arms: item.id, ..default() })).collect(),
        "fit-legs" => Slot::Legs.choices().map(|item| fitted(Kit { legs: item.id, ..default() })).collect(),
        "fit-engines" => Slot::Engines.choices().map(|item| fitted(Kit { engines: item.id, ..default() })).collect(),
        "cloaks" => Cloak::ALL[1..].iter().map(|&cloak| wears(Extras { cloak, ..default() })).collect(),
        "burning" => [Cloak::Full; 4].map(|cloak| wears(Extras { cloak, ..default() })).into(),
        // The blade out: what the arm does with it, and what gives way for it on other mechs.
        "blade" => vec![wears(Extras::default()); STROKES.len()],
        "blade-mechs" => vec![
            wears(Extras { cloak: Cloak::Full, ..default() }),
            fitted(Kit { legs: "trestle", ..default() }),
            fitted(Kit { right_hand: "solstice", ..default() }),
            fitted(Kit { torso: "portcullis", ..default() }),
        ],
        "marks" => {
            let torsos = Slot::Torso.choices().map(|item| Kit { torso: item.id, ..default() });
            torsos.enumerate().map(marked).collect()
        }
        "wins" => Slot::Arms.choices().map(|item| Kit { arms: item.id, ..default() }).enumerate().map(marked).collect(),
        _ => painted(name).into_iter().map(plain).collect(),
    }
}

/// Sets that show every piece there is.
fn worn() -> [Extras; 4] {
    let one = Extras {
        crest: Crest::Keel,
        fins: Fins::Blades,
        antennas: Antennas::Whips,
        plates: Plates::Slabs,
        skirts: Skirts::Tassets,
        cables: Cables::Loops,
        ..default()
    };
    let (barbs, tails) = (Plates::Barbs, Skirts::Tails);
    let two = Extras { crest: Crest::Quills, fins: Fins::Strakes, plates: barbs, skirts: tails, antennas: Antennas::Bare, ..one };
    let three = Extras {
        crest: Crest::Hood,
        fins: Fins::Heels,
        antennas: Antennas::Both,
        skirts: Skirts::Both,
        cables: Cables::Torn,
        ..one
    };
    let four = Extras { plates: Plates::Door, cloak: Cloak::Tails, crest: Crest::Bare, fins: Fins::Bare, ..three };
    [one, two, three, four]
}

fn painted(name: &str) -> Vec<[Livery; ZONES]> {
    let with = |change: &dyn Fn(&mut Livery)| {
        let mut livery = LIONFISH;
        change(&mut livery);
        [livery; ZONES]
    };
    let patterned = |pattern: Pattern| with(&|l| (l.pattern, l.second) = (pattern, pattern.usual(l.armor, l.accent)));
    let blue = Livery { armor: Vec3::new(0.1, 0.19, 0.42), accent: Vec3::new(0.7, 0.32, 0.02), wear: 0.2, ..LIONFISH };
    match name {
        "patterns" => Pattern::ALL[1..].iter().copied().map(patterned).collect(),
        "finishes" => Finish::ALL.iter().map(|&finish| [Livery { finish, ..blue }; ZONES]).collect(),
        "weathers" => Weather::ALL.iter().map(|&weather| with(&|l| (l.weather, l.wear) = (weather, 0.75))).collect(),
        "parts" => {
            let mut mixed = [blue; ZONES];
            for (zone, livery) in mixed.iter_mut().enumerate().filter(|(zone, _)| zone % 2 == 1) {
                *livery = if zone == 3 { RIVAL } else { LIONFISH };
            }
            vec![mixed]
        }
        _ => Pattern::named(name).into_iter().map(patterned).collect(),
    }
}

/// Lines them up, a little turned, so that the front and one side show.
pub fn line_up<'a>(name: &str, mechs: impl Iterator<Item = Mut<'a, Mech>>) {
    // The wins are on the outside of the right arm.
    let turn = if name == "wins" { -1.85 } else { 2.65 };
    let turn = if name.ends_with("-back") { turn + 2.9 } else { turn };
    let mut mechs: Vec<_> = mechs.collect();
    let middle = (mechs.len() as f32 - 1.0) / 2.0;
    for (index, mech) in mechs.iter_mut().enumerate() {
        mech.at = Vec3::X * (index as f32 - middle) * APART;
        mech.turn = Quat::from_rotation_y(turn);
        if name.starts_with("burning") {
            mech.drive.damage = 0.18 * index as f32;
            (0..500).for_each(|_| mech.step(1.0 / 60.0));
        }
        if name.starts_with("blade") {
            let swing = STROKES.get(index).copied().filter(|_| !name.starts_with("blade-mechs"));
            mech.drive = Drive { bare: 1.0, heat: 0.7, swing: swing.unwrap_or_default(), ..mech.drive };
        }
        (0..200).for_each(|_| mech.step(1.0 / 60.0));
    }
}

/// Where such a picture is taken from, what it looks at, and how wide.
pub fn view(count: usize) -> (Vec3, Vec3, f32) {
    let far = (count as f32 * APART * 0.5 + 3.0).max(16.0);
    (Vec3::new(-3.0, 9.0, far * 2.5), Vec3::new(0.0, 8.6, 0.0), 27.0)
}
