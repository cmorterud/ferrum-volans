//! Four legs: where each foot stands, how the feet take turns, and how the body rides on them.
//!
//! Two legs are posed from tables of angles, and the lowest sole is put on the deck. With four that would
//! leave some feet in the air and others in the ground as soon as it isn't flat. So here it goes the other
//! way round: a foot is put down somewhere in the world and stays there until it is that foot's turn to
//! step, the body hangs between the feet on springs, and the knees follow from the two.
//!
//! How long the legs are, where the feet stand at rest and which way the knees point all come from the model.

use crate::mech::Drive;
use bevy::{math::Affine3A, prelude::*};
use std::f32::consts::TAU;

/// In the order they step in. Each two after each other stand across from each other and step together.
pub(crate) const LEGS: [&str; 4] = ["front_R", "rear_L", "front_L", "rear_R"];
/// When in a round of steps each lifts, the hind ones a moment late, so that a step is heard as two.
const LIFTS: [f32; 4] = [0.0, 0.05, 0.5, 0.55];
/// How far above and below the mech's own height a foot finds something to stand on.
const UP: f32 = 3.8;
const DOWN: f32 = 2.4;
/// How far a foot is moved to find it.
const ASTRAY: f32 = 5.5;
/// Moved further than this at once, it was put there.
const PUT: f32 = 45.0;

/// A strip of ground that carries along whatever stands on it.
#[derive(Clone, Copy, Debug)]
pub struct Belt {
    pub min: Vec2,
    pub max: Vec2,
    pub flow: Vec2,
}

/// What there is to stand on near a mech. By default it is level, at the mech's own height.
#[derive(Clone, Default, Debug)]
pub struct Ground {
    pub floor: Option<f32>,
    /// What stands on the floor or floats over it: the lowest and the highest corner of each.
    pub blocks: Vec<(Vec3, Vec3)>,
    pub belts: Vec<Belt>,
}

fn over(at: Vec2, (min, max): &(Vec3, Vec3), more: f32) -> bool {
    at.x > min.x - more && at.x < max.x + more && at.y > min.z - more && at.y < max.z + more
}

impl Ground {
    /// The height to stand at here, for a mech whose own feet are at `feet`.
    fn height(&self, at: Vec2, feet: f32) -> Option<f32> {
        let tops = self.blocks.iter().filter(|block| over(at, block, 0.0) && block.1.y <= feet + UP).map(|(_, max)| max.y);
        let top = tops.fold(self.floor.unwrap_or(feet), f32::max);
        (top >= feet - DOWN && !self.walls(feet).any(|wall| over(at, wall, 0.0))).then_some(top)
    }

    fn walls(&self, feet: f32) -> impl Iterator<Item = &(Vec3, Vec3)> {
        self.blocks.iter().filter(move |(min, max)| max.y > feet + UP && min.y < feet + 3.0)
    }

    /// The nearest place to this one that a foot can be put down on.
    fn foothold(&self, wanted: Vec2, feet: f32) -> Option<Vec3> {
        /// Half a foot, near enough.
        const FOOT: f32 = 1.2;
        let mut at = wanted;
        // Twice, for a corner.
        for wall in self.walls(feet).chain(self.walls(feet)) {
            if !over(at, wall, FOOT) {
                continue;
            }
            let (min, max) = (wall.0.xz() - FOOT, wall.1.xz() + FOOT);
            let ways =
                [(at.x - min.x, Vec2::NEG_X), (max.x - at.x, Vec2::X), (at.y - min.y, Vec2::NEG_Y), (max.y - at.y, Vec2::Y)];
            let (far, way) = ways.into_iter().fold((f32::MAX, Vec2::ZERO), |best, way| if way.0 < best.0 { way } else { best });
            at += way * far;
        }
        if let Some(height) = self.height(at, feet) {
            return Some(Vec3::new(at.x, height, at.y));
        }
        let holds = self.blocks.iter().filter_map(|(min, max)| {
            let room = ((max.xz() - min.xz()) / 2.0).min(Vec2::splat(FOOT * 0.6));
            let near = at.clamp(min.xz() + room, max.xz() - room);
            Some(Vec3::new(near.x, self.height(near, feet)?, near.y))
        });
        let far = |hold: &Vec3| hold.xz().distance_squared(wanted);
        holds.filter(|hold| far(hold) < ASTRAY * ASTRAY).min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// How fast what is under a foot carries it along.
    fn flow(&self, at: Vec3, feet: f32) -> Vec3 {
        let on = |belt: &&Belt| at.xz().cmpgt(belt.min).all() && at.xz().cmplt(belt.max).all() && at.y < feet + 1.0;
        self.belts.iter().find(on).map_or(Vec3::ZERO, |belt| Vec3::new(belt.flow.x, 0.0, belt.flow.y))
    }
}

/// What the mech is doing during one step of time.
pub(crate) struct Moment<'a> {
    pub at: Vec3,
    pub turn: Quat,
    /// How fast it moves through the world.
    pub going: Vec3,
    pub grounded: bool,
    pub drive: &'a Drive,
    pub ground: &'a Ground,
    /// Where its body goes over its feet for what the arms do, to the right, up and back, in meters.
    pub urge: Vec3,
    pub dt: f32,
}

/// A value that is pulled to its target and carries on past it, as something heavy does.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Spring {
    pub at: f32,
    pub speed: f32,
}

impl Spring {
    pub fn step(&mut self, target: f32, hertz: f32, damping: f32, dt: f32) {
        let k = hertz * TAU;
        self.speed += ((target - self.at) * k * k - 2.0 * damping * k * self.speed) * dt;
        self.at += self.speed * dt;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// Down, and not to be moved.
    Stands,
    /// On its way to the next place. How far along it is, and how many seconds all of it takes.
    Swings { from: Vec3, share: f32, time: f32 },
    /// Carried along: in the air, or sliding over the deck.
    Free,
}

/// One leg, as the model has it, and where its foot is.
#[derive(Clone, Copy, Debug)]
struct Leg {
    front: f32,
    right: f32,
    /// From the middle of the hips.
    hip: Vec3,
    /// From hip to knee and from knee to ankle.
    thigh: Vec3,
    shin: Vec3,
    /// The way the knee stands out from the line between hip and ankle.
    out: Vec3,
    /// Where the sole is at rest, from the middle of the feet, and how far the ankle is above it.
    home: Vec3,
    ankle: f32,
    /// The middle of the sole, in the world, and the way the foot is turned.
    at: Vec3,
    turn: Quat,
    step: Step,
    /// The same place from the mech, and how fast that changes, while it is free.
    from_mech: Vec3,
    speed: Vec3,
    /// How far the sole is held level: 1 on the ground, and 0 when it hangs from the shin.
    level: f32,
}

/// A foot that has just come down: where, and how hard, from 0 to 1.
pub type Footfall = (Vec3, f32);

#[derive(Clone, Debug)]
pub(crate) struct Four {
    legs: [Leg; 4],
    /// Where the hips are at rest, from the middle of the feet.
    hips: Vec3,
    /// How far into a round of steps it is, 0 to 1.
    pub round: f32,
    /// How far the body has gone down, to the right and back, in meters.
    sink: Spring,
    aside: Spring,
    behind: Spring,
    /// How far its nose is up and its right side, in radians.
    nose: Spring,
    side: Spring,
    slides: bool,
    /// All its feet are where they should be, and it is going nowhere.
    rests: bool,
    /// How much of a hurry its feet are in to catch up, from 1 to 0.
    behindhand: f32,
    was: Option<Was>,
    /// How far the legs are into a swing to and fro, in the air.
    sway: f32,
    /// How hard it is being pushed, in the world, and how fast it turns to its left, in radians a second.
    push: Vec3,
    turning: f32,
    /// Which leg gives way in a stagger.
    gives: usize,
    staggers: bool,
    falls: Vec<Footfall>,
}

/// What the last step of time left.
#[derive(Clone, Copy, Debug)]
struct Was {
    at: Vec3,
    going: Vec3,
    yaw: Quat,
    grounded: bool,
    /// How fast it was last seen to fall.
    fall: f32,
}

/// Where the parts of one leg are: thigh, shin and foot.
pub(crate) type Placed = [Affine3A; 3];

/// The way across a leg that its knee turns about.
fn hinge(line: Vec3, out: Vec3) -> Vec3 {
    out.cross(line).normalize_or(Vec3::X)
}

/// The turn that takes a limb and its hinge from how they were made to how they are.
fn turned((made, made_hinge): (Vec3, Vec3), (now, hinge): (Vec3, Vec3)) -> Quat {
    let frame = |way: Vec3, hinge: Vec3| {
        let way = way.normalize();
        let hinge = hinge.reject_from_normalized(way).normalize_or(way.any_orthonormal_vector());
        Mat3::from_cols(way, hinge, way.cross(hinge))
    };
    Quat::from_mat3(&(frame(now, hinge) * frame(made, made_hinge).transpose()))
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let x = ((at - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Four {
    /// From where the hips are at rest and, for each of [`LEGS`], the places of thigh, shin and foot, each from
    /// what it hangs from.
    pub fn new(hips: Vec3, legs: [[Vec3; 3]; 4]) -> Self {
        let legs = std::array::from_fn(|i| {
            let [hip, thigh, shin] = legs[i];
            let line = (thigh + shin).normalize();
            let ankle = hips + hip + thigh + shin;
            Leg {
                front: if LEGS[i].starts_with("front") { 1.0 } else { -1.0 },
                right: if LEGS[i].ends_with('R') { 1.0 } else { -1.0 },
                hip,
                thigh,
                shin,
                out: thigh.reject_from_normalized(line).normalize(),
                home: ankle.with_y(0.0),
                ankle: ankle.y,
                at: ankle.with_y(0.0),
                turn: Quat::IDENTITY,
                step: Step::Stands,
                from_mech: ankle.with_y(0.0),
                speed: Vec3::ZERO,
                level: 1.0,
            }
        });
        Self {
            legs,
            hips,
            round: 0.0,
            sink: Spring::default(),
            aside: Spring::default(),
            behind: Spring::default(),
            nose: Spring::default(),
            side: Spring::default(),
            slides: false,
            rests: true,
            behindhand: 0.0,
            was: None,
            sway: 0.0,
            push: Vec3::ZERO,
            turning: 0.0,
            gives: 0,
            staggers: false,
            falls: Vec::new(),
        }
    }

    /// Forgets where its feet were, and puts them down wherever it is next.
    pub fn start_anew(&mut self) {
        self.was = None;
    }

    /// The feet that have come down since this was last asked.
    pub fn footfalls(&mut self) -> Vec<Footfall> {
        std::mem::take(&mut self.falls)
    }

    /// The middle of each sole.
    pub fn soles(&self) -> [Vec3; 4] {
        self.legs.map(|leg| leg.at)
    }

    pub fn step(&mut self, now: &Moment) {
        let yaw = level(now.turn);
        let was = self.was.unwrap_or(Was { at: Vec3::INFINITY, going: now.going, yaw, grounded: now.grounded, fall: 0.0 });
        if now.at.distance(was.at) > PUT || !was.at.is_finite() {
            self.put_down(now, yaw);
        }
        let push = ((now.going - was.going) / now.dt).clamp_length_max(1_500.0);
        self.push += (push - self.push) * (1.0 - (-16.0 * now.dt).exp());
        let (axis, angle) = (yaw * was.yaw.inverse()).to_axis_angle();
        let turning = (angle * axis.y / now.dt).clamp(-3.0, 3.0);
        self.turning += (turning - self.turning) * (1.0 - (-12.0 * now.dt).exp());
        // How it moves over what it stands on, which may itself be moving.
        let over = (now.going - now.ground.flow(now.at, now.at.y)).with_y(0.0);
        let d = now.drive;
        let sliding = d.skate.max(d.launch).max(d.brake);
        // No legs this long can step any faster than that, either.
        let (some, fast) = if self.slides { (0.3, 27.0) } else { (0.5, 31.0) };
        self.slides = now.grounded && (sliding > some || over.length() > fast);

        if now.grounded && was.grounded && now.at.distance(was.at) < PUT {
            // Up a ledge it goes all at once, but only its feet do. The body follows.
            let up = now.at.y - was.at.y;
            self.sink.at += up;
            self.legs.iter_mut().for_each(|leg| leg.from_mech.y -= up);
        }
        if now.grounded && !was.grounded {
            // The deck stops the feet, and the rest of it goes on down.
            self.sink.speed += was.fall * 0.8;
            self.falls.push((now.at, (was.fall / 60.0).min(1.0)));
        }
        if d.stagger > 0.3 && !self.staggers {
            // The one that carried the least gives way: whatever is up, or else the next in turn.
            let up = self.legs.iter().position(|leg| leg.step != Step::Stands);
            self.gives = up.unwrap_or((self.gives + 1) % 4);
            self.sink.speed += 9.0;
        }
        self.staggers = d.stagger > 0.3;

        if now.grounded && !self.slides {
            self.walk(now, yaw, over);
        } else {
            self.carry(now, yaw, over);
        }
        self.ride(now, yaw, over);
        let fall = if now.grounded { 0.0 } else { (-now.going.y).max(0.0) };
        self.was = Some(Was { at: now.at, going: now.going, yaw, grounded: now.grounded, fall });
        self.falls.truncate(16);
    }

    /// Stands it here from nothing.
    fn put_down(&mut self, now: &Moment, yaw: Quat) {
        for leg in &mut self.legs {
            let home = now.at + yaw * leg.home;
            leg.at = now.ground.foothold(home.xz(), now.at.y).unwrap_or(home);
            (leg.turn, leg.from_mech, leg.speed, leg.step) = (yaw, leg.home, Vec3::ZERO, Step::Stands);
        }
        self.push = Vec3::ZERO;
        for spring in [&mut self.sink, &mut self.aside, &mut self.behind, &mut self.nose, &mut self.side] {
            *spring = Spring::default();
        }
    }

    /// On the ground, and slow enough to put one foot before the other.
    fn walk(&mut self, now: &Moment, yaw: Quat, over: Vec3) {
        /// Metres off its place at which a foot that has nothing else to do is moved.
        const OFF: f32 = 0.9;
        let d = now.drive;
        // Turning on the spot, the feet have as far to go.
        let speed = over.length().max(self.turning.abs() * 6.0);
        let moves = speed > 1.2;
        let haste = (speed / 24.0).min(1.0);
        // Seconds for a round of steps, and the share of it that a foot is down.
        let round = if self.staggers { 0.5 } else { (13.0 / speed.max(1.0)).clamp(0.42, 0.95) };
        let down = 0.74 - 0.18 * haste;
        // Bracing, it stands wide.
        let wide = 1.0 + 0.17 * d.charge + 0.1 * d.stagger;
        // Going fast, it needs the length of its legs for the stride.
        let shape = Vec3::new(wide, 1.0, wide * (1.0 - 0.24 * haste));
        let homes = self.legs.map(|leg| now.at + yaw * (leg.home * shape));
        let off = |leg: &Leg, home: Vec3| {
            let hold = now.ground.foothold(home.xz(), now.at.y);
            hold.map_or(0.0, |hold| hold.xz().distance(leg.at.xz()))
        };
        let gone = |leg: &Leg| {
            let height = now.ground.height(leg.at.xz(), now.at.y);
            leg.step == Step::Stands && height.is_none_or(|height| (height - leg.at.y).abs() > 0.25)
        };
        let restless = self.legs.iter().zip(homes).any(|(leg, home)| leg.step != Step::Stands || off(leg, home) > OFF);
        let hips = self.hips_at(now);
        let stretched = self.legs.map(|leg| {
            let ankle = leg.at + Vec3::Y * leg.ankle;
            leg.step == Step::Stands
                && hips.transform_point3(leg.hip).distance(ankle) > (leg.thigh.length() + leg.shin.length()) * 0.975
        });
        // Setting off, the body is ahead of its feet at once, and they hurry after it.
        let hurry = 1.0 + 0.8 * self.behindhand;
        self.behindhand = (self.behindhand - now.dt / 0.35).max(0.0);
        if moves && self.rests {
            (self.round, self.behindhand) = (0.0, haste);
        } else if moves || restless {
            self.round = (self.round + now.dt / round * hurry).fract();
        }
        self.rests = !moves && !restless;
        let mut up = self.legs.iter().filter(|leg| matches!(leg.step, Step::Swings { .. })).count();
        for (i, home) in homes.into_iter().enumerate() {
            let leg = &mut self.legs[i];
            let lead = (over * round * down * 0.5).clamp_length_max(3.7);
            match leg.step {
                Step::Free => {
                    // It comes down where it is, and is put right in its turn.
                    leg.at = now.ground.foothold(leg.at.xz(), now.at.y).unwrap_or(leg.at);
                    leg.step = Step::Stands;
                }
                Step::Stands => {
                    leg.at += now.ground.flow(leg.at, now.at.y) * now.dt;
                    let since = (self.round - LIFTS[i] + 1.0).fract();
                    let turn = since < (1.0 - down) * 0.6;
                    // However late it lifts, it is down again in time for the next.
                    let time = round * (1.0 - down - since);
                    // Out of turn only if it can't wait, because that puts the others out of step.
                    let (far, round_far) = if moves { (6.0, 1.3) } else { (OFF, 0.7) };
                    let late = stretched[i] && off(leg, home + lead) > far || leg.turn.angle_between(yaw) > round_far;
                    if up >= 2 && !gone(leg) {
                        // Two have to stay down.
                    } else if turn && (moves || off(leg, home) > OFF * 0.5) {
                        leg.step = Step::Swings { from: leg.at, share: 0.0, time };
                        up += 1;
                    } else if late || gone(leg) {
                        leg.step = Step::Swings { from: leg.at, share: 0.0, time: 0.2 };
                        up += 1;
                    }
                }
                Step::Swings { from, share, time } => {
                    // Where it will be when it is half way through its time on the ground.
                    let left = time * (1.0 - share);
                    let turned = Quat::from_rotation_y(self.turning * (left + round * down * 0.5));
                    let to = now.at + turned * (home - now.at) + over * left + turned * lead;
                    let hold = now.ground.foothold(to.xz(), now.at.y);
                    let mut share = share + now.dt / time * hurry;
                    let to = hold.unwrap_or_else(|| {
                        // Nothing there: it feels about over the edge.
                        share = share.min(0.7);
                        (now.at + yaw * leg.home * 0.8).with_y(now.at.y - 0.6)
                    });
                    if share >= 1.0 {
                        (leg.at, leg.turn, leg.step) = (to, yaw, Step::Stands);
                        let hard = 0.25 + 0.4 * haste + 0.3 * d.stagger;
                        self.falls.push((to, hard));
                        self.sink.speed += 1.4 + 3.4 * haste + 4.0 * d.stagger;
                        // The body tips a little onto the foot that has just taken its weight.
                        self.nose.speed -= leg.front * (0.1 + 0.12 * haste);
                        self.side.speed -= leg.right * (0.12 + 0.12 * haste);
                    } else {
                        // Up and forward quickly, and then down hard.
                        let along = smooth(0.0, 0.92, share);
                        let lift = (std::f32::consts::PI * share.powf(0.8)).sin() * (0.9 + 1.0 * haste);
                        let rise = if to.y > from.y { smooth(0.0, 0.45, share) } else { smooth(0.55, 1.0, share) };
                        leg.at = from.lerp(to, along);
                        leg.at.y = from.y + (to.y - from.y) * rise + lift;
                        leg.turn = leg.turn.slerp(yaw, along);
                        leg.step = Step::Swings { from, share, time };
                    }
                }
            }
            leg.level += (1.0 - leg.level) * (1.0 - (-24.0 * now.dt).exp());
            // Should it be let go of, it starts from here.
            leg.from_mech = now.turn.inverse() * (leg.at - now.at);
            leg.speed = yaw.inverse() * -over * 0.25;
        }
    }

    /// In the air, or sliding over the deck: the feet hang on the body, and lag behind it.
    fn carry(&mut self, now: &Moment, yaw: Quat, over: Vec3) {
        let d = now.drive;
        let turn = if now.grounded { yaw } else { now.turn };
        let push = turn.inverse() * self.push;
        // Falling, it feels for the ground a moment ahead.
        let height = now.at.y - now.ground.floor_below(now.at);
        let soon = height / (-now.going.y).max(1.0);
        let reach = if now.grounded || now.going.y > -6.0 { 0.0 } else { 1.0 - smooth(0.1, 0.42, soon) };
        // Going up, the legs hang long under it, as if they had only just let go of the ground.
        let rises = smooth(2.0, 26.0, now.going.y) * (1.0 - d.launch);
        self.sway = (self.sway + now.dt * 1.9) % (TAU * 2.0);
        for (i, leg) in self.legs.iter_mut().enumerate() {
            leg.step = Step::Free;
            let (home, f, r) = (leg.home, leg.front, leg.right);
            // Meters right, up and back.
            let mut to = if now.grounded {
                // Low and wide like a sled, one side ahead of the other and the hind ones pushing. Braking,
                // all four dig in ahead.
                let ahead = 0.7 * f * r + 1.8 * d.brake;
                let trail = d.skate.max(1.7 * d.launch) * (1.0 - d.brake) * if f > 0.0 { 0.2 } else { 1.7 };
                home * Vec3::new(1.12, 0.0, 1.06) + Vec3::new(0.0, 0.0, trail - ahead)
            } else {
                // Left to hang, no two do the same, and none is ever quite still.
                let sway = Vec3::new(0.0, 0.3, 0.45) * Vec3::splat(self.sway + i as f32 * 1.9).map(f32::sin);
                let mut to = home * Vec3::new(0.86, 0.0, 0.8) + Vec3::Y * if f > 0.0 { 1.9 } else { 0.7 } + sway;
                for (weight, pose) in [
                    (rises, home * Vec3::new(0.72, 0.0, 0.62) + Vec3::new(0.0, -1.3, if f > 0.0 { 0.8 } else { 1.6 })),
                    // Tucked up in front and trailing behind.
                    (d.boost, if f > 0.0 { Vec3::new(3.1 * r, 2.3, -1.8) } else { Vec3::new(3.0 * r, 1.9, 7.4) }),
                    // Flat out: folded under it, and straight back.
                    (d.launch, if f > 0.0 { Vec3::new(2.9 * r, 3.0, 1.2) } else { Vec3::new(2.5 * r, 3.4, 9.0) }),
                    (d.brake, home * Vec3::new(1.05, 0.0, 1.0) + Vec3::new(0.0, 0.8, -2.2)),
                    (d.charge, home * Vec3::new(0.95, 0.0, 0.9) + Vec3::Y * 1.6),
                    (reach, home * Vec3::new(0.96, 0.0, 0.96) - Vec3::Y * 0.7),
                ] {
                    to = to.lerp(pose, weight.clamp(0.0, 1.0));
                }
                to
            };
            let lag = if now.grounded { 0.006 } else { 0.011 };
            to -= (push * lag * if f > 0.0 { 0.8 } else { 1.0 }).clamp_length_max(2.4);
            let (stiff, damp) = if now.grounded { (190.0, 0.6) } else { (105.0 + 200.0 * reach, 0.5) };
            leg.speed += ((to - leg.from_mech) * stiff - leg.speed * 2.0 * damp * f32::sqrt(stiff)) * now.dt;
            leg.from_mech += leg.speed * now.dt;
            leg.at = now.at + turn * leg.from_mech;
            let ground = now.ground.height(leg.at.xz(), now.at.y);
            if now.grounded {
                // It follows the ground, and holds its height over a gap.
                let to = ground.unwrap_or(now.at.y);
                let before = leg.from_mech.y;
                leg.from_mech.y = before + (to - now.at.y - before) * (1.0 - (-30.0 * now.dt).exp());
                (leg.at.y, leg.speed.y) = ((now.at.y + leg.from_mech.y).max(ground.unwrap_or(f32::MIN)), 0.0);
            } else if let Some(ground) = ground {
                leg.at.y = leg.at.y.max(ground);
            }
            leg.turn = leg.turn.slerp(yaw, 1.0 - (-14.0 * now.dt).exp());
            let level = if now.grounded { 1.0 } else { reach };
            leg.level += (level - leg.level) * (1.0 - (-12.0 * now.dt).exp());
        }
        // So that it sets off with the right foot when it slows to a walk.
        if over.length() > 1.2 {
            self.round = 0.0;
        }
    }

    /// The body, on its springs between the feet.
    fn ride(&mut self, now: &Moment, yaw: Quat, over: Vec3) {
        let d = now.drive;
        let push = yaw.inverse() * self.push;
        let still = 1.0 - (over.length() / 12.0).min(1.0);
        let (mut crouch, mut nose, mut side) = (0.0, 0.0, 0.0);
        if now.grounded {
            crouch = 0.2 + 0.55 * d.walk.min(1.0) + 0.45 * d.aim * still;
            crouch +=
                (2.3 * d.skate).max(3.0 * d.launch).max(1.9 * d.brake).max(2.6 * d.land).max(2.7 * d.charge).max(1.7 * d.stagger);
            // It lies along whatever its feet stand on.
            let height = |leg: &Leg| if leg.step == Step::Free { leg.from_mech.y } else { leg.at.y - now.at.y };
            let resting = |leg: &&Leg| !matches!(leg.step, Step::Swings { .. });
            let mean = |of: &dyn Fn(&Leg) -> bool| {
                let all: Vec<f32> = self.legs.iter().filter(resting).filter(|leg| of(leg)).map(height).collect();
                (!all.is_empty()).then(|| all.iter().sum::<f32>() / all.len() as f32)
            };
            let slope = |a: Option<f32>, b: Option<f32>| if let (Some(a), Some(b)) = (a, b) { (a - b) / 10.0 } else { 0.0 };
            nose = 0.7 * slope(mean(&|leg| leg.front > 0.0), mean(&|leg| leg.front < 0.0));
            side = 0.7 * slope(mean(&|leg| leg.right > 0.0), mean(&|leg| leg.right < 0.0));
            let lowest = self.legs.iter().filter(resting).map(height).fold(0.0, f32::min);
            crouch -= 0.5 * mean(&|_| true).unwrap_or(0.0) + 0.3 * lowest;
            // Low enough for every foot that stands to be reached.
            for leg in self.legs.iter().filter(resting) {
                let (hip, ankle) = (now.at + yaw * (self.hips + leg.hip), leg.at + Vec3::Y * leg.ankle);
                let long = (leg.thigh.length() + leg.shin.length()) * 0.95;
                let down = (long * long - hip.xz().distance_squared(ankle.xz())).max(0.0).sqrt();
                crouch = f32::max(crouch, (hip.y - ankle.y - down).min(3.4));
            }
            // Its stern squats as it pushes off, and its nose dives as it stops.
            nose += (-push.z * 0.0011).clamp(-0.16, 0.16) + 0.1 * d.charge;
            side += (push.x * 0.0008).clamp(-0.13, 0.13);
            let gives = &self.legs[self.gives];
            nose -= 0.17 * gives.front * d.stagger;
            side -= 0.17 * gives.right * d.stagger;
            // Into a blow and back over its hind legs for a swing at it.
            crouch -= 1.3 * now.urge.y;
            nose += 0.06 * now.urge.z;
            side -= 0.04 * now.urge.x;
        }
        // All that weight takes its time to come up again, unless it has to keep pace with its feet.
        let damp = if now.grounded { 0.46 } else { 0.7 };
        self.sink.step(crouch, 1.3 + 0.5 * d.walk.min(1.0), damp, now.dt);
        if self.sink.at > 4.2 {
            // As far as the knees fold.
            self.sink.at -= (self.sink.at - 4.2) * (1.0 - (-14.0 * now.dt).exp());
            self.sink.speed = self.sink.speed.min(0.0);
        }
        // It hangs back from every push, and leans into it. A gun that kicks moves the body and not the feet.
        let back = (-push.z * 0.007).clamp(-1.3, 1.3) - 0.07 * d.lean.x.clamp(-16.0, 16.0);
        let aside = (-push.x * 0.007).clamp(-1.3, 1.3);
        let urge = if now.grounded { now.urge * 1.3 } else { Vec3::ZERO };
        self.behind.step(back + urge.z, 1.9, 0.45, now.dt);
        self.aside.step(aside + urge.x, 1.9, 0.45, now.dt);
        self.nose.step(nose, 1.5, 0.42, now.dt);
        self.side.step(side, 1.5, 0.42, now.dt);
    }

    /// Where the hips are, before the stance turns them.
    pub fn hips_at(&self, now: &Moment) -> Affine3A {
        let off = Vec3::new(self.aside.at.clamp(-1.6, 1.6), 0.0, self.behind.at.clamp(-1.6, 1.6));
        let at = now.at + now.turn * (self.hips + off) - Vec3::Y * self.sink.at;
        let tilt = Quat::from_rotation_x(self.nose.at) * Quat::from_rotation_z(self.side.at);
        Affine3A::from_rotation_translation(now.turn * tilt, at)
    }

    /// Bends the legs so that they reach from these hips to the feet.
    pub fn reach(&self, hips: Affine3A) -> [Placed; 4] {
        self.legs.map(|leg| {
            let body = Quat::from_mat3a(&hips.matrix3);
            let hip = hips.transform_point3(leg.hip);
            let ankle = leg.at + Vec3::Y * leg.ankle;
            let (long, short) = (leg.thigh.length(), leg.shin.length());
            let line = (ankle - hip).normalize_or(Vec3::NEG_Y);
            let far = hip.distance(ankle).clamp((long - short).abs() + 0.5, (long + short) * 0.996);
            // As far to the side of `out` as the two halves reach.
            let out = (body * leg.out).reject_from_normalized(line).normalize_or(body * leg.out);
            let along = (long * long - short * short + far * far) / (2.0 * far);
            let knee = hip + line * along + out * (long * long - along * along).max(0.0).sqrt();
            let ankle = hip + line * far;
            let made = hinge((leg.thigh + leg.shin).normalize(), leg.out);
            let hinge = hinge(line, out);
            let thigh = turned((leg.thigh, made), (knee - hip, hinge));
            let shin = turned((leg.shin, made), (ankle - knee, hinge));
            // Left to itself, its toes hang down.
            let droops = Quat::from_axis_angle(Vec3::Y.cross(leg.home.normalize_or(Vec3::Z)).normalize_or(Vec3::X), 0.5);
            let foot = (shin * droops).slerp(leg.turn, leg.level);
            [(thigh, hip), (shin, knee), (foot, ankle)].map(|(turn, at)| Affine3A::from_rotation_translation(turn, at))
        })
    }

    /// The thruster behind each knee: which leg, its place on the shin as that was made, and the way it blows.
    pub fn jets(&self) -> impl Iterator<Item = (usize, Vec3, Vec3)> {
        self.legs.iter().enumerate().map(|(i, leg)| {
            let down = leg.shin.normalize();
            let out = leg.out.reject_from_normalized(down).normalize();
            (i, down * 2.35 - out * 1.2, down - out * 0.2)
        })
    }
}

impl Ground {
    /// The height of whatever is straight under a mech, however far down.
    fn floor_below(&self, at: Vec3) -> f32 {
        let tops = self.blocks.iter().filter(|block| over(at.xz(), block, 3.0) && block.1.y <= at.y + 1.0).map(|(_, max)| max.y);
        tops.fold(self.floor.unwrap_or(at.y), f32::max)
    }
}

/// The part of a turn that is about the upright.
fn level(turn: Quat) -> Quat {
    let ahead = turn * Vec3::NEG_Z;
    Quat::from_rotation_y((-ahead.x).atan2(-ahead.z))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    const HIPS: Vec3 = Vec3::new(0.0, 9.0, 0.0);

    /// The legs of art/blender/trestle.py.
    fn made() -> Four {
        let joints = |front: bool, right: bool| {
            let at = |x: f32, y: f32, z: f32| Vec3::new(if right { x } else { -x }, y, z);
            let (hip, knee, ankle) = if front {
                (at(2.05, 7.8, -1.85), at(4.75, 6.2, -3.75), at(4.95, 1.25, -5.0))
            } else {
                (at(2.1, 7.8, 1.8), at(4.8, 6.2, 3.75), at(5.15, 1.25, 5.3))
            };
            [hip - HIPS, knee - hip, ankle - knee]
        };
        Four::new(HIPS, LEGS.map(|leg| joints(leg.starts_with("front"), leg.ends_with('R'))))
    }

    struct Walker {
        four: Four,
        at: Vec3,
        turn: f32,
        going: Vec3,
        grounded: bool,
        drive: Drive,
        ground: Ground,
    }

    impl Walker {
        fn new(at: Vec3, ground: Ground) -> Self {
            let mut new =
                Self { four: made(), at, turn: 0.0, going: Vec3::ZERO, grounded: true, drive: Drive::default(), ground };
            (0..180).for_each(|_| new.step());
            new.four.footfalls();
            new
        }

        fn now(&self) -> Moment<'_> {
            let turn = Quat::from_rotation_y(self.turn);
            Moment {
                at: self.at,
                turn,
                going: self.going,
                grounded: self.grounded,
                drive: &self.drive,
                ground: &self.ground,
                urge: Vec3::ZERO,
                dt: DT,
            }
        }

        fn step(&mut self) {
            self.at += self.going * DT;
            let mut four = self.four.clone();
            four.step(&self.now());
            self.four = four;
            self.sound();
        }

        fn hips(&self) -> Affine3A {
            self.four.hips_at(&self.now())
        }

        /// What has to be so in every moment, whatever it does.
        fn sound(&self) {
            let hips = self.hips();
            assert!(hips.is_finite());
            let low = hips.translation.y - self.at.y;
            assert!((2.5..13.0).contains(&low), "the hips are {low} m over its place");
            for (leg, [thigh, shin, foot]) in self.four.legs.iter().zip(self.four.reach(hips)) {
                assert!(thigh.is_finite() && shin.is_finite() && foot.is_finite());
                // The parts hang together.
                let (knee, ankle) = (thigh.transform_point3(leg.thigh), shin.transform_point3(leg.shin));
                assert!(knee.distance(shin.translation.into()) < 0.01 && ankle.distance(foot.translation.into()) < 0.05);
            }
        }

        /// How far the drawn foot is from where it is meant to stand.
        fn misses(&self) -> [f32; 4] {
            let placed = self.four.reach(self.hips());
            std::array::from_fn(|i| {
                let leg = &self.four.legs[i];
                (leg.at + Vec3::Y * leg.ankle).distance(placed[i][2].translation.into())
            })
        }

        fn standing(&self) -> [Option<Vec3>; 4] {
            self.four.legs.map(|leg| (leg.step == Step::Stands).then_some(leg.at))
        }
    }

    #[test]
    fn at_rest_the_legs_are_as_they_were_made() {
        let four = made();
        for (leg, [thigh, shin, foot]) in four.legs.iter().zip(four.reach(Affine3A::from_translation(HIPS))) {
            for (part, at) in
                [(thigh, HIPS + leg.hip), (shin, HIPS + leg.hip + leg.thigh), (foot, leg.home + Vec3::Y * leg.ankle)]
            {
                let (_, turn, place) = part.to_scale_rotation_translation();
                assert!(place.distance(at) < 0.02 && turn.angle_between(Quat::IDENTITY) < 0.02, "{place}, not {at}: {turn}");
            }
        }
    }

    #[test]
    fn standing_feet_stay_where_they_are_while_the_body_moves() {
        let mut m = Walker::new(Vec3::ZERO, Ground::default());
        let before = m.four.soles();
        for step in 0..240 {
            // Hits and guns throw it about.
            m.drive.lean = Vec2::new((step as f32 * 0.2).sin() * 14.0, 0.0);
            m.step();
            assert_eq!(m.four.soles(), before);
            assert!(m.misses().into_iter().all(|far| far < 0.05), "{:?}", m.misses());
        }
    }

    #[test]
    fn walking_the_feet_on_the_ground_never_slide_and_two_are_always_down() {
        for (speed, turning) in [(6.0, 0.0), (22.0, 0.0), (26.0, 0.0), (22.0, 1.6), (0.0, 3.0)] {
            let mut m = Walker::new(Vec3::ZERO, Ground::default());
            m.drive.walk = 1.0;
            let (mut stepped, mut worst) = (0, 0.0f32);
            for tick in 0..300 {
                m.turn += turning * DT;
                m.going = Quat::from_rotation_y(m.turn) * Vec3::NEG_Z * speed;
                let before = m.standing();
                m.step();
                let after = m.standing();
                assert!(after.iter().flatten().count() >= 2, "{speed}: {:?}", m.four.legs.map(|leg| leg.step));
                for (before, after) in before.iter().zip(&after) {
                    if let (Some(before), Some(after)) = (before, after) {
                        assert_eq!(before, after);
                    }
                }
                if tick > 60 {
                    // It takes a round of steps to catch up with a start from nothing.
                    worst = m.misses().into_iter().fold(worst, f32::max);
                }
                stepped += m.four.footfalls().len();
            }
            assert!(stepped > 14, "only {stepped} steps at {speed}");
            assert!(worst < 0.7 + turning * 0.2, "a foot was {worst} m out of reach at {speed} m/s, turning {turning}");
        }
    }

    fn block(min: [f32; 3], max: [f32; 3]) -> (Vec3, Vec3) {
        (min.into(), max.into())
    }

    #[test]
    fn each_foot_finds_its_own_height() {
        // A ledge under its right side.
        let ground = Ground { floor: Some(0.0), blocks: vec![block([1.0, 0.0, -50.0], [40.0, 2.0, 50.0])], belts: vec![] };
        let m = Walker::new(Vec3::Y * 2.0, ground);
        for (sole, leg) in m.four.soles().into_iter().zip(LEGS) {
            let height = if leg.ends_with('R') { 2.0 } else { 0.0 };
            assert!((sole.y - height).abs() < 0.01, "{leg} is at {sole}");
        }
        assert!(m.misses().into_iter().all(|far| far < 0.05), "{:?}", m.misses());
    }

    #[test]
    fn the_body_is_not_jerked_up_a_ledge() {
        for skate in [0.0, 1.0] {
            let ledge = block([-50.0, 0.0, -400.0], [50.0, 3.0, 0.0]);
            let mut m = Walker::new(Vec3::Z * 16.0, Ground { floor: Some(0.0), blocks: vec![ledge], belts: vec![] });
            m.going = Vec3::NEG_Z * (20.0 + 40.0 * skate);
            m.drive = Drive { walk: 1.0 - skate, skate, ..default() };
            for _ in 0..120 {
                let before = m.hips().translation.y;
                if m.at.z < 4.0 {
                    m.at.y = 3.0;
                }
                m.step();
                let moved = (m.hips().translation.y - before).abs();
                assert!(moved < 0.6, "the hips went up {moved} m at once");
            }
            assert!(m.four.soles().into_iter().all(|sole| sole.y >= 3.0));
        }
    }

    #[test]
    fn feet_keep_out_of_walls_and_off_what_isnt_there() {
        // A plate over nothing much, beside a wall.
        let plate = block([-4.5, -2.0, -4.5], [30.0, 0.0, 30.0]);
        let wall = block([4.8, 0.0, -20.0], [12.0, 30.0, 20.0]);
        let ground = Ground { floor: Some(-40.0), blocks: vec![plate, wall], belts: vec![] };
        let mut m = Walker::new(Vec3::ZERO, ground);
        for sole in m.four.soles() {
            assert!(sole.x < wall.0.x - 1.0 && sole.x > plate.0.x && sole.z > plate.0.z && sole.y == 0.0, "{sole}");
        }
        // The plate breaks: it goes on standing, somehow, until it falls.
        m.ground.blocks.remove(0);
        (0..60).for_each(|_| m.step());
    }

    #[test]
    fn what_moves_carries_the_feet_along() {
        let belt = Belt { min: Vec2::splat(-500.0), max: Vec2::splat(500.0), flow: Vec2::new(14.0, 0.0) };
        let mut m = Walker::new(Vec3::ZERO, Ground { floor: Some(0.0), blocks: vec![], belts: vec![belt] });
        m.going = Vec3::X * 14.0;
        (0..60).for_each(|_| m.step());
        m.four.footfalls();
        let from = m.four.soles().map(|sole| sole - m.at);
        (0..120).for_each(|_| m.step());
        for (sole, from) in m.four.soles().into_iter().zip(from) {
            assert!((sole - m.at).distance(from) < 0.01, "{sole}");
        }
        assert!(m.four.footfalls().is_empty(), "it has no reason to step");
    }

    #[test]
    fn it_falls_lands_and_comes_to_rest() {
        let mut m = Walker::new(Vec3::Y * 60.0, Ground { floor: Some(0.0), ..default() });
        m.grounded = false;
        m.drive.hover = 1.0;
        while m.at.y > 0.0 {
            m.going.y = (m.going.y - 62.0 * DT).max(-95.0);
            m.step();
        }
        // It has its feet out for the ground before it gets there.
        assert!(m.four.soles().into_iter().all(|sole| (sole.y - m.at.y).abs() < 1.6), "{:?} at {}", m.four.soles(), m.at);
        (m.at.y, m.going, m.grounded, m.drive) = (0.0, Vec3::ZERO, true, Drive { land: 1.0, ..default() });
        let mut lowest = f32::MAX;
        for _ in 0..180 {
            m.step();
            m.drive.land *= 0.95;
            lowest = lowest.min(m.hips().translation.y);
        }
        assert!((4.0..7.4).contains(&lowest), "it went down to {lowest}");
        assert!((m.hips().translation.y - 8.8).abs() < 0.3 && m.misses().into_iter().all(|far| far < 0.05));
    }

    #[test]
    fn every_way_of_moving_keeps_it_together() {
        let mut m = Walker::new(Vec3::ZERO, Ground { floor: Some(0.0), ..default() });
        let mut dice = crate::fx::Dice(5);
        for act in 0..120 {
            let mut one = |odds: f32| if dice.unit() < odds { 1.0 } else { 0.0 };
            m.drive = Drive { walk: one(0.4), skate: one(0.4), brake: one(0.2), charge: one(0.2), ..default() };
            m.drive = Drive { boost: one(0.4), launch: one(0.2), stagger: one(0.2), hover: one(0.4), ..m.drive };
            m.grounded = act % 3 != 0;
            m.going = dice.ball() * if m.grounded { Vec3::new(90.0, 0.0, 90.0) } else { Vec3::splat(300.0) };
            m.turn += dice.spread(1.0);
            (0..20).for_each(|_| m.step());
            if m.at.y < 0.0 {
                m.at.y = 0.0;
            }
        }
    }
}
