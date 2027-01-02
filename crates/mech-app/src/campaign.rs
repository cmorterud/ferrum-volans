//! The campaign: which mission comes after which, what the player has done of it, and what winning one earns. Kept in
//! `garage/`, so a scripted run neither has any of it nor adds to it.
//!
//! What a mission is stays in its own file. Here is only where it stands among the others.

use crate::Options;
use crate::design::{Design, GARAGE};
use crate::kept;
use crate::mission;
use crate::sim::{Fight, Happened, PLAYER, Sim, step};
use bevy::prelude::*;
use mech_sim::{Ace, EventKind, Level, MissionKind, Outcome, Place, TICKS_PER_SECOND};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const FILE: &str = "campaign.toml";

/// The missions in the order they are flown in, act by act. A new one goes where it belongs, and nothing else has to know:
/// the dead fleet's cannon before Perigee, and the last stand and the last duel after it.
pub const ACTS: [&[MissionKind]; 3] = [
    &[MissionKind::Freefall, MissionKind::Landfall, MissionKind::Aftershock],
    &[MissionKind::Liftoff, MissionKind::Blowout, MissionKind::Flashover, MissionKind::Breakaway],
    &[MissionKind::Umbra, MissionKind::Perigee, MissionKind::Rearguard, MissionKind::LastLight],
];

/// Missions that stand beside the story. Nothing waits for them, and it is over without them.
pub const BONUS: [MissionKind; 2] = [MissionKind::Whiteout, MissionKind::Slackwater];

/// What each act is about, in the order of [`ACTS`].
const TITLES: [&str; ACTS.len()] = ["Act 1: the ground", "Act 2: the way up", "Act 3: the last weapon"];

/// A fight that nobody has to win: one of the eight, or of those whom nobody ever told that the war is over ([`UNTOLD`]), in
/// the last and strongest of their mechs, somewhere by themselves.
pub struct Hunt {
    pub ace: Ace,
    pub place: Place,
    /// The mission that has to be won first, by its [`MissionKind::name`].
    after: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// Seconds that a good fight takes: a guess.
    par: u32,
}

/// In the order in which they open.
pub const HUNTS: [Hunt; 7] = [
    Hunt {
        ace: Ace::Hush,
        place: Place::Glacier,
        after: "landfall",
        name: "Hush",
        about: "One name on the list has never been seen. Somebody hangs out a lamp on the glacier at night, and whoever walks up to it doesn't come back. The lamp is never where Hush is, but a line runs from one to the other.",
        par: 120,
    },
    Hunt {
        ace: Ace::Patience,
        place: Place::FrozenSea,
        after: "aftershock",
        name: "Old Patience",
        about: "Stood down, and out on the ice to wait for you, in no hurry at all. The coil on that back winds up one colossal beam. Once it glows all the way round, be somewhere else.",
        par: 120,
    },
    Hunt {
        ace: Ace::Merrin,
        place: Place::Refinery,
        after: "liftoff",
        name: "Merrin Gale",
        about: "Merrin came down once and didn't like it. This time you go up, over the storms, against a mech that has never set foot on anything. Get out from under it.",
        par: 120,
    },
    Hunt {
        ace: Ace::Penitent,
        place: Place::Forge,
        after: "blowout",
        name: "Penitent",
        about: "Penitent asks for one more fight, where they make iron and nobody has to watch. Folded hands until half of the armor is gone, and then the sword.",
        par: 120,
    },
    Hunt {
        ace: Ace::Verdict,
        place: Place::Shipfall,
        after: "flashover",
        name: "Verdict",
        about: "Not on the list, because nobody came back to report it. Somebody in the wreck still fires one shot at whatever moves, and has never been told to stop. The rifle goes through walls. It doesn't see through steam.",
        par: 120,
    },
    Hunt {
        ace: Ace::Vigil,
        place: Place::Headlong,
        after: "breakaway",
        name: "Vigil",
        about: "The guard on the back of a ship that nobody called home, still waiting to be relieved. Nothing gets through the shield until it opens to fire, and Vigil turns slowly. The cargo tracks run right past.",
        par: 150,
    },
    Hunt {
        ace: Ace::Cinder,
        place: Place::Tether,
        after: "perigee",
        name: "Cinder",
        about: "Sent out on the last night of the war, and not meant to come back. Nobody said what to do after that. It gets hotter and faster with every plate it loses, but after three blows it has to stand and cool.",
        par: 120,
    },
];

impl Hunt {
    /// Whether this is what has to be won first.
    pub fn opens_with(&self, fight: Fight) -> bool {
        fight.name() == self.after
    }
}

/// The hunt for this one, if there is one.
pub fn hunt(ace: Ace) -> Option<&'static Hunt> {
    HUNTS.iter().find(|hunt| hunt.ace == ace)
}

/// The eight who don't stand down, in the order they are crossed out in, and what has to be won for that, by [`Fight::name`].
/// Whoever isn't among them has no part in the campaign.
pub const LIST: [(Ace, &str); 8] = [
    (Ace::Patience, "aftershock"),
    (Ace::Merrin, "liftoff"),
    (Ace::Penitent, "blowout"),
    (Ace::Anneke, "breakaway"),
    (Ace::Odile, "umbra"),
    (Ace::Marrow, "rearguard"),
    (Ace::Volans, "last-light"),
    (Ace::Hush, "hunt-hush"),
];

/// Those who aren't on that list because nobody ever told them that the war is over, and what has to be won for that to be
/// done. They stand under the eight once they are known.
pub const UNTOLD: [(Ace, &str); 4] =
    [(Ace::Verdict, "hunt-verdict"), (Ace::Vigil, "hunt-vigil"), (Ace::Cinder, "hunt-cinder"), (Ace::Marshal, "rearguard")];

/// Whose names the first win of this crosses out.
pub fn crossed_out_by(fight: Fight) -> impl Iterator<Item = Ace> {
    LIST.into_iter().chain(UNTOLD).filter(move |(_, by)| *by == fight.name()).map(|(ace, _)| ace)
}

/// Whether mechs have to be won. If not, all of them are there from the start.
const LOCKED: bool = true;

/// A mech for the campaign, and what opens it.
pub struct Prize {
    /// The name of its design.
    mech: &'static str,
    /// The mission that opens it with its first win, by its [`MissionKind::name`]. Nothing if it is there from the start.
    by: &'static str,
    pub about: &'static str,
    /// What the left and the right button do, and how fast it is.
    pub does: [&'static str; 3],
}

/// In the order they are listed in. Each comes right before a mission that it is good for. Free play has all of them.
pub const PRIZES: [Prize; 7] = [
    Prize {
        mech: "seawall",
        by: "",
        about: "Heavy, patient, and hard to get past. Behind its shield there is time to charge.",
        does: ["Beam cannon, holds a short charge", "Shield", "Average"],
    },
    Prize {
        mech: "skipjack",
        by: "freefall",
        about: "The fastest of them. It fires as fast as you can click, and is gone before the answer comes.",
        does: ["Quick gun, one shot a click", "Small shield", "Fast"],
    },
    Prize {
        mech: "cloudburst",
        by: "landfall",
        about: "Two gatling arms and a barrage from both shoulders. Nobody has to aim well with that much.",
        does: ["Both gatling guns", "A barrage of missiles", "Average"],
    },
    Prize {
        mech: "crosscurrent",
        by: "aftershock",
        about: "A beam cannon in each hand. Fire both at once and they join into one blast, and then both are empty for a while.",
        does: ["Right beam cannon", "Left beam cannon", "Average"],
    },
    Prize {
        mech: "marlin",
        by: "liftoff",
        about: "One long beam cannon in both hands, for whoever takes the time to aim.",
        does: ["Long beam cannon", "Holds steady for a sharper shot", "Average"],
    },
    Prize {
        mech: "carapace",
        by: "blowout",
        about: "Plates leave its back and stand before it, and nothing gets through until they have had enough. It shoots from behind them.",
        does: ["Short, wide beam gun", "Shield of plates that stops everything", "Slow"],
    },
    Prize {
        mech: "groundswell",
        by: "breakaway",
        about: "It carries a cannon longer than itself. The charge is long, and the blast is wider than a mech.",
        does: ["Great cannon, long charge", "Braces, to charge faster", "Slow"],
    },
];

impl Prize {
    /// The mission that has to be won for it. None if it is there from the start, or if there is no such mission.
    fn wants(&self) -> Option<Fight> {
        let kind = MissionKind::named(self.by).filter(|kind| LOCKED && order().any(|other| other == *kind));
        kind.map(Fight::Mission)
    }
}

/// A mech for the campaign as it is built.
pub struct Mech {
    pub prize: &'static Prize,
    pub design: Design,
}

/// Those that have their own model.
pub fn mechs() -> &'static [Mech] {
    static MECHS: LazyLock<Vec<Mech>> = LazyLock::new(|| {
        let built = PRIZES.iter().map(|prize| {
            let design = Design::find(prize.mech).expect("a test looks for every one of them");
            Mech { prize, design }
        });
        built.filter(|mech| mech.design.kit().is_modelled()).collect()
    });
    &MECHS
}

/// Under which name a file has one of [`mechs`]. The one after the last is what the player built.
pub fn name_of(at: usize) -> &'static str {
    mechs().get(at).map_or(OWN, |mech| mech.prize.mech)
}

/// Where the one with this name stands. What isn't there is the player's own.
pub fn mech_named(name: &str) -> usize {
    mechs().iter().position(|mech| mech.prize.mech == name).unwrap_or(mechs().len())
}

/// The mech that the first win of this opens.
pub fn opened_by(fight: Fight) -> Option<&'static Mech> {
    mechs().iter().find(|mech| mech.prize.wants() == Some(fight))
}

/// All of the missions of the story, one after the other.
pub fn order() -> impl Iterator<Item = MissionKind> {
    ACTS.into_iter().flatten().copied()
}

/// How many stops there are on the campaign's page.
pub const STOPS: usize = MissionKind::ALL.len() + HUNTS.len();

/// Everything on the campaign's page: the missions in their order, those beside them, and then the hunts.
pub fn route() -> impl Iterator<Item = Fight> {
    order().chain(BONUS).map(Fight::Mission).chain(HUNTS.iter().map(|hunt| Fight::Hunt(hunt.ace)))
}

/// Where it stands there, if it does.
pub fn number(fight: Fight) -> Option<usize> {
    route().position(|other| other == fight)
}

/// Which one stands there.
pub fn numbered(number: usize) -> Fight {
    route().nth(number).expect("no more than there are")
}

/// What stands over one of them: which act it is in.
pub fn heading(fight: Fight) -> &'static str {
    if matches!(fight, Fight::Mission(kind) if BONUS.contains(&kind)) {
        return "Bonus";
    }
    let within = |act: &&[MissionKind]| matches!(fight, Fight::Mission(kind) if act.contains(&kind));
    ACTS.iter().position(within).map_or("Hunts", |act| TITLES[act])
}

/// Seconds that a good flight takes.
pub fn par(fight: Fight) -> u32 {
    match fight {
        Fight::Mission(kind) => mission::par(kind),
        Fight::Hunt(ace) => hunt(ace).map_or(0, |hunt| hunt.par),
        _ => 0,
    }
}

/// What there is to come back for in a mission that is won already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Won,
    /// Within [`par`].
    Fast,
    /// Without going on from the last goal.
    Unbeaten,
}

impl Mark {
    pub const ALL: [Self; 3] = [Self::Won, Self::Fast, Self::Unbeaten];
}

/// The best that was done in a mission or a hunt. The marks don't have to be from the same time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Best {
    /// The highest level it was won on.
    pub level: Level,
    /// The fewest seconds that took.
    pub seconds: u32,
    pub unbeaten: bool,
}

impl Best {
    pub fn has(&self, mark: Mark, fight: Fight) -> bool {
        match mark {
            Mark::Won => true,
            Mark::Fast => self.seconds <= par(fight),
            Mark::Unbeaten => self.unbeaten,
        }
    }

    fn and(self, other: Self) -> Self {
        let level = if other.level as u8 > self.level as u8 { other.level } else { self.level };
        Self { level, seconds: self.seconds.min(other.seconds), unbeaten: self.unbeaten || other.unbeaten }
    }
}

/// A mission or a hunt was won, once for each time that happens. Whatever comes of that goes by this and not by the fight.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct MissionWon {
    pub fight: Fight,
    /// How it went this time.
    pub now: Best,
    /// Whether it was never won before.
    pub first: bool,
    /// The marks that it didn't have before.
    pub earned: Vec<Mark>,
}

/// Under which name the file has the mech that is flown, and what stands there for the player's own.
const MECH: &str = "mech";
const OWN: &str = "own";

#[derive(Resource, Default)]
pub struct Campaign {
    /// By [`Fight::name`]. Whatever else stands in the file stays there.
    kept: toml::Table,
    /// Where it is kept, if it is.
    file: Option<PathBuf>,
    /// What was just won, for as long as the fight that it was won in is still there.
    won: Option<MissionWon>,
}

impl Campaign {
    fn kept_in(folder: &Path) -> Self {
        let file = folder.join(FILE);
        let read = match kept::read(&file) {
            Ok(text) => text.parse::<toml::Table>().map_err(|why| why.to_string()),
            Err(why) if why.kind() == ErrorKind::NotFound => Ok(default()),
            Err(why) => Err(why.to_string()),
        };
        match read {
            Ok(kept) => Self { kept, file: Some(file), won: None },
            Err(why) => {
                // Whatever is in there is worth more than what comes now.
                warn!("{}: {why}. The campaign is not kept until it is mended or gone", file.display());
                Self::default()
            }
        }
    }

    /// One in which only this was ever won.
    #[cfg(test)]
    pub fn with(kind: MissionKind) -> Self {
        let mut campaign = Self::default();
        campaign.win(Fight::Mission(kind), Best { level: Level::Normal, seconds: 100, unbeaten: true });
        campaign
    }

    #[cfg(test)]
    pub fn all_won() -> Self {
        Self::up_to(Fight::Hunt(HUNTS[0].ace))
    }

    /// As if this had just been won.
    #[cfg(test)]
    pub fn tell(&mut self, fight: Fight) {
        let now = Best { level: Level::Normal, seconds: 100, unbeaten: true };
        self.won = Some(MissionWon { fight, now, first: true, earned: Mark::ALL.to_vec() });
    }

    /// One in which everything before this was won, to show what that looks like.
    fn up_to(next: Fight) -> Self {
        let mut campaign = Self::default();
        for (at, fight) in route().take_while(|fight| *fight != next).enumerate() {
            let seconds = par(fight) + 40 - 30 * (at as u32 % 3);
            campaign.win(fight, Best { level: Level::ALL[at % 3], seconds, unbeaten: at % 2 == 0 });
        }
        campaign
    }

    /// The best that was done in it, if it was ever won.
    pub fn best(&self, fight: Fight) -> Option<Best> {
        let table = self.kept.get(fight.name())?.as_table()?;
        Some(Best {
            level: table.get("level").and_then(|level| level.as_str()).and_then(Level::named).unwrap_or(Level::Easy),
            seconds: table.get("seconds").and_then(|time| time.as_integer()).and_then(|time| time.try_into().ok())?,
            unbeaten: table.get("unbeaten").and_then(|so| so.as_bool()).unwrap_or(false),
        })
    }

    /// The first mission that was never won. Once all of them were, the first that wasn't won on hard, and then none.
    pub fn next(&self) -> Option<Fight> {
        let first = |wanted: Level| {
            let short = |fight: &Fight| self.best(*fight).is_none_or(|best| (best.level as u8) < wanted as u8);
            order().map(Fight::Mission).find(short)
        };
        first(Level::Easy).or_else(|| first(Level::Hard))
    }

    /// Whether the last mission was reached and every one was won. From then on the player flies on, on hard.
    pub fn is_over(&self) -> bool {
        order().all(|kind| self.best(Fight::Mission(kind)).is_some())
    }

    /// What has to be won before this one opens, if anything does. Missions are always open.
    pub fn waits_for(&self, fight: Fight) -> Option<Fight> {
        let Fight::Hunt(ace) = fight else { return None };
        let first = Fight::Mission(MissionKind::named(hunt(ace)?.after)?);
        self.best(first).is_none().then_some(first)
    }

    /// What has to be won before this mech opens, if anything does.
    fn wants(&self, prize: &Prize) -> Option<Fight> {
        prize.wants().filter(|first| self.best(*first).is_none())
    }

    /// The same for one of [`mechs`] by where it stands there.
    pub fn mech_waits_for(&self, at: usize) -> Option<Fight> {
        self.wants(mechs().get(at)?.prize)
    }

    /// Whether the player may fly this one of [`mechs`]. The one after the last is what they built themselves, which is
    /// always there.
    pub fn may_fly(&self, at: usize) -> bool {
        self.mech_waits_for(at).is_none()
    }

    /// Which of them the player flies.
    pub fn flies(&self) -> usize {
        let named = self.kept.get(MECH).and_then(toml::Value::as_str);
        named.map(mech_named).filter(|at| self.may_fly(*at)).unwrap_or(0)
    }

    pub fn fly(&mut self, at: usize) {
        self.kept.insert(MECH.into(), name_of(at).into());
        self.save();
    }

    /// Whether this name is crossed out.
    pub fn is_crossed_out(&self, ace: Ace) -> bool {
        LIST.iter().chain(&UNTOLD).any(|(other, by)| *other == ace && self.kept.get(*by).is_some_and(toml::Value::is_table))
    }

    /// Those of [`UNTOLD`] whom the player knows of: whoever can be hunted by now, or was beaten.
    pub fn untold(&self) -> impl Iterator<Item = Ace> {
        let can_be = |ace: &Ace| hunt(*ace).is_some() && self.waits_for(Fight::Hunt(*ace)).is_none();
        UNTOLD.into_iter().map(|(ace, _)| ace).filter(move |ace| can_be(ace) || self.is_crossed_out(*ace))
    }

    /// What was won in the fight that is still there.
    pub fn just_won(&self) -> Option<&MissionWon> {
        self.won.as_ref()
    }

    /// Adds this to what was done before, and says what is new.
    fn win(&mut self, fight: Fight, now: Best) -> MissionWon {
        let before = self.best(fight);
        let best = before.map_or(now, |before| before.and(now));
        let had = |mark: &Mark| before.is_some_and(|before| before.has(*mark, fight));
        let earned = Mark::ALL.into_iter().filter(|mark| best.has(*mark, fight) && !had(mark)).collect();
        let entry = self.kept.entry(fight.name()).or_insert_with(|| toml::Table::new().into());
        if !entry.is_table() {
            *entry = toml::Table::new().into();
        }
        if let Some(table) = entry.as_table_mut() {
            table.insert("level".into(), best.level.name().into());
            table.insert("seconds".into(), best.seconds.into());
            table.insert("unbeaten".into(), best.unbeaten.into());
        }
        self.save();
        MissionWon { fight, now, first: before.is_none(), earned }
    }

    fn save(&self) {
        let Some(file) = &self.file else { return };
        if let Err(why) = kept::write_whole(file, &self.kept.to_string()) {
            warn!("could not save {}: {why}", file.display());
        }
    }
}

/// Seconds from the end of a hunt to the page about it: about as long as they can be seen getting away.
const GETS_AWAY: u32 = 4;

/// How a hunt is going.
#[derive(Default)]
struct Trail {
    /// How often the player went down.
    downs: u32,
    /// The tick in which it was won.
    won: Option<u32>,
}

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    let campaign = match (options.as_new(), options.tour.is_some()) {
        (false, _) => Campaign::kept_in(GARAGE.as_ref()),
        // Whoever learns to fly has won nothing yet.
        (true, true) if options.flight.is_some_and(|(_, fight)| fight == Fight::Lesson) => Campaign::default(),
        (true, true) => Campaign::up_to(options.won.map_or(numbered(3), |(_, fight)| fight)),
        (true, false) => Campaign::default(),
    };
    app.insert_resource(campaign).add_message::<MissionWon>().add_systems(FixedUpdate, (count, follow).chain().after(step));
}

/// Notices the tick in which a mission is won.
pub fn count(sim: Res<Sim>, mut campaign: ResMut<Campaign>, mut won: MessageWriter<MissionWon>, mut was: Local<bool>) {
    if sim.is_replay() {
        return;
    }
    let mission = sim.world.mission.as_ref().filter(|mission| mission.outcome == Some(Outcome::Won));
    if let (Some(mission), false) = (mission, *was) {
        let (again, lost) = sim.went_on();
        let seconds = (mission.ended + lost).div_ceil(TICKS_PER_SECOND as u32);
        let told = campaign.win(sim.fight(), Best { level: mission.level, seconds, unbeaten: again == 0 });
        campaign.won = Some(told.clone());
        won.write(told);
    }
    if mission.is_none() && campaign.won.is_some() && !matches!(sim.fight(), Fight::Hunt(_)) {
        campaign.won = None;
    }
    *was = mission.is_some();
}

/// Notices when a hunt is won, and says so once whoever was hunted is out of sight.
fn follow(
    sim: Res<Sim>,
    mut happened: MessageReader<Happened>,
    mut campaign: ResMut<Campaign>,
    mut won: MessageWriter<MissionWon>,
    mut trail: Local<Trail>,
) {
    if sim.is_replay() {
        happened.clear();
        return;
    }
    let events = happened.read().map(|Happened(event)| *event);
    let Fight::Hunt(_) = sim.fight() else {
        events.for_each(drop);
        *trail = Trail::default();
        return;
    };
    let now = sim.world.tick;
    if now <= 1 {
        // From the beginning, or once more.
        *trail = Trail::default();
        if campaign.won.is_some() {
            campaign.won = None;
        }
    }
    for event in events {
        match event.kind {
            EventKind::Withdrew { .. } if trail.won.is_none() => trail.won = Some(now),
            EventKind::Destroyed { .. } if event.mech == PLAYER && trail.won.is_none() => trail.downs += 1,
            _ => {}
        }
    }
    let Some(at) = trail.won.filter(|at| campaign.won.is_none() && now >= at + GETS_AWAY * TICKS_PER_SECOND as u32) else {
        return;
    };
    let seconds = at.div_ceil(TICKS_PER_SECOND as u32);
    let told = campaign.win(sim.fight(), Best { level: sim.level(), seconds, unbeaten: trail.downs == 0 });
    campaign.won = Some(told.clone());
    won.write(told);
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIND: MissionKind = ACTS[0][0];
    const FIGHT: Fight = Fight::Mission(KIND);

    fn best(level: Level, seconds: u32, unbeaten: bool) -> Best {
        Best { level, seconds, unbeaten }
    }

    #[test]
    fn every_mission_has_one_place_in_the_campaign() {
        assert_eq!(order().chain(BONUS).count(), MissionKind::ALL.len());
        assert!(MissionKind::ALL.into_iter().all(|kind| order().chain(BONUS).any(|other| other == kind)));
    }

    #[test]
    fn the_best_of_every_win_is_kept_and_only_what_is_new_is_earned() {
        let folder = std::env::temp_dir().join(format!("ferrum-volans-{}-campaign", std::process::id()));
        let mut campaign = Campaign::kept_in(&folder);
        assert_eq!((campaign.best(FIGHT), campaign.next()), (None, order().map(Fight::Mission).next()));

        let slow = par(FIGHT) + 20;
        let won = campaign.win(FIGHT, best(Level::Normal, slow, false));
        assert!(won.first && won.earned == [Mark::Won]);
        assert_eq!(campaign.next(), order().map(Fight::Mission).nth(1));
        // Better at one thing, and worse at another.
        let won = campaign.win(FIGHT, best(Level::Easy, slow - 20, true));
        assert!(!won.first && won.earned == [Mark::Fast, Mark::Unbeaten]);
        assert_eq!(won.now.level, Level::Easy);
        assert!(campaign.win(FIGHT, best(Level::Hard, slow, false)).earned.is_empty());

        let mut read = Campaign::kept_in(&folder);
        assert_eq!(read.best(FIGHT), Some(best(Level::Hard, slow - 20, true)));
        // What somebody else keeps in there isn't lost with the next win.
        read.kept.insert("story".into(), "told".into());
        for kind in order() {
            assert!(!read.is_over());
            read.win(Fight::Mission(kind), best(Level::Easy, 900, false));
        }
        let read = Campaign::kept_in(&folder);
        assert_eq!((read.is_over(), read.kept["story"].as_str()), (true, Some("told")));
        // From then on it is about winning them on hard, and this one was.
        assert_ne!(read.next(), Some(FIGHT));
        assert!(read.next().is_some());

        // What can't be read is left alone.
        std::fs::write(folder.join(FILE), "landfall = ").unwrap();
        Campaign::kept_in(&folder).win(FIGHT, best(Level::Easy, 900, false));
        assert_eq!(std::fs::read_to_string(folder.join(FILE)).unwrap(), "landfall = ");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn mechs_open_one_by_one_and_what_was_won_before_counts() {
        let folder = std::env::temp_dir().join(format!("ferrum-volans-{}-prizes", std::process::id()));
        let mut campaign = Campaign::kept_in(&folder);
        assert_eq!((mechs()[0].prize.mech, campaign.flies()), ("seawall", 0));
        for prize in &PRIZES {
            assert!(Design::find(prize.mech).unwrap().loadout.is_ready_made(), "{}", prize.mech);
            assert!(prize.by.is_empty() || MissionKind::named(prize.by).is_some(), "{} opens with nothing", prize.mech);
            assert_eq!(campaign.wants(prize).is_none(), prize.wants().is_none());
        }
        // One after the other, and never two at once.
        let mut open = PRIZES.iter().filter(|prize| campaign.wants(prize).is_none()).count();
        for kind in order() {
            assert!(campaign.may_fly(mechs().len()), "their own is always there");
            campaign.win(Fight::Mission(kind), best(Level::Easy, 900, false));
            let now = PRIZES.iter().filter(|prize| campaign.wants(prize).is_none()).count();
            assert!(now <= open + 1);
            open = now;
        }
        assert_eq!(open, PRIZES.len());
        // Nothing is kept of what is open but the wins, so older ones count as well.
        campaign.fly(mechs().len());
        let read = Campaign::kept_in(&folder);
        assert!((0..=mechs().len()).all(|at| read.may_fly(at)));
        assert_eq!(read.flies(), mechs().len());
        // One that isn't known any more, or never was, is no trouble.
        let mut fresh = Campaign::default();
        fresh.kept.insert(MECH.into(), 3.into());
        assert_eq!(fresh.flies(), 0);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_hunt_opens_with_its_mission_and_crosses_out_a_name() {
        let mut campaign = Campaign::default();
        for hunt in &HUNTS {
            let fight = Fight::Hunt(hunt.ace);
            assert_eq!(super::hunt(hunt.ace).map(|hunt| hunt.name), Some(crate::aces::billing(hunt.ace).name));
            assert!(fight.fits(hunt.place) && Fight::at(fight.name()) == Some((hunt.place, fight)));
            let first = campaign.waits_for(fight).expect("closed at first");
            assert!(campaign.waits_for(first).is_none(), "a mission never is");
            campaign.win(first, best(Level::Easy, 100, false));
            assert_eq!(campaign.waits_for(fight), None);
        }
        assert!(campaign.is_crossed_out(Ace::Patience) && !campaign.is_crossed_out(Ace::Hush));
        campaign.win(Fight::Hunt(Ace::Hush), best(Level::Easy, 100, false));
        assert!(campaign.is_crossed_out(Ace::Hush));
        // Those whom nobody told are only known once they can be hunted, or were beaten.
        assert_eq!(campaign.untold().collect::<Vec<_>>(), [Ace::Verdict, Ace::Vigil, Ace::Cinder]);
        assert_eq!(Campaign::default().untold().count(), 0);
        let rearguard = Fight::Mission(MissionKind::Rearguard);
        assert_eq!(crossed_out_by(rearguard).collect::<Vec<_>>(), [Ace::Marrow, Ace::Marshal]);
        campaign.win(rearguard, best(Level::Easy, 100, false));
        assert!(campaign.is_crossed_out(Ace::Marshal) && campaign.untold().count() == UNTOLD.len());
        assert!(UNTOLD.iter().all(|(ace, by)| Fight::at(by).is_some() && LIST.iter().all(|(other, _)| other != ace)));
        assert!(Ace::ALL[..LIST.len()].iter().all(|ace| LIST.iter().any(|(other, _)| other == ace)));
        assert_eq!(route().count(), STOPS);
        assert!((0..STOPS).all(|at| number(numbered(at)) == Some(at)));
        assert_eq!((heading(FIGHT), heading(Fight::Hunt(Ace::Hush))), (TITLES[0], "Hunts"));
    }

    #[test]
    fn a_hunt_is_won_once_they_got_away_and_only_a_restart_takes_that_back() {
        let ace = Ace::Penitent;
        let mut app = App::new();
        let sim = Sim::new(hunt(ace).unwrap().place, Fight::Hunt(ace), default(), &[default(); 2]);
        app.insert_resource(sim.at(Level::Normal).against(Some(ace), 7))
            .init_resource::<Campaign>()
            .add_message::<MissionWon>()
            .add_message::<Happened>()
            .add_systems(Update, follow);
        let forms = crate::aces::mechs(ace);
        let last = forms.last().unwrap().loadout;
        assert_eq!(app.world().resource::<Sim>().world.mechs[1].loadout, last, "always the last of theirs");
        let at = |app: &mut App, tick: u32, event: Option<(usize, EventKind)>| {
            app.world_mut().resource_mut::<Sim>().world.tick = tick;
            if let Some((mech, kind)) = event {
                app.world_mut().write_message(Happened(mech_sim::Event { mech, kind }));
            }
            app.update();
            app.world().resource::<Campaign>().just_won().cloned()
        };
        assert_eq!(at(&mut app, 1, None), None);
        assert_eq!(at(&mut app, 300, Some((PLAYER, EventKind::Destroyed { by: 1 }))), None);
        assert_eq!(at(&mut app, 1_200, Some((1, EventKind::Withdrew { by: PLAYER }))), None, "they can still be seen");
        assert_eq!(at(&mut app, 1_300, None), None);
        let won = at(&mut app, 1_500, None).unwrap();
        assert_eq!((won.fight, won.now, won.first), (Fight::Hunt(ace), best(Level::Normal, 20, false), true));
        assert_eq!(at(&mut app, 1_501, None), Some(won), "told, and not won once more");
        app.world_mut().resource_mut::<Sim>().restart();
        assert_eq!(app.world().resource::<Sim>().world.mechs[1].loadout, last);
        assert_eq!(at(&mut app, 1, None), None);
    }

    #[test]
    fn a_win_is_told_once_and_going_on_from_a_goal_costs_the_mark_and_the_time() {
        let mut app = App::new();
        let sim = Sim::new(KIND.place(), Fight::Mission(KIND), default(), &[default(); 2]).at(Level::Normal);
        app.insert_resource(sim).init_resource::<Campaign>().add_message::<MissionWon>().add_systems(Update, count);
        let told = |app: &mut App| {
            app.update();
            app.world_mut().resource_mut::<Messages<MissionWon>>().drain().collect::<Vec<_>>()
        };
        assert!(told(&mut app).is_empty());
        let win = |app: &mut App, ended: u32| {
            let mission = &mut app.world_mut().resource_mut::<Sim>().world.mission;
            let mission = mission.as_mut().unwrap();
            (mission.outcome, mission.ended) = (Some(Outcome::Won), ended);
        };
        win(&mut app, 600);
        let won = told(&mut app);
        assert_eq!((won.len(), won[0].now), (1, best(Level::Normal, 10, true)));
        assert!(told(&mut app).is_empty(), "only once");
        assert_eq!(app.world().resource::<Campaign>().just_won(), Some(&won[0]));

        // Once more, lost after 20 s and gone on with from 5 s.
        let mut sim = app.world_mut().resource_mut::<Sim>();
        sim.restart();
        sim.world.tick = 300;
        sim.keep();
        sim.world.tick = 1_200;
        sim.world.mission.as_mut().unwrap().outcome = Some(Outcome::Lost);
        assert!(sim.can_go_on());
        sim.go_on();
        assert!(told(&mut app).is_empty());
        win(&mut app, 600);
        assert_eq!(told(&mut app)[0].now, best(Level::Normal, 25, false));
        app.world_mut().resource_mut::<Sim>().restart();
        assert_eq!(app.world().resource::<Sim>().went_on(), (0, 0));
        assert!(told(&mut app).is_empty() && app.world().resource::<Campaign>().just_won().is_none());
    }
}
