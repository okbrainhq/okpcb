//! Copper read-model handler.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;

use okpcb_contracts::wire::CopperResponse;

use crate::error::{from_persistence, internal, not_found};
use crate::response::json_typed;
use crate::state::AppState;

pub async fn get_copper(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    match tokio::task::spawn_blocking(move || repo.get_project(&id_for_closure)).await {
        Ok(Ok(Some(snapshot))) => {
            let response = CopperResponse {
                project_id: snapshot.id,
                revision: snapshot.revision,
                copper: snapshot.board.copper,
            };
            json_typed(StatusCode::OK, &response)
        }
        Ok(Ok(None)) => not_found(&id),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
