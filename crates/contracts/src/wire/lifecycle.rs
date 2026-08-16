//! Lifecycle, lease, and error wire types (mirrors `api-lifecycle.schema.json`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::wire::operations::OperationEnvelope;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryResponse {
    pub project_id: String,
    /// Committed envelopes in ascending revision order (no dry-runs, failures,
    /// or duplicate replay rows).
    pub envelopes: Vec<OperationEnvelope>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaseRequest {
    pub author: String,
}

/// Active lease state. `expires_at` is the UTC epoch-millisecond instant at or
/// after which the lease is considered expired; it is `null` only for an
/// inactive representation that the HTTP layer never emits (204 instead).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaseState {
    pub author: String,
    pub acquired_at: u64,
    pub expires_at: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
    pub path: Option<String>,
    pub current_revision: Option<u64>,
    pub diagnostics: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorEnvelope {
    pub error: ErrorBody,
}
