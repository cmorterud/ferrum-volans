//! Flies a mission the way a person might: over the water on the afterburner, out of the way of the lines it
//! sees, and then from one goal to the next. For tests and for scripted runs.

use crate::bot::Bot;
use crate::fixtures::FixtureKind;
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, angle_of, fp_int, mul, turn_per_tick, turn_toward, yaw_of};
use crate::mech::{Buttons, Input, forward, look};
use crate::mission::{MissionKind, Objective};
use crate::places::spaceport::DECKS;
use crate::places::{bulkhead, gravamen};
use crate::props::PropKind;
use crate::storm::steer;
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
        // It looks at what it has done.
        if mission.kind != MissionKind::Landfall && mission.outcome.is_some() {
            return Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() };
        }
        if world.blades_only() {
            return self.bot.think(world, 0);
        }
        if world.has_great_shot() {
            return self.end_it(world);
        }
        match mission.kind.goals()[mission.goal].objective {
            Objective::Reach(_) if mission.kind == MissionKind::Perigee => self.fly_through(world),
            Objective::Reach(_) => self.cross(world),
            Objective::Beat(_) => self.bot.think(world, 0),
            // Straight up the avenue, low, and out of the way of what comes down it.
            Objective::Upwind(z) => self.burn_to(world, Vec3Fp::ints(0, 24, z + 90), true),
            Objective::Take(_) => self.overtake(world),
            Objective::Hold | Objective::Board | Objective::Climb(_) => self.go_up(world),
            Objective::Destroy(kind) => {
                let first = world.first_fixture();
                let near = mission.fixtures.iter().enumerate().filter(|(_, fixture)| fixture.kind == kind && fixture.standing());
                let near = near.min_by_key(|(_, fixture)| (fixture.position - mech.position).length());
                match near {
                    Some((index, fixture)) => {
                        // Over open space to the ship first.
                        let far = world.rocket().is_some() && (fixture.position - mech.position).length() > 620;
                        if far && world.arena.space.is_some() {
                            let front = fixture.muzzle() + Vec3Fp { z: fp_int(260), ..Vec3Fp::ZERO };
                            return self.burn_to(world, front, true);
                        }
                        let mut input = self.bot.fight(world, 0, first + index);
                        if world.arena.space.is_some() {
                            return input;
                        }
                        if world.gale().is_some() {
                            return self.hold_on(world, input, first + index);
                        }
                        if world.rocket().is_some() {
                            return self.stay_aboard(world, input);
                        }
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

    /// Fights in the wind: keeps clear of the hole, and gets out of the way of what comes flying.
    fn hold_on(&mut self, world: &World, mut input: Input, target: usize) -> Input {
        /// Nearer to the wall than this it goes the other way.
        const NEAR: Fp = fp_int(bulkhead::WALL + 170);
        let mech = &world.mechs[0];
        let ahead = crate::mech::forward(input.yaw);
        let right = Vec2Fp::new(-ahead.z, ahead.x);
        let mut go = |way: Vec2Fp| {
            let part = |along: Vec2Fp| (way.dot(along) * 127).to_num::<i32>().clamp(-127, 127) as i8;
            (input.move_forward, input.move_right) = (part(ahead), part(right));
        };
        let far = (world.unit(target).position - mech.position).flat().length();
        if mech.position.z < NEAR {
            let to_the_middle = if mech.position.x.abs() > 200 { -mech.position.x.signum() } else { Fp::ZERO };
            go(Vec2Fp::new(to_the_middle / 2, Fp::ONE).normalized());
            // The air has less of a hold on whoever walks.
            input.buttons = input.buttons.without(Buttons::HOVER);
            if mech.position.z < NEAR - fp_int(90) {
                input.buttons = input.buttons.without(Buttons::AFTERBURNER).with(Buttons::QUICK_BOOST);
            }
            if mech.position.z < fp_int(bulkhead::WALL) || mech.position.y < 0 {
                input.buttons = input.buttons.with(Buttons::JUMP);
            }
        } else if !self.stubborn && world.wreck_ahead(mech.middle(), mech.velocity + world.wind(0), fp_int(12)) {
            self.looks_in = self.looks_in.saturating_sub(1);
            if self.looks_in == 0 {
                self.looks_in = 40;
                self.slides = if self.slides > 0 { -1 } else { 1 };
                input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
            }
            go(Vec2Fp::new(Fp::from_num(self.slides), Fp::ZERO));
        } else if far > 340 {
            input.move_forward = 127;
        }
        input
    }

    /// Fights what is after the rocket, and gets up on it when it is time to.
    fn go_up(&mut self, world: &World) -> Input {
        let (mech, launch) = (&world.mechs[0], world.rocket().expect("only a launch has these goals"));
        let goal = world.mission.as_ref().and_then(|mission| mission.goal()).expect("there is one to do");
        match goal.objective {
            Objective::Board => self.get_up(world, DECKS[0]),
            Objective::Climb(height) => self.get_up(world, height),
            _ if launch.lifted.is_some() => {
                let input = self.bot.think(world, 0);
                self.stay_aboard(world, input)
            }
            // Siege guns before anybody else, once they are near.
            _ => {
                let near = |fixture: &&(usize, &crate::Fixture)| {
                    let (_, gun) = fixture;
                    gun.kind == FixtureKind::Breaker && gun.standing() && !gun.shut && gun.position.z > -1_250
                };
                let guns: Vec<_> = world.fixtures().iter().enumerate().collect();
                let gun = guns.iter().filter(near).min_by_key(|(_, gun)| (gun.position - mech.position).length());
                match gun {
                    Some((index, _)) => self.bot.fight(world, 0, world.first_fixture() + index),
                    None => self.bot.think(world, 0),
                }
            }
        }
    }

    /// Up beside the rocket, and in over the deck at this height.
    fn get_up(&mut self, world: &World, deck: i32) -> Input {
        let mech = &world.mechs[0];
        let (at, whole) = (mech.position, world.tuning_of(0).energy_max);
        let out = if at.flat().length() < 1 { forward(0) } else { at.flat().normalized() };
        let over = at.y > deck + 5;
        // Out from under it first, and halfway between its edge and the hull in the end.
        let post = out.scaled(if over { fp_int(118) } else { fp_int(178) });
        let way = post - at.flat();
        let input = Input { yaw: yaw_of(-out), ..Input::default() };
        let mut input = if way.length() > 6 { steer(input, way) } else { input };
        if at.y >= deck && mech.grounded {
            return input;
        }
        let near = at.flat().length() < 420;
        self.climbs = near && !over && if self.climbs { mech.energy > 4 } else { mech.energy > whole * 9 / 10 };
        if self.climbs && !(mech.grounded && world.tick.is_multiple_of(4)) {
            input.buttons = input.buttons.with(Buttons::JUMP);
        } else if near && mech.grounded && world.rocket().is_some_and(|launch| launch.lifted.is_some()) {
            // It defends itself until its engines are full again.
            let fights = self.bot.think(world, 0);
            let mut input = self.stay_aboard(world, fights);
            input.buttons = input.buttons.without(Buttons::QUICK_BOOST).without(Buttons::JUMP);
            return input;
        }
        input
    }

    /// Back toward the hull before it goes over the edge of the deck.
    fn stay_aboard(&self, world: &World, mut input: Input) -> Input {
        let mech = &world.mechs[0];
        let deck = if world.rocket().is_some_and(|launch| launch.staged.is_some()) { (DECKS[1], 100) } else { (DECKS[0], 128) };
        let soon = mech.position.flat() + mech.velocity.flat().scaled(Fp::lit("0.6"));
        input.buttons = input.buttons.without(Buttons::AFTERBURNER);
        if soon.x.abs().max(soon.z.abs()) > deck.1 {
            input.buttons = input.buttons.without(Buttons::QUICK_BOOST);
            input = steer(input, -mech.position.flat());
        }
        if mech.position.y < deck.0 {
            input.buttons = input.buttons.with(Buttons::JUMP);
        }
        input
    }

    fn cross(&mut self, world: &World) -> Input {
        let mech = &world.mechs[0];
        let burns = mech.burn_ticks > 0;
        // Beside the gate and against the wall: out again, to come in straight.
        let missed = mech.position.z < GATE.z + fp_int(260) && mech.position.x.abs() > 45 && !burns;
        if missed {
            let way = Vec3Fp { z: GATE.z + fp_int(300), ..GATE } - mech.position;
            self.yaw = turn_toward(self.yaw, yaw_of(way.flat()), turn_per_tick(fp_int(110)));
            return Input { move_forward: 127, yaw: self.yaw, ..Input::default() };
        }
        // The last stretch is for lining up.
        self.burn_to(world, GATE, mech.position.z >= GATE.z + fp_int(420))
    }

    /// Through the ship from the stern to the bow.
    fn fly_through(&mut self, world: &World) -> Input {
        let at = world.mechs[0].position;
        let next = gravamen::WAY.into_iter().find(|next| next.z < at.z - fp_int(24));
        self.burn_to(world, next.unwrap_or(gravamen::WAY[5]), at.z > gravamen::WAY[0].z + fp_int(500))
    }

    /// Past the falling head on the side it is on, and then to what waits in front of it.
    fn overtake(&mut self, world: &World) -> Input {
        let at = world.mechs[0].position;
        let (wide, ahead) = gravamen::HEAD;
        let wide = fp_int(wide + 330);
        let past = at.z < fp_int(ahead + 500);
        let side = if at.x < 0 { -wide } else { wide };
        let goal = if past {
            gravamen::CANNON
        } else if at.x.abs() < wide - fp_int(120) && at.z > -1_500 {
            // Out to the side first.
            Vec3Fp { x: side, z: at.z - fp_int(500), ..gravamen::CANNON }
        } else {
            Vec3Fp { x: side, z: fp_int(ahead), ..gravamen::CANNON }
        };
        self.burn_to(world, goal, true)
    }

    /// Dashes astern with its eyes on the heart, holds against the pull of the cannon, and lets go once that is
    /// full and points where it should.
    fn end_it(&mut self, world: &World) -> Input {
        let (mech, mission) = (&world.mechs[0], world.mission.as_ref().expect("it has the shot"));
        let heart = mission.fixtures.iter().find(|fixture| fixture.kind == FixtureKind::Heart).expect("it has one").muzzle();
        let from = mech.muzzle(Slot::RightHand);
        let way = heart - from;
        let angles = |way: Vec3Fp| (yaw_of(way.flat()), i32::from(angle_of(way.flat().length(), way.y) as i16));
        let (to, points) = (angles(way), angles(mission.shot.way));
        // Slowly, as a hand does that sees it slip off: half of what is missing on top of where the heart is.
        let missing = (i32::from(to.0.wrapping_sub(points.0) as i16), to.1 - points.1);
        let near = missing.0.abs() < 4_000 && missing.1.abs() < 4_000;
        let (yaw, pitch) = if near { (to.0.wrapping_add((missing.0 / 2) as u16), to.1 + missing.1 / 2) } else { to };
        let most = turn_per_tick(fp_int(if near { 14 } else { 150 }));
        self.yaw = turn_toward(self.yaw, yaw, most);
        self.pitch = (i32::from(self.pitch) + (pitch - i32::from(self.pitch)).clamp(-most, most)) as i16;
        let mut input = Input { yaw: self.yaw, pitch: self.pitch, move_forward: -127, ..Input::default() };
        self.looks_in = self.looks_in.saturating_sub(1);
        // It takes a moment to see that it is on the heart.
        let sees = mission.shot.sure > 0 && self.looks_in == 0;
        if self.looks_in == 0 {
            self.looks_in = REACTION;
        }
        if !(mission.shot.charge == Fp::ONE && sees) {
            input.buttons = input.buttons.with(Slot::RightHand.button());
        }
        // From side to side as it goes, but always in front of it. It looks astern, so its right is toward -x.
        let off = mech.position - heart;
        let aside = off.x / (off.z.abs() / 100).max(Fp::ONE);
        input.move_right = match aside {
            x if x > 9 => 127,
            x if x < -9 => -127,
            _ if self.stubborn => 0,
            _ if (world.tick / 70).is_multiple_of(2) => 90,
            _ => -90,
        };
        if off.y.abs() > 140 {
            input.buttons = input.buttons.with(if off.y < 0 { Buttons::JUMP } else { Buttons::HOVER });
        }
        input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
        input
    }

    /// Burns toward a place on its afterburner, and gets out of the way of what it sees if it `dodges`.
    fn burn_to(&mut self, world: &World, goal: Vec3Fp, dodges: bool) -> Input {
        let mech = &world.mechs[0];
        let way = goal - mech.position;
        let straight = (yaw_of(way.flat()), i32::from(angle_of(way.flat().length(), way.y) as i16));
        self.looks_in = self.looks_in.saturating_sub(1);
        let mut buttons = Buttons::default();
        let burns = mech.burn_ticks > 0;
        if !burns && mech.charge < Fp::ONE {
            buttons = buttons.with(Buttons::AFTERBURNER);
        }
        if !dodges {
            (self.course, self.slides) = ((0, 0), 0);
        }
        let mut side = self.slides;
        if side != 0 {
            buttons = buttons.with(Buttons::QUICK_BOOST);
        }
        if burns && dodges && !self.stubborn && self.looks_in == 0 {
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
            && prop.is_none_or(|prop| world.arena.props()[prop].kind == PropKind::Section)
        {
            cost += fp_int(300) - share * 100;
        }
        let high = mech.position.y + line.y;
        if if world.arena.space.is_some() { !(fp_int(420)..fp_int(1_800)).contains(&high) } else { high > 260 } {
            cost += fp_int(30);
        }
        if crate::fall::in_the_way(world, mech.middle(), line, fp_int(9)) {
            cost += fp_int(200);
        }
        if world.wreck_ahead(mech.middle(), ahead.scaled(speed) + world.wind(0), fp_int(10)) {
            cost += fp_int(120);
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
