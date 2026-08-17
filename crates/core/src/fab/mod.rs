//! Fabrication/assembly metadata domain: the deferred `set_fab_part` and
//! `set_fab_profile` operations plus source-state export-readiness checks.
//!
//! Phase 6 activates the two frozen fab operations so authors can set LCSC,
//! DNP, and rotation-offset state through the public operation API, and it
//! computes the deterministic source diagnostics that gate manufacturing
//! export (BOM/CPL/Gerber/Excellon).

pub mod checks;
pub mod operations;

pub use checks::{FabSource, evaluate_fab_source};
pub use operations::{set_fab_part, set_fab_profile};
