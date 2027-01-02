//! A fight as it is kept to be watched again: how it began, and what every full mech did in each tick after that. The
//! simulation does the rest, as the same start and the same inputs always give the same fight.
//!
//! That only holds for the rules that it was fought by. The numbers of those are kept with it, so another balance changes
//! nothing about an old fight. But another build may also work differently, and then a fight would quietly turn into one
//! that never was. So a tape also has a short sum of how things stood in every second, and whoever plays it compares them.
//!
//! In a file it is text, as all that the game keeps: how it began as a table that anybody can read, and the inputs in one
//! long line at the end. Those are packed as what changed from one tick to the next, about 100 KB for three minutes.

use crate::design::Design;
use crate::sim::{Fight, PLAYER, Sim};
use bevy::prelude::*;
use mech_sim::{Ace, Army, Buttons, EventKind, Fp, Input, Level, Place, TICKS_PER_SECOND, Target, TroopKind, Tuning, World};
use std::sync::Arc;
use web_time::{SystemTime, UNIX_EPOCH};

/// Goes up when an older game couldn't read a file any more.
const FORM: i64 = 1;
const SECOND: u32 = TICKS_PER_SECOND as u32;
/// How many ticks are between two sums.
pub const SUMS: u32 = SECOND;
/// The first hour of a fight is all that is kept of it, so that a game left alone doesn't fill the memory.
const LONGEST: u32 = 60 * 60 * SECOND;
/// Whatever is over sooner than this isn't worth a place among the last fights.
const SHORTEST: u32 = 8 * SECOND;
/// The line that the inputs are on.
const INPUTS: &str = "\ninputs = \"";

/// How a fight began. [`Sim::again`] makes the same one of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    pub place: Place,
    pub fight: Fight,
    pub tuning: Tuning,
    pub level: Level,
    pub target: Target,
    pub enemies: Vec<TroopKind>,
    pub army: Army,
    pub goals: bool,
    pub sabers: bool,
    pub guest: Option<(Ace, u32)>,
    /// The player's side came in flying.
    pub flew_in: bool,
}

/// What somebody changed about a fight in the middle of it.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Level(Level),
    Target(Target),
    /// The numbers, and whether everybody's nerve began again with them.
    Rules(Box<Tuning>, bool),
    /// Whether the colony's buildings break.
    Breaks(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tape {
    pub start: Start,
    /// The mechs that were picked for each side: what they are made of, and how they look.
    pub looks: [Design; 2],
    /// When it was fought, in seconds since 1970.
    pub when: u64,
    /// How often the player's mech went down, and how often one of the other side's full mechs did.
    pub downs: [u32; 2],
    /// How long it is.
    pub ticks: u32,
    /// How many full mechs there are, each with one input in every tick.
    mechs: usize,
    inputs: Vec<Input>,
    /// What the game did to the fight in each tick apart from that: [`SPARED`], [`HELD`] and [`MENDED`].
    marks: Vec<u8>,
    changes: Vec<(u32, Change)>,
    sums: Vec<u32>,
}

/// Nobody could be hurt, as the camera showed something else.
const SPARED: u8 = 1;
/// The player's mech was held where it was in the air, for the same reason.
const HELD: u8 = 2;
/// It was made whole again after it, since the fight was still behind the menu.
const MENDED: u8 = 4;

/// How things stand, in one number. Not [`World::checksum`]: that has every number of the rules in it, and so a new one
/// that changes nothing would spoil every fight that was ever kept.
fn sum(world: &World) -> u32 {
    let mut sum = 0x811c_9dc5_u32;
    let mut add = |value: i32| {
        for byte in value.to_le_bytes() {
            sum = (sum ^ u32::from(byte)).wrapping_mul(0x0100_0193);
        }
    };
    add(world.tick as i32);
    for mech in &world.mechs {
        for at in [mech.position, mech.velocity] {
            [at.x, at.y, at.z].into_iter().for_each(|along| add(along.to_bits()));
        }
        add(mech.armor.to_bits());
        add(i32::from(mech.aim_yaw));
    }
    for shot in &world.projectiles {
        add(shot.position.x.to_bits());
        add(shot.position.z.to_bits());
    }
    for troop in world.battle.iter().flat_map(|battle| &battle.troops) {
        add(troop.position.x.to_bits());
        add(troop.position.z.to_bits());
        add(troop.armor.to_bits());
    }
    add(world.ruins.holes.len() as i32);
    sum
}

impl Tape {
    fn new(sim: &Sim, mut looks: [Design; 2]) -> Self {
        // Somebody may have picked another mech meanwhile, for the fight after this one.
        looks.iter_mut().zip(sim.built()).for_each(|(look, built)| look.loadout = *built);
        let when = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs());
        Self {
            start: sim.start(),
            looks,
            when,
            downs: [0; 2],
            ticks: 0,
            mechs: sim.world.mechs.len(),
            inputs: Vec::new(),
            marks: Vec::new(),
            changes: Vec::new(),
            sums: Vec::new(),
        }
    }

    /// The fight as it was before its first tick. Nothing if this build makes something else of it.
    pub fn begin(&self) -> Option<Sim> {
        let sim = Sim::again(&self.start, &self.looks.each_ref().map(|design| design.loadout));
        (sim.world.mechs.len() == self.mechs).then_some(sim)
    }

    /// What this mech did in this tick.
    pub fn input(&self, tick: u32, mech: usize) -> Option<Input> {
        self.inputs.get(tick as usize * self.mechs + mech).copied()
    }

    /// One more tick, as it was. The tape has to be longer than that.
    pub fn tick(&self, sim: &mut Sim) {
        let tick = sim.world.tick;
        let from = self.changes.partition_point(|(at, _)| *at < tick);
        for (_, change) in self.changes[from..].iter().take_while(|(at, _)| *at == tick) {
            match change {
                Change::Level(level) => sim.set_level(*level),
                Change::Target(target) => sim.set_target(*target),
                Change::Rules(tuning, anew) => {
                    sim.world.tuning = **tuning;
                    if *anew {
                        sim.world.mechs.iter_mut().for_each(|mech| mech.nerve = default());
                    }
                }
                Change::Breaks(so) => sim.world.ruins.breaks = *so,
            }
        }
        let at = tick as usize;
        let marks = self.marks[at];
        sim.world.spared = marks & SPARED != 0;
        sim.world.step_from(&self.inputs[at * self.mechs..][..self.mechs], marks & HELD != 0, marks & MENDED != 0);
    }

    /// Whether things stand as they did when it was fought. Always so between two sums.
    pub fn agrees(&self, world: &World) -> bool {
        let at = world.tick / SUMS;
        !world.tick.is_multiple_of(SUMS) || at == 0 || self.sums.get(at as usize - 1).is_none_or(|known| *known == sum(world))
    }
}

/// One tick, and if `held` the player's mech is where it was before if that is in the air: nobody falls out of it because
/// they had to look at somebody. If it is `mended`, nothing is left of what it was hit by.
trait StepFrom {
    fn step_from(&mut self, inputs: &[Input], held: bool, mended: bool);
}

impl StepFrom for World {
    fn step_from(&mut self, inputs: &[Input], held: bool, mended: bool) {
        let was = &self.mechs[PLAYER];
        let was = held.then_some((was.position, was.velocity));
        self.step(inputs);
        if let Some(was) = was {
            let mech = &mut self.mechs[PLAYER];
            (mech.position, mech.velocity) = was;
        }
        if mended {
            let full = self.tuning_of(PLAYER).armor_max;
            let mech = &mut self.mechs[PLAYER];
            (mech.armor, mech.impact, mech.part_damage) = (full, default(), default());
        }
    }
}

/// Writes down every fight that can be watched again while it goes on, which is a few bytes a tick. It has the one that is
/// fought now, and the one before.
#[derive(Resource, Default)]
pub struct Recorder {
    now: Option<Tape>,
    /// What could be changed about it, as it was in the last tick.
    was: Option<(Level, Target, Tuning, bool)>,
    before: Option<Arc<Tape>>,
}

impl Recorder {
    /// Right before a tick: everything that it depends on is as it is going to be.
    pub fn before(&mut self, sim: &Sim, inputs: &[Input], looks: impl FnOnce() -> [Design; 2]) {
        let (tick, world) = (sim.world.tick, &sim.world);
        if tick == 0 {
            if let Some(tape) = self.now.take().filter(|tape| tape.ticks >= SHORTEST) {
                self.before = Some(Arc::new(tape));
            }
            if !can_be_kept(sim.fight()) {
                return;
            }
            let tape = Tape::new(sim, looks());
            // What a fight begins with and whoever starts it again doesn't know of.
            self.was = Some((tape.start.level, tape.start.target, tape.start.tuning, false));
            self.now = Some(tape);
        }
        let (Some(tape), Some(was)) = (&mut self.now, &mut self.was) else { return };
        if tape.ticks >= LONGEST {
            return;
        }
        // It went on without anybody writing it down.
        if tape.ticks != tick || tape.mechs != inputs.len() || tape.start.fight != sim.fight() {
            self.now = None;
            return;
        }
        if was.0 != sim.level() {
            was.0 = sim.level();
            tape.changes.push((tick, Change::Level(was.0)));
        }
        if was.1 != sim.target() {
            was.1 = sim.target();
            tape.changes.push((tick, Change::Target(was.1)));
        }
        if was.2 != world.tuning {
            was.2 = world.tuning;
            let anew = world.mechs.iter().all(|mech| mech.nerve == default());
            tape.changes.push((tick, Change::Rules(Box::new(was.2), anew)));
        }
        if was.3 != world.ruins.breaks {
            was.3 = world.ruins.breaks;
            tape.changes.push((tick, Change::Breaks(was.3)));
        }
        tape.inputs.extend_from_slice(inputs);
        tape.marks.push(if world.spared { SPARED } else { 0 });
        tape.ticks += 1;
    }

    /// Right after it. `held` is whether the player's mech was kept in the air, and `mended` whether it was made
    /// whole again.
    pub fn after(&mut self, sim: &Sim, held: bool, mended: bool) {
        let world = &sim.world;
        let Some(tape) = self.now.as_mut().filter(|tape| tape.ticks == world.tick && tape.start.fight == sim.fight()) else {
            return;
        };
        if let Some(marks) = tape.marks.last_mut() {
            *marks |= if held { HELD } else { 0 } | if mended { MENDED } else { 0 };
        }
        for event in &world.events {
            if matches!(event.kind, EventKind::Destroyed { .. }) && world.is_mech(event.mech) {
                if event.mech == PLAYER {
                    tape.downs[0] += 1;
                } else if world.side(event.mech) != world.side(PLAYER) {
                    tape.downs[1] += 1;
                }
            }
        }
        if world.tick.is_multiple_of(SUMS) {
            tape.sums.push(sum(world));
        }
    }

    /// The fights that there are to watch, the newest first.
    pub fn all(&self) -> impl Iterator<Item = &Tape> {
        self.now.iter().filter(|tape| tape.ticks > SECOND).chain(self.before.as_deref())
    }

    /// The one that is fought right now, or was fought last.
    pub fn last(&self) -> Option<Arc<Tape>> {
        self.all().next().map(|tape| Arc::new(tape.clone()))
    }
}

/// Whether fights of this kind can be watched again. A mission has scenes of its own, and a duel over a network keeps going
/// back to correct itself. Neither is written down yet.
pub fn can_be_kept(fight: Fight) -> bool {
    matches!(fight, Fight::Duel | Fight::Battle { .. } | Fight::Practice | Fight::Hunt(_))
}

/// As a file.
impl Tape {
    pub fn write(&self) -> String {
        let start = &self.start;
        let mut table = toml::Table::new();
        let mut put = |name: &str, value: toml::Value| table.insert(name.into(), value);
        put("form", FORM.into());
        put("when", (self.when as i64).into());
        put("place", start.place.name().into());
        put("fight", fight_name(start.fight).into());
        put("ticks", i64::from(self.ticks).into());
        put("mechs", (self.mechs as i64).into());
        put("downs", self.downs.map(i64::from).to_vec().into());
        put("level", start.level.name().into());
        put("target", start.target.name().into());
        let known = |kind: &TroopKind| TroopKind::NAMES.iter().find(|name| TroopKind::named(name) == Some(*kind)).copied();
        put("enemies", start.enemies.iter().filter_map(known).collect::<Vec<_>>().into());
        put("army", start.army.name().into());
        put("goals", start.goals.into());
        put("blades_only", start.sabers.into());
        put("flew_in", start.flew_in.into());
        if let Some((ace, beaten)) = start.guest {
            put("ace", ace.id().into());
            put("beaten", i64::from(beaten).into());
        }
        let of = |design: &Design| design.write().parse::<toml::Table>().expect("it was just written");
        put("mech", of(&self.looks[0]).into());
        put("rival", of(&self.looks[1]).into());
        put("rules", rules(&start.tuning, None).into());
        let mut last = start.tuning;
        let changes = self.changes.iter().map(|(at, change)| {
            let mut table = toml::Table::new();
            table.insert("at".into(), i64::from(*at).into());
            let (name, value) = match change {
                Change::Level(level) => ("level", level.name().into()),
                Change::Target(target) => ("target", target.name().into()),
                Change::Breaks(so) => ("breaks", (*so).into()),
                Change::Rules(tuning, anew) => {
                    table.insert("anew".into(), (*anew).into());
                    let changed = rules(tuning, Some(&last));
                    last = **tuning;
                    ("rules", changed.into())
                }
            };
            table.insert(name.into(), value);
            table
        });
        let changes: Vec<_> = changes.collect();
        table.insert("changes".into(), changes.into());
        let sums: Vec<u8> = self.sums.iter().flat_map(|sum| sum.to_le_bytes()).collect();
        // A line of its own would belong to the last table that was opened.
        let sums = pack64(&sums);
        format!("sums = \"{sums}\"\n{table}{INPUTS}{}\"\n", pack64(&self.pack()))
    }

    /// All of it. What it says went wrong is for the player.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut tape = Self::read_head(text)?;
        let (_, packed) = text.rsplit_once(INPUTS).ok_or("it has no end")?;
        let packed = packed.trim_end().strip_suffix('"').ok_or("it has no end")?;
        tape.unpack(&unpack64(packed).ok_or("its end is damaged")?).ok_or("its end is damaged")?;
        Ok(tape)
    }

    /// The same without what anybody did, to show what it is.
    pub fn read_head(text: &str) -> Result<Self, String> {
        let (head, _) = text.rsplit_once(INPUTS).ok_or("it is no replay, or not all of it")?;
        let table: toml::Table = head.parse().map_err(|_| "it is damaged")?;
        let number = |name: &str| table.get(name).and_then(toml::Value::as_integer);
        let word = |name: &str| table.get(name).and_then(toml::Value::as_str).unwrap_or_default();
        let so = |name: &str| table.get(name).and_then(toml::Value::as_bool).unwrap_or_default();
        if number("form").ok_or("it is no replay")? > FORM {
            return Err("a newer version of the game made it".into());
        }
        let gone = |what: &str| format!("this version of the game has no {what}");
        let fight = fight_named(word("fight")).filter(|fight| can_be_kept(*fight)).ok_or_else(|| gone("such fight"))?;
        let place = Place::named(word("place")).filter(|place| fight.fits(*place)).ok_or_else(|| gone("such place"))?;
        let guest = match word("ace") {
            "" => None,
            name => {
                let beaten = number("beaten").and_then(|times| u32::try_from(times).ok()).unwrap_or(0);
                Some((Ace::named(name).ok_or_else(|| gone("such pilot"))?, beaten))
            }
        };
        let level = |name: &str| Level::named(name).ok_or("it is damaged");
        let target = |name: &str| Target::named(name).ok_or("it is damaged");
        let mut tuning = Tuning::default();
        take_rules(&mut tuning, table.get("rules"));
        let start = Start {
            place,
            fight,
            tuning,
            level: level(word("level"))?,
            target: target(word("target"))?,
            enemies: table
                .get("enemies")
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|name| TroopKind::named(name.as_str()?))
                .collect(),
            army: Army::named(word("army")).ok_or("it is damaged")?,
            // Those from before there were any say nothing of them.
            goals: so("goals"),
            sabers: so("blades_only"),
            guest,
            flew_in: so("flew_in"),
        };
        let design = |name: &str| {
            let table = table.get(name).and_then(toml::Value::as_table).ok_or("it is damaged")?;
            Design::read(&table.to_string()).map_err(|why| format!("this version of the game can't build its mechs: {why}"))
        };
        let mut changes = Vec::new();
        for change in table.get("changes").and_then(toml::Value::as_array).into_iter().flatten() {
            let change = change.as_table().ok_or("it is damaged")?;
            let at = change.get("at").and_then(toml::Value::as_integer).and_then(|at| u32::try_from(at).ok());
            let word = |name: &str| change.get(name).and_then(toml::Value::as_str);
            let so = |name: &str| change.get(name).and_then(toml::Value::as_bool);
            let what = if let Some(name) = word("level") {
                Change::Level(level(name)?)
            } else if let Some(name) = word("target") {
                Change::Target(target(name)?)
            } else if let Some(so) = so("breaks") {
                Change::Breaks(so)
            } else {
                take_rules(&mut tuning, change.get("rules"));
                Change::Rules(Box::new(tuning), so("anew").unwrap_or_default())
            };
            changes.push((at.ok_or("it is damaged")?, what));
        }
        let downs = table.get("downs").and_then(toml::Value::as_array);
        let down = |at: usize| downs.and_then(|downs| downs.get(at)?.as_integer()?.try_into().ok()).unwrap_or(0);
        let whole = |name: &str| number(name).and_then(|number| u32::try_from(number).ok()).ok_or("it is damaged");
        let sums = unpack64(word("sums")).ok_or("it is damaged")?;
        Ok(Self {
            start,
            looks: [design("mech")?, design("rival")?],
            when: number("when").and_then(|when| u64::try_from(when).ok()).unwrap_or(0),
            downs: [down(0), down(1)],
            ticks: whole("ticks").ok().filter(|ticks| (1..=LONGEST).contains(ticks)).ok_or("it is damaged")?,
            mechs: whole("mechs").ok().filter(|mechs| (1..=64).contains(mechs)).ok_or("it is damaged")? as usize,
            inputs: Vec::new(),
            marks: Vec::new(),
            changes,
            sums: sums.chunks_exact(4).map(|sum| u32::from_le_bytes(sum.try_into().expect("four of them"))).collect(),
        })
    }

    /// For each tick what the game did, and then for each mech which parts of its input are others than in the tick before,
    /// and by how much.
    fn pack(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.inputs.len() * 4);
        let mut last = vec![Input::default(); self.mechs];
        for (inputs, marks) in self.inputs.chunks_exact(self.mechs).zip(&self.marks) {
            out.push(*marks);
            for (now, was) in inputs.iter().zip(&mut last) {
                let changed = [
                    now.move_right != was.move_right,
                    now.move_forward != was.move_forward,
                    now.yaw != was.yaw,
                    now.pitch != was.pitch,
                    now.buttons != was.buttons,
                ];
                out.push(changed.iter().enumerate().map(|(bit, changed)| u8::from(*changed) << bit).sum());
                if changed[0] {
                    out.push(now.move_right as u8);
                }
                if changed[1] {
                    out.push(now.move_forward as u8);
                }
                if changed[2] {
                    small(&mut out, now.yaw.wrapping_sub(was.yaw) as i16);
                }
                if changed[3] {
                    small(&mut out, now.pitch.wrapping_sub(was.pitch));
                }
                if changed[4] {
                    out.extend(now.buttons.0.to_le_bytes());
                }
                *was = *now;
            }
        }
        out
    }

    /// Nothing unless it is exactly as long as it says.
    fn unpack(&mut self, packed: &[u8]) -> Option<()> {
        let mut bytes = packed.iter().copied();
        let mut last = vec![Input::default(); self.mechs];
        // No more room than it can fill: two bytes are the least there is of a tick.
        self.inputs.reserve(packed.len().min(self.ticks as usize * self.mechs));
        for _ in 0..self.ticks {
            self.marks.push(bytes.next()?);
            for was in &mut last {
                let changed = bytes.next()?;
                let is = |bit: u8| changed & (1 << bit) != 0;
                if is(0) {
                    was.move_right = bytes.next()? as i8;
                }
                if is(1) {
                    was.move_forward = bytes.next()? as i8;
                }
                if is(2) {
                    was.yaw = was.yaw.wrapping_add(large(&mut bytes)? as u16);
                }
                if is(3) {
                    was.pitch = was.pitch.wrapping_add(large(&mut bytes)?);
                }
                if is(4) {
                    was.buttons = Buttons(u16::from_le_bytes([bytes.next()?, bytes.next()?]) & Buttons::ALL.0);
                }
                self.inputs.push(*was);
            }
        }
        bytes.next().is_none().then_some(())
    }
}

/// A turn takes one byte if it is small, and up to three.
fn small(out: &mut Vec<u8>, value: i16) {
    let mut left = ((value << 1) ^ (value >> 15)) as u16;
    while left >= 0x80 {
        out.push(left as u8 | 0x80);
        left >>= 7;
    }
    out.push(left as u8);
}

fn large(bytes: &mut impl Iterator<Item = u8>) -> Option<i16> {
    let mut all = 0_u32;
    for part in 0..3 {
        let byte = bytes.next()?;
        all |= u32::from(byte & 0x7f) << (part * 7);
        if byte < 0x80 {
            let all = u16::try_from(all).ok()?;
            return Some((all >> 1) as i16 ^ -((all & 1) as i16));
        }
    }
    None
}

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Bytes as letters, six bits in each, as everybody writes them.
fn pack64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let all = three.iter().enumerate().fold(0, |all, (at, byte)| all | u32::from(*byte) << (16 - at * 8));
        for at in 0..4 {
            out.push(if at <= three.len() { LETTERS[(all >> (18 - at * 6)) as usize & 63] as char } else { '=' });
        }
    }
    out
}

fn unpack64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut all, mut bits) = (0_u32, 0);
    for letter in text.trim_end_matches('=').bytes() {
        let six = match letter {
            b'A'..=b'Z' => letter - b'A',
            b'a'..=b'z' => letter - b'a' + 26,
            b'0'..=b'9' => letter - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        (all, bits) = (all << 6 | u32::from(six), bits + 6);
        if bits >= 8 {
            bits -= 8;
            out.push((all >> bits) as u8);
        }
    }
    Some(out)
}

/// The numbers of the rules, or only those that aren't as in `last`. Exactly as they are, which a fraction in text is not.
fn rules(tuning: &Tuning, last: Option<&Tuning>) -> toml::Table {
    let changed = Tuning::PARAMS.iter().filter(|param| last.is_none_or(|last| param.get(last) != param.get(tuning)));
    changed.map(|param| (param.name.into(), i64::from(param.get(tuning).to_bits()).into())).collect()
}

/// One that is new since then stays as it is, and one that is gone is left out: whether that matters is for the sums to say.
fn take_rules(tuning: &mut Tuning, rules: Option<&toml::Value>) {
    let Some(rules) = rules.and_then(toml::Value::as_table) else { return };
    for param in Tuning::PARAMS {
        if let Some(bits) = rules.get(param.name).and_then(toml::Value::as_integer).and_then(|bits| i32::try_from(bits).ok()) {
            param.set(tuning, Fp::from_bits(bits));
        }
    }
}

/// The size of a battle belongs to its name here.
fn fight_name(fight: Fight) -> String {
    match fight {
        Fight::Battle { full, light } => format!("battle {full}x{light}"),
        _ => fight.name().into(),
    }
}

fn fight_named(name: &str) -> Option<Fight> {
    if let Some(size) = name.strip_prefix("battle ") {
        return Fight::battle_of(size);
    }
    Fight::named(name).or_else(|| Fight::at(name).map(|(_, fight)| fight))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::controls::Controls;
    use crate::design::Designs;
    use crate::sim::{Happened, step};

    /// The same, as if a build with other rules had made it.
    pub fn of_another_build(tape: &Tape) -> Tape {
        Tape { sums: tape.sums.iter().map(|sum| sum ^ 1).collect(), ..tape.clone() }
    }

    /// A fight that a bot flies for the player, with somebody who changes what there is to change in the middle of it. `sees` is
    /// told how the world is after each tick.
    pub fn fought(sim: Sim, ticks: u32, mut sees: impl FnMut(&World)) -> Tape {
        let looks = [Design::find("kestrel").unwrap(), Design::find("juggernaut").unwrap()];
        let fight = sim.fight();
        let mut app = App::new();
        app.insert_resource(sim)
            .insert_resource(Designs::named(&looks.map(Some)))
            .insert_resource(Controls::new(true, false))
            .init_resource::<Recorder>()
            .add_message::<Happened>()
            .add_systems(Update, step);
        for tick in 0..ticks {
            let mut sim = app.world_mut().resource_mut::<Sim>();
            match tick {
                1 => sim.world.ruins.breaks = sim.place() == Place::Colony,
                500 => sim.set_level(Level::Easy),
                600 => sim.set_target(Target::Stands),
                700 => {
                    let on = sim.shown_rules().rewards_nerve();
                    sim.reward(!on);
                }
                900 => sim.rules().boost_speed += Fp::ONE,
                1_000 => sim.set_level(Level::Hard),
                _ => {}
            }
            app.update();
            sees(&app.world().resource::<Sim>().world);
        }
        let recorder = app.world().resource::<Recorder>();
        let tape = recorder.last().expect("it was written down");
        assert_eq!((tape.ticks, tape.start.fight), (ticks, fight));
        Arc::unwrap_or_clone(tape)
    }

    /// Nobody has much armor in it, so that it is not long before somebody goes down.
    pub fn a_short_fight() -> Sim {
        let mut tuning = crate::nerve::tuning(true);
        tuning.armor_max = Fp::from_num(600);
        let loadouts = ["kestrel", "juggernaut"].map(|name| Design::find(name).unwrap().loadout);
        Sim::new(Place::Colony, Fight::Duel, tuning, &loadouts)
    }

    pub fn a_fight(place: Place, fight: Fight) -> Sim {
        let loadouts = ["kestrel", "juggernaut"].map(|name| Design::find(name).unwrap().loadout);
        Sim::new(place, fight, crate::nerve::tuning(true), &loadouts)
    }

    /// Goes through the whole of a tape and says whether each tick ends like the one that was fought.
    fn plays_the_same(name: &str, sim: Sim, ticks: u32) {
        let mut fought_like = Vec::new();
        let tape = fought(sim, ticks, |world| fought_like.push(world.checksum()));
        let text = tape.write();
        let read = Tape::read(&text).unwrap_or_else(|why| panic!("{name}: {why}"));
        assert!(read == tape, "{name}: the file has all of it");
        let mut again = read.begin().unwrap_or_else(|| panic!("{name}: it begins"));
        for (tick, was) in fought_like.into_iter().enumerate() {
            read.tick(&mut again);
            assert_eq!(again.world.checksum(), was, "{name}: another fight at tick {tick}");
            assert!(read.agrees(&again.world), "{name}: its own sum at tick {tick}");
        }
    }

    #[test]
    fn every_kind_of_fight_comes_out_the_same_again() {
        std::thread::scope(|scope| {
            let go = |name: &'static str, sim: Sim, ticks: u32| {
                scope.spawn(move || plays_the_same(name, sim, ticks));
            };
            let duel = |place: Place| a_fight(place, Fight::Duel).at(Level::Hard);
            go("a duel", duel(Place::Colony), 60 * SECOND);
            go("a duel in space", duel(Place::Drift), 20 * SECOND);
            go("blades only", duel(Place::Colony).with_only_sabers(true), 40 * SECOND);
            go("practice", a_fight(Place::Shipfall, Fight::Practice).on(Target::Moves), 25 * SECOND);
            let battle = a_fight(Place::Colony, Fight::BATTLE).fielding(Army::Mixed).with_goals(true).at(Level::Normal);
            go("a battle that an ace comes to", battle.against(Some(Ace::Marrow), 1), 60 * SECOND);
            let mut flown = a_fight(Place::Colony, Fight::BATTLE).at(Level::Easy);
            flown.fly_in();
            go("a battle that begins in the air", flown, 20 * SECOND);
        });
    }

    #[test]
    fn a_fight_against_every_ace_comes_out_the_same_again() {
        std::thread::scope(|scope| {
            for (at, ace) in Ace::ALL.into_iter().enumerate() {
                scope.spawn(move || {
                    // Their own way to come and leave is a scene, in which nobody can be hurt.
                    let mut tuning = crate::nerve::tuning(true);
                    (tuning.acts_on, tuning.limb_on, tuning.grab_on) = (Fp::ONE, Fp::ONE, Fp::ONE);
                    let loadouts = ["gunsmith", "kestrel"].map(|name| Design::find(name).unwrap().loadout);
                    let duel = Sim::new(Place::Colony, Fight::Duel, tuning, &loadouts).at(Level::Hard);
                    plays_the_same(ace.id(), duel.against(Some(ace), at as u32 % 3), 40 * SECOND);
                });
            }
        });
        let hunt = &crate::campaign::HUNTS[0];
        let hunted = a_fight(hunt.place, Fight::Hunt(hunt.ace)).at(Level::Normal).against(None, 0);
        plays_the_same("a hunt", hunted, 30 * SECOND);
    }

    #[test]
    fn a_damaged_file_is_refused_and_never_played() {
        let tape = fought(a_fight(Place::Colony, Fight::Duel), 3 * SECOND, |_| {});
        let text = tape.write();
        for (from, to, says) in [
            ("form = 1", "form = 2", "newer version"),
            ("place = \"colony\"", "place = \"nowhere\"", "no such place"),
            ("fight = \"duel\"", "fight = \"landfall\"", "no such fight"),
            ("ticks = 180", "ticks = 181", "damaged"),
            ("ticks = 180", "ticks = 179", "damaged"),
            ("mechs = 2", "mechs = 3", "damaged"),
            (INPUTS, "\ninputs = \"*", "damaged"),
            ("[mech.parts]\n", "[mech.parts]\nhat = \"a_top_hat\"\n", "can't build"),
        ] {
            assert!(text.contains(from), "{from}");
            let why = Tape::read(&text.replacen(from, to, 1)).expect_err(to);
            assert!(why.contains(says), "{to}: {why}");
        }
        assert!(Tape::read("").is_err() && Tape::read("hello").is_err());
        // Cut off anywhere.
        for part in 1..40 {
            assert!(Tape::read(&text[..text.len() * part / 40]).is_err(), "{part}");
        }
        let head = Tape::read_head(&text).unwrap();
        assert!(head.start == tape.start && head.looks == tape.looks && head.ticks == 180 && head.inputs.is_empty());
    }

    #[test]
    fn three_minutes_take_little_room() {
        let tape = fought(a_fight(Place::Colony, Fight::Duel), 180 * SECOND, |_| {});
        let size = tape.write().len();
        assert!(size < 250_000, "{size}");
    }

    #[test]
    fn letters_say_the_same_as_the_bytes_that_they_are_made_of() {
        assert_eq!((pack64(b"Ma"), pack64(b"Man"), pack64(b"")), ("TWE=".into(), "TWFu".into(), String::new()));
        let bytes: Vec<u8> = (0..=255).chain(3..90).collect();
        for length in 0..bytes.len() {
            assert_eq!(unpack64(&pack64(&bytes[..length])).as_deref(), Some(&bytes[..length]));
        }
        for turn in [0, 1, -1, 63, -64, 64, 300, -300, 9_000, i16::MAX, i16::MIN] {
            let mut out = Vec::new();
            small(&mut out, turn);
            assert_eq!(large(&mut out.into_iter()), Some(turn));
        }
        assert_eq!(large(&mut [0xff, 0xff, 0x7f].into_iter()), None);
    }

    #[test]
    fn the_last_two_fights_are_there_and_nothing_that_cannot_be_played() {
        let sim = |fight| a_fight(Place::Colony, fight);
        let mut recorder = Recorder::default();
        let mut run = |mut sim: Sim, ticks: u32| {
            for _ in 0..ticks {
                let inputs = vec![Input::default(); sim.world.mechs.len()];
                recorder.before(&sim, &inputs, default);
                sim.world.step(&inputs);
                recorder.after(&sim, false, false);
            }
            recorder.all().map(|tape| tape.ticks).collect::<Vec<_>>()
        };
        assert_eq!(run(sim(Fight::Duel), 700), [700]);
        assert_eq!(run(sim(Fight::Practice), 30), [700], "that one has only just begun");
        assert_eq!(run(sim(Fight::Practice), 600), [600, 700], "and the one before was too short");
        assert_eq!(run(sim(Fight::Lesson), 600), [600]);
        // In the middle of one that nobody wrote down.
        let mut late = sim(Fight::Duel);
        late.world.step(&[Input::default(); 2]);
        assert_eq!(run(late, 600), [600]);
    }
}
