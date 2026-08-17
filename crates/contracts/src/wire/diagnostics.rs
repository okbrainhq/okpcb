//! Operation-result and checks/diagnostic wire types (mirrors
//! `operation-result.schema.json` and `checks-envelope.schema.json`).

use serde::{Deserialize, Serialize};

/// A board-space diagnostic location (`checks-envelope.schema.json#/$defs/DiagnosticLocation`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiagnosticLocation {
    pub x_um: i64,
    pub y_um: i64,
    pub layer: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationItemResult {
    pub index: u64,
    #[serde(rename = "type")]
    pub op_type: String,
    pub object_ids: Vec<String>,
}

/// A single named integer measurement on a diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Measurement {
    pub name: String,
    pub value: i64,
    pub unit: String,
}

/// A structured ERC/DRC diagnostic (`checks-envelope.schema.json#/$defs/Diagnostic`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub id: String,
    pub code: String,
    pub objects: Vec<String>,
    /// `None` for circuit/ERC diagnostics (no board location exists yet).
    pub location: Option<DiagnosticLocation>,
    pub measurements: Vec<Measurement>,
    pub message: String,
}

/// The set of diagnostics introduced/removed by one operation batch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiagnosticDelta {
    /// Diagnostics newly introduced by the candidate batch.
    pub added: Vec<Diagnostic>,
    /// Diagnostic IDs removed by the candidate batch.
    pub removed: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OperationResult {
    pub project_id: String,
    pub op_id: String,
    pub previous_revision: u64,
    pub revision: u64,
    pub persisted: bool,
    pub replayed: bool,
    pub results: Vec<OperationItemResult>,
    pub diagnostic_delta: DiagnosticDelta,
}

impl DiagnosticDelta {
    pub const fn empty() -> Self {
        Self {
            added: Vec::new(),
            removed: Vec::new(),
        }
    }
}

/// A pass/warn/fail section with diagnostics
/// (`checks-envelope.schema.json#/$defs/CheckSection`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckSection {
    pub status: String,
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
}

impl CheckSection {
    pub fn pass() -> Self {
        Self {
            status: "pass".to_string(),
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }
}

/// The routing summary section
/// (`checks-envelope.schema.json#/$defs/RouteSection`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteSection {
    pub status: String,
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
    pub unrouted_nets: Vec<String>,
    pub disconnected_components: serde_json::Map<String, serde_json::Value>,
    pub airwires: i64,
    pub via_count: i64,
    pub total_trace_um: i64,
}

/// The fabrication section (`checks-envelope.schema.json#/$defs/FabSection`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FabSection {
    pub status: String,
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
    pub missing_lcsc: Vec<String>,
    pub dnp_parts: Vec<String>,
}

/// The complete checks envelope
/// (`checks-envelope.schema.json#/$defs/ChecksEnvelope`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChecksEnvelope {
    pub project_id: String,
    pub revision: u64,
    pub erc: CheckSection,
    pub placement: CheckSection,
    pub drc: CheckSection,
    pub route: RouteSection,
    pub fab: FabSection,
}
