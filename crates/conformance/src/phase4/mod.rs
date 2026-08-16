//! Phase 4 conformance suite (footprint geometry, outline, board ops, SVG).
//!
//! A private suite: the frozen v1 fixture capability enum has no board-geometry
//! capabilities beyond the lossy `resolve_footprint`/`normalize_outline`, so
//! Phase 4 uses its own private enum and does not modify `fixtures/v1`.

pub mod case;
pub mod discover;
pub mod runner;
pub mod target;

pub use case::{Phase4Capability, Phase4Case};
