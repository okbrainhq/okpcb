//! Operation-result wire types (mirrors `operation-result.schema.json`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationItemResult {
    pub index: u64,
    #[serde(rename = "type")]
    pub op_type: String,
    pub object_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticDelta {
    /// Diagnostics newly introduced by the candidate batch (empty in Phase 2).
    pub added: Vec<Value>,
    /// Diagnostic IDs removed by the candidate batch (empty in Phase 2).
    pub removed: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
