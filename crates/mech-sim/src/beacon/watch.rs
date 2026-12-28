//! Who holds the water and the fortress of Landfall besides its guns: Skates that come at whoever crosses, in pairs, Lancers
//! and Drummers in the base, and two Stokers beside what the lighthouse stands on.

use super::{BRACE, BRACE_LANDS};
use crate::arrivals::{FAR, Path};
use crate::fixtures::FixtureKind;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int};
use crate::mission::AWAY;
use crate::places::cape;
use crate::troops::TroopKind::{self, Drummer, Lancer, Skate, Stoker};
use crate::world::{EventKind, World};

/// The light mechs that there are. All but the Skates and the Stokers keep coming back.
pub(crate) const LIGHT: &[TroopKind] = &[
    Lancer, Lancer, Lancer, Lancer, Lancer, //
    Drummer, Drummer, Drummer, Stoker, Stoker, //
    Skate, Skate, Skate, Skate,
];
/// The first pair of Skates sets out when the player gets this far, and another after every so many metres, up to so many.
const FIRST: i32 = 5_000;
const APART: i32 = 2_100;
pub(super) const PAIRS: u8 = 4;
/// How near somebody has to come before a Stoker stirs, and how many ticks it takes to get up.
const HEARS: Fp = fp_int(330);
const RISES: u16 = 100;

impl World {
    /// Puts everybody where they are when it begins.
    pub(crate) fn man_the_keep(&mut self) {
        let battle = self.battle.as_mut().expect("just made");
        battle.troops.iter_mut().for_each(|troop| troop.down_ticks = AWAY);
        let stokers = battle.troops.iter_mut().filter(|troop| troop.kind == Stoker);
        for (troop, at) in stokers.zip(cape::POSTS) {
            troop.park(at, 0x8000);
            troop.down_ticks = 0;
        }
    }

    /// Calls whoever's time has come, and keeps the others away. `inside` says whether the player is in the base.
    pub(super) fn keep_watch(&mut self, inside: bool) {
        let me = self.unit(0);
        let first = self.mechs.len();
        let begins = self.keep().is_some_and(|keep| keep.gate == Some(self.tick));
        let Some(battle) = &mut self.battle else { return };
        for (index, troop) in battle.troops.iter_mut().filter(|troop| troop.side == 1).enumerate() {
            let gone = !troop.alive();
            match troop.kind {
                // Those only stand there once.
                Stoker if gone => troop.down_ticks = AWAY,
                Stoker => {
                    if (troop.position - me.position).length() < HEARS {
                        troop.wake(RISES);
                    }
                }
                Skate => {
                    // Whoever has been left behind out at sea turns back.
                    let behind = troop.position.z > me.position.z && (troop.position - me.position).length() > FAR;
                    if gone || behind {
                        troop.down_ticks = AWAY;
                    }
                }
                _ if !inside => troop.down_ticks = AWAY,
                // One after the other rather than all at once.
                _ if begins => troop.down_ticks = 30 + index as u16 * 9,
                _ => {}
            }
        }
        self.fall_on_them();
        let Some(keep) = self.mission.as_mut().and_then(|mission| mission.keep.as_mut()) else { return };
        let next = FIRST - APART * i32::from(keep.pairs);
        if inside || !me.alive || keep.pairs == PAIRS || me.position.z > next {
            return;
        }
        let pair = usize::from(keep.pairs);
        keep.pairs += 1;
        let battle = self.battle.as_ref().expect("there is one");
        let skates = battle.troops.iter().enumerate().filter(|(_, troop)| troop.side == 1 && troop.kind == Skate);
        let skates: Vec<usize> = skates.map(|(index, _)| index).skip(pair % 2 * 2).take(2).collect();
        for (index, side) in skates.into_iter().zip([-1, 1]) {
            self.send_skate(first, index, side);
        }
    }

    /// A brace takes along whoever of the light ones is under it when it comes down.
    fn fall_on_them(&mut self) {
        /// Half as wide as it is, and as high over its foot as somebody can be and still be struck.
        const WIDE: Fp = fp_int(22);
        const HIGH: Fp = fp_int(30);
        let first = self.mechs.len();
        let (Some(mission), Some(battle)) = (&mut self.mission, &self.battle) else { return };
        let Some(keep) = &mut mission.keep else { return };
        let mut struck = Vec::new();
        let braces = mission.fixtures.iter().filter(|fixture| fixture.kind == FixtureKind::Brace);
        for (brace, fallen) in braces.zip(&mut keep.fallen).filter(|(brace, fallen)| !brace.standing() && **fallen < BRACE_LANDS)
        {
            *fallen += 1;
            if *fallen < BRACE_LANDS {
                continue;
            }
            // Outward, and a little toward the sea.
            let side = if brace.position.x < 0 { Fp::NEG_ONE } else { Fp::ONE };
            let along = Vec2Fp::new(side * Fp::lit("0.97"), Fp::lit("0.24"));
            let under = |at: Vec3Fp| {
                let gap = at - brace.position;
                let (far, off) = (gap.flat().dot(along), gap.flat().dot(Vec2Fp::new(-along.z, along.x)));
                far > -WIDE && far < fp_int(BRACE) && off.abs() < WIDE && gap.y.abs() < HIGH
            };
            let troops = battle.troops.iter().enumerate();
            struck.extend(troops.filter(|(_, troop)| troop.alive() && under(troop.position)).map(|(index, _)| first + index));
        }
        for unit in struck {
            self.hurt(unit, 0, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
        }
    }

    /// Has one of them come in ahead of the player, from one side, to dive at them head on. By the time that it is there its
    /// gun spins already, because they pass each other in a second.
    fn send_skate(&mut self, first: usize, index: usize, side: i32) {
        /// Ticks that it takes to get there.
        const TAKES: i32 = 130;
        /// And after so many more it opens fire.
        const SPINS: u16 = 14;
        const ROOM: Fp = fp_int(12);
        let me = self.unit(0);
        let there = me.position + me.velocity.scaled(Fp::from_num(TAKES) / 60);
        let mut to = Vec3Fp { y: me.position.y.max(Fp::ZERO), ..there } + Vec3Fp::ints(side * 65, 85, -600);
        while !self.arena.is_open(to, ROOM) {
            to.y += ROOM;
        }
        let from = to + Vec3Fp::ints(side * 560, 340, -760);
        self.enlist(index, Skate);
        let troop = &mut self.battle.as_mut().expect("there is one").troops[index];
        (troop.position, troop.velocity, troop.yaw) = (from, Vec3Fp::ZERO, 0x8000);
        (troop.grounded, troop.target, troop.down_ticks) = (false, Some(0), 0);
        (troop.gun.windup, troop.misses) = (SPINS, false);
        let path = Path { shortest: TAKES, fast: fp_int(900), ..Path::default() };
        self.set_out(first + index, from, to, Vec3Fp::ZERO, &path);
        self.tell(first + index, EventKind::Respawned);
    }
}
