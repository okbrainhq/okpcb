//! Wiring and board SVG projection handlers.

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::Response;

use okpcb_projections::board::render_board_svg;
use okpcb_projections::wiring::render_wiring_svg;

use crate::error::{from_persistence, internal, not_found};
use crate::state::AppState;

pub async fn get_wiring(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    match tokio::task::spawn_blocking(move || repo.get_snapshot_and_catalog(&id_for_closure)).await
    {
        Ok(Ok(Some((snapshot, catalog)))) => match render_wiring_svg(&snapshot, &catalog) {
            Ok(bytes) => Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "image/svg+xml")
                .body(Body::from(bytes))
                .expect("static headers and body are valid"),
            Err(e) => internal(e.to_string()),
        },
        Ok(Ok(None)) => not_found(&id),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}

pub async fn get_board(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    match tokio::task::spawn_blocking(move || repo.get_snapshot_and_catalog(&id_for_closure)).await
    {
        Ok(Ok(Some((snapshot, catalog)))) => match render_board_svg(&snapshot, &catalog) {
            Ok(bytes) => Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "image/svg+xml")
                .body(Body::from(bytes))
                .expect("static headers and body are valid"),
            Err(e) => internal(e.to_string()),
        },
        Ok(Ok(None)) => not_found(&id),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
