//! Scalar wire types and shared constants (mirrors `common.schema.json`).

/// Maximum persisted revision per the frozen v1 contract (`2^53 - 1`).
pub const MAX_REVISION: u64 = 9_007_199_254_740_991;

/// A stable identifier (`StableId`). The frozen schema validates the shape.
pub type StableId = String;

/// An object reference (`ObjectRef`). The frozen schema validates the shape.
pub type ObjectRef = String;
