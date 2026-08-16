//! Phase 3 conformance suite (ERC + wiring SVG).
//!
//! A separate, non-normative suite: the frozen v1 fixture capability enum has
//! no `erc` or `wiring_svg` capability, so Phase 3 uses its own private enum
//! and does not modify `fixtures/v1`.

pub mod case;
pub mod discover;
pub mod runner;
pub mod target;

pub use case::{Phase3Capability, Phase3Case};
