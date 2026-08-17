//! Candidate copper check handler (read-only).

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;

use okpcb_contracts::wire::CandidateCheckRequest;
use okpcb_core::routing::candidate::check_candidates as check_candidates_core;

use crate::error::{from_persistence, internal, not_found};
use crate::extract::extract;
use crate::response::json_typed;
use crate::state::AppState;

pub async fn check_candidates(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Bytes,
) -> Response {
    let request: CandidateCheckRequest =
        match extract(&body, &state.validators.candidate_check_request) {
            Ok(req) => req,
            Err(response) => return response,
        };

    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    match tokio::task::spawn_blocking(move || repo.get_snapshot_and_catalog(&id_for_closure)).await
    {
        Ok(Ok(Some((snapshot, catalog)))) => {
            match check_candidates_core(&snapshot, &catalog, &request) {
                Ok(response) => json_typed(StatusCode::OK, &response),
                Err(e) => internal(e),
            }
        }
        Ok(Ok(None)) => not_found(&id),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
