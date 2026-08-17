//! `okpcb-core` — deterministic geometry kernel primitives.
//!
//! Phase 1 contains unit, angle normalization, fixed-point transform, and
//! side-relative layer resolution. Phase 2 adds the pure, deterministic
//! operation reducer and empty-project construction. Phase 3 adds the
//! immutable-asset catalog/validation/binding, the logical circuit domain, and
//! the ERC/checks engine. No I/O, no floats in persisted geometry, and no
//! clock/randomness inside the reducer, ERC, or projections.

pub mod analysis;
pub mod angle;
pub mod assets;
pub mod board;
pub mod checks;
pub mod circuit;
pub mod connectivity;
pub mod copper;
pub mod empty_project;
pub mod fab;
pub mod footprint;
pub mod geometry;
pub mod layer;
pub mod operation_support;
pub mod reduce_error;
pub mod reducer;
pub mod routing;
pub mod spatial;
pub mod transform;
pub mod units;
