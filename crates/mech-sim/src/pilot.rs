//! Flies a mission the way a person might: over the water on the afterburner, out of the way of the lines it
//! sees, and then from one goal to the next. For tests and for scripted runs.

use crate::blade::Stance;
use crate::bot::{Bot, threatened};
use crate::combat::Weapon;
use crate::deep;
use crate::fall::Breath;
use crate::fixtures::FixtureKind;
use crate::gale::Stretch;
use crate::giant::{Giant, from_under};
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, angle_of, cos_sin, fp_int, mul, ticks, turn_per_tick, turn_toward, yaw_of};
use crate::mech::{Buttons, Input, Mech, forward, look, stick};
use crate::mission::{MissionKind, Objective};
use crate::places::halyard::LEGS;
use crate::places::spaceport::DECKS;
use crate::places::{bulkhead, gravamen, halyard, hearthside, keelrest};
use crate::props::PropKind;
use crate::rend::{Drag, next_leg};
use crate::stand::{CRAWLERS, FIRST_GUN, FIRST_STAY, Part, SWEPT};
use crate::storm::steer;
use crate::tell::tell_of;
use crate::whiteout::{self, Gaze};
use crate::world::World;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pilot {
    bot: Bot,
    pub(crate) yaw: u16,
    pub(crate) pitch: i16,
    /// The course it is on, off the straight way: left and up, in degrees.
    course: (i32, i32),
    /// Ticks until it looks again, which is how slow a person is.
    pub(crate) looks_in: u16,
    /// The side it holds a dash to, right or left, until it looks again. 0 is none.
    slides: i8,
    /// It is on its way up to something. It fills up first, or it would never get there.
    pub(crate) climbs: bool,
    /// Never gets out of the way, to see what comes of that.
    pub stubborn: bool,
    /// Where it is on its way to, if that is something it picked.
    pub(crate) to: Option<Vec3Fp>,
    /// What it starts from. Not everybody begins at the same side of something.
    seed: u32,
}

/// How often it changes its mind.
const REACTION: u16 = 9;
/// Where it goes in: the middle of the gate, a little over the water.
const GATE: Vec3Fp = Vec3Fp::ints(0, 34, -5_040);
/// This close to a line it is hit.
const ON_IT: Fp = fp_int(13);

/// The same, but nothing that runs on into a mine.
fn without_engines(input: Input) -> Input {
    Input { buttons: input.buttons.without(Buttons::AFTERBURNER), ..input }
}

impl Pilot {
    pub fn new(seed: u32) -> Self {
        Self {
            bot: Bot::new(seed, 0),
            yaw: 0,
            pitch: 0,
            course: (0, 0),
            looks_in: 0,
            slides: 0,
            climbs: false,
            stubborn: false,
            to: None,
            seed,
        }
    }

    pub fn think(&mut self, world: &World) -> Input {
        let Some(mission) = &world.mission else { return Input::default() };
        let mech = &world.mechs[0];
        // It looks at what it has done.
        if let Some((middle, ticks, _)) = world.giant_goes() {
            let rises = fp_int(ticks.saturating_sub(120).min(500) as i32);
            let way = middle + Vec3Fp::up(fp_int(90) + rises) - mech.position;
            self.yaw = turn_toward(self.yaw, yaw_of(way.flat()), turn_per_tick(fp_int(210)));
            self.pitch = angle_of(way.flat().length(), way.y) as i16;
            return Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() };
        }
        if mission.kind != MissionKind::Landfall && mission.outcome.is_some() {
            return Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() };
        }
        if let Some(input) =
            world.answers_the_fall(!self.seed.is_multiple_of(8) || world.plunge().is_some_and(|plunge| plunge.missed > 0))
        {
            return input;
        }
        if world.blades_only() {
            return self.bot.think(world, 0);
        }
        if world.has_great_shot() {
            return self.end_it(world);
        }
        let objective = mission.kind.goals()[mission.goal].objective;
        if world.gnomon().is_some() && !matches!(objective, Objective::Beat(_)) {
            return self.prowl(world, objective);
        }
        match objective {
            Objective::Bore | Objective::Seat | Objective::Fire => Input::default(),
            Objective::Reach(_) if mission.kind == MissionKind::Perigee => self.fly_through(world),
            Objective::Reach(z) if mission.kind == MissionKind::Whiteout => {
                // Round the two trams that lie across the street.
                let at = mech.position.z;
                let side = [(1_230, 32), (820, -34)].into_iter().find(|(past, _)| at > *past).map_or(0, |(_, side)| side);
                let to = if side == 0 { z - 120 } else { (at.to_num::<i32>() - 130).max(z - 120) };
                let input = self.burn_to(world, Vec3Fp::ints(side, 5, to), false);
                // While the engines are iced it dashes.
                let buttons = if world.is_iced() { Buttons::QUICK_BOOST } else { input.buttons };
                Input { buttons, ..input }
            }
            Objective::Reach(z) if mission.kind == MissionKind::Slackwater => self.down_the_road(world, z),
            Objective::Reach(_) => self.cross(world),
            Objective::Beat(_) if world.giant.is_some() => self.guns_down(world),
            // The light ones only look on, and so there is one to go for.
            Objective::Beat(_) if world.duels_on_the_cliff() || world.whiteout().is_some() || world.deep().is_some() => {
                self.bot.fight(world, 0, 1)
            }
            Objective::Beat(_) => self.bot.think(world, 0),
            Objective::Stand(part) => self.stand_fast(world, part),
            Objective::Storm(part) => self.brave_the_storm(world, part),
            Objective::Deep(part) => self.hunt_the_hunter(world, part),
            Objective::Hold if world.drop().is_some() => self.bot.think(world, 0),
            // Straight up the avenue, low, and out of the way of what comes down it.
            Objective::Upwind(z) => self.burn_to(world, Vec3Fp::ints(0, 24, z + 90), true),
            Objective::Take(_) => self.overtake(world),
            Objective::Sever(first, end) => self.cut_through(world, first, end),
            _ if world.giant.is_some() => self.bring_down(world),
            Objective::Enter | Objective::GetClear | Objective::Choose => Input::default(),
            Objective::Breach(stretch) => self.sit_it_out(world, stretch),
            Objective::Fall | Objective::Land => self.fall_through(world),
            Objective::Wreck(_) => self.wreck(world),
            Objective::Hold | Objective::Catch | Objective::Climb(_) => self.go_up(world),
            Objective::Destroy(FixtureKind::Drive) => self.break_the_engines(world),
            Objective::Destroy(kind) => {
                let first = world.first_fixture();
                let near = mission.fixtures.iter().enumerate().filter(|(_, fixture)| fixture.kind == kind && fixture.standing());
                let near = near.min_by_key(|(_, fixture)| (fixture.position - mech.position).length());
                match near {
                    // The rock beside it is as good a place to stand as its own ledge, which is a little higher.
                    Some((index, fixture)) if kind == FixtureKind::Hinge && mech.position.y < fixture.position.y - fp_int(16) => {
                        self.get_onto_the_cliff(world, first + index)
                    }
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
                        if kind == FixtureKind::Hinge {
                            return stay_beside(fixture.position, mech, world.tick, input);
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

    /// In the snowed-in city: those under the snow first, and then the three shots.
    fn brave_the_storm(&mut self, world: &World, part: whiteout::Part) -> Input {
        /// How far from the shield it means to stand.
        const OFF: Fp = fp_int(170);
        let mech = &world.mechs[0];
        if part == whiteout::Part::Square {
            // What hangs over two of them or more is worth more than any of them, while it has somebody under it.
            let first = world.first_fixture();
            let storm = world.whiteout().expect("only the snowed-in city has these goals");
            let light = || world.units().take(first).skip(world.mechs.len()).filter(|(_, unit)| unit.alive && unit.side == 1);
            let under = |shelf: &whiteout::Shelf| light().filter(|(_, unit)| shelf.is_over(unit.position, Fp::ZERO)).count();
            let hangs = storm.shelves.iter().enumerate().filter(|(_, shelf)| shelf.broke.is_none() && under(shelf) > 1);
            if let Some((shelf, _)) = hangs.min_by_key(|(_, shelf)| (shelf.at - mech.position).length())
                && !self.stubborn
            {
                return self.bot.fight(world, 0, first + shelf);
            }
            let near = light().filter(|(_, unit)| unit.position.z < 360);
            return match near.min_by_key(|(_, unit)| (unit.position - mech.position).length()) {
                Some((target, _)) => self.bot.fight(world, 0, target),
                None => self.bot.think(world, 0),
            };
        }
        let Some(mark) = world.bunker_target() else {
            // Back to where all of it can be seen.
            return self.burn_to(world, hearthside::BUNKER + Vec3Fp::ints(40, 5, 260), false);
        };
        // What a shot takes from the trigger to there: what it aims for the last time, and the way.
        let own = world.tuning_of(0);
        let far = (mark.at - mech.middle()).length();
        let slowest = |weapon: Weapon| match weapon {
            Weapon::Slug | Weapon::Shell => far / own.shell_speed,
            Weapon::Rotary => far / own.rotary_speed,
            Weapon::Twin => own.twin_flash,
            Weapon::Rifle => own.rifle_flash,
            Weapon::Swell => own.swell_fuse,
            _ => Fp::ZERO,
        };
        let later = slowest(mech.loadout.weapon(Slot::RightHand));
        let at = world.bunker_target_in(ticks(later)).unwrap_or(mark.at);
        // From in front of where it is. What is behind the shield comes round again.
        let out = (at - hearthside::BUNKER).flat().normalized();
        if part == whiteout::Part::Patch && out.z < Fp::lit("0.2") {
            return self.bot.think(world, 0);
        }
        let post = hearthside::BUNKER.flat() + Vec2Fp::new(out.x * 90, fp_int(hearthside::SHIELD) + OFF);
        let gap = post - mech.position.flat();
        let way = at - mech.middle();
        self.yaw = turn_toward(self.yaw, yaw_of(way.flat()), turn_per_tick(fp_int(240)));
        self.pitch = angle_of(way.flat().length(), way.y) as i16;
        let mut input = steer(Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() }, gap);
        // Whoever aims well enough has the mark in the middle, and can see coming when it opens. Otherwise a person is a little
        // late.
        self.looks_in = if mark.open { self.looks_in.saturating_add(1) } else { 0 };
        let aims = self.yaw.wrapping_sub(yaw_of(way.flat())) as i16;
        let good = aims.abs() < 500 && gap.length() < 260;
        for slot in Slot::MOUNTS {
            let weapon = mech.loadout.weapon(slot);
            // By how much sooner it has to be let go: what has to spin up, or gathers once more.
            let sooner = match weapon {
                Weapon::Rotary => 30,
                Weapon::Twin | Weapon::Rifle => 14,
                Weapon::Swell => 12,
                _ => 0,
            };
            let now = good && mark.opens_in <= sooner && (sooner > 0 || self.looks_in > 12);
            let pulls = match weapon {
                Weapon::Brace | Weapon::Guard | Weapon::Ward => false,
                // These go off when they are let go.
                Weapon::Swell => !(now && mech.swelling(&world.rig(0)) == Some(Fp::ONE)),
                Weapon::Coil => !now,
                _ => now,
            };
            if pulls && (world.tick.is_multiple_of(2) || weapon != Weapon::Slug) {
                input.buttons = input.buttons.with(slot.button());
            }
        }
        // Over the rings, and out of the light once it has been answered or is about to burn.
        let storm = world.whiteout().expect("only the snowed-in city has these goals");
        let far = (mech.position - hearthside::BUNKER).flat().length();
        let comes = storm.shivers.iter().any(|shiver| (fp_int(4)..fp_int(50)).contains(&(far - shiver.radius())));
        if comes && !world.tick.is_multiple_of(4) {
            input.buttons = input.buttons.with(Buttons::JUMP);
        }
        if storm.gaze == Gaze::Holds && self.looks_in > 34 && !self.stubborn {
            (input.move_right, input.move_forward) = (127, 0);
            input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
        }
        input
    }

    /// On the floor of the sea, along the lamps: a shot at a mine is worth more than one at whoever stands under it.
    fn down_the_road(&mut self, world: &World, z: i32) -> Input {
        let mech = &world.mechs[0];
        let first = world.first_fixture();
        let light = || world.units().take(first).skip(world.mechs.len()).filter(|(_, unit)| unit.alive && unit.side == 1);
        let mines =
            world.fixtures().iter().enumerate().filter(|(_, fixture)| fixture.kind == FixtureKind::Mine && fixture.standing());
        let under = |at: Vec3Fp| light().any(|(_, unit)| (unit.position - at).length() < 44);
        let far = |at: Vec3Fp| (at - mech.position).length();
        let worth = mines.filter(|(_, mine)| far(mine.position) > 75 && far(mine.position) < 260 && under(mine.position));
        let seen = |at: Vec3Fp| world.in_sight(mech.middle(), at + Vec3Fp::up(fp_int(4)));
        if let Some((mine, _)) = worth.filter(|(_, mine)| seen(mine.position)).min_by_key(|(_, mine)| far(mine.position))
            && !self.stubborn
        {
            return without_engines(self.bot.fight(world, 0, first + mine));
        }
        let near = light().filter(|(_, unit)| far(unit.position) < 190 && seen(unit.position));
        if let Some((target, _)) = near.min_by_key(|(_, unit)| far(unit.position)) {
            return without_engines(self.bot.fight(world, 0, target));
        }
        // From one bend to the next, low under what hangs there.
        let to = (mech.position.z.to_num::<i32>() - 60).max(z - 60);
        let (left, right) = keelrest::sides(to);
        let blocked = |x: i32| {
            keelrest::WRECKS.iter().any(|wreck| {
                let at = Vec2Fp::new(fp_int(x), fp_int(to));
                wreck.under(at, fp_int(14))
            })
        };
        let middle = (left + right) / 2;
        let x = [0, 26, -26, 44, -44].into_iter().map(|off| middle + off).find(|x| !blocked(*x)).unwrap_or(middle);
        let input = self.burn_to(world, Vec3Fp::ints(x, 6, to), false);
        let strokes = if world.tick.is_multiple_of(40) { Buttons::QUICK_BOOST } else { Buttons::default() };
        // Up over whatever lies across the road.
        let stuck = mech.velocity.flat().length() < 9 || mech.position.y > 2 && self.climbs;
        self.climbs = stuck && mech.position.y < 30;
        Input { buttons: if self.climbs { Buttons::JUMP } else { strokes }, ..input }
    }

    /// Down to the floor of the sea, and then a mine under the submarine, three times.
    fn hunt_the_hunter(&mut self, world: &World, part: deep::Part) -> Input {
        let mech = &world.mechs[0];
        let Some(deep) = world.deep().filter(|_| part != deep::Part::Sink) else {
            return Input { yaw: self.yaw, pitch: -0x0600, move_forward: 127, ..Input::default() };
        };
        let (hunter, me) = (&deep.hunter, mech.position);
        // Torpedoes are stepped out of the way of, late.
        let comes = deep.torpedoes.iter().find(|torpedo| {
            let to = mech.middle() - torpedo.at;
            to.length() < 95 && to.dot(torpedo.way) > 0
        });
        let dodges = comes.filter(|_| !self.stubborn).map(|torpedo| {
            let way = torpedo.way.flat();
            Vec2Fp::new(-way.z, way.x)
        });
        let cradles: Vec<(usize, Vec3Fp)> = world.loaded_cradles().collect();
        let top = |at: Vec3Fp| at + Vec3Fp::up(fp_int(11));
        let seen = |at: Vec3Fp| world.in_sight(mech.middle(), top(at));
        let far = |at: Vec3Fp| (at - me).length();
        // How long a shot takes from the trigger to there.
        let own = world.tuning_of(0);
        let weapon = mech.loadout.weapon(Slot::RightHand);
        let speed = match weapon {
            Weapon::Slug | Weapon::Shell => own.shell_speed,
            Weapon::Rotary => own.rotary_speed,
            _ => fp_int(900),
        };
        let later = |at: Vec3Fp| ticks(far(at) / speed) + 8;
        let ripe = cradles.iter().copied().filter(|(_, at)| seen(*at) && far(*at) < 420 && far(*at) > 24);
        let ripe = ripe.filter(|(_, at)| world.would_meet(*at, later(*at))).min_by_key(|(_, at)| far(*at));
        // While there is nothing to do about it, there are its divers.
        let light =
            world.units().take(world.first_fixture()).skip(world.mechs.len()).filter(|(_, unit)| unit.alive && unit.side == 1);
        // Those that lead away from the floor are left alone.
        let light = light.filter(|(_, unit)| far(unit.position) < 360 && unit.position.y < 110 && me.y < 110);
        let runs = matches!(hunter.course, deep::Course::Comes { .. } | deep::Course::Turns);
        if ripe.is_none()
            && !runs
            && comes.is_none()
            && let Some((target, _)) = light.min_by_key(|(_, unit)| far(unit.position))
        {
            return without_engines(self.bot.fight(world, 0, target));
        }
        // Otherwise the one that it comes to next.
        let bow = hunter.frame.own(me);
        let ahead = cradles.iter().copied().filter(|(_, at)| seen(*at)).min_by_key(|(_, at)| {
            let own = hunter.frame.own(*at);
            let gone = -own.z + own.x.abs();
            (if gone > -40 { gone.abs() } else { fp_int(3_000) }) + far(*at) / 3
        });
        let look = ripe.or(ahead).map_or(hunter.at, |(_, at)| top(at));
        let way = look - mech.middle();
        self.yaw = turn_toward(self.yaw, yaw_of(way.flat()), turn_per_tick(fp_int(210)));
        self.pitch = angle_of(way.flat().length(), way.y) as i16;
        let post = match (part, hunter.course) {
            (deep::Part::Runs, deep::Course::Comes { from, at, .. }) => {
                // Off its line, to the side that is nearer.
                let along = (at - from).normalized();
                let aside = Vec2Fp::new(-along.z, along.x);
                let off = (me.flat() - at).dot(aside);
                let side = if off < 0 { -Fp::ONE } else { Fp::ONE };
                let gone = (me.flat() - at).dot(along);
                (bow.z < 560 && bow.z > -560).then(|| at + along.scaled(gone) + aside.scaled(side * 95))
            }
            (deep::Part::Runs, _) => {
                // So that a cradle is between the two.
                let near = cradles.iter().min_by_key(|(_, at)| far(*at) + (*at - keelrest::BASIN).length() / 2);
                near.map(|(_, at)| {
                    let out = (*at - hunter.at).flat().normalized();
                    at.flat() + out.scaled(fp_int(44))
                })
            }
            _ => {
                let due = deep.listens < 150 && hunter.lit || deep.pings.iter().any(|ping| !ping.goes_by());
                let hides = if due && !self.stubborn { world.behind_a_rock(me) } else { None };
                hides.map(Vec3Fp::flat).or_else(|| {
                    // Near the middle there is always one in reach.
                    Some(keelrest::BASIN.flat() + Vec2Fp::new(fp_int(36), fp_int(120)))
                })
            }
        };
        let mut input = Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() };
        if let Some(post) = post {
            let gap = post - me.flat();
            if gap.length() > 9 {
                input = steer(input, gap);
            }
            if gap.length() > 46 && world.tick.is_multiple_of(36) {
                input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
            }
        }
        if let Some(way) = dodges {
            input = steer(input, way);
            if world.tick.is_multiple_of(4) {
                input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
            }
        }
        // A person is a little late.
        self.looks_in = if ripe.is_some() { self.looks_in.saturating_add(1) } else { 0 };
        let aims = self.yaw.wrapping_sub(yaw_of(way.flat())) as i16;
        let now = ripe.is_some() && aims.abs() < 400 && self.looks_in > 6;
        for slot in Slot::MOUNTS {
            let weapon = mech.loadout.weapon(slot);
            let pulls = match weapon {
                Weapon::Brace | Weapon::Guard | Weapon::Ward => false,
                // These go off when they are let go.
                Weapon::Swell => !(now && mech.swelling(&world.rig(0)) == Some(Fp::ONE)),
                Weapon::Coil => !now,
                _ => now,
            };
            if pulls && (world.tick.is_multiple_of(2) || weapon != Weapon::Slug) {
                input.buttons = input.buttons.with(slot.button());
            }
        }
        input
    }

    /// Down in a shell, through the gaps in what comes up, and out of it late. Then it waits for the ground.
    fn fall_through(&mut self, world: &World) -> Input {
        let mech = &world.mechs[0];
        let mut input = Input { yaw: 0, pitch: -0x2000, ..Input::default() };
        if !world.in_the_shell() {
            return Input { pitch: -0x0400, ..input };
        }
        self.looks_in = self.looks_in.saturating_sub(1);
        if self.looks_in == 0 && !self.stubborn {
            self.looks_in = REACTION * 2;
            let way = world.way_through();
            // It keeps to that until it looks again.
            self.course = (way.x.to_num(), way.z.to_num());
        }
        let way = Vec2Fp::new(fp_int(self.course.0), fp_int(self.course.1));
        self.course = {
            let left = way - mech.velocity.flat().scaled(Fp::lit("0.0167"));
            (left.x.round().to_num(), left.z.round().to_num())
        };
        if way.length() > 5 {
            input = steer(input, way);
        }
        // Not everybody waits equally long.
        if world.can_break_out() && mech.position.y < 140 + (self.seed % 7) as i32 * 30 {
            input.buttons = input.buttons.with(Buttons::JUMP);
        }
        input
    }

    /// Whoever is parked nearest, before those who are up already unless they are close.
    fn wreck(&mut self, world: &World) -> Input {
        let mech = &world.mechs[0];
        let near = |unit: &(usize, crate::Unit)| {
            let troop = world.battle.as_ref().map(|battle| &battle.troops[unit.0 - world.mechs.len()]);
            let up = troop.is_some_and(|troop| troop.rises_in() == 0);
            // What is behind a wall or under a roof can wait.
            let hidden = world.first_touch(mech.middle(), unit.1.middle() - mech.middle()).is_some();
            let waits = if up { fp_int(60) } else { Fp::ZERO } + if hidden { fp_int(250) } else { Fp::ZERO };
            (unit.1.position - mech.position).flat().length() + waits
        };
        let foes = world.units().take(world.first_fixture()).skip(world.mechs.len());
        match foes.filter(|(_, unit)| unit.alive && unit.side == 1).min_by_key(near) {
            Some((target, _)) => self.bot.fight(world, 0, target),
            None => self.bot.think(world, 0),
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
            (input.move_forward, input.move_right) = (stick(way.dot(ahead)), stick(way.dot(right)));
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

    /// What there is to do at the breach that is no matter of shooting at something that stands.
    fn sit_it_out(&mut self, world: &World, stretch: Stretch) -> Input {
        let mech = &world.mechs[0];
        match stretch {
            // Down the street at a walk, until there is a wall ahead.
            Stretch::Quiet => {
                let ahead = if mech.position.z > fp_int(bulkhead::WALL + 220) { 60 } else { 0 };
                Input { move_forward: ahead, ..Input::default() }
            }
            Stretch::Face => {
                let input = if world.unit(1).alive { self.bot.fight(world, 0, 1) } else { self.bot.think(world, 0) };
                self.hold_on(world, input, 1)
            }
            Stretch::Ride => self.ride(world),
            Stretch::Back => self.burn_to(world, Vec3Fp::ints(0, 40, bulkhead::INSIDE + 260), true),
        }
    }

    /// Up onto the tower that sails to the hole, and off it again when it gets there.
    fn ride(&mut self, world: &World) -> Input {
        let (mech, tower) = (&world.mechs[0], world.tower().expect("only a breach has these goals"));
        let input = if world.unit(1).alive { self.bot.fight(world, 0, 1) } else { self.bot.think(world, 0) };
        if !tower.floats() {
            return self.hold_on(world, input, 1);
        }
        let (top, at) = (tower.top(), mech.position);
        let own = tower.frame.own(at);
        let aboard = own.y > 26 && own.x.abs() < 26 && own.z.abs() < 80;
        let mut input = input;
        input.buttons = input.buttons.without(Buttons::AFTERBURNER);
        if aboard {
            // Not over the edge of it.
            let soon = own.flat() + (mech.velocity.flat() + Vec2Fp::new(Fp::ZERO, tower.speed)).scaled(Fp::lit("0.5"));
            if soon.x.abs() > 18 || soon.z.abs() > 70 {
                input.buttons = input.buttons.without(Buttons::QUICK_BOOST);
                input = steer(input, -own.flat());
            }
            return input;
        }
        let to = top + Vec3Fp::ZERO.with_flat(Vec2Fp::new(Fp::ZERO, -tower.speed));
        // From beside it, and in over the edge once it is high enough.
        let beside = Vec3Fp::new(if at.x < 0 { fp_int(-46) } else { fp_int(46) }, fp_int(12), to.z);
        if (beside - at).flat().length() > 170 {
            return self.burn_to(world, beside, true);
        }
        let whole = world.tuning_of(0).energy_max;
        let over = at.y > top.y + fp_int(2);
        self.climbs =
            at.y < top.y + fp_int(8) && if self.climbs { mech.energy > whole / 12 } else { mech.energy > whole * 3 / 5 };
        input.buttons = input.buttons.without(Buttons::QUICK_BOOST).without(Buttons::JUMP);
        input = steer(input, if over { to } else { beside }.flat() - at.flat());
        if self.climbs && !(mech.grounded && world.tick.is_multiple_of(4)) {
            input.buttons = input.buttons.with(Buttons::JUMP);
        }
        input
    }

    /// Fights what is after the rocket, and gets up on it when it is time to.
    fn go_up(&mut self, world: &World) -> Input {
        let (mech, launch) = (&world.mechs[0], world.rocket().expect("only a launch has these goals"));
        let goal = world.mission.as_ref().and_then(|mission| mission.goal()).expect("there is one to do");
        match goal.objective {
            Objective::Catch => self.chase(world),
            Objective::Climb(height) => self.get_up(world, height),
            _ if launch.lifted.is_some() => {
                let input = self.bot.think(world, 0);
                self.stay_aboard(world, input)
            }
            // What comes for the rocket before anybody else, once it is near.
            _ => {
                let near = |fixture: &&(usize, &crate::Fixture)| {
                    let (_, gun) = fixture;
                    let comes = matches!(gun.kind, FixtureKind::Breaker | FixtureKind::Raider | FixtureKind::Spotter);
                    comes && gun.standing() && !gun.shut && gun.position.z > -1_250
                };
                let guns: Vec<_> = world.fixtures().iter().enumerate().collect();
                let gun = guns.iter().filter(near).min_by_key(|(_, gun)| (gun.position - mech.position).length());
                match gun {
                    Some((index, gun)) => {
                        // Over there on its afterburner, or it would be too late.
                        let out = (gun.position - mech.position).flat().length();
                        if gun.kind == FixtureKind::Spotter && out > 420 {
                            return self.burn_to(world, gun.position, true);
                        }
                        self.bot.fight(world, 0, world.first_fixture() + index)
                    }
                    None => self.bot.think(world, 0),
                }
            }
        }
    }

    /// Up between the lighthouse and the cliff behind it.
    fn get_onto_the_cliff(&mut self, world: &World, target: usize) -> Input {
        let mech = &world.mechs[0];
        let hinge = world.unit(target).position;
        let side = if mech.position.x < 0 { Fp::NEG_ONE } else { Fp::ONE };
        let foot = hinge.flat() + Vec2Fp::new(side * 90, fp_int(62));
        let way = foot - mech.position.flat();
        let whole = world.tuning_of(0).energy_max;
        self.climbs = if self.climbs { mech.energy > whole / 10 } else { mech.energy > whole * 4 / 5 };
        let near = way.length() < 60;
        let look = if near { hinge.flat() - mech.position.flat() } else { way };
        self.yaw = turn_toward(self.yaw, yaw_of(look), turn_per_tick(fp_int(240)));
        let mut input = Input { yaw: self.yaw, ..Input::default() };
        if way.length() > 12 {
            input = steer(input, way);
        }
        // Over the bastion that it stands on, as well, and back over the hinge's own from behind.
        let behind = mech.position.z < hinge.z;
        if self.climbs && (near || behind || mech.position.y < 160) && !(mech.grounded && world.tick.is_multiple_of(4)) {
            input.buttons = input.buttons.with(Buttons::JUMP);
        }
        input
    }

    /// After a rocket that has left, ahead of where it is.
    fn chase(&mut self, world: &World) -> Input {
        /// Ticks for which a person is shown how it leaves.
        const WATCHES: u32 = 260;
        let (mech, launch) = (&world.mechs[0], world.rocket().expect("only a launch has these goals"));
        if launch.lifted.is_some_and(|since| world.tick - since < WATCHES) {
            return Input { yaw: self.yaw, ..Input::default() };
        }
        let heading = world.way_to_the_rocket().unwrap_or(Vec3Fp::ZERO);
        self.burn_to(world, mech.position + heading.scaled(fp_int(240)), false)
    }

    /// Through their ranks, off the water when the ring comes, at the masts, at what stands over the guns, and in the end
    /// back to the lift.
    fn stand_fast(&mut self, world: &World, part: Part) -> Input {
        let mech = &world.mechs[0];
        let feet = mech.position;
        let stand = world.last_stand().expect("only a last stand has these goals");
        match part {
            // Along with everybody else at first.
            Part::Charge if world.tick < SWEPT => Input { yaw: self.yaw, ..Input::default() },
            Part::Charge => self.burn_to(world, Vec3Fp::ints(0, 6, -1_000), false),
            Part::Tide | Part::Line | Part::Friend => self.bot.think(world, 0),
            Part::Crawlers => {
                let first = world.first_fixture();
                let masts = world.fixtures().iter().enumerate().take(CRAWLERS).filter(|(_, mast)| mast.standing());
                match masts.min_by_key(|(_, mast)| (mast.position - feet).length()) {
                    Some((mast, _)) => {
                        let mut input = self.bot.fight(world, 0, first + mast);
                        let far = (world.unit(first + mast).position - feet).flat().length();
                        if far > 420 {
                            input.move_forward = 127;
                        }
                        input
                    }
                    None => self.bot.think(world, 0),
                }
            }
            Part::Guns => {
                let guns = world.fixtures()[FIRST_GUN..FIRST_GUN + 2].iter().enumerate();
                // Whatever is open to be shot at, and until then to where that will be.
                let first = world.first_fixture();
                let open = (FIRST_GUN..FIRST_GUN + 4).filter(|index| world.unit(first + index).alive);
                let near = |index: &usize| (world.unit(first + index).position - feet).length();
                if let Some(index) = open.min_by_key(near) {
                    // From where it has what is to come down in front of it, and the gun behind that.
                    let unit = world.unit(first + index);
                    let gun = world.unit(first + if index < FIRST_STAY { index } else { index - 2 }).position;
                    let way = (unit.position - gun).flat();
                    let way = if way.length() < 20 { Vec2Fp::new(Fp::ZERO, Fp::ONE) } else { way.normalized() };
                    let post = unit.position.flat() + way.scaled(fp_int(190));
                    let gap = post - feet.flat();
                    if gap.length() > 420 {
                        return self.burn_to(world, Vec3Fp::up(fp_int(150)).with_flat(post), false);
                    }
                    let look_at = unit.middle() - mech.middle();
                    self.yaw = turn_toward(self.yaw, yaw_of(look_at.flat()), turn_per_tick(fp_int(240)));
                    self.pitch = angle_of(look_at.flat().length(), look_at.y) as i16;
                    // Never still.
                    let (cos, sin) = cos_sin((world.tick * 90) as u16);
                    let round = Vec2Fp::new(cos, sin).scaled(fp_int(45));
                    let mut input = steer(Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() }, gap + round);
                    // Most guns want to be let go now and then, and what has to charge first a good deal later.
                    let held = |slot: Slot| match mech.loadout.weapon(slot) {
                        Weapon::Beam => true,
                        Weapon::Coil => {
                            let wound = u32::from(ticks(world.rig(0).weapons[slot.mount()].coil_wind)) + 6;
                            world.tick % (wound + 12) < wound
                        }
                        // It keeps its charge until there is something to let it go at.
                        Weapon::Swell => !mech.locked || mech.swelling(&world.rig(0)) != Some(Fp::ONE),
                        // The one would keep it from going anywhere, and nobody shoots from behind the other.
                        Weapon::Brace | Weapon::Guard => false,
                        _ => world.tick % 40 < 30,
                    };
                    let charges = |slot: Slot| mech.loadout.weapon(slot) == Weapon::Swell;
                    for slot in Slot::MOUNTS.into_iter().filter(|slot| (mech.locked || charges(*slot)) && held(*slot)) {
                        input.buttons = input.buttons.with(slot.button());
                    }
                    // Something is in between: it can see over that from higher up.
                    let whole = world.tuning_of(0).energy_max;
                    self.climbs = !mech.locked && if self.climbs { mech.energy > 4 } else { mech.energy > whole * 9 / 10 };
                    if self.climbs && !(mech.grounded && world.tick.is_multiple_of(4)) {
                        input.buttons = input.buttons.with(Buttons::JUMP);
                    }
                    let comes =
                        |surge: crate::Surge| surge.arrives(world.tick, feet, mech.velocity).is_some_and(|ticks| ticks < 22);
                    if world.arena.surge.is_some_and(comes) && !world.tick.is_multiple_of(4) {
                        input.buttons = input.buttons.with(Buttons::JUMP);
                    }
                    return input;
                }
                let Some((index, _)) = guns.min_by_key(|(_, gun)| (!gun.standing(), gun.velocity.length())) else {
                    return self.bot.think(world, 0);
                };
                let post = world.over_the_gun(index).map_or(feet, |(mark, _)| mark) + Vec3Fp::ints(0, 0, 170);
                if (post - feet).flat().length() > 300 {
                    return self.burn_to(world, Vec3Fp { y: fp_int(150), ..post }, false);
                }
                self.bot.think(world, 0)
            }
            Part::Lift => {
                let gap = stand.lift - feet;
                let behind = feet.z > 150 || gap.flat().length() < 60;
                if gap.flat().length() > 260 && feet.z < 60 {
                    // Past the foot on one side of it.
                    let side = if feet.x < 0 { -190 } else { 190 };
                    return self.burn_to(world, Vec3Fp::ints(side, 20, 190), false);
                }
                let out = Vec2Fp::new(stand.lift.x, stand.lift.z + fp_int(70));
                let over = feet.y > stand.lift.y + fp_int(4);
                let to = if over { stand.lift.flat() } else { out };
                let gap = to - feet.flat();
                self.yaw = turn_toward(self.yaw, yaw_of(-out), turn_per_tick(fp_int(240)));
                let input = Input { yaw: self.yaw, ..Input::default() };
                let mut input = if gap.length() > 4 { steer(input, gap) } else { input };
                let whole = world.tuning_of(0).energy_max;
                let near = behind && gap.length() < 60 && !over;
                self.climbs = near && if self.climbs { mech.energy > 4 } else { mech.energy > whole * 9 / 10 };
                if self.climbs && !(mech.grounded && world.tick.is_multiple_of(4)) {
                    input.buttons = input.buttons.with(Buttons::JUMP);
                }
                input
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

    /// A fortress that walks: under it for its joints, up onto it for its locks, down into it, round its furnace, and
    /// out at the bow.
    fn bring_down(&mut self, world: &World) -> Input {
        let (mech, giant) = (&world.mechs[0], world.giant.as_ref().expect("asked before"));
        let mission = world.mission.as_ref().expect("asked before");
        let feet = mech.position;
        let nearest = |kind: FixtureKind| {
            let all = mission.fixtures.iter().filter(|fixture| fixture.kind == kind && fixture.standing());
            all.min_by_key(|fixture| (fixture.position - feet).length())
        };
        let inside = giant.holds(feet);
        // Where to be, what to look at, and whether to shoot.
        let (to, look_at) = match mission.goal {
            0 => {
                let Some(joint) = nearest(FixtureKind::Ankle) else { return Input::default() };
                // Off to its side, away from under the hull, and always on the move round it.
                let out = if joint.position.x < 0 { Fp::NEG_ONE } else { Fp::ONE };
                let (cos, sin) = cos_sin((world.tick * 60) as u16);
                let off = Vec3Fp::new(out * 90 + cos * 40, Fp::ZERO, sin * 90);
                let to = joint.position + off;
                // Over one that lies in its way.
                let lies = |at: Fp| at > feet.z.min(to.z) - fp_int(60) && at < feet.z.max(to.z) + fp_int(60);
                let blocked = giant.spars.iter().any(|spar| spar.fell && spar.foot.x * out > 0 && lies(spar.foot.z));
                (Vec3Fp { y: if blocked { fp_int(44) } else { Fp::ZERO }, ..to }, joint.muzzle())
            }
            1 => {
                let Some(lock) = nearest(FixtureKind::Lock) else { return Input::default() };
                let own = giant.frame.own(lock.position);
                let off =
                    if own.y > 10 { Vec3Fp::new(own.x.signum() * 55, fp_int(16), Fp::ZERO) } else { Vec3Fp::ints(40, 14, 40) };
                let here = giant.frame.own(feet);
                let coil = mech.loadout.weapon(Slot::RightHand) == Weapon::Coil;
                let to = if let Some(out) = from_under(here) {
                    out
                } else if coil && here.y < 0 && !giant.carries(0) {
                    // Whoever kicks that hard needs something to stand on: the deck first.
                    Vec3Fp::new(here.x.signum() * 98, fp_int(10), fp_int(45))
                } else if coil
                    && giant.carries(0)
                    && here.y < own.y - fp_int(6)
                    && mech.energy < world.tuning_of(0).energy_max * 3 / 4
                {
                    here
                } else if coil {
                    // And then the step that the lock is on.
                    own + if own.y > 10 { Vec3Fp::ints(0, 1, 52) } else { Vec3Fp::ints(48, 1, 12) }
                } else if own.y > 10 && (here.x < 0) != (own.x < 0) && here.x.abs() < 100 {
                    // On the other side of the keep: over its top.
                    let to = if here.y < 138 { here } else { own + off };
                    Vec3Fp { y: fp_int(146), ..to }
                } else {
                    own + off
                };
                (giant.frame.place(to), lock.muzzle())
            }
            3 => {
                let (hatch, here) = (giant.openings()[0], giant.frame.own(feet));
                let off = (hatch - feet).flat().length();
                // Once it is in the shaft it goes on down, or it would climb out again every time it brushes a wall.
                let to = if off < 14 || off < 40 && here.y < 130 {
                    giant.frame.place(Vec3Fp::ints(0, -115, -90))
                } else if let Some(out) = from_under(here) {
                    giant.frame.place(out)
                } else {
                    hatch + Vec3Fp::up(fp_int(12))
                };
                (to, hatch)
            }
            4 => {
                let Some(furnace) = nearest(FixtureKind::Furnace) else { return Input::default() };
                // Round it, against the way it turns.
                let own = giant.frame.own(feet) - giant.frame.own(furnace.position);
                let way = Vec2Fp::new(own.z, -own.x).normalized();
                let way = if giant.spins > 0 { way } else { -way };
                let ring = own.flat().normalized().scaled(fp_int(72)) + way.scaled(fp_int(40));
                let to = giant.frame.own(furnace.position) + Vec3Fp::ZERO.with_flat(ring);
                (giant.frame.place(Vec3Fp { x: to.x.clamp(fp_int(-78), fp_int(78)), ..to }), furnace.muzzle())
            }
            _ => {
                let own = giant.frame.own(feet);
                if own.z > 95 || !inside {
                    let ahead = giant.frame.place(Vec3Fp::ints(0, -92, 3_000));
                    if mech.burn_ticks == 0 && own.x.abs() > 12 && inside {
                        (giant.frame.place(Vec3Fp::ints(0, -115, 112)), ahead)
                    } else {
                        let yaw = yaw_of((ahead - feet).flat());
                        self.yaw = turn_toward(self.yaw, yaw, turn_per_tick(fp_int(300)));
                        // Let go once it is full.
                        let holds = mech.burn_ticks == 0 && mech.charge < 1;
                        let buttons = if holds { Buttons::AFTERBURNER } else { Buttons::default() };
                        return Input { move_forward: 127, yaw: self.yaw, pitch: 0, buttons, ..Input::default() };
                    }
                } else {
                    let side = if own.x < 0 { -72 } else { 72 };
                    (giant.frame.place(Vec3Fp::ints(side, -115, 112)), giant.frame.place(Vec3Fp::ints(0, -92, 3_000)))
                }
            }
        };
        // Away from its great beam: behind the nearest tower if that is near, or else across the way that it comes.
        let hunted = giant.maw.is_out() && mission.goal == 0 && !self.stubborn;
        let to = if hunted { self.shelter(world, giant) } else { to };
        // Out from under a shoe before anything else.
        let shoe = giant.spars.iter().find(|spar| {
            spar.broke.is_none() && spar.swing > 0 && spar.swing < 110 && (spar.to - feet).flat().length() < 62 && feet.y < 100
        });
        let shoe = shoe.filter(|_| !self.stubborn);
        let to = if let Some(spar) = shoe {
            feet + Vec3Fp::ZERO.with_flat((feet - spar.to).flat().normalized().scaled(fp_int(60)))
        } else {
            to
        };
        let way = look_at - (feet + Vec3Fp::up(fp_int(9)));
        self.yaw = turn_toward(self.yaw, yaw_of(way.flat()), turn_per_tick(fp_int(240)));
        self.pitch = angle_of(way.flat().length(), way.y) as i16;
        let (gap, ahead) = (to - feet, forward(self.yaw));
        let push = if gap.flat().length() > 6 { gap.flat().normalized() } else { Vec2Fp::ZERO };
        let (move_right, move_forward) = (stick(push.dot(Vec2Fp::new(-ahead.z, ahead.x))), stick(push.dot(ahead)));
        let mut buttons = Buttons::default();
        // What it shoots at is what it sees.
        if mission.goal != 3 && mission.goal != 5 && world.in_sight(mech.middle(), look_at) && way.length() < 420 {
            buttons = buttons.with(Buttons::RIGHT_HAND).with(Buttons::LEFT_HAND).with(Buttons::SHOULDERS);
        }
        // Most guns glow first, so what counts is whether the plates have left a gap by the time they go off.
        let rig = world.rig(0);
        let tells = |hand: Slot| Some((hand, tell_of(mech.loadout.weapon(hand), &rig.weapons[hand.mount()])?.windup));
        for (hand, gathers) in [Slot::RightHand, Slot::LeftHand].into_iter().filter_map(tells).filter(|_| mission.goal == 4) {
            let (from, turned) = (mech.middle() + mech.velocity.scaled(gathers), giant.spins * i32::from(ticks(gathers)));
            buttons = buttons.without(hand.button());
            if giant.turned_on(turned).first_touch(from, look_at - from).is_none() {
                buttons = buttons.with(hand.button());
            }
        }
        let kind = [FixtureKind::Ankle, FixtureKind::Lock].get(mission.goal).copied().unwrap_or(FixtureKind::Furnace);
        let nearest_armor = nearest(kind).map_or(Fp::ZERO, |fixture| fixture.armor);
        // Up, with a rest on whatever there is when it runs low.
        let whole = world.tuning_of(0).energy_max;
        let below = feet.y < to.y - fp_int(3);
        let climbs = feet.y < to.y - fp_int(25) && to.y > 20;
        buttons = self.holds(world, buttons, climbs, nearest_armor);
        self.climbs = below && if self.climbs { mech.energy > whole / 10 } else { mech.energy > whole * 3 / 4 };
        let mut up = self.climbs;
        if !self.stubborn {
            // Off the ground before a ring gets here, or before it heaves.
            up |= giant.rings.iter().any(|ring| {
                let off = (feet - ring.at).flat().length() - ring.radius();
                off > -4 && off < 42 && feet.y < 12
            });
            up |= giant.heave.is_some_and(|left| left < 26) && giant.carries(0);
            if inside && giant.beams().is_some() {
                up |= !giant.high && feet.y < giant.frame.place(Vec3Fp::ints(0, -98, 0)).y;
            }
            if shoe.is_some_and(|spar| spar.swing < 70) && world.tick % 20 < 3 {
                buttons = buttons.with(Buttons::QUICK_BOOST);
            }
        }
        if hunted && giant.maw.burns() && (giant.maw.spot - feet).flat().length() < 70 && world.tick % 24 < 3 {
            buttons = buttons.with(Buttons::QUICK_BOOST);
        }
        if up && !(mech.grounded && world.tick.is_multiple_of(4)) {
            buttons = buttons.with(Buttons::JUMP);
        }
        Input { move_right, move_forward, yaw: self.yaw, pitch: self.pitch, buttons }
    }

    /// Fights whoever guards the hatch. A gun that has to charge first waits while there may be a shield in front of them, and
    /// for the moment when the hull heaves, since then there is none.
    fn guns_down(&mut self, world: &World) -> Input {
        let mech = &world.mechs[0];
        let mut input = self.bot.think(world, 0);
        let Some(left) = world.giant.as_ref().and_then(|giant| giant.heave).filter(|_| !self.stubborn) else { return input };
        let own = &world.rig(0).weapons[Slot::RightHand.mount()];
        let guard = &world.mechs[1];
        let shield = Slot::MOUNTS.into_iter().find(|slot| guard.loadout.weapon(*slot) == Weapon::Ward);
        let shielded = |ticks: u16| shield.is_some_and(|slot| guard.weapons[slot.mount()].wait < ticks);
        let aims = mech.lock_target == Some(1);
        let pulls = match mech.loadout.weapon(Slot::RightHand) {
            Weapon::Beam if mech.beam.is_none() => {
                let charges = ticks(own.beam_charge);
                (left <= charges + 6 && aims).then_some(true).or(shielded(charges).then_some(false))
            }
            // That one goes off when it is let go.
            Weapon::Coil if mech.winds() => {
                let fuse = ticks(own.coil_fuse);
                (left <= fuse && aims).then_some(false).or((guard.stagger_ticks == 0 && shielded(fuse + 20)).then_some(true))
            }
            // And so does that one.
            Weapon::Swell if mech.swells() => {
                let fuse = ticks(own.swell_fuse);
                (left <= fuse && aims).then_some(false).or((guard.stagger_ticks == 0 && shielded(fuse + 20)).then_some(true))
            }
            Weapon::Rifle => {
                let glows = ticks(own.rifle_windup);
                (left <= glows && aims).then_some(true).or(shielded(glows).then_some(false))
            }
            _ => None,
        };
        input.buttons = match pulls {
            Some(true) => input.buttons.with(Buttons::RIGHT_HAND),
            Some(false) => input.buttons.without(Buttons::RIGHT_HAND),
            None => input.buttons,
        };
        input
    }

    /// The same triggers for what isn't fired by holding them down: a coil goes off when it is let go, and a shield is only
    /// up while something comes, as most mechs can't shoot from behind it. Nobody gets up anything with a coil that is wound,
    /// and it only has to hold enough for what has this much `armor`.
    fn holds(&self, world: &World, buttons: Buttons, climbs: bool, armor: Fp) -> Buttons {
        let mech = &world.mechs[0];
        [Slot::RightHand, Slot::LeftHand].into_iter().fold(buttons, |buttons, hand| {
            let down = match mech.loadout.weapon(hand) {
                Weapon::Coil if mech.winds() => {
                    let rig = world.rig(0);
                    let own = &rig.weapons[hand.mount()];
                    // All of it bites 12 times a second. Some of that misses.
                    let all = mul(own.coil_damage, own.coil_burn * 12);
                    !climbs
                        && !(mech.wound(&rig) > (armor / all + Fp::lit("0.15")).clamp(Fp::lit("0.25"), Fp::lit("0.95"))
                            && buttons.has(hand.button()))
                }
                Weapon::Coil => buttons.has(hand.button()) && !climbs,
                // This one goes off when it is let go too, and it charges until it is time for that.
                Weapon::Swell => !(buttons.has(hand.button()) && mech.swelling(&world.rig(0)) == Some(Fp::ONE)),
                // That would keep it from going anywhere.
                Weapon::Brace => false,
                // One pull for each slug.
                Weapon::Slug => buttons.has(hand.button()) && !mech.held.has(hand.button()),
                Weapon::Guard => {
                    let gathers =
                        hand.other_hand().is_some_and(|other| mech.weapons[other.mount()].windup > 0) || mech.beam.is_some();
                    !self.stubborn && !gathers && threatened(world, 0)
                }
                _ => return buttons,
            };
            if down { buttons.with(hand.button()) } else { buttons.without(hand.button()) }
        })
    }

    /// Where to go while the main gun of the fortress is out.
    fn shelter(&self, world: &World, giant: &Giant) -> Vec3Fp {
        let (feet, port) = (world.mechs[0].position, giant.port());
        let towers = world.arena.props().iter().zip(&world.props);
        let towers = towers.filter(|(prop, state)| prop.kind == PropKind::Tower && !state.broken);
        // Right behind each, as the gun sees it.
        let behind = towers.map(|(prop, _)| {
            let middle = prop.solid.middle().flat();
            let away = (middle - port.flat()).normalized();
            Vec3Fp::ZERO.with_flat(middle + away.scaled(fp_int(62)))
        });
        let nearest = behind.min_by_key(|place| (*place - feet).flat().length());
        if let Some(place) = nearest.filter(|place| (*place - feet).flat().length() < 260) {
            return place;
        }
        let off = (feet - giant.maw.spot).flat().normalized();
        let side = if self.seed.is_multiple_of(2) { Fp::ONE } else { Fp::NEG_ONE };
        let way = off + Vec2Fp::new(-off.z, off.x).scaled(side);
        feet + Vec3Fp::ZERO.with_flat(way.normalized().scaled(fp_int(80)))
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

    /// To the nearest line of the station that has to be cut, near enough for the metal to take the blade, and from there on
    /// it only steers and turns aside what comes at it.
    fn cut_through(&mut self, world: &World, first: usize, end: usize) -> Input {
        /// So far out from the line it means to get. The metal does the rest.
        const OUT: Fp = fp_int(70);
        let (mech, seams) = (&world.mechs[0], world.seams());
        let rend = world.rend().expect("only a station has these goals");
        let still = Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() };
        if mech.blade.stance == Stance::Guns {
            // It takes a new press.
            let buttons = if world.tick.is_multiple_of(8) { Buttons::BLADE } else { Buttons::default() };
            return Input { buttons, ..still };
        }
        if let Some(drag) = rend.drags[0].or(rend.comes.map(|(drag, _)| drag)) {
            return self.wind_along(world, drag);
        }
        // Level again, or it can't tell ahead from up.
        self.pitch = 0;
        let still = Input { pitch: 0, ..still };
        let at = mech.middle();
        let to = if first < LEGS {
            let Some(leg) = rend.goes_on_at() else { return still };
            let seam = &seams[leg];
            seam.at(mul(rend.whole_from(leg), seam.length())) + seam.out.scaled(OUT)
        } else {
            let open = (first..end).filter(|seam| !rend.is_through(*seam)).map(|seam| &seams[seam]);
            let Some(to) = open.map(|seam| seam.middle() + seam.out.scaled(OUT)).min_by_key(|to| (*to - at).length()) else {
                return still;
            };
            to
        };
        if (to - at).length() < 170 && rend.rests == 0 && mech.stagger_ticks == 0 {
            return still;
        }
        let next = if first < LEGS { round_the_arm(at, to) } else { round_the_neck(at, to) };
        let way = world.arena.feel_ahead(&world.props, at, next, fp_int(60), 0);
        let input = crate::space::steer(still, way);
        let whole = world.tuning_of(0).energy_max;
        self.climbs = if self.climbs { mech.energy > whole / 6 } else { mech.energy > whole / 2 };
        let far = (to - at).length() > 260;
        Input { buttons: if far && self.climbs { input.buttons.with(Buttons::QUICK_BOOST) } else { input.buttons }, ..input }
    }

    /// Between the fires of the main engines, and shoots at whichever stands open.
    fn break_the_engines(&mut self, world: &World) -> Input {
        let mech = &world.mechs[0];
        let drives = world.fixtures().iter().enumerate().filter(|(_, fixture)| fixture.kind == FixtureKind::Drive);
        let opens = |drive: usize| match world.breath(drive) {
            Some(Breath::Open) => 0,
            Some(Breath::Kindles(_)) => 1,
            _ => 2,
        };
        let standing = drives.enumerate().filter(|(_, (_, fixture))| fixture.standing());
        let Some((drive, (index, engine))) = standing.min_by_key(|(drive, _)| opens(*drive)) else { return Input::default() };
        let mut input = self.bot.fight(world, 0, world.first_fixture() + index);
        let arms = [Slot::RightHand, Slot::LeftHand].map(|hand| mech.loadout.weapon(hand));
        if opens(drive) == 2 {
            for button in [Buttons::RIGHT_HAND, Buttons::LEFT_HAND, Buttons::SHOULDERS] {
                input.buttons = input.buttons.without(button);
            }
            // The time to wind up what has to be, for when it opens.
            if arms[0] == Weapon::Coil {
                input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
            }
        }
        // Back and forth, but never into a fire. A dash is for getting out of the way.
        let (cos, sin) = cos_sin((world.tick * 170) as u16);
        let mut post = Vec3Fp::new(cos * 130, engine.muzzle().y + sin * 70, fp_int(gravamen::BETWEEN - 120));
        if arms.contains(&Weapon::Scatter) {
            // Right up to it, beside where its fire comes out.
            let side = engine.muzzle().x.signum();
            post = Vec3Fp { x: side * 215 + cos * 20, z: engine.muzzle().z + fp_int(50), ..post };
            let near = (engine.muzzle() - mech.position).length() < 230;
            if near && mech.locked && opens(drive) < 2 && mech.weapons[0].wait == 0 {
                input.buttons = input.buttons.with(Buttons::RIGHT_HAND);
            }
        }
        let way = post - mech.position;
        input.buttons = input.buttons.without(Buttons::AFTERBURNER).without(Buttons::JUMP).without(Buttons::HOVER);
        if mech.position.x.abs() > 170 || (way.length() < 200 && self.looks_in > 0) {
            input.buttons = input.buttons.without(Buttons::QUICK_BOOST);
        }
        crate::space::steer(input, way.scaled(Fp::ONE / 60))
    }

    /// Its blade is in the metal: it looks along the line, and to where that goes on in time for the bend. It parries as
    /// often as somebody who has done it before.
    fn wind_along(&mut self, world: &World, drag: Drag) -> Input {
        /// How long before a bend it looks there, in metres.
        const SEES: Fp = fp_int(110);
        let seam = &world.seams()[drag.seam];
        let left = if drag.ahead { seam.length() - drag.at } else { drag.at };
        let next = next_leg(drag.seam, drag.ahead).filter(|_| left < SEES);
        let way = next.map_or(seam.heads(drag.ahead), |next| world.seams()[next].heads(drag.ahead));
        let most = turn_per_tick(fp_int(260));
        if way.flat().length() > Fp::lit("0.1") {
            self.yaw = turn_toward(self.yaw, yaw_of(way.flat()), most);
        }
        let pitch = i32::from(angle_of(way.flat().length(), way.y) as i16);
        self.pitch = (i32::from(self.pitch) + (pitch - i32::from(self.pitch)).clamp(-most, most)) as i16;
        let parries = world.could_parry(0) && world.lunge_is_close(0, 1) && (world.tick / 60 + self.seed) % 10 < 6;
        let buttons = if parries { Buttons::SHOULDERS } else { Buttons::default() };
        Input { yaw: self.yaw, pitch: self.pitch, buttons, ..Input::default() }
    }

    /// Between the engines, or through the ship from the stern to the bow.
    fn fly_through(&mut self, world: &World) -> Input {
        let at = world.mechs[0].position;
        if world.mission.as_ref().is_some_and(|mission| mission.goal == 0) {
            return self.burn_to(world, world.next_opening().unwrap_or(gravamen::WAY[0]), true);
        }
        let next = gravamen::WAY.into_iter().find(|next| next.z < at.z - fp_int(24));
        self.burn_to(world, next.unwrap_or(gravamen::WAY[5]), false)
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
    pub(crate) fn burn_to(&mut self, world: &World, goal: Vec3Fp, dodges: bool) -> Input {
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
            self.slides = side;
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
        if let Some((share, prop)) = world.first_touch(mech.middle(), line)
            && prop.is_none_or(|prop| world.arena.props()[prop].kind.holds())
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

/// Stands on the ledge beside the hinge, rather than back away from it and off the cliff.
fn stay_beside(hinge: Vec3Fp, mech: &Mech, tick: u32, mut input: Input) -> Input {
    let at = mech.position;
    let side = if at.x < hinge.x { Fp::NEG_ONE } else { Fp::ONE };
    let way = hinge.flat() + Vec2Fp::new(side * 70, fp_int(-34)) - at.flat();
    (input.move_forward, input.move_right) = (0, 0);
    let moves = [Buttons::JUMP, Buttons::QUICK_BOOST, Buttons::AFTERBURNER];
    input.buttons = moves.into_iter().fold(input.buttons, Buttons::without);
    if way.length() <= 12 {
        return input;
    }
    // Over whatever holds it up on the way there. A jump takes a new press.
    if mech.velocity.flat().length() < 8 && !tick.is_multiple_of(4) || !mech.grounded && at.y < hinge.y + fp_int(8) {
        input.buttons = input.buttons.with(Buttons::JUMP);
    }
    steer(input, way)
}

/// Where to fly to next to get to a place beside the station's arm: out from it, and then round its corners.
fn round_the_arm(from: Vec3Fp, to: Vec3Fp) -> Vec3Fp {
    /// Half of its width and height with room for a mech, but for the panels on it.
    const WIDE: Fp = fp_int(300);
    const HIGH: Fp = fp_int(200);
    round_a_block(from, to, WIDE, HIGH)
}

/// Where to fly to next to get to a place beside the station's neck: out over the arm's back or side first, and then
/// round the corners of it.
fn round_the_neck(from: Vec3Fp, to: Vec3Fp) -> Vec3Fp {
    /// The neck and its collars, seen along the arm.
    const WIDE: Fp = fp_int(374);
    const HIGH: Fp = fp_int(274);
    round_a_block(from, to, WIDE, HIGH)
}

fn round_a_block(from: Vec3Fp, to: Vec3Fp, wide: Fp, high: Fp) -> Vec3Fp {
    let level = Vec3Fp::ints(0, halyard::LEVEL, 0);
    let (at, goal) = (from - level, to - level);
    let within = |at: Vec3Fp| at.x.abs() < wide && at.y.abs() < high;
    if within(at) {
        // The shorter way out of there, and not further along yet.
        let sign = |value: Fp| if value < 0 { Fp::NEG_ONE } else { Fp::ONE };
        let (up, aside) = (sign(at.y) * (high + fp_int(36)), sign(at.x) * (wide + fp_int(36)));
        let out = if high - at.y.abs() < wide - at.x.abs() { Vec3Fp { y: up, ..at } } else { Vec3Fp { x: aside, ..at } };
        return level + out;
    }
    let clear = |from: Vec3Fp, to: Vec3Fp| (1..12).all(|step| !within(from + (to - from).scaled(Fp::from_num(step) / 12)));
    if clear(at, goal) {
        return to;
    }
    let corners = [(1, 1), (1, -1), (-1, -1), (-1, 1)];
    let corners = corners.map(|(x, y)| Vec3Fp { x: (wide + fp_int(50)) * x, y: (high + fp_int(50)) * y, z: goal.z });
    let open = corners.into_iter().filter(|corner| clear(at, *corner) && (*corner - at).length() > 30);
    // One from which it still can't see where it goes is no use if there is another.
    let blind = |corner: Vec3Fp| if clear(corner, goal) { Fp::ZERO } else { fp_int(2_000) };
    let cost = |corner: &Vec3Fp| (*corner - at).length() + (goal - *corner).length() + blind(*corner);
    open.min_by_key(cost).map_or(to, |corner| level + corner)
}
