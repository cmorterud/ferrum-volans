//! How two legs carry a mech: feet that stay where they were put down until they take a step, hips that hang back from every push
//! and turn after the feet, and legs that trail behind in the air. The stances in mech.rs say how the legs are held, and this
//! says where the feet are for that.

use crate::four::{Footfall, Spring};
use bevy::math::Affine3A;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// How far a foot can be from where the stance has it before it takes a step, in meters and radians: at once, and once it has
/// stood like that for a while.
const OFF: (f32, f32) = (1.3, 0.42);
const UNEASY: (f32, f32) = (0.3, 0.12);
/// Seconds until then, and that a step takes.
const PATIENCE: f32 = 0.35;
const STEPS: f32 = 0.27;
/// How high a foot goes for a step, in meters.
const LIFTS: f32 = 0.75;
/// How far a foot can be turned from the body before it is dragged along, in radians, and how far off it can be, in meters.
const TWISTS: f32 = 1.05;
const DRAGS: f32 = 3.4;
/// Meters a second from which on it slides over the ground and takes no steps.
const SLIDES: f32 = 9.0;
/// How far the hips turn toward the way it slides, in radians.
const ROUND: f32 = 0.85;
/// How far the body hangs back from a push at most, in meters.
const BACK: f32 = 1.0;

/// How a mech moves during one step of time.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Moment {
    pub at: Vec3,
    pub yaw: f32,
    /// How fast it goes over what it stands on, and how fast it goes at all.
    pub over: Vec3,
    pub going: Vec3,
    /// How firmly its feet are to stay on the ground, from 0 to 1.
    pub planted: f32,
    /// How much of that is a walk, which moves the feet by itself.
    pub walk: f32,
    /// How much it slides along on its feet.
    pub skate: f32,
    /// How far the hips are turned for a cut, to the left and in radians, and how far the body goes with that: to the right, up
    /// and back, in meters.
    pub cut: f32,
    pub urge: Vec3,
    /// How much it shows of turning its hips to where it slides, and of its weight. 1 is as it is meant to be.
    pub hips: f32,
    pub heft: f32,
    pub dt: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    from: Vec3,
    from_yaw: f32,
    /// How far along it is, from 0 to 1.
    share: f32,
}

#[derive(Clone, Copy, Debug, Default)]
struct Foot {
    /// Its ankle, without how high that is, and the way that its toes point, in the world.
    at: Vec3,
    yaw: f32,
    step: Option<Step>,
    /// Seconds for which it has not stood quite where it should.
    uneasy: f32,
}

/// Where the stance alone would have a leg: its joints, and the way that its toes point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stance {
    pub hip: Vec3,
    pub knee: Vec3,
    pub ankle: Vec3,
    pub yaw: f32,
}

/// Where a foot is to be: its ankle over the ground, the way of its toes, and how much of that counts over the stance.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Placed {
    pub at: Vec3,
    pub yaw: f32,
    pub lift: f32,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Two {
    /// Right, then left.
    feet: [Foot; 2],
    /// Where it was a step of time ago, which way it looked, and how fast it went.
    was: Option<(Vec3, f32, Vec3)>,
    /// How hard it is being pushed, in the world, and how fast it turns to its left, in radians a second.
    pub push: Vec3,
    pub turning: f32,
    /// How far the body is to the right of and behind where its feet carry it, and how far it has gone down, in meters.
    aside: Spring,
    behind: Spring,
    sink: Spring,
    /// How far it has gone into a cut, and how far its hips have turned for that.
    urged: Vec3,
    cut: f32,
    /// How far it has bent its knees for both feet to reach the ground, in meters.
    stoops: f32,
    /// How much of where its feet are is up to them, and not to the stance.
    firm: f32,
    /// How far the hips are turned to the left of the chest: after the feet, and toward the way that it slides.
    after: f32,
    toward: f32,
    /// It goes backward as far as its hips can tell.
    astern: bool,
    /// How much the left leg does what the right one does in the stances, from 0 to 1.
    pub mirrored: f32,
    left_leads: bool,
    /// How far the legs are into a swing to and fro, in the air.
    sway: f32,
    falls: Vec<Footfall>,
}

/// The short way from one angle to another.
fn turned(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

fn smooth(share: f32) -> f32 {
    let x = share.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// As much as `value` as long as that is well under `most`, and never more than `most`.
fn soft(value: f32, most: f32) -> f32 {
    value / (1.0 + (value / most).abs())
}

fn eased(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}

impl Two {
    /// Takes in what has happened to the mech since the last time, before its joints are moved.
    pub fn feel(&mut self, now: &Moment) {
        let (was, yaw, went) = self.was.unwrap_or((now.at, now.yaw, now.going));
        let local = Quat::from_rotation_y(-now.yaw);
        let moved = now.at - was;
        if moved.length() > 40.0 {
            // It was put somewhere else.
            self.feet = self.feet.map(|foot| Foot { at: foot.at + moved, step: None, ..foot });
        } else {
            // Whatever it stands on takes its feet along.
            let carried = moved - now.over * now.dt;
            for foot in &mut self.feet {
                foot.at += carried;
                if let Some(step) = &mut foot.step {
                    step.from += carried;
                }
            }
        }
        self.was = Some((now.at, now.yaw, now.going));
        self.push = self.push.lerp((now.going - went) / now.dt.max(1e-4), eased(16.0, now.dt));
        self.turning += (turned(yaw, now.yaw) / now.dt.max(1e-4) - self.turning) * eased(20.0, now.dt);

        // The body is left behind at first, and catches up.
        let push = local * self.push * now.planted * now.heft;
        self.urged += (now.urge * now.planted - self.urged) * eased(17.0, now.dt);
        self.cut += (now.cut - self.cut) * eased(17.0, now.dt);
        self.aside.step(-soft(push.x * 0.006, BACK), 1.7, 0.5, now.dt);
        self.behind.step(-soft(push.z * 0.006, BACK), 1.7, 0.5, now.dt);
        self.sink.step(0.0, 2.2, 0.5, now.dt);
        for (spring, most) in [(&mut self.aside, 1.2), (&mut self.behind, 1.2), (&mut self.sink, 1.4)] {
            spring.at = spring.at.clamp(-most, most);
        }

        // Its feet go where it slides, and its chest stays with whom it looks at.
        let going = local * now.over;
        let speed = going.xz().length();
        if going.z.abs() > 0.3 * speed {
            self.astern = going.z > 0.0;
        }
        let slides = smooth((speed - 12.0) / 30.0) * now.planted.max(0.4) * (1.0 - now.walk);
        let sign = if self.astern { -1.0 } else { 1.0 };
        let heading = if slides > 0.0 { (-going.x * sign).atan2(-going.z * sign).clamp(-ROUND, ROUND) } else { 0.0 };
        self.toward += (heading * slides * now.hips - self.toward) * eased(8.0, now.dt);
        // The leg on the side that it goes to is the first.
        if going.x.abs() > 0.35 * speed && speed > 12.0 {
            self.left_leads = going.x < 0.0;
        } else if going.x.abs() < 0.15 * speed || speed < 4.0 {
            self.left_leads = false;
        }
        self.mirrored += (f32::from(u8::from(self.left_leads)) - self.mirrored) * eased(9.0, now.dt);
        self.sway = (self.sway + now.dt * 1.7) % (TAU * 2.0);
    }

    /// Something strikes the body, going that way as the mech sees it, in meters a second.
    pub fn shove(&mut self, way: Vec3) {
        self.aside.speed += way.x;
        self.behind.speed += way.z;
        self.sink.speed += 0.35 * way.length();
    }

    /// How firmly its feet stand now, if that is how firmly they should. It takes them a moment.
    pub fn firm(&mut self, wanted: f32, dt: f32) -> f32 {
        self.firm += (wanted - self.firm).clamp(-9.0 * dt, 9.0 * dt);
        self.firm
    }

    /// How far it bends its knees now if it has to for this much. It goes down at once, and rises when it can.
    pub fn stoop(&mut self, short: f32, dt: f32) -> f32 {
        self.stoops += (short - self.stoops) * eased(if short > self.stoops { 26.0 } else { 9.0 }, dt);
        self.stoops
    }

    /// How far the body is from where its feet carry it, as the mech sees it.
    pub fn off(&self) -> Vec3 {
        Vec3::new(self.aside.at, -self.sink.at.max(-0.2), self.behind.at) + self.urged
    }

    /// How far the hips are turned to the left of the chest, in degrees.
    pub fn hips(&self) -> f32 {
        (self.after + self.toward).to_degrees()
    }

    /// How a leg hangs in the air on top of its stance: the swing of its thigh forward and to the right, and of its shin, in degrees.
    pub fn trails(&self, left: bool, yaw: f32, going: Vec3) -> (Vec2, f32) {
        let local = Quat::from_rotation_y(-yaw);
        let (push, going) = (local * self.push, local * going);
        // No two legs weigh the same, or they would swing as one.
        let (own, phase) = if left { (1.15, 0.0) } else { (0.8, 2.1) };
        let ahead = soft(push.z * 0.09, 30.0) + soft(going.z * 0.08, 14.0);
        let aside = -soft(push.x * 0.08, 26.0) - soft(going.x * 0.16, 17.0);
        let sway = Vec2::new((self.sway + phase).sin() * 3.0, (self.sway * 0.7 + phase).sin() * 2.0);
        // Going up they hang long, and coming down they are drawn up for the ground.
        let falls = soft(-push.y * 0.05, 14.0) - soft(going.y * 0.08, 7.0);
        (Vec2::new(ahead * own + 0.6 * falls, aside * own) + sway, 0.6 * (ahead * own).min(0.0) - falls + sway.x * 0.6)
    }

    /// Puts the feet down for these stances, right and left.
    pub fn place(&mut self, now: &Moment, stances: [Stance; 2]) -> [Placed; 2] {
        let speed = now.over.with_y(0.0).length();
        // A stance is made on hips that look ahead.
        let back = Quat::from_rotation_y(-self.after - self.cut);
        let off = Quat::from_rotation_y(now.yaw) * self.off();
        let wanted = stances.map(|stance| {
            let from = (stance.ankle - now.at - off).with_y(0.0);
            (now.at + back * from, stance.yaw - self.after - self.cut)
        });
        let stands = now.planted > 0.5 && speed < SLIDES && now.skate < 0.8 && now.walk < 0.5;
        let busy = self.feet.map(|foot| foot.step.is_some());
        // Whichever has further to go moves first.
        let need = |foot: &Foot, (at, yaw): (Vec3, f32)| {
            (foot.at.xz().distance(at.xz()) / OFF.0).max(turned(foot.yaw, yaw).abs() / OFF.1)
        };
        let needs = [need(&self.feet[0], wanted[0]), need(&self.feet[1], wanted[1])];
        let mut placed = [Placed { at: Vec3::ZERO, yaw: 0.0, lift: 0.0 }; 2];
        for i in 0..2 {
            let (at, yaw) = wanted[i];
            let foot = &mut self.feet[i];
            let mut lift = 0.0;
            if !stands {
                // It goes along with the body, from wherever it was.
                foot.at += now.over.with_y(0.0) * now.dt;
                let share = eased(if now.planted > 0.5 && now.walk < 0.5 { 11.0 } else { 40.0 }, now.dt);
                foot.at = foot.at.lerp(at, share);
                foot.yaw += turned(foot.yaw, yaw) * share;
                (foot.step, foot.uneasy) = (None, 0.0);
            } else if let Some(step) = &mut foot.step {
                step.share += now.dt / STEPS;
                // To where that is by the time that it is down.
                let left = (1.0 - step.share).max(0.0) * STEPS;
                let ahead = (self.turning * left).clamp(-0.6, 0.6);
                let to = now.at + Quat::from_rotation_y(ahead) * (at - now.at) + now.over.with_y(0.0) * left;
                let along = smooth(step.share);
                foot.at = step.from.lerp(to, along);
                foot.yaw = step.from_yaw + turned(step.from_yaw, yaw + ahead) * along;
                let far = step.from.xz().distance(to.xz()).max(2.0 * turned(step.from_yaw, yaw + ahead).abs());
                lift = (PI * step.share.clamp(0.0, 1.0).powf(0.85)).sin() * LIFTS * (0.35 + 0.65 * (far / 2.0).min(1.0));
                if step.share >= 1.0 {
                    let hard = 0.12 + 0.12 * (far / 2.0).min(1.0);
                    (foot.step, foot.uneasy) = (None, 0.0);
                    self.falls.push((foot.at.with_y(now.at.y), hard));
                    self.sink.speed += 5.0 * hard;
                }
            } else {
                let (gone, round) = (foot.at.xz().distance(at.xz()), turned(foot.yaw, yaw).abs());
                foot.uneasy = if gone > UNEASY.0 || round > UNEASY.1 { foot.uneasy + now.dt } else { 0.0 };
                let goes = gone > OFF.0 || round > OFF.1 || foot.uneasy > PATIENCE;
                let first = needs[i] > needs[1 - i] || needs[i] == needs[1 - i] && i == 0 || self.feet[1 - i].uneasy == 0.0;
                if goes && first && !busy[1 - i] && self.feet[1 - i].step.is_none() {
                    let foot = &mut self.feet[i];
                    foot.step = Some(Step { from: foot.at, from_yaw: foot.yaw, share: 0.0 });
                }
            }
            let foot = &mut self.feet[i];
            // Turned further than it can stand it is dragged round.
            let far = (foot.at - at).with_y(0.0);
            foot.at = at + far.clamp_length_max(DRAGS);
            foot.yaw = yaw + turned(yaw, foot.yaw).clamp(-TWISTS, TWISTS);
            foot.at.y = now.at.y;
            placed[i] = Placed { at: foot.at, yaw: foot.yaw, lift };
        }
        // The hips are halfway between the feet and the chest.
        let twist = |i: usize| turned(wanted[i].1, self.feet[i].yaw);
        let after = if stands { (0.5 * (twist(0) + twist(1))).clamp(-1.0, 1.0) * 0.6 } else { -soft(self.turning * 0.06, 0.4) };
        self.after += (after - self.after) * eased(16.0, now.dt);
        placed
    }

    /// The feet that have come down since this was last asked.
    pub fn footfalls(&mut self) -> Vec<Footfall> {
        std::mem::take(&mut self.falls)
    }
}

/// How the parts of a leg are moved so that its ankle gets from where the stance has it to `ankle`: thigh and shin, each from
/// where it was in the world. The knee stays in the plane that it was in.
pub(crate) fn reach(stance: &Stance, ankle: Vec3) -> [Affine3A; 2] {
    let Stance { hip, knee, ankle: from, .. } = *stance;
    let (long, short) = (hip.distance(knee), knee.distance(from));
    let line = (ankle - hip).normalize_or(Vec3::NEG_Y);
    let far = hip.distance(ankle).clamp((long - short).abs() + 0.4, (long + short) * 0.998);
    let out = (knee - hip).reject_from_normalized((from - hip).normalize_or(Vec3::NEG_Y));
    let out = out.reject_from_normalized(line).normalize_or(Vec3::NEG_Z);
    let along = (long * long - short * short + far * far) / (2.0 * far);
    let bent = hip + line * along + out * (long * long - along * along).max(0.0).sqrt();
    let end = hip + line * far;
    let about = |turn: Quat, from: Vec3, to: Vec3| {
        Affine3A::from_translation(to) * Affine3A::from_quat(turn) * Affine3A::from_translation(-from)
    };
    let thigh = Quat::from_rotation_arc((knee - hip).normalize(), (bent - hip).normalize());
    let shin = Quat::from_rotation_arc(thigh * (from - knee).normalize(), (end - bent).normalize()) * thigh;
    [about(thigh, hip, hip), about(shin, knee, bent)]
}

/// How far a hip has to come down for its foot to be where it should, in meters.
pub(crate) fn short_of(stance: &Stance, ankle: Vec3) -> f32 {
    let long = (stance.hip.distance(stance.knee) + stance.knee.distance(stance.ankle)) * 0.985;
    let down = (long * long - stance.hip.xz().distance_squared(ankle.xz())).max(0.0).sqrt();
    (stance.hip.y - ankle.y - down).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn moment(at: Vec3, yaw: f32, over: Vec3) -> Moment {
        let (cut, urge) = (0.0, Vec3::ZERO);
        Moment { at, yaw, over, going: over, planted: 1.0, walk: 0.0, skate: 0.0, cut, urge, hips: 1.0, heft: 1.0, dt: DT }
    }

    /// Legs a meter and a half to either side.
    fn stances(now: &Moment, two: &Two) -> [Stance; 2] {
        [1.0, -1.0].map(|side| {
            let yaw = now.yaw + two.after;
            let put = |at: Vec3| now.at + Quat::from_rotation_y(yaw) * at + Quat::from_rotation_y(now.yaw) * two.off();
            Stance {
                hip: put(Vec3::new(1.5 * side, 8.0, 0.0)),
                knee: put(Vec3::new(1.5 * side, 4.5, -1.2)),
                ankle: put(Vec3::new(1.5 * side, 1.0, 0.0)),
                yaw,
            }
        })
    }

    fn run(two: &mut Two, now: &Moment) -> [Placed; 2] {
        two.feel(now);
        two.place(now, stances(now, two))
    }

    #[test]
    fn turning_on_the_spot_it_takes_steps_and_no_foot_slides() {
        let mut two = Two::default();
        for _ in 0..60 {
            run(&mut two, &moment(Vec3::ZERO, 0.0, Vec3::ZERO));
        }
        let mut was = run(&mut two, &moment(Vec3::ZERO, 0.0, Vec3::ZERO));
        two.footfalls();
        for tick in 0..180 {
            // Half a turn in a second and a half.
            let now = run(&mut two, &moment(Vec3::ZERO, (tick as f32 / 90.0).min(1.0) * PI, Vec3::ZERO));
            for (was, now) in was.iter().zip(now) {
                assert!(now.lift > 0.0 || was.lift > 0.0 || now.at.distance(was.at) < 0.001, "slid at tick {tick}");
            }
            assert!(now.iter().any(|foot| foot.lift == 0.0), "it hangs in the air at tick {tick}");
            was = now;
        }
        assert!(two.footfalls().len() >= 4);
        assert!(was.iter().all(|foot| turned(foot.yaw, PI).abs() < 0.15), "{was:?}");
    }

    #[test]
    fn a_small_turn_moves_no_foot_at_first() {
        let mut two = Two::default();
        let stood = (0..60).map(|_| run(&mut two, &moment(Vec3::ZERO, 0.0, Vec3::ZERO))).last().unwrap();
        for _ in 0..15 {
            let now = run(&mut two, &moment(Vec3::ZERO, 0.2, Vec3::ZERO));
            assert!(now[0].at.distance(stood[0].at) < 0.001 && now[1].at.distance(stood[1].at) < 0.001);
        }
    }

    #[test]
    fn what_it_stands_on_takes_its_feet_along() {
        let mut two = Two::default();
        for tick in 0..120 {
            let at = Vec3::X * tick as f32 * 0.5;
            let now = run(&mut two, &moment(at, 0.0, Vec3::ZERO));
            assert!(tick < 40 || now.iter().all(|foot| foot.lift == 0.0 && foot.at.distance(at) < 2.0), "{now:?}");
        }
    }

    #[test]
    fn a_leg_reaches_its_foot_and_keeps_its_length() {
        let stance = stances(&moment(Vec3::ZERO, 0.0, Vec3::ZERO), &Two::default())[0];
        for to in [Vec3::new(1.5, 1.0, 0.0), Vec3::new(2.6, 1.0, -2.0), Vec3::new(0.8, 2.0, 1.5)] {
            let [thigh, shin] = reach(&stance, to);
            assert!(shin.transform_point3(stance.ankle).distance(to) < 0.01, "{to}");
            assert!(thigh.transform_point3(stance.knee).distance(shin.transform_point3(stance.knee)) < 0.001);
            assert!(thigh.transform_point3(stance.hip).distance(stance.hip) < 0.001);
        }
        assert!(short_of(&stance, Vec3::new(4.0, 1.0, 0.0)) > 0.1 && short_of(&stance, Vec3::new(1.5, 1.0, 0.0)) == 0.0);
    }

    #[test]
    fn a_push_leaves_the_body_behind_and_it_comes_back() {
        let mut two = Two::default();
        let mut least = 0.0_f32;
        let mut speed = 0.0;
        for tick in 0..240 {
            speed = if tick < 30 { speed + 3.0 } else { speed };
            run(&mut two, &moment(Vec3::ZERO, 0.0, Vec3::X * speed));
            least = least.min(two.off().x);
        }
        assert!((-1.2..-0.3).contains(&least) && two.off().x.abs() < 0.02, "{least} and then {}", two.off().x);
    }
}
