//! History handler.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;

use crate::error::{from_persistence, internal};
use crate::response::json_typed;
use crate::state::AppState;

pub async fn history(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let repo = state.repo.clone();
    match tokio::task::spawn_blocking(move || repo.history(&id)).await {
        Ok(Ok(history)) => json_typed(StatusCode::OK, &history),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
