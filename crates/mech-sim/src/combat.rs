//! Locking on, shooting, what is in flight, and what it does when it arrives.

use crate::blade::Blade;
use crate::body;
use crate::cores::{Core, CoreKind};
use crate::loadout::{Rig, Slot};
use crate::math::{
    Fp, FpWide, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, radians_per_tick, sqrt_wide, ticks, wide_mul, yaw_of,
};
use crate::mech::{self, Input, Mech, Mount, Part, look};
use crate::moving::Moving;
use crate::nerve::Nerve;
use crate::props::Ground;
use crate::tuning::Tuning;
use crate::units::{Size, Unit};
use crate::world::{EventKind, World};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Weapon {
    /// One fast, heavy bolt.
    Cannon,
    /// Homes on what was locked when it was launched.
    Missile,
    /// Gathers, and then one heavy bolt of it goes off and bursts where it lands.
    Plasma,
    /// A stream of heavy rounds for as long as it is held and the drum lasts. Each leaves a casing.
    Rotary,
    /// One great shell, which bursts. It leaves a casing.
    Shell,
    /// Charges, and then burns everything along a line for as long as it is held. Nothing of it is
    /// ever in flight: see [`crate::Beam`].
    Beam,
    /// Many heavy slugs at once, which spread. Brutal close by.
    Scatter,
    /// A long volley of rockets that go straight.
    Rocket,
    /// Shells that fall from high up on places that were marked before: see [`crate::Marked`].
    Mortar,
    /// A shell that opens in the air over its target and rains bomblets.
    Cluster,
    /// One of those, falling.
    Bomblet,
    /// Charges, and then drives one slug through everything on a line.
    Rail,
    /// Lightning that jumps from one enemy to the next.
    Arc,
    /// Beams side by side that open like a fan, and close again.
    Fan,
    /// A pack of small jets, and the bolts that they fire.
    Drone,
    /// A shield that swallows shots, and the wave that it throws back.
    Ward,
    /// One of the many that a reprisal lets go. No gun fires it.
    Spear,
    /// The blade that every mech carries. It is never in a slot: see [`crate::Blade`].
    Blade,
    /// Wound up for as long as it is held, and then a beam as wide as a mech until all of that has burnt.
    Coil,
    /// Two hammers on springs that a mech leaps at somebody with.
    Hammer,
    /// Lightning from cables, at everybody near and all round: see [`World::sting`].
    Sting,
    /// A cut that flies on, wide and thin: see [`World::carve`].
    Crescent,
    /// A spear on a line: see [`World::throw_harpoon`].
    Harpoon,
    /// A lamp that hangs in the air and is taken for its mech: see [`World::send_lamp`].
    Lure,
    /// Needles that open as a fan round their target and close in: see [`World::bristle`].
    Quill,
    /// A sword in both hands, and the split in the ground that runs on from one of its blows: see [`World::wield`].
    Greatsword,
    /// Nothing at all, for a place that a ready-made mech leaves empty.
    Bare,
    /// A shield that is held up in front, takes most of a hit, and breaks if it takes too much: see [`World::hold_guard`].
    Guard,
    /// One of two guns that burn in short bursts, and as one when both are pulled: see [`World::fire_twins`].
    Twin,
    /// A thin beam that is there at once and goes through everybody on its line: see [`World::fire_rifle`].
    Rifle,
    /// A blast wider than a mech is tall, let go once it has charged: see [`World::fire_swell`].
    Swell,
    /// No weapon, but what the other trigger does for one: its mech braces for it, see [`World::brace`].
    Brace,
    /// Two rotary cannons on one trigger, faster the hotter they get. Their rounds are [`Weapon::Rotary`]: see [`World::pour`].
    Downpour,
    /// One slug for each pull of the trigger, from a magazine that holds a few: see [`crate::slug`].
    Slug,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projectile {
    /// Never used twice in one game.
    pub id: u32,
    pub weapon: Weapon,
    /// Which of its owner's weapons it came from, by [`Slot::mount`].
    pub mount: u8,
    /// Whose it is, by [`World::unit`].
    pub owner: u8,
    /// What it still homes on.
    pub target: Option<u8>,
    /// The flare it goes after instead.
    pub decoy: Option<u32>,
    /// A missile on its last stretch, which can hardly turn any more. This is the time to dodge.
    pub committed: bool,
    pub position: Vec3Fp,
    pub velocity: Vec3Fp,
    /// Ticks in flight.
    pub age: u16,
    /// The age it goes off at by itself, if that was set when it was fired. 0 is none.
    pub fuse: u16,
    /// Damage on top of its weapon's, for what a shield throws back and for the speed of whoever fired it.
    pub power: Fp,
    /// Which full mechs it has only just missed, a bit for each.
    pub passed: u32,
    /// Which way the edge of a crescent runs: see [`Projectile::edge`].
    pub upright: bool,
    /// Where in its fan a needle belongs, seen from the middle of that.
    pub off: Vec3Fp,
}

impl Weapon {
    /// Half its width, which counts toward touching a mech.
    pub fn radius(self) -> Fp {
        match self {
            Self::Cannon
            | Self::Missile
            | Self::Rotary
            | Self::Shell
            | Self::Scatter
            | Self::Rocket
            | Self::Bomblet
            | Self::Fan
            | Self::Drone
            | Self::Sting
            | Self::Lure
            | Self::Bare
            | Self::Guard
            | Self::Brace
            | Self::Downpour
            | Self::Slug => Fp::ONE,
            Self::Coil => fp_int(6),
            Self::Greatsword => fp_int(7),
            Self::Ward => fp_int(10),
            Self::Cluster
            | Self::Rail
            | Self::Rifle
            | Self::Arc
            | Self::Hammer
            | Self::Spear
            | Self::Crescent
            | Self::Harpoon
            | Self::Quill => fp_int(2),
            // These have a number of their own: see [`World::half_width`] and swath.rs.
            Self::Swell | Self::Plasma | Self::Beam | Self::Mortar | Self::Blade => fp_int(3),
            // Both together are wider: see [`crate::JOINED`].
            Self::Twin => fp_int(2),
        }
    }

    /// How far off its target may be for it to be worth firing.
    pub(crate) fn range(self) -> Fp {
        match self {
            Self::Scatter => fp_int(120),
            Self::Hammer => fp_int(160),
            Self::Sting => fp_int(130),
            Self::Arc => fp_int(260),
            Self::Crescent => fp_int(230),
            Self::Harpoon => fp_int(240),
            Self::Lure => fp_int(350),
            Self::Quill => fp_int(330),
            Self::Greatsword => fp_int(180),
            Self::Fan => fp_int(300),
            Self::Rocket | Self::Spear => fp_int(420),
            Self::Plasma => fp_int(600),
            Self::Ward => fp_int(450),
            Self::Bare | Self::Brace => Fp::ZERO,
            Self::Rifle => fp_int(850),
            Self::Swell => fp_int(650),
            Self::Rotary | Self::Downpour | Self::Drone => fp_int(600),
            Self::Mortar => fp_int(700),
            Self::Beam | Self::Twin => fp_int(800),
            Self::Coil => fp_int(1000),
            // As far as a lunge goes.
            Self::Blade => fp_int(130),
            Self::Cannon
            | Self::Missile
            | Self::Shell
            | Self::Slug
            | Self::Rail
            | Self::Cluster
            | Self::Bomblet
            | Self::Guard => Fp::MAX,
        }
    }

    /// How much of its damage it does to guns, generators and whatever else is built into a place. A shot that says when it
    /// comes hits a mech hard, because it can be dodged. What stands there can't dodge it, so that part doesn't count.
    fn on_what_is_built(self, own: &Tuning) -> Fp {
        match self {
            // It burns through them.
            Self::Plasma => own.plasma_melts / 100,
            Self::Cannon | Self::Scatter | Self::Rocket => Fp::lit("0.85"),
            Self::Shell | Self::Slug | Self::Rotary | Self::Downpour => Fp::lit("0.7"),
            _ => Fp::ONE,
        }
    }

    fn life(self, tuning: &Tuning) -> u16 {
        match self {
            Self::Cannon => 90,
            Self::Missile => ticks(tuning.missile_life),
            Self::Plasma => 150,
            Self::Rotary | Self::Downpour | Self::Slug => 120,
            Self::Shell => 180,
            Self::Beam
            | Self::Coil
            | Self::Rail
            | Self::Arc
            | Self::Fan
            | Self::Hammer
            | Self::Blade
            | Self::Sting
            | Self::Twin
            | Self::Lure
            | Self::Bare
            | Self::Guard
            | Self::Rifle
            | Self::Swell
            | Self::Brace => 0,
            Self::Drone => 60,
            // That is up to its fuse.
            Self::Crescent | Self::Harpoon | Self::Quill | Self::Greatsword => u16::MAX,
            Self::Ward | Self::Spear => 180,
            Self::Scatter => 26,
            Self::Rocket => 150,
            Self::Mortar | Self::Cluster | Self::Bomblet => 240,
        }
    }

    /// Whether its shots are lumps of metal, which can be knocked out of the air. Light and plasma go on through.
    pub(crate) fn is_metal(self) -> bool {
        matches!(
            self,
            Self::Missile
                | Self::Rocket
                | Self::Shell
                | Self::Cluster
                | Self::Bomblet
                | Self::Mortar
                | Self::Harpoon
                | Self::Quill
        )
    }

    pub(crate) fn blow(self, tuning: &Tuning) -> Blow {
        let (damage, impact, push, blast) = match self {
            Self::Cannon => (tuning.cannon_damage, tuning.cannon_impact, tuning.cannon_push, Fp::ZERO),
            Self::Missile => (tuning.missile_damage, tuning.missile_impact, tuning.missile_push, tuning.missile_blast),
            Self::Plasma => (tuning.plasma_damage, tuning.plasma_impact, tuning.plasma_push, tuning.plasma_blast),
            Self::Rotary | Self::Downpour => (tuning.rotary_damage, tuning.rotary_impact, tuning.rotary_push, Fp::ZERO),
            Self::Shell | Self::Slug => (tuning.shell_damage, tuning.shell_impact, tuning.shell_push, tuning.shell_blast),
            Self::Beam => (tuning.beam_damage, tuning.beam_impact, tuning.beam_push, Fp::ZERO),
            Self::Coil => (tuning.coil_damage, tuning.coil_impact, tuning.coil_push, Fp::ZERO),
            Self::Twin => (tuning.twin_damage, tuning.twin_impact, tuning.twin_push, Fp::ZERO),
            Self::Sting => (tuning.sting_damage, tuning.sting_impact, Fp::ZERO, Fp::ZERO),
            Self::Crescent => (tuning.crescent_damage, tuning.crescent_impact, tuning.crescent_push, Fp::ZERO),
            Self::Harpoon => (tuning.harpoon_damage, tuning.harpoon_impact, Fp::ZERO, Fp::ZERO),
            Self::Lure => (tuning.lure_damage, tuning.lure_impact, tuning.lure_push, tuning.lure_blast),
            Self::Quill => (tuning.quill_damage, tuning.quill_impact, tuning.quill_push, Fp::ZERO),
            Self::Greatsword => (tuning.sword_rift, tuning.sword_impact / 2, tuning.sword_push / 2, Fp::ZERO),
            Self::Hammer => (tuning.hammer_damage, tuning.hammer_impact, tuning.hammer_push, Fp::ZERO),
            Self::Scatter => (tuning.scatter_damage, tuning.scatter_impact, tuning.scatter_push, Fp::ZERO),
            Self::Rocket => (tuning.volley_damage, tuning.volley_impact, tuning.volley_push, tuning.volley_blast),
            Self::Mortar => (tuning.mortar_damage, tuning.mortar_impact, tuning.mortar_push, tuning.mortar_blast),
            Self::Rail => (tuning.rail_damage, tuning.rail_impact, tuning.rail_push, Fp::ZERO),
            Self::Arc => (tuning.arc_damage, tuning.arc_impact, Fp::ZERO, Fp::ZERO),
            Self::Fan => (tuning.fan_damage, tuning.fan_impact, tuning.fan_push, Fp::ZERO),
            Self::Drone => (tuning.drone_damage, tuning.drone_impact, Fp::ZERO, Fp::ZERO),
            Self::Ward => (tuning.ward_least, tuning.ward_impact, tuning.ward_push, Fp::ZERO),
            Self::Spear => (tuning.reprisal_damage, tuning.reprisal_impact, tuning.reprisal_push, tuning.reprisal_blast),
            Self::Blade => (tuning.lunge_damage, tuning.lunge_impact, tuning.lunge_push, Fp::ZERO),
            // The whole shell, on somebody who was in its way.
            Self::Cluster => (tuning.cluster_damage * 2, tuning.cluster_impact * 2, tuning.cluster_push * 2, Fp::ZERO),
            Self::Bomblet => (tuning.cluster_damage, tuning.cluster_impact, tuning.cluster_push, tuning.cluster_blast),
            Self::Rifle => (tuning.rifle_damage, tuning.rifle_impact, tuning.rifle_push, Fp::ZERO),
            Self::Swell => (tuning.swell_damage, tuning.swell_impact, tuning.swell_push, Fp::ZERO),
            Self::Bare | Self::Guard | Self::Brace => (Fp::ZERO, Fp::ZERO, Fp::ZERO, Fp::ZERO),
        };
        Blow { damage, impact, push, blast }
    }
}

/// What a projectile does to what it strikes.
pub(crate) struct Blow {
    pub damage: Fp,
    pub impact: Fp,
    pub push: Fp,
    /// How far a burst reaches.
    pub blast: Fp,
}

/// The fitting that shows [`World::meeting_point`].
pub(crate) const RANGE_FINDER: &str = "range_finder";

/// How far ahead a shot with no lock looks for something to converge on.
const SIGHT: Fp = fp_int(900);
/// The chase camera's height over the feet: the middle of the screen looks along a line from here.
const EYE: Fp = fp_int(20);

/// Hits don't push a mech past this speed.
const FASTEST_THROW: Fp = fp_int(400);
/// The cosine of how far off its line a missile may be and still commit to it: 14 degrees.
const LINED_UP: Fp = Fp::lit("0.97");
/// Damage of more than this is meant to end whatever it hits, so nothing makes it any less or more.
pub(crate) const ENDS: Fp = fp_int(15_000);
/// How fast a bomblet falls faster.
const BOMBLET_FALL: Fp = fp_int(130);
/// Nothing in flight goes higher than this.
const TOO_HIGH: Fp = fp_int(3_000);

/// Which mechs pressed a button in this tick that they didn't hold in the one before: to go on to the next
/// target, to move their gates, to spend their cores, to draw their blades or put them away, to let go of a
/// reprisal.
pub(crate) struct Presses {
    pub switches: Vec<bool>,
    pub gates: Vec<bool>,
    pub cores: Vec<bool>,
    pub reprisals: Vec<bool>,
    pub blades: Vec<bool>,
}

impl World {
    /// Everything about a step that isn't a mech moving by itself. `before` is where each was.
    pub(crate) fn fight(&mut self, inputs: &[Input], presses: &Presses, before: &[Vec3Fp]) {
        self.push_apart();
        self.run_nerve(&presses.reprisals);
        for (index, input) in inputs.iter().enumerate() {
            self.wear_off(index);
            if self.mechs[index].alive() {
                self.keep_the_vow(index);
                self.turn_at_half(index);
                self.work_visor(index);
                self.lock_on(index, presses.switches[index]);
                if self.mechs[index].grab.busy() {
                    // Its hands are full, or it is in somebody else's.
                    continue;
                }
                self.run_core(index, presses.cores[index]);
                self.run_blade(index, presses.blades[index], *input, before);
                if self.mechs[index].blade.open() {
                    self.mechs[index].line = None;
                    self.mend_guards(index);
                    continue;
                }
                let buttons = input.buttons.with(self.all_triggers(index));
                self.shoot(index, Input { buttons, ..*input });
                if self.mechs[index].loadout.has_chest_guns() {
                    let mech = &self.mechs[index];
                    let opens = mech.runs(CoreKind::Broadside) && !mech.gates_open();
                    self.fire_chest(index, presses.gates[index] || opens);
                }
            }
        }
        self.drop_shells();
        self.fly_drones();
        self.flare_up();
        self.fly(before);
        self.cut_out_of_the_air();
    }

    /// The numbers of the weapon this came from.
    pub(crate) fn maker(&self, projectile: &Projectile) -> &Tuning {
        match (self.rigs.get(usize::from(projectile.owner)), &self.battle) {
            (None, Some(battle)) => battle.arms_of(usize::from(projectile.owner) - self.mechs.len()),
            _ => &self.rigs[usize::from(projectile.owner)].weapons[usize::from(projectile.mount)],
        }
    }

    /// Half the width of something in flight, which counts toward touching a mech.
    pub fn half_width(&self, projectile: &Projectile) -> Fp {
        match projectile.weapon {
            Weapon::Plasma => self.maker(projectile).plasma_size,
            weapon => weapon.radius(),
        }
    }

    /// What it does to whatever it strikes.
    pub(crate) fn blow_of(&self, projectile: &Projectile) -> Blow {
        let blow = projectile.weapon.blow(self.maker(projectile));
        let blast = self.arena.blast_reach(blow.blast, &self.tuning);
        Blow { damage: blow.damage + projectile.power, impact: blow.impact + projectile.power / 10, blast, ..blow }
    }

    /// Two mechs can't stand in the same place. The lighter one gives way more.
    fn push_apart(&mut self) {
        let (mut smashed, mut met) = (Vec::new(), Vec::new());
        for second in 1..self.mechs.len() {
            let (front, back) = self.mechs.split_at_mut(second);
            let b = &mut back[0];
            for (first, a) in front.iter_mut().enumerate() {
                let (rig_a, rig_b) = (&self.rigs[first], &self.rigs[second]);
                let gap = b.position.flat() - a.position.flat();
                let reach = mech::RADIUS * 2;
                let level = (a.position.y - b.position.y).abs() < mech::HEIGHT;
                // Those are where they are for a reason.
                let bound = a.grab.hangs() || b.grab.hangs() || a.grab.busy() && b.grab.busy();
                if !(a.alive() && b.alive() && !bound && level && gap.length_squared() < wide_mul(reach, reach)) {
                    continue;
                }
                let apart = if gap == Vec2Fp::ZERO { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { gap.normalized() };
                let weight = rig_a.weight + rig_b.weight;
                let (gives_a, gives_b) = (rig_b.weight / weight, rig_a.weight / weight);
                let inside = reach - gap.length();
                a.position = a.position.with_flat(a.position.flat() - apart.scaled(mul(inside, gives_a)));
                b.position = b.position.with_flat(b.position.flat() + apart.scaled(mul(inside, gives_b)));
                // They share the speed they met with.
                let closing = (a.velocity.flat() - b.velocity.flat()).dot(apart);
                if closing > 0 {
                    met.push((first, second, closing, apart));
                    a.velocity = a.velocity.with_flat(a.velocity.flat() - apart.scaled(mul(closing, gives_a)));
                    b.velocity = b.velocity.with_flat(b.velocity.flat() + apart.scaled(mul(closing, gives_b)));
                }
                for (index, mech) in [(first, a), (second, &mut *b)] {
                    let mut ground = Ground::new(&self.arena, &mut self.props, &self.tuning, Size::MECH);
                    let step_height = self.rigs[index].body.step_height;
                    body::settle(&mut ground, &mut mech.position, &mut mech.velocity, step_height);
                    smashed.extend(ground.smashed.into_iter().map(|(prop, way)| (prop, way, index)));
                }
            }
        }
        for (prop, way, by) in smashed {
            self.break_prop(prop, way, by);
        }
        for (first, second, closing, apart) in met {
            if !self.grab(first, second, closing, apart) {
                self.ram(first, second, closing, apart);
            }
        }
    }

    /// Whether nobody comes back any more.
    fn is_decided(&self) -> bool {
        self.battle.as_ref().is_some_and(|battle| battle.winner.is_some())
    }

    fn wear_off(&mut self, index: usize) {
        // An ace doesn't come back in what they were beaten in.
        let returns = if self.mechs[index].down_ticks == 1 && !self.is_decided() { self.replacement(index) } else { None };
        let fumbles = self.fumbles(index);
        let sooner = 1 + u16::from(index == 0 && self.is_cornered());
        let mech = &mut self.mechs[index];
        let tuning = &self.rigs[index].body;
        if mech.down_ticks > 0 {
            // Once a battle is decided, nobody comes back.
            if self.battle.as_ref().is_some_and(|battle| battle.winner.is_some()) {
                return;
            }
            mech.down_ticks -= 1;
            if mech.down_ticks == 0 {
                let (at, yaw) = self.battle.as_ref().map_or(self.arena.spawns[index % 2], |battle| battle.starts[index]);
                let fresh = Mech::with_loadout(at, yaw, &self.tuning, returns.map_or(mech.loadout, |(made, _)| made));
                // What its pilot has been through isn't lost with it.
                let nerve = Nerve { charge: mech.nerve.charge, ..Nerve::default() };
                *mech = Mech { kills: mech.kills, held: mech.held, nerve, ..fresh };
                if let Some((_, ace)) = returns {
                    self.rigs[index] = self.rig(index);
                    if ace {
                        self.drop_in(index);
                    }
                }
                self.arrive(index, yaw);
                self.tell(index, EventKind::Respawned);
            }
            return;
        }
        mech.stagger_ticks = mech.stagger_ticks.saturating_sub(1);
        for mount in &mut mech.weapons {
            mount.wait = mount.wait.saturating_sub(if fumbles { 0 } else { sooner });
            mount.next = mount.next.saturating_sub(1);
        }
        mech.forget_lost_guns();
        mech.impact = (mech.impact - per_tick(tuning.stagger_fade)).max(Fp::ZERO);
        // Also when the most was just made smaller.
        mech.armor = mech.armor.min(tuning.armor_max);
    }

    /// How well `index` can lock on to `target`: the cosine of its angle off the view. Nothing if it can't.
    fn sees(&self, index: usize, target: usize, cone: Fp) -> Option<Fp> {
        self.sees_to(index, target, cone, self.rigs[index].body.lock_range)
    }

    /// The same from up to `range` away.
    pub(crate) fn sees_to(&self, index: usize, target: usize, cone: Fp, range: Fp) -> Option<Fp> {
        let (mech, other) = (&self.mechs[index], self.unit(target));
        if other.side == self.side(index) || !other.alive {
            return None;
        }
        let eye = mech.position + Vec3Fp::up(EYE);
        let way = other.middle() - eye;
        if way.length_squared() > wide_mul(range, range) {
            return None;
        }
        let (edge, _) = cos_sin(degrees(cone.min(fp_int(90))) as u16);
        let on = way.normalized().dot(look(mech.aim_yaw, mech.aim_pitch));
        let sees = || self.in_sight(mech.middle(), other.middle()) && self.is_within_reach_of(mech.position, target);
        (on >= edge && sees()).then_some(on)
    }

    /// Everybody that `index` can lock on to, and the cosines of their angles off the view.
    pub(crate) fn seen_in(&self, index: usize, cone: Fp) -> impl Iterator<Item = (Fp, usize)> {
        (0..self.crowd()).filter_map(move |target| Some((self.sees(index, target, cone)?, target)))
    }

    /// Builds a lock on what is nearest the middle of the view. One that was made is held a
    /// little outside the cone, for as long as nobody else is inside it, and through a moment out
    /// of sight. `switch` goes on to the next one.
    fn lock_on(&mut self, index: usize, switch: bool) {
        /// A light mech is locked this many times sooner.
        const SOONER: i32 = 3;
        let tuning = self.rigs[index].body;
        // Whom a move that was decided on goes for is held through all of it.
        let commit = self.mechs[index].commit;
        if let Some(target) = commit.target.filter(|target| commit.under_way() && self.unit(usize::from(*target)).alive) {
            let mech = &mut self.mechs[index];
            (mech.lock_target, mech.lock, mech.locked) = (Some(target), Fp::ONE, true);
            return;
        }
        let step = Fp::ONE / i32::from(ticks(tuning.lock_time).max(1));
        let current = self.mechs[index].lock_target;
        let nearest = || {
            // A full mech counts as nearer the middle than a light one.
            let seen = self
                .seen_in(index, tuning.lock_cone)
                .map(|(on, target)| (if self.is_mech(target) { on } else { Fp::ONE - (Fp::ONE - on) * 3 }, target));
            // The first of two that are equally near.
            seen.max_by_key(|&(on, target)| (on, std::cmp::Reverse(target))).map(|(_, target)| target as u8)
        };
        let held = current.filter(|&target| self.sees(index, usize::from(target), tuning.lock_cone * 2).is_some());
        let target = match held {
            Some(held) if switch => {
                // To the right, and round again from the left.
                let toward = |target: usize| yaw_of((self.unit(target).position - self.mechs[index].position).flat());
                let from = toward(usize::from(held));
                let others = self.seen_in(index, tuning.lock_cone * 2).filter(|(_, target)| *target != usize::from(held));
                others
                    .min_by_key(|&(_, target)| (from.wrapping_sub(toward(target)), target))
                    .map_or(Some(held), |(_, to)| Some(to as u8))
            }
            Some(held) if self.sees(index, usize::from(held), tuning.lock_cone).is_some() => Some(held),
            _ => nearest().or(held),
        };
        let light = target.is_some_and(|target| !self.is_mech(usize::from(target)));
        let step = if light { step * SOONER } else { step };
        let gone = current.is_some_and(|target| !self.unit(usize::from(target)).alive);
        let mech = &mut self.mechs[index];
        if gone || (target.is_some() && target != current) {
            (mech.lock, mech.locked) = (Fp::ZERO, false);
            mech.lock_target = target;
        }
        let Some(target) = target else {
            mech.lock = (mech.lock - step).max(Fp::ZERO);
            if mech.lock == 0 {
                (mech.lock_target, mech.locked) = (None, false);
            }
            return;
        };
        // Thrown about too much by its own dash, it loses hold of it.
        if mech.sway > Fp::lit("0.5") {
            mech.lock = (mech.lock - step).max(Fp::ZERO);
            mech.locked &= mech.lock > 0;
            return;
        }
        mech.lock = (mech.lock + step).min(Fp::ONE);
        if mech.lock == Fp::ONE && !mech.locked {
            mech.locked = true;
            self.tell(index, EventKind::LockedOn { target: usize::from(target) });
        }
    }

    fn shoot(&mut self, index: usize, input: Input) {
        let input = if index == 0 { self.great_shot(input) } else { input };
        let input = if index == 0 { self.at_the_cannon(input) } else { input };
        self.cool(index);
        self.mend_guards(index);
        if self.mechs[index].stagger_ticks > 0 {
            self.drop_blows(index);
            return;
        }
        self.lower_sights(index);
        if self.draws(index) {
            return;
        }
        for slot in Slot::MOUNTS {
            if self.mechs[index].has_lost(slot) {
                continue;
            }
            let pulled = input.buttons.has(slot.button()) && !self.behind_a_guard(index, slot);
            match self.mechs[index].loadout.weapon(slot) {
                // The two ways one weapon fires share its barrel.
                Weapon::Cannon => self.fire_cannon(index, slot, pulled && self.mechs[index].beam.is_none()),
                Weapon::Beam => self.fire_beam(index, slot, pulled),
                Weapon::Coil => self.fire_coil(index, slot, pulled),
                Weapon::Hammer => self.swing_hammers(index, slot, pulled),
                Weapon::Sting => self.sting(index, slot, pulled),
                Weapon::Crescent => self.carve(index, slot, pulled),
                Weapon::Harpoon => self.throw_harpoon(index, slot, pulled),
                Weapon::Quill => self.bristle(index, slot, pulled),
                Weapon::Greatsword => self.wield(index, slot, pulled),
                // One speaks for both.
                Weapon::Twin if slot == self.mechs[index].first_twin() => {
                    self.fire_twins(index, [Slot::RightHand, Slot::LeftHand].map(|hand| input.buttons.has(hand.button())));
                }
                Weapon::Twin => {}
                Weapon::Downpour => self.pour(index, slot, pulled),
                Weapon::Slug => self.fire_slugs(index, slot, pulled),
                Weapon::Lure => {
                    let reload = self.rigs[index].weapons[slot.mount()].lure_reload;
                    self.burst_of(index, slot, pulled, Fp::ONE, reload, Self::send_lamp);
                }
                Weapon::Rail => self.fire_rail(index, slot, pulled),
                Weapon::Arc => self.fire_arc(index, slot, pulled),
                Weapon::Fan => self.fire_fan(index, slot, pulled),
                Weapon::Missile => {
                    let count = self.rigs[index].weapons[slot.mount()].missile_count;
                    let reload = self.rigs[index].weapons[slot.mount()].missile_reload;
                    let racks = self.mechs[index].loadout.weapon(Slot::RightHand) == Weapon::Downpour;
                    let launch = if racks { Self::launch_from_racks } else { Self::launch_missile };
                    self.burst_of(index, slot, pulled, count, reload, launch);
                }
                Weapon::Plasma => self.fire_plasma(index, slot, pulled),
                Weapon::Drone => {
                    let count = self.rigs[index].weapons[slot.mount()].drone_count;
                    let reload = self.rigs[index].weapons[slot.mount()].drone_reload;
                    self.burst_of(index, slot, pulled, count, reload, Self::launch_drone);
                }
                Weapon::Ward => self.hold_ward(index, slot, pulled),
                Weapon::Blade | Weapon::Bare => {}
                Weapon::Guard => self.hold_guard(index, slot, pulled),
                Weapon::Rifle => self.fire_rifle(index, slot, pulled),
                Weapon::Swell => self.fire_swell(index, slot, pulled),
                Weapon::Brace => self.brace(index, slot, pulled),
                Weapon::Rotary => self.fire_rotary(index, slot, pulled && self.mechs[index].beam.is_none()),
                Weapon::Shell => self.fire_shells(index, slot, pulled),
                Weapon::Scatter => {
                    if self.wound_up(index, slot, pulled, EventKind::Primed { mount: slot.mount() as u8 }) {
                        self.launch_slugs(index, slot);
                    }
                }
                Weapon::Rocket => self.fire_rockets(index, slot, pulled),
                Weapon::Mortar => {
                    let count = self.rigs[index].weapons[slot.mount()].mortar_count;
                    let reload = self.rigs[index].weapons[slot.mount()].mortar_reload;
                    self.burst_of(index, slot, pulled, count, reload, Self::mark_for_a_shell);
                }
                // Nothing that a mech is built with.
                Weapon::Spear => {}
                Weapon::Cluster | Weapon::Bomblet => {
                    let reload = self.rigs[index].weapons[slot.mount()].cluster_reload;
                    self.burst_of(index, slot, pulled, Fp::ONE, reload, Self::launch_cluster);
                }
            }
        }
    }

    /// Glows, flashes and then fires once.
    fn fire_cannon(&mut self, index: usize, slot: Slot, pulled: bool) {
        if self.wound_up(index, slot, pulled, EventKind::CannonWindup) {
            let tuning = self.rigs[index].weapons[slot.mount()];
            self.fire_sighted(index, slot, tuning.cannon_speed, tuning.cannon_recoil);
        }
    }

    /// Gathers, and then lets all of it go at once.
    fn fire_plasma(&mut self, index: usize, slot: Slot, pulled: bool) {
        if self.wound_up(index, slot, pulled, EventKind::PlasmaWindup) {
            let tuning = self.rigs[index].weapons[slot.mount()];
            self.fire_sighted(index, slot, tuning.plasma_speed, tuning.plasma_recoil);
        }
    }

    /// Its barrels go off one after another, each after a glow and a flash of its own.
    fn fire_shells(&mut self, index: usize, slot: Slot, pulled: bool) {
        let at = slot.mount();
        if pulled && self.mechs[index].weapons[at].wait == 0 {
            self.mechs[index].weapons[at].left = self.rigs[index].weapons[at].shell_count.to_num();
        }
        if self.wound_up(index, slot, pulled, EventKind::Primed { mount: at as u8 }) {
            self.launch_shell(index, slot);
        }
    }

    /// Spins up, and then fires for as long as it is held. Let go early, and what is left in the
    /// drum is lost.
    fn fire_rotary(&mut self, index: usize, slot: Slot, held: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if held && mount.wait == 0 {
            mount.wait = ticks(tuning.rotary_reload).max(1);
            mount.windup = ticks(tuning.rotary_windup);
            mount.left = tuning.rotary_rounds.to_num();
            mount.next = 0;
        }
        if !held {
            (mount.windup, mount.left) = (0, 0);
        }
        if mount.windup > 0 {
            mount.windup -= 1;
            return;
        }
        if mount.left == 0 {
            return;
        }
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        self.stream(index, slot.mount(), from);
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if mount.next > 0 {
            return;
        }
        mount.left -= 1;
        mount.next = ticks(tuning.rotary_gap).max(1);
        self.fire_loosely(index, slot.mount(), from);
    }

    /// A round from a rotary cannon.
    pub(crate) fn fire_loosely(&mut self, index: usize, mount: usize, from: Vec3Fp) {
        let tuning = self.rigs[index].weapons[mount];
        // By its number: one round goes near the last one, and so the stream sways.
        let dice = self.next_id.wrapping_mul(2_654_435_769);
        let way = stray(self.mechs[index].sights[mount], tuning.rotary_spread, dice);
        self.send_off(index, Weapon::Rotary, mount as u8, from, way.scaled(tuning.rotary_speed));
        self.kick(index, way, tuning.rotary_recoil);
    }

    fn launch_shell(&mut self, index: usize, slot: Slot) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        mount.left = mount.left.saturating_sub(1);
        if mount.left > 0 {
            mount.windup = ticks(tuning.shell_gap) + 1;
        }
        self.fire_sighted(index, slot, tuning.shell_speed, tuning.shell_recoil);
        self.mechs[index].sights[slot.mount()] = Vec3Fp::ZERO;
    }

    /// Fires at what the weapon took aim at, and is shoved the other way for it.
    pub(crate) fn fire_sighted(&mut self, index: usize, slot: Slot, speed: Fp, recoil: Fp) {
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let way = self.sighted(index, slot, from, speed);
        self.launch(index, slot, from, way.scaled(speed));
        self.kick(index, way, recoil);
    }

    /// A shot along `way` shoves its shooter the other way.
    pub(crate) fn kick(&mut self, index: usize, way: Vec3Fp, recoil: Fp) {
        let mech = &mut self.mechs[index];
        mech.velocity = mech.velocity.with_flat(mech.velocity.flat() - way.flat().scaled(recoil));
    }

    /// Fires `count` times on one pull, `launch` by `launch`.
    fn burst_of(&mut self, index: usize, slot: Slot, pulled: bool, count: Fp, reload: Fp, launch: fn(&mut Self, usize, Slot)) {
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if pulled && mount.wait == 0 {
            mount.wait = ticks(reload).max(1);
            mount.left = count.to_num();
            mount.next = 0;
        }
        while self.mechs[index].weapons[slot.mount()].left > 0 && self.mechs[index].weapons[slot.mount()].next == 0 {
            launch(self, index, slot);
        }
    }

    /// One of a barrage, up and out of its side's rack. Later ones go wider and flatter, so that
    /// the barrage opens like a hand and comes in from all round.
    fn launch_missile(&mut self, index: usize, slot: Slot) {
        /// Speed out of the rack.
        const EJECT: Fp = fp_int(75);
        let tuning = self.rigs[index].weapons[slot.mount()];
        let most: i32 = tuning.missile_count.to_num();
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        mount.left -= 1;
        mount.next = ticks(tuning.missile_gap);
        let number = (most - 1 - i32::from(mount.left)).max(0);
        let side = if number % 2 == 0 { Fp::NEG_ONE } else { Fp::ONE };
        // 0 for the first pair, 1 for the last.
        let wide = Fp::from_num(number / 2) / (most / 2 - 1).max(1);
        let out = mul(side, Fp::lit("0.25") + mul(wide, Fp::lit("1.05")));
        let up = Fp::ONE - mul(wide, Fp::lit("0.6"));
        let back = Fp::lit("0.45") - Fp::lit("0.4") * (number / 2 % 3);
        let way = (mech.place(out, up, back) - mech.position).normalized();
        let carried = mech.velocity;
        let main = if mech.locked { mech.lock_target } else { None };
        let rack = mech.place(side * 3, fp_int(15), fp_int(2));
        let from = self.clear_of_walls(index, rack);
        let cone = self.rigs[index].body.lock_cone;
        let target = main.map(|main| self.share_out(index, main, number, most, cone));
        self.launch(index, slot, from, way.scaled(EJECT) + carried);
        self.projectiles.last_mut().expect("just launched").target = target;
    }

    /// Whom one missile of a barrage goes after, among those within `cone` of the view. All of them go after a full mech that is alone. In a
    /// crowd it gets half of them and everybody round it some, enough to bring down a light one.
    pub(crate) fn share_out(&self, index: usize, main: u8, number: i32, most: i32, cone: Fp) -> u8 {
        /// Missiles for each light mech.
        const EACH: i32 = 4;
        if self.battle.is_none() {
            return main;
        }
        let near = self.seen_in(index, cone);
        let mut near: Vec<_> = near.filter(|(_, target)| !self.is_mech(*target) && *target != usize::from(main)).collect();
        near.sort_by_key(|&(on, target)| (std::cmp::Reverse(on), target));
        let first = if self.is_mech(usize::from(main)) { most / 2 } else { EACH.min(most) };
        // Few great missiles still go one to each.
        let each = EACH.min((most / 4).max(1));
        let turn = (number - first).max(0) / each;
        match near.get(turn as usize % near.len().max(1)) {
            Some(&(_, target)) if number >= first => target as u8,
            _ => main,
        }
    }

    /// Where a shot leaves the body: `at`, or held back to the middle if that is inside a wall.
    pub(crate) fn clear_of_walls(&self, index: usize, at: Vec3Fp) -> Vec3Fp {
        let middle = self.mechs[index].middle();
        if self.first_touch_nearby(middle, at - middle).is_some() { middle } else { at }
    }

    /// The way to shoot from `from`: ahead of a locked target by as far as it will move, or else
    /// at whatever the middle of the view is on.
    pub(crate) fn aim(&self, index: usize, from: Vec3Fp, speed: Fp) -> Vec3Fp {
        let mech = &self.mechs[index];
        if let Some(target) = mech.lock_target.filter(|_| mech.locked) {
            let target = self.seems(index, usize::from(target));
            let way = (lead(from, &target, speed) - from).normalized();
            let miss = self.misses_by(index, target.velocity);
            // By the number of the next shot, so that every one goes its own way.
            let way = if miss == 0 { way } else { stray(way, miss, self.next_id.wrapping_mul(2_654_435_769)) };
            return self.bent(index, self.swayed(index, way));
        }
        self.bent(index, self.swayed(index, (self.looked_at(index) - from).normalized()))
    }

    /// A way to shoot as it comes out after a dash: thrown off by as much as the mech is.
    pub(crate) fn swayed(&self, index: usize, way: Vec3Fp) -> Vec3Fp {
        /// Ticks that it is thrown off the same way for, so that a beam is dragged about and doesn't just tremble.
        const HOLDS: u32 = 9;
        let sway = self.mechs[index].sway;
        if sway == 0 {
            return way;
        }
        let dice = (self.tick / HOLDS * 8 + index as u32).wrapping_mul(2_654_435_769);
        stray(way, mul(self.rigs[index].body.dash_spread, sway), dice ^ dice >> 15)
    }

    /// What the middle of the view is on.
    pub(crate) fn looked_at(&self, index: usize) -> Vec3Fp {
        self.on_the_view(index, true)
    }

    /// The same for what goes through walls: they don't count.
    pub(crate) fn looked_at_through_walls(&self, index: usize) -> Vec3Fp {
        self.on_the_view(index, false)
    }

    fn on_the_view(&self, index: usize, walls: bool) -> Vec3Fp {
        let mech = &self.mechs[index];
        let eye = mech.position + Vec3Fp::up(EYE);
        let ahead = look(mech.aim_yaw, mech.aim_pitch);
        let way = ahead.scaled(SIGHT);
        let side = self.side(index);
        let foes = self.units().map(|(_, unit)| unit).filter(|unit| unit.side != side && unit.alive);
        let foes = foes.filter_map(|unit| touch(eye - unit.position, way, unit.size, Fp::ONE));
        let wall = if walls { self.first_touch(eye, way).map(|(share, _)| share) } else { None };
        let share = foes.chain(wall).min().unwrap_or(Fp::ONE);
        // No nearer than the camera is behind, or a shot at the feet would go sideways.
        eye + ahead.scaled(mul(SIGHT, share).max(fp_int(50)))
    }

    /// Whether this mech has something locked that is near enough for the weapon at `slot`, and not too steeply over or under it.
    pub fn in_reach(&self, index: usize, slot: Slot) -> bool {
        let mech = &self.mechs[index];
        let target = mech.lock_target.filter(|_| mech.locked).map(|target| self.unit(usize::from(target)).middle());
        let weapon = mech.loadout.weapon(slot);
        target.is_some_and(|target| {
            let gap = target - mech.middle();
            gap.length() < weapon.range() && !(weapon.points() && self.too_steep(index, gap).is_some())
        })
    }

    /// Where the shots of this mech's slowest hand weapon would meet what it is locking, if it carries a range
    /// finder and has something that takes time to get there.
    pub fn meeting_point(&self, index: usize) -> Option<Vec3Fp> {
        let mech = &self.mechs[index];
        if mech.blade.open() || !Slot::FITTINGS.iter().any(|slot| mech.loadout.get(*slot).id == RANGE_FINDER) {
            return None;
        }
        let target = self.seems(index, usize::from(mech.lock_target?));
        let rig = self.rig(index);
        let speeds = [Slot::RightHand, Slot::LeftHand].into_iter().filter_map(|slot| {
            let own = &rig.weapons[slot.mount()];
            match mech.loadout.weapon(slot) {
                Weapon::Cannon => Some(own.cannon_speed),
                Weapon::Plasma => Some(own.plasma_speed),
                Weapon::Rotary | Weapon::Downpour => Some(own.rotary_speed),
                Weapon::Shell | Weapon::Slug => Some(own.shell_speed),
                Weapon::Scatter => Some(own.scatter_speed),
                Weapon::Cluster => Some(own.cluster_speed),
                Weapon::Missile
                | Weapon::Beam
                | Weapon::Coil
                | Weapon::Hammer
                | Weapon::Sting
                | Weapon::Rocket
                | Weapon::Mortar
                | Weapon::Bomblet
                | Weapon::Rail
                | Weapon::Arc
                | Weapon::Fan
                | Weapon::Spear
                | Weapon::Drone
                | Weapon::Lure
                | Weapon::Quill
                | Weapon::Greatsword
                | Weapon::Bare
                | Weapon::Guard
                | Weapon::Twin
                | Weapon::Rifle
                | Weapon::Swell
                | Weapon::Brace
                | Weapon::Blade => None,
                Weapon::Ward => Some(own.ward_speed),
                Weapon::Crescent => Some(own.crescent_speed),
                Weapon::Harpoon => Some(own.harpoon_speed),
            }
        });
        Some(lead(mech.middle(), &target, speeds.min()?))
    }

    pub(crate) fn launch(&mut self, index: usize, slot: Slot, position: Vec3Fp, velocity: Vec3Fp) {
        let weapon = self.mechs[index].loadout.weapon(slot);
        self.send_off(index, weapon, slot.mount() as u8, position, velocity);
    }

    /// Puts something in flight for any unit.
    pub(crate) fn send_off(&mut self, owner: usize, weapon: Weapon, mount: u8, position: Vec3Fp, velocity: Vec3Fp) {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        // A drone has a speed of its own.
        let faster = self.is_mech(owner) && self.rewards_nerve() && weapon != Weapon::Drone;
        let power = if faster {
            self.speed_adds(owner, weapon.blow(&self.rigs[owner].weapons[usize::from(mount)]).damage)
        } else {
            Fp::ZERO
        };
        self.projectiles.push(Projectile {
            id,
            weapon,
            mount,
            owner: owner as u8,
            target: None,
            decoy: None,
            committed: false,
            position,
            velocity,
            age: 0,
            fuse: 0,
            power,
            passed: 0,
            upright: false,
            off: Vec3Fp::ZERO,
        });
        self.tell(owner, EventKind::Launched { id, weapon, mount, at: position, direction: velocity.normalized() });
    }

    /// Moves everything in flight and works out what it runs into on the way.
    fn fly(&mut self, before: &[Vec3Fp]) {
        let mut flying = std::mem::take(&mut self.projectiles);
        let spread = self.barrage_distances(&flying);
        flying.retain_mut(|projectile| {
            projectile.age += 1;
            if projectile.weapon == Weapon::Missile {
                if let Some(breach) = &self.arena.breach {
                    projectile.velocity = projectile.velocity + breach.bend(self.tick, projectile.position);
                }
                self.guide(projectile, spread[usize::from(projectile.owner)]);
                if self.caught(projectile) {
                    self.burst(projectile, projectile.position, None);
                    return false;
                }
            }
            if projectile.weapon == Weapon::Spear {
                self.guide_spear(projectile);
            }
            if projectile.weapon == Weapon::Quill {
                self.guide_quill(projectile);
            }
            if projectile.weapon == Weapon::Greatsword {
                self.guide_rift(projectile);
            }
            if projectile.weapon == Weapon::Bomblet && self.arena.space.is_none() {
                projectile.velocity.y -= per_tick(BOMBLET_FALL);
            }
            if projectile.fuse > 0 && projectile.age >= projectile.fuse {
                self.burst(projectile, projectile.position, None);
                return false;
            }
            let from = projectile.position;
            let way = projectile.velocity.per_tick() + self.wind_on(projectile.weapon, from);
            let mut struck = self.struck(projectile, way, before);
            let side = self.side(usize::from(projectile.owner));
            let drone = self.drone_on(side, from, way, self.half_width(projectile));
            loop {
                let wall = self.first_touch_nearby(from, way);
                let wall = self.or_the_field(wall, side, from, way);
                let first = struck.map(|(share, _)| share).into_iter().chain(wall.map(|(share, _)| share)).min();
                let wreck = self.wreck_on(from, way, self.half_width(projectile));
                if let Some((share, wreck)) = wreck.filter(|(share, _)| first.is_none_or(|first| *share <= first)) {
                    let (damage, by) = (self.blow_of(projectile).damage, usize::from(projectile.owner));
                    // A bolt goes on through what it breaks.
                    if self.hurt_wreck(wreck, damage, by) && projectile.weapon.goes_on() {
                        continue;
                    }
                    self.burst(projectile, from + way.scaled(share), None);
                    return false;
                }
                if let Some((share, drone)) = drone.filter(|(share, _)| first.is_none_or(|first| *share <= first))
                    && self.drones[drone].armor > 0
                {
                    self.hurt_drone(drone, self.blow_of(projectile).damage);
                    if !(projectile.weapon.goes_on() && self.drones[drone].armor == 0) {
                        self.burst(projectile, from + way.scaled(share), None);
                        return false;
                    }
                }
                if let Some((share, victim)) = struck.filter(|(share, _)| wall.is_none_or(|(wall, _)| *share <= wall)) {
                    self.strike(projectile, from + way.scaled(share), victim);
                    // A bolt goes on through a light mech that it destroys.
                    if projectile.weapon.goes_on() && !self.is_mech(victim) && !self.unit(victim).alive {
                        struck = self.struck(projectile, way, before);
                        continue;
                    }
                    return false;
                }
                let Some((share, prop)) = wall else {
                    break;
                };
                let at = from + way.scaled(share);
                let damage = self.blow_of(projectile).damage;
                let by = usize::from(projectile.owner);
                let broke = prop.is_some_and(|prop| self.hit_prop(prop, damage, at, projectile.velocity, by));
                // A bolt goes on through what it breaks.
                if !(broke && matches!(projectile.weapon, Weapon::Cannon | Weapon::Crescent)) {
                    self.burst(projectile, at, prop);
                    if projectile.weapon == Weapon::Harpoon {
                        self.hook(by, at, None);
                    }
                    self.pass_by(projectile, way, before, Some(share));
                    return false;
                }
            }
            self.pass_by(projectile, way, before, None);
            projectile.position = from + way;
            let at = projectile.position;
            let out = at.x.abs().max(at.z.abs()) > self.arena.half + fp_int(400) || at.y > TOO_HIGH;
            if projectile.age >= projectile.weapon.life(self.maker(projectile)) || out {
                self.burst(projectile, projectile.position, None);
                return false;
            }
            true
        });
        // What has come out of others meanwhile goes after them.
        flying.append(&mut self.projectiles);
        self.projectiles = flying;
    }

    /// How far each unit's homing missiles have to go, on average.
    fn barrage_distances(&self, flying: &[Projectile]) -> Vec<Option<Fp>> {
        let mut sums = vec![(0_i64, 0_i64); self.crowd()];
        for shot in flying.iter().filter(|shot| shot.weapon == Weapon::Missile) {
            if let Some(gap) = self.distance_left(shot) {
                let (sum, count) = &mut sums[usize::from(shot.owner)];
                (*sum, *count) = (*sum + i64::from(gap.to_bits()), *count + 1);
            }
        }
        sums.into_iter().map(|(sum, count)| (count > 0).then(|| Fp::from_bits((sum / count) as i32))).collect()
    }

    fn distance_left(&self, missile: &Projectile) -> Option<Fp> {
        let target = self.unit(usize::from(missile.target?));
        Some((target.middle() - missile.position).length())
    }

    /// Speeds a missile up and turns it toward where its target will be. `barrage` is how far the
    /// others have to go: one that is behind hurries and one that is ahead waits, so that they
    /// arrive together. That is what makes a barrage frightening, and one good dodge enough.
    fn guide(&self, missile: &mut Projectile, barrage: Option<Fp>) {
        let tuning = self.maker(missile);
        let speed = missile.velocity.length();
        let mut way = missile.velocity.normalized();
        // Not all in one tick, though: a few metres apart, so that they land as a drum roll.
        let count = tuning.missile_count.to_num::<i32>().max(1);
        let place = Fp::lit("2.5") * ((missile.id % count as u32) as i32 - count / 2);
        let pace = match (self.distance_left(missile), barrage) {
            (Some(left), Some(barrage)) if barrage + place > 1 => {
                (left / (barrage + place)).clamp(Fp::lit("0.7"), Fp::lit("1.3"))
            }
            _ => Fp::ONE,
        };
        // Fresh out of the rack it holds back until it points the right way, and then it sprints.
        // Straight to full speed, it would sail over a target that is close by.
        let fresh = missile.age < ticks(tuning.missile_fan) + 40;
        let pace = match missile.target {
            Some(target) if fresh => {
                let gap = self.unit(usize::from(target)).middle() - missile.position;
                mul(pace, Fp::lit("0.3") + mul(Fp::lit("0.7"), gap.normalized().dot(way).max(Fp::ZERO)))
            }
            _ => pace,
        };
        let speed = crate::math::approach(speed, mul(tuning.missile_speed, pace), per_tick(tuning.missile_accel));
        if missile.age > ticks(tuning.missile_fan)
            && let Some(target) = missile.target
        {
            let target = &self.unit(usize::from(target));
            let gap = target.middle() - missile.position;
            // One that has gone past doesn't come round again: a dodge that worked stays worked.
            let past = gap.dot(way) < 0 && gap.length_squared() < wide_mul(fp_int(60), fp_int(60));
            if !target.alive || past {
                missile.target = None;
            } else {
                let want = (lead(missile.position, target, speed) - missile.position).normalized();
                // Only once it is lined up: from close by, it first has to come round out of the fan.
                missile.committed |= gap.length() < tuning.missile_last && way.dot(want) > LINED_UP;
                let turn = if missile.committed {
                    mul(tuning.missile_last_turn.min(tuning.missile_turn), self.keeps_up(missile, target))
                } else {
                    tuning.missile_turn
                };
                way = way.turned_toward(want, radians_per_tick(turn));
            }
        }
        if missile.age > ticks(tuning.missile_fan)
            && let Some(at) = self.decoy(missile)
        {
            way = way.turned_toward((at - missile.position).normalized(), radians_per_tick(tuning.missile_turn));
        }
        missile.velocity = way.scaled(speed);
    }

    /// The first enemy this runs into on its way, and how far along that is.
    fn struck(&self, projectile: &Projectile, way: Vec3Fp, before: &[Vec3Fp]) -> Option<(Fp, usize)> {
        let body = self.struck_body(projectile, way, before);
        let shield = self.fends(projectile, way, before);
        if shield.is_some_and(|(share, _)| body.is_none_or(|(first, _)| share <= first)) { shield } else { body }
    }

    /// The first shield of an enemy in its way.
    fn fends(&self, projectile: &Projectile, way: Vec3Fp, before: &[Vec3Fp]) -> Option<(Fp, usize)> {
        let side = self.side(usize::from(projectile.owner));
        // Of an edge that is wide it is the middle that counts.
        let wide = if projectile.weapon == Weapon::Crescent { Fp::ZERO } else { self.half_width(projectile) };
        let meets = |index: usize| {
            let moved = self.mechs[index].position - before[index];
            Some((self.meets_a_shield(index, projectile.position - before[index], way - moved, wide)?, index))
        };
        (0..self.mechs.len()).filter(|index| self.side(*index) != side).filter_map(meets).min()
    }

    fn struck_body(&self, projectile: &Projectile, way: Vec3Fp, before: &[Vec3Fp]) -> Option<(Fp, usize)> {
        if projectile.weapon == Weapon::Crescent {
            return self.carved(projectile, way, before);
        }
        let mut first: Option<(Fp, usize)> = None;
        let (side, wide) = (self.side(usize::from(projectile.owner)), self.half_width(projectile));
        for (index, unit) in self.units() {
            if unit.side == side || !unit.alive {
                continue;
            }
            // As the mech sees it, so that a fast mech can't pass through a shot between ticks.
            let moved = unit.position - before[index];
            let share = touch(projectile.position - before[index], way - moved, unit.size, wide);
            if let Some(share) = share
                && first.is_none_or(|(best, _)| share < best)
            {
                first = Some((share, index));
            }
        }
        first
    }

    fn strike(&mut self, projectile: &Projectile, at: Vec3Fp, victim: usize) {
        let Blow { damage, impact, push, .. } = self.blow_of(projectile);
        let built = victim >= self.first_fixture();
        let damage = if built { mul(damage, projectile.weapon.on_what_is_built(self.maker(projectile))) } else { damage };
        let damage = mul(damage, self.cracks(victim, projectile.weapon));
        let at = if projectile.weapon == Weapon::Crescent { self.carved_at(projectile, at, victim) } else { at };
        if self.shot_parried(victim, projectile, at) {
            return;
        }
        let by = usize::from(projectile.owner);
        if self.has_a_shield_up(victim, at) {
            self.fended(victim, projectile.id, projectile.weapon, by, at, projectile.velocity);
        }
        let Some((damage, impact)) = self.past_the_shields(victim, projectile.id, at, (damage, impact)) else { return };
        let mut part = Part::Torso;
        if let Some(mech) = self.mechs.get_mut(victim) {
            part = part_at(mech, at);
            mech.part_damage[part as usize] += damage;
        }
        self.tell(victim, EventKind::Hit { id: projectile.id, weapon: projectile.weapon, at, part, damage, by });
        self.hurt(victim, by, damage, impact, projectile.velocity.flat().normalized().scaled(push));
        if projectile.weapon == Weapon::Harpoon {
            self.hook(by, at, Some(victim));
        }
        if projectile.weapon == Weapon::Plasma {
            // Whoever stands beside them gets some of it.
            let (blow, side) = (self.blow_of(projectile), self.side(by));
            for other in (0..self.crowd()).filter(|other| *other != victim) {
                self.blast_unit(other, at, (blow.blast, blow.damage, blow.impact, blow.push), by, Some(side));
            }
        }
    }

    /// Ends a projectile somewhere other than on a mech. `struck` is the prop it ended on.
    fn burst(&mut self, projectile: &Projectile, at: Vec3Fp, struck: Option<usize>) {
        self.tell(usize::from(projectile.owner), EventKind::Burst { id: projectile.id, weapon: projectile.weapon, at });
        let Blow { damage, impact, push, blast } = self.blow_of(projectile);
        if struck.is_none() {
            self.break_wall(usize::from(projectile.owner), projectile.weapon, damage, at, projectile.velocity);
        }
        if projectile.weapon == Weapon::Cluster {
            self.rain(projectile, at);
        }
        if blast == 0 {
            return;
        }
        let owner = usize::from(projectile.owner);
        self.blast_units(at, blast, damage, impact, push, owner, Some(self.side(owner)));
        self.blast_props(at, blast, damage, owner, struck);
    }

    /// Hurts and throws everybody within `reach` but one side, less the further off it is.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn blast_units(&mut self, at: Vec3Fp, reach: Fp, damage: Fp, impact: Fp, push: Fp, by: usize, spared: Option<u8>) {
        for victim in 0..self.crowd() {
            self.blast_unit(victim, at, (reach, damage, impact, push), by, spared);
        }
    }

    /// What a blast at `at` does to one of them.
    pub(crate) fn blast_unit(
        &mut self,
        victim: usize,
        at: Vec3Fp,
        (reach, damage, impact, push): (Fp, Fp, Fp, Fp),
        by: usize,
        spared: Option<u8>,
    ) {
        let unit = self.unit(victim);
        let locked = self.mechs.get(victim).is_some_and(|mech| mech.grab.locked_with().is_some());
        if Some(unit.side) == spared || !unit.alive || locked {
            return;
        }
        // From the burst to the outside of the body.
        let away = unit.position - at;
        let flat = (away.flat().length() - unit.size.radius).max(Fp::ZERO);
        let height = away.y.max(-away.y - unit.size.height).max(Fp::ZERO);
        let gap = Vec2Fp::new(flat, height);
        if gap.length_squared() >= wide_mul(reach, reach) {
            return;
        }
        // Full at the middle of it and nothing at the edge.
        let share = Fp::ONE - gap.length() / reach;
        let damage = mul(damage, share);
        let Some((damage, impact)) = self.past_the_shields(victim, 0, at, (damage, impact)) else { return };
        // Whoever holds somebody has them between itself and what they are driven into.
        let shielded = self.mechs.get(victim).is_some_and(|mech| mech.grab.holds().is_some());
        let kept = if shielded { Fp::ONE - self.tuning.grab_shield / 100 } else { Fp::ONE };
        let (damage, impact) = (mul(damage, kept), if shielded { Fp::ZERO } else { impact });
        self.tell(victim, EventKind::Blasted { damage, by });
        self.hurt(victim, by, damage, mul(impact, share), away.flat().normalized().scaled(mul(push, share)));
    }

    /// Burns a mech from below. Nobody gets the credit.
    pub(crate) fn scorch(&mut self, victim: usize, damage: Fp) {
        for leg in [Part::LeftLeg, Part::RightLeg] {
            let burnt = &mut self.mechs[victim].part_damage[leg as usize];
            *burnt = burnt.saturating_add(damage / 2);
        }
        self.hurt(victim, victim, damage, Fp::ZERO, Vec2Fp::ZERO);
    }

    pub(crate) fn hurt(&mut self, victim: usize, by: usize, damage: Fp, impact: Fp, push: Vec2Fp) {
        if victim >= self.first_fixture() {
            self.hurt_fixture(victim, by, damage);
            return;
        }
        if !self.is_mech(victim) {
            let damage = self.upgraded(victim, by, damage);
            self.hurt_troop(victim, by, damage, push);
            self.feed_core(by, damage);
            return;
        }
        // Nobody can do anything about a shot while they are locked with somebody.
        if self.mechs[victim].grab.locked_with().is_some() {
            return;
        }
        let spared = victim == 0 && (self.spared || self.has_shut_them() || self.rides_the_lift() || self.is_through());
        if self.flight_is_over() || spared || self.rises(victim).is_some() || self.leads_them_in(victim) {
            return;
        }
        let Rig { body: tuning, lightness, .. } = self.rigs[victim];
        let damage = if victim == 0 { self.counted(damage) } else { self.upgraded(victim, by, damage) };
        if self.sheds(victim, by, damage) {
            return;
        }
        let duel = if self.plunge().is_some() {
            self.in_the_plunge(victim, by, damage)
        } else if self.is_down_to_blades() {
            Some(self.in_a_duel(victim, by, damage))
        } else {
            self.on_the_station(victim, damage)
        };
        let duel = duel.or_else(|| self.in_the_breach(victim, damage));
        let duel = duel.or_else(|| self.holds_on(victim, damage));
        let duel = duel.or_else(|| self.on_guard(victim, by, damage));
        let only_blades = self.blades_only();
        let through = self.past_the_sword(victim, push);
        let mech = &mut self.mechs[victim];
        if !mech.alive() {
            return;
        }
        let (damage, kept) = duel.unwrap_or((damage, Fp::ZERO));
        // What is meant to end it does, and times more it wouldn't fit in an `Fp`.
        let ends = damage > ENDS;
        let weak = |damage: Fp, so: bool, percent: Fp| if so && !ends { mul(damage, percent / 100) } else { damage };
        let damage = weak(damage, mech.gates_open(), tuning.gates_weak);
        let damage = weak(damage, mech.blade.open() && !only_blades, tuning.blade_weak);
        let damage = weak(damage, mech.core.molted, tuning.molt_weak);
        let damage = mul(mech.softened(damage, push, &tuning), through);
        let taken = damage.min(mech.armor - kept);
        mech.armor -= taken;
        if victim == 0 && impact > 0 {
            self.shake(taken);
        }
        let mech = &mut self.mechs[victim];
        // However much lands at once, it is still thrown and not teleported.
        let thrown = mech.velocity.flat() + push.scaled(lightness);
        if thrown.length_squared() < wide_mul(FASTEST_THROW, FASTEST_THROW) {
            mech.velocity = mech.velocity.with_flat(thrown);
        }
        if mech.armor == 0 && !self.gets_up(victim) && !self.gets_its_wind(victim) {
            let away = self.beat(victim);
            // Nobody comes back on a run.
            let stays = self.survival.is_some().then_some(u16::MAX);
            let mech = &mut self.mechs[victim];
            mech.down_ticks = away.or(stays).unwrap_or(ticks(tuning.respawn_time).max(1));
            mech.velocity = Vec3Fp::ZERO;
            mech.weapons = Default::default();
            (mech.beam, mech.line) = (None, None);
            mech.chest = Mount::default();
            mech.sights = Default::default();
            mech.core = Core::default();
            mech.blade = Blade::default();
            mech.wards = Default::default();
            mech.moving = Moving::default();
            (mech.lock_target, mech.lock, mech.locked) = (None, Fp::ZERO, false);
            self.feed_core(by, taken);
            self.count_kill(victim, by);
            self.tell(victim, if away.is_some() { EventKind::Withdrew { by } } else { EventKind::Destroyed { by } });
            self.lose(victim);
            return;
        }
        let stands = self.rises(victim).is_none();
        let mech = &mut self.mechs[victim];
        if mech.stagger_ticks == 0 && stands {
            mech.impact += impact;
            if mech.impact >= tuning.stagger_limit {
                mech.stagger(&tuning);
                self.tell(victim, EventKind::Staggered);
                self.fells(victim, by);
            }
        }
        if impact > 0 {
            self.lose_an_arm(victim, push);
        }
        self.feed_core(victim, taken);
        if by != victim {
            self.feed_core(by, taken);
        }
    }
}

/// `way`, but up to `spread` degrees off it to each side. The same `dice` always fall the same way.
pub(crate) fn stray(way: Vec3Fp, spread: Fp, mut dice: u32) -> Vec3Fp {
    let mut off = || {
        dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        // -1 to 1.
        Fp::from_bits((dice >> 15) as i32 - 65_536)
    };
    let wide = mul(spread, Fp::lit("0.01745"));
    (way + Vec3Fp::new(off(), off(), off()).scaled(wide)).normalized()
}

/// Degrees as a binary angle.
pub(crate) fn degrees(value: Fp) -> i32 {
    (i64::from(value.to_bits()) / 360) as i32
}

/// Where a target will be by the time something at this speed gets there, if it keeps going as it is.
pub(crate) fn lead(from: Vec3Fp, target: &Unit, speed: Fp) -> Vec3Fp {
    let mut point = target.middle();
    if speed <= 0 {
        return point;
    }
    // Twice, since where it will be changes how long it takes.
    for _ in 0..2 {
        let time = ((point - from).length() / speed.max(Fp::ONE)).min(fp_int(3));
        point = target.middle() + target.velocity.scaled(time);
    }
    // It can't fall through the ground, unless it is down in a crevasse already.
    point.y = point.y.max(target.middle().y.min(Fp::ONE));
    point
}

/// When something `radius` across its half, starting at `from` and moving by `way`, first touches
/// a body of this size standing at the origin. A share of `way`, and 0 if they already touch.
pub(crate) fn touch(from: Vec3Fp, way: Vec3Fp, size: Size, radius: Fp) -> Option<Fp> {
    let reach = size.radius + radius;
    // Most are nowhere near.
    let near = |from: Fp, way: Fp| from.min(from + way) <= reach && from.max(from + way) >= -reach;
    if !near(from.x, way.x) || !near(from.z, way.z) {
        return None;
    }
    let (mut first, mut last) = (Fp::ZERO, Fp::ONE);
    // Between the soles and the crown.
    let (low, high) = (-radius, size.height + radius);
    if way.y == 0 {
        if from.y < low || from.y > high {
            return None;
        }
    } else {
        let share = |to: Fp| {
            let share = (i64::from(to.to_bits()) - i64::from(from.y.to_bits())) * (1 << 16) / i64::from(way.y.to_bits());
            Fp::from_bits(share.clamp(-(1 << 24), 1 << 24) as i32)
        };
        let (a, b) = (share(low), share(high));
        first = first.max(a.min(b));
        last = last.min(a.max(b));
    }
    // Within the circle, seen from above: where a t² + 2 b t + c is not above zero.
    let outside = from.flat().length_squared() - wide_mul(reach, reach);
    let length = way.flat().length();
    if length < Fp::lit("0.01") {
        return (outside <= 0 && first <= last).then_some(first);
    }
    // In metres along the way rather than shares of it, so that a long line stays exact.
    let along = way.flat().normalized();
    let b = wide_mul(from.x, along.x) + wide_mul(from.z, along.z);
    let b = Fp::from_num(b);
    let under = wide_mul(b, b) - outside;
    if under < FpWide::ZERO {
        return None;
    }
    let half = sqrt_wide(under);
    let share = |metres: Fp| Fp::from_bits(((i64::from(metres.to_bits()) << 16) / i64::from(length.to_bits())) as i32);
    first = first.max(share(-b - half));
    last = last.min(share(-b + half));
    (first <= last).then_some(first)
}

/// Which part of the body a place on its outside belongs to.
pub(crate) fn part_at(mech: &Mech, at: Vec3Fp) -> Part {
    let from = at - mech.position;
    let ahead = mech::forward(mech.body_yaw);
    let right = from.flat().dot(Vec2Fp::new(-ahead.z, ahead.x));
    let back = -from.flat().dot(ahead);
    let left = right < 0;
    let either = |is_left, is_right| if left { is_left } else { is_right };
    if from.y > 14 {
        Part::Head
    } else if from.y < 6 {
        either(Part::LeftLeg, Part::RightLeg)
    } else if from.y < 8 {
        Part::Hips
    } else if back > Fp::lit("2.2") {
        either(Part::LeftEngine, Part::RightEngine)
    } else if right.abs() > Fp::lit("2.6") {
        either(Part::LeftArm, Part::RightArm)
    } else {
        Part::Torso
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_touches_a_mech_where_it_should() {
        let at = |x, y, z| Vec3Fp::ints(x, y, z);
        let near = |share: Option<Fp>, want: &str| {
            let share = share.expect("touches");
            assert!((share - want.parse::<Fp>().unwrap()).abs() < Fp::lit("0.002"), "{share}, not {want}");
        };
        // Reaches out 5 with a radius of 1.
        near(touch(at(-15, 8, 0), at(20, 0, 0), Size::MECH, Fp::ONE), "0.5");
        near(touch(at(-500, 8, 0), at(900, 0, 0), Size::MECH, Fp::ONE), "0.55");
        near(touch(at(0, 38, 0), at(0, -40, 0), Size::MECH, Fp::ONE), "0.5");
        near(touch(at(1, 5, 1), at(9, 9, 9), Size::MECH, Fp::ONE), "0");
        assert_eq!(touch(at(-15, 8, 0), at(8, 0, 0), Size::MECH, Fp::ONE), None, "falls short");
        assert_eq!(touch(at(-15, 8, 6), at(30, 0, 0), Size::MECH, Fp::ONE), None, "wide");
        assert_eq!(touch(at(-15, 19, 0), at(30, 0, 0), Size::MECH, Fp::ONE), None, "high");
        assert_eq!(touch(at(-15, 8, 0), at(-30, 0, 0), Size::MECH, Fp::ONE), None, "away");
        // Over its head and down behind it.
        assert_eq!(touch(at(-15, 30, 0), at(40, -20, 0), Size::MECH, Fp::ONE), None);
    }

    #[test]
    fn a_hit_lands_on_the_part_that_is_there() {
        // Facing +x, so its right is +z.
        let mech = Mech::new(Vec3Fp::ints(100, 0, 100), 0xC000, &Tuning::default());
        for (x, y, z, part) in [
            (104, 11, 100, Part::Torso),
            (104, 16, 100, Part::Head),
            (104, 7, 100, Part::Hips),
            (100, 3, 104, Part::RightLeg),
            (100, 3, 96, Part::LeftLeg),
            (100, 11, 104, Part::RightArm),
            (100, 11, 96, Part::LeftArm),
            (96, 11, 101, Part::RightEngine),
            (96, 11, 99, Part::LeftEngine),
        ] {
            assert_eq!(part_at(&mech, Vec3Fp::ints(x, y, z)), part);
        }
    }
}
