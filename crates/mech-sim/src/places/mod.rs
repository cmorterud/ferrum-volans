//! The places to fight in besides the colony, each in a file of its own.
//!
//! A place for duels lists its near side only. Everything has a twin turned half way round the middle, so
//! neither side starts with the better ground. What a place looks like is in `mech-art`.

pub(crate) mod bulkhead;
pub mod candlemas;
pub mod cantonment;
pub(crate) mod cape;
mod drift;
mod drum;
mod forge;
mod frozen_sea;
mod glacier;
pub(crate) mod gravamen;
pub(crate) mod halyard;
mod headlong;
pub mod hearthside;
pub(crate) mod karman;
pub mod keelrest;
pub(crate) mod outskirts;
mod refinery;
mod shipfall;
pub(crate) mod spaceport;
mod tether;
pub(crate) mod umbra;

pub(crate) use bulkhead::bulkhead;
pub(crate) use candlemas::candlemas;
pub(crate) use cantonment::cantonment;
pub(crate) use cape::cape;
pub(crate) use drift::drift;
pub(crate) use drum::drum;
pub(crate) use forge::forge;
pub(crate) use frozen_sea::frozen_sea;
pub(crate) use glacier::glacier;
pub(crate) use gravamen::gravamen;
pub(crate) use headlong::headlong;
pub(crate) use outskirts::outskirts;
pub(crate) use refinery::refinery;
pub(crate) use shipfall::shipfall;
pub(crate) use tether::{moorings, tether};
