//! The great shot that ends a mission. A cannon as long as a mech is tall waits in front of what falls, and
//! whoever gets there has it in both hands. So it is the same for every mech, whatever that carries. With its
//! fire held it gathers all it has for one beam, and let go once it is full it fires.
//!
//! What it is for lies at the bottom of a shaft, so it only gathers straight in front of that. And what falls
//! is faster than a mech is: only burning astern stays ahead of it, and only then does the cannon gather. The
//! cannon feeds the engines, so that costs nothing and lasts as long as the dash or the afterburner is held.
//! Meanwhile the mech is steered to all sides, and with nothing held it drifts in front of the shaft by itself.
//!
//! The cannon is heavy. It follows the eyes of its pilot late, and the more it holds the more it pulls to all
//! sides. It has to be on the heart when it is let go. From close enough it finds the rest of the way itself, and
//! a shot that missed leaves half of the charge for the next.

use crate::beam::AT_ONCE;
use crate::fixtures::FixtureKind;
use crate::loadout::Slot;
use crate::math::{Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, radians_per_tick, ticks};
use crate::mech::{Buttons, Input, Mech, look};
use crate::mission::Objective;
use crate::places::gravamen;
use crate::tuning::Tuning;
use crate::world::{Checksum, EventKind, World};

/// How the great shot is doing.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct GreatShot {
    /// How full it is, 0 to 1. At 1 it waits for the trigger to be let go.
    pub charge: Fp,
    /// Ticks left of its beam.
    pub burning: u16,
    /// The way it points.
    pub way: Vec3Fp,
    /// Ticks for which letting it go still hits. It goes on for a moment after it has slipped off the heart.
    pub sure: u8,
    /// Its beam was let go on the heart, and stays there.
    pub hits: bool,
    /// How far the engines are up that burn astern, 0 to 1.
    pub astern: Fp,
    /// How fast the pilot steers to the side and up meanwhile, in metres a second. Never along the way it falls.
    pub steers: Vec3Fp,
    /// Where its beam went in the last step, from and to, and whether the heart was in it. Worked out anew
    /// each time.
    pub line: Option<(Vec3Fp, Vec3Fp, bool)>,
}

/// Half as wide as its beam is.
pub(crate) const RADIUS: Fp = fp_int(20);
/// Its beam goes this far.
const REACH: Fp = fp_int(7_000);
/// How far off the heart it may point and still hit it, as the sine of the angle: 4.2 degrees.
pub const NEAR_ENOUGH: Fp = Fp::lit("0.0732");
/// Ticks that it is still good for after it has slipped off.
const LATE: u8 = 10;
/// What a shot that missed leaves of the charge.
const LEFT: Fp = Fp::lit("0.5");
/// How much faster than the falling head a dash astern is.
const GAINS: Fp = fp_int(26);
/// This near the face the air burns, and this far off a mech gets no further ahead.
const TOO_NEAR: Fp = fp_int(840);
const FAR_ENOUGH: Fp = fp_int(4_000);
/// How far off the shaft's own line a mech may be and still see down it: the cosine of 11 degrees.
const DOWN_THE_SHAFT: Fp = Fp::lit("0.9816");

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
        let Self { charge, burning, way, sure, hits, astern, steers, line: _ } = self;
        sum.fp(*charge);
        sum.add(i64::from(*burning));
        sum.vec3(*way);
        sum.add(i64::from(*sure) << 1 | i64::from(*hits));
        // Nobody else ever has any.
        if *astern > 0 || *steers != Vec3Fp::ZERO {
            sum.fp(*astern);
            sum.vec3(*steers);
        }
    }
}

/// What the great cannon makes of the mech that carries it. It is slow with it, but as fast as any other in a
/// dash, which the cannon feeds.
pub(crate) fn burdened(body: &Tuning) -> Tuning {
    let mut body = *body;
    for speed in [&mut body.walk_speed, &mut body.boost_speed, &mut body.climb_speed] {
        *speed = mul(*speed, Fp::lit("0.6"));
    }
    // Also for whoever plays with the old, short dash.
    body.dash_holds = Fp::ONE;
    body.dash_speed = body.head_gains + GAINS;
    body.quick_speed = body.dash_speed + fp_int(20);
    // What is up and down is steered.
    body.dash_level = fp_int(90);
    (body.dash_drain, body.quick_cost, body.heat_dash, body.heat_quick) = Default::default();
    body
}

/// Keeps its engines going, and a dash for as long as it is held: also after something threw it out of that.
pub(crate) fn feed(mech: &mut Mech, input: Input, tuning: &Tuning) {
    (mech.energy, mech.burnout) = (tuning.energy_max, false);
    mech.heat = Fp::ZERO;
    if input.buttons.has(Buttons::QUICK_BOOST) && mech.dash_ticks == 0 && mech.quick_ticks == 0 && mech.quick_windup == 0 {
        mech.quick_pressed = mech.quick_pressed.max(2);
    }
}

/// The mech burns astern for as long as the dash or the afterburner is held and it is told to go back, or nowhere.
/// What the pilot steers beside that takes nothing off its speed. Says what is left of the orders for its legs and
/// engines, and whether they were lit just now.
/// `heart` is where the shaft ends.
pub(crate) fn burn_astern(shot: &mut GreatShot, mech: &mut Mech, heart: Vec3Fp, input: Input) -> (Input, bool) {
    /// Seconds until they burn with all they have, and until they are out again.
    const LIT_IN: Fp = Fp::lit("0.5");
    const OUT_IN: Fp = Fp::lit("0.35");
    /// How fast the pilot can steer, how soon it does, and how fast the mech drifts back in front of the shaft.
    const STEERS: Fp = fp_int(120);
    const SOON: Fp = Fp::lit("0.09");
    const DRIFTS: Fp = fp_int(40);
    /// Further than this from the shaft's own line there is nothing to steer to.
    const ASIDE: Fp = fp_int(1_300);
    let asks = input.buttons.has(Buttons::QUICK_BOOST) || input.buttons.has(Buttons::AFTERBURNER) && input.move_forward <= 0;
    let eyes = look(input.yaw, 0);
    let burns = asks && eyes.z > Fp::lit("0.5") && (input.move_forward < 0 || input.buttons.has(Buttons::AFTERBURNER));
    let lit = burns && shot.astern == 0;
    let mut wanted = Vec3Fp::ZERO;
    if burns {
        shot.astern = (shot.astern + per_tick(Fp::ONE / LIT_IN)).min(Fp::ONE);
        let share = |stick: i8| Fp::from_num(stick) / 127;
        let up = i8::from(input.buttons.has(Buttons::JUMP)) - i8::from(input.buttons.has(Buttons::HOVER));
        // It looks astern, so its right is toward -x.
        let steered = (-mul(share(input.move_right), eyes.z), Fp::from_num(up));
        let off = mech.middle() - heart;
        let axis = |steered: Fp, off: Fp| {
            if steered == 0 {
                (-off / 4).clamp(-DRIFTS, DRIFTS)
            } else if off.abs() > ASIDE && off.signum() == steered.signum() {
                Fp::ZERO
            } else {
                mul(steered, STEERS)
            }
        };
        wanted = Vec3Fp { x: axis(steered.0, off.x), y: axis(steered.1, off.y), ..wanted };
    } else {
        shot.astern = (shot.astern - per_tick(Fp::ONE / OUT_IN)).max(Fp::ZERO);
    }
    shot.steers = shot.steers + (wanted - shot.steers).scaled(SOON);
    if !burns && shot.steers.length() < Fp::lit("0.5") {
        shot.steers = Vec3Fp::ZERO;
    }
    mech.position = mech.position + shot.steers.per_tick();
    if !burns {
        return (input, false);
    }
    let buttons = input.buttons.without(Buttons::AFTERBURNER).without(Buttons::JUMP).without(Buttons::HOVER);
    let input = Input { move_forward: -127, move_right: 0, buttons: buttons.with(Buttons::QUICK_BOOST), ..input };
    (input, lit)
}

/// Where the cannon pulls to while its pilot looks one way: slowly from side to side and up and down, and further
/// the more it holds.
fn pulled(mech: &Mech, charge: Fp, tick: u32) -> Vec3Fp {
    /// Degrees that it is pulled off when it is empty, and on top of that when it is full.
    const PULLS: (Fp, Fp) = (Fp::lit("0.8"), Fp::lit("4.2"));
    // One wave of so many ticks, 1 at most.
    let wave = |every: u32, from: u32| cos_sin(((tick % every) * 65_536 / every + from) as u16).1;
    let two = |slow: Fp, fast: Fp| mul(slow, Fp::lit("0.7")) + mul(fast, Fp::lit("0.3"));
    let most = PULLS.0 + mul(PULLS.1, charge);
    // 65,536 to a full turn.
    let off = |share: Fp| (mul(share, most) * 182).to_num::<i32>();
    let aside = off(two(wave(233, 0), wave(97, 9_000)));
    let up = off(mul(two(wave(171, 20_000), wave(79, 0)), Fp::lit("0.8")));
    look(mech.aim_yaw.wrapping_add(aside as u16), mech.aim_pitch.saturating_add(up as i16))
}

impl World {
    /// Whether the player has the great cannon in its hands.
    pub fn has_great_shot(&self) -> bool {
        self.mission
            .as_ref()
            .is_some_and(|mission| mission.outcome.is_none() && mission.goal().is_some_and(|goal| goal.great_shot))
    }

    /// Whether it is in its hands. It stays there once the mission is over.
    pub fn holds_great_cannon(&self) -> bool {
        self.mission.as_ref().and_then(|mission| mission.goal()).is_some_and(|goal| goal.great_shot)
    }

    /// Gathers, fires and burns. Says what is left of the player's orders for its own weapons.
    pub(crate) fn great_shot(&mut self, input: Input) -> Input {
        if !self.has_great_shot() {
            return input;
        }
        let held = input.buttons.has(Slot::RightHand.button());
        let mech = &self.mechs[0];
        let free = !mech.charging && mech.burn_ticks == 0 && mech.stagger_ticks == 0;
        let (lined_up, ahead) = (self.lined_up(), self.stays_ahead());
        let from = self.clear_of_walls(0, mech.muzzle(Slot::RightHand));
        let heart = self.to_the_heart(from);
        let shot = &self.mission.as_ref().expect("there is one").shot;
        let pulled = pulled(mech, shot.charge, self.tick);
        let tuning = self.tuning;
        let shot = &mut self.mission.as_mut().expect("there is one").shot;
        shot.line = None;
        if shot.burning > 0 {
            shot.burning -= 1;
            if let Some(heart) = heart.filter(|_| shot.hits) {
                shot.way = shot.way.turned_toward(heart, radians_per_tick(fp_int(26)));
            }
            let (way, hits) = (shot.way, shot.hits);
            self.burn_the_heart(from, way, hits);
        } else {
            /// How much of the way to where it is wanted it goes in a tick.
            const FOLLOWS: Fp = Fp::lit("0.14");
            shot.way =
                if shot.way == Vec3Fp::ZERO { pulled } else { (shot.way + (pulled - shot.way).scaled(FOLLOWS)).normalized() };
            let on_it = lined_up && heart.is_some_and(|heart| (shot.way - heart).length() < NEAR_ENOUGH);
            shot.sure = if on_it { LATE } else { shot.sure.saturating_sub(1) };
            if held && free && lined_up && ahead {
                if shot.charge == 0 {
                    self.events.push(crate::Event { mech: 0, kind: EventKind::GreatShotGathers });
                }
                shot.charge = (shot.charge + Fp::ONE / i32::from(ticks(tuning.shot_charge).max(1))).min(Fp::ONE);
                // So many small steps don't add up to exactly 1.
                if shot.charge > Fp::lit("0.998") {
                    shot.charge = Fp::ONE;
                }
            } else if held {
                // It waits.
            } else if shot.charge == Fp::ONE {
                shot.hits = shot.sure > 0;
                let lasts = if shot.hits { tuning.shot_burn } else { tuning.shot_burn / 2 };
                (shot.charge, shot.burning) = (if shot.hits { Fp::ZERO } else { LEFT }, ticks(lasts).max(1));
                self.events.push(crate::Event { mech: 0, kind: EventKind::GreatShotFired });
            } else {
                shot.lose(Fp::ONE / i32::from(ticks(tuning.shot_charge * 2).max(1)));
            }
        }
        Input { buttons: input.buttons.without(Slot::RightHand.button()), ..input }
    }

    /// How far a mech's engines are up to burn astern, 0 to 1. Only whoever has the great cannon does that.
    pub fn burns_astern(&self, mech: usize) -> Fp {
        self.mission.as_ref().filter(|_| mech == 0 && self.has_great_shot()).map_or(Fp::ZERO, |mission| mission.shot.astern)
    }

    /// Whether the player dashes away from what falls, which is all that is fast enough to stay ahead of it.
    pub fn stays_ahead(&self) -> bool {
        let mech = &self.mechs[0];
        mech.dashing() && mech.dash_way().z < Fp::lit("-0.4")
    }

    /// Metres from the face of what falls to the player.
    pub fn lead(&self) -> Fp {
        fp_int(gravamen::FACE) - self.mechs[0].position.z
    }

    /// Whether it is so close behind the player that the air burns.
    pub fn too_near(&self) -> bool {
        self.lead() < TOO_NEAR
    }

    /// How fast what falls comes nearer to the player, who holds the cannon.
    pub(crate) fn comes_nearer(&self) -> Option<Fp> {
        /// It isn't all there at once: ticks until it is.
        const BEGINS: u32 = 90;
        let mission = self.mission.as_ref().filter(|_| self.has_great_shot())?;
        // Nor does it while the player can only watch.
        if mission.shot.burning > 0 || self.spared {
            return Some(Fp::ZERO);
        }
        let lead = self.lead();
        let since = Fp::from_num(self.tick.saturating_sub(mission.since).min(BEGINS)) / BEGINS as i32;
        // It never runs anybody over, and nobody gets away from it.
        let near = ((lead - TOO_NEAR / 2) / 200).clamp(Fp::ZERO, Fp::ONE);
        let far = ((lead - FAR_ENOUGH) / 200).clamp(Fp::ZERO, Fp::ONE);
        Some(mul(mul(self.tuning.head_gains, since), near) + mul(GAINS, far))
    }

    /// Burns whoever let it come too near.
    pub(crate) fn scorch_before_it(&mut self) {
        /// Ticks from one bite of it to the next.
        const BITE: u32 = 6;
        if !self.has_great_shot() || !self.too_near() || !self.tick.is_multiple_of(BITE) || !self.mechs[0].alive() {
            return;
        }
        let damage = per_tick(self.tuning.plume_damage * BITE as i32) / 4;
        self.tell(0, EventKind::Burned { damage });
        self.scorch(0, damage);
    }

    /// Whoever has just taken the cannon looks back at what comes after them.
    pub(crate) fn turn_round(&mut self) {
        if self.has_great_shot() {
            (self.mechs[0].aim_yaw, self.mechs[0].aim_pitch) = (0x8000, 0);
        }
    }

    /// Where the heart is, at the end of the shaft.
    pub(crate) fn heart(&self) -> Option<Vec3Fp> {
        self.fixtures().iter().find(|fixture| fixture.kind == FixtureKind::Heart).map(|heart| heart.muzzle())
    }

    /// Whether the player is straight in front of the shaft, where the heart can be seen.
    pub fn lined_up(&self) -> bool {
        let Some(heart) = self.heart() else { return false };
        let off = self.mechs[0].middle() - heart;
        // The shaft opens toward -z.
        off.normalized().dot(Vec3Fp::ints(0, 0, -1)) > DOWN_THE_SHAFT
    }

    /// Where the great cannon waits to be taken, once the place has broken up.
    pub fn great_cannon(&self) -> Option<Vec3Fp> {
        let goal = self.mission.as_ref().filter(|mission| mission.outcome.is_none())?.goal()?;
        matches!(goal.objective, Objective::Take(_)).then_some(gravamen::CANNON)
    }

    /// The way to the heart, while there is one.
    fn to_the_heart(&self, from: Vec3Fp) -> Option<Vec3Fp> {
        let heart = self.fixtures().iter().find(|fixture| fixture.kind == FixtureKind::Heart && fixture.standing())?;
        Some((crate::combat::lead(from, &heart.unit(), AT_ONCE) - from).normalized())
    }

    fn burn_the_heart(&mut self, from: Vec3Fp, way: Vec3Fp, hits: bool) {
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
        // One that missed ends on the armor.
        let share = heart.filter(|_| hits).and_then(|index| {
            let unit = self.unit(first + index);
            let share = crate::combat::touch(from - unit.position, line, unit.size, RADIUS)?;
            Some((index, share))
        });
        let stops = self.first_touch(from, line).map_or(Fp::ONE, |(share, _)| share);
        let mission = self.mission.as_mut().expect("there is one");
        let Some((index, share)) = share else {
            mission.shot.line = Some((from, from + line.scaled(stops), false));
            return;
        };
        mission.shot.line = Some((from, from + line.scaled(share), true));
        let heart = &mut mission.fixtures[index];
        heart.armor = (heart.armor - damage).max(Fp::ZERO);
        if heart.armor == 0 {
            // Its guns go with it.
            for gun in mission.fixtures.iter_mut() {
                gun.armor = Fp::ZERO;
            }
            self.tell(first + index, EventKind::Destroyed { by: 0 });
        }
    }

    /// A hit makes the player's hands shake.
    pub(crate) fn shake(&mut self, damage: Fp) {
        /// What a hit of a hundred costs, as a share of a full charge, and the most that one can.
        const HIT: Fp = Fp::lit("0.05");
        const MOST: Fp = Fp::lit("0.1");
        if let Some(mission) = &mut self.mission {
            mission.shot.lose(mul(damage / 100, HIT).min(MOST));
        }
    }
}
