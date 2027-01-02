//! The simulation: one fixed step of 1/60 s at a time, the same bits on every machine.
//!
//! Give [`World::step`] one [`Input`] per mech and it advances one tick. It never draws, plays
//! sound or reads a clock. The same start and the same inputs always reach the same
//! [`World::checksum`], and a [`World`] can be cloned and stepped again from the copy, which is
//! what rollback needs if online play ever comes.

mod aces;
mod acts;
mod arcs;
pub mod arena;
mod arrivals;
mod beacon;
mod beam;
mod blade;
mod blaze;
mod body;
mod bot;
mod brace;
mod breach;
mod burst;
mod coil;
mod collapse;
mod combat;
mod commit;
mod contest;
mod cores;
mod cover;
mod crescent;
mod crust;
mod deep;
mod downpour;
mod drones;
mod drop;
mod duelist;
mod exhaust;
mod fall;
mod fan;
mod fencer;
mod fixtures;
mod flares;
mod fly_in;
mod gale;
mod gates;
mod giant;
mod gnomon;
mod grab;
mod great_shot;
mod greatsword;
mod guard;
mod hammer;
mod harpoon;
mod holes;
mod hulks;
mod hunt;
mod joust;
mod lanes;
mod launch;
mod level;
mod limbs;
pub mod loadout;
mod lure;
pub mod math;
mod maw;
pub mod mech;
mod melts;
mod mirror;
mod mission;
mod moving;
mod nerve;
mod parry;
pub mod parts;
mod pilot;
mod places;
mod plunge;
mod practice;
mod props;
mod prowl;
mod quills;
mod rail;
mod rend;
mod rifle;
mod rip;
mod salvo;
mod shelter;
mod slug;
mod space;
mod stand;
mod stature;
mod stings;
mod storm;
mod style;
mod surge;
mod survival;
mod swath;
mod swell;
mod tell;
mod threat;
mod topple;
mod tower;
mod troops;
pub mod tuning;
mod twin;
mod units;
mod vents;
mod ward;
mod water;
mod whiteout;
mod world;

pub use aces::{Ace, Rival};
pub use acts::{TURNS, Turn};
pub use arena::{Arena, Place, Solid, Stuff};
pub use arrivals::Arrival;
pub use beacon::{BRACE, BRACE_LANDS, DYNAMOS, Dynamo, Keep, LIGHT_BREAKS, LIGHT_FINDS, LIGHT_LANDS, LIGHT_SPLASHES, quarter};
pub use beam::{BITE, Beam};
pub use blade::{Blade, Stance, Strike};
pub use blaze::{Blaze, ENTERS, GROANS, KICKS, SHAKES, hangs_at};
pub use bot::Bot;
pub use breach::Breach;
pub use burst::{Bore, Burst, Meets, Passage, WIDE as BURST_WIDE};
pub use collapse::Falling;
pub use combat::{Projectile, Weapon};
pub use commit::Commit;
pub use contest::{
    BURNS as GUN_BURNS, CELL_OUT, CELLS, COOLS as GUN_COOLS, Contest, Errand, FALLS_FROM as GUN_FALLS_FROM, Job, News,
    Phase as GunPhase, Relay, STRIKES as GUN_STRIKES, SiegeGun,
};
pub use cores::{Core, CoreKind};
pub use crescent::Carving;
pub use deep::{
    Charge, Course as HunterCourse, DRAWS_BREATH, Deep, FUSE as CHARGE_FUSE, HULL, Hunter, KEEL, LONG as HUNTER_LONG,
    Part as DeepPart, Ping, REELS, REFILL, Riser, Torpedo, Undersea, WIDE as HUNTER_WIDE,
};
pub use downpour::Pouring;
pub use drones::{Drone, Volley};
pub use drop::{COMES_DOWN, Drop, FLIES, Flak, Moment, Ride};
pub use fall::{Breath, Chunk, Fall};
pub use fixtures::{Fixture, FixtureKind, Ray};
pub use flares::Flare;
pub use gale::{Gale, LASHES, Lash, SHUTS, Stretch, WALL_BREAKS, Wreck, WreckKind};
pub use giant::{Frame, Gait, Giant, Ring, SPARS, Spar, WARNS as HEAVE_WARNS};
pub use gnomon::{ESCORT, Gnomon, Phase as GnomonPhase, SHIPS, Seat, Ship};
pub use grab::{Grab, Grip, Hold, REACH as ARMS};
pub use great_shot::{GreatShot, NEAR_ENOUGH};
pub use greatsword::{Reaping, Stage, Stroke, Vow};
pub use harpoon::Line;
pub use holes::Ruins;
pub use hulks::Hulk;
pub use hunt::RISES;
pub use joust::{Bind, Shove};
pub use lanes::{Lane, REACH as LANE_REACH};
pub use launch::{Launch, Step, TORCH_FADES, TORCH_WARNS};
pub use level::Level;
pub use limbs::Lost;
pub use loadout::{CHEST, Item, Loadout, Rig, Slot};
pub use math::{Fp, Vec2Fp, Vec3Fp, fp_int};
pub use maw::{Maw, Phase as MawPhase, RADIUS as MAW_RADIUS, WARNS as MAW_WARNS};
pub use mech::{Buttons, Input, Mech, Mount, Part};
pub use melts::{Melt, Pour};
pub use mission::{Goal, Mission, MissionKind, Objective, Outcome};
pub use moving::Moving;
pub use nerve::Nerve;
pub use parry::{Parrying, Strikes};
pub use pilot::Pilot;
pub use places::bulkhead::{GAPS, Piece, TOWER_FOOT, TOWER_TOP};
pub use places::candlemas::{self, HALLS, Hall};
pub use places::cantonment;
pub use places::gravamen::{Lies, Section};
pub use places::halyard::{LEGS, LEVEL as HALYARD_LEVEL, PAIRS, RING, STAYS, Seam};
pub use places::hearthside;
pub use places::keelrest;
pub use places::spaceport::DECKS;
pub use places::umbra::{BORE, BREECH, LEVEL as UMBRA_LEVEL, MUZZLE, SEAT};
pub use plunge::{
    Act, Choice, FALLS, GUNS_GO, HOLDS, OPENS, PARTS as THROWN_APART, Plunge, RUSHES, TURNS as FALL_TURNS, WRECKAGE_GOES,
};
pub use practice::Target;
pub use props::{Prop, PropKind, PropState};
pub use quills::{Bristling, Quill};
pub use rend::{Drag, PARTS as SEAM_PARTS, Rend, STRAINS, bends, goes_at, next_leg};
pub use rip::Rip;
pub use salvo::Marked;
pub use shelter::Met;
pub use slug::Magazine;
pub use space::Space;
pub use stand::{CRAWLERS, Crawler, FIRST_GUN, FIRST_STAY, FRIEND, HEAVIES, Part as StandPart, Stand};
pub use stature::Steep;
pub use storm::Storm;
pub use surge::{Current, Surge};
pub use survival::{Carried, LAP, LEG, Offer, RunStage, Survival, Trial, Upgrade, Upgrades};
pub use threat::{Alarm, Heavy, Threat};
pub use topple::{Fate, Footing, Landmark, Left, STANDS_OUT, Strip, Toppling, Wear};
pub use tower::{Course, FALLS as TOWER_FALLS, PUSHES as TOWER_PUSHES, Tower};
pub use troops::{Army, Battle, Troop, TroopKind};
pub use tuning::{Param, Tuning};
pub use twin::JOINED;
pub use units::{Size, Unit};
pub use vents::{Blow, Vent};
pub use whiteout::{
    BREATH, Blizzard, FALLS as SNOW_FALLS, Gaze, Part as StormPart, STUNNED, Shelf, Shiver, Target as Mark, Whiteout,
};
pub use world::{Event, EventKind, World};

/// Steps per second. Speeds are stored per second and divided by this each step.
pub const TICKS_PER_SECOND: i32 = 60;
