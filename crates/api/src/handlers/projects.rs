//! Project lifecycle handlers.

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;

use okpcb_contracts::wire::CreateProjectRequest;

use crate::error::{from_persistence, internal, not_found};
use crate::extract::extract;
use crate::response::{json_typed, json_with_etag};
use crate::state::AppState;

pub async fn create_project(State(state): State<AppState>, body: Bytes) -> Response {
    let request: CreateProjectRequest =
        match extract(&body, &state.validators.create_project_request) {
            Ok(request) => request,
            Err(response) => return response,
        };

    let repo = state.repo.clone();
    match tokio::task::spawn_blocking(move || repo.create_project(&request.name)).await {
        Ok(Ok(snapshot)) => json_typed(StatusCode::CREATED, &snapshot),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}

pub async fn get_project(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    match tokio::task::spawn_blocking(move || repo.get_project(&id_for_closure)).await {
        Ok(Ok(Some(snapshot))) => {
            let etag = format!("\"rev-{}\"", snapshot.revision);
            json_with_etag(StatusCode::OK, &snapshot, &etag)
        }
        Ok(Ok(None)) => not_found(&id),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
