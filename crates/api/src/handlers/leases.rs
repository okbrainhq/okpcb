//! Lease handlers.

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use serde::Deserialize;

use okpcb_contracts::wire::LeaseRequest;

use crate::error::{from_persistence, internal};
use crate::extract::extract;
use crate::response::{json_typed, no_content};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct ReleaseQuery {
    pub author: Option<String>,
}

pub async fn lease_acquire(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Bytes,
) -> Response {
    let request: LeaseRequest = match extract(&body, &state.validators.lease_request) {
        Ok(request) => request,
        Err(response) => return response,
    };

    let repo = state.repo.clone();
    match tokio::task::spawn_blocking(move || repo.lease_acquire(&id, &request.author)).await {
        Ok(Ok(lease)) => json_typed(StatusCode::OK, &lease),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}

pub async fn lease_get(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let repo = state.repo.clone();
    match tokio::task::spawn_blocking(move || repo.lease_get(&id)).await {
        Ok(Ok(Some(lease))) => json_typed(StatusCode::OK, &lease),
        Ok(Ok(None)) => no_content(),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}

pub async fn lease_release(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<ReleaseQuery>,
) -> Response {
    let author = query.author.unwrap_or_default();
    let repo = state.repo.clone();
    match tokio::task::spawn_blocking(move || repo.lease_release(&id, &author)).await {
        Ok(Ok(())) => no_content(),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
