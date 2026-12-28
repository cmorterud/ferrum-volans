//! The cannon at the end of the dead fleet: what it burns, what saves from it, and the one shot that the player has
//! with it in the end.
//!
//! It fires on a rhythm. While it gathers its light, that follows the player, and a moment before it fires it stands still.
//! What it throws is no beam to step out of but a flood, wider than any wreck and wider the further it gets. Whatever is in
//! it burns, friend or foe, unless something large is between it and the cannon. A wreck that somebody hid behind takes
//! that badly, and after a shot or two it comes apart: nobody can stay where they are.
//!
//! While it rests nothing happens, and that is when to go on.
//!
//! In the end the player flies down its barrel, gets out at the other end to the seat of whoever aims it, and turns it on
//! the ships that have come to get it back. They burn one after another as the beam is dragged across them.

use crate::arena::Arena;
use crate::loadout::Slot;
use crate::math::{Fp, Vec3Fp, fp_int, mul, per_tick, radians_per_tick, ticks};
use crate::mech::{Buttons, Input, look};
use crate::mission::Objective;
use crate::places::umbra::{self, FIRST_OF_CANNON, LEVEL, MOUTH, SEAT};
use crate::props::PropKind;
use crate::space::steer;
use crate::troops::Troop;
use crate::tuning::Tuning;
use crate::world::{Checksum, EventKind, World};
use std::sync::Arc;

/// What the cannon is doing.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Nothing, for as long as it takes to get ready again.
    Rests,
    /// It takes aim, and its mouth begins to glow.
    Gathers,
    Burns,
    /// It never fires by itself again.
    Spent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gnomon {
    pub phase: Phase,
    /// Ticks left of that, and how many there were.
    pub left: u16,
    pub whole: u16,
    /// The way its light goes. It follows the player until shortly before it fires.
    pub way: Vec3Fp,
    pub shots: u16,
    /// For each of the wrecks, how many shots it has kept from somebody.
    pub scorched: Vec<u8>,
    /// Those that are about to come apart, and in how many ticks.
    going: Vec<(u8, u16)>,
    /// Where a mech is out of its light behind each of the wrecks. It never changes.
    shelters: Arc<Vec<Option<Vec3Fp>>>,
    /// The tick in which the living ships began to come, once they do.
    pub since: Option<u32>,
    pub seat: Option<Seat>,
}

/// The player at the controls of the cannon.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Seat {
    /// How full it is, 0 to 1.
    pub charge: Fp,
    /// Ticks left of its beam.
    pub burning: u16,
    /// The way it points, which follows the eyes of whoever sits there late.
    pub way: Vec3Fp,
    /// For how many ticks the beam has been on each ship, and the tick in which that was enough.
    lit: [u8; SHIPS.len()],
    pub cut: [Option<u32>; SHIPS.len()],
    /// Ticks until the ships fire.
    pub left: u32,
    /// How often it was fired.
    pub shots: u8,
}

/// One of the ships that come: where its middle is in the end, and half of how long and how high it is. They lie across
/// the cannon's way.
#[derive(Copy, Clone, Debug)]
pub struct Ship {
    pub at: Vec3Fp,
    pub half: Fp,
    pub high: Fp,
}

const fn ship(x: i32, up: i32, z: i32, half: i32, high: i32) -> Ship {
    Ship { at: Vec3Fp::ints(x, LEVEL + up, z), half: fp_int(half), high: fp_int(high) }
}

/// The first is the flagship, and the only one that has to go.
pub const SHIPS: [Ship; 5] = [
    ship(120, 980, 6_300, 760, 190),
    ship(-1_750, 620, 5_700, 330, 90),
    ship(1_880, 1_180, 6_000, 330, 90),
    ship(-2_550, 1_420, 7_000, 330, 90),
    ship(2_350, 560, 5_500, 330, 90),
];
/// They come from this much further to the side, bow first.
const FROM: Fp = fp_int(9_000);

/// How wide its light is where it leaves the barrel, and how much wider for each metre from there.
const WIDE: Fp = fp_int(110);
const WIDER: Fp = Fp::lit("0.062");
/// How fast it pushes whoever is in it, in metres a second for each second.
const PUSHES: Fp = fp_int(170);
/// Ticks from one bite of it to the next.
const BITE: u32 = 6;
/// A shelter is this far from the metal.
const ROOM: Fp = fp_int(24);
/// Ticks from the end of a shot until a wreck that is through comes apart.
const COMES_APART: u16 = 40;
/// How fast the cannon follows the eyes of whoever aims it, in degrees a second, and how fast while it burns.
const TURNS: (Fp, Fp) = (fp_int(26), fp_int(11));
/// So many ticks of its beam cut a ship apart.
const CUTS: u8 = 9;

impl Gnomon {
    pub(crate) fn new(arena: &Arena, tuning: &Tuning) -> Self {
        let first = ticks(tuning.gnomon_first);
        Self {
            phase: Phase::Rests,
            left: first,
            whole: first,
            way: Vec3Fp::ints(0, 0, 1),
            shots: 0,
            scorched: vec![0; FIRST_OF_CANNON],
            going: Vec::new(),
            shelters: Arc::new((0..FIRST_OF_CANNON).map(|wreck| shelter(arena, wreck)).collect()),
            since: None,
            seat: None,
        }
    }

    /// Whether its light goes, or will go, by a place. What is in between is another question.
    pub fn reaches(&self, at: Vec3Fp) -> bool {
        let off = at - MOUTH;
        let far = off.dot(self.way);
        if self.way == Vec3Fp::ZERO || far <= 0 {
            return umbra::in_the_bore(at);
        }
        let aside = off - self.way.scaled(far);
        let wide = WIDE + mul(far, WIDER);
        aside.x.abs().max(aside.y.abs()).max(aside.z.abs()) < wide && aside.length() < wide
    }

    /// How wide its light is, so far from its mouth.
    pub fn width(far: Fp) -> Fp {
        WIDE + mul(far, WIDER)
    }

    /// How near it is to firing, from 0 to 1. 1 while it does.
    pub fn gathered(&self) -> Fp {
        match self.phase {
            Phase::Rests | Phase::Spent => Fp::ZERO,
            Phase::Gathers => Fp::ONE - Fp::from_num(self.left) / i32::from(self.whole.max(1)),
            Phase::Burns => Fp::ONE,
        }
    }

    /// In how many ticks it fires. Nothing while it does, and once it never does again.
    pub fn fires_in(&self, tuning: &Tuning) -> Option<u32> {
        match self.phase {
            Phase::Rests => Some(u32::from(self.left) + u32::from(ticks(tuning.gnomon_gathers))),
            Phase::Gathers => Some(u32::from(self.left)),
            Phase::Burns | Phase::Spent => None,
        }
    }

    /// The places behind the wrecks that are still there, each with the wreck.
    pub fn shelters(&self) -> impl Iterator<Item = (usize, Vec3Fp)> {
        self.shelters.iter().enumerate().filter_map(|(wreck, at)| Some((wreck, (*at)?)))
    }

    /// Where one of the ships is in this tick, on its way and once it lies there. Nothing before they come.
    pub fn ship_at(&self, ship: usize, tick: u32) -> Option<Vec3Fp> {
        /// Ticks after which half of the way that is left is behind them.
        const HALF_IN: u32 = 9 * 60;
        let since = tick.saturating_sub(self.since?);
        // Halves, and a straight line from each to the next.
        let (halves, rest) = ((since / HALF_IN).min(12), Fp::from_num(since % HALF_IN) / HALF_IN as i32);
        let left = Fp::ONE / (1 << halves) * (Fp::ONE - rest / 2);
        Some(SHIPS[ship].at - Vec3Fp::ints(1, 0, 0).scaled(mul(FROM, left)))
    }

    fn turn_to(&mut self, phase: Phase, lasts: Fp) {
        let lasts = ticks(lasts).max(1);
        (self.phase, self.left, self.whole) = (phase, lasts, lasts);
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { phase, left, whole, way, shots, scorched, going, shelters: _, since, seat } = self;
        for value in [*phase as u32, u32::from(*left), u32::from(*whole), u32::from(*shots)] {
            sum.add(i64::from(value));
        }
        sum.vec3(*way);
        scorched.iter().for_each(|shots| sum.add(i64::from(*shots)));
        going.iter().for_each(|(wreck, left)| sum.add(i64::from(*wreck) << 16 | i64::from(*left)));
        sum.add(since.map_or(-1, i64::from));
        if let Some(Seat { charge, burning, way, lit, cut, left, shots }) = seat {
            sum.fp(*charge);
            sum.vec3(*way);
            sum.add(i64::from(*burning) << 32 | i64::from(*left));
            sum.add(i64::from(*shots));
            lit.iter().for_each(|lit| sum.add(i64::from(*lit)));
            cut.iter().for_each(|cut| sum.add(cut.map_or(-1, i64::from)));
        }
    }
}

/// A place behind a wreck, with room for a mech, that the light of the cannon doesn't get to.
fn shelter(arena: &Arena, wreck: usize) -> Option<Vec3Fp> {
    let hulk = &arena.hulks[wreck];
    let way = (hulk.middle - MOUTH).normalized();
    (2..40).map(|step| hulk.middle + way.scaled(fp_int(step * 12))).find(|at| {
        let clear = !arena.hulks.iter().any(|other| other.is_near(*at, ROOM));
        clear && shaded_by(arena, *at).is_some()
    })
}

/// What is between the cannon's mouth and a place: the hulk nearest to the mouth. The cannon itself doesn't count.
fn shaded_by(arena: &Arena, at: Vec3Fp) -> Option<usize> {
    let way = at - MOUTH;
    let hulks = arena.hulks.iter().enumerate();
    let own = |name: &str| matches!(name, "barrel" | "breech" | "fin" | "core" | "seat");
    let touch =
        hulks.filter(|(_, hulk)| !own(hulk.name)).filter_map(|(index, hulk)| Some((hulk.first_touch(MOUTH, way)?, index)));
    touch.min().map(|(_, index)| index)
}

impl World {
    /// The cannon, if this is the mission for it.
    pub fn gnomon(&self) -> Option<&Gnomon> {
        self.mission.as_ref()?.gnomon.as_ref()
    }

    /// Whether the light of the cannon would get to a mech if it fired now. `None` where it wouldn't come near.
    pub fn in_its_light(&self, at: Vec3Fp) -> Option<bool> {
        let gnomon = self.gnomon()?;
        gnomon.reaches(at).then(|| umbra::in_the_bore(at) || shaded_by(&self.arena, at).is_none())
    }

    /// The hulk that keeps the light of the cannon from a place, wherever that light goes now.
    pub fn shade_of(&self, at: Vec3Fp) -> Option<usize> {
        self.gnomon().and_then(|_| shaded_by(&self.arena, at))
    }

    /// Whether the rival has come, and has to be beaten here, as in a duel.
    pub(crate) fn is_the_dark_duel(&self) -> bool {
        /// The rival is there by then.
        const COMES: u32 = 60;
        let Some(mission) = self.mission.as_ref().filter(|mission| mission.gnomon.is_some()) else { return false };
        let beats = mission.goal().is_some_and(|goal| matches!(goal.objective, Objective::Beat(_)));
        beats && self.tick > mission.since + COMES
    }

    /// One tick of the cannon.
    pub(crate) fn turn_the_cannon(&mut self) {
        let Some(mut gnomon) = self.mission.as_mut().and_then(|mission| mission.gnomon.take()) else { return };
        let mission = self.mission.as_ref().expect("it was there");
        let (running, goal) = (mission.outcome.is_none(), mission.goal().map(|goal| goal.objective));
        self.burn_away(&mut gnomon);
        if matches!(goal, Some(Objective::Bore | Objective::Seat | Objective::Fire)) && !self.mechs[1].alive() {
            // The rival is beaten, and doesn't come back.
            self.mechs[1].down_ticks = 600;
        }
        if gnomon.seat.is_some() {
            self.sit(&mut gnomon, running);
        } else if gnomon.phase != Phase::Spent {
            self.keep_the_rhythm(&mut gnomon, running, goal);
        }
        self.mission.as_mut().expect("it was there").gnomon = Some(gnomon);
    }

    fn keep_the_rhythm(&mut self, gnomon: &mut Gnomon, running: bool, goal: Option<Objective>) {
        let tuning = self.tuning;
        if !running && gnomon.phase != Phase::Burns {
            return;
        }
        gnomon.left = gnomon.left.saturating_sub(1);
        match gnomon.phase {
            Phase::Rests if gnomon.left == 0 => {
                gnomon.turn_to(Phase::Gathers, tuning.gnomon_gathers);
                self.tell(0, EventKind::GnomonGathers);
            }
            Phase::Gathers => {
                if gnomon.left > ticks(tuning.gnomon_holds) || gnomon.left + 1 == gnomon.whole {
                    // The first shot is for whoever leads the way, and everybody sees what comes of that.
                    let at = if gnomon.shots == 0 { ESCORT } else { self.mechs[0].middle() };
                    // It can't look at what is beside it.
                    let off = at - MOUTH;
                    let off = Vec3Fp { z: off.z.max(fp_int(400)), ..off };
                    gnomon.way = off.normalized();
                }
                if gnomon.left == 0 {
                    gnomon.turn_to(Phase::Burns, tuning.gnomon_burns);
                    gnomon.shots += 1;
                    self.tell(0, EventKind::GnomonFires);
                    self.sweep_the_field(gnomon);
                }
            }
            Phase::Burns => {
                self.flood(gnomon);
                if gnomon.left == 0 {
                    let rests = match goal {
                        Some(Objective::Beat(_)) => tuning.gnomon_duel,
                        Some(Objective::Bore) => tuning.gnomon_bore,
                        _ => tuning.gnomon_rests,
                    };
                    gnomon.turn_to(Phase::Rests, rests);
                    self.tell(0, EventKind::GnomonRests);
                }
            }
            Phase::Rests | Phase::Spent => {}
        }
    }

    /// What it does the moment it fires: light mechs and whatever is loose don't last, and wrecks that somebody hides
    /// behind are the worse for it.
    fn sweep_the_field(&mut self, gnomon: &mut Gnomon) {
        let lit = |world: &Self, at: Vec3Fp| gnomon.reaches(at) && shaded_by(&world.arena, at).is_none();
        for index in 0..self.props.len() {
            let prop = self.arena.props()[index];
            let at = prop.solid.middle();
            if !self.props[index].broken && !prop.kind.holds() && lit(self, at) {
                if prop.kind == PropKind::Tank {
                    // One after another, as the light gets there.
                    let fuse = 4 + ((at - MOUTH).length() / 160).to_num::<u16>();
                    (self.props[index].fuse, self.props[index].lit_by) = (fuse, 1);
                } else {
                    self.hit_prop(index, fp_int(20_000), at, gnomon.way.scaled(fp_int(60)), 1);
                }
            }
        }
        for unit in self.mechs.len()..self.first_fixture() {
            let body = self.unit(unit);
            if body.alive && lit(self, body.middle()) {
                self.tell(unit, EventKind::BurnedUp { at: body.middle() });
                self.hurt(unit, unit, Fp::MAX, Fp::ZERO, gnomon.way.flat().scaled(fp_int(90)));
            }
        }
        let holds = self.tuning.gnomon_wreck.to_num::<u8>();
        for mech in 0..self.mechs.len() {
            let at = self.mechs[mech].middle();
            if !self.mechs[mech].alive() || !gnomon.reaches(at) {
                continue;
            }
            let Some(wreck) = shaded_by(&self.arena, at).filter(|wreck| *wreck < FIRST_OF_CANNON) else { continue };
            let small = matches!(self.arena.hulks[wreck].name, "slab" | "turret");
            gnomon.scorched[wreck] += 1;
            self.tell(mech, EventKind::Shaded { wreck });
            // It went by close enough to feel it.
            self.near_miss(mech, fp_int(220), Fp::ONE, at, gnomon.way);
            let through = gnomon.scorched[wreck] >= if small { 1 } else { holds };
            if through && !gnomon.going.iter().any(|(going, _)| usize::from(*going) == wreck) {
                gnomon.going.push((wreck as u8, gnomon.left + COMES_APART));
            }
        }
    }

    /// Burns and throws back whoever is in its light.
    fn flood(&mut self, gnomon: &Gnomon) {
        let bites = u32::from(gnomon.whole) / BITE;
        for mech in 0..self.mechs.len() {
            let body = &mut self.mechs[mech];
            let at = body.middle();
            if !body.alive() || !gnomon.reaches(at) || !umbra::in_the_bore(at) && shaded_by(&self.arena, at).is_some() {
                continue;
            }
            body.velocity = body.velocity + gnomon.way.scaled(per_tick(PUSHES));
            if self.tick.is_multiple_of(BITE) {
                let share = if mech == 0 { self.tuning.gnomon_hurts } else { self.tuning.gnomon_rival };
                let damage = mul(self.rigs[mech].body.armor_max, share / 100) / (bites.max(1) as i32);
                self.tell(mech, EventKind::Burned { damage });
                self.scorch(mech, damage);
            }
        }
    }

    /// Wrecks that have burned through break up, and are in nobody's way any more.
    fn burn_away(&mut self, gnomon: &mut Gnomon) {
        gnomon.going.iter_mut().for_each(|(_, left)| *left = left.saturating_sub(1));
        while let Some(index) = gnomon.going.iter().position(|(_, left)| *left == 0) {
            let wreck = usize::from(gnomon.going.swap_remove(index).0);
            let hulk = &mut Arc::make_mut(&mut self.arena).hulks[wreck];
            hulk.blocks.clear();
            let shelters: Vec<_> = gnomon
                .shelters
                .iter()
                .enumerate()
                .map(|(other, at)| at.filter(|at| other != wreck && shaded_by(&self.arena, *at).is_some()))
                .collect();
            gnomon.shelters = Arc::new(shelters);
            self.tell(0, EventKind::WreckGone { wreck });
        }
    }

    /// What changes for the cannon when the next goal begins.
    pub(crate) fn begins_for_the_cannon(&mut self, next: Objective) {
        let (tick, tuning) = (self.tick, self.tuning);
        let Some(gnomon) = self.mission.as_mut().and_then(|mission| mission.gnomon.as_mut()) else { return };
        match next {
            Objective::Beat(_) if gnomon.phase == Phase::Rests => gnomon.turn_to(Phase::Rests, tuning.gnomon_duel),
            Objective::Bore => {
                gnomon.since = Some(tick);
                if gnomon.phase != Phase::Burns {
                    gnomon.turn_to(Phase::Rests, tuning.gnomon_bore);
                }
            }
            // Somebody is in there, and tears out what fires it.
            Objective::Seat => (gnomon.phase, gnomon.left) = (Phase::Spent, 0),
            Objective::Fire => {
                gnomon.seat =
                    Some(Seat { way: Vec3Fp::ints(0, 0, 1), left: u32::from(ticks(tuning.seat_time)), ..Seat::default() });
            }
            _ => {}
        }
        let sends = matches!(next, Objective::Reach(_));
        if let Some(battle) = self.battle.as_mut().filter(|_| !sends) {
            // Nobody comes to help once it is a duel. After that those who still fly make for the ships that come, while
            // everybody looks at those.
            let goes = |troop: &&mut Troop| !troop.alive() || matches!(next, Objective::Bore);
            battle.troops.iter_mut().filter(goes).for_each(|troop| troop.down_ticks = u16::MAX);
        }
    }

    /// Whether the player is through the barrel, at the seat, or has fired it and seen what came of that.
    pub(crate) fn is_through_the_bore(&self) -> bool {
        let off = self.mechs[0].middle() - Vec3Fp::ints(0, LEVEL, umbra::BREECH);
        off.z < 0 && off.z > -300 && off.x.abs().max(off.y.abs()) < 200
    }

    pub(crate) fn is_at_the_seat(&self) -> bool {
        (self.mechs[0].position - SEAT).length() < 34
    }

    pub(crate) fn has_fired_it(&self) -> bool {
        let seat = self.gnomon().and_then(|gnomon| gnomon.seat.as_ref());
        seat.is_some_and(|seat| seat.cut[0].is_some() && seat.burning == 0)
    }

    /// Whether the ships have fired first.
    pub(crate) fn is_outgunned(&self) -> bool {
        let seat = self.gnomon().and_then(|gnomon| gnomon.seat.as_ref());
        seat.is_some_and(|seat| seat.left == 0 && seat.burning == 0 && seat.cut[0].is_none())
    }

    /// Whoever sits at the cannon stays there, aims it, and fires.
    fn sit(&mut self, gnomon: &mut Gnomon, running: bool) {
        let places: [Vec3Fp; SHIPS.len()] = std::array::from_fn(|ship| gnomon.ship_at(ship, self.tick).unwrap_or(SHIPS[ship].at));
        let seat = gnomon.seat.as_mut().expect("asked before");
        let mech = &mut self.mechs[0];
        if !mech.alive() {
            return;
        }
        let gap = SEAT - mech.position;
        mech.position = mech.position + gap.scaled(Fp::lit("0.2"));
        (mech.velocity, mech.energy, mech.burn_ticks, mech.dash_ticks) = (Vec3Fp::ZERO, self.rigs[0].body.energy_max, 0, 0);
        let wanted = look(mech.aim_yaw, mech.aim_pitch);
        let turns = if seat.burning > 0 { TURNS.1 } else { TURNS.0 };
        seat.way = seat.way.turned_toward(kept_ahead(wanted), radians_per_tick(turns));
        seat.left = if running { seat.left.saturating_sub(1) } else { seat.left };
        if seat.burning == 0 {
            return;
        }
        seat.burning -= 1;
        let (from, way) = (MOUTH, seat.way);
        let mut cut = Vec::new();
        for (index, (ship, at)) in SHIPS.iter().zip(places).enumerate() {
            // Where the beam passes the ship.
            let far = at.z - from.z;
            let across = from + way.scaled(far / way.z.max(Fp::lit("0.5")));
            let on_it = (across.x - at.x).abs() < ship.half && (across.y - at.y).abs() < ship.high + fp_int(60);
            if on_it && seat.cut[index].is_none() {
                seat.lit[index] += 1;
                if seat.lit[index] >= CUTS {
                    seat.cut[index] = Some(self.tick);
                    cut.push((index, across));
                }
            }
        }
        cut.into_iter().for_each(|(ship, at)| self.tell(0, EventKind::ShipCut { ship, at }));
        // The wrecks in its way don't last either.
        let burnt: Vec<usize> = (0..FIRST_OF_CANNON)
            .filter(|wreck| !self.arena.hulks[*wreck].blocks.is_empty())
            .filter(|wreck| {
                let hulk = &self.arena.hulks[*wreck];
                let off = hulk.middle - from;
                let far = off.dot(way);
                far > 0 && (off - way.scaled(far)).length() < hulk.reach / 2 + fp_int(70)
            })
            .collect();
        for wreck in burnt.into_iter().take(1) {
            gnomon.going.push((wreck as u8, 1));
        }
    }

    /// What is left of the orders of whoever sits at the cannon: all triggers are the cannon's.
    pub(crate) fn at_the_cannon(&mut self, input: Input) -> Input {
        let tuning = self.tuning;
        let running = self.mission.as_ref().is_some_and(|mission| mission.outcome.is_none());
        let seat = self.mission.as_mut().and_then(|mission| mission.gnomon.as_mut()).and_then(|gnomon| gnomon.seat.as_mut());
        let Some(seat) = seat else { return input };
        let hands = [Slot::RightHand.button(), Slot::LeftHand.button()];
        let held = hands.iter().any(|hand| input.buttons.has(*hand));
        let mut told = None;
        if seat.burning > 0 || !running || seat.cut[0].is_some() {
        } else if held {
            if seat.charge == 0 {
                told = Some(EventKind::SeatGathers);
            }
            seat.charge = (seat.charge + Fp::ONE / i32::from(ticks(tuning.seat_charge).max(1))).min(Fp::ONE);
            if seat.charge > Fp::lit("0.996") {
                seat.charge = Fp::ONE;
            }
        } else if seat.charge == Fp::ONE {
            (seat.charge, seat.burning) = (Fp::ZERO, ticks(tuning.seat_burns).max(1));
            seat.shots = seat.shots.saturating_add(1);
            told = Some(EventKind::SeatFires);
        } else {
            seat.charge = (seat.charge - per_tick(Fp::lit("0.5"))).max(Fp::ZERO);
        }
        if let Some(told) = told {
            self.tell(0, told);
        }
        Input { buttons: Buttons::default(), move_forward: 0, move_right: 0, ..input }
    }

    /// Whether the player sits at the cannon.
    pub fn is_seated(&self) -> bool {
        self.gnomon().is_some_and(|gnomon| gnomon.seat.is_some())
    }

    /// Flies a bot out of the cannon's light before it fires. `input` is what it wanted to do. It doesn't always see it
    /// coming, and less often the lower its level is.
    pub(crate) fn keeps_to_the_dark(&self, me: usize, input: Input) -> Input {
        /// So many ticks before the shot it goes.
        const SOON: u16 = 150;
        let Some(gnomon) = self.gnomon().filter(|gnomon| matches!(gnomon.phase, Phase::Gathers | Phase::Burns)) else {
            return input;
        };
        let forgets = self.side(me) == 1 && usize::from(gnomon.shots) % 3 == 1;
        if forgets || gnomon.phase == Phase::Gathers && gnomon.left > SOON {
            return input;
        }
        let at = self.mechs[me].middle();
        if self.in_its_light(at) == Some(false) {
            // It holds still behind what it has.
            return Input { move_forward: 0, move_right: 0, buttons: input.buttons.without(Buttons::QUICK_BOOST), ..input };
        }
        let Some((_, to)) = gnomon.shelters().min_by_key(|(_, to)| (*to - at).length()) else { return input };
        let way = to - at;
        // Slower as it gets there.
        let input = steer(input, if way.length() > 40 { way.normalized() } else { way.scaled(Fp::ONE / 40) });
        if way.length() > 60 { Input { buttons: input.buttons.with(Buttons::QUICK_BOOST), ..input } } else { input }
    }
}

/// The cannon only turns so far off its own line.
fn kept_ahead(way: Vec3Fp) -> Vec3Fp {
    const MOST: Fp = Fp::lit("0.34");
    if way.z <= Fp::lit("0.1") {
        return Vec3Fp::new(way.x.clamp(-MOST, MOST), way.y.clamp(-MOST, MOST), Fp::ONE).normalized();
    }
    Vec3Fp::new((way.x / way.z).clamp(-MOST, MOST), (way.y / way.z).clamp(-MOST, MOST), Fp::ONE).normalized()
}

/// Where the ship is that leads the way in, when the first shot strikes it.
pub const ESCORT: Vec3Fp = Vec3Fp::ints(330, LEVEL + 250, 3_300);
