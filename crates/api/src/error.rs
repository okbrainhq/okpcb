//! Structured error responses (frozen `ErrorEnvelope`).

use axum::http::StatusCode;
use axum::response::Response;
use serde_json::Value;

use okpcb_contracts::wire::{ErrorBody, ErrorEnvelope};
use okpcb_persistence::PersistenceError;

use crate::response::json_typed;

/// Build an `ErrorEnvelope` response with all frozen fields present.
fn error_response(
    status: StatusCode,
    code: &str,
    message: String,
    path: Option<String>,
    current_revision: Option<u64>,
    diagnostics: Vec<Value>,
) -> Response {
    let envelope = ErrorEnvelope {
        error: ErrorBody {
            code: code.to_string(),
            message,
            path,
            current_revision,
            diagnostics,
        },
    };
    json_typed(status, &envelope)
}

pub fn not_found(project_id: &str) -> Response {
    error_response(
        StatusCode::NOT_FOUND,
        "NOT_FOUND",
        format!("project `{project_id}` not found"),
        None,
        None,
        Vec::new(),
    )
}

pub fn internal(message: impl Into<String>) -> Response {
    error_response(
        StatusCode::INTERNAL_SERVER_ERROR,
        "INTERNAL",
        message.into(),
        None,
        None,
        Vec::new(),
    )
}

/// A `422 SCHEMA_INVALID` response with an optional JSON Pointer.
pub fn schema_invalid(path: Option<String>, message: impl Into<String>) -> Response {
    error_response(
        StatusCode::UNPROCESSABLE_ENTITY,
        "SCHEMA_INVALID",
        message.into(),
        path,
        None,
        Vec::new(),
    )
}

/// A `422 SEMANTIC_INVALID` response with an optional JSON Pointer.
pub fn semantic_invalid(path: Option<String>, message: impl Into<String>) -> Response {
    error_response(
        StatusCode::UNPROCESSABLE_ENTITY,
        "SEMANTIC_INVALID",
        message.into(),
        path,
        None,
        Vec::new(),
    )
}

/// A `422 SEMANTIC_INVALID` response carrying structured diagnostics.
pub fn semantic_invalid_with_diagnostics(
    path: Option<String>,
    message: impl Into<String>,
    diagnostics: &[okpcb_contracts::wire::Diagnostic],
) -> Response {
    let diags = diagnostics
        .iter()
        .map(|d| serde_json::to_value(d).unwrap_or(Value::Null))
        .collect();
    error_response(
        StatusCode::UNPROCESSABLE_ENTITY,
        "SEMANTIC_INVALID",
        message.into(),
        path,
        None,
        diags,
    )
}

/// A `409 ASSET_VERSION_CONFLICT` response at `/version`.
pub fn asset_version_conflict(message: impl Into<String>) -> Response {
    error_response(
        StatusCode::CONFLICT,
        "ASSET_VERSION_CONFLICT",
        message.into(),
        Some("/version".to_string()),
        None,
        Vec::new(),
    )
}

/// A `404 NOT_FOUND` response for an unknown asset or project.
pub fn asset_not_found() -> Response {
    error_response(
        StatusCode::NOT_FOUND,
        "NOT_FOUND",
        "asset not found".to_string(),
        None,
        None,
        Vec::new(),
    )
}

/// Map a persistence error to its frozen HTTP status/code/path.
pub fn from_persistence(err: PersistenceError) -> Response {
    match err {
        PersistenceError::NotFound { project_id } => not_found(&project_id),
        PersistenceError::RevisionConflict { expected, current } => error_response(
            StatusCode::CONFLICT,
            "REVISION_CONFLICT",
            format!("expected revision {expected} but current revision is {current}"),
            Some("/expected_revision".to_string()),
            Some(current),
            Vec::new(),
        ),
        PersistenceError::OpIdConflict { op_id } => error_response(
            StatusCode::CONFLICT,
            "OP_ID_CONFLICT",
            format!("op_id `{op_id}` already used with a different envelope"),
            Some("/op_id".to_string()),
            None,
            Vec::new(),
        ),
        PersistenceError::LeaseConflict { holder } => error_response(
            StatusCode::CONFLICT,
            "LEASE_CONFLICT",
            format!("active lease is held by `{holder}`"),
            Some("/author".to_string()),
            None,
            Vec::new(),
        ),
        PersistenceError::SemanticInvalid { path, message } => {
            semantic_invalid(Some(path), message)
        }
        PersistenceError::StrictDrcRejected { diagnostics, .. } => error_response(
            StatusCode::UNPROCESSABLE_ENTITY,
            "SEMANTIC_INVALID",
            "strict DRC rejected the batch".to_string(),
            Some("/strict_drc".to_string()),
            None,
            diagnostics
                .iter()
                .map(|d| serde_json::to_value(d).unwrap_or(Value::Null))
                .collect(),
        ),
        PersistenceError::AssetConflict { message } => asset_version_conflict(message),
        PersistenceError::Internal(message) => internal(message),
    }
}
