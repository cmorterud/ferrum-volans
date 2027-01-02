//! What a base is defended by and what keeps it going: guns, generators and a great lamp, each in a place
//! of its own. They are units like any other, so they can be locked and shot at.
//!
//! A gun's beam can always be seen coming. First a thin line shows where it will burn, and follows
//! its target for a while. Then the line stands still for a moment, and that is when to get off it. Then it
//! burns, whoever is there. Nothing of it is ever in flight.

use crate::combat::{Blow, Weapon, part_at, touch};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, ticks};
use crate::mech::forward;
use crate::mission::{Objective, Outcome};
use crate::troops::roll;
use crate::tuning::Tuning;
use crate::units::{Size, Unit};
use crate::whiteout::{LIGHT_BURNS, LOOKS};
use crate::world::{Checksum, EventKind, World};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FixtureKind {
    /// One beam at where its target will be, or near it.
    Needle,
    /// A beam that sweeps across its target's way, at its target's height. Go over it or under it.
    Scythe,
    /// Seven beams side by side, with room between them.
    Rake,
    /// It feeds the lamp and shoots at nobody.
    Generator,
    /// The lighthouse's lamp, which is a gun like no other. Nothing hurts it before its time comes.
    Lamp,
    /// One of the engines that drive a ship down. It shoots at nobody, but nobody should be in its fire.
    Drive,
    /// What a ship's power comes from. Only the great shot gets through its shell.
    Heart,
    /// It holds one end of a cable. It shoots at nobody.
    Anchor,
    /// It keeps two great doors apart, and shoots at nobody either.
    Ram,
    /// A siege gun on crawlers, whose beam goes through a rocket's hull. It takes its time over it.
    Breaker,
    /// A flying battery that sweeps its beam across a deck.
    Gunship,
    /// The same on its way past, with a single beam for the rocket and nothing for anybody else.
    Raider,
    /// It hangs over the desert and shows a ship far up in space where to burn.
    Spotter,
    /// A part of the rocket that the mission is about. It is on the player's side, and nothing hurts it here: what
    /// strikes the rocket's hull is counted by the mission.
    Rocket,
    /// The joint of a spar that a fortress walks on.
    Ankle,
    /// What holds the way into it shut.
    Lock,
    /// What drives it, behind plates that go round.
    Furnace,
    /// It feeds a part of the fortress on the cape, in a shell that opens only after it has struck: `beacon.rs`.
    Dynamo,
    /// The foot of a brace that holds up the lighthouse, and the hinge that it hangs on in the end.
    Brace,
    Hinge,
    /// One of the engines that lift a carrier off its pad. It shoots at nobody.
    Lifter,
    /// The mast on the back of a crawler, which leads a surge away from it.
    Mast,
    /// What holds up a tower or a bridge that is to come down on something.
    Stay,
    /// Snow that hangs from a front, and is only waiting for a shot.
    Shelf,
    /// The light that looks for the player out of the bunker's shield. Only `whiteout.rs` says when.
    Glare,
    /// One of what a siege gun fires with, the first side's and the other's: contest.rs.
    OurCell,
    TheirCell,
    /// A mine on its chain, over a road on the floor of the sea.
    Mine,
    /// What holds a mine down there until it is shot at. Only `deep.rs` says what comes of either.
    Cradle,
}

/// How many beams a rake has, and from one to the next where its target is.
const TINES: i32 = 7;
const APART: Fp = fp_int(46);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fixture {
    pub kind: FixtureKind,
    /// The middle of its foot.
    pub position: Vec3Fp,
    /// Only what is on a fortress that walks moves.
    pub velocity: Vec3Fp,
    /// Which way is ahead of it. It shoots at nothing behind.
    pub yaw: u16,
    /// 0 is destroyed. It never comes back.
    pub armor: Fp,
    /// Nothing hurts it, and nobody can lock on to it.
    pub shut: bool,
    /// Ticks until it may shoot again.
    pub(crate) wait: u16,
    /// Ticks until what it warned of burns. 0 is no warning.
    warning: u16,
    /// Ticks left of its beam.
    burning: u16,
    /// What its line goes through when it starts to burn.
    aim: Vec3Fp,
    /// From there to where the line goes through when it ends. For a rake, from one beam to the next.
    sweep: Vec3Fp,
    /// Off its target by this, on purpose.
    off: Vec3Fp,
    /// Which full mechs this beam has struck, a bit for each. It strikes nobody twice.
    struck: u32,
    /// How near the player it has come so far without striking it, and where, until that has counted.
    brushed: Option<(Fp, Vec3Fp)>,
    counted: bool,
    /// For how many ticks its line stands still before it burns, if a mission says so and not its kind.
    holds: u16,
}

/// A line that a gun burns along, or is about to.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Ray {
    /// Whose it is, by [`World::unit`].
    pub gun: usize,
    pub from: Vec3Fp,
    /// Where it ends: on whatever is in the way, on the water, or far off.
    pub to: Vec3Fp,
    pub lands: bool,
    /// Half its width.
    pub radius: Fp,
    /// How much of the warning is left, 1 to 0. Nothing once it burns.
    pub warning: Option<Fp>,
    /// The line stands still and is about to burn.
    pub fixed: bool,
    /// How much of the burning is left, 1 to 0.
    pub left: Fp,
    /// Where it will end when it has swept across. Only while it warns.
    pub ends: Vec3Fp,
}

/// What a shot of a gun is like.
struct Shot {
    /// How long it warns, how much of that the line stands still for, and how long it burns, in ticks.
    warning: u16,
    fixed: u16,
    burning: u16,
    /// Ticks from one shot to the next, at least.
    reload: u16,
    radius: Fp,
    damage: Fp,
    /// How far off a target may be.
    range: Fp,
}

impl FixtureKind {
    /// How many ticks the beams burn that can take something off a rocket.
    pub(crate) const BREAKER_BURNS: u16 = 70;
    pub(crate) const GUNSHIP_BURNS: u16 = 60;
    pub(crate) const RAIDER_BURNS: u16 = 45;

    fn size(self) -> Size {
        let (radius, height, middle) = match self {
            Self::Needle | Self::Scythe | Self::Rake => (9, 18, 10),
            Self::Generator => (20, 36, 18),
            Self::Lamp => (34, 60, 30),
            Self::Drive => (100, 290, 168),
            Self::Heart => (110, 220, 110),
            Self::Anchor => (16, 34, 16),
            Self::Ram => (20, 44, 22),
            Self::Breaker => (32, 52, 40),
            Self::Gunship | Self::Raider | Self::Spotter => (32, 34, 9),
            Self::Rocket => (20, 40, 0),
            Self::Ankle => (26, 42, 21),
            Self::Lock => (9, 16, 8),
            Self::Furnace => (26, 90, 45),
            Self::Dynamo => (20, 40, 18),
            Self::Brace => (17, 36, 16),
            Self::Hinge => (13, 26, 13),
            Self::Lifter => (22, 44, 22),
            Self::Mast => (6, 48, 26),
            Self::Stay => (11, 24, 12),
            Self::Shelf => (15, 14, 7),
            Self::Glare => (6, 12, 6),
            Self::OurCell | Self::TheirCell => (5, 11, 6),
            Self::Mine => (4, 8, 4),
            Self::Cradle => (7, 16, 11),
        };
        Size { radius: fp_int(radius), height: fp_int(height), middle: fp_int(middle) }
    }

    pub fn armor(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Needle | Self::Scythe | Self::Rake => tuning.gun_armor,
            Self::Generator => tuning.generator_armor,
            Self::Lamp => tuning.lamp_armor,
            Self::Drive => tuning.drive_armor,
            Self::Ankle => tuning.ankle_armor,
            Self::Lock => tuning.lock_armor,
            Self::Furnace => tuning.furnace_armor,
            Self::Lifter => tuning.lifter_armor,
            Self::Mast => tuning.stand_mast,
            Self::Stay => tuning.stand_stay,
            Self::Shelf => tuning.white_shelf,
            Self::Mine | Self::Cradle => tuning.deep_mine_armor,
            // The great shot's own numbers say how long it lasts.
            Self::Heart | Self::Rocket | Self::Glare => fp_int(1_000),
            Self::Breaker => tuning.breaker_armor,
            Self::Gunship => tuning.gunship_armor,
            Self::Raider => tuning.raider_armor,
            Self::Spotter => tuning.spotter_armor,
            Self::Anchor => tuning.anchor_armor,
            Self::Ram => tuning.ram_armor,
            Self::Dynamo => tuning.dynamo_armor,
            Self::Brace => tuning.brace_armor,
            Self::Hinge => tuning.hinge_armor,
            Self::OurCell | Self::TheirCell => tuning.goal_cell,
        }
    }

    /// How high its beam leaves it, over its foot.
    fn muzzle(self) -> Fp {
        self.size().middle
    }

    fn shot(self, tuning: &Tuning) -> Option<Shot> {
        let fixed = ticks(tuning.gun_holds);
        let shot = |warning: i32, burning, reload, radius, damage, range| Shot {
            warning: fixed + ticks(tuning.gun_warning * warning / 100),
            fixed,
            burning,
            reload,
            radius: fp_int(radius),
            damage,
            range: fp_int(range),
        };
        match self {
            Self::Needle => Some(shot(100, 16, 170, 3, tuning.needle_damage, 12_500)),
            Self::Scythe => Some(shot(110, 56, 330, 3, tuning.scythe_damage, 7_000)),
            Self::Rake => Some(shot(140, 22, 330, 3, tuning.rake_damage, 6_000)),
            Self::Lamp => Some(shot(260, 130, 540, 13, tuning.lamp_damage, 9_500)),
            Self::Breaker => Some(shot(700, Self::BREAKER_BURNS, 420, 9, tuning.breaker_damage, 3_200)),
            Self::Gunship => Some(shot(130, Self::GUNSHIP_BURNS, 200, 4, tuning.gunship_damage, 1_600)),
            Self::Raider => Some(shot(210, Self::RAIDER_BURNS, 1_200, 6, tuning.gunship_damage, 2_000)),
            Self::Spotter => Some(shot(100, 16, 110, 3, tuning.needle_damage, 2_500)),
            Self::Glare => Some(Shot { warning: 0, fixed: 0, ..shot(100, LIGHT_BURNS, 0, 9, tuning.white_light, 3_000) }),
            Self::Generator | Self::Drive | Self::Heart | Self::Anchor | Self::Ram | Self::Rocket => None,
            Self::Ankle | Self::Lock | Self::Furnace | Self::Mast | Self::Stay | Self::Shelf => None,
            Self::Mine | Self::Cradle => None,
            Self::Dynamo | Self::Brace | Self::Hinge | Self::Lifter | Self::OurCell | Self::TheirCell => None,
        }
    }

    pub fn is_gun(self) -> bool {
        !matches!(self, Self::Generator | Self::Drive | Self::Heart | Self::Anchor | Self::Ram | Self::Rocket)
            && !matches!(self, Self::Ankle | Self::Lock | Self::Furnace | Self::Lifter | Self::Mast | Self::Stay)
            && !matches!(self, Self::Shelf | Self::Glare | Self::OurCell | Self::TheirCell)
            && !matches!(self, Self::Mine | Self::Cradle)
            && !self.is_held()
    }

    /// Whom it is there for.
    pub(crate) fn side(self) -> u8 {
        u8::from(!matches!(self, Self::Rocket | Self::OurCell))
    }

    /// Whether it is a part of what the fortress on the cape stands and falls with.
    pub fn is_held(self) -> bool {
        matches!(self, Self::Dynamo | Self::Brace | Self::Hinge)
    }

    /// Whether a line of one of these will burn this many seconds from now: from where to where, and how far
    /// across it will have swept.
    pub(crate) fn burns_at(self, ray: &Ray, when: Fp, tuning: &Tuning) -> Option<(Vec3Fp, Vec3Fp, Fp)> {
        let shot = self.shot(tuning)?;
        let lasts = Fp::from_num(shot.burning) / 60;
        let gone = match ray.warning {
            Some(warning) => when - warning * i32::from(shot.warning) / 60,
            None => when + mul(lasts, Fp::ONE - ray.left),
        };
        (gone >= -Fp::lit("0.07") && gone <= lasts).then(|| (ray.from, ray.to, (gone / lasts).clamp(Fp::ZERO, Fp::ONE)))
    }
}

impl Fixture {
    pub(crate) fn new(kind: FixtureKind, position: Vec3Fp, yaw: u16, tuning: &Tuning) -> Self {
        Self {
            kind,
            position,
            velocity: Vec3Fp::ZERO,
            yaw,
            armor: kind.armor(tuning),
            shut: !(kind.is_gun() || matches!(kind, FixtureKind::Generator | FixtureKind::Ankle | FixtureKind::Dynamo))
                || kind == FixtureKind::Lamp,
            wait: 0,
            warning: 0,
            burning: 0,
            aim: Vec3Fp::ZERO,
            sweep: Vec3Fp::ZERO,
            off: Vec3Fp::ZERO,
            struck: 0,
            brushed: None,
            counted: false,
            holds: 0,
        }
    }

    pub fn standing(&self) -> bool {
        self.armor > 0
    }

    pub(crate) fn unit(&self) -> Unit {
        let alive = self.standing() && !self.shut;
        Unit { position: self.position, velocity: self.velocity, side: self.kind.side(), size: self.kind.size(), alive }
    }

    /// Whether the breech of a siege gun is open: while it burns, and for a while after that.
    pub fn is_open(&self) -> bool {
        /// Ticks.
        const COOLS: u16 = 130;
        let reload = 420;
        self.kind == FixtureKind::Breaker && self.warning == 0 && (self.burning > 0 || self.wait > reload - COOLS)
    }

    /// Breaks whatever keeps a siege gun from being hurt.
    pub(crate) fn break_open(&mut self) {
        (self.shut, self.warning, self.burning) = (false, 0, 1);
    }

    /// Where its beam comes from.
    pub fn muzzle(&self) -> Vec3Fp {
        self.position + Vec3Fp::up(self.kind.muzzle())
    }

    /// Where its beam toward a place comes from. The lamp's lens is out at its edge, or it would only shine on its own roof.
    fn mouth(&self, at: Vec3Fp) -> Vec3Fp {
        const LENS: Fp = fp_int(36);
        /// From further off than this it makes no difference.
        const FAR: i32 = 1_600;
        let way = (at - self.muzzle()).flat();
        if self.kind != FixtureKind::Lamp || way.x.abs().max(way.z.abs()) > FAR {
            return self.muzzle();
        }
        self.muzzle() + Vec3Fp::ZERO.with_flat(way.normalized().scaled(LENS))
    }

    /// Nobody shoots with it or at it any more.
    pub(crate) fn go_dark(&mut self) {
        (self.shut, self.warning, self.burning) = (true, 0, 0);
        self.wait = u16::MAX;
    }

    /// Shoots again after this many ticks at the most.
    pub(crate) fn hurry(&mut self, rests: u16) {
        if self.warning == 0 && self.burning == 0 {
            self.wait = self.wait.min(rests);
        }
    }

    /// The way it points: at what it burns or warns of, and otherwise ahead.
    pub fn points(&self) -> Vec3Fp {
        if self.warning > 0 || self.burning > 0 {
            (self.aim - self.muzzle()).normalized()
        } else {
            Vec3Fp::ZERO.with_flat(forward(self.yaw))
        }
    }

    /// Whether it could shoot at a place now, if nothing were in between.
    fn reaches(&self, at: Vec3Fp, tuning: &Tuning) -> bool {
        let way = at - self.muzzle();
        let ready = self.standing() && self.wait == 0 && self.warning == 0 && self.burning == 0;
        // The lamp shoots from behind its shutters.
        let ready = ready && (!self.shut || self.kind == FixtureKind::Lamp);
        ready && way.flat().dot(forward(self.yaw)) > 0 && self.kind.shot(tuning).is_some_and(|shot| way.length() < shot.range)
    }

    /// Starts to warn, `off` its target.
    fn take_aim(&mut self, off: Vec3Fp, tuning: &Tuning) {
        let Some(shot) = self.kind.shot(tuning) else { return };
        (self.warning, self.off, self.struck) = (shot.warning, off, 0);
        (self.brushed, self.counted) = (None, false);
        self.wait = shot.warning + shot.burning + shot.reload;
    }

    /// Starts to warn of a beam at a place that goes nowhere, if it is ready to.
    pub(crate) fn shoot_at(&mut self, at: Vec3Fp, tuning: &Tuning) {
        if self.reaches(at, tuning) {
            self.take_aim(Vec3Fp::ZERO, tuning);
            (self.aim, self.sweep) = (at, Vec3Fp::ZERO);
        }
    }

    /// Starts to look for somebody with its light, which then stands still for so many ticks and burns.
    pub(crate) fn look_at(&mut self, target: &Unit, holds: u16, tuning: &Tuning) {
        self.holds = holds;
        self.take_aim(Vec3Fp::ZERO, tuning);
        self.warning = LOOKS + holds;
        self.follow(target, tuning);
    }

    /// Starts to warn of a beam right at somebody, if it is ready to.
    pub(crate) fn shoot_on(&mut self, target: &Unit, tuning: &Tuning) {
        if target.alive && self.reaches(target.middle(), tuning) {
            self.take_aim(Vec3Fp::ZERO, tuning);
        }
    }

    /// Whether it has its guard down: what is about to shoot at a rocket has all of its plates open for that.
    pub fn exposed(&self) -> bool {
        self.warning > 0 && matches!(self.kind, FixtureKind::Breaker | FixtureKind::Gunship | FixtureKind::Raider)
    }

    /// Starts to warn of a beam that sweeps across somebody, from one side or the other.
    pub(crate) fn sweep_at(&mut self, target: &Unit, from_left: bool, tuning: &Tuning) {
        if target.alive && self.reaches(target.middle(), tuning) {
            let side = if from_left { Fp::NEG_ONE } else { Fp::ONE };
            self.take_aim(Vec3Fp::ZERO.with_flat(Vec2Fp::new(side, Fp::ZERO)), tuning);
        }
    }

    /// Follows its target: where that will be when it burns, if it goes on as it does.
    fn follow(&mut self, target: &Unit, tuning: &Tuning) {
        let Some(shot) = self.kind.shot(tuning) else { return };
        let when = Fp::from_num(self.warning) / 60;
        // At the height of its waist, so that going up and going down are as good.
        let at = target.position + Vec3Fp::up(fp_int(8)) + target.velocity.scaled(when);
        let at = Vec3Fp { y: at.y.max(Fp::ONE), ..at };
        // Straight across the line from the gun.
        let line = (at - self.muzzle()).flat().normalized();
        let across = Vec2Fp::new(-line.z, line.x);
        let side = if self.off.x < 0 { Fp::NEG_ONE } else { Fp::ONE };
        let lasts = Fp::from_num(shot.burning) / 60;
        match self.kind {
            FixtureKind::Scythe | FixtureKind::Lamp | FixtureKind::Gunship => {
                // It comes from one side and goes to the other, and keeps up with what it is after.
                let near = (at - self.muzzle()).length() < 1_600;
                let half = match self.kind {
                    FixtureKind::Gunship => fp_int(90),
                    FixtureKind::Lamp if near => fp_int(170),
                    FixtureKind::Lamp => fp_int(620),
                    _ if near => fp_int(120),
                    _ => fp_int(260),
                };
                let ends = across.scaled(mul(half, side));
                let start = at.flat() - ends;
                let moved = target.velocity.flat().scaled(lasts);
                self.aim = at.with_flat(start);
                self.sweep = Vec3Fp::ZERO.with_flat(ends + ends + moved);
            }
            FixtureKind::Rake => {
                self.aim = at.with_flat(at.flat() + across.scaled(self.off.x));
                self.sweep = Vec3Fp::ZERO.with_flat(across.scaled(APART));
            }
            // It has only ever one target, which goes nowhere.
            FixtureKind::Breaker | FixtureKind::Raider => {}
            _ => {
                self.aim = Vec3Fp::up((at.y + self.off.y).max(Fp::ONE)).with_flat(at.flat() + across.scaled(self.off.x));
            }
        }
    }

    /// What each of its beams goes through, `share` of the way through burning.
    fn points_at(&self, share: Fp) -> impl Iterator<Item = Vec3Fp> + use<> {
        let (aim, sweep) = (self.aim, self.sweep);
        let rake = self.kind == FixtureKind::Rake;
        let count = if rake { TINES } else { 1 };
        (0..count).map(move |index| aim + sweep.scaled(if rake { fp_int(index - TINES / 2) } else { share }))
    }
}

impl World {
    /// The guns, generators and lamp of a mission, or the cells of both sides' siege guns in a battle that has some.
    pub fn fixtures(&self) -> &[Fixture] {
        match (&self.mission, &self.contest) {
            (Some(mission), _) => &mission.fixtures,
            (None, Some(contest)) => &contest.cells,
            (None, None) => &[],
        }
    }

    /// The number of the first fixture as a unit. They come after everybody else.
    pub fn first_fixture(&self) -> usize {
        self.mechs.len() + self.battle.as_ref().map_or(0, |battle| battle.troops.len())
    }

    /// Orders the next shot, moves every gun's line along, and burns what is on one.
    pub(crate) fn fire_guns(&mut self) {
        let Some(mut mission) = self.mission.take() else { return };
        mission.rays.clear();
        if mission.keep.is_some() && mission.outcome == Some(Outcome::Won) {
            // Nobody holds this fortress any more.
            self.mission = Some(mission);
            return;
        }
        let target = self.unit(0);
        // All of them leave it to the great one while that is out.
        let left_to_it = self.giant.as_ref().is_some_and(|giant| giant.maw.is_out());
        if target.alive && mission.outcome.is_none() && !left_to_it {
            let (line, gap) = (fp_int(mission.kind.line()), mission.goal().and_then(|goal| goal.gap));
            self.order(&mut mission.fixtures, &mut mission.quiet, &mut mission.dice, &target, line, gap);
        }
        let first = self.first_fixture();
        let tuning = self.tuning;
        let (mut hits, mut misses) = (Vec::new(), Vec::new());
        let rewards = self.rewards_nerve() && target.alive;
        for (index, fixture) in mission.fixtures.iter_mut().enumerate() {
            fixture.wait = fixture.wait.saturating_sub(1);
            let Some(shot) = fixture.kind.shot(&tuning).filter(|_| fixture.standing()) else { continue };
            let shot =
                if fixture.holds > 0 { Shot { warning: LOOKS + fixture.holds, fixed: fixture.holds, ..shot } } else { shot };
            let gun = first + index;
            let mut ray = Ray {
                gun,
                from: fixture.muzzle(),
                to: Vec3Fp::ZERO,
                lands: false,
                radius: shot.radius,
                warning: None,
                fixed: false,
                left: Fp::ZERO,
                ends: Vec3Fp::ZERO,
            };
            if fixture.warning > 0 {
                if fixture.warning > shot.fixed {
                    fixture.follow(&target, &tuning);
                    if fixture.warning == shot.warning {
                        self.events.push(crate::Event { mech: gun, kind: EventKind::BeamCharging });
                    }
                }
                (ray.warning, ray.fixed) =
                    (Some(Fp::from_num(fixture.warning) / i32::from(shot.warning)), fixture.warning <= shot.fixed);
                for (point, end) in fixture.points_at(Fp::ZERO).zip(fixture.points_at(Fp::ONE)) {
                    ray.from = fixture.mouth(point);
                    let (to, lands) = self.line_ends(ray.from, point);
                    let ends = if end == point { to } else { self.line_ends(ray.from, end).0 };
                    mission.rays.push(Ray { to, lands, ends, ..ray });
                }
                fixture.warning -= 1;
                if fixture.warning == 0 {
                    fixture.burning = shot.burning;
                    self.events.push(crate::Event { mech: gun, kind: EventKind::BeamFired });
                }
                continue;
            }
            if fixture.burning == 0 {
                continue;
            }
            ray.left = Fp::from_num(fixture.burning) / i32::from(shot.burning);
            fixture.burning -= 1;
            let mut near: Option<(Fp, Vec3Fp)> = None;
            for point in fixture.points_at(Fp::ONE - ray.left) {
                ray.from = fixture.mouth(point);
                let (to, lands) = self.line_ends(ray.from, point);
                mission.rays.push(Ray { to, lands, ends: to, ..ray });
                if rewards && !fixture.counted {
                    let missed = self.missed_by(0, ray.from, to - ray.from, shot.radius);
                    near = near.into_iter().chain(missed).min_by_key(|(missed, _)| *missed);
                }
                for victim in 0..self.mechs.len() {
                    let unit = self.unit(victim);
                    if unit.side == 1 || !unit.alive || fixture.struck >> victim & 1 == 1 {
                        continue;
                    }
                    let way = to - ray.from;
                    if let Some(share) = touch(ray.from - unit.position, way, unit.size, shot.radius) {
                        fixture.struck |= 1 << victim;
                        hits.push((victim, gun, ray.from + way.scaled(share), way, shot.damage));
                    }
                }
            }
            // It counts once it is as near as it gets.
            fixture.counted |= fixture.struck & 1 == 1;
            let nearer = near.is_some_and(|(now, _)| fixture.brushed.is_none_or(|(least, _)| now < least));
            if nearer {
                fixture.brushed = near;
            }
            if let Some((missed, at)) = fixture.brushed.filter(|_| !fixture.counted && (!nearer || fixture.burning == 0)) {
                fixture.counted = true;
                misses.push((shot.damage, missed, at, (at - ray.from).normalized()));
            }
        }
        self.mission = Some(mission);
        for (damage, missed, at, way) in misses {
            self.near_miss(0, damage, missed, at, way);
        }
        for (victim, gun, at, way, damage) in hits {
            let hit = (damage, self.tuning.gun_impact);
            let Some((damage, impact)) = self.past_the_guard(victim, 0, at, hit) else { continue };
            let part = part_at(&self.mechs[victim], at);
            self.mechs[victim].part_damage[part as usize] += damage;
            let id = self.next_id;
            self.next_id = self.next_id.wrapping_add(1);
            self.tell(victim, EventKind::Hit { id, weapon: Weapon::Beam, at, part, damage, by: gun });
            let Blow { push, .. } = Weapon::Beam.blow(&self.tuning);
            self.hurt(victim, gun, damage, impact, way.flat().normalized().scaled(push * 4));
        }
    }

    /// Where a line from a gun through a place ends, and whether that is on something.
    fn line_ends(&self, from: Vec3Fp, through: Vec3Fp) -> (Vec3Fp, bool) {
        /// Nothing goes on for longer than this.
        const FAR: Fp = fp_int(15_000);
        let line = (through - from).normalized().scaled(FAR);
        match self.first_touch(from, line) {
            // In open space there is nothing down there.
            Some((share, None)) if self.arena.space.is_some() && self.arena.solids.is_empty() => {
                (from + line.scaled(share), false)
            }
            Some((share, _)) => (from + line.scaled(share), true),
            None => (from + line, false),
        }
    }

    /// Lets the next gun shoot when it is time. They come faster the nearer the target gets, so that a run in
    /// begins with a few lines and ends in a storm of them.
    /// `line` is the end of that run, and past it they take their time, or `gap` ticks.
    fn order(&self, fixtures: &mut [Fixture], quiet: &mut u16, dice: &mut u32, target: &Unit, line: Fp, gap: Option<i32>) {
        let tuning = &self.tuning;
        let sees = |fixture: &Fixture| {
            let giant = |way| self.giant.as_ref().and_then(|giant| giant.first_touch(fixture.muzzle(), way));
            fixture.reaches(target.middle(), tuning)
                && self.arena.in_sight(&self.props, fixture.mouth(target.middle()), target.middle())
                && giant(target.middle() - fixture.muzzle()).is_none()
        };
        // The lamp keeps its own time.
        if let Some(lamp) = fixtures.iter_mut().find(|fixture| fixture.kind == FixtureKind::Lamp && fixture.wait == 0)
            && sees(lamp)
        {
            let side = if roll(dice) & 1 == 0 { Fp::ONE } else { Fp::NEG_ONE };
            lamp.take_aim(Vec3Fp::ZERO.with_flat(Vec2Fp::new(side, Fp::ZERO)), tuning);
        }
        *quiet = quiet.saturating_sub(1);
        if *quiet > 0 {
            return;
        }
        let far = (target.position.z - line).max(Fp::ZERO);
        let gap = match gap {
            Some(gap) => fp_int(gap),
            None if far == 0 => fp_int(120),
            None => fp_int(11) + far / 260,
        };
        *quiet = (gap * 100 / tuning.gun_pace.max(Fp::ONE)).to_num::<u16>().max(1);

        let want = match roll(dice) % 8 {
            0 | 1 => FixtureKind::Scythe,
            2 => FixtureKind::Rake,
            _ => FixtureKind::Needle,
        };
        // What holds the lighthouse up comes last, and never shoots.
        let count = fixtures.iter().filter(|fixture| !matches!(fixture.kind, FixtureKind::Brace | FixtureKind::Hinge)).count();
        let start = usize::from(roll(dice)) % count.max(1);
        let round = (start..count).chain(0..start);
        let ready = |kind: FixtureKind| round.clone().find(|index| fixtures[*index].kind == kind && sees(&fixtures[*index]));
        let Some(chosen) = ready(want).or_else(|| ready(FixtureKind::Needle)) else { return };
        // From -1 to 1.
        let mut chance = || Fp::from_bits(i32::from(roll(dice)) * 2 - 65_536);
        let off = match want {
            FixtureKind::Rake => Vec2Fp::new(mul(chance(), APART), Fp::ZERO),
            // Two in five are right on it, and the others close by to either side.
            FixtureKind::Needle => {
                let wide = chance();
                let near = if wide.abs() < Fp::lit("0.4") { Fp::ZERO } else { mul(wide, fp_int(130)) };
                Vec2Fp::new(near, Fp::ZERO)
            }
            _ => Vec2Fp::new(chance(), Fp::ZERO),
        };
        fixtures[chosen].take_aim(Vec3Fp::ZERO.with_flat(off), tuning);
    }

    /// What a blade takes off a joint or a lock of the fortress that walks, or a cell of a siege gun: all there is, with one
    /// stroke.
    pub(crate) fn takes_a_stroke(&self, victim: usize) -> Option<Fp> {
        let fixture = self.fixtures().get(victim.checked_sub(self.first_fixture())?)?;
        let gives =
            matches!(fixture.kind, FixtureKind::Ankle | FixtureKind::Lock | FixtureKind::OurCell | FixtureKind::TheirCell);
        gives.then_some(fixture.armor)
    }

    /// How many times over this does its damage to what is mostly armor: a joint, a lock or the furnace of the fortress that
    /// walks, and whatever else a mission asks for that isn't just a gun. One or two magazines of slugs are meant to be enough
    /// for any of them, or whoever has a rifle for each click would click there twenty times.
    pub(crate) fn cracks(&self, victim: usize, weapon: Weapon) -> Fp {
        let struck = victim.checked_sub(self.first_fixture()).and_then(|index| self.fixtures().get(index));
        match struck.map(|one| one.kind) {
            Some(FixtureKind::Ankle | FixtureKind::Lock | FixtureKind::Furnace) if weapon == Weapon::Slug => fp_int(4),
            Some(FixtureKind::Gunship | FixtureKind::Generator) if weapon == Weapon::Slug => Fp::lit("2.4"),
            Some(FixtureKind::Breaker | FixtureKind::Drive | FixtureKind::Lifter) if weapon == Weapon::Slug => fp_int(3),
            Some(FixtureKind::Dynamo | FixtureKind::Brace | FixtureKind::Hinge) if weapon == Weapon::Slug => fp_int(3),
            Some(FixtureKind::Mast | FixtureKind::Stay) if weapon == Weapon::Slug => fp_int(3),
            Some(FixtureKind::OurCell | FixtureKind::TheirCell) if weapon == Weapon::Slug => fp_int(3),
            _ => Fp::ONE,
        }
    }

    /// Damages a gun, a generator or the lamp.
    pub(crate) fn hurt_fixture(&mut self, victim: usize, by: usize, damage: Fp) {
        if self.hurt_cell(victim, by, damage) {
            return;
        }
        let first = self.first_fixture();
        let damage = self.through_the_shutters(victim - first, damage);
        let Some(mission) = &mut self.mission else { return };
        let fixture = &mut mission.fixtures[victim - first];
        if !fixture.standing() || fixture.shut || fixture.kind == FixtureKind::Heart {
            return;
        }
        if fixture.kind == FixtureKind::Rocket {
            self.hurt_rocket(damage);
            return;
        }
        let damage = self.gets_through(victim, damage);
        let Some(mission) = &mut self.mission else { return };
        let fixture = &mut mission.fixtures[victim - first];
        let damage = if fixture.exposed() { mul(damage, self.tuning.charge_weak / 100) } else { damage };
        let before = fixture.armor;
        fixture.armor = (fixture.armor - damage).max(Fp::ZERO);
        if fixture.kind == FixtureKind::Furnace {
            // It never loses more than a third before it shuts.
            let third = self.tuning.furnace_armor / 3;
            let keeps = [third * 2, third].into_iter().find(|keeps| before > *keeps).filter(|keeps| fixture.armor <= *keeps);
            if let (Some(keeps), Some(giant)) = (keeps, &mut self.giant) {
                (fixture.armor, fixture.shut) = (keeps, true);
                giant.flare_up();
                self.tell(victim, EventKind::FurnaceShuts);
                return;
            }
        }
        if fixture.armor == 0 {
            self.end_fixture(victim, by);
        }
    }

    /// One of them is destroyed, and whoever wanted that gets something for it.
    pub(crate) fn end_fixture(&mut self, victim: usize, by: usize) {
        let first = self.first_fixture();
        let Some(mission) = &mut self.mission else { return };
        let fixture = &mut mission.fixtures[victim - first];
        fixture.armor = Fp::ZERO;
        (fixture.warning, fixture.burning) = (0, 0);
        let kind = fixture.kind;
        if kind == FixtureKind::Drive
            && let Some(fall) = &mut mission.fall
        {
            fall.slow_down(crate::fall::SLOWER);
        }
        let wanted = mission.kind.goals().get(mission.goal).is_some_and(|goal| goal.objective == Objective::Destroy(kind));
        if wanted && self.mechs[0].alive() {
            let more = match kind {
                FixtureKind::Ankle | FixtureKind::Lock => self.tuning.giant_repair,
                _ => self.tuning.target_repair,
            };
            self.mechs[0].armor = (self.mechs[0].armor + more).min(self.rigs[0].body.armor_max);
        }
        self.tell(victim, EventKind::Destroyed { by });
    }
}

/// Whether a line that is about to burn, or burns, goes close by this mech.
pub(crate) fn nearly_on(world: &World, me: usize) -> bool {
    /// Nobody gets out of the way of it sooner than this, as a share of the warning.
    const SOON: Fp = Fp::lit("0.24");
    const CLOSE: Fp = fp_int(6);
    let here = world.unit(me);
    let rays = world.mission.iter().flat_map(|mission| &mission.rays);
    here.side == 0
        && rays
            .filter(|ray| ray.warning.is_none_or(|left| left < SOON))
            .any(|ray| touch(ray.from - here.position, ray.to - ray.from, here.size, ray.radius + CLOSE).is_some())
}

impl Fixture {
    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self {
            kind,
            position,
            velocity,
            yaw,
            armor,
            shut,
            wait,
            warning,
            burning,
            aim,
            sweep,
            off,
            struck,
            brushed,
            counted,
            holds,
        } = self;
        sum.add((*kind as i64) << 1 | i64::from(*shut));
        for value in [yaw, wait, warning, burning] {
            sum.add(i64::from(*value));
        }
        sum.fp(*armor);
        sum.add(i64::from(*struck));
        // Nothing of this is ever there while near misses aren't rewarded.
        if let Some((missed, at)) = brushed {
            sum.fp(*missed);
            sum.vec3(*at);
            sum.add(i64::from(*counted));
        }
        if *holds > 0 {
            sum.add(i64::from(*holds));
        }
        for place in [position, velocity, aim, sweep, off] {
            sum.vec3(*place);
        }
    }
}
