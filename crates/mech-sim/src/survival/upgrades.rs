//! What a mech picks up on a survival run. Each of these changes what it is good to do in a fight, and hardly any of them is
//! only a larger number.
//!
//! They are the player's alone, and only on a run: everything here begins with [`World::has`].

use crate::combat::{Projectile, Weapon, stray};
use crate::loadout::Rig;
use crate::math::{Fp, Vec3Fp, fp_int, mul, ticks};
use crate::world::{Checksum, EventKind, World};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Upgrade {
    /// Every cut of the blade gives armor back.
    Remora,
    /// Hits from close by are harder, and those from far off weaker.
    Moray,
    /// The other way round.
    Archerfish,
    /// A launch bursts the air around the mech.
    PistolShrimp,
    /// The flame of the engines reaches further and burns hotter.
    Firetail,
    /// Running into somebody costs nothing and hurts them more.
    Hammerhead,
    /// Whatever is destroyed goes up, and whoever is staggered is caught in the same.
    DepthCharge,
    /// Near misses load the guns and fill the tank.
    ColdBlood,
    /// Coming down hard slams the ground.
    Breaker,
    /// It gets up again, once in the whole run.
    SecondWind,
    /// With little armor left every gun loads twice as fast.
    Cornered,
    /// Shots right after a dash hit harder.
    Slipstream,
    /// A parry sends the shot back.
    MirrorScales,
    /// Destroying or staggering somebody loads every gun and fills the tank.
    Frenzy,
    /// The first hit after a while without any does nothing.
    Husk,
    /// The three cores.
    Floodtide,
    Broadside,
    Molt,
}

impl Upgrade {
    pub const ALL: [Self; 18] = [
        Self::Remora,
        Self::Moray,
        Self::Archerfish,
        Self::PistolShrimp,
        Self::Firetail,
        Self::Hammerhead,
        Self::DepthCharge,
        Self::ColdBlood,
        Self::Breaker,
        Self::SecondWind,
        Self::Cornered,
        Self::Slipstream,
        Self::MirrorScales,
        Self::Frenzy,
        Self::Husk,
        Self::Floodtide,
        Self::Broadside,
        Self::Molt,
    ];

    /// What a file and the command line call it.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Remora => "remora",
            Self::Moray => "moray",
            Self::Archerfish => "archerfish",
            Self::PistolShrimp => "pistol-shrimp",
            Self::Firetail => "firetail",
            Self::Hammerhead => "hammerhead",
            Self::DepthCharge => "depth-charge",
            Self::ColdBlood => "cold-blood",
            Self::Breaker => "breaker",
            Self::SecondWind => "second-wind",
            Self::Cornered => "cornered",
            Self::Slipstream => "slipstream",
            Self::MirrorScales => "mirror-scales",
            Self::Frenzy => "frenzy",
            Self::Husk => "husk",
            Self::Floodtide => "floodtide",
            Self::Broadside => "broadside",
            Self::Molt => "molt",
        }
    }

    pub fn named(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|upgrade| upgrade.id() == id)
    }

    /// Those of which a mech has one at the most.
    const ONE_OF: [&[Self]; 2] = [&[Self::Moray, Self::Archerfish], &[Self::Floodtide, Self::Broadside, Self::Molt]];
}

/// A set of them, a bit for each.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Upgrades(pub(super) u32);

impl Upgrades {
    pub fn has(self, upgrade: Upgrade) -> bool {
        self.0 >> upgrade as u32 & 1 == 1
    }

    #[must_use]
    pub fn with(self, upgrade: Upgrade) -> Self {
        Self(self.0 | 1 << upgrade as u32)
    }

    /// Whether it would be any good to somebody who has these.
    pub fn takes(self, upgrade: Upgrade) -> bool {
        let rivals = Upgrade::ONE_OF.into_iter().filter(|group| group.contains(&upgrade)).flatten();
        !self.has(upgrade) && !rivals.into_iter().any(|other| self.has(*other))
    }

    pub fn iter(self) -> impl Iterator<Item = Upgrade> {
        Upgrade::ALL.into_iter().filter(move |upgrade| self.has(*upgrade))
    }
}

impl FromIterator<Upgrade> for Upgrades {
    fn from_iter<T: IntoIterator<Item = Upgrade>>(all: T) -> Self {
        all.into_iter().fold(Self::default(), Self::with)
    }
}

/// Ticks until what was destroyed goes up, so that one sets off the next and it can be seen to.
const FUSE: u16 = 9;

/// What some of them need to remember.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Kit {
    /// Ticks since the last hit that counted.
    quiet: u16,
    /// Ticks that the last dash still helps for.
    slip: u16,
    /// What is about to go up: where, and in how many ticks.
    fuses: Vec<(Vec3Fp, u16)>,
}

impl Kit {
    pub fn add_to(&self, sum: &mut Checksum) {
        let Self { quiet, slip, fuses } = self;
        sum.add(i64::from(*quiet) << 16 | i64::from(*slip));
        for (at, left) in fuses {
            sum.vec3(*at);
            sum.add(i64::from(*left));
        }
    }
}

impl World {
    /// Whether this mech has picked that up. Only the player's ever has.
    pub fn has(&self, mech: usize, upgrade: Upgrade) -> bool {
        mech == 0 && self.survival.as_ref().is_some_and(|survival| survival.stage.carried.upgrades.has(upgrade))
    }

    /// Whether [`Upgrade::Husk`] takes the next hit.
    pub fn has_a_husk(&self) -> bool {
        let whole = u32::from(ticks(self.tuning.husk_time));
        self.has(0, Upgrade::Husk) && self.survival.as_ref().is_some_and(|survival| u32::from(survival.kit.quiet) >= whole)
    }

    /// Whether [`Upgrade::Cornered`] is at work.
    pub fn is_cornered(&self) -> bool {
        let least = || mul(self.tuning_of(0).armor_max, self.tuning.corner_armor / 100);
        self.has(0, Upgrade::Cornered) && self.mechs[0].armor < least()
    }

    /// Whether [`Upgrade::Slipstream`] is at work.
    pub fn is_in_the_slipstream(&self) -> bool {
        self.has(0, Upgrade::Slipstream) && self.survival.as_ref().is_some_and(|survival| survival.kit.slip > 0)
    }

    /// Makes a mech's numbers into those it has with what it picked up.
    pub(crate) fn upgrade(&self, mech: usize, rig: &mut Rig) {
        if self.has(mech, Upgrade::Firetail) {
            let (body, game) = (&mut rig.body, &self.tuning);
            body.blast_reach = mul(body.blast_reach, game.firetail_reach / 100);
            body.blast_burn = mul(body.blast_burn, game.firetail_burn / 100);
            body.blast_damage = mul(body.blast_damage, Fp::lit("1.5"));
        }
    }

    /// What goes on by itself from tick to tick.
    pub(super) fn run_upgrades(&mut self) {
        let dashes = self.mechs[0].dashing();
        let lasts = ticks(self.tuning.slip_time);
        let Some(survival) = &mut self.survival else { return };
        let kit = &mut survival.kit;
        kit.quiet = kit.quiet.saturating_add(1);
        kit.slip = if dashes { lasts } else { kit.slip.saturating_sub(1) };
        kit.fuses.iter_mut().for_each(|(_, left)| *left -= 1);
        let due: Vec<Vec3Fp> = kit.fuses.iter().filter(|(_, left)| *left == 0).map(|(at, _)| *at).collect();
        kit.fuses.retain(|(_, left)| *left > 0);
        let (reach, damage) = (self.tuning.charge_reach, self.tuning.charge_damage);
        for at in due {
            self.burst_near(at, reach, damage, fp_int(30), fp_int(40));
        }
    }

    /// What a hit of the player's does, by whom it is for and where it comes from.
    pub(crate) fn upgraded(&self, victim: usize, by: usize, damage: Fp) -> Fp {
        let waits = self.survival.as_ref().is_some_and(|survival| matches!(survival.trial, super::Trial::Rival(_)));
        let damage = if waits && damage <= crate::combat::ENDS { mul(damage, self.tuning.run_rival / 100) } else { damage };
        let (near, far) = (self.has(by, Upgrade::Moray), self.has(by, Upgrade::Archerfish));
        // What is meant to end somebody doesn't ask.
        if victim == by || damage > crate::combat::ENDS || !(near || far) {
            return damage;
        }
        let away = (self.unit(victim).position - self.mechs[by].position).length();
        let (more, less) = (self.tuning.moray_more / 100, self.tuning.moray_less / 100);
        let (well, badly) = if near {
            (away < self.tuning.moray_near, away > self.tuning.moray_far)
        } else {
            (away > self.tuning.moray_far, away < self.tuning.moray_near)
        };
        match (well, badly) {
            (true, _) => damage + mul(damage, more),
            (_, true) => damage - mul(damage, less),
            _ => damage,
        }
    }

    /// What a dash adds to the damage of whoever fires right after it.
    pub(crate) fn slip_adds(&self, by: usize, damage: Fp) -> Fp {
        if by == 0 && self.is_in_the_slipstream() { mul(damage, self.tuning.slip_more / 100) } else { Fp::ZERO }
    }

    /// Whether the husk takes this hit. Then it is gone for a while. Any other hit that counts begins that while anew.
    pub(crate) fn sheds(&mut self, victim: usize, by: usize, damage: Fp) -> bool {
        if !self.is_on_a_run(victim) || by == victim || damage < self.tuning.husk_least || !self.mechs[victim].alive() {
            return false;
        }
        let sheds = self.has_a_husk() && damage <= crate::combat::ENDS;
        self.survival.iter_mut().for_each(|survival| survival.kit.quiet = 0);
        if sheds {
            let at = self.mechs[victim].middle();
            self.tell(victim, EventKind::Shed { at });
        }
        sheds
    }

    /// Gives back a share of all armor for a cut of the blade.
    pub(crate) fn feed_on(&mut self, by: usize, victim: usize) {
        if self.has(by, Upgrade::Remora) {
            let share = if self.is_mech(victim) { self.tuning.remora_heavy } else { self.tuning.remora_light };
            self.mend(by, share);
        }
    }

    /// Gives this mech so many percent of all its armor back.
    fn mend(&mut self, mech: usize, percent: Fp) {
        let whole = self.rigs[mech].body.armor_max;
        let own = &mut self.mechs[mech];
        if own.alive() {
            own.armor = (own.armor + mul(whole, percent / 100)).min(whole);
        }
    }

    /// Somebody was destroyed by this one, or staggered.
    pub(crate) fn fells(&mut self, victim: usize, by: usize) {
        if by == victim || !self.is_on_a_run(by) {
            return;
        }
        if self.has(by, Upgrade::DepthCharge) {
            let at = self.unit(victim).middle();
            self.survival.iter_mut().for_each(|survival| survival.kit.fuses.push((at, FUSE)));
        }
        if self.has(by, Upgrade::Frenzy) {
            let full = self.rigs[by].body.energy_max;
            let mech = &mut self.mechs[by];
            mech.weapons.iter_mut().chain([&mut mech.chest]).for_each(|mount| mount.wait = 0);
            (mech.energy, mech.burnout) = (full, false);
        }
    }

    /// Something only just missed this one.
    pub(crate) fn chills(&mut self, mech: usize) {
        if self.has(mech, Upgrade::ColdBlood) {
            let (sooner, fills) = (ticks(self.tuning.cold_loads), self.tuning.cold_fills);
            let full = self.rigs[mech].body.energy_max;
            let own = &mut self.mechs[mech];
            own.weapons.iter_mut().chain([&mut own.chest]).for_each(|mount| mount.wait = mount.wait.saturating_sub(sooner));
            own.energy = (own.energy + fills).min(full);
        }
    }

    /// A launch of the player's, with how full its charge was.
    pub(crate) fn snaps(&mut self, mech: usize, charge: Fp) {
        if self.has(mech, Upgrade::PistolShrimp) {
            let (at, strong) = (self.mechs[mech].middle(), charge.clamp(Fp::lit("0.3"), Fp::ONE));
            let (reach, damage) = (self.tuning.shrimp_reach, mul(self.tuning.shrimp_damage, strong));
            self.burst_near(at, reach, damage, fp_int(45), fp_int(70));
        }
    }

    /// Slams the ground where the player came down hard. `landed` is who did in this tick, and how fast.
    pub(crate) fn slam_down(&mut self, landed: &[(usize, Fp)]) {
        let fast = self.tuning.quake_speed;
        if self.has(0, Upgrade::Breaker) && landed.iter().any(|(mech, speed)| *mech == 0 && *speed >= fast) {
            let at = self.mechs[0].position;
            self.tell(0, EventKind::Slams { at });
            self.blast_units(
                at,
                self.tuning.quake_reach,
                self.tuning.quake_damage,
                fp_int(55),
                fp_int(60),
                0,
                Some(0),
            );
        }
    }

    /// Has the player get up again, if they haven't already. Says whether they do.
    pub(crate) fn gets_its_wind(&mut self, mech: usize) -> bool {
        if !self.has(mech, Upgrade::SecondWind) {
            return false;
        }
        let Some(survival) = self.survival.as_mut().filter(|survival| !survival.stage.carried.winded) else { return false };
        survival.stage.carried.winded = true;
        let (at, whole) = (self.mechs[mech].middle(), self.rigs[mech].body.armor_max);
        let own = &mut self.mechs[mech];
        own.armor = mul(whole, self.tuning.wind_armor / 100).max(Fp::ONE);
        (own.impact, own.stagger_ticks) = (Fp::ZERO, 0);
        (own.energy, own.burnout) = (self.rigs[mech].body.energy_max, false);
        self.tell(mech, EventKind::Rises);
        // Whoever stood over it is thrown back.
        self.burst_near(at, fp_int(90), fp_int(150), fp_int(100), fp_int(110));
        true
    }

    /// Sends a shot that was parried back to where it came from, and a little to the side of that from time to time.
    pub(crate) fn sends_back(&mut self, victim: usize, shot: &Projectile, at: Vec3Fp) {
        let flies_back = !matches!(shot.weapon, Weapon::Ward | Weapon::Harpoon | Weapon::Greatsword | Weapon::Spear | Weapon::Quill);
        if !flies_back || !self.has(victim, Upgrade::MirrorScales) {
            return;
        }
        let from = self.unit(usize::from(shot.owner)).middle();
        let speed = shot.velocity.length();
        let way = stray((from - at).normalized(), Fp::ONE, self.next_id.wrapping_mul(2_654_435_769));
        let damage = mul(self.blow_of(shot).damage, self.tuning.mirror_more / 100);
        self.send_off(victim, shot.weapon, 0, at, way.scaled(speed));
        let own = self.blow_of(self.projectiles.last().expect("just sent off")).damage;
        let back = self.projectiles.last_mut().expect("just sent off");
        // As hard as what came, whatever a shot of this mech's own would do.
        back.power += damage - own;
        back.target = Some(shot.owner).filter(|_| shot.weapon == Weapon::Missile);
    }

    /// How a stroke lands that comes with the player's whole weight.
    pub(crate) fn rams_harder(&self, by: usize, damage: Fp) -> Fp {
        if self.has(by, Upgrade::Hammerhead) { mul(damage, self.tuning.hammer_more / 100) } else { damage }
    }

}
