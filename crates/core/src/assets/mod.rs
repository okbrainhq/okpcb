//! Immutable asset domain: catalog, semantic validation, and binding resolution.
//!
//! All of these are pure and deterministic: no I/O, clock, or randomness.

pub mod binding;
pub mod catalog;
pub mod validate;

pub use catalog::{AssetCatalog, AssetKey, AssetKind};
pub use validate::{AssetValidationError, validate_footprint, validate_part_type};
