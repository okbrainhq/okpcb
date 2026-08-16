//! `okpcb-core` — deterministic geometry kernel primitives.
//!
//! Phase 1 contains unit, angle normalization, fixed-point transform, and
//! side-relative layer resolution. Phase 2 adds the pure, deterministic
//! operation reducer and empty-project construction. No I/O, no floats in
//! persisted geometry, and no clock/randomness inside the reducer.

pub mod angle;
pub mod empty_project;
pub mod layer;
pub mod operation_support;
pub mod reduce_error;
pub mod reducer;
pub mod transform;
pub mod units;
