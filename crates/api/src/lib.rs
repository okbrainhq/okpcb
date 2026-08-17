//! `okpcb-api` — the OKPCB v1 project HTTP API.
//!
//! Builds the Axum router for the frozen Phase 3 endpoint matrix. Every
//! database call runs through `spawn_blocking`; no mutex is held across an
//! `.await`. Every JSON response is canonical and every domain failure maps to
//! the frozen status/code/path taxonomy.

pub mod config;
pub mod error;
pub mod extract;
pub mod fab_service;
pub mod handlers;
pub mod query;
pub mod response;
pub mod state;

use axum::Router;
use axum::routing::{get, post};

use state::AppState;

/// The full Phase 3 router, mounted under `/api/v1`.
pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/api/v1/projects", post(handlers::projects::create_project))
        .route(
            "/api/v1/projects/{id}",
            get(handlers::projects::get_project),
        )
        .route(
            "/api/v1/projects/{id}/ops",
            post(handlers::operations::commit),
        )
        .route(
            "/api/v1/projects/{id}/ops/validate",
            post(handlers::operations::validate),
        )
        .route(
            "/api/v1/projects/{id}/history",
            get(handlers::history::history),
        )
        .route(
            "/api/v1/projects/{id}/lease",
            post(handlers::leases::lease_acquire)
                .get(handlers::leases::lease_get)
                .delete(handlers::leases::lease_release),
        )
        .route(
            "/api/v1/projects/{id}/parts",
            get(handlers::circuit::get_parts),
        )
        .route(
            "/api/v1/projects/{id}/nets",
            get(handlers::circuit::get_nets),
        )
        .route(
            "/api/v1/projects/{id}/checks",
            get(handlers::checks::get_checks),
        )
        .route(
            "/api/v1/projects/{id}/board",
            get(handlers::board::get_board),
        )
        .route(
            "/api/v1/projects/{id}/copper",
            get(handlers::copper::get_copper),
        )
        .route(
            "/api/v1/projects/{id}/nets/{netId}/connectivity",
            get(handlers::connectivity::get_connectivity),
        )
        .route(
            "/api/v1/projects/{id}/ratsnest",
            get(handlers::ratsnest::get_ratsnest),
        )
        .route(
            "/api/v1/projects/{id}/spatial",
            get(handlers::spatial::get_spatial),
        )
        .route(
            "/api/v1/projects/{id}/clearance",
            get(handlers::clearance::get_clearance),
        )
        .route(
            "/api/v1/projects/{id}/copper/candidates/check",
            post(handlers::candidates::check_candidates),
        )
        .route(
            "/api/v1/projects/{id}/render/wiring.svg",
            get(handlers::render::get_wiring),
        )
        .route(
            "/api/v1/projects/{id}/render/board.svg",
            get(handlers::render::get_board),
        )
        .route(
            "/api/v1/projects/{id}/export/bom.csv",
            get(handlers::export::get_bom),
        )
        .route(
            "/api/v1/projects/{id}/export/cpl.csv",
            get(handlers::export::get_cpl),
        )
        .route(
            "/api/v1/projects/{id}/export/gerber.zip",
            get(handlers::export::get_gerber),
        )
        .route("/api/v1/footprints", post(handlers::assets::post_footprint))
        .route(
            "/api/v1/footprints/{id}/versions/{version}",
            get(handlers::assets::get_footprint),
        )
        .route("/api/v1/part-types", post(handlers::assets::post_part_type))
        .route(
            "/api/v1/part-types/{id}/versions/{version}",
            get(handlers::assets::get_part_type),
        )
        .with_state(state)
}
