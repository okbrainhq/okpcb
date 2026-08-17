//! Phase 5 conformance suite (copper operations, geometry, spatial, clearance,
//! connectivity, ratsnest, DRC, candidate checking, zone/region semantics).

pub mod case;
pub mod discover;
pub mod runner;
pub mod target;

pub use case::{Phase5Capability, Phase5Case};
