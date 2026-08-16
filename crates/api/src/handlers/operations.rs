//! Operation commit and dry-run handlers.

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;

use okpcb_contracts::wire::OperationEnvelope;
use okpcb_persistence::CommitOutcome;

use crate::error::{from_persistence, internal};
use crate::extract::extract;
use crate::response::json_typed;
use crate::state::AppState;

pub async fn commit(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Bytes,
) -> Response {
    let envelope: OperationEnvelope = match extract(&body, &state.validators.operation_envelope) {
        Ok(envelope) => envelope,
        Err(response) => return response,
    };

    let repo = state.repo.clone();
    match tokio::task::spawn_blocking(move || repo.commit(&id, &envelope)).await {
        Ok(Ok(CommitOutcome::Committed(result) | CommitOutcome::Replayed(result))) => {
            json_typed(StatusCode::OK, &result)
        }
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}

pub async fn validate(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Bytes,
) -> Response {
    let envelope: OperationEnvelope = match extract(&body, &state.validators.operation_envelope) {
        Ok(envelope) => envelope,
        Err(response) => return response,
    };

    let repo = state.repo.clone();
    match tokio::task::spawn_blocking(move || repo.validate(&id, &envelope)).await {
        Ok(Ok(result)) => json_typed(StatusCode::OK, &result),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
