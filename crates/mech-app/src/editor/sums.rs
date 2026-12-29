//! A mech at a glance: five bars for all of it, what kind each part and weapon is, the few things
//! about a choice that anybody would notice in a fight, and one line that says what it is for.
//!
//! All of it is worked out from the parts as they are, so a part that is added or changed is told
//! right. Only what the numbers can't tell is written down, in [`SAID`].

use super::figures::{self, Figure};
use crate::design;
use mech_sim::loadout::Fits;
use mech_sim::parts::EMPTY;
use mech_sim::{Item, Loadout, Rig, Slot, Tuning, Weapon};
use std::cmp::Ordering;

/// What a whole mech is good at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Armor,
    Speed,
    Dash,
    Energy,
    Firepower,
}

const GRADES: usize = 5;

impl Grade {
    pub const ALL: [Self; GRADES] = [Self::Armor, Self::Speed, Self::Dash, Self::Energy, Self::Firepower];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Armor => "Armor",
            Self::Speed => "Speed",
            Self::Dash => "Dash",
            Self::Energy => "Energy",
            Self::Firepower => "Firepower",
        }
    }

    /// What a mech is with a lot of it, and with little.
    const fn makes(self) -> [&'static str; 2] {
        match self {
            Self::Armor => ["tough", "fragile"],
            Self::Speed => ["fast", "slow"],
            Self::Dash => ["nimble", "clumsy"],
            Self::Energy => ["tireless", "short of energy"],
            Self::Firepower => ["hard-hitting", "lightly armed"],
        }
    }

    /// How much of it a mech has. Only good to compare one mech with another.
    fn of(self, rig: &Rig, loadout: &Loadout) -> f32 {
        let body = &rig.body;
        // Each to the share that it has in it, so that no unit counts for more than another.
        let mix = |parts: &[(mech_sim::Fp, f32)]| -> f32 {
            parts.iter().map(|(value, share)| value.to_num::<f32>().max(0.001).powf(*share)).product()
        };
        match self {
            Self::Armor => mix(&[(body.armor_max, 0.75), (body.stagger_limit, 0.25)]),
            Self::Speed => mix(&[(body.boost_speed, 0.5), (body.burn_speed, 0.25), (body.boost_accel, 0.25)]),
            Self::Dash => mix(&[
                (body.quick_speed, 0.3),
                (body.dash_speed, 0.15),
                (body.dash_turn, 0.15),
                (body.quick_cooldown, -0.3),
                (body.quick_cost, -0.1),
            ]),
            Self::Energy => mix(&[(body.energy_max, 0.5), (body.regen_ground, 0.3), (body.regen_air, 0.2)]),
            // Many small hits, or few that hurt: both are firepower.
            Self::Firepower => {
                let [each_second, at_once] = figures::firepower(rig, loadout);
                (each_second * at_once).sqrt()
            }
        }
    }
}

/// The least and the most there can be of each, for the length of the bars.
#[derive(Clone, Debug)]
pub struct Scale {
    game: Tuning,
    ends: [[f32; 2]; GRADES],
    /// How full the bars of the finished mech in the middle are: what the words about a mech compare it with.
    usual: [f32; GRADES],
}

impl Scale {
    pub fn new(game: &Tuning) -> Self {
        let read = |grade: Grade, loadout: &Loadout| grade.of(&loadout.rig(game), loadout);
        // The best mech there is in one way, and the worst: whatever does most for it in each slot, and once more,
        // because what a part does depends on what else is there.
        let end = |grade: Grade, sign: f32| {
            let mut best = Loadout::default();
            for slot in Slot::ALL.into_iter().chain(Slot::ALL) {
                for item in slot.choices() {
                    let mut other = best;
                    other.set(slot, item.id).expect("a choice for this slot");
                    if sign * read(grade, &other) > sign * read(grade, &best) {
                        best = other;
                    }
                }
            }
            read(grade, &best)
        };
        let ends = Grade::ALL.map(|grade| [end(grade, -1.0), end(grade, 1.0)]);
        let mut scale = Self { game: *game, ends, usual: [0.0; GRADES] };
        let finished: Vec<_> = design::built_in().map(|design| scale.bars(&design.loadout)).collect();
        scale.usual = std::array::from_fn(|at| {
            let mut one: Vec<_> = finished.iter().map(|bars| bars[at]).collect();
            one.sort_by(f32::total_cmp);
            one[one.len() / 2]
        });
        scale
    }

    /// Whether it still goes with the game's numbers.
    pub fn fits(&self, game: &Tuning) -> bool {
        self.game == *game
    }

    /// How full each bar is, from 0 to 1. The worst there is still has a little.
    pub fn bars(&self, loadout: &Loadout) -> [f32; GRADES] {
        const LEAST: f32 = 0.08;
        let rig = loadout.rig(&self.game);
        std::array::from_fn(|at| {
            let [low, high] = self.ends[at].map(f32::ln);
            let share = (Grade::ALL[at].of(&rig, loadout).ln() - low) / (high - low).max(0.001);
            LEAST + (1.0 - LEAST) * share.clamp(0.0, 1.0)
        })
    }

    /// What a whole mech is like: "Fast but fragile".
    pub fn style(&self, loadout: &Loadout) -> String {
        /// How far from the usual something has to be to be worth a word, and a second word of praise.
        const FAR: f32 = 0.06;
        const FARTHER: f32 = 0.14;
        let bars = self.bars(loadout);
        let mut off: Vec<_> = (0..GRADES).map(|at| (Grade::ALL[at], bars[at] - self.usual[at])).collect();
        off.sort_by(|a, b| b.1.total_cmp(&a.1));
        let good: Vec<_> = off[..2]
            .iter()
            .zip([FAR, FARTHER])
            .filter(|((_, by), far)| by > far)
            .map(|((grade, _), _)| grade.makes()[0])
            .collect();
        let bad = off.last().filter(|(_, by)| *by < -FAR).map(|(grade, _)| grade.makes()[1]);
        capital(&match (good.is_empty(), bad) {
            (true, None) => "an all-rounder".into(),
            (true, Some(bad)) => bad.into(),
            (false, None) => good.join(" and "),
            (false, Some(bad)) => format!("{} but {bad}", good.join(" and ")),
        })
    }
}

fn capital(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

/// By weight, against the default mech's.
fn size(weight: i32, usual: i32) -> &'static str {
    let (share, more) = (weight as f32 / usual.max(1) as f32, weight - usual);
    // A ton or two is nothing, even on a head that hardly weighs more.
    match more {
        ..=-2 if share < 0.93 => "Light",
        3.. if share > 1.24 => "Heavy",
        _ => "Balanced",
    }
}

/// What the ready-made mech that this item belongs to is meant to be. By weight all of them are near the default one: what makes
/// them slow or fast is said in their engines.
fn meant(item: &Item) -> &'static str {
    match item.id.split('_').next() {
        Some("seawall" | "groundswell" | "carapace") => "Heavy",
        Some("skipjack") => "Light",
        _ => "Balanced",
    }
}

/// How heavy a whole mech is, next to the finished ones. The default one is the lightest of those that are put together.
pub fn build(loadout: &Loadout) -> &'static str {
    if loadout.is_ready_made() {
        return meant(loadout.get(Slot::Torso));
    }
    match loadout.weight() as f32 / Loadout::default().weight() as f32 {
        share if share < 1.15 => "Light",
        share if share > 1.4 => "Heavy",
        _ => "Balanced",
    }
}

/// What kind of thing an item is, in a word or two. Nothing for fittings and cores, which are few.
pub fn kind(slot: Slot, item: &Item) -> &'static str {
    match item.fires {
        Some(weapon) => match weapon {
            Weapon::Cannon | Weapon::Twin | Weapon::Fan => "Laser",
            Weapon::Beam | Weapon::Coil => "Great beam",
            Weapon::Plasma => "Plasma",
            Weapon::Arc | Weapon::Sting => "Lightning",
            Weapon::Ward | Weapon::Guard => "Shield",
            Weapon::Bare => "",
            Weapon::Rifle => "Beam rifle",
            Weapon::Swell => "Great cannon",
            Weapon::Brace => "Stance",
            Weapon::Rotary | Weapon::Downpour => "Rapid fire",
            Weapon::Slug => "Rifle",
            Weapon::Shell => "Heavy cannon",
            Weapon::Scatter => "Close range",
            Weapon::Mortar | Weapon::Cluster | Weapon::Bomblet => "From above",
            Weapon::Rail => "Rail gun",
            Weapon::Hammer => "Hammers",
            Weapon::Crescent | Weapon::Blade | Weapon::Greatsword => "Sword",
            Weapon::Harpoon => "Harpoon",
            Weapon::Missile | Weapon::Spear => "Missiles",
            Weapon::Rocket => "Rockets",
            Weapon::Drone => "Drones",
            Weapon::Lure => "Decoy",
            Weapon::Quill => "Needles",
        },
        None => match item.fits {
            Fits::Fitting | Fits::Core | Fits::Nothing => "",
            _ if item.ready_made => meant(item),
            _ => size(item.weight, Loadout::default().get(slot).weight),
        },
    }
}

/// Which of the few buttons over the list it is under.
pub fn group(slot: Slot, item: &Item) -> &'static str {
    let Some(weapon) = item.fires else { return kind(slot, item) };
    if item.fits == Fits::BothHands {
        return "Both hands";
    }
    match weapon {
        Weapon::Rotary
        | Weapon::Downpour
        | Weapon::Slug
        | Weapon::Shell
        | Weapon::Scatter
        | Weapon::Cluster
        | Weapon::Bomblet => "Guns",
        Weapon::Missile => "Missiles",
        Weapon::Rocket | Weapon::Mortar => "Barrage",
        Weapon::Drone | Weapon::Lure => "Helpers",
        _ => "Energy",
    }
}

/// The most that are pointed out about one choice.
const MOST: usize = 4;

/// What anybody would notice in a fight between the mech as it is and as it would be: the gains, and then the losses.
/// No more than [`MOST`], and never only the one kind when there is some of the other.
pub fn noticed(slot: Option<Slot>, now: &Loadout, then: &Loadout, game: &Tuning) -> [Vec<Figure>; 2] {
    sorted(figures::between(slot, now, then, game), MOST, 2)
}

/// The figures that change the most, gains and losses apart, with at most so many about the same thing.
fn sorted(mut all: Vec<Figure>, most: usize, alike: usize) -> [Vec<Figure>; 2] {
    all.retain(|figure| figure.weight() > 0.0 && figure.gain().is_some());
    all.sort_by(|a, b| b.weight().total_cmp(&a.weight()));
    let mut told = Vec::new();
    all.retain(|figure| {
        let this = (figure.felt.about, figure.gain());
        told.push(this);
        told.iter().filter(|other| **other == this).count() <= alike
    });
    let (mut gains, mut losses): (Vec<_>, Vec<_>) = all.into_iter().partition(|figure| figure.gain() == Some(true));
    while gains.len() + losses.len() > most {
        // Of the side that has more to say, and otherwise whichever matters less.
        let last = |side: &[Figure]| side.last().map_or(0.0, Figure::weight);
        let from_gains = match gains.len().cmp(&losses.len()) {
            Ordering::Equal => last(&gains) <= last(&losses),
            longer => longer == Ordering::Greater,
        };
        if from_gains {
            gains.pop()
        } else {
            losses.pop()
        };
    }
    [gains, losses]
}

/// Letters that fit in a list next to a name and a kind.
const LONGEST: usize = 50;

/// What an item is for, in one short line: what it is good at, and what that costs.
pub fn line(slot: Slot, item: &Item, game: &Tuning) -> String {
    if let Some((_, said)) = SAID.iter().find(|(id, _)| *id == item.id) {
        return (*said).into();
    }
    let usual = Loadout::default();
    if item.id == usual.get(slot).id {
        return item.about.into();
    }
    let mut with = usual;
    with.set(slot, item.id).expect("a choice for this slot");
    let all = figures::between(Some(slot), &usual, &with, game);
    let told = |most: usize| {
        let [gains, losses] = sorted(all.clone(), most, 1).map(|side| {
            let word = |figure: &Figure| if figure.then > figure.now { figure.felt.more } else { figure.felt.less };
            side.iter().map(word).collect::<Vec<_>>().join(", ")
        });
        match (gains.is_empty(), losses.is_empty()) {
            (true, true) => first_words(item.about),
            (false, false) => capital(&format!("{gains}, but {losses}")),
            _ => capital(&(gains + &losses)),
        }
    };
    // What is said third is what matters least.
    Some(told(3)).filter(|line| line.len() <= LONGEST).unwrap_or_else(|| told(2))
}

/// The beginning of a longer text, up to where it takes a breath.
fn first_words(about: &str) -> String {
    let end = about.find([':', ',', '.']).unwrap_or(about.len());
    about[..end].into()
}

/// What the numbers can't tell about an item, by its id. An item that isn't here gets its line from its numbers.
const SAID: &[(&str, &str)] = &[
    (EMPTY, "Nothing, and no weight"),
    ("lookout", "Hold your aim and it locks from twice as far"),
    ("crucible", "Faster as its engines heat, but hits hurt more"),
    ("stonemason", "Stand still: half the damage from ahead"),
    ("buttress", "Stops in half the distance, then jumps higher"),
    ("thunderhead", "Turns in the afterburner, but slow to start"),
    ("bailiff", "Rail guns load and aim faster"),
    ("wardens", "Heavy, and shields are whole again sooner"),
    ("athanor", "The more armor is gone, the faster it all runs"),
    ("brands", "Blades reach further and come again sooner"),
    ("epaulets", "Longer blows, and mortars that land sooner"),
    ("stevedore", "For great beams: swings and braces them"),
    ("bosun", "Loads the shoulders sooner"),
    ("pugilist", "For hammers and scatter cannons"),
    ("palps", "For lightning: gathers it sooner"),
    ("braggart", "For swords, and a longer firebrand"),
    ("longshore", "For harpoons, and half the recoil"),
    ("openhand", "For needles: opens the spines sooner"),
    ("trestle", "Four legs: guns hardly push it, slow to turn"),
    ("outrigger", "Steps over low walls, turns like a ship"),
    ("pendant", "Never touches the ground, and glides on"),
    ("snuffer", "Hardly drinks: cheap dashes and climbs"),
    ("sunspear", "Glows, flashes, one fast heavy bolt"),
    ("daybreaker", "Glows, then nearly staggers by itself"),
    ("breakwater", "Gathers, snaps out, bursts where it lands"),
    ("landslide", "Gathers for long, then a massive blast"),
    ("millstone", "Pours out rounds, slow to swing after a dash"),
    ("bellringer", "Glows, then one shell that throws what it hits"),
    ("thresher", "Opens, flashes. Brutal close by, not past 100 m"),
    ("chandelier", "Rains bomblets, behind cover too"),
    ("solstice", "Charge it, then sweep a great beam"),
    ("volute", "Wind it up for one colossal beam"),
    ("epitaph", "Three battleship guns, a flash before each"),
    ("haymaker", "Draw the springs, leap, and strike"),
    ("medusa", "Strikes everybody near, all round"),
    ("estoc", "Its cuts fly on as edges of light"),
    ("entourage", "Rings them with needles that close in at once"),
    ("vow", "Sweep: they must jump. Cleave: splits the ground"),
    ("gaffer", "Hooks an enemy and hauls them in"),
    ("foregone", "Two slugs that lead their target. Brace to charge"),
    ("lychgate", "A shut gate, and a gun that fires through it"),
    ("misericords", "A stab to sidestep, and a cut to jump over"),
    ("precedence", "A long thrust, and a longer charge"),
    ("floodgate", "Swallows fire, then throws it back"),
    ("plumbline", "One slug through walls and everybody"),
    ("stormglass", "Leaps to your target and those near it"),
    ("loom", "Eight beams sweep across, low: jump over them"),
    ("hailstorm", "Sixteen that arrive together"),
    ("monsoon", "Thirty-two that fill the sky"),
    ("hammerfall", "Six great ones that shake what they hit"),
    ("quiver", "Six fast, heavy javelins, one by one"),
    ("stampede", "Four rolls of ten, a flash before each"),
    ("carillon", "Eight great shells on marked places"),
    ("wolfpack", "Six jets that line up, flash, fire as one"),
    ("brood", "Six slower ones, for longer. They fire as one"),
    ("mantle", "No weapon at all, only armor"),
    ("vespers", "Four heavy shells that come down together"),
    ("brazier", "Two bursts of ten hot rockets, soon ready again"),
    ("ensigns", "Shells in two files, with a lane between them"),
    ("falselight", "Draws aim and missiles away from you"),
    ("flares", "Draw most missiles off by themselves"),
    ("gyros", "Half the recoil, lighter landings"),
    ("spare_tank", "A third more energy"),
    ("range_finder", "Marks where your shots will meet them"),
    ("floodtide", "Eight seconds of endless energy"),
    ("broadside", "Fires every weapon at once"),
    ("molt", "Blasts its armor off, then runs lighter"),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn with(slot: Slot, id: &str) -> Loadout {
        let mut loadout = Loadout::default();
        loadout.set(slot, id).unwrap();
        loadout
    }

    /// Everything that can be fitted somewhere.
    fn everything() -> impl Iterator<Item = (Slot, &'static Item)> {
        Slot::ALL.into_iter().flat_map(|slot| slot.choices().map(move |item| (slot, item)))
    }

    /// A part that is added without a word about it gets a line from its numbers, and if they say nothing, from its text.
    #[test]
    fn every_item_has_a_line_that_fits() {
        for (slot, item) in everything() {
            let line = line(slot, item, &Tuning::default());
            assert!((4..=LONGEST).contains(&line.len()), "{}: {line:?} has {} letters", item.id, line.len());
        }
        for (id, _) in SAID {
            assert!(
                everything().any(|(_, item)| item.id == *id),
                "there is no {id} any more, so nothing has to be said about it"
            );
        }
    }

    #[test]
    fn a_line_says_what_a_part_is_good_at_and_what_it_costs() {
        let rampart = with(Slot::Torso, "rampart");
        assert_eq!(line(Slot::Torso, rampart.get(Slot::Torso), &Tuning::default()), "Heavy armor, hard to stagger, but slow");
    }

    #[test]
    fn only_what_can_be_felt_is_pointed_out() {
        let (usual, game) = (Loadout::default(), Tuning::default());
        for (slot, item) in everything() {
            let [gains, losses] = noticed(Some(slot), &usual, &with(slot, item.id), &game);
            assert!(gains.len() + losses.len() <= MOST, "{}", item.id);
        }
        // Four tons more take a metre a second off its speed, which nobody notices. That it loads slower everybody does.
        let [gains, losses] = noticed(Some(Slot::RightHand), &usual, &with(Slot::RightHand, "bellringer"), &game);
        let names = |side: &[Figure]| side.iter().map(|figure| figure.name).collect::<Vec<_>>();
        assert!(names(&gains).contains(&"Damage, all hits"), "{:?}", names(&gains));
        assert_eq!(names(&losses), ["Loads in", "Speed of a shot"]);
        assert!(noticed(None, &usual, &usual, &game).iter().all(Vec::is_empty));
    }

    #[test]
    fn the_bars_go_the_way_the_mech_does() {
        let scale = Scale::new(&Tuning::default());
        let usual = scale.bars(&Loadout::default());
        let by = |slot, id, grade: Grade| scale.bars(&with(slot, id))[grade as usize] - usual[grade as usize];
        assert!(by(Slot::Torso, "rampart", Grade::Armor) > 0.1 && by(Slot::Torso, "rampart", Grade::Speed) < 0.0);
        assert!(by(Slot::Engines, "dragonfly", Grade::Dash) > 0.1 && by(Slot::Fitting1, "spare_tank", Grade::Energy) > 0.1);
        assert!(by(Slot::Shoulders, "carillon", Grade::Firepower) > 0.1);
        for design in design::built_in() {
            let bars = scale.bars(&design.loadout);
            assert!(bars.iter().all(|bar| (0.0..=1.0).contains(bar)), "{}: {bars:?}", design.name);
        }
    }

    #[test]
    #[ignore = "prints what the hangar says about everything"]
    fn all_that_is_said() {
        let game = Tuning::default();
        let scale = Scale::new(&game);
        for slot in Slot::ALL {
            println!("== {}", slot.id());
            for item in slot.choices() {
                let mut with = Loadout::default();
                with.set(slot, item.id).unwrap();
                let [gains, losses] = noticed(Some(slot), &Loadout::default(), &with, &game);
                let told = |side: &[Figure]| {
                    side.iter().map(|figure| format!("{} {}", figure.name, figure.share())).collect::<Vec<_>>().join("; ")
                };
                println!(
                    "{:14} {:12} {:10} | {:50} | {} // {}",
                    item.name,
                    kind(slot, item),
                    group(slot, item),
                    line(slot, item, &game),
                    told(&gains),
                    told(&losses)
                );
            }
        }
        for design in crate::design::built_in() {
            let bars = scale.bars(&design.loadout).map(|bar| format!("{:3.0}", bar * 100.0)).join(" ");
            println!(
                "{:14} {:4}t {:9} {bars}  {}",
                design.name,
                design.loadout.weight(),
                build(&design.loadout),
                scale.style(&design.loadout)
            );
        }
    }
}
