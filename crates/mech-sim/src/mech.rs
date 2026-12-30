//! One mech: what it is told, what it remembers, and how it moves.

use crate::blade::{Blade, Flight};
use crate::body;
use crate::combat::{Weapon, degrees};
use crate::commit::Commit;
use crate::cores::Core;
use crate::grab::Grab;
use crate::harpoon::Line;
use crate::limbs::Lost;
use crate::loadout::{CHEST, Loadout, MOUNTS, Slot};
use crate::math::{
    Fp, Vec2Fp, Vec3Fp, approach, cos_sin, fp_int, mul, per_tick, radians_per_tick, ticks, turn_per_tick, turn_toward, yaw_of,
};
use crate::moving::Moving;
use crate::nerve::Nerve;
use crate::props::Ground;
use crate::space;
use crate::tuning::Tuning;
use crate::world::EventKind;

/// Half its width.
pub const RADIUS: Fp = fp_int(4);
pub const HEIGHT: Fp = fp_int(17);

/// How long a press a little too early still counts.
pub(crate) const PRESS_REMEMBERED: u16 = 8;
/// How long after walking off a ledge a jump still counts.
const LEDGE_GRACE: u16 = 7;
/// Holding the afterburner's button this long after it has cut the engines winds up the next launch.
const TAP: u16 = 9;
/// How far a body turns to either side of a beam that comes out of its hands: 40 degrees.
const ROUND_A_BEAM: i16 = 7_282;

/// The buttons held during a tick. The simulation works out presses from the tick before.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Buttons(pub u16);

impl Buttons {
    /// Press to jump, hold to climb.
    pub const JUMP: Self = Self(1);
    /// Press to dash, hold to keep burning.
    pub const QUICK_BOOST: Self = Self(1 << 1);
    /// Turns boost on or off.
    pub const BOOST: Self = Self(1 << 2);
    /// Turns hover on or off, in the air.
    pub const HOVER: Self = Self(1 << 3);
    /// Hold to charge the afterburner, let go to launch.
    pub const AFTERBURNER: Self = Self(1 << 4);
    /// The weapons fire for as long as they are held and loaded. Each button is a mount's, whatever
    /// a mech has in it.
    pub const RIGHT_HAND: Self = Self(1 << 5);
    pub const SHOULDERS: Self = Self(1 << 6);
    pub const LEFT_HAND: Self = Self(1 << 7);
    /// Press to go on to the next target.
    pub const SWITCH: Self = Self(1 << 8);
    /// Press to open the gates of a torso with guns in it, and again to close them.
    pub const GATES: Self = Self(1 << 9);
    /// Press to spend the core, once it is full.
    pub const CORE: Self = Self(1 << 10);
    /// Press to stow the guns and draw the blade, and again to put it away. While it is out, the right hand's
    /// button lunges and the shoulders' sweeps.
    pub const BLADE: Self = Self(1 << 11);
    /// Press to let go of a reprisal, once near misses have filled the nerve.
    pub const REPRISAL: Self = Self(1 << 12);
    /// Every button there is.
    pub const ALL: Self = Self((1 << 13) - 1);

    pub const fn has(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    pub const fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }
}

/// Everything a player or a bot tells its mech for one tick. Whole numbers only, so that a
/// recording or a network message repeats it exactly.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Input {
    /// The stick, -127 to 127: right and forward, as seen along `yaw`.
    pub move_right: i8,
    pub move_forward: i8,
    /// Where it aims, 65,536 to a full turn. 0 is -z, and more turns left.
    pub yaw: u16,
    /// Up is positive, in the same units.
    pub pitch: i16,
    pub buttons: Buttons,
}

/// A part of the body that can be hit.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Head,
    Torso,
    Hips,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
    LeftEngine,
    RightEngine,
}

pub const PARTS: usize = 9;

/// What one weapon is doing. All in ticks or shots, and all 0 when it is ready.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Mount {
    /// Ticks until it can be fired again.
    pub wait: u16,
    /// Ticks until a shot that was asked for leaves. 0 is none.
    pub windup: u16,
    /// Missiles or waves still to launch in this burst, and ticks until the next one goes.
    pub left: u16,
    pub next: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mech {
    /// The middle of its feet.
    pub position: Vec3Fp,
    pub velocity: Vec3Fp,
    pub aim_yaw: u16,
    pub aim_pitch: i16,
    /// The way the body faces, which follows the aim.
    pub body_yaw: u16,
    pub grounded: bool,
    /// Boost is switched on. It pushes only while the stick is over.
    pub boosting: bool,
    pub hovering: bool,
    /// Going up on thrusters this tick.
    pub climbing: bool,
    /// Ticks left of the burst that a climb begins with, and until there can be another.
    pub vault_ticks: u16,
    pub vault_rest: u16,
    /// How fast it goes up or down comes from a dash or a climb, and bleeds off as soon as that is over.
    pub flung: bool,
    /// How much of its thrust boost is giving, 0 to 1. It builds up and dies away.
    pub thrust: Fp,
    pub energy: Fp,
    /// The tank ran dry, and nothing that costs energy works until it has refilled some.
    pub burnout: bool,
    /// The way the current or last quick boost went.
    pub quick_direction: Vec2Fp,
    /// How much of that way is up.
    pub quick_rise: Fp,
    /// Ticks until a quick boost that was asked for fires.
    pub quick_windup: u16,
    /// Ticks left of the current quick boost.
    pub quick_ticks: u16,
    /// Ticks until another is allowed.
    pub quick_cooldown: u16,
    /// Ticks that a dash has been held for since the quick boost it began with. 0 is not at all.
    pub dash_ticks: u16,
    /// Its engines are cut and it goes on by the speed it had, free to turn any way.
    pub gliding: bool,
    /// The speed that a dash took over from a glide, for as long as its first burst lasts.
    pub carried: Fp,
    /// How hot its engines are, 0 to 1. Dashes and the afterburner heat them.
    pub heat: Fp,
    /// How far dashing has thrown its aim off, 0 to 1.
    pub sway: Fp,
    /// Charging the afterburner: braced, or in the middle of a held dash.
    pub charging: bool,
    /// How full the charge is, 0 to 1. During a burn, what it was launched with.
    pub charge: Fp,
    /// Ticks that the charge has been full for.
    pub full_ticks: u16,
    /// Ticks left of the extra speed of a launch that was let go at the right moment.
    pub burst_ticks: u16,
    /// Ticks left of the afterburner.
    pub burn_ticks: u16,
    /// Where the afterburner is headed, which steers toward the aim.
    pub burn_yaw: u16,
    pub burn_pitch: i16,
    /// Still carrying speed from a burn that has ended.
    pub coasting: bool,
    /// Tanks that feed the afterburner, with this many ticks in them. Only a mission hands them out: while
    /// they last a burn goes on by itself, and a quick boost is a step to the side that keeps it going.
    pub tanks: Option<u16>,
    /// Ticks left of recovering from a heavy landing.
    pub landing_ticks: u16,
    pub armor: Fp,
    /// The damage each part has taken, for showing it. By [`Part`].
    pub part_damage: [Fp; PARTS],
    /// Hits taken lately. At the limit the mech staggers.
    pub impact: Fp,
    /// Ticks left of a stagger, when it moves badly and can't shoot.
    pub stagger_ticks: u16,
    /// Destroyed, with this many ticks until it starts again. 0 is alive.
    pub down_ticks: u16,
    /// How many times it has destroyed another.
    pub kills: u16,
    /// Which mech it is locking on to, and how far along that is, 0 to 1.
    pub lock_target: Option<u8>,
    pub lock: Fp,
    /// The lock was completed and has not been lost since.
    pub locked: bool,
    /// What each weapon is doing, by [`Slot::mount`].
    pub weapons: [Mount; MOUNTS],
    /// Its flares, if it carries any: `wait` is until the next salvo.
    pub flares: Mount,
    /// The guns in its torso, if it has any. The gates are open while something is in `windup` or `left`.
    pub chest: Mount,
    /// The way its beam cannon points, while that charges or burns. It is slow to follow the aim.
    pub beam: Option<Vec3Fp>,
    /// What each weapon aims at while it doesn't follow the aim, by [`Slot::mount`] and then the one in its torso: the place
    /// where a shot will go that is about to, or the way a stream of rounds or a sweep of beams points. Zero for the rest.
    pub sights: [Vec3Fp; CHEST + 1],
    pub core: Core,
    /// The line of its harpoon, while that is stuck in something.
    pub line: Option<Line>,
    /// What near misses and speed have given it.
    pub nerve: Nerve,
    /// How far it is with a move that was decided on beforehand.
    pub commit: Commit,
    pub blade: Blade,
    /// Whom it holds, or who holds it.
    pub grab: Grab,
    /// The damage that a shield in its right hand and in its left has swallowed so far.
    pub wards: [Fp; 2],
    /// How its moving parts stand.
    pub moving: Moving,
    /// Which arms it has lost.
    pub lost: Lost,
    /// What it is made of. It stays the same for a whole game.
    pub loadout: Loadout,
    pub(crate) quick_pressed: u16,
    pub(crate) jump_pressed: u16,
    pub(crate) ledge_grace: u16,
    pub(crate) climb_wait: u16,
    /// Ticks that the press which cut the engines may still turn out to be a tap.
    pub(crate) cut_wait: u16,
    pub(crate) regen_wait: u16,
    pub(crate) held: Buttons,
}

impl Mech {
    /// The default mech.
    pub fn new(position: Vec3Fp, yaw: u16, tuning: &Tuning) -> Self {
        Self::with_loadout(position, yaw, tuning, Loadout::default())
    }

    /// `tuning` is the game's, and not yet changed by what the mech is made of.
    pub fn with_loadout(position: Vec3Fp, yaw: u16, tuning: &Tuning, loadout: Loadout) -> Self {
        let tuning = loadout.rig(tuning).body;
        Self {
            position,
            velocity: Vec3Fp::ZERO,
            aim_yaw: yaw,
            aim_pitch: 0,
            body_yaw: yaw,
            grounded: position.y == 0,
            boosting: true,
            hovering: false,
            climbing: false,
            vault_ticks: 0,
            vault_rest: 0,
            flung: false,
            thrust: Fp::ZERO,
            energy: tuning.energy_max,
            burnout: false,
            quick_direction: Vec2Fp::ZERO,
            quick_rise: Fp::ZERO,
            quick_windup: 0,
            quick_ticks: 0,
            quick_cooldown: 0,
            dash_ticks: 0,
            gliding: false,
            carried: Fp::ZERO,
            heat: Fp::ZERO,
            sway: Fp::ZERO,
            charging: false,
            charge: Fp::ZERO,
            full_ticks: 0,
            burst_ticks: 0,
            burn_ticks: 0,
            burn_yaw: yaw,
            burn_pitch: 0,
            coasting: false,
            tanks: None,
            landing_ticks: 0,
            armor: tuning.armor_max,
            part_damage: [Fp::ZERO; PARTS],
            impact: Fp::ZERO,
            stagger_ticks: 0,
            down_ticks: 0,
            kills: 0,
            lock_target: None,
            lock: Fp::ZERO,
            locked: false,
            weapons: Default::default(),
            flares: Mount::default(),
            chest: Mount::default(),
            sights: [Vec3Fp::ZERO; CHEST + 1],
            core: Core::default(),
            line: None,
            nerve: Nerve::default(),
            commit: Commit::default(),
            blade: Blade::default(),
            grab: Grab::default(),
            wards: [Fp::ZERO; 2],
            moving: Moving::default(),
            lost: Lost::default(),
            beam: None,
            loadout,
            quick_pressed: 0,
            jump_pressed: 0,
            ledge_grace: 0,
            climb_wait: 0,
            cut_wait: 0,
            regen_wait: 0,
            held: Buttons::default(),
        }
    }

    pub fn alive(&self) -> bool {
        self.down_ticks == 0
    }

    /// In the burst that a dash begins with, or holding one.
    pub fn dashing(&self) -> bool {
        self.quick_ticks > 0 || self.dash_ticks > 0
    }

    /// Its engines are as hot as it takes to push harder.
    pub fn runs_hot(&self, tuning: &Tuning) -> bool {
        tuning.dash_holds > 0 && self.heat >= tuning.heat_hot / 100
    }

    /// What dashes and the afterburner push with, as a share of the usual.
    pub(crate) fn heat_share(&self, tuning: &Tuning) -> Fp {
        if self.runs_hot(tuning) { Fp::ONE + tuning.heat_push / 100 } else { Fp::ONE }
    }

    /// Bracing itself to charge the afterburner, which it doesn't have to in a held dash or a glide.
    pub fn braced(&self) -> bool {
        self.charging && self.dash_ticks == 0 && !self.gliding
    }

    /// Whether a launch let go now would be a burst.
    pub fn at_the_moment(&self, tuning: &Tuning) -> bool {
        let window = ticks(tuning.burst_window);
        let nearly = Fp::ONE - Fp::ONE / i32::from(self.charge_ticks(tuning)) * i32::from(window / 2);
        tuning.dash_holds > 0 && self.charging && window > 0 && self.charge >= nearly && self.full_ticks <= window
    }

    /// Ticks from nothing to a full charge, as it moves now.
    fn charge_ticks(&self, tuning: &Tuning) -> u16 {
        ticks(if self.dash_ticks > 0 { tuning.chain_time } else { tuning.burn_charge_time }).max(1)
    }

    /// The middle of its body, which is what gets aimed at.
    pub fn middle(&self) -> Vec3Fp {
        self.position + Vec3Fp::up(fp_int(10))
    }

    /// A place on the body, from metres right of, above and behind the middle of its feet.
    pub fn place(&self, right: Fp, up: Fp, back: Fp) -> Vec3Fp {
        let ahead = forward(self.body_yaw);
        let side = Vec2Fp::new(-ahead.z, ahead.x);
        let flat = side.scaled(right) - ahead.scaled(back);
        self.position + Vec3Fp::up(up).with_flat(flat)
    }

    /// Where a hand weapon's shots leave it.
    pub fn muzzle(&self, hand: Slot) -> Vec3Fp {
        if self.loadout.weapon(Slot::RightHand) == Weapon::Coil {
            // Over the shoulder.
            return self.place(Fp::lit("3.2"), Fp::lit("18.4"), fp_int(-11));
        }
        if self.loadout.two_handed() && self.loadout.weapon(Slot::RightHand) == Weapon::Shell {
            // Three barrels in front of the chest: the outer two fire first, and grapeshot comes from the middle.
            let right = match self.weapons[Slot::RightHand.mount()].left {
                2 if hand == Slot::RightHand => Fp::lit("-1.9"),
                1 if hand == Slot::RightHand => Fp::lit("1.9"),
                _ => Fp::ZERO,
            };
            return self.place(right, Fp::lit("11.8"), fp_int(-13));
        }
        if self.loadout.weapon(Slot::RightHand) == Weapon::Crescent {
            // The middle of a cut, in front of the chest, or the lances round the other sleeve.
            let right = if hand == Slot::LeftHand { fp_int(-5) } else { Fp::ONE };
            return self.place(right, fp_int(10), fp_int(-9));
        }
        if self.loadout.weapon(Slot::RightHand) == Weapon::Downpour {
            // A gun on each arm.
            return self.place(if hand == Slot::LeftHand { Fp::lit("-4.8") } else { Fp::lit("4.8") }, fp_int(10), fp_int(-10));
        }
        if self.loadout.weapon(Slot::RightHand) == Weapon::Quill {
            // Between the two fans. Each needle leaves from a spine of its own.
            return self.place(Fp::ZERO, fp_int(15), fp_int(2));
        }
        if self.loadout.weapon(Slot::RightHand) == Weapon::Greatsword {
            // The middle of the blade, held out before the chest.
            return self.place(Fp::ZERO, fp_int(10), fp_int(-12));
        }
        if self.loadout.weapon(Slot::RightHand) == Weapon::Hammer {
            // The stub guns over the fists. They go off together, and this is between them.
            return self.place(Fp::ZERO, fp_int(10), fp_int(-9));
        }
        if self.loadout.weapon(Slot::RightHand) == Weapon::Sting && hand == Slot::LeftHand {
            return self.place(Fp::lit("-3.7"), fp_int(10), fp_int(-5));
        }
        if self.loadout.weapon(Slot::RightHand) == Weapon::Slug {
            // A long rifle in the right hand, whatever the left one is doing.
            return self.place(Fp::lit("3.7"), Fp::lit("9.5"), fp_int(-12));
        }
        if self.loadout.two_handed() {
            return self.place(Fp::lit("2.5"), Fp::lit("9"), fp_int(-11));
        }
        let right = if hand == Slot::LeftHand { Fp::lit("-3.7") } else { Fp::lit("3.7") };
        self.place(right, Fp::lit("9"), fp_int(-6))
    }

    /// Where the shots of one of the two guns in its torso leave it.
    pub fn chest_muzzle(&self, left: bool) -> Vec3Fp {
        let right = if left { Fp::lit("-1.1") } else { Fp::lit("1.1") };
        self.place(right, Fp::lit("11.6"), fp_int(-5))
    }

    /// Whether the gates in front of the guns in its torso are open, or on their way there.
    pub fn gates_open(&self) -> bool {
        self.chest.windup > 0 || self.chest.left > 0
    }

    /// Knocks it out of whatever it was doing.
    pub(crate) fn stagger(&mut self, tuning: &Tuning) {
        self.stagger_ticks = ticks(tuning.stagger_time).max(1);
        self.impact = Fp::ZERO;
        self.charging = false;
        self.charge = Fp::ZERO;
        self.burn_ticks = 0;
        self.burst_ticks = 0;
        self.coasting = false;
        self.dash_ticks = 0;
        self.gliding = false;
        self.thrust = Fp::ZERO;
        for mount in &mut self.weapons {
            (mount.windup, mount.left) = (0, 0);
        }
        (self.beam, self.line) = (None, None);
        self.commit = Commit::default();
    }

    pub(crate) fn step(&mut self, input: Input, tuning: &Tuning, ground: &mut Ground, mut event: impl FnMut(EventKind)) {
        let bursts = self.quick_ticks > 0;
        let pressed = self.read_buttons(input, tuning);
        self.press_to_glide(pressed, ground.arena.space.is_some(), tuning, &mut event);
        self.hold_dash(bursts, ground.arena.space.is_some(), tuning, &mut event);
        self.keep_gliding(ground.arena.space.is_some(), tuning);
        self.turn(input, tuning);
        let stick = stick_direction(input);
        let in_space = ground.arena.space.is_some();
        // The way it is pushed while it flies in space. Standing on a wreck it moves as on any ground.
        let push = (in_space && !self.grounded).then(|| space::push(input, tuning));
        let lunges = self.blade.lunging();
        let commits = self.commit.under_way() && !lunges;
        if !lunges && !commits {
            self.quick_boost(stick, push, input, tuning, &mut event);
            self.charge_afterburner(input, tuning, &mut event);
        }
        self.build_thrust(push.map_or(stick != Vec2Fp::ZERO, |push| push != Vec3Fp::ZERO), push.is_some(), tuning);
        let before = self.velocity;
        if lunges {
            self.velocity = self.blade.way.scaled(tuning.lunge_speed);
            // After the first burst of it, as in a dash.
            if self.blade.flight == Flight::Paid && self.blade.left + ticks(tuning.quick_time) < ticks(tuning.lunge_time) {
                self.pay(per_tick(mul(tuning.dash_drain, tuning.lunge_cost / 100)), tuning);
            }
            self.grounded &= self.velocity.y <= 0;
        } else if commits {
            self.follow_through(tuning);
        } else if self.burn_ticks > 0 {
            self.burn(input, stick, tuning);
        } else if let Some(push) = push {
            self.drift(push, input, tuning, &mut event);
            if push != Vec3Fp::ZERO && self.boosting {
                self.spend(per_tick(tuning.space_drain), tuning, &mut event);
            }
        } else {
            self.move_flat(stick, input, tuning, &mut event);
            self.move_up_or_down(tuning, &mut event);
        }
        // A dash gets out of anything, this too.
        if let Some(step) =
            self.blade.steps_in().filter(|_| self.quick_ticks == 0 && self.dash_ticks == 0 && self.burn_ticks == 0)
        {
            let way = step.normalized();
            let aside = self.velocity - way.scaled(self.velocity.dot(way));
            self.velocity = step + aside.scaled(Fp::lit("0.85"));
        }
        self.throw_off_aim(before, tuning);
        self.heat_engines(tuning, &mut event);
        self.move_parts(push.map_or(stick != Vec2Fp::ZERO, |push| push != Vec3Fp::ZERO), tuning, &mut event);

        let was_grounded = self.grounded;
        // In space, up and down count as much.
        let speed = |velocity: Vec3Fp| if in_space { velocity.length() } else { velocity.flat().length() };
        let speed_before = speed(self.velocity);
        let contact = body::advance(ground, &mut self.position, &mut self.velocity, was_grounded, tuning.step_height);
        ground.arena.keep_clear(ground.size, &mut self.position, &mut self.velocity);
        self.grounded = contact.grounded;
        if self.grounded {
            self.hovering = false;
            self.ledge_grace = LEDGE_GRACE;
        }
        if let Some(speed) = contact.landed {
            let heavy = if tuning.dash_holds > 0 { tuning.vault_lands / 100 } else { Fp::ONE };
            if speed > mul(tuning.heavy_landing, heavy) && self.burn_ticks == 0 {
                self.landing_ticks = ticks(tuning.landing_time);
            }
            event(EventKind::Landed { speed });
        }
        if self.burn_ticks > 0 {
            let lost = speed_before - speed(self.velocity);
            self.end_burn_on_a_wall(speed_before, lost, tuning, &mut event);
        }
        self.refill(tuning, stick != Vec2Fp::ZERO, in_space, &mut event);
    }

    /// A tick in which it doesn't move at all. What is pressed meanwhile is acted on after it.
    pub(crate) fn hang(&mut self, input: Input, tuning: &Tuning) {
        self.read_buttons(input, tuning);
        self.blade.still -= 1;
        for pressed in [&mut self.quick_pressed, &mut self.jump_pressed] {
            *pressed += u16::from(*pressed > 0);
        }
    }

    /// Gives those that were pressed just now.
    pub(crate) fn read_buttons(&mut self, input: Input, tuning: &Tuning) -> Buttons {
        // Held down, a press that comes too early waits for its turn.
        let waits = tuning.dash_holds > 0 && self.quick_pressed > 0 && input.buttons.has(Buttons::QUICK_BOOST);
        for timer in [
            &mut self.quick_ticks,
            &mut self.burn_ticks,
            &mut self.burst_ticks,
            &mut self.quick_cooldown,
            &mut self.vault_ticks,
            &mut self.vault_rest,
            &mut self.landing_ticks,
            &mut self.quick_pressed,
            &mut self.jump_pressed,
            &mut self.ledge_grace,
            &mut self.climb_wait,
            &mut self.regen_wait,
            &mut self.moving.spring,
        ] {
            *timer = timer.saturating_sub(1);
        }
        if waits {
            self.quick_pressed = PRESS_REMEMBERED;
        }
        let pressed = Buttons(input.buttons.0 & !self.held.0);
        self.held = input.buttons;
        if pressed.has(Buttons::JUMP) {
            self.jump_pressed = PRESS_REMEMBERED;
        }
        if pressed.has(Buttons::QUICK_BOOST) {
            self.quick_pressed = PRESS_REMEMBERED;
        }
        if pressed.has(Buttons::BOOST) {
            self.boosting = !self.boosting;
        }
        if pressed.has(Buttons::HOVER) {
            self.hovering = !self.hovering && !self.grounded && !self.burnout;
        }
        pressed
    }

    /// Launched already, the afterburner's button cuts the engines.
    fn press_to_glide(&mut self, pressed: Buttons, in_space: bool, tuning: &Tuning, event: &mut impl FnMut(EventKind)) {
        let launched = self.burn_ticks > 0 || self.coasting && !self.charging;
        let free = launched && self.boosting && !self.dashing() && !self.gliding && !self.fed();
        let fast = tuning.dash_holds > 0 && self.speed(in_space) >= tuning.glide_from;
        if pressed.has(Buttons::AFTERBURNER) && free && fast {
            self.cut_engines(event);
        }
    }

    fn turn(&mut self, input: Input, tuning: &Tuning) {
        self.aim_yaw = input.yaw;
        self.aim_pitch = input.pitch;
        let speed = if self.gliding { mul(tuning.turn_speed, tuning.glide_turn / 100) } else { tuning.turn_speed };
        let mut to = input.yaw;
        if let Some(held) = self.held_by_a_beam() {
            let off = to.wrapping_sub(held) as i16;
            to = held.wrapping_add_signed(off.clamp(-ROUND_A_BEAM, ROUND_A_BEAM));
        }
        self.body_yaw = turn_toward(self.body_yaw, to, turn_per_tick(speed));
    }

    /// The way a beam goes out of its hands, or is about to, as a yaw: it can look elsewhere then, but not turn its body away
    /// from under its gun.
    fn held_by_a_beam(&self) -> Option<u16> {
        /// Ticks before a beam comes from which on it counts.
        const SOON: u16 = 18;
        /// How far a beam goes ahead with each meter of its own that it has to at least. Nearly straight up or down the least step
        /// changes its yaw, and a body that turned after that would take its gun along with it, round and round.
        const STEEP: Fp = Fp::lit("0.6");
        let burns = self.beam.filter(|_| !self.winds() && self.weapons[Slot::RightHand.mount()].windup <= SOON);
        let sighted = || {
            let hands = [Slot::RightHand, Slot::LeftHand].into_iter();
            let mut hands =
                hands.filter(|hand| matches!(self.loadout.weapon(*hand), Weapon::Twin | Weapon::Swell | Weapon::Rifle));
            hands.find_map(|hand| Some(self.sights[hand.mount()]).filter(|at| *at != Vec3Fp::ZERO))
        };
        let way = burns.or_else(|| Some((sighted()? - self.middle()).normalized()))?.flat();
        (way.length() > STEEP).then(|| yaw_of(way))
    }

    /// How fast it goes. Up and down only count where it flies.
    fn speed(&self, in_space: bool) -> Fp {
        if in_space { self.velocity.length() } else { self.velocity.flat().length() }
    }

    /// Ends a burn or a dash and keeps their speed.
    fn cut_engines(&mut self, event: &mut impl FnMut(EventKind)) {
        self.gliding = true;
        self.coasting = true;
        self.hovering = false;
        (self.burn_ticks, self.burst_ticks, self.dash_ticks) = (0, 0, 0);
        // A dash that is still held down has to be asked for again.
        self.quick_pressed = 0;
        self.cut_wait = TAP;
        event(EventKind::EnginesCut);
    }

    /// The engines come back by themselves once it is hardly faster than they would carry it.
    fn keep_gliding(&mut self, in_space: bool, tuning: &Tuning) {
        self.gliding &= tuning.dash_holds > 0
            && self.boosting
            && !self.held.has(Buttons::JUMP)
            && self.speed(in_space) > tuning.boost_speed + fp_int(6);
    }

    /// The velocity a glide makes of `going`: it bleeds off slowly, and `push` bends it a little.
    pub(crate) fn glide(going: Vec3Fp, push: Vec3Fp, brake: Fp, tuning: &Tuning) -> Vec3Fp {
        let (speed, ahead) = (going.length(), going.normalized());
        let way = if push == Vec3Fp::ZERO {
            ahead
        } else {
            ahead.turned_toward(push.normalized(), radians_per_tick(tuning.glide_steer))
        };
        way.scaled((speed - per_tick(brake)).max(Fp::ZERO))
    }

    /// Goes on burning after a quick boost for as long as the button stays down and there is energy. `bursts` is
    /// whether the quick boost was still going in the tick before.
    fn hold_dash(&mut self, bursts: bool, in_space: bool, tuning: &Tuning, event: &mut impl FnMut(EventKind)) {
        let burned = self.dash_ticks > 0;
        let goes_on = (burned || bursts && self.quick_ticks == 0) && self.held.has(Buttons::QUICK_BOOST);
        if tuning.dash_holds > 0 && goes_on && !self.burnout {
            self.dash_ticks = self.dash_ticks.saturating_add(1);
            self.landing_ticks = 0;
            self.spend(per_tick(self.lifted(tuning.dash_drain, in_space, tuning)), tuning, event);
        } else {
            self.dash_ticks = 0;
            // It carries its speed on, as after a burn.
            self.coasting |= burned;
        }
    }

    /// The velocity a held dash makes of `going`. `push` is the way it is told to go, and none keeps to its way.
    /// It curves without losing speed. Pushed back against its way it doesn't go round: it brakes and is off
    /// the other way.
    pub(crate) fn dash(&mut self, going: Vec3Fp, push: Vec3Fp, tuning: &Tuning, event: &mut impl FnMut(EventKind)) -> Vec3Fp {
        /// The cosine of the sharpest change that is still a curve: about 107 degrees.
        const SHARP: Fp = Fp::lit("-0.3");
        let push = if push == Vec3Fp::ZERO { self.dash_way() } else { push.normalized() };
        let (top, turns_back) =
            (mul(tuning.dash_speed, self.heat_share(tuning)), mul(tuning.dash_reverse, self.heat_share(tuning)));
        if self.dash_way().dot(push) < SHARP {
            event(EventKind::Reversed { direction: push });
        }
        let (speed, ahead) = (going.length(), going.normalized());
        let (way, next) = if speed < top / 2 || ahead.dot(push) < SHARP {
            (push, space::toward(going, push.scaled(top), per_tick(turns_back)))
        } else {
            let way = ahead.turned_toward(push, radians_per_tick(tuning.dash_turn));
            (way, way.scaled(approach(speed, top, per_tick(tuning.quick_brake))))
        };
        (self.quick_direction, self.quick_rise) = (way.flat(), way.y);
        next
    }

    /// What a dash costs that costs this much along the ground: more, the more it goes up.
    fn lifted(&self, cost: Fp, in_space: bool, tuning: &Tuning) -> Fp {
        if in_space || self.quick_rise <= 0 { cost } else { cost + mul(cost, mul(self.quick_rise, tuning.dash_lift / 100)) }
    }

    /// The way the current or last dash pushes.
    pub fn dash_way(&self) -> Vec3Fp {
        if self.commit.under_way() {
            return self.commit.way;
        }
        Vec3Fp::up(self.quick_rise).with_flat(self.quick_direction)
    }

    /// Being thrown about by its own dash throws the aim off, and a hard reversal the most. `before` is its
    /// velocity before it pushed in this tick.
    fn throw_off_aim(&mut self, before: Vec3Fp, tuning: &Tuning) {
        // What was decided on beforehand is steady.
        if tuning.dash_holds == 0 || self.commit.under_way() {
            self.sway = Fp::ZERO;
            return;
        }
        let steady = if self.dash_ticks > 0 { tuning.dash_sway / 100 } else { Fp::ZERO };
        let mut step = Fp::ONE / i32::from(ticks(tuning.dash_settle).max(1));
        if self.gliding {
            step = mul(step, tuning.glide_turn / 100);
        }
        self.sway = approach(self.sway, steady, step);
        if self.dashing() || self.vault_ticks > 0 {
            self.sway = (self.sway + (self.velocity - before).length() / tuning.dash_upset).min(Fp::ONE);
        }
    }

    /// Burning heats the engines, and they cool the rest of the time, fastest while they are cut.
    fn heat_engines(&mut self, tuning: &Tuning, event: &mut impl FnMut(EventKind)) {
        if tuning.dash_holds == 0 {
            self.heat = Fp::ZERO;
            return;
        }
        if self.commit.runs() {
            return;
        }
        let change = if self.burn_ticks > 0 && !self.fed() {
            tuning.heat_burn
        } else if self.dash_ticks > 0 && !self.fed() {
            tuning.heat_dash
        } else if self.gliding && !self.charging {
            -tuning.heat_glide
        } else if self.quick_ticks > 0 {
            Fp::ZERO
        } else {
            -tuning.heat_cool
        };
        let hot = self.runs_hot(tuning);
        self.heat = (self.heat + per_tick(change / 100)).clamp(Fp::ZERO, Fp::ONE);
        self.heats_up(tuning);
        if self.runs_hot(tuning) && !hot {
            event(EventKind::RunsHot);
        }
    }

    /// How hard one throws it round. Harder out of a full launch, or that would hardly be over when the burst is.
    pub(crate) fn quick_kick(&self, tuning: &Tuning) -> Fp {
        if tuning.dash_holds == 0 {
            return tuning.quick_accel;
        }
        // No faster than this for the product to fit.
        tuning.quick_accel.max(self.velocity.length().min(fp_int(2_000)) * 16)
    }

    /// Starts one on a press, and fires it once its wind-up is over.
    /// `push` is the way it is told to fly, if it does.
    fn quick_boost(
        &mut self,
        stick: Vec2Fp,
        push: Option<Vec3Fp>,
        input: Input,
        tuning: &Tuning,
        event: &mut impl FnMut(EventKind),
    ) {
        let mut fires = false;
        if self.quick_windup > 0 {
            self.quick_windup -= 1;
            fires = self.quick_windup == 0;
        } else if self.quick_pressed > 0 && self.quick_cooldown == 0 && !self.burnout {
            self.quick_pressed = 0;
            // The way is chosen at the press. With the stick let go it is straight ahead.
            self.quick_direction = if stick == Vec2Fp::ZERO { forward(input.yaw) } else { stick.normalized() };
            self.quick_rise = Fp::ZERO;
            if push.is_none() && tuning.dash_holds > 0 && !self.fed() {
                let way = dash_toward(input, self.grounded, tuning);
                (self.quick_direction, self.quick_rise) = (way.flat(), way.y);
            }
            if let Some(push) = push {
                let way = if push == Vec3Fp::ZERO { look(input.yaw, input.pitch) } else { push.normalized() };
                (self.quick_direction, self.quick_rise) = (way.flat(), way.y);
            }
            self.quick_windup = ticks(tuning.quick_windup);
            self.quick_cooldown = ticks(tuning.quick_cooldown);
            fires = self.quick_windup == 0;
        }
        if fires {
            self.quick_ticks = ticks(tuning.quick_time).max(1);
            // Out of a glide it swings all of its speed round to the new way.
            self.carried = if self.gliding { self.velocity.length() } else { Fp::ZERO };
            self.gliding = false;
            self.dash_ticks = 0;
            self.landing_ticks = 0;
            // It breaks off a charge or a burn, which makes it the way out of a launch. Not one on tanks.
            if !self.fed() {
                self.charging = false;
                self.charge = Fp::ZERO;
                (self.burn_ticks, self.burst_ticks) = (0, 0);
                self.coasting = false;
            }
            if tuning.dash_holds > 0 && !self.fed() {
                self.heat += tuning.heat_quick / 100;
            }
            event(EventKind::QuickBoost { direction: self.quick_direction });
            self.spend(self.lifted(tuning.quick_cost, push.is_some(), tuning), tuning, event);
        }
    }

    /// Burning, with something left in its tanks.
    pub(crate) fn fed(&self) -> bool {
        self.burn_ticks > 0 && self.tanks.is_some_and(|left| left > 0)
    }

    /// Builds the charge while the button is held, and launches when it is let go.
    fn charge_afterburner(&mut self, input: Input, tuning: &Tuning, event: &mut impl FnMut(EventKind)) {
        if self.burn_ticks > 0 || self.quick_ticks > 0 {
            return;
        }
        let held = input.buttons.has(Buttons::AFTERBURNER);
        // A tap only cut the engines.
        if self.cut_wait > 0 {
            self.cut_wait = if held { self.cut_wait - 1 } else { 0 };
            return;
        }
        if self.burnout {
            self.charging = false;
        } else if held && !self.charging {
            self.charging = true;
            (self.charge, self.full_ticks) = (Fp::ZERO, 0);
        }
        if !self.charging {
            self.charge = Fp::ZERO;
            return;
        }
        self.regen_wait = ticks(tuning.regen_delay).max(1);
        let burst = !held && self.at_the_moment(tuning);
        self.charge = (self.charge + Fp::ONE / i32::from(self.charge_ticks(tuning))).min(Fp::ONE);
        self.full_ticks = if self.charge == Fp::ONE { self.full_ticks.saturating_add(1) } else { 0 };
        // Let go too early, it launches as soon as there is enough to launch with.
        if held || self.charge < tuning.burn_least_charge / 100 {
            return;
        }
        self.charging = false;
        self.coasting = true;
        self.hovering = false;
        (self.climbing, self.vault_ticks, self.flung) = (false, 0, false);
        self.landing_ticks = 0;
        self.gliding = false;
        // A dash flows into it.
        self.dash_ticks = 0;
        self.burn_yaw = input.yaw;
        self.burn_pitch = input.pitch;
        self.burn_ticks = ticks(mul(tuning.burn_time, self.burn_strength(tuning))).max(1);
        let mut cost = tuning.burn_cost;
        self.burst_ticks = 0;
        if burst {
            self.charge = Fp::ONE;
            self.burn_ticks = ticks(tuning.burn_time).max(1);
            self.burst_ticks = ticks(tuning.burst_time);
            cost = mul(cost, tuning.burst_cost / 100);
        }
        event(EventKind::Afterburner { charge: self.charge });
        if burst {
            event(EventKind::WellTimed);
        }
        self.spend(cost, tuning, event);
    }

    /// What share of a full launch's time this charge burns.
    fn burn_strength(&self, tuning: &Tuning) -> Fp {
        let weakest = tuning.burn_weakest / 100;
        weakest + mul(Fp::ONE - weakest, self.charge)
    }

    /// How far it was wound up past what a tap has, from 0 to 1. The last bit of a charge is worth the most, by how
    /// much `burn_even` says.
    pub fn full_wind(&self, tuning: &Tuning) -> Fp {
        let least = tuning.burn_least_charge / 100;
        let share = ((self.charge - least).max(Fp::ZERO) / (Fp::ONE - least).max(Fp::DELTA)).min(Fp::ONE);
        let even = tuning.burn_even / 100;
        mul(share, even + mul(Fp::ONE - even, share))
    }

    /// How much of the surge that a full charge kicks off with there is right now, from 0 to 1. A tap never has any.
    pub fn surge(&self, tuning: &Tuning) -> Fp {
        /// Up to this share of its burn left, all of it is there. Then it goes.
        const WHOLE: Fp = Fp::lit("0.6");
        // Tanks keep it burning for as long as they last, and nothing surges that long.
        if tuning.dash_holds == 0 || self.burn_ticks == 0 || self.fed() || self.grab.busy() {
            return Fp::ZERO;
        }
        let whole = ticks(mul(tuning.burn_time, self.burn_strength(tuning))).max(1);
        let left = (Fp::from_num(self.burn_ticks) / Fp::from_num(whole) / WHOLE).min(Fp::ONE);
        mul(self.full_wind(tuning), left)
    }

    /// How fast a launch with this charge is, this far into its burn.
    pub(crate) fn launch_speed(&self, tuning: &Tuning) -> Fp {
        if tuning.dash_holds == 0 {
            return mul(tuning.burn_speed, self.burn_strength(tuning));
        }
        let tap = tuning.burn_tap / 100;
        let steady = mul(tuning.burn_speed, tap + mul(Fp::ONE - tap, self.full_wind(tuning)));
        mul(steady, Fp::ONE + mul(tuning.burn_surge / 100, self.surge(tuning)))
    }

    /// Flies where it was launched, turning slowly to the aim. Up and down count too.
    fn burn(&mut self, input: Input, stick: Vec2Fp, tuning: &Tuning) {
        let fed = self.fed();
        if let Some(left) = self.tanks.as_mut().filter(|_| fed) {
            *left -= 1;
            // It doesn't get any shorter.
            self.burn_ticks += 1;
        }
        let most = turn_per_tick(tuning.burn_turn);
        self.burn_yaw = turn_toward(self.burn_yaw, input.yaw, most);
        // Pitch never passes straight up or down, so it doesn't wrap.
        let pitch = i32::from(self.burn_pitch);
        self.burn_pitch = (pitch + (i32::from(input.pitch) - pitch).clamp(-most, most)) as i16;
        if self.grounded {
            self.burn_pitch = self.burn_pitch.max(0);
        }
        let ahead = forward(self.burn_yaw);
        // Pulling back on the stick cuts it and brakes hard.
        if stick.dot(ahead) < Fp::lit("-0.5") {
            self.burn_ticks = 0;
            self.coasting = false;
        }
        let mut speed = self.launch_speed(tuning);
        let (level, rise) = cos_sin(self.burn_pitch as u16);
        let mut step = per_tick(tuning.burn_accel);
        if self.burst_ticks > 0 {
            (speed, step) = (mul(speed, tuning.burst_speed / 100), mul(step, tuning.burst_speed / 100));
        }
        if !fed {
            (speed, step) = (mul(speed, self.heat_share(tuning)), mul(step, self.heat_share(tuning)));
        }
        let (mut flat, mut kick) = (ahead.scaled(mul(level, speed)), step);
        if fed && self.quick_ticks > 0 {
            (flat, kick) = (flat + self.quick_direction.scaled(tuning.quick_speed), per_tick(tuning.quick_accel));
        } else if self.dash_ticks > 0 {
            // A held dash slides it to the side for as long as it is held.
            let side = Vec2Fp::new(-ahead.z, ahead.x);
            let aside = side.scaled(stick.dot(side));
            flat = flat + aside.scaled(tuning.dash_speed);
            if aside != Vec2Fp::ZERO {
                (self.quick_direction, self.quick_rise) = (aside.normalized(), Fp::ZERO);
            }
        }
        self.velocity = self.velocity.with_flat(self.velocity.flat().approach(flat, kick));
        self.velocity.y = approach(self.velocity.y, mul(rise, speed), step);
        if self.velocity.y > 0 {
            self.grounded = false;
        }
        if fed {
            /// What the tanks spare for quick boosts: a little less than one after another would take.
            const SPARE: Fp = fp_int(22);
            self.energy += per_tick(SPARE);
            (self.burnout, self.regen_wait) = (false, 0);
        } else {
            self.regen_wait = ticks(tuning.regen_delay).max(1);
        }
    }

    /// A glancing hit slides along; a square one ends the burn.
    fn end_burn_on_a_wall(&mut self, speed_before: Fp, lost: Fp, tuning: &Tuning, event: &mut impl FnMut(EventKind)) {
        if lost > tuning.heavy_landing && lost > speed_before / 2 {
            self.burn_ticks = 0;
            self.coasting = false;
            self.landing_ticks = ticks(tuning.landing_time);
            event(EventKind::HitWall { speed: lost });
        }
    }

    /// `free` is flying in space, which goes on with an empty tank.
    fn build_thrust(&mut self, pushed: bool, free: bool, tuning: &Tuning) {
        /// How long thrust takes to die away.
        const FADE: Fp = Fp::lit("0.25");
        let pushing = self.boosting && !self.gliding && (free || !self.burnout) && self.stagger_ticks == 0 && pushed;
        let (target, seconds) = if pushing { (Fp::ONE, tuning.boost_spool) } else { (Fp::ZERO, FADE) };
        self.thrust = approach(self.thrust, target, Fp::ONE / i32::from(ticks(seconds).max(1)));
    }

    fn move_flat(&mut self, stick: Vec2Fp, input: Input, tuning: &Tuning, event: &mut impl FnMut(EventKind)) {
        let heading = self.velocity.flat();
        if self.quick_ticks > 0 {
            if self.grounded && self.quick_rise < 0 {
                // It came down in the middle of it, and goes on along the ground.
                self.keep_level();
            }
            self.grounded &= self.quick_rise <= 0;
            let speed = mul(tuning.quick_speed, self.heat_share(tuning)).max(self.carried);
            let next = heading.approach(self.quick_direction.scaled(speed), per_tick(self.quick_kick(tuning)));
            self.velocity = self.velocity.with_flat(next);
            return;
        }
        if self.dash_ticks > 0 {
            if self.grounded && self.quick_rise < 0 {
                self.keep_level();
            }
            let push = if stick == Vec2Fp::ZERO { Vec3Fp::ZERO } else { dash_toward(input, self.grounded, tuning) };
            let rise = if push == Vec3Fp::ZERO { self.quick_rise } else { push.y };
            if self.vault_ticks > 0 || self.climbs() && mul(tuning.dash_speed, rise) < climb_speed(tuning) {
                // It goes along the ground, and the climb does the rest.
                self.keep_level();
                let level = Vec3Fp::ZERO.with_flat(push.flat());
                let next = self.dash(Vec3Fp::ZERO.with_flat(heading), level, tuning, event);
                self.velocity = self.velocity.with_flat(next.flat());
                return;
            }
            let going = if self.grounded { Vec3Fp::ZERO.with_flat(heading) } else { self.velocity };
            self.velocity = self.dash(going, push, tuning, event);
            self.grounded &= self.velocity.y <= 0;
            self.flung = true;
            return;
        }
        if self.gliding {
            // Feet on the ground drag.
            let brake = if self.grounded { tuning.glide_brake * 2 } else { tuning.glide_brake };
            let next = Self::glide(Vec3Fp::ZERO.with_flat(heading), Vec3Fp::ZERO.with_flat(stick), brake, tuning);
            self.velocity = self.velocity.with_flat(next.flat());
            return;
        }
        let boosting = self.boosting && !self.burnout;
        let top = if self.braced() {
            tuning.burn_brace_speed
        } else if boosting {
            tuning.boost_speed
        } else {
            tuning.walk_speed
        };
        let speed = heading.length();
        let extra = speed > tuning.boost_speed.max(top);
        self.coasting &= extra;
        let braking = stick == Vec2Fp::ZERO || speed > top;
        let mut rate = if extra {
            // The faster it still is, the harder it digs in to stop, or a full launch would hardly be over in time.
            if self.coasting {
                tuning.burn_coast_brake
            } else if tuning.dash_holds == 0 {
                tuning.quick_brake
            } else {
                tuning.quick_brake.max((speed - fp_int(150)).saturating_mul_int(5))
            }
        } else if self.braced() {
            tuning.burn_brace_brake
        } else if braking {
            if self.grounded { tuning.ground_brake } else { tuning.air_brake }
        } else if boosting {
            let full = if self.grounded { tuning.boost_accel } else { tuning.air_accel };
            let kick = tuning.boost_kick / 100;
            mul(full, kick + mul(Fp::ONE - kick, self.thrust))
        } else if self.grounded {
            tuning.walk_accel
        } else {
            tuning.air_accel
        };
        rate = self.air_brakes(rate, stick == Vec2Fp::ZERO, speed, tuning);
        if self.landing_ticks > 0 || self.stagger_ticks > 0 {
            rate = mul(rate, tuning.landing_grip / 100);
        }
        if tuning.dash_holds == 0 && boosting && !self.grounded && stick != Vec2Fp::ZERO {
            // It used to keep the tank from filling at all. Now it only slows that down.
            self.spend(per_tick(tuning.air_boost_drain), tuning, event);
        }
        self.velocity = self.velocity.with_flat(heading.approach(stick.scaled(top), per_tick(rate)));
    }

    fn move_up_or_down(&mut self, tuning: &Tuning, event: &mut impl FnMut(EventKind)) {
        self.climbing = false;
        if self.braced() {
            // Braced: it holds its height while the charge builds.
            self.velocity.y = approach(self.velocity.y, Fp::ZERO, per_tick(tuning.hover_accel));
            return;
        }
        let stands = self.grounded || self.ledge_grace > 0;
        let vaults = tuning.dash_holds > 0 && self.vault_rest == 0 && !self.burnout;
        if self.jump_pressed > 0 && (stands || vaults) {
            self.jump_pressed = 0;
            self.ledge_grace = 0;
            self.grounded = false;
            let jump = self.jump_speed(tuning);
            if stands {
                self.velocity.y = jump;
                self.climb_wait = ticks(tuning.climb_delay);
                event(EventKind::Jumped);
            }
            if vaults {
                self.vault(jump, tuning, event);
            }
            return;
        }
        if self.grounded {
            return;
        }
        if tuning.dash_holds > 0 {
            if self.vault_ticks > 0 {
                // Nothing pulls at it for as long as it bursts.
                self.climbing = true;
                return;
            }
            if self.quick_ticks == 0 && self.dash_ticks > 0 && !self.climbs() {
                // The dash has seen to it.
                return;
            }
            self.bleed_off(tuning);
        }
        let vertical = self.velocity.y;
        self.velocity.y = if self.quick_ticks > 0 {
            // A quick boost goes its way: a level one stops a fall or a climb for as long as it burns.
            let speed = mul(tuning.quick_speed, self.heat_share(tuning)).max(self.carried);
            self.flung |= self.quick_rise != 0;
            approach(vertical, mul(self.quick_rise, speed), per_tick(self.quick_kick(tuning)))
        } else if self.climbs() {
            self.climb(vertical, tuning, event)
        } else if self.hovering {
            self.spend(per_tick(tuning.hover_drain), tuning, event);
            approach(vertical, Fp::ZERO, per_tick(tuning.hover_accel))
        } else if self.gliding {
            // It comes out of a climb first, and then sinks.
            let falls = if vertical > 0 { tuning.gravity } else { mul(tuning.gravity, tuning.glide_fall / 100) };
            (vertical - per_tick(falls)).max(-tuning.fall_speed)
        } else {
            // What a dash flung down faster than it falls is braked, and not stopped short.
            let most = if self.flung { vertical.min(-tuning.fall_speed) } else { -tuning.fall_speed };
            (vertical - per_tick(tuning.gravity)).max(most)
        };
    }

    /// Whether its thrusters lift it.
    pub(crate) fn climbs(&self) -> bool {
        self.held.has(Buttons::JUMP) && self.climb_wait == 0 && !self.burnout
    }

    /// One tick of going up on thrusters.
    pub(crate) fn climb(&mut self, vertical: Fp, tuning: &Tuning, event: &mut impl FnMut(EventKind)) -> Fp {
        self.climbing = true;
        let (mut drain, mut accel) = (tuning.climb_drain, tuning.climb_accel);
        if tuning.dash_holds > 0 {
            (drain, accel) = (mul(drain, tuning.rise_drain / 100), mul(accel, tuning.rise_accel / 100));
            self.flung = true;
        }
        self.spend(per_tick(drain), tuning, event);
        approach(vertical, climb_speed(tuning), per_tick(accel))
    }

    /// The burst that a press for a climb begins with. `jump` is how fast its legs throw it up.
    pub(crate) fn vault(&mut self, jump: Fp, tuning: &Tuning, event: &mut impl FnMut(EventKind)) {
        self.vault_ticks = ticks(tuning.vault_time).max(1);
        self.vault_rest = ticks(tuning.vault_rest);
        self.climb_wait = self.vault_ticks;
        (self.climbing, self.flung) = (true, true);
        self.landing_ticks = 0;
        self.velocity.y = self.velocity.y.max(mul(jump, tuning.vault_speed / 100));
        event(EventKind::Vaulted);
        self.spend(tuning.vault_cost, tuning, event);
    }

    /// What is left of a dash or a climb goes soon, up to where gravity makes short work of it.
    fn bleed_off(&mut self, tuning: &Tuning) {
        let (up, down) = (tuning.jump_speed / 2, -tuning.fall_speed);
        let vertical = self.velocity.y;
        self.flung &= vertical > up || vertical < down;
        if self.flung && !self.climbs() && self.quick_ticks == 0 {
            let rate = if self.coasting { tuning.burn_coast_brake } else { tuning.quick_brake };
            self.velocity.y = approach(vertical, vertical.clamp(down, up), per_tick(rate));
        }
    }

    /// A dash that pointed up or down goes the same way along the ground.
    fn keep_level(&mut self) {
        let flat = self.quick_direction.normalized();
        self.quick_direction = if flat == Vec2Fp::ZERO { forward(self.aim_yaw) } else { flat };
        self.quick_rise = Fp::ZERO;
    }

    /// Takes energy. The last of the tank always buys something, and then the thrusters lock.
    fn spend(&mut self, amount: Fp, tuning: &Tuning, event: &mut impl FnMut(EventKind)) {
        if amount <= 0 {
            return;
        }
        self.regen_wait = ticks(tuning.regen_delay).max(1);
        self.energy = (self.energy - amount).max(Fp::ZERO);
        if self.energy == 0 && !self.burnout {
            self.burnout = true;
            self.hovering = false;
            event(EventKind::Burnout);
        }
    }

    /// Takes energy for a lunge, which never empties the tank all the way: there is always a little left to get away with.
    pub(crate) fn pay(&mut self, amount: Fp, tuning: &Tuning) {
        if amount > 0 {
            self.regen_wait = ticks(tuning.regen_delay).max(1);
            self.energy = (self.energy - amount).max(Fp::ONE.min(self.energy));
        }
    }

    fn refill(&mut self, tuning: &Tuning, moving: bool, in_space: bool, event: &mut impl FnMut(EventKind)) {
        if self.regen_wait == 0 {
            let rate = if self.gliding {
                // Never less than flying gives, which is much where nothing pulls.
                tuning.glide_regen.max(if in_space { tuning.space_regen } else { tuning.regen_air })
            } else if !self.grounded && in_space {
                tuning.space_regen
            } else if !self.grounded {
                let boosts = tuning.dash_holds > 0 && self.boosting && moving && !self.burnout;
                let takes = if boosts { tuning.air_boost_drain } else { Fp::ZERO };
                (tuning.regen_air - takes).max(Fp::ZERO)
            } else if self.boosting && moving && !self.burnout {
                tuning.regen_boost
            } else {
                tuning.regen_ground
            };
            self.energy += per_tick(rate);
        }
        // Also when the tank was just made smaller.
        self.energy = self.energy.min(tuning.energy_max);
        if self.burnout && self.energy > 0 && self.energy >= mul(tuning.energy_max, tuning.burnout_until / 100) {
            self.burnout = false;
            event(EventKind::Recovered);
        }
    }
}

/// The way `yaw` looks along the ground.
pub fn forward(yaw: u16) -> Vec2Fp {
    let (cos, sin) = cos_sin(yaw);
    Vec2Fp::new(-sin, -cos)
}

/// The way a yaw and pitch look.
pub fn look(yaw: u16, pitch: i16) -> Vec3Fp {
    let (level, rise) = cos_sin(pitch as u16);
    Vec3Fp::up(rise).with_flat(forward(yaw).scaled(level))
}

/// The way a dash goes that is asked for with this stick and this view, of length 1, where there is ground. Forward goes
/// where it looks and back goes straight away from there, but to the side it stays level. With the stick let go it goes
/// forward. On the ground nothing goes down into it, and back goes along it: it only leaves the ground forward.
pub(crate) fn dash_toward(input: Input, grounded: bool, tuning: &Tuning) -> Vec3Fp {
    let stands = (input.move_right, input.move_forward) == (0, 0);
    let input = if stands { Input { move_forward: 127, ..input } } else { input };
    let level = stick_direction(input).normalized();
    let part = |value: i8| Fp::from_num(value.max(-127)) / 127;
    let ahead = look(input.yaw, tilt(input.pitch, tuning)).scaled(part(input.move_forward));
    if ahead.y == 0 || grounded && (ahead.y < 0 || input.move_forward < 0) {
        return Vec3Fp::ZERO.with_flat(level);
    }
    let side = stick_direction(Input { move_forward: 0, ..input });
    ahead.with_flat(ahead.flat() + side).normalized()
}

/// How far up or down a dash goes for a view that is so far up or down. Small angles are level, since whoever fights
/// nearly always looks a little up or down, and from there it soon catches up with the view.
fn tilt(pitch: i16, tuning: &Tuning) -> i16 {
    /// Straight up.
    const UP: i32 = 0x4000;
    let least = degrees(tuning.dash_level);
    let far = i32::from(pitch).abs().min(UP);
    let far = if far <= least || least >= UP { 0 } else { far.min((far - least) * 2) };
    (far * i32::from(pitch).signum()) as i16
}

/// How fast its thrusters lift it at most.
fn climb_speed(tuning: &Tuning) -> Fp {
    if tuning.dash_holds > 0 { mul(tuning.climb_speed, tuning.rise_speed / 100) } else { tuning.climb_speed }
}

/// The stick turned to the world, no longer than 1.
pub(crate) fn stick_direction(input: Input) -> Vec2Fp {
    let part = |value: i8| Fp::from_bits(i32::from(value.max(-127)) * 65_536 / 127);
    let ahead = forward(input.yaw);
    let right = Vec2Fp::new(-ahead.z, ahead.x);
    let stick = right.scaled(part(input.move_right)) + ahead.scaled(part(input.move_forward));
    if stick.length() > Fp::ONE { stick.normalized() } else { stick }
}
