//! What sets the kinds of light mechs apart.
//!
//! None of them is hard to beat because it takes long to shoot down. Each warns before it fires, and each has a moment
//! in which it is easy prey: a Drummer that has to rest, a Stoker whose guns glow, a Skate on its way down, a Garfish that
//! stands still to aim, and a Grouper with somebody behind it. Four of them take their neighbors along when they go.
//!
//! The first two kinds are the old ones, and their numbers are the `[battle]` part of the tuning. Those of the others are
//! `[kinds]`, and mean nothing in a battle without them.

use super::{Battle, DROP_SPEED, LOOK, Troop, TroopKind, inside, roll, turned};
use crate::combat::{Weapon, lead};
use crate::cover::wide_of;
use crate::math::{Fp, Vec2Fp, Vec3Fp, approach, fp_int, mul, per_tick, radians_per_tick, ticks};
use crate::mech::forward;
use crate::mirror::turn;
use crate::tuning::Tuning;
use crate::units::{Size, Unit};
use crate::world::{Checksum, EventKind, World};

/// What only some kinds need. It is all zero for the others.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Knack {
    /// Where a heavy gun has taken aim, once it has flashed. For a machine gun it is the way its stream goes, as long as 1.
    pub sight: Vec3Fp,
    /// Ticks left of a dive.
    dive: u16,
    /// Ticks until its wreck bursts, and who shot it down.
    wreck: u16,
    by: u8,
}

/// Who the light mechs of the other side are in a large battle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Army {
    /// Those that nobody pilots: some of every kind that fits the place.
    #[default]
    Mixed,
    /// Lancers and a squad with rockets, the same as on the first side.
    Rockets,
}

/// The mixed army where there is ground, one after another, and in open space. Every five are a squad.
#[rustfmt::skip]
const ON_THE_GROUND: [TroopKind; 15] = {
    use TroopKind::{Drummer, Lancer, Skate, Stoker};
    [
        Lancer, Lancer, Drummer, Lancer, Lancer,
        Stoker, Lancer, Stoker, Drummer, Lancer,
        Skate, Skate, Stoker, Skate, Lancer,
    ]
};
const IN_SPACE: [TroopKind; 5] = {
    use TroopKind::{Garfish, Grouper};
    [Garfish, Garfish, Grouper, Garfish, Garfish]
};

impl Army {
    pub const ALL: [Self; 2] = [Self::Mixed, Self::Rockets];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Mixed => "mixed",
            Self::Rockets => "rockets",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|army| army.name() == name)
    }
}

/// A wreck that goes up in this tick.
pub(super) struct Wrecked {
    unit: usize,
    side: u8,
    kind: TroopKind,
    by: usize,
    at: Vec3Fp,
}

/// A stream begins this far short of its target, and climbs up to it.
const SHORT: Fp = fp_int(26);
/// One that isn't to hit goes by this far to the side.
const WIDE: Fp = fp_int(24);
/// A diving Skate pulls up this high over what it dives at.
const PULLS_UP: Fp = fp_int(16);
/// How long the wreck of one falls at most.
const LONGEST_FALL: Fp = fp_int(2);

impl Knack {
    pub fn add_to(&self, sum: &mut Checksum) {
        if *self == Self::default() {
            return;
        }
        let Self { sight, dive, wreck, by } = self;
        sum.vec3(*sight);
        sum.add(i64::from(*dive) << 32 | i64::from(*wreck) << 8 | i64::from(*by));
    }

    /// See [`World::mirrored`]. Nobody shot down what isn't a wreck.
    pub fn mirror(&mut self) {
        if self.wreck > 0 {
            turn(&mut self.by);
        }
    }
}

impl TroopKind {
    pub const ALL: [Self; 7] =
        [Self::Lancer, Self::Rocketeer, Self::Drummer, Self::Stoker, Self::Skate, Self::Garfish, Self::Grouper];

    pub const NAMES: [&'static str; 7] = ["lancer", "rocketeer", "drummer", "stoker", "skate", "garfish", "grouper"];

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// Whether it is always in the air, over ground too.
    pub fn flies(self) -> bool {
        matches!(self, Self::Skate | Self::Garfish | Self::Grouper)
    }

    /// Whether its gun glows and then fires something heavy that goes straight.
    pub fn fires_bolts(self) -> bool {
        matches!(self, Self::Lancer | Self::Stoker | Self::Garfish | Self::Grouper)
    }

    /// Whether it has a machine gun.
    pub fn streams(self) -> bool {
        matches!(self, Self::Drummer | Self::Skate)
    }

    pub fn size(self) -> Size {
        let (radius, height, middle) = match self {
            Self::Lancer | Self::Rocketeer => return Size::TROOP,
            Self::Drummer => (3, 13, 7),
            Self::Stoker => (5, 14, 8),
            Self::Skate => (4, 11, 6),
            Self::Garfish => (3, 12, 7),
            Self::Grouper => (5, 14, 7),
        };
        Size { radius: fp_int(radius), height: fp_int(height), middle: fp_int(middle) }
    }

    /// What it takes before it is destroyed.
    pub fn armor(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Lancer | Self::Rocketeer => tuning.troop_armor,
            Self::Drummer => tuning.drum_armor,
            Self::Stoker => tuning.stoke_armor,
            Self::Skate => tuning.skate_armor,
            Self::Garfish => tuning.gar_armor,
            Self::Grouper => tuning.group_armor,
        }
    }

    /// Seconds from when its gun begins to glow, or to spin, to the first shot.
    pub fn windup(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Lancer | Self::Rocketeer => tuning.lance_windup,
            Self::Drummer => tuning.drum_windup,
            Self::Stoker => tuning.stoke_windup,
            Self::Skate => tuning.skate_windup,
            Self::Garfish => tuning.gar_windup,
            Self::Grouper => tuning.group_windup,
        }
    }

    /// Damage of one of its shots.
    pub fn damage(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Lancer => tuning.lance_damage,
            Self::Rocketeer => tuning.rocket_damage,
            Self::Drummer | Self::Skate => tuning.chatter_damage,
            Self::Stoker => tuning.stoke_damage,
            Self::Garfish => tuning.gar_damage,
            Self::Grouper => tuning.group_damage,
        }
    }

    pub(super) fn weapon(self) -> Weapon {
        match self {
            Self::Lancer | Self::Garfish => Weapon::Cannon,
            Self::Rocketeer => Weapon::Missile,
            Self::Drummer | Self::Skate => Weapon::Rotary,
            Self::Stoker | Self::Grouper => Weapon::Plasma,
        }
    }

    /// How far from its target it likes to be.
    pub(super) fn range(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Lancer => tuning.troop_range,
            Self::Rocketeer => tuning.troop_range * 3 / 2,
            Self::Drummer => tuning.drum_range,
            Self::Stoker => tuning.stoke_range,
            Self::Skate => tuning.skate_range,
            Self::Garfish => tuning.gar_range,
            Self::Grouper => tuning.group_range,
        }
    }

    /// How fast it walks.
    pub(super) fn speed(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Drummer => tuning.drum_speed,
            Self::Stoker => tuning.stoke_speed,
            _ => tuning.troop_speed,
        }
    }

    pub(super) fn flying_accel(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Garfish => tuning.gar_accel,
            Self::Skate => tuning.skate_accel,
            // A little slower to turn than on its feet.
            _ => tuning.troop_accel * 2 / 3,
        }
    }

    pub(super) fn turn(self, tuning: &Tuning) -> Fp {
        if self == Self::Grouper { tuning.group_turn } else { tuning.troop_turn }
    }

    pub(super) fn reload(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Lancer | Self::Rocketeer => tuning.troop_reload,
            Self::Drummer => tuning.drum_reload,
            Self::Stoker => tuning.stoke_reload,
            Self::Skate => tuning.skate_reload,
            Self::Garfish => tuning.gar_reload,
            Self::Grouper => tuning.group_reload,
        }
    }

    pub(super) fn rounds(self, tuning: &Tuning) -> u16 {
        match self {
            Self::Rocketeer => tuning.rocket_count.to_num(),
            Self::Drummer => tuning.drum_rounds.to_num(),
            Self::Skate => tuning.skate_rounds.to_num(),
            Self::Stoker => 2,
            Self::Lancer | Self::Garfish | Self::Grouper => 1,
        }
    }

    pub(super) fn spread(self, tuning: &Tuning) -> Fp {
        if self.streams() { tuning.chatter_spread } else { tuning.troop_spread }
    }

    /// How many turns at a target it takes up when it opens fire: more for what is heavier to face.
    pub(super) fn turns(self) -> u16 {
        match self {
            Self::Drummer | Self::Grouper => 2,
            Self::Stoker => 3,
            _ => 1,
        }
    }

    /// Seconds before its shot in which its aim stands still, if it has a gun that does so.
    fn flash(self, tuning: &Tuning) -> Option<Fp> {
        match self {
            Self::Stoker => Some(tuning.stoke_flash),
            Self::Grouper => Some(tuning.group_flash),
            _ => None,
        }
    }

    /// The most of its kind that may have their guns busy with the same target.
    fn most_at_once(self, tuning: &Tuning) -> Option<usize> {
        match self {
            Self::Drummer => Some(tuning.drum_most.to_num()),
            Self::Stoker => Some(tuning.stoke_most.to_num()),
            Self::Grouper => Some(tuning.group_most.to_num()),
            _ => None,
        }
    }

    /// The game's numbers as its weapon has them.
    pub(super) fn arms(self, game: &Tuning) -> Tuning {
        match self {
            Self::Lancer | Self::Rocketeer => Tuning {
                cannon_damage: game.lance_damage,
                cannon_speed: game.lance_speed,
                cannon_windup: game.lance_windup,
                cannon_impact: game.lance_impact,
                cannon_push: game.lance_push,
                missile_count: game.rocket_count,
                missile_damage: game.rocket_damage,
                missile_speed: game.rocket_speed,
                missile_impact: game.rocket_impact,
                missile_gap: Fp::lit("0.1"),
                ..*game
            },
            Self::Garfish => Tuning {
                cannon_damage: game.gar_damage,
                cannon_speed: game.gar_bolt,
                cannon_impact: game.lance_impact,
                cannon_push: game.lance_push,
                ..*game
            },
            Self::Drummer | Self::Skate => Tuning {
                rotary_damage: game.chatter_damage,
                rotary_speed: game.chatter_speed,
                rotary_gap: game.chatter_gap,
                rotary_impact: game.chatter_impact,
                rotary_push: game.chatter_push,
                ..*game
            },
            Self::Stoker => Tuning {
                plasma_damage: game.stoke_damage,
                plasma_speed: game.stoke_bolt,
                plasma_size: game.stoke_size,
                plasma_blast: game.stoke_blast,
                plasma_impact: game.stoke_impact,
                plasma_push: game.stoke_push,
                ..*game
            },
            Self::Grouper => Tuning {
                plasma_damage: game.group_damage,
                plasma_speed: game.group_bolt,
                plasma_size: game.group_size,
                plasma_blast: game.group_blast,
                plasma_impact: game.group_impact,
                plasma_push: game.group_push,
                ..*game
            },
        }
    }

    /// What its wreck does to those of its side that are near, at the most, and how far that reaches.
    fn wreck(self, tuning: &Tuning) -> (Fp, Fp) {
        match self {
            Self::Lancer | Self::Rocketeer | Self::Garfish => (Fp::ZERO, Fp::ZERO),
            Self::Drummer => (tuning.drum_burst, tuning.drum_reach),
            Self::Stoker => (tuning.stoke_burst, tuning.stoke_reach),
            Self::Skate => (tuning.skate_burst, tuning.skate_reach),
            Self::Grouper => (tuning.group_burst, tuning.group_reach),
        }
    }
}

impl Troop {
    /// Where it looks from, which is where its aim begins.
    pub(super) fn eye(&self) -> Vec3Fp {
        self.unit().middle()
    }

    /// Whether it is on its way down at its target, and can't turn.
    pub fn dives(&self) -> bool {
        self.knack.dive > 0
    }

    /// Whether it has been shot down and its wreck is still to burst.
    pub fn is_falling(&self) -> bool {
        self.knack.wreck > 0
    }

    /// Whether its aim stands still, because its shot is about to come.
    pub fn flashes(&self) -> bool {
        self.gun.windup > 0 && self.knack.sight != Vec3Fp::ZERO
    }

    /// Whether whoever comes from this way comes from behind. `push` is the way they push it.
    fn is_behind(&self, push: Vec2Fp) -> bool {
        push != Vec2Fp::ZERO && push.normalized().dot(forward(self.yaw)) > Fp::lit("0.3")
    }

    /// As fast as it goes by itself.
    pub fn top_speed(&self, tuning: &Tuning, flies: bool) -> Fp {
        if flies { self.flying_speed(tuning) } else { self.kind.speed(tuning) }
    }

    pub(super) fn flying_speed(&self, tuning: &Tuning) -> Fp {
        match self.kind {
            TroopKind::Skate if self.dives() => tuning.skate_dive,
            TroopKind::Skate => tuning.skate_speed,
            TroopKind::Garfish => tuning.gar_speed,
            TroopKind::Grouper => tuning.group_speed,
            _ => tuning.space_troop_speed,
        }
    }

    /// What a hit takes off it: all it has, if that sets off a gun that glows.
    pub(super) fn takes(&self, damage: Fp, push: Vec2Fp, tuning: &Tuning) -> Fp {
        match self.kind {
            TroopKind::Stoker if self.gun.windup > 0 && damage >= tuning.stoke_spark => self.armor,
            // More than it has is more than it has.
            TroopKind::Grouper if self.is_behind(push) => mul(damage.min(fp_int(2_000)), tuning.group_behind / 100),
            _ => damage,
        }
    }

    /// It has just been destroyed by this unit. Its wreck may be good for something yet.
    pub(super) fn falls(&mut self, by: usize, tuning: &Tuning) {
        let wreck = match self.kind {
            TroopKind::Lancer | TroopKind::Rocketeer | TroopKind::Garfish => Fp::ZERO,
            // The rounds in the drum take a moment to catch.
            TroopKind::Drummer => tuning.drum_fuse,
            // Only what was in its guns.
            TroopKind::Stoker => {
                if self.gun.windup > 0 {
                    Fp::lit("0.05")
                } else {
                    Fp::ZERO
                }
            }
            TroopKind::Skate => LONGEST_FALL,
            TroopKind::Grouper => tuning.group_fuse,
        };
        self.knack = Knack::default();
        if wreck > 0 {
            (self.knack.wreck, self.knack.by) = (ticks(wreck).max(1), by as u8);
        }
    }

    /// One tick of a wreck that is still to burst, and whether it is this one.
    pub(super) fn wreck(&mut self, world: &World, units: &[Unit], me: usize) -> Option<Wrecked> {
        if self.knack.wreck == 0 {
            return None;
        }
        self.knack.wreck -= 1;
        let mut bursts = self.knack.wreck == 0;
        if self.kind == TroopKind::Skate {
            if world.arena.space.is_none() {
                self.velocity.y = approach(self.velocity.y, -DROP_SPEED, per_tick(world.tuning.gravity));
            }
            let way = self.velocity.per_tick();
            let touch = world.arena.first_touch_nearby(&world.props, self.position, way);
            self.position = self.position + way.scaled(touch.map_or(Fp::ONE, |(share, _)| share));
            let body = Unit { alive: true, ..self.unit() };
            let hits = |unit: &Unit| unit.alive && unit.side == self.side && inside(&body, unit).is_some();
            bursts |= touch.is_some() || units.iter().any(hits);
        }
        if !bursts {
            return None;
        }
        self.knack.wreck = 0;
        Some(Wrecked { unit: me, side: self.side, kind: self.kind, by: self.knack.by.into(), at: self.eye() })
    }
}

impl World {
    /// Makes the light mech at this place in [`Battle::troops`] one of this kind, as good as new.
    ///
    /// # Panics
    /// If there is no such light mech.
    pub fn enlist(&mut self, index: usize, kind: TroopKind) {
        let (flies, armor) = (kind.flies() && !self.light_ones_fly(), kind.armor(&self.tuning));
        let battle = self.battle.as_mut().expect("only a battle has light mechs");
        let troop = &mut battle.troops[index];
        if flies && !troop.kind.flies() {
            troop.position.y += super::OVER_GROUND;
            troop.grounded = false;
        }
        (troop.kind, troop.armor, troop.gun, troop.knack) = (kind, armor, Default::default(), Knack::default());
    }

    /// Makes the light mechs of the second side these. For the start of a battle.
    pub fn field(&mut self, army: Army) {
        let Some(battle) = self.battle.as_mut().filter(|_| army == Army::Mixed) else { return };
        let count = battle.troops.len();
        let tuning = &self.tuning;
        let (kinds, percent): (&[TroopKind], Fp) = match self.arena.space {
            Some(_) => (&IN_SPACE, fp_int(100) - tuning.fleet_less),
            None => (&ON_THE_GROUND, fp_int(100) + tuning.army_more),
        };
        let brings = (u32::from(battle.full_strength[1]) * percent.to_num::<u32>() / 100) as u16;
        (battle.full_strength[1], battle.strength[1]) = (brings, brings);
        (count / 2..count).zip(kinds.iter().cycle()).for_each(|(index, kind)| self.enlist(index, *kind));
    }

    /// Whether this light mech is one that flies here.
    pub fn is_flier(&self, troop: &Troop) -> bool {
        troop.kind.flies() || self.light_ones_fly()
    }

    /// The numbers of the weapon that a light mech has, if this unit is one.
    pub fn light_arms(&self, unit: usize) -> Option<&Tuning> {
        let troop = unit.checked_sub(self.mechs.len())?;
        self.battle.as_ref().filter(|battle| troop < battle.troops.len()).map(|battle| battle.arms_of(troop))
    }

    /// Hurts those of its own side that are near. Whoever shot it down gets the credit, and nothing of the blast.
    pub(super) fn wreck_bursts(&mut self, wrecked: &Wrecked) {
        let &Wrecked { unit, side, kind, by, at } = wrecked;
        let (damage, reach) = kind.wreck(&self.tuning);
        self.tell(unit, EventKind::WreckBurst { at, reach });
        self.blast_units(at, reach, damage, Fp::ZERO, self.tuning.wreck_push, by, Some(1 - side.min(1)));
    }
}

impl Battle {
    /// The numbers of the weapon that this light mech has.
    pub(crate) fn arms_of(&self, troop: usize) -> &Tuning {
        &self.arms[self.troops[troop].kind as usize]
    }

    /// Whether the `[kinds]` part of the tuning means anything here.
    pub(crate) fn has_new_kinds(&self) -> bool {
        self.troops.iter().any(|troop| !matches!(troop.kind, TroopKind::Lancer | TroopKind::Rocketeer))
    }

    /// Whether as many of its kind have their guns busy with this target as may.
    pub(super) fn enough_at_it(&self, index: usize, target: usize, tuning: &Tuning) -> bool {
        let me = &self.troops[index];
        me.kind.most_at_once(tuning).is_some_and(|most| {
            let same = |troop: &&Troop| troop.kind == me.kind && troop.side == me.side && troop.gun.windup + troop.gun.left > 0;
            let at_it = self.troops.iter().filter(same).filter(|troop| troop.target.map(usize::from) == Some(target));
            at_it.count() >= most
        })
    }

    /// Says where to go to one that doesn't just head for its post, and whether it is one.
    pub(super) fn goes_its_own_way(&mut self, index: usize, world: &World, units: &[Unit]) -> bool {
        let tuning = &world.tuning;
        let troop = &mut self.troops[index];
        let target = troop.target.map(|target| units[usize::from(target)]).filter(|target| target.alive);
        match (troop.kind, target) {
            // They plant their feet.
            (TroopKind::Stoker | TroopKind::Drummer, _) if troop.gun.windup > 0 || troop.gun.left > 0 => {
                troop.heading = Vec3Fp::ZERO;
                true
            }
            (TroopKind::Skate, Some(target)) => {
                if troop.dives() {
                    troop.knack.dive -= 1;
                    if troop.position.y < target.position.y + PULLS_UP && troop.heading.y < 0 {
                        troop.knack.dive = 0;
                    }
                    if troop.dives() {
                        return true;
                    }
                }
                if (world.tick + index as u32).is_multiple_of(LOOK) {
                    let way = circles(troop, &target, tuning, if index.is_multiple_of(2) { 1 } else { -1 });
                    troop.heading = clear_way(world, troop, way, index);
                }
                true
            }
            (TroopKind::Garfish, Some(target)) => {
                if troop.gun.windup > 0 {
                    troop.heading = Vec3Fp::ZERO;
                } else if (world.tick + index as u32 * 13).is_multiple_of(u32::from(ticks(tuning.gar_dart).max(1))) {
                    let way = darts(troop, &target, tuning, world.arena.space.is_some(), &mut self.dice);
                    troop.heading = clear_way(world, troop, way, index);
                }
                true
            }
            _ => false,
        }
    }

    /// What happens to its aim while its gun glows, and in the tick when the first shot goes.
    pub(super) fn takes_aim(&mut self, index: usize, world: &World, target: &Unit) {
        let tuning = &world.tuning;
        let speed = match &self.arms[self.troops[index].kind as usize] {
            arms if self.troops[index].kind.streams() => arms.rotary_speed,
            arms => arms.plasma_speed,
        };
        let troop = &mut self.troops[index];
        if let Some(flash) = troop.kind.flash(tuning)
            && troop.gun.windup <= ticks(flash)
            && troop.knack.sight == Vec3Fp::ZERO
        {
            let later = Unit { position: target.position + target.velocity.scaled(flash), ..*target };
            let point = lead(troop.muzzle(), &later, speed);
            troop.knack.sight = if troop.misses { wide_of(target, point, troop.muzzle(), &mut self.dice) } else { point };
        }
        if troop.kind.streams() && troop.gun.left > 0 {
            // It walks its fire up to them.
            let way = lead(troop.muzzle(), target, speed) - troop.muzzle();
            troop.knack.sight = (way - Vec3Fp::up(SHORT)).normalized();
            if troop.kind == TroopKind::Skate {
                // Past them and not into them, and from there it goes straight.
                let over = target.position + Vec3Fp::up(PULLS_UP / 2) - troop.position;
                (troop.heading, troop.knack.dive) = (over.normalized(), ticks(tuning.skate_time));
            }
        }
    }

    /// Swings a stream toward its target, which it is slow to follow.
    pub(super) fn swings(&mut self, index: usize, world: &World, target: &Unit) {
        let (tuning, speed) = (&world.tuning, self.arms[self.troops[index].kind as usize].rotary_speed);
        let troop = &mut self.troops[index];
        let from = troop.muzzle();
        let way = lead(from, target, speed) - from;
        let line = way.flat().normalized();
        let side = Vec2Fp::new(-line.z, line.x).scaled(if index.is_multiple_of(2) { WIDE } else { -WIDE });
        let want = if troop.misses { way + Vec3Fp::ZERO.with_flat(side) } else { way };
        let turn = if troop.kind == TroopKind::Skate { tuning.skate_turn } else { tuning.drum_turn };
        troop.knack.sight = troop.knack.sight.turned_toward(want.normalized(), radians_per_tick(turn)).normalized();
    }

    /// Whether this one is where it can open fire from: a Skate has to be over its target to dive at it.
    pub(super) fn is_in_place(&self, index: usize, target: &Unit, tuning: &Tuning) -> bool {
        let troop = &self.troops[index];
        troop.kind != TroopKind::Skate
            || !troop.dives() && (tuning.skate_height == 0 || troop.position.y > target.position.y + tuning.skate_height / 2)
    }
}

/// Round a target and over it, one way or the other.
fn circles(troop: &Troop, target: &Unit, tuning: &Tuning, hand: i32) -> Vec3Fp {
    /// So many metres off its circle it goes for that and nothing else.
    const FAR_OFF: Fp = fp_int(60);
    let gap = (troop.position - target.position).flat();
    let far = gap.length();
    let out = if far == 0 { forward(troop.yaw) } else { gap.normalized() };
    let share = |off: Fp| (off / FAR_OFF).clamp(Fp::NEG_ONE, Fp::ONE);
    let (outward, up) = (share(tuning.skate_range - far), share(target.position.y + tuning.skate_height - troop.position.y));
    let round = Vec2Fp::new(-out.z, out.x).scaled((Fp::ONE - outward.abs()) * hand);
    (Vec3Fp::up(up).with_flat(round + out.scaled(outward))).normalized()
}

/// Off to one side of its target or the other, never straight at it or away.
fn darts(troop: &Troop, target: &Unit, tuning: &Tuning, in_space: bool, dice: &mut u32) -> Vec3Fp {
    /// So many metres from where it likes to be it goes straight there.
    const FAR_OFF: Fp = fp_int(140);
    /// How high it stays over the ground.
    const LOWEST: Fp = fp_int(24);
    let gap = troop.position - target.position;
    let out = if gap.flat() == Vec2Fp::ZERO { forward(troop.yaw) } else { gap.flat().normalized() };
    // From -90 to 90 degrees off its left or its right.
    let (way, tilt) = (roll(dice), Fp::from_bits(i32::from(roll(dice)) * 2 - 65_536));
    let side = Vec2Fp::new(-out.z, out.x).scaled(if way.is_multiple_of(2) { Fp::ONE } else { Fp::NEG_ONE });
    let side = turned(side, (way / 8).wrapping_sub(4_096));
    let outward = ((tuning.gar_range - gap.length()) / FAR_OFF).clamp(Fp::NEG_ONE, Fp::ONE);
    let mut up = tilt * 3 / 4;
    if !in_space {
        let high = gap.y;
        up = if high < LOWEST {
            up.abs()
        } else if high > LOWEST * 4 {
            -up.abs()
        } else {
            up
        };
    }
    (Vec3Fp::up(up).with_flat(side.scaled(Fp::ONE - outward.abs() / 2) + out.scaled(outward))).normalized()
}

/// That way, or round what is in it.
fn clear_way(world: &World, troop: &Troop, way: Vec3Fp, hand: usize) -> Vec3Fp {
    const FEELER: Fp = fp_int(50);
    let from = troop.eye();
    world.arena.feel_ahead(&world.props, from, from + way.scaled(FEELER * 2), FEELER, hand)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Arena, Input, Loadout};

    /// A full mech at the origin and these of a kind on the other side, standing where they are put.
    fn before(kind: TroopKind, places: &[(i32, i32)]) -> World {
        let count = places.len();
        let mut world = World::for_battle(Arena::flat(2_000), Tuning::default(), [&[Loadout::default()], &[]], count);
        world.mechs[0].position = Vec3Fp::ZERO;
        (0..count * 2).for_each(|index| world.enlist(index, kind));
        for (index, troop) in world.battle.as_mut().unwrap().troops.iter_mut().enumerate() {
            troop.position = match index.checked_sub(count) {
                Some(index) => Vec3Fp::new(fp_int(places[index].0), troop.position.y, fp_int(places[index].1)),
                None => Vec3Fp::ints(index as i32 * 40, 0, 1_500),
            };
            troop.down_ticks = if index < count { u16::MAX } else { 0 };
        }
        world
    }

    fn troop(world: &World, index: usize) -> &Troop {
        let troops = &world.battle.as_ref().unwrap().troops;
        &troops[troops.len() / 2 + index]
    }

    /// Hits one of them with as much as a bolt of a full mech's cannon, from this way.
    fn hit(world: &mut World, index: usize, way: Vec2Fp) {
        let unit = world.mechs.len() + world.battle.as_ref().unwrap().troops.len() / 2 + index;
        let damage = world.tuning.cannon_damage;
        world.hurt(unit, 0, damage, Fp::ZERO, way);
    }

    fn wait(world: &mut World, steps: u32) {
        (0..steps).for_each(|_| world.step(&[Input::default()]));
    }

    const AWAY: Vec2Fp = Vec2Fp::new(Fp::ZERO, Fp::NEG_ONE);

    #[test]
    fn a_stoker_blows_up_only_while_its_guns_glow() {
        let start = || before(TroopKind::Stoker, &[(0, -180), (16, -180), (400, -180)]);
        let mut world = start();
        hit(&mut world, 0, AWAY);
        assert!(troop(&world, 0).alive(), "one bolt isn't enough while they are cold");

        let mut world = start();
        while troop(&world, 0).gun.windup == 0 {
            wait(&mut world, 1);
            assert!(world.tick < 600, "it never opened fire");
        }
        assert!(world.heavy_at(0).iter().any(|heavy| !heavy.flies), "nothing told of it");
        let armor = world.mechs[0].armor;
        hit(&mut world, 0, AWAY);
        assert!(!troop(&world, 0).alive());
        wait(&mut world, 10);
        assert!(!troop(&world, 1).alive(), "the one beside it has {}", troop(&world, 1).armor);
        assert!(troop(&world, 2).armor == world.tuning.stoke_armor);
        assert_eq!((world.mechs[0].kills, world.mechs[0].armor), (2, armor), "whoever shot it gets both, and none of the blast");
    }

    #[test]
    fn a_drum_goes_up_a_moment_later_and_from_one_to_the_next() {
        let mut world = before(TroopKind::Drummer, &[(0, -160), (16, -160), (32, -160), (300, -160)]);
        hit(&mut world, 0, AWAY);
        assert!(!troop(&world, 0).alive() && troop(&world, 1).alive());
        wait(&mut world, 40);
        let left: Vec<bool> = (0..4).map(|index| troop(&world, index).alive()).collect();
        assert_eq!(left, [false, false, false, true]);
        assert_eq!(world.mechs[0].kills, 3);
    }

    #[test]
    fn a_grouper_has_its_tanks_behind_it() {
        for (way, falls) in [(AWAY, false), (-AWAY, true)] {
            let mut world = before(TroopKind::Grouper, &[(0, -200)]);
            // It looks back at the mech.
            world.battle.as_mut().unwrap().troops[1].yaw = 0x8000;
            hit(&mut world, 0, way);
            assert_eq!(!troop(&world, 0).alive(), falls, "{way:?} {:?}", troop(&world, 0));
        }
    }

    #[test]
    fn a_skate_comes_down_on_the_others() {
        let mut world = before(TroopKind::Skate, &[(0, -150), (0, -150)]);
        world.enlist(3, TroopKind::Lancer);
        let below = &mut world.battle.as_mut().unwrap().troops[3];
        (below.position, below.grounded) = (Vec3Fp::ints(0, 0, -150), true);
        (world.battle.as_mut().unwrap().troops[2].velocity, world.tuning.troop_speed) = (Vec3Fp::ZERO, Fp::ZERO);
        hit(&mut world, 0, Vec2Fp::ZERO);
        assert!(troop(&world, 0).is_falling() && troop(&world, 1).alive());
        wait(&mut world, 120);
        assert!(!troop(&world, 0).is_falling() && !troop(&world, 1).alive(), "it fell to {:?}", troop(&world, 0).position);
        assert_eq!(world.mechs[0].kills, 2);
    }
}
