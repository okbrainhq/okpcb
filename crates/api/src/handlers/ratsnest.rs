//! Ratsnest handler.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;

use okpcb_contracts::wire::RatsnestResponse;
use okpcb_core::analysis::build::build_model;
use okpcb_core::routing::ratsnest::compute_ratsnest;

use crate::error::{from_persistence, internal, not_found};
use crate::response::json_typed;
use crate::state::AppState;

pub async fn get_ratsnest(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    match tokio::task::spawn_blocking(move || repo.get_snapshot_and_catalog(&id_for_closure)).await
    {
        Ok(Ok(Some((snapshot, catalog)))) => {
            let model = match build_model(&snapshot, &catalog) {
                Ok(m) => m,
                Err(e) => return internal(e),
            };
            let airwires = compute_ratsnest(&snapshot, &catalog, &model);
            let response = RatsnestResponse {
                project_id: snapshot.id,
                revision: snapshot.revision,
                airwires,
            };
            json_typed(StatusCode::OK, &response)
        }
        Ok(Ok(None)) => not_found(&id),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
