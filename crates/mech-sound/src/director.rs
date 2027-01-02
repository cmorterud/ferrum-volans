//! Decides what is heard: turns what happens in the simulation into sounds and engine levels.

use crate::{EngineLevel, Levels, MOST_ENGINES, Offset, Play, RayLevel, ShipLevel, Sound};
use mech_sim::{
    Ace, Blizzard, Blow, CoreKind, Current, DeepPart, Event, EventKind, Fate, FixtureKind, Fp, GnomonPhase, LANE_REACH,
    LIGHT_BREAKS, LIGHT_FINDS, LIGHT_LANDS, LIGHT_SPLASHES, MAW_WARNS, MawPhase, Moment, News, Outcome, Pour, PropKind, Quill,
    Slot, Step, StormPart, Strike, Stroke, TICKS_PER_SECOND, Troop, Tuning, Undersea, Vec3Fp, Weapon, World, WreckKind,
    candlemas, hearthside,
};

/// Metres walked from one footfall to the next.
const PACE: f32 = 6.5;
/// A missile is heard rushing past from this near, in metres.
const RUSH: f32 = 110.0;
/// How far a vent carries, and the hole in a hull.
const VENT: f32 = 340.0;
const BREACH: f32 = 900.0;

/// Where the wind of the snowed-in city is heard from: up the street, as it is drawn.
const UPWIND: [f32; 3] = [-25.0, 8.0, -54.0];

/// How dull everything is under the sea, as a share of how dull it is without any air.
const UNDER_WATER: f32 = 0.8;

/// How much of an afterburner's roar a held dash has.
const HELD_DASH: f32 = 0.3;

/// Where the camera is and which ways it faces, in the simulation's metres.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Ears {
    pub at: [f32; 3],
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub back: [f32; 3],
}

impl Ears {
    fn offset(&self, at: Vec3Fp) -> Offset {
        let at = floats(at);
        let way = [at[0] - self.at[0], at[1] - self.at[1], at[2] - self.at[2]];
        [self.right, self.up, self.back].map(|axis| dot(axis, way))
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Where something hangs from the fronts of the snowed-in city.
fn shelf_at(world: &World, shelf: usize) -> Vec3Fp {
    world.whiteout().and_then(|storm| storm.shelves.get(shelf)).map_or(Vec3Fp::ZERO, |shelf| shelf.at)
}

/// The middle of the submarine.
fn hunter_at(world: &World) -> Vec3Fp {
    world.deep().map_or(Vec3Fp::ZERO, |deep| deep.hunter.at)
}

/// Something so large that it carries more than twice as far.
fn huge(ears: &Ears, at: Vec3Fp, sound: Sound) -> Play {
    Play::at(sound, ears.offset(at).map(|part| part * 0.45))
}

/// A relay that goes over to a side, or a siege gun. Good news for whoever listens is a higher note than bad news.
fn goals(world: &World, me: usize, ears: &Ears, news: News) -> Vec<Play> {
    let Some(contest) = &world.contest else { return Vec::new() };
    let ours = |side: u8| world.side(me) == side;
    let gun = |side: u8| contest.guns[usize::from(side)].at;
    match news {
        News::Taken { relay, side } => {
            let (at, note) = (contest.relays[relay].at, if ours(side) { 1.25 } else { 0.72 });
            vec![huge(ears, at, Sound::PowerUp).pitch(note), huge(ears, at, Sound::Bell).level(0.8).pitch(note)]
        }
        News::Lost { relay } => vec![huge(ears, contest.relays[relay].at, Sound::Burnout).level(0.8)],
        // It can be heard to come from wherever one is, since there is something to do about it.
        News::GunComes { side } => vec![
            huge(ears, gun(side), Sound::Whistle).level(1.2).pitch(0.6),
            Play::here(Sound::Bell).level(0.8).pitch(if ours(side) { 1.0 } else { 0.6 }),
        ],
        News::GunLands { side } => vec![
            huge(ears, gun(side), Sound::Crash).level(1.3).pitch(0.45),
            huge(ears, gun(side), Sound::GatesOpen).level(1.1).pitch(0.6),
        ],
        News::GunFires { side } => vec![
            huge(ears, gun(side), Sound::Shell).level(1.5).pitch(0.5),
            huge(ears, gun(side), Sound::Discharge).level(1.2).pitch(0.6),
        ],
        News::GunStrikes { .. } => {
            vec![Play::here(Sound::BigBlast).level(1.0).pitch(0.42), Play::here(Sound::Rubble).level(0.7).pitch(0.4)]
        }
        News::GunBreaks { side } => vec![
            huge(ears, gun(side), Sound::FuelTank).level(1.5).pitch(0.5),
            huge(ears, gun(side), Sound::Discharge).level(1.1).pitch(0.8),
            huge(ears, gun(side), Sound::Crumple).level(1.2).pitch(0.4),
        ],
    }
}

/// The square of how far off something is.
fn far(at: &Offset) -> f32 {
    dot(*at, *at)
}

fn floats(v: Vec3Fp) -> [f32; 3] {
    [float(v.x), float(v.y), float(v.z)]
}

fn float(value: Fp) -> f32 {
    value.to_num()
}

/// What a weapon sounds like when it fires and when what it fired goes off. A new weapon gets its
/// sounds here.
fn sounds_of(weapon: Weapon) -> (Sound, Sound) {
    match weapon {
        Weapon::Cannon => (Sound::Cannon, Sound::BigBlast),
        Weapon::Missile => (Sound::Missile, Sound::Blast),
        Weapon::Plasma => (Sound::Plasma, Sound::PlasmaBlast),
        Weapon::Rotary | Weapon::Downpour => (Sound::Gun, Sound::Round),
        Weapon::Slug => (Sound::Report, Sound::Round),
        Weapon::Shell => (Sound::Shell, Sound::BigBlast),
        Weapon::Beam | Weapon::Coil | Weapon::Twin | Weapon::Swell => (Sound::Ray, Sound::Sear),
        Weapon::Rail => (Sound::Rail, Sound::BigBlast),
        // It is heard as it goes off, whether it strikes anything or not.
        Weapon::Hammer => (Sound::Shell, Sound::Crumple),
        Weapon::Arc => (Sound::Bolt, Sound::Shock),
        Weapon::Sting => (Sound::Bolt, Sound::Shock),
        Weapon::Fan => (Sound::Fan, Sound::Sear),
        Weapon::Drone => (Sound::Sting, Sound::Round),
        Weapon::Ward => (Sound::Wave, Sound::BigBlast),
        // All of them leave in one sound.
        Weapon::Spear => (Sound::Reprisal, Sound::Blast),
        Weapon::Blade | Weapon::Crescent => (Sound::Slash, Sound::Rend),
        Weapon::Harpoon => (Sound::Shell, Sound::Crumple),
        // Heard as it leaves and as it bursts.
        Weapon::Lure => (Sound::Release, Sound::BigBlast),
        // Fourteen of them in a tenth of a second, up a scale.
        Weapon::Quill => (Sound::Sting, Sound::Round),
        // What leaves it is the split in the ground.
        Weapon::Greatsword => (Sound::Rubble, Sound::Crumple),
        Weapon::Scatter => (Sound::Scatter, Sound::Round),
        Weapon::Rocket => (Sound::Missile, Sound::Blast),
        // The whistle comes with the mark, long before.
        Weapon::Mortar => (Sound::Shell, Sound::BigBlast),
        Weapon::Cluster => (Sound::Shell, Sound::Shower),
        Weapon::Bomblet => (Sound::Shower, Sound::Blast),
        // Nothing ever leaves these.
        Weapon::Bare | Weapon::Guard | Weapon::Brace => (Sound::Ward, Sound::Swallow),
        Weapon::Rifle => (Sound::Rail, Sound::Sear),
    }
}

/// How much heavier than usual a weapon is that does this much damage: 1 for a plain one of its kind. A
/// light mech's is weighed the same way.
fn heaviness(world: &World, unit: usize, mount: usize, weapon: Weapon) -> f32 {
    let damage = |tuning: &Tuning| {
        float(match weapon {
            Weapon::Cannon => tuning.cannon_damage,
            Weapon::Missile => tuning.missile_damage,
            Weapon::Plasma => tuning.plasma_damage,
            Weapon::Rotary | Weapon::Downpour => tuning.rotary_damage,
            Weapon::Shell | Weapon::Slug => tuning.shell_damage,
            Weapon::Beam => tuning.beam_damage,
            Weapon::Coil => tuning.coil_damage,
            Weapon::Twin => tuning.twin_damage,
            Weapon::Hammer => tuning.hammer_damage,
            Weapon::Rail => tuning.rail_damage,
            Weapon::Arc => tuning.arc_damage,
            Weapon::Sting => tuning.sting_damage,
            Weapon::Fan => tuning.fan_damage,
            Weapon::Drone => tuning.drone_damage,
            Weapon::Ward => tuning.ward_least,
            Weapon::Spear => tuning.reprisal_damage,
            Weapon::Blade => tuning.lunge_damage,
            Weapon::Crescent => tuning.crescent_damage,
            Weapon::Harpoon => tuning.harpoon_damage,
            Weapon::Lure => tuning.lure_damage,
            Weapon::Quill => tuning.quill_damage,
            Weapon::Greatsword => tuning.sword_damage,
            Weapon::Scatter => tuning.scatter_damage,
            Weapon::Rocket => tuning.volley_damage,
            Weapon::Mortar => tuning.mortar_damage,
            Weapon::Cluster | Weapon::Bomblet => tuning.cluster_damage,
            Weapon::Rifle => tuning.rifle_damage,
            Weapon::Swell => tuning.swell_damage,
            Weapon::Bare | Weapon::Guard | Weapon::Brace => Fp::ONE,
        })
    };
    let own = match world.battle.as_ref().filter(|_| !world.is_mech(unit)).map(|battle| &battle.troops[unit - world.mechs.len()])
    {
        Some(Troop { kind, .. }) => float(kind.damage(&world.tuning)),
        None => damage(&world.rig(unit).weapons[mount]),
    };
    let ratio = own / damage(&world.tuning).max(1.0);
    ratio.clamp(0.4, 3.0).sqrt()
}

/// Where the beam of a gun of a base comes nearest to the ears, and how heavy it is, from 0 to 1. Nothing for
/// anybody else's.
fn along(world: &World, unit: usize, ears: &Ears) -> Option<(Offset, f32)> {
    let kind = world.fixtures().get(unit.checked_sub(world.first_fixture())?)?.kind;
    let rays = world.mission.iter().flat_map(|mission| &mission.rays).filter(|ray| ray.gun == unit);
    let near = rays.map(|ray| nearest(ears.offset(ray.from), ears.offset(ray.to)));
    let near = near.min_by(|a, b| far(a).total_cmp(&far(b)))?;
    Some((near, if kind == FixtureKind::Lamp { 1.0 } else { 0.0 }))
}

/// Listens on behalf of one mech.
pub struct Director {
    me: usize,
    /// Whether letting go of the afterburner's charge would have been a burst.
    moment: bool,
    /// How far each mech has walked since its last footfall.
    walked: Vec<f32>,
    /// Whether each mech's rotary cannon was already spinning up.
    spinning: Vec<bool>,
    /// Whether its guns were already standing still to cool.
    cooling: Vec<bool>,
    /// Whether each mech's beam already burned.
    burning: Vec<bool>,
    /// Whether needles hung in the air, and where one of them did.
    needles: Option<Vec3Fp>,
    /// Seconds until the next hiss of something under a beam.
    next_sear: f32,
    /// The same for somebody who is dragged along the ground, and for the ring that shuts on whoever is held.
    next_scrape: f32,
    next_strain: f32,
    tolls: bool,
    /// Seconds until the next tick of the missile warning.
    next_warning: f32,
    /// The dodge cue has been given for what is coming, and may be again after this many seconds.
    dodge_wait: f32,
    /// What the forge's ladle was doing.
    pour: Pour,
    /// What the surge was doing, and how far its ring was from here.
    surge: Current,
    ring: f32,
    /// How often the ship that blows up has been heard to.
    booms: u32,
    /// How far the lighthouse of a fortress has fallen, in ticks, and whether its light has found the player.
    falls: u32,
    found: bool,
}

impl Director {
    pub fn new(me: usize) -> Self {
        Self {
            me,
            moment: false,
            walked: Vec::new(),
            spinning: Vec::new(),
            cooling: Vec::new(),
            burning: Vec::new(),
            needles: None,
            next_sear: 0.0,
            next_scrape: 0.0,
            next_strain: 0.0,
            tolls: false,
            next_warning: 0.0,
            dodge_wait: 0.0,
            pour: Pour::Quiet,
            surge: Current::Quiet,
            ring: 0.0,
            booms: 0,
            falls: 0,
            found: false,
        }
    }

    /// What one event sounds like, from here.
    pub fn hear(&self, world: &World, event: &Event, ears: &Ears) -> Vec<Play> {
        let unit = world.unit(event.mech);
        let mine = event.mech == self.me;
        // The player's own mech is always right here, wherever the camera has fallen back to.
        let place = |sound: Sound| if mine { Play::here(sound) } else { Play::at(sound, ears.offset(unit.middle())) };
        let there = |sound: Sound, at: Vec3Fp| Play::at(sound, ears.offset(at));
        let only_mine = |sound: Sound| if mine { vec![Play::here(sound)] } else { Vec::new() };
        match event.kind {
            EventKind::Jumped => vec![place(Sound::Jump)],
            EventKind::Landed { speed } => {
                let hard = float(speed) / 60.0;
                vec![place(Sound::Landing).level((0.3 + hard).min(1.3)).pitch(1.15 - 0.2 * hard.min(1.0))]
            }
            EventKind::QuickBoost { .. } => vec![place(Sound::QuickBoost)],
            EventKind::Vaulted => vec![place(Sound::QuickBoost).level(0.9).pitch(0.9)],
            EventKind::Reversed { .. } => vec![place(Sound::QuickBoost).level(0.8).pitch(0.8)],
            EventKind::Afterburner { charge } => {
                let charge = float(charge);
                let mut all = vec![place(Sound::Launch).level(0.65 + 0.35 * charge).pitch(1.2 - 0.2 * charge)];
                // A full one hits like a great gun and tears the air as it goes. A tap has none of that.
                let hard = float(wound_up(world, event.mech));
                if hard > 0.3 {
                    all.push(place(Sound::BigBlast).level(0.7 * hard).pitch(0.75));
                    all.push(place(Sound::Rail).level(0.5 * hard).pitch(0.6));
                }
                all
            }
            // Both engines swing round and light at once.
            EventKind::BurnsAstern => vec![place(Sound::Launch).pitch(0.85), place(Sound::QuickBoost).level(0.8).pitch(0.6)],
            // A second, brighter crack on top of the launch.
            EventKind::WellTimed => vec![place(Sound::Launch).level(0.7).pitch(1.5)],
            EventKind::EnginesCut => vec![place(Sound::Vent).level(0.7).pitch(0.8)],
            EventKind::HitWall { speed } => vec![place(Sound::Crash).level((0.4 + float(speed) / 250.0).min(1.3))],
            // They catch with a roar.
            EventKind::RunsHot => vec![place(Sound::QuickBoost).level(0.45).pitch(0.6)],
            EventKind::Burnout => only_mine(Sound::Burnout),
            EventKind::Recovered => only_mine(Sound::Recovered),
            EventKind::LockedOn { target } if target == self.me => vec![Play::here(Sound::LockedBy)],
            EventKind::LockedOn { .. } => only_mine(Sound::LockedOn),
            EventKind::CannonWindup => {
                // Drawn out to end as the shot leaves, however long this one takes.
                let Some(mech) = world.mechs.get(event.mech) else {
                    let troop =
                        &world.battle.as_ref().expect("only a battle has light mechs").troops[event.mech - world.mechs.len()];
                    let whole = float(troop.kind.windup(&world.tuning)).max(0.05);
                    if troop.kind.streams() {
                        // It spins up.
                        return vec![place(Sound::SpinUp).pitch(1.3).level(0.7)];
                    }
                    let level = if whole > 1.0 { 1.1 } else { 0.6 };
                    return vec![place(Sound::CannonCharge).pitch((0.27 / whole).clamp(0.18, 2.0)).level(level)];
                };
                let cannon = (mech.weapons.iter().enumerate())
                    .filter(|(mount, _)| mech.loadout.weapon(Slot::MOUNTS[*mount]) == Weapon::Cannon)
                    .map(|(_, mount)| f32::from(mount.windup) / TICKS_PER_SECOND as f32)
                    .fold(0.05, f32::max);
                vec![place(Sound::CannonCharge).pitch((0.27 / cannon).clamp(0.3, 2.0))]
            }
            // Longer and deeper than a cannon's, and it breaks off as the shot leaves.
            EventKind::PlasmaWindup => {
                let whole = (world.mechs[event.mech].weapons.iter().enumerate())
                    .filter(|(mount, _)| world.mechs[event.mech].loadout.weapon(Slot::MOUNTS[*mount]) == Weapon::Plasma)
                    .map(|(_, mount)| f32::from(mount.windup) / TICKS_PER_SECOND as f32)
                    .fold(0.05, f32::max);
                vec![
                    place(Sound::CannonCharge).pitch((0.27 / whole).clamp(0.2, 2.0)).level(1.3),
                    place(Sound::Crackle).level(0.7),
                ]
            }
            // The wall of a colony is as large as a hill, so it is heard all over the place.
            EventKind::WallBroke => {
                let sounds = [(Sound::FuelTank, 0.42), (Sound::Rubble, 0.5), (Sound::Crumple, 0.36)];
                sounds
                    .map(|(sound, pitch)| Play::at(sound, ears.offset(MOUTH).map(|part| part * 0.3)).level(1.3).pitch(pitch))
                    .into()
            }
            // A leaf as heavy as a ship comes down in one go.
            EventKind::GateFell => {
                let at = Vec3Fp::ints(0, 20, -5_028);
                vec![
                    huge(ears, at, Sound::GatesClose).level(1.5).pitch(0.4),
                    huge(ears, at, Sound::Crash).level(1.3).pitch(0.4),
                    huge(ears, at, Sound::FuelTank).level(0.9).pitch(0.5),
                ]
            }
            // It fills for as long as there is to get away from it.
            EventKind::DynamoGathers => {
                let whole = float(world.tuning.dynamo_gathers).max(0.1);
                vec![place(Sound::Gather).level(1.2), place(Sound::CannonCharge).pitch((0.27 / whole).clamp(0.2, 2.0))]
            }
            EventKind::DynamoStrikes => vec![
                place(Sound::Discharge).level(1.4),
                place(Sound::Thunder).level(0.9).pitch(0.8),
                place(Sound::GatesOpen).pitch(0.7),
            ],
            EventKind::TowerFalls => {
                let sounds = [(Sound::Snap, 0.4), (Sound::Rubble, 0.45), (Sound::Crumple, 0.34)];
                sounds.map(|(sound, pitch)| there(sound, mech_sim::TOWER_FOOT).level(1.4).pitch(pitch)).into()
            }
            EventKind::TowerStrikes { .. } => {
                let sounds = [(Sound::Crash, 0.4), (Sound::FuelTank, 0.4), (Sound::Rubble, 0.42), (Sound::Crumple, 0.3)];
                sounds.map(|(sound, pitch)| there(sound, MOUTH).level(1.4).pitch(pitch)).into()
            }
            EventKind::Leaps => vec![place(Sound::Snap).pitch(0.7), place(Sound::Crackle)],
            EventKind::DoorsClose { place } => {
                let at = ears.offset(MOUTH).map(|part| part * 0.35);
                if place + 1 < mech_sim::GAPS.len() {
                    return vec![Play::at(Sound::GatesOpen, at).level(1.2).pitch(0.4), Play::at(Sound::Crumple, at).pitch(0.45)];
                }
                // And then hardly a sound.
                let sounds = [(Sound::GatesClose, 0.36), (Sound::FuelTank, 0.5), (Sound::Crash, 0.5)];
                sounds.map(|(sound, pitch)| Play::at(sound, at).level(1.4).pitch(pitch)).into()
            }
            EventKind::TornOff { id, .. } | EventKind::TornLoose { id, .. } => {
                let wreck = world.gale().and_then(|gale| gale.wrecks.iter().find(|wreck| wreck.id == id));
                let top = matches!(event.kind, EventKind::TornOff { .. });
                let (level, pitch) = if top { (1.3, 0.5) } else { (0.8, 0.9) };
                let sounds: &[Sound] = if top { &[Sound::Rubble, Sound::Snap] } else { &[Sound::Snap] };
                let at = wreck.map(|wreck| wreck.at).unwrap_or(MOUTH);
                sounds.iter().map(|sound| there(*sound, at).level(level).pitch(pitch)).collect()
            }
            EventKind::WreckBroke { kind, at, .. } => match kind {
                WreckKind::Slab => vec![there(Sound::Rubble, at)],
                _ => vec![there(Sound::Crumple, at).pitch(0.9)],
            },
            EventKind::WreckFell { kind, at, .. } => {
                let sound = if kind == WreckKind::Slab { Sound::Rubble } else { Sound::Crumple };
                vec![there(sound, at).pitch(0.75)]
            }
            EventKind::Slammed { .. } => vec![place(Sound::Crash), place(Sound::Crumple)],
            // Kilometres off, and loud all the same: everybody holds their breath, and then it has gone by.
            EventKind::GnomonGathers => {
                vec![Play::here(Sound::Gather).level(0.8).pitch(0.55), Play::here(Sound::CannonCharge).level(0.7).pitch(0.2)]
            }
            EventKind::GnomonFires => vec![
                Play::here(Sound::Ray).level(1.4).pitch(0.42),
                Play::here(Sound::BigBlast).level(1.2).pitch(0.36),
                Play::here(Sound::Passing).level(0.9).pitch(0.7),
            ],
            EventKind::GnomonRests => vec![Play::here(Sound::Vent).level(0.7).pitch(0.4)],
            // It breaks on what the player hides behind.
            EventKind::Shaded { wreck } if mine => {
                let at = world.arena.hulks[wreck].middle;
                vec![huge(ears, at, Sound::Sear).level(1.4).pitch(0.5), huge(ears, at, Sound::Crumple).level(1.1).pitch(0.4)]
            }
            EventKind::Shaded { .. } => Vec::new(),
            EventKind::BurnedUp { at } => vec![there(Sound::Destroyed, at).level(0.7).pitch(1.2)],
            EventKind::WreckGone { wreck } => {
                let at = world.arena.hulks[wreck].middle;
                vec![
                    huge(ears, at, Sound::FuelTank).level(1.2).pitch(0.42),
                    huge(ears, at, Sound::Crumple).level(1.3).pitch(0.32),
                    huge(ears, at, Sound::Snap).level(1.0).pitch(0.4),
                ]
            }
            EventKind::SeatGathers => {
                vec![Play::here(Sound::CannonCharge).level(1.0).pitch(0.2), Play::here(Sound::Gather).level(0.9).pitch(0.5)]
            }
            EventKind::SeatFires => vec![
                Play::here(Sound::Ray).level(1.5).pitch(0.36),
                Play::here(Sound::Destroyed).level(1.2).pitch(0.4),
                Play::here(Sound::BigBlast).level(1.4).pitch(0.33),
            ],
            // Very far off, and very large.
            EventKind::ShipCut { ship, .. } => {
                let level = if ship == 0 { 1.4 } else { 0.8 };
                vec![
                    Play::here(Sound::FuelTank).level(level).pitch(0.3),
                    Play::here(Sound::Crumple).level(level * 0.8).pitch(0.26),
                ]
            }
            // The hum that goes with it is in `levels`.
            EventKind::BeamCharging => match along(world, event.mech, ears) {
                Some((near, heavy)) => {
                    vec![Play::at(Sound::CannonCharge, near).level(0.35 + 0.6 * heavy).pitch(0.5 - 0.25 * heavy)]
                }
                None => Vec::new(),
            },
            EventKind::BeamFired => match along(world, event.mech, ears) {
                // It is heard where it goes by, which is what tells how near that was.
                Some((near, heavy)) => vec![Play::at(Sound::Ray, near).level(0.8 + 0.5 * heavy).pitch(1.25 - 0.55 * heavy)],
                // As wide as a house it is as deep, and the air is torn open for it.
                None if world.mechs[event.mech].loadout.weapon(Slot::RightHand) == Weapon::Swell => {
                    vec![place(Sound::Ray).level(1.4).pitch(0.55), place(Sound::BigBlast).pitch(0.55)]
                }
                None if world.swath_of(event.mech, Slot::RightHand.mount()).is_some() => {
                    vec![place(Sound::Ray).level(1.2).pitch(0.8)]
                }
                None => vec![place(Sound::Ray)],
            },
            // Short and hard. The two guns are a little apart, so that one can hear which it was.
            EventKind::TwinFired { mount } => {
                let pitch = if usize::from(mount) == Slot::LeftHand.mount() { 1.3 } else { 1.45 };
                vec![place(Sound::Ray).level(0.75).pitch(pitch), place(Sound::Cannon).level(0.5).pitch(0.8)]
            }
            EventKind::Flares => vec![place(Sound::Flares)],
            EventKind::Gates { open: true } => vec![place(Sound::GatesOpen)],
            EventKind::Gates { open: false } => vec![place(Sound::GatesClose)],
            // Two slabs that meet, and part with less ado.
            EventKind::Shield { shut: true } => vec![place(Sound::GatesClose).level(0.6).pitch(1.1)],
            EventKind::Shield { shut: false } => vec![place(Sound::GatesOpen).level(0.3).pitch(1.5)],
            EventKind::Visor { down: true } => vec![place(Sound::GatesClose).level(0.3).pitch(2.0)],
            EventKind::Visor { down: false } => Vec::new(),
            EventKind::Pierced { to, .. } => vec![place(Sound::Rail), there(Sound::BigBlast, to).level(0.7)],
            // A dry crack, and a deeper one with a ring to it from a steady rifle.
            EventKind::Needled { sharp: false, .. } => vec![place(Sound::Rail).level(0.7).pitch(1.7)],
            EventKind::Needled { sharp: true, .. } => {
                vec![place(Sound::Rail).level(0.95).pitch(1.25), place(Sound::Reprisal).level(0.4).pitch(1.8)]
            }
            // Everything on the mech locks, and what it stands on takes the weight.
            EventKind::Braced => vec![place(Sound::GatesClose).level(0.6).pitch(0.7), place(Sound::Landing).level(0.35)],
            EventKind::Brimming if mine => vec![Play::here(Sound::Recovered).level(0.7).pitch(1.1)],
            EventKind::Brimming => Vec::new(),
            EventKind::CoreReady => only_mine(Sound::CoreReady),
            EventKind::CoreSpent => only_mine(Sound::Burnout),
            EventKind::Core { kind } => vec![place(match kind {
                CoreKind::Floodtide => Sound::Flood,
                CoreKind::Broadside => Sound::Muster,
                CoreKind::Molt => Sound::Molt,
            })],
            EventKind::Primed { mount } => {
                let weapon = world.mechs[event.mech].loadout.weapon(Slot::MOUNTS[usize::from(mount)]);
                vec![place(match weapon {
                    Weapon::Fan => Sound::Fan,
                    Weapon::Ward => Sound::Ward,
                    // A slab of metal swung round.
                    Weapon::Guard => return vec![place(Sound::GatesClose).level(0.7).pitch(0.8)],
                    // Two great springs, drawn over a ratchet.
                    Weapon::Hammer => {
                        return vec![place(Sound::GatesClose).pitch(0.8), place(Sound::SpinUp).level(0.6).pitch(1.3)];
                    }
                    // The spines swing open in one great rustle.
                    Weapon::Quill => {
                        let rustle = [(Sound::Whip, 1.0, 0.5), (Sound::GatesOpen, 0.6, 1.8), (Sound::Crackle, 0.6, 0.7)];
                        return rustle.map(|(sound, level, pitch)| place(sound).level(level).pitch(pitch)).into();
                    }
                    // A lance is lowered.
                    Weapon::Greatsword if world.rig(event.mech).weapons[usize::from(mount)].sword_kind == 2 => {
                        return vec![place(Sound::Clash).level(0.5).pitch(0.8), place(Sound::GatesClose).level(0.5).pitch(1.3)];
                    }
                    // Two long blades, drawn along each other.
                    Weapon::Greatsword if world.rig(event.mech).weapons[usize::from(mount)].sword_kind == 1 => {
                        return vec![place(Sound::Clash).level(0.5).pitch(1.5), place(Sound::Vent).level(0.6).pitch(1.2)];
                    }
                    // A great weight is lifted, slowly, and something like a bell is struck far off.
                    Weapon::Greatsword => {
                        return vec![place(Sound::GatesOpen).level(0.8).pitch(0.6), place(Sound::Clash).level(0.55).pitch(0.36)];
                    }
                    // The slug rams home, the shutters snap open, the tubes are uncovered, and all of them hum before they go off.
                    Weapon::Shell => return vec![place(Sound::GatesOpen).pitch(0.75), place(Sound::CannonCharge).pitch(0.55)],
                    Weapon::Scatter => return vec![place(Sound::GatesOpen).pitch(1.5), place(Sound::CannonCharge).pitch(0.9)],
                    Weapon::Twin => return vec![place(Sound::CannonCharge).level(0.8).pitch(1.15)],
                    // Whoever hears that has as long as the flash lasts.
                    Weapon::Swell => {
                        return vec![place(Sound::GatesOpen).pitch(0.5), place(Sound::Crackle).level(1.3).pitch(0.6)];
                    }
                    Weapon::Rocket => return vec![place(Sound::GatesOpen).pitch(1.1), place(Sound::CannonCharge).pitch(0.7)],
                    _ => Sound::Crackle,
                })]
            }
            EventKind::Leapt { .. } => vec![place(Sound::Launch).level(0.7).pitch(1.7), place(Sound::GatesOpen).pitch(1.5)],
            // The barbs spring open, and the reel takes up the line.
            EventKind::Hooked { at, foe } => {
                let bites = there(Sound::Clash, at).level(if foe { 0.9 } else { 0.6 }).pitch(0.7);
                vec![bites, place(Sound::SpinUp).level(if foe { 1.1 } else { 0.8 }).pitch(1.5)]
            }
            EventKind::LineGone { at, torn: true } => vec![there(Sound::Rend, at).level(1.1), there(Sound::Crash, at).pitch(0.8)],
            EventKind::LineGone { at, torn: false } => vec![there(Sound::Whip, at).level(1.2).pitch(0.7)],
            EventKind::LampSent { at } => vec![there(Sound::Release, at).pitch(0.7), there(Sound::Ignite, at).level(0.7)],
            EventKind::LampLit { at, from } => vec![there(Sound::Ignite, at), there(Sound::Release, from).pitch(0.6)],
            EventKind::LampOut { at, .. } => vec![there(Sound::Shock, at), there(Sound::Release, at).pitch(0.5)],
            EventKind::LampBurst { at } => vec![there(Sound::BigBlast, at).pitch(1.25), there(Sound::Shock, at).level(0.8)],
            // The hammers, the clap of the air, and iron that rings on.
            EventKind::Hammered { reach, .. } => {
                let hard = (0.4 + float(reach) / 60.0).min(1.2);
                vec![
                    place(Sound::Crash).level(hard).pitch(0.6),
                    place(Sound::BigBlast).level(hard).pitch(0.75),
                    place(Sound::Rail).level(0.5 * hard).pitch(0.5),
                ]
            }
            // The engines throw it there. A slam goes nowhere first.
            EventKind::Lunges { stroke: Stroke::Slam, .. } => Vec::new(),
            EventKind::Lunges { .. } => vec![place(Sound::QuickBoost).level(1.15).pitch(0.7)],
            // Sixteen metres of iron through the air, or into the ground.
            EventKind::Reaped { stroke, .. } => match stroke {
                Stroke::Sweep => vec![place(Sound::Slash).level(1.3).pitch(0.6), place(Sound::Whip).level(1.1).pitch(0.45)],
                Stroke::Cleave => vec![
                    place(Sound::Slash).level(1.1).pitch(0.55),
                    place(Sound::BigBlast).pitch(0.6),
                    place(Sound::Clash).level(0.6).pitch(0.4),
                ],
                Stroke::Hook => vec![place(Sound::Whip).level(1.2).pitch(0.5), place(Sound::Crash).level(0.5).pitch(0.8)],
                Stroke::Slam => vec![place(Sound::Crash).level(1.2).pitch(0.5), place(Sound::Rubble).pitch(0.7)],
                Stroke::Stab => vec![place(Sound::Whip).pitch(0.95), place(Sound::Slash).level(0.8).pitch(1.15)],
                Stroke::Shear => vec![place(Sound::Slash).level(1.2).pitch(0.95), place(Sound::Clash).level(0.6).pitch(1.2)],
                Stroke::Thrust => vec![place(Sound::Whip).level(1.1).pitch(0.7), place(Sound::Slash).level(0.6).pitch(0.8)],
                Stroke::Charge => vec![place(Sound::Whip).level(1.2).pitch(0.55), place(Sound::Clash).level(0.8).pitch(0.6)],
            },
            // Four locks, one iron case, and then a bell.
            EventKind::SealsBroke => vec![
                place(Sound::Snap).level(1.3).pitch(0.7),
                place(Sound::BigBlast).level(1.2).pitch(0.6),
                place(Sound::Clash).level(1.2).pitch(0.3),
            ],
            EventKind::SwordDrawn => vec![place(Sound::Rend).pitch(0.6), place(Sound::Clash).level(1.1).pitch(0.45)],
            // Five times a second for as long as it is held, and never quite the same twice.
            EventKind::Stung { foe, .. } => {
                let pitch = 1.25 + 0.07 * (world.tick % 7) as f32;
                vec![place(Sound::Bolt).level(if foe { 0.5 } else { 0.3 }).pitch(pitch)]
            }
            EventKind::Hit { weapon: Weapon::Sting, at, .. } => {
                vec![if mine { place(Sound::Shock).level(0.7) } else { there(Sound::Shock, at).level(0.45) }]
            }
            // A chain of them is one stroke.
            EventKind::Arced { lands, .. } => vec![place(Sound::Bolt).level(if lands { 1.0 } else { 0.6 })],
            // Twelve of these a second. It hisses through armor rather than ringing it.
            EventKind::Hit { weapon: Weapon::Beam | Weapon::Coil | Weapon::Twin | Weapon::Fan | Weapon::Swell, at, .. } => {
                vec![if mine { place(Sound::Sear).level(1.4) } else { there(Sound::Sear, at).level(1.2) }]
            }
            // Everybody hears the first of an order.
            EventKind::Lobbed { at, mount }
                if world.rig(event.mech).weapons[usize::from(mount)].mortar_ranks > 0
                    && world
                        .marked
                        .iter()
                        .find(|mark| usize::from(mark.owner) == event.mech)
                        .is_some_and(|first| first.at == at) =>
            {
                vec![place(Sound::Muster), place(Sound::Shell).level(0.55).pitch(1.25), there(Sound::Whistle, at)]
            }
            EventKind::Lobbed { at, .. } => {
                // It is thrown here, and comes down whistling there.
                vec![place(Sound::Shell).level(0.55).pitch(1.25), there(Sound::Whistle, at)]
            }
            EventKind::Released { at } => vec![there(Sound::Release, at)],
            EventKind::DroneDown { at } => vec![there(Sound::Blast, at).level(0.7).pitch(1.3)],
            EventKind::BladeDrawn => vec![place(Sound::Bared)],
            EventKind::BladeLit => vec![place(Sound::Ignite)],
            EventKind::BladeOut { overheated } => vec![place(Sound::Gutter).level(if overheated { 1.4 } else { 0.7 })],
            EventKind::BladeStowed => vec![place(Sound::GatesClose).level(0.7).pitch(1.2)],
            // The engines are what is heard of a lunge that is about to come.
            // Where it can be parried, the blade of somebody else is heard to flare up too.
            EventKind::BladeRaised { strike: Strike::Lunge } if world.warns(event.mech) && !mine => {
                vec![place(Sound::Crackle).level(1.2).pitch(1.5), place(Sound::Ignite).level(1.2).pitch(1.9)]
            }
            EventKind::BladeRaised { strike: Strike::Lunge } => vec![place(Sound::Crackle).pitch(1.5)],
            EventKind::BladeRaised { strike: Strike::Sweep } => Vec::new(),
            EventKind::BladeSwung { strike: Strike::Lunge } => {
                vec![place(Sound::QuickBoost).level(1.15).pitch(0.8), place(Sound::Slash).pitch(0.8)]
            }
            EventKind::BladeSwung { strike: Strike::Sweep } => vec![place(Sound::Slash).level(1.2)],
            EventKind::Clash { at, .. } => {
                vec![
                    there(Sound::Clash, at).level(1.2),
                    there(Sound::Clash, at).level(0.6).pitch(0.5),
                    there(Sound::Sear, at).pitch(0.8),
                ]
            }
            // Shorter and brighter than two that lock, so that they can be told apart with closed eyes.
            EventKind::Blocked { at, .. } => {
                vec![there(Sound::Clash, at).level(0.8).pitch(1.45), there(Sound::Whip, at).level(0.7).pitch(1.3)]
            }
            // Metal drawn short and high, and nothing of the long cut that a sweep is.
            EventKind::ParryRaised => vec![place(Sound::Whip).level(0.7).pitch(1.9), place(Sound::Clash).level(0.3).pitch(2.6)],
            // The loudest of them, and it rings.
            EventKind::Parried { at, .. } => {
                vec![
                    there(Sound::Clash, at).level(1.5).pitch(1.1),
                    there(Sound::Clash, at).level(0.9).pitch(2.1),
                    there(Sound::Whip, at).pitch(0.8),
                ]
            }
            // Only a tick.
            EventKind::ShotParried { at, .. } => vec![there(Sound::Clash, at).level(0.35).pitch(2.3)],
            EventKind::GuardBroken { .. } => vec![place(Sound::Rend).pitch(1.3), place(Sound::Gutter).level(1.3).pitch(0.8)],
            EventKind::Swallowed { at, .. } => vec![there(Sound::Swallow, at)],
            // The same shot again.
            EventKind::Fended { .. } => Vec::new(),
            // Clear as a bell: that was the moment.
            EventKind::Stopped { at, .. } => {
                vec![there(Sound::Clash, at).level(0.9).pitch(1.7), there(Sound::Swallow, at).level(0.8).pitch(1.4)]
            }
            // Something came off instead of armor.
            EventKind::Shed { at } => {
                vec![there(Sound::Clash, at).level(0.8).pitch(1.3), there(Sound::Crumple, at).level(0.7).pitch(1.5)]
            }
            EventKind::ShieldBroken { .. } => vec![place(Sound::Crumple).level(1.1), place(Sound::Gutter).level(1.2).pitch(0.7)],
            // From where the drone is, even one's own.
            EventKind::Launched { weapon: Weapon::Drone, at, .. } => vec![there(Sound::Sting, at)],
            // Heard when it was thrown, or when what it was in burst open, or with all the others.
            EventKind::Launched { weapon: Weapon::Mortar | Weapon::Bomblet | Weapon::Spear, .. } => Vec::new(),
            EventKind::Launched { weapon: Weapon::Quill, mount, at, .. } => {
                let left = world.mechs[event.mech].weapons[usize::from(mount)].left;
                let play = if mine { Play::here(Sound::Sting) } else { there(Sound::Sting, at) };
                vec![play.level(0.45).pitch(1.5 - 0.05 * f32::from(left.min(14)))]
            }
            EventKind::Launched { weapon, mount, at, .. } => {
                let (fired, heavy) =
                    (sounds_of(world.looks_like(event.mech, weapon)).0, heaviness(world, event.mech, usize::from(mount), weapon));
                let play = if mine { Play::here(fired) } else { there(fired, at) };
                vec![play.level(heavy.sqrt()).pitch(1.0 / heavy.sqrt())]
            }
            EventKind::Hit { weapon, at, damage, by, .. } => {
                let weapon = world.looks_like(by, weapon);
                // Struck armor is heard through the frame when it is your own.
                let hard = (0.7 + float(damage) / 300.0).min(1.4);
                vec![place(Sound::Armor).level(if mine { 1.25 * hard } else { hard }), there(sounds_of(weapon).1, at)]
            }
            EventKind::Burst { weapon, at, .. } => vec![there(sounds_of(weapon).1, at)],
            // Ten of these a second while it stands in molten metal.
            EventKind::Burned { .. } | EventKind::Singed { .. } => vec![place(Sound::Armor).level(0.4).pitch(0.6)],
            // What somebody is driven through has sounds of its own.
            EventKind::Blasted { .. } if world.mechs.get(event.mech).is_some_and(|mech| mech.grab.busy()) => Vec::new(),
            EventKind::Blasted { .. } => vec![place(Sound::Armor).level(0.5)],
            EventKind::Shocked { .. } => vec![place(Sound::Shock).level(1.2)],
            // From where it went by, sharper the nearer that was.
            EventKind::NearMiss { at, close, .. } if mine => {
                let close = float(close);
                vec![there(Sound::Whip, at).level(0.7 + 0.6 * close).pitch(0.85 + 0.35 * close)]
            }
            EventKind::NearMiss { .. } => Vec::new(),
            EventKind::NerveFull => only_mine(Sound::Nerve),
            EventKind::Reprisal => vec![place(Sound::Reprisal)],
            // Time holds its breath, and then the engines catch all at once.
            EventKind::Poised => only_mine(Sound::Hush),
            EventKind::Committed { .. } => vec![place(Sound::Launch).pitch(1.25), place(Sound::QuickBoost).pitch(0.75)],
            EventKind::Rammed { other, at, .. } => {
                // A light one gives way.
                let whole = world.is_mech(other);
                let play = if mine { Play::here(Sound::Ram) } else { there(Sound::Ram, at) };
                vec![if whole { play } else { play.level(0.6).pitch(1.3) }]
            }
            // Two of them meet and don't let go: the hit, and hands that shut round armor.
            EventKind::Grabbed { at, .. } => vec![
                there(Sound::Ram, at).level(1.2).pitch(0.8),
                there(Sound::Crumple, at).level(0.8).pitch(0.8),
                there(Sound::GatesClose, at).level(0.9).pitch(1.3),
            ],
            // What broke has a sound of its own. This is the back that it broke on.
            EventKind::Smashed { at, heavy, .. } => {
                let (level, pitch) = if heavy { (1.2, 0.6) } else { (0.7, 0.9) };
                vec![there(Sound::Crash, at).level(level).pitch(pitch)]
            }
            EventKind::Crashed { at, .. } => vec![
                there(Sound::Crash, at).level(1.3).pitch(0.5),
                there(Sound::BigBlast, at).level(0.9).pitch(0.6),
                there(Sound::Crumple, at).pitch(0.6),
            ],
            EventKind::Threw { .. } => vec![place(Sound::Whip).level(1.2).pitch(0.5), place(Sound::Launch).level(0.7).pitch(1.4)],
            // Two launches come to a dead stop against each other, and both roar on.
            EventKind::HeadOn { at, .. } => vec![
                there(Sound::Ram, at).level(1.4).pitch(0.6),
                there(Sound::Clash, at).level(1.2).pitch(0.6),
                there(Sound::Launch, at).level(1.1).pitch(0.7),
            ],
            EventKind::Shoved => vec![place(Sound::QuickBoost).level(1.2).pitch(1.25)],
            EventKind::SmashedThrough { at, .. } => vec![
                there(Sound::BigBlast, at).level(1.3).pitch(0.6),
                there(Sound::Crash, at).level(1.3).pitch(0.6),
                there(Sound::Launch, at).level(1.1).pitch(1.3),
            ],
            // It goes off between them, and nobody goes on.
            EventKind::BlownApart { at, .. } => vec![
                there(Sound::BigBlast, at).level(1.4).pitch(0.5),
                there(Sound::FuelTank, at).level(1.1).pitch(0.6),
                there(Sound::Crumple, at).pitch(0.6),
            ],
            // Servos that howl, and nothing comes of it.
            EventKind::Strained => vec![place(Sound::SpinUp).level(0.7).pitch(1.8)],
            EventKind::BrokeFree { .. } => vec![place(Sound::Clash).level(1.2).pitch(0.7), place(Sound::Launch).pitch(1.3)],
            EventKind::Slipped { .. } => vec![place(Sound::Whip).level(1.2).pitch(0.8)],
            EventKind::Righted => vec![place(Sound::QuickBoost).level(0.8).pitch(0.8)],
            EventKind::Staggered => vec![place(Sound::Stagger)],
            // A blast in the shoulder, and metal that gives.
            EventKind::LostArm { .. } => vec![
                place(Sound::BigBlast).level(0.8).pitch(1.25),
                place(Sound::Crumple).level(1.2).pitch(1.1),
                place(Sound::Snap).level(1.1).pitch(0.7),
            ],
            // The roar of the exhaust, and what it does to the armor.
            EventKind::Backwash { .. } => vec![place(Sound::Launch).level(1.3).pitch(0.6), place(Sound::Armor).pitch(0.7)],
            EventKind::Struck { .. } => vec![place(Sound::Thunder), place(Sound::Armor)],
            // A light mech goes up in one blast, not in a row of them.
            EventKind::Destroyed { .. } if event.mech >= world.first_fixture() => {
                let fixture = &world.fixtures()[event.mech - world.first_fixture()];
                match fixture.kind {
                    FixtureKind::Lamp => {
                        vec![place(Sound::Destroyed).level(1.4).pitch(0.6), place(Sound::FuelTank).level(1.4).pitch(0.5)]
                    }
                    // The last of those that a rocket's way is barred with takes its whole ship along.
                    FixtureKind::Generator if world.rocket().is_some() && is_won(world) => vec![
                        Play::here(Sound::Destroyed).level(1.4).pitch(0.5),
                        Play::here(Sound::FuelTank).level(1.4).pitch(0.42),
                        Play::here(Sound::Discharge).pitch(0.6),
                    ],
                    // Its leg going is an event of its own.
                    FixtureKind::Ankle => vec![place(Sound::FuelTank).pitch(0.7)],
                    FixtureKind::Lock => vec![place(Sound::BigBlast).pitch(0.7), place(Sound::Snap).pitch(0.6)],
                    FixtureKind::Furnace => vec![
                        Play::here(Sound::Destroyed).level(1.2).pitch(0.6),
                        Play::here(Sound::Pour).level(1.2).pitch(0.7),
                        Play::here(Sound::Crumple).pitch(0.4),
                    ],
                    FixtureKind::Dynamo => vec![
                        place(Sound::FuelTank).level(1.3).pitch(0.8),
                        place(Sound::Discharge).level(1.1).pitch(0.7),
                        place(Sound::Crumple).pitch(0.6),
                    ],
                    // It groans as it goes, all the way up to the lamp.
                    FixtureKind::Brace => vec![
                        place(Sound::Snap).level(1.4).pitch(0.4),
                        huge(ears, fixture.position, Sound::Crumple).level(1.4).pitch(0.3),
                        huge(ears, fixture.position, Sound::Crash).level(0.9).pitch(0.4),
                    ],
                    FixtureKind::Hinge => vec![
                        place(Sound::Snap).level(1.5).pitch(0.32),
                        place(Sound::BigBlast).pitch(0.6),
                        huge(ears, fixture.position, Sound::Crumple).level(1.5).pitch(0.22),
                    ],
                    FixtureKind::Generator => vec![place(Sound::FuelTank).level(1.2), place(Sound::Discharge).level(0.8)],
                    FixtureKind::Drive => vec![place(Sound::FuelTank).level(1.4).pitch(0.6), place(Sound::Discharge).pitch(0.7)],
                    // The last thing there is to hear, and heard as if it were right here.
                    FixtureKind::Heart => vec![
                        Play::here(Sound::Destroyed).level(1.4).pitch(0.5),
                        Play::here(Sound::FuelTank).level(1.4).pitch(0.42),
                        Play::here(Sound::Discharge).pitch(0.6),
                    ],
                    _ => vec![place(Sound::BigBlast)],
                }
            }
            EventKind::WreckBurst { at, reach } => {
                let large = float(reach) / 40.0;
                vec![there(Sound::FuelTank, at).level((0.6 + 0.4 * large).min(1.3)).pitch(1.0 / (0.6 + 0.4 * large))]
            }
            EventKind::Destroyed { .. } if !world.is_mech(event.mech) => vec![place(Sound::BigBlast).pitch(0.8)],
            EventKind::Destroyed { .. } => vec![place(Sound::Destroyed)],
            // The blast that would have been the end of it, and the engines that take it away.
            EventKind::Withdrew { .. } if world.comes_and_goes(event.mech) => {
                vec![place(Sound::BigBlast), place(Sound::Crumple).pitch(0.7)]
            }
            EventKind::Withdrew { .. } => vec![place(Sound::BigBlast), place(Sound::Launch).pitch(0.85)],
            // Something in it gives, and something else wakes up.
            EventKind::Turned => vec![
                place(Sound::Crumple).level(1.1).pitch(0.8),
                place(Sound::Vent).level(1.2).pitch(0.7),
                place(Sound::CoreReady).pitch(0.7),
            ],
            // It goes down, and then everything in it starts once more.
            EventKind::Rises => {
                vec![place(Sound::BigBlast), place(Sound::Crumple).pitch(0.6), place(Sound::PowerUp).level(1.2).pitch(0.6)]
            }
            // What a storm has of its own is thunder.
            EventKind::TakesOff if world.rival(event.mech).is_some_and(|rival| rival.ace == Ace::Merrin) => {
                vec![place(Sound::Launch).level(1.2), place(Sound::Thunder).level(1.2).pitch(0.8)]
            }
            EventKind::TakesOff => vec![place(Sound::Launch).level(1.2).pitch(0.85)],
            EventKind::Respawned => only_mine(Sound::PowerUp),
            EventKind::GoalReached { .. } => {
                let mut plays = vec![Play::here(Sound::PowerUp)];
                let step = world.mission.as_ref().and_then(|mission| mission.goal()).and_then(|goal| goal.step);
                match step {
                    // Something far up in space opens fire.
                    Some(Step::Torches) => plays.extend([
                        Play::here(Sound::Thunder).level(1.2).pitch(0.5),
                        Play::here(Sound::Discharge).level(1.1).pitch(0.45),
                    ]),
                    Some(Step::Caught) => plays.push(Play::here(Sound::Armor).level(1.2).pitch(0.6)),
                    Some(Step::LiftsOff) => plays.extend([
                        Play::here(Sound::Destroyed).level(1.4).pitch(0.42),
                        Play::here(Sound::Launch).level(1.4).pitch(0.32),
                        Play::here(Sound::Crumple).pitch(0.35),
                    ]),
                    Some(Step::DropsBoosters) => plays.push(Play::here(Sound::FuelTank).level(1.3).pitch(0.45)),
                    Some(Step::Floats) => plays.push(Play::here(Sound::Vent).level(1.3).pitch(0.45)),
                    Some(Step::Raids) | None => {}
                }
                plays
            }
            // One engine after the other catches.
            EventKind::Ignited => {
                vec![Play::here(Sound::FuelTank).level(1.1).pitch(0.42), Play::here(Sound::Launch).level(1.2).pitch(0.4)]
            }
            EventKind::HeldBack => vec![Play::here(Sound::Vent).level(1.3).pitch(0.4)],
            // Hundreds of metres of steel, so it carries further than anything else that breaks.
            // Several of them go at once from a rocket, and that is heard as one.
            EventKind::BrokeAway { .. } if world.rocket().is_some() => Vec::new(),
            EventKind::BrokeAway { section } => {
                let at = ears.offset(world.sections()[section].at).map(|part| part * 0.45);
                vec![Play::at(Sound::FuelTank, at).level(1.2).pitch(0.48), Play::at(Sound::Crumple, at).level(1.2).pitch(0.4)]
            }
            // The whole hall, from its far end to the door.
            EventKind::HallGoes { .. } => {
                vec![Play::here(Sound::FuelTank).level(1.3).pitch(0.42), Play::here(Sound::Crumple).level(1.1).pitch(0.36)]
            }
            EventKind::KickedIn => {
                let at = ears.offset(world.mechs[event.mech].position).map(|part| part * 0.5);
                vec![
                    Play::at(Sound::FuelTank, at).level(1.1).pitch(0.6),
                    Play::at(Sound::Crash, at).level(1.3).pitch(0.5),
                    Play::at(Sound::Crumple, at).level(1.1).pitch(0.55),
                ]
            }
            // It tears from one end to the other, and then all of its air goes.
            EventKind::SideGoes => vec![
                Play::here(Sound::Snap).level(1.4).pitch(0.35),
                Play::here(Sound::FuelTank).level(1.4).pitch(0.33),
                Play::here(Sound::Crumple).level(1.3).pitch(0.3),
                Play::here(Sound::Vent).level(1.4).pitch(0.28),
            ],
            EventKind::GivesWay { loose } | EventKind::CameDown { loose } => {
                let prop = candlemas::prop_of(loose);
                let at = ears.offset(world.arena.props()[prop].solid.middle()).map(|part| part * 0.7);
                match (event.kind, candlemas::is_girder(loose)) {
                    (EventKind::GivesWay { .. }, true) => vec![Play::at(Sound::Snap, at).pitch(0.6)],
                    (EventKind::GivesWay { .. }, false) => vec![Play::at(Sound::Rubble, at).level(0.7).pitch(0.7)],
                    (_, true) => {
                        vec![Play::at(Sound::Crumple, at).level(1.2).pitch(0.62), Play::at(Sound::Rubble, at).pitch(0.55)]
                    }
                    (_, false) => vec![Play::at(Sound::Crumple, at).level(0.9).pitch(0.5)],
                }
            }
            EventKind::Crushed { .. } => vec![there(Sound::Armor, world.mechs[event.mech].position).level(1.3).pitch(0.6)],
            // What the fortress that walks does is heard as if it were nearer than it is, for its size.
            EventKind::SparLifts { spar } => {
                let at = world.giant.as_ref().map_or(Vec3Fp::ZERO, |giant| giant.spars[spar].foot);
                vec![huge(ears, at, Sound::SpinUp).level(0.8).pitch(0.32), huge(ears, at, Sound::Vent).level(0.6).pitch(0.45)]
            }
            EventKind::Footfall { at, .. } => vec![
                huge(ears, at, Sound::FuelTank).level(1.3).pitch(0.36),
                huge(ears, at, Sound::Crash).level(1.2).pitch(0.4),
                huge(ears, at, Sound::Rubble).level(0.9).pitch(0.5),
            ],
            EventKind::SparBroke { spar } => {
                let at = world.giant.as_ref().map_or(Vec3Fp::ZERO, |giant| giant.spars[spar].foot);
                vec![huge(ears, at, Sound::Snap).level(1.4).pitch(0.4), huge(ears, at, Sound::Crumple).level(1.3).pitch(0.36)]
            }
            // It comes down along its whole length. The middle of that is as good as any.
            EventKind::SparFell { from, to } => {
                let at = from + (to - from).scaled(Fp::ONE / 2);
                vec![
                    huge(ears, at, Sound::FuelTank).level(1.4).pitch(0.33),
                    huge(ears, at, Sound::Crash).level(1.3).pitch(0.36),
                    huge(ears, at, Sound::Rubble).level(1.2).pitch(0.4),
                ]
            }
            // Iron slams shut over the fire.
            EventKind::FurnaceShuts => vec![
                place(Sound::Crash).level(1.3).pitch(0.5),
                place(Sound::BigBlast).level(1.1).pitch(0.6),
                Play::here(Sound::Whistle).level(0.9).pitch(0.5),
            ],
            // Its jaws come apart, it breathes in, and then it burns. The hum that goes with that is in `levels`.
            EventKind::MawOpens => vec![
                Play::here(Sound::Whistle).level(0.8).pitch(0.24),
                huge(ears, port(world), Sound::Vent).level(1.0).pitch(0.4),
                huge(ears, port(world), Sound::SpinUp).level(0.9).pitch(0.3),
            ],
            EventKind::MawFires => {
                vec![Play::here(Sound::Ray).level(1.4).pitch(0.42), Play::here(Sound::BigBlast).level(1.2).pitch(0.4)]
            }
            // The ground goes up behind it.
            EventKind::MawCarves { at, .. } if world.tick.is_multiple_of(12) => {
                vec![huge(ears, at, Sound::Blast).level(1.1).pitch(0.5), huge(ears, at, Sound::Rubble).level(0.8).pitch(0.5)]
            }
            EventKind::MawCarves { .. } => Vec::new(),
            EventKind::Groans => {
                vec![Play::here(Sound::Whistle).level(0.7).pitch(0.3), Play::here(Sound::Crumple).level(1.1).pitch(0.27)]
            }
            EventKind::GiantDown { .. } => vec![
                Play::here(Sound::FuelTank).level(1.4).pitch(0.3),
                Play::here(Sound::Crumple).level(1.4).pitch(0.3),
                Play::here(Sound::Rubble).level(1.2).pitch(0.36),
            ],
            // A horn, as a warning.
            EventKind::HeaveComes => {
                vec![Play::here(Sound::Bell).level(0.8).pitch(0.5), Play::here(Sound::Gather).level(0.7).pitch(0.6)]
            }
            EventKind::Heaves => {
                vec![Play::here(Sound::Crumple).level(1.1).pitch(0.42), Play::here(Sound::Crash).level(0.9).pitch(0.45)]
            }
            EventKind::ShakenOff => vec![place(Sound::Stagger), place(Sound::Crash).pitch(0.7)],
            EventKind::BladeBites { .. } => {
                vec![place(Sound::Rend).level(1.2).pitch(0.6), place(Sound::Crumple).level(0.8).pitch(0.7)]
            }
            EventKind::CutThrough { seam } => {
                let at = world.seams()[seam].middle();
                vec![huge(ears, at, Sound::FuelTank).level(1.2).pitch(0.5), huge(ears, at, Sound::Snap).level(1.3).pitch(0.4)]
            }
            // Heard through the hull that everybody is on.
            EventKind::ArmParts => vec![
                Play::here(Sound::Destroyed).level(1.4).pitch(0.38),
                Play::here(Sound::Crumple).level(1.4).pitch(0.28),
                Play::here(Sound::Snap).level(1.2).pitch(0.3),
            ],
            EventKind::PairStrains { pair } => {
                let at = world.sections()[pair * 2].at;
                vec![huge(ears, at, Sound::Whistle).level(0.7).pitch(0.32), huge(ears, at, Sound::Crumple).pitch(0.3)]
            }
            EventKind::GiantBlew { .. } => vec![
                Play::here(Sound::Destroyed).level(1.4).pitch(0.42),
                Play::here(Sound::FuelTank).level(1.4).pitch(0.27),
                Play::here(Sound::Discharge).pitch(0.5),
            ],
            EventKind::CrawlerBlew { at, .. } => vec![
                huge(ears, at, Sound::Discharge).level(1.2).pitch(0.6),
                huge(ears, at, Sound::FuelTank).level(1.4).pitch(0.3),
                huge(ears, at, Sound::Destroyed).level(1.3).pitch(0.45),
            ],
            EventKind::Slams { at } => vec![
                huge(ears, at, Sound::Crash).level(1.4).pitch(0.4),
                huge(ears, at, Sound::FuelTank).level(1.2).pitch(0.42),
                huge(ears, at, Sound::Rubble).level(1.0).pitch(0.5),
            ],
            // The hum that goes with it is in `levels`.
            EventKind::GreatShotGathers => vec![Play::here(Sound::CannonCharge).level(0.9).pitch(0.3)],
            EventKind::GreatShotFired => {
                vec![Play::here(Sound::Ray).level(1.4).pitch(0.55), Play::here(Sound::Discharge).pitch(0.75)]
            }
            EventKind::Engulfed => vec![
                Play::here(Sound::BigBlast).level(1.5).pitch(0.45),
                Play::here(Sound::FuelTank).level(1.4).pitch(0.35),
                Play::here(Sound::Launch).level(1.2).pitch(0.5),
            ],
            EventKind::TanksDropped => vec![Play::here(Sound::Snap), Play::here(Sound::Crumple).level(0.7)],
            EventKind::OnTheDrop(moment) => match moment {
                Moment::Went(flak) if flak.piece => vec![huge(ears, flak.at, Sound::Passing).level(0.9).pitch(1.5)],
                Moment::Went(flak) => vec![there(Sound::BigBlast, flak.at).level(1.1).pitch(0.75)],
                Moment::ShellLost { at } => {
                    vec![huge(ears, at, Sound::FuelTank).level(1.1).pitch(0.6), huge(ears, at, Sound::Crumple).pitch(0.6)]
                }
                // The bolts, and then the wind.
                Moment::BrokeOut { well } => vec![
                    Play::here(Sound::Snap).level(1.4).pitch(0.6),
                    Play::here(Sound::Launch).level(if well { 1.4 } else { 1.0 }).pitch(0.7),
                    Play::here(Sound::Crumple).level(1.0).pitch(0.8),
                ],
                Moment::ShellStruck { at, .. } => vec![
                    huge(ears, at, Sound::BigBlast).level(1.6).pitch(0.4),
                    huge(ears, at, Sound::Crash).level(1.4).pitch(0.4),
                    huge(ears, at, Sound::Rubble).level(1.2).pitch(0.5),
                ],
                Moment::Alarm => {
                    let at = Vec3Fp::ints(-215, 170, -330);
                    vec![
                        huge(ears, at, Sound::Bell).level(1.3).pitch(0.8),
                        huge(ears, at, Sound::Discharge).level(0.7).pitch(0.6),
                    ]
                }
                Moment::Wakes => vec![place(Sound::PowerUp).level(0.9).pitch(1.2)],
                Moment::CarrierStarts => {
                    let at = Vec3Fp::ints(0, 40, -520);
                    vec![huge(ears, at, Sound::SpinUp).level(1.4).pitch(0.35), huge(ears, at, Sound::CannonCharge).pitch(0.28)]
                }
                Moment::CarrierLifts => {
                    let at = Vec3Fp::ints(0, 40, -520);
                    vec![
                        huge(ears, at, Sound::Launch).level(1.6).pitch(0.38),
                        huge(ears, at, Sound::Crumple).level(1.2).pitch(0.3),
                    ]
                }
                Moment::CarrierDown { at } => vec![
                    huge(ears, at, Sound::Destroyed).level(1.6).pitch(0.4),
                    huge(ears, at, Sound::FuelTank).level(1.6).pitch(0.27),
                    huge(ears, at, Sound::Crash).level(1.5).pitch(0.3),
                    huge(ears, at, Sound::Rubble).level(1.3).pitch(0.35),
                ],
            },
            EventKind::Goals(news) => goals(world, self.me, ears, news),
            EventKind::InTheStorm(what) => match what {
                // Snow slides off it, and then its engine catches.
                Blizzard::Wakes => vec![place(Sound::Rubble).level(0.5).pitch(1.5), place(Sound::PowerUp).level(0.8).pitch(1.1)],
                Blizzard::SnowBreaks { shelf } => {
                    vec![there(Sound::IceCrack, shelf_at(world, shelf)).level(1.3).pitch(0.7)]
                }
                Blizzard::SnowLands { shelf } => {
                    let at = Vec3Fp { y: Fp::ZERO, ..shelf_at(world, shelf) };
                    vec![
                        huge(ears, at, Sound::Rubble).level(1.3).pitch(0.55),
                        huge(ears, at, Sound::Crash).level(0.7).pitch(0.35),
                    ]
                }
                Blizzard::Opens { at } => vec![huge(ears, at, Sound::Bell).level(1.2).pitch(1.5)],
                Blizzard::Feeds { at } => vec![huge(ears, at, Sound::CannonCharge).level(1.2).pitch(0.5)],
                Blizzard::Shivers => {
                    let at = hearthside::BUNKER;
                    vec![
                        huge(ears, at, Sound::IceCrack).level(1.3).pitch(0.45),
                        huge(ears, at, Sound::Rubble).level(0.8).pitch(0.4),
                    ]
                }
                Blizzard::Holds { .. } => vec![Play::here(Sound::Bell).level(1.0).pitch(0.7)],
                // The last one brings all of it down.
                Blizzard::Cracks { nth, at } => {
                    let deep = if nth == 3 { 0.7 } else { 1.0 };
                    vec![
                        huge(ears, at, Sound::IceCrack).level(1.6).pitch(0.5 * deep),
                        huge(ears, at, Sound::BigBlast).level(1.3).pitch(0.6 * deep),
                        huge(ears, at, Sound::Crumple).level(1.2).pitch(0.45 * deep),
                    ]
                }
            },
            EventKind::InTheDeep(what) => match what {
                Undersea::Wakes => {
                    vec![place(Sound::Bubbles).level(0.8).pitch(0.8), place(Sound::PowerUp).level(0.8).pitch(0.9)]
                }
                // The water carries it, and closes over it again behind the first bang.
                Undersea::MineGoes { at } => vec![
                    huge(ears, at, Sound::BigBlast).level(1.3).pitch(0.5),
                    huge(ears, at, Sound::FuelTank).level(0.9).pitch(0.34),
                    huge(ears, at, Sound::Bubbles).level(1.6).pitch(0.45),
                ],
                Undersea::Freed { at } => vec![
                    there(Sound::Snap, at).level(1.2).pitch(0.7),
                    there(Sound::Bubbles, at).level(1.5).pitch(0.7),
                    Play::here(Sound::Pick).level(1.2).pitch(0.8),
                ],
                Undersea::Filled { at } => vec![there(Sound::GatesClose, at).level(0.8).pitch(0.7)],
                Undersea::Pings { at, armed } => {
                    vec![huge(ears, at, Sound::Sonar).level(if armed { 1.5 } else { 1.2 }).pitch(if armed { 1.0 } else { 0.8 })]
                }
                Undersea::Found => vec![Play::here(Sound::LockedBy).level(1.6).pitch(0.8)],
                Undersea::Missed => vec![],
                Undersea::ShootsIt { from, .. } => vec![huge(ears, from, Sound::Shell).level(1.1).pitch(0.7)],
                // Something that large only has to turn to be heard.
                Undersea::Heard => vec![huge(ears, hunter_at(world), Sound::Groan).level(1.3).pitch(1.25)],
                Undersea::Launches { at } => vec![
                    huge(ears, at, Sound::Release).level(1.5).pitch(0.5),
                    huge(ears, at, Sound::Bubbles).level(1.5).pitch(0.6),
                ],
                Undersea::TorpedoGoes { at } => {
                    vec![huge(ears, at, Sound::BigBlast).level(1.0).pitch(0.7), there(Sound::Bubbles, at).level(1.2).pitch(0.7)]
                }
                Undersea::Drops { at } => vec![there(Sound::Release, at).level(1.1).pitch(0.6)],
                Undersea::ChargeGoes { at } => {
                    vec![there(Sound::BigBlast, at).level(1.1).pitch(0.6), there(Sound::Bubbles, at).level(1.1).pitch(0.6)]
                }
                // Each time it gives a little more.
                Undersea::Strikes { nth, at } => {
                    let deep = if nth == 3 { 0.7 } else { 1.0 };
                    vec![
                        huge(ears, at, Sound::BigBlast).level(1.7).pitch(0.5 * deep),
                        huge(ears, at, Sound::Crumple).level(1.6).pitch(0.32 * deep),
                        huge(ears, hunter_at(world), Sound::Groan).level(2.0).pitch(0.9 * deep),
                        huge(ears, at, Sound::Bubbles).level(1.8).pitch(0.4),
                    ]
                }
                Undersea::Comes => vec![huge(ears, hunter_at(world), Sound::Groan).level(1.8).pitch(1.5)],
                Undersea::Rams => vec![Play::here(Sound::Crash).level(1.4).pitch(0.5), Play::here(Sound::Crumple).pitch(0.5)],
            },
            // Louder and lower the nearer it is to giving way.
            EventKind::PropHit { prop, at } if world.arena.props()[prop].kind == PropKind::Crust => {
                let worn = float(world.props[prop].damage) / float(world.tuning.crust_armor).max(1.0);
                vec![there(Sound::IceCrack, at).level(0.6 + 0.8 * worn).pitch(1.25 - 0.5 * worn)]
            }
            EventKind::PropHit { at, .. } => vec![there(Sound::Armor, at).level(0.7).pitch(0.85)],
            EventKind::WallBroken { hole, .. } => {
                vec![there(Sound::Crumple, hole.middle()).level(1.1).pitch(0.6), there(Sound::Rubble, hole.middle()).pitch(0.7)]
            }
            // It groans while it leans, and lands along its whole length.
            EventKind::WallFalls { block, .. } => {
                let at = block.middle();
                vec![huge(ears, at, Sound::Snap).level(1.2).pitch(0.42), huge(ears, at, Sound::Crumple).level(1.2).pitch(0.34)]
            }
            EventKind::WallFell { lies, .. } => {
                let at = lies.middle();
                vec![
                    huge(ears, at, Sound::FuelTank).level(1.3).pitch(0.36),
                    huge(ears, at, Sound::Crash).level(1.3).pitch(0.4),
                    huge(ears, at, Sound::Rubble).level(1.2).pitch(0.45),
                ]
            }
            // The same of something greater: a crack to turn round for, a long groan, and then the ground.
            EventKind::LandmarkCracks { landmark } => {
                let at = world.arena.landmarks[landmark].blocks[0].middle();
                vec![huge(ears, at, Sound::Snap).level(1.3).pitch(0.5), huge(ears, at, Sound::Crumple).level(0.9).pitch(0.42)]
            }
            EventKind::LandmarkFalls { landmark, .. } => {
                // A blade goes through it with a hiss and a long ring, and only then does it begin to groan.
                if let Some([_, at]) = world.wear(landmark).cut {
                    return vec![
                        huge(ears, at, Sound::Sever).level(1.2).pitch(0.7),
                        huge(ears, at, Sound::Crumple).level(1.2).pitch(0.24),
                        huge(ears, at, Sound::Rubble).level(0.6).pitch(0.4),
                    ];
                }
                let at = world.arena.landmarks[landmark].blocks[0].middle();
                vec![
                    huge(ears, at, Sound::Snap).level(1.4).pitch(0.34),
                    huge(ears, at, Sound::Crumple).level(1.5).pitch(0.24),
                    huge(ears, at, Sound::Rubble).level(1.0).pitch(0.4),
                ]
            }
            // Through the wall and out of it, as fast as that is.
            EventKind::BurstIn { at, .. } => {
                vec![huge(ears, at, Sound::Sever).level(1.3).pitch(0.9), huge(ears, at, Sound::Crash).level(1.1).pitch(0.62)]
            }
            EventKind::BurstOut { at, .. } => vec![
                huge(ears, at, Sound::BigBlast).level(1.0).pitch(0.7),
                huge(ears, at, Sound::Crumple).level(1.2).pitch(0.5),
                huge(ears, at, Sound::Rubble).level(1.2).pitch(0.6),
            ],
            // What only slips grinds, and stops.
            EventKind::LandmarkFell { landmark } if world.arena.landmarks[landmark].fate == Fate::Slips => {
                let at = world.lies(landmark);
                vec![huge(ears, at, Sound::Crash).level(0.7).pitch(0.34), huge(ears, at, Sound::Rubble).level(0.7).pitch(0.42)]
            }
            EventKind::LandmarkFell { landmark } => {
                let at = world.lies(landmark);
                vec![
                    huge(ears, at, Sound::BigBlast).level(1.5).pitch(0.4),
                    huge(ears, at, Sound::Crash).level(1.6).pitch(0.3),
                    huge(ears, at, Sound::Rubble).level(1.5).pitch(0.36),
                ]
            }
            EventKind::PropBroken { prop, at, cut, .. } => {
                if world.arena.props()[prop].kind == PropKind::Crust {
                    return vec![there(Sound::IceBreak, at)];
                }
                let breaks = match world.arena.props()[prop].kind {
                    PropKind::Cargo | PropKind::Gate | PropKind::Section | PropKind::Girder | PropKind::Spar => Sound::Crumple,
                    PropKind::Tank => Sound::FuelTank,
                    PropKind::Mast => Sound::Snap,
                    PropKind::Barrier | PropKind::House | PropKind::Tower | PropKind::Crust => Sound::Rubble,
                };
                if cut {
                    // Light goes through it, and the rest is heard as it comes down.
                    return vec![there(Sound::Rend, at).level(0.8).pitch(1.25), there(breaks, at).level(0.55).pitch(0.7)];
                }
                vec![there(breaks, at)]
            }
        }
    }

    /// What comes of time going by: footfalls and warnings.
    pub fn pass(&mut self, world: &World, ears: &Ears, seconds: f32) -> Vec<Play> {
        let mut plays = Vec::new();
        // The moment to let go of a charge can be heard, too.
        let moment = world.mechs[self.me].at_the_moment(&world.tuning_of(self.me));
        if moment && !self.moment {
            plays.push(Play::here(Sound::Recovered).level(0.6).pitch(1.7));
        }
        self.moment = moment;
        // And so can the ring that is about to shut on it: one tick of a clock before, and one as it does.
        let rings = world.grip(self.me).is_some_and(|grip| !grip.wasted && grip.left < 12 && grip.left > -3);
        let tolls = rings || world.bind(self.me).is_some_and(|bind| bind.pressed.is_none() && bind.left < 12);
        if tolls && !self.tolls {
            plays.push(Play::here(Sound::Recovered).level(0.9).pitch(1.4));
        }
        self.tolls = tolls;
        self.next_strain -= seconds;
        if self.next_strain <= 0.0 {
            let locked = world.mechs.iter().enumerate().filter(|(index, mech)| mech.grab.locked_with() > Some(*index));
            for (index, mech) in locked {
                // Metal that gives a little more each time, higher and higher up to where it has to burst.
                let bind = world.bind(index).expect("it is locked");
                let tight = 1.0 - (bind.left as f32 / f32::from(bind.whole)).clamp(0.0, 1.0);
                let at = ears.offset((mech.middle() + world.mechs[bind.with].middle()).scaled(Fp::ONE / 2));
                plays.extend([
                    Play::at(Sound::Rend, at).level(0.45 + 0.45 * tight).pitch(0.55 + 0.75 * tight),
                    Play::at(Sound::Crackle, at).level(0.5 + 0.5 * tight).pitch(0.6 + 0.5 * tight),
                    Play::at(Sound::Launch, at).level(0.25 + 0.4 * tight).pitch(0.6 + 0.5 * tight),
                ]);
                self.next_strain = 0.16;
            }
        }
        self.next_scrape -= seconds;
        if self.next_scrape <= 0.0 {
            let scraped = world.mechs.iter().filter(|mech| mech.grab.scrapes);
            let plays_before = plays.len();
            plays.extend(scraped.flat_map(|mech| {
                let at = ears.offset(mech.position);
                // Deeper and louder the faster it goes.
                let hard = (mech.velocity.length().to_num::<f32>() / 270.0).min(1.2);
                [
                    Play::at(Sound::Rend, at).level(0.3 + 0.4 * hard).pitch(0.75 - 0.25 * hard),
                    Play::at(Sound::Crumple, at).level(0.45 * hard).pitch(0.4),
                    Play::at(Sound::Crackle, at).level(0.3 + 0.5 * hard).pitch(0.7),
                ]
            }));
            if plays.len() > plays_before {
                self.next_scrape = 0.14;
            }
        }
        self.walked.resize(world.mechs.len(), 0.0);
        for (index, mech) in world.mechs.iter().enumerate() {
            let speed = float(mech.velocity.x).hypot(float(mech.velocity.z));
            // On its thrusters it slides rather than walks.
            let walks = mech.alive() && mech.grounded && !mech.loadout.floats() && speed > 4.0 && float(mech.thrust) < 0.2;
            if !walks {
                // The next step comes soon after it starts again.
                self.walked[index] = PACE * 0.6;
                continue;
            }
            self.walked[index] += speed * seconds;
            if self.walked[index] >= PACE {
                self.walked[index] %= PACE;
                let step =
                    if index == self.me { Play::here(Sound::Step) } else { Play::at(Sound::Step, ears.offset(mech.position)) };
                plays.push(step);
            }
        }

        self.spinning.resize(world.mechs.len(), false);
        for (index, mech) in world.mechs.iter().enumerate() {
            let spins = (Slot::MOUNTS.iter().zip(&mech.weapons))
                .any(|(slot, mount)| mount.windup > 0 && matches!(mech.loadout.weapon(*slot), Weapon::Rotary | Weapon::Downpour));
            if spins && !self.spinning[index] {
                let spin = Sound::SpinUp;
                plays.push(if index == self.me { Play::here(spin) } else { Play::at(spin, ears.offset(mech.middle())) });
            }
            self.spinning[index] = spins;
        }

        self.cooling.resize(world.mechs.len(), false);
        for (index, mech) in world.mechs.iter().enumerate() {
            let cools = mech.pouring(&world.rig(index)).is_some_and(|pouring| pouring.vents);
            if cools && !self.cooling[index] && mech.alive() {
                let vent = Sound::Vent;
                plays.push(if index == self.me { Play::here(vent) } else { Play::at(vent, ears.offset(mech.middle())) });
            }
            self.cooling[index] = cools;
        }

        self.burning.resize(world.mechs.len(), false);
        for (index, mech) in world.mechs.iter().enumerate() {
            let burns = ray(world, index).burn > 0.0;
            if self.burning[index] && !burns && mech.alive() {
                let vent = Sound::Vent;
                plays.push(if index == self.me { Play::here(vent) } else { Play::at(vent, ears.offset(mech.middle())) });
            }
            self.burning[index] = burns;
        }
        // They stop with a ring like glass, and close with a crack.
        let hung = world.projectiles.iter().find(|shot| matches!(world.quill(shot), Some(Quill::Hangs(_))));
        let hung = hung.map(|shot| shot.position - shot.off);
        match (self.needles, hung) {
            (None, Some(at)) => plays.push(Play::at(Sound::Clash, ears.offset(at)).level(0.7).pitch(2.1)),
            (Some(at), None) => {
                plays.push(Play::at(Sound::Whip, ears.offset(at)).level(1.3).pitch(0.8));
                plays.push(Play::at(Sound::Reprisal, ears.offset(at)).level(0.5).pitch(1.5));
            }
            _ => {}
        }
        self.needles = hung;
        self.next_sear -= seconds;
        let drags = world.rend().into_iter().flat_map(|rend| rend.drags.iter().flatten()).filter(|drag| drag.hops.is_none());
        let rips = world.ruins.rips.iter().filter_map(|rip| rip.bites());
        let mut cuts = drags.map(|drag| world.seams()[drag.seam].at(drag.at)).chain(rips).peekable();
        if self.next_sear <= 0.0 && (!world.beams.is_empty() || cuts.peek().is_some()) {
            self.next_sear = 0.11;
            let ends = world.beams.iter().filter(|beam| beam.lands && beam.strand % 4 == 0);
            plays.extend(ends.map(|beam| Play::at(Sound::Sear, ears.offset(beam.to))));
            // And metal under a blade that is dragged through it.
            let cuts = cuts.map(|at| ears.offset(at));
            plays.extend(
                cuts.flat_map(|at| [Play::at(Sound::Sear, at).level(1.3).pitch(0.8), Play::at(Sound::Crackle, at).pitch(0.6)]),
            );
        }
        let pour = if world.arena.melts.is_empty() { Pour::Quiet } else { Pour::at(world.tick) };
        // It hangs high over the middle, and all of the forge has to hear it.
        let ladle = |sound| Play::at(sound, ears.offset(Vec3Fp::ints(0, 110, 0)));
        match (self.pour, pour) {
            (Pour::Quiet, Pour::Glows(_)) => plays.push(ladle(Sound::Bell)),
            (Pour::Quiet | Pour::Glows(_), Pour::Falls(_)) => plays.push(ladle(Sound::Pour)),
            _ => {}
        }
        self.pour = pour;
        self.surge(world, ears, &mut plays);
        self.ship_goes(world, &mut plays);
        self.light_falls(world, ears, &mut plays);

        // Whoever comes to grab this one is told of like a missile.
        let grabs = world.grab_threat(self.me);
        let threats: Vec<_> = grabs.into_iter().chain(world.threats(self.me)).collect();
        self.dodge_wait -= seconds;
        self.next_warning -= seconds;
        let alarm = world.alarm(self.me);
        let now = grabs.is_some_and(|grabs| grabs.committed)
            || threats.iter().any(|threat| threat.dodge_now())
            || alarm.is_some_and(|alarm| alarm.now);
        if now || world.blade_after(self.me).is_some() {
            if self.dodge_wait <= 0.0 {
                plays.push(Play::here(Sound::Dodge));
            }
            self.dodge_wait = 0.5;
        } else if let Some(first) = threats.first() {
            // Faster and faster, and a little higher, as they close in.
            let soon = float(first.seconds);
            if self.next_warning <= 0.0 && self.dodge_wait <= 0.0 {
                plays.push(Play::here(Sound::Incoming).pitch(1.0 + 0.25 * (1.0 - soon / 2.0).max(0.0)));
                self.next_warning = (soon * 0.24).clamp(0.07, 0.42);
            }
        } else if alarm.is_some() && self.next_warning <= 0.0 && self.dodge_wait <= 0.0 {
            // Even beats, until it is time.
            plays.push(Play::here(Sound::Incoming).pitch(0.8));
            self.next_warning = 0.16;
        }
        plays
    }

    /// The burning ship goes up in one blast after the other, nearer and nearer, and breaks with the loudest.
    fn ship_goes(&mut self, world: &World, plays: &mut Vec<Play>) {
        if let Some(ticks) = world.arm_goes() {
            // It opens from its crown to its neck, seen from far off, and the last of that is the loudest.
            const FIRST: u32 = 180;
            const EACH: u32 = 20;
            let due = (ticks.saturating_sub(FIRST) / EACH).min(9);
            if due > self.booms {
                self.booms = due;
                let (level, pitch) = if due == 9 { (1.5, 0.28) } else { (0.75, 0.4 + 0.05 * (due * 3 % 4) as f32) };
                plays.push(Play::here(Sound::FuelTank).level(level).pitch(pitch));
                plays.push(Play::here(Sound::Crumple).level(level * 0.7).pitch(0.3));
            }
            return;
        }
        let Some(ticks) = world.ship_goes() else {
            self.booms = 0;
            return;
        };
        let due = (ticks.saturating_sub(60) / 16).min(36);
        if due <= self.booms {
            return;
        }
        // The first of them if some were missed: all at once they would only be loud.
        self.booms = due;
        let near = ticks as f32 / candlemas::BREAKS[1] as f32;
        let breaks = candlemas::BREAKS.iter().any(|tick| (ticks..ticks + 16).contains(tick));
        let (level, pitch) = if breaks { (1.5, 0.3) } else { (0.35 + 0.35 * near, 0.44 + 0.05 * (due * 7 % 5) as f32) };
        plays.push(Play::here(Sound::FuelTank).level(level).pitch(pitch));
        if breaks || due % 5 == 0 {
            plays.push(Play::here(Sound::Crumple).level(level * 0.8).pitch(0.3));
        }
    }

    /// The lighthouse groans as it goes over, breaks at its neck, lies down on its own fortress, and its lamp goes into the water.
    fn light_falls(&mut self, world: &World, ears: &Ears, plays: &mut Vec<Play>) {
        let Some(ticks) = world.light_falls() else {
            self.falls = 0;
            // Long before that, a horn sounds over the water as the light finds whoever comes.
            let found = world.keep().is_some() && world.tick >= LIGHT_FINDS;
            if found && !self.found && world.tick < LIGHT_FINDS + 60 {
                plays.extend([Play::here(Sound::Bell).level(1.2).pitch(0.4), Play::here(Sound::LockedBy).level(0.8).pitch(0.7)]);
            }
            self.found = found;
            return;
        };
        let last = std::mem::replace(&mut self.falls, ticks);
        let due = |at: u32| last < at && at <= ticks;
        let at = |z: i32| Vec3Fp::ints(0, 60, z);
        let mut some = |z: i32, sounds: &[(Sound, f32, f32)]| {
            plays.extend(sounds.iter().map(|&(sound, level, pitch)| huge(ears, at(z), sound).level(level).pitch(pitch)));
        };
        if due(100) {
            some(-6_600, &[(Sound::Crumple, 1.3, 0.24), (Sound::Rubble, 0.8, 0.4)]);
        }
        if due(200) {
            some(-6_600, &[(Sound::Crumple, 1.5, 0.2), (Sound::Snap, 1.2, 0.34)]);
        }
        if due(LIGHT_BREAKS) {
            some(-6_500, &[(Sound::Destroyed, 1.5, 0.5), (Sound::Snap, 1.5, 0.3)]);
        }
        if due(LIGHT_LANDS) {
            some(-6_300, &[(Sound::BigBlast, 1.6, 0.32), (Sound::Crash, 1.7, 0.26), (Sound::Rubble, 1.6, 0.32)]);
        }
        if due(LIGHT_SPLASHES) {
            some(-5_880, &[(Sound::Vent, 1.6, 0.4), (Sound::Crash, 1.2, 0.36), (Sound::Sear, 1.2, 0.5)]);
        }
    }

    /// The surge is heard from the foot of the cable, and its ring where it goes by.
    fn surge(&mut self, world: &World, ears: &Ears, plays: &mut Vec<Play>) {
        let now = world.arena.surge.map_or(Current::Quiet, |surge| surge.current(world.tick));
        // Much of it comes over the water, so that it is a warning all over the arena.
        let foot = |sound: Sound| Play::at(sound, ears.offset(Vec3Fp::ZERO).map(|part| part * 0.3));
        let ring = match now {
            Current::Runs(radius) => float(radius) - ears.at[0].hypot(ears.at[2]),
            _ => f32::MIN,
        };
        match (self.surge, now) {
            (Current::Quiet, Current::Gathers(_)) => plays.push(foot(Sound::Gather)),
            (Current::Gathers(_), Current::Runs(_)) => plays.push(foot(Sound::Discharge)),
            (Current::Runs(_), Current::Runs(_)) if self.ring < 0.0 && ring >= 0.0 => {
                plays.push(Play::here(Sound::Shock).level(0.5).pitch(0.8));
            }
            _ => {}
        }
        (self.surge, self.ring) = (now, ring);
    }

    /// Everything that goes on, except for the volume and whether the game runs.
    pub fn levels(&self, world: &World, ears: &Ears) -> Levels {
        let mut levels = Levels::default();
        // The player's first, and then the nearest.
        let mut others: Vec<_> = (world.mechs.iter().enumerate())
            .filter(|(index, _)| *index != self.me)
            .map(|(index, mech)| (index, ears.offset(mech.middle())))
            .collect();
        others.sort_by(|a, b| far(&a.1).total_cmp(&far(&b.1)));
        levels.engines[0] = (engine(world, self.me), None);
        for (slot, (index, offset)) in levels.engines[1..MOST_ENGINES].iter_mut().zip(others) {
            *slot = (engine(world, index), Some(offset));
        }

        let me = floats(world.mechs[self.me].middle());
        let (mut rush, mut side) = (0.0, [0.0; 3]);
        for shot in world.projectiles.iter().filter(|shot| matches!(shot.weapon, Weapon::Missile | Weapon::Rocket)) {
            let at = floats(shot.position);
            let away = ((at[0] - me[0]).powi(2) + (at[1] - me[1]).powi(2) + (at[2] - me[2]).powi(2)).sqrt();
            // Your own are already on their way out.
            let share = (1.0 - away / RUSH).max(0.0).powi(2) * if usize::from(shot.owner) == self.me { 0.35 } else { 1.0 };
            rush += share;
            for (side, part) in side.iter_mut().zip(ears.offset(shot.position)) {
                *side += part * share;
            }
        }
        // Sixteen are louder than one, but not sixteen times.
        levels.swarm = (rush / (rush + 1.0), side.map(|part| part / rush.max(1e-6)));
        levels.ship = ship(world, self.me);
        levels.rays[0] = ray(world, self.me);
        let others = (world.mechs.iter().enumerate()).filter(|(index, _)| *index != self.me);
        let others = others.map(|(index, mech)| (ray(world, index), ears.offset(mech.middle())));
        let going = others.filter(|(level, _)| *level != RayLevel::default());
        if let Some((level, at)) = going.min_by(|a, b| far(&a.1).total_cmp(&far(&b.1))) {
            (levels.rays[1], levels.ray_at) = (level, at);
        }
        // The cannon at the end of the dead fleet is louder than any of those, wherever that is.
        if let Some(gnomon) = world.gnomon().filter(|gnomon| gnomon.gathered() > 0) {
            let burns = gnomon.phase == GnomonPhase::Burns;
            let charge = if burns { 0.0 } else { float(gnomon.gathered()) };
            levels.rays[1] = RayLevel { charge, burn: f32::from(u8::from(burns)) };
            levels.ray_at = ears.offset(world.mechs[self.me].middle() - gnomon.way.scaled(Fp::from_num(40)));
        }
        if let Some((level, at)) = maw(world, ears) {
            (levels.rays[1], levels.ray_at) = (level, at);
        }
        levels.roar = roar(world, me, ears);
        // It takes the air in the last hall of the burning ship a while to get out.
        let torn = world.blaze().filter(|_| world.ship_goes().is_none()).map_or(0, |blaze| blaze.torn);
        levels.airless = ((torn as f32 / TICKS_PER_SECOND as f32 - 1.0) / 8.0).clamp(0.0, 1.0);
        // Water swallows all that is sharp in a sound.
        if world.arena.water {
            levels.airless = UNDER_WATER;
        }
        levels
    }
}

fn is_won(world: &World) -> bool {
    world.mission.as_ref().is_some_and(|mission| mission.outcome == Some(Outcome::Won))
}

/// The hole in the wall of a colony.
const MOUTH: Vec3Fp = Vec3Fp::ints(0, 160, -800);

/// The ship underfoot. Only a ship under way has tracks that run.
fn ship(world: &World, me: usize) -> ShipLevel {
    let (lanes, at) = (&world.arena.lanes, floats(world.mechs[me].position));
    let track = |lane: &mech_sim::Lane| {
        let past = |at: f32, min: Fp, max: Fp| (float(min) - at).max(at - float(max)).max(0.0);
        let beside = past(at[0], lane.min.x, lane.max.x).hypot(past(at[2], lane.min.z, lane.max.z));
        // As far up as it carries a mech, and a little to each side.
        (1.0 - at[1] / float(LANE_REACH)).clamp(0.0, 1.0) * (1.0 - beside / 25.0).max(0.0)
    };
    ShipLevel { drive: f32::from(u8::from(!lanes.is_empty())), track: lanes.iter().map(track).fold(0.0, f32::max) }
}

/// The main gun of the fortress that walks: where its beam leaves it, and what that does and where it comes nearest.
fn port(world: &World) -> Vec3Fp {
    world.giant.as_ref().map_or(Vec3Fp::ZERO, |giant| giant.port())
}

fn maw(world: &World, ears: &Ears) -> Option<(RayLevel, Offset)> {
    let maw = &world.giant.as_ref()?.maw;
    let level = match maw.phase {
        MawPhase::Warns(left) => RayLevel { charge: 1.0 - 0.9 * f32::from(left) / f32::from(MAW_WARNS), burn: 0.0 },
        MawPhase::Burns(_) => RayLevel { charge: 0.0, burn: 1.0 },
        _ => return None,
    };
    Some((level, nearest(ears.offset(port(world)), ears.offset(maw.ends)).map(|part| part * 0.45)))
}

/// Where a line comes nearest to the ears.
fn nearest(from: Offset, to: Offset) -> Offset {
    let way = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let share = (-dot(from, way) / far(&way).max(1.0)).clamp(0.0, 1.0);
    [0, 1, 2].map(|axis| from[axis] + way[axis] * share)
}

/// What a mech's beam cannon is doing, if it carries one.
fn ray(world: &World, index: usize) -> RayLevel {
    // The great shot takes its place.
    if let Some(shot) = world.mission.as_ref().map(|mission| mission.shot).filter(|shot| index == 0 && shot.braces()) {
        return if shot.burning > 0 {
            RayLevel { charge: 0.0, burn: 1.0 }
        } else {
            RayLevel { charge: float(shot.charge).clamp(0.05, 1.0), burn: 0.0 }
        };
    }
    if let Some(seat) = world.gnomon().and_then(|gnomon| gnomon.seat).filter(|_| index == 0) {
        let burns = seat.burning > 0;
        return RayLevel { charge: if burns { 0.0 } else { float(seat.charge) }, burn: f32::from(u8::from(burns)) };
    }
    let (mech, hand) = (&world.mechs[index], Slot::RightHand.mount());
    let mount = &mech.weapons[hand];
    if mech.blade.lit() && mech.alive() {
        // A lit blade hums like a beam that is held back, and higher as it heats up.
        return RayLevel { charge: 0.16 + 0.4 * float(mech.blade.heat).powi(2), burn: 0.0 };
    }
    if mech.alive()
        && let Some(left) = mech.storm(&world.rig(index))
    {
        return RayLevel { charge: if mech.stings() { 0.45 + 0.15 * float(left) } else { 0.25 }, burn: 0.0 };
    }
    if let Some(full) = mech.swelling(&world.rig(index)).filter(|_| mech.alive()) {
        return RayLevel { charge: float(full).max(0.05), burn: 0.0 };
    }
    if mech.beam.is_none() || !mech.alive() {
        RayLevel::default()
    } else if mount.windup > 0 {
        RayLevel { charge: world.charge(index).map_or(0.0, float).clamp(0.05, 1.0), burn: 0.0 }
    } else {
        RayLevel { charge: 0.0, burn: 1.0 }
    }
}

/// The loudest of what the place lets loose, and from where.
fn roar(world: &World, me: [f32; 3], ears: &Ears) -> (f32, Offset) {
    let tick = world.tick;
    let vents = world.arena.vents.iter().map(|vent| (vent.at, VENT, vent.blow(tick)));
    let breach = world.arena.breach.iter().map(|breach| (breach.at, BREACH, breach.blow(tick)));
    let mut loudest = (0.0, [0.0; 3]);
    for (at, reach, blow) in vents.chain(breach) {
        let force = match blow {
            Blow::Quiet => continue,
            Blow::Rumbles(part) => 0.12 + 0.2 * float(part),
            Blow::Erupts(_) => 1.0,
        };
        let away = (float(at.x) - me[0]).hypot(float(at.z) - me[2]);
        let level = force * (1.0 - away / reach).max(0.0);
        if level > loudest.0 {
            loudest = (level, ears.offset(Vec3Fp { x: at.x, y: Fp::ZERO, z: at.z }));
        }
    }
    // The fire of a drive, next to whoever flies along it.
    for (from, long, radius) in world.plumes() {
        let from = floats(from);
        let past = (from[2] - me[2]).max(me[2] - from[2] - float(long)).max(0.0);
        let away = ((from[0] - me[0]).hypot(from[1] - me[1]) - float(radius)).max(0.0).hypot(past);
        let level = 0.8 * (1.0 - away / 320.0).max(0.0);
        if level > loudest.0 {
            loudest = (level, [from[0] - me[0], from[1] - me[1], from[2].max(me[2]) - me[2]]);
        }
    }
    // The fire that comes through the burning ship, or closes in on whoever is in its last hall.
    if let Some(blaze) = world.blaze().filter(|_| world.ship_goes().is_none()) {
        let middle = candlemas::MIDDLE;
        let (x, z) = (me[0] - float(middle.x), me[2] - float(middle.z));
        let out = x.hypot(z).max(1.0);
        let (away, at) = if blaze.is_last() {
            (float(blaze.ring) - out, [x / out * 60.0, 0.0, z / out * 60.0])
        } else {
            (float(blaze.front) - me[2], [0.0, 0.0, 60.0])
        };
        // It is never quite out of hearing.
        let level = 0.16 + 0.5 * (1.0 - away.max(0.0) / 240.0).clamp(0.0, 1.0).powi(2);
        if level > loudest.0 {
            loudest = (level, at);
        }
        // And then its air, as it leaves on the other side.
        let leaves = 0.9 * (1.0 - blaze.torn as f32 / (11.0 * TICKS_PER_SECOND as f32)).max(0.0);
        if blaze.torn > 0 && leaves > loudest.0 {
            loudest = (
                leaves,
                ears.offset(Vec3Fp { x: Fp::from_num(candlemas::WALL), z: world.mechs[0].position.z, y: Fp::from_num(40) }),
            );
        }
    }
    // The engines of a rocket: from its foot, and once it has left the ground through its hull. There is less and less
    // air to hear them in.
    if let Some(launch) = world.rocket().filter(|launch| launch.hull > 0 && launch.floats.is_none())
        && let Some(lit) = launch.ignited
    {
        let catches = ((tick - lit) as f32 / (3.2 * TICKS_PER_SECOND as f32)).min(1.0);
        let level = match launch.lifted {
            None => 0.8 * (1.0 - me[0].hypot(me[2]) / 1_800.0).max(0.2),
            Some(_) => 0.85 - 0.5 * (float(launch.height()) / 24.0).min(1.0),
        };
        if catches * level > loudest.0 {
            loudest = (catches * level, [0.0, -60.0, 0.0]);
        }
    }
    // The air that a falling place burns its way through comes from ahead, and drowns out all the rest in the end.
    if let Some(fall) = world.mission.as_ref().and_then(|mission| mission.fall) {
        let level = 0.85 * ((280.0 - float(fall.height())) / 220.0).clamp(0.0, 1.0).powi(2);
        if level > loudest.0 {
            loudest = (level, [0.0, -30.0, -80.0]);
        }
    }
    // The same round a shell, all the way down, and the engines of the carrier once they burn.
    if let Some(drop) = world.drop() {
        let shell = if world.in_the_shell() { 0.42 + 0.4 * (1.0 - (me[1] - 5_000.0).abs() / 5_000.0).max(0.0) } else { 0.0 };
        let burns = drop.starts.is_some() && drop.crashed.is_none();
        let carrier = if burns { ears.offset(Vec3Fp::ints(0, 40, -520)) } else { [0.0; 3] };
        let near = 1.0 - (carrier.iter().map(|part| part * part).sum::<f32>().sqrt() / 1_200.0).min(1.0);
        let engines = if burns { if drop.lifts.is_some() { 0.9 * near } else { 0.5 * near } } else { 0.0 };
        let (level, at) = if shell > engines { (shell, [0.0, -30.0, 0.0]) } else { (engines, carrier.map(|part| part * 0.3)) };
        if level > loudest.0 {
            loudest = (level, at);
        }
    }
    // And so does the air that two mechs fall through, from below and ahead.
    if let Some(plunge) = world.plunge() {
        let level = 0.8 * float(plunge.heat).powf(1.3);
        if level > loudest.0 {
            loudest = (level, [0.0, -50.0, -60.0]);
        }
    }
    // The air of a colony on its way out, from where it goes and all round whoever is in it.
    if let Some(gale) = world.gale() {
        let hole = ears.offset(MOUTH);
        let near = 1.0 - (hole.iter().map(|part| part * part).sum::<f32>().sqrt() / 1_500.0).min(1.0);
        let level = (float(gale.strength) * (0.3 + 0.45 * near)).min(1.0);
        if level > loudest.0 {
            loudest = (level, hole.map(|part| part * 0.15));
        }
    }
    // A blizzard blows down the street in gusts, and the bunker roars with all that it drinks. Once it is off, both are over.
    if let Some(storm) = world.whiteout().filter(|storm| storm.part != StormPart::Over) {
        let now = tick as f32 / TICKS_PER_SECOND as f32;
        let calms =
            storm.cracked.map_or(1.0, |cracked| (1.0 - (tick - cracked) as f32 / (4.0 * TICKS_PER_SECOND as f32)).max(0.0));
        let gusts = 0.3 + 0.08 * (now * 0.37).sin() + 0.06 * (now * 0.83 + 1.0).sin();
        let bunker = ears.offset(hearthside::BUNKER);
        let far = bunker.iter().map(|part| part * part).sum::<f32>().sqrt();
        let roars = 0.62 * (1.0 - far / 700.0).max(0.0);
        let (level, at) = if roars > gusts {
            (roars, bunker.map(|part| part * 0.3))
        } else {
            (gusts, [ears.right, ears.up, ears.back].map(|axis| dot(axis, UPWIND)))
        };
        if level * calms > loudest.0 {
            loudest = (level * calms, at);
        }
    }
    // The submarine's screw is heard long before it is seen, one blade after another. Once it is over the edge that dies away.
    if let Some(deep) = world.deep() {
        let at = ears.offset(deep.hunter.at);
        let near = (1.0 - dot(at, at).sqrt() / 760.0).max(0.0);
        let now = tick as f32 / TICKS_PER_SECOND as f32;
        let over = if deep.part == DeepPart::Over { (1.0 - (tick - deep.since) as f32 / 480.0).max(0.0) } else { 1.0 };
        let beats = 0.72 + 0.28 * (now * 9.4).sin();
        let level = (0.1 + 0.62 * near.powf(1.4)) * beats * over;
        if level > loudest.0 {
            loudest = (level, at.map(|part| part * 0.3));
        }
    }
    loudest
}

/// How far past a tap the launch was wound up that a mech is in, from 0 to 1.
fn wound_up(world: &World, index: usize) -> Fp {
    world.mechs[index].full_wind(&world.tuning_of(index))
}

/// What a mech's engines are doing.
fn engine(world: &World, index: usize) -> EngineLevel {
    let mech = &world.mechs[index];
    if !world.is_there(index) {
        return EngineLevel::default();
    }
    let tuning = world.tuning_of(index);
    let speed = float(mech.velocity.length());
    let after = if mech.burn_ticks > 0 {
        // A stronger launch burns hotter, and the last moments of it die away.
        let left = f32::from(mech.burn_ticks) / TICKS_PER_SECOND as f32;
        (0.6 + 0.4 * float(mech.charge)) * (left / 0.25).min(1.0)
    } else if mech.dash_ticks > 0 {
        HELD_DASH.max(0.95 * float(world.burns_astern(index)))
    } else if mech.commit.runs() {
        1.0
    } else {
        0.0
    };
    EngineLevel {
        // With its engines cut there is little but the air going by.
        idle: if mech.gliding { 0.35 } else { 1.0 },
        burn: float(mech.thrust).clamp(0.0, 1.0).max(if mech.dashing() { 1.0 } else { 0.0 }),
        lift: if mech.climbing {
            1.0
        } else if mech.hovering {
            0.55
        } else {
            0.0
        },
        charge: if mech.charging { float(mech.charge).clamp(0.05, 1.0) } else { 0.0 },
        after,
        air: ((speed - 15.0) / float(tuning.burn_speed).max(1.0)).clamp(0.0, 1.0).sqrt(),
    }
}
