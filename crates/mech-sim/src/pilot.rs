//! Flies a mission the way a person might: over the water on the afterburner, out of the way of the lines it
//! sees, and then from one goal to the next. For tests and for scripted runs.

use crate::bot::Bot;
use crate::fixtures::FixtureKind;
use crate::math::{Fp, Vec3Fp, angle_of, fp_int, mul, turn_per_tick, turn_toward, yaw_of};
use crate::mech::{Buttons, Input, look};
use crate::mission::Objective;
use crate::world::World;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pilot {
    bot: Bot,
    yaw: u16,
    pitch: i16,
    /// The course it is on, off the straight way: left and up, in degrees.
    course: (i32, i32),
    /// Ticks until it looks again, which is how slow a person is.
    looks_in: u16,
    /// The side it holds a dash to, right or left, until it looks again. 0 is none.
    slides: i8,
    /// It is on its way up to something. It fills up first, or it would never get there.
    climbs: bool,
    /// Never gets out of the way, to see what comes of that.
    pub stubborn: bool,
}

/// How often it changes its mind.
const REACTION: u16 = 9;
/// Where it goes in: the middle of the gate, a little over the water.
const GATE: Vec3Fp = Vec3Fp::ints(0, 34, -5_040);
/// This close to a line it is hit.
const ON_IT: Fp = fp_int(13);

impl Pilot {
    pub fn new(seed: u32) -> Self {
        Self { bot: Bot::new(seed, 0), yaw: 0, pitch: 0, course: (0, 0), looks_in: 0, slides: 0, climbs: false, stubborn: false }
    }

    pub fn think(&mut self, world: &World) -> Input {
        let Some(mission) = &world.mission else { return Input::default() };
        let mech = &world.mechs[0];
        match mission.kind.goals()[mission.goal].objective {
            Objective::Reach(_) => self.cross(world),
            Objective::Destroy(kind) => {
                let first = world.first_fixture();
                let near = mission.fixtures.iter().enumerate().filter(|(_, fixture)| fixture.kind == kind && fixture.standing());
                let near = near.min_by_key(|(_, fixture)| (fixture.position - mech.position).length());
                match near {
                    Some((index, fixture)) => {
                        let mut input = self.bot.fight(world, 0, first + index);
                        // Up to where it stands, and a little over it to see it. From the ground a jump takes a new
                        // press.
                        let whole = world.tuning_of(0).energy_max;
                        let below = mech.position.y < fixture.position.y.min(fp_int(120)) + fp_int(14);
                        self.climbs = below && if self.climbs { mech.energy > whole / 8 } else { mech.energy > whole * 4 / 5 };
                        let buttons = input.buttons.without(Buttons::JUMP);
                        input.buttons = if self.climbs && !(mech.grounded && world.tick.is_multiple_of(4)) {
                            buttons.without(Buttons::AFTERBURNER).with(Buttons::JUMP)
                        } else {
                            buttons
                        };
                        // The lamp is so high that it is out of sight from close by.
                        let flat = (fixture.position - mech.position).flat().length();
                        if kind == FixtureKind::Lamp && mech.burn_ticks == 0 && flat < 640 {
                            input.move_forward = if flat < 460 { -127 } else { 0 };
                        }
                        input
                    }
                    None => self.bot.think(world, 0),
                }
            }
        }
    }

    fn cross(&mut self, world: &World) -> Input {
        let mech = &world.mechs[0];
        let way = GATE - mech.position;
        let straight = (yaw_of(way.flat()), i32::from(angle_of(way.flat().length(), way.y) as i16));
        self.looks_in = self.looks_in.saturating_sub(1);
        let mut buttons = Buttons::default();
        let burns = mech.burn_ticks > 0;
        if !burns && mech.charge < Fp::ONE {
            buttons = buttons.with(Buttons::AFTERBURNER);
        }
        // Beside the gate and against the wall: out again, to come in straight.
        let missed = mech.position.z < GATE.z + fp_int(260) && mech.position.x.abs() > 45 && !burns;
        if missed {
            let way = Vec3Fp { z: GATE.z + fp_int(300), ..GATE } - mech.position;
            self.yaw = turn_toward(self.yaw, yaw_of(way.flat()), turn_per_tick(fp_int(110)));
            return Input { move_forward: 127, yaw: self.yaw, ..Input::default() };
        }
        // The last stretch is for lining up.
        let close = mech.position.z < GATE.z + fp_int(420);
        if close {
            self.course = (0, 0);
        }
        let mut side = self.slides;
        if side != 0 {
            buttons = buttons.with(Buttons::QUICK_BOOST);
        }
        if burns && !close && !self.stubborn && self.looks_in == 0 {
            self.looks_in = REACTION;
            let courses = [0, 6, -6, 13, -13, 22, -22].into_iter().flat_map(|left| [0, 5, -4, 11].map(|up| (left, up)));
            let (cost, course) =
                courses.map(|course| (self.cost(world, straight, course), course)).min().expect("there are some");
            self.course = course;
            (side, buttons) = (0, buttons.without(Buttons::QUICK_BOOST));
            // Steering is not enough: step out of it.
            if cost > fp_int(60) && mech.energy > 25 && (mech.quick_cooldown == 0 || self.slides != 0) {
                side = if course.0 > 0 { -127 } else { 127 };
                buttons = buttons.with(Buttons::QUICK_BOOST);
            }
            self.slides = if world.tuning.dash_holds > 0 { side } else { 0 };
        }
        let degree = |count: i32| count * 65_536 / 360;
        let most = turn_per_tick(fp_int(110));
        self.yaw = turn_toward(self.yaw, straight.0.wrapping_add(degree(self.course.0) as u16), most);
        let pitch = straight.1 + degree(self.course.1);
        self.pitch = (i32::from(self.pitch) + (pitch - i32::from(self.pitch)).clamp(-most, most)) as i16;
        Input { move_right: side, move_forward: if side == 0 { 127 } else { 0 }, yaw: self.yaw, pitch: self.pitch, buttons }
    }

    /// How bad it would be to go this way for the next second.
    fn cost(&self, world: &World, straight: (u16, i32), course: (i32, i32)) -> Fp {
        let mech = &world.mechs[0];
        let degree = |count: i32| count * 65_536 / 360;
        let ahead = look(straight.0.wrapping_add(degree(course.0) as u16), (straight.1 + degree(course.1)) as i16);
        let speed = world.tuning.burn_speed;
        // Changing course costs something, and so does flying high.
        let mut cost = Fp::from_num((course.0 - self.course.0).abs() + course.0.abs() + course.1.abs()) / 8;
        let line = ahead.scaled(speed * 3 / 2);
        if let Some((share, prop)) = world.arena.first_touch(&world.props, mech.middle(), line)
            && prop.is_none()
        {
            cost += fp_int(300) - share * 100;
        }
        if mech.position.y + line.y > 260 {
            cost += fp_int(30);
        }
        let Some(mission) = &world.mission else { return cost };
        let first = world.first_fixture();
        for ray in &mission.rays {
            let kind = mission.fixtures[ray.gun - first].kind;
            for step in 1..=8 {
                let when = Fp::from_num(step) * Fp::lit("0.14");
                let Some((from, to, share)) = kind.burns_at(ray, when, &world.tuning) else { continue };
                // It takes a while to turn, so at first it still goes the way it went.
                let turned = (when * 2).min(Fp::ONE);
                let going = mech.velocity.scaled(when - mul(when, turned) / 2) + ahead.scaled(mul(speed, mul(when, turned) / 2));
                let at = mech.middle() + going;
                let line = (to + (ray.ends - ray.to).scaled(share) - from).normalized();
                let off = at - from;
                let miss = (off - line.scaled(off.dot(line))).length() - ray.radius;
                if miss < ON_IT {
                    cost += fp_int(25) + (ON_IT - miss.max(Fp::ZERO)) * 3;
                }
            }
        }
        cost
    }
}
