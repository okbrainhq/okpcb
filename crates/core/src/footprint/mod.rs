//! Footprint domain: resolved model and the geometry resolver.

pub mod resolved;
pub mod resolver;

pub use resolved::{
    ResolvedAperture, ResolvedCourtyard, ResolvedDrill, ResolvedDrillKind, ResolvedFootprint,
    ResolvedGraphic, ResolvedPad,
};
pub use resolver::{ResolveError, resolve_footprint};
