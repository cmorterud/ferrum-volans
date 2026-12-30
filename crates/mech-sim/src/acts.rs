//! How each rival comes, what changes about them once half of their armor is gone, and how they leave. Nobody of any
//! name does it like anybody else: one skids to a halt out of a charge, one walks, one was there all along.
//!
//! All of it is behind `acts_on` in the [`Tuning`](crate::Tuning). With that at 0 everybody falls from above, stays as they
//! are, and goes up and away. The one duel of a mission has a course of its own, and so nothing changes in the middle
//! of that. How each of them fights is in `style.rs`.

use crate::aces::{ARRIVAL, Ace, LEAVES};
use crate::arrivals::{Path, WAYS};
use crate::greatsword::{BREAKS, Vow};
use crate::math::{Fp, Vec2Fp, Vec3Fp, angle_of, approach, fp_int, per_tick, turn_toward, yaw_of};
use crate::mech::{Mech, Mount, forward};
use crate::mission::MissionKind;
use crate::world::{EventKind, World};

/// Ticks that somebody stands there while they change, and does nothing about whatever hits them.
pub const TURNS: u16 = 54;

/// How far a rival is from fighting in another way than at first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Turn {
    #[default]
    Whole,
    /// Half of their armor is gone. So many ticks are left in which they stand there.
    Turns(u16),
    Turned,
}

/// Along the ground, from as far off as there is room.
const LOW: [[i32; 3]; 12] = [
    [900, 0, 26],
    [860, 260, 30],
    [860, -260, 30],
    [900, 0, 55],
    [720, 540, 40],
    [720, -540, 40],
    [860, 260, 80],
    [860, -260, 80],
    [500, 760, 60],
    [500, -760, 60],
    [720, 540, 120],
    [720, -540, 120],
];
/// And straight down.
const HIGH: [[i32; 3]; 5] = [[0, 0, 1_000], [160, 0, 1_000], [0, 200, 980], [0, -200, 980], [420, 0, 900]];

/// Straight ahead and as low as it goes, which is what a lane is for.
const LANE: [[i32; 3]; 6] = [[760, 0, 14], [700, 120, 14], [700, -120, 14], [640, 0, 60], [520, 0, 260], [0, 0, 900]];

/// Down out of the sky at a slant, as something falls that burns.
const SLANT: [[i32; 3]; 5] = [[620, 0, 560], [560, 260, 560], [560, -260, 560], [380, 0, 760], [0, 0, 900]];

/// The same where nobody can see how short it is.
const NEAR: [[i32; 3]; 3] = [[0, 0, 330], [70, 0, 330], [0, 90, 330]];

/// How high over the place where she would stand Merrin comes to a halt.
const HANGS: Fp = fp_int(34);
/// How far off Patience begins to walk.
const WALKS: Fp = fp_int(30);

impl Ace {
    /// Ticks from when they are there, on their feet or wherever they fight, to when they begin to.
    const fn looks(self) -> u16 {
        match self {
            Self::Marrow | Self::Volans => 75,
            Self::Penitent => 90,
            // Long enough for the collar to go up.
            Self::Verdict => 130,
            // And for the gate to open.
            Self::Vigil => 125,
            // And for every tile to have lifted, and lain down again.
            Self::Cinder => 120,
            // And for the lance to be raised, and the standards after it.
            Self::Marshal => 130,
            Self::Merrin | Self::Hush | Self::Patience => 64,
            // They fall from above like anybody.
            Self::Odile | Self::Anneke => 74,
        }
    }

    /// Ticks for which somebody who was beaten can still be seen.
    pub(crate) const fn leaves(self) -> u16 {
        match self {
            // Behind smoke there is nothing left to see.
            Self::Hush => 36,
            // They are in no hurry.
            Self::Patience | Self::Volans | Self::Penitent => 320,
            Self::Verdict => 280,
            Self::Vigil => 300,
            Self::Cinder => 270,
            Self::Marshal => 260,
            _ => LEAVES,
        }
    }

    /// Ticks after they were beaten that they set off. Of Hush there is nothing to be seen by then.
    const fn sets_off(self) -> Option<u32> {
        match self {
            Self::Marrow => Some(58),
            Self::Odile => Some(30),
            Self::Hush => None,
            Self::Anneke => Some(104),
            Self::Merrin => Some(22),
            Self::Patience => Some(185),
            Self::Volans => Some(40),
            Self::Penitent => Some(120),
            Self::Verdict => Some(110),
            Self::Vigil => Some(170),
            Self::Cinder => Some(135),
            Self::Marshal => Some(120),
        }
    }
}

impl World {
    /// Whether rivals have entrances and exits of their own.
    pub(crate) fn acts(&self) -> bool {
        self.tuning.acts_on > 0
    }

    /// Whether whoever flies this mech has them here. A mission that is the duel with a rival and nothing else tells its own
    /// story of it, and so does one that they come to as a friend.
    pub fn comes_and_goes(&self, mech: usize) -> bool {
        let told = |kind: MissionKind| kind.is_a_duel() || kind.brings_a_friend() && self.side(mech) == self.side(0);
        self.acts() && !self.mission.as_ref().is_some_and(|mission| told(mission.kind))
    }

    /// How far this rival has changed. See [`Turn`].
    pub fn turn(&self, mech: usize) -> Turn {
        self.rival(mech).map_or(Turn::Whole, |rival| rival.turn)
    }

    /// Ticks until a rival who is on the way is there, or since then if it is less than nothing. Nothing once they fight.
    pub fn comes_in(&self, mech: usize) -> Option<i32> {
        let rival =
            self.rival(mech).filter(|rival| self.comes_and_goes(mech) && rival.arrives > 0 && self.mechs[mech].alive())?;
        // In open space they come as anybody does.
        let looks = if self.arena.space.is_some() { ARRIVAL } else { rival.ace.looks() };
        Some(i32::from(rival.arrives) - i32::from(looks))
    }

    /// Where this mech stands when it is put back into the fight, and the way it faces then.
    pub fn start_of(&self, mech: usize) -> (Vec3Fp, u16) {
        self.battle.as_ref().map_or(self.arena.spawns[mech % 2], |battle| battle.starts[mech])
    }

    /// Ticks since a rival who is on the way out was beaten.
    pub fn leaves_since(&self, mech: usize) -> Option<u32> {
        let rival = self.rival(mech).filter(|rival| self.comes_and_goes(mech) && rival.leaves > 0)?;
        Some(u32::from(rival.ace.leaves() - rival.leaves))
    }

    /// Has a rival who was just put at their start come there in their own way. Says whether they do. Otherwise they come
    /// like anybody else.
    pub(crate) fn enter(&mut self, mech: usize) -> bool {
        // Through the gate of a garrison one walks.
        if !self.comes_and_goes(mech) || self.arena.space.is_some() || self.drop().is_some() {
            return false;
        }
        let Some(ace) = self.rival(mech).map(|rival| rival.ace) else { return false };
        let Mech { position: start, aim_yaw: yaw, .. } = self.mechs[mech];
        let down = |speed: i32| Vec3Fp::up(-fp_int(speed));
        let straight = Path { ways: &HIGH, upright: true, ..Path::default() };
        let (to, speed, path) = match ace {
            Ace::Marrow => (start, Vec3Fp::ZERO, Path { ways: &LOW, ..Path::default() }),
            Ace::Merrin => (start + Vec3Fp::up(HANGS), Vec3Fp::ZERO, Path { fast: fp_int(520), ..straight }),
            Ace::Volans if self.mission.is_none() => (start, down(12), Path { ways: &NEAR, shortest: 150, ..straight }),
            Ace::Volans => (start, down(12), Path { shortest: 195, ..straight }),
            Ace::Penitent => (start + Vec3Fp::up(fp_int(6)), down(165), Path { fast: fp_int(800), ..straight }),
            Ace::Marshal => (start, Vec3Fp::ZERO, Path { ways: &LANE, fast: fp_int(540), ..Path::default() }),
            Ace::Cinder => {
                // It slides on for a bit once it is down.
                let ahead = |by: i32| Vec3Fp::ZERO.with_flat(forward(yaw).scaled(fp_int(by)));
                (
                    start + Vec3Fp::up(fp_int(4)) - ahead(22),
                    down(80) + ahead(70),
                    Path { ways: &SLANT, fast: fp_int(620), ..Path::default() },
                )
            }
            Ace::Patience => return self.walk_in(mech, start, yaw),
            // They have been standing there, and let themselves be seen.
            Ace::Verdict | Ace::Vigil => {
                let stands = self.mission.is_none();
                if stands {
                    self.takes(mech, ace.looks() + 40);
                }
                return stands;
            }
            Ace::Hush => {
                // Nobody saw them come. In a mission somebody would have.
                let hides = self.mission.is_none();
                if hides {
                    self.takes(mech, ace.looks() + 60);
                }
                return hides;
            }
            Ace::Odile | Ace::Anneke => return false,
        };
        let found = self.way_here(to, yaw, path.ways).or_else(|| self.way_here(to, yaw, &WAYS));
        let Some(from) = found else { return false };
        let ticks = self.set_out(mech, from, to, speed, &path);
        (self.mechs[mech].position, self.mechs[mech].grounded) = (from, false);
        self.takes(mech, ticks + ace.looks());
        true
    }

    /// How many ticks it is until they fight.
    fn takes(&mut self, mech: usize, ticks: u16) {
        self.rivals.iter_mut().filter(|rival| rival.mech == mech && rival.is_here()).for_each(|rival| rival.arrives = ticks);
    }

    /// Old Patience comes the last of the way on foot, if there is ground to walk on.
    fn walk_in(&mut self, mech: usize, start: Vec3Fp, yaw: u16) -> bool {
        /// Ticks that it takes at the most, and those of falling from the sky as anybody does.
        const ON_FOOT: u16 = 108;
        const FALLS: u16 = 114;
        let behind = start - Vec3Fp::ZERO.with_flat(forward(yaw).scaled(WALKS));
        let edge = self.arena.half - fp_int(20);
        let up = Vec3Fp::up(fp_int(5));
        let even = (1..=3).all(|part| {
            let at = start + (behind - start).scaled(Fp::from_num(part) / 3);
            self.first_touch(at + up, -(up + up)).is_some_and(|(share, _)| (share - Fp::lit("0.5")).abs() < Fp::lit("0.1"))
        });
        let free = self.first_touch(behind + up, start - behind).is_none();
        if !even || !free || behind.x.abs().max(behind.z.abs()) > edge {
            return false;
        }
        self.mechs[mech].position = behind;
        let mut takes = ON_FOOT + Ace::Patience.looks();
        if self.mission.is_some() {
            self.fall_in(mech);
            takes += FALLS;
        }
        self.takes(mech, takes);
        true
    }

    /// Has the player beat a rival at once, for whoever wants to see what comes after that.
    pub fn beat_rival(&mut self, mech: usize) {
        self.hurt(mech, 0, self.mechs[mech].armor, Fp::ZERO, Vec2Fp::ZERO);
    }

    /// How far Patience still has to walk, while they come in.
    pub(crate) fn still_to_walk(&self, mech: usize) -> Fp {
        let (start, _) = self.start_of(mech);
        (start.flat() - self.mechs[mech].position.flat()).length()
    }

    /// Changes whoever has lost half of their armor. Penitent has a vow for that.
    pub(crate) fn turn_at_half(&mut self, mech: usize) {
        if !self.comes_and_goes(mech) {
            return;
        }
        let half = self.rigs[mech].body.armor_max / 2;
        let Some(rival) = self.rivals.iter_mut().find(|rival| rival.mech == mech && rival.is_here()) else { return };
        let own = &mut self.mechs[mech];
        let free = rival.arrives == 0 && !own.grab.busy() && !own.blade.open() && rival.ace != Ace::Penitent;
        let begins = rival.turn == Turn::Whole && free && own.armor < half;
        rival.turn = match rival.turn {
            Turn::Whole if begins => Turn::Turns(TURNS),
            Turn::Turns(left) if left > 1 => Turn::Turns(left - 1),
            Turn::Turns(_) => Turn::Turned,
            as_it_was => as_it_was,
        };
        if matches!(rival.turn, Turn::Turns(_)) {
            own.velocity = own.velocity.with_flat(own.velocity.flat().scaled(Fp::lit("0.86")));
        }
        if begins {
            self.tell(mech, EventKind::Turned);
        }
    }

    /// Moves somebody who was beaten so many ticks ago. Nothing is in their way, and they are in nobody's.
    pub(crate) fn walk_off(&mut self, index: usize) {
        let rival = &self.rivals[index];
        let (ace, mech) = (rival.ace, rival.mech);
        let since = u32::from(ace.leaves() - rival.leaves);
        let at = self.mechs[mech].position;
        let other = self.mechs[0].position;
        let to_them = (other - at).flat();
        let to_them = if to_them == Vec2Fp::ZERO { forward(self.mechs[mech].aim_yaw) } else { to_them.normalized() };
        let side = Vec2Fp::new(-to_them.z, to_them.x);
        let sets_off = ace.sets_off().unwrap_or(u32::MAX);
        let mut own = Go { mech: &mut self.mechs[mech], turns: 700 };
        if since <= 1 {
            own.let_go();
        }
        match ace {
            // One last charge, right over whoever beat them.
            Ace::Marrow if since < 26 => own.reel(),
            Ace::Marrow if since < sets_off => own.stand(to_them),
            Ace::Marrow => {
                if since == sets_off {
                    let over = other + Vec3Fp::up(fp_int(17)) - at;
                    own.mech.velocity = over.normalized().scaled(fp_int(60));
                }
                let flat = own.mech.velocity.flat();
                let way = if flat == Vec2Fp::ZERO { to_them } else { flat.normalized() };
                // Past them it climbs.
                let past = since > 80 && (other - at).flat().dot(way) < 0;
                let up = if past { fp_int(150) } else { own.mech.velocity.y };
                own.burn(way, fp_int(330), up, fp_int(300));
            }
            // Never with their back to anybody.
            Ace::Odile if since < sets_off => own.reel(),
            Ace::Odile => own.back_away(to_them, fp_int(280), fp_int(62), fp_int(120)),
            Ace::Hush => own.reel(),
            // Every step of it twice.
            Ace::Anneke if since < 24 => own.reel(),
            Ace::Anneke if since < sets_off => {
                let step = (since - 24) / 20;
                let way = if step % 2 == 0 { side } else { -side };
                let fast = if (since - 24) % 20 < 9 { fp_int(150) } else { fp_int(8) };
                own.slide(to_them, way.scaled(fast));
            }
            Ace::Anneke => own.burn(side + -to_them, fp_int(230), fp_int(210), fp_int(200)),
            Ace::Merrin if since < sets_off => own.reel(),
            Ace::Merrin => own.rise(to_them, fp_int(560), fp_int(260)),
            Ace::Patience if self.arena.space.is_some() || !own.mech.grounded && since < 2 => {
                own.mech.grounded = false;
                own.burn(-to_them, fp_int(150), fp_int(140), fp_int(60));
            }
            Ace::Patience if since < 40 => own.stand(to_them),
            // They turn round and walk.
            Ace::Patience if since < sets_off => {
                own.turns = 420;
                own.face(-to_them);
                own.mech.burn_ticks = 0;
                let pace = if since > 95 { fp_int(13) } else { Fp::ZERO };
                own.walk(forward(own.mech.body_yaw), pace);
            }
            Ace::Patience => own.rise(-to_them, fp_int(320), fp_int(85)),
            Ace::Volans if since < sets_off => own.stand(to_them),
            Ace::Volans => {
                // Slowly at first, as if it were nothing.
                let harder = Fp::from_num(since - sets_off) / 4;
                own.lift(to_them, fp_int(260), fp_int(10) + harder);
            }
            Ace::Penitent if since < sets_off => own.stand(to_them),
            Ace::Penitent => own.rise(to_them, fp_int(520), fp_int(210)),
            // There is nothing more to be said, so it turns its back.
            Ace::Verdict if since < 36 => own.stand(to_them),
            Ace::Verdict if since < sets_off => {
                own.turns = 460;
                own.stand(-to_them);
            }
            Ace::Verdict => own.leave(-to_them, fp_int(190), fp_int(46), fp_int(95)),
            // It salutes, and goes up after its own lance.
            Ace::Marshal if since < sets_off => own.stand(to_them),
            Ace::Marshal => own.rise(to_them, fp_int(430), fp_int(180)),
            // It has burnt out. Then there is a spark left after all, and it goes, low and trailing fire.
            Ace::Cinder if since < 60 => own.stand(to_them),
            Ace::Cinder if since < sets_off => {
                own.turns = 520;
                own.face(-to_them);
                own.mech.burn_ticks = 0;
                let pace = if since > 85 { fp_int(16) } else { Fp::ZERO };
                own.walk(forward(own.mech.body_yaw), pace);
            }
            Ace::Cinder => own.burn(-to_them, fp_int(340), fp_int(24), fp_int(170)),
            // Even now it only goes forward: on past whoever beat it, behind its gate, and then up.
            Ace::Vigil => {
                own.shut();
                let ahead = forward(own.mech.body_yaw);
                if since < 45 {
                    own.stand(to_them);
                } else if since < sets_off {
                    own.mech.burn_ticks = 0;
                    own.walk(ahead, fp_int(15));
                } else {
                    own.leave(ahead, fp_int(110), fp_int(120), fp_int(75));
                }
            }
        }
        if self.arena.space.is_none() && ace.sets_off() == Some(since) {
            self.tell(mech, EventKind::TakesOff);
        }
        // The sword goes back, and the arms are folded over it once more.
        if ace == Ace::Penitent {
            let vow = &mut self.rivals[index].vow;
            let back = u16::try_from(since.saturating_sub(26) * 2).unwrap_or(u16::MAX);
            *vow = match *vow {
                Vow::Sealed => Vow::Sealed,
                _ if back >= BREAKS => Vow::Sealed,
                Vow::Breaks(_) | Vow::Broken if back > 0 => Vow::Breaks(back),
                as_it_was => as_it_was,
            };
        }
    }
}

/// Somebody on the way out.
struct Go<'a> {
    mech: &'a mut Mech,
    /// How far they turn in a tick at most.
    turns: i32,
}

impl Go<'_> {
    /// Whatever they were in the middle of is over.
    fn let_go(&mut self) {
        let mech = &mut *self.mech;
        (mech.boosting, mech.hovering, mech.climbing, mech.gliding, mech.charging) = (false, false, false, false, false);
        (mech.thrust, mech.charge) = (Fp::ZERO, Fp::ZERO);
        (mech.quick_ticks, mech.quick_windup, mech.dash_ticks, mech.stagger_ticks) = (0, 0, 0, 0);
    }

    /// Falls back from what beat them.
    fn reel(&mut self) {
        let mech = &mut *self.mech;
        mech.velocity = mech.velocity.with_flat(mech.velocity.flat().approach(Vec2Fp::ZERO, per_tick(fp_int(90))));
        mech.position = mech.position + mech.velocity.per_tick();
    }

    /// That way at this pace, on foot.
    fn walk(&mut self, way: Vec2Fp, pace: Fp) {
        let mech = &mut *self.mech;
        mech.velocity = mech.velocity.with_flat(mech.velocity.flat().approach(way.scaled(pace), per_tick(fp_int(20))));
        mech.position = mech.position + mech.velocity.per_tick();
    }

    /// With its shield up.
    fn shut(&mut self) {
        if let Some(slot) = self.mech.guard() {
            self.mech.weapons[slot.mount()] = Mount { left: 1, ..Mount::default() };
        }
    }

    fn face(&mut self, way: Vec2Fp) {
        let mech = &mut *self.mech;
        mech.body_yaw = turn_toward(mech.body_yaw, yaw_of(way), self.turns);
        (mech.aim_yaw, mech.aim_pitch) = (mech.body_yaw, 0);
    }

    fn stand(&mut self, way: Vec2Fp) {
        self.face(way);
        self.reel();
        self.mech.burn_ticks = 0;
    }

    /// Off on the afterburner that way, as fast as that and climbing so fast, both only after a while.
    fn burn(&mut self, way: Vec2Fp, fast: Fp, up: Fp, thrust: Fp) {
        self.face(way);
        self.go(way.normalized().scaled(fast), up, thrust);
        let mech = &mut *self.mech;
        (mech.burn_ticks, mech.charge, mech.burn_yaw) = (30, Fp::ONE, mech.body_yaw);
        mech.burn_pitch = angle_of(mech.velocity.flat().length().max(Fp::ONE), mech.velocity.y) as i16;
    }

    /// Straight up on it.
    fn rise(&mut self, faces: Vec2Fp, up: Fp, thrust: Fp) {
        self.face(faces);
        self.go(Vec2Fp::ZERO, up, thrust);
        let mech = &mut *self.mech;
        (mech.burn_ticks, mech.charge, mech.burn_yaw, mech.burn_pitch) = (30, Fp::ONE, mech.body_yaw, 0x3C00);
    }

    /// Up as if there were a step there, without bending a knee.
    fn lift(&mut self, faces: Vec2Fp, up: Fp, thrust: Fp) {
        self.face(faces);
        self.go(Vec2Fp::ZERO, up, thrust);
        self.mech.burn_ticks = 0;
    }

    /// Where they look, upright and without a glance back.
    fn leave(&mut self, faces: Vec2Fp, fast: Fp, up: Fp, thrust: Fp) {
        self.face(faces);
        self.go(faces.scaled(fast), up, thrust);
        self.mech.burn_ticks = 0;
    }

    /// Away from where they look.
    fn back_away(&mut self, faces: Vec2Fp, fast: Fp, up: Fp, thrust: Fp) {
        self.face(faces);
        self.go(-faces.scaled(fast), up, thrust);
        self.mech.burn_ticks = 0;
    }

    fn slide(&mut self, faces: Vec2Fp, velocity: Vec2Fp) {
        self.face(faces);
        self.go(velocity, Fp::ZERO, fp_int(1_100));
        self.mech.burn_ticks = 0;
    }

    fn go(&mut self, flat: Vec2Fp, up: Fp, thrust: Fp) {
        let mech = &mut *self.mech;
        let step = per_tick(thrust);
        mech.velocity = Vec3Fp { y: approach(mech.velocity.y, up, step), ..mech.velocity }
            .with_flat(mech.velocity.flat().approach(flat, step));
        mech.position = mech.position + mech.velocity.per_tick();
        mech.grounded = false;
    }
}
