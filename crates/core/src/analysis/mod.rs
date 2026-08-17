//! Deterministic full and incremental board analysis (Phase 5).
//!
//! [`analyze_full`] is the correctness oracle: it builds the resolved model and
//! computes physical connectivity, per-net responses, the ratsnest, DRC, and the
//! route summary. Phase 5 performs a full rebuild for incremental queries too,
//! so both entry points are byte-identical by construction.

pub mod build;
pub mod model;

pub use build::build_model;
pub use model::{BoardModel, ConductiveObject, CopperKind};
