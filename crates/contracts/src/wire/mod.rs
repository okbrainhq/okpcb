//! Serde wire types mirroring the frozen v1 JSON Schemas.
//!
//! These types exist solely to round-trip contract documents. They do **not**
//! validate: the JSON Schema catalog in [`crate::catalog`] is the sole
//! structural authority. Callers must validate raw JSON against the appropriate
//! frozen schema before deserializing into these types.

pub mod assets;
pub mod circuit;
pub mod common;
pub mod diagnostics;
pub mod lifecycle;
pub mod operations;
pub mod project;
pub mod read_models;

pub use assets::{Footprint, PackageBinding, PartType, Pin, PinPadMap, PointUm, SymbolUnit};
pub use circuit::{CircuitPart, Net, NetClass};
pub use common::{
    AssetRef, MAX_REVISION, ObjectRef, PinRef, StableId, b64url_no_pad, dom_token, pad_object_ref,
    pin_object_ref,
};
pub use diagnostics::{
    CheckSection, ChecksEnvelope, Diagnostic, DiagnosticDelta, FabSection, Measurement,
    OperationItemResult, OperationResult, RouteSection,
};
pub use lifecycle::{
    CreateProjectRequest, ErrorBody, ErrorEnvelope, HistoryResponse, LeaseRequest, LeaseState,
};
pub use operations::{Operation, OperationEnvelope};
pub use project::{
    Board, BoardOutline, Circuit, CoordinateSystem, Copper, Fab, FabPart, ProjectSnapshot, Stackup,
};
pub use read_models::{NetsResponse, PartsResponse};
