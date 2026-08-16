//! Error types for the contracts crate.

use std::path::PathBuf;

/// Errors produced while loading or using the v1 contract catalog.
#[derive(Debug, thiserror::Error)]
pub enum ContractError {
    #[error("failed to read catalog file {path}: {source}")]
    ReadCatalog {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to parse JSON in {path}: {source}")]
    ParseJson {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    #[error("schema {id} has no `$id` field")]
    MissingId { id: String },

    #[error("schema `$id` mismatch: catalog key `{key}` but schema declares `{declared}`")]
    IdMismatch { key: String, declared: String },

    #[error("schema `$id` `{id}` is duplicated in the catalog")]
    DuplicateId { id: String },

    #[error("schema catalog path `{path}` is duplicated")]
    DuplicatePath { path: String },

    #[error("schema `{id}` is unknown to the catalog")]
    UnknownSchema { id: String },

    #[error("schema `{id}` failed its metaschema: {source}")]
    InvalidSchema {
        id: String,
        #[source]
        source: jsonschema::ValidationError<'static>,
    },

    #[error("failed to compile schema `{id}`: {source}")]
    CompileSchema {
        id: String,
        #[source]
        source: jsonschema::ValidationError<'static>,
    },

    #[error("document failed validation against schema `{schema}`: {message}")]
    ValidationFailed { schema: String, message: String },

    #[error("unresolved external reference `{uri}` (offline catalog is exhaustive)")]
    UnresolvedReference { uri: String },

    #[error("canonical JSON serialization failed: {0}")]
    Canonical(String),

    #[error("invalid asset digest: {reason}")]
    InvalidAssetDigest { reason: String },

    #[error("invalid schema catalog: {message}")]
    InvalidCatalog { message: String },
}

/// A single JSON Schema validation issue, reduced to a stable message and a
/// JSON Pointer path suitable for machine comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    /// JSON Pointer to the offending instance location (e.g. `/x_um`).
    pub pointer: String,
    /// Human-readable message for diagnostics.
    pub message: String,
}

impl std::fmt::Display for ValidationIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.pointer, self.message)
    }
}
