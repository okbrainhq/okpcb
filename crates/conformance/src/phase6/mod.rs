//! Phase 6 conformance suite (BOM/CPL, Gerber/Excellon export, independent
//! parse-back).

pub mod case;
pub mod discover;
pub mod runner;
pub mod target;

pub use case::{Phase6Capability, Phase6Case};
