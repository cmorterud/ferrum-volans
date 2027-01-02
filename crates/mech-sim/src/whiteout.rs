//! The snowed-in city, and the bunker that nobody switched off: who waits under the snow, what hangs from the fronts, and
//! three shots that have to sit.
//!
//! The bunker has no armor to wear down. A shield is round it, and each of the three cracks that it takes is one single
//! shot of any weapon there is:
//! - The first only has to hit the right place: a bare patch runs over the shield where the heat goes in.
//! - The second has to come at the right time: an eye opens for a moment at the end of every breath that the shield takes.
//!   Whatever hits it while it is shut only feeds it, and it lets that go as a ring over the ground.
//! - The third is both. The bunker looks for the player with a light, holds it still, and fires along it. Only while it is
//!   held still can it be hit, right where the light comes from.
//!
//! What counts is where a shot ends, and not whose target it was. Nobody can lock on to any of it.

use crate::arena::Arena;
use crate::combat::touch;
use crate::fixtures::FixtureKind;
use crate::level::Level;
use crate::math::{Fp, FpWide, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, sqrt_wide, ticks, wide_mul, yaw_of};
use crate::mech::{Buttons, Input};
use crate::mission::{AWAY, Mission};
use crate::places::hearthside::{self, BUNKER, IN_THE_SQUARE, IN_THE_STREET, OVER_THE_SQUARE, REACHES, SHIELD};
use crate::world::{Checksum, EventKind, World};
use std::sync::Arc;

/// What it asks for, in this order.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// Up the street, over those who sleep there.
    Street,
    /// All round the square they get up at once.
    Square,
    /// Somebody else is still on guard.
    Guard,
    /// On toward the bunker, with the snow coming down from both sides.
    Run,
    /// The three shots.
    Patch,
    Eye,
    Light,
    /// It is off.
    Over,
}

/// What hangs from one of the fronts.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Shelf {
    /// The side of the street that it hangs on: -1 or 1.
    pub side: i32,
    pub at: Vec3Fp,
    /// The tick in which it broke off.
    pub broke: Option<u32>,
}

/// How the third shot goes: the light is out, looks for somebody, stands still, or burns.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gaze {
    Shut,
    Looks,
    Holds,
    Burns,
}

/// What there is to hit now.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub at: Vec3Fp,
    pub reach: Fp,
    /// Whether it counts now.
    pub open: bool,
    /// How much of the wait for that is over, 0 to 1, and how many ticks of it are left.
    pub ripe: Fp,
    pub opens_in: u16,
}

/// A ring that the shield lets go over the ground. Whoever is in the air is over it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Shiver {
    pub ticks: u16,
    caught: bool,
}

/// How it is going.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Whiteout {
    pub part: Part,
    /// The tick that began in.
    pub since: u32,
    pub shelves: Vec<Shelf>,
    /// How many of the three have hit.
    pub cracks: u8,
    /// The tick of the last one.
    pub cracked: Option<u32>,
    /// Where on the shield each of them hit.
    pub scars: [Vec3Fp; 3],
    /// How far the shield is into its breath, or the bunker into its look round.
    pub clock: u16,
    /// Which breath that is since the eye first opened. The eye isn't where it was in the one before.
    pub breath: u16,
    pub gaze: Gaze,
    pub shivers: Vec<Shiver>,
    /// Ticks for which nothing else counts as having fed it.
    sated: u16,
}

/// What it does that can be seen or heard.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Blizzard {
    /// This light mech gets up from under the snow.
    Wakes,
    /// What hangs there came loose, and then it is down.
    SnowBreaks {
        shelf: usize,
    },
    SnowLands {
        shelf: usize,
    },
    /// The eye is open.
    Opens {
        at: Vec3Fp,
    },
    /// It was hit while it was shut.
    Feeds {
        at: Vec3Fp,
    },
    /// A ring goes out from the shield.
    Shivers,
    /// The light was found and holds still.
    Holds {
        at: Vec3Fp,
    },
    /// One of the three has hit. The third is the last.
    Cracks {
        nth: u8,
        at: Vec3Fp,
    },
}

/// Ticks that the snow takes to come down.
pub const FALLS: u32 = 38;
/// How fast a ring goes out, how far, how thick it is and how high.
const SPREADS: Fp = fp_int(115);
const FAR: Fp = fp_int(420);
const THICK: Fp = fp_int(7);
const HIGH: Fp = fp_int(7);
/// Ticks of quiet after each crack.
pub const STUNNED: u32 = 110;
/// And before the first of them, so that whoever gets there can look at it.
const LOOKED_AT: u32 = 90;
/// Ticks in which the bare patch goes once round the shield, and how far on that is in its way up and down in each of them.
const ROUND: u16 = 512;
const WAVES: u16 = 384;
/// How long a breath is, up to the moment in which the eye opens.
pub const BREATH: u16 = 150;
/// The light is out for so long, and then looks for somebody for so long.
const RESTS: u16 = 75;
pub(crate) const LOOKS: u16 = 105;
pub(crate) const LIGHT_BURNS: u16 = 46;
/// How high over the ground the light comes from.
pub(crate) const LIGHT_UP: i32 = 30;
/// Where the eye opens, one after another: degrees to the right of the street and up.
const EYES: [(i32, i32); 6] = [(0, 24), (-38, 30), (34, 20), (10, 44), (-56, 22), (52, 34)];

/// A place on the shield: so many degrees to the right of where the street comes from, and so many up.
fn on_the_shield(right: Fp, up: Fp) -> Vec3Fp {
    let angle = |degrees: Fp| (wide_mul(degrees, fp_int(182)).to_num::<i64>()) as u16;
    let ((ahead, out), (flat, high)) = (cos_sin(angle(right)), cos_sin(angle(up)));
    let radius = fp_int(SHIELD);
    let flat = mul(radius, flat);
    BUNKER + Vec3Fp::up(mul(radius, high)).with_flat(Vec2Fp::new(mul(flat, out), mul(flat, ahead)))
}

/// How far along `way` a line from outside meets the shield.
fn meets_the_shield(from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
    let (off, radius) = (from - BUNKER, fp_int(SHIELD));
    let long = way.length();
    if long == 0 {
        return None;
    }
    let way = way.normalized();
    // From where the line is nearest to the middle, as far back as it is inside.
    let nearest = -off.wide_dot(way);
    let aside = off.length_squared() - nearest * nearest;
    let inside = wide_mul(radius, radius) - aside;
    if inside <= 0 {
        return None;
    }
    let half = FpWide::from(sqrt_wide(inside));
    // Whatever sets out from the shield itself is on its way out.
    if nearest + half < 1 {
        return None;
    }
    let enters = (nearest - half).max(FpWide::ZERO);
    (enters <= FpWide::from(long)).then(|| (enters / FpWide::from(long)).to_num())
}

impl Shelf {
    /// The middle of where its snow comes down, and how far that is to either side.
    fn lands(&self) -> (Vec2Fp, (Fp, Fp)) {
        let (over, along) = REACHES;
        let from_the_wall = self.at.flat() - Vec2Fp::new(fp_int(self.side * (over / 2 - 9)), Fp::ZERO);
        (from_the_wall, (fp_int(over) / 2, fp_int(along)))
    }

    /// Whether somebody at this place is under it.
    pub fn is_over(&self, at: Vec3Fp, room: Fp) -> bool {
        let (middle, (wide, long)) = self.lands();
        let off = at.flat() - middle;
        off.x.abs() < wide + room && off.z.abs() < long + room && at.y < self.at.y
    }

    /// Where its snow comes down.
    pub fn below(&self) -> Vec3Fp {
        Vec3Fp::ZERO.with_flat(self.lands().0)
    }
}

impl Shiver {
    /// How far from the middle of the bunker it is.
    pub fn radius(&self) -> Fp {
        fp_int(SHIELD) + per_tick(SPREADS) * i32::from(self.ticks)
    }

    /// How much of it is left.
    pub fn left(&self) -> Fp {
        (Fp::ONE - (self.radius() - fp_int(SHIELD)) / (FAR - fp_int(SHIELD))).max(Fp::ZERO)
    }
}

impl Whiteout {
    fn new() -> Self {
        Self {
            part: Part::Street,
            since: 0,
            shelves: hearthside::shelves().map(|(side, at)| Shelf { side, at, broke: None }).collect(),
            cracks: 0,
            cracked: None,
            scars: [Vec3Fp::ZERO; 3],
            clock: 0,
            breath: 0,
            gaze: Gaze::Shut,
            shivers: Vec::new(),
            sated: 0,
        }
    }

    /// Whether the shield is still there.
    pub fn is_shut(&self) -> bool {
        self.part != Part::Over
    }

    /// Where the bare patch is at this point of its way: once round the whole shield, up and down as it goes.
    fn patch(clock: u16) -> Vec3Fp {
        // It comes into sight on the left.
        let right = Fp::from_num(clock % ROUND) / i32::from(ROUND) * 360 - fp_int(120);
        let up = fp_int(26) + cos_sin(clock.wrapping_mul(WAVES)).1 * 12;
        on_the_shield(right, up)
    }

    /// Where the eye opens in this breath.
    fn eye(&self) -> Vec3Fp {
        let (right, up) = EYES[usize::from(self.breath) % EYES.len()];
        on_the_shield(fp_int(right), fp_int(up))
    }

    /// How long the eye stays open and the light stands still, in ticks: longer on the lower levels, and a little longer each
    /// time that nobody made it.
    fn window(&self, seconds: Fp, level: Level) -> u16 {
        let share = match level {
            Level::Easy => 140,
            Level::Normal => 100,
            Level::Hard => 80,
        };
        ticks(seconds * share / 100) + self.breath.min(6) * 4
    }

    pub(crate) fn first_touch(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
        self.is_shut().then(|| meets_the_shield(from, way)).flatten()
    }

    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { part, since, shelves, cracks, cracked, scars, clock, breath, gaze, shivers, sated } = self;
        sum.add((*part as i64) << 40 | (*gaze as i64) << 32 | i64::from(*since));
        for Shelf { broke, side: _, at: _ } in shelves {
            sum.add(broke.map_or(-1, i64::from));
        }
        for value in [u32::from(*cracks), cracked.unwrap_or(0), u32::from(*clock), u32::from(*breath), u32::from(*sated)] {
            sum.add(i64::from(value));
        }
        scars.iter().for_each(|scar| sum.vec3(*scar));
        for Shiver { ticks, caught } in shivers {
            sum.add(i64::from(*ticks) << 1 | i64::from(*caught));
        }
    }
}

impl World {
    /// How the city and its bunker are doing, if the mission is there.
    pub fn whiteout(&self) -> Option<&Whiteout> {
        self.mission.as_ref()?.whiteout.as_ref()
    }

    /// What of the bunker there is to hit now, if it is time for that.
    pub fn bunker_target(&self) -> Option<Target> {
        let mission = self.mission.as_ref().filter(|mission| mission.outcome.is_none())?;
        let storm = mission.whiteout.as_ref()?;
        if storm.cracked.is_some_and(|cracked| self.tick < cracked + STUNNED) {
            return None;
        }
        if storm.part == Part::Patch && self.tick < storm.since + LOOKED_AT {
            return None;
        }
        let reach = self.tuning.white_mark;
        let share = |of: u16, whole: u16| (Fp::from_num(of) / i32::from(whole)).min(Fp::ONE);
        match storm.part {
            Part::Patch => Some(Target { at: Whiteout::patch(storm.clock), reach, open: true, ripe: Fp::ONE, opens_in: 0 }),
            Part::Eye => {
                let (open, ripe) = (storm.clock >= BREATH, share(storm.clock, BREATH));
                Some(Target { at: storm.eye(), reach, open, ripe, opens_in: BREATH.saturating_sub(storm.clock) })
            }
            Part::Light if storm.gaze != Gaze::Shut => {
                let looked = storm.clock.saturating_sub(RESTS);
                let (ripe, opens_in) = (share(looked, LOOKS), (LOOKS + 1).saturating_sub(looked));
                Some(Target { at: self.light()?.1, reach, open: storm.gaze == Gaze::Holds, ripe, opens_in })
            }
            _ => None,
        }
    }

    /// Where that will be in so many ticks. Only the bare patch moves.
    pub(crate) fn bunker_target_in(&self, later: u16) -> Option<Vec3Fp> {
        let target = self.bunker_target()?;
        let storm = self.whiteout()?;
        Some(if storm.part == Part::Patch { Whiteout::patch((storm.clock + later) % ROUND) } else { target.at })
    }

    /// The bunker's light: which of the fixtures it is, and where it comes from.
    fn light(&self) -> Option<(usize, Vec3Fp)> {
        let found = self.fixtures().iter().enumerate().find(|(_, fixture)| fixture.kind == FixtureKind::Glare);
        found.map(|(index, fixture)| (index, fixture.muzzle()))
    }

    /// Whether the player's engines are still too cold for the afterburner: up to the square.
    pub fn is_iced(&self) -> bool {
        self.whiteout().is_some_and(|storm| storm.part == Part::Street)
    }

    /// What the player can do with iced engines.
    pub(crate) fn with_iced_engines(&self, input: Input) -> Input {
        if self.is_iced() { Input { buttons: input.buttons.without(Buttons::AFTERBURNER), ..input } } else { input }
    }

    /// How many got up round the square, and how many of them are left.
    pub fn left_in_the_square(&self) -> Option<(usize, usize)> {
        let battle = self.battle.as_ref().filter(|_| self.whiteout().is_some_and(|storm| storm.part == Part::Square))?;
        let all = battle.troops.iter().filter(|troop| troop.side == 1).skip(IN_THE_STREET).take(IN_THE_SQUARE);
        Some((IN_THE_SQUARE, all.filter(|troop| troop.alive()).count()))
    }

    /// What a hit comes to where somebody is only on guard, and what of its armor it can't take. Cinder in the snow and Vigil in
    /// the pens keep the player busy, and let them by before anything worse happens to either.
    pub(crate) fn on_guard(&self, victim: usize, by: usize, damage: Fp) -> Option<(Fp, Fp)> {
        let counts = match (self.whiteout(), self.deep()) {
            (Some(_), _) => self.tuning.white_guard,
            (_, Some(_)) => self.tuning.deep_guard,
            _ => return None,
        };
        let kept = self.rigs[1].body.armor_max / 4;
        match (victim, by) {
            (0, 1) => Some((mul(damage, counts / 100), Fp::ZERO)),
            (1, _) => Some((damage, kept.min(self.mechs[1].armor))),
            _ => None,
        }
    }

    /// Whether whoever is on guard has enough of it: they have lost so much, or it takes too long.
    pub(crate) fn has_got_past(&self, left: i32) -> bool {
        let Some(mission) = &self.mission else { return false };
        let since = self.tick - mission.since;
        let bored = if mission.deep.is_some() { self.tuning.deep_bored } else { self.tuning.white_bored };
        let here = since > 180 && !self.arrives(1);
        let rival = &self.mechs[1];
        let worn = !rival.alive() || rival.armor <= self.rigs[1].body.armor_max / 100 * left;
        here && worn || since > u32::from(ticks(bored))
    }

    /// Whether this part of it is done.
    pub(crate) fn weathered(&self, part: Part) -> bool {
        let cracks = self.whiteout().map_or(0, |storm| storm.cracks);
        match part {
            Part::Square => self.left_in_the_square().is_some_and(|(_, left)| left == 0),
            Part::Patch => cracks >= 1,
            Part::Eye => cracks >= 2,
            Part::Light => cracks >= 3,
            _ => false,
        }
    }

    /// Puts everybody where they were left, and lets the snow lie on them.
    pub(crate) fn begin_the_whiteout(&mut self) {
        let mission = self.mission.as_mut().expect("just made");
        mission.whiteout = Some(Whiteout::new());
        mission.fixtures.iter_mut().for_each(|fixture| fixture.shut = true);
        if let Some(battle) = &mut self.battle {
            for (index, troop) in battle.troops.iter_mut().filter(|troop| troop.side == 1).enumerate() {
                let (at, yaw) = hearthside::posts(index);
                troop.park(at, yaw);
            }
            battle.troops.iter_mut().filter(|troop| troop.side == 0).for_each(|troop| troop.down_ticks = AWAY);
        }
    }

    /// The next part of it begins.
    pub(crate) fn begin_in_the_storm(&mut self, part: Part) {
        let tick = self.tick;
        if part == Part::Run {
            // They were told to hold this street, and have done enough of that.
            self.withdraw(1);
        }
        let Some(mission) = &mut self.mission else { return };
        let Some(storm) = &mut mission.whiteout else { return };
        (storm.part, storm.since, storm.clock, storm.breath, storm.gaze) = (part, tick, 0, 0, Gaze::Shut);
        let kinds = mission.fixtures.iter_mut().enumerate();
        for (index, fixture) in kinds.filter(|(_, fixture)| fixture.standing()) {
            match fixture.kind {
                FixtureKind::Shelf => {
                    // Whoever is on guard is hot, and better under it than beside it.
                    fixture.shut = !(part == Part::Guard || part == Part::Square && index < OVER_THE_SQUARE);
                }
                FixtureKind::Glare => {}
                // For the last shot the bunker leaves it to nobody else.
                _ => fixture.shut = !matches!(part, Part::Patch | Part::Eye),
            }
        }
    }

    /// One tick of all that this mission has and others haven't, before anybody moves.
    pub(crate) fn snow_on(&mut self) {
        let Some(mut mission) = self.mission.take() else { return };
        let Some(mut storm) = mission.whiteout.take() else {
            self.mission = Some(mission);
            return;
        };
        let decided = mission.outcome.is_some();
        self.wake_the_snowed_in(&storm, mission.level, decided);
        let landed = self.let_the_snow_down(&mut storm, &mut mission);
        if !decided {
            self.breathe(&mut storm, &mut mission);
        }
        let struck = self.spread_shivers(&mut storm);
        mission.whiteout = Some(storm);
        self.mission = Some(mission);
        landed.into_iter().for_each(|shelf| self.bury(shelf));
        if let Some((damage, push)) = struck {
            self.tell(0, EventKind::Blasted { damage, by: 0 });
            self.hurt(0, 0, damage, self.tuning.gun_impact * 2, push);
            let mech = &mut self.mechs[0];
            (mech.velocity.y, mech.grounded) = (fp_int(24), false);
        }
    }

    /// Those who were left here get up when somebody comes by, or all round the square one group after the other.
    fn wake_the_snowed_in(&mut self, storm: &Whiteout, level: Level, decided: bool) {
        /// How near somebody gets, and how long it takes them to shake the snow off.
        const HEARS: Fp = fp_int(235);
        const RISES: u16 = 50;
        /// Ticks from the first group in the square to get up to the next, and before the first.
        const APART: u32 = 75;
        const FIRST: u32 = 60;
        let (tick, me, first) = (self.tick, self.mechs[0].position, self.mechs.len());
        let Some(battle) = &mut self.battle else { return };
        let mut woken = Vec::new();
        let troops = battle.troops.iter_mut().enumerate();
        for (place, (index, troop)) in troops.filter(|(_, troop)| troop.side == 1).enumerate() {
            // Nobody else comes here.
            troop.down_ticks = if troop.alive() { 0 } else { AWAY };
            if decided || !troop.alive() || !troop.sleeps() {
                continue;
            }
            let near = (troop.position - me).flat().length() < HEARS;
            let since = tick - storm.since;
            let wakes = if place < IN_THE_STREET {
                near
            } else if place < IN_THE_STREET + IN_THE_SQUARE {
                let group = (place - IN_THE_STREET) as u32 / 3;
                storm.part == Part::Square && since >= FIRST + group * APART
            } else {
                // One at the bunker for each so many ticks, and fewer of them for whoever wants it easy.
                let nth = (place - IN_THE_STREET - IN_THE_SQUARE) as u32;
                let most = match level {
                    Level::Easy => 2,
                    Level::Normal => 4,
                    Level::Hard => 5,
                };
                storm.part == Part::Patch && nth < most && since >= 30 + nth * 40
            };
            if wakes {
                troop.wake(RISES + (place % 3) as u16 * 9);
                // Those who stand under something don't come out from there.
                troop.stays = (IN_THE_STREET..IN_THE_STREET + IN_THE_SQUARE).contains(&place);
                woken.push(first + index);
            }
        }
        battle.troops.iter_mut().filter(|troop| troop.side == 0).for_each(|troop| troop.down_ticks = AWAY);
        woken.into_iter().for_each(|mech| self.tell(mech, EventKind::InTheStorm(Blizzard::Wakes)));
    }

    /// Breaks off what was shot at, and what the player passes under on the way to the bunker. Says what is down now.
    fn let_the_snow_down(&mut self, storm: &mut Whiteout, mission: &mut Mission) -> Vec<Shelf> {
        let (tick, me) = (self.tick, self.mechs[0].position);
        let mut landed = Vec::new();
        for (index, shelf) in storm.shelves.iter_mut().enumerate() {
            let fixture = &mut mission.fixtures[index];
            if let Some(broke) = shelf.broke {
                if tick == broke + FALLS {
                    landed.push((index, *shelf));
                }
                continue;
            }
            // On the left it comes down ahead of whoever is fast, and on the right right behind them.
            let ahead = if shelf.side < 0 { 130 } else { 14 };
            let passed = storm.part == Part::Run && index >= OVER_THE_SQUARE && me.z < shelf.at.z + fp_int(ahead);
            // And all that is left of it comes down with the shield.
            let shaken = storm.part == Part::Over && tick > storm.since + 40 + index as u32 * 7;
            if passed || shaken || !fixture.standing() {
                shelf.broke = Some(tick);
                (fixture.armor, fixture.shut) = (Fp::ZERO, true);
                self.tell(0, EventKind::InTheStorm(Blizzard::SnowBreaks { shelf: index }));
            }
        }
        for (shelf, _) in &landed {
            self.tell(0, EventKind::InTheStorm(Blizzard::SnowLands { shelf: *shelf }));
        }
        landed.into_iter().map(|(_, shelf)| shelf).collect()
    }

    /// Whoever is under it when it comes down is under it.
    fn bury(&mut self, shelf: Shelf) {
        for victim in 0..self.first_fixture() {
            let unit = self.unit(victim);
            // It is soon as high as a light mech, and no higher.
            if !unit.alive || unit.position.y > 24 || !shelf.is_over(unit.position, unit.size.radius) {
                continue;
            }
            let over = self.mission.as_ref().is_some_and(|mission| mission.outcome.is_some());
            let damage = match victim {
                0 => self.tuning.white_slide,
                _ if self.is_mech(victim) => self.tuning.white_cools,
                _ => fp_int(2_000),
            };
            if over && self.is_mech(victim) {
                continue;
            }
            self.tell(victim, EventKind::Blasted { damage, by: 0 });
            let push = Vec2Fp::new(fp_int(-shelf.side * 30), Fp::ZERO);
            // It puts a fire out, and nobody goes on through that.
            let stops = if victim > 0 { fp_int(2_000) } else { Fp::ZERO };
            self.hurt(victim, 0, damage, stops, push);
        }
    }

    /// The bunker's own time: the patch goes round, the eye opens and shuts, and the light looks for the player.
    fn breathe(&mut self, storm: &mut Whiteout, mission: &mut Mission) {
        storm.sated = storm.sated.saturating_sub(1);
        if storm.part < Part::Patch || storm.cracked.is_some_and(|cracked| self.tick < cracked + STUNNED) {
            return;
        }
        storm.clock += 1;
        match storm.part {
            Part::Patch => storm.clock %= ROUND,
            Part::Eye => {
                if storm.clock == BREATH {
                    self.tell(0, EventKind::InTheStorm(Blizzard::Opens { at: storm.eye() }));
                }
                if storm.clock >= BREATH + storm.window(self.tuning.white_eye, mission.level) {
                    (storm.clock, storm.breath) = (0, storm.breath + 1);
                    self.shiver(storm);
                }
            }
            Part::Light => self.look_for_somebody(storm, mission),
            _ => {}
        }
    }

    fn shiver(&mut self, storm: &mut Whiteout) {
        storm.shivers.push(Shiver { ticks: 0, caught: false });
        self.tell(0, EventKind::InTheStorm(Blizzard::Shivers));
    }

    /// The light comes from wherever on the shield is nearest to the player until it holds still.
    fn look_for_somebody(&mut self, storm: &mut Whiteout, mission: &mut Mission) {
        let target = self.unit(0);
        let holds = storm.window(self.tuning.white_holds, mission.level);
        let Some(light) = mission.fixtures.iter_mut().find(|fixture| fixture.kind == FixtureKind::Glare) else { return };
        let was = storm.gaze;
        let since = storm.clock.saturating_sub(RESTS);
        storm.gaze = match since {
            0 => Gaze::Shut,
            _ if since <= LOOKS => Gaze::Looks,
            _ if since <= LOOKS + holds => Gaze::Holds,
            _ if since <= LOOKS + holds + LIGHT_BURNS => Gaze::Burns,
            _ => {
                (storm.clock, storm.breath) = (0, storm.breath + 1);
                Gaze::Shut
            }
        };
        if storm.gaze <= Gaze::Looks {
            let way = (target.position - BUNKER).flat();
            let way = if way == Vec2Fp::ZERO { Vec2Fp::new(Fp::ZERO, Fp::ONE) } else { way.normalized() };
            let high = fp_int(LIGHT_UP);
            let radius = fp_int(SHIELD);
            let out = sqrt_wide(wide_mul(radius, radius) - wide_mul(high, high)) + Fp::ONE;
            let foot = Vec3Fp::up(high) - (light.muzzle() - light.position);
            light.position = foot.with_flat(BUNKER.flat() + way.scaled(out));
            light.yaw = yaw_of(way);
        }
        if was == Gaze::Shut && storm.gaze == Gaze::Looks {
            light.look_at(&target, holds, &self.tuning);
        }
        let at = light.muzzle();
        if was == Gaze::Looks && storm.gaze == Gaze::Holds {
            self.tell(0, EventKind::InTheStorm(Blizzard::Holds { at }));
        }
    }

    /// Moves the rings on, and says what one of them does to the player.
    fn spread_shivers(&mut self, storm: &mut Whiteout) -> Option<(Fp, Vec2Fp)> {
        let mech = &self.mechs[0];
        let off = mech.position - BUNKER;
        let mut struck = None;
        for shiver in &mut storm.shivers {
            shiver.ticks += 1;
            let near = (off.flat().length() - shiver.radius()).abs() < THICK && off.y < HIGH;
            if near && mech.alive() && !shiver.caught && storm.part != Part::Over {
                shiver.caught = true;
                let share = Fp::ONE / 2 + shiver.left() / 2;
                struck = Some((mul(self.tuning.white_ring, share), off.flat().normalized().scaled(fp_int(45))));
            }
        }
        storm.shivers.retain(|shiver| shiver.radius() < FAR);
        struck
    }

    /// Where the player's shots ended in this tick, each with how far round that it reaches.
    pub(crate) fn where_shots_ended(&self, mark: Vec3Fp, reach: Fp) -> bool {
        // For what goes along a line it is the whole of that.
        let on_the_line = |from: Vec3Fp, to: Vec3Fp, wide: Fp| {
            let size = crate::units::Size { radius: reach, height: reach * 2, middle: reach };
            touch(from - (mark - Vec3Fp::up(reach)), to - from, size, wide).is_some()
        };
        let near = |at: Vec3Fp, wide: Fp| (at - mark).length() < reach + wide;
        let told = self.events.iter().filter(|event| event.mech == 0).any(|event| match event.kind {
            EventKind::Burst { weapon, at, .. } => near(at, weapon.radius().min(fp_int(6))),
            EventKind::Pierced { from, to, .. } | EventKind::Needled { from, to, .. } | EventKind::Arced { from, to, .. } => {
                on_the_line(from, to, fp_int(2))
            }
            EventKind::Hammered { at, direction, reach } | EventKind::Reaped { at, direction, reach, .. } => {
                on_the_line(at, at + direction.scaled(reach), fp_int(8))
            }
            EventKind::Stung { to, .. } => near(to, fp_int(3)),
            EventKind::BladeSwung { .. } => near(self.mechs[0].middle(), fp_int(24)),
            _ => false,
        });
        told || self.beams.iter().any(|beam| beam.owner == 0 && near(beam.to, fp_int(4)))
    }

    /// Sees whether a shot of the player's sits. After everybody has fired.
    pub(crate) fn see_what_sits(&mut self) {
        let Some(target) = self.bunker_target() else { return };
        if !self.mechs[0].alive() || !self.where_shots_ended(target.at, self.tuning.white_mark) {
            return;
        }
        let tick = self.tick;
        let Some(storm) = self.mission.as_mut().and_then(|mission| mission.whiteout.as_mut()) else { return };
        if target.open {
            let nth = storm.cracks + 1;
            storm.scars[usize::from(storm.cracks)] = target.at;
            (storm.cracks, storm.cracked) = (nth, Some(tick));
            storm.shivers.clear();
            self.tell(0, EventKind::InTheStorm(Blizzard::Cracks { nth, at: target.at }));
            return;
        }
        /// It takes in no more than one of these at a time, however many a gatling gun sends it. Whoever was only a moment too
        /// early isn't punished for it.
        const SATED: u16 = 70;
        const EARLY: u16 = 14;
        if storm.part == Part::Eye && storm.sated == 0 && storm.clock + EARLY < BREATH {
            storm.sated = SATED;
            // It starts its breath over.
            storm.clock = 0;
            let mut storm = storm.clone();
            self.tell(0, EventKind::InTheStorm(Blizzard::Feeds { at: target.at }));
            self.shiver(&mut storm);
            self.mission.as_mut().expect("there is one").whiteout = Some(storm);
        }
    }

    /// The bunker is off: its shield is gone, and everybody who still listened to it stands down.
    pub(crate) fn switch_it_off(&mut self) {
        self.begin_in_the_storm(Part::Over);
        let Some(mission) = &mut self.mission else { return };
        mission.fixtures.iter_mut().filter(|fixture| fixture.kind != FixtureKind::Shelf).for_each(|fixture| fixture.go_dark());
        mission.rays.clear();
        if let Some(battle) = &mut self.battle {
            for troop in battle.troops.iter_mut().filter(|troop| troop.side == 1 && troop.alive()) {
                troop.park(troop.position, troop.yaw);
            }
        }
        // Where the steps to it were is open ground now.
        self.arena = Arc::new(Arena::clone(&self.arena).with_changed(&hearthside::steps(), &[], false));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_meets_the_shield_where_it_is() {
        let far = BUNKER + Vec3Fp::ints(0, 20, 500);
        let share = meets_the_shield(far, Vec3Fp::ints(0, 0, -1_000)).unwrap();
        let at = far + Vec3Fp::ints(0, 0, -1_000).scaled(share);
        assert!(((at - BUNKER).length() - fp_int(SHIELD)).abs() < 1, "{at:?}");
        assert_eq!(meets_the_shield(far, Vec3Fp::ints(0, 0, 1_000)), None, "away from it");
        assert_eq!(meets_the_shield(far, Vec3Fp::ints(0, 0, -400)), None, "too short");
        assert_eq!(meets_the_shield(far, Vec3Fp::ints(300, 0, -500)), None, "past it");
        let out = on_the_shield(fp_int(20), fp_int(30));
        assert_eq!(meets_the_shield(out + Vec3Fp::ints(0, 1, 1), Vec3Fp::ints(60, 40, 160)), None, "from the shield itself");
    }

    #[test]
    fn the_bare_patch_goes_all_the_way_round_on_the_shield() {
        for clock in 0..ROUND {
            let at = Whiteout::patch(clock);
            assert!(((at - BUNKER).length() - fp_int(SHIELD)).abs() < 1, "{clock}: {at:?}");
            assert!(at.y > 10, "{clock}: {at:?}");
            // It never jumps, not even where it begins again.
            assert!((Whiteout::patch((clock + 1) % ROUND) - at).length() < 2, "{clock}");
        }
    }

    #[test]
    fn the_steps_stay_under_the_shield() {
        for step in hearthside::steps() {
            for (x, z) in [(step.min.x, step.min.z), (step.max.x, step.max.z), (step.min.x, step.max.z)] {
                let corner = Vec3Fp { x, y: step.max.y, z };
                assert!((corner - BUNKER).length() < SHIELD, "{step:?}");
            }
        }
    }
}
