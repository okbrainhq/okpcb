//! `okpcb-core` — deterministic geometry kernel primitives.
//!
//! Phase 1 contains only unit, angle normalization, fixed-point transform, and
//! side-relative layer resolution. No I/O, no floats in persisted geometry.

pub mod angle;
pub mod layer;
pub mod transform;
pub mod units;
