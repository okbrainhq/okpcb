//! Checks envelope handler.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;

use okpcb_core::checks::compute_checks;

use crate::error::{from_persistence, internal, not_found};
use crate::response::json_typed;
use crate::state::AppState;

pub async fn get_checks(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    match tokio::task::spawn_blocking(move || repo.get_snapshot_and_catalog(&id_for_closure)).await
    {
        Ok(Ok(Some((snapshot, catalog)))) => {
            let envelope = compute_checks(&snapshot, &catalog);
            json_typed(StatusCode::OK, &envelope)
        }
        Ok(Ok(None)) => not_found(&id),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
