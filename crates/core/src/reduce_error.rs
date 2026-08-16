//! Pure reducer errors.
//!
//! These map to the frozen HTTP error taxonomy:
//! - [`ReduceError::RevisionConflict`] → `409 REVISION_CONFLICT` at `/expected_revision`.
//! - [`ReduceError::RevisionOverflow`] → `422 SEMANTIC_INVALID` at `/expected_revision`.
//! - [`ReduceError::UnsupportedOperation`] → `422 SEMANTIC_INVALID` at `/operations/{index}/type`.
//! - [`ReduceError::Semantic`] → `422 SEMANTIC_INVALID` at `/operations/{index}{path}`.

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReduceError {
    #[error("expected revision {expected} but base revision is {current}")]
    RevisionConflict { expected: u64, current: u64 },

    #[error("revision would overflow the v1 maximum ({current} + 1)")]
    RevisionOverflow { current: u64 },

    #[error("operation `{op_type}` at index {index} is recognized but not enabled in Phase 4")]
    UnsupportedOperation { index: usize, op_type: String },

    #[error("operation {index} is invalid at {path}: {message}")]
    Semantic {
        index: usize,
        path: String,
        message: String,
    },
}
