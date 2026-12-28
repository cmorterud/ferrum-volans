//! A duel in a burning ship: blades and nothing else, in halls that come down one after another.
//!
//! In each hall the two fight until the rival has lost enough or the hall can't take any more. Then it goes: its gate
//! blows open, whatever still hangs in its roof comes down, and a wall of fire comes through it from behind. Whoever
//! isn't out of there in time burns.
//!
//! The blades never go out here and never get hot, because there is nothing else to fight with. Everywhere else they
//! are what they always were.

use crate::blade::Stance;
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, per_tick, ticks};
use crate::mech::Mech;
use crate::mission::{Mission, MissionKind, Objective, Outcome};
use crate::places::candlemas::{self, HALLS, LEAVES, LOOSE, MIDDLE, SPINE, WALL};
use crate::props::PropKind;
use crate::tuning::Tuning;
use crate::units::Size;
use crate::vents::Blow;
use crate::world::{Checksum, EventKind, World};

/// How the ship is burning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blaze {
    /// Which of the [`HALLS`] they fight in.
    pub hall: usize,
    /// Ticks until it goes by itself, and how many there were.
    pub left: u32,
    pub total: u32,
    /// It is going, for so many ticks. 0 is not yet.
    pub going: u32,
    /// Everything further back than this z is on fire.
    pub front: Fp,
    /// How wide the ring is that the fire leaves free in the last hall.
    pub ring: Fp,
    /// Ticks for which each of the things that come down has done so, girders first. 0 is one that still holds.
    pub loose: Vec<u16>,
    /// Ticks since the side of the last hall tore off and let its air out. 0 is not yet. It is only to be seen: nobody is
    /// drawn out through it, and nobody gets out that way.
    pub torn: u32,
    /// Ticks until the rival is through the first gate, which they cut open for themselves. Nothing happens before that.
    pub enters: u16,
    /// Ticks until the next one.
    next: u16,
    dice: u32,
}

/// Ticks that a girder groans before it falls, and that a plate shakes before it does.
pub const GROANS: u16 = 45;
pub const SHAKES: u16 = 75;
/// What a girder falls at, in m/s2.
const PULL: i32 = 62;
/// Ticks that it takes to come down after that.
const FALLS: u16 = 121;
/// Nothing counts on after this.
const LONG_AGO: u16 = 2_000;
/// How wide the ring is at first, and in the end.
const RING: (i32, i32) = (215, 84);
/// Ticks from one bite of a fire to the next.
const BITE: u32 = 6;
/// The side of the last hall goes once the rival has only this much of all their armor left, or a good third of its time
/// is over. They come into it with a quarter, and keep so many percent of it for as long as it holds.
const TEARS: Fp = Fp::lit("0.16");
const HOLDS_OUT: i32 = 6;
/// This much of its armor the rival can lose while both are on the way to the next hall, in percent.
const ON_THE_WAY: i32 = 8;

/// Ticks from the first cut in the gate to when the rival is through it, and the one in which what they cut out of it
/// is kicked in.
pub const ENTERS: u16 = 264;
pub const KICKS: u16 = 165;
/// They follow it this much later.
const FOLLOWS: u16 = 16;

/// Where the rival is, so many ticks after they began to cut, and how fast along z.
fn enters_at(since: u16) -> (Fp, Fp) {
    let (from, to) = (candlemas::BEHIND.z, candlemas::THROUGH.z);
    let (since, takes) = (since.saturating_sub(KICKS + FOLLOWS), ENTERS - KICKS - FOLLOWS);
    let part = |ticks: u16| Fp::from_num(ticks.min(takes)) / Fp::from_num(takes);
    // Fast through the hole, and slower and slower after it.
    let at = |ticks: u16| Fp::ONE - mul(Fp::ONE - part(ticks), Fp::ONE - part(ticks));
    let z = from + mul(to - from, at(since));
    (z, if since == 0 { Fp::ZERO } else { (z - from - mul(to - from, at(since - 1))) * crate::TICKS_PER_SECOND })
}

/// How high the underside of a girder is, so many ticks after it began to groan.
pub fn hangs_at(ticks: u16) -> Fp {
    let falls = i32::from(ticks.saturating_sub(GROANS).min(FALLS));
    // Half of g t^2, with t in ticks. In whole centimetres, which is as much as fits.
    (fp_int(candlemas::HANGS) - Fp::from_num(falls * falls * PULL / 72) / 100).max(Fp::ZERO)
}

impl Blaze {
    pub(crate) fn new(tuning: &Tuning) -> Self {
        let total = u32::from(ticks(tuning.hall_time));
        Self {
            hall: 0,
            left: total,
            total,
            going: 0,
            front: fp_int(HALLS[0].from),
            ring: fp_int(RING.0),
            loose: vec![0; LOOSE],
            torn: 0,
            enters: ENTERS,
            next: 200,
            dice: 9_157,
        }
    }

    /// The next hall, or this one's end.
    pub(crate) fn go_on(&mut self, objective: Objective, tuning: &Tuning) {
        if matches!(objective, Objective::Reach(_)) {
            self.going = 1;
            return;
        }
        self.hall = (self.hall + 1).min(HALLS.len() - 1);
        let time = if self.is_last() { tuning.last_hall_time } else { tuning.hall_time };
        self.total = u32::from(ticks(time));
        (self.left, self.going, self.next) = (self.total, 0, 150);
        self.front = fp_int(HALLS[self.hall].from);
    }

    pub fn is_last(&self) -> bool {
        self.hall + 1 == HALLS.len()
    }

    /// How near the hall is to its end, from 0 to 1.
    pub fn gone(&self) -> Fp {
        if self.going > 0 { Fp::ONE } else { Fp::ONE - Fp::from_num(self.left) / Fp::from_num(self.total.max(1)) }
    }

    fn roll(&mut self, most: usize) -> usize {
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.dice >> 16) as usize % most.max(1)
    }

    /// Whether a place is in the fire of the hall. The one of the vents is not part of it.
    pub fn burns(&self, at: Vec3Fp) -> bool {
        at.z > self.front || self.is_last() && at.z < HALLS[self.hall].from && (at.flat() - MIDDLE).length() > self.ring
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { hall, left, total, going, front, ring, loose, torn, enters, next, dice } = self;
        for value in [*hall as u32, *left, *total, *going, *torn, u32::from(*enters), u32::from(*next), *dice] {
            sum.add(i64::from(value));
        }
        sum.fp(*front);
        sum.fp(*ring);
        loose.iter().for_each(|ticks| sum.add(i64::from(*ticks)));
    }
}

impl World {
    /// Ticks since the ship began to go up for good: once the duel in it is won, or it has lasted too long.
    pub fn ship_goes(&self) -> Option<u32> {
        let mission = self.mission.as_ref()?;
        let late = mission.blaze.as_ref()?.left == 0;
        (mission.outcome? == Outcome::Won || late).then(|| self.tick - mission.ended)
    }

    /// How the ship burns, if this is the duel in it.
    pub fn blaze(&self) -> Option<&Blaze> {
        self.mission.as_ref()?.blaze.as_ref()
    }

    /// Whether the rival is still on their way in. Nobody fights before that, and nothing hurts them.
    pub(crate) fn is_cutting_in(&self) -> bool {
        self.blaze().is_some_and(|blaze| blaze.enters > 0)
    }

    /// Another tick of the rival's way in: they stand behind the gate, and then come through the hole in it.
    fn cut_in(&mut self, blaze: &mut Blaze) {
        blaze.enters -= 1;
        let (z, speed) = enters_at(ENTERS - blaze.enters);
        let mech = &mut self.mechs[1];
        (mech.position, mech.velocity) = (Vec3Fp::new(Fp::ZERO, Fp::ZERO, z), Vec3Fp::new(Fp::ZERO, Fp::ZERO, speed));
        mech.grounded = true;
        if ENTERS - blaze.enters == KICKS {
            self.tell(1, EventKind::KickedIn);
        }
    }

    /// Whether there is nothing to fight with here but blades, which never go out.
    pub fn blades_only(&self) -> bool {
        self.sabers || self.is_down_to_blades()
    }

    /// The same where a mission has come to that, in a place that was built for it and by its rules.
    pub fn is_down_to_blades(&self) -> bool {
        self.mission.as_ref().is_some_and(|mission| mission.kind == MissionKind::Flashover)
            || self.plunge().is_some_and(crate::Plunge::is_bare)
    }

    /// Whether one rival is all that there is to this mission, or what it comes down to for now.
    pub(crate) fn is_a_duel(&self) -> bool {
        let guarded = || {
            self.mission
                .as_ref()
                .and_then(|mission| mission.goal())
                .is_some_and(|goal| matches!(goal.objective, Objective::Beat(_)))
        };
        self.is_down_to_blades()
            || self.is_the_dark_duel()
            || self.plunge().is_some()
            || self.rend().is_some_and(|rend| rend.parted.is_some())
            || self.duels_on_the_cliff()
            || self.giant.is_some() && guarded()
            || self.meets_at_the_bow()
    }

    /// Whom it is a duel with, and how much of its armor is left, from 0 to 1.
    pub fn duel_with(&self) -> Option<(usize, Fp)> {
        let rival = self.mechs.get(1).filter(|_| self.is_a_duel())?;
        Some((1, if rival.alive() { rival.armor / self.rig(1).body.armor_max } else { Fp::ZERO }))
    }

    /// The door that the player has to be through before the fire is, if the hall goes.
    pub fn next_door(&self) -> Option<Vec3Fp> {
        let blaze = self.blaze().filter(|blaze| blaze.going > 0 && !blaze.is_last())?;
        self.mission.as_ref()?.outcome.is_none().then(|| Vec3Fp::ints(0, 24, HALLS[blaze.hall].to - 10))
    }

    /// Makes this a duel of nothing but blades, or a duel like any other again. Everybody has theirs in their hand from
    /// the start, it never goes out, and no other weapon does anything. Unlike the numbers in the tuning it is over with this
    /// fight.
    pub fn only_sabers(&mut self, so: bool) {
        self.sabers = so;
        if so {
            self.light_the_blades();
        }
    }

    /// Lights both blades before the first step.
    pub(crate) fn light_the_blades(&mut self) {
        self.mechs.iter_mut().for_each(|mech| mech.blade.stance = Stance::Drawn);
    }

    /// What hangs in the roof isn't in anybody's way yet.
    pub(crate) fn hang_the_girders(&mut self) {
        for loose in (0..LOOSE).filter(|loose| candlemas::is_girder(*loose)) {
            self.props[candlemas::prop_of(loose)].broken = true;
        }
    }

    /// What a hit on this mech comes to in a duel of blades, and how much armor it can't cost it yet: the rival holds
    /// out until the hall that they are in has to go.
    pub(crate) fn in_a_duel(&self, victim: usize, by: usize, damage: Fp) -> (Fp, Fp) {
        let own = &self.tuning;
        let share = match (own.parries(), victim) {
            (true, 0) => own.parry_player,
            (true, _) => own.parry_rival,
            (false, 0) => own.duel_player,
            (false, _) => own.duel_rival,
        };
        let kept = match self.mission.as_ref().and_then(Mission::goal).map(|goal| goal.objective) {
            _ if victim == 0 => 0,
            _ if self.is_cutting_in() => 100,
            _ if self.blaze().is_some_and(|blaze| blaze.is_last() && blaze.torn == 0) => HOLDS_OUT,
            Some(Objective::Beat(left)) => left,
            _ => {
                let mission = self.mission.as_ref().expect("a duel is a mission");
                let next = mission.kind.goals()[mission.goal.min(mission.kind.goals().len())..].iter();
                let last = mission.kind.goals()[..mission.goal].iter().rev();
                let percent = |goal: &crate::Goal| if let Objective::Beat(left) = goal.objective { Some(left) } else { None };
                let (next, last) = ({ next }.find_map(percent).unwrap_or(0), { last }.find_map(percent).unwrap_or(100));
                // It may have come here with more than that, because the hall went first.
                (last - ON_THE_WAY).max(next)
            }
        };
        // It takes a blade to bring it that low: no fire does it.
        let kept = Fp::from_num(kept) + if victim != 0 && by == victim { Fp::ONE } else { Fp::ZERO };
        // What it had when the way began is no less than that, or it is already spared.
        let kept = mul(self.rigs[victim].body.armor_max, kept / 100);
        (mul(damage, share / 100), kept.min(self.mechs[victim].armor))
    }

    /// Another tick of the fire, and of all that comes down.
    pub(crate) fn burn_down(&mut self) {
        let Some(mut blaze) = self.mission.as_mut().and_then(|mission| mission.blaze.take()) else { return };
        if blaze.enters > 0 {
            self.cut_in(&mut blaze);
            self.mission.as_mut().expect("it was there").blaze = Some(blaze);
            return;
        }
        let over = self.mission.as_ref().is_some_and(|mission| mission.outcome.is_some());
        let hall = HALLS[blaze.hall];
        if blaze.going > 0 {
            if blaze.going == 1 {
                self.tell(0, EventKind::HallGoes { hall: blaze.hall });
                for leaf in blaze.hall * 2..(blaze.hall * 2 + 2).min(LEAVES) {
                    self.props[leaf].broken = true;
                }
            }
            blaze.going += 1;
            if blaze.going > u32::from(ticks(self.tuning.front_waits)) {
                blaze.front = (blaze.front - per_tick(self.tuning.front_speed)).max(fp_int(hall.to));
            }
        } else if !over {
            blaze.left = blaze.left.saturating_sub(1);
            if blaze.is_last() {
                let (wide, narrow) = (fp_int(RING.0), fp_int(RING.1));
                blaze.ring = wide - mul(wide - narrow, blaze.gone());
                if blaze.torn == 0 && (blaze.left * 5 < blaze.total * 3 || self.duel_with().is_some_and(|(_, left)| left < TEARS))
                {
                    self.tell(0, EventKind::SideGoes);
                    blaze.torn = 1;
                }
            } else if blaze.hall == 0 {
                // It began at the stern.
                blaze.front = fp_int(hall.from) - blaze.gone() * 60;
            }
        }
        blaze.torn += u32::from(blaze.torn > 0);
        if !over {
            self.shake_loose(&mut blaze);
        }
        self.bring_down(&mut blaze);
        if !over {
            self.singe(&blaze);
        }
        self.mission.as_mut().expect("it was there").blaze = Some(blaze);
        if !over {
            self.throw_out_of_the_well();
        } else if self.is_leaving(1) && !self.mechs[1].lost.left {
            // The last cut went through the arm without the blade, and it stays behind.
            let way = self.mechs[1].position - self.mechs[0].position;
            self.take_arm(1, Slot::LeftHand, way);
        }
    }

    /// Picks what gives way next.
    fn shake_loose(&mut self, blaze: &mut Blaze) {
        let mine = |world: &Self, loose: usize| {
            let solid = &world.arena.props()[candlemas::prop_of(loose)].solid;
            candlemas::hall_at(solid.middle().z) == blaze.hall
        };
        let holds: Vec<usize> = (0..LOOSE).filter(|loose| blaze.loose[*loose] == 0 && mine(self, *loose)).collect();
        if blaze.going > 0 {
            // Everything that is left, as the fire comes to it.
            for loose in holds {
                let solid = &self.arena.props()[candlemas::prop_of(loose)].solid;
                let soon = if candlemas::is_girder(loose) { 150 } else { 50 };
                if solid.max.z > blaze.front - fp_int(soon) {
                    self.give_way(blaze, loose);
                }
            }
            return;
        }
        blaze.next = blaze.next.saturating_sub(1);
        if blaze.next > 0 || holds.is_empty() {
            return;
        }
        // Rather one near somebody, or nobody would ever see them fall.
        let at = self.mechs[blaze.roll(2) % self.mechs.len()].position.flat();
        let picks: Vec<usize> = (0..3).map(|_| holds[blaze.roll(holds.len())]).collect();
        let far = |loose: &usize| (self.arena.props()[candlemas::prop_of(*loose)].solid.nearest(at) - at).length();
        let loose = picks.into_iter().min_by_key(far).expect("three of them");
        self.give_way(blaze, loose);
        // Faster and faster.
        let gap = if candlemas::is_girder(loose) { self.tuning.girder_gap } else { self.tuning.plate_gap };
        blaze.next = ticks(mul(gap, Fp::lit("1.25") - blaze.gone() / 2)).max(1);
    }

    fn give_way(&mut self, blaze: &mut Blaze, loose: usize) {
        blaze.loose[loose] = 1;
        self.tell(0, EventKind::GivesWay { loose });
    }

    fn bring_down(&mut self, blaze: &mut Blaze) {
        for loose in 0..LOOSE {
            let ticks = blaze.loose[loose];
            if ticks == 0 || ticks == LONG_AGO {
                continue;
            }
            blaze.loose[loose] = ticks + 1;
            let prop = candlemas::prop_of(loose);
            if !candlemas::is_girder(loose) {
                if ticks == SHAKES {
                    self.props[prop].broken = true;
                    self.tell(0, EventKind::CameDown { loose });
                }
                continue;
            }
            let (above, below) = (hangs_at(ticks), hangs_at(ticks + 1));
            if above > 0 {
                self.fall_on(prop, above, below);
            }
            if above > 0 && below == 0 {
                self.props[prop] = crate::PropState::default();
                self.tell(0, EventKind::CameDown { loose });
            }
        }
    }

    /// Whoever is under a girder as it goes by is struck by it once: as it comes to the top of their head.
    fn fall_on(&mut self, prop: usize, above: Fp, below: Fp) {
        let solid = self.arena.props()[prop].solid;
        let tall = solid.max.y;
        for index in 0..self.mechs.len() {
            let mech = &self.mechs[index];
            let head = mech.position.y + Size::MECH.height;
            let under = solid.under(mech.position.flat(), Size::MECH.radius + fp_int(2));
            let over = self.mission.as_ref().is_some_and(|mission| mission.outcome.is_some());
            if over || !mech.alive() || !under || !(above > head && below <= head && below + tall > mech.position.y) {
                continue;
            }
            let (damage, impact) = (self.tuning.girder_damage, self.tuning.girder_impact);
            // Out from under it.
            let off = (mech.position - solid.middle()).flat();
            let along_x = solid.max.x - solid.min.x > solid.max.z - solid.min.z;
            let way = if along_x { Vec2Fp::new(Fp::ZERO, off.z) } else { Vec2Fp::new(off.x, Fp::ZERO) };
            self.tell(index, EventKind::Crushed { damage });
            self.hurt(index, index, damage, impact, way.normalized().scaled(fp_int(70)));
        }
    }

    /// Burns whoever is in the fire.
    fn singe(&mut self, blaze: &Blaze) {
        if !self.tick.is_multiple_of(BITE) {
            return;
        }
        for index in 0..self.mechs.len() {
            let mech = &self.mechs[index];
            if !mech.alive() {
                continue;
            }
            let at = mech.position;
            let erupts = |vent: &crate::Vent| matches!(vent.blow(self.tick), Blow::Erupts(_)) && vent.holds(at);
            let rate = if at.z > blaze.front {
                self.tuning.front_burn
            } else if blaze.burns(at) {
                self.tuning.ring_burn
            } else if self.arena.vents.iter().any(erupts) {
                self.tuning.vent_burn
            } else {
                continue;
            };
            self.scald(index, per_tick(rate * BITE as i32));
        }
    }

    fn scald(&mut self, index: usize, damage: Fp) {
        self.tell(index, EventKind::Burned { damage });
        self.scorch(index, damage);
    }

    /// The fire down in the well throws back whoever falls into it, and what is left of the deck over them goes.
    fn throw_out_of_the_well(&mut self) {
        /// Up to where the deck was and a little more, against gravity.
        const UP: Fp = fp_int(118);
        for index in 0..self.mechs.len() {
            let mech = &self.mechs[index];
            if !mech.alive() || mech.position.y > candlemas::WELL + 14 || mech.velocity.y > fp_int(20) {
                continue;
            }
            let at = mech.position.flat();
            let props = self.arena.clone();
            for (state, prop) in self.props.iter_mut().zip(props.props()) {
                let plate = prop.kind == PropKind::Section && prop.solid.max.y == 0;
                state.broken |= plate && prop.solid.under(at, Size::MECH.radius * 2);
            }
            // Toward the way down the middle, which holds.
            let side = if at.x < 0 { Fp::ONE } else { Fp::NEG_ONE };
            let mech = &mut self.mechs[index];
            mech.velocity = Vec3Fp::new(side * 26, UP, mech.velocity.z / 2);
            (mech.grounded, mech.landing_ticks) = (false, 0);
            mech.energy = mech.energy.max(self.rigs[index].body.energy_max / 2);
            self.scald(index, self.tuning.well_burn);
        }
    }

    /// The way out of whatever is about to hurt a mech where it is, for one that looks out for itself.
    pub(crate) fn out_of_the_fire(&self, me: usize) -> Option<Vec2Fp> {
        let blaze = self.blaze()?;
        let mech = &self.mechs[me];
        // Where it will be in a moment.
        let at = mech.position + Vec3Fp::ZERO.with_flat(mech.velocity.flat().scaled(Fp::lit("0.25")));
        let flat = at.flat();
        let hall = HALLS[blaze.hall];
        let ahead = Vec2Fp::new(Fp::ZERO, Fp::NEG_ONE);
        if at.z > blaze.front - fp_int(22) {
            return Some(ahead);
        }
        if blaze.is_last() && blaze.going == 0 {
            let off = MIDDLE - flat;
            if off.length() > blaze.ring - fp_int(14) {
                return Some(off.normalized());
            }
        }
        // What comes down on it.
        for loose in (0..LOOSE).filter(|loose| candlemas::is_girder(*loose)) {
            let ticks = blaze.loose[loose];
            if !(GROANS / 2..GROANS + FALLS).contains(&ticks) {
                continue;
            }
            let solid = &self.arena.props()[candlemas::prop_of(loose)].solid;
            if solid.under(mech.position.flat(), Size::MECH.radius + fp_int(7)) {
                let off = (mech.position - solid.middle()).flat();
                let along_x = solid.max.x - solid.min.x > solid.max.z - solid.min.z;
                let sign = |value: Fp| if value < 0 { Fp::NEG_ONE } else { Fp::ONE };
                return Some(if along_x { Vec2Fp::new(Fp::ZERO, sign(off.z)) } else { Vec2Fp::new(sign(off.x), Fp::ZERO) });
            }
        }
        for vent in &self.arena.vents {
            let off = flat - vent.at;
            if vent.blow(self.tick) != Blow::Quiet && off.length() < vent.radius + fp_int(8) {
                return Some(if off == Vec2Fp::ZERO { ahead } else { off.normalized() });
            }
        }
        // Off the deck, or off a plate that shakes.
        if (hall.to..hall.from).contains(&at.z.to_num::<i32>()) && !self.deck_holds(blaze, flat) {
            return Some(Vec2Fp::new(if flat.x < 0 { Fp::ONE } else { Fp::NEG_ONE }, Fp::ZERO));
        }
        None
    }

    /// The way to the middle of the hall, longer the nearer the walls are: 0 out in the open and about 1 against one.
    pub(crate) fn off_the_walls(&self, me: usize) -> Vec2Fp {
        const ROOM: i32 = 95;
        let Some(blaze) = self.blaze() else { return Vec2Fp::ZERO };
        let hall = HALLS[blaze.hall];
        let at = self.mechs[me].position;
        let middle = Vec2Fp::new(Fp::ZERO, fp_int((hall.from + hall.to) / 2));
        let half = [WALL, (hall.from - hall.to) / 2];
        let off = middle - at.flat();
        let part = |off: Fp, half: i32| {
            let near = (off.abs() - fp_int(half - ROOM)).max(Fp::ZERO) / ROOM;
            if off < 0 { -near } else { near }
        };
        Vec2Fp::new(part(off.x, half[0]), part(off.z, half[1])).scaled(Fp::lit("1.3"))
    }

    /// Whether there is deck here that will still be there in a moment.
    fn deck_holds(&self, blaze: &Blaze, at: Vec2Fp) -> bool {
        self.arena.ground_at(at) == 0
            || at.x.abs() > WALL
            || (0..LOOSE).filter(|loose| !candlemas::is_girder(*loose)).any(|loose| {
                let prop = &self.arena.props()[candlemas::prop_of(loose)];
                blaze.loose[loose] == 0 && prop.solid.nearest(at) == at
            })
    }

    /// Where to run to while the hall goes: through the door, and then well into the next one. Nothing once it is there.
    pub(crate) fn way_to_the_next_hall(&self, me: usize) -> Option<Vec2Fp> {
        let blaze = self.blaze()?;
        let at = self.mechs[me].position;
        let goes = blaze.going > 0 && !blaze.is_last();
        // One that was slow is still on its way when the fight goes on.
        let next = if goes { blaze.hall + 1 } else { blaze.hall };
        let left = candlemas::hall_at(at.z).min(next.checked_sub(1)?);
        let (door, beyond) = (HALLS[left].to, HALLS[left + 1].from);
        let inside = fp_int(beyond - if goes { 110 } else { 12 });
        if at.z < inside {
            return None;
        }
        // Not round the corner, but first in front of the door.
        let lined_up = at.x.abs() < candlemas::DOOR - 14;
        let z = if lined_up { inside - fp_int(40) } else { fp_int(door + 26) };
        // Over the well, along what holds.
        let over = left == 2 && at.x.abs() > SPINE - 6;
        let z = if over && at.z > door + 60 { at.z - fp_int(50) } else { z };
        Some(Vec2Fp::new(Fp::ZERO, z))
    }
}

/// Whether this mech stands there open: it reels, or slides after a strike that went into thin air.
pub(crate) fn is_open(mech: &Mech) -> bool {
    mech.stagger_ticks > 8 || mech.landing_ticks > 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_girder_groans_and_then_comes_all_the_way_down() {
        assert_eq!(hangs_at(0), candlemas::HANGS);
        assert_eq!(hangs_at(GROANS), candlemas::HANGS);
        assert!(hangs_at(GROANS + FALLS - 2) > 0);
        assert_eq!(hangs_at(GROANS + FALLS), 0);
    }
}
