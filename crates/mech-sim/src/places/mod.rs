//! The places to fight in besides the colony, each in a file of its own.
//!
//! A place lists its near side only. Everything has a twin turned half way round the middle, so
//! neither side starts with the better ground. What a place looks like is in `mech-art`.

mod drum;
mod forge;
mod frozen_sea;
mod glacier;
mod refinery;
mod shipfall;
mod tether;

pub(crate) use drum::drum;
pub(crate) use forge::forge;
pub(crate) use frozen_sea::frozen_sea;
pub(crate) use glacier::glacier;
pub(crate) use refinery::refinery;
pub(crate) use shipfall::shipfall;
pub(crate) use tether::tether;
