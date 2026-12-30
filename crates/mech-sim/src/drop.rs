//! A drop from orbit: down through the flak in a shell that burns, out of it just over the ground, and into a
//! garrison that is still asleep.
//!
//! In the shell a mech does nothing but steer. What is shot at it goes off at a height that it is about to pass, and
//! each burst can be seen there well before that. So getting through is finding the gap in time. Pieces of other
//! shells that were hit are in the way by the same rule.
//!
//! Down there everybody on the other side is parked. Once the alarm is on they wake up row by row, the one farthest
//! from the player first. Whoever is destroyed stays destroyed. Only the carrier has a crew of its own, who jump off its back
//! once its engines run: without them nobody would be near while those are shot at.

use crate::fixtures::FixtureKind;
use crate::level::Level;
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, ticks, turn_toward, yaw_of};
use crate::mech::{self, Buttons, Input, Mount, stick_direction};
use crate::mission::{Mission, Objective};
use crate::places::cantonment::{self, ROW, SECTIONS, TARGET};
use crate::troops::{Troop, roll};
use crate::world::{Checksum, EventKind, World};

/// What happens on such a mission, for effects and sound.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Moment {
    /// This went off, or by, at its place.
    Went(Flak),
    /// One of the shells that fall beside the player's was hit, at the side where its pieces come from.
    ShellLost {
        at: Vec3Fp,
    },
    /// The mech is out of its shell. `well` is late, and that is what counts.
    BrokeOut {
        well: bool,
    },
    /// Its shell struck the ground, and wrecked what stood within `reach`.
    ShellStruck {
        at: Vec3Fp,
        reach: Fp,
    },
    Alarm,
    /// This light mech begins to get up.
    Wakes,
    /// The carrier starts its engines, then it goes, and then it comes down again.
    CarrierStarts,
    CarrierLifts,
    CarrierDown {
        at: Vec3Fp,
    },
}

/// Something in the way of whoever falls.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Flak {
    /// A piece of somebody else's shell, and not a burst.
    pub piece: bool,
    pub at: Vec3Fp,
    pub reach: Fp,
    /// The tick that it goes off in, which is when a mech that falls is at its height.
    pub due: u32,
    /// And the one that it could first be seen in.
    pub born: u32,
}

/// Where the player is on the way.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Ride {
    InTheShell,
    /// Out of it, and not down yet.
    Out,
    Down,
}

/// How a drop is going.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drop {
    pub ride: Ride,
    pub flak: Vec<Flak>,
    /// How many of [`WAVES`] have been ordered.
    waves: usize,
    /// Ticks until it can jerk to the side again.
    pub(crate) jerk: u16,
    /// The empty shell on its way down, and how fast it is.
    pub shell: Option<(Vec3Fp, Vec3Fp)>,
    /// It was left late enough to come down harder.
    pub well: bool,
    /// The ticks that all of this happened in.
    pub broke: Option<u32>,
    pub struck: Option<u32>,
    pub alarm: Option<u32>,
    pub starts: Option<u32>,
    pub lifts: Option<u32>,
    pub crashed: Option<u32>,
}

/// What is shot at whoever falls.
#[derive(Copy, Clone, Debug)]
enum Wave {
    /// One burst right where they are going.
    Shot,
    /// A wall of them with one gap.
    Wall,
    /// Two rings, with room in the middle.
    Ring,
    /// One row after another from one side to the other. The way out is back where it came from.
    Sweep,
    /// Pieces of a shell.
    Wreck,
}

/// What comes, and when it is ordered, in tenths of a second. Then come the clouds, and after them the guns of the
/// base itself.
const WAVES: &[(u32, Wave)] = &[
    (35, Wave::Shot),
    (44, Wave::Shot),
    (53, Wave::Shot),
    (70, Wave::Wall),
    (98, Wave::Ring),
    (120, Wave::Shot),
    (127, Wave::Shot),
    (134, Wave::Shot),
    (155, Wave::Wreck),
    (187, Wave::Wall),
    (217, Wave::Sweep),
    (246, Wave::Shot),
    (252, Wave::Shot),
    (258, Wave::Shot),
    (272, Wave::Wall),
    (325, Wave::Shot),
    (331, Wave::Shot),
    (337, Wave::Shot),
    (343, Wave::Shot),
    (352, Wave::Ring),
    (366, Wave::Shot),
    (372, Wave::Shot),
];

/// Where it begins, over the target.
const TOP: i32 = 9_600;
/// Metres over the ground where the way out of the shell opens, and where it opens by itself.
pub(crate) const OPENS: i32 = 430;
const LAST: i32 = 95;
/// Whoever waits until here has done it well.
const LATE: i32 = 215;
/// How fast it falls, high up and near the ground.
const FAST: (i32, i32) = (240, 200);
/// How fast it goes to the side, how fast it gets to that, and how fast a jerk is.
const STEERS: Fp = fp_int(110);
const GAINS: Fp = fp_int(330);
const JERKS: Fp = fp_int(230);
/// Ticks from one jerk to the next.
const RESTS: u16 = 50;
/// As far as it gets from the line down to the target.
const STRAYS: Fp = fp_int(380);

/// From one burst of a wall to the next, and how far each reaches.
const APART: i32 = 64;
const REACH: Fp = fp_int(34);
/// How wide a gap is, from its middle to the nearest burst.
const GAP: i32 = 78;

/// Ticks that a light mech takes to get up, each a little later than the one beside it, and from the alarm until the
/// first row does.
pub(crate) const RISES: u16 = 110;
const LATER: u16 = 14;
const STIRS: u32 = 210;
/// And from when the shell struck until whoever hovers over all that counts as down.
const HOVERS: u32 = 180;
/// Friends who land with the player, and ticks from one to the next.
const FRIENDS: usize = 6;
/// So many ticks after it lifted off the carrier is down again, that far behind its pad.
pub const FLIES: u32 = 510;
pub const COMES_DOWN: Vec3Fp = Vec3Fp::ints(-50, 0, -1_240);
/// How long a light mech is told to stay away for, again and again.
const AWAY: u16 = 600;

/// How fast a shell falls at a height.
fn falls(height: Fp) -> Fp {
    fp_int(FAST.1) + ((height - fp_int(2_400)) / 15).clamp(Fp::ZERO, fp_int(FAST.0 - FAST.1))
}

impl Drop {
    pub(crate) fn new() -> Self {
        Self {
            ride: Ride::InTheShell,
            flak: Vec::new(),
            waves: 0,
            jerk: 0,
            shell: None,
            well: false,
            broke: None,
            struck: None,
            alarm: None,
            starts: None,
            lifts: None,
            crashed: None,
        }
    }

    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { ride, flak, waves, jerk, shell, well, broke, struck, alarm, starts, lifts, crashed } = self;
        for value in [*ride as i64, *waves as i64, i64::from(*jerk), i64::from(*well)] {
            sum.add(value);
        }
        for Flak { piece, at, reach, due, born: _ } in flak {
            sum.add(i64::from(*due) << 1 | i64::from(*piece));
            sum.vec3(*at);
            sum.fp(*reach);
        }
        if let Some((at, velocity)) = shell {
            sum.vec3(*at);
            sum.vec3(*velocity);
        }
        for tick in [broke, struck, alarm, starts, lifts, crashed] {
            sum.add(tick.map_or(-1, i64::from));
        }
    }
}

impl World {
    /// How the drop is going, if the mission is one.
    pub fn drop(&self) -> Option<&Drop> {
        self.mission.as_ref()?.drop.as_ref()
    }

    fn drop_mut(&mut self) -> Option<&mut Drop> {
        self.mission.as_mut()?.drop.as_mut()
    }

    /// Whether the player's mech is still in its shell.
    pub fn in_the_shell(&self) -> bool {
        self.drop().is_some_and(|drop| drop.ride == Ride::InTheShell) && self.mechs[0].alive()
    }

    /// Whether the shell can be left now.
    pub fn can_break_out(&self) -> bool {
        self.in_the_shell() && self.mechs[0].position.y <= OPENS
    }

    /// How many of the parked mechs have to be wrecked, and how many of those are left.
    pub fn parked_left(&self) -> Option<(usize, usize)> {
        let Objective::Wreck(need) = self.mission.as_ref()?.goal()?.objective else { return None };
        let troops = &self.battle.as_ref()?.troops;
        let gone = troops.iter().filter(|troop| troop.side == 1 && !troop.alive()).count();
        Some((need, need.saturating_sub(gone)))
    }

    /// Puts everybody where they are when it begins.
    pub(crate) fn begin_the_drop(&mut self) {
        let mission = self.mission.as_mut().expect("just made");
        mission.drop = Some(Drop::new());
        mission.fixtures.iter_mut().for_each(|fixture| fixture.shut = true);
        let mech = &mut self.mechs[0];
        (mech.position, mech.grounded) = (TARGET + Vec3Fp::up(fp_int(TOP)), false);
        mech.velocity = Vec3Fp::up(-fp_int(FAST.0));
        if let Some(battle) = &mut self.battle {
            for (index, troop) in battle.troops.iter_mut().filter(|troop| troop.side == 1).enumerate() {
                let (at, yaw) = cantonment::parked(index);
                troop.park(at, yaw);
            }
            battle.troops.iter_mut().filter(|troop| troop.side == 0).for_each(|troop| troop.down_ticks = AWAY);
        }
    }

    /// What everybody is told to do, if the player can't do any of it: nothing in the shell answers but its steering.
    pub(crate) fn shut_in(&self, inputs: &[Input]) -> Option<Vec<Input>> {
        self.in_the_shell().then(|| {
            let mut inputs = inputs.to_vec();
            inputs[0] = Input { buttons: Buttons::default(), move_right: 0, move_forward: 0, ..inputs[0] };
            inputs
        })
    }

    /// One tick of the way down, steered like this.
    pub(crate) fn ride_down(&mut self, input: Input) {
        let height = self.mechs[0].position.y;
        let stick = stick_direction(input);
        let mech = &mut self.mechs[0];
        let pressed = |button| input.buttons.has(button) && !mech.held.has(button);
        let jerks = pressed(Buttons::QUICK_BOOST);
        let leaves = [Buttons::JUMP, Buttons::QUICK_BOOST, Buttons::AFTERBURNER, Buttons::RIGHT_HAND, Buttons::LEFT_HAND]
            .into_iter()
            .any(pressed);
        mech.held = input.buttons;
        (mech.aim_yaw, mech.aim_pitch) = (input.yaw, input.pitch);
        mech.body_yaw = turn_toward(mech.body_yaw, input.yaw, 300);
        let mut across = mech.velocity.flat().approach(stick.scaled(STEERS), per_tick(GAINS));
        let Some(drop) = self.mission.as_mut().and_then(|mission| mission.drop.as_mut()) else { return };
        drop.jerk = drop.jerk.saturating_sub(1);
        let mut jerked = None;
        if jerks && drop.jerk == 0 && stick != Vec2Fp::ZERO && height > OPENS {
            let way = stick.normalized();
            (drop.jerk, across, jerked) = (RESTS, way.scaled(JERKS), Some(way));
        }
        let speed = falls(height);
        let mut at = mech.position + Vec3Fp::up(-per_tick(speed)).with_flat(across.scaled(per_tick(Fp::ONE)));
        // It is steered less and less the nearer it is, and in the end it gets where it was sent.
        let most = STRAYS.min(height / 5);
        let off = at.flat() - TARGET.flat();
        if off.length() > most {
            at = at.with_flat(TARGET.flat() + off.normalized().scaled(most));
        }
        across = (at - mech.position).flat().scaled(fp_int(60));
        mech.position = at;
        mech.velocity = Vec3Fp::up(-speed).with_flat(across);
        mech.grounded = false;
        if let Some(direction) = jerked {
            self.tell(0, EventKind::QuickBoost { direction });
        }
        if at.y <= OPENS && leaves || at.y <= LAST {
            self.break_out();
        }
    }

    /// The shell comes apart round the mech, and goes on without it.
    fn break_out(&mut self) {
        /// How fast the mech still is. Its own weight does the rest.
        const LEFT: Fp = fp_int(-70);
        let tick = self.tick;
        let (at, velocity) = (self.mechs[0].position, self.mechs[0].velocity);
        let well = at.y <= LATE && at.y > LAST;
        let Some(drop) = self.drop_mut() else { return };
        (drop.ride, drop.broke, drop.well) = (Ride::Out, Some(tick), well);
        drop.shell = Some((at, velocity));
        drop.flak.clear();
        let full = self.rigs[0].body.energy_max;
        let mech = &mut self.mechs[0];
        mech.velocity = Vec3Fp::up(LEFT).with_flat(velocity.flat().scaled(Fp::lit("0.4")));
        mech.energy = full;
        if well && self.rewards_nerve() {
            self.mechs[0].nerve.charge = Fp::ONE;
            self.tell(0, EventKind::NerveFull);
        }
        self.tell(0, EventKind::OnTheDrop(Moment::BrokeOut { well }));
    }

    /// One tick of all that a drop has and other missions haven't.
    pub(crate) fn go_down(&mut self) {
        let Some(mut mission) = self.mission.take() else { return };
        let Some(mut drop) = mission.drop.take() else {
            self.mission = Some(mission);
            return;
        };
        if mission.outcome.is_none() && self.mechs[0].alive() {
            self.shoot_flak(&mut mission, &mut drop);
        }
        let near = self.pass_flak(&mut drop);
        let landed = drop.shell.and_then(|(at, velocity)| {
            let next = at + velocity.per_tick();
            drop.shell = (next.y > 0).then_some((next, velocity));
            (next.y <= 0).then_some(Vec3Fp { y: Fp::ZERO, ..next })
        });
        let well = drop.well;
        if landed.is_some() {
            drop.struck = Some(self.tick);
        }
        // A roof is as good as the ground, and whoever would rather stay in the air is there soon enough.
        let mech = &self.mechs[0];
        let there = |struck: u32| mech.grounded || mech.position.y < 14 || self.tick >= struck + HOVERS;
        if drop.ride == Ride::Out && drop.struck.is_some_and(there) {
            drop.ride = Ride::Down;
        }
        self.wake_them(&mission, &mut drop);
        let gone = self.fly_the_carrier(&mut mission, &mut drop);
        self.send_the_crew(&mission, &drop);
        mission.drop = Some(drop);
        self.mission = Some(mission);
        for (flak, missed) in near {
            self.meet(flak, missed);
        }
        if let Some(at) = landed {
            self.shell_lands(at, well);
        }
        for section in gone {
            self.take_away(section);
        }
        self.keep_off_the_guns();
    }

    /// Orders the next wave when it is time.
    fn shoot_flak(&mut self, mission: &mut Mission, drop: &mut Drop) {
        let Some(&(when, wave)) = WAVES.get(drop.waves).filter(|_| drop.ride == Ride::InTheShell) else { return };
        if self.tick < when * 6 {
            return;
        }
        drop.waves += 1;
        let warned = match mission.level {
            Level::Easy => self.tuning.flak_warning + self.tuning.flak_warning / 5,
            Level::Normal => self.tuning.flak_warning,
            Level::Hard => self.tuning.flak_warning - self.tuning.flak_warning / 6,
        };
        let (tick, warned) = (self.tick, u32::from(ticks(warned)));
        let mech = &self.mechs[0];
        let height = |after: u32| (0..after).fold(mech.position.y, |at, _| at - per_tick(falls(at)));
        let dice = &mut mission.dice;
        let mut chance = |of: i32| i32::from(roll(dice)) % of;
        // Right where it is going, and never where it couldn't get out of it.
        let seconds = if matches!(wave, Wave::Shot) { Fp::from_num(warned) / 60 * 2 / 3 } else { Fp::lit("0.45") };
        let middle = mech.position.flat() + mech.velocity.flat().scaled(seconds);
        let from_target = middle - TARGET.flat();
        let middle = if from_target.length() > STRAYS { TARGET.flat() + from_target.normalized().scaled(STRAYS) } else { middle };
        let mut put = |off: Vec2Fp, later: u32, piece: bool, reach: Fp| {
            let after = warned + later;
            let at = Vec3Fp::up(height(after)).with_flat(middle + off);
            // There is nothing to burst under the last of the way.
            if at.y > OPENS + 60 {
                drop.flak.push(Flak { piece, at, reach, due: tick + after, born: tick });
            }
        };
        // Toward the target if it is a long way off that.
        let inward = (from_target.length() > 200).then(|| i32::from(yaw_of(-from_target)));
        let toward = |turn: i32| {
            let turn = inward.map_or(turn, |inward| inward + (turn - 0x8000) / 4);
            mech::forward(turn as u16)
        };
        let hexes = |rings: i32| {
            (-rings..=rings).flat_map(move |row| (-rings..=rings).map(move |place| (row, place))).filter_map(
                move |(row, place)| {
                    let along = fp_int(place * APART) + fp_int(row * APART) / 2;
                    let off = Vec2Fp::new(along, mul(fp_int(row * APART), Fp::lit("0.866")));
                    ((row + place).abs() <= rings).then_some(off)
                },
            )
        };
        match wave {
            Wave::Shot => put(Vec2Fp::ZERO, 0, false, REACH + fp_int(6)),
            Wave::Wall => {
                let gap = toward(chance(0x1_0000)).scaled(fp_int(92 + chance(44)));
                for off in hexes(3).filter(|off| (*off - gap).length() > GAP) {
                    put(off, 0, false, REACH);
                }
            }
            Wave::Ring => {
                for (radius, many) in [(80, 9), (142, 15)] {
                    for index in 0..many {
                        let (cos, sin) = cos_sin((index * 0x1_0000 / many) as u16);
                        put(Vec2Fp::new(cos, sin).scaled(fp_int(radius)), 0, false, REACH);
                    }
                }
            }
            Wave::Sweep => {
                let way = mech::forward(chance(0x1_0000) as u16);
                let side = Vec2Fp::new(-way.z, way.x);
                for row in -2..=2 {
                    for place in -3..=3 {
                        let off = way.scaled(fp_int(row * APART)) + side.scaled(fp_int(place * 60));
                        put(off, ((row + 2) * 15) as u32, false, REACH);
                    }
                }
            }
            Wave::Wreck => {
                for index in 0..8 {
                    let far = fp_int(if index == 0 { 8 } else { 50 + chance(130) });
                    let (cos, sin) = cos_sin((index * 0x2492 + chance(0x1800)) as u16);
                    put(Vec2Fp::new(cos, sin).scaled(far), (chance(70) + 10) as u32, true, fp_int(22 + chance(10)));
                }
                let lost = mech.position + Vec3Fp::up(fp_int(-160)).with_flat(toward(chance(0x1_0000)).scaled(fp_int(-150)));
                self.tell(0, EventKind::OnTheDrop(Moment::ShellLost { at: lost }));
            }
        }
    }

    /// What goes off now, and by how far each of it misses the player.
    fn pass_flak(&mut self, drop: &mut Drop) -> Vec<(Flak, Fp)> {
        let tick = self.tick;
        let at = self.mechs[0].middle();
        let falls = drop.ride == Ride::InTheShell && self.mechs[0].alive();
        let went: Vec<Flak> = drop.flak.iter().filter(|flak| flak.due <= tick).copied().collect();
        drop.flak.retain(|flak| flak.due > tick);
        went.iter().for_each(|flak| self.tell(0, EventKind::OnTheDrop(Moment::Went(*flak))));
        // By the way to the side only: it is at that height now, whatever a tick more or less makes of it.
        let missed = |flak: &Flak| (flak.at - at).flat().length() - flak.reach - mech::RADIUS;
        went.iter().filter(|_| falls).map(|flak| (*flak, missed(flak))).collect()
    }

    /// Hurts the player with it, or lets them know how near it was.
    fn meet(&mut self, flak: Flak, missed: Fp) {
        let at = self.mechs[0].middle();
        let way = (at - flak.at).normalized();
        // The shell takes the worst of it for anybody who isn't good at this yet.
        let easier = self.mission.as_ref().is_some_and(|mission| mission.level != Level::Hard);
        let (spared, full) = if easier {
            (self.rigs[0].body.armor_max / 4, self.tuning.flak_damage)
        } else {
            (Fp::ZERO, self.tuning.flak_damage * 3 / 2)
        };
        let damage = full.min((self.mechs[0].armor - spared).max(Fp::ZERO));
        if missed > 0 {
            if missed < self.tuning.near_reach && damage > 0 {
                self.near_miss(0, damage, missed, at - way.scaled(missed), way);
            }
            return;
        }
        self.tell(0, if flak.piece { EventKind::Slammed { damage, at } } else { EventKind::Blasted { damage, by: 0 } });
        self.hurt(0, 0, damage, Fp::ZERO, way.flat().scaled(fp_int(40)));
    }

    /// The shell comes down like the shot of a great gun.
    fn shell_lands(&mut self, at: Vec3Fp, well: bool) {
        let reach = self.tuning.shell_reach + if well { self.tuning.shell_reach / 3 } else { Fp::ZERO };
        self.tell(0, EventKind::OnTheDrop(Moment::ShellStruck { at, reach }));
        self.blast_units(at, reach, fp_int(2_000), Fp::ZERO, fp_int(90), 0, Some(0));
        self.blast_props(at, reach, fp_int(2_000), 0, None);
    }

    /// Sounds the alarm, and gets them up one after another.
    fn wake_them(&mut self, mission: &Mission, drop: &mut Drop) {
        let goal = mission.goal().map(|goal| goal.objective);
        let me = self.mechs[0].position;
        let (tick, first) = (self.tick, self.mechs.len());
        if drop.alarm.is_none() && matches!(goal, Some(Objective::Wreck(_))) && tick >= mission.since + 60 {
            drop.alarm = Some(tick);
            self.tell(0, EventKind::OnTheDrop(Moment::Alarm));
        }
        // On hard two rows get up at once, and the whole base is up in no time.
        let (pace, at_once) = match mission.level {
            Level::Easy => (self.tuning.wake_gap * 3 / 2, 1),
            Level::Normal => (self.tuning.wake_gap, 1),
            Level::Hard => (self.tuning.wake_gap / 3, 2),
        };
        let begun = mission.since + 90;
        let Some(battle) = &mut self.battle else { return };
        for (index, troop) in battle.troops.iter_mut().enumerate() {
            if troop.side == 1 {
                // Nobody parks another one there.
                troop.down_ticks = if troop.alive() { 0 } else { AWAY };
            } else if index >= FRIENDS || drop.alarm.is_none() && !troop.alive() {
                troop.down_ticks = AWAY;
                if index < FRIENDS && tick >= mission.since && matches!(goal, Some(Objective::Wreck(_))) {
                    // One after the other, in shells of their own.
                    troop.down_ticks = (begun + 600 + index as u32 * 45).saturating_sub(tick).max(2) as u16;
                }
            }
        }
        let Some(since) = drop.alarm.map(|alarm| tick - alarm) else { return };
        let gap = u32::from(ticks(pace).max(1));
        if since < STIRS || !(since - STIRS).is_multiple_of(gap) {
            return;
        }
        // Those in the hangars are on watch and come out at once. Then the farthest row first: whoever is near is what the
        // player comes for.
        let mut parked: Vec<_> = battle.troops.iter_mut().enumerate().filter(|(_, troop)| troop.side == 1).collect();
        let sleeps = |troop: &Troop| troop.alive() && troop.sleeps();
        let far = |(index, row): &(usize, &mut [(usize, &mut Troop)])| {
            let away = row.iter().filter(|(_, troop)| sleeps(troop)).map(|(_, troop)| (troop.position - me).flat().length());
            Some((*index >= cantonment::ROWS, away.max()?))
        };
        let mut woken = Vec::new();
        for _ in 0..at_once {
            let rows = parked.chunks_mut(ROW).enumerate().filter(|row| far(row).is_some());
            let Some((_, row)) = rows.max_by_key(far) else { break };
            for (place, (index, troop)) in row.iter_mut().filter(|(_, troop)| sleeps(troop)).enumerate() {
                troop.wake(RISES + LATER * place as u16);
                woken.push(first + *index);
            }
        }
        woken.into_iter().for_each(|mech| self.tell(mech, EventKind::OnTheDrop(Moment::Wakes)));
    }

    /// The carrier's crew jump down on the side that looks at the base, one after the other. They take the places of light mechs
    /// that are gone.
    fn send_the_crew(&mut self, mission: &Mission, drop: &Drop) {
        /// Ticks after the engines start, and from one to the next.
        const FIRST: u32 = 60;
        const EACH: u32 = 22;
        /// Metres from one to the next, and how fast they jump, away from it and up.
        const APART: i32 = 21;
        const JUMPS: (i32, i32) = (24, 12);
        let many = match mission.level {
            Level::Easy => 5,
            Level::Normal => 8,
            Level::Hard => 10,
        };
        let on = matches!(mission.goal().map(|goal| goal.objective), Some(Objective::Destroy(FixtureKind::Lifter)));
        let Some(since) = drop.starts.filter(|_| on).and_then(|starts| self.tick.checked_sub(starts + FIRST)) else { return };
        let (which, first) = ((since / EACH) as i32, self.mechs.len());
        if !since.is_multiple_of(EACH) || which >= many {
            return;
        }
        let Some(battle) = &mut self.battle else { return };
        let gone = |(_, troop): &(usize, &mut Troop)| troop.side == 1 && !troop.alive();
        let Some((index, troop)) = battle.troops.iter_mut().enumerate().find(gone) else { return };
        // From the middle to both ends in turns.
        let off = (which + 1) / 2 * if which % 2 == 0 { 1 } else { -1 };
        let at = cantonment::BACK + Vec3Fp::ints(off * APART, 0, 0);
        let armor = troop.kind.armor(&self.tuning);
        troop.jump_in(at, Vec3Fp::ints(0, JUMPS.1, JUMPS.0), 0x8000, armor);
        self.tell(first + index, EventKind::Respawned);
    }

    /// The carrier starts its engines, goes with what is left of them, and comes down. Says which sections are gone.
    fn fly_the_carrier(&mut self, mission: &mut Mission, drop: &mut Drop) -> Vec<usize> {
        let tick = self.tick;
        let goal = mission.goal().map(|goal| goal.objective);
        if drop.ride == Ride::Down && drop.alarm == Some(tick) {
            // The guns look up as well.
            mission.fixtures.iter_mut().filter(|gun| gun.kind.is_gun()).for_each(|gun| gun.shut = false);
        }
        if goal == Some(Objective::Destroy(FixtureKind::Lifter)) && drop.starts.is_none() {
            drop.starts = Some(tick);
            self.tell(0, EventKind::OnTheDrop(Moment::CarrierStarts));
        }
        if goal == Some(Objective::Hold) && drop.lifts.is_none() {
            drop.lifts = Some(tick);
            for engine in mission.fixtures.iter_mut().filter(|fixture| fixture.kind == FixtureKind::Lifter) {
                (engine.armor, engine.shut) = (Fp::ZERO, true);
            }
            self.tell(0, EventKind::OnTheDrop(Moment::CarrierLifts));
            return vec![0];
        }
        if drop.crashed.is_none() && drop.lifts.is_some_and(|lifts| tick >= lifts + FLIES) {
            drop.crashed = Some(tick);
            self.tell(0, EventKind::OnTheDrop(Moment::CarrierDown { at: COMES_DOWN }));
            return (1..SECTIONS.len()).collect();
        }
        Vec::new()
    }

    /// A section is out of the way from here on.
    fn take_away(&mut self, section: usize) {
        let found = self.standing_sections().nth(section).map(|(first, section, _)| first..first + section.count());
        if let Some(blocks) = found {
            self.props[blocks].iter_mut().for_each(|block| block.broken = true);
            self.tell(0, EventKind::BrokeAway { section });
        }
    }

    /// The rival has seen enough and goes, as an ace does who was beaten.
    pub(crate) fn see_the_rival_off(&mut self) {
        if self.is_leaving(1) {
            return;
        }
        if let Some(away) = self.beat(1) {
            let mech = &mut self.mechs[1];
            mech.down_ticks = away;
            mech.velocity = Vec3Fp::ZERO;
            mech.weapons = Default::default();
            (mech.beam, mech.line) = (None, None);
            mech.chest = Mount::default();
            mech.blade = Default::default();
            (mech.lock_target, mech.lock, mech.locked) = (None, Fp::ZERO, false);
            self.tell(1, EventKind::Withdrew { by: 0 });
        }
    }

    /// Whether the player is down, and out of what is left of the shell.
    pub(crate) fn has_landed(&self) -> bool {
        self.drop().is_some_and(|drop| drop.ride == Ride::Down)
    }

    /// Where a scripted player goes to get through what comes: to the side, in metres.
    pub(crate) fn way_through(&self) -> Vec2Fp {
        let Some(drop) = self.drop() else { return Vec2Fp::ZERO };
        let mech = &self.mechs[0];
        let here = mech.position.flat();
        let Some(next) = drop.flak.iter().map(|flak| flak.due).min() else { return Vec2Fp::ZERO };
        let soon: Vec<&Flak> = drop.flak.iter().filter(|flak| flak.due < next + 45).collect();
        let cost = |off: Vec2Fp| {
            let far = off.length();
            soon.iter().fold(far / 4, |sum, flak| {
                // Where it will be by then, if it goes there and stays.
                let time = Fp::from_num(flak.due.saturating_sub(self.tick)) / 60;
                let share = if far > 1 { mul(time, STEERS).min(far) / far } else { Fp::ZERO };
                let gap = (here + off.scaled(share) - flak.at.flat()).length() - flak.reach - mech::RADIUS - fp_int(5);
                if gap < 0 { sum + fp_int(120) - gap } else { sum }
            })
        };
        let ways = (0..=5).flat_map(|ring| {
            let many = if ring == 0 { 1 } else { 12 };
            (0..many).map(move |index| {
                let (cos, sin) = cos_sin((index * 0x1_0000 / many) as u16);
                Vec2Fp::new(cos, sin).scaled(fp_int(ring * 30))
            })
        });
        ways.min_by_key(|off| cost(*off)).unwrap_or(Vec2Fp::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Loadout, MissionKind, Tuning};

    #[test]
    fn a_drum_that_goes_up_takes_its_neighbors_along_and_two_of_them_a_row() {
        let (tuning, mech) = (Tuning::default(), Loadout::default());
        let mut world = World::for_mission(MissionKind::Freefall, tuning, mech, mech);
        let first = world.mechs.len() + world.battle.as_ref().unwrap().troops.iter().filter(|troop| troop.side == 0).count();
        let stands = |world: &World| -> Vec<bool> { (0..ROW).map(|place| world.unit(first + place).alive).collect() };
        for (place, left) in [(1, [false, false, false, true, true]), (3, [false; ROW])] {
            world.hurt(first + place, 0, fp_int(1_000), Fp::ZERO, Vec2Fp::ZERO);
            (0..30).for_each(|_| world.step(&[Input::default(); 2]));
            assert_eq!(stands(&world), left);
        }
    }
}
