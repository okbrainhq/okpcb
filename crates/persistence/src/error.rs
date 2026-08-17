//! Persistence error taxonomy.
//!
//! Domain failures map 1:1 to the frozen HTTP error taxonomy; unexpected
//! SQLite/corruption/invariant failures are always [`PersistenceError::Internal`]
//! and never disguised as client errors.

use okpcb_contracts::wire::Diagnostic;
use serde_json::Value;

#[derive(Debug, thiserror::Error)]
pub enum PersistenceError {
    #[error("project `{project_id}` not found")]
    NotFound { project_id: String },

    #[error("expected revision {expected} but current revision is {current}")]
    RevisionConflict { expected: u64, current: u64 },

    #[error("op_id `{op_id}` already used with a different envelope")]
    OpIdConflict { op_id: String },

    #[error("active lease is held by `{holder}`")]
    LeaseConflict { holder: String },

    #[error("semantic validation failed at {path}: {message}")]
    SemanticInvalid { path: String, message: String },

    #[error("asset conflict: {message}")]
    AssetConflict { message: String },

    #[error("strict DRC rejected the batch with {count} new error(s)")]
    StrictDrcRejected {
        diagnostics: Vec<Diagnostic>,
        count: usize,
    },

    #[error("internal error: {0}")]
    Internal(String),
}

impl PersistenceError {
    pub fn internal(source: impl std::fmt::Display) -> Self {
        PersistenceError::Internal(source.to_string())
    }

    /// Diagnostics attached to a rejection (DRC diagnostics for strict-DRC).
    pub fn diagnostics(&self) -> Vec<Value> {
        match self {
            PersistenceError::StrictDrcRejected { diagnostics, .. } => diagnostics
                .iter()
                .map(|d| serde_json::to_value(d).unwrap_or(Value::Null))
                .collect(),
            _ => Vec::new(),
        }
    }
}
