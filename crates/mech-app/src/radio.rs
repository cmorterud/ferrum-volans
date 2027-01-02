//! What is said over the radio in a mission: a line or two at a time, under the middle of the picture, with who says it.
//! The words are all in `radio/script.rs`. When they are said is up to each mission, which lists its [`Call`]s in its `Show`.
//!
//! Whoever flies comes first. A line waits until there is nothing else to read and nothing to dodge, and one that has waited
//! too long is never said. If something has to be dodged in the middle of it, it is gone at once, and is back
//! after that. There are no voices yet, only what is left of one over a bad radio.

pub mod script;

use crate::Draw;
use crate::aces::{billing, mechs};
use crate::arrival;
use crate::controls::Controls;
use crate::editor::Editor;
use crate::entrance;
use crate::finish::Finish;
use crate::interface::{Bare, Cover};
use crate::letters::Letters;
use crate::menu::Menu;
use crate::mission;
use crate::sim::{PLAYER, Sim};
use crate::view_tuning::ViewTuning;
use crate::words::{self, Words};
use bevy::prelude::*;
use mech_art::marks::Emblem;
use mech_art::models::Models;
use mech_sim::{Ace, Mission, MissionKind, Outcome, TICKS_PER_SECOND, World as SimWorld};
use mech_sound::{Play, Sound};

const SECOND: f32 = TICKS_PER_SECOND as f32;

/// Seconds that a call is worth saying for, unless it says otherwise.
const WAITS: f32 = 8.0;
/// Seconds between two calls, and between the lines of one.
const APART: f32 = 1.2;
const REPLIES: f32 = 0.35;
/// Seconds that a line stays: to notice it, for each letter, and at least. Whoever reads it is flying.
const NOTICES: f32 = 1.0;
const A_LETTER: f32 = 0.058;
const LEAST: f32 = 2.4;
/// How much of a line has to have been there for it not to come back.
const ENOUGH: f32 = 0.7;
/// Seconds without anything to dodge before it does.
const CALM: f32 = 0.5;
/// Letters that fit in one row.
const A_ROW: usize = 68;
/// Seconds that a line takes to come up, and to go when it is in the way.
const COMES: f32 = 0.14;
const YIELDS: f32 = 0.06;
/// Seconds that a new order has the player to itself for.
const ORDERED: f32 = 3.4;
/// Seconds that somebody takes over a syllable, and that they rest for at a comma or a full stop.
const SYLLABLE: f32 = 0.165;
const RESTS: f32 = 0.24;

/// Who speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    /// Keeps the list of those who still fight, and sends the player after them.
    Registrar,
    /// The crew of the rocket.
    Bellwether,
    /// Whoever holds the ground beside the player.
    Line,
    Rival(Ace),
    /// The same, once they are on the player's side.
    Friend(Ace),
}

impl Voice {
    pub fn name(self) -> &'static str {
        match self {
            Self::Registrar => "The Registrar",
            Self::Bellwether => "Bellwether",
            Self::Line => "Rearguard",
            Self::Rival(ace) | Self::Friend(ace) => billing(ace).name,
        }
    }

    fn emblem(self) -> Emblem {
        match self {
            Self::Registrar => Emblem::Summit,
            Self::Bellwether => Emblem::Comet,
            Self::Line => Emblem::Breaker,
            Self::Rival(ace) | Self::Friend(ace) => mechs(ace)[0].marks.emblem.unwrap_or_default(),
        }
    }

    fn color(self) -> Color {
        match self {
            Self::Registrar => Color::srgb(0.93, 0.85, 0.66),
            Self::Bellwether | Self::Line | Self::Friend(_) => Color::srgb(0.55, 0.86, 1.0),
            Self::Rival(_) => Color::srgb(1.0, 0.5, 0.37),
        }
    }

    /// How high they speak, next to the rest.
    fn pitch(self) -> f32 {
        match self {
            Self::Registrar => 1.0,
            Self::Bellwether => 1.16,
            Self::Line => 0.94,
            Self::Rival(ace) | Self::Friend(ace) => match ace {
                Ace::Marrow => 0.82,
                Ace::Odile => 1.08,
                Ace::Hush => 1.12,
                Ace::Anneke => 1.2,
                Ace::Merrin => 1.24,
                Ace::Patience => 0.86,
                Ace::Volans => 0.9,
                Ace::Penitent => 0.78,
                Ace::Verdict => 0.96,
                Ace::Vigil => 0.8,
                Ace::Cinder => 1.04,
                Ace::Marshal => 0.9,
            },
        }
    }
}

/// Something that somebody says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub who: Voice,
    pub says: &'static str,
}

/// Lines that follow each other, and when they are due. Each is said once.
pub struct Call {
    when: fn(&Scene) -> bool,
    lines: &'static [Line],
    /// Seconds that it can wait for.
    waits: f32,
}

/// Says these as soon as that is so and there is a moment for it.
pub const fn call(when: fn(&Scene) -> bool, lines: &'static [Line]) -> Call {
    Call { when, lines, waits: WAITS }
}

impl Call {
    /// The same, but it is still worth saying after so many seconds.
    pub const fn waits(self, seconds: f32) -> Self {
        Self { waits: seconds, ..self }
    }
}

/// What a call can go by.
pub struct Scene<'a> {
    pub world: &'a SimWorld,
    pub mission: &'a Mission,
    /// Whether the rival has been there and has got away.
    pub beaten: bool,
}

impl<'a> Scene<'a> {
    /// All that can be told from this moment alone, which is not whether a rival has got away.
    pub fn of(world: &'a SimWorld) -> Option<Self> {
        world.mission.as_ref().map(|mission| Self { world, mission, beaten: false })
    }

    /// Seconds since the goal to do now became that, and since it was won.
    pub fn goes_on(&self) -> f32 {
        self.since(self.mission.since)
    }

    pub fn is_won(&self) -> Option<f32> {
        (self.mission.outcome == Some(Outcome::Won)).then(|| self.since(self.mission.ended))
    }

    /// Whether this goal, counted from 0, is the one to do and has been for so many seconds.
    pub fn at(&self, goal: usize, seconds: f32) -> bool {
        self.mission.outcome.is_none() && self.mission.goal == goal && self.since(self.mission.since) >= seconds
    }

    /// Whether it was won so many seconds ago.
    pub fn won(&self, seconds: f32) -> bool {
        self.mission.outcome == Some(Outcome::Won) && self.since(self.mission.ended) >= seconds
    }

    /// Whether this goal has no more than so many of its targets left.
    pub fn left(&self, goal: usize, most: usize) -> bool {
        self.at(goal, 0.0) && self.mission.left().is_some_and(|(_, left)| left <= most)
    }

    /// Whether the rival is there, has arrived, and has no more than this share of armor left.
    pub fn rival(&self, share: f32) -> bool {
        let Some(rival) = self.world.aces().next().filter(|rival| rival.arrives == 0) else { return false };
        let mech = &self.world.mechs[rival.mech];
        let whole: f32 = self.world.tuning_of(rival.mech).armor_max.to_num();
        self.mission.outcome.is_none() && mech.alive() && mech.armor.to_num::<f32>() <= share * whole
    }

    /// Whether this one has just been beaten and is on the way out.
    pub fn gets_away(&self, ace: Ace) -> bool {
        self.world.aces().any(|rival| rival.ace == ace && self.world.is_leaving(rival.mech))
    }

    fn since(&self, tick: u32) -> f32 {
        self.world.tick.saturating_sub(tick) as f32 / SECOND
    }
}

/// What stands in the way of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Way {
    /// Nothing.
    #[default]
    Clear,
    /// It is no time to begin, but whoever speaks can go on.
    Taken,
    /// There is something to do this very moment.
    Danger,
}

/// A line that is being said.
struct Said {
    call: usize,
    line: usize,
    /// Seconds that it has been there, and that it stays.
    age: f32,
    stays: f32,
    /// When each syllable is due, from the last to the first, and how high it is.
    syllables: Vec<(f32, f32)>,
}

/// What has been said in this mission, and what is still to be.
#[derive(Resource, Default)]
pub struct Radio {
    kind: Option<MissionKind>,
    /// By the call's place in the mission's list.
    done: Vec<bool>,
    /// What is due, and since when.
    waiting: Vec<(usize, u32)>,
    said: Option<Said>,
    /// Seconds until somebody else can speak.
    rests: f32,
    /// Seconds without danger.
    calm: f32,
    tick: u32,
    came: Option<Ace>,
    beaten: bool,
    lost: bool,
    /// For the speakers.
    pub sounds: Vec<Play>,
}

impl Radio {
    /// Who is speaking and what they say, unless they have to be quiet for a moment.
    pub fn now(&self) -> Option<Line> {
        let said = self.said.as_ref().filter(|_| self.calm >= CALM)?;
        self.line(said.call, said.line)
    }

    fn line(&self, call: usize, line: usize) -> Option<Line> {
        self.kind.and_then(|kind| mission::calls(kind).get(call)?.lines.get(line).copied())
    }

    /// Another mission, or the same from its beginning. Whoever has just lost it has heard what was said until then.
    fn begin(&mut self, kind: Option<MissionKind>) {
        let again = self.kind == kind && self.lost;
        let done = if again { std::mem::take(&mut self.done) } else { Vec::new() };
        *self = Self { kind, done, calm: CALM, ..default() };
        self.done.resize(kind.map_or(0, |kind| mission::calls(kind).len()), false);
    }

    /// The simulation went on to where it is now.
    fn pass(&mut self, world: &SimWorld, way: Way) {
        let kind = world.mission.as_ref().map(|mission| mission.kind);
        if kind != self.kind || world.tick < self.tick {
            self.begin(kind);
        }
        let seconds = (world.tick - self.tick).min(TICKS_PER_SECOND as u32) as f32 / SECOND;
        self.tick = world.tick;
        let Some(mission) = &world.mission else { return };
        self.lost = mission.outcome == Some(Outcome::Lost);
        if self.lost {
            (self.said, self.waiting) = default();
            return;
        }
        self.came = self.came.or(world.aces().next().map(|rival| rival.ace));
        self.beaten |= world.aces().any(|rival| world.is_leaving(rival.mech));
        self.hear(&Scene { world, mission, beaten: self.beaten });
        self.calm = if way == Way::Danger { 0.0 } else { self.calm + seconds };
        if self.said.is_some() {
            self.go_on(seconds);
        } else {
            self.rests -= seconds;
            if way == Way::Clear && self.calm >= CALM && self.rests <= 0.0 {
                self.speak();
            }
        }
    }

    /// Notes what is due by now, and forgets what is too late.
    fn hear(&mut self, scene: &Scene) {
        let calls = mission::calls(scene.mission.kind);
        for (at, call) in calls.iter().enumerate().filter(|(_, call)| (call.when)(scene)) {
            // A rival who isn't in it has nothing to say.
            let there = call.lines.iter().all(|line| match line.who {
                Voice::Rival(ace) => {
                    self.came == Some(ace) || scene.world.aces().chain(scene.world.expected()).any(|rival| rival.ace == ace)
                }
                _ => true,
            });
            if !std::mem::replace(&mut self.done[at], true) && there {
                self.waiting.push((at, scene.world.tick));
            }
        }
        self.waiting.retain(|(at, due)| scene.since(*due) <= calls[*at].waits);
    }

    /// Lets the next one speak, if anybody has something to say.
    fn speak(&mut self) {
        if !self.waiting.is_empty() {
            let (call, _) = self.waiting.remove(0);
            self.say(call, 0);
        }
    }

    fn say(&mut self, call: usize, line: usize) {
        let Some(Line { who, says }) = self.line(call, line) else { return };
        let syllables = syllables(says);
        let stays = stays(says);
        self.sounds.push(Play::here(Sound::RadioOn));
        let mut syllables: Vec<_> = syllables.into_iter().map(|(at, pitch)| (at, pitch * who.pitch())).collect();
        syllables.reverse();
        self.said = Some(Said { call, line, age: 0.0, stays, syllables });
    }

    fn go_on(&mut self, seconds: f32) {
        let Some(said) = &mut self.said else { return };
        if self.calm < CALM {
            // It had been there for long enough to be read, so that is all.
            if self.calm == 0.0 && said.age >= said.stays * ENOUGH {
                self.end();
            }
            return;
        }
        said.age += seconds;
        while let Some((_, pitch)) = said.syllables.pop_if(|(at, _)| *at <= said.age) {
            self.sounds.push(Play::here(Sound::Murmur).pitch(pitch));
        }
        if said.age >= said.stays {
            self.end();
        }
    }

    fn end(&mut self) {
        let Some(Said { call, line, .. }) = self.said.take() else { return };
        self.sounds.push(Play::here(Sound::RadioOff));
        // Whoever answers does so at once.
        if self.line(call, line + 1).is_some() && self.calm > 0.0 {
            self.say(call, line + 1);
            if let Some(said) = &mut self.said {
                said.age = -REPLIES;
            }
        } else {
            self.rests = APART;
        }
    }
}

/// Seconds that it takes to read.
fn stays(says: &str) -> f32 {
    let spoken = syllables(says).last().map_or(0.0, |(at, _)| at + 0.5);
    (NOTICES + A_LETTER * says.chars().count() as f32).max(LEAST).max(spoken)
}

/// When each syllable of it is spoken, in seconds, and how high next to the rest: somewhat lower toward the end of what
/// is said in one breath, unless that asks something.
fn syllables(says: &str) -> Vec<(f32, f32)> {
    let mut all = Vec::new();
    let mut at = 0.3;
    for breath in says.split_inclusive(['.', ',', '?', '!', ':']) {
        let count: usize = breath.split_whitespace().map(syllables_of).sum();
        for index in 0..count {
            let part = index as f32 / (count.max(2) - 1) as f32;
            let end = if breath.ends_with('?') { 0.09 } else { -0.08 };
            // Nobody speaks as evenly as that.
            let sway = 0.035 * (index as f32 * 2.4 + says.len() as f32).sin();
            all.push((at, 1.03 + end * part * part + sway));
            at += SYLLABLE * (1.0 + 2.0 * sway);
        }
        at += RESTS;
    }
    all
}

/// About how many it has: as many as it has groups of vowels, without an e that nobody says.
fn syllables_of(word: &str) -> usize {
    let vowel = |c: char| "aeiouy".contains(c.to_ascii_lowercase());
    let word = word.trim_matches(|c: char| !c.is_alphanumeric());
    let groups = word.split(|c| !vowel(c)).filter(|group| !group.is_empty()).count();
    let silent = word.len() > 2 && word.ends_with('e') && !word.ends_with("le") && groups > 1;
    (groups - usize::from(silent)).max(usize::from(!word.is_empty()))
}

/// The line on the screen, and what it is made of.
#[derive(Component)]
struct Caption;

#[derive(Component)]
struct Plate;

#[derive(Component)]
struct Picture;

#[derive(Component)]
struct Name;

#[derive(Component)]
struct Says;

pub fn plugin(app: &mut App) {
    app.init_resource::<Radio>()
        .add_systems(Startup, build)
        .add_systems(Update, (talk.after(words::decide), draw).chain().in_set(Draw::Hud));
}

/// Over the weapons and under the mech, where it takes one glance. Two rows of it still fit under the brackets.
fn build(mut commands: Commands) {
    let line = Node {
        position_type: PositionType::Absolute,
        bottom: px(153),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let plate = Node {
        align_items: AlignItems::Center,
        column_gap: px(13),
        padding: UiRect::new(px(12), px(18), px(7), px(9)),
        border: UiRect::left(px(3)),
        ..default()
    };
    let words = Node { flex_direction: FlexDirection::Column, max_width: px(620), ..default() };
    // It stays when a moment of the mission has the picture to itself.
    commands.spawn((Caption, Cover, line, Visibility::Hidden, Pickable::IGNORE)).with_children(|line| {
        line.spawn((Plate, plate, BackgroundColor(Color::NONE), BorderColor::all(Color::NONE))).with_children(|plate| {
            plate.spawn((Picture, Node { width: px(46), height: px(46), flex_shrink: 0.0, ..default() }));
            plate.spawn(words).with_children(|words| {
                words.spawn((Name, Text::default(), TextColor(Color::NONE)));
                words.spawn((Says, Text::default(), TextColor(Color::NONE)));
            });
        });
    });
}

/// What is in the way of a line.
fn way(sim: &Sim, words: &Words, named: bool) -> Way {
    let world = &sim.world;
    let Some(mission) = &world.mission else { return Way::Taken };
    let me = &world.mechs[PLAYER];
    let shows = sim.stage.has_the_screen() || mission::is_outside(sim);
    let warned = !words.warning.words.is_empty();
    if warned && words.now || me.commit.poised || me.stagger_ticks > 0 || mission::cries(world).is_some() {
        return Way::Danger;
    }
    // One thing to read at a time. Whoever only watches has no order to read.
    let ordered = mission.outcome.is_none() && !shows && (world.tick - mission.since) < (ORDERED * SECOND) as u32;
    if warned || named || ordered || sim.watching().is_some() { Way::Taken } else { Way::Clear }
}

fn talk(
    sim: Res<Sim>,
    words: Res<Words>,
    controls: Res<Controls>,
    finish: Option<Res<Finish>>,
    names: Query<&Text, With<arrival::Line>>,
    mut radio: ResMut<Radio>,
) {
    // Nobody is there to hear it behind the menu.
    if controls.idle {
        *radio = default();
        return;
    }
    // A name is put away with the readouts when the mission shows something else, and is in nobody's way then.
    let seen = !sim.stage.has_the_screen() || sim.names_the_ace() || entrance::is_on(&sim);
    let named = seen && names.iter().any(|name| !name.0.is_empty());
    let cut = finish.is_some_and(|finish| finish.is_shown());
    radio.pass(&sim.world, if cut { Way::Danger } else { way(&sim, &words, named) });
}

/// What is too long for one row goes on in the next with a sentence of its own, and not with whatever word came last.
fn in_rows(says: &str) -> String {
    if says.len() > A_ROW { says.replacen(". ", ".\n", 1) } else { says.into() }
}

/// How a line comes and goes on the screen: the one before is gone before the next one shows.
#[derive(Default)]
struct Fade {
    line: Option<Line>,
    share: f32,
}

impl Fade {
    fn go_on(&mut self, line: Option<Line>, seconds: f32) {
        if self.share == 0.0 {
            self.line = line;
        }
        self.share = if line.is_some() && self.line == line {
            (self.share + seconds / COMES).min(1.0)
        } else {
            (self.share - seconds / YIELDS).max(0.0)
        };
    }
}

fn draw(
    mut commands: Commands,
    time: Res<Time<Real>>,
    radio: Res<Radio>,
    (letters, models, view): (Res<Letters>, Option<Res<Models>>, Res<ViewTuning>),
    (menu, editor, controls, bare): (Res<Menu>, Res<Editor>, Res<Controls>, Res<Bare>),
    mut caption: Single<&mut Visibility, With<Caption>>,
    plate: Single<(&mut BackgroundColor, &mut BorderColor), With<Plate>>,
    picture: Single<(Entity, Option<&mut ImageNode>), With<Picture>>,
    name: Single<(Entity, &mut Text, &mut TextColor), (With<Name>, Without<Says>)>,
    says: Single<(Entity, &mut Text, &mut TextColor), (With<Says>, Without<Name>)>,
    (mut fade, mut written): (Local<Fade>, Local<Option<(Line, f32)>>),
) {
    fade.go_on(radio.now(), time.delta_secs());
    let share = fade.share;
    let away = menu.is_open() || editor.is_open() || controls.away || bare.0;
    caption.set_if_neq(if share > 0.0 && !away { Visibility::Inherited } else { Visibility::Hidden });
    let Some(line) = fade.line else { return };
    let (who, size) = (line.who, view.radio_size);
    let ((name, mut called, mut called_in), (says, mut said, mut said_in)) = (name.into_inner(), says.into_inner());
    if *written != Some((line, size)) {
        *written = Some((line, size));
        called.set_if_neq(Text::new(who.name()));
        said.set_if_neq(Text::new(in_rows(line.says)));
        let shadow = TextShadow { offset: Vec2::splat(1.5), color: Color::linear_rgba(0.0, 0.0, 0.0, 0.8) };
        commands.entity(name).insert((letters.strong(17.0 * size), shadow));
        commands.entity(says).insert((letters.plain(25.0 * size), shadow));
        if let Some(emblems) = models.as_ref().and_then(|models| models.emblems()) {
            let rect = Some(who.emblem().icon());
            commands.entity(picture.0).insert(ImageNode { image: emblems.clone(), rect, color: Color::NONE, ..default() });
        }
    }
    let (mut dark, mut edge) = plate.into_inner();
    dark.set_if_neq(BackgroundColor(Color::srgba(0.01, 0.014, 0.02, 0.5 * share)));
    edge.set_if_neq(BorderColor::all(who.color().with_alpha(0.9 * share)));
    called_in.set_if_neq(TextColor(who.color().with_alpha(share)));
    said_in.set_if_neq(TextColor(Color::srgba(0.96, 0.95, 0.92, share)));
    if let Some(mut image) = picture.into_inner().1 {
        image.color = who.color().with_alpha(0.95 * share);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::{Bot, Level, Pilot};
    use std::fmt::Write;

    const TICK: f32 = 1.0 / SECOND;

    /// Everybody whom each mission is about.
    pub const CAST: [(MissionKind, Ace); 13] = [
        (MissionKind::Umbra, Ace::Odile),
        (MissionKind::Freefall, Ace::Marrow),
        (MissionKind::Landfall, Ace::Odile),
        (MissionKind::Perigee, Ace::Volans),
        (MissionKind::Flashover, Ace::Marrow),
        (MissionKind::Blowout, Ace::Penitent),
        (MissionKind::Liftoff, Ace::Merrin),
        (MissionKind::Aftershock, Ace::Patience),
        (MissionKind::Breakaway, Ace::Anneke),
        (MissionKind::Rearguard, Ace::Marrow),
        (MissionKind::LastLight, Ace::Volans),
        (MissionKind::Whiteout, Ace::Cinder),
        (MissionKind::Slackwater, Ace::Vigil),
    ];

    /// One flight of a mission by the scripted pilot.
    struct Flown {
        won: bool,
        /// Each line, when it came up in ticks, and how many it was there for.
        said: Vec<(Line, u32, u32)>,
        calls: usize,
        /// Ticks with a line to be read, and with one while there was something to dodge.
        read: u32,
        bad: u32,
        ticks: u32,
    }

    /// The same, for whoever wants to look at it after each tick. Also goes on for a while once it is over.
    pub fn watch(kind: MissionKind, ace: Ace, seed: u32, mut each: impl FnMut(&Sim)) {
        let mut tuning = crate::nerve::tuning(true);
        tuning.grab_on = mech_sim::Fp::ONE;
        tuning.acts_on = mech_sim::Fp::ONE;
        let mut sim =
            Sim::new(kind.place(), Fight::Mission(kind), tuning, &[default(); 2]).at(Level::Normal).against(Some(ace), 0);
        sim.bots = (1..sim.world.mechs.len()).map(|index| Bot::new(seed * 7 + index as u32, 0x8000)).collect();
        let mut pilot = Pilot::new(seed);
        let mut over = 0;
        while over < 22 * TICKS_PER_SECOND && sim.world.tick < 420 * TICKS_PER_SECOND as u32 {
            sim.stage.direct(&sim.world, None, true);
            let still = sim.stage.has_hands_off() || sim.watching().is_some();
            sim.world.spared = sim.stage.now().is_some();
            let mut inputs = vec![pilot.think(&sim.world)];
            inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1)));
            if still {
                inputs = sim.world.mechs.iter().map(|mech| mech_sim::Input { yaw: mech.aim_yaw, ..default() }).collect();
            }
            sim.world.step(&inputs);
            over += i32::from(sim.world.mission.as_ref().is_some_and(|mission| mission.outcome.is_some()));
            each(&sim);
        }
    }

    fn fly(kind: MissionKind, ace: Ace, seed: u32) -> Flown {
        let (mut words, mut radio) = (Words::default(), Radio::default());
        let mut flown = Flown { won: false, said: Vec::new(), calls: 0, read: 0, bad: 0, ticks: 0 };
        watch(kind, ace, seed, |sim| {
            words.pass(sim, TICK);
            let way = way(sim, &words, false);
            radio.pass(&sim.world, way);
            let mission = sim.world.mission.as_ref().unwrap();
            if mission.outcome.is_some() {
                flown.won = mission.outcome == Some(Outcome::Won);
            } else {
                flown.ticks += 1;
            }
            if let Some(line) = radio.now() {
                flown.read += u32::from(mission.outcome.is_none());
                flown.bad += u32::from(way == Way::Danger);
                match flown.said.last_mut().filter(|(last, ..)| *last == line) {
                    Some((.., long)) => *long += 1,
                    None => flown.said.push((line, sim.world.tick, 1)),
                }
            }
        });
        flown.calls = radio.done.iter().filter(|done| **done).count();
        flown
    }

    fn all_of_them() -> Vec<(MissionKind, Flown)> {
        std::thread::scope(|scope| {
            let runs = CAST.map(|(kind, ace)| (kind, scope.spawn(move || fly(kind, ace, 3))));
            runs.into_iter().map(|(kind, run)| (kind, run.join().unwrap())).collect()
        })
    }

    /// `MISSION=landfall SEED=3 cargo test -p mech-app what_is_said -- --ignored --nocapture`
    #[test]
    #[ignore = "a tool: it writes down what is said in a mission that the scripted pilot flies, and when"]
    fn what_is_said() {
        let asked = std::env::var("MISSION").ok();
        let seed = std::env::var("SEED").map_or(3, |seed| seed.parse().expect("a number"));
        std::thread::scope(|scope| {
            for (kind, ace) in CAST.into_iter().filter(|(kind, _)| asked.as_ref().is_none_or(|asked| asked == kind.name())) {
                scope.spawn(move || {
                    let flown = fly(kind, ace, seed);
                    let (seconds, all) = (flown.ticks as f32 / SECOND, mission::calls(kind).len());
                    let mut told = format!(
                        "\n{} ({}, {seconds:.0} s): {} of {all} calls due, a line up {:.0}% of the time\n",
                        kind.name(),
                        if flown.won { "won" } else { "lost" },
                        flown.calls,
                        flown.read as f32 / flown.ticks as f32 * 100.0
                    );
                    for (Line { who, says }, from, long) in flown.said {
                        let (from, long) = (from as f32 / SECOND, long as f32 / SECOND);
                        writeln!(told, "  {from:>6.1} s for {long:.1}  {:<14} {says}", who.name()).unwrap();
                    }
                    print!("{told}");
                });
            }
        });
    }

    #[test]
    fn every_mission_is_told_without_getting_in_the_way() {
        for (kind, flown) in all_of_them() {
            let name = kind.name();
            assert_eq!(flown.bad, 0, "{name}: a line is there while something has to be dodged");
            assert!(flown.said.len() >= 4, "{name}: hardly anything is said");
            // Somebody who only wants to fly has to do it with words on the screen for no more than so much of the time.
            assert!(flown.read * 100 < flown.ticks * 60, "{name}: {} of {} ticks", flown.read, flown.ticks);
        }
    }

    #[test]
    fn a_line_can_be_read_in_one_glance() {
        let built = MissionKind::ALL.into_iter().flat_map(mission::calls).map(|call| call.lines);
        for Line { says, .. } in built.flatten() {
            assert!(says.chars().count() <= 88, "{says}");
            let sentences = says.split_inclusive(['.', '?', '!']).filter(|part| part.trim().len() > 1).count();
            assert!((1..=3).contains(&sentences), "{says}");
            assert!(says.is_ascii() && says == &says.trim() && says.ends_with(['.', '?', '!']), "{says}");
            assert!((LEAST..=7.0).contains(&stays(says)), "{says}: {}", stays(says));
        }
    }

    #[test]
    fn syllables_are_counted_about_as_they_are_spoken() {
        let count = |says| syllables(says).len();
        assert_eq!(
            [count("Look up."), count("The light is out."), count("fortress"), count("table"), count("there")],
            [2, 4, 2, 2, 1]
        );
        let all = syllables("One arm. Still my good one.");
        assert!(all.windows(2).all(|two| two[0].0 < two[1].0) && all.iter().all(|(_, pitch)| (0.85..1.2).contains(pitch)));
    }

    /// A mission that has just begun, with nobody in it who does anything.
    fn landfall() -> SimWorld {
        let kind = MissionKind::Landfall;
        Sim::new(kind.place(), Fight::Mission(kind), default(), &[default(); 2]).against(Some(Ace::Odile), 0).world
    }

    fn wait(radio: &mut Radio, world: &mut SimWorld, seconds: f32, way: Way) {
        for _ in 0..(seconds * SECOND) as u32 {
            world.tick += 1;
            radio.pass(world, way);
        }
    }

    #[test]
    fn a_line_waits_for_its_moment_and_goes_when_something_has_to_be_dodged() {
        let (mut world, mut radio) = (landfall(), Radio::default());
        wait(&mut radio, &mut world, 2.0, Way::Taken);
        assert!(radio.now().is_none() && radio.sounds.is_empty());
        wait(&mut radio, &mut world, 0.1, Way::Clear);
        let line = radio.now().unwrap();
        assert_eq!(line, script::landfall::BEGINS[0]);
        wait(&mut radio, &mut world, 1.0, Way::Taken);
        assert_eq!(radio.now(), Some(line), "whoever has begun goes on");
        wait(&mut radio, &mut world, TICK, Way::Danger);
        assert_eq!(radio.now(), None, "at once");
        let heard = radio.sounds.len();
        wait(&mut radio, &mut world, 0.4, Way::Clear);
        assert_eq!((radio.now(), radio.sounds.len()), (None, heard), "not between two dodges");
        wait(&mut radio, &mut world, 0.2, Way::Clear);
        assert_eq!(radio.now(), Some(line), "and it comes back");
        wait(&mut radio, &mut world, stays(line.says), Way::Clear);
        assert_eq!(radio.now(), None);
        let of = |sound| radio.sounds.iter().filter(|play| play.sound == sound).count();
        assert_eq!([of(Sound::RadioOn), of(Sound::RadioOff), of(Sound::Murmur)], [1, 1, syllables(line.says).len()]);
    }

    #[test]
    fn what_comes_too_late_is_never_said() {
        let (mut world, mut radio) = (landfall(), Radio::default());
        wait(&mut radio, &mut world, WAITS + 0.5, Way::Taken);
        wait(&mut radio, &mut world, 2.0, Way::Clear);
        assert!(radio.done[0] && radio.now() != Some(script::landfall::BEGINS[0]));
    }

    #[test]
    fn whoever_tries_again_hears_nothing_twice_and_whoever_starts_over_does() {
        let (mut world, mut radio) = (landfall(), Radio::default());
        wait(&mut radio, &mut world, 1.0, Way::Clear);
        assert!(radio.now().is_some());
        world.mission.as_mut().unwrap().outcome = Some(Outcome::Lost);
        wait(&mut radio, &mut world, 0.1, Way::Clear);
        assert!(radio.now().is_none(), "it is over");
        let mut world = landfall();
        wait(&mut radio, &mut world, 4.5, Way::Clear);
        assert!(radio.now().is_none(), "they know that by now");
        let mut world = landfall();
        wait(&mut radio, &mut world, 1.0, Way::Clear);
        assert!(radio.now().is_some());
    }

    #[test]
    fn a_long_line_breaks_between_its_sentences() {
        assert_eq!(in_rows("There is a city in its way."), "There is a city in its way.");
        let long = script::aftershock::BEGINS[0].says;
        assert_eq!(in_rows(long), "That fortress was told to stop.\nOld Patience sent the order back, with corrections.");
    }

    #[test]
    fn one_line_is_gone_before_the_next_one_shows() {
        let [one, two] = [script::landfall::BEGINS[0], script::liftoff::BEGINS[0]];
        let mut fade = Fade::default();
        // However long the first picture takes, it is there.
        fade.go_on(Some(one), 1.0);
        assert!(fade.line == Some(one) && fade.share == 1.0);
        fade.go_on(Some(two), YIELDS * 0.5);
        assert!(fade.line == Some(one) && fade.share < 1.0, "it still goes");
        fade.go_on(Some(two), YIELDS);
        fade.go_on(Some(two), COMES * 0.5);
        assert!(fade.line == Some(two) && fade.share > 0.0 && fade.share < 1.0);
        fade.go_on(None, YIELDS);
        assert!(fade.share == 0.0);
    }

    #[test]
    fn a_rival_who_is_not_there_is_silent() {
        let kind = MissionKind::Landfall;
        let mut radio = Radio::default();
        let sim = Sim::new(kind.place(), Fight::Mission(kind), default(), &[default(); 2]).against(Some(Ace::Hush), 0);
        let mut world = sim.world;
        world.tick = 1;
        wait(&mut radio, &mut world, 40.0, Way::Clear);
        let odile = mission::calls(kind).iter().position(|call| call.lines[0].who == Voice::Rival(Ace::Odile)).unwrap();
        assert!(radio.done[odile] && radio.said.is_none());
        assert_eq!(radio.sounds.iter().filter(|play| play.sound == Sound::RadioOn).count(), 1, "only the Registrar");
    }
}
