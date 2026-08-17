//! Clearance probe handler.

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;

use okpcb_core::analysis::build::build_model;
use okpcb_core::routing::clearance::clearance;

use crate::error::{from_persistence, internal, not_found};
use crate::query::parse_clearance;
use crate::response::json_typed;
use crate::state::AppState;

pub async fn get_clearance(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let (probe, layers, required, net_id, ignore_objects) = match parse_clearance(&params) {
        Ok(v) => v,
        Err(response) => return response,
    };
    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    match tokio::task::spawn_blocking(move || repo.get_snapshot_and_catalog(&id_for_closure)).await
    {
        Ok(Ok(Some((snapshot, catalog)))) => {
            let model = match build_model(&snapshot, &catalog) {
                Ok(m) => m,
                Err(e) => return internal(e),
            };
            let response = clearance(
                &snapshot,
                &model,
                &probe,
                &layers,
                required,
                net_id.as_deref(),
                &ignore_objects,
            );
            json_typed(StatusCode::OK, &response)
        }
        Ok(Ok(None)) => not_found(&id),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
