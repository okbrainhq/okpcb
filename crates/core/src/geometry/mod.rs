//! Integer geometry primitives for Phase 4 (board geometry + placement).
//!
//! No floating point in any persisted or derived geometry. Shape bounds use
//! Q32 support functions with outward rounding; polygon rings use exact i128
//! shoelace arithmetic.

pub mod polygon;
pub mod shape;

pub use polygon::{is_ccw, polygon_bounds, reverse, ring_bounds, signed_area_doubled};
pub use shape::ResolvedShape;
