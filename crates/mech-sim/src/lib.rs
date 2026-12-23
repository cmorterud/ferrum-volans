//! The simulation: one fixed step of 1/60 s at a time, the same bits on every machine.
//!
//! Give [`World::step`] one [`Input`] per mech and it advances one tick. It never draws, plays
//! sound or reads a clock. The same start and the same inputs always reach the same
//! [`World::checksum`], and a [`World`] can be cloned and stepped again from the copy, which is
//! what rollback needs if online play ever comes.

mod aces;
mod arcs;
pub mod arena;
mod beam;
mod blade;
mod blaze;
mod body;
mod bot;
mod breach;
mod coil;
mod combat;
mod cores;
mod crescent;
mod crust;
mod drones;
mod duelist;
mod exhaust;
mod fall;
mod fan;
mod fencer;
mod fixtures;
mod flares;
mod gale;
mod gates;
mod giant;
mod great_shot;
mod hammer;
mod harpoon;
mod hulks;
mod lanes;
mod level;
pub mod loadout;
mod lure;
pub mod math;
pub mod mech;
mod melts;
mod mission;
mod nerve;
pub mod parts;
mod pilot;
mod places;
mod props;
mod rail;
mod salvo;
mod space;
mod stings;
mod storm;
mod style;
mod surge;
mod threat;
mod troops;
pub mod tuning;
mod units;
mod vents;
mod ward;
mod world;

pub use aces::{Ace, Rival};
pub use arena::{Arena, Place, Solid, Stuff};
pub use beam::{BITE, Beam};
pub use blade::{Blade, Stance, Strike};
pub use blaze::{Blaze, GROANS, SHAKES, hangs_at};
pub use bot::Bot;
pub use breach::Breach;
pub use combat::{Projectile, Weapon};
pub use cores::{Core, CoreKind};
pub use crescent::Carving;
pub use drones::Drone;
pub use fall::{Chunk, Fall};
pub use fixtures::{Fixture, FixtureKind, Ray};
pub use flares::Flare;
pub use gale::{Gale, SHUTS, WALL_BREAKS, Wreck, WreckKind};
pub use giant::{Frame, Gait, Giant, Ring, SPARS, Spar, WARNS as HEAVE_WARNS};
pub use great_shot::{GreatShot, NEAR_ENOUGH};
pub use harpoon::Line;
pub use hulks::Hulk;
pub use lanes::{Lane, REACH as LANE_REACH};
pub use level::Level;
pub use loadout::{CHEST, Item, Loadout, Rig, Slot};
pub use math::{Fp, Vec2Fp, Vec3Fp, fp_int};
pub use mech::{Buttons, Input, Mech, Mount, Part};
pub use melts::{Melt, Pour};
pub use mission::{Goal, Mission, MissionKind, Objective, Outcome};
pub use nerve::Nerve;
pub use pilot::Pilot;
pub use places::bulkhead::{GAPS, Piece};
pub use places::candlemas::{self, HALLS, Hall};
pub use places::gravamen::{Lies, Section};
pub use props::{Prop, PropKind, PropState};
pub use salvo::Marked;
pub use space::Space;
pub use storm::Storm;
pub use surge::{Current, Surge};
pub use threat::Threat;
pub use troops::{Battle, Troop, TroopKind};
pub use tuning::{Param, Tuning};
pub use units::{Size, Unit};
pub use vents::{Blow, Vent};
pub use world::{Event, EventKind, World};

/// Steps per second. Speeds are stored per second and divided by this each step.
pub const TICKS_PER_SECOND: i32 = 60;
