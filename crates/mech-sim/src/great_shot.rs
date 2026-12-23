//! The great shot that ends a mission: with its fire held, a mech gathers all it has for one beam. It takes the
//! place of whatever is in its right hand, so it is the same for every mech.
//!
//! While it gathers, the mech is braced and slow, and what hits it costs it some of the charge. So does every
//! dash, and nothing gathers while one is held. Letting go before it is full lets it leak away again.

use crate::beam::AT_ONCE;
use crate::fixtures::FixtureKind;
use crate::loadout::Slot;
use crate::math::{Fp, Vec3Fp, fp_int, mul, radians_per_tick, ticks};
use crate::mech::Input;
use crate::world::{Checksum, EventKind, World};

/// How the great shot is doing.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct GreatShot {
    /// How full it is, 0 to 1. At 1 it waits for the trigger to be let go.
    pub charge: Fp,
    /// Ticks left of its beam.
    pub burning: u16,
    /// The way it points, while it gathers or burns.
    pub way: Vec3Fp,
    /// Where its beam went in the last step, from and to, and whether the heart was in it. Worked out anew
    /// each time.
    pub line: Option<(Vec3Fp, Vec3Fp, bool)>,
}

/// Half as wide as its beam is.
pub(crate) const RADIUS: Fp = fp_int(12);
/// Its beam goes this far.
const REACH: Fp = fp_int(3_000);
/// How far off the middle of the view the heart may be for it to be aimed at: the cosine of 14 degrees.
const NEAR_THE_VIEW: Fp = Fp::lit("0.97");

impl GreatShot {
    /// It holds the mech down.
    pub fn braces(&self) -> bool {
        self.charge > 0 || self.burning > 0
    }

    /// Takes this share of a full charge off it.
    pub(crate) fn lose(&mut self, share: Fp) {
        self.charge = (self.charge - share).max(Fp::ZERO);
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { charge, burning, way, line: _ } = self;
        sum.fp(*charge);
        sum.add(i64::from(*burning));
        sum.vec3(*way);
    }
}

impl World {
    /// Whether the player has the great shot in place of what is in its right hand.
    pub fn has_great_shot(&self) -> bool {
        self.mission
            .as_ref()
            .is_some_and(|mission| mission.outcome.is_none() && mission.goal().is_some_and(|goal| goal.great_shot))
    }

    /// Gathers, fires and burns. Says what is left of the player's orders for its own weapons.
    pub(crate) fn great_shot(&mut self, input: Input) -> Input {
        /// What a dash costs, as a share of a full charge.
        const DODGE: Fp = Fp::lit("0.2");
        if !self.has_great_shot() {
            return input;
        }
        let held = input.buttons.has(Slot::RightHand.button());
        let mech = &self.mechs[0];
        // A dash that is held costs no more of it, but nothing gathers either.
        let dashes = mech.dash_ticks > 0;
        let free = !mech.charging && mech.burn_ticks == 0 && mech.stagger_ticks == 0;
        let from = self.clear_of_walls(0, mech.muzzle(Slot::RightHand));
        let want = self.at_the_heart(from).unwrap_or_else(|| (self.looked_at(0) - from).normalized());
        let dodged = self.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::QuickBoost { .. }));
        let tuning = self.tuning;
        let shot = &mut self.mission.as_mut().expect("there is one").shot;
        shot.line = None;
        if shot.burning > 0 {
            shot.burning -= 1;
            shot.way = shot.way.turned_toward(want, radians_per_tick(fp_int(26)));
            let way = shot.way;
            self.burn_the_heart(from, way);
        } else {
            shot.way = want;
            if dodged {
                shot.lose(DODGE);
            }
            if held && dashes {
                // It waits.
            } else if held && free {
                if shot.charge == 0 {
                    self.events.push(crate::Event { mech: 0, kind: EventKind::GreatShotGathers });
                }
                shot.charge = (shot.charge + Fp::ONE / i32::from(ticks(tuning.shot_charge).max(1))).min(Fp::ONE);
                // So many small steps don't add up to exactly 1.
                if shot.charge > Fp::lit("0.998") {
                    shot.charge = Fp::ONE;
                }
            } else if shot.charge == Fp::ONE {
                (shot.charge, shot.burning) = (Fp::ZERO, ticks(tuning.shot_burn).max(1));
                self.events.push(crate::Event { mech: 0, kind: EventKind::GreatShotFired });
            } else {
                shot.lose(Fp::ONE / i32::from(ticks(tuning.shot_charge / 2).max(1)));
            }
        }
        Input { buttons: input.buttons.without(Slot::RightHand.button()), ..input }
    }

    /// The way to the heart, if it is near the middle of the view.
    fn at_the_heart(&self, from: Vec3Fp) -> Option<Vec3Fp> {
        let mech = &self.mechs[0];
        let heart = self.fixtures().iter().find(|fixture| fixture.kind == FixtureKind::Heart && fixture.standing())?;
        let way = (crate::combat::lead(from, &heart.unit(), AT_ONCE) - from).normalized();
        (way.dot(crate::mech::look(mech.aim_yaw, mech.aim_pitch)) > NEAR_THE_VIEW).then_some(way)
    }

    fn burn_the_heart(&mut self, from: Vec3Fp, way: Vec3Fp) {
        let line = way.scaled(REACH);
        let time = Fp::from_num(ticks(self.tuning.heart_holds).max(1));
        let damage = FixtureKind::Heart.armor(&self.tuning) / time + Fp::lit("0.1");
        let first = self.first_fixture();
        // Whatever else is in it doesn't last.
        for victim in 1..self.crowd() {
            let unit = self.unit(victim);
            let there = crate::combat::touch(from - unit.position, line, unit.size, RADIUS);
            if unit.side == 1 && unit.alive && there.is_some() {
                self.hurt(victim, 0, fp_int(60), Fp::ZERO, Default::default());
            }
        }
        let heart = self.fixtures().iter().position(|fixture| fixture.kind == FixtureKind::Heart && fixture.standing());
        let share = heart.and_then(|index| {
            let unit = self.unit(first + index);
            let share = crate::combat::touch(from - unit.position, line, unit.size, RADIUS)?;
            Some((index, share))
        });
        let mission = self.mission.as_mut().expect("there is one");
        let Some((index, share)) = share else {
            mission.shot.line = Some((from, from + line, false));
            return;
        };
        mission.shot.line = Some((from, from + line.scaled(share), true));
        let heart = &mut mission.fixtures[index];
        heart.armor = (heart.armor - damage).max(Fp::ZERO);
        if heart.armor == 0 {
            // Its guns go with it.
            for gun in mission.fixtures[index..].iter_mut() {
                gun.armor = Fp::ZERO;
            }
            self.tell(first + index, EventKind::Destroyed { by: 0 });
        }
    }

    /// A hit makes the player's hands shake.
    pub(crate) fn shake(&mut self, damage: Fp) {
        /// What a hit of a hundred costs, as a share of a full charge, and the most that one can.
        const HIT: Fp = Fp::lit("0.09");
        const MOST: Fp = Fp::lit("0.2");
        if let Some(mission) = &mut self.mission {
            mission.shot.lose(mul(damage / 100, HIT).min(MOST));
        }
    }
}
