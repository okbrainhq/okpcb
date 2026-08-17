//! Integer geometry primitives (Phase 4 board geometry + Phase 5 exact
//! predicates, distances, and resolved 2-D shapes).
//!
//! No floating point in any persisted or derived geometry. Shape bounds use
//! Q32 support functions with outward rounding; polygon rings and exact
//! connectivity/DRC predicates use exact i128 arithmetic.

pub mod engine;
pub mod polygon;
pub mod shape;
pub mod shape2d;

pub use engine::{Frac, Segment, dist_sq, orient, segments_intersect};
pub use polygon::{is_ccw, polygon_bounds, reverse, ring_bounds, signed_area_doubled};
pub use shape::ResolvedShape;
pub use shape2d::{
    ArcGeom, Body, Shape, concentric_arcs_touch, d2, flatten_arc_points, rect_corners,
    shapes_clearance_ok, shapes_distance_um, shapes_touch, sweep_contains,
};
