//! Serde wire types mirroring the frozen v1 JSON Schemas.
//!
//! These types exist solely to round-trip contract documents. They do **not**
//! validate: the JSON Schema catalog in [`crate::catalog`] is the sole
//! structural authority. Callers must validate raw JSON against the appropriate
//! frozen schema before deserializing into these types.

pub mod common;
pub mod diagnostics;
pub mod lifecycle;
pub mod operations;
pub mod project;

pub use common::{MAX_REVISION, ObjectRef, StableId};
pub use diagnostics::{DiagnosticDelta, OperationItemResult, OperationResult};
pub use lifecycle::{
    CreateProjectRequest, ErrorBody, ErrorEnvelope, HistoryResponse, LeaseRequest, LeaseState,
};
pub use operations::{Operation, OperationEnvelope};
pub use project::{
    Board, BoardOutline, Circuit, CoordinateSystem, Copper, Fab, ProjectSnapshot, Stackup,
};
