//! Serde wire types mirroring the frozen v1 JSON Schemas.
//!
//! These types exist solely to round-trip contract documents. They do **not**
//! validate: the JSON Schema catalog in [`crate::catalog`] is the sole
//! structural authority. Callers must validate raw JSON against the appropriate
//! frozen schema before deserializing into these types.

pub mod assets;
pub mod board;
pub mod candidate_check;
pub mod circuit;
pub mod clearance;
pub mod common;
pub mod connectivity;
pub mod copper;
pub mod diagnostics;
pub mod footprint;
pub mod geometry;
pub mod layers;
pub mod lifecycle;
pub mod operations;
pub mod project;
pub mod ratsnest;
pub mod read_models;
pub mod rules;
pub mod spatial;

pub use assets::{PackageBinding, PartType, Pin, PinPadMap, SymbolUnit};
pub use board::{Board, Copper, Placement};
pub use candidate_check::{CandidateCheckRequest, CandidateCheckResponse, ConnectivityDelta};
pub use circuit::{CircuitPart, Net, NetClass};
pub use clearance::{
    ClearanceProbe, ClearanceQuery, ClearanceResponse, Collision, NearestObstacle,
};
pub use common::{
    AssetRef, BoundsUm, MAX_REVISION, ObjectRef, PinRef, PointUm, SizeUm, StableId, b64url_no_pad,
    dom_token, pad_object_ref, pin_object_ref,
};
pub use connectivity::{ConductiveComponent, ConnectivityResponse, ShortRecord};
pub use copper::{CandidateCopper, ConductiveRegion, Trace, Via, ZoneIntent, ZoneThermal};
pub use diagnostics::{
    CheckSection, ChecksEnvelope, Diagnostic, DiagnosticDelta, DiagnosticLocation, FabSection,
    Measurement, OperationItemResult, OperationResult, RouteSection,
};
pub use footprint::{Drill, Footprint, LayerShapeOverride, Pad, PadCopper, ThermalOverride};
pub use geometry::{
    ArcDirection, BoardOutline, Graphic, HorizontalJustify, LineOrArcSegment, OutlineContour,
    PadShape, PolygonUm, RingUm, VerticalJustify,
};
pub use layers::{Stackup, StackupLayer};
pub use lifecycle::{
    CreateProjectRequest, ErrorBody, ErrorEnvelope, HistoryResponse, LeaseRequest, LeaseState,
};
pub use operations::{Operation, OperationEnvelope};
pub use project::{Circuit, CoordinateSystem, Fab, FabPart, ProjectSnapshot};
pub use ratsnest::{Airwire, RatsnestResponse};
pub use read_models::{BoardResponse, CopperResponse, NetsResponse, PartsResponse};
pub use rules::{CopperRules, DrillRules, MaskRules, PlacementRules, RuleSet, SilkRules, ViaRules};
pub use spatial::{SpatialKind, SpatialObject, SpatialQuery, SpatialResponse};
