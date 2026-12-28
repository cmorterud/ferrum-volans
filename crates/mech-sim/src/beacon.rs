//! The fortress of Landfall while it is taken apart: what feeds it, what holds its lighthouse up, and the gate that
//! comes down behind whoever got in.
//!
//! Nothing in it is only there to be shot at until it is gone. A dynamo sits in a shell that hardly anything gets
//! through. It strikes at whoever comes near, and has to open its shell to cool after that, which is the time to hit it.
//! A blade goes through the shell at any time, and so does a mast that is brought down on it. The braces of the
//! lighthouse burn through in its own light, if somebody gets that to sweep over them. With both gone it hangs on one
//! last hinge, and once that is cut it goes over, across its own fortress.

use crate::arena::{Arena, Solid, block};
use crate::combat::Weapon;
use crate::fixtures::{Fixture, FixtureKind};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, ticks};
use crate::mission::{AWAY, Outcome};
use crate::places::cape;
use crate::tuning::Tuning;
use crate::units::Unit;
use crate::world::{Checksum, EventKind, World};
use std::sync::Arc;

mod watch;

pub(crate) use watch::LIGHT;

/// How many dynamos there are. Each feeds a part of the fortress, see [`quarter`].
pub const DYNAMOS: usize = 3;

/// The tick by which the light over the sea has found whoever comes, which does nothing to them.
pub const LIGHT_FINDS: u32 = 264;
/// Ticks after the lighthouse came loose: when its lamp breaks off at the neck, when the rest of it lies across the terrace, and
/// when the lamp has come down in the basin. Nothing of that hurts anybody any more, so it is only seen and heard.
pub const LIGHT_BREAKS: u32 = 264;
pub const LIGHT_LANDS: u32 = 378;
pub const LIGHT_SPLASHES: u32 = 504;

/// Ticks that a brace takes to come down once its foot is broken, and how far out it reaches when it lies there.
pub const BRACE_LANDS: u16 = 162;
pub const BRACE: i32 = 392;

/// The great leaf that comes down once somebody is through.
const LEAF: Solid = block(0, -5_028, 160, 10, 0, 104);

/// What a dynamo is doing. It goes from one of these to the next for as long as somebody is near.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Dynamo {
    /// Shut, for this many ticks at least.
    #[default]
    Ready,
    Rests(u16),
    /// About to strike at whoever is within its reach, in so many ticks.
    Gathers(u16),
    /// It has struck, and cools with its shell up, for so many ticks.
    Open(u16),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keep {
    pub dynamos: [Dynamo; DYNAMOS],
    /// The tick that the gate came down in.
    pub gate: Option<u32>,
    /// The other side's full mech has come, and has been driven off.
    pub(crate) met: bool,
    pub(crate) routed: bool,
    /// Ticks since each of the two braces broke, up to when it lies there.
    fallen: [u16; 2],
    /// How many pairs have come at the player out at sea.
    pairs: u8,
}

/// Which of the dynamos feeds a place: the two yards have one each, and the terrace and the hill the third.
pub fn quarter(at: Vec3Fp) -> usize {
    match (at.z > cape::STEPS_UP, at.x < 0) {
        (true, true) => 0,
        (true, false) => 1,
        (false, _) => 2,
    }
}

impl Keep {
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { dynamos, gate, met, routed, fallen, pairs } = self;
        for dynamo in dynamos {
            let (kind, left) = match *dynamo {
                Dynamo::Ready => (0, 0),
                Dynamo::Rests(left) => (1, left),
                Dynamo::Gathers(left) => (2, left),
                Dynamo::Open(left) => (3, left),
            };
            sum.add(kind << 16 | i64::from(left));
        }
        sum.add(gate.map_or(-1, i64::from));
        sum.add(i64::from(fallen[0]) << 16 | i64::from(fallen[1]));
        sum.add(i64::from(*pairs) << 2 | i64::from(*met) << 1 | i64::from(*routed));
    }
}

impl Weapon {
    /// What goes through a shell, a brace or a hinge in one blow.
    fn cuts_through(self) -> bool {
        matches!(self, Self::Blade | Self::Greatsword | Self::Hammer)
    }
}

impl World {
    /// How the fortress is doing, where there is one.
    pub fn keep(&self) -> Option<&Keep> {
        self.mission.as_ref()?.keep.as_ref()
    }

    /// Whether it is about the one who holds the cliff now.
    pub(crate) fn duels_on_the_cliff(&self) -> bool {
        self.keep().is_some_and(|keep| keep.met && !keep.routed)
    }

    /// Whether the light mechs only look on: they leave a duel to the one who guards the lighthouse, and nobody fights on once
    /// that falls.
    pub(crate) fn light_ones_hold_fire(&self) -> bool {
        self.duels_on_the_cliff() || self.light_falls().is_some()
    }

    /// Ticks since the lighthouse came loose.
    pub fn light_falls(&self) -> Option<u32> {
        let mission = self.mission.as_ref().filter(|mission| mission.keep.is_some())?;
        (mission.outcome == Some(Outcome::Won)).then(|| self.tick - mission.ended)
    }

    /// What of a blow gets through to what the fortress stands on. What was struck with has just been told.
    pub(crate) fn gets_through(&self, victim: usize, damage: Fp) -> Fp {
        let first = self.first_fixture();
        let Some((mission, keep)) = self.mission.as_ref().and_then(|mission| Some((mission, mission.keep.as_ref()?))) else {
            return damage;
        };
        let fixture = &mission.fixtures[victim - first];
        if !fixture.kind.is_held() {
            return damage;
        }
        let blow = self.events.last().filter(|event| event.mech == victim);
        if let Some(EventKind::Hit { weapon, .. }) = blow.map(|event| event.kind)
            && weapon.cuts_through()
        {
            return fixture.armor;
        }
        let nth = mission.fixtures.iter().filter(|other| other.kind == FixtureKind::Dynamo);
        let nth = nth.take_while(|other| other.position != fixture.position).count();
        let shut = fixture.kind == FixtureKind::Dynamo && !matches!(keep.dynamos[nth], Dynamo::Open(_));
        if shut { mul(damage, self.tuning.dynamo_shell / 100) } else { damage }
    }

    /// One tick of the fortress. The guns have fired and everything that falls has moved.
    pub(crate) fn run_the_keep(&mut self) {
        let Some(mut mission) = self.mission.take() else { return };
        let Some(mut keep) = mission.keep.take() else {
            self.mission = Some(mission);
            return;
        };
        let (tuning, first, me) = (self.tuning, self.first_fixture(), self.unit(0));
        let (mut broken, mut strikes) = (Vec::new(), Vec::new());
        let inside = mission.goal > 0;
        if inside && keep.gate.is_none() {
            keep.gate = Some(self.tick);
            self.arena = Arc::new(Arena::clone(&self.arena).with_changed(&[], &[LEAF], false));
            self.tell(0, EventKind::GateFell);
        }
        if inside && mission.outcome.is_none() {
            let all = mission.fixtures.iter().enumerate().filter(|(_, fixture)| fixture.kind == FixtureKind::Dynamo);
            for ((index, fixture), dynamo) in all.zip(&mut keep.dynamos).filter(|((_, fixture), _)| fixture.standing()) {
                let was = *dynamo;
                *dynamo = was.next(near(&me, fixture.position, tuning.dynamo_hears), &tuning);
                match (was, *dynamo) {
                    (Dynamo::Gathers(_), Dynamo::Open(_)) => {
                        self.tell(first + index, EventKind::DynamoStrikes);
                        strikes.push((first + index, fixture.muzzle()));
                    }
                    (Dynamo::Ready | Dynamo::Rests(_), Dynamo::Gathers(_)) => self.tell(first + index, EventKind::DynamoGathers),
                    _ => {}
                }
            }
            broken.extend(self.fell_on(&mission.fixtures));
            broken.extend(burnt_through(&mission.fixtures, &mission.rays, first));
        }
        // What isn't fed any more doesn't shoot.
        let dynamos = mission.fixtures.iter().filter(|fixture| fixture.kind == FixtureKind::Dynamo);
        let dark: Vec<bool> = dynamos.map(|dynamo| !dynamo.standing()).collect();
        for fixture in &mut mission.fixtures {
            let fed = fixture.kind.is_gun() && fixture.kind != FixtureKind::Lamp && fixture.position.z < cape::ASHORE;
            if fed && fixture.standing() && dark[quarter(fixture.position)] {
                fixture.go_dark();
            }
        }
        if let Some(lamp) = mission.fixtures.iter_mut().find(|fixture| fixture.kind == FixtureKind::Lamp) {
            match mission.goal {
                // It is after nobody else now.
                BRACES => lamp.hurry(ticks(tuning.lamp_rests)),
                // It finds nobody who is behind it.
                goal if goal > BRACES => lamp.go_dark(),
                _ => {}
            }
        }
        keep.met |= mission.goal == DUEL && self.mechs.get(1).is_some_and(|rival| rival.alive());
        let goal = mission.goal;
        let routs = goal > DUEL && !keep.routed;
        keep.routed |= routs;
        mission.keep = Some(keep);
        self.mission = Some(mission);
        if routs && self.unit(1).alive {
            self.hurt(1, 0, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
        }
        if self.keep().is_some_and(|keep| keep.routed)
            && let Some(rival) = self.mechs.get_mut(1)
        {
            // Whoever lost that doesn't come back.
            rival.down_ticks = rival.down_ticks.max(AWAY);
        }
        if let Some(battle) = self.battle.as_mut().filter(|_| goal >= DUEL) {
            // The base is dark, and nobody sends for more of the light ones.
            let gone = battle.troops.iter_mut().filter(|troop| troop.down_ticks > 0);
            gone.for_each(|troop| troop.down_ticks = AWAY);
        }
        self.keep_watch(inside);
        for (unit, from) in strikes {
            self.strike_round(unit, from);
        }
        for index in broken {
            self.break_down(first + index);
        }
    }

    /// Whoever of the other side is close by when a dynamo lets go of what it has gathered.
    fn strike_round(&mut self, unit: usize, from: Vec3Fp) {
        let Tuning { dynamo_reach, dynamo_damage: damage, gun_impact, .. } = self.tuning;
        for victim in 0..self.mechs.len() {
            let other = self.unit(victim);
            if other.side == 0 && near(&other, from, dynamo_reach) {
                self.tell(victim, EventKind::Blasted { damage, by: unit });
                let away = (other.position - from).flat().normalized();
                self.hurt(victim, unit, damage, gun_impact, away.scaled(fp_int(60)));
            }
        }
    }

    /// What is under a mast or a tower that has just come down, and what stood on one that has just come loose.
    fn fell_on(&self, fixtures: &[Fixture]) -> Vec<usize> {
        let mut struck = Vec::new();
        let mut take = |hit: &dyn Fn(&Fixture) -> bool| {
            struck.extend(fixtures.iter().enumerate().filter(|(_, one)| one.standing() && hit(one)).map(|(index, _)| index));
        };
        for event in &self.events {
            let EventKind::LandmarkFell { landmark } = event.kind else { continue };
            let wear = self.wear(landmark);
            let lane = self.arena.landmarks[landmark].loose(&wear).lane(wear.yaw);
            take(&|one| one.kind.is_held() && !one.shut && lane.holds(one.position.flat(), one.unit().size.radius));
        }
        for one in self.ruins.toppling.iter().filter(|one| one.left + 1 == one.takes) {
            let blocks = &self.arena.landmarks[one.landmark].blocks;
            take(&|one| blocks.iter().any(|block| block.closest(one.position) == one.position));
        }
        struck
    }

    /// Ends one of them, whatever it still took.
    fn break_down(&mut self, unit: usize) {
        let first = self.first_fixture();
        let Some(mission) = &mut self.mission else { return };
        let fixture = &mut mission.fixtures[unit - first];
        // A gun that has gone dark still falls with what it stands on.
        fixture.shut = false;
        let damage = fixture.armor;
        self.tell(unit, EventKind::Blasted { damage, by: 0 });
        self.end_fixture(unit, 0);
    }
}

/// Whether somebody is alive and this near.
fn near(unit: &Unit, to: Vec3Fp, reach: Fp) -> bool {
    let gap = unit.middle() - to;
    // By the axes first, because the square of a long way off would not fit.
    unit.alive && gap.x.abs().max(gap.y.abs()).max(gap.z.abs()) < reach && gap.length() < reach
}

impl Dynamo {
    /// What it does one tick later. `wakes` says whether somebody is near enough.
    fn next(self, wakes: bool, tuning: &Tuning) -> Self {
        match self {
            Self::Rests(left) if left > 1 => Self::Rests(left - 1),
            Self::Ready | Self::Rests(_) if wakes => Self::Gathers(ticks(tuning.dynamo_gathers)),
            Self::Ready | Self::Rests(_) => Self::Ready,
            Self::Gathers(left) if left > 1 => Self::Gathers(left - 1),
            Self::Gathers(_) => Self::Open(ticks(tuning.dynamo_opens)),
            Self::Open(left) if left > 1 => Self::Open(left - 1),
            Self::Open(_) => Self::Rests(ticks(tuning.dynamo_rests)),
        }
    }
}

/// Which goal is about the braces, and which about the one who guards the hinge.
const BRACES: usize = 2;
const DUEL: usize = 3;

/// The braces that the light burns through in this tick.
fn burnt_through(fixtures: &[Fixture], rays: &[crate::Ray], first: usize) -> Vec<usize> {
    /// So near to where its beam ends is in it.
    const NEAR: Fp = fp_int(30);
    let lamps = rays.iter().filter(|ray| ray.warning.is_none() && fixtures[ray.gun - first].kind == FixtureKind::Lamp);
    let ends: Vec<Vec3Fp> = lamps.map(|ray| ray.to).collect();
    let in_it = |fixture: &Fixture| {
        ends.iter().any(|end| {
            let gap = (*end - fixture.position).flat();
            gap.x.abs() < NEAR && gap.z.abs() < NEAR && gap.length() < NEAR
        })
    };
    let braces = fixtures.iter().enumerate().filter(|(_, one)| one.kind == FixtureKind::Brace && one.standing() && !one.shut);
    braces.filter(|(_, one)| in_it(one)).map(|(index, _)| index).collect()
}
