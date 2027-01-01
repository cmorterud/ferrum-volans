//! A mech somebody put together: what it is made of, and how it is painted. Kept as a small text file.
//!
//! The parts go to the simulation as a [`Loadout`]. The paint stays here: the simulation has no place
//! for it, so how a mech looks can't change how it plays.

use crate::aces::Guest;
use crate::kept;
use crate::sim::Role;
use bevy::prelude::*;
use mech_art::coats::{Finish, Pattern, Weather};
use mech_art::extras::{Antennas, Cables, Cloak, Crest, Extras, Fins, Plates, Skirts};
use mech_art::kit::{Kit, ZONES, Zone};
use mech_art::marks::{Emblem, Marks, Spot};
use mech_art::surfaces::{LIONFISH, Livery, RIVAL};
use mech_sim::loadout::Misfit;
use mech_sim::{Loadout, Slot};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The designs that come with the game, by the name that picks them.
const BUILT_IN: &[(&str, &str)] = &[
    ("standard", include_str!("../../../designs/standard.toml")),
    ("juggernaut", include_str!("../../../designs/juggernaut.toml")),
    ("kestrel", include_str!("../../../designs/kestrel.toml")),
    ("gunsmith", include_str!("../../../designs/gunsmith.toml")),
    ("lamplighter", include_str!("../../../designs/lamplighter.toml")),
    ("dray", include_str!("../../../designs/dray.toml")),
    ("gatekeeper", include_str!("../../../designs/gatekeeper.toml")),
    ("avalanche", include_str!("../../../designs/avalanche.toml")),
    ("bellwether", include_str!("../../../designs/bellwether.toml")),
    ("surveyor", include_str!("../../../designs/surveyor.toml")),
    ("weathervane", include_str!("../../../designs/weathervane.toml")),
    ("falconer", include_str!("../../../designs/falconer.toml")),
    ("undertow", include_str!("../../../designs/undertow.toml")),
    ("highwayman", include_str!("../../../designs/highwayman.toml")),
    ("portcrane", include_str!("../../../designs/portcrane.toml")),
    ("ammonite", include_str!("../../../designs/ammonite.toml")),
    ("hermit", include_str!("../../../designs/hermit.toml")),
    ("thumbsplitter", include_str!("../../../designs/thumbsplitter.toml")),
    ("man_o_war", include_str!("../../../designs/man_o_war.toml")),
    ("fiddler", include_str!("../../../designs/fiddler.toml")),
    ("wrecklight", include_str!("../../../designs/wrecklight.toml")),
    ("volans", include_str!("../../../designs/volans.toml")),
    ("penitent", include_str!("../../../designs/penitent.toml")),
    ("verdict", include_str!("../../../designs/verdict.toml")),
    ("vigil", include_str!("../../../designs/vigil.toml")),
    ("cinder", include_str!("../../../designs/cinder.toml")),
    ("marshal", include_str!("../../../designs/marshal.toml")),
    ("seawall", include_str!("../../../designs/seawall.toml")),
    ("groundswell", include_str!("../../../designs/groundswell.toml")),
    ("carapace", include_str!("../../../designs/carapace.toml")),
    ("skipjack", include_str!("../../../designs/skipjack.toml")),
    ("cloudburst", include_str!("../../../designs/cloudburst.toml")),
    ("crosscurrent", include_str!("../../../designs/crosscurrent.toml")),
    ("marlin", include_str!("../../../designs/marlin.toml")),
];

/// Where what is built in the game is kept, under the folder it is started from.
pub const GARAGE: &str = "garage";
/// How many designs the player can keep.
pub const PLACES: usize = 6;
/// What the two mechs of the last fight are kept as, to start with the next time.
const LAST: [&str; 2] = ["mine", "rival"];

/// What the two mechs are made of: the player's, then the bot's.
#[derive(Resource)]
pub struct Designs {
    pub chosen: [Design; 2],
    /// Looked at in the editor and not chosen yet, in place of that mech's.
    pub tried: Option<(usize, Design)>,
    /// What the player flies in the campaign, in place of their own.
    pub lent: Option<Design>,
    /// The ace who is there in place of the bot's mech, and which of theirs they have.
    pub guest: Option<Guest>,
    /// Those that a mission brings of its own, whatever was picked.
    pub known: Vec<(Role, Design)>,
    /// What somebody at the other end of a network flies, against the player or next to them.
    pub met: Option<(Role, Design)>,
    /// Those of a fight that is watched again, in place of all that is picked by now.
    pub film: Option<[Design; 2]>,
    /// The fights the player's mech has a mark for. See [`crate::record`].
    pub wins: u32,
    /// Where they are kept. A scripted run keeps nothing.
    folder: Option<PathBuf>,
}

/// What the player keeps in each place, or why it can't be read.
pub type Garage = [Result<Option<Design>, String>; PLACES];

/// What each side wears where a design doesn't say.
pub const SIDES: [&Livery; 2] = [&LIONFISH, &RIVAL];

impl Designs {
    /// What the player flies.
    pub fn own(&self) -> &Design {
        if let Some([own, _]) = &self.film {
            return own;
        }
        self.lent.as_ref().unwrap_or(&self.chosen[0])
    }

    /// What the picked mech of a side looks like at the moment.
    pub fn shown(&self, side: usize) -> &Design {
        match &self.tried {
            Some((whose, design)) if *whose == side => design,
            _ => match &self.guest {
                Some(guest) if guest.role == (Role { side, place: 0 }) => guest.design(),
                _ if side == 0 => self.own(),
                _ => self
                    .film
                    .as_ref()
                    .map(|[_, rival]| rival)
                    .or(self.met_as(Role { side, place: 0 }))
                    .unwrap_or(&self.chosen[side]),
            },
        }
    }

    /// What the one at the other end of a network brings, if this is theirs.
    fn met_as(&self, role: Role) -> Option<&Design> {
        self.met.as_ref().filter(|(whose, _)| *whose == role).map(|(_, design)| design)
    }

    /// What a full mech was built from, unless it is one of the hired ones, which wear nothing but the colors of their
    /// side: to be told apart from the other's, and so that a large battle draws no more than it has to.
    fn design(&self, role: Role) -> Option<&Design> {
        if let Some((_, design)) = self.known.iter().find(|(known, _)| *known == role) {
            return Some(design);
        }
        // Who leads the enemy in a battle for two is hired like the rest, as each of the two may have picked somebody else.
        if let Some((Role { side: 0, .. }, _)) = self.met
            && role != (Role { side: 0, place: 0 })
        {
            return self.met_as(role);
        }
        let guest = self.guest.as_ref().filter(|guest| guest.role == role && role.place > 0).map(Guest::design);
        guest.or_else(|| (role.place == 0).then(|| self.shown(role.side)))
    }

    /// The kit of any full mech, and the paint of each of its parts.
    pub fn of(&self, role: Role) -> (Kit, [Livery; ZONES]) {
        let base = SIDES[role.side];
        match self.design(role) {
            Some(design) => (design.kit(), design.paint.over(base)),
            None => (hired(role).kit(), [*base; ZONES]),
        }
    }

    /// The paint of a full mech, unless it only wears the colors of its side.
    pub fn paint(&self, role: Role) -> Option<&Paint> {
        self.design(role).map(|design| &design.paint)
    }

    /// What is written on a full mech.
    pub fn marks(&self, role: Role) -> Marks {
        let Some(design) = self.design(role) else { return Marks::default() };
        let wins = if role.side == 0 && design.victories { self.wins } else { 0 };
        Marks { wins, ..design.marks.clone() }
    }

    /// What a full mech wears.
    pub fn extras(&self, role: Role) -> Extras {
        self.design(role).map_or_else(Extras::default, |design| design.extras)
    }

    /// The two that a fight begins with.
    pub fn picked(&self) -> [Design; 2] {
        [self.own().clone(), self.chosen[1].clone()]
    }

    pub fn loadouts(&self) -> [Loadout; 2] {
        [self.own(), &self.chosen[1]].map(|design| design.loadout)
    }

    /// The same as if no ace were there.
    pub fn without_guest(&self) -> Self {
        let (chosen, tried, lent) = (self.chosen.clone(), self.tried.clone(), self.lent.clone());
        Self {
            chosen,
            tried,
            lent,
            guest: None,
            known: self.known.clone(),
            met: self.met.clone(),
            film: self.film.clone(),
            wins: self.wins,
            folder: None,
        }
    }

    /// Those named to the program, or else those of the last fight, or else the default.
    pub fn at_start(named: &[Option<Design>; 2]) -> Self {
        Self::kept_in(GARAGE.into(), named)
    }

    pub fn kept_in(folder: PathBuf, named: &[Option<Design>; 2]) -> Self {
        let last = |mech: usize| match read_kept(&folder, LAST[mech]) {
            Ok(design) => design.unwrap_or_default(),
            Err(why) => {
                warn!("{why}");
                Design::default()
            }
        };
        let chosen = [0, 1].map(|mech| named[mech].clone().unwrap_or_else(|| last(mech)));
        Self {
            chosen,
            tried: None,
            lent: None,
            guest: None,
            known: Vec::new(),
            met: None,
            film: None,
            wins: 0,
            folder: Some(folder),
        }
    }

    /// Only those named, and otherwise the default, so that scripted runs can be compared.
    pub fn named(named: &[Option<Design>; 2]) -> Self {
        let chosen = named.each_ref().map(|design| design.clone().unwrap_or_default());
        Self { chosen, tried: None, lent: None, guest: None, known: Vec::new(), met: None, film: None, wins: 0, folder: None }
    }

    /// So that the next start goes on with them.
    pub fn keep_for_next_time(&self) {
        let Some(folder) = &self.folder else { return };
        for (design, name) in self.chosen.iter().zip(LAST) {
            if let Err(why) = keep(folder, name, design) {
                warn!("{why}");
            }
        }
    }

    pub fn garage(&self) -> Garage {
        let read = |place: usize| self.folder.as_ref().map_or(Ok(None), |folder| read_kept(folder, &(place + 1).to_string()));
        std::array::from_fn(read)
    }

    pub fn keep_in_garage(&self, place: usize, design: &Design) -> Result<(), String> {
        self.folder.as_ref().map_or(Ok(()), |folder| keep(folder, &(place + 1).to_string(), design))
    }
}

fn kept_at(folder: &Path, name: &str) -> PathBuf {
    folder.join(name).with_extension("toml")
}

/// What was kept under this name, if anything was.
fn read_kept(folder: &Path, name: &str) -> Result<Option<Design>, String> {
    let path = kept_at(folder, name);
    match kept::read(&path) {
        Ok(text) => Design::read(&text).map(Some).map_err(|why| format!("{}: {why}", path.display())),
        Err(why) if why.kind() == ErrorKind::NotFound => Ok(None),
        Err(why) => Err(format!("{}: {why}", path.display())),
    }
}

fn keep(folder: &Path, name: &str, design: &Design) -> Result<(), String> {
    let path = kept_at(folder, name);
    kept::write(&path, &design.write()).map_err(|why| format!("could not save {}: {why}", path.display()))
}

/// What the bots besides the rival bring to a battle: no two next to each other are alike.
pub fn hired(role: Role) -> Design {
    let others = ["gunsmith", "kestrel", "juggernaut", "standard"];
    let name = others[(role.place + role.side + others.len() - 1) % others.len()];
    let (_, text) = BUILT_IN.iter().find(|(known, _)| *known == name).expect("one of those above");
    Design::read(text).expect("a test reads every one of them")
}

/// What the bots fly in a battle for two people.
pub fn hired_for_two() -> mech_net::Hired {
    [0, 1].map(|side| std::array::from_fn(|place| hired(Role { side, place }).loadout))
}

/// Those among them whose every piece was made for them, around one idea.
const SIGNATURE: &[&str] = &[
    "Ammonite",
    "Hermit",
    "Thumbsplitter",
    "Man-o'-War",
    "Fiddler",
    "Wrecklight",
    "Volans",
    "Penitent",
    "Verdict",
    "Vigil",
    "Cinder",
    "Marshal",
];

/// The designs that come with the game. A ready-made mech is one of them once it has a model of its own. Until then it
/// can only be asked for by name.
pub fn built_in() -> impl Iterator<Item = Design> {
    let all = BUILT_IN.iter().map(|(_, text)| Design::read(text).expect("a test reads every one of them"));
    all.filter(|design| !design.loadout.is_ready_made() || design.kit().is_modelled())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    pub name: String,
    pub loadout: Loadout,
    pub paint: Paint,
    /// What is written on it. The wins aren't kept here.
    pub marks: Marks,
    /// Whether it wears a mark for each win.
    pub victories: bool,
    /// What is bolted onto it, and its cloak.
    pub extras: Extras,
}

impl Default for Design {
    fn default() -> Self {
        Self {
            name: "Standard".into(),
            loadout: Loadout::default(),
            paint: Paint::default(),
            marks: Marks::default(),
            victories: true,
            extras: Extras::default(),
        }
    }
}

/// How a mech is painted: all of it, and then the parts that differ from the rest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paint {
    pub whole: Coat,
    /// In the order of [`PAINTED`].
    pub parts: [Coat; ZONES],
}

/// What is left out of a part's stays as the whole mech has it, and what is left out of that as that mech comes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Coat {
    pub armor: Option<LinearRgba>,
    pub accent: Option<LinearRgba>,
    pub bone: Option<LinearRgba>,
    /// The color of what glows on it.
    pub sensor: Option<LinearRgba>,
    pub pattern: Option<Pattern>,
    /// The pattern's own color. Without one each pattern has its usual one.
    pub second: Option<LinearRgba>,
    pub finish: Option<Finish>,
    /// 0 is fresh from the factory, and 1 has seen everything.
    pub wear: Option<f32>,
    pub weather: Option<Weather>,
    /// The color that the engines burn in. It only does something for the whole mech and the engines.
    pub flame: Option<LinearRgba>,
    /// The color of beams and plasma. The same for the whole mech and what is in its hands.
    pub shots: Option<LinearRgba>,
}

/// What can have paint of its own, by the part of the drawn mech that it goes on.
pub const PAINTED: [(Slot, Zone); ZONES] = [
    (Slot::Head, Zone::Head),
    (Slot::Torso, Zone::Torso),
    (Slot::Arms, Zone::Arms),
    (Slot::Legs, Zone::Legs),
    (Slot::Engines, Zone::Engines),
    (Slot::RightHand, Zone::RightHand),
    (Slot::Shoulders, Zone::Shoulders),
    (Slot::LeftHand, Zone::LeftHand),
];

impl Paint {
    /// These paints over the ones it would have had, for each [`Zone`].
    pub fn over(&self, base: &Livery) -> [Livery; ZONES] {
        let mut all = [*base; ZONES];
        for ((_, zone), part) in PAINTED.into_iter().zip(&self.parts) {
            all[zone as usize] = part.or(&self.whole).over(base);
        }
        all
    }

    /// What color its engines burn in, if not in the usual one.
    pub fn flame(&self) -> Option<Vec3> {
        self.glow(Slot::Engines, |coat| coat.flame)
    }

    /// What color the shots of a weapon have, if not that of its side.
    pub fn shots(&self, slot: Slot) -> Option<Vec3> {
        self.glow(slot, |coat| coat.shots)
    }

    /// As bright as it gets: how bright it burns is up to the fire.
    fn glow(&self, slot: Slot, of: impl Fn(&Coat) -> Option<LinearRgba>) -> Option<Vec3> {
        let color = of(self.at(Some(slot))).or(of(&self.whole))?.to_vec3();
        let brightest = color.max_element();
        Some(if brightest > 0.0 { color / brightest } else { Vec3::ONE })
    }

    /// Where the paint of a slot is, or of the whole mech.
    pub fn at(&self, part: Option<Slot>) -> &Coat {
        match part.and_then(place_of) {
            Some(place) => &self.parts[place],
            None => &self.whole,
        }
    }

    pub fn at_mut(&mut self, part: Option<Slot>) -> &mut Coat {
        match part.and_then(place_of) {
            Some(place) => &mut self.parts[place],
            None => &mut self.whole,
        }
    }

    fn set(&mut self, place: &str, value: &toml::Value) -> Result<(), String> {
        let toml::Value::Table(paints) = value else { return self.whole.set(place, value) };
        let part = PAINTED.iter().position(|(slot, _)| slot.id() == place);
        let slots = || PAINTED.map(|(slot, _)| slot.id()).join(", ");
        let part = part.ok_or_else(|| format!("a mech has no {place} to paint. It has: {}", slots()))?;
        paints.iter().try_for_each(|(place, value)| self.parts[part].set(place, value))
    }

    fn write(&self) -> toml::Table {
        let mut paint = self.whole.write();
        for ((slot, _), part) in PAINTED.into_iter().zip(&self.parts) {
            if *part != Coat::default() {
                paint.insert(slot.id().into(), part.write().into());
            }
        }
        paint
    }
}

fn place_of(slot: Slot) -> Option<usize> {
    PAINTED.iter().position(|(other, _)| *other == slot)
}

/// One of the kinds there are, by its name.
fn kind<T: Copy>(place: &str, value: &toml::Value, all: &[T], id: fn(T) -> &'static str) -> Result<Option<T>, String> {
    let found = value.as_str().and_then(|text| all.iter().copied().find(|kind| id(*kind) == text));
    let names = || all.iter().map(|kind| id(*kind)).collect::<Vec<_>>().join(", ");
    found.map(Some).ok_or_else(|| format!("{place} has to be one of these, in quotes: {}", names()))
}

fn color_of(place: &str, value: &toml::Value) -> Result<Srgba, String> {
    let read = value.as_str().and_then(|text| Srgba::hex(text).ok());
    read.ok_or_else(|| format!("{place} has to be a color such as \"#c25a1e\""))
}

impl Coat {
    const PLACES: &str = "armor, accent, bone, sensor, second, pattern, finish, wear, weather, flame, shots";

    /// What this leaves out, from another.
    pub fn or(&self, rest: &Self) -> Self {
        Self {
            armor: self.armor.or(rest.armor),
            accent: self.accent.or(rest.accent),
            bone: self.bone.or(rest.bone),
            sensor: self.sensor.or(rest.sensor),
            pattern: self.pattern.or(rest.pattern),
            // A part with a pattern of its own doesn't get the color that was picked for the other one.
            second: self.second.or(if self.pattern.is_some() { None } else { rest.second }),
            finish: self.finish.or(rest.finish),
            wear: self.wear.or(rest.wear),
            weather: self.weather.or(rest.weather),
            flame: self.flame.or(rest.flame),
            shots: self.shots.or(rest.shots),
        }
    }

    fn over(&self, base: &Livery) -> Livery {
        /// How much brighter than white paint a sensor shines.
        const SHINE: f32 = 6.5;
        let paint = |color: Option<LinearRgba>, base: Vec3| color.map_or(base, |color| color.to_vec3());
        let (armor, accent) = (paint(self.armor, base.armor), paint(self.accent, base.accent));
        let pattern = self.pattern.unwrap_or(base.pattern);
        Livery {
            armor,
            accent,
            bone: paint(self.bone, base.bone),
            sensor: self.sensor.map_or(base.sensor, |color| color.to_vec3() * SHINE),
            wear: self.wear.unwrap_or(base.wear),
            pattern,
            second: paint(self.second, pattern.usual(armor, accent)),
            finish: self.finish.unwrap_or(base.finish),
            weather: self.weather.unwrap_or(base.weather),
        }
    }

    fn set(&mut self, place: &str, value: &toml::Value) -> Result<(), String> {
        let color = match place {
            "armor" => &mut self.armor,
            "accent" => &mut self.accent,
            "bone" => &mut self.bone,
            "sensor" => &mut self.sensor,
            "second" => &mut self.second,
            "flame" => &mut self.flame,
            "shots" => &mut self.shots,
            "wear" => {
                let number = value.as_float().or(value.as_integer().map(|whole| whole as f64));
                let number = number.filter(|number| (0.0..=1.0).contains(number));
                self.wear = Some(number.ok_or("wear has to be a number from 0 to 1")? as f32);
                return Ok(());
            }
            "pattern" => {
                self.pattern = kind(place, value, Pattern::ALL, Pattern::id)?;
                return Ok(());
            }
            "finish" => {
                self.finish = kind(place, value, Finish::ALL, Finish::id)?;
                return Ok(());
            }
            "weather" => {
                self.weather = kind(place, value, Weather::ALL, Weather::id)?;
                return Ok(());
            }
            _ => return Err(format!("nothing called {place} can be painted. These can: {}", Self::PLACES)),
        };
        *color = Some(color_of(place, value)?.into());
        Ok(())
    }

    fn write(&self) -> toml::Table {
        let Self { armor, accent, bone, sensor, pattern, second, finish, wear, weather, flame, shots } = self;
        let mut paint = toml::Table::new();
        let colors = [
            ("armor", armor),
            ("accent", accent),
            ("bone", bone),
            ("sensor", sensor),
            ("second", second),
            ("flame", flame),
            ("shots", shots),
        ];
        for (place, color) in colors {
            if let Some(color) = color {
                paint.insert(place.into(), Srgba::from(*color).to_hex().into());
            }
        }
        let kinds =
            [("pattern", pattern.map(Pattern::id)), ("finish", finish.map(Finish::id)), ("weather", weather.map(Weather::id))];
        for (place, id) in kinds {
            if let Some(id) = id {
                paint.insert(place.into(), id.into());
            }
        }
        if let Some(wear) = wear {
            // Through text, or 0.6 would be saved as 0.6000000238418579.
            paint.insert("wear".into(), wear.to_string().parse::<f64>().expect("a number").into());
        }
        paint
    }
}

impl Design {
    pub fn is_signature(&self) -> bool {
        SIGNATURE.contains(&self.name.as_str())
    }

    /// The design that comes with the game under this name, or else the file at this path.
    pub fn find(name: &str) -> Result<Self, String> {
        if let Some((_, text)) = BUILT_IN.iter().find(|(known, _)| *known == name) {
            return Self::read(text);
        }
        let known = BUILT_IN.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");
        let text = std::fs::read_to_string(name).map_err(|why| format!("no design {name} ({why}). There are: {known}"))?;
        Self::read(&text).map_err(|why| format!("{name}: {why}"))
    }

    /// The one of those that come with the game that is made of this, if there is one, for whoever only says what they fly.
    /// `name` is what they call it.
    pub fn of_somebody(name: &str, loadout: Loadout) -> Self {
        let all = || BUILT_IN.iter().filter_map(|(_, text)| Self::read(text).ok()).filter(|design| design.loadout == loadout);
        let known = all().find(|design| design.name == name).or_else(|| all().next());
        known.unwrap_or_else(|| Self { name: name.into(), loadout, ..default() })
    }

    /// What its parts look like.
    pub fn kit(&self) -> Kit {
        let id = |slot| self.loadout.get(slot).id;
        Kit {
            head: id(Slot::Head),
            torso: id(Slot::Torso),
            arms: id(Slot::Arms),
            legs: id(Slot::Legs),
            engines: id(Slot::Engines),
            right_hand: id(Slot::RightHand),
            shoulders: id(Slot::Shoulders),
            left_hand: id(Slot::LeftHand),
        }
    }

    pub fn read(text: &str) -> Result<Self, String> {
        let table: toml::Table = text.parse().map_err(|why| format!("{why}"))?;
        let mut design = Self { name: "No name".into(), ..default() };
        for (key, value) in &table {
            match (key.as_str(), value) {
                ("name", toml::Value::String(name)) => design.name.clone_from(name),
                ("parts", toml::Value::Table(parts)) => {
                    for (slot, item) in parts {
                        design.fit(slot, item)?;
                    }
                }
                ("paint", toml::Value::Table(paints)) => {
                    for (place, value) in paints {
                        design.paint.set(place, value)?;
                    }
                }
                ("marks", toml::Value::Table(marks)) => {
                    for (mark, value) in marks {
                        design.mark(mark, value)?;
                    }
                }
                ("extras", toml::Value::Table(extras)) => {
                    for (place, value) in extras {
                        design.wear(place, value)?;
                    }
                }
                _ => return Err(format!("{key} is not something a design has, or not in the right form")),
            }
        }
        Ok(design)
    }

    fn fit(&mut self, slot: &str, item: &toml::Value) -> Result<(), String> {
        let slots = || Slot::ALL.map(Slot::id).join(", ");
        let place = Slot::ALL.into_iter().find(|place| place.id() == slot);
        let place = place.ok_or_else(|| format!("a mech has no {slot}. It has: {}", slots()))?;
        let choices = || place.choices().map(|item| item.id).collect::<Vec<_>>().join(", ");
        let item = item.as_str().ok_or_else(|| format!("{slot} has to be a name in quotes, one of: {}", choices()))?;
        self.loadout.set(place, item).map_err(|why| match why {
            Misfit::NoSuchItem => format!("there is no {item}. For {slot} there are: {}", choices()),
            Misfit::WrongSlot => format!("{item} doesn't go on {slot}. These do: {}", choices()),
        })
    }

    fn mark(&mut self, mark: &str, value: &toml::Value) -> Result<(), String> {
        let marks = &mut self.marks;
        match mark {
            "number" => {
                let number = value.as_integer().and_then(|number| u8::try_from(number).ok()).filter(|number| *number < 100);
                marks.number = Some(number.ok_or("number has to be one from 0 to 99")?);
            }
            "name" => marks.name = Some(Marks::stenciled(value.as_str().ok_or("the name has to be in quotes")?)),
            "emblem" => marks.emblem = kind(mark, value, Emblem::ALL, Emblem::id)?,
            "emblem_on" => marks.spot = kind(mark, value, Spot::ALL, Spot::id)?.unwrap_or_default(),
            "color" => marks.ink = Some(color_of(mark, value)?.to_u8_array_no_alpha()),
            "victories" => self.victories = value.as_bool().ok_or("victories has to be true or false")?,
            _ => {
                let known = "number, name, emblem, emblem_on, color, victories";
                return Err(format!("{mark} is not a mark. These are: {known}"));
            }
        }
        Ok(())
    }

    /// What of its marks isn't as every mech comes.
    fn write_marks(&self) -> toml::Table {
        let Marks { number, name, emblem, spot, ink, wins: _ } = &self.marks;
        let color = ink.map(|[r, g, b]| Srgba::rgb_u8(r, g, b).to_hex());
        let mut marks = toml::Table::new();
        let mut put = |mark: &str, value: Option<toml::Value>| value.and_then(|value| marks.insert(mark.into(), value));
        put("number", number.map(|number| i64::from(number).into()));
        put("name", name.clone().map(Into::into));
        put("emblem", emblem.map(|emblem| emblem.id().into()));
        put("emblem_on", (*spot != Spot::default()).then(|| spot.id().into()));
        put("color", color.map(Into::into));
        put("victories", (!self.victories).then(|| false.into()));
        marks
    }

    fn wear(&mut self, place: &str, value: &toml::Value) -> Result<(), String> {
        let extras = &mut self.extras;
        match place {
            "crest" => extras.crest = kind(place, value, Crest::ALL, Crest::id)?.unwrap_or_default(),
            "fins" => extras.fins = kind(place, value, Fins::ALL, Fins::id)?.unwrap_or_default(),
            "antennas" => extras.antennas = kind(place, value, Antennas::ALL, Antennas::id)?.unwrap_or_default(),
            "plates" => extras.plates = kind(place, value, Plates::ALL, Plates::id)?.unwrap_or_default(),
            "skirts" => extras.skirts = kind(place, value, Skirts::ALL, Skirts::id)?.unwrap_or_default(),
            "cables" => extras.cables = kind(place, value, Cables::ALL, Cables::id)?.unwrap_or_default(),
            "cloak" => extras.cloak = kind(place, value, Cloak::ALL, Cloak::id)?.unwrap_or_default(),
            "cloth" => extras.cloth = Some(color_of(place, value)?.to_u8_array_no_alpha()),
            _ => {
                let known = "crest, fins, antennas, plates, skirts, cables, cloak, cloth";
                return Err(format!("{place} is not among the extras. These are: {known}"));
            }
        }
        Ok(())
    }

    /// What it wears.
    fn write_extras(&self) -> toml::Table {
        let Extras { crest, fins, antennas, plates, skirts, cables, cloak, cloth } = self.extras;
        let worn = [
            ("crest", crest.id()),
            ("fins", fins.id()),
            ("antennas", antennas.id()),
            ("plates", plates.id()),
            ("skirts", skirts.id()),
            ("cables", cables.id()),
            ("cloak", cloak.id()),
        ];
        let none = Crest::default().id();
        let mut extras: toml::Table =
            worn.into_iter().filter(|(_, id)| *id != none).map(|(place, id)| (place.into(), id.into())).collect();
        if let Some([r, g, b]) = cloth {
            extras.insert("cloth".into(), Srgba::rgb_u8(r, g, b).to_hex().into());
        }
        extras
    }

    /// The text that [`Self::read`] turns back into this.
    pub fn write(&self) -> String {
        let mut parts = toml::Table::new();
        for slot in Slot::ALL {
            parts.insert(slot.id().into(), self.loadout.get(slot).id.into());
        }
        let mut design = toml::Table::new();
        design.insert("name".into(), self.name.clone().into());
        design.insert("parts".into(), parts.into());
        design.insert("paint".into(), self.paint.write().into());
        let marks = self.write_marks();
        if !marks.is_empty() {
            design.insert("marks".into(), marks.into());
        }
        let extras = self.write_extras();
        if !extras.is_empty() {
            design.insert("extras".into(), extras.into());
        }
        design.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_art::surfaces::RIVAL;

    #[test]
    fn every_design_that_comes_with_the_game_reads_and_is_its_own() {
        let designs: Vec<Design> = BUILT_IN.iter().map(|(name, _)| Design::find(name).unwrap()).collect();
        assert_eq!((designs[0].loadout, &designs[0].paint), (Loadout::default(), &Paint::default()));
        for (index, design) in designs.iter().enumerate() {
            let file = design.name.to_lowercase().replace('-', "_").replace('\'', "");
            assert_eq!(file, BUILT_IN[index].0);
            assert!(designs[..index].iter().all(|other| other.loadout != design.loadout));
        }
    }

    #[test]
    fn what_is_written_reads_back_the_same() {
        for (name, _) in BUILT_IN {
            let design = Design::find(name).unwrap();
            let back = Design::read(&design.write()).unwrap();
            assert_eq!(
                (&back.name, back.loadout, back.paint.whole.wear),
                (&design.name, design.loadout, design.paint.whole.wear)
            );
            // Colors go through 8 bits each way, so they are compared as written.
            assert_eq!(back.write(), design.write());
        }
    }

    #[test]
    fn only_what_is_painted_changes() {
        let design = Design::read("[paint]\naccent = \"#ffffff\"\nwear = 0").unwrap();
        let liveries = design.paint.over(&RIVAL);
        assert_eq!(liveries, [liveries[0]; ZONES]);
        let livery = liveries[0];
        assert_eq!((livery.accent, livery.wear), (Vec3::ONE, 0.0));
        assert_eq!((livery.armor, livery.bone, livery.sensor), (RIVAL.armor, RIVAL.bone, RIVAL.sensor));
        assert_eq!(design.loadout, Loadout::default());
    }

    #[test]
    fn a_part_is_painted_over_the_rest() {
        let text = "[paint]\narmor = \"#ffffff\"\npattern = \"bands\"\nsecond = \"#000000\"\nweather = \"rust\"
            [paint.arms]\nfinish = \"gloss\"\n[paint.left_hand]\npattern = \"hazard\"";
        let design = Design::read(text).unwrap();
        assert_eq!(Design::read(&design.write()).unwrap(), Design { name: design.name.clone(), ..design.clone() });
        let of = design.paint.over(&LIONFISH);
        let [torso, arms, hand] = [Zone::Torso, Zone::Arms, Zone::LeftHand].map(|zone| of[zone as usize]);
        assert_eq!((torso.finish, arms.finish), (Finish::Satin, Finish::Gloss));
        assert_eq!(Livery { finish: Finish::Satin, ..arms }, torso);
        assert_eq!((torso.pattern, torso.second), (Pattern::Bands, Vec3::ZERO));
        // Not in black, which was meant for the bands.
        assert_eq!((hand.pattern, hand.second), (Pattern::Hazard, Pattern::Hazard.usual(hand.armor, hand.accent)));
        assert!(of.iter().all(|livery| livery.weather == Weather::Rust && livery.armor == Vec3::ONE));
    }

    /// As the game saved it before there was more to paint than five things.
    #[test]
    fn a_design_from_before_still_reads() {
        let text = "name = \"Garage 1\"\n\n[paint]\naccent = \"#1F5FA8\"\narmor = \"#D8DDE2\"\nwear = 0.25\n
            [parts]\narms = \"journeyman\"\nengines = \"dragonfly\"\nhead = \"watchman\"\nleft_hand = \"millstone\"
            legs = \"heron\"\nright_hand = \"sunspear\"\nshoulders = \"hailstorm\"\ntorso = \"crucible\"";
        let design = Design::read(text).unwrap();
        let livery = design.paint.over(&LIONFISH)[0];
        assert_eq!((livery.wear, livery.bone, livery.pattern), (0.25, LIONFISH.bone, Pattern::Plain));
        assert_eq!(Design::read(&design.write()).unwrap(), design);
    }

    #[test]
    fn the_standard_mechs_are_painted_as_they_always_were() {
        for (role, livery) in [(Role { side: 0, place: 0 }, LIONFISH), (Role { side: 1, place: 0 }, RIVAL)] {
            assert_eq!(Designs::named(&[None, None]).of(role).1, [livery; ZONES]);
        }
    }

    #[test]
    fn a_weapon_has_the_color_that_was_picked_for_it_or_for_the_whole_mech() {
        let text = "[paint]\nshots = \"#00FF00\"\nflame = \"#000080\"\n[paint.left_hand]\nshots = \"#FF0000\"";
        let design = Design::read(text).unwrap();
        let paint = &design.paint;
        assert_eq!([Slot::RightHand, Slot::LeftHand].map(|slot| paint.shots(slot)), [Some(Vec3::Y), Some(Vec3::X)]);
        assert_eq!(paint.flame(), Some(Vec3::Z), "a dark color burns as bright as any");
        assert_eq!(Design::read(&design.write()).unwrap(), design);
        assert_eq!((Paint::default().flame(), Paint::default().shots(Slot::LeftHand)), (None, None));
    }

    #[test]
    fn its_marks_are_kept_and_only_what_was_picked() {
        let text = "[marks]\nnumber = 4\nname = \"Old Thunder\"\nemblem = \"owl\"\nemblem_on = \"both\"
            color = \"#FF8000\"\nvictories = false";
        let design = Design::read(text).unwrap();
        let marks = &design.marks;
        assert_eq!((marks.number, marks.name.as_deref(), marks.emblem), (Some(4), Some("OLD THUNDER"), Some(Emblem::Owl)));
        assert_eq!((marks.spot, marks.ink, design.victories), (Spot::Both, Some([255, 128, 0]), false));
        assert_eq!(Design::read(&design.write()).unwrap(), design);
        assert!(!Design::default().write().contains("marks"));
    }

    #[test]
    fn what_it_wears_is_kept_and_only_what_was_picked() {
        let text = "[extras]\ncrest = \"quills\"\nfins = \"heels\"\nantennas = \"mast\"\nplates = \"door\"
            skirts = \"tails\"\ncables = \"torn\"\ncloak = \"half\"\ncloth = \"#334455\"";
        let design = Design::read(text).unwrap();
        let extras = design.extras;
        assert_eq!((extras.crest, extras.fins, extras.antennas), (Crest::Quills, Fins::Heels, Antennas::Mast));
        assert_eq!((extras.plates, extras.skirts, extras.cables), (Plates::Door, Skirts::Tails, Cables::Torn));
        assert_eq!((extras.cloak, extras.cloth), (Cloak::Half, Some([0x33, 0x44, 0x55])));
        assert_eq!(Design::read(&design.write()).unwrap(), design);
        assert!(!Design::default().write().contains("extras"));
        assert_eq!(Design::read("[extras]\ncrest = \"none\"").unwrap().extras, Extras::default());
        // The parts it is made of are the same, and so it plays the same.
        assert_eq!(design.loadout, Loadout::default());
        let designs = Designs::named(&[Some(design), None]);
        let [own, hired] = [0, 1].map(|place| designs.extras(Role { side: 0, place }));
        assert_eq!((own, hired), (extras, Extras::default()));
    }

    #[test]
    fn only_the_player_wears_the_wins() {
        let mut designs = Designs::named(&[None, None]);
        let role = |side, place| Role { side, place };
        assert_eq!(designs.marks(role(0, 0)), Marks::default());
        designs.wins = 7;
        assert_eq!([role(0, 0), role(1, 0), role(0, 1)].map(|role| designs.marks(role).wins), [7, 0, 0]);
        designs.chosen[0].victories = false;
        assert_eq!(designs.marks(role(0, 0)).wins, 0);
    }

    #[test]
    fn a_mistake_is_explained() {
        for (text, says) in [
            ("[parts]\nwings = \"heron\"", "a mech has no wings"),
            ("[parts]\nhead = \"heron\"", "doesn't go on head. These do: watchman"),
            ("[parts]\nhead = \"hat\"", "there is no hat"),
            ("[parts]\nhead = 3", "in quotes"),
            ("[paint]\nhair = \"#ffffff\"", "nothing called hair"),
            ("[paint]\narmor = \"reddish\"", "a color such as"),
            ("[paint]\nwear = 7", "from 0 to 1"),
            ("[paint]\npattern = \"plaid\"", "one of these, in quotes: plain, splinter"),
            ("[paint.tail]\narmor = \"#ffffff\"", "no tail to paint"),
            ("[paint.head]\nhair = \"#ffffff\"", "nothing called hair"),
            ("[marks]\nnumber = 100", "from 0 to 99"),
            ("[marks]\nemblem = \"cat\"", "one of these, in quotes: lionfish"),
            ("[marks]\ntail = 3", "is not a mark"),
            ("[extras]\ncrest = \"hat\"", "one of these, in quotes: none, keel"),
            ("[extras]\nhat = 1", "is not among the extras"),
            ("speed = 9", "speed is not something"),
            ("[parts", "TOML"),
        ] {
            let why = Design::read(text).unwrap_err();
            assert!(why.contains(says), "{text:?} says {why:?}");
        }
        assert!(Design::find("no such file").unwrap_err().contains("There are: standard, "));
    }
}
